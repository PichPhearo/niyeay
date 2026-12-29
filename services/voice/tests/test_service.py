import io
import json

import numpy as np
import pytest

from niyeay_voice.audio import LONGEST_BYTES
from niyeay_voice.model import Encoded
from niyeay_voice.model_files import ModelMissing
from niyeay_voice.service import Service


class FakeModel:
    """Hears the token 2 in every sound that is not empty, then the end."""

    blank, end = 0, 1

    def encode(self, samples: np.ndarray) -> Encoded | None:
        if len(samples) == 0:
            return None
        if samples[0] < 0:
            raise RuntimeError("secret words")
        scores = np.full((3, 3), -9.0)
        scores[1, 2] = scores[0, 0] = scores[2, 0] = 9.0
        return Encoded(scores, np.zeros((1, 3, 1)))

    def next_token_scores(self, encoded: Encoded, texts: list[list[int]]) -> np.ndarray:
        return np.array([[-np.inf, 9.0, -9.0] if text else [-np.inf, -9.0, 9.0] for text in texts])

    def text(self, tokens: list[int]) -> str:
        return "ក" * len(tokens)


class Loader:
    def __init__(self) -> None:
        self.calls = 0

    def __call__(self) -> FakeModel:
        self.calls += 1
        return FakeModel()


def _line(**message: object) -> bytes:
    return json.dumps(message).encode() + b"\n"


def _sound(number: int, samples: list[int]) -> bytes:
    data = np.array(samples, dtype="<i2").tobytes()
    return _line(id=number, type="transcribe", audio_bytes=len(data)) + data


def _talk(requests: bytes, loader: object = None) -> tuple[int, list[dict[str, object]]]:
    answers = io.BytesIO()
    code = Service(io.BytesIO(requests), answers, loader or Loader()).run()
    return code, [json.loads(line) for line in answers.getvalue().splitlines()]


def test_the_model_loads_once_and_only_when_needed() -> None:
    loader = Loader()
    assert _talk(b"", loader) == (0, [{"type": "ready", "protocol": 1}])
    assert loader.calls == 0
    _talk(_line(id=1, type="load") + _sound(2, [5]) + _sound(3, [5]), loader)
    assert loader.calls == 1


def test_sound_becomes_text() -> None:
    code, answers = _talk(_sound(7, [5] * 16_000) + _sound(8, []))
    assert code == 0
    assert (answers[1]["id"], answers[1]["type"], answers[1]["text"]) == (7, "transcript", "ក")
    assert answers[1]["audio_seconds"] == 1.0
    assert (answers[2]["id"], answers[2]["text"]) == (8, "")


def test_shutdown_stops_before_later_requests() -> None:
    code, answers = _talk(_line(id=1, type="shutdown") + _sound(2, [5]))
    assert code == 0
    assert answers[1:] == [{"id": 1, "type": "stopped"}]


def test_a_bad_recording_does_not_end_the_service() -> None:
    odd = _line(id=1, type="transcribe", audio_bytes=3) + b"abc"
    too_long = _line(id=2, type="transcribe", audio_bytes=LONGEST_BYTES + 2) + bytes(LONGEST_BYTES + 2)
    code, answers = _talk(odd + too_long + _sound(3, [5]))
    assert code == 0
    assert [answer.get("code") for answer in answers[1:]] == ["invalid_audio", "audio_too_long", None]
    assert answers[3]["text"] == "ក"


def test_unknown_errors_do_not_repeat_what_was_said() -> None:
    _, answers = _talk(_sound(1, [-5]))
    assert answers[1] == {"id": 1, "type": "error", "code": "internal", "message": "RuntimeError"}


def test_a_missing_model_is_reported_and_can_be_tried_again() -> None:
    def loader() -> FakeModel:
        raise ModelMissing("config.json is missing")

    code, answers = _talk(_line(id=1, type="load") + _sound(2, [5]), loader)
    assert code == 0
    assert [answer["code"] for answer in answers[1:]] == ["model_missing", "model_missing"]


@pytest.mark.parametrize(
    "requests",
    [
        b"not json\n",
        b"[1]\n",
        _line(id=1, type="open_file"),
        _line(id="1", type="load"),
        _line(id=1, type="transcribe"),
        _line(id=1, type="transcribe", audio_bytes=-2),
        _line(id=1, type="transcribe", audio_bytes=2, words="ដារ៉ា") + b"ab",
        _line(id=1, type="load", audio_bytes=2),
        _line(id=1, type="transcribe", audio_bytes=10) + b"cut",
        b'{"id": 1, "type"',
        b" " * 10_000 + b"\n",
    ],
)
def test_a_broken_conversation_ends_the_service(requests: bytes) -> None:
    code, answers = _talk(requests)
    assert code == 2
    assert answers[-1]["code"] == "bad_request"

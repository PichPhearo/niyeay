"""Starts the real program, the way Niyeay does.

The tests with the real model run only if NIYEAY_VOICE_MODEL names its folder.
"""

import json
import os
import subprocess
import sys
from pathlib import Path

import numpy as np
import pytest

SRC = Path(__file__).resolve().parents[1] / "src"
MODEL = os.environ.get("NIYEAY_VOICE_MODEL")


def _run(folder: str, requests: bytes, *options: str) -> subprocess.CompletedProcess[bytes]:
    return subprocess.run(
        [sys.executable, "-m", "niyeay_voice", "--model", folder, *options],
        input=requests,
        capture_output=True,
        env={**os.environ, "PYTHONPATH": str(SRC)},
        timeout=60,
    )


def _sound(number: int, samples: np.ndarray) -> bytes:
    data = (samples * 32_767).astype("<i2").tobytes()
    header = {"id": number, "type": "transcribe", "audio_bytes": len(data)}
    return json.dumps(header).encode() + b"\n" + data


def test_it_starts_without_a_model_and_reports_it(tmp_path: Path) -> None:
    result = _run(str(tmp_path), _sound(1, np.full(1_000, 10 / 32_767)) + b'{"id":2,"type":"shutdown"}\n')
    answers = [json.loads(line) for line in result.stdout.splitlines()]
    assert result.returncode == 0, result.stderr
    assert [answer.get("code", answer["type"]) for answer in answers] == ["ready", "model_missing", "stopped"]
    assert result.stderr == b""


def test_it_stops_when_niyeay_is_gone(tmp_path: Path) -> None:
    assert _run(str(tmp_path), b"").returncode == 0


def test_it_ends_quietly_when_niyeay_is_gone_before_the_answer(tmp_path: Path) -> None:
    with subprocess.Popen(
        [sys.executable, "-m", "niyeay_voice", "--model", str(tmp_path)],
        stdin=subprocess.PIPE,
        stdout=subprocess.PIPE,
        stderr=subprocess.PIPE,
        env={**os.environ, "PYTHONPATH": str(SRC)},
    ) as program:
        assert program.stdin and program.stdout and program.stderr
        program.stdout.readline()
        program.stdout.close()
        program.stdin.write(b'{"id":1,"type":"load"}\n')
        program.stdin.flush()
        assert program.stderr.read() == b""
        assert program.wait(20) == 0


def test_check_reports_missing_files(tmp_path: Path) -> None:
    result = _run(str(tmp_path), b"", "--check")
    assert result.returncode == 1
    assert b"config.json is missing" in result.stderr


@pytest.mark.skipif(not MODEL, reason="NIYEAY_VOICE_MODEL is not set")
def test_the_real_model_writes_nothing_without_speech() -> None:
    second = 16_000
    noise = np.random.default_rng(0).normal(0, 0.05, 3 * second).clip(-1, 1)
    hum = 0.1 * np.sin(np.arange(3 * second) * 2 * np.pi * 50 / second)
    sounds = [np.zeros(0), np.zeros(800), np.zeros(3 * second), noise, hum]
    result = _run(str(MODEL), b"".join(_sound(n, sound) for n, sound in enumerate(sounds)))
    answers = [json.loads(line) for line in result.stdout.splitlines()][1:]
    assert result.returncode == 0, result.stderr
    assert [answer.get("text") for answer in answers] == [""] * len(sounds), answers

import numpy as np
import pytest

from niyeay_voice.audio import (
    SAMPLE_RATE,
    InvalidAudio,
    from_pcm16,
    shorten_silence,
    split_at_pauses,
)


def test_pcm16_becomes_numbers_from_minus_one_to_one() -> None:
    data = np.array([-32_768, 0, 16_384], dtype="<i2").tobytes()
    assert from_pcm16(data).tolist() == [-1.0, 0.0, 0.5]
    assert len(from_pcm16(b"")) == 0


def test_half_a_sample_is_refused() -> None:
    with pytest.raises(InvalidAudio):
        from_pcm16(b"\x00\x00\x00")


def test_short_sound_stays_in_one_piece() -> None:
    assert len(split_at_pauses(np.ones(SAMPLE_RATE), 25)) == 1
    assert len(split_at_pauses(np.zeros(0), 25)) == 1


def test_long_sound_is_cut_in_the_pause_and_nothing_is_lost() -> None:
    samples = np.random.default_rng(0).normal(0, 0.1, 30 * SAMPLE_RATE).astype(np.float32)
    pause = slice(20 * SAMPLE_RATE, 20 * SAMPLE_RATE + SAMPLE_RATE // 2)
    samples[pause] = 0
    pieces = split_at_pauses(samples, 25)
    assert len(pieces) == 2
    assert pause.start < len(pieces[0]) < pause.stop
    assert np.array_equal(np.concatenate(pieces), samples)


def test_very_long_sound_without_pauses_is_still_cut() -> None:
    samples = np.random.default_rng(0).normal(0, 0.1, 90 * SAMPLE_RATE).astype(np.float32)
    pieces = split_at_pauses(samples, 25)
    assert max(len(piece) for piece in pieces) <= 25 * SAMPLE_RATE
    assert np.array_equal(np.concatenate(pieces), samples)


def test_complete_silence_is_shortened_everywhere() -> None:
    speech = np.full(SAMPLE_RATE, 0.1, dtype=np.float32)
    silence = np.zeros(3 * SAMPLE_RATE, dtype=np.float32)
    recording = np.concatenate([silence, speech, silence, speech, silence])
    short = shorten_silence(recording)
    assert len(short) == 3.5 * SAMPLE_RATE
    assert np.count_nonzero(short) == 2 * SAMPLE_RATE


def test_a_quiet_room_and_short_pauses_stay() -> None:
    room = np.full(3 * SAMPLE_RATE, 0.001, dtype=np.float32)
    pause = np.zeros(SAMPLE_RATE // 4, dtype=np.float32)
    recording = np.concatenate([room, pause, room])
    assert np.array_equal(shorten_silence(recording), recording)
    assert len(shorten_silence(np.zeros(0, dtype=np.float32))) == 0

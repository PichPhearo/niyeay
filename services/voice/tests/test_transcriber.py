import pytest

from niyeay_voice.transcriber import without_last_full_stop


@pytest.mark.parametrize(
    ("written", "expected"),
    [
        ("ខ្ញុំទៅ។", "ខ្ញុំទៅ"),
        ("ខ្ញុំទៅ។ខ្ញុំទៅ។", "ខ្ញុំទៅ។ខ្ញុំទៅ"),
        ("ខ្ញុំទៅ?", "ខ្ញុំទៅ?"),
        ("ខ្ញុំ។ល។", "ខ្ញុំ។ល។"),
        ("។", ""),
        ("", ""),
    ],
)
def test_only_the_last_full_stop_is_removed(written: str, expected: str) -> None:
    assert without_last_full_stop(written) == expected

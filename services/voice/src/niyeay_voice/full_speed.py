"""Asks Windows not to slow this process down while it works.

Windows runs programs without a window in a power-saving mode. In tests that
made recognition about eleven times slower. The request covers only this
process and is taken back after each recording.
"""

from __future__ import annotations

import ctypes
import sys
from collections.abc import Iterator
from contextlib import contextmanager

_PROCESS_POWER_THROTTLING = 4
_EXECUTION_SPEED = 1


class _PowerThrottlingState(ctypes.Structure):
    _fields_ = [
        ("version", ctypes.c_ulong),
        ("control_mask", ctypes.c_ulong),
        ("state_mask", ctypes.c_ulong),
    ]


@contextmanager
def full_speed() -> Iterator[None]:
    _set_control(_EXECUTION_SPEED)
    try:
        yield
    finally:
        _set_control(0)


def _set_control(mask: int) -> bool:
    """Take over the setting (1, with saving off) or give it back to Windows (0)."""
    if sys.platform != "win32":
        return False
    kernel32 = ctypes.WinDLL("kernel32")
    kernel32.GetCurrentProcess.restype = ctypes.c_void_p
    kernel32.SetProcessInformation.argtypes = [
        ctypes.c_void_p,
        ctypes.c_int,
        ctypes.c_void_p,
        ctypes.c_ulong,
    ]
    state = _PowerThrottlingState(1, mask, 0)
    return bool(
        kernel32.SetProcessInformation(
            kernel32.GetCurrentProcess(),
            _PROCESS_POWER_THROTTLING,
            ctypes.byref(state),
            ctypes.sizeof(state),
        )
    )

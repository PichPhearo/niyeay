---
name: windows-integration
description: Use when implementing Windows keyboard hooks, global shortcuts, clipboard insertion, floating windows, startup behavior, Windows APIs, and native Text Services Framework integration.
---

# Niyeay Windows Integration

## Target

Windows 11 is the first supported platform.

## Responsibilities

- Floating input window.
- Global keyboard shortcuts.
- Clipboard integration.
- Text insertion into external applications.
- Window focus management.
- Optional startup behavior.
- Future Windows TSF integration.

## Development phases

Phase 1:
- Standard desktop input window.
- Keyboard shortcuts.
- Safe clipboard-based text insertion.

Phase 2:
- Improved application focus handling.
- Global shortcut customization.
- Floating window behavior.

Phase 3:
- Investigate Windows Text Services Framework (TSF).
- Native keyboard input integration.
- IME composition and candidate windows.

## Safety

- Never capture passwords or sensitive input.
- Never record arbitrary user keystrokes.
- Do not implement keylogging.
- Require explicit permission for sensitive system integration.
- Do not inject text into unexpected applications.

## Technical rules

- Prefer documented Windows APIs.
- Keep Windows-specific code isolated.
- Avoid unnecessary unsafe Rust.
- Handle focus changes carefully.
- Test with different Windows applications.

Do not claim to provide a full Windows IME until TSF integration is implemented and tested.
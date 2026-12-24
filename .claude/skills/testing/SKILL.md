---
name: testing
description: Use when creating tests, debugging failures, writing integration tests, benchmarking performance, and validating Niyeay across hardware configurations.
---

# Niyeay Testing

## Objectives

Ensure correctness, performance and reliability.

## Testing tools

- Vitest for frontend.
- Cargo test for Rust.
- pytest for Python.
- Playwright for desktop UI testing where practical.

## Required testing areas

### Transliteration
- Romanized input.
- Multiple candidates.
- Ambiguous words.
- Unknown words.
- Unicode correctness.
- Incremental input.

### Frontend
- Candidate selection.
- Keyboard navigation.
- Text preservation.
- Window interactions.
- Accessibility.

### Windows
- Clipboard insertion.
- Focus handling.
- Global shortcuts.
- Application startup and shutdown.

### Voice
- Audio processing.
- Transcription accuracy.
- CPU inference.
- CUDA fallback.
- Model loading errors.

## Performance testing

Record:
- Startup time.
- Idle RAM.
- Active RAM.
- CPU usage.
- GPU memory.
- Transliteration latency.

Test lightweight mode without AI installed.

## Rules

- Do not claim tests passed unless executed.
- Never remove failing tests just to obtain a passing build.
- Reproduce bugs before fixing them.
- Include regression tests.

---
name: voice-recognition
description: Use when implementing Khmer speech recognition, audio recording, ASR integration, Python services, Qwen models, CPU inference, CUDA and model optimization.
---

# Niyeay Voice Recognition

## Objective

Convert spoken Khmer into Khmer Unicode text.

## Technology

- Python.
- Qwen3-ASR-0.6B-Khmer as an evaluated candidate model.
- PyTorch or another supported inference runtime.
- Optional NVIDIA CUDA acceleration.

Verify the actual model architecture, supported inference backends and licensing before integration.

## Architecture

The voice service must be independent from the desktop application.

- Lazy model loading.
- Explicit service startup.
- Graceful shutdown.
- Structured input and output.
- Proper error handling.
- No unnecessary network server.

## Hardware

Support:
- CPU inference.
- Optional CUDA.
- Computers without dedicated GPUs.
- Limited RAM environments.

Never assume CUDA is installed.

## Performance

Measure:
- Model loading time.
- RAM consumption.
- VRAM consumption.
- Audio processing time.
- Real-time factor.
- Transcription quality.

## Privacy

- Audio must remain local by default.
- Never upload recordings without explicit user consent.
- Do not retain recordings unnecessarily.
- Do not log sensitive audio or transcripts.

## Testing

Test:
- Khmer speech.
- Different speakers.
- Different speaking speeds.
- Background noise.
- Short recordings.
- Long recordings.
- Empty audio.
- Invalid audio formats.

Do not make voice recognition mandatory for basic keyboard functionality.

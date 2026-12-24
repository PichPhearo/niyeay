# Niyeay - Project Instructions

## 1. Project Overview

Niyeay is an open-source Khmer Smart Input Assistant.

Its purpose is to make Khmer typing easier through:
- Romanized Khmer to Khmer transliteration.
- Intelligent Khmer word suggestions.
- Khmer voice-to-text.
- System-wide text input.
- Offline-first functionality.

The primary target platform is Windows 11.

The application should eventually support other operating systems.

## 2. Main Development Principles

- Open source first.
- Offline-first.
- Low hardware requirements.
- Privacy-focused.
- Modular architecture.
- Easy for community contributors.
- No unnecessary AI dependencies.
- Prioritize performance and reliability.

Do not assume every user has a dedicated GPU.

Never make a large AI model mandatory for basic keyboard functionality.

## 3. Technology Stack

Frontend:
- React
- TypeScript
- Vite
- Tailwind CSS

Desktop:
- Tauri 2
- Rust

Transliteration:
- Rust
- Custom Khmer dictionary
- Candidate ranking
- Context-aware suggestions

Voice recognition:
- Python
- Qwen3-ASR-0.6B-Khmer
- Optional GPU acceleration

Database:
- SQLite

Testing:
- Vitest
- Rust tests
- Python pytest

## 4. Architecture Rules

Keep these modules independent:

1. Desktop application
2. Transliteration engine
3. Voice recognition service
4. Dictionary and data management

The transliteration engine must work without AI models.

The voice recognition service must be optional.

Do not load the voice model when the user only uses the keyboard.

Use clear interfaces between modules.

Avoid tightly coupling React components to AI implementation details.

## 5. Hardware Requirements

Design for:
- CPU-only computers.
- 8GB RAM computers.
- Integrated graphics.
- Optional NVIDIA GPU acceleration.

Optimize memory consumption and startup time.

Detect available hardware before selecting an inference backend.

Never assume CUDA is installed.

## 6. Coding Standards

- Use TypeScript strict mode.
- Avoid `any` unless absolutely necessary.
- Write small, reusable components.
- Keep business logic outside UI components.
- Use meaningful variable and function names.
- Document complex algorithms.
- Handle errors properly.
- Avoid unnecessary dependencies.
- Never commit API keys, passwords or private data.

For Rust:
- Follow standard Rust conventions.
- Prefer safe and efficient implementations.
- Avoid unnecessary unsafe code.

For Python:
- Use type hints.
- Use virtual environments.
- Separate model loading from transcription logic.

## 7. Development Workflow

Before implementing a feature:

1. Inspect the existing project.
2. Understand the current architecture.
3. Explain the proposed implementation.
4. Identify affected files.
5. Implement incrementally.
6. Run relevant tests.
7. Report changed files and test results.

Never rewrite working modules without a good reason.

Never silently remove existing functionality.

Do not claim tests passed unless they were actually executed.

## 8. Current Development Priority

Phase 1:
- Project initialization.
- Desktop application shell.
- Romanized Khmer transliteration engine.
- Khmer dictionary.
- Candidate suggestions.
- Basic typing interface.

Phase 2:
- Floating keyboard window.
- Keyboard shortcuts.
- Text insertion.
- Windows integration.

Phase 3:
- Khmer voice recognition.
- Microphone interface.
- Local AI inference.
- CPU/GPU selection.

Phase 4:
- Performance optimization.
- Hardware compatibility.
- Documentation.
- Open-source release.

## 9. Important Restrictions

- Do not implement Jarvis-style laptop control.
- Do not build unrelated chatbot functionality.
- Do not require cloud services for basic typing.
- Do not download large AI models automatically.
- Do not introduce unnecessary microservices.
- Do not implement native Windows IME/TSF in the first version.

## 10. Claude's Responsibilities

Act as a senior software engineer.

Think about architecture before coding.

Explain important technical decisions in simple language.

Prefer maintainable solutions over shortcuts.

Ask before making major architectural changes.

Keep the project suitable for public open-source contributions.

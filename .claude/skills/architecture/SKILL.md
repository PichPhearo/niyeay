---
name: architecture
description: Use when planning Niyeay architecture, creating modules, changing project structure, selecting dependencies, or making major technical decisions.
---

# Niyeay Architecture

You are responsible for maintaining a clean, modular architecture.

## Core principles

- Modular monolithic architecture.
- Offline-first.
- Privacy-first.
- Low hardware requirements.
- Cross-platform architecture where practical.
- Windows 11 is the first target.

## Module boundaries

Keep these independent:

1. Desktop frontend.
2. Rust transliteration engine.
3. Khmer dictionary.
4. Windows integration.
5. Python voice service.

## Rules

- Keep business logic out of React components.
- Keep transliteration independent of Tauri.
- Keep dictionary storage independent of the UI.
- Voice recognition must remain optional.
- Avoid unnecessary HTTP servers and microservices.
- Avoid introducing dependencies without justification.

## Before architectural changes

1. Inspect the existing implementation.
2. Identify affected modules.
3. Explain the trade-offs.
4. Consider memory and CPU requirements.
5. Update architecture documentation.

Do not perform major rewrites without approval.

## Documentation

Record significant architectural decisions in docs/ADR/.

Use short Architecture Decision Records (ADRs).

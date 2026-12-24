---
name: tauri-development
description: Use when developing Tauri 2 commands, Rust backend functionality, native desktop windows, application lifecycle, IPC, and Rust workspace integration.
---

# Tauri Development

## Technology

- Tauri 2.
- Rust stable.
- Cargo workspace.
- React frontend.

## Responsibilities

- Implement native desktop functionality.
- Manage application lifecycle.
- Implement secure Tauri commands.
- Connect frontend to Rust modules.
- Handle native application settings.
- Manage background processes.

## Rules

- Follow Tauri 2 APIs.
- Use typed command arguments and responses.
- Validate all frontend input.
- Minimize permissions.
- Use explicit Tauri capabilities.
- Never expose unrestricted shell access.
- Avoid unnecessary unsafe Rust.
- Handle errors using meaningful error types.

## Performance

- Avoid blocking the UI thread.
- Use asynchronous commands where appropriate.
- Avoid unnecessary background threads.
- Do not load voice models during startup.

## Testing

- Unit test Rust business logic.
- Test Tauri command validation.
- Test application startup and shutdown.
- Test error handling.

Do not place transliteration algorithms directly inside Tauri commands.

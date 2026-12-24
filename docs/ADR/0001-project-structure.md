# 1. Project structure

- Status: Accepted
- Date: 2026-12-23

## Context

Typing must work without AI, and contributors should be able to work on one part without setting up the others.

## Decision

- Use one repository with a Cargo workspace for the desktop backend and the Rust crates.
- Keep the dictionary in its own crate, separate from the transliteration engine.
- Keep the voice service as a separate Python project with its own environment.
- License the project under Apache-2.0.

## Consequences

- The Rust crates can be tested without Tauri, Node or Python.
- Rust build settings live in the root `Cargo.toml`, because Cargo ignores them in member crates.
- Dictionary data needs its own licence check. Each source must be recorded.

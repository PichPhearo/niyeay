# Contributing

## Requirements

- Rust (stable) with the Visual Studio C++ build tools
- Node.js 22 and npm
- For the voice service only: Python 3.11 or later and [uv](https://docs.astral.sh/uv/)

## Run the desktop app

```powershell
cd apps/desktop
npm ci
npm run tauri dev
```

## Checks

From the repository root:

```powershell
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

The interface, from `apps/desktop`: `npm test` and `npm run build`

The voice service, from `services/voice`: `uv run pytest`

## Khmer language data

- Never invent words, spellings or pronunciation rules.
- Record the source and licence of all data.
- Ask native Khmer speakers to review language changes.

## Larger word list for local testing

The dictionary in this repository is still very small. `crates/dictionary/examples/import_chhunneng.rs` explains how to import a larger list into `data/local/`. Git ignores that folder. Do not publish its contents: the origin of the data is not settled.

Try the engine from the repository root:

```powershell
cargo run --release -p niyeay-transliteration --example try_it -- data/local/chhunneng
```

## Do not commit

- Passwords, tokens or `.env` files
- AI models or voice recordings
- Anything from `data/local/`

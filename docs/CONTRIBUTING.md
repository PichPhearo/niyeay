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

After adding or updating a library, run `python scripts/list_libraries.py` from the repository root. It lists the licenses that the page "About" shows, and stops at a license that nobody has checked yet.

## Khmer language data

- Never invent words, spellings or pronunciation rules.
- Record the source and licence of all data.
- Ask native Khmer speakers to review language changes.
- The Khmer texts of the app are in `apps/desktop/src/language/khmer.ts`. Corrections are welcome there.

## Word list

The words are in `data/dictionary`. [Its guide](../data/dictionary/README.md) explains the files and how to add or correct words.

Try the engine from the repository root:

```powershell
cargo run --release -p niyeay-transliteration --example try_it
```

## Do not commit

- Passwords, tokens or `.env` files
- AI models or voice recordings
- Anything from `data/local/`

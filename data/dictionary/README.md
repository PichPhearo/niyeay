# Dictionary data

Plain text files, saved as UTF-8. Columns are separated by one **tab**, not spaces. Empty lines and lines starting with `#` are ignored.

## `words.tsv`

| Column | Meaning |
|---|---|
| `khmer` | One Khmer word. Each word is listed once. |
| `frequency` | How often the word occurs in its source. Leave empty if unknown. |
| `source` | An identifier from `sources.toml` |
| `status` | `unverified` or `verified` |

## `spellings.tsv`

| Column | Meaning |
|---|---|
| `latin` | How people type the word, using only `a` to `z` |
| `khmer` | A word from `words.tsv` |
| `kind` | `variant` spells out the sound, `shortcut` is a chat abbreviation, `guess` was worked out by a program and is not used in this folder |
| `source` | An identifier from `sources.toml` |
| `status` | `unverified` or `verified` |

One spelling can belong to several words, and one word can have several spellings.

## `rules.tsv`

Letters that people use for each other when they spell the same word, such as `j` for `ch`.

| Column | Meaning |
|---|---|
| `typed` | What the user types, up to 4 letters. Empty if letters are left out. |
| `known` | What the known spelling has instead. Empty if letters are added. |
| `cost` | A number above 0. Higher means the difference is rarer. |
| `source` | An identifier from `sources.toml` |
| `status` | `unverified` or `verified` |

## `pairs.tsv`

How often one word directly follows another in real text.

| Column | Meaning |
|---|---|
| `first` | A word from `words.tsv`. Empty if the second word starts a sentence. |
| `second` | A word from `words.tsv` |
| `count` | A whole number above 0 |
| `source` | An identifier from `sources.toml` |

## `english.txt`

English words that stay as typed, one per line, using only `a` to `z`. Its source is named at the top of the file and in `THIRD_PARTY_NOTICES.md`.

## `sources.toml`

One section per source, with `name`, `license`, `version` and an optional `url`.

## Rules

- Never invent words or spellings.
- Check that a source's licence allows its use here before adding data from it.
- Use `verified` only after two native Khmer speakers have agreed on the entry.

## Use your changes with the imported list

Development builds use the larger list in `data/local/` if it exists. Run the import again, so that it contains your new words. `crates/dictionary/examples/import_chhunneng.rs` explains how. Give it `data/local/guesses.tsv` as well, or the [guessed spellings](../../docs/ADR/0006-guessed-spellings.md) are lost.

## Check your changes

```powershell
cargo test -p niyeay-dictionary
```

Every mistake is reported with its file and line number.

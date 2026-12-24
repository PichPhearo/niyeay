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
| `kind` | `variant` spells out the sound, `shortcut` is a chat abbreviation, `guess` was worked out by a program from the other spellings |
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

## Where the data comes from

Most of it was built from open sources, listed in `sources.toml` with their licences. [ADR 13](../../docs/ADR/0013-publishable-word-list.md) explains which part comes from where.

## Rules

- Never invent words or spellings.
- Check that a source's licence allows its use here before adding data from it.
- Use `verified` only after two native Khmer speakers have agreed on the entry.
- Use the source `niyeay` for entries you write yourself.
- A `guess` can be wrong. If you know how a word is typed, replace its guesses with a `variant`.

## Build the files again

You can simply edit the files. Building them again is only needed for a new version of a source. It keeps the entries with the source `niyeay` and replaces all others, so other corrections made by hand are lost. `crates/dictionary/examples/build_dictionary.rs` explains how.

## Check your changes

```powershell
cargo test -p niyeay-dictionary
```

Every mistake is reported with its file and line number.

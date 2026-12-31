# ADR 21: Releases made on GitHub

Status: accepted

## Context

The setup file was built and signed on the computer of the maintainer. Harmful software on that computer could change the program while it is built, or steal the key and its password. With them, somebody could send a harmful update to every user.

## Decision

- The workflow "Release" on GitHub tests, builds, signs and publishes Niyeay for Windows and the Mac.
- The key and its password are secrets of the environment "release". A job gets them only after the maintainer approved it, and only from the branch `main`. The approval is meant to be given on a phone.
- The jobs that build Niyeay run code of many libraries. They never see the key. A separate job signs the finished file, and another one, without the key, publishes it.
- Before publishing, `scripts/check_signature.py` checks the signature like the updater does.
- The release is locked after publishing. Nobody can change its files.
- There is no copy of the key on a computer that is used every day.

## Consequences

- Stealing files from the computer of the maintainer is not enough for a harmful update.
- It does not help against somebody who controls the GitHub account, for example in a browser that is signed in. They could approve a release, or change these rules. The account needs two-step verification, and nobody may approve a release that they did not start.
- The approval does not prove that the code is good. It has to be looked at before.
- If GitHub does not work, a release can still be made by hand with the copy of the key.

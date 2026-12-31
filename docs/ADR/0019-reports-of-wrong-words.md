# ADR 19: Reports of wrong words

Status: accepted

## Context

When Niyeay writes a word wrong, only the user notices. A correction in "My Words" stays on that computer, so nobody else gets it.

## Decision

- A form in the app asks what the user typed and what it should be. Niyeay adds what it writes for it, its version, and Windows or Mac.
- The user sees the whole message. Only the button "Send" sends it, and nothing else is sent.
- The app sends it to `https://niyeay.pichphearo.dev/api/report`. This small function of the website (`functions/api/report.ts` there) passes it to a Telegram bot, which writes to the maintainer.
- The function accepts nothing but such a report, and does not save it. Only a word that the maintainer accepts is saved, see [ADR 20](0020-corrected-words-for-everybody.md).

## Why not the bot directly

The token of a bot is like a password. Niyeay is open source, and even a hidden token could be taken out of the program. So only the settings of the website have it.

## Why not a group or GitHub

Both need an account and more steps, and everybody could read the reports. Most users would not do that for one word.

## Consequences

- Everything else in Niyeay still works without this function. Without it, the form says that the report could not be sent.
- The message has three lines and the version, always in English. The app and the website must change this form together, and the website must still accept the form of older versions.
- Strangers can send invented reports, because the address is public. The function takes only a few in a minute from one computer. This is not exact, and the reports can be turned off at Cloudflare at any time. A person checks each word before anybody else gets it.
- Nobody can answer the user, because the report has no name.

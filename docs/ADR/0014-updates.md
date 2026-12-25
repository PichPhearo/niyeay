# 14. Updates

- Status: Accepted
- Date: 2026-12-25

## Context

Users who installed Niyeay did not hear about a newer version. They would keep mistakes that were already corrected. Niyeay works offline and must not send what the user types, and an update must never interrupt typing.

## Decision

- Niyeay uses the updater of Tauri. It asks GitHub for `latest.json` of the newest release, 20 seconds after the start and then once a day. The request has no information about the user, but GitHub sees the internet address, as with any web page.
- The user can turn this off on the page "General", and look by hand on the page "About".
- A newer version is only offered. A click on "Update" downloads it, closes Niyeay, installs it and opens Niyeay again. "Later" hides the offer and the arrow on the floating icon until the next check that works.
- Without internet, the daily check fails silently.
- Every update is signed. The app contains the public key and refuses other files. The signature also contains the version, so an old setup file cannot be passed off as a new one.

## Consequences

- The maintainer must keep the private key safe. Without it, installed copies cannot update.
- Copies from before this decision have to be updated by hand once.
- Copies that others build without a public key do not look for updates.
- The daily check is on at first, because most users never open the settings. The README says so.

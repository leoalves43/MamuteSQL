# Spec 008 — Update from inside the app. Status: approved by owner 2026-12-21

## Intent
Move to a new version without visiting GitHub, choosing a package and installing by hand.

## User outcomes
- MamuteSQL says when there is a newer version and what changed.
- One click downloads it, installs it and reopens the app.

## Constraints
- Releases come only from the project's public GitHub releases; the project runs no server of its own.
- A draft release is invisible to installed copies until it is published.
- Nothing is installed without the user asking for it.
- A download is installed only if it was signed by the project.
- The only thing sent out is the request for the latest release: no usage data, no identifiers.

## Acceptance criteria
- AC65: "Help → Check for updates" says either that the app is current, or the new version and its changes.
- AC66: on start the app checks at most once a day and shows a discreet notice when there is a newer version; the check can be turned off; being offline shows nothing and delays nothing.
- AC67: "Update" shows download progress, installs and reopens the app. Connections, passwords and preferences are kept.
- AC68: with unsaved changes, the app asks before closing to install (AC64).
- AC69: a download that is missing, incomplete or badly signed installs nothing, says why, and leaves the current version working.
- AC70: where the app cannot replace itself (Linux packages installed by the system: deb, rpm, Arch) the notice offers the link to the release instead.

## Out of scope
Silent or forced updates, beta channel, going back to an older version, Windows code signing (SmartScreen).

## Consequences for releasing
- Whoever has 1.1.0 installs the first version with the updater by hand, once.
- The signing key must be kept safe: if it is lost, installed copies stop accepting updates.

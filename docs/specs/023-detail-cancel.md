# 023 — Detail panel cancels what it no longer needs. Approved by the owner 2026-12-23.

## Intent
Moving through rows must not leave old counts and searches running on the server.

## Acceptance criteria
- Selecting another row or detail tab cancels, on the server, the panel's queries still running for the previous one.
- Closing the panel or the table window cancels them too; a closed panel runs nothing.
- A cancelled query shows no error.
- Queries of the grid, editor tabs and other windows are never cancelled by it.

## Out of scope
Cancelling in other windows (ER diagram, compare, monitor).

# Spec 019 — SQL monitor. Status: DRAFT, waiting for owner approval

## Intent
A window that shows, as it happens, every SQL command MamuteSQL sends to the server, so the owner can see what the app is doing, how long it took and what failed, and reuse the text. It is about what this app ran, not about other clients (the instance window already covers those).

## Acceptance criteria
- AC150: "SQL monitor" in the Tools menu opens a window listing the commands in the order sent: time, connection (server and database), kind (editor, grid, navigator, script, import, copy…), duration, rows and the SQL text, cut to one line with the full text one click away.
- AC151: new commands appear live; the list keeps following the newest unless the owner scrolls up, and has Pause and Clear.
- AC152: a failed command is marked and shows the server's message; slow commands (over 1 second) are marked.
- AC153: filter by text, by connection, by kind, and "only errors"; the filter never loses commands, it only hides them.
- AC154: copy a command, copy all shown, and "open in editor" which puts the text in a new editor tab on the same connection (never runs it).
- AC155: monitoring is off until the window is opened first; after that it keeps the last 1000 commands in memory only, nothing is written to disk.
- AC156: passwords and values typed in the connection or password dialogs never appear; values inside the SQL text of commands the owner wrote are shown as written.
- AC157: monitoring never changes what is sent to the server and never slows a command noticeably; if the window is closed, recording stops and the list is dropped.

## Out of scope
Commands from other applications; saving the log to a file; charts and statistics; replaying commands; recording while the window has never been opened.

# DESIGN.md — MamuteSQL design tokens (single source of truth for UI)

Principles: minimalist, pure black (not grey), SQL editor fills the window, dense but calm.

## Color tokens
| token | value | use |
|---|---|---|
| bg.base | #000000 | window, editor background |
| bg.raised | #0A0A0A | sidebar, tab bar, dialogs |
| bg.hover | #141414 | hover/selected rows |
| border.subtle | #1A1A1A | dividers |
| text.primary | #E6E6E6 | body text |
| text.muted | #8A8A8A | secondary text |
| accent.primary | #00A859 | focus, primary button (Brazil green) |
| env.prod | #E5484D | production connection marker |
| env.staging | #F5A524 | staging marker |
| env.dev | #30A46C | development marker |
| danger | #E5484D | destructive confirmations |

## Editor syntax (DataGrip/Darcula-like)
keyword #CC7832 · string #6A8759 · number #6897BB · comment #808080 · function #FFC66D · identifier #E6E6E6 · operator #A9B7C6

## Typography
ui.font: system-ui, sans-serif · code.font: "JetBrains Mono", monospace · size.base 13px · size.code 13px · line.code 1.5

## Shape and spacing
space scale: 4, 8, 12, 16, 24 px · radius.sm 4px · radius.md 6px · borders 1px · no shadows (flat).

Rule: no hex/px/font outside this file. Change a token here first, then in code.

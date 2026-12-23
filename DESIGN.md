# DESIGN.md — MamuteSQL design tokens (single source of truth for UI)

Visual identity: own palette, light + dark.
Redesign of 2026-12-15; the previous pure-black look is kept at git tag `visual-v1-backup`.
Principles: calm, dense, SQL editor fills the window, readable in both themes (text contrast ≥ 4.5:1).

## Theme
Light and dark. With no choice the system theme applies; `data-theme="light|dark"` on `<html>` forces one
(menu: settings → Theme; stored in localStorage `mamutesql.theme`). `color-scheme` is set per theme so native
controls (dropdown lists, scrollbars) follow it.

## Color tokens (light / dark)
| token | light | dark | use |
|---|---|---|---|
| --cor-pagina | #f3f5fa | #0b0f17 | window, editor background |
| --cor-superficie | #ffffff | #131a26 | sidebar, tab bar, dialogs, menus |
| --cor-superficie-secundaria | #eef1f7 | #1c2433 | hover / selected rows |
| --cor-texto | #0b0b0b | #ffffff | body text |
| --cor-texto-secundario | #4b5163 | #c5cad6 | secondary text |
| --cor-texto-suave | #61687a | #98a0b3 | muted text, hints |
| --cor-borda | #0b0b0b1a | #ffffff1a | dividers |
| --cor-controle | #7a8194 | #6b7794 | control outlines |
| --cor-destaque | #2a78d6 | #3987e5 | focus ring, selection |
| --cor-destaque-fundo | #2a78d61a | #3987e529 | active item background |
| --cor-link | #1c5cab | #86b6ef | links |
| --cor-acao / hover | #1f66b8 / #1c5cab | same | primary button |
| --cor-sobre-acao | #ffffff | #ffffff | text on primary button |
| --cor-sucesso | #087a08 | #3fbf3f | success, dev marker |
| --cor-atencao | #a04a22 | #ec835a | warning, staging marker |
| --cor-erro | #b42f2f | #f07878 | danger, prod marker |
| --gradiente-marca | #2a78d6 → #4a3aa7 | #3987e5 → #9085e9 | brand line / logo |
| --sombra | soft | soft | menus and dialogs |
| --sobreposicao | #0b0f1799 | #0b0f17b3 | dialog backdrop |

Old names (`--bg-base`, `--text-primary`, `--accent-primary`, `--danger`, `--env-*`…) remain as aliases in app.css.

## Editor syntax (from the same palette)
keyword --cor-atencao · string --cor-sucesso · number --cor-link · comment --cor-texto-suave ·
function #4a3aa7 light / #9085e9 dark (brand gradient end) · operator --cor-texto-secundario

## Typography
ui.font system-ui · code.font "JetBrains Mono", monospace · size.base 0.875rem · size.small 0.8125rem · line.code 1.5

## Shape and spacing
space 4, 8, 12, 16, 24 px · radius 0.375rem (controls) / 0.5rem (panels, dialogs) · borders 1px · focus ring 2px ·
shadow only on floating layers (menus, dialogs).

Rule: no hex/px/font outside this file and app.css. Change a token here first, then in code.

Compact button (`button.compact`: space 4/12, size.small): secondary actions in a panel's own bar, such as Export and Clear filters above the grid.

Cell editing: an edited, unsaved cell takes --cor-destaque-fundo with a 1px --cor-acao inner border.

Row changes: the row number selects the row (--cor-destaque-fundo on the row, number in --cor-destaque). A new row has "+" in --cor-sucesso as its number, and untouched cells read "default" in muted italic. A row marked for deletion has its number in --cor-erro and its cells struck through, muted. New row / Duplicate / Delete are compact buttons in the grid bar.

Query status bar: bottom of the query tab, size.small muted, 1px top border. Running: a 1em spinner ring (--cor-destaque) with the elapsed time, repeated centred in the results area; with reduced motion the ring stays still. Statements without rows show the affected count centred there.

Object menu: right-click (or "⋯") on a sidebar object; Drop sits last, after a separator, in --cor-erro. The change dialog previews the SQL in the code font before its confirm button.

Updates: a newer version shows as a compact --cor-destaque button at the right of the menu bar; the dialog has the release notes and a progress bar in --cor-acao.

Triggers sub-tab: compact buttons above the list; the selected row in --cor-destaque-fundo, its statement below in the code font; every change confirms in a dialog that shows the SQL.

Table window: a header with the table name and flat sub-tabs; the selected one has a 2px --accent-primary underline.

Grid filtering: condition box above the grid (code font); funnel icon on each header, filled with --cor-acao when that column is filtered; funnel list is a floating menu. Editor caret is --cor-texto.
Backup and restore: opened from the database or schema menu (right-click or "⋯") and from Tools; one dialog shell with the program output in the code font, success in --cor-sucesso, the confirm button in --cor-erro when data can be destroyed.
Sidebar: its right border is a 4px handle (--cor-destaque on hover and focus); 200px to half the window, 280px by default, double-click restores it.
Selectable table row (Fields tab): --bg-hover with a 2px --cor-destaque bar on the left.
Compare schemas: opened from Tools (or "⋯" of a schema); two pickers (source, target) then a list grouped by kind with a checkbox per difference; "Only in target" rows and their "Removes from the target" mark are in --danger and start unticked; definitions open side by side in the code font on --bg-hover.
ER diagram: opened from a schema's menu; table boxes on --bg-raised with a --border-subtle outline and a --bg-hover header, tables of other schemas dashed; PK in --cor-atencao, FK in --cor-destaque; foreign key lines and arrowheads in --cor-controle; the drawing area is --bg-base.

Copy tables: opened from "⋯" of a schema; target pickers, a list with a checkbox and an editable copy name per ticked table (existing names get a --danger note), three option checkboxes, then Review shows row counts and the SQL in a read-only code-font box on --bg-base. Each card has the editable name of its source. One query of the tree shows at a time (main, union part, subquery) with a breadcrumb row on top; warnings in --cor-atencao beside their line. Production adds a typed-name field; running shows a native progress bar with Cancel.

Master-detail: the "Details" toggle sits in the data toolbar (only when another table points at this one). The panel under the grid is separated by a 5px --border-subtle bar that is dragged to resize; tabs reuse the table window's sub-tab style (2px --accent-primary underline) with the row count in --text-muted; parents are compact buttons under the tabs.

SQL monitor: opened from Tools; filter row (find box, connection, kind, only errors) over a row of Pause / Clear / Copy shown; the list is code font, one line per command (time, kind, duration, rows, SQL); failed commands have a 3px --danger left border, slow ones show their time in --danger; a click expands the full text on --bg-hover with Copy and Open in editor.

Query builder: opened from a schema's menu; table list on the left, column cards, joins and conditions in rows with fields at their natural width, the SQL in a read-only code-font box on --bg-base.

Server configuration: opened from Tools; two tabs (settings list with the chosen one on the right; pg_hba.conf in a code-font text area). Restart-needed notes in --cor-atencao; changes show their SQL before the primary button.

Result grid columns: 180px by default; a space.2 grip on the right edge of each header (col-resize, --cor-destaque on hover) drags the width, double click fits it. Right click opens the menu: fit this column, fit all.

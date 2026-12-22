# Shipyard vault format

## Project note

`<Project>/<Project>.md`. The folder and the note share a name.

```markdown
---
shipyard: project
domain: electrical         # general, software, frontend, backend, electrical, mechanical, embedded, data
color: '5'                 # '1'–'6' (red, orange, yellow, green, cyan, purple) or '#rrggbb'
icon: circuit-board        # a Lucide icon name
github: owner/repo         # optional
code: /abs/path/to/code    # optional, a code folder on the user's computer
links:                     # optional
  - title: Spec
    url: https://docs.google.com/document/d/…/edit
---

One or two paragraphs describing the project.
```

Projects can sit inside other folders and other projects; a file belongs to
the deepest project folder that contains it.

## Board

Any `.md` file whose front matter has `kanban-plugin: board`. The format is
the Obsidian Kanban plugin's, so the same file is a board in Obsidian.

```markdown
---

kanban-plugin: board

---

## To do

- [ ] Fix login bug #bug @{2026-12-10} ^k3x9
	- [ ] Reproduce on Safari
	- [x] Check logs

	Seen on two accounts since Tuesday.
- [ ] Write release notes [[Release notes]]


## Done

**Complete**
- [x] Ship the spec




%% kanban:settings
```
{"kanban-plugin":"board"}
```
%%
```

- `## Heading` starts a column. Column order is file order.
- `**Complete**` on the line after the heading marks a column whose cards count
  as done (the app ticks cards moved into it).
- A task is `- [ ] ` or `- [x] ` at the start of a line, then its text.
- Lines indented with a tab under a task belong to it: `- [ ]` lines are
  subtasks, anything else is the task's short notes. A blank line inside the
  notes is fine if more indented lines follow.
- Everything from a line `***` on is the archive; leave it alone.
- The `%% kanban:settings` block must stay last.

### Task line

```
<title words> #tag #area/sub @{2026-12-10} @@{14:30} [[Own note]] owner/repo#12 ^blockid
```

| Part | Meaning |
|---|---|
| `#tag` | tag (letters, digits, `_`, `-`, `/`; not only digits, so `#12` is an issue) |
| `@{YYYY-MM-DD}` | due date. `📅 YYYY-MM-DD` and `due:: YYYY-MM-DD` are also read |
| `@@{HH:mm}` | time on the due date |
| `[[Note]]` at the end | the task's own note, for notes too long for the card |
| `#12`, `owner/repo#12`, GitHub URLs | linked issues and pull requests (`#12` uses the project's `github`) |
| `^id` | block id, always last; canvases point to it. Never change or remove it |

## Canvas

`.canvas` files use JSON Canvas 1.0 (https://jsoncanvas.org), tab indented.

```json
{
	"nodes": [
		{"id": "a1b2c3d4e5f60718", "type": "text", "text": "## Goal\nShip by January", "x": 0, "y": 0, "width": 280, "height": 120},
		{"id": "b2c3d4e5f6071829", "type": "file", "file": "Website/Board.md", "subpath": "#^k3x9", "x": 340, "y": 0, "width": 280, "height": 100},
		{"id": "c3d4e5f607182930", "type": "file", "file": "Website/Content plan.md", "x": 0, "y": 200, "width": 320, "height": 260},
		{"id": "d4e5f60718293041", "type": "link", "url": "https://github.com/acme/web", "x": 340, "y": 200, "width": 280, "height": 100},
		{"id": "e5f6071829304152", "type": "group", "label": "Launch", "x": -40, "y": -60, "width": 720, "height": 560, "color": "5"}
	],
	"edges": [
		{"id": "f607182930415263", "fromNode": "a1b2c3d4e5f60718", "fromSide": "right", "toNode": "b2c3d4e5f6071829", "toSide": "left", "toEnd": "arrow", "label": "needs"}
	]
}
```

- Ids: 16 lowercase hex characters, unique within the file.
- `file` paths are relative to the vault root. A task on a canvas is a file
  node with `subpath: "#^<block id>"` pointing at its board; add the `^id` to
  the task line first if it has none.
- Colours: `"1"`–`"6"` or `"#rrggbb"`. Sides: `top`, `right`, `bottom`, `left`.
- Groups contain the nodes that lie fully inside them.
- Keep fields you don't recognise.

## Excalidraw diagram

`<Project>/Diagrams/<Name>.excalidraw.md`, in the Obsidian Excalidraw plugin's
format: front matter `excalidraw-plugin: parsed`, a `## Text Elements`
section listing every label as `Label ^elementId`, then the scene JSON in a
`## Drawing` block (```` ```json ```` or ```` ```compressed-json ```` holding
LZ-string base64). Prefer the `diagram_*` MCP tools: they bind arrows to
shapes, group icons and keep the text section in step. Shipyard icons are a
group whose transparent hit box has `customData.shipyardIcon` (the icon id)
and whose caption has `customData.shipyardLabel`.

## Permission levels

A fenced block with the language `shipyard-permissions` renders as nested
rings. One level per line, innermost (least access) first; each level lists
only what it adds; `- item` lines add to the level above; `(colour)` after a
name sets its colour; `order: outside-in` reverses the order.

```
title: Who can do what
viewer: see projects, see boards
user (blue): create and edit tasks
- comment
admin: manage members
```

## Threads and decisions

- Thread notes (`Shipyard/Threads/<Project>/<slug>.md`): front matter
  `shipyard: thread`, `agent`, `status` (`waiting-user`, `agent-working`,
  `resolved`, `error`), and either `canvas` + `node` (a card on a map) or
  `about` (a task `Board.md#^id`, a note path or a URL). Messages are
  `> [!you]` and `> [!agent]` callouts; the user writes below the last one.
- Decisions (`<Project>/Decisions/<slug>.md`): front matter
  `shipyard: decision`, then Context, Options considered, Decision, Rationale,
  Consequences.
- Older vaults may use `agent-canvas:` instead of `shipyard:`; read both.

## New project template

Shipyard's “New project” command makes these four files:

`<Name>/<Name>.md`:

```markdown
---
shipyard: project
domain: software
color: '5'
icon: code-2
links: []
---
# <Name>

## Goal
```

`<Name>/Board.md`: the board example above with the domain's columns (the
last marked `**Complete**`).

`<Name>/Map.canvas`: the project note and the board as file cards.

`<Name>/Diagrams/<Starter>.excalidraw.md`: a first diagram for the domain
(only when the Excalidraw plugin is on).

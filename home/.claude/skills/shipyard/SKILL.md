---
name: shipyard
description: Read and edit Shipyard projects, Kanban boards, tasks, maps (Obsidian canvases), Excalidraw diagrams and notes in an Obsidian vault. Use when the user asks to look at, plan, create, update, move, triage, draw or report on their Shipyard projects, boards, tasks or diagrams, e.g. "what's overdue", "add these tasks to the Website board", "move X to Done", "put the plan on the map", "draw the power tree", "write up the status of project Y".
---

# Shipyard

Shipyard is an Obsidian plugin. Everything it shows is a plain file in the
vault; there is no database.

```
<vault>/
  <Projects folder>/<Project>/
    <Project>.md          the project (front matter: shipyard: project, domain, color, icon, github, code)
    Board.md              columns and tasks (Obsidian Kanban format)
    Map.canvas            the project map (JSON Canvas)
    Diagrams/*.excalidraw.md   Excalidraw drawings
    Notes/, Decisions/, Docs/  notes, decision records, imported Google Docs
  Shipyard/Threads/…      conversations with agents
```

## Use the MCP tools when Obsidian is open

When the `shipyard` MCP server is available (Obsidian running with the plugin),
use its tools instead of editing files: they change open canvases and
drawings without clobbering the user's edits. Call `canvas_guide` first (pass
`project` for domain advice). Main tools:

- `project_list`, `project_read`, `board_read`, `tasks_due`
- `task_add` (with `canvas` to also place it on the map), `task_update`
- `canvas_read`, `canvas_add`, `canvas_update`, `canvas_add_plan`, `canvas_focus`
- `diagram_icons`, `diagram_create`, `diagram_read`, `diagram_add` — Excalidraw
  diagrams with domain icons (resistor, mosfet, gear, bearing, database,
  queue, browser, …), colours and labelled arrows
- `permissions_diagram` — roles that contain each other as nested rings
  (see the permission-levels skill)
- `note_write`, `decision_record`, `thread_reply`

## Editing files directly

Read `references/format.md` before writing anything: it has the exact syntax
for boards, task lines, canvases, diagrams and threads.

1. Read the whole file first; change only the lines you mean to.
2. Keep the board's front matter, `**Complete**` markers, the `***` archive
   section and the `%% kanban:settings %%` block exactly as they are.
3. Moving a task = cutting its line **and its indented lines** and pasting
   them under another heading. Moving into a `**Complete**` column ticks it.
4. Never remove a trailing `^block-id` from a task: maps point at it.
5. Write files whole and keep UTF-8 with `\n` line endings.
6. Prefer `diagram_create`/`diagram_add` over hand-writing Excalidraw JSON.

## Finding things without the tools

- Projects: `grep -rl --include='*.md' '^shipyard: project' <vault>`.
- Boards: `.md` files whose front matter contains `kanban-plugin:`.
- Tasks: checklist lines under a `## Column` heading in a board. Dates are
  `@{YYYY-MM-DD}` (also `📅 YYYY-MM-DD`). Overdue = date before today, unticked
  and not in a `**Complete**` column. Dated checklist lines in other notes
  also count.
- Skip `.obsidian/`, `.trash/` and `.git/`.

## Reporting

Read the project note, its boards (counts per column, overdue and upcoming
dates), the map's text cards and decision records. Name tasks by their title
without `#tags`, `@{dates}` and `^ids`. Use the domain's units and words
(volts and tolerances for electrical, loads for mechanical, endpoints for
backend).

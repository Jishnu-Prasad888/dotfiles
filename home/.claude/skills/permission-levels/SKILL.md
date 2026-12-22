---
name: permission-levels
description: Draw and check permission levels (roles where each level can do everything the one inside it can, like viewer ⊂ user ⊂ admin) as nested rings, an Excalidraw drawing, an SVG or a who-can-do-what table. Use when the user asks to show, document, design, compare or audit roles, permission levels, access tiers or RBAC, or to find the roles in a codebase and draw them.
---

# Permission levels

A permission-levels picture is a set of nested rings: the innermost ring is
the level with the least access, and every ring around it can do everything
inside it plus its own permissions.

```
admin  ── manage members, change billing
  user  ── create and edit tasks, comment
    viewer  ── see projects, see boards
```

## 1. Work out the levels

- If the user gave them, use them as written.
- If they live in code, find them before drawing. Look for role enums and
  constants (`Role`, `UserRole`, `ADMIN`, `is_staff`), authorization
  middleware and decorators (`requireRole`, `@PreAuthorize`,
  `permission_required`, `can?`, `authorize`), policy files (Pundit, CASL,
  OPA/Rego, Casbin), database row-level security, and cloud IAM roles. Note
  the file and line each permission comes from.
- Write each permission as a short verb phrase from the user's point of view
  ("delete projects", not "DELETE /api/projects/:id").
- Give each level **only what it adds**. A level inherits everything inside it.

## 2. Check that they really nest

Rings only tell the truth when every outer level can do everything the inner
ones can. Check:

- Is any inner permission missing from an outer level (for example, admins
  cannot comment)? Then the roles do **not** nest.
- Are two roles side by side rather than one inside the other (billing
  manager vs. support agent)? They do not nest either.

When they don't nest, say so plainly, draw only the part that nests (or
none), and give a who-can-do-what table for the rest. Never hide a gap to
make the picture neat. Also point out permissions that the code grants but
nobody documented, and documented ones the code never enforces.

## 3. Draw it

Spec format, innermost level first (`order: outside-in` reverses it):

```
title: Who can do what
viewer: see projects, see boards
user (blue): create and edit tasks
- comment
admin: manage members, delete projects
```

Optional colours: green, blue, purple, orange, red, cyan, yellow, black or `#hex`.

**In Obsidian with the Shipyard plugin**: if the `shipyard` MCP tools are
available, call `permissions_diagram` with `levels` (innermost first), a
`title`, and `project`, `note` or `canvas` to place it. Without the tools,
write the spec into the note as a fenced block with the language
`shipyard-permissions`; Shipyard renders it as clickable rings with a table
view and a "Draw in Excalidraw" button.

**Anywhere else**: run the bundled script with Node 18 or later. It needs no
packages:

```bash
node <this skill folder>/scripts/permission_rings.mjs roles.txt --out roles.svg
node <this skill folder>/scripts/permission_rings.mjs roles.txt --out roles.excalidraw       # excalidraw.com, VS Code
node <this skill folder>/scripts/permission_rings.mjs roles.txt --out "Roles.excalidraw.md"  # Obsidian Excalidraw
node <this skill folder>/scripts/permission_rings.mjs roles.txt --format table               # Markdown table
```

The input can be a spec file, a Markdown note containing a
`shipyard-permissions` block, JSON (`{"title", "levels": [{"name",
"permissions", "color"}]}`), or `-` for stdin. Warnings (duplicate
permissions, empty levels) go to stderr; pass them on to the user.

`examples/roles.txt` and `examples/roles.svg` show an input and its result.

## 4. Report

Show or link the picture, then add the table (`--format table`) so the
levels can be read without the image. List anything that did not nest, any
permission found in code but not in the levels (and the reverse), with file
references.

---
name: isometric-diagram
description: Draw polished isometric diagrams of layered systems, as an exploded stack of thick labelled slabs with a short description beside each one. Use when the user asks for an isometric, 3D, exploded or layered diagram, or wants to show an architecture, tech stack, OS, network, pipeline or "what sits on top of what" in a blog post, page, README or slide. Outputs a React component or a standalone SVG.
---

# Isometric diagram

The style: thick slabs in true isometric, floating one above another. Each
slab has its name on the front face and small raised tiles along its front
edge. A thin line joins it to a short description on the right. Colours are
flat and mid-light with dark text, on a plain background.

## 1. Decide whether it fits

It fits things that **sit on each other** or **pass something down**: 3 to 7
layers, each with one job. It doesn't fit quantities (use a chart), graphs
with many cross-links (use boxes and arrows), or long message exchanges (use
a sequence diagram). If it doesn't fit, say so and draw the form that does.

## 2. Write the content first

For every layer, bottom to top:

| Field | Rule |
|---|---|
| `name` | 1 to 2 words, about 20 characters at most; it must fit on the front face |
| `what` | What the layer does, in plain words, about 36 characters so it stays on one line |
| `detail` | Real names, ids or numbers, about 32 characters |
| `parts` | What's inside the layer: up to 5 tiles, about 8 characters each |
| `options` | *Instead of* parts: up to 4 alternatives for the layer, each with its own colour |

Take facts from the code, the docs or the user. Never invent a number, id or
component to fill a tile; use fewer tiles. If layers overlap in reality, say
so in the caption.

## 3. Give colour one meaning

Pick one and keep it: who makes the layer, who runs it, or what kind it is.

- Layers that share an owner share a colour. One maker for everything means
  one colour for everything, and that contrast is often the point.
- Keep one strong colour (orange) for the layer the text is about.
- `grey` is for hardware or ground, `paper` for whatever sits on top.
- Options in a layer get clearly different colours, and the same colour is
  used for the tile and for the swatch beside the name. Reuse an option
  colour in another layer only when the two belong together.
- With a single option, use one wide tile. The React version can put a
  `logo` on it. Draw logos accurately, or leave them out.
- Colour never works alone: everything is also named in text.

## 4. Draw it

**React and TypeScript project.** If the project already has an `IsoStack`
component, use that. Otherwise copy `assets/IsoStack.tsx` and
`assets/iso-stack.css` into its components folder. `fill-*` classes passed to
`Tile` are Tailwind; without Tailwind, use plain CSS classes. Dark mode
follows `html.dark`; change that selector if the project does it differently.

```tsx
<IsoStack
  label="One sentence for screen readers"
  bracket={{ from: 1, to: 2, text: "chosen by the distribution" }}
  layers={[ // bottom to top
    { name: "Hardware", rgb: TONES.grey, parts: ["CPU", "GPU"], what: "The machine itself." },
    { name: "Kernel", rgb: TONES.orange, parts: ["memory", "files"], what: "Shares the hardware." },
    { name: "Desktop", rgb: TONES.purple, what: "What you see and click.",
      options: [{ name: "GNOME", rgb: [86, 204, 190] }, { name: "KDE Plasma", short: "Plasma", rgb: [255, 134, 124] }] },
  ]}
  flows={[{ x: 8, from: 2, to: 1 }]}
/>
```

- `draw: (z) => …` replaces the tiles with a small scene made from `Box` and
  `Tile`, such as a window or a chip. Use it on one or two layers, usually
  the top and bottom. Draw back to front: smaller x + y first.
- `span: { x, w }` makes a slab narrower. Two spans at different heights show
  parallel paths.
- `idle` gives a dashed outline to something present but unused.

**Anything else** (README, slides, plain HTML): write a JSON spec and run

```
node ~/.claude/skills/isometric-diagram/scripts/iso_stack.mjs spec.json out.svg [--dark]
```

See `examples/web-app.json`. The fields are the same, but colours are names or
`#rrggbb` in `color`, and there is no `draw` or `logo`. For a README, make a light and
a dark file and switch between them with `<picture>`.

## 5. Geometry to keep

- True isometric: `screen = ((x − y)·cos30°, (x + y)/2 − z)`. No perspective.
- Light from the top left: top 100%, front 78%, side 60% of the same colour.
- Slab 250 × 170 × 24, 80 apart. Under 72 apart, slabs hide the tiles below.
- Tiles go on the front strip only, since the slab above covers the rest.
- Labels lie on the faces; descriptions are flat text, never skewed.
- Flow arrows go at the left corner (`x: 8`), where they never cross a tile's
  text. The right corner (`x: 250`) only works with one or two short tiles.
  Skip arrows when the order is already obvious.
- No gradients, glows, drop shadows on tiles, or numbered badges.

## 6. Look at it before calling it done

Render it and view the image in light mode, dark mode and at about 375 px
wide. Check that:

- no description wraps into the next layer's, and no text is cut off
- arrows and leader lines don't cross any words
- tile text is readable; on phones the list below must repeat what matters
- the caption says what was simplified

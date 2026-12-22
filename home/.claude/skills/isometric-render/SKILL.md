---
name: isometric-render
description: Make detailed, realistic isometric 3D pictures of real objects (laptops, servers, circuit boards, keyboards, containers, cables, app windows) by modelling them in Blender from Python and rendering them with a transparent background. Use for blog covers, hero images, feature or section illustrations, or when the user asks for realistic, 3D or detailed isometric art, or says flat isometric drawings look plain. For a labelled diagram of layers in a system, use isometric-diagram instead.
---

# Isometric render

Small product-style 3D scenes: rounded edges, real materials, soft shadows,
true isometric camera. The output is WebP with a transparent background, so
one file works on any colour and in light and dark mode.

It is for **pictures of things**. If the reader has to read labels to learn a
structure, make a diagram. If the art must scale or animate, draw SVG.

## 1. Choose the scene

One picture, one idea. For each one write down:

- **The object** the subject is really about, something people recognise: a
  Raspberry Pi, a token jar, a clipboard. Not generic boxes with labels.
- **The twist** that tells this story: one key pulled off, one card refused,
  one commit in the air.
- **Real details** from the source: the actual hash, port count, button text,
  board model. Read the post or the code first. Don't invent claims, and
  don't imitate a real company's logo; make a neutral one.

For a set, give every scene a different object and silhouette.

## 2. Set up

```bash
PY=$(~/.claude/skills/isometric-render/scripts/setup.sh)
```

The first run downloads Blender's Python module (about 400 MB, 1.5 GB
unpacked) into `~/.cache/isometric-render`, so tell the user. It never
becomes a dependency of their project. It needs `uv` and `fc-match`, and uses
the GPU if there is one; on a CPU, renders take minutes instead of seconds.

## 3. Model

Write a `scenes.py`. Each function with a docstring is a scene. Import from
`kit`; `render.py` makes it importable.

```python
from kit import box, cyl, decal, canvas, font, group, metal, plastic, text, mat

def token_card():
    """A request that was let through."""
    box(0, 0, 0, 9, 1.5, 0.7, plastic("#2b323d"), r=0.5, bevel=0.12)
    box(0.4, 0.5, 0.6, 8.2, 0.4, 5.6, plastic("#fbfbfc"), bevel=0.14)
    text("200 OK", 4.5, 0.48, 3.4, 1.5, mat("#1c2430"), "front", align="CENTER", weight="Bold")
```

**Axes:** +x runs down-right on screen, +y up-right, +z up. The visible faces
are the top, the **front (-y)** and the **right (+x)**. Text and screens go on
the front or the top. One unit is about a centimetre, but only proportions
matter, because the camera fits itself to the scene.

| In `kit.py` | For |
|---|---|
| `box(x,y,z, w,d,h, m, r, bevel, taper)` | Slabs, cases, keys. `r` rounds corners seen from above |
| `cyl`, `lathe`, `ball`, `prism`, `tube` | Round parts, jars, nodes, outlines, cables and pipes |
| `text`, `decal` | Lettering, and any PIL image on a `"top"`, `"front"` or `"right"` face |
| `canvas`, `font`, `gradient`, `landscape` | Drawing screens, forms and photos for `decal` |
| `plastic`, `metal`, `glass`, `led`, `mat`, `GOLD` | Materials |
| `group(loc, rot, scale)` | Move or tilt several parts together |

`examples/scenes.py` has 14 finished scenes. Read the ones close to what you
need and copy their parts: `laptop`, `pi_board`, `server_unit`, `container`,
`cursor`, plus a phone, network plug, keyboard, coins, clipboard and browser
windows inside the scenes.

**Detail is what makes it look real.** Give every object three sizes of it:
the body, its parts (ports, keys, handles, vents), and the small stuff (LEDs,
screws, contacts, seams, tiny components). Repeat small parts in loops. Look
up real proportions. Put believable content on every screen.

## 4. Compose

- Stepping along +x alone makes a long diagonal that leaves the frame half
  empty. To stand things **side by side**, move them by the same amount in +x
  and +y. For height, stack or lift.
- Something in front (+x, -y) or higher up covers what is behind it. Leave
  room, or lifted parts will hide labels.
- Leave a gap between exploded layers of at least a third of their depth.
- Nothing floats by accident: give it a stand, a cable, or an obvious lift
  with its shadow below.
- Two or three strong colours, with dark grey, white and metal for the rest.
  Make the piece that carries the story the brightest.

## 5. Draft, look, fix

```bash
$PY ~/.claude/skills/isometric-render/scripts/render.py scenes.py --draft --sheet sheet.png
```

Drafts take seconds on a GPU. **Open the sheet and really look**; expect two or three
rounds. Check for:

- labels that are covered, too small or running off their face
- parts that float, cut through each other, or line up so they merge
- empty corners, or one scene looking much smaller than the others
- white objects losing their edges, and colours looking washed out

Name scenes after the file to draft only some: `render.py scenes.py jar card --draft`.

## 6. Final render and use

```bash
$PY ~/.claude/skills/isometric-render/scripts/render.py scenes.py --out public/images/covers
```

This writes `name-1280.webp` and `name-640.webp` (4:3, about 150 KB and
50 KB). Put them on a tinted panel; the shadow is part of the picture:

```html
<div style="background: color-mix(in srgb, #7dc4f5 42%, #fff)">
  <img src="/images/covers/jar-640.webp" srcset="/images/covers/jar-640.webp 640w, /images/covers/jar-1280.webp 1280w"
       sizes="(min-width: 1024px) 360px, 100vw" width="1280" height="960" alt="" loading="lazy">
</div>
```

In dark mode mix the tint into the dark page colour instead (about 26%). Use
`alt=""` only when the picture is decoration next to a title. Look at the
real page in light, dark and phone width before calling it done.

Save `scenes.py` in the project if the user will want more in the same style,
and tell them where it is.

## Worth knowing

- `kit.py` uses the Standard view transform on purpose. AgX and Filmic fade
  lit colours towards white.
- No strong light from behind (-x, +y): it mirrors off every top face into
  the camera and greys it.
- Lettering uses Inter if it is installed, else the closest font. Change
  `SANS_FAMILY` in `kit.py` to match the site.
- `import bpy` has to come before `bmesh` and `mathutils`.
- A "HIPEW initialization failed" warning is harmless.

"""Render the scenes in a Python file as transparent isometric pictures.

    python render.py scenes.py [scene ...] --out DIR [--draft] [--sheet sheet.png] [--reuse] [--jobs 3]

A scene is a function with a docstring; `my_scene` is written to DIR as my-scene-1280.webp and my-scene-640.webp.
--draft   quick, grainy renders for checking the composition; writes no web images
--sheet   put this run's pictures side by side on a tinted background, to look at them in one go
--reuse   redo the web images and the sheet from the last renders
"""
import argparse
import importlib.util
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import kit  # noqa: E402
import numpy as np  # noqa: E402
from PIL import Image  # noqa: E402


def load(path):
    spec = importlib.util.spec_from_file_location("scenes", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    parts = getattr(module, "PARTS", ())
    return {name.replace("_", "-"): fn for name, fn in vars(module).items()
            if callable(fn) and getattr(fn, "__module__", "") == "scenes" and fn.__doc__ and name not in parts}


def fade_shadow(image, reach=0.2):
    """Fade the ground shadow out before the edge of the picture, so it never shows the frame.

    A shadow is black and see-through; anything with colour or full opacity is the object, and is kept.
    """
    px = np.asarray(image.convert("RGBA")).astype(float)
    h, w = px.shape[:2]
    x = np.minimum(np.arange(w), np.arange(w)[::-1]) / (reach * w)
    y = np.minimum(np.arange(h), np.arange(h)[::-1]) / (reach * h)
    t = np.clip(x, 0, 1)[None, :] * np.clip(y, 0, 1)[:, None]
    fade = t * t * (3 - 2 * t)
    solid = np.maximum(np.clip(px[..., :3].max(axis=2) / 30, 0, 1), px[..., 3] >= 250)
    px[..., 3] *= fade + (1 - fade) * solid
    return Image.fromarray(px.round().astype(np.uint8), "RGBA")


def sheet(names, path):
    cols = 1 if len(names) == 1 else 2
    w, h = (1280, 960) if cols == 1 else (900, 675)
    out = Image.new("RGB", (w * cols, h * -(-len(names) // cols)), "#cfe4f5")
    for i, name in enumerate(names):
        picture = fade_shadow(Image.open(kit.TMP / f"{name}.png")).resize((w, h), Image.LANCZOS)
        out.paste(picture, (i % cols * w, i // cols * h), picture)
    out.save(path)


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("scenes")
    ap.add_argument("names", nargs="*")
    ap.add_argument("--out", type=Path)
    ap.add_argument("--sheet")
    ap.add_argument("--draft", action="store_true")
    ap.add_argument("--reuse", action="store_true")
    ap.add_argument("--jobs", type=int, default=3)
    a = ap.parse_args()
    if not a.draft and not a.out:
        ap.error("--out is needed unless this is a --draft")

    scenes = load(a.scenes)
    names = [n.replace("_", "-") for n in a.names] or list(scenes)
    if unknown := [n for n in names if n not in scenes]:
        ap.error(f"no scene called {', '.join(unknown)}; there are: {', '.join(scenes)}")

    if not a.reuse and len(names) > 1:  # one process per scene, a few at a time
        flags = ["--draft"] if a.draft else ["--out", str(a.out)]
        queue, running, failed = list(names), {}, []
        while queue or running:
            while queue and len(running) < a.jobs:
                name = queue.pop(0)
                running[name] = subprocess.Popen([sys.executable, __file__, a.scenes, name, *flags], stdout=subprocess.DEVNULL)
            name, process = next(iter(running.items()))
            if process.wait():
                failed.append(name)
            del running[name]
        if failed:
            sys.exit(f"failed: {', '.join(failed)}")
    else:
        for name in names:
            png = kit.TMP / f"{name}.png"
            if not a.reuse:
                kit.reset()
                scenes[name]()
                kit.render(png, samples=32 if a.draft else 200)
            if not a.draft:
                a.out.mkdir(parents=True, exist_ok=True)
                image = fade_shadow(Image.open(png))
                for width in (1280, 640):
                    image.resize((width, width * image.height // image.width), Image.LANCZOS).save(
                        a.out / f"{name}-{width}.webp", quality=86, method=6)
    if a.sheet:
        sheet(names, a.sheet)


main()

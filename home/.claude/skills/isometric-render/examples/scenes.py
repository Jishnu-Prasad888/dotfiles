"""Finished scenes to learn from and copy parts from. Every public function with a docstring is a scene;
the helpers without one (or listed in PARTS) are objects to reuse: laptop, pi_board, server_unit, container, cursor.
"""
import math
import random

from PIL import Image

from kit import (GOLD, ball, box, canvas, cyl, decal, font, glass, gradient, group, landscape, lathe, led, mat, metal,
                 plastic, prism, text, tube)

INK = "#1c2430"
DARK = "#2b323d"
WHITE = "#f4f5f7"
BLUE = "#1f7ae0"


# ---------- shared parts ----------

def laptop(screen, w=32, d=21, tilt=108):
    """Screen side faces the front (-y)."""
    shell = metal("#dfe2e7", 0.42)
    keys = plastic("#23272f", 0.5)
    box(0, 0, 0, w, d, 1.1, shell, r=1.4, bevel=0.25)
    box(1.6, d - 10.4, 1.06, w - 3.2, 8.6, 0.06, mat("#9aa0aa", 0.5), r=0.4, bevel=0.02)
    unit = (w - 3.8) / 14.5
    rows = [[1] * 13 + [1.5], [1.5] + [1] * 13, [1.8] + [1] * 11 + [1.7], [2.3] + [1] * 10 + [2.2], [1, 1, 1, 1.3, 5.9, 1.3, 1, 1, 1]]
    for i, row in enumerate(rows):
        x = 1.9
        for u in row:
            box(x + 0.08, d - 3.5 - i * 1.62, 1.1, u * unit - 0.16, 1.44, 0.22, keys, r=0.22, bevel=0.06)
            x += u * unit
    box(w / 2 - 5.2, 1.2, 1.08, 10.4, 7.2, 0.05, mat("#a9aeb8", 0.3, metal=0.8), r=0.5, bevel=0.02)
    cyl(3.2, d - 0.3, 1.0, 0.45, w - 6.4, plastic("#1b1e24"), axis="x")
    with group((0, d - 0.2, 1.1), (tilt - 90, 0, 0)):  # local: x right, z up the screen, -y towards the reader
        if True:
            box(0, 0, 0.2, w, 0.55, 20.6, shell, bevel=0.2)
            box(0.35, -0.06, 0.55, w - 0.7, 0.1, 19.9, mat("#0b0d11", 0.12, coat=1), bevel=0.04)
            decal(screen, 1.0, -0.08, 1.6, w - 2, 18.1, "front", emit=0.5, rough=0.15)
            ball(w / 2, -0.06, 20.05, 0.12, mat("#273449", 0.1))


def pi_board(cooler=False, wide=True):
    """A Raspberry Pi: 8.5 x 5.6 cm, ports on the right."""
    board = plastic("#1f7a4a", 0.42)
    gold, black, steel, white = metal(*GOLD), plastic("#17191d", 0.5), metal("#d4d7dc", 0.3), plastic(WHITE)
    box(0, 0, 0, 8.5, 5.6, 0.16, board, r=0.3, bevel=0.03)
    for x, y in ((0.35, 0.35), (6.15, 0.35), (0.35, 5.25), (6.15, 5.25)):
        cyl(x, y, 0.155, 0.3, 0.02, gold, bevel=0)
        cyl(x, y, 0.16, 0.15, 0.03, black, bevel=0)
    box(0.72, 4.98, 0.16, 5.1, 0.52, 0.25, black, bevel=0.02)  # GPIO header
    for i in range(20):
        for j in (0, 1):
            box(0.82 + i * 0.25, 5.07 + j * 0.25, 0.4, 0.07, 0.07, 0.6, gold, bevel=0.01)
    if cooler:
        box(1.5, 1.0, 0.16, 4.2, 3.6, 0.3, metal("#c9ced6", 0.4), bevel=0.05)
        for i in range(12):
            box(1.6 + i * 0.16, 1.1, 0.4, 0.07, 3.4, 0.75, metal("#d8dce2", 0.35), bevel=0.01)
        box(3.6, 1.35, 0.4, 2.0, 2.9, 0.75, black, r=0.2, bevel=0.05)
        cyl(4.6, 2.8, 1.12, 0.88, 0.06, plastic("#0c0d10"), bevel=0.02)
        for k in range(9):
            with group((4.6, 2.8, 1.17), (0, 0, k * 40)):
                box(0.2, -0.09, 0, 0.62, 0.18, 0.05, plastic("#3a3f48"), bevel=0.02, rot=(18, 0, 0))
        cyl(4.6, 2.8, 1.17, 0.27, 0.08, plastic("#3a3f48"))
    else:
        box(2.3, 1.9, 0.16, 1.5, 1.5, 0.1, plastic("#0f5c36"), bevel=0.01)
        box(2.4, 2.0, 0.24, 1.3, 1.3, 0.16, metal("#cfd3d9", 0.32), r=0.12, bevel=0.05)
        text("BCM2711", 3.05, 2.72, 0.405, 0.2, mat("#7b818b"), align="CENTER")
        box(4.2, 1.95, 0.16, 1.0, 1.4, 0.12, black, bevel=0.03)
        text("RAM", 4.7, 2.65, 0.285, 0.22, mat("#8a9099"), align="CENTER")
        box(5.55, 3.35, 0.16, 0.7, 0.7, 0.1, black, bevel=0.02)
        text("Raspberry Pi 4", 2.0, 4.45, 0.165, 0.32, mat("#e6f3ea"), align="LEFT", weight="Medium")
    rnd = random.Random(4)
    taken = lambda x, y: (1.4 < x < 5.8 and 0.95 < y < 4.7)
    for _ in range(90):  # resistors and capacitors
        x, y = rnd.uniform(0.8, 6.1), rnd.uniform(0.75, 4.8)
        if not taken(x, y) or (not cooler and not (2.1 < x < 5.4 and 1.75 < y < 3.6) and not (y > 4.15) and not (5.4 < x and 3.2 < y)):
            long = rnd.random() > 0.5
            box(x, y, 0.16, 0.2 if long else 0.1, 0.1 if long else 0.2, 0.07, rnd.choice([mat("#c8b18a"), black, steel]), bevel=0.01)
    # USB-C and micro HDMI on the front edge
    box(0.75, -0.12, 0.16, 0.9, 0.72, 0.32, steel, r=0, bevel=0.1)
    box(0.85, -0.13, 0.22, 0.7, 0.05, 0.2, black, bevel=0.02)
    for x in (2.2, 3.5):
        box(x, -0.12, 0.16, 0.68, 0.72, 0.3, steel, bevel=0.06)
        box(x + 0.09, -0.13, 0.22, 0.5, 0.05, 0.17, black, bevel=0.02)
    if not cooler:
        box(4.95, -0.02, 0.16, 0.72, 1.2, 0.5, black, bevel=0.03)
        cyl(5.31, -0.25, 0.42, 0.24, 0.3, black, axis="y")
        cyl(5.31, -0.26, 0.42, 0.13, 0.05, mat("#050607"), axis="y", bevel=0)
    box(0.2, 1.7, 0.16, 0.3, 2.2, 0.4, white, bevel=0.03)
    # Ethernet and stacked USB on the right edge
    def ethernet(y):
        box(6.65, y, 0.16, 2.1, 1.6, 1.32, steel, bevel=0.05)
        box(8.72, y + 0.22, 0.36, 0.06, 1.16, 0.82, black, bevel=0.01)
        box(8.72, y + 0.55, 1.1, 0.06, 0.5, 0.18, black, bevel=0.01)
        box(8.735, y + 0.1, 1.26, 0.05, 0.24, 0.12, led("#ffb52e", 3), bevel=0.01)
        box(8.735, y + 1.26, 1.26, 0.05, 0.24, 0.12, led("#4be37c", 3), bevel=0.01)

    def usb(y, color):
        box(7.0, y, 0.16, 1.78, 1.38, 1.6, steel, bevel=0.05)
        for z in (0.32, 1.06):
            box(8.75, y + 0.12, z, 0.06, 1.14, 0.54, black, bevel=0.01)
            box(8.77, y + 0.2, z + 0.27, 0.06, 0.98, 0.16, plastic(color), bevel=0.01)

    ethernet(0.2)
    usb(2.1, "#1767d2")
    usb(3.85, "#20242b" if not cooler else "#1767d2")


def cursor(x, y, z, scale=1.0, rot=(0, 0, 0)):
    pts = [(0, 0), (0, -4.2), (1.0, -3.3), (1.75, -4.95), (2.55, -4.6), (1.82, -2.98), (3.1, -2.9)]
    with group((x, y, z), rot, scale):
        prism(pts, 0.42, plastic("#ffffff", 0.3), bevel=0.1)
        k = 0.8
        inner = [((px - 1.0) * k + 0.86, (py + 2.6) * k - 2.5) for px, py in pts]
        prism(inner, 0.06, plastic("#12161d", 0.35), loc=(0, 0, 0.41), bevel=0.02)


# ---------- scenes ----------

def how_browsers_work():
    """A web button as pixels, as layout boxes and on the finished page."""
    # Use a real screenshot when there is one: Image.open("button.png").convert("RGB")
    shot, d = canvas(930, 500, "#fafafa")
    d.rounded_rectangle((40, 40, 890, 460), 80, fill="#0a6cc4")
    d.text((465, 250), "Save", fill="#ffffff", font=font(190, "SemiBold"), anchor="mm")
    shot = shot.convert("RGB")
    nx, ny = shot.width // 10, shot.height // 10
    W, D = 34.0, 24.0

    # 1. pixels
    box(0, 0, 0, W, D, 1.0, plastic("#20262f", 0.5), r=1.2, bevel=0.2)
    box(0.7, 0.7, 0.95, W - 1.4, D - 1.4, 0.08, mat("#0a0c10", 0.3), r=0.7, bevel=0)
    cols, rows = 62, 42
    p = (W - 2.2) / cols
    small = shot.resize((nx, ny), Image.BOX).resize((44, round(44 * ny / nx)), Image.LANCZOS)
    ox, oy = (cols - small.width) // 2, (rows - small.height) // 2
    for i in range(cols):
        for j in range(rows):
            inside = 0 <= i - ox < small.width and 0 <= j - oy < small.height
            c = small.getpixel((i - ox, j - oy)) if inside else (250, 250, 250)
            c = tuple(min(255, round(v / 17) * 17) for v in c)
            box(1.1 + i * p, D - 1.1 - (j + 1) * p * 0.99, 1.02, p * 0.86, p * 0.86, 0.16, mat("#%02x%02x%02x" % c, 0.35, emit=0.12), bevel=0)

    # 2. the layout boxes, drawn on glass
    z = 11
    box(0, 0, z, W, D, 0.5, glass("#d9ecff", 0.02), r=1.2, bevel=0.12)
    img, d = canvas(1360, 960, (0, 0, 0, 0))
    for inset, fill, line in ((150, (246, 178, 107, 150), "#c76f16"), (215, (255, 229, 153, 165), "#b58b10"), (270, (147, 196, 125, 175), "#3f7d2a"), (345, (111, 168, 220, 205), "#1d5fa8")):
        d.rectangle((inset, inset * 0.72 + 20, 1360 - inset, 940 - inset * 0.72), fill=fill, outline=line, width=5)
    f = font(34, "SemiBold")
    for s, x, y in (("margin", 162, 134), ("border", 227, 181), ("padding", 282, 221)):
        d.text((x, y), s, fill="#33291a", font=f)
    d.text((680, 480), "Save", fill="#ffffff", font=font(110, "SemiBold"), anchor="mm")
    decal(img, 0, 0, z + 0.52, W, D)

    # 3. the page
    z = 22.5
    box(0, 0, z, W, D, 0.9, plastic("#fbfbfc", 0.4), r=1.2, bevel=0.2)
    box(0, D - 3.4, z + 0.86, W, 3.4, 0.2, plastic("#dfe3e9", 0.45), r=1.1, bevel=0.06)
    for i, c in enumerate(("#ff5f57", "#febc2e", "#28c840")):
        cyl(1.7 + i * 1.35, D - 1.7, z + 1.04, 0.45, 0.14, plastic(c, 0.3))
    box(6.6, D - 2.65, z + 1.04, 21, 1.9, 0.1, plastic("#ffffff", 0.4), r=0.9, bevel=0.04)
    text("localhost/button.html", 7.8, D - 1.7, z + 1.16, 1.0, mat("#5b6675"), weight="Medium")
    box(W / 2 - 8.6, 5.2, z + 0.88, 17.2, 9.4, 0.12, mat("#d7dbe1", 0.6), r=2, bevel=0.03)
    box(W / 2 - 8.2, 5.6, z + 0.9, 16.4, 8.6, 1.9, plastic("#0f6cbf", 0.28), r=1.8, bevel=0.45)
    text("Save", W / 2, 9.95, z + 2.81, 4.3, plastic("#ffffff"), align="CENTER", depth=0.05)
    cursor(W / 2 + 6.4, 7.6, z + 3.6, 1.25)


def cairn_rpi():
    """A Raspberry Pi 4 with photo prints piling up above it."""
    pi_board()
    prints = [(1.0, 0.2, 3.2, -9, 2), (0.0, -0.1, 3.75, 7, 3), (1.1, 0.5, 4.3, -3, 1), (0.5, 0.0, 4.9, 4, 0)]
    for x, y, z, turn, kind in prints:
        with group((x + 3, y + 2.4, z), (0, 0, turn)):
            box(-3.1, -2.2, 0, 6.2, 4.4, 0.07, mat("#fbfaf6", 0.35, coat=0.3), r=0.06, bevel=0.02)
            decal(landscape(900, 600, kind), -2.85, -1.75, 0.078, 5.7, 3.75, rough=0.22)


def git_internals():
    """Four commits on a laptop-side track, the newest one on its way to the remote."""
    names = ["4ea6551", "5c553e0", "ce01362", "e519ab3"]
    steel, paper = metal("#aeb5c0", 0.3), plastic("#f3f4f7", 0.4)

    def track(x, y, count, title, base, label):
        box(x, y, 0, 34, 11, 1.3, plastic(base, 0.45), r=1.6, bevel=0.25)
        text(title, x + 1.6, y - 0.01, 0.62, 0.95, mat("#dfe6f0"), "front", weight="SemiBold")
        box(x + 1.2, y + 1.2, 1.28, 31.6, 8.6, 0.12, plastic("#3a4453" if base == DARK else "#35597f", 0.6), r=1, bevel=0.04)
        tube([(x + 5, y + 5.6, 2.6), (x + 5 + (count - 1) * 8, y + 5.6, 2.6)], 0.42, steel, smooth=False)
        for i in range(count):
            commit(x + 5 + i * 8, y + 5.6, 1.4, i)
        fx = x + 5 + (count - 1) * 8
        wide = 5.0 if label == "main" else 8.4
        cyl(fx, y + 9.1, 1.4, 0.17, 7.6, steel)
        box(fx - wide, y + 9.0, 6.4, wide, 0.3, 2.5, plastic("#e2572b" if label == "main" else "#2f8f5b"), bevel=0.1)
        text(label, fx - wide / 2, y + 8.98, 7.62, 1.45, mat("#ffffff"), "front", align="CENTER", weight="Bold")

    def commit(x, y, z, i, m=None):
        ring = plastic(["#f7a072", "#f58b55", "#f3763b", "#e85d1f"][i], 0.3)
        cyl(x, y, z, 2.75, 1.5, ring, bevel=0.25)
        cyl(x, y, z + 1.42, 2.25, 0.2, paper, bevel=0.06)
        text(names[i], x, y, z + 1.63, 0.92, mat(INK), align="CENTER", mono=True)

    track(0, 0, 4, "Laptop", DARK, "main")
    track(0, 16, 3, "Remote", "#274766", "origin/main")
    # the pushed commit, landing on an empty socket on the remote
    cyl(29, 21.6, 1.38, 2.75, 0.12, mat("#16304a", 0.7), bevel=0.03)
    arc = [(29, 7.5 + 14.1 * t, 4 + 3.4 * math.sin(math.pi * 0.7 * t)) for t in [i / 18 for i in range(19)]]
    for a, b in list(zip(arc, arc[1:]))[0:13:2]:
        tube([a, b], 0.22, mat("#ffffff", 0.4, emit=0.3), smooth=False)
    commit(29, 21.6, 5.2, 3)


def server_unit(x, y, z, w, d, h, kind, seed=0):
    """One rack unit, front panel facing -y."""
    rnd = random.Random(seed)
    face, dark = metal("#4a515d", 0.42), plastic("#0f1216", 0.5)
    box(x, y, z, w, d, h, face, bevel=0.04)
    for ex in (x + 0.08, x + w - 0.3):
        box(ex, y - 0.16, z + h * 0.18, 0.22, 0.2, h * 0.64, metal("#aab0ba", 0.3), bevel=0.04)
    if kind == "switch":
        for i in range(12):
            for j in range(2):
                px = x + 0.55 + i * (w - 2.0) / 12
                box(px, y - 0.02, z + 0.14 + j * h * 0.42, (w - 2.0) / 12 * 0.78, 0.06, h * 0.3, dark, bevel=0.01)
                if rnd.random() > 0.35:
                    box(px, y - 0.04, z + 0.1 + j * h * 0.42 + h * 0.3, 0.1, 0.05, 0.05, led("#53e58a", 6), bevel=0)
    elif kind == "drives":
        n = 8
        for i in range(n):
            px, pw = x + 0.5 + i * (w - 1.7) / n, (w - 1.7) / n * 0.9
            box(px, y - 0.08, z + h * 0.1, pw, 0.12, h * 0.8, plastic("#262b33", 0.45), bevel=0.03)
            box(px + pw * 0.25, y - 0.1, z + h * 0.2, pw * 0.5, 0.05, h * 0.42, metal("#8f97a3", 0.35), bevel=0.02)
            box(px + pw * 0.3, y - 0.1, z + h * 0.72, pw * 0.36, 0.05, 0.07, led("#4aa8ff" if rnd.random() > 0.25 else "#ffb52e", 6), bevel=0)
    else:
        for i in range(26):
            box(x + 0.6 + i * (w - 2.2) / 26, y - 0.02, z + h * 0.2, 0.06, 0.05, h * 0.6, dark, bevel=0)
    box(x + w - 0.85, y - 0.05, z + h * 0.55, 0.14, 0.08, 0.14, led("#53e58a", 8), bevel=0)
    box(x + w - 0.85, y - 0.05, z + h * 0.25, 0.14, 0.08, 0.14, led("#4aa8ff", 5), bevel=0)


def linux_underdog():
    """A row of server racks, and the one desktop they dwarf."""
    shell = plastic("#1d2128", 0.42)
    for n in range(4):
        x = n * 7.3
        box(x, 0, 0, 7, 11, 24, plastic("#0c0e12", 0.6), bevel=0.05)
        for px, w in ((x, 0.35), (x + 6.65, 0.35)):
            box(px, -0.5, 0, w, 11.6, 24.4, shell, bevel=0.08)
        box(x, -0.5, 24, 7, 11.6, 0.6, shell, bevel=0.1)
        box(x, -0.5, 0, 7, 0.7, 0.7, shell, bevel=0.08)
        for k in range(4):
            cyl(x + 1.3 + k * 1.45, 5.4, 24.58, 0.6, 0.06, plastic("#0c0e12"))
        z, k = 0.95, 0
        kinds = ["drives", "vents", "drives", "switch", "drives", "vents", "drives", "drives", "switch", "vents", "drives", "drives", "vents"]
        while z < 23:
            kind = kinds[(k + n * 5) % len(kinds)]
            h = 1.62 if kind != "switch" else 1.3
            if z + h > 23.8:
                break
            server_unit(x + 0.45, -0.25, z, 6.1, 9, h, kind, seed=n * 50 + k)
            z += h + 0.12
            k += 1
    for i in range(9):  # vents down the end panel
        box(28.86, 1.6, 4 + i * 2, 0.08, 7.4, 0.24, plastic("#0c0e12"), bevel=0.02)

    # the desktop
    with group((2, -13.5, 0), scale=0.62):
        light, dark = plastic("#e9ebef", 0.4), plastic("#20242b", 0.45)
        img, d = canvas(1200, 700, "#241a33")
        img.paste(gradient(1200, 700, ["#3b2452", "#8a3b6b", "#e07a4f"]), (0, 0))
        d.rectangle((0, 0, 1200, 38), fill="#15101d")
        d.rounded_rectangle((210, 130, 990, 590), 18, fill="#15181f")
        d.rounded_rectangle((210, 130, 990, 180), 18, fill="#2a2f3a")
        for i, (t, c) in enumerate((("$ uname -s", "#e8edf5"), ("Linux", "#7ee2a8"), ("$ uptime", "#e8edf5"), ("up 214 days", "#7ee2a8"), ("$ _", "#e8edf5"))):
            d.text((245, 205 + i * 72), t, fill=c, font=font(50, mono=True))
        box(3.5, 3.4, 0, 8, 5, 0.35, light, r=0.8, bevel=0.1)
        box(6.6, 5.6, 0.3, 1.8, 0.7, 4.5, light, bevel=0.12)
        box(0, 4.5, 3.4, 15, 0.9, 9.4, light, r=0, bevel=0.2)
        box(0.3, 4.43, 3.7, 14.4, 0.12, 8.8, dark, bevel=0.03)
        decal(img, 0.55, 4.41, 3.95, 13.9, 8.3, "front", emit=0.7, rough=0.2)
        box(1.2, -1.6, 0, 10.4, 3.7, 0.4, light, r=0.4, bevel=0.1)
        for r_ in range(4):
            for c_ in range(13):
                if r_ == 3 and 3 < c_ < 9:
                    continue
                box(1.5 + c_ * 0.76, 1.15 - r_ * 0.8, 0.38, 0.66, 0.7, 0.22, dark, r=0.1, bevel=0.05)
        box(1.5 + 4 * 0.76, 1.15 - 2.4, 0.38, 3.7, 0.7, 0.22, dark, r=0.1, bevel=0.05)
        box(13, -1.0, 0, 1.6, 2.6, 0.75, light, r=0.75, bevel=0.28)


def linux_graphics():
    """A laptop showing a photo, with eight pixels lifting off its screen."""
    img = landscape(1500, 905, 1)
    from PIL import ImageDraw
    d = ImageDraw.Draw(img)
    d.rectangle((0, 0, 1500, 34), fill="#120d1c")
    d.text((22, 6), "photo.png", fill="#e6e0f2", font=font(20))
    d.text((1410, 6), "14:32", fill="#e6e0f2", font=font(20))
    laptop(img)
    colors = ["#ef4444", "#f59e0b", "#facc15", "#22c55e", "#06b6d4", "#3b82f6", "#8b5cf6", "#ec4899"]
    with group((0, 20.8, 1.1), (18, 0, 0)):
        for i, c in enumerate(colors):
            px, pz = 7.0 + (i % 4) * 4.7, 12.0 - (i // 4) * 4.7
            box(px, -7.2, pz, 4.2, 1.1, 4.2, mat(c, 0.25, coat=0.6, emit=0.15), bevel=0.35)


def inside_the_machine():
    """A mechanical keyboard with one keycap pulled to show its switch."""
    W, D = 33.6, 12.8
    box(0, 0, 0, W, D, 1.9, metal("#5c6573", 0.36), r=1.3, bevel=0.3)
    box(0.8, 0.8, 1.86, W - 1.6, D - 1.6, 0.06, plastic("#14171c", 0.6), r=0.6, bevel=0)
    cream, slate, orange, ink = plastic("#f1efe8", 0.42), plastic("#3e5c86", 0.42), plastic("#ee6b2f", 0.4), mat("#2a303a", 0.6)
    U = 2.1
    rows = [
        [("esc", 1)] + [(c, 1) for c in "1234567890-="] + [("back", 2)],
        [("tab", 1.5)] + [(c, 1) for c in "QWERTYUIOP[]"] + [("\\", 1.5)],
        [("caps", 1.75)] + [(c, 1) for c in "ASDFGHJKL;'"] + [("enter", 2.25)],
        [("shift", 2.25)] + [(c, 1) for c in "ZXCVBNM,./"] + [("shift", 2.75)],
        [("ctrl", 1.25), ("super", 1.25), ("alt", 1.25), ("", 6.25), ("alt", 1.25), ("fn", 1.25), ("ctrl", 1.25), ("<", 1.25)],
    ]

    def cap(x, y, z, w, label):
        m = orange if label in ("esc", "enter", "J") else cream if len(label) == 1 and label != "<" or not label else slate
        box(x, y, z, w, U - 0.1, 1.15, m, r=0.2, bevel=0.14, taper=0.2)
        light = mat("#ffffff", 0.5) if m is not cream else ink
        big = len(label) == 1
        text(label, x + (0.42 if big else 0.36), y + (1.2 if big else 0.92), z + 1.155, 0.72 if big else 0.46, light)

    for i, row in enumerate(rows):
        x, y = 1.05, D - 1.1 - (i + 1) * U
        for label, u in row:
            w = u * U * (W - 2.1) / (15 * U) - 0.1
            if label == "J":
                cx, cy = x + w / 2, y + U / 2
                box(cx - 0.78, cy - 0.78, 1.9, 1.56, 1.56, 0.55, plastic("#22262d"), r=0.1, bevel=0.06)
                box(cx - 0.7, cy - 0.7, 2.42, 1.4, 1.4, 0.45, glass("#f3f6fb", 0.12), r=0.1, bevel=0.1, taper=0.14)
                stem = plastic("#e5383b", 0.3)
                box(cx - 0.36, cy - 0.12, 2.8, 0.72, 0.24, 0.6, stem, bevel=0.03)
                box(cx - 0.12, cy - 0.36, 2.8, 0.24, 0.72, 0.6, stem, bevel=0.03)
                with group((x, y, 6.2), (10, -8, 0)):
                    cap(0, 0, 0, w, label)
            else:
                cap(x, y, 2.35, w, label)
            x += w + 0.1
    # braided cable leaving the back
    tube([(5, D - 0.4, 0.9), (5, D + 2.2, 0.8), (8, D + 4, 0.5), (14, D + 3.4, 0.5), (19, D + 4.6, 0.5)], 0.36, plastic("#ee6b2f", 0.55))
    box(4.4, D - 0.1, 0.45, 1.2, 1.3, 0.9, metal("#c9ced6"), bevel=0.15)


def ethernet():
    """A frame gaining a header at each layer, over the cable that carries it."""
    parts = [("Ethernet", 8.6, "#7c5cd6"), ("IP", 5.2, "#2f7fd6"), ("TCP", 5.6, "#2aa36b"), ("Hello from Dave", 14.6, "#f0803c")]
    for level in range(4):
        x = sum(w + 0.25 for _, w, _ in parts[:level])
        z = level * 5.4 + 1.0
        for name, w, color in parts[level:]:
            box(x, 0, z, w, 6.4, 3.3, plastic(color, 0.32), bevel=0.28, r=0)
            text(name, x + w / 2, -0.02, z + 1.62, 1.35, mat("#ffffff", 0.5), "front", align="CENTER", weight="Bold")
            if level == 3 or x < sum(q[1] + 0.25 for q in parts[:level + 1]):
                for i in range(3 if w < 10 else 6):  # the bytes, seen from above
                    box(x + 0.75 + i * (w - 1.5) / (3 if w < 10 else 6), 2.4, z + 3.27, (w - 1.5) / (3 if w < 10 else 6) - 0.3, 1.6, 0.12, mat("#ffffff", 0.5), bevel=0.04)
            x += w + 0.25
        if level == 0:
            box(x, 0, z, 3.6, 6.4, 3.3, plastic("#55606f", 0.32), bevel=0.28)
            text("FCS", x + 1.8, -0.02, z + 1.62, 1.2, mat("#ffffff", 0.5), "front", align="CENTER", weight="Bold")

    # RJ45 plug
    with group((27.0, -9.6, 0)):
        box(0, 0, 0.5, 8.2, 4.4, 3.0, glass("#eef6fb", 0.05), bevel=0.14)
        for i, c in enumerate(["#f6c89a", "#f08a24", "#c9ecd2", "#2f78d8", "#c4dbf7", "#2fa35b", "#d9c3ae", "#7a4a26"]):
            y = 0.5 + i * 0.49
            tube([(-0.6, y, 2.0), (7.0, y, 2.0)], 0.17, plastic(c), smooth=False)
            box(6.0, y - 0.13, 2.4, 2.0, 0.26, 1.02, metal(*GOLD), bevel=0.03)
        box(-3.4, 0.35, 0.45, 3.8, 3.7, 3.1, plastic("#2768c9", 0.45), bevel=0.45)
        for i in range(4):
            box(-3.0 + i * 0.7, 0.25, 0.4, 0.3, 3.9, 3.25, plastic("#1f56aa", 0.5), bevel=0.12)
        tube([(-3.2, 2.2, 1.9), (-9, 2.2, 1.7), (-15, 0.9, 1.1), (-21, 2.6, 1.1), (-27.5, 1.6, 1.1)], 1.08, plastic("#2768c9", 0.5))


def k3s_rpi_cluster():
    """Five Raspberry Pi 5s on standoffs, each wired to an 8-port switch."""
    brass, step = metal(*GOLD), 3.5
    for n in range(5):
        z = 0.5 + n * step
        box(-0.6, -0.5, z, 9.4, 6.6, 0.28, glass("#d6ecff", 0.04), r=0.5, bevel=0.05)
        with group((0, 0, z + 0.55)):
            pi_board(cooler=True)
        for x, y in ((-0.25, -0.15), (-0.25, 5.75), (6.4, -0.15), (6.4, 5.75)):
            cyl(x, y, z - 0.5, 0.17, 0.5 if n == 0 else 0.5, brass, sides=6)
            if n < 4:
                cyl(x, y, z + 0.28, 0.17, step - 0.78, brass, sides=6)
            else:
                cyl(x, y, z + 0.28, 0.26, 0.2, brass, sides=6)
    # the switch, ports facing right
    sx, sy, sl = 0.2, -18.6, 15.4
    box(sx, sy, 0.2, 7.4, sl, 2.5, plastic("#2a303a", 0.42), bevel=0.18)
    box(sx + 0.9, sy + 1, 2.68, 5.6, sl - 2, 0.04, plastic("#343b47", 0.5), r=0.4, bevel=0)
    with group((sx + 3.7, sy + 2.0, 2.73), (0, 0, 90)):
        text("8-port gigabit switch", 0, 0, 0, 0.92, mat("#c3ccd8"), weight="Medium")
    colors = ["#e5484d", "#f0a02c", "#33a566", "#2f7fe0", "#8b5cf6"]
    px = sx + 7.4
    for i in range(8):
        y = sy + 1.0 + i * 1.72
        box(px - 0.04, y, 0.62, 0.08, 1.3, 1.1, metal("#c9ced6"), bevel=0.02)
        box(px, y + 0.1, 0.72, 0.07, 1.1, 0.86, plastic("#0b0d10"), bevel=0.01)
        box(px, y + 0.5, 2.05, 0.05, 0.3, 0.16, led("#53e58a" if i > 2 else "#33404a", 6 if i > 2 else 0), bevel=0)
    for n in range(5):
        c = plastic(colors[n], 0.45)
        py, pz = 1.0, 0.5 + n * step + 0.55 + 0.75
        ty = sy + 1.0 + (7 - n) * 1.72 + 0.65
        out = 11.2 + n * 0.75
        for bx, by, bz in ((8.72, py, pz), (px, ty, 1.15)):
            box(bx, by - 0.42, bz - 0.36, 1.15, 0.84, 0.72, glass("#eef6fb", 0.08), bevel=0.05)
            box(bx + 0.8, by - 0.36, bz - 0.32, 0.9, 0.72, 0.64, c, bevel=0.12)
        tube([(10.3, py, pz), (out + 0.6, py - 0.8, pz - 0.4), (out + 0.9, (py + ty) / 2, max(0.9, pz * 0.42)), (out, ty + 0.4, 1.0), (px + 1.6, ty, 1.15)], 0.27, c)


def iisc_intern_exp():
    """A bank form being filled in, with the knowledge graph behind the answers."""
    box(0, 0, 0, 23, 31, 0.6, plastic("#8a5a34", 0.55), r=1.0, bevel=0.15)
    img, d = canvas(1260, 1760, "#fdfdfb")
    navy = "#1d3f8a"
    d.rectangle((0, 0, 1260, 190), fill=navy)
    d.ellipse((60, 45, 160, 145), fill="#ffffff")
    d.polygon((80, 88, 110, 68, 140, 88), fill=navy)
    for i in range(4):
        d.rectangle((84 + i * 15, 93, 91 + i * 15, 112), fill=navy)
    d.rectangle((80, 116, 140, 123), fill=navy)
    d.text((200, 50), "Account opening form", fill="#ffffff", font=font(66, "Bold"))
    d.text((202, 130), "Please fill in block letters", fill="#c8d5f2", font=font(32))
    fields = [("Full name", "R SHARMA", True), ("Date of birth", "14 08 1998", True), ("Address", "BENGALURU 560012", True), ("Account type", "SAVINGS", True), ("Nominee", "", False), ("Occupation", "", False)]
    y = 250
    for name, value, done in fields:
        d.text((70, y), name, fill="#43506a", font=font(36, "SemiBold"))
        for i in range(17):
            d.rectangle((70 + i * 60, y + 54, 70 + i * 60 + 56, y + 118), outline="#8fa0bf" if done else "#c4cddd", width=3, fill="#eef8f0" if done else "#ffffff")
            if i < len(value) and value[i] != " ":
                d.text((98 + i * 60, y + 86), value[i], fill="#17233d", font=font(42, "SemiBold"), anchor="mm")
        if done:
            d.ellipse((1120, y + 58, 1176, y + 114), fill="#2aa35c")
            d.line((1134, y + 87, 1145, y + 99, 1163, y + 74), fill="#ffffff", width=7)
        y += 190
    for i in range(3):
        d.rectangle((70, y + 20 + i * 40, 780 - i * 90, y + 32 + i * 40), fill="#d5dbe6")
    d.rectangle((880, y + 10, 1176, y + 130), outline="#8fa0bf", width=3)
    d.text((1028, y + 160), "Signature", fill="#7a879e", font=font(28), anchor="mm")
    box(1, 0.9, 0.6, 21, 29.2, 0.16, plastic("#f7f6f1", 0.6), bevel=0.03)
    decal(img, 1.05, 0.95, 0.77, 20.9, 29.1, rough=0.6)
    box(7.5, 28.6, 0.7, 8, 2.8, 0.7, metal("#c9ced6", 0.25), r=0.5, bevel=0.15)
    cyl(8.4, 30.2, 1.35, 0.5, 6.2, metal("#dfe3e8", 0.2), axis="x")
    # pen resting on the empty fields
    with group((9.0, 5.4, 1.35), (0, 0, 24)):
        cyl(0, 0, 0, 0.05, 1.3, metal(*GOLD), axis="x", r2=0.42, bevel=0)
        cyl(1.3, 0, 0, 0.5, 8.4, plastic("#1b2f66", 0.25), axis="x", bevel=0.05)
        cyl(9.7, 0, 0, 0.56, 0.4, metal(*GOLD), axis="x")
        cyl(10.1, 0, 0, 0.52, 3.6, plastic("#1b2f66", 0.25), axis="x", bevel=0.2)
        box(9.9, -0.14, 0.52, 3.4, 0.28, 0.12, metal(*GOLD), bevel=0.04)
    # graph
    nodes = [((1, 27, 18), 1.7, "#2aa36b"), ((10, 31, 19.5), 1.3, "#2f7fd6"), ((9, 21.5, 17), 2.5, "#7c5cd6"), ((18, 27, 16.5), 1.6, "#f0803c"),
             ((1, 15, 16.5), 1.4, "#e8b52a"), ((15.5, 18, 14.5), 1.9, "#e2568f"), ((21, 34, 19), 1.1, "#33a9b8")]
    rod = metal("#aeb5c0", 0.3)
    for a, b in ((0, 2), (1, 2), (3, 2), (4, 2), (5, 2), (0, 1), (3, 5), (3, 6), (1, 6)):
        tube([nodes[a][0], nodes[b][0]], 0.2, rod, smooth=False)
    for p, r_, c in nodes:
        ball(*p, r_, mat(c, 0.22, coat=0.5))


def container(x, y, z, color, name, w=13.0, d=5.4, h=5.4):
    """A shipping container with corrugated walls, doors on the right."""
    skin, frame = plastic(color, 0.5), plastic(color, 0.42)
    box(x + 0.15, y + 0.15, z + 0.15, w - 0.3, d - 0.3, h - 0.3, skin, bevel=0.02)
    for px in (x, x + w - 0.45):
        for py in (y, y + d - 0.45):
            box(px, py, z, 0.45, 0.45, h, frame, bevel=0.05)
            for pz in (z - 0.02, z + h - 0.4):
                box(px - 0.05, py - 0.05, pz, 0.55, 0.55, 0.42, metal("#79818e", 0.4), bevel=0.05)
    for pz in (z, z + h - 0.35):
        for py in (y, y + d - 0.35):
            box(x + 0.4, py, pz, w - 0.8, 0.35, 0.35, frame, bevel=0.04)
        box(x + w - 0.35, y + 0.4, pz, 0.35, d - 0.8, 0.35, frame, bevel=0.04)
    n = 26
    for i in range(n):  # front wall and roof
        px = x + 0.6 + i * (w - 1.2) / n
        box(px, y + 0.03, z + 0.35, (w - 1.2) / n * 0.55, 0.16, h - 0.7, skin, bevel=0.04)
        box(px, y + 0.4, z + h - 0.2, (w - 1.2) / n * 0.55, d - 0.8, 0.12, skin, bevel=0.03)
    bar, right = metal("#c9ced6", 0.35), x + w
    for k in range(2):
        py = y + 0.5 + k * (d - 1.0) / 2
        box(right - 0.16, py + 0.04, z + 0.4, 0.12, (d - 1.0) / 2 - 0.08, h - 0.8, skin, bevel=0.03)
        for q in (0.55, 1.45):
            cyl(right + 0.05, py + q, z + 0.35, 0.09, h - 0.7, bar)
            box(right, py + q - 0.3, z + 1.7, 0.16, 0.6, 0.14, bar, bevel=0.03)
    plate_w = len(name) * 0.98 + 1.2
    box(x + (w - plate_w) / 2, y - 0.06, z + 1.55, plate_w, 0.14, 2.3, skin, bevel=0.04)
    text(name, x + w / 2, y - 0.075, z + 2.68, 1.62, mat("#ffffff", 0.5), "front", align="CENTER", weight="Bold")


def atlas_deployment():
    """The backend's containers on one VM, tunnelled out to the frontend."""
    box(-1.6, -1.8, -1.4, 31, 15.2, 1.4, plastic("#22303f", 0.5), r=1.4, bevel=0.25)
    box(-0.9, -1.1, -0.04, 29.6, 13.8, 0.06, plastic("#33475c", 0.6), r=1, bevel=0)
    text("Azure VM", 0.2, -1.82, -0.7, 0.9, mat("#cfe0f2"), "front")
    container(0, 6.4, 0, "#2f6fb0", "Postgres")
    container(14, 6.4, 0, "#2a9c8f", "NATS")
    container(0, 0, 0, "#1f7a4d", "Django")
    container(14, 0, 0, "#3f9b46", "Nginx")
    container(6.6, 6.4, 5.45, "#c8372d", "Redis")
    # tunnel
    orange = plastic("#f38020", 0.35)
    tube([(27.2, 2.7, 2.7), (37.4, 2.7, 2.7)], 1.0, orange, smooth=False)
    for px in (27.0, 36.6):
        cyl(px, 2.7, 2.7, 1.5, 0.6, metal("#8d95a1", 0.35), axis="x", bevel=0.1)
    cyl(31.7, 2.7, 2.7, 1.16, 0.45, metal("#c9ced6", 0.3), axis="x", bevel=0.08)
    # frontend, as a display
    img, d = canvas(1500, 960, "#ffffff")
    d.rectangle((0, 0, 1500, 84), fill="#e6e9ee")
    for i, c in enumerate(("#ff5f57", "#febc2e", "#28c840")):
        d.ellipse((30 + i * 44, 28, 58 + i * 44, 56), fill=c)
    d.rounded_rectangle((200, 18, 1100, 66), 24, fill="#ffffff")
    d.rectangle((0, 84, 260, 960), fill="#171b22")
    for i in range(6):
        d.rounded_rectangle((36, 140 + i * 76, 200 - (i % 3) * 22, 164 + i * 76), 10, fill="#5d6a7e" if i else "#ffffff")
    for i, c in enumerate(("#2f7fd6", "#2aa36b", "#f0803c")):
        d.rounded_rectangle((310 + i * 390, 130, 660 + i * 390, 330), 22, fill="#f3f5f8")
        d.rounded_rectangle((340 + i * 390, 162, 470 + i * 390, 182), 8, fill="#aab4c3")
        d.rounded_rectangle((340 + i * 390, 210, 560 + i * 390, 270), 12, fill=c)
    d.rounded_rectangle((310, 370, 1440, 910), 22, fill="#f3f5f8")
    pts = [(350 + i * 88, 800 - v) for i, v in enumerate((60, 130, 100, 210, 180, 290, 250, 340, 310, 390, 360, 400, 380))]
    d.polygon([(350, 860)] + pts + [(pts[-1][0], 860)], fill="#cfe2fa")
    d.line(pts, fill="#2f7fd6", width=12, joint="curve")
    d.text((240, 42), "atlas.vercel.app", fill="#5b6675", font=font(32), anchor="lm")
    box(33.6, -1.8, -1.4, 23, 10, 1.4, plastic("#1a1d23", 0.5), r=1.4, bevel=0.25)
    text("Vercel", 35.4, -1.82, -0.7, 0.9, mat("#eceff4"), "front")
    box(37.1, 0.6, 0, 16, 4.6, 4.4, plastic("#2b323d", 0.42), r=0.5, bevel=0.25)
    for i in range(9):
        box(39 + i * 1.4, 0.55, 1.2, 0.5, 0.1, 2.0, plastic("#12151a"), bevel=0.03)
    box(43.2, 2.2, 4.3, 3.8, 1.2, 2.4, metal("#8d95a1", 0.35), bevel=0.15)
    with group((35.1, 2.0, 6.0)):
        shell = metal("#b9bec7", 0.34)
        box(0, 0, 0, 20, 1.0, 13.2, shell, bevel=0.3)
        box(0.35, -0.05, 0.35, 19.3, 0.1, 12.5, mat("#0b0d11", 0.12, coat=1), bevel=0.03)
        decal(img, 0.7, -0.07, 0.7, 18.6, 11.8, "front", emit=0.5, rough=0.2)


def web_rendering_paradigms():
    """The same page three times: empty, a skeleton, then finished."""
    W, D = 16.5, 23.0
    grey, soft = plastic("#c9d0da", 0.5), plastic("#dfe4ea", 0.5)

    def page(x, stage):
        box(x, 0, 0, W, D, 1.0, plastic("#fcfcfd", 0.42), r=1.1, bevel=0.2)
        box(x, D - 2.7, 0.96, W, 2.7, 0.24, plastic("#39434f", 0.42), r=1.0, bevel=0.07)
        for i, c in enumerate(("#ff5f57", "#febc2e", "#28c840")):
            cyl(x + 1.4 + i * 1.05, D - 1.35, 1.18, 0.34, 0.12, plastic(c, 0.3))
        box(x + 5.2, D - 2.05, 1.18, 10, 1.4, 0.08, plastic("#56626f", 0.45), r=0.65, bevel=0.03)
        text("example.com", x + 6.0, D - 1.36, 1.28, 0.74, mat("#e7ecf2"), weight="Medium")
        if stage == 0:
            cx, cy = x + W / 2, 10
            ring = [(cx + 2 * math.cos(t), cy + 2 * math.sin(t), 1.45) for t in [math.radians(a) for a in range(0, 361, 10)]]
            tube(ring, 0.33, soft, smooth=False)
            tube(ring[4:15], 0.36, plastic("#2f7fd6", 0.3), smooth=False)
            return
        done = stage == 2
        if done:
            box(x + 1.2, 12.4, 0.98, W - 2.4, 6.7, 0.75, plastic("#ffffff"), r=0.6, bevel=0.12)
            decal(landscape(1100, 520, 2), x + 1.2, 12.4, 1.74, W - 2.4, 6.7, r=0.6, rough=0.25)
            text("Hello, world", x + 1.25, 10.6, 1.02, 2.0, mat(INK, 0.5), weight="Bold")
            for i, w in enumerate((13.6, 12.2, 8.4)):
                box(x + 1.3, 8.4 - i * 0.95, 0.98, w, 0.42, 0.07, mat("#8b97a8", 0.6), r=0.2, bevel=0)
            for i, c in enumerate(("#2aa36b", "#f0803c", "#7c5cd6")):
                px = x + 1.2 + i * 4.85
                box(px, 1.4, 0.98, 4.4, 4.2, 0.7, plastic("#ffffff"), r=0.55, bevel=0.12)
                box(px + 0.4, 2.8, 1.66, 3.6, 2.4, 0.3, plastic(c, 0.32), r=0.4, bevel=0.08)
                box(px + 0.4, 1.85, 1.66, 2.6, 0.4, 0.06, mat("#8b97a8", 0.6), r=0.2, bevel=0)
        else:
            box(x + 1.2, 12.4, 0.98, W - 2.4, 6.7, 0.3, soft, r=0.6, bevel=0.08)
            box(x + 1.2, 9.9, 0.98, 10.4, 1.4, 0.3, grey, r=0.5, bevel=0.08)
            for i, w in enumerate((13.8, 12.4, 8.6)):
                box(x + 1.2, 8.3 - i * 0.98, 0.98, w, 0.55, 0.2, soft, r=0.27, bevel=0.05)
            for i in range(3):
                box(x + 1.2 + i * 4.85, 1.4, 0.98, 4.4, 4.2, 0.3, soft, r=0.55, bevel=0.08)

    # Stepping back as they go right, so the three stand level on screen.
    for i in range(3):
        with group((i * 9.8, i * 9.8, 0)):
            box(1.2, -2.6, 0, W - 2.4, 5.2, 0.8, plastic("#2b323d", 0.42), r=1.2, bevel=0.2)
            with group((0, 0.5, 0.7), (90, 0, 0)):
                page(0, i)


def web_sockets_a_complete_guide():
    """A phone and a server with one open connection carrying messages both ways."""
    # phone
    img, d = canvas(720, 1480, "#dde4ee")
    d.rectangle((0, 0, 720, 170), fill="#ffffff")
    d.ellipse((40, 72, 116, 148), fill="#7c5cd6")
    d.text((140, 82), "Live chat", fill="#18202c", font=font(42, "SemiBold"))
    y = 220
    for mine, w, lines in ((False, 440, 2), (True, 380, 1), (False, 500, 3), (True, 460, 2), (False, 300, 1), (True, 400, 2)):
        h = 46 + lines * 42
        x = 680 - w if mine else 40
        d.rounded_rectangle((x, y, x + w, y + h), 34, fill="#2f7fe0" if mine else "#ffffff")
        for i in range(lines):
            d.rounded_rectangle((x + 32, y + 32 + i * 42, x + w - 32 - (i == lines - 1) * 110, y + 50 + i * 42), 9, fill="#cfe3ff" if mine else "#b9c3d1")
        y += h + 28
    d.rounded_rectangle((40, 1370, 680, 1440), 35, fill="#ffffff", outline="#d3dae4", width=3)
    box(-1.5, -1.5, 0, 15, 7.5, 1.0, plastic("#2b323d", 0.45), r=1.4, bevel=0.22)
    with group((0, 1.6, 0.9)):
        box(0, 0, 0, 12, 1.25, 24.4, metal("#3d4552", 0.32), bevel=0.55)
        box(0.3, -0.05, 0.3, 11.4, 0.14, 23.8, mat("#08090c", 0.1, coat=1), bevel=0.05)
        decal(img, 0.6, -0.07, 0.65, 10.8, 23.1, "front", emit=0.5, rough=0.15, r=0.9)
        box(4.6, -0.1, 22.7, 2.8, 0.05, 0.62, mat("#08090c", 0.2), bevel=0.02)
        box(11.96, 0.4, 15.5, 0.16, 0.45, 3.0, metal("#59626f", 0.3), bevel=0.06)
    # server
    X = 36
    box(X, -1.6, 0, 12.4, 13, 20, plastic("#1d2128", 0.42), bevel=0.25)
    for i in range(6):
        server_unit(X + 0.7, -1.85, 0.9 + i * 3.1, 11, 6, 2.8, ["drives", "vents", "drives", "switch", "drives", "vents"][i], seed=70 + i)
    for i in range(7):
        box(X + 12.36, 1.2, 3 + i * 2.1, 0.08, 7.4, 0.3, plastic("#0c0e12"), bevel=0.02)
    # the connection
    steel, cy, cz = metal("#b4bbc6", 0.28), 2.3, 10.5
    x0, x1 = 12.1, X
    cyl(x0, cy, cz, 2.5, x1 - x0, glass("#dff1ff", 0.02), axis="x", bevel=0.05)
    for px in (x0, x0 + 10.9, x1 - 1.0):
        cyl(px, cy, cz, 2.8, 1.0, steel, axis="x", bevel=0.15)
    orange, green = mat("#f0702a", 0.25, coat=0.5, emit=0.25), mat("#22a45f", 0.25, coat=0.5, emit=0.25)
    for px, dz, m, way in ((14.8, 0.95, orange, 1), (19.2, 0.95, orange, 1), (26.4, 0.95, orange, 1), (16.4, -1.0, green, -1), (25.4, -1.0, green, -1), (30.6, -1.0, green, -1), (31.6, 0.95, orange, 1)):
        cyl(px, cy - 0.5, cz + dz, 0.72, 1.9, m, axis="x", bevel=0.2)
        if way > 0:
            cyl(px + 1.9, cy - 0.5, cz + dz, 0.72, 1.0, m, axis="x", r2=0.08, bevel=0)
        else:
            cyl(px - 1.0, cy - 0.5, cz + dz, 0.08, 1.0, m, axis="x", r2=0.72, bevel=0)


def rate_limiting_algorithms():
    """A token bucket: coins drop in at a steady rate, and each request has to spend one."""
    gold, dim = metal("#f2b632", 0.24), metal("#d99a1e", 0.3)

    def coin(x, y, z, rot=(0, 0, 0)):
        with group((x, y, z), rot):
            cyl(0, 0, 0, 1.7, 0.42, gold, bevel=0.07)
            cyl(0, 0, 0.36, 1.32, 0.08, dim, bevel=0.02)
            prism([(-0.62, 0.62), (0.62, 0.62), (0.62, 0.28), (0.19, 0.28), (0.19, -0.75), (-0.19, -0.75), (-0.19, 0.28), (-0.62, 0.28)], 0.1, gold, loc=(0, 0, 0.42), bevel=0.02)

    R, H = 6.6, 13
    lathe(0, 0, 1.6, [(0.01, 0), (R - 0.5, 0), (R, 0.5), (R, H), (R - 0.28, H), (R - 0.28, 0.6), (R - 0.7, 0.3), (0.01, 0.3)], glass("#e3f3ff", 0.01))
    cyl(0, 0, 0, R + 1.1, 1.6, plastic("#2b323d", 0.42), bevel=0.3)
    ring = metal("#c4cad4", 0.25)
    lathe(0, 0, 1.6 + H - 0.5, [(R - 0.32, 0), (R + 0.28, 0), (R + 0.4, 0.15), (R + 0.4, 0.75), (R + 0.25, 0.9), (R - 0.32, 0.9), (R - 0.32, 0)], ring)
    rnd = random.Random(11)
    for layer in range(15):
        n = 6
        turn = rnd.uniform(0, 60)
        top = layer > 12
        for i in range(n + 1):
            if top and rnd.random() < 0.45:
                continue
            rad = 0 if i == n else 3.95
            a = math.radians(turn + i * 60)
            tilt = rnd.uniform(-5, 5) if not top else rnd.uniform(-14, 14)
            coin(rad * math.cos(a) + rnd.uniform(-0.2, 0.2), rad * math.sin(a) + rnd.uniform(-0.2, 0.2), 2.0 + layer * 0.55, (tilt, rnd.uniform(-5, 5), rnd.uniform(0, 360)))
    for x, y, z, rot in ((0.4, 0, 13.2, (38, 14, 20)), (-0.6, 0.4, 17.4, (62, -20, 70)), (0.3, -0.2, 21.8, (28, 30, 130))):
        coin(x, y, z, rot)

    # requests: two paid, one turned away
    def ticket(x, y, code, note, color, spend):
        box(x, y, 0, 9.4, 1.5, 0.7, plastic("#2b323d", 0.42), r=0.5, bevel=0.12)
        box(x + 0.4, y + 0.55, 0.6, 8.6, 0.4, 5.6, plastic("#fbfbfc", 0.4), bevel=0.14)
        box(x + 0.4, y + 0.5, 4.5, 8.6, 0.5, 1.7, plastic(color, 0.35), bevel=0.14)
        text(code, x + 4.7, y + 0.48, 5.33, 1.45, mat("#ffffff"), "front", align="CENTER", weight="Bold")
        text(note, x + 4.7, y + 0.53, 2.6, 1.3, mat("#4d5867"), "front", align="CENTER", weight="Medium")
        if spend:
            coin(x + 7.2, y - 2.4, 0)

    ticket(-9.5, -14.5, "200", "OK", "#2aa35c", True)
    ticket(3.2, -14.5, "429", "Too Many", "#dc4040", False)


def git_playground():
    """A commit graph you can handle: a branch label dragged onto main, and the command that does the same."""
    teal, orange, blue, line = "#35bdb2", "#f39c12", "#4a9fe8", metal("#8b98a5", 0.32)
    box(0, 0, 0, 37, 22, 1.3, plastic("#1d262c", 0.45), r=1.8, bevel=0.28)
    box(1, 1, 1.27, 35, 20, 0.08, plastic("#28333b", 0.6), r=1.2, bevel=0.02)
    for i in range(16):  # a dotted canvas
        for j in range(9):
            cyl(2.6 + i * 2.12, 2.4 + j * 2.12, 1.34, 0.1, 0.03, mat("#46545f", 0.7), bevel=0, sides=16)
    main = [(5 + i * 7.2, 15.5) for i in range(4)]
    feature = [(16.6, 7.4), (23.8, 7.4)]
    z = 2.3
    tube([(*p, z) for p in main], 0.4, line, smooth=False)
    tube([(*main[1], z), (13.2, 13.6, z), (13.8, 9.4, z), (*feature[0], z)], 0.4, line)
    tube([(*p, z) for p in feature], 0.4, line, smooth=False)

    def commit(p, color, name):
        cyl(*p, 1.34, 2.15, 1.5, plastic(color, 0.3), bevel=0.25)
        cyl(*p, 2.78, 1.6, 0.18, plastic("#f3f5f7", 0.4), bevel=0.05)
        text(name, *p, 2.97, 1.5, mat(INK), align="CENTER", weight="Bold")

    for p, name in zip(main, "ABCF"):
        commit(p, teal, name)
    for p, name in zip(feature, "DE"):
        commit(p, orange, name)

    def label(x, y, z, w, name, color, tilt=0):
        with group((x, y, z), (tilt, 0, 0)):
            box(0, 0, 0, w, 3.0, 0.8, plastic(color, 0.32), r=0.9, bevel=0.2)
            text(name, w / 2, 1.5, 0.81, 1.75, mat("#ffffff", 0.5), align="CENTER", weight="Bold")

    label(29.4, 14.0, 1.4, 6.0, "main", teal)
    # where the label came from, and the label in the air
    ghost = [(26.6, 3.4), (34.6, 3.4), (34.6, 6.4), (26.6, 6.4)]
    for a, b in zip(ghost, ghost[1:] + ghost[:1]):
        for k in range(4 if abs(a[0] - b[0]) > 4 else 2):
            n = 4 if abs(a[0] - b[0]) > 4 else 2
            at = lambda t: (a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, 1.42)
            tube([at((k + 0.2) / n), at((k + 0.8) / n)], 0.1, mat(orange, 0.5), smooth=False)
    label(27.2, 7.9, 2.7, 8.2, "feature", orange, tilt=4)
    cursor(34.3, 8.9, 4.0, 1.0)

    # the terminal
    img, d = canvas(1500, 640, "#14191d")
    d.rectangle((0, 0, 1500, 86), fill="#2b343b")
    for i, c in enumerate(("#ff5f57", "#febc2e", "#28c840")):
        d.ellipse((34 + i * 52, 28, 64 + i * 52, 58), fill=c)
    for i, (s, c) in enumerate((("$ git switch main", "#e6edf3"), ("$ git merge feature", "#4ecdc4"), ("Merge made by the 'ort' strategy.", "#959da3"), ("$ _", "#e6edf3"))):
        d.text((50, 130 + i * 118), s, fill=c, font=font(66, mono=True))
    with group((3, 24.6, 0)):
        box(-1, -1.4, 0, 30, 4.2, 0.9, plastic("#1d262c", 0.45), r=1.2, bevel=0.2)
        box(0, 0, 0.8, 28, 1.1, 12.6, plastic("#323c44", 0.4), bevel=0.3)
        decal(img, 0.5, -0.02, 1.3, 27, 11.6, "front", emit=0.6, rough=0.3)


PARTS = {"laptop", "pi_board", "cursor", "server_unit", "container"}

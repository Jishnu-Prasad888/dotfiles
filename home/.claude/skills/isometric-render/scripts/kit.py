"""Modelling kit for isometric renders: rounded parts, materials, decals, lighting and an isometric camera.

Axes on screen: +x runs down-right, -y down-left, +z up. The visible sides are the top, the
front (-y) and the right (+x). One unit is about a centimetre.
"""
import math
import os
import subprocess
import tempfile
from contextlib import contextmanager
from pathlib import Path

import bpy  # must come first: it provides the modules below
import bmesh
from mathutils import Matrix, Vector
from PIL import Image, ImageDraw, ImageFont

TMP = Path(tempfile.gettempdir()) / "isometric-render"
SANS_FAMILY, MONO_FAMILY = "Inter", "DejaVu Sans Mono"
_fonts: dict = {}


def font_path(weight="Medium", mono=False):
    """The font file for a weight (Medium, SemiBold, Bold...), or the closest one installed."""
    key = (weight, mono)
    if key not in _fonts:
        style = {"SemiBold": "Semi Bold"}.get(weight, weight)
        for pattern in (f"{MONO_FAMILY if mono else SANS_FAMILY}:style={weight}", f"{MONO_FAMILY if mono else SANS_FAMILY}:style={style}",
                        f"{MONO_FAMILY if mono else SANS_FAMILY}:{weight.lower()}"):
            path = subprocess.run(["fc-match", "-f", "%{file}", pattern], capture_output=True, text=True, check=True).stdout
            if weight.lower() in path.lower():
                break
        _fonts[key] = path
    return _fonts[key]

_parents: list = []
_mats: dict = {}
_meshes: dict = {}


# ---------- scene ----------

def reset():
    bpy.ops.wm.read_factory_settings(use_empty=True)
    _parents.clear()
    _mats.clear()
    _meshes.clear()
    TMP.mkdir(exist_ok=True)


def _add(obj, loc=(0, 0, 0), rot=(0, 0, 0)):
    obj.location = loc
    obj.rotation_euler = [math.radians(a) for a in rot]
    if _parents:
        obj.parent = _parents[-1]
    bpy.context.scene.collection.objects.link(obj)
    return obj


@contextmanager
def group(loc=(0, 0, 0), rot=(0, 0, 0), scale=1):
    """Place everything made inside it together."""
    empty = _add(bpy.data.objects.new("group", None), loc, rot)
    empty.scale = (scale,) * 3
    _parents.append(empty)
    try:
        yield empty
    finally:
        _parents.pop()


# ---------- materials ----------

def linear(hex_color):
    c = [int(hex_color[i:i + 2], 16) / 255 for i in (1, 3, 5)]
    return [v / 12.92 if v <= 0.04045 else ((v + 0.055) / 1.055) ** 2.4 for v in c] + [1]


def mat(color, rough=0.45, metal=0.0, coat=0.0, glass=0.0, emit=0.0, ior=1.45):
    key = (color, rough, metal, coat, glass, emit, ior)
    if key in _mats:
        return _mats[key]
    m = bpy.data.materials.new(str(key))
    m.use_nodes = True
    p = m.node_tree.nodes["Principled BSDF"].inputs
    p["Base Color"].default_value = linear(color)
    p["Roughness"].default_value = rough
    p["Metallic"].default_value = metal
    p["Coat Weight"].default_value = coat
    p["Coat Roughness"].default_value = 0.08
    p["Transmission Weight"].default_value = glass
    p["IOR"].default_value = ior
    p["Emission Color"].default_value = linear(color)
    p["Emission Strength"].default_value = emit
    _mats[key] = m
    return m


def plastic(color, rough=0.38):
    return mat(color, rough, coat=0.25)


def metal(color="#c9ced6", rough=0.28):
    return mat(color, rough, metal=1.0)


def glass(color="#eaf6ff", rough=0.03):
    return mat(color, rough, glass=1.0, ior=1.2)


def led(color, power=5):
    return mat(color, emit=power)


GOLD = ("#f0bf55", 0.25)


# ---------- solids ----------

def _outline(w, d, r, n=8):
    r = min(r, w / 2 - 1e-4, d / 2 - 1e-4)
    if r <= 0:
        return [(0, 0), (w, 0), (w, d), (0, d)]
    pts = []
    for cx, cy, a0 in ((w - r, r, -90), (w - r, d - r, 0), (r, d - r, 90), (r, r, 180)):
        for i in range(n + 1):
            a = math.radians(a0 + 90 * i / n)
            pts.append((cx + r * math.cos(a), cy + r * math.sin(a)))
    return pts


def _finish(obj, material, bevel, segments=3):
    obj.data.materials.append(material)
    obj.data.shade_smooth()
    if bevel:
        b = obj.modifiers.new("bevel", "BEVEL")
        b.width, b.segments, b.limit_method, b.angle_limit = bevel, segments, "ANGLE", math.radians(40)
        b.harden_normals = True
    else:
        obj.data.set_sharp_from_angle(angle=math.radians(35))
    return obj


def box(x, y, z, w, d, h, m, r=0.0, bevel=0.04, taper=0.0, rot=(0, 0, 0)):
    """A slab from its low corner. `r` rounds the corners seen from above; `taper` shrinks the top."""
    key = (w, d, h, r, taper, m.name, bevel)
    if key not in _meshes:
        bm = bmesh.new()
        base = _outline(w, d, r)
        cx, cy = w / 2, d / 2
        kx, ky = (w - 2 * taper) / w, (d - 2 * taper) / d
        lo = [bm.verts.new((px, py, 0)) for px, py in base]
        hi = [bm.verts.new((cx + (px - cx) * kx, cy + (py - cy) * ky, h)) for px, py in base]
        bm.faces.new(lo[::-1])
        bm.faces.new(hi)
        for i in range(len(lo)):
            j = (i + 1) % len(lo)
            bm.faces.new((lo[i], lo[j], hi[j], hi[i]))
        mesh = bpy.data.meshes.new("box")
        bm.to_mesh(mesh)
        bm.free()
        _meshes[key] = mesh
        obj = _add(bpy.data.objects.new("box", mesh), (x, y, z), rot)
        return _finish(obj, m, min(bevel, w * .45, d * .45, h * .45))
    obj = _add(bpy.data.objects.new("box", _meshes[key]), (x, y, z), rot)
    if bevel:
        b = obj.modifiers.new("bevel", "BEVEL")
        b.width, b.segments, b.limit_method = min(bevel, w * .45, d * .45, h * .45), 3, "ANGLE"
        b.angle_limit, b.harden_normals = math.radians(40), True
    return obj


AXES = {"z": (0, 0, 0), "x": (0, 90, 0), "y": (-90, 0, 0)}


def cyl(x, y, z, r, h, m, axis="z", bevel=0.03, r2=None, sides=64):
    """A cylinder or cone from the centre of its base, along +x, +y or +z."""
    bm = bmesh.new()
    bmesh.ops.create_cone(bm, cap_ends=True, segments=sides, radius1=r, radius2=r if r2 is None else r2, depth=h)
    bmesh.ops.translate(bm, verts=bm.verts, vec=(0, 0, h / 2))
    mesh = bpy.data.meshes.new("cyl")
    bm.to_mesh(mesh)
    bm.free()
    return _finish(_add(bpy.data.objects.new("cyl", mesh), (x, y, z), AXES[axis]), m, min(bevel, h * .45, r * .45))


def lathe(x, y, z, profile, m, sides=96):
    """Spin (radius, height) points round a vertical axis."""
    bm = bmesh.new()
    rings = [[bm.verts.new((r * math.cos(t), r * math.sin(t), h))
              for t in (2 * math.pi * i / sides for i in range(sides))] for r, h in profile]
    for a, b in zip(rings, rings[1:]):
        for i in range(sides):
            j = (i + 1) % sides
            bm.faces.new((a[i], a[j], b[j], b[i]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    mesh = bpy.data.meshes.new("lathe")
    bm.to_mesh(mesh)
    bm.free()
    return _finish(_add(bpy.data.objects.new("lathe", mesh), (x, y, z)), m, 0)


def ball(x, y, z, r, m):
    bm = bmesh.new()
    bmesh.ops.create_uvsphere(bm, u_segments=64, v_segments=32, radius=r)
    mesh = bpy.data.meshes.new("ball")
    bm.to_mesh(mesh)
    bm.free()
    return _finish(_add(bpy.data.objects.new("ball", mesh), (x, y, z)), m, 0)


def tube(points, r, m, smooth=True):
    """A cable or pipe through the points."""
    c = bpy.data.curves.new("tube", "CURVE")
    c.dimensions, c.bevel_depth, c.bevel_resolution, c.use_fill_caps = "3D", r, 8, True
    c.resolution_u = 24
    s = c.splines.new("BEZIER" if smooth else "POLY")
    if smooth:
        s.bezier_points.add(len(points) - 1)
        for bp, p in zip(s.bezier_points, points):
            bp.co, bp.handle_left_type, bp.handle_right_type = p, "AUTO", "AUTO"
    else:
        s.points.add(len(points) - 1)
        for sp, p in zip(s.points, points):
            sp.co = (*p, 1)
    c.materials.append(m)
    return _add(bpy.data.objects.new("tube", c))


def prism(points, h, m, loc=(0, 0, 0), rot=(0, 0, 0), bevel=0.04):
    """An outline in the xy plane, pulled up by h."""
    bm = bmesh.new()
    lo = [bm.verts.new((*p, 0)) for p in points]
    hi = [bm.verts.new((*p, h)) for p in points]
    bm.faces.new(lo[::-1])
    bm.faces.new(hi)
    for i in range(len(lo)):
        j = (i + 1) % len(lo)
        bm.faces.new((lo[i], lo[j], hi[j], hi[i]))
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    mesh = bpy.data.meshes.new("prism")
    bm.to_mesh(mesh)
    bm.free()
    return _finish(_add(bpy.data.objects.new("prism", mesh), loc, rot), m, bevel)


# ---------- flat detail ----------

FACE = {"top": (0, 0, 0), "front": (90, 0, 0), "right": (90, 0, 90)}


def text(s, x, y, z, size, m, face="top", align="LEFT", weight="SemiBold", depth=0.0, mono=False):
    c = bpy.data.curves.new("text", "FONT")
    c.font = bpy.data.fonts.load(font_path("Bold" if mono else weight, mono), check_existing=True)
    c.body, c.size, c.align_x, c.align_y, c.extrude = s, size, align, "CENTER", depth
    c.materials.append(m)
    return _add(bpy.data.objects.new("text", c), (x, y, z), FACE[face])


def decal(img, x, y, z, w, h, face="top", emit=0.0, rough=0.5, r=0.0):
    """A picture on a face, from its lower left corner. Transparent parts show what is behind."""
    path = TMP / f"tex-{os.getpid()}-{len(bpy.data.images)}.png"
    if r:
        mask = Image.new("L", img.size, 0)
        ImageDraw.Draw(mask).rounded_rectangle((0, 0, img.width - 1, img.height - 1), r * img.width / w, fill=255)
        img = img.convert("RGBA")
        img.putalpha(mask)
    img.save(path)
    mesh = bpy.data.meshes.new("decal")
    mesh.from_pydata([(0, 0, 0), (w, 0, 0), (w, h, 0), (0, h, 0)], [], [(0, 1, 2, 3)])
    uv = mesh.uv_layers.new()
    for i, co in enumerate([(0, 0), (1, 0), (1, 1), (0, 1)]):
        uv.data[i].uv = co
    m = bpy.data.materials.new("decal")
    m.use_nodes = True
    nt = m.node_tree
    tex = nt.nodes.new("ShaderNodeTexImage")
    tex.image = bpy.data.images.load(str(path))
    p = nt.nodes["Principled BSDF"]
    p.inputs["Roughness"].default_value = rough
    nt.links.new(tex.outputs["Color"], p.inputs["Base Color"])
    nt.links.new(tex.outputs["Alpha"], p.inputs["Alpha"])
    if emit:
        nt.links.new(tex.outputs["Color"], p.inputs["Emission Color"])
        p.inputs["Emission Strength"].default_value = emit
    mesh.materials.append(m)
    return _add(bpy.data.objects.new("decal", mesh), (x, y, z), FACE[face])


def font(size, weight="Medium", mono=False):
    return ImageFont.truetype(font_path("Book" if mono else weight, mono), size)


def canvas(w, h, bg="#ffffff"):
    img = Image.new("RGBA", (w, h), bg)
    return img, ImageDraw.Draw(img)


def gradient(w, h, stops):
    """Vertical gradient through evenly spaced hex colours."""
    cols = [[int(c[i:i + 2], 16) for i in (1, 3, 5)] for c in stops]
    strip = Image.new("RGB", (1, h))
    for y in range(h):
        t = y / max(1, h - 1) * (len(cols) - 1)
        i = min(int(t), len(cols) - 2)
        strip.putpixel((0, y), tuple(round(a + (b - a) * (t - i)) for a, b in zip(cols[i], cols[i + 1])))
    return strip.resize((w, h)).convert("RGBA")


def landscape(w, h, kind=0):
    """A small painted photograph."""
    skies = [["#2f6fb3", "#8fc4e8", "#f6e3c4"], ["#3b2a63", "#c2566b", "#f8b26a"], ["#63b0d8", "#c9e9f2", "#eef6ee"], ["#0e1b3d", "#27497f", "#7fa7c9"]]
    hills = [["#6f8fae", "#44688a", "#2f5b4a", "#1f4032"], ["#7b4a6b", "#54305a", "#341f42", "#1d1229"],
             ["#8fbf8a", "#5fa06a", "#3b7f4f", "#285f3a"], ["#4b6a92", "#304d75", "#1d3355", "#101f38"]]
    s = 2
    img = gradient(w * s, h * s, skies[kind])
    dr = ImageDraw.Draw(img)
    sx, sy, sr = [(0.74, 0.27, 0.07), (0.38, 0.52, 0.09), (0.2, 0.22, 0.06), (0.72, 0.2, 0.05)][kind]
    dr.ellipse([(sx - sr) * w * s, sy * h * s - sr * w * s, (sx + sr) * w * s, sy * h * s + sr * w * s], fill="#fff4d6")
    for i, c in enumerate(hills[kind]):
        base = 0.52 + i * 0.12
        pts = [(0, h * s)]
        for k in range(121):
            t = k / 120
            n = (math.sin(t * (5 + i * 2.3) + i * 1.9 + kind) * 0.09 + math.sin(t * (13 + i * 5) + i) * 0.03 + abs(math.sin(t * 9 + i * 2.2 + kind * 2)) * 0.09 * (1.4 - i * 0.4))
            pts.append((t * w * s, (base - n) * h * s))
        dr.polygon(pts + [(w * s, h * s)], fill=c)
    return img.resize((w, h), Image.LANCZOS)


# ---------- render ----------

def render(path, width=1280, height=960, samples=160, margin=0.9):
    scene = bpy.context.scene
    bpy.context.view_layer.update()

    # Fit the isometric camera to what was built.
    look = Vector((1, -1, math.tan(math.asin(1 / math.sqrt(3))) * math.sqrt(2))).normalized()
    rot = look.to_track_quat("Z", "Y").to_matrix()
    deps = bpy.context.evaluated_depsgraph_get()
    pts = [o.evaluated_get(deps).matrix_world @ Vector(c) for o in scene.objects if o.type != "EMPTY" for c in o.bound_box]
    seen = [rot.transposed() @ p for p in pts]
    x0, x1 = min(p.x for p in seen), max(p.x for p in seen)
    y0, y1 = min(p.y for p in seen), max(p.y for p in seen)
    size = max(x1 - x0, (y1 - y0) * width / height) / margin
    centre = rot @ Vector(((x0 + x1) / 2, (y0 + y1) / 2, sum(p.z for p in seen) / len(seen)))
    floor = min(p.z for p in pts)

    cam = bpy.data.cameras.new("cam")
    cam.type, cam.ortho_scale, cam.clip_end = "ORTHO", size, size * 20
    cam_obj = bpy.data.objects.new("cam", cam)
    cam_obj.matrix_world = Matrix.Translation(centre + look * size * 4) @ rot.to_4x4()
    scene.collection.objects.link(cam_obj)
    scene.camera = cam_obj

    # Soft key from the upper left, a cool fill from the right, a rim from behind.
    for direction, power, spread, color in (
        ((-0.35, -0.75, 1.25), 13, 0.75, (1, 0.965, 0.92)),
        ((1.3, -0.35, 0.7), 4.2, 1.3, (0.88, 0.94, 1)),
        ((0.9, 1.2, 0.5), 3.5, 0.8, (1, 1, 1)),
    ):
        light = bpy.data.lights.new("area", "AREA")
        light.energy, light.size, light.color = power * size * size, spread * size, color
        obj = bpy.data.objects.new("area", light)
        v = Vector(direction).normalized()
        obj.location = centre + v * size * 1.5
        obj.rotation_euler = v.to_track_quat("Z", "Y").to_euler()
        scene.collection.objects.link(obj)

    ground = bpy.data.meshes.new("ground")
    s = size * 4
    ground.from_pydata([(-s, -s, 0), (s, -s, 0), (s, s, 0), (-s, s, 0)], [], [(0, 1, 2, 3)])
    ground_obj = bpy.data.objects.new("ground", ground)
    ground_obj.location = (centre.x, centre.y, floor - 0.002 * size)
    ground_obj.is_shadow_catcher = True
    scene.collection.objects.link(ground_obj)

    world = bpy.data.worlds.new("world")
    world.use_nodes = True
    world.node_tree.nodes["Background"].inputs[0].default_value = (0.86, 0.92, 1, 1)
    world.node_tree.nodes["Background"].inputs[1].default_value = 0.55
    scene.world = world

    scene.render.engine = "CYCLES"
    c = scene.cycles
    prefs = bpy.context.preferences.addons["cycles"].preferences
    gpu = []
    for kind in ("OPTIX", "CUDA", "HIP", "ONEAPI", "METAL"):
        try:
            prefs.compute_device_type = kind
        except TypeError:  # not in this build
            continue
        prefs.get_devices()
        gpu = [d for d in prefs.devices if d.type == kind]
        if gpu:
            break
    for d in prefs.devices:
        d.use = d in gpu
    c.device = "GPU" if gpu else "CPU"
    c.samples, c.use_denoising = samples, True
    c.max_bounces, c.transparent_max_bounces, c.transmission_bounces = 12, 24, 12
    c.film_transparent_glass = True
    scene.render.film_transparent = True
    scene.render.resolution_x, scene.render.resolution_y = width, height
    # Standard keeps the colours as chosen; AgX faded every lit face towards white.
    scene.view_settings.view_transform = "Standard"
    scene.view_settings.exposure = -0.12
    scene.render.image_settings.file_format = "PNG"
    scene.render.image_settings.color_mode = "RGBA"
    scene.render.filepath = str(path)
    bpy.ops.render.render(write_still=True)

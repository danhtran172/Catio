"""The things of the room that come from Blender, in the light of `diorama.rs`, for `res/room`.
Run it with: blender -b --factory-startup --python art/room.py -- OUT [NAME ...]

Blender finds out what one sees, which way it looks, and what stands in the way of the light. How bright that is,
is worked out here, with the same numbers as in `diorama.rs`, so that old and new things stand in one room.
In the axes of the room: x to the right, y up, z towards you."""
import math
import os
import sys

import numpy as np

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from common import *  # noqa: E402,F403
from kit import V, cat  # noqa: E402

ABOVE = 0.33
SIN, COS = math.sin(ABOVE), math.cos(ABOVE)
LEFT, TOP, WIDE, HIGH = -190.0, 196.0, 380.0, 230.0
# Dots of a picture for one unit, and how many times finer it is rendered.
FINE, MORE = 2, 3
GREY = 0.5
FRAMES = {
    "curtain": (-92, 178, 134, 102), "rug": (-92, 26, 146, 50), "closet": (-180, 142, 140, 142), "tree": (84, 98, 106, 122),
    "picture": (-162, 190, 80, 62), "shelf": (30, 160, 120, 64), "corner": (14, 118, 122, 116),
}
LAMP = np.array([33.0, 146.0, -58.0])
PANE = (-30.0, 112.0, -80.0, 34.0, 30.0)
unit = lambda *v: np.array(v) / np.linalg.norm(v)
KEY, SUN, EYE = unit(-0.42, 0.74, 0.62), unit(-0.32, 0.98, -0.62), np.array([0, SIN, COS])
FAR = 200.0


# ---- What things are made of ----

def rgb(c):
    """0xrrggbb as light, as the room counts it."""
    return tuple(((c >> s & 255) / 255) ** 2.2 for s in (16, 8, 0)) if isinstance(c, int) else tuple(c)


def mix(a, b, t):
    a, b = rgb(a), rgb(b)
    t = min(max(t, 0.0), 1.0)
    return tuple(x + (y - x) * t for x, y in zip(a, b))


def _put(o, colour, how):
    me = o.data
    n = len(me.vertices)
    at = [V(v.co.x, v.co.z, -v.co.y) for v in me.vertices]
    for name, f in (("col", colour), ("how", how)):
        a = me.attributes.get(name) or me.attributes.new(name, "FLOAT_COLOR", "POINT")
        flat = np.ones((n, 4), np.float32)
        flat[:, : len(f(at[0]))] = [f(p) for p in at]
        a.data.foreach_set("color", flat.ravel())
    return o


def col(o, c, gloss=0.12, stuff="paint", own=(0.0, 0.0)):
    """It keeps this colour: a number, or what a point says. `own`: how much it shines by itself, by day and by night."""
    for q in o if isinstance(o, (list, tuple)) else [o]:
        f = (lambda p: rgb(c(p))) if callable(c) else (lambda p, k=rgb(c): k)
        _put(q, f, lambda p: (0.0, gloss, own[0], own[1]))
        q.data.materials.clear()
        q.data.materials.append(stuffed(stuff))
    return o


def dyed(o, k=1.0, gloss=0.0, stuff="felt"):
    """It takes the colour you choose, this much lighter or darker."""
    for q in o if isinstance(o, (list, tuple)) else [o]:
        f = (lambda p: (GREY * max(k(p), 0.0),) * 3) if callable(k) else (lambda p: (GREY * k,) * 3)
        _put(q, f, lambda p: (1.0, gloss, 0.0, 0.0))
        q.data.materials.clear()
        q.data.materials.append(stuffed(stuff))
    return o


def both(o, colour, k, mine, gloss=0.0, stuff="felt"):
    """Some of it is dyed, and some is not: `mine(p)` says where it takes your colour."""
    _put(o, lambda p: (GREY * (k(p) if callable(k) else k),) * 3 if mine(p) else rgb(colour(p) if callable(colour) else colour), lambda p: (1.0 if mine(p) else 0.0, gloss, 0.0, 0.0))
    o.data.materials.clear()
    o.data.materials.append(stuffed(stuff))
    return o


def stuffed(kind):
    """White to the light. What it looks like goes past the light, into pictures of its own."""
    name = "stuff-" + kind
    if name in bpy.data.materials:
        return bpy.data.materials[name]
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    t = m.node_tree
    t.nodes.clear()
    new = t.nodes.new

    def link(a, b):
        t.links.new(a, b)

    def math_(op, a, b=0.0, c=None):
        n = new("ShaderNodeMath")
        n.operation = op
        for i, v in enumerate((a, b, c)):
            if v is None:
                continue
            if isinstance(v, (int, float)):
                n.inputs[i].default_value = v
            else:
                link(v, n.inputs[i])
        return n.outputs[0]

    at = new("ShaderNodeNewGeometry").outputs["Position"]

    def noisy(scale, detail=1.0, seed=0.0):
        s = scale if hasattr(scale, "__len__") else (scale,) * 3
        k = new("ShaderNodeMapping")
        k.inputs["Scale"].default_value = s
        k.inputs["Location"].default_value = (seed, seed * 1.7, seed * 0.3)
        link(at, k.inputs["Vector"])
        n = new("ShaderNodeTexNoise")
        n.inputs["Scale"].default_value = 1.0
        n.inputs["Detail"].default_value = detail
        link(k.outputs[0], n.inputs["Vector"])
        return math_("SUBTRACT", n.outputs[0], 0.5)

    bright, bumps, deep = None, None, 0.0
    if kind in ("felt", "cloth"):
        x = new("ShaderNodeSeparateXYZ")
        link(at, x.inputs[0])
        a = math_("SINE", math_("MULTIPLY", x.outputs[0], 3.4))
        b = math_("SINE", math_("MULTIPLY_ADD", x.outputs[2], 3.4, math_("MULTIPLY", x.outputs[1], -1.2)))
        w = math_("MULTIPLY", a, b)
        n = noisy(1.7)
        k = 2.0 if kind == "felt" else 1.0
        bright = math_("ADD", 1.0, math_("MULTIPLY", math_("MULTIPLY_ADD", w, 0.045, math_("MULTIPLY", n, 0.18)), k))
        bumps, deep = math_("MULTIPLY_ADD", w, 0.10, math_("MULTIPLY", n, 0.5)), 0.5
    elif kind.startswith("wood"):
        # Along x, y or z.
        s = {"woodx": (0.04, 0.45, 0.45), "wood": (0.45, 0.45, 0.04), "woody": (0.45, 0.45, 0.04), "woodz": (0.45, 0.04, 0.45)}[kind]
        a, b = noisy(s, 2.0), noisy([v * 3.4 if v > 0.1 else v * 2 for v in s], 1.0, 7.0)
        bright = math_("ADD", 1.0, math_("MULTIPLY_ADD", a, 0.55, math_("MULTIPLY", b, 0.16)))
        bumps, deep = math_("ADD", a, b), 0.12
    elif kind == "paint":
        bright = math_("ADD", 1.0, math_("MULTIPLY", noisy(0.5), 0.10))
    elif kind == "fluff":
        n = noisy(1.1, 3.0)
        bright = math_("ADD", 1.0, math_("MULTIPLY", n, 0.5))
        bumps, deep = n, 2.4
    elif kind == "soil":
        n = noisy(0.9, 3.0)
        bright = math_("ADD", 1.0, math_("MULTIPLY", n, 1.6))
        bumps, deep = n, 3.0

    normal = None
    if bumps is not None:
        b = new("ShaderNodeBump")
        b.inputs["Distance"].default_value = deep
        b.inputs["Strength"].default_value = 1.0
        link(bumps, b.inputs["Height"])
        normal = b.outputs[0]
    else:
        normal = new("ShaderNodeNewGeometry").outputs["Normal"]

    white = new("ShaderNodeBsdfDiffuse")
    white.inputs["Color"].default_value = (1, 1, 1, 1)
    link(normal, white.inputs["Normal"])
    out = new("ShaderNodeOutputMaterial")
    link(white.outputs[0], out.inputs["Surface"])

    def aov(name, value=None, colour=None):
        n = new("ShaderNodeOutputAOV")
        n.aov_name = name
        if value is not None:
            link(value, n.inputs["Value"])
        if colour is not None:
            link(colour, n.inputs["Color"])

    def vector(op, a, b):
        n = new("ShaderNodeVectorMath")
        n.operation = op
        link(a, n.inputs[0])
        if op == "SCALE":
            (link(b, n.inputs["Scale"]) if not isinstance(b, (int, float)) else setattr(n.inputs["Scale"], "default_value", b))
        else:
            n.inputs[1].default_value = b
        return n.outputs[0]

    c = new("ShaderNodeAttribute")
    c.attribute_name = "col"
    h = new("ShaderNodeAttribute")
    h.attribute_name = "how"
    aov("col", colour=vector("SCALE", c.outputs["Color"], bright) if bright is not None else c.outputs["Color"])
    aov("how", colour=h.outputs["Color"])
    aov("night", value=h.outputs["Alpha"])
    aov("pos", colour=vector("ADD", vector("SCALE", at, 1 / (2 * FAR)), (0.5, 0.5, 0.5)))
    aov("nor", colour=vector("ADD", vector("SCALE", normal, 0.5), (0.5, 0.5, 0.5)))
    for i, far in enumerate((5.0, 16.0, 40.0)):
        a = new("ShaderNodeAmbientOcclusion")
        a.samples = 2
        a.inputs["Distance"].default_value = far
        link(normal, a.inputs["Normal"])
        aov("ao%d" % i, value=a.outputs["AO"])
    return m


# ---- The room around it ----

def shell():
    """What the thing throws its shadow on, and what takes light from it. The wall has a hole where the window is."""
    out = []
    px, py, _, wx, wy = PANE
    add = lambda x, y, z, hx, hy, hz, r, c, yours=False: out.append((dyed if yours else col)(box("shell", tuple(cat(x, y, z)), (hx * 2, hz * 2, hy * 2), max(r, 0.05)), c))
    wall = []
    for x0, x1, y0, y1 in ((-180, px - wx, -2, 174), (px + wx, 180, -2, 174), (px - wx, px + wx, -2, py - wy), (px - wx, px + wx, py + wy, 174)):
        add((x0 + x1) / 2, (y0 + y1) / 2, -86, (x1 - x0) / 2, (y1 - y0) / 2, 6, 0, 1.0, True)
        wall.append(out[-1])
    TRIM, WHITE = 0xF2E3C6, 0xFBF1DC
    for x in (-184, 184):
        add(x, 82, -66, 6, 94, 25, 3, TRIM)
    add(0, -20, -13, 189, 20, 79, 4, lambda p: 1.0 if p.y > -2.5 else 0.36, True)
    add(0, 172.5, -85, 182, 3.4, 8, 2.4, TRIM)
    add(0, 44, -77.5, 179, 1.9, 2.6, 1.3, TRIM)
    add(0, 4.4, -77.5, 179, 4.4, 2.6, 1.3, TRIM)
    add(px, py, -89, wx + 6, wy + 6, 1, 0, 0xA9D8E6)
    for s in (-1, 1):
        add(px + s * (wx + 1), py, -79, 3.4, wy + 4.4, 3.8, 1.6, WHITE)
        add(px, py + s * (wy + 1), -79, wx + 4.4, 3.4, 3.8, 1.6, WHITE)
    add(px, py, -81, 1.5, wy, 2, 0.8, WHITE)
    add(px, py + 5, -81, wx, 1.5, 2, 0.8, WHITE)
    add(px, py - wy - 5, -70, wx + 9, 2.6, 11, 1.7, WHITE)
    out.append(col(tube("rod", [cat(px - wx - 14, py + wy + 9, -68), cat(px + wx + 14, py + wy + 9, -68)], 1.6, 24), 0x8A5A33))
    for s in (-1, 1):
        out.append(col(ball("rod", cat(px + s * (wx + 15), py + wy + 9, -68), 3.4), 0x8A5A33))
    add(80, 100, -67, 42, 2.4, 12, 1.4, 0xA86F3F)
    for x in (-30, 30):
        add(80 + x, 94.6, -72, 1.7, 5.4, 7, 1.2, 0x8A5A33)
    # The chest of toys.
    add(-38, 13.6, -56, 28.8, 13.6, 16.8, 1.8, 0xDC5F45)
    for o in wall:
        # The light comes in through the window as if there were no wall around it. Where it falls is worked out.
        o.visible_shadow = True
    return out


def lights():
    groups = bpy.context.view_layer.lightgroups
    for name, way, wide in (("key", KEY, 7.0), ("sun", SUN, 5.0)):
        d = bpy.data.lights.new(name, "SUN")
        d.energy, d.angle = math.pi, math.radians(wide * 1.6)
        o = bpy.data.objects.new(name, d)
        o.rotation_mode = "QUATERNION"
        o.rotation_quaternion = cat(*way).to_track_quat("Z", "Y")
        bpy.context.scene.collection.objects.link(o)
        groups.add(name=name)
        o.lightgroup = name
    d = bpy.data.lights.new("lamp", "POINT")
    d.energy, d.shadow_soft_size = 4 * math.pi * math.pi * 1000, 5.0
    o = bpy.data.objects.new("lamp", d)
    o.location = cat(*LAMP)
    bpy.context.scene.collection.objects.link(o)
    groups.add(name="lamp")
    o.lightgroup = "lamp"


# ---- Taking the picture ----

AOVS = {"col": "COLOR", "how": "COLOR", "pos": "COLOR", "nor": "COLOR", "night": "VALUE", "ao0": "VALUE", "ao1": "VALUE", "ao2": "VALUE"}
TEMP = os.path.join(os.environ.get("TEMP", "."), "catio-room-%d.exr" % os.getpid())


def studio():
    s = fresh(int(os.environ.get("SAMPLES", "40")))
    s.cycles.use_denoising = False
    s.cycles.max_bounces = 0
    s.cycles.use_adaptive_sampling = False
    s.cycles.pixel_filter_type = "BOX"
    s.render.use_persistent_data = False
    im = s.render.image_settings
    if hasattr(im, "media_type"):
        im.media_type = "MULTI_LAYER_IMAGE"
    im.file_format = "OPEN_EXR_MULTILAYER"
    im.color_depth = "32"
    s.world.use_nodes = True
    for n in s.world.node_tree.nodes:
        if n.type == "BACKGROUND":
            n.inputs["Color"].default_value = (0, 0, 0, 1)
    vl = bpy.context.view_layer
    for name, kind in AOVS.items():
        a = vl.aovs.add()
        a.name, a.type = name, kind
    cam = bpy.data.objects.new("cam", bpy.data.cameras.new("cam"))
    cam.data.type = "ORTHO"
    cam.data.clip_end = 2000
    cam.rotation_mode = "QUATERNION"
    cam.rotation_quaternion = cat(*EYE).to_track_quat("Z", "Y")
    s.collection.objects.link(cam)
    s.camera = cam
    lights()
    return s


def shoot(frame, fine=FINE * MORE):
    """Everything about every dot, as one dictionary."""
    import OpenImageIO as oiio
    s = bpy.context.scene
    x, top, w, h = frame
    s.render.resolution_x, s.render.resolution_y, s.render.resolution_percentage = round(w * fine), round(h * fine), 100
    s.camera.data.ortho_scale = max(w, h)
    up = np.array([0, COS, -SIN])
    s.camera.location = cat(*(np.array([x + w / 2, 0, 0]) + up * (top - h / 2) + EYE * 700))
    s.render.filepath = TEMP
    bpy.ops.render.render(write_still=True)
    out = {}
    f = oiio.ImageInput.open(TEMP)
    i = 0
    while f.seek_subimage(i, 0):
        spec = f.spec()
        px = np.asarray(f.read_image(i, 0, 0, spec.nchannels, "float")).reshape(spec.height, spec.width, spec.nchannels)
        for c, name in enumerate(spec.channelnames):
            out[name.replace("ViewLayer.", "")] = px[..., c]
        i += 1
    f.close()
    os.remove(TEMP)
    return out


def tone(v):
    v = v * (1 + v * 0.12) / (1 + v * 0.34)
    return np.clip(v * 1.12, 0, 1) ** (1 / 2.2)


def lit(px):
    """By day and by night: how bright every dot is, before `tone`, how much of it there is, and how much of it takes your colour."""
    a = px["Combined.A"]
    k = 1 / np.maximum(a, 1e-4)
    of = lambda n, cs="RGB": np.stack([px.get("%s.%s" % (n, c), px.get("%s.%s" % (n, c.lower()))) * k for c in cs], -1)
    one = lambda n: next(v for q, v in px.items() if q.split(".")[0] == n) * k
    # Blender's axes to those of the room.
    turn = lambda v: np.stack([v[..., 0], v[..., 2], -v[..., 1]], -1)
    p = turn((of("pos", "RGB") - 0.5) * 2 * FAR)
    n = turn(of("nor", "RGB") * 2 - 1)
    n /= np.maximum(np.linalg.norm(n, axis=-1, keepdims=True), 1e-4)
    c = np.clip(of("col"), 0, 1)
    how = of("how")
    dye, gloss, own = how[..., 0:1], how[..., 1:2], (how[..., 2:3], one("night")[..., None])
    open_ = (0.34 * one("ao0") + 0.38 * one("ao1") + 0.28 * one("ao2"))[..., None]
    key, sun, lamp = (np.clip(of("Combined_" + g, "R"), 0, None) for g in ("key", "sun", "lamp"))
    high = 0.5 + 0.5 * n[..., 1:2]
    shine = lambda l: np.clip((n * ((l + EYE) / np.linalg.norm(l + EYE, axis=-1, keepdims=True))).sum(-1, keepdims=True), 0, 1) ** 36
    px_, py_, pz_, wx, wy = PANE
    t = (pz_ - p[..., 2:3]) / SUN[2]
    dx, dy = np.abs(p[..., 0:1] + SUN[0] * t - px_), p[..., 1:2] + SUN[1] * t - py_
    soft = lambda d: np.clip(0.5 + d / 5, 0, 1)
    sunny = soft(wx - dx) * soft(wy - np.abs(dy)) * soft(dx - 2.5) * soft(np.abs(dy - wy * 0.146) - 2.5) * (p[..., 2:3] > pz_ + 14) * sun
    day = np.array([0.50, 0.55, 0.60]) * open_ * (0.55 + 0.45 * high) + np.array([0.20, 0.13, 0.07]) * open_ * (1 - high) * np.clip(1 - p[..., 1:2] / 200, 0, None)
    day = day + np.array([0.72, 0.65, 0.54]) * key + np.array([1.0, 0.78, 0.42]) * sunny * 0.85
    to = LAMP - p
    d = np.maximum(np.linalg.norm(to, axis=-1, keepdims=True), 1.0)
    l = to / d
    facing = np.clip((n * l).sum(-1, keepdims=True), 0, 1)
    got = np.clip(lamp * d * d / 1000, 0, 1)
    there = np.where(facing > 0.08, np.clip(got / np.maximum(facing, 0.08), 0, 1), 0.6 * open_)
    k = 1 / (1 + (d / 125) ** 2)
    night = np.array([0.10, 0.13, 0.26]) * open_ * (0.6 + 0.4 * high) + np.array([0.12, 0.16, 0.30]) * key + np.array([0.30, 0.42, 0.85]) * sunny * 0.75
    night = night + np.array([1.45, 0.92, 0.42]) * (k * (0.25 + 0.75 * facing) * there + k * 0.16 * open_)
    sparks = (shine(KEY) * key, shine(l) * there * k)
    return [tone(c * light + spark * gloss * 0.5 + o * c) for light, spark, o in zip((day, night), sparks, own)], a[..., None], np.clip(dye, 0, 1)


def small(v, by=MORE):
    h, w = v.shape[0] // by, v.shape[1] // by
    return v[: h * by, : w * by].reshape(h, by, w, by, -1).mean((1, 3))


def hide(objects, on):
    for o in objects:
        o.visible_camera = not on


_bare = {}


def save(path, dots):
    """Premultiplied red, green, blue, alpha from 0 to 1, as the picture that `sheet.rs` reads."""
    import OpenImageIO as oiio
    a = dots[..., 3:4]
    rgb_ = np.where(a > 0, dots[..., :3] / np.maximum(a, 1e-5), 0)
    px = (np.concatenate([np.clip(rgb_, 0, 1), a], -1) * 255 + 0.5).astype(np.uint8).copy()
    f = oiio.ImageOutput.create(path)
    spec = oiio.ImageSpec(px.shape[1], px.shape[0], 4, "uint8")
    spec.attribute("oiio:UnassociatedAlpha", 1)
    spec.attribute("png:compressionLevel", 9)
    spec.alpha_channel = 3
    f.open(path, spec)
    f.write_image(px)
    f.close()


def take(slot, name, make, out):
    s = bpy.context.scene
    frame = FRAMES[slot]
    room = [o for o in s.objects if o.name.startswith(("shell", "rod"))]
    if slot not in _bare:
        hide(room, False)
        _bare[slot] = lit(shoot(frame))[0]
    before = set(s.objects)
    parts = make() or {}
    mine = [o for o in s.objects if o not in before]
    moving = [o for q in parts.values() for o in q]
    still = [o for o in mine if o not in moving]

    def cells(seen):
        hide(room, True)
        for o in mine:
            o.visible_camera = o in seen
        bright, a, dye = lit(shoot(frame))
        return [[small(np.concatenate([v * a * q, a * q], -1)) for q in (1 - dye, dye)] for v in bright]

    w, h = frame[2] * FINE, frame[3] * FINE
    y, x = np.mgrid[0:h, 0:w]
    # The shadow ends softly before the picture does.
    edge = np.clip(np.minimum.reduce([x + 1, y + 1, w - x, h - y]) / (10 * FINE), 0, 1)

    def shades():
        """What all that is there takes from the light of the room, by day and by night."""
        hide(room, False)
        hide(mine, True)
        out = []
        for with_, bare in zip(lit(shoot(frame))[0], _bare[slot]):
            a, b = small(with_).sum(-1), small(bare).sum(-1)
            dark = np.clip(1 - (a + 1 / 255) / (b + 1 / 255), 0, 0.85) * edge
            shade = np.zeros((h, w, 4))
            # Without the grain that is left where there is hardly any.
            q = np.pad(dark, 2, "edge")
            blur = sum(k * l * q[2 + j : 2 + j + h, 2 + i : 2 + i + w] for j, k in zip(range(-2, 3), (1, 4, 6, 4, 1)) for i, l in zip(range(-2, 3), (1, 4, 6, 4, 1))) / 256
            shade[..., 3] = np.minimum(blur * np.clip((blur - 0.008) / 0.024, 0, 1), 0.85)
            out.append(shade)
        return out

    def sheet(name, seen, dark):
        save(os.path.join(out, "%s-%s.png" % (slot, name)), np.concatenate([np.concatenate(c + [d], 1) for c, d in zip(cells(seen), dark)], 0))

    sheet(name, mine, shades())
    if parts:
        # What moves about leaves no dark place behind, neither on the rest nor on the wall.
        for o in moving:
            o.hide_render = True
        sheet(name + "-body", still, shades())
        for o in moving:
            o.hide_render = False
    for part, seen in parts.items():
        sheet("%s-%s" % (name, part), seen, [np.zeros((h, w, 4))] * 2)
    for o in mine:
        bpy.data.objects.remove(o, do_unlink=True)
    for m in [m for m in bpy.data.meshes if not m.users]:
        bpy.data.meshes.remove(m)
    print("made", slot, name, flush=True)


if __name__ == "__main__":
    import house
    OUT, ONLY = ARGS[0], ARGS[1:]
    os.makedirs(OUT, exist_ok=True)
    studio()
    shell()
    for (slot, name), make in house.THINGS.items():
        if not ONLY or slot in ONLY or "%s-%s" % (slot, name) in ONLY:
            try:
                take(slot, name, make, OUT)
            except Exception:
                import traceback
                traceback.print_exc()
                for o in [o for o in bpy.context.scene.objects if o.type == "MESH" and not o.name.startswith(("shell", "rod"))]:
                    bpy.data.objects.remove(o, do_unlink=True)

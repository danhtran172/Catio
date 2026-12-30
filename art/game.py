"""What the little games at the stove are made of, modelled and painted in Blender: blender -b --factory-startup --python art/game.py -- [NAME ...]

One unit is one unit of the cat. Things stand on z = 0 and are seen from the front, a little from above; the lamp is up on the left, as it is for the cat.
"""
import math
import os
import random
import sys

import bpy
import numpy as np
from mathutils import Matrix, Vector, noise

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from common import *  # noqa: E402,F403

TAU = math.tau
ONLY = ARGS
GAME, KITCHEN = os.path.join(RES, "game"), os.path.join(RES, "kitchen")
MATS = {}


def paint(o, colour, rough=0.55, metal=0.0, coat=0.0, soft=0.0, glass=0.0, alpha=1.0, bump=None, spots=None):
    """`spots(point)` mixes in other colours, point by point."""
    m = bpy.data.materials.new("m")
    m.use_nodes = True
    n, l = m.node_tree.nodes, m.node_tree.links
    p = next(x for x in n if x.type == "BSDF_PRINCIPLED")
    p.inputs["Base Color"].default_value = (*lin(colour), 1)
    p.inputs["Roughness"].default_value = rough
    p.inputs["Metallic"].default_value = metal
    p.inputs["Coat Weight"].default_value = coat
    p.inputs["Coat Roughness"].default_value = 0.12
    p.inputs["Subsurface Weight"].default_value = soft
    p.inputs["Subsurface Scale"].default_value = 1.2
    p.inputs["Transmission Weight"].default_value = glass
    p.inputs["Alpha"].default_value = alpha
    if bump:
        size, much = bump
        t = n.new("ShaderNodeTexNoise")
        t.inputs["Scale"].default_value = size
        t.inputs["Detail"].default_value = 3
        c = n.new("ShaderNodeTexCoord")
        b = n.new("ShaderNodeBump")
        b.inputs["Strength"].default_value = much
        b.inputs["Distance"].default_value = 0.5
        l.new(c.outputs["Object"], t.inputs["Vector"])
        l.new(next(x for x in t.outputs if x.type == "VALUE"), b.inputs["Height"])
        l.new(b.outputs["Normal"], p.inputs["Normal"])
    if spots:
        a = o.data.color_attributes.new("c", "FLOAT_COLOR", "POINT")
        for i, v in enumerate(o.data.vertices):
            a.data[i].color = (*spots(v.co), 1)
        x = n.new("ShaderNodeAttribute")
        x.attribute_name = "c"
        l.new(x.outputs["Color"], p.inputs["Base Color"])
    o.data.materials.clear()
    o.data.materials.append(m)
    return o


def mixed(a, b, t):
    t = min(max(t, 0), 1)
    return tuple(x + (y - x) * t for x, y in zip(a, b))


def lathe(name, prof, n=96, sub=0):
    """Turned around the z axis: (radius, height) from the bottom to the top or round a wall."""
    f = lambda u, v: Vector((math.cos(u * TAU) * at(v)[0], math.sin(u * TAU) * at(v)[0], at(v)[1]))

    def at(v):
        x = v * (len(prof) - 1)
        i = min(int(x), len(prof) - 2)
        t = x - i
        return [prof[i][k] + (prof[i + 1][k] - prof[i][k]) * t for k in (0, 1)]
    return grid(name, f, n, len(prof) - 1)


def curve(pts, n=8):
    """A smooth line through points of any size, `n` steps from one to the next."""
    p = [np.array(q, "f8") for q in pts]
    at = lambda i: p[min(max(i, 0), len(p) - 1)]
    out = []
    for i in range(len(p) - 1):
        a, b, c, d = at(i - 1), at(i), at(i + 1), at(i + 2)
        for k in range(n):
            t = k / n
            out.append(0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t * t + (3 * b - a - 3 * c + d) * t ** 3))
    return [tuple(q) for q in out + [p[-1]]]


def move(o, at=(0, 0, 0), turn=(0, 0, 0), size=1.0):
    m = Matrix.Translation(at) @ Matrix.Rotation(turn[2], 4, "Z") @ Matrix.Rotation(turn[1], 4, "Y") @ Matrix.Rotation(turn[0], 4, "X") @ (Matrix.Diagonal((size, size, size, 1)) if not hasattr(size, "__len__") else Matrix.Diagonal((*size, 1)))
    o.data.transform(m)
    return o


def stage(wide, high, dots, up=None, tilt=20, top=False, samples=192, sun=2.6, sky=0.62):
    """`wide` times `high` units are seen, the origin `up` below the upper edge."""
    s = fresh(samples)
    s.world.use_nodes = True
    bg = next(n for n in s.world.node_tree.nodes if n.type == "BACKGROUND")
    bg.inputs["Color"].default_value = (1, 0.985, 0.96, 1)
    bg.inputs["Strength"].default_value = sky
    cam = bpy.data.objects.new("cam", bpy.data.cameras.new("cam"))
    cam.data.type = "ORTHO"
    cam.data.ortho_scale = max(wide, high)
    cam.data.sensor_fit = "AUTO"
    cam.data.clip_end = 1000
    a = math.radians(90 if top else tilt)
    # From where one looks, and what is up on the picture.
    eye = Vector((0, -math.cos(a), math.sin(a)))
    head = Vector((0, math.sin(a), math.cos(a)))
    cam.rotation_euler = (math.pi / 2 - a, 0, 0)
    up = high / 2 if up is None else up
    cam.location = eye * 300 + head * (up - high / 2)
    s.collection.objects.link(cam)
    s.camera = cam
    right = Vector((1, 0, 0))
    lamp = right * -0.46 + head * 0.72 + eye * 0.52
    k = bpy.data.objects.new("sun", bpy.data.lights.new("sun", "SUN"))
    k.data.energy, k.data.angle = sun, 0.5
    k.data.color = (1, 0.97, 0.91)
    k.rotation_euler = lamp.to_track_quat("Z", "Y").to_euler()
    s.collection.objects.link(k)
    s.render.resolution_x, s.render.resolution_y = round(wide * dots), round(high * dots)
    return s


def shoot(path):
    s = bpy.context.scene
    os.makedirs(os.path.dirname(path), exist_ok=True)
    s.render.filepath = path
    bpy.ops.render.render(write_still=True)
    print("DREW", os.path.relpath(path, RES), os.path.getsize(path))


def paw(at, k, colour, normal=0.0, high=0.35, **how):
    """The print of a paw on something that looks towards you, or up if `normal` is a quarter turn."""
    for x, y, rx, ry in ((0, -0.40, 0.72, 0.56), (-0.96, 0.28, 0.28, 0.37), (-0.36, 0.84, 0.29, 0.40), (0.36, 0.84, 0.29, 0.40), (0.96, 0.28, 0.28, 0.37)):
        o = ball("paw", (0, 0, 0), (rx * k, high, ry * k), 4)
        move(o, (x * k, 0, y * k))
        move(o, at, (-normal, 0, 0))
        paint(o, colour, **how)


# ---- Food that falls ----

def biscuit(kind):
    """Dry food as a cat likes it: a fish, a ring, a cross."""
    def f(u, v):
        a, b = u * TAU, v * TAU
        if kind == 0:
            r = 4.2 + 0.0 * a
        elif kind == 1:
            r = 4.0 + 0.95 * math.cos(3 * a + 0.5)
        else:
            r = 3.9 + 0.75 * math.cos(4 * a)
        ring = r * 0.60
        t = r * 0.52 + 0.4
        x, y = math.copysign(abs(math.cos(b)) ** 0.9, math.cos(b)), math.sin(b)
        q = ring + x * t
        q = max(q, 0.55 if kind == 0 else 0.12)
        p = Vector((math.cos(a) * q, y * 1.9, math.sin(a) * q))
        return p * (1 + 0.05 * noise.noise(p * 0.5 + Vector((kind * 9, 0, 0))))
    o = grid("biscuit", f, 110, 48, (True, True))
    # Baked: darker where it stands out.
    c = lambda p: mixed(lin(0xc98a4b), lin(0x9a5f2e), 0.5 + 0.9 * noise.noise(p * 0.55) + 0.25 * noise.noise(p * 1.9))
    paint(o, 0, rough=0.8, bump=(2.2, 0.55), spots=c)
    rnd = random.Random(kind)
    for _ in range(9):
        a, q = rnd.random() * TAU, 2.0 + rnd.random() * 1.7
        paint(ball("seed", (math.cos(a) * q, -1.75 + abs(q - 2.5) * 0.35, math.sin(a) * q), (0.24, 0.16, 0.24), 2), 0xe9c48c, rough=0.7)


def fish(long, high, back, belly, fin, marks=None, eye=1.0, smile=True):
    """It looks to the right, its middle at the origin."""
    prof = curve([(-0.52, 0.10, 0.05), (-0.42, 0.13, 0.07), (-0.25, 0.27, 0.17), (0.0, 0.42, 0.27), (0.22, 0.43, 0.28), (0.40, 0.31, 0.22), (0.49, 0.15, 0.12), (0.52, 0.02, 0.02)], 9)

    def body(u, v):
        i = min(int(v * (len(prof) - 1)), len(prof) - 1)
        x, h, t = prof[i]
        a = u * TAU
        c, s = math.cos(a), math.sin(a)
        lift = 0.03 * math.cos(x * 5)
        return Vector((x * long, c * t * high * 1.15, (s * h * (1.0 if s > 0 else 0.92) + lift) * high))
    o = grid("fish", body, 80, len(prof) - 1, (True, False), True)
    b, w = lin(back), lin(belly)

    def spots(p):
        z, x = p.z / high, p.x / long
        c = mixed(w, b, smoothstep(-0.13, 0.05, z + 0.03 * math.sin(x * 14)))
        c = mixed(c, tuple(v * 0.62 for v in b), smoothstep(0.18, 0.42, z) * 0.8)
        # Where the gills are.
        g = abs(x - 0.235 + 0.35 * z * z)
        c = mixed(c, tuple(v * 0.55 for v in b), (1 - smoothstep(0.004, 0.013, g)) * (1 - smoothstep(0.18, 0.25, abs(z - 0.02))) * 0.75)
        return marks(c, x, z) if marks else c
    paint(o, 0, rough=0.32, coat=0.5, soft=0.08, spots=spots)

    def blade(pts, root, thick=0.05, bend=0.0):
        """A fin between a line and its root, with rays."""
        edge = curve(pts, 10)
        n = len(edge) - 1

        def f(u, v):
            q, a = v, u * TAU
            side = math.cos(a)
            t = 0.5 + 0.5 * math.copysign(abs(math.sin(a)) ** 0.6, math.sin(a))
            e = edge[round(q * n)]
            r0 = root[0]
            r1 = root[1]
            base = (r0[0] + (r1[0] - r0[0]) * q, r0[1] + (r1[1] - r0[1]) * q)
            ray = 0.018 * math.cos(q * 34) * math.sin(math.pi * min(1, t * 1.05))
            thin = thick * (1 - 0.75 * t) + 0.004
            return Vector(((base[0] + (e[0] - base[0]) * t) * long, (side * thin + ray + bend * t * t) * high, (base[1] + (e[1] - base[1]) * t) * high))
        o = grid("fin", f, 40, n, (True, False), True)
        d = lin(fin)
        return paint(o, 0, rough=0.4, coat=0.3, soft=0.1, spots=lambda p: mixed(d, tuple(v * 0.55 for v in d), 0.35 + 0.4 * math.sin(p.x * 3 / long * 20)))
    blade([(-0.50, 0.16), (-0.62, 0.46), (-0.78, 0.60), (-0.76, 0.34), (-0.68, 0.06), (-0.76, -0.24), (-0.76, -0.46), (-0.62, -0.32), (-0.50, -0.04)], ((-0.45, 0.13), (-0.45, 0.0)))
    blade([(0.14, 0.40), (0.02, 0.66), (-0.14, 0.72), (-0.13, 0.52), (-0.24, 0.40), (-0.27, 0.30)], ((0.14, 0.36), (-0.25, 0.22)))
    blade([(-0.02, -0.36), (-0.12, -0.60), (-0.22, -0.56), (-0.20, -0.36)], ((0.02, -0.30), (-0.20, -0.22)))
    # The one on its side stands off a little.
    p = blade([(0.10, 0.02), (-0.02, 0.06), (-0.13, 0.0), (-0.12, -0.14), (0.02, -0.18), (0.11, -0.12)], ((0.13, -0.01), (0.13, -0.09)), 0.05)
    move(p, (0, -0.31 * high, 0), (0, 0, -0.25))
    r = 0.105 * high * eye
    x, z = 0.355 * long, 0.10 * high
    y = -0.225 * high
    paint(ball("white", (x, y, z), (r, r * 0.62, r), 4), 0xfffaf0, rough=0.2, coat=1)
    paint(ball("black", (x + r * 0.10, y - r * 0.34, z), (r * 0.66, r * 0.42, r * 0.66), 4), 0x1d1a1e, rough=0.08, coat=1)
    paint(ball("light", (x - r * 0.10, y - r * 0.74, z + r * 0.26), (r * 0.20, r * 0.10, r * 0.20), 3), 0xffffff, rough=0.3)
    if smile:
        paint(tube("mouth", [((0.505 - 0.075 * t) * long, (-0.055 - 0.13 * t) * high, (-0.075 - 0.05 * math.sin(t * 2.6)) * high) for t in np.linspace(0, 1, 10)], 0.012 * high, 8), 0x53282a, rough=0.6)


def cucumber():
    n = 60

    def body(u, v):
        x = (v - 0.5) * 2
        a = u * TAU
        r = 5.0 * max(0.0, 1 - abs(x) ** 5.0) ** 0.5 * (1 + 0.05 * x)
        r *= 1 + 0.022 * math.cos(9 * a)
        return Vector((x * 13.2, math.cos(a) * r, math.sin(a) * r + 1.1 * (1 - x * x) - 0.55))
    o = grid("cucumber", body, 144, n * 2, (True, False), True)
    dark, light = lin(0x2f6b34), lin(0x7fb85a)

    def spots(p):
        a = math.atan2(p.z - 1.1 * (1 - (p.x / 13.2) ** 2) + 0.55, p.y)
        s = 0.5 + 0.5 * math.cos(9 * a + 0.4 * math.sin(p.x * 0.5))
        c = mixed(dark, light, smoothstep(0.62, 0.95, s) * 0.62 * (1 - smoothstep(8, 13, abs(p.x)) * 0.3))
        return mixed(c, lin(0xb9d67c), smoothstep(10.5, 13.4, p.x) * 0.6)
    paint(o, 0, rough=0.34, coat=0.45, spots=spots)
    rnd = random.Random(4)
    for _ in range(46):
        x, a = rnd.uniform(-10.8, 10.8), rnd.uniform(math.pi, TAU)
        r = 5.0 * (1 - abs(x / 13.2) ** 5) ** 0.5
        paint(ball("wart", (x, math.sin(a) * r, math.cos(a) * r + 1.1 * (1 - (x / 13.2) ** 2) - 0.55), 0.30, 2), 0xa9cf7a, rough=0.5)
    paint(tube("stalk", [(-12.6 - t * 2.4, 0, -0.5 + t * t * 1.4) for t in np.linspace(0, 1, 8)], [0.95 - 0.25 * t for t in np.linspace(0, 1, 8)], 12), 0x6f9a45, rough=0.7)


# ---- Coins ----

def coin():
    """Around the y axis, its face towards you, as large as 10."""
    prof = curve([(0, 0.9), (4.0, 0.92), (6.6, 0.9), (7.2, 0.95), (7.7, 1.55), (8.6, 1.75), (9.5, 1.55), (10.0, 0.9), (10.0, 0), (10.0, -0.9), (9.4, -1.5), (0, -1.5)], 6)
    o = lathe("coin", prof[::-1], 180)
    for v in o.data.vertices:
        r = math.hypot(v.co.x, v.co.y)
        if r > 9.75:
            k = 1 + 0.010 * math.cos(math.atan2(v.co.y, v.co.x) * 45)
            v.co.x, v.co.y = v.co.x * k, v.co.y * k
    outwards(o)
    move(o, (0, 0, 0), (math.pi / 2, 0, 0))
    gold(o)
    return o


def gold(o, colour=0xf6bb35):
    return paint(o, colour, rough=0.30, metal=0.45, coat=0.7)


def coin_front():
    coin()
    paw((0, -0.85, -0.3), 3.55, 0xa3640f, high=0.75, rough=0.35, metal=0.35, coat=0.4)


def coin_flat():
    o = lathe("flat", curve([(0, 0), (9.0, 0), (9.9, 0.35), (10, 1.0), (10, 3.2), (9.9, 3.9), (9.2, 4.3), (8.2, 4.2), (7.6, 3.7), (7.0, 3.6), (0, 3.6)], 6), 200)
    for v in o.data.vertices:
        r = math.hypot(v.co.x, v.co.y)
        if r > 9.8:
            k = 1 + 0.012 * math.cos(math.atan2(v.co.y, v.co.x) * 40)
            v.co.x, v.co.y = v.co.x * k, v.co.y * k
    gold(o)
    paw((0, 0, 3.7), 3.5, 0xa3640f, normal=math.pi / 2, high=0.4, rough=0.35, metal=0.35)


# ---- The tin, from above ----

INNER = 47.0


def tin(food):
    can = lathe("can", curve([(50.5, -30), (52, -29), (52.6, -6), (53.6, -2.5), (54.4, 0.2), (53.8, 2.4), (51.8, 3.0), (49.8, 2.2), (49.0, 0), (48.6, -4), (48.6, -26)], 6), 160)
    paint(can, 0xc3cad1, rough=0.26, metal=0.85, coat=0.2)
    rnd = random.Random(3)
    if food == "pate":
        def f(u, v):
            a, r = u * TAU, v * 48.8
            x, y = math.cos(a) * r, math.sin(a) * r
            p = Vector((x, y, 0))
            # Smoothed with a spoon, in a swirl.
            z = -5.5 + 1.1 * math.sin(r * 0.42 - a * 1.0 + 0.6 * noise.noise(p * 0.05)) * smoothstep(3, 14, r) * (1 - smoothstep(40, 48, r)) + 0.9 * noise.noise(p * 0.13) + 0.35 * noise.noise(p * 0.5) - 1.6 * smoothstep(44, 48.8, r)
            return Vector((x, y, z))
        m = grid("pate", f, 220, 110, (True, False))
        c = lambda p: mixed(lin(0xd0866a), lin(0xb56a50), 0.5 + 1.0 * noise.noise(p * 0.16) + 0.4 * noise.noise(p * 0.7))
        paint(m, 0, rough=0.42, coat=0.25, soft=0.15, bump=(0.9, 0.35), spots=c)
        for i in range(34):
            a, r = i * 2.39996, 6.2 * math.sqrt(i + 0.6)
            kind = i % 3
            o = ball("bit", (0, 0, 0), (rnd.uniform(1.6, 2.6), rnd.uniform(1.3, 1.9), 1.3), 3)
            move(o, (math.cos(a) * r, math.sin(a) * r, -4.7), (rnd.uniform(-0.4, 0.4), rnd.uniform(-0.4, 0.4), rnd.random() * TAU))
            paint(o, (0xf0c3a4, 0xe8843f, 0x7fae5a)[kind], rough=0.4, coat=0.3, soft=0.2)
    else:
        paint(lathe("oil", [(0, -9), (48.8, -9)], 90), 0xe3b45e, rough=0.12, coat=0.6)
        # Flakes that lie side by side, each made of layers.
        for i in range(30):
            a, r = i * 2.39996 + 0.4, 7.9 * math.sqrt(i + 0.25)
            w, h = rnd.uniform(8.5, 11.5), rnd.uniform(6.0, 8.2)
            r = min(r, 41.0)
            shift = Vector((i * 7.0, 0, 0))

            def flake(u, v, w=w, h=h, shift=shift):
                q, b = u * TAU, (v - 0.5) * math.pi
                c = math.copysign(abs(math.cos(b)) ** 0.55, math.cos(b))
                x, y, z = math.cos(q) * c * w, math.sin(q) * c * h, math.sin(b) * 3.4
                n = noise.noise(Vector((x, y, z)) * 0.17 + shift)
                k = 1 + 0.16 * n
                layer = 0.45 * abs(math.sin(y * 0.95 + 0.9 * math.sin(x * 0.22) + n * 2)) if z > 0 else 0
                return Vector((x * k, y * k, z + layer * 1.4 + n * 0.9))
            o = grid("flake", flake, 72, 36)
            move(o, (math.cos(a) * r, math.sin(a) * r, -6.2 + rnd.uniform(-0.8, 0.9)), (rnd.uniform(-0.12, 0.12), rnd.uniform(-0.12, 0.12), rnd.random() * TAU))
            tone = rnd.random()
            paint(o, 0, rough=0.5, coat=0.2, soft=0.2, spots=lambda p, tone=tone: mixed(lin(0xeab79a), lin(0xc98468), 0.35 * tone + 0.55 * noise.noise(p * 0.2) + 0.4 * noise.noise(p * 0.8) + 0.2))


def lid(part):
    """Rolled up from the right to the left, as far as `part` of it."""
    edge = INNER * (1 - 2 * part)

    def lay(x, y, z):
        s = x - edge
        if s <= 0 or part == 0:
            return Vector((x, y, z))
        # A spiral that gets wider from turn to turn.
        a, r, left = 0.0, 4.6, s
        r = 4.6 + 0.9 * (s / 15)
        a = s / (4.6 + 0.45 * (s / 15))
        r2 = r - z
        return Vector((edge + math.sin(a) * r2, y, r - math.cos(a) * r2))

    def f(u, v):
        a, r = u * TAU, v * 2 * INNER if v < 0.5 else (1 - v) * 2 * INNER
        top = v < 0.5
        r = min(r, INNER)
        ridge = lambda q, w: math.exp(-((r - q) / w) ** 2)
        z = 0.75 * ridge(40, 1.3) - 0.55 * ridge(36.5, 1.5) + 0.6 * ridge(29, 1.4)
        return lay(math.cos(a) * r, math.sin(a) * r, z + (0.35 if top else -0.25))
    o = grid("lid", f, 260, 180)
    paint(o, 0xdde3e8, rough=0.24, metal=0.8, coat=0.25)
    if part < 0.99:
        # The ring to pull it with.
        def ring(u, v):
            a, b = u * TAU, v * TAU
            q = 7.2 + 1.7 * math.cos(b)
            x, y, z = math.cos(a) * q * 1.18, math.sin(a) * q, 1.5 + 1.0 * math.sin(b)
            return lay(27 + x, y, z)
        paint(grid("ring", ring, 90, 20, (True, True)), 0xc2cad2, rough=0.2, metal=0.9)
        paint(grid("rivet", lambda u, v: lay(37.2 + math.cos(u * TAU) * 3.1 * math.cos(v * 1.57), math.sin(u * TAU) * 3.1 * math.cos(v * 1.57), 0.7 + 2.2 * math.sin(v * 1.57)), 40, 12), 0xb3bcc5, rough=0.22, metal=0.9)


def cutter():
    """The blade on its handle. It points down on the picture, to the middle of the tin."""
    wheel = lathe("wheel", curve([(0, 1.2), (3.0, 1.2), (5.6, 0.35), (6.0, 0), (5.6, -0.35), (0, -1.0)], 5)[::-1], 120)
    for v in wheel.data.vertices:
        r = math.hypot(v.co.x, v.co.y)
        if r > 5.0:
            k = 1 - 0.06 * (0.5 + 0.5 * math.cos(math.atan2(v.co.y, v.co.x) * 16)) * (r - 5.0)
            v.co.x, v.co.y = v.co.x * k, v.co.y * k
    outwards(wheel)
    move(wheel, (0, -9.0, 2.5))
    paint(wheel, 0xd7dde3, rough=0.2, metal=0.9)
    paint(ball("axle", (0, -9.0, 4.0), (1.9, 1.9, 1.1), 4), 0x8d97a2, rough=0.25, metal=0.9)
    paint(box("neck", (0, -2.5, 4.4), (3.4, 12.0, 1.6), 0.7), 0xaeb7c0, rough=0.25, metal=0.9)

    def grip(u, v):
        a = u * TAU
        x, z = math.copysign(abs(math.cos(a)) ** 0.8, math.cos(a)), math.copysign(abs(math.sin(a)) ** 0.8, math.sin(a))
        end = max(0.0, 1 - abs(v * 2 - 1) ** 7) ** 0.5
        w = (3.7 + 0.55 * math.cos(v * TAU * 1.0 + 2.6)) * end
        return Vector((x * w, 1.5 + v * 14.5, 5.0 + z * 2.9 * end))
    paint(grid("grip", grip, 64, 60, (True, False), True), 0xe2574c, rough=0.35, coat=0.6)
    paint(tube("mark", [(0, 4.8, 8.0), (0, 12.8, 8.0)], 0.55, 12), 0xfff2dc, rough=0.5)


# ---- Water ----

def bubble():
    o = ball("bubble", (0, 0, 0), 4, 5)
    m = bpy.data.materials.new("m")
    m.use_nodes = True
    n, l = m.node_tree.nodes, m.node_tree.links
    p = next(x for x in n if x.type == "BSDF_PRINCIPLED")
    out = next(x for x in n if x.type == "OUTPUT_MATERIAL")
    n.remove(p)
    e, t, x, w = n.new("ShaderNodeEmission"), n.new("ShaderNodeBsdfTransparent"), n.new("ShaderNodeMixShader"), n.new("ShaderNodeLayerWeight")
    w.inputs["Blend"].default_value = 0.35
    e.inputs["Color"].default_value = (0.92, 0.98, 1, 1)
    k = n.new("ShaderNodeMath")
    k.operation = "MULTIPLY_ADD"
    k.inputs[1].default_value, k.inputs[2].default_value = 0.85, 0.10
    l.new(w.outputs["Facing"], k.inputs[0])
    l.new(k.outputs[0], x.inputs[0])
    l.new(t.outputs[0], x.inputs[1])
    l.new(e.outputs[0], x.inputs[2])
    l.new(x.outputs[0], out.inputs[0])
    o.data.materials.append(m)
    paint(ball("light", (-1.5, -3.4, 1.6), (0.85, 0.3, 0.6), 4), 0xffffff, rough=0.3)
    paint(ball("light", (1.5, -3.4, -1.7), (0.4, 0.2, 0.28), 4), 0xffffff, rough=0.3)


def net(high, lit):
    """A frame of bamboo with a net in it, 156 wide."""
    w, h, r = 78.0, high / 2, 11.0
    wood = 0xf2b233 if lit else 0xb09a80

    def way(t):
        """Once round the frame."""
        a, b = w - r, h - r
        parts = [2 * a, r * math.pi / 2, 2 * b, r * math.pi / 2] * 2
        s = t % 1 * sum(parts)
        for i, p in enumerate(parts):
            if s <= p or i == 7:
                break
            s -= p
        q = s / p if p else 0
        c = [(a, b), (a, -b), (-a, -b), (-a, b)]
        if i % 2 == 0:
            f, g = [((-a, h), (a, h)), None, ((w, b), (w, -b)), None, ((a, -h), (-a, -h)), None, ((-w, -b), (-w, b))][i]
            return Vector((f[0] + (g[0] - f[0]) * q, 0, f[1] + (g[1] - f[1]) * q))
        k = i // 2
        ang = math.pi / 2 - (k + q) * math.pi / 2
        return Vector((c[k][0] + math.cos(ang) * r, 0, c[k][1] + math.sin(ang) * r))
    n = 420
    ring = [1.95 + 0.38 * math.exp(-(((i / n * 18) % 1 - 0.5) / 0.055) ** 2) for i in range(n)]
    o = tube("frame", [way(i / n) for i in range(n)], ring, 20, True)
    base = lin(wood)
    paint(o, 0, rough=0.4, coat=0.4, spots=lambda p: mixed(base, tuple(v * 0.62 for v in base), 0.45 + 0.8 * noise.noise(p * 0.21)))
    # Strings, crossed and knotted.
    cell, cord = 10.4, 0xfff3d6 if lit else 0xe6ddcc
    inside = lambda x, z: abs(x) < w - 1 and abs(z) < h - 1 and (abs(x) < w - r or abs(z) < h - r or math.hypot(abs(x) - w + r, abs(z) - h + r) < r - 0.5)
    for s in (-1, 1):
        for i in range(-30, 31):
            pts = []
            for t in np.linspace(-h, h, 80):
                x = i * cell + s * t
                if inside(x, t):
                    pts.append((x, 1.0 + 0.4 * s * math.cos(t / cell * math.pi) + 1.6 * math.cos(x / w * 1.5) * math.cos(t / h * 1.5), t))
            if len(pts) > 3:
                paint(tube("cord", pts, 0.42, 8), cord, rough=0.85)
    for i in range(-30, 31):
        for j in range(-8, 9):
            x, z = i * cell / 2, j * cell / 2
            # They cross where both of them go through.
            if (i + j) % 2 == 0 and inside(x, z) and abs(z) < h - 2:
                paint(ball("knot", (x, 0.7 + 1.6 * math.cos(x / w * 1.5) * math.cos(z / h * 1.5), z), 0.85, 3), cord, rough=0.85)
    # Lashed to its line.
    for i in range(4):
        x = (i - 1.5) * 1.15
        paint(tube("lash", [(x, math.cos(a) * 2.75, h + math.sin(a) * 2.75) for a in np.linspace(0, TAU, 28, False)], 0.62, 8, True), 0xf6ead0 if lit else 0xd8cbb6, rough=0.9)


def pond(dark):
    """What is behind the fish: calm, so that one sees the fish."""
    wide, high = 312.0, 176.0
    s = stage(wide, high, 2.6, up=high / 2, tilt=4, samples=160, sun=1.3 if not dark else 0.55, sky=0.55 if not dark else 0.16)
    far, near = (0x2a4a5c, 0x1d3441) if dark else (0xd6eef4, 0x9ccfe0)
    back = grid("back", lambda u, v: Vector(((u - 0.5) * 420, 90, (v - 0.5) * 240)), 40, 60, (False, False))
    m = bpy.data.materials.new("m")
    m.use_nodes = True
    n, l = m.node_tree.nodes, m.node_tree.links
    out = next(x for x in n if x.type == "OUTPUT_MATERIAL")
    n.remove(next(x for x in n if x.type == "BSDF_PRINCIPLED"))
    e, a = n.new("ShaderNodeEmission"), n.new("ShaderNodeAttribute")
    a.attribute_name = "c"
    l.new(a.outputs["Color"], e.inputs["Color"])
    l.new(e.outputs[0], out.inputs[0])
    c = back.data.color_attributes.new("c", "FLOAT_COLOR", "POINT")

    def water(p):
        v = (p.z + 88) / 176
        k = mixed(lin(near), lin(far), v)
        # Light that comes down in broad shafts.
        x = p.x + (88 - p.z) * 0.32
        ray = sum(math.exp(-((x - q) / w) ** 2) * b for q, w, b in ((-105, 16, 0.8), (-52, 9, 0.5), (18, 22, 0.75), (92, 12, 0.55), (150, 18, 0.5)))
        return mixed(k, (1, 1, 1) if not dark else lin(0x6fa3b8), ray * smoothstep(-0.05, 0.95, v) * (0.34 if not dark else 0.22))
    for i, v in enumerate(back.data.vertices):
        c.data[i].color = (*water(v.co), 1)
    back.data.materials.append(m)
    # Everything further back takes the colour of the water.
    haze = lambda c, d: tuple(q + (w - q) * d for q, w in zip(lin(c), lin(near)))
    hexed = lambda c, d: sum(int(round((max(0, v) ** (1 / 2.2)) * 255)) << s for v, s in zip(haze(c, d), (16, 8, 0)))

    def sand(base, y, amp, seed, drop=0):
        def f(u, v):
            x, d = (u - 0.5) * 400, v * 46
            p = Vector((x * 0.012, d * 0.03, seed))
            return Vector((x, y - d, base + amp * noise.noise(p) - d * 0.16 - drop * v ** 3 + 0.55 * math.sin(d * 0.75 + 2.5 * noise.noise(p * 2.0) + x * 0.03)))
        return grid("sand", f, 260, 90, (False, False))
    paint(sand(-66, 70, 12, 1.0), hexed(0xe8d3a6, 0.62), rough=0.95)
    paint(sand(-74, 30, 8, 5.0, 26), hexed(0xecd6a6, 0.28), rough=0.95)
    rnd = random.Random(11)
    for x, y, r, z in ((-128, 24, 13, -74), (-112, 16, 7, -78), (118, 26, 15, -74), (136, 14, 9, -78), (98, 12, 5, -80), (-30, 40, 5, -76), (40, 42, 6, -76)):
        o = ball("stone", (0, 0, 0), (r * 1.25, r, r * 0.8), 5)
        for v in o.data.vertices:
            v.co *= 1 + 0.22 * noise.noise(v.co * (1.2 / r) + Vector((x, 0, 0)))
        move(o, (x, y, z), (0, 0, x))
        paint(o, hexed(0xa7a9a6 if r > 8 else 0xc4a98c, 0.36), rough=0.8, bump=(0.4, 0.4))

    def weed(x, y, tall, colour, lean, w):
        def f(u, v):
            a = u * TAU
            t = v
            k = w * math.sin(math.pi * min(1, 0.16 + 0.84 * t)) ** 0.7 * (1 - t ** 6)
            sway = lean * t * t * 16 + 3.2 * math.sin(t * 6.5 + x) * t
            return Vector((x + sway + math.cos(a) * k, y + math.sin(a) * k * 0.28, -80 + t * tall))
        paint(grid("weed", f, 20, 60, (True, False), True), hexed(colour, 0.34 if y < 40 else 0.6), rough=0.5, coat=0.2)
    for x, y, t, g, lean, w in ((-140, 30, 66, 0x4f9a63, 0.5, 3.4), (-133, 26, 88, 0x5caa6c, -0.3, 3.8), (-124, 34, 54, 0x3f8757, 0.9, 3.0), (-100, 44, 40, 0x5caa6c, 0.4, 2.6), (126, 34, 72, 0x4f9a63, -0.6, 3.4), (134, 30, 52, 0x3f8757, 0.3, 3.2), (112, 44, 46, 0x5caa6c, -0.9, 2.6), (-70, 62, 34, 0x4f9a63, 0.6, 2.4), (62, 62, 38, 0x4f9a63, -0.4, 2.4), (70, 60, 26, 0x3f8757, 0.6, 2.2)):
        weed(x, y, t, g, lean, w)
    # A little coral.
    for x, y, c, k in ((-88, 20, 0xe98a7a, 1.0), (84, 22, 0xf0a868, 0.85)):
        for i in range(7):
            a = (i - 3) * 0.30 + rnd.uniform(-0.1, 0.1)
            t = (11 + 5 * math.cos(a * 1.5) + rnd.uniform(-2, 2)) * k
            pts = [(x + math.sin(a) * t * q + 1.2 * math.sin(q * 5 + i), y + (i % 3 - 1) * 2, -80 + math.cos(a) * t * q) for q in np.linspace(0, 1, 12)]
            paint(tube("coral", pts, [(1.7 - 0.5 * q) * k for q in np.linspace(0, 1, 12)], 10), hexed(c, 0.26), rough=0.7)
            paint(ball("bud", pts[-1], 1.75 * k, 3), hexed(c, 0.12), rough=0.7)
    for x, y, r in ((-52, 12, 2.4), (22, 10, 2.0), (56, 14, 2.8), (-8, 16, 1.6), (4, 9, 2.2)):
        paint(move(ball("pebble", (0, 0, 0), (r * 1.4, r, r * 0.7), 3), (x, y, -80)), hexed((0xf2ede2, 0xd99b7c, 0xb9c4c9)[int(r * 10) % 3], 0.2), rough=0.5)
    s.render.film_transparent = False
    path = os.path.join(GAME, "pond-dark.png" if dark else "pond.png")
    shoot(path)
    corners(path, 14 * 2.6)


def corners(path, r):
    """Round, as the card around it, and soft at the edge."""
    im = bpy.data.images.load(path)
    w, h = im.size
    a = np.array(im.pixels[:], "f4").reshape(h, w, 4)
    y, x = np.mgrid[0:h, 0:w] + 0.5
    dx, dy = np.maximum(np.maximum(r - x, x - (w - r)), 0), np.maximum(np.maximum(r - y, y - (h - r)), 0)
    a[..., 3] = np.clip(r - np.hypot(dx, dy) + 0.5, 0, 1)
    im.alpha_mode = "STRAIGHT"
    im.pixels = a.ravel()
    im.filepath_raw = path
    im.file_format = "PNG"
    im.save()


# ---- Bowls and what is in the fridge ----

def bowl(food=None, full=3, pink=False):
    """`full` is how many thirds of it are left. A kitten has a `pink` one."""
    # How high it stands in the bowl, how far that is from the middle, and how much of a mound there is.
    level, reach, heap = [(0, 0, 0), (4.3, 10.4, 0.25), (6.3, 11.4, 0.55), (7.6, 11.9, 1)][full]
    glaze = 0xf2a3a6 if pink else 0x62c3cc if food == "water" else 0xfbf6ea
    prof = curve([(0, 0.8), (9.5, 0.8), (10.6, 0.0), (12.2, 0.0), (13.2, 1.2), (14.0, 4.5), (14.6, 8.4), (14.75, 9.6), (14.2, 10.3), (13.3, 10.1), (12.7, 9.0), (11.9, 5.6), (10.2, 3.6), (0, 3.1)], 7)
    paint(lathe("bowl", prof, 160), glaze, rough=0.28, coat=0.7)
    # A band of colour, and a paw on it.
    r = lambda z: 13.2 + (z - 1.2) * 0.195 + 0.14
    band = 0xfff4ea if pink else 0xf3f0e4 if food == "water" else 0xe8836f
    paint(grid("band", lambda u, v: Vector((math.cos(u * TAU) * r(3.0 + v * 0.9), math.sin(u * TAU) * r(3.0 + v * 0.9), 2.7 + v * 1.1)), 160, 4), band, rough=0.35, coat=0.5)
    paw((0, -14.25, 6.2), 1.75, band, normal=0.17, high=0.3, rough=0.35, coat=0.5)
    rnd = random.Random(8)
    if food == "water" and full:
        d = [0, 4.1, 2.0, 0][full]
        s = [0, 0.865, 0.95, 1][full]
        paint(lathe("water", curve([(0, 8.35 - d), (9 * s, 8.35 - d), (12.2 * s, 8.4 - d), (12.75 * s, 8.75 - d)], 6), 120), 0x9fe0f2, rough=0.04, coat=1)
        for q, w in ((4.0, 0.22), (7.6 * s, 0.20)):
            paint(tube("ring", [(1 + math.cos(a) * q, 0.5 + math.sin(a) * q, 8.38 - d) for a in np.linspace(0, TAU, 80, False)], w, 8, True), 0xe6fbff, rough=0.1)
    if food == "milk" and full:
        d = [0, 4.1, 2.0, 0][full]
        s = [0, 0.865, 0.95, 1][full]
        paint(lathe("milk", curve([(0, 8.35 - d), (9 * s, 8.35 - d), (12.2 * s, 8.4 - d), (12.75 * s, 8.75 - d)], 6), 120), 0xfffdf6, rough=0.14, coat=0.8, soft=0.25)
        # It has just been poured: a ring, and a few bubbles at the edge.
        paint(tube("ring", [(1 + math.cos(a) * 5.6 * s, 0.5 + math.sin(a) * 5.6 * s, 8.34 - d) for a in np.linspace(0, TAU, 80, False)], 0.24, 8, True), 0xf6e9d6, rough=0.2)
        for a, q, k in ((2.5, 9.6, 0.95), (2.72, 10.2, 0.6), (2.32, 10.3, 0.55), (5.6, 9.4, 0.7), (5.78, 10.2, 0.5)):
            paint(ball("bubble", (math.cos(a) * q * s, math.sin(a) * q * s, 8.4 - d), (k, k, k * 0.7), 3), 0xffffff, rough=0.08, coat=1)
    if food == "porridge" and full:
        top = lambda q: level + 0.6 + 2.6 * heap * (1 - (q / (reach + 0.9)) ** 2.4)

        def f(u, v):
            a, r0 = u * TAU, v * (reach + 0.5)
            x, y = math.cos(a) * r0, math.sin(a) * r0
            return Vector((x, y, top(r0) + 0.30 * noise.noise(Vector((x, y, 0)) * 0.45) + 0.22 * math.sin(r0 * 1.5 - a) * smoothstep(0.5, 3, r0) * (1 - smoothstep(reach - 2, reach, r0))))
        c = lambda p: mixed(lin(0xfff3d6), lin(0xf3d9a6), 0.45 + 0.8 * noise.noise(p * 0.35))
        paint(grid("soup", f, 160, 70, (True, False)), 0, rough=0.24, coat=0.6, soft=0.25, spots=c)
        # Soft grains of rice, half under.
        n = [0, 60, 78, 90][full]
        for i in range(n):
            a, q = i * 2.39996, (reach - 0.6) * math.sqrt((i + 0.5) / n)
            o = ball("rice", (0, 0, 0), (0.95, 0.55, 0.45), 3)
            move(o, (math.cos(a) * q, math.sin(a) * q, top(q) + 0.05), (rnd.uniform(-0.3, 0.3), rnd.uniform(-0.3, 0.3), rnd.random() * TAU))
            paint(o, 0xfffcf2, rough=0.3, coat=0.4, soft=0.2)
        # Carrot, chicken and spring onion.
        for i in range([0, 9, 13, 17][full]):
            a, q = i * 2.39996 + 0.7, (reach - 1.8) * math.sqrt((i + 0.6) / 17)
            at = (math.cos(a) * q, math.sin(a) * q, top(q) + 0.35)
            turn = (rnd.uniform(-0.35, 0.35), rnd.uniform(-0.35, 0.35), rnd.random() * TAU)
            if i % 3 == 0:
                paint(move(box("carrot", (0, 0, 0), (1.7, 1.7, 1.2), 0.35), at, turn), 0xf08a35, rough=0.35, coat=0.4)
            elif i % 3 == 1:
                paint(move(tube("onion", [(math.cos(b) * 0.75, math.sin(b) * 0.75, 0) for b in np.linspace(0, TAU, 26, False)], 0.34, 8, True), at, turn), 0x6fae4e, rough=0.35, coat=0.4)
            else:
                paint(move(ball("chicken", (0, 0, 0), (1.7, 0.85, 0.7), 3), at, turn), 0xe9b98c, rough=0.5, bump=(2.4, 0.4))
    if food == "dry":
        colours = (0xa86c37, 0xc08345, 0x94592a, 0xcf9756)
        n = [0, 74, 104, 120][full]
        for i in range(n):
            a = i * 2.39996
            q = (reach - 0.5) * math.sqrt((i + 0.5) / n)
            z = level + 4.2 * heap * (1 - (q / (reach - 0.3)) ** 2) + rnd.uniform(-0.4, 0.4)
            o = grid("bit", lambda u, v: Vector(((1.30 + 0.72 * math.cos(v * TAU)) * math.cos(u * TAU), (1.30 + 0.72 * math.cos(v * TAU)) * math.sin(u * TAU), 0.80 * math.sin(v * TAU))), 26, 14, (True, True)) if i % 3 else ball("bit", (0, 0, 0), (1.75, 1.45, 1.05), 3)
            move(o, (math.cos(a) * q, math.sin(a) * q, z), (rnd.uniform(-0.6, 0.6), rnd.uniform(-0.6, 0.6), rnd.random() * TAU))
            paint(o, colours[i % 4], rough=0.75, bump=(1.6, 0.4))
    if food == "paste":
        def f(u, v):
            a, r0 = u * TAU, v * (reach + 0.4)
            x, y = math.cos(a) * r0, math.sin(a) * r0
            p = Vector((x, y, 0))
            z = level + 0.4 + 6.2 * heap * (1 - (r0 / (reach + 0.7)) ** 2.2) + 0.75 * math.sin(r0 * 1.25 - a * 1.0) * smoothstep(0.4, 3, r0) * (1 - smoothstep(reach - 1.4, reach + 0.4, r0)) + 0.35 * noise.noise(p * 0.6)
            return Vector((x, y, z))
        c = lambda p: mixed(lin(0xd98f73), lin(0xb96b52), 0.5 + 0.9 * noise.noise(p * 0.4))
        paint(grid("paste", f, 160, 80, (True, False)), 0, rough=0.4, coat=0.3, soft=0.15, bump=(2.2, 0.3), spots=c)
        for i in range(13):
            a, q = i * 2.39996 + 1, 2.4 * math.sqrt(i + 0.8)
            o = ball("bit", (0, 0, 0), (0.95, 0.7, 0.55), 3)
            move(o, (math.cos(a) * q, math.sin(a) * q, level + 0.7 + 6.2 * heap * (1 - (q / (reach + 0.7)) ** 2.2)), (0, 0, i))
            paint(o, (0xe8843f, 0x7fae5a, 0xf3cdb0)[i % 3], rough=0.4, coat=0.3)
        # Something green on top.
        for i in range(3 if full == 3 else 0):
            o = grid("leaf", lambda u, v: Vector((math.sin(math.pi * v) ** 0.8 * 1.35 * math.cos(u * TAU), v * 4.0, 0.5 * math.sin(v * 2.4) + 0.12 * math.sin(u * TAU))), 24, 20, (True, False))
            move(o, (0.2, 0, 14.2), (0.5, 0, i * 1.5 - 1.5))
            paint(o, 0x5fa050, rough=0.4, coat=0.3)
    if food == "fish":
        if full == 3:
            salmon(27)
        else:
            # What there is left of it.
            for i in range(3 * full - 1):
                a, q = i * 2.39996 + 0.5, 2.9 * math.sqrt(i + 0.3)
                o = ball("flake", (0, 0, 0), (2.6, 1.9, 1.2), 4)
                for v in o.data.vertices:
                    v.co.z += 0.22 * math.sin(v.co.x * 5)
                move(o, (math.cos(a) * q, math.sin(a) * q, level + 0.9 + 2 * heap), (rnd.uniform(-0.2, 0.2), rnd.uniform(-0.2, 0.2), rnd.random() * TAU))
                paint(o, 0, rough=0.45, coat=0.3, soft=0.2, spots=lambda p: mixed(lin(0xf6a487), lin(0xffdccb), smoothstep(0.55, 0.95, math.sin(p.x * 2.2 + p.y * 0.6))))
        for o in list(bpy.context.scene.objects):
            if o.type == "MESH" and o.name.split(".")[0] in ("fish", "fin", "white", "black", "light", "mouth"):
                move(o, (0.4, -2.0, 12.6), (-0.35, 0.08, 0))
        # On rice.
        n = [0, 200, 240, 260][full]
        for i in range(n):
            a = i * 2.39996
            q = reach * math.sqrt((i + 0.5) / n)
            o = ball("rice", (0, 0, 0), (0.95, 0.46, 0.46), 2)
            move(o, (math.cos(a) * q, math.sin(a) * q, level + 2.0 * heap * (1 - (q / (reach + 0.1)) ** 2) + rnd.uniform(-0.3, 0.3)), (rnd.uniform(-0.5, 0.5), rnd.uniform(-0.5, 0.5), rnd.random() * TAU))
            paint(o, 0xfffaf0, rough=0.45, soft=0.1)


def salmon(long=30):
    dots = [(0.02, 0.27), (-0.08, 0.20), (0.12, 0.21), (-0.18, 0.17), (0.05, 0.14), (-0.28, 0.13), (0.19, 0.30), (-0.03, 0.33)]
    fish(long, long * 0.40, 0xf08a68, 0xffe3d2, 0xe8704e, lambda c, x, z: mixed(c, lin(0xb9492f), 0.75 * max(1 - smoothstep(0.014, 0.022, math.hypot(x - a, (z - b) * 0.42)) for a, b in dots)))


def mackerel(long=30):
    fish(long, long * 0.40, 0x4e93bd, 0xeef6f8, 0x3f7ea6, lambda c, x, z: mixed(c, lin(0x1f4a68), 0.8 * smoothstep(0.13, 0.19, z) * smoothstep(0.25, 0.7, math.sin(x * 52 + 2.0 * math.sin(z * 17))) * (1 - smoothstep(0.17, 0.21, x))))


def bag(colour, second, inside):
    """A bag of dry food, folded over at its top."""
    w, d, h = 11.4, 4.6, 27.0

    def f(u, v):
        a = u * TAU
        z = v * h
        n = 0.42 if v < 0.9 else 0.5
        x, y = math.copysign(abs(math.cos(a)) ** n, math.cos(a)), math.copysign(abs(math.sin(a)) ** n, math.sin(a))
        full = 1 + 0.06 * math.sin(math.pi * v)
        thin = 1 - 0.80 * smoothstep(0.55, 0.97, v)
        low = 1 - 0.10 * (1 - smoothstep(0, 0.07, v))
        crease = 0.25 * math.sin(z * 0.9 + x * 3) * smoothstep(0.55, 0.9, v) * (1 - abs(x) ** 4)
        return Vector((x * w * full * low, y * d * thin * full * low + crease * (1 if y < 0 else 0.4), z))
    o = grid("bag", f, 160, 110, (True, False), True)
    c0, c1 = lin(colour), lin(second)
    wave = lambda x: 7.6 + 1.3 * math.sin(x * 0.42 + 0.6)
    paint(o, 0, rough=0.36, coat=0.35, spots=lambda p: mixed(c1, c0, smoothstep(-0.12, 0.12, p.z - wave(p.x))))
    top = box("fold", (0, -0.4, h - 0.4), (w * 2.12, 3.2, 4.6), 0.9, 5)
    paint(top, 0xfff3dc, rough=0.5)
    paint(box("clip", (0, -2.3, h - 0.6), (7.0, 1.2, 1.9), 0.55, 5), second, rough=0.3, coat=0.5)
    # A round label.
    lab = lathe("label", curve([(0, 0.9), (6.2, 0.9), (6.9, 0.7), (7.1, 0.0)], 6), 90)
    outwards(lab)
    move(lab, (0, -4.55, 14.6), (math.pi / 2 - 0.10, 0, 0))
    paint(lab, 0xfff6e4, rough=0.45)
    paw((0, -5.4, 14.3), 3.5, 0xe2684f, normal=-0.10, high=0.45, rough=0.4, coat=0.3)
    # Some of it has come out.
    for i, (x, y, t) in enumerate(((-9.5, -8.6, 0.4), (-3.4, -10.0, 1.4), (4.2, -8.8, 2.2), (10.2, -9.6, 0.9))):
        if inside and i % 2:
            before = set(bpy.context.scene.objects)
            fish(7.2, 3.9, 0x7fb0d0, 0xe3f1f6, 0x5f90b4, eye=1.35, smile=False)
            for o in set(bpy.context.scene.objects) - before:
                move(o, (x, y, 1.5), (-0.5, 0, 0.1 * i))
        else:
            o = grid("bit", lambda u, v: Vector(((1.42 + 0.80 * math.cos(v * TAU)) * math.cos(u * TAU), (1.42 + 0.80 * math.cos(v * TAU)) * math.sin(u * TAU), 0.95 * math.sin(v * TAU))), 32, 16, (True, True))
            move(o, (x, y, 1.0), (0.3, 0.2, t))
            paint(o, 0xb87a3e, rough=0.75, bump=(1.6, 0.4))


def bottle():
    """Milk, in glass, so that one sees what it is."""
    body = [(0, 0), (8.0, 0), (9.2, 0.5), (9.7, 1.8), (9.7, 14.0), (9.2, 16.8), (7.2, 19.6), (5.5, 21.6), (5.0, 23.6), (5.0, 25.2)]
    milk = lathe("milk", curve(body, 8), 140)
    paint(milk, 0xfffcf4, rough=0.10, coat=1, soft=0.2)
    # The glass goes on a little above the milk.
    paint(lathe("rim", curve([(5.0, 25.0), (5.1, 26.4), (5.7, 26.9), (5.7, 27.9), (5.2, 28.3)], 6), 120), 0xe4f2f5, rough=0.06, coat=1)
    paint(lathe("cap", curve([(6.2, 26.6), (6.45, 27.0), (6.4, 29.6), (5.9, 30.5), (4.6, 30.8), (0, 30.8)], 7), 120), 0xf2a3a6, rough=0.3, coat=0.6)
    r = 9.7
    onto = lambda x, z, out: Vector((math.sin(x / r) * (r + out), -math.cos(x / r) * (r + out), z))
    paint(grid("band", lambda u, v: Vector((math.cos(u * TAU) * (r + 0.12), math.sin(u * TAU) * (r + 0.12), 3.2 + v * 9.6)), 160, 6), 0xf2a3a6, rough=0.35, coat=0.5)
    for z in (3.2, 12.8):
        paint(tube("line", [(math.cos(a) * (r + 0.1), math.sin(a) * (r + 0.1), z) for a in np.linspace(0, TAU, 120, False)], 0.34, 8, True), 0xfff4ea, rough=0.35, coat=0.4)
    for x, z, rx, rz in ((0, -0.95, 1.95, 1.5), (-2.5, 0.75, 0.75, 0.98), (-0.95, 2.2, 0.78, 1.04), (0.95, 2.2, 0.78, 1.04), (2.5, 0.75, 0.75, 0.98)):
        o = grid("paw", lambda u, v: onto(x + math.cos(u * TAU) * rx * math.sin(v * 1.57), 7.7 + z + math.sin(u * TAU) * rz * math.sin(v * 1.57), 0.15 + 0.4 * math.cos(v * 1.57)), 36, 12)
        paint(o, 0xfff4ea, rough=0.4, coat=0.3)


def pot():
    """A small pot of porridge that is just done, its lid leaning on it."""
    prof = curve([(0, 0.5), (9.0, 0.5), (11.2, 1.0), (12.6, 3.0), (13.0, 6.0), (13.0, 13.4), (13.7, 14.0), (13.6, 14.8), (12.7, 14.9), (12.1, 14.2), (12.0, 11.0), (11.0, 9.0), (0, 8.6)], 7)
    paint(lathe("pot", prof, 160), 0xf2a3a6, rough=0.26, coat=0.7)
    paint(grid("band", lambda u, v: Vector((math.cos(u * TAU) * 13.1, math.sin(u * TAU) * 13.1, 11.2 + v * 1.0)), 160, 4), 0xfff4ea, rough=0.35, coat=0.5)
    paw((0, -13.05, 6.6), 2.5, 0xfff4ea, normal=0.0, high=0.35, rough=0.35, coat=0.5)
    for s in (-1, 1):
        paint(tube("ear", [(s * (12.8 + 3.0 * math.sin(t * math.pi)), -2.6 + 5.2 * t, 11.0 + 0.5 * math.sin(t * math.pi)) for t in np.linspace(0, 1, 20)], 1.0, 14), 0xfff4ea, rough=0.3, coat=0.6)
    before = set(bpy.context.scene.objects)
    bowl("porridge", 3, True)
    for o in set(bpy.context.scene.objects) - before:
        if o.type != "MESH":
            continue
        if o.name.split(".")[0] in ("bowl", "band", "paw"):
            bpy.data.objects.remove(o)
        else:
            move(o, (0, 0, 4.6))


def can(colour, what):
    h, r = 15.5, 14.6
    paint(lathe("steel", curve([(0, 0), (13.6, 0), (14.7, 0.3), (15.0, 1.0), (14.7, 1.7), (14.4, 2.2), (14.4, h - 2.2), (14.7, h - 1.7), (15.0, h - 0.9), (14.7, h - 0.1), (14.0, h), (13.4, h - 0.5), (13.1, h - 1.1), (10.6, h - 1.1), (10.1, h - 0.7), (9.6, h - 1.1), (0, h - 1.1)], 5), 180), 0xd2d9df, rough=0.24, metal=0.75, coat=0.2)
    c = lin(colour)
    paint(grid("paper", lambda u, v: Vector((math.cos(u * TAU) * r, math.sin(u * TAU) * r, 2.3 + v * (h - 4.6))), 200, 40), 0, rough=0.38, coat=0.3, spots=lambda p: mixed(lin(0xfff3dc), c, smoothstep(0.55, 0.65, p.z - 2.3) * (1 - smoothstep(h - 5.25, h - 5.15, p.z - 2.3))))
    # The ring on its top.
    paint(tube("ring", [(1.2 + math.cos(a) * 3.6, math.sin(a) * 2.9, h + 0.15) for a in np.linspace(0, TAU, 60, False)], 0.62, 12, True), 0xb9c2ca, rough=0.2, metal=0.85)
    paint(ball("rivet", (-3.2, 0, h - 0.6), (1.5, 1.3, 0.7), 4), 0xaab4bd, rough=0.2, metal=0.85)
    # A label that lies on the round of the tin.
    onto = lambda x, z, out: Vector((math.sin(x / r) * (r + out), -math.cos(x / r) * (r + out), z))
    paint(grid("label", lambda u, v: onto(math.cos(u * TAU) * 7.6 * v, 7.75 + math.sin(u * TAU) * 4.2 * v, 0.35 * (1 - v ** 8)), 90, 20), 0xfff6e4, rough=0.45)
    if what == "pate":
        for x, z, rx, rz in ((0, -0.95, 1.75, 1.35), (-2.25, 0.65, 0.68, 0.88), (-0.85, 1.95, 0.70, 0.94), (0.85, 1.95, 0.70, 0.94), (2.25, 0.65, 0.68, 0.88)):
            o = grid("paw", lambda u, v: onto(x + math.cos(u * TAU) * rx * math.sin(v * 1.57), 7.75 + z + math.sin(u * TAU) * rz * math.sin(v * 1.57), 0.35 + 0.35 * math.cos(v * 1.57)), 36, 12)
            paint(o, colour, rough=0.4, coat=0.3)
    else:
        before = set(bpy.context.scene.objects)
        fish(10.5, 5.6, colour, 0xbcd0ea, colour, eye=1.3, smile=False)
        for o in set(bpy.context.scene.objects) - before:
            for v in o.data.vertices:
                x, y, z = v.co
                v.co = onto(x + 0.9, z + 7.75, 0.45 - y * 0.35)


# ---- All of them ----

def single(make, wide, high, dots, folder, **how):
    def go(name):
        stage(wide, high, dots, **how)
        make()
        shoot(os.path.join(folder, name + ".png"))
    return go


def good(make):
    return single(make, 44, 44, 8, KITCHEN, up=36, tilt=20)


def floating(make):
    # Not on the ground, but where it always was: its middle 13 above it.
    def go(name):
        stage(44, 44, 8, up=23, tilt=8)
        make()
        shoot(os.path.join(KITCHEN, name + ".png"))
    return go


def unveil(path):
    """What catches the shadow leaves a veil on all of the picture, up to its edges. Take it away again."""
    im = bpy.data.images.load(path)
    w, h = im.size
    a = np.array(im.pixels[:], "f4").reshape(h, w, 4)
    was = a[..., 3].copy()
    veil = max(was[0].max(), was[-1].max(), was[:, 0].max(), was[:, -1].max()) + 0.004
    now = np.clip((was - veil) / (1 - veil), 0, 1)
    a[..., :3] = np.clip(a[..., :3] * (was / np.maximum(now, 1e-3))[..., None], 0, 1) * (now > 0)[..., None]
    a[..., 3] = now
    im.alpha_mode = "STRAIGHT"
    im.pixels = a.ravel()
    im.filepath_raw = path
    im.file_format = "PNG"
    im.save()


def lids(name):
    """One picture for every cut that there can be, in four or in six. What the lid throws its shadow on is not on it."""
    for part, n in ((0, "0"), (1 / 6, "2"), (1 / 4, "3"), (1 / 3, "4"), (1 / 2, "6"), (2 / 3, "8"), (3 / 4, "9"), (5 / 6, "10"), (1, "12")):
        s = stage(116, 116, 2.9, top=True, samples=160, sky=0.75, sun=2.2)
        lid(part)
        c = lathe("under", [(0, -6), (48.8, -6), (49.5, 2.0), (54, 2.6)], 90)
        paint(c, 0xffffff)
        c.is_shadow_catcher = True
        # Metal has something to throw back.
        path = os.path.join(GAME, f"lid-{n}.png")
        shoot(path)
        unveil(path)


ALL = {
    "bit-0": single(lambda: biscuit(0), 16, 16, 9, GAME, tilt=0),
    "bit-1": single(lambda: biscuit(1), 16, 16, 9, GAME, tilt=0),
    "bit-2": single(lambda: biscuit(2), 16, 16, 9, GAME, tilt=0),
    "minnow": single(lambda: move_all(fish, (0.1, 0, 0), 23, 13.0, 0x7fb5d6, 0xeaf5f9, 0x5a92ba, eye=1.35), 32, 32, 8, GAME, tilt=6),
    "cucumber": single(cucumber, 34, 34, 8, GAME, tilt=0),
    "coin": single(coin_front, 23, 23, 10, GAME, tilt=0),
    "coin-flat": single(coin_flat, 23, 13, 10, GAME, up=8.6, tilt=22),
    "tin-pate": single(lambda: tin("pate"), 116, 116, 2.9, GAME, top=True, sky=0.75, sun=2.2),
    "tin-tuna": single(lambda: tin("tuna"), 116, 116, 2.9, GAME, top=True, sky=0.75, sun=2.2),
    "lids": lids,
    "cutter": single(cutter, 20, 40, 8, GAME, up=20, top=True),
    "bubble": single(bubble, 10, 10, 10, GAME, tilt=0),
    "net-wide": single(lambda: net(58.4, False), 172, 76, 4, GAME, tilt=0),
    "net-wide-lit": single(lambda: net(58.4, True), 172, 76, 4, GAME, tilt=0),
    "net-slim": single(lambda: net(43.8, False), 172, 62, 4, GAME, tilt=0),
    "net-slim-lit": single(lambda: net(43.8, True), 172, 62, 4, GAME, tilt=0),
    "pond": lambda n: pond(False),
    "pond-dark": lambda n: pond(True),
    "bowl-empty": good(bowl),
    "bowl-water": good(lambda: bowl("water")),
    "bowl-food": good(lambda: bowl("dry")),
    "bowl-pate": good(lambda: bowl("paste")),
    "bowl-fish": good(lambda: bowl("fish")),
    "bowl-blue": good(lambda: bowl("water", 0)),
    **{f"bowl-{n}-{i}": good(lambda k=k, i=i: bowl(k, i)) for n, k in (("food", "dry"), ("pate", "paste"), ("fish", "fish"), ("water", "water")) for i in (1, 2)},
    "bowl-pink": good(lambda: bowl(None, 0, True)),
    **{f"bowl-{n}{'' if i == 3 else f'-{i}'}": good(lambda n=n, i=i: bowl(n, i, True)) for n in ("milk", "porridge") for i in (1, 2, 3)},
    "milk": good(bottle),
    "porridge": good(pot),
    "kibble": good(lambda: bag(0xf2bd3c, 0xe2684f, False)),
    "mix": good(lambda: bag(0x3f97a3, 0xf2bd3c, True)),
    "pate": good(lambda: can(0xe2684f, "pate")),
    "tuna": good(lambda: can(0x3f68b0, "tuna")),
    "mackerel": floating(lambda: move_all(mackerel, (0, 0, 0), 29)),
    "salmon": floating(lambda: move_all(salmon, (0, 0, 0), 29)),
}


def move_all(make, at, *how, **more):
    make(*how, **more)
    for o in bpy.context.scene.objects:
        if o.type == "MESH":
            move(o, (0.13 * how[0], 0, 0))


for name, draw in ALL.items():
    if not ONLY or name in ONLY:
        draw(name)

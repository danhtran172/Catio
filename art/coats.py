"""What belongs to fifteen things for the body of the cat. Run it like `wear.py`. The cloth itself follows the body and gets tiles of real threads. What
is fastened to it is here: on its back, with x towards the head and y away from it, or on its chest, where it looks forward and hangs down."""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import random

from kit import *  # noqa: E402,F403
from wear import ribbon  # noqa: E402

LONG = 5.6
FINE = dict(inks=True, margin=0.6)


def hood():
    # It lies in folds behind the neck, open to the front.
    def f(u, v):
        a = (v - 0.5) * 3.9
        b = u * TAU
        back = math.cos(a * 0.75)
        r = (1.5 + 2.7 * max(0.0, back) ** 1.3) * math.sqrt(max(0.02, 1 - abs(v * 2 - 1) ** 7))
        x, y = -math.cos(a) * 8.0, 2.6 + 0.9 * back
        n = V(-math.cos(a), 0, math.sin(a))
        fold = 1 + 0.10 * math.sin(3 * b + a * 2.0) + 0.05 * math.sin(a * 6 + b)
        # Drawn down to a point behind.
        o, h = math.cos(b) * r * fold, math.sin(b) * r * fold * 0.95
        tip = 2.6 * math.exp(-(a / 0.55) ** 2) * max(0.0, math.cos(b)) ** 2
        return V(x, y + h - 0.5 * tip, math.sin(a) * 8.6) + n * (o + tip)
    parts = [ink(sheet("hood", f, 90, 120, (True, False), True), lambda p: 0)]
    # Its opening, with a hem.
    def lip(u, v):
        a = (v - 0.5) * 3.8
        b = u * TAU
        back = math.cos(a * 0.75)
        n = V(-math.cos(a), 0, math.sin(a))
        k = 1.05 * math.sqrt(max(0.02, 1 - abs(v * 2 - 1) ** 8))
        return V(-math.cos(a) * 7.0, 4.6 + 2.0 * max(0.0, back), math.sin(a) * 7.6) + n * math.cos(b) * k * 0.9 + V(0, math.sin(b) * k * 0.8, 0)
    parts.append(ink(sheet("lip", lip, 28, 110, (True, False), True), 1))
    return parts, dict(voxel=0.34, reach=2.2, floor=0.15, **FINE)


def cords():
    parts = []
    for s in (-1, 1):
        long = 8.6 if s > 0 else 7.4
        way = [(0.0, 0.6, 1.6 * s), (0.75, -0.6, 1.9 * s), (0.7, -long * 0.5, (2.2 + 0.3) * s), (0.75, -long, 2.0 * s)]
        pts = [V(*curve(way, t)) for t in np.linspace(0, 1, 70)]
        parts.append(ink(rope("cord", pts, [0.46 + 0.06 * math.sin(i * 1.6) for i in range(70)], 12), 0))
        parts.append(ink(rope("tip", [pts[-1] + V(0, 0.5, 0), pts[-1] + V(0, -1.0, 0)], 0.56, 14), 1))
        parts.append(ink(put(hoop("eye", 0.7, 0.2, 0.24, 0, 36, 10, 1.0), (0.25, 0.5, 1.6 * s), [("z", -math.pi / 2)]), 1))
    return parts, dict(voxel=0.2, reach=1.0, floor=0.2, **FINE)


def placket():
    # A strip with four buttons that have been sewn on with a cross.
    def strip(u, v):
        b = u * TAU
        q, w = se(math.sin(b), 0.45), se(math.cos(b), 0.6)
        return V(w * 0.42 + 0.10 * math.sin(v * 9) - 0.03 * q * q, 1.0 - 14.0 * v, q * 1.75)
    parts = [ink(sheet("strip", strip, 60, 90, (True, False), True), 0)]
    for s in (-1, 1):
        for i in range(17):
            y = 0.5 - i * 0.80
            parts.append(ink(orb("stitch", (0.45 + 0.10 * math.sin((1 - y) / 14 * 9), y, s * 1.32), (0.14, 0.27, 0.12), 2), 1))
    for i in range(4):
        y = -0.7 - 3.4 * i
        prof = [(0, 0.28), (0.62, 0.28), (0.78, 0.5), (1.02, 0.52), (1.15, 0.3), (1.12, 0.0), (0, 0)]
        at = (0.42 + 0.10 * math.sin((1 - y) / 14 * 9), y, 0)
        parts.append(ink(put(lathe("button", prof, 48, 30), at, [("z", -math.pi / 2)]), 2))
        parts += [ink(orb("hole", (at[0] + 0.30, y + 0.26 * a, 0.26 * b), (0.12, 0.15, 0.15), 1), 3) for a in (-1, 1) for b in (-1, 1)]
    return parts, dict(voxel=0.19, reach=1.1, floor=0.2, **FINE)


def collar():
    # The two points of the collar of a shirt.
    parts = []
    for s in (-1, 1):
        def edge(a, s=s):
            pts = [(1.7, 0.1), (1.9, 3.4), (1.6, 7.0), (-0.3, 7.2), (-2.4, 4.6), (-4.4, 2.9), (-3.0, 1.2), (-0.8, 0.25)]
            y, z = curve(pts, a / TAU, True)
            return y + 1.0, (z - 3.4) * s
        flap = slab("flap", edge, 0.8, 130, 34, 0.5)
        bent = lambda p, s=s: V(p.x + 0.55 - 0.055 * (p.z + 3.4 * s) ** 2 + 0.06 * (p.y - 1) * -1, p.y - 1.0, p.z + 3.4 * s)
        parts.append(ink(shape(flap, bent), 0))
        line = shape(rope("line", [(0.42, edge(a)[0] * 0.84, edge(a)[1] * 0.84) for a in np.linspace(0, TAU, 110, False)], 0.13, 7, True), bent)
        parts.append(ink(line, 1))
    return parts, dict(voxel=0.21, reach=1.5, floor=0.2, **FINE)


def obi():
    # The bow of a sash, as large as a butterfly.
    parts = []
    for o in ribbon(8.4, 4.6, 1.0, tails=5.4, plump=0.8, fine=2):
        k = o.name.startswith("knot")
        # It looks to the back, and away from it.
        o = ink(o, 1 if k else 0)
        parts.append(put(o, (-0.6, 2.4, 0), [("y", math.pi), ("z", -0.85)]))
    return parts, dict(voxel=0.30, reach=2.0, floor=0.2, **FINE)


def tulle():
    parts = []
    # Three layers, each a little shorter than the one below it.
    for l, (far, drop, k) in enumerate(((8.6, -3.4, 1), (7.6, -1.6, 0), (6.2, 0.4, 1))):
        def layer(u, v, far=far, drop=drop, l=l):
            b = u * TAU
            q, w = 0.5 + 0.5 * se(math.cos(b), 0.7), se(math.sin(b), 0.6)
            z = (v - 0.5) * (LONG + 0.02)
            a = (v * 2 + 0.33 * l) * TAU
            wave = (0.20 + 0.60 * smoothstep(0.1, 1, q)) * math.sin(a)
            return V(q * far - 0.6, drop * q ** 1.6 + 0.7 * (l - 1) + wave + w * 0.36, z)
        parts.append(ink(sheet("layer", layer, 60, 110, (True, False), True), lambda p, far=far, k=k: 2 if p.x > far - 1.35 else k))
    # Little beads at the waist.
    parts.append(ink(rope("waist", [(0.1, 0, -LONG / 2), (0.1, 0, 0), (0.1, 0, LONG / 2)], 1.15, 16), 0))
    parts += [ink(orb("bead", (1.15, 0.15, (i + 0.5) / 4 * LONG - LONG / 2), 0.42, 3), 3) for i in range(4)]
    return parts, dict(voxel=0.27, reach=1.8, floor=0.3, **FINE)


def beewing():
    # The right one of a pair. Its root is at the origin.
    parts = []
    for long, wide, up, back, at in ((15.0, 4.6, 0.95, -0.60, (0.5, 0.6, 0.8)), (10.0, 3.3, 0.50, -1.05, (-1.4, 0.4, 0.8))):
        def f(u, v, long=long, wide=wide):
            b = u * TAU
            q, w = se(math.sin(b), 0.7), math.cos(b)
            half = wide * math.sin(math.pi * min(1.0, 0.03 + 0.97 * v) ** 1.5) ** 0.6 * (0.9 if q > 0 else 1.05) + 0.35
            return V(q * half, 1.0 * math.sin(v * 2.4) + w * 0.42 * math.sqrt(max(0.05, 1 - q * q)), v * long)
        def turned(o, up=up, back=back, at=at):
            return put(o, at, [("x", -up), ("y", back)])
        parts.append(ink(turned(sheet("wing", f, 60, 80, (True, False), True)), 1))
        rim = [f(0.25 if i < 40 else 0.75, (i / 39 if i < 40 else 1 - (i - 40) / 39)) for i in range(80)]
        parts.append(ink(turned(rope("rim", rim, 0.27, 9, True)), 2))
        for q0, q1, e in ((0.05, 0.55, 0.80), (-0.05, -0.10, 0.94), (-0.1, -0.62, 0.74), (0.0, 0.25, 0.9)):
            def vein(t, q0=q0, q1=q1, e=e):
                v = 0.04 + (e - 0.04) * t
                q = q0 + (q1 - q0) * t ** 0.7
                p = f(math.asin(max(-1, min(1, math.copysign(abs(q) ** (1 / 0.7), q)))) / TAU, v)
                return p + V(0, 0.06, 0)
            parts.append(ink(turned(rope("vein", [vein(t) for t in np.linspace(0, 1, 24)], [0.20 - 0.09 * t for t in np.linspace(0, 1, 24)], 8)), 2))
    parts.append(ink(orb("root", (-0.4, 0.4, 0.8), (1.9, 1.0, 1.1), 3), 2))
    return parts, dict(voxel=0.30, reach=1.6, floor=0.45, **FINE)


def wing():
    # The right one, half unfolded, feather by feather.
    noise.seed_set(2)
    parts = []

    def feather(long, wide, at, lean, up, k, curl=0.5):
        def f(u, v):
            b = u * TAU
            q, w = se(math.sin(b), 0.8), math.cos(b)
            half = wide * math.sqrt(max(0.02, 1 - smoothstep(0.55, 1.0, v) ** 2.2)) * (0.45 + 0.55 * smoothstep(0, 0.35, v))
            barb = 0.05 * math.cos((v * long * 1.3 + abs(q) * 1.6) * TAU)
            return V(-v * long, curl * v * v * long * 0.16 + 0.34 * (1 - q * q) + w * 0.26 + barb * (w > 0), q * half)
        o = sheet("feather", f, 34, 40, (True, False), True)
        q = rope("quill", [V(-v * long, curl * v * v * long * 0.16 + 0.62, 0) for v in np.linspace(0.02, 0.86, 14)], [0.2 - 0.1 * v for v in np.linspace(0, 1, 14)], 7)
        # `lean`: from pointing back towards the side and up.
        for p, c in ((o, k), (q, 1)):
            parts.append(ink(put(p, at, [("x", -0.95), ("y", lean), ("z", up)]), c))
    arm = [V(1.0, 0.8, 1.2), V(2.6, 5.2, 4.2), V(1.4, 9.4, 7.0), V(-2.2, 11.6, 9.0)]
    n = 9
    for i in range(n):
        t = i / (n - 1)
        p = V(*curve(arm, t))
        feather(9.0 + 6.0 * t ** 0.8, 1.45, tuple(p + V(-0.8, -0.6, 0.2 * (n - i) * 0.1)), 0.08 + 0.16 * t, 0.42 - 0.62 * t, 0)
    for i in range(9):
        t = (i + 0.3) / 9
        p = V(*curve(arm, t))
        feather(6.6 + 2.8 * t, 1.35, tuple(p + V(0.0, 0.0, 0.75)), 0.10 + 0.14 * t, 0.36 - 0.55 * t, 2)
    for i in range(9):
        t = (i + 0.1) / 9
        p = V(*curve(arm, t))
        feather(4.0 + 1.2 * t, 1.25, tuple(p + V(0.8, 0.5, 1.2)), 0.10 + 0.12 * t, 0.30 - 0.50 * t, 0)
    down = rope("arm", [V(*curve(arm, t)) + V(0.5, 0.3, 0.7) for t in np.linspace(0, 1, 50)], [1.7 - 0.7 * t for t in np.linspace(0, 1, 50)], 26)
    parts.append(ink(fluff(down, 0.55, 0.85), 0))
    return parts, dict(voxel=0.31, reach=1.8, floor=0.35, **FINE)


def plate():
    # One of those along the back of a dinosaur, stuffed and with a seam.
    def edge(a):
        pts = [(6.2, 0.7), (4.2, 2.5), (1.2, 3.7), (-1.6, 3.9), (-2.2, 0.0), (-1.6, -3.7), (1.4, -3.0), (4.4, -1.0)]
        return curve(pts, a / TAU, True)
    o = slab("plate", edge, 2.7, 130, 44, 1.0, 0.0)
    ridge = lambda p: p.x * (1 + 0.10 * math.cos(math.atan2(p.z, p.y + 3) * 11))
    # Along the back: what looked to the side goes to the tail.
    turned = lambda p: V(-p.z, p.y + 0.6, ridge(p))
    parts = [ink(shape(o, turned), 0)]
    parts.append(ink(shape(rope("seam", [(0, *[q * 1.0 for q in edge(a)]) for a in np.linspace(0, TAU, 120, False)], 0.24, 8, True), lambda p: V(-p.z, p.y + 0.6, p.x)), 1))
    return parts, dict(voxel=0.28, reach=1.6, floor=0.2, **FINE)


def backpack():
    y = 4.6
    parts = [ink(block("bag", (-1.0, y, 0), (12.5, 8.6, 13.0), 2.6, 10), 0)]
    # Ears, of course.
    for s in (-1, 1):
        ear = lambda a: curve([(2.9, 0.0), (0.4, 2.2), (-1.5, 2.6), (-1.7, 0), (-1.5, -2.6), (0.4, -2.2)], a / TAU, True)
        o = slab("ear", ear, 1.9, 80, 26, 0.7, 0.2)
        parts.append(ink(put(o, (5.2, y + 4.4, 3.9 * s), [("x", 0.32 * s), ("z", -0.75)]), 0))
        o = slab("in", lambda a: tuple(0.55 * q for q in ear(a)), 0.9, 60, 18, 0.7, 0.2)
        parts.append(ink(put(o, (5.75, y + 4.9, 3.9 * s), [("x", 0.32 * s), ("z", -0.75)]), 2))
    # The pocket on its outside, a zip round the bag, and what holds the lid down.
    parts.append(ink(block("pocket", (-2.7, y + 4.0, 0), (6.4, 2.6, 8.4), 1.1, 7), 2))
    parts.append(ink(block("flap", (0.5, y + 4.6, 0), (3.0, 1.6, 8.8), 0.7, 6), 0))
    path = [(-1.0 + se(math.cos(a), 0.4) * 5.7, y + 2.6, se(math.sin(a), 0.4) * 5.95) for a in np.linspace(0, TAU, 170, False)]
    parts.append(ink(rope("zip", [(p[0] * 1.075 + 0.05, p[1], p[2] * 1.075) for p in path], [0.34 + 0.12 * (i % 2) for i in range(170)], 9, True), 3))
    parts.append(ink(block("tongue", (-0.9, y + 5.5, 0), (3.6, 0.55, 1.7), 0.22), 1))
    parts.append(ink(rope("buckle", [(-2.4 + se(math.cos(a), 0.5) * 0.95, y + 5.65, se(math.sin(a), 0.5) * 1.25) for a in np.linspace(0, TAU, 50, False)], 0.30, 10, True), 3))
    parts += [ink(put(o, (-4.0, y + 5.25, 0), [("z", math.pi / 2), ("y", math.pi)]), 1) for o in paw((0, 0, 0), 1.35, 0.3)]
    parts.append(ink(rope("handle", [(5.0, y + 2.0, -1.7), (6.3, y + 3.0, -1.3), (6.6, y + 3.4, 0), (6.3, y + 3.0, 1.3), (5.0, y + 2.0, 1.7)], 0.55, 14), 1))
    # Side pockets, one of them with a bottle in it.
    for s in (-1, 1):
        parts.append(ink(block("side", (-2.6, y - 0.6, 6.5 * s), (5.6, 4.6, 2.4), 1.0, 6), 2))
    parts.append(ink(rope("bottle", [(-2.6, y - 0.8, 6.9), (2.0, y - 0.8, 6.9)], 1.15, 20), 1))
    parts.append(ink(rope("cap", [(2.0, y - 0.8, 6.9), (3.0, y - 0.8, 6.9)], 0.8, 18), 3))
    return parts, dict(voxel=0.36, reach=2.2, floor=0.2, **FINE)


def lifepack():
    y = 4.0
    parts = [ink(block("case", (-0.6, y, 0), (13.0, 7.2, 11.6), 1.7, 9), 0)]
    parts.append(ink(block("panel", (0.6, y + 3.4, 0), (7.2, 1.3, 7.0), 0.5, 5), 1))
    for s in (-1, 1):
        tank = rope("tank", [(-6.0, y + 1.6, 5.6 * s), (-5.4, y + 1.6, 5.6 * s), (0, y + 1.6, 5.6 * s), (4.6, y + 1.6, 5.6 * s), (5.2, y + 1.6, 5.6 * s)], [1.2, 2.0, 2.05, 2.0, 1.2], 28)
        parts.append(ink(tank, 0))
        parts += [ink(rope("band", [(x, y + 1.6 + math.cos(a) * 2.08, 5.6 * s + math.sin(a) * 2.08) for a in np.linspace(0, TAU, 50, False)], 0.34, 10, True), 2) for x in (-3.0, 2.6)]
        parts.append(ink(rope("valve", [(5.0, y + 1.6, 5.6 * s), (6.3, y + 1.6, 5.6 * s)], 0.75, 16), 3))
        # A ribbed hose to the collar.
        way = [(6.2, y + 1.6, 5.6 * s), (8.4, y + 1.4, 5.2 * s), (9.6, y - 0.6, 4.6 * s), (10.0, y - 3.0, 4.4 * s)]
        parts.append(ink(rope("hose", [curve(way, t) for t in np.linspace(0, 1, 80)], [0.72 + 0.16 * math.sin(i * 1.25) for i in range(80)], 14), 1))
        # What comes out below.
        parts.append(ink(put(lathe("jet", [(0, 0.6), (0.9, 0.6), (1.2, 0.0), (1.75, -1.6), (1.45, -1.7), (0.9, -0.5), (0, -0.4)], 40, 30), (-7.0, y - 0.4, 2.6 * s), [("z", -math.pi / 2)]), 3))
    lamps = [(3.0, -2.2, 2), (3.0, 0.0, 0), (3.0, 2.2, 2)]
    parts += [ink(orb("lamp", (a, y + 4.1, b), (0.75, 0.5, 0.75), 3), k) for a, b, k in lamps]
    parts.append(ink(block("dial", (-0.6, y + 4.0, 0), (2.2, 0.55, 4.8), 0.2), 0))
    parts += [ink(block("bar", (-0.6, y + 4.3, -1.7 + 0.85 * i), (1.4 - 0.25 * (i % 3), 0.2, 0.42), 0.08, 2), 2) for i in range(5)]
    return parts, dict(voxel=0.36, reach=2.2, floor=0.2, **FINE)


def shell():
    # Hexagons that bulge, in a frame, and scutes all round the edge.
    long, wide, high = 14.2, 12.4, 8.6
    cells = [(0, 0)] + [(math.cos(k * TAU / 6) * 0.60, math.sin(k * TAU / 6) * 0.60) for k in range(6)]
    ring = [(math.cos((k + 0.5) / 14 * TAU) * 1.02, math.sin((k + 0.5) / 14 * TAU) * 1.02) for k in range(14)]
    seeds = cells + ring

    def near(p, q):
        d = sorted((math.hypot(p - a, q - b), i) for i, (a, b) in enumerate(seeds))
        return d[1][0] - d[0][0], d[0][1]

    def dome(u, v):
        a, t = u * TAU, v
        r = math.sin(t * math.pi / 2)
        p, q = math.cos(a) * r, math.sin(a) * r
        gap, i = near(p, q)
        up = math.cos(t * math.pi / 2) ** 0.9
        bulge = 0.95 * smoothstep(0.0, 0.22, gap) - 0.10 * math.cos(gap * 38) * smoothstep(0.1, 0.2, gap)
        k = 1 + bulge / 11
        return V(p * long * k * 0.94, up * high * k + 0.3, q * wide * k * 0.94)
    top = sheet("dome", dome, 420, 170)
    at = {}

    def paint(p):
        x, z = p.x / (long * 0.94), p.z / (wide * 0.94)
        k = 1 + 0.6 / 11
        gap, i = near(x / k, z / k)
        return 1 if gap < 0.075 else 0 if i < 7 else 2
    def under_(a, r, y, v):
        return r * (1 + 0.03 * abs(math.sin(a * 7))), y
    rim = lathe("rim", [(0, 0.8), (0.8, 0.8), (0.98, 1.1), (1.08, 0.7), (1.10, 0.0), (1.02, -0.9), (0.8, -0.8), (0.4, -0.6), (0, -0.6)], 300, 60, under_)
    rim = shape(rim, lambda p: V(p.x * long, p.y + 0.004 * 0, p.z * wide))
    notch = [rope("notch", [(math.cos(a) * long * 0.98, 1.05, math.sin(a) * wide * 0.98), (math.cos(a) * long * 1.09, 0.5, math.sin(a) * wide * 1.09), (math.cos(a) * long * 1.07, -0.6, math.sin(a) * wide * 1.07)], 0.27, 8) for a in [k / 14 * TAU for k in range(14)]]
    # It bends down over the flanks.
    bent = lambda p: V(p.x, p.y - 0.030 * p.z * p.z - 0.004 * p.x * p.x, p.z * 0.97)
    parts = [ink(top, paint), ink(rim, 3), *[ink(o, 1) for o in notch]]
    for o in parts:
        shape(o, bent)
    return parts, dict(voxel=0.38, reach=1.8, floor=0.25, **FINE)


def patch():
    # A planet with a ring, sewn onto the chest.
    disc = put(slab("disc", lambda a: (3.2 * math.cos(a), 3.2 * math.sin(a)), 0.9, 120, 30, 0.5), (0, -4.2, 0))
    rim = rope("rim", [(0.1, -4.2 + math.cos(a) * 3.2, math.sin(a) * 3.2) for a in np.linspace(0, TAU, 120, False)], [0.40 + 0.07 * (i % 2) for i in range(120)], 10, True)
    planet = orb("planet", (0.35, -4.2, 0), (0.75, 1.45, 1.45), 4)
    c, s = math.cos(0.42), math.sin(0.42)
    ring = rope("ring", [(0.75 + 0.55 * math.cos(a), -4.2 + c * 0.55 * math.cos(a) * -1 + s * 2.45 * math.sin(a), -s * 0.55 * math.cos(a) * -1 + c * 2.45 * math.sin(a)) for a in np.linspace(0, TAU, 80, False)], 0.22, 8, True)
    stars = [put(slab("star", star(4, 0.55, 0.22), 0.5, 50, 14, 0.5), (0.5, -4.2 + b, d)) for b, d in ((1.95, -1.2), (-1.9, 1.35), (1.7, 1.6), (-1.7, -1.5))]
    parts = [ink(disc, 1), ink(rim, 2), ink(planet, 2), ink(ring, 0), *[ink(o, 0) for o in stars]]
    return parts, dict(voxel=0.18, reach=1.0, floor=0.25, **FINE)


# ---- The cloth, seen from above: x across it and y along it. ----

def lay(o, at, turn=0.0):
    c, s = math.cos(turn), math.sin(turn)
    for v in o.data.vertices:
        x, y = v.co.x, v.co.y
        v.co = (at[0] + x * c - y * s, at[1] + x * s + y * c, v.co.z + (at[2] if len(at) > 2 else 0))
    return o


def flat(name, r, z=0.0, wide=None, high=0.12):
    return ball(name, (0, 0, z), (r, wide or r, high), 4)


def twill(size):
    n = 15
    w = size / n
    # Threads that go over two and under one, each a step further.
    for i in range(n):
        for j in range(n):
            x, y = (i + 0.5) * w - size / 2, (j + 0.5) * w - size / 2
            if (i + j) % 3 == 0:
                tube("thread", [(x + w * 1.45 * math.cos(1.0) * t, y + w * 1.45 * math.sin(1.0) * t, 0.30 * (1 - t * t)) for t in np.linspace(-1, 1, 7)], [w * k for k in (0.30, 0.40, 0.45, 0.46, 0.45, 0.40, 0.30)], 10)
    under(size, -0.05)


def flannel(size):
    n = 14
    w = size / n
    for i in range(n):
        for j in range(n):
            x, y = (i + 0.5) * w - size / 2, (j + 0.5) * w - size / 2
            a = 0.0 if (i + j) % 2 else math.pi / 2
            c, s = math.cos(a), math.sin(a)
            tube("thread", [(x + c * t * w, y + s * t * w, 0.22 * math.cos(t * 1.5)) for t in np.linspace(-1, 1, 7)], w * 0.42, 9)
    under(size, -0.2)


def quilt(size):
    rnd = random.Random(3)
    folds = [(rnd.random(), rnd.randint(1, 3), rnd.random() * TAU, 0.6 + 0.4 * rnd.random()) for _ in range(9)]

    def f(u, v):
        k = (v * 2) % 1.0
        d = min(k, 1 - k) * 2
        z = 1.9 * math.sin(d * math.pi / 2) ** 0.55
        # Down that is pulled in at the seam.
        pull = sum(a * math.cos((u * (3 + 2 * m) + s) * TAU + p + (v * 2 // 1) * 1.7) for s, m, p, a in folds) / 5
        z += 0.42 * pull * math.exp(-(d / 0.30) ** 2) * d ** 0.4 * 2 + 0.10 * math.sin((u * 2 + v * 2) * TAU) * d
        z += -0.25 * math.exp(-(d / 0.04) ** 2)
        return ((u - 0.5) * size, (v - 0.5) * size, z)
    grid("quilt", f, 260, 260, (False, False))


def fleece(size):
    rnd = random.Random(7)
    for i in range(520):
        x, y = (rnd.random() - 0.5) * size, (rnd.random() - 0.5) * size
        r = size * (0.022 + 0.018 * rnd.random())
        ball("tuft", (x, y, rnd.random() * 0.35), (r, r, r * 0.8), 2)
    under(size, -0.1)


def scales(size):
    n, m = 4, 6
    w, h = size / n, size / m
    for j in range(m):
        for i in range(n):
            x = (i + 0.5 * (j % 2) + 0.5) * w - size / 2
            y = (j + 0.5) * h - size / 2
            def f(u, v, x=x, y=y):
                a, r = u * TAU, v
                px, py = math.cos(a) * r * w * 0.56, math.sin(a) * r * h * 1.05
                return (x + px, y + py, 0.55 * math.sqrt(max(0.0, 1 - r ** 3)) + 0.42 * py / h - 0.06 * math.cos(r * 14) * r)
            grid("scale", f, 48, 20, (True, False))
    under(size, -0.8)


def hibiscus(size):
    for x, y, r, turn in ((-0.22, -0.24, 2.25, 0.2), (0.26, 0.24, 2.0, 0.9), (0.30, -0.32, 1.25, 0.5), (-0.28, 0.30, 1.35, 1.4)):
        at = (x * size, y * size)
        for i in range(5):
            a = turn + i / 5 * TAU
            p = flat("petal", r * 0.46, 0, r * 0.31)
            for v in p.data.vertices:
                k = 1 + 0.045 * math.cos(9 * math.atan2(v.co.y, v.co.x))
                v.co.x, v.co.y = v.co.x * k + r * 0.50, v.co.y * k
            lay(p, at, a)
            q = flat("none", r * 0.30, 0.2, r * 0.035)
            for v in q.data.vertices:
                v.co.x += r * 0.42
            lay(q, at, a)
        q = flat("none", r * 0.13, 0.3)
        lay(q, at)
        # What stands out of it.
        lay(tube("pistil", [(0, 0, 0.6), (r * 0.35, r * 0.08, 0.6), (r * 0.66, r * 0.24, 0.6)], r * 0.05, 8), at, turn + 0.63)
        for d in (-0.07, 0.0, 0.07):
            lay(ball("dot", (r * (0.68 + d * 0.3), r * (0.25 + d), 0.65), (r * 0.055,) * 3, 2), at, turn + 0.63)


def fronds(size):
    for x, y, r, turn in ((-0.22, -0.24, 2.25, 0.2), (0.26, 0.24, 2.0, 0.9), (0.30, -0.32, 1.25, 0.5), (-0.28, 0.30, 1.35, 1.4)):
        for a in (turn + 0.5, turn + 2.4, turn + 4.3):
            at = (x * size + math.cos(a) * r * 0.75, y * size + math.sin(a) * r * 0.75)
            for i in range(6):
                for s in (-1, 1):
                    b = flat("leaf", r * 0.26 * (1 - 0.09 * i), 0, r * 0.062)
                    for v in b.data.vertices:
                        v.co.x += r * 0.22
                    c, q = math.cos(s * 0.75), math.sin(s * 0.75)
                    for v in b.data.vertices:
                        v.co = (v.co.x * c - v.co.y * q + r * 0.25 * i, v.co.x * q + v.co.y * c, v.co.z)
                    lay(b, at, a)
            lay(tube("rib", [(0, 0, 0), (r * 0.8, 0, 0), (r * 1.5, 0, 0)], r * 0.035, 6), at, a)


def waves(size):
    n, m = 3, 6
    w, h = size / n, size / m
    # Each row lies on the one behind it.
    for j in range(-4, m + 4):
        for i in range(-1, n + 1):
            x, y = (i + 0.5 * (j % 2) + 0.5) * w - size / 2, (j + 0.0) * h - size / 2
            z = -0.5 * j
            for k, (r, name) in enumerate(((0.5, "wave"), (0.435, "none"), (0.36, "wave"), (0.295, "none"), (0.22, "wave"), (0.155, "none"), (0.09, "wave"))):
                ball(name, (x, y, z + k * 0.04), (w * r, w * r, 0.03), 4)


# It has all its neighbours already: each row lies on the next one, once round there would be no last one.
waves.alone = True


def brocade(size):
    for x, y in ((-0.25, -0.25), (0.25, 0.25)):
        at = (x * size, y * size)
        for r, name in ((1.72, "ring"), (1.50, "none"), (1.36, "ring"), (1.24, "none")):
            lay(flat(name, r, {1.72: 0, 1.50: 0.2, 1.36: 0.4, 1.24: 0.6}[r]), at)
        # A flower in the middle of it.
        for i in range(8):
            p = flat("petal", 0.42, 0.9, 0.20)
            for v in p.data.vertices:
                v.co.x += 0.62
            lay(p, at, i / 8 * TAU)
        lay(flat("core", 0.22, 0.9), at)
        for i in range(16):
            lay(ball("bead", (1.94, 0, 0), (0.09, 0.09, 0.09), 2), at, i / 16 * TAU)
    for x, y in ((0.25, -0.25), (-0.25, 0.25)):
        # And a cloud between them: two curls and a tail.
        at = (x * size, y * size)
        for s in (-1, 1):
            curl = [(s * (0.55 + math.cos(a) * (0.52 - 0.062 * a)), 0.1 + math.sin(a) * (0.52 - 0.062 * a), 0) for a in np.linspace(-0.6, 5.6, 40)]
            lay(tube("curl", curl, 0.10, 8), at)
            lay(tube("tail", [(s * 0.2, -0.42, 0), (s * 0.9, -0.62, 0), (s * 1.45, -0.40, 0), (s * 1.6, -0.1, 0)], [0.1, 0.11, 0.09, 0.05], 8), at)
        lay(flat("dot", 0.16), (at[0], at[1] + 0.95))
        lay(flat("dot", 0.13), (at[0], at[1] - 1.0))


THINGS = dict(hood=hood, cords=cords, placket=placket, collar=collar, obi=obi, tulle=tulle, beewing=beewing, wing=wing, plate=plate, backpack=backpack, lifepack=lifepack, shell=shell, patch=patch)
TILES = dict(twill=(twill, 6.0), flannel=(flannel, 6.0), quilt=(quilt, 8.0), fleece=(fleece, 8.0), scales=(scales, 8.0), hibiscus=(hibiscus, 9.0), fronds=(fronds, 9.0), waves=(waves, 9.0), brocade=(brocade, 9.0))
if __name__ == "__main__":
    run(THINGS, TILES)

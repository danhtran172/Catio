"""Fifteen things for the neck of the cat. Run it like `wear.py`. What hangs down has its origin where it is tied on, and looks forward. What goes all
around is only one of fourteen parts, `LONG` from its left to its right, and the app puts them round whatever neck there is: see `src/dress.rs`."""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from kit import *  # noqa: E402,F403

LONG = 5.6
FINE = dict(inks=True, margin=0.6)


def bail(y, r=0.75, thick=0.26):
    """The little ring that a pendant hangs from."""
    return rope("bail", [(0, y + math.cos(a) * r, math.sin(a) * r) for a in np.linspace(0, TAU, 36, False)], thick, 10, True)


def links():
    """A chain: two and a half links on each part, each turned against the last."""
    parts = []
    n = 4
    for i in range(n):
        z = ((i + 0.5) / n - 0.5) * LONG
        flat = i % 2
        pts = []
        for a in np.linspace(0, TAU, 40, False):
            l, w = se(math.cos(a), 0.8) * 1.05, se(math.sin(a), 0.8) * 0.62
            pts.append((w * 0.8, w * 0.5, z + l) if flat else (-w * 0.5, w * 0.8, z + l))
        parts.append(ink(rope("link", pts, 0.27, 10, True), 1))
    return parts, dict(voxel=0.17, reach=0.8, floor=0.2, **FINE)


def medal():
    parts = []
    # A ribbon with a stripe down its middle that comes together from both sides.
    for s in (-1, 1):
        def band(u, v, s=s):
            b = u * TAU
            q, w = se(math.sin(b), 0.5), se(math.cos(b), 0.7)
            t = v * 1.0
            y, z = 1.2 - 8.6 * t, s * (4.4 * (1 - t) ** 1.0 + 0.0)
            return V(0.10 * s + 0.35 * math.sin(t * 3) + w * 0.30, y + q * 0.55 * s * 0.8, z + q * 1.25)
        parts.append(ink(sheet("band", band, 60, 60, (True, False), True), lambda p, s=s: 1 if abs(p.z - s * 4.4 * (1 - (1.2 - p.y) / 8.6)) < 0.42 else 0))
    y0 = -11.6
    disc = lathe("disc", [(0, 0.55), (2.5, 0.55), (2.95, 0.6), (3.2, 0.95), (3.65, 1.0), (3.9, 0.7), (3.9, -0.5), (3.6, -0.75), (2, -0.75), (0, -0.75)], 140, 70)
    parts.append(ink(put(disc, (0, y0, 0), [("z", -math.pi / 2)]), 2))
    parts.append(ink(put(slab("star", star(5, 2.35, 1.05, 0.08), 0.9, 100, 26, 0.45, 0.3), (0.65, y0, 0)), 3))
    parts += [ink(orb("bead", (0.8, y0 + math.cos(a) * 2.6, math.sin(a) * 2.6), 0.2, 2), 3) for a in np.linspace(math.pi / 5, TAU + math.pi / 5, 5, False)]
    parts.append(ink(bail(y0 + 4.4, 0.8, 0.28), 2))
    parts.append(ink(block("clip", (0, y0 + 5.0, 0), (0.95, 0.8, 2.9), 0.25), 2))
    return parts, dict(voxel=0.21, reach=1.4, floor=0.2, **FINE)


def pearls():
    parts = [ink(orb("pearl", (0.1, 0, (i - 0.5) * LONG / 2), 1.36, 5), 0) for i in range(2)]
    parts += [ink(put(hoop("gold", 0.42, 0.18, 0.18, 0, 24, 8, 1.0), (0, 0, z), [("x", math.pi / 2)]), 1) for z in (-LONG / 2 + 0.0, 0.0)]
    return parts, dict(voxel=0.19, reach=0.8, floor=0.3, **FINE)


def pearl():
    # One that is larger than the others, set in gold.
    y = -2.9
    parts = [ink(orb("drop", (0, y, 0), (1.75, 1.95, 1.75), 5), 0), ink(bail(-0.3, 0.62, 0.22), 1)]
    cup = lathe("cup", [(0, 2.35), (0.35, 2.3), (0.6, 2.0), (1.1, 1.75), (1.45, 1.2), (1.2, 1.1), (0, 1.3)], 64, 40, lambda a, r, h, v: (r * (1 + 0.14 * math.cos(6 * a) * smoothstep(0.9, 1.4, r)), h))
    parts.append(ink(put(cup, (0, y, 0)), 1))
    return parts, dict(voxel=0.17, reach=1.0, floor=0.3, **FINE)


def lei():
    parts = []
    petals, core = flower(3.2, 5, 0.50, 0.32, 0.22, 0.10)
    parts += [ink(put(o, (0.9, 0.1, 0), [("z", 0.10)]), 0) for o in petals] + [ink(put(core, (0.9, 0.1, 0), [("z", 0.10)]), 2)]
    for s in (-1, 1):
        parts.append(ink(put(leaf(3.3, 0.95, 0.25, 4, 0.42), (0.3, 0.3 * s, 0.8 * s), [("x", s * 1.05 + (math.pi if s > 0 else 0) * 0), ("z", 0.1)]), 3))
        parts.append(ink(put(leaf(3.0, 0.85, 0.25, 4, 0.42), (0.3, -0.5, 0.6 * s), [("x", s * 2.1)]), 3))
    parts.append(ink(rope("string", [(0, 0, -LONG / 2), (0, 0, 0), (0, 0, LONG / 2)], 0.35), 3))
    return parts, dict(voxel=0.24, reach=1.4, floor=0.3, **FINE)


def hangs(name, edge, thick=0.75, bend=0.055, folds=None, nu=140, nv=44):
    """Cloth that hangs from the neck, bent round the chest. `edge(a)`: up and to the side, from the middle of it at the origin."""
    def f(u, v):
        s = 1 - abs(v * 2 - 1)
        q = math.sin(s * math.pi / 2)
        side = 1 if v < 0.5 else -1
        y, z = edge(u * TAU)
        y, z = y * q, z * q
        x = side * thick / 2 * (1 - q ** 8) ** 0.5
        return V(x - bend * z * z + (folds(y, z) if folds else 0.0), y, z)
    return sheet(name, f, nu, nv)


def bandana():
    def edge(a):
        # A triangle with its long side above, and round corners.
        pts = [(1.8, 0), (1.7, 7.6), (0.5, 8.4), (-4.4, 4.6), (-9.2, 0.55), (-9.2, -0.55), (-4.4, -4.6), (0.5, -8.4), (1.7, -7.6)]
        return curve(pts, a / TAU, True)
    folds = lambda y, z: 0.30 * math.cos(z * 1.1 + 0.25 * y) * smoothstep(-7, 1.5, y) + 0.05 * (y - 1.8)

    def near(y, z, k):
        best = 1e9
        n = 90
        for i in range(n):
            q = EDGE[i]
            best = min(best, math.hypot(q[0] - y, q[1] - z))
        return best
    EDGE = [edge(i / 90 * TAU) for i in range(90)]
    cloth = hangs("cloth", edge, 0.8, 0.045, folds, 280, 130)
    x = lambda y, z: -0.045 * z * z + folds(y, z) + 0.36
    parts = [ink(cloth, lambda p: 1 if 0.75 < near(p.y, p.z, 0) < 1.15 else 0)]
    # Printed all over: a drop with a curl, and dots.
    for y, z, r, turn in ((-1.4, 0, 1.0, 0.0), (-0.9, 3.7, 0.78, 0.6), (-0.9, -3.7, 0.78, -0.6), (-4.6, 0.0, 0.8, 0.2), (-3.6, 2.4, 0.55, 0.9), (-3.6, -2.4, 0.55, -0.9)):
        def drop(a, r=r, turn=turn):
            k = r * (0.85 + 0.75 * max(0.0, math.cos(a)) ** 7)
            return k * math.cos(a) * math.cos(turn) - k * 0.8 * math.sin(a) * math.sin(turn), k * math.cos(a) * math.sin(turn) + k * 0.8 * math.sin(a) * math.cos(turn)
        parts.append(ink(put(slab("drop", drop, 0.42, 50, 16, 0.5), (x(y, z), y, z), [("y", 0.09 * z)]), 1))
        parts.append(ink(orb("dot", (x(y - 0.1, z) + 0.12, y - 0.1, z), (0.22, r * 0.38, r * 0.34), 2), 0))
    for y, z in ((0.3, 1.9), (0.3, -1.9), (-2.7, 1.2), (-2.7, -1.2), (-6.3, 0.0), (0.2, 5.9), (0.2, -5.9), (-2.2, 5.0), (-2.2, -5.0), (0.75, 0)):
        parts.append(ink(orb("dot", (x(y, z), y, z), (0.2, 0.30, 0.30), 2), 1))
    return parts, dict(voxel=0.23, reach=1.8, floor=0.2, **FINE)


def necktie():
    def knot(u, v):
        a, t = u * TAU, v
        y = 1.6 - 3.5 * t
        w = 2.15 - 0.75 * t + 0.25 * math.sin(t * math.pi)
        d = 1.25 * math.sin(math.pi * min(1, 0.12 + 0.80 * t)) ** 0.5
        return V(0.2 + se(math.cos(a), 0.7) * d, y - 0.30 * math.cos(math.sin(a) * 1.4) * (1 - t), se(math.sin(a), 0.7) * w)

    def blade(u, v):
        a = u * TAU
        q, w = se(math.sin(a), 0.5), se(math.cos(a), 0.6)
        t = v
        long = 12.6
        half = 1.15 + 1.75 * smoothstep(0, 0.85, t) if t < 0.84 else 2.9 * (1 - t) / 0.16
        half = max(half, 0.05)
        crease = 0.45 * math.exp(-(q * half / 0.8) ** 2) * smoothstep(0.35, 0.0, t)
        return V(-0.35 + 0.5 * math.sin(t * 2.6) + w * 0.42 - crease - 0.03 * (q * half) ** 2, -1.4 - long * t, q * half)

    def stripes(p):
        k = ((p.y + p.z * 0.75) / 2.3) % 1.0
        return 1 if k < 0.26 else 2 if 0.38 < k < 0.48 else 0
    parts = [ink(sheet("blade", blade, 160, 320, (True, False), True), stripes), ink(sheet("knot", knot, 90, 60, (True, False), True), lambda p: 1 if ((p.y - p.z * 0.75) / 2.3 + 0.1) % 1.0 < 0.26 else 0)]
    def back(u, v):
        p = blade(u, v)
        return V(p.x - 0.7, p.y * 0.80 - 0.3, p.z * 0.62 + 0.45 * v * 1.5)
    parts.append(ink(sheet("back", back, 40, 60, (True, False), True), 3))
    parts.append(ink(block("pin", (0.45, -7.4, 0.2), (0.5, 0.5, 3.4), 0.18), 2))
    return parts, dict(voxel=0.21, reach=1.5, floor=0.2, **FINE)


def ruff():
    parts = []
    # A wave of starched linen on each part, edged with lace, in two layers.
    for l, (y0, far, lean) in enumerate(((0.9, 5.0, 0.18), (-1.0, 5.7, -0.30))):
        def wave(u, v, y0=y0, far=far, lean=lean, l=l):
            # Round the thickness of the cloth, and along the neck.
            b = u * TAU
            q, w = 0.5 + 0.5 * se(math.cos(b), 0.7), se(math.sin(b), 0.6)
            z = (v - 0.5) * (LONG + 0.02)
            a = (v + 0.5 * l) * TAU
            out = q * far + 0.22 * math.cos(v * 12 * TAU) * smoothstep(0.85, 1, q)
            h = math.sin(a) * (0.25 + 1.15 * smoothstep(0, 1, q))
            z = min(max(z, -LONG / 2), LONG / 2)
            return V(out - 0.6, y0 + lean * out + h + w * 0.42, z)
        parts.append(ink(sheet("wave", wave, 56, 120, (True, False), True), lambda p, far=far: 1 if p.x > far - 1.55 else 0))
    parts.append(ink(rope("cord", [(0.2, 0, -LONG / 2), (0.2, 0, 0), (0.2, 0, LONG / 2)], 1.1, 16), 2))
    return parts, dict(voxel=0.25, reach=1.6, floor=0.2, **FINE)


def bib():
    def edge(a):
        r = 1.0
        # Scallops all round, but for the top.
        y, z = math.cos(a), math.sin(a)
        k = 1 + 0.045 * abs(math.sin(a * 9)) ** 0.7 * smoothstep(0.75, 0.4, y)
        y = -3.7 + y * (5.0 if y > 0 else 6.0)
        z = se(z, 0.85) * 6.6
        # Cut out for the neck.
        y -= 1.5 * math.exp(-(z / 3.2) ** 2) * (math.cos(a) > 0)
        return -3.7 + (y + 3.7) * k, z * k
    folds = lambda y, z: 0.035 * (y + 0) + 0.12 * math.sin(z * 0.9 + 1) * smoothstep(-8, 0, y)

    def f(a):
        y, z = edge(a)
        return y + 3.7, z

    def bent(o):
        return shape(o, lambda p: V(p.x - 0.045 * p.z ** 2 + folds(p.y, p.z), p.y, p.z))
    cloth = bent(put(slab("cloth", f, 0.95, 320, 60, 0.5), (0, -3.7, 0)))
    hem = bent(rope("hem", [(0.25, y * 0.93 - 3.7, z * 0.93) for y, z in (f(a) for a in np.linspace(0, TAU, 200, False))], 0.30, 10, True))
    # A fish sewn onto it, with a stitch all round.
    def body(a):
        return (1.55 * math.sin(a) * (1 - 0.10 * math.cos(a)), 2.7 * math.cos(a) - 0.4)
    fish = [bent(put(slab("fish", body, 1.1, 90, 26, 0.6, 0.2), (0.45, -4.5, 0)))]
    tail = lambda a: (1.55 * math.sin(a) * (0.62 + 0.38 * abs(math.sin(a))), -0.1 + 1.0 * math.cos(a) * (0.75 + 0.25 * math.cos(2 * a)))
    fish.append(bent(put(slab("tail", tail, 0.95, 70, 20, 0.6, 0.1), (0.45, -4.5, 3.05))))
    fish.append(bent(put(slab("fin", lambda a: (0.8 * math.cos(a), 0.95 * math.sin(a)), 0.9, 50, 14, 0.6), (0.4, -3.0, -0.2))))
    eye = [bent(orb("eye", (1.15, -4.15, -1.75), (0.3, 0.36, 0.36), 3))]
    lines = [bent(rope("line", [(1.10 - 0.05 * abs(t), -4.5 + 0.95 * t, z + 0.35 * (1 - t * t)) for t in np.linspace(-1, 1, 12)], 0.15, 8)) for z in (-0.35, 0.65, 1.55)]
    parts = [ink(cloth, 0), ink(hem, 1), *[ink(o, 2) for o in fish], *[ink(o, 3) for o in eye], *[ink(o, 1) for o in lines]]
    return parts, dict(voxel=0.23, reach=1.8, floor=0.2, **FINE)


def locket():
    y = -4.0
    parts = [ink(put(slab("heart", heart(3.0), 2.3, 130, 50, 0.9, 0.35), (0, y, 0)), 0)]
    rim = [(lambda q: (0.0, y + q[0] * 1.03, q[1] * 1.03))(heart(3.0)(a)) for a in np.linspace(0, TAU, 160, False)]
    parts.append(ink(rope("rim", rim, 0.42, 12, True), 1))
    parts.append(ink(bail(-0.55, 0.72, 0.25), 1))
    # A small paw of gold on it.
    parts += [ink(o, 1) for o in paw((1.42, y + 0.25, 0), 1.15, 0.30)]
    return parts, dict(voxel=0.18, reach=1.2, floor=0.25, **FINE)


def fishtag():
    # A tag of brass that has the shape of a fish, with bones engraved on it.
    y = -3.9
    def body(a):
        return (2.1 * math.sin(a), 3.4 * math.cos(a) - 0.5)
    parts = [ink(put(slab("fish", body, 1.05, 120, 30, 0.5, 0.18), (0, y, 0)), 1)]
    tail = lambda a: (2.1 * math.sin(a) * (0.55 + 0.45 * abs(math.sin(a))), 1.15 * math.cos(a) * (0.7 + 0.3 * math.cos(2 * a)))
    parts.append(ink(put(slab("tail", tail, 0.95, 90, 24, 0.5, 0.1), (0, y, 3.7)), 1))
    parts.append(ink(orb("eye", (0.62, y + 0.45, -2.25), (0.22, 0.42, 0.42), 3), 2))
    parts.append(ink(rope("spine", [(0.66, y, -1.2), (0.72, y, 0.6), (0.55, y, 2.6)], 0.17, 8), 2))
    parts += [ink(rope("bone", [(0.52, y - h, z + 0.3), (0.72, y, z), (0.52, y + h, z + 0.3)], 0.15, 8), 2) for z, h in ((-0.7, 1.2), (0.2, 1.25), (1.1, 0.95), (1.9, 0.6))]
    parts.append(ink(put(rope("lip", [(0.62, y - 0.35, -3.25), (0.66, y - 0.5, -2.8), (0.68, y - 0.42, -2.4)], 0.13, 8)), 2))
    parts.append(ink(bail(-1.0, 0.95, 0.27), 3))
    parts.append(ink(orb("lug", (0, y + 2.1, 0), (0.5, 0.6, 0.6), 3), 1))
    return parts, dict(voxel=0.17, reach=1.0, floor=0.2, **FINE)


def spikes():
    def strap(u, v):
        b = u * TAU
        z = (v - 0.5) * LONG
        line = 0.13 * math.exp(-((abs(math.sin(b)) - 0.72) / 0.07) ** 2) * abs(math.sin(v * math.pi * 8)) * (math.cos(b) > 0)
        return V(se(math.cos(b), 0.5) * 0.65 + line, se(math.sin(b), 0.5) * 1.75, z)
    parts = [ink(sheet("strap", strap, 90, 70, (True, False), True), lambda p: 2 if p.x > 0.70 and abs(abs(p.y) - 1.28) < 0.16 else 0)]
    cone = lathe("cone", [(0, 3.7), (0.22, 3.55), (0.55, 2.4), (0.95, 0.9), (1.25, 0.45), (1.3, 0.05), (0, 0)], 60, 50)
    parts.append(ink(put(cone, (0.45, 0, 0), [("z", -math.pi / 2)]), 1))
    parts += [ink(orb("stud", (0.65, 0, z), (0.45, 0.5, 0.5), 3), 1) for z in (-LONG / 2 + 0.55, LONG / 2 - 0.55)]
    return parts, dict(voxel=0.20, reach=1.0, floor=0.15, **FINE)


def camera():
    y = -4.6
    parts = [ink(block("body", (0, y, 0), (3.4, 5.4, 9.0), 0.75, 6), 0), ink(block("grip", (0.12, y - 0.55, 0), (3.5, 2.9, 9.12), 0.6, 6), 1)]
    parts.append(ink(block("top", (0, y + 3.0, -0.2), (2.7, 1.3, 3.6), 0.5, 5), 3))
    parts.append(ink(put(lathe("lens", [(0, 2.3), (1.45, 2.3), (1.7, 2.75), (2.05, 2.8), (2.25, 2.5), (2.25, 1.3), (2.55, 1.15), (2.55, 0.2), (2.3, 0), (0, 0)], 100, 70, lambda a, r, h, v: (r + 0.07 * math.cos(30 * a) * (r > 2.1), h)), (1.45, y - 0.2, 0), [("z", -math.pi / 2)]), 1))
    parts.append(ink(put(hoop("ring", 2.32, 0.18, 0.22, 0, 80, 10, 1.0), (3.05, y - 0.2, 0), [("z", -math.pi / 2)]), 3))
    parts.append(ink(orb("glass", (3.45, y - 0.2, 0), (0.75, 1.45, 1.45), 4), 2))
    parts += [ink(orb("shine", (4.12, y + 0.45, -0.5), (0.18, 0.38, 0.34), 2), 3)]
    parts.append(ink(orb("button", (0, y + 2.85, 3.1), (0.8, 0.5, 0.8), 3), 2))
    parts.append(ink(put(lathe("dial", [(0, 0.75), (0.95, 0.75), (1.05, 0.6), (1.05, 0), (0, 0)], 60, 24, lambda a, r, h, v: (r + 0.06 * math.cos(16 * a) * (r > 0.9), h)), (0, y + 2.6, -3.1)), 3))
    parts.append(ink(block("flash", (1.35, y + 3.05, -0.2), (0.35, 0.75, 2.5), 0.12, 3), 2))
    parts.append(ink(orb("lamp", (1.85, y + 1.6, 3.2), (0.25, 0.45, 0.45), 3), 2))
    for s in (-1, 1):
        parts.append(ink(rope("strap", [(0, y + 1.4, 4.55 * s), (0, y + 3.8, 4.7 * s), (-0.3, 1.2, 4.0 * s), (-0.6, 2.4, 3.6 * s)], 0.55, 14), 1))
        parts.append(ink(orb("lug", (0, y + 1.5, 4.6 * s), 0.7, 3), 3))
    return parts, dict(voxel=0.22, reach=1.5, floor=0.2, **FINE)


def moon():
    y = -4.6
    # A crescent, thick in its middle, and a star that hangs within it.
    c = [(0, y + math.cos(a) * 3.0, -0.4 + math.sin(a) * 3.0) for a in np.linspace(0.75, TAU - 0.95, 70)]
    r = [0.18 + 1.15 * math.sin(math.pi * t) ** 0.85 for t in np.linspace(0, 1, 70)]
    m = shape(rope("moon", c, r, 24), lambda p: V(p.x * 0.72, p.y, p.z))
    parts = [ink(m, 1), ink(put(slab("star", star(5, 1.75, 0.85, 0.12), 1.0, 90, 26, 0.6, 0.35), (0.1, y + 0.1, 1.1), [("x", 0.15)]), 0)]
    parts.append(ink(rope("thread", [(0, y + 2.9, 0.9), (0, y + 2.2, 1.0), (0, y + 1.6, 1.1)], 0.20, 8), 1))
    parts += [ink(orb("crater", (0.76, y + b, -3.35 + d), (0.18, q, q), 2), 2) for b, d, q in ((0.8, 0.15, 0.36), (-0.6, -0.05, 0.45), (-1.7, 0.8, 0.28))]
    parts.append(ink(bail(-0.9, 0.7, 0.24), 1))
    parts.append(ink(rope("hook", [(0, y + 2.1, 1.75), (0, y + 2.75, 1.15), (0, y + 3.0, 0.4), (0, y + 3.4, 0)], [0.34, 0.32, 0.30, 0.30], 12), 1))
    return parts, dict(voxel=0.17, reach=1.0, floor=0.25, **FINE)


def maple(r):
    def f(a):
        pts = [(0, 1.0), (22, 0.50), (30, 0.62), (52, 0.90), (68, 0.42), (80, 0.52), (102, 0.72), (128, 0.30), (150, 0.36), (172, 0.14), (180, 0.12)]
        d = math.degrees(a if a <= math.pi else TAU - a)
        for (p, q), (s, t) in zip(pts, pts[1:]):
            if d <= s:
                k = q + (t - q) * (d - p) / (s - p)
                break
        return math.cos(a) * r * k, math.sin(a) * r * k
    return f


def leaves():
    parts = []
    for (x, y, z, turn, lean, r, k) in ((1.3, -1.3, 0.2, 2.7, 0.25, 3.5, 0), (0.9, 1.0, -1.7, 0.7, -0.2, 2.9, 1), (0.8, 0.9, 1.7, -0.9, -0.25, 2.8, 2)):
        l = slab("leaf", maple(r), 0.55, 150, 30, 0.5)
        l = shape(l, lambda p, r=r: V(p.x + 0.35 * r * (math.hypot(p.y, p.z) / r) ** 2 * 0.6 + 0.10 * math.cos(math.atan2(p.z, p.y) * 7) * math.hypot(p.y, p.z) / r, p.y, p.z))
        veins = [rope("vein", [(0.18, 0, 0), (0.22 + 0.21 * r * 0.16, math.cos(a) * r * 0.4 * q, math.sin(a) * r * 0.4 * q), (0.16 + 0.21 * r * 0.55 * q * q, math.cos(a) * r * 0.78 * q, math.sin(a) * r * 0.78 * q)], [0.17, 0.14, 0.08], 7) for a, q in ((0, 1.0), (0.9, 0.9), (-0.9, 0.9), (1.78, 0.7), (-1.78, 0.7))]
        stem = rope("stem", [(0.1, 0, 0), (0, -r * 0.35, 0.1), (-0.2, -r * 0.6, 0.35)], 0.2, 8)
        how = ((x, y, z), [("x", turn), ("z", lean)])
        parts += [ink(put(l, *how), k)] + [ink(put(o, *how), 2 if k != 2 else 1) for o in [*veins, stem]]
    parts += [ink(orb("berry", p, 0.62, 3), 3) for p in ((2.0, 0.2, 0.5), (2.1, 0.7, -0.5), (2.2, -0.35, -0.35))]
    parts.append(ink(rope("twig", [(0, 0, -LONG / 2), (0.15, 0.25, 0), (0, 0, LONG / 2)], 0.42), 3))
    return parts, dict(voxel=0.22, reach=1.3, floor=0.3, **FINE)


def boa():
    noise.seed_set(4)
    parts = []
    def core(u, v):
        a = u * TAU
        r = 2.0 + 0.25 * math.sin(v * TAU)
        return V(0.8 + math.cos(a) * r, math.sin(a) * r, (v - 0.5) * LONG)
    parts.append(ink(fluff(sheet("core", core, 60, 40, (True, False), True), 0.5, 0.9), 0))
    # Down that stands off in all directions.
    n = 74
    for i in range(n):
        t = (i + 0.5) / n
        z = (t - 0.5) * LONG * 0.96
        a = i * 2.39996
        d = V(math.cos(a), math.sin(a), 0.55 * (noise.random() - 0.5)).normalized()
        long = 1.5 + 0.9 * noise.random()
        p = V(0.8, 0, z) + d * 1.8
        side = V(-d.y, d.x, 0.4 * (noise.random() - 0.5)).normalized()
        pts = [p + d * long * s + side * 0.75 * s * s + V(0, -0.35 * s * s, 0) for s in np.linspace(0, 1, 7)]
        parts.append(ink(rope("down", pts, [0.62, 0.72, 0.70, 0.60, 0.46, 0.32, 0.18], 8), 1 if i % 4 == 0 else 0))
    return parts, dict(voxel=0.25, reach=1.6, floor=0.35, **FINE)


def charm():
    # A little bag of brocade, as they are sold at shrines, for good luck.
    y = -5.6
    def edge(a):
        pts = [(3.3, 0), (3.2, 1.7), (2.2, 2.75), (-1.5, 2.95), (-3.7, 2.8), (-3.9, 0), (-3.7, -2.8), (-1.5, -2.95), (2.2, -2.75), (3.2, -1.7)]
        return curve(pts, a / TAU, True)
    bag = put(slab("bag", edge, 1.9, 150, 40, 0.7, 0.35), (0, y, 0))
    def pattern(p):
        # Clouds of gold in rows.
        q = V((p.z / 1.55) % 1.0 - 0.5, (p.y / 1.1) % 1.0 - 0.5, 0)
        if int(math.floor(p.y / 1.1)) % 2:
            q.x = ((p.z / 1.55 + 0.5) % 1.0) - 0.5
        d = math.hypot(q.x * 1.55, (q.y + 0.35) * 1.1)
        return 1 if 0.50 < d < 0.66 or d < 0.2 else 0
    tag = put(block("tag", (0, 0, 0), (0.45, 4.1, 1.7), 0.18), (1.18, y - 0.45, 0))
    word = paw((1.45, y - 0.1, 0), 0.72, 0.22)
    line = [ink(block("line", (1.45, y - 1.55 - 0.42 * i, 0), (0.22, 0.2, 0.95), 0.07, 2), 0) for i in range(2)]
    from wear import ribbon
    cord = []
    for o in ribbon(2.6, 1.15, 0.65, tails=2.9, fold=0.4, plump=0.9):
        cord.append(put(o, (0.95, y + 2.75, 0)))
    cord.append(rope("cord", [(0, y + 2.9, -0.5), (0, y + 4.6, -0.75), (0, 0.4, 0), (0, y + 4.6, 0.75), (0, y + 2.9, 0.5)], 0.36, 12))
    parts = [ink(bag, pattern), ink(tag, 2), *[ink(o, 0) for o in word], *line, *[ink(o, 3) for o in cord]]
    return parts, dict(voxel=0.19, reach=1.3, floor=0.2, **FINE)


run(dict(links=links, medal=medal, pearls=pearls, pearl=pearl, lei=lei, bandana=bandana, necktie=necktie, ruff=ruff, bib=bib, locket=locket, fishtag=fishtag, spikes=spikes, camera=camera, moon=moon, leaves=leaves, boa=boa, charm=charm), {})

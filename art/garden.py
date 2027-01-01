"""What grows in a garden, for a cat to wear: a tomato and the top of a carrot for its head, and what belongs to a carrot and a watermelon for its body. Run it like `wear.py`.
See `greens` and `coats` in `src/dress.rs`, which also has their colours."""
import os
import random
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from kit import *  # noqa: E402,F403

LONG = 5.6
SX, SZ = 0.94, 1.03


def tomato():
    # Plump, in lobes that run together in a hollow on top. It lies on the head, where y is 0.
    prof = [(0, 10.3), (1.6, 10.7), (4.2, 12.2), (7.4, 12.7), (10.8, 11.2), (13.1, 7.9), (13.7, 4.2), (12.6, 0.7), (10.6, -1.7), (7.5, -2.3), (3.5, -2.3), (0, -2.3)]
    lobes = [0.0, 0.17, 0.33, 0.52, 0.68, 0.85]

    def body(u, v):
        a = u * TAU
        r, y = curve(prof, v)
        r = max(r, 0.0)
        # How far it is to the next crease, and no two lobes are as wide.
        d = min(abs((u - k + 0.5) % 1.0 - 0.5) for k in lobes) * TAU
        top = 1 - smoothstep(0.30, 0.74, v)
        crease = math.exp(-(d / 0.17) ** 2) * (0.25 + 0.75 * top) * smoothstep(0.0, 3.5, r)
        full = 0.022 * math.cos(3 * a + 0.7) + 0.014 * math.cos(2 * a + 2.0)
        r *= 1 + full - 0.060 * crease
        y -= 0.95 * crease * top
        return V(math.cos(a) * r, y + 0.35 * math.sin(a + 0.8) * top, math.sin(a) * r)
    skin = sheet("skin", body, 420, 200)

    def above(u, v, lift):
        e = 2e-3
        p = body(u, v)
        n = (body(u + e, v) - body(u - e, v)).cross(body(u, v + e) - body(u, v - e)).normalized()
        return p + (n if n.y > 0 else -n) * lift
    parts = [ink(skin, 0)]
    # What it hung by: leaves that lie on it and curl up at their tips.
    rnd = random.Random(4)
    for i in range(6):
        mid = i / 6 + rnd.uniform(-0.018, 0.018)
        far, wide, curl, sway = rnd.uniform(0.475, 0.53), rnd.uniform(2.0, 2.35), rnd.uniform(0.9, 1.7), rnd.uniform(-0.028, 0.028)

        def sepal(u, v, mid=mid, far=far, wide=wide, curl=curl, sway=sway, i=i):
            b = u * TAU
            q, w = se(math.sin(b), 0.8), math.cos(b)
            half = wide * math.sin(math.pi * (0.16 + 0.84 * v) ** 0.72) ** 0.85 * (1 + 0.07 * math.sin(v * 15 + i)) + 0.16
            t = 0.085 + (far - 0.085) * v
            r = max(curve(prof, t)[0], 1.0)
            lift = 0.42 + curl * smoothstep(0.58, 1.0, v) ** 1.5 + 0.42 * abs(q) ** 1.6 * (1 - 0.5 * v) - 0.20 * math.exp(-(q * 6) ** 2)
            return above(mid + sway * v * v + q * half / r / TAU, t, lift + w * 0.36 * math.sqrt(max(0.05, 1 - q * q * 0.9)))
        parts.append(ink(sheet("sepal", sepal, 44, 60, (True, False), True), 1))
    parts.append(ink(orb("heart", (0, 11.0, 0), (2.1, 0.9, 2.1), 4), 1))
    way = [(0, 10.4, 0), (0.1, 12.6, 0.1), (-0.3, 14.6, 0.5), (-1.3, 16.4, 1.2), (-2.3, 17.5, 1.7)]
    n = 50
    stem = rope("stem", [curve(way, t) for t in np.linspace(0, 1, n)], [1.45 - 0.75 * smoothstep(0, 0.35, t) + 0.34 * smoothstep(0.75, 1, t) + 0.10 * math.sin(t * 21) for t in np.linspace(0, 1, n)], 20)
    parts.append(ink(stem, 1))
    # Where it was cut.
    end, back = V(*way[-1]), V(*curve(way, 0.95))
    parts.append(ink(rope("cut", [end - (end - back).normalized() * 0.2, end + (end - back).normalized() * 0.16], 0.72, 16), 2))
    return [shape(o, lambda p: V(p.x * SX, p.y, p.z * SZ)) for o in parts], dict(voxel=0.38, reach=2.2, floor=0.15, inks=True)


def root():
    """The top of a carrot as a hood, made round the middle of the head: smooth, full at its shoulders, and with a soft roll round the face."""
    far = 2.86
    lip = lambda a: 13.6 - 4.6 * smoothstep(0.35, 1.5, a) - 8.2 * smoothstep(1.6, far, a)

    def at(a, t, inner):
        front = lip(abs(a))
        x = front + (-2 - front) * t * 2 if t < 0.5 else -2 - 15.6 * math.sin((t - 0.5) * math.pi)
        k = 1 - 0.00050 * (x + 2) ** 2 if x > -2 else math.sqrt(max(0.0, 1 - ((x + 2) / 15.6) ** 2)) ** 0.86
        c, s = math.cos(a), math.sin(a)
        low = smoothstep(1.5, far, abs(a)) * smoothstep(-19, -9, x)
        # A little square above, as a root is where its leaves begin, and a few bulges all round it.
        y = c * (17.0 if c > 0 else 15.4 + 5.2 * low) * k
        z = s * (17.9 + 6.2 * low) * k * (1 + 0.035 * math.exp(-((a * a) ** 0.5 - 0.75) ** 2 / 0.10))
        n = V(0, c, s)
        bulge = 0.22 * math.sin(y * 0.95 + 1.2 * math.sin(a * 2 + 0.6)) + 0.10 * math.sin(y * 2.1 + x * 0.3)
        r = (bulge * smoothstep(0.02, 0.12, t) * k if not inner else -1.25)
        return V(x + (1.2 * smoothstep(-8, -17, x) if inner else 0.0), y, z) + n * r

    def f(u, v):
        t = u * 2 if u <= 0.5 else 2 - u * 2
        return at((v * 2 - 1) * (far + (3.17 - far) * smoothstep(0.30, 0.62, t)), t, u > 0.5)
    nu, nv = 180, 320
    parts = [ink(sheet("hood", f, nu, nv, (True, False), True), 0)]
    # The roll round the face goes on below the chin.
    edge = [at((v * 2 - 1) * far, 0.0, False) - V(0.4, 0, 0) for v in np.linspace(0, 1, 120)]
    parts.append(ink(rope("roll", edge, [1.15 * min(1.0, 0.55 + 6 * min(v, 1 - v)) for v in np.linspace(0, 1, 120)], 18), 0))
    return parts, dict(voxel=0.38, reach=3.0, floor=0.15, margin=0.6, inks=True)


def frond(long, droop, rise, pairs, size, seed):
    """One leaf of a carrot: it goes forward, hangs down at its end, and is feathered three times. Its parts, and how dark each is."""
    rnd = random.Random(seed)
    at = lambda t: V(long * t, rise * long * t - droop * long * t * t, 0.35 * math.sin(t * 3 + seed))
    out = [(rope("rib", [at(t) for t in np.linspace(0, 1, 20)], [0.44 - 0.16 * t for t in np.linspace(0, 1, 20)], 10), 3)]

    def blade(root, way, l, w):
        # Pointed a little, with its flat side up.
        n = V(0, 1, 0) - way * way.y
        n = n.normalized()
        side = way.cross(n)

        def f(u, v):
            b = u * TAU
            half = w * math.sin(math.pi * (0.12 + 0.86 * v) ** 0.8) ** 0.8
            return root + way * (l * v) + side * (math.sin(b) * half) + n * (math.cos(b) * (0.33 - 0.07 * v) + 0.10 * l * v * v)
        return sheet("blade", f, 14, 10, (True, False), True)
    for i in range(pairs):
        t = 0.20 + 0.72 * i / (pairs - 1)
        k = size * (0.75 + 0.5 * math.sin(math.pi * (0.25 + 0.68 * t)))
        for s in (-1, 1):
            p, ahead = at(t), (at(t + 0.02) - at(t - 0.02)).normalized()
            open_ = 1.02 + rnd.uniform(-0.10, 0.10)
            way = (ahead * math.cos(open_) + V(0, 0, s) * math.sin(open_) + V(0, rnd.uniform(-0.05, 0.16), 0)).normalized()
            dark = 2 if (i + (s > 0)) % 3 == 0 else 1
            out.append((rope("twig", [p, p + way * 1.9 * k], 0.27, 8), dark))
            # Three at its end, and one on each side before that.
            for turn, from_, l in ((0.0, 1.35, 1.35), (0.72, 1.15, 1.15), (-0.72, 1.15, 1.15), (0.95, 0.55, 0.85), (-0.95, 0.55, 0.85)):
                side = way.cross(V(0, 1, 0)).normalized()
                out.append((blade(p + way * from_ * k, (way * math.cos(turn) + side * math.sin(turn)).normalized(), l * k, 0.46 * k), dark))
    end, ahead = at(1.0), (at(1.0) - at(0.96)).normalized()
    for turn in (0.0, 0.7, -0.7):
        side = ahead.cross(V(0, 1, 0)).normalized()
        out.append((blade(end - ahead * 0.5, (ahead * math.cos(turn) + side * math.sin(turn)).normalized(), 1.5 * size, 0.5 * size), 1))
    return out


def tops():
    # A stretch of a ruff of carrot leaves: one that hangs over the shoulder, and a shorter one that stands up between two of those.
    parts = []
    for o, k in frond(7.6, 0.62, 0.16, 5, 1.0, 1):
        parts.append(ink(put(o, (0.3, 0.1, -1.35)), k))
    for o, k in frond(5.6, 0.50, 0.52, 4, 0.86, 2):
        parts.append(ink(put(o, (0.1, 0.7, 1.45), [("y", -0.06)]), k))
    parts.append(ink(rope("base", [(0, 0, -LONG / 2 - 0.1), (0, 0, 0), (0, 0, LONG / 2 + 0.1)], 1.15, 18), 2))
    return parts, dict(voxel=0.23, reach=1.7, floor=0.30, margin=0.6, inks=True)


def plume():
    # What stands up behind the neck of a carrot: five leaves out of one root. Here y is up, and x looks back.
    parts = []
    for i, (long, lean, turn) in enumerate(((13.0, 1.25, 0.0), (11.0, 1.12, 0.62), (11.4, 1.16, -0.58), (8.4, 0.78, 0.28), (8.0, 0.74, -0.34))):
        for o, k in frond(long, 0.30, 0.06, 7 if long > 10 else 5, 1.15, 3 + i):
            parts.append(ink(put(o, (0, 0, 0), [("z", lean), ("x", turn)]), k))
    parts.append(ink(orb("root", (0, 0.2, 0), (1.9, 1.5, 2.2), 4), 3))
    return parts, dict(voxel=0.28, reach=2.0, floor=0.30, margin=0.6, inks=True)


def bunch():
    # The leaves on top of a carrot, all round one root. Here y is up.
    parts = []
    for i, (long, lean, turn) in enumerate(((17.0, 1.42, 0.3), (14.6, 1.10, 1.57), (14.0, 1.12, 3.1), (14.6, 1.10, 4.71), (9.4, 0.62, 0.6), (9.8, 0.66, 2.3), (9.2, 0.60, 3.9), (9.6, 0.64, 5.5))):
        for o, k in frond(long, 0.42, 0.10, 8 if long > 10 else 5, 1.3, 9 + i):
            parts.append(ink(put(o, (0, 0, 0), [("x", 0.25 * (-1) ** i), ("z", lean), ("y", turn)]), k))
    parts.append(ink(orb("root", (0, -0.3, 0), (2.6, 1.7, 2.6), 4), 3))
    return parts, dict(voxel=0.30, reach=2.0, floor=0.25, margin=0.6, inks=True)


def vine():
    # A leaf, a tendril and a flower of a melon, on its collar. It looks forward.
    parts = []
    spine = [(0.0, 0.0), (1.5, 0.15), (4.0, 0.1), (7.2, 0.0)]

    def edge(a):
        # Five round lobes, the one at its tip the longest.
        pts = [(4.6, 0.0), (3.3, 1.15), (1.55, 0.95), (1.75, 2.75), (0.5, 3.25), (-0.35, 1.75), (-1.35, 2.45), (-2.25, 1.55), (-1.75, 0.35), (-1.75, -0.35), (-2.25, -1.55), (-1.35, -2.45), (-0.35, -1.75), (0.5, -3.25), (1.75, -2.75), (1.55, -0.95), (3.3, -1.15)]
        y, z = curve(pts, a / TAU, True)
        k = 1 + 0.035 * math.sin(a * 21)
        return y * k, z * k
    lean = [("x", 0.95), ("z", 0.20)]
    bent = lambda p: V(p.x + 0.9 - 0.055 * p.z * p.z - 0.045 * (p.y - 0.8) ** 2, p.y, p.z)
    where = (0.5, 0.2, 2.5)
    parts.append(ink(put(shape(slab("leaf", edge, 0.85, 170, 44, 0.6), bent), where, lean), 1))
    for y, z in ((4.0, 0.0), (1.2, 2.3), (1.2, -2.3), (-1.3, 1.6), (-1.3, -1.6)):
        line = [bent(V(0.42, -1.5 + (y + 1.5) * t, z * t ** 1.3)) for t in np.linspace(0, 1, 16)]
        parts.append(ink(put(rope("vein", line, [0.24 - 0.10 * t for t in np.linspace(0, 1, 16)], 8), where, lean), 2))
    # It winds like a spring.
    coil = []
    for t in np.linspace(0, 1, 120):
        a, r = t * TAU * 3.1, 1.15 * (1 - 0.55 * t) * smoothstep(0, 0.16, t)
        coil.append((0.9 + 0.5 * t + 0.9 * r * math.cos(a), -0.2 - 5.4 * t + 0.25 * r * math.sin(a), -1.6 - 0.6 * t + r * math.sin(a)))
    parts.append(ink(rope("tendril", coil, [0.40 - 0.12 * i / 119 for i in range(120)], 10), 2))
    petals, core = flower(1.9, 5, 0.60, 0.30, 0.30)
    for o in petals:
        parts.append(ink(put(o, (1.3, 0.9, -1.3), [("z", 0.18), ("y", 0.18)]), 3))
    parts.append(ink(put(core, (1.3, 0.9, -1.3), [("z", 0.18), ("y", 0.18)]), 2))
    parts.append(ink(orb("root", (0.0, 0.0, 0.1), (1.0, 1.0, 1.9), 3), 1))
    return parts, dict(voxel=0.21, reach=1.3, floor=0.25, margin=0.6, inks=True)


# ---- The cloth, seen from above: x across it and y along it. ----

def carrot(size):
    # The rings of a root: short dents all over it, none of them as long as it is round, and little bulges between.
    rnd = random.Random(12)
    dents = []
    for i in range(18):
        # Each far from the one before, so that no place is bare.
        dents.append(((i * 0.618 + rnd.uniform(-0.05, 0.05)) % 1.0, (i + 0.5 + rnd.uniform(-0.25, 0.25)) / 18, (0.20, 0.09, 0.14, 0.07, 0.17)[i % 5], rnd.uniform(0.55, 1.0), rnd.uniform(-0.012, 0.012)))
    wrap = lambda d: d - round(d)

    def f(u, v):
        z = 0.16 * math.sin(TAU * (2 * v + 0.10 * math.sin(TAU * u))) + 0.07 * math.sin(TAU * (3 * v + 2 * u))
        for x, y, half, deep, bow in dents:
            p = wrap(u - x) / half
            if abs(p) >= 1:
                continue
            q = wrap(v - y - bow * p * p) * size
            z -= (1 - p * p) ** 0.7 * deep * (0.62 * math.exp(-(q / 0.13) ** 2) - 0.16 * math.exp(-((abs(q) - 0.34) / 0.16) ** 2))
        return ((u - 0.5) * size, (v - 0.5) * size, z)
    grid("carrot", f, 300, 300, (False, False))


def rind(size):
    # Dark stripes with ragged edges that run along a melon, and a few thin veins between them.
    noise.seed_set(9)
    for k, (x, wide) in enumerate(((-0.25, 0.105), (0.25, 0.085))):
        edge = lambda v, s, k=k: noise.noise(V(math.cos(v * TAU) * 1.3, math.sin(v * TAU) * 1.3, 5.0 * k + s)) * 0.055 + noise.noise(V(math.cos(v * TAU) * 4.6, math.sin(v * TAU) * 4.6, 9.0 * k + s)) * 0.050
        mid = lambda v, k=k: 0.018 * math.sin(v * TAU + 2 * k) + 0.012 * math.sin(v * TAU * 3 + k)

        def f(u, v, x=x, wide=wide, edge=edge, mid=mid):
            half = max(0.03, wide + edge(v, 1.0 if u < 0.5 else 3.0))
            return ((x + mid(v) + (u * 2 - 1) * half) * size, (v - 0.5) * size, 0.0)
        grid("stripe", f, 2, 260, (False, False))
        # Lighter islands in it.
        for i in range(3):
            y = (i + 0.2 + 0.35 * k) / 3 - 0.5
            flat = ball("none", (0, 0, 0.1), (size * 0.011, size * 0.055, 0.02), 3)
            for p in flat.data.vertices:
                p.co.x += (x + mid(y + 0.5) + 0.03 * math.sin(i * 2.3 + k)) * size + 0.02 * size * math.sin(p.co.y * 1.3)
                p.co.y += y * size
    for k, x in enumerate((0.0, 0.5)):
        rag = lambda v, s, k=k: noise.noise(V(math.cos(v * TAU) * 3.4, math.sin(v * TAU) * 3.4, 20 + 7.0 * k + s))
        line = lambda v, x=x, rag=rag: (x + 0.050 * rag(v, 0) + 0.012 * math.sin(v * TAU * 2)) * size
        tube("vein", [(line(v), (v - 0.5) * size, 0.0) for v in np.linspace(-0.02, 1.02, 160)], [size * max(0.0035, 0.0075 + 0.010 * rag(v, 3)) for v in np.linspace(-0.02, 1.02, 160)], 6)
        # It forks to both sides.
        for i in range(8):
            v, s = (i + 0.4 * (i % 3)) / 8, (-1, 1)[i % 2]
            n = (0.050, 0.075, 0.062)[i % 3]
            tube("fork", [(line(v) + s * n * t * size, (v - 0.5 + 0.045 * t + 0.02 * math.sin(t * 4 + i)) * size, 0.0) for t in np.linspace(0, 1, 12)], [size * (0.0070 - 0.0045 * t) for t in np.linspace(0, 1, 12)], 6)


def seeds(size):
    for x, y, turn in ((-0.25, -0.25, 0.16), (0.25, 0.25, -0.12)):
        c, s = math.cos(turn), math.sin(turn)

        def f(u, v, x=x, y=y):
            a = u * TAU
            # Round below and pointed above.
            p, q = math.sin(a) * (0.62 - 0.30 * math.cos(a)) * v, math.cos(a) * 1.05 * v
            return (x * size + p * c - q * s, y * size + p * s + q * c, 0.0)
        grid("seed", f, 60, 6, (True, False))


THINGS = dict(tomato=tomato, root=root, bunch=bunch, tops=tops, plume=plume, vine=vine)
TILES = dict(carrot=(carrot, 9.0), rind=(rind, 9.0), seeds=(seeds, 6.0))
if __name__ == "__main__":
    run(THINGS, TILES)

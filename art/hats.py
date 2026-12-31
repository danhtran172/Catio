"""Seventeen things for the head of the cat. Run it like `wear.py`. Some are made round the middle of the head, and those with a brim lie on top of it,
where y is 0: see `HATS` in `src/dress.rs`, which also has their colours."""
import os
import random
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from kit import *  # noqa: E402,F403

# The head is a little longer from side to side.
SX, SZ = 0.94, 1.03


def oval(o):
    return shape(o, lambda p: V(p.x * SX, p.y, p.z * SZ))


def crown():
    def top(a):
        return 3.2 + 5.4 * abs(math.cos(4 * a)) ** 2.2

    def wall(u, v):
        a, b = u * TAU, v * TAU
        y = 0.5 + 0.5 * se(math.sin(b), 0.45)
        y = y * top(a)
        r = 10.3 + 0.022 * y * y + 0.42 * se(math.cos(b), 0.7)
        return V(math.cos(a) * r, y, math.sin(a) * r)
    gold = [sheet("wall", wall, 320, 60, (True, True))]
    gold += [hoop("rim", 10.75, 0.42, 0.42, y, 160, 14, 1.0) for y in (0.9, 3.0)]
    # Beads all along between them.
    gold += [orb("bead", (math.cos(i / 64 * TAU) * 10.85, 3.75, math.sin(i / 64 * TAU) * 10.85), 0.3, 2) for i in range(64) if abs(math.cos(4 * i / 64 * TAU)) > 0.35]
    gems, blue = [], []
    for i in range(8):
        a = i / 8 * TAU
        c, s = math.cos(a), math.sin(a)
        gold.append(orb("ball", (c * 12.0, 9.3, s * 12.0), 0.95, 3))
        gold.append(put(hoop("set", 0.95, 0.26, 0.26, 0, 32, 10, 1.0), (c * 10.95, 5.5, s * 10.95), [("z", -math.pi / 2), ("y", -a)]))
        gems.append(put(orb("gem", (0, 0, 0), (0.75, 0.95, 0.85), 2), (c * 11.0, 5.5, s * 11.0), [("y", -a)]))
        a += TAU / 16
        c, s = math.cos(a), math.sin(a)
        blue.append(put(orb("gem", (0, 0, 0), (0.55, 0.8, 1.15), 2), (c * 10.8, 1.95, s * 10.8), [("y", -a)]))
    # Velvet that is gathered on top, and ermine below.
    def velvet(u, v):
        a, t = u * TAU, v * math.pi
        r = 9.7 * math.sin(t) ** 0.75 * (1 + 0.035 * math.cos(16 * a) * math.sin(t))
        return V(math.cos(a) * r, 1.6 + math.cos(t) * 6.2 - 0.8 * math.exp(-(r / 2.2) ** 2), math.sin(a) * r)
    soft = sheet("velvet", velvet, 200, 70)
    fur = fluff(hoop("fur", 10.6, 1.25, 1.35, -0.6, 300, 40, 0.9), 0.55, 0.9)
    spots = [put(orb("spot", (0, 0, 0), (0.35, 0.75, 0.32), 2), (math.cos(a) * 12.2, -0.6 + 0.35 * (-1) ** i, math.sin(a) * 12.2), [("y", -a)]) for i in range(14) for a in [(i + 0.5) / 14 * TAU]]
    # The spots are of the velvet, too: a very dark one would need a colour of its own.
    parts = [ink(soft, 0), *[ink(o, 0) for o in gems], *[ink(o, 1) for o in gold], *[ink(o, 2) for o in blue], ink(fur, 3), *[ink(o, 2) for o in spots]]
    return [oval(o) for o in parts], dict(voxel=0.36, reach=1.8, floor=0.15, inks=True)


def wizard():
    way = [(0, 0.2, 0), (-0.2, 6, 0), (-1.0, 12, 0.3), (-3.0, 17.5, 1.0), (-6.5, 21.0, 2.4), (-10.5, 21.6, 4.0), (-13.0, 19.6, 5.2)]

    def cone(u, v):
        a = u * TAU
        p, q = V(*curve(way, v)), V(*curve(way, min(v + 0.01, 1.0))) - V(*curve(way, max(min(v + 0.01, 1.0) - 0.02, 0.0)))
        n = q.normalized()
        fwd = (V(1, 0, 0) - n * n.x).normalized()
        side = fwd.cross(n)
        r = 10.3 * (1 - v) ** 0.92 + 0.55 * math.sqrt(max(0.0, 1 - v ** 8)) * smoothstep(0, 0.2, v)
        # Old felt that has sunk into itself.
        fold = 0.55 * math.sin(v * 34 + 1.3 * math.sin(a * 2 + 0.7)) * smoothstep(0.16, 0.3, v) * (1 - v) ** 0.5 * (0.6 + 0.4 * math.cos(a - 2.5))
        r += fold
        return p + (fwd * math.cos(a) - side * math.sin(a)) * r
    body = sheet("cone", cone, 180, 200, (True, False), True)

    def edge(a, r, y, v):
        far = smoothstep(11, 20.5, r)
        return r * (1 + 0.03 * math.sin(3 * a + 1) * far), y + far * (1.1 * math.cos(2 * a) + 0.7 * math.sin(3 * a + 0.6) + 0.35 * math.cos(7 * a))
    brim = lathe("brim", [(0, 0.8), (6, 0.8), (10, 0.95), (14, 0.35), (18, -0.15), (20.6, -0.1), (21.1, -0.5), (20.6, -0.95), (18, -1.0), (12, -0.7), (5, -0.7), (0, -0.7)], 240, 130, edge)
    band = hoop("band", 10.15, 1.55, 0.75, 2.2, 160, 24, 0.5)
    ring = [rope("buckle", [(11.1, 2.2 + se(math.sin(b), 0.45) * 1.9, se(math.cos(b), 0.45) * 2.0) for b in np.linspace(0, TAU, 60, False)], 0.42, 10, True), rope("pin", [(11.2, 2.2, -1.9), (11.5, 2.2, 0), (11.2, 2.2, 1.6)], 0.28)]
    stars = []
    for u, v, r, roll in ((0.03, 0.36, 2.2, 0.2), (0.93, 0.56, 1.45, -0.3), (0.14, 0.60, 1.25, 0.5), (0.87, 0.30, 1.35, 0.1), (0.22, 0.34, 1.9, -0.4), (0.76, 0.42, 1.7, 0.5), (0.36, 0.45, 1.8, 0.1), (0.62, 0.36, 1.8, 0.6), (0.50, 0.55, 1.6, 0.3)):
        stars.append(onto(slab("star", star(5, r, r * 0.45, 0.15), 0.9, 80, 24, 0.4, 0.25), cone, u, v, 0.12, roll))
    seam = rope("seam", [((math.cos(a) * 20.75 * (1 + 0.03 * math.sin(3 * a + 1))), 1.1 * math.cos(2 * a) + 0.7 * math.sin(3 * a + 0.6) + 0.35 * math.cos(7 * a) - 0.45, math.sin(a) * 20.75 * (1 + 0.03 * math.sin(3 * a + 1))) for a in np.linspace(0, TAU, 200, False)], 0.42, 10, True)
    parts = [ink(body, 0), ink(brim, 0), ink(band, 1), ink(seam, 1), *[ink(o, 2) for o in ring + stars]]
    return [oval(o) for o in parts], dict(voxel=0.42, reach=2.2, floor=0.2, inks=True)


def santa():
    way = [(0, -0.5, 0), (-0.4, 5, 0), (-1.2, 9.6, 1.2), (-2.4, 12.4, 4.4), (-2.6, 12.0, 8.6), (-1.6, 8.8, 12.4), (-0.6, 5.0, 14.4)]

    def cone(u, v):
        a = u * TAU
        p = V(*curve(way, v))
        q = V(*curve(way, min(v + 0.02, 1.0))) - V(*curve(way, max(v - 0.02, 0.0)))
        n = q.normalized()
        # Never turns round itself on its way over.
        fwd = (V(1, 0, 0) - n * n.x).normalized()
        side = fwd.cross(n)
        r = 10.0 * (1 - v ** 1.15) ** 0.8 + 1.0
        r += (0.40 * math.sin(v * 26 + 1.6 * math.sin(a + 0.6)) + 0.22 * math.sin(5 * a + v * 9)) * smoothstep(0.1, 0.3, v) * (1 - v * 0.6)
        return p + (fwd * math.cos(a) - side * math.sin(a)) * r
    body = sheet("cone", cone, 170, 190, (True, False), True)
    fur = fluff(hoop("fur", 11.0, 2.3, 1.9, 0.4, 420, 70, 0.8), 1.0, 1.35)
    ball_ = pom((-0.4, 3.0, 15.2), 3.0, 0.30)
    parts = [ink(body, 0), ink(fur, 1), ink(ball_, 1)]
    return [oval(o) for o in parts], dict(voxel=0.42, reach=2.2, floor=0.1, inks=True)


def party():
    high, wide = 21.0, 8.6

    def cone(u, v):
        a = u * TAU
        prof = curve([(0, -0.6), (wide * 0.6, -0.6), (wide, -0.4), (wide * 0.985, 0.4), (wide * 0.5, high * 0.5), (0.7, high - 0.6), (0.0, high)], v)
        r = max(0.0, prof[0])
        # Where the card has been glued.
        r += 0.18 * smoothstep(0.02, 0.0, abs((u - 0.5)) - 0.02) * (r > 1)
        return V(math.cos(a) * r, prof[1], math.sin(a) * r)
    body = sheet("cone", cone, 260, 240)

    def paint(p):
        a = math.atan2(p.z, p.x) / TAU
        t = p.y / high
        # A spiral, and dots between.
        s = (a + t * 2.6) % 1.0
        if s < 0.26:
            return 1
        return 2 if any((p - q).length < r for q, r in dots) else 0
    dots = []
    for i in range(6):
        for k in range(3):
            c = 0.63 + (k - 1) * 0.24
            for turns in range(3):
                t = (turns + c - i / 6) / 2.6
                if 0.05 < t < 0.80 and k == 1:
                    f = lambda u, v: V(math.cos(u * TAU) * wide * (1 - v), v * high, math.sin(u * TAU) * wide * (1 - v))
                    r = 0.55 + 0.75 * (1 - t)
                    dots.append((f(i / 6, t), r))
    ruff = [hoop("ruff", wide + 0.5, 0.95, 1.2, 0.0, 480, 26, 0.8, lambda a, b, x, up: (x * (1 + 0.32 * math.cos(28 * a)), up * (1 + 0.35 * math.sin(28 * a)) + 0.5 * math.cos(28 * a) * (x > 0)))]
    # Tinsel at its tip.
    tip = []
    for i, s in enumerate(SEEDS[:70]):
        if s.y > -0.45:
            d = V(s.x, s.y, s.z)
            tip.append(rope("tinsel", [V(0, high - 0.2, 0) + d * t * (3.6 + (i % 5) * 0.25) + V(0, -0.35 * t * t * 2, 0) for t in np.linspace(0, 1, 7)], [0.42, 0.42, 0.4, 0.36, 0.32, 0.26, 0.16], 7))
    parts = [ink(body, paint), *[ink(o, 1) for o in ruff], *[ink(o, 2 if i % 3 else 1) for i, o in enumerate(tip)]]
    parts = [put(o, (0, 2.6, 0)) for o in parts]
    return [oval(o) for o in parts], dict(voxel=0.36, reach=1.8, floor=0.2, inks=True)


def chef():
    def band(a, b, x, up):
        return x + 0.10 * math.cos(44 * a), up
    foot = hoop("band", 9.9, 3.6, 0.85, 3.0, 440, 30, 0.35, band)

    def puff(u, v):
        a, t = u * TAU, v * math.pi
        pleat = math.cos(15 * a + 0.5 * math.sin(3 * a))
        s = math.sin(t)
        r = 15.6 * s ** 0.62 * (1 + 0.075 * pleat * smoothstep(0.05, 0.6, s) + 0.05 * math.sin(4 * a + 1))
        y = 12.4 + math.cos(t) * (7.0 if v < 0.5 else 8.4)
        # Gathered into the band, and a soft hollow above.
        if v > 0.5:
            r = max(r * (1 - 0.30 * smoothstep(0.62, 0.95, v)), 0.0)
        y += 0.7 * math.sin(2 * a + 0.8) * s - 1.5 * math.exp(-(r / 5.0) ** 2) * (v < 0.5) + 0.35 * pleat * math.exp(-((r - 7) / 4) ** 2) * (v < 0.5)
        return V(math.cos(a) * r - 0.8, y, math.sin(a) * r)
    top = sheet("puff", puff, 420, 150)
    line = [hoop("line", 10.76, 0.24, 0.22, y, 260, 10, 1.0) for y in (0.5, 5.5)]
    mark = paw((10.95, 3.0, 0), 1.75, 0.35)
    parts = [ink(foot, 0), ink(top, 0), *[ink(o, 1) for o in line], *[ink(o, 2) for o in mark]]
    return [oval(o) for o in parts], dict(voxel=0.42, reach=2.6, floor=0.1, inks=True)


def cowboy():
    def body(u, v):
        a = u * TAU
        prof = [(0, 11.0), (3.6, 11.3), (6.6, 11.0), (8.5, 9.6), (9.5, 6.5), (10.1, 3.0), (10.7, 0.9), (13, 0.3), (17, 0.2), (20.6, 0.4), (21.4, 0.1), (20.7, -0.45), (17, -0.75), (12, -0.8), (6, -0.8), (0, -0.8)]
        r, y = curve(prof, v)
        r = max(r, 0.0)
        c, s = math.cos(a), math.sin(a)
        far = smoothstep(11, 21, r)
        x, z = c * r, s * r
        if v < 0.45:
            # A crease along the top and a dent at both sides in front.
            y -= 2.7 * math.exp(-(z / 2.3) ** 2) * smoothstep(3.0, 9.0, y) * smoothstep(-10, -3, x)
            for q in (-1, 1):
                d = ((x - 5.0) / 3.6) ** 2 + ((z - q * 6.0) / 2.5) ** 2 + ((y - 9.0) / 3.6) ** 2
                k = math.exp(-d)
                z -= q * 1.7 * k
                y -= 0.9 * k
        # Long in front and behind, turned up at the sides.
        x *= 1 + 0.10 * far
        y += far * (6.4 * abs(s) ** 2.6 - 1.7 * abs(c) ** 3)
        z *= 1 - 0.13 * far * abs(s) ** 2
        return V(x, y, z)
    hat = sheet("hat", body, 300, 230)
    band = hoop("band", 10.15, 0.95, 0.65, 2.3, 160, 20, 0.5)
    studs = [orb("stud", (math.cos(a) * 10.85, 2.3, math.sin(a) * 10.85), 0.42, 2) for a in np.linspace(0, TAU, 26, False) if abs(math.atan2(math.sin(a), math.cos(a))) > 0.3]
    badge = put(slab("badge", star(5, 2.5, 1.25, 0.1), 0.95, 100, 26, 0.4, 0.35), (10.9, 2.9, 0), [("z", 0.1)])
    dots = [orb("tip", (11.1, 2.9 + math.cos(a) * 2.45, math.sin(a) * 2.45), 0.42, 2) for a in np.linspace(0, TAU, 5, False)]
    edge = []
    parts = [ink(hat, 0), ink(band, 1), *[ink(o, 2) for o in [*studs, badge, *dots, *edge]]]
    return [oval(o) for o in parts], dict(voxel=0.42, reach=2.4, floor=0.2, inks=True)


def cap():
    # Six panels, each with a seam that has been stitched on both sides.
    def dome(u, v):
        a, t = u * TAU, v * math.pi * 0.5
        ring, up = math.cos(t) ** 0.8, math.sin(t)
        k = (u * 6) % 1.0
        d = min(k, 1 - k) * TAU / 6 * ring * 11
        seam = -0.32 * math.exp(-(d / 0.22) ** 2) + 0.16 * math.exp(-((d - 0.55) / 0.2) ** 2)
        r = ring + seam / 12 * smoothstep(0, 0.2, ring)
        return V(-1.0 + math.cos(a) * 11.6 * r, up * 12.4 + 0.2 * seam, math.sin(a) * 11.9 * r)
    top = sheet("dome", dome, 420, 170)
    lid = lathe("lid", [(0, -0.4), (6, -0.4), (11.4, -0.3), (11.4, 0.3), (6, 0.4), (0, 0.4)], 120, 40)
    lid = put(lid, (-1.0, 0, 0))

    def bill(u, v):
        # `u` round its edge, `v` from the head outwards.
        b = u * TAU
        q, w = math.sin(b), math.copysign(abs(math.cos(b)) ** 0.5, math.cos(b))
        z = q * 11.7
        near = -1.6 + math.sqrt(max(0.0, 11.8 ** 2 - (z * 0.985) ** 2))
        far = 11.6 * max(0.0, 1 - q * q) ** 0.42 + 0.3
        line = 0.13 * math.cos(v * TAU * 5) * smoothstep(0.1, 0.25, v) * (w > 0) * (1 - abs(q)) ** 0.5
        edge = 0.62 * math.sqrt(max(0.0, 1 - v ** 12))
        return V(near + v * far, 1.0 - 0.020 * z * z - 0.9 * v * v * (1 - abs(q)) + w * edge + line, z * (1 + 0.04 * v))
    peak = sheet("bill", bill, 120, 90, (True, False), True)
    button = orb("button", (-1.0, 12.5, 0), (1.25, 0.7, 1.25), 3)
    f = lambda u, v: dome(u, v)
    mark = [onto(o, f, 0.0, 0.40, 0.30) for o in paw((0, 0, 0), 2.9, 0.55)]
    front = lambda p: 1 if p.x > 1.2 and abs(math.atan2(p.z, p.x + 1.0)) < TAU / 12 * 1.0 else 0
    # The strap behind.
    parts = [ink(top, front), ink(lid, 0), ink(peak, 0), ink(button, 0), *[ink(o, 0) for o in mark]]
    return [put(o, (0, -0.6, 0), [("z", -0.02)]) for o in parts], dict(voxel=0.40, reach=2.0, floor=0.2, inks=True)


def beret():
    def felt(u, v):
        a, t = u * TAU, v * math.pi
        # Round above, and gathered into the band all around below.
        r, y = curve([(0, 8.0), (5.5, 7.9), (10.6, 7.1), (13.9, 5.4), (14.1, 3.7), (12.4, 2.2), (10.3, 1.2), (9.6, 0.2), (5, 0.0), (0, 0.0)], v)
        r = max(r, 0.0)
        s = math.sin(t)
        hangs = 1 - smoothstep(0.42, 0.72, v)
        soft = 0.35 * math.sin(3 * a + 1) + 0.25 * math.sin(5 * a)
        r *= 1 + 0.02 * soft * hangs
        y += soft * s * hangs - 0.5 * math.exp(-(r / 4) ** 2) * (v < 0.5)
        # Wool that has been felted.
        y += 0.10 * noise.noise(V(math.cos(a) * r, y, math.sin(a) * r) * 1.6)
        # It hangs over to one side.
        x, z = math.cos(a) * r, math.sin(a) * r
        return V(x - 1.2 * hangs, y - (0.16 * z + 0.05 * x) * hangs, z + 2.2 * hangs)
    top = sheet("felt", felt, 260, 130)
    stem = rope("stem", [(-1.2, 6.9, 2.2), (-1.1, 8.4, 2.3), (-0.6, 9.6, 2.6), (0.2, 10.2, 2.9)], [0.85, 0.6, 0.55, 0.5], 14)
    band = hoop("band", 9.9, 1.5, 0.8, 0.0, 260, 40, 0.5)
    parts = [ink(top, 0), ink(stem, 0), ink(band, lambda p: 2 if -1.1 < p.y < -0.45 else 1)]
    return [oval(o) for o in parts], dict(voxel=0.42, reach=2.4, floor=0.3, inks=True)


def tophat():
    def edge(a, r, y, v):
        far = smoothstep(10.5, 17.5, r)
        return r, y + far * (2.7 * abs(math.sin(a)) ** 2.4 - 0.5 * abs(math.cos(a)) ** 2)
    prof = [(0, 17.2), (5, 17.2), (9.3, 17.1), (10.3, 16.9), (10.4, 16.3), (9.9, 12), (9.3, 6), (9.5, 1.6), (10.2, 0.65), (12, 0.4), (15.5, 0.5), (17.0, 0.9), (17.6, 0.3), (16.8, -0.35), (13, -0.6), (6, -0.6), (0, -0.6)]
    hat = lathe("hat", prof, 220, 220, edge)
    band = hoop("band", 9.75, 2.0, 0.62, 3.1, 200, 26, 0.4, lambda a, b, x, up: (x + 0.06 * math.cos(up * 7), up))
    cord = hoop("cord", 10.25, 0.32, 0.32, 16.9, 160, 10, 1.0)
    # A card in the band, a little askew: the ace of hearts.
    lean = [("x", 0.24), ("z", 0.12), ("y", -0.62)]
    at = (9.0, 6.3, 6.5)
    card = put(block("card", (0, 0, 0), (0.55, 7.4, 5.2), 0.24, 3), at, lean)
    big = put(slab("heart", heart(1.45), 0.5, 80, 20, 0.5), (0, 0, 0))
    hearts = [put(put(big, (0.35, -0.2, 0)), at, lean)]
    for y, z in ((2.6, -1.7), (-2.6, 1.7)):
        hearts.append(put(put(slab("heart", heart(0.62), 0.5, 50, 14, 0.5), (0.3, y, z)), at, lean))
    parts = [ink(hat, 0), ink(band, 1), ink(cord, 0), ink(card, 2), *[ink(o, 1) for o in hearts]]
    return [oval(o) for o in parts], dict(voxel=0.40, reach=2.2, floor=0.2, inks=True)


def viking():
    def dome(a, r, y, v):
        # Beaten by hand.
        p = V(math.cos(a) * r, y, math.sin(a) * r)
        d, _ = noise.voronoi(p * 0.55)
        k = 0.16 * min(d[0], 0.7)
        return r + k, y + k * 0.5
    bowl = lathe("bowl", [(0, 10.2), (3.5, 9.8), (7.0, 8.2), (9.4, 5.2), (10.5, 1.8), (10.8, 0), (10.6, -0.7), (5, -0.8), (0, -0.8)], 240, 150, dome)
    f = lambda u, v: (lambda q: V(math.cos(u * TAU) * q[0], q[1], math.sin(u * TAU) * q[0]))(curve([(0, 10.2), (3.5, 9.8), (7.0, 8.2), (9.4, 5.2), (10.5, 1.8), (10.8, 0)], 1 - v))
    band = hoop("band", 10.85, 1.45, 0.65, 0.7, 180, 24, 0.45)
    ribs, gold = [], []
    for u in (0, 0.25, 0.5, 0.75):
        pts = [f(u, v) for v in np.linspace(0.05, 0.99, 30)]
        n = V(math.cos(u * TAU), 0, math.sin(u * TAU))
        side = V(-n.z, 0, n.x)
        ribs.append(sheet("rib", lambda s, t, u=u, side=side: f(u, 0.05 + 0.94 * t) + side * se(math.sin(s * TAU), 0.5) * 1.15 + (f(u, 0.05 + 0.94 * t) - V(0, 1.5, 0)).normalized() * (0.15 + 0.42 * se(math.cos(s * TAU), 0.6)), 28, 40, (True, False), True))
        for v in (0.30, 0.52, 0.74):
            p = f(u, v)
            gold.append(orb("rivet", p + (p - V(0, 1.5, 0)).normalized() * 0.65, 0.48, 3))
    gold += [orb("rivet", (math.cos(a) * 11.6, 0.7, math.sin(a) * 11.6), 0.5, 3) for a in np.linspace(0, TAU, 20, False)]
    gold.append(orb("knob", (0, 10.9, 0), (1.3, 1.2, 1.3), 3))
    horns, rings = [], []
    for s in (-1, 1):
        way = [(2.6, 3.2, 8.6), (2.8, 4.0, 12.2), (3.2, 6.0, 15.6), (3.8, 9.6, 17.4), (4.4, 13.4, 17.2), (4.8, 16.2, 15.8)]
        pts = [V(*curve(way, t)) for t in np.linspace(0, 1, 60)]
        r = [(2.55 * (1 - t) ** 0.75 + 0.18) * (1 + 0.035 * math.sin(t * 70) * (1 - t)) for t in np.linspace(0, 1, 60)]
        horns.append(rope("horn", [(p.x, p.y, p.z * s) for p in pts], r, 28))
        for t, k in ((0.13, 2.75), (0.20, 2.6)):
            p, q = V(*curve(way, t)), V(*curve(way, t + 0.05))
            n = (q - p).normalized()
            a = n.orthogonal().normalized()
            b = n.cross(a)
            rings.append(rope("ring", [(lambda w: (w.x, w.y, w.z * s))(p + (a * math.cos(c) + b * math.sin(c)) * k) for c in np.linspace(0, TAU, 40, False)], 0.36, 10, True))
    parts = [ink(bowl, 1), *[ink(o, 0) for o in [band, *ribs]], *[ink(o, 3) for o in gold + rings], *[ink(o, 2) for o in horns]]
    return [oval(o) for o in parts], dict(voxel=0.42, reach=2.0, floor=0.2, inks=True)


def frog():
    # A hood with the face of a frog on it, made round the middle of the head.
    def dome(u, v):
        a, t = u * TAU, v * math.pi * 0.5
        ring, up = math.cos(t) ** 0.62, math.sin(t)
        plush = 0.10 * tufts(V(math.cos(a) * ring * 12, up * 12, math.sin(a) * ring * 12), 0.55)
        return V(-1.6 + math.cos(a) * (12.4 * ring + plush), 7.0 + up * 11.0 + plush, math.sin(a) * (14.0 * ring + plush))
    top = sheet("dome", dome, 420, 150)
    lid = put(lathe("lid", [(0, -0.3), (6, -0.3), (12.0, -0.3), (12.0, 0.3), (6, 0.3), (0, 0.3)], 120, 40), (-1.6, 7.0, 0), None, (1.0, 1.0, 1.13))
    hem = hoop("hem", 12.2, 0.95, 0.9, 0, 160, 20, 1.0)
    hem = put(hem, (-1.6, 7.0, 0), None, (1.0, 1.0, 1.13))
    eyes, green, black, pink = [], [], [], []
    for s in (-1, 1):
        at = V(4.2, 18.0, 5.4 * s)
        # Its pupil and the light in it are painted on: two surfaces that close to each other would not stay apart.
        mid = at + V(1.1, 0.2, 0.15 * s)
        def eye(p, mid=mid):
            y, z = p.y - mid.y, p.z - mid.z
            dark = p.x > mid.x and math.hypot((y - 0.1) / 2.15, z / 2.05) < 1 and math.hypot((y - 0.95) / 0.75, (z + 0.65) / 0.7) > 1
            return 2 if dark else 1 if p.x > mid.x + 0.1 else 0
        eyes.append(ink(orb("eye", mid + V(-0.7, 0, 0), (3.8, 3.8, 3.7), 6), eye))
        # Its lid all around.
        green.append(rope("lid", [mid + V(0.1, math.cos(a) * 3.72, math.sin(a) * 3.62) for a in np.linspace(0, TAU, 90, False)], 0.62, 14, True))
        pink.append(onto(orb("cheek", (0, 0, 0), (0.4, 1.0, 1.5), 3), dome, 0.115 * s, 0.26, 0.05))
        black.append(onto(orb("nose", (0, 0, 0), (0.35, 0.35, 0.28), 2), dome, 0.018 * s, 0.42, 0.05))
    smile = [dome(u, 0.29 - 0.075 * math.cos(u / 0.085 * math.pi / 2)) for u in np.linspace(-0.085, 0.085, 25)]
    mid = V(-1.6, 7.0, 0)
    black.append(rope("smile", [p + (p - mid).normalized() * 0.25 for p in smile], 0.50, 12))
    parts = [*[ink(o, 0) for o in [top, lid, hem, *green]], *eyes, *[ink(o, 2) for o in black], *[ink(o, 3) for o in pink]]
    return parts, dict(voxel=0.36, reach=2.0, floor=0.2, inks=True)


def pirate():
    # A round hat whose brim has been turned up at three sides, one of them in front.
    def three(a):
        k = math.cos(3 * a)
        return k

    def crown_(a, r, y, v):
        return r, y + 0.25 * math.sin(3 * a + 1) * smoothstep(9, 3, r)
    top = lathe("crown", [(0, 8.6), (4, 8.4), (7.6, 7.2), (9.4, 4.4), (10.0, 1), (10.2, -0.6), (5, -0.8), (0, -0.8)], 160, 90, crown_)

    def edge(a):
        # How far the brim goes, and how high it stands there.
        flat = 0.5 + 0.5 * math.cos(3 * a)
        far = 12.2 + 7.4 * (1 - flat) ** 2.0
        high = 9.6 * flat ** 0.5 + 2.2 * (1 - flat)
        return far, high

    def brim(u, v):
        a, b = u * TAU, v
        far, high = edge(a)
        # Up on the outside and down on the inside.
        s = 1 - abs(b * 2 - 1)
        side = 1 if b < 0.5 else -1
        t = s
        r = 9.8 + (far - 9.8) * t ** (0.55)
        y = -0.5 + (high + 0.5) * t ** 1.7
        n = V(0.75, -0.65, 0) if t < 0.5 else V(0.95, -0.3, 0)
        w = 0.42 * side * math.sqrt(max(0.0, 1 - s ** 10))
        return V(math.cos(a) * (r + n.x * w), y + n.y * w, math.sin(a) * (r + n.x * w))
    turn = sheet("brim", brim, 300, 120, (True, True))
    trim = [rope("trim", [(lambda a: (math.cos(a) * edge(a)[0], edge(a)[1], math.sin(a) * edge(a)[0]))(a) for a in np.linspace(0, TAU, 260, False)], [0.52 + 0.14 * math.sin(i * 1.45) for i in range(260)], 12, True)]
    # The skull in front, with a pair of bones.
    x = 11.9
    bone = []
    for s in (-1, 1):
        a, b = V(x - 0.55, 2.0, -3.6 * s), V(x + 0.35, 6.0, 3.6 * s)
        bone.append(rope("bone", [a, (a + b) / 2, b], 0.5, 12))
        for e, w in ((a, -1), (b, 1)):
            bone += [orb("end", e + V(0, 0.5 * w * k, 0.5 * s * w * (1 - k)) + V(0, 0, 0.1), 0.68, 3) for k in (0, 1)]
    skull = [orb("skull", (x + 0.35, 5.2, 0), (1.05, 2.15, 2.4), 4), block("jaw", (x + 0.25, 3.1, 0), (1.5, 1.5, 2.3), 0.45)]
    holes = [orb("hole", (x + 1.25, 5.0, 0.92 * s), (0.45, 0.68, 0.62), 3) for s in (-1, 1)] + [orb("nose", (x + 1.3, 3.95, 0), (0.35, 0.34, 0.25), 2)] + [block("gap", (x + 1.0, 2.8, z), (0.4, 0.95, 0.2), 0.06, 2) for z in (-0.5, 0, 0.5)]
    feather = []
    parts = [ink(top, 0), ink(turn, 0), *[ink(o, 1) for o in trim], *[ink(o, 2) for o in bone + skull + feather], *[ink(o, 3) for o in holes]]
    return [oval(o) for o in parts], dict(voxel=0.38, reach=2.0, floor=0.2, inks=True)


def flowers():
    noise.seed_set(5)
    parts = []
    # Two twigs that go round each other.
    for k in (0, 1):
        pts = [(lambda a: (math.cos(a) * (10.7 + 0.55 * math.cos(9 * a + k * math.pi)), 0.3 + 0.55 * math.sin(9 * a + k * math.pi), math.sin(a) * (10.7 + 0.55 * math.cos(9 * a + k * math.pi))))(a) for a in np.linspace(0, TAU, 220, False)]
        parts.append(ink(rope("twig", pts, 0.42, 10, True), 3))
    n = 11
    for i in range(n):
        a = i / n * TAU
        big = i % 2 == 0
        r = [3.7, 2.7][i % 2] if i else 4.1
        petals, core = flower(r, [5, 7][i % 2], [0.52, 0.34][i % 2], 0.30, 0.27, 0.10 if big else 0.0, 2 if big else 1)
        lean = [("x", noise.random() * 1.2), ("z", 0.55 + 0.2 * noise.random()), ("y", -a)]
        at = (math.cos(a) * 11.0, 0.7 + 0.5 * math.sin(i * 2.4), math.sin(a) * 11.0)
        parts += [ink(put(o, at, lean), 0 if big else 1) for o in petals] + [ink(put(core, at, lean), 2)]
        for s in (-1, 1):
            b = a + s * 0.30
            l = leaf(3.6 + noise.random(), 1.05, 0.3, 4, 0.42)
            l = put(l, (math.cos(b) * 10.9, 0.3, math.sin(b) * 10.9), [("x", s * (1.15 + 0.3 * noise.random())), ("z", -0.35), ("y", -b)])
            parts.append(ink(l, 3))
    return [oval(o) for o in parts], dict(voxel=0.34, reach=1.8, floor=0.25, inks=True)


def headphones():
    # Made round the middle of the head. The band goes over it just before the ears.
    way = [(1.8, 2.0, 17.6), (2.2, 8.0, 16.9), (2.8, 13.6, 13.4), (3.2, 16.8, 7.4), (3.3, 17.7, 0), (3.2, 16.8, -7.4), (2.8, 13.6, -13.4), (2.2, 8.0, -16.9), (1.8, 2.0, -17.6)]

    def strap(wide, thick, lift, lo=0.0, hi=1.0, quilt=0.0):
        def f(u, v):
            t = lo + (hi - lo) * v
            p, q = V(*curve(way, t)), V(*curve(way, min(t + 0.01, 1))) - V(*curve(way, max(t - 0.01, 0)))
            n = q.normalized()
            out = (V(0, p.y, p.z) - n * V(0, p.y, p.z).dot(n)).normalized()
            side = n.cross(out)
            b = u * TAU
            w = wide * (1 + quilt * (abs(math.sin(v * math.pi * 7)) ** 0.5 - 1))
            return p + out * (lift + se(math.cos(b), 0.6) * thick * (1 + quilt * 2 * (abs(math.sin(v * math.pi * 7)) ** 0.5 - 1))) + side * se(math.sin(b), 0.6) * w
        return sheet("strap", f, 40, 160, (True, False), True)
    band, pad = strap(1.55, 0.62, 0.55), strap(1.35, 0.8, -0.35, 0.30, 0.70, 0.18)
    own, dark, light, silver = [band], [pad], [], []
    for s in (-1, 1):
        def turned(prof, bump=None, s=s):
            o = lathe("cup", prof, 120, 80, bump)
            # Its axis goes out to the side.
            return shape(o, lambda p: V(1.6 + p.x, -1.2 + p.z * 1.06, s * (15.2 + p.y)))
        dark.append(turned([(0, 0.2), (2.6, 0.2), (3.2, -0.6), (4.6, -0.9), (6.0, -0.2), (6.2, 1.0), (5.6, 2.0), (3, 2.2), (0, 2.2)], lambda a, r, y, v: (r + 0.10 * math.cos(34 * a) * (r > 4), y)))
        own.append(turned([(0, 1.6), (4, 1.6), (5.7, 1.8), (6.1, 2.6), (5.8, 3.8), (4.8, 4.6), (3.9, 4.8), (3.6, 4.4), (0, 4.4)]))
        light.append(turned([(0, 4.2), (3.0, 4.2), (3.55, 4.4), (3.4, 4.95), (2.6, 5.15), (0, 5.2)]))
        silver.append(turned([(3.4, 4.5), (3.9, 4.45), (4.3, 4.7), (3.9, 5.0), (3.4, 4.95), (3.4, 4.5)]))
        own += [shape(o, lambda p, s=s: V(1.6 + p.z * s, -1.2 + p.y, s * (15.2 + 5.2 + p.x))) for o in paw((0, 0.1, 0), 1.75, 0.35)]
        silver.append(block("arm", (1.8, 3.6, s * 17.8), (1.7, 4.6, 1.0), 0.35))
    # Ears of its own, as on all of those that cats would buy.
    parts = [*[ink(o, 0) for o in own], *[ink(o, 1) for o in dark], *[ink(o, 2) for o in light], *[ink(o, 3) for o in silver]]
    return parts, dict(voxel=0.38, reach=1.8, floor=0.2, inks=True)


def nonla():
    # Palm leaves sewn onto rings of bamboo.
    high, wide = 12.6, 20.6

    def body(u, v):
        a = u * TAU
        r, y = curve([(0, high), (1.2, high - 0.5), (wide * 0.5, high * 0.52), (wide * 0.9, high * 0.135), (wide, 0.1), (wide + 0.1, -0.45), (wide - 0.8, -0.35), (wide * 0.5, high * 0.52 - 1.1), (3.0, high - 2.8), (0, high - 2.4)], v)
        r = max(r, 0.0)
        if v < 0.45:
            k = (u * 34 + 0.12 * math.sin(r)) % 1.0
            leaf_ = 0.20 * k * smoothstep(0.5, 5, r) + 0.05 * math.sin(k * 25)
            ring = 0.16 * math.exp(-(((r / 1.62) % 1.0 - 0.5) / 0.16) ** 2)
            y += leaf_ + ring
        return V(math.cos(a) * r, y, math.sin(a) * r)
    hat = sheet("hat", body, 680, 200)
    rim = hoop("rim", wide - 0.1, 0.50, 0.55, -0.1, 260, 14, 1.0, lambda a, b, x, up: (x * (1 + 0.12 * math.cos(70 * a)), up * (1 + 0.12 * math.cos(70 * a))))
    # Flowers embroidered on it, large and small.
    paint = []
    # On the cone without its leaves, whose steps would tilt them.
    f = lambda u, v: V(math.cos(u * TAU) * wide * (1 - v), 0.35 + (high - 0.5) * v, math.sin(u * TAU) * wide * (1 - v))
    for u, v, r in ((0.0, 0.50, 3.0), (0.085, 0.36, 2.3), (-0.08, 0.33, 2.2), (0.03, 0.20, 1.8), (0.36, 0.42, 2.5), (0.64, 0.38, 2.5)):
        petals, core = flower(r, 5, 0.62, 0.12, 0.24)
        paint += [ink(onto(o, f, u, v, 0.35), 0) for o in petals] + [ink(onto(core, f, u, v, 0.35), 3)]
    parts = [ink(hat, 1), ink(rim, 2), *paint]
    return [o for o in parts], dict(voxel=0.42, reach=2.4, floor=0.3, inks=True)



def cowled(lip, far, high, wide, fall, crease, roll, seam, bow):
    """A hood that is up, made round the middle of the head, and years on the road have left their mark on its edge. `lip` says how far forward it comes
    at an angle from the top, `far` how far round it goes, `fall` how much further out it is on the shoulders, `crease` how sharp it is folded down its
    middle, `roll` how thick its edge is, and `bow` how much it comes down over the forehead."""
    noise.seed_set(5)
    nu, nv = 200, 380
    worn = lambda a: 0.50 * noise.noise(V(a * 13.0, 0.0, 3.0)) + 0.36 * noise.noise(V(a * 31.0, 5.0, 0.0))

    def at(a, t, inner):
        front = lip(abs(a)) + worn(a) * (1 - t)
        x = front + (-2 - front) * t * 2 if t < 0.5 else -2 - 15.8 * math.sin((t - 0.5) * math.pi)
        k = 1 - (0.00042 + bow * math.exp(-(a / 0.6) ** 2)) * (x + 2) ** 2 if x > -2 else math.sqrt(max(0.0, 1 - ((x + 2) / 15.8) ** 2)) ** 0.9
        back = smoothstep(2, -8, x)
        r = crease * math.exp(-abs(a) / 0.13) * smoothstep(-6, 12, x)
        # It hangs in folds behind.
        r += (0.50 * math.sin(4 * a + 0.22 * x) + 0.42 * math.sin(7 * abs(a) - 0.30 * x)) * back * k
        r += 1.5 * math.exp(-((x + 12) / 4) ** 2) * max(0.0, math.cos(a)) ** 2
        r += roll * math.exp(-((x - front + 1.6) / 1.5) ** 2)
        r -= 1.15 if inner else 0.0
        c, s = math.cos(a), math.sin(a)
        # Below the cheeks it falls on the shoulders.
        low = smoothstep(1.5, far, abs(a)) * smoothstep(-19, -9, x)
        y, z = c * max(0.0, (high if c > 0 else 15.6 + fall[0] * low) * k + r), s * max(0.0, (wide + fall[1] * low) * k + r)
        return V(x + (1.15 * smoothstep(-8, -17, x) if inner else 0.0), y, z)

    def f(u, v):
        t = u * 2 if u <= 0.5 else 2 - u * 2
        # Behind the neck it is closed.
        return at((v * 2 - 1) * (far + (3.17 - far) * smoothstep(0.30, 0.62, t)), t, u > 0.5)
    # Its points come in this order: once round the cloth, and then on along the edge.
    order = iter([2 if nu * 0.5 < i < nu * 0.97 else 0 for _ in range(nv + 1) for i in range(nu)])
    parts = [ink(sheet("hood", f, nu, nv, (True, False), True), lambda p: next(order))]
    # Sewn over all along the edge.
    out = lambda p: V(0, p.y, p.z).normalized()
    for i in range(90):
        a = (i / 89 * 2 - 1) * (far - 0.12)
        p, q = at(a, seam, False), at(a + 0.030, seam, False)
        parts.append(ink(rope("stitch", [p + out(p) * 0.05, (p + q) / 2 + out(p) * 0.1, q + out(q) * 0.05], 0.17, 8), 1))
    # And here and there a thread has come loose.
    rnd = random.Random(8)
    for i in range(13):
        a = (i + rnd.uniform(0.1, 0.9)) / 13 * 2 * far - far
        p, q = at(a, 0.0, False), at(a, 0.04, False)
        way, long = ((p - q).normalized() + V(0, -0.9, 0) + V(0, 0, rnd.uniform(-0.5, 0.5))).normalized(), rnd.choice((0.7, 0.9, 1.1, 1.5))
        root = p - out(p) * 0.5 - (p - q).normalized() * 0.4
        parts.append(ink(rope("thread", [root, root + way * long * 0.6, root + way * long + V(0, -0.25 * long, 0)], [0.34, 0.31, 0.2], 8), 0))
    return parts


HOOD = dict(voxel=0.38, reach=3.2, floor=0.12, margin=0.6, inks=True)


def peaked():
    # Down to a point over the forehead, like the beak of an eagle.
    lip = lambda a: 15.6 + 11.4 * max(0.0, 1 - a / 0.95) ** 1.35 - 7.0 * smoothstep(0.7, 1.45, a) - 9.0 * smoothstep(1.45, 2.72, a)
    return cowled(lip, 2.72, 16.6, 17.8, (5.0, 7.0), 0.9, 0.0, 0.07, 0.00036), HOOD


def deep():
    # Round and heavy, the face far back in it, and held on the shoulders by two discs of gold.
    lip = lambda a: 21.0 - 10.4 * smoothstep(0.35, 1.5, a) - 6.6 * smoothstep(1.7, 2.86, a)
    return cowled(lip, 2.86, 17.8, 18.6, (6.0, 6.5), 0.0, 0.8, 0.13, 0.00016), HOOD


def disc():
    # It holds a hood on the shoulder: gold, hammered, with a rim.
    prof = [(0, 0.95), (0.9, 0.85), (1.35, 0.45), (1.75, 0.45), (2.1, 0.85), (2.5, 0.75), (2.7, 0.2), (2.6, -0.5), (0, -0.5)]
    dent = lambda a, r, y, v: (r, y + 0.10 * math.sin(a * 8) * smoothstep(0.4, 1.2, r) * smoothstep(0.0, 0.5, y))
    return [ink(put(lathe("disc", prof, 80, 50, dent), (0, 0, 0), [("z", -math.pi / 2)]), 3)], dict(voxel=0.18, reach=1.0, floor=0.25, margin=0.6, inks=True)


def fringe():
    # A stretch of a hem that has seen better days: it goes on without a seam, and threads hang out of it.
    noise.seed_set(11)
    long = 5.6

    def hem(u, v):
        b = u * TAU
        low = -0.75 + 0.55 * noise.noise(V(math.cos(v * TAU) * 1.7, math.sin(v * TAU) * 1.7, 0))
        q, w = 0.5 + 0.5 * se(math.sin(b), 0.6), se(math.cos(b), 0.7)
        return V(w * (0.34 + 0.12 * q) + 0.10 * math.sin(v * TAU * 2), low + (0.95 - low) * q, (v - 0.5) * long)
    parts = [ink(sheet("hem", hem, 40, 100, (True, False), True), 0)]
    rnd = random.Random(4)
    for i in range(9):
        z = max(-long / 2 + 0.4, min(long / 2 - 0.4, (i + 0.5 + rnd.uniform(-0.25, 0.25)) / 9 * long - long / 2))
        far, lean = rnd.choice((0.9, 1.1, 1.3, 1.6, 2.1)), rnd.uniform(-0.35, 0.35)
        pts = [V(0.05, -0.3, z), V(0.12, -0.6 - far * 0.5, z + lean * 0.4), V(0.0, -0.6 - far, z + lean)]
        parts.append(ink(rope("thread", pts, [0.30, 0.27, 0.17], 8), 1 if i % 3 == 1 else 0))
    return parts, dict(voxel=0.17, reach=1.0, floor=0.2, margin=0.6, inks=True)


run(dict(crown=crown, wizard=wizard, santa=santa, party=party, chef=chef, cowboy=cowboy, cap=cap, beret=beret, tophat=tophat, viking=viking, frog=frog, pirate=pirate, flowers=flowers, headphones=headphones, nonla=nonla, peaked=peaked, deep=deep, disc=disc, fringe=fringe), {})

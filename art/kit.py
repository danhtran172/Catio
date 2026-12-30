"""What the things in `hats.py`, `necks.py` and `coats.py` are made with. All of it is in the axes of the cat: x forward, y up, z to its right."""
import math
import os
import sys

import numpy as np
from mathutils import Matrix, Vector, noise

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from common import *  # noqa: E402,F403
from wear import TAU, cat, dye, run, stitch, strand, under  # noqa: E402,F401


def V(x, y, z):
    return Vector((x, y, z))


def ink(o, k):
    """Which of its four colours: a number, or what a point says."""
    return dye(o, (lambda p: k(p) / 3) if callable(k) else k / 3)


def shape(o, f):
    """Every point somewhere else."""
    for v in o.data.vertices:
        v.co = cat(*f(V(v.co.x, v.co.z, -v.co.y)))
    outwards(o)
    return o


def put(o, at=(0, 0, 0), turn=None, by=1.0):
    """Larger, turned, and moved. `turn`: an axis and an angle, or several of them, one after the other."""
    m = Matrix.Identity(3)
    for axis, a in turn or []:
        m = Matrix.Rotation(a, 3, {"x": (1, 0, 0), "y": (0, 1, 0), "z": (0, 0, 1)}[axis]) @ m
    by = by if hasattr(by, "__len__") else (by, by, by)
    return shape(o, lambda p: m @ V(p.x * by[0], p.y * by[1], p.z * by[2]) + V(*at))


def se(t, k):
    """A sine or cosine that is more square (below 1), or more pointed."""
    return math.copysign(abs(t) ** k, t)


def curve(pts, t, closed=False):
    """A smooth way through these points, from 0 to 1."""
    n = len(pts)
    x = t * (n if closed else n - 1)
    i = min(int(x), n - 1 if closed else n - 2)
    t = x - i
    g = (lambda j: pts[j % n]) if closed else (lambda j: pts[min(max(j, 0), n - 1)])
    a, b, c, d = g(i - 1), g(i), g(i + 1), g(i + 2)
    return [0.5 * (2 * q + (r - p) * t + (2 * p - 5 * q + 4 * r - s) * t * t + (3 * q - p - 3 * r + s) * t ** 3) for p, q, r, s in zip(a, b, c, d)]


def sheet(name, f, nu, nv, around=(True, False), caps=False):
    return grid(name, lambda u, v: cat(*f(u, v)), nu, nv, around, caps)


def lathe(name, prof, nu=160, nv=120, bump=None):
    """Turned round the way up. `prof`: how far out and how high, from the middle to the middle."""
    def f(u, v):
        r, y = curve(prof, v)
        a, r = u * TAU, max(r, 0.0)
        if bump:
            r, y = bump(a, r, y, v)
        return V(math.cos(a) * r, y, math.sin(a) * r)
    return sheet(name, f, nu, nv)


def hoop(name, r, high, thick, y=0.0, nu=160, nv=24, square=0.5, bump=None, sx=1.0, sz=1.0):
    """A band, or a round ring: `high` and `thick` are half of what it is across."""
    def f(u, v):
        a, b = u * TAU, v * TAU
        x, up = se(math.cos(b), square) * thick, se(math.sin(b), square) * high
        if bump:
            x, up = bump(a, b, x, up)
        return V(math.cos(a) * (r + x) * sx, y + up, math.sin(a) * (r + x) * sz)
    return sheet(name, f, nu, nv, (True, True))


def rope(name, pts, r, sides=12, closed=False):
    return tube(name, [cat(*p) for p in pts], r, sides, closed)


def orb(name, at, r, sub=4):
    r = r if hasattr(r, "__len__") else (r, r, r)
    return ball(name, tuple(cat(*at)), (r[0], r[2], r[1]), sub)


def block(name, at, size, bevel=0.3, segments=4):
    c = cat(*at)
    return box(name, tuple(c), (size[0], size[2], size[1]), bevel, segments)


def slab(name, f, thick, nu=120, nv=30, round_=0.5, bulge=0.0):
    """A flat thing that looks forward: `f(a)` says how far its edge is up and to the side, seen from its middle."""
    def g(u, v):
        y, z = f(u * TAU)
        s = 1 - abs(v * 2 - 1)
        k = min(1.0, s * 1.0 + 0.0)
        q = math.sin(min(1.0, k) * math.pi / 2)
        side = 1 if v < 0.5 else -1
        x = thick / 2 * (1 - q ** (1 / max(round_, 0.05) * 2)) ** 0.5 if q < 1 else 0.0
        return V(side * (x + bulge * max(0.0, 1 - q * q) * (1 if side > 0 else 0)), y * q, z * q)
    return sheet(name, g, nu, nv)


def star(points, r, inner, soft=0.0):
    def f(a):
        k = (a / TAU * points) % 1.0
        w = abs(k - 0.5) * 2
        p, q = V(0, 0, 0), None
        a0 = math.floor(a / TAU * points) * TAU / points
        h = math.pi / points
        tip = lambda b, d: (math.cos(b) * d, math.sin(b) * d)
        A, B, C = tip(a0, r), tip(a0 + h, inner), tip(a0 + 2 * h, r)
        (P, Q, t) = (A, B, k * 2) if k < 0.5 else (B, C, k * 2 - 1)
        y, z = P[0] + (Q[0] - P[0]) * t, P[1] + (Q[1] - P[1]) * t
        if soft:
            m = (r + inner) / 2 * (1 + (r - inner) / (r + inner) * math.cos(points * a))
            y, z = y + (math.cos(a) * m - y) * soft, z + (math.sin(a) * m - z) * soft
        return y, z
    return f


def heart(r):
    def f(a):
        x = 16 * math.sin(a) ** 3
        y = 13 * math.cos(a) - 5 * math.cos(2 * a) - 2 * math.cos(3 * a) - math.cos(4 * a)
        return (y + 1.5) * r / 16, x * r / 16
    return f


def paw(at, r, deep=0.35):
    """A print of a paw that looks forward."""
    x, y, z = at
    all_ = [((0, -0.46, 0), (0.50, 0.64))] + [((0, b, c), (0.33, 0.26)) for c, b in ((-0.94, 0.22), (-0.34, 0.80), (0.34, 0.80), (0.94, 0.22))]
    return [orb("paw", (x, y + p[1] * r, z + p[2] * r), (deep, s[0] * r, s[1] * r), 3) for p, s in all_]


def onto(o, f, u, v, lift=0.0, roll=0.0, e=1e-3):
    """Stuck on a surface: what looked forward looks out of it, and up is where `v` goes."""
    p = f(u, v)
    du, dv = (f(u + e, v) - f(u - e, v)).normalized(), (f(u, v + e) - f(u, v - e)).normalized()
    n = dv.cross(du).normalized()
    if n.dot(V(p.x, 0.0, p.z)) < 0:
        n = -n
    up = (dv - n * dv.dot(n)).normalized()
    if up.y < 0:
        up = -up
    side = n.cross(up)
    c, s = math.cos(roll), math.sin(roll)
    up, side = up * c + side * s, side * c - up * s
    return shape(o, lambda q: p + n * (q.x + lift) + up * q.y + side * q.z)


SEEDS = [(Vector((math.cos(i * 2.39996) * math.sqrt(1 - y * y), y, math.sin(i * 2.39996) * math.sqrt(1 - y * y)))) for i in range(170) for y in [1 - 2 * (i + 0.5) / 170]]


def pom(at, r, long=0.28, fine=6):
    """Ends of yarn that stand out all around."""
    noise.seed_set(3)
    seeds = [(s + noise.noise_vector(s * 9) * 0.10).normalized() for s in SEEDS]
    size = [0.75 + 0.5 * noise.random() for _ in seeds]
    o = ball("pom", (0, 0, 0), 1, fine)
    for v in o.data.vertices:
        n = v.co.normalized()
        near = max(max(0, 1 - (n - s).length / 0.21) ** 0.8 * k for s, k in zip(seeds, size))
        v.co = cat(*at) + n * r * (1 + long * near)
    return o


def tufts(p, size):
    """How high fluff is there: many round little ends."""
    d, _ = noise.voronoi(p * (1 / size))
    return max(0.0, 1 - d[0] * 1.15) ** 0.8


def fluff(o, high, size):
    """All of it covered with that."""
    o.data.update()
    ns = [v.normal.copy() for v in o.data.vertices]
    for v, n in zip(o.data.vertices, ns):
        v.co = v.co + n * high * tufts(v.co, size)
    o.data.update()
    return o


def flower(r, petals=5, wide=0.62, cup=0.35, core=0.26, notch=0.0, layers=1):
    """It looks forward. Its petals, and what is in the middle of them."""
    out = []
    for l in range(layers):
        k = 1 - 0.34 * l
        for i in range(petals):
            a0 = (i + 0.5 * l) / petals * TAU
            def f(u, v, a0=a0, k=k, l=l):
                b = u * TAU
                q, w = math.sin(b), math.cos(b)
                half = r * k * wide * (0.30 + 0.70 * smoothstep(0.0, 0.65, v)) * math.sqrt(max(0.004, 1 - smoothstep(0.62, 1.0, v) ** 2))
                far = r * k * v * (1 - notch * (1 - abs(q)) * smoothstep(0.7, 1.0, v))
                # A dish with a fold down its middle.
                x = r * (cup * (v ** 1.6) * k + 0.16 * abs(q) ** 1.5 * v - 0.10 * math.exp(-(q * 5) ** 2) * v + 0.16 * l) + w * r * 0.075 * math.sqrt(max(0.0, 1 - q * q * 0.8))
                y, z = far, q * half
                return V(x, y * math.cos(a0) - z * math.sin(a0), y * math.sin(a0) + z * math.cos(a0))
            out.append(sheet("petal", f, 28, 22, (True, False), True))
    c = pom((r * (0.14 + 0.16 * (layers - 1)), 0, 0), r * core, 0.18, 4) if core else None
    return out, c


def leaf(long, wide, curl=0.25, veins=5, thick=0.35):
    """It grows upwards from the origin and looks forward."""
    def f(u, v):
        b = u * TAU
        q, w = se(math.sin(b), 0.8), math.cos(b)
        half = wide * math.sin(math.pi * v ** 0.75) ** 0.8 * (1 + 0.05 * math.cos(v * veins * TAU))
        x = curl * long * (v * v - 0.3 * v) + 0.20 * wide * abs(q) - 0.10 * wide * math.exp(-(q * 7) ** 2) - 0.045 * wide * math.cos((v * veins - abs(q) * 0.8) * TAU) * abs(q)
        return V(x + w * thick / 2 * math.sqrt(max(0.05, 1 - q * q * 0.9)), v * long, q * half)
    return sheet("leaf", f, 40, 48, (True, False), True)

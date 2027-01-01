"""What the cat wears, modelled in Blender and packed for the app, in the units and the axes of the cat: x forward, y up, z to its right.

A thing that keeps its shape becomes a block of points. Each knows how far it is from the surface (red and green, 16 bits), which of the two
colours is there (blue) and how much light gets there (alpha, baked by Cycles). Cloth that follows the body gets a tile of real stitches.
"""
import math
import os
import struct
import sys

import bpy
import numpy as np
from mathutils import Vector, noise
from mathutils.bvhtree import BVHTree

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from common import *  # noqa: E402,F403

OUT = ARGS[0] if ARGS else os.path.join(RES, "wear")
ONLY = ARGS[1:]
TAU = math.tau
# Further away than this it is all the same.
FAR = 4.0
# Tiles that only say where a pattern is.
MASKS = ("hibiscus", "fronds", "waves", "brocade", "rind", "seeds")


def cat(x, y, z):
    """From the axes of the cat to those of Blender."""
    return Vector((x, -z, y))


def dye(o, tint):
    """Which colour: 0 its own, 1 the other one. A number, or what a point says."""
    a = o.data.attributes.new("tint", "FLOAT", "POINT")
    f = tint if callable(tint) else lambda p: tint
    a.data.foreach_set("value", [float(f(Vector((v.co.x, v.co.z, -v.co.y)))) for v in o.data.vertices])
    return o


def pack(name, parts, voxel, margin=1.0, reach=2.2, floor=0.0, inks=False):
    import openvdb
    s = bpy.context.scene
    bpy.ops.object.select_all(action="DESELECT")
    for p in parts:
        p.select_set(True)
    bpy.context.view_layer.objects.active = parts[0]
    bpy.ops.object.join()
    o = bpy.context.object
    m = o.data
    m.calc_loop_triangles()
    # How much light gets there.
    c = m.color_attributes.new("light", "FLOAT_COLOR", "POINT")
    m.color_attributes.active_color = c
    m.materials.clear()
    mat = bpy.data.materials.new("m")
    mat.use_nodes = True
    m.materials.append(mat)
    s.world.light_settings.distance = reach
    s.cycles.samples = 256
    s.render.bake.target = "VERTEX_COLORS"
    n = len(m.vertices)
    for again in range(4):
        bpy.ops.object.bake(type="AO")
        light = np.empty(n * 4, "f4")
        m.color_attributes["light"].data.foreach_get("color", light)
        light = light.reshape(-1, 4)[:, 0]
        # When several of these begin at once, the first picture of one can stay black.
        if light.max() > 0.5:
            break
    assert light.max() > 0.5, name
    tint = np.empty(n, "f4")
    m.attributes["tint"].data.foreach_get("value", tint)
    co = np.empty(n * 3, "f4")
    m.vertices.foreach_get("co", co)
    co = co.reshape(-1, 3)
    co = np.stack([co[:, 0], co[:, 2], -co[:, 1]], 1)
    tri = np.empty(len(m.loop_triangles) * 3, "i4")
    m.loop_triangles.foreach_get("vertices", tri)
    tri = tri.reshape(-1, 3)
    lo, hi = co.min(0) - margin, co.max(0) + margin
    dims = np.ceil((hi - lo) / voxel).astype(int) + 1
    # In the space of the points.
    g = openvdb.FloatGrid.createLevelSetFromPolygons((co - lo) / voxel, triangles=tri.astype("u4"), transform=openvdb.createLinearTransform(1.0), halfWidth=FAR / voxel + 1)
    d = np.empty(tuple(dims), "f4")
    g.copyToArray(d)
    d = np.clip(d * voxel, -FAR, FAR)
    if inks:
        # What is buried in another part, where no light gets, has no say in the colour of what lies over it.
        tri = tri[light[tri].max(1) > 0.004]
    tree = BVHTree.FromPolygons([Vector(v) for v in co], tri.tolist())
    blue, alpha = np.zeros(d.shape, "f4"), np.ones(d.shape, "f4")
    band = np.argwhere(np.abs(d) < voxel * 2.2)
    for i, j, k in band:
        p = Vector((lo[0] + i * voxel, lo[1] + j * voxel, lo[2] + k * voxel))
        q, _, f, _ = tree.find_nearest(p)
        w = [max(1e-6, 1 / ((q - Vector(co[v])).length + 1e-4)) for v in tri[f]]
        w = np.array(w) / sum(w)
        blue[i, j, k] = (tint[tri[f]] * w).sum()
        alpha[i, j, k] = (light[tri[f]] * w).sum()
    alpha = np.clip(floor + (1 - floor) * alpha, 0, 1)
    if inks:
        # Each of the four colours as it is painted, and where two meet how much there is of both. And no finer than one can see, for small files.
        blue = painted(tree, co, tri, tint, band, lo, voxel, d.shape) / 255
        d = np.clip(np.round(d * 256) / 256, -FAR, FAR)
        alpha = np.round(alpha * 63) / 63
    save(name, d, blue, alpha, lo, voxel)
    s.render.engine = "CYCLES"
    r = np.linalg.norm(co, axis=1).max()
    print(f"PACKED {name}: {dims} lo {lo} hi {hi} round {r:.1f} verts {n} light {light.min():.2f}..{light.max():.2f}")
    if os.environ.get("KEEP"):
        bpy.ops.wm.save_as_mainfile(filepath=os.path.join(os.environ["KEEP"], name + ".blend"))


def painted(tree, co, tri, tint, band, lo, voxel, shape):
    """In two bits each the colour there is most of and the one after it, and in four how much there is of that: 15 is half."""
    kind = np.clip(np.round(tint * 3), 0, 3).astype(int)

    def at(p):
        q, _, f, _ = tree.find_nearest(p)
        c = co[tri[f]] - np.array(q)
        return kind[tri[f][(c * c).sum(1).argmin()]]
    one = np.full(shape, -1)
    for i, j, k in band:
        one[i, j, k] = at(Vector((lo[0] + i * voxel, lo[1] + j * voxel, lo[2] + k * voxel)))
    out = np.where(one < 0, 0, one * 85).astype("f4")
    s = (np.arange(4) - 1.5) / 4 * 1.2 * voxel
    around = [Vector((a, b, c)) for a in s for b in s for c in s]
    for i, j, k in band:
        near = one[max(i - 1, 0):i + 2, max(j - 1, 0):j + 2, max(k - 1, 0):k + 2]
        near = near[near >= 0]
        if near.min() == near.max():
            continue
        p = Vector((lo[0] + i * voxel, lo[1] + j * voxel, lo[2] + k * voxel))
        n = np.bincount([at(p + o) for o in around], minlength=4)
        a, b = np.argsort(-n, kind="stable")[:2]
        out[i, j, k] = a << 6 | b << 4 | round(30 * n[b] / (n[a] + n[b])) if n[b] else a * 85
    return out


def save(name, d, blue, alpha, lo, voxel):
    """All slices along z below each other, and the shape in the first row."""
    nx, ny, nz = d.shape
    v = np.round((d / FAR * 0.5 + 0.5) * 65535).astype("u4")
    a = np.zeros((nz * ny, nx, 4), "u1")
    t = lambda q: q.transpose(2, 1, 0).reshape(nz * ny, nx)
    a[..., 0], a[..., 1] = t(v >> 8), t(v & 255)
    a[..., 2], a[..., 3] = t(np.round(np.clip(blue, 0, 1) * 255)), t(np.round(alpha * 255))
    os.makedirs(OUT, exist_ok=True)
    png(os.path.join(OUT, name + ".png"), a)
    with open(os.path.join(OUT, name + ".box"), "wb") as f:
        f.write(struct.pack("<3I4f", nx, ny, nz, *lo, voxel))


def png(path, a):
    """Blender would multiply the colours by alpha, and these are no colours."""
    import zlib
    h, w = a.shape[:2]
    n = 1 if a.ndim == 2 else a.shape[2]
    a = a.reshape(h, w * n).astype("i2")
    left = np.zeros_like(a)
    left[:, n:] = a[:, :-n]
    up = np.zeros_like(a)
    up[1:] = a[:-1]
    kinds = np.stack([a, a - left, a - up, a - ((left + up) >> 1)]).astype("u1")
    cost = np.abs(kinds.astype("i1").astype("i4")).sum(2)
    best = cost.argmin(0)
    rows = b"".join(bytes([k]) + kinds[k, y].tobytes() for y, k in enumerate(best))
    part = lambda t, b: struct.pack(">I", len(b)) + t + b + struct.pack(">I", zlib.crc32(t + b))
    with open(path, "wb") as f:
        f.write(b"\x89PNG\r\n\x1a\n" + part(b"IHDR", struct.pack(">IIBBBBB", w, h, 8, {1: 0, 4: 6}[n], 0, 0, 0)) + part(b"IDAT", zlib.compress(rows, 9)) + part(b"IEND", b""))


def stitch(u, v):
    """How high a column of stitches is: two strands that lean towards each other, `u` across it, `v` along it, in stitches."""
    u = u - math.floor(u)
    side = abs(u - 0.5) * 2
    w = v + side * 0.75
    w -= math.floor(w)
    return max(0.0, math.sin(math.pi * min(side * 1.12 + 0.02, 1))) ** 0.5 * (0.55 + 0.45 * math.sin(math.pi * w) ** 0.7)


# ---- The things ----

def beanie():
    ribs, rows = 22, 13

    def dome(u, v):
        a = u * TAU
        t = v * math.pi * 0.5
        # Upright at the sides, round above, and gathered at the top.
        ring, up = math.cos(t) ** 0.72, math.sin(t) ** 1.05
        fade = smoothstep(0.02, 0.30, ring)
        h = stitch(u * ribs, v * rows) * 0.95 * fade * (0.6 + 0.4 * ring)
        r = ring + h / 12
        return cat(-1.6 - 1.5 * up * up + math.cos(a) * 11.3 * r, 8.4 + up * 13.6 + 0.25 * h * up, math.sin(a) * 12.5 * r)

    def cuff(u, v):
        a, b = u * TAU, v * TAU
        rib = 0.5 + 0.5 * math.cos(u * TAU * 34)
        rib = rib ** 0.6
        # Wool that has been turned up: high and not very thick.
        x, y = math.copysign(abs(math.cos(b)) ** 0.8, math.cos(b)), math.copysign(abs(math.sin(b)) ** 0.7, math.sin(b))
        thick = 1.55 + 0.55 * rib * max(0.0, x + 0.3)
        wob = 0.25 * math.sin(3 * a + 1)
        r = x * thick
        return cat(-0.8 + math.cos(a) * (11.4 + r), 10.4 + y * 3.1 + wob, math.sin(a) * (12.8 + r))

    a = grid("dome", dome, 22 * 16, 150)
    # Closed below, so that inside and outside are known.
    lid = grid("lid", lambda u, v: cat(-1.6 + math.cos(u * TAU) * 11.2 * (1 - v), 8.4 - 0.5 * v, math.sin(u * TAU) * 12.4 * (1 - v)), 90, 6)
    bpy.context.view_layer.objects.active = a
    for p in (a, lid):
        p.select_set(True)
    bpy.ops.object.join()
    b = grid("cuff", cuff, 34 * 12, 36, (True, True))
    # Ends of yarn that stand out all around.
    pom = ball("pom", (0, 0, 0), 1, 6)
    seeds = [Vector((math.cos(i * 2.39996) * math.sqrt(1 - y * y), y, math.sin(i * 2.39996) * math.sqrt(1 - y * y))) for i in range(170) for y in [1 - 2 * (i + 0.5) / 170]]
    seeds = [(s + noise.noise_vector(s * 9) * 0.10).normalized() for s in seeds]
    long = [0.75 + 0.5 * noise.random() for _ in seeds]
    for v in pom.data.vertices:
        n = v.co.normalized()
        near = max((max(0, 1 - (n - s).length / 0.21) ** 0.8 * k for s, k in zip(seeds, long)))
        v.co = cat(-3.1, 25.0, 0) + n * (4.0 + 1.15 * near)
    return [dye(a, 0), dye(b, 1), dye(pom, 1)], dict(voxel=0.5, reach=2.0)


def straw():
    # A braid that has been sewn round and round.
    def braid(along, across):
        ring = across - math.floor(across)
        lay = math.sin(math.pi * ring) ** 0.5
        k = along + (0.5 if int(math.floor(across)) % 2 else 0)
        return lay * (0.72 + 0.28 * abs(math.sin(math.pi * (k + ring * 0.9))))

    def body(u, v):
        a = u * TAU
        c, s = math.cos(a), math.sin(a)
        # From the middle of the top over the crown to the edge of the brim, and back below it.
        prof = [(0, 11.2), (3.2, 11.35), (6.2, 10.9), (8.4, 9.4), (9.6, 7.0), (10.1, 4.0), (10.6, 1.6), (12.4, 0.75), (15, 0.55), (18, 0.75), (20.6, 1.45), (21.6, 1.5), (21.5, 0.75), (20.4, 0.25), (17.5, -0.55), (13, -0.7), (6, -0.7), (0, -0.7)]
        x = v * (len(prof) - 1)
        i = min(int(x), len(prof) - 2)
        t = x - i
        g = lambda j: prof[min(max(j, 0), len(prof) - 1)]
        cr = lambda k: 0.5 * (2 * g(i)[k] + (g(i + 1)[k] - g(i - 1)[k]) * t + (2 * g(i - 1)[k] - 5 * g(i)[k] + 4 * g(i + 1)[k] - g(i + 2)[k]) * t * t + (3 * g(i)[k] - g(i - 1)[k] - 3 * g(i + 1)[k] + g(i + 2)[k]) * t ** 3)
        r, y = max(cr(0), 0), cr(1)
        brim = smoothstep(12, 21, r)
        y += brim * (0.8 * math.cos(2 * a) + 0.35 * math.sin(5 * a + 0.6))
        # A dent in the crown.
        top = smoothstep(6.0, 1.0, r) if v < 0.3 else 0
        y -= 0.9 * top
        run = v * 15.0
        # As many to each round as fit on it.
        mid = (min(int(run), 14) + 0.5) / 15 * (len(prof) - 1)
        wide = prof[int(mid)][0] + (prof[min(int(mid) + 1, len(prof) - 1)][0] - prof[int(mid)][0]) * (mid % 1)
        h = 0.62 * braid(u * max(6, round(wide * TAU / 2.6)), run) * (1 - smoothstep(20.6, 21.4, r)) if v < 0.72 else 0.0
        # Smooth where the band lies on it.
        h *= 1 - smoothstep(1.0, 1.6, y) * (1 - smoothstep(4.9, 5.4, y))
        flat = 1 if r > 10.8 or v < 0.16 else 0.35
        return cat(c * (r + h * (1 - flat)) * 0.955, y + h * flat, s * (r + h * (1 - flat)) * 1.03)

    def band(u, v):
        a, b = u * TAU, v * TAU
        x, y = math.copysign(abs(math.cos(b)) ** 0.6, math.cos(b)), math.copysign(abs(math.sin(b)) ** 0.5, math.sin(b))
        r = 10.9 + 1.0 * x
        return cat(math.cos(a) * r * 0.955, 3.0 + y * 1.55, math.sin(a) * r * 1.03)

    parts = [dye(grid("straw", body, 560, 260), 0), dye(grid("band", band, 200, 24, (True, True)), 1)]
    # Tied at the side, a little in front.
    for o in ribbon(4.3, 3.2, 0.6, tails=1.9):
        # Between the ears, where nothing goes through it.
        a = 0.30
        for v in o.data.vertices:
            p = Vector((v.co.x, v.co.z, -v.co.y))
            out, side = p.x + 12.0, p.z
            v.co = cat((math.cos(a) * out - math.sin(a) * side) * 0.955, p.y * 0.92 + 3.2, (math.sin(a) * out + math.cos(a) * side) * 1.03)
        parts.append(dye(o, 1))
    return parts, dict(voxel=0.36, reach=1.6, floor=0.3)


def ribbon(wide, high, thick, tails=0.0, fold=1.0, plump=1.0, fine=1):
    """A bow of ribbon in the plane of y and z, `wide` to each side: two hollow loops, a knot and maybe its ends."""
    parts = []
    for s in (-1, 1):
        # The ribbon goes out in front, round the end and back behind.
        def loop(u, v, s=s):
            # `u` around the thickness and the width of the ribbon, `v` along it.
            t = v * 2 - 1
            far = 1 - abs(t) ** 2.4
            z = wide * (0.06 + 0.94 * far)
            x = plump * wide * 0.27 * math.sin(math.pi * t) * -1 + plump * wide * 0.05
            half = high * (0.30 + 0.70 * smoothstep(0.0, 0.75, far)) * (1 + 0.10 * math.cos(far * 3))
            b = u * TAU
            q = math.copysign(abs(math.sin(b)) ** 0.55, math.sin(b))
            w = math.copysign(abs(math.cos(b)) ** 0.8, math.cos(b)) * thick * 0.5
            y = q * half
            # Gathered where it goes into the knot.
            pleat = fold * 0.42 * (1 - smoothstep(0.25, 0.95, far)) * math.cos(q * 8.0) + fold * 0.16 * math.cos(q * 5 + 1) * (1 - far * 0.5)
            # Its thickness lies across the way it goes.
            tx, tz = -math.pi * math.cos(math.pi * t) * plump * wide * 0.27, -wide * 0.94 * 2.4 * abs(t) ** 1.4 * math.copysign(1, t)
            m = math.hypot(tx, tz) + 1e-5
            nx, nz = -tz / m, tx / m
            return cat(x + nx * w + pleat, y + 0.12 * high * far, s * (z + nz * w))
        parts.append(grid("loop", loop, 56 * fine, 110 * fine, (True, False), True))
        if tails:
            def tail(u, v, s=s):
                b = u * TAU
                q = math.copysign(abs(math.sin(b)) ** 0.55, math.sin(b))
                w = math.copysign(abs(math.cos(b)) ** 0.8, math.cos(b)) * thick * 0.5
                half = high * (0.24 + 0.30 * v)
                # Cut like the tail of a swallow.
                go = v * tails * (1 - 0.20 * (1 - abs(q)) * smoothstep(0.75, 1, v))
                way = Vector((0, -0.84, 0.54 * s))
                side = Vector((0, 0.54 * s, 0.84))
                p = way * go * 1.25 + side * q * half
                return cat(-0.25 * wide * 0.3 + w + 0.35 * math.sin(v * 5) + fold * 0.18 * math.cos(q * 5) * (1 - v), p.y, p.z)
            parts.append(grid("tail", tail, 48, 50, (True, False), True))

    def knot(u, v):
        a, b = u * TAU, (v - 0.5) * math.pi
        c = math.cos(b) ** 0.5
        y, z = math.sin(b), math.sin(a) * c
        x = math.cos(a) * c
        groove = 0.10 * math.cos(z * 7.5)
        return cat(plump * wide * 0.05 + x * wide * 0.235 * (1 + groove), math.copysign(abs(y) ** 0.8, y) * high * 0.46, z * wide * 0.21)
    k = grid("knot", knot, 64, 40)
    parts.append(k)
    return parts


def bow():
    p = ribbon(9.4, 5.0, 0.95, tails=4.4)
    return [dye(o, 0.85 if o.name.startswith("knot") else 0.0) for o in p], dict(voxel=0.34, reach=2.4)


def tie():
    p = ribbon(8.2, 3.7, 1.0, plump=0.85, fine=3)
    # Dots, as on every good one.
    def dots(q):
        r = 9.0
        for i in range(-6, 7):
            for j in range(-3, 4):
                c = Vector(((j + (i % 2) * 0.5) * 2.5, i * 2.15))
                r = min(r, (Vector((q.y, q.z)) - c).length)
        # Not where it turns away.
        return (1 - smoothstep(0.52, 0.66, r)) * (1 - smoothstep(6.9, 7.2, abs(q.z)))
    return [dye(o, 0.0 if o.name.startswith("knot") else dots) for o in p], dict(voxel=0.30, reach=2.2)


def bell():
    r = 3.3
    b = ball("bell", (0, 0, 0), r, 6)
    # Across its lower half, with a round hole at both ends, and once more the other way.
    cut = []
    for turn in (0, 1):
        for s in (-1, 1):
            p = lambda a: cat(*((math.cos(a) * r, math.sin(a) * r, 0) if turn else (0, math.sin(a) * r, math.cos(a) * r)))
            q = lambda a, s=s: p(-math.pi / 2 + s * a)
            cut.append(tube("cut", [q(i / 14 * 1.13) for i in range(15)], 0.34, 12))
            cut.append(ball("hole", q(1.13), 0.74, 3))
    # On its front it can be seen.
    front = [cat(math.cos(0.30) * r * math.cos(z), -math.sin(0.30) * r, math.sin(z) * r) for z in np.linspace(-0.62, 0.62, 15)]
    cut += [tube("cut", front, 0.30, 12), ball("hole", front[0], 0.62, 3), ball("hole", front[-1], 0.62, 3)]
    for c in cut:
        m = b.modifiers.new("b", "BOOLEAN")
        m.operation, m.object, m.solver = "DIFFERENCE", c, "EXACT"
        bpy.context.view_layer.objects.active = b
        bpy.ops.object.modifier_apply(modifier=m.name)
        bpy.data.objects.remove(c)
    dye(b, lambda p: 1 - smoothstep(r - 0.30, r - 0.10, p.length))
    rim = [dye(tube("rim", [cat(math.cos(a) * r * 1.0, y, math.sin(a) * r * 1.0) for a in np.linspace(0, TAU, 72, False)], 0.24, 10, True), 0) for y in (0.42, -0.10)]
    loop = dye(tube("loop", [cat(0, r + 0.55 + math.sin(a) * 0.85, math.cos(a) * 0.85) for a in np.linspace(0, TAU, 40, False)], 0.34, 10, True), 0)
    return [b, *rim, loop], dict(voxel=0.17, reach=1.0, margin=0.6)


def clasp():
    def disc(u, v):
        a = u * TAU
        prof = [(0, 0.75), (1.4, 0.8), (2.35, 0.75), (2.7, 1.15), (3.0, 1.2), (3.3, 0.9), (3.35, 0.2), (3.0, -0.5), (1.5, -0.6), (0, -0.6)]
        x = v * (len(prof) - 1)
        i = min(int(x), len(prof) - 2)
        t = x - i
        t = t * t * (3 - 2 * t) * 0.3 + t * 0.7
        r, h = [prof[i][k] + (prof[i + 1][k] - prof[i][k]) * t for k in (0, 1)]
        r *= 1 + 0.035 * math.cos(12 * a) * smoothstep(2.6, 3.2, r)
        return cat(h, math.sin(a) * r, math.cos(a) * r)
    d = dye(grid("disc", disc, 120, 60), 0)
    paw = [((0.95, -0.62, 0), (0.42, 0.78, 0.98))] + [((0.95, y, z), (0.40, 0.46, 0.38)) for z, y in ((-1.32, 0.22), (-0.48, 0.92), (0.48, 0.92), (1.32, 0.22))]
    toes = [dye(ball("toe", cat(*p), (r[0], r[2], r[1]), 4), 1) for p, r in paw]
    return [d, *toes], dict(voxel=0.17, reach=0.9, margin=0.6)


def wool(w, h, long, cols, rows, thick):
    """A flat knitted piece that hangs down from the origin."""
    def f(u, v):
        b = u * TAU
        q, x = math.copysign(abs(math.sin(b)) ** 0.7, math.sin(b)), math.copysign(abs(math.cos(b)) ** 0.75, math.cos(b))
        up = stitch((q * 0.5 + 0.5) * cols, v * rows) * 0.55 * abs(x) ** 0.5
        wide = w * (0.80 + 0.20 * smoothstep(0, 0.3, v))
        return cat(math.copysign(thick * 0.5 * abs(x) + up, x) + 0.35 * math.sin(v * 5.5), -v * long + h, q * (wide + 0.15 * up))
    return grid("wool", f, 150, 190, (True, False), True)


def end():
    long = 11.5
    a = dye(wool(2.9, 0.0, long, 4, 11, 1.7), lambda p: smoothstep(6.1, 6.25, -p.y) * (1 - smoothstep(7.7, 7.85, -p.y)) + smoothstep(8.9, 9.05, -p.y) * (1 - smoothstep(10.5, 10.65, -p.y)))
    parts = [a]
    # Loose ends of yarn, each knotted once.
    for i in range(6):
        z = (i - 2.5) * 1.04
        lean = 0.12 * z + 0.22 * math.sin(i * 2.4)
        x0 = 0.35 * math.sin(5.5)
        pts = [cat(x0 + 0.25 * math.sin(i * 1.7) * t, -long + 0.5 - t * 3.4, z + lean * t * t) for t in np.linspace(0, 1, 14)]
        parts.append(dye(tube("fringe", pts, [0.44 + 0.10 * t for t in np.linspace(0, 1, 14)], 10), 1 if i % 2 else 0))
        parts.append(dye(ball("tied", pts[3], 0.62, 3), 1 if i % 2 else 0))
    return parts, dict(voxel=0.34, reach=1.8)


def knot():
    def f(u, v):
        a, b = u * TAU, (v - 0.5) * math.pi
        c = math.cos(b) ** 0.62
        h = stitch(v * 5, u * 13) * 0.55 * c
        x, y, z = math.cos(a) * c, math.sin(a) * c, math.sin(b)
        return cat(x * (2.6 + h), y * (3.5 + h) + z * 0.7, math.copysign(abs(z) ** 0.9, z) * 3.1)
    return [dye(grid("knot", f, 180, 110), 0)], dict(voxel=0.36, reach=1.8)


# ---- Tiles ----

def tile(name, draw, size, dots=128):
    """`draw` makes one repeat, `size` wide and high, seen from above. It goes on all around, so that nobody sees where it ends."""
    s = fresh(256)
    draw(size)
    bpy.ops.object.select_all(action="SELECT")
    objs = list(bpy.context.selected_objects)
    mat = bpy.data.materials.new("m")
    mat.use_nodes = True
    p = next(n for n in mat.node_tree.nodes if n.type == "BSDF_PRINCIPLED")
    p.inputs["Base Color"].default_value = (0.8, 0.8, 0.8, 1)
    p.inputs["Roughness"].default_value = 1
    # Only where they are counts for these, and some of their parts are only there to hide what lies below them.
    mask = name.endswith(("paws", *MASKS))
    dark = bpy.data.materials.new("dark")
    dark.use_nodes = True
    next(n for n in dark.node_tree.nodes if n.type == "BSDF_PRINCIPLED").inputs["Base Color"].default_value = (0, 0, 0, 1)
    for o in objs:
        o.data.materials.clear()
        o.data.materials.append(dark if mask and o.name.startswith("none") else mat)
        for i in (-1, 0, 1):
            for j in (-1, 0, 1):
                if (i or j) and not getattr(draw, "alone", False):
                    c = o.copy()
                    c.location = (i * size, j * size, 0)
                    s.collection.objects.link(c)
    if mask:
        s.world.color = (0, 0, 0)
        p.inputs["Emission Color"].default_value = (1, 1, 1, 1)
        p.inputs["Emission Strength"].default_value = 1
    s.world.use_nodes = True
    bg = next(n for n in s.world.node_tree.nodes if n.type == "BACKGROUND")
    bg.inputs["Color"].default_value = (1, 1, 1, 1)
    bg.inputs["Strength"].default_value = 0.0 if mask else 0.75
    sun = bpy.data.objects.new("sun", bpy.data.lights.new("sun", "SUN"))
    sun.data.energy, sun.data.angle = 0.0 if mask else 1.6, 0.6
    sun.rotation_euler = (math.radians(-28), math.radians(-24), 0)
    s.collection.objects.link(sun)
    cam = bpy.data.objects.new("cam", bpy.data.cameras.new("cam"))
    cam.data.type, cam.data.ortho_scale = "ORTHO", size
    cam.location = (0, 0, 20)
    s.collection.objects.link(cam)
    s.camera = cam
    s.render.film_transparent = False
    s.render.resolution_x = s.render.resolution_y = dots
    s.render.image_settings.file_format = "OPEN_EXR"
    path = os.path.join(bpy.app.tempdir, name + ".exr")
    s.render.filepath = path
    bpy.ops.render.render(write_still=True)
    im = bpy.data.images.load(path)
    a = np.array(im.pixels[:], "f4").reshape(dots, dots, -1)[::-1, :, 0]
    a = np.maximum(a, 0) ** (1 / 2.2)
    if mask:
        a = np.minimum(a * 1.6, 1)
    lo, hi = np.percentile(a, 0.5), np.percentile(a, 99.5)
    a = np.clip((a - lo) / (hi - lo), 0, 1)
    if not mask and not name.endswith("cape"):
        # Between the threads one sees more wool, and no holes.
        a = 0.35 + 0.65 * a
    png(os.path.join(OUT, name + ".png"), np.round(a * 255).astype("u1"))
    print(f"TILE {name}: mean {a.mean():.3f}")


def strand(x, y, s, w, h, z=0.0, r=0.27):
    """One leg of a stitch."""
    pts = [(x + s * w * (0.06 + 0.40 * math.sin(t * math.pi * 0.62)), y + h * (t * 1.45 - 0.30), z + 0.30 * math.sin(t * math.pi) - 0.32 * t) for t in np.linspace(0, 1, 16)]
    tube("strand", pts, [w * r * (0.72 + 0.42 * math.sin(math.pi * min(1, t * 1.05))) for t in np.linspace(0, 1, 16)], 14)


def under(size, z=-0.9):
    mesh("under", [(-size / 2, -size / 2, z), (size / 2, -size / 2, z), (size / 2, size / 2, z), (-size / 2, size / 2, z)], [(0, 1, 2, 3)])


def knit(size):
    n, m = 4, 5
    w, h = size / n, size / m
    for i in range(n):
        for j in range(m):
            for s in (-1, 1):
                strand((i + 0.5) * w - size / 2, j * h - size / 2, s, w, h)
    under(size)


def rib(size):
    # Two that stand out, and a valley.
    n, m = 4, 6
    w, h = size / n, size / m
    for i in range(n):
        for j in range(m):
            for s in (-1, 1):
                strand((i + 0.5) * w - size / 2, j * h - size / 2, s, w * 0.80, h, 0.35, 0.30)
    under(size, -1.1)


def cable(size):
    # A braid of three between columns of plain stitches.
    w = size / 8
    for k in range(3):
        pts, n = [], 72
        for i in range(-6, n + 7):
            t = i / n * TAU
            pts.append((w * 1.18 * math.sin(t + k * TAU / 3), (i / n - 0.5) * size, 0.45 + 0.50 * math.cos(2 * (t + k * TAU / 3))))
        for off in (-0.36, 0.0, 0.36):
            tube("cable", [(p[0] + off * w, p[1], p[2] + 0.22 - abs(off) * 0.5) for p in pts], w * 0.27, 12)
    m = 8
    h = size / m
    for i in (2.45, 3.45, 4.55, 5.55):
        x = i * w
        x -= size if x > size / 2 else 0
        for j in range(m):
            for s in (-1, 1):
                strand(x, j * h - size / 2, s, w * 0.96, h, -0.35)
    under(size, -1.0)


def jersey(size):
    n, m = 7, 8
    w, h = size / n, size / m
    for i in range(n):
        for j in range(m):
            for s in (-1, 1):
                strand((i + 0.5) * w - size / 2, j * h - size / 2, s, w, h, 0, 0.29)
    under(size, -0.6)


def drape(size):
    """Heavy cloth that falls in folds, all of them down the tile."""
    def f(u, v):
        x = (u - 0.5) * size
        a = u * TAU
        z = 0.62 * math.sin(3 * a + 0.5 * math.sin(v * TAU)) + 0.34 * math.sin(5 * a + 1.3 + 0.4 * math.sin(v * TAU + 2)) + 0.05 * math.sin(v * TAU * 2 + 4 * a)
        return (x + 0.28 * math.cos(3 * a), (v - 0.5) * size, z)
    grid("drape", f, 200, 120, (False, False))


def paws(size):
    """Paws to be embroidered, two on each tile. Only where they are counts."""
    for x, y, k, turn in ((-0.25, -0.25, 1.0, 0.35), (0.25, 0.25, 1.0, -0.3)):
        c, s = math.cos(turn), math.sin(turn)
        for px, py, rx, ry in ((0, -0.42, 0.72, 0.56), (-0.98, 0.32, 0.29, 0.38), (-0.36, 0.86, 0.29, 0.40), (0.36, 0.86, 0.29, 0.40), (0.98, 0.32, 0.29, 0.38)):
            ball("paw", (x * size + (px * c - py * s) * k, y * size + (px * s + py * c) * k, 0), (rx * k, ry * k, 0.2), 4)


THINGS = dict(beanie=beanie, straw=straw, bow=bow, tie=tie, bell=bell, clasp=clasp, end=end, knot=knot)
TILES = dict(knit=(knit, 4.0), rib=(rib, 4.0), cable=(cable, 8.0), jersey=(jersey, 7.0), cape=(drape, 8.0), paws=(paws, 8.0))


def run(things, tiles):
    os.makedirs(OUT, exist_ok=True)
    for name, make in things.items():
        if not ONLY or name in ONLY:
            fresh()
            parts, how = make()
            pack(name, parts, **how)
    for name, (draw, size) in tiles.items():
        if not ONLY or name in ONLY:
            tile("tile-" + name, draw, size)


if __name__ == "__main__":
    run(THINGS, TILES)

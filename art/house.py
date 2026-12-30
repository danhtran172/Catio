"""The shapes of the things that `room.py` takes pictures of: four more for every place in the room.
In the axes of the room: x to the right, y up, z towards you, and the floor at 0."""
from kit import *  # noqa: F401,F403
from room import both, col, dyed, mix, rgb

GOLD, CREAM, WHITE, INK, YOLK = 0xE8B84A, 0xFBF1DC, 0xFFFDF6, 0x33261C, 0xF7C948
OAK, WALNUT, ROPE = 0xB98552, 0x8A5A33, 0xE0C79A
sin, cos, pi = math.sin, math.cos, math.pi


# ---- Tools ----

def front(o, at=(0, 0, 0), roll=0.0, by=1.0):
    """What `kit` makes to look forward, looks at you."""
    return put(o, at, [("x", roll), ("y", -pi / 2)], by)


def post(at, r, high, edge=0.6, r2=None, nu=64):
    """Something round that stands: from `at` upwards. `r2`: how wide it is at the top."""
    r2 = r if r2 is None else r2
    p = [(0, 0), (r - edge, 0), (r, edge), (r2, high - edge), (r2 - edge, high), (0, high)]

    def f(u, v):
        # Straight between these, with the corners rounded by more than one step.
        k = v * 30
        prof = []
        for i in range(31):
            t = i / 30
            if t < 0.2:
                prof.append(((r - edge) * t / 0.2, 0))
            elif t < 0.33:
                a = (t - 0.2) / 0.13 * pi / 2
                prof.append((r - edge + edge * sin(a), edge - edge * cos(a)))
            elif t < 0.66:
                q = (t - 0.33) / 0.33
                prof.append((r + (r2 - r) * q, edge + (high - 2 * edge) * q))
            elif t < 0.8:
                a = (t - 0.66) / 0.14 * pi / 2
                prof.append((r2 - edge + edge * cos(a), high - edge + edge * sin(a)))
            else:
                prof.append(((r2 - edge) * (1 - (t - 0.8) / 0.2), high))
        i = min(int(k), 29)
        a, b = prof[i], prof[i + 1]
        q = (a[0] + (b[0] - a[0]) * (k - i), a[1] + (b[1] - a[1]) * (k - i))
        w = u * TAU
        return V(at[0] + cos(w) * q[0], at[1] + q[1], at[2] + sin(w) * q[0])
    return sheet("post", f, nu, 60)


def turned(at, prof, nu=96, nv=80, bump=None, by=1.0):
    return put(lathe("turned", prof, nu, nv, bump), at, None, by)


def cloth(f, nu=160, nv=70, thick=0.8):
    """`f(u, v)`: from left to right, and from the top down."""
    o = sheet("cloth", f, nu, nv, (False, False))
    modify(o, "SOLIDIFY", thickness=thick, offset=0)
    return o


def printed(f, nu, nv, thick, mine, k=1.0, c=WHITE):
    """Cloth with something printed on it before it was hung up: `mine(u, v)` says where it takes your colour."""
    o = sheet("cloth", f, nu, nv, (False, False))
    at = iter([mine(i / nu, j / nv) for _ in range(2) for j in range(nv + 1) for i in range(nu + 1)])
    know = {}
    both(o, c, k, lambda p: know.setdefault((round(p.x, 5), round(p.y, 5), round(p.z, 5)), None) if False else next(at, True))
    modify(o, "SOLIDIFY", thickness=thick, offset=0)
    return o


def five(dx, dy, r):
    """Whether this is on a star, `r` large."""
    return math.hypot(dx, dy) < r * (1 + 0.42 * cos(5 * math.atan2(dx, dy)))


def smaller(make, k, at):
    """All of it, about this place on the floor."""
    def made():
        before = set(bpy.context.scene.objects)
        parts = make()
        for o in [o for o in bpy.context.scene.objects if o not in before]:
            shape(o, lambda p: (p - V(*at)) * k + V(*at))
        return parts
    return made


def plate(outline, thick, at=(0, 0, 0), edge=0.4, turn=None):
    """Cut out of a board: the points of its edge, x and y, and it looks at you."""
    import bmesh
    b = bmesh.new()
    vs = [b.verts.new(tuple(cat(x, y, -thick / 2))) for x, y in outline]
    face = b.faces.new(vs)
    new = bmesh.ops.extrude_face_region(b, geom=[face])
    for v in [v for v in new["geom"] if isinstance(v, bmesh.types.BMVert)]:
        v.co.y -= thick
    bmesh.ops.recalc_face_normals(b, faces=b.faces)
    m = bpy.data.meshes.new("plate")
    b.to_mesh(m)
    b.free()
    o = bpy.data.objects.new("plate", m)
    bpy.context.scene.collection.objects.link(o)
    if edge:
        modify(o, "BEVEL", width=edge, segments=3, limit_method="ANGLE", angle_limit=math.radians(50))
    m.polygons.foreach_set("use_smooth", [False] * len(m.polygons))
    return put(o, at, turn)


def ring(at, r, thick, high=None, look="z", sx=1.0, sy=1.0, sides=16, n=96):
    """A round frame that looks at you, or up."""
    pts = []
    for i in range(n):
        a = i / n * TAU
        x, y = cos(a) * r * sx, sin(a) * r * sy
        pts.append((at[0] + x, at[1] + y, at[2]) if look == "z" else (at[0] + x, at[1], at[2] + y))
    return rope("ring", pts, thick, sides, True)


def disc(at, r, thick, look="z", nu=72, nv=24, sx=1.0, sy=1.0):
    """Flat and round, with enough points on it to paint something."""
    def f(u, v):
        a = u * TAU
        if v < 0.8:
            q, z = r * v / 0.8, thick / 2
        else:
            b = (v - 0.8) / 0.2 * pi / 2
            q, z = r + sin(b) * thick * 0.3 - 0.0, thick / 2 * cos(b) - thick / 2 * sin(b)
        x, y = cos(a) * q * sx, sin(a) * q * sy
        return V(at[0] + x, at[1] + y, at[2] + z) if look == "z" else V(at[0] + x, at[1] + z, at[2] - y)
    return sheet("disc", f, nu, nv)


def pad(at, far, thick, nu=260, nv=70, round_=3.0, bump=None):
    """Something soft that lies flat: `far(a)` is how far its edge is in this direction."""
    def f(u, v):
        a = u * TAU
        r = far(a)
        if v < 0.86:
            q, y = (r - round_) * v / 0.86, thick
        else:
            b = (v - 0.86) / 0.14 * pi / 2
            q, y = r - round_ + round_ * sin(b), thick * cos(b)
        x, z = cos(a) * q, sin(a) * q
        if bump:
            y += bump(x, z, q / r)
        return V(at[0] + x, at[1] + y, at[2] + z)
    return sheet("pad", f, nu, nv)


def around(circles):
    """The edge of some circles that lie over each other, seen from 0, 0."""
    def far(a):
        dx, dz, best = cos(a), sin(a), 0.1
        for x, z, r in circles:
            b = x * dx + z * dz
            q = b * b - (x * x + z * z - r * r)
            if q > 0:
                best = max(best, b + math.sqrt(q))
        return best
    return far


def paw_at(x, y):
    """Less than 0 on the print of a paw that is about two units high."""
    d = math.hypot(x / 0.62, (y + 0.38) / 0.50) - 1
    for tx, ty in ((-0.74, 0.16), (-0.28, 0.58), (0.28, 0.58), (0.74, 0.16)):
        d = min(d, math.hypot((x - tx) / 0.21, (y - ty) / 0.29) - 1)
    return d


def star_pts(r, inner=0.45, n=5, turn=0.0):
    return [((r if i % 2 == 0 else r * inner) * sin(i * pi / n + turn), (r if i % 2 == 0 else r * inner) * cos(i * pi / n + turn)) for i in range(2 * n)]


def heart_pts(r, n=40):
    f = heart(r)
    return [(f(i / n * TAU)[1], f(i / n * TAU)[0]) for i in range(n)]


def oval_pts(rx, ry, n=48, x=0.0, y=0.0):
    return [(x + cos(i / n * TAU) * rx, y + sin(i / n * TAU) * ry) for i in range(n)]


def face(at, k, eye=INK, sleepy=False, cheeks=0xF2A0A0, nose=0xE8837C):
    """Eyes, nose and cheeks of a cat that looks at you, `k` large."""
    x, y, z = at
    for s in (-1, 1):
        if sleepy:
            col(rope("eye", [(x + s * k * (0.42 + 0.17 * cos(a)), y + k * (0.10 - 0.13 * sin(a)), z) for a in np.linspace(0, pi, 12)], k * 0.045, 10), eye)
        else:
            col(orb("eye", (x + s * k * 0.42, y + k * 0.08, z), (k * 0.11, k * 0.15, k * 0.05), 3), eye, 0.6)
            col(orb("shine", (x + s * k * 0.42 - k * 0.03, y + k * 0.14, z + k * 0.045), k * 0.035, 2), WHITE)
        if cheeks:
            col(orb("cheek", (x + s * k * 0.66, y - k * 0.14, z - k * 0.02), (k * 0.14, k * 0.09, k * 0.03), 3), cheeks)
        col(rope("mouth", [(x + s * k * 0.09 * (1 - cos(a)), y - k * 0.12 - k * 0.075 * sin(a), z) for a in np.linspace(0, pi, 10)], k * 0.028, 8), eye)
    col(orb("nose", (x, y - k * 0.08, z + k * 0.02), (k * 0.075, k * 0.055, k * 0.04), 3), nose, 0.3)


# ---- Curtains ----

ROD, SILL = 151.0, 79.0


def folds(x0, x1, top, low, n, deep, z=-67.0, waist=None, flare=0.0):
    """One curtain. `waist(v)` moves it: how much of its width is left, and how far its middle goes."""
    def f(u, v):
        w, m = waist(v) if waist else (1.0, 0.0)
        mid, half = (x0 + x1) / 2 + m, (x1 - x0) / 2 * w * (1 + flare * v)
        a = u * n * TAU
        d = deep * (0.75 + 0.35 * v) * (0.55 + 0.45 * w)
        x = mid + (u * 2 - 1) * half + sin(a * 2) * 0.35
        return V(x, top + (low - top) * v, z + cos(a) * d + 0.5 * sin(a * 0.37 + v * 3))
    return f


def frill(path, wide, n, thick=0.5):
    """A gathered edge along a path of points; it hangs `wide` to the side that `path` gives with each."""
    def f(u, v):
        q = curve(path, u)
        x, y, z, dx, dy = q
        a = u * n * TAU
        scallop = 1 + 0.16 * abs(sin(a / 2))
        return V(x + dx * wide * v * scallop, y + dy * wide * v * scallop, z + sin(a) * 1.3 * (0.25 + v))
    return cloth(f, n * 12, 8, thick)


def lace():
    for s in (-1, 1):
        # Held far up at the side, it hangs open like a dress.
        def waist(v, s=s):
            k = smoothstep(0, 0.52, v) if v < 0.52 else 1 - 0.45 * smoothstep(0.52, 1, v)
            return 1 - 0.60 * k, s * 9.5 * k
        a, b = (-77.5, -33) if s < 0 else (-27, 17.5)
        f = folds(a, b, ROD - 1.5, SILL + 6.5, 7, 1.7, -67.5, waist)
        dyed(cloth(f, 220, 90), lambda p: 1.04)
        # White lace along the inner edge, and at the bottom.
        inner = 1.0 if s < 0 else 0.0
        way = [(*f(inner, v), -s, -0.25) for v in np.linspace(0.02, 1, 14)]
        col(frill(way, 5.0, 15), WHITE, 0.0, "cloth")
        low = [(*f(u, 1.0), 0, -1) for u in np.linspace(0, 1, 14)]
        col(frill([(x, y + 0.6, z + 0.6, dx, dy) for x, y, z, dx, dy in low], 4.4, 8), WHITE, 0.0, "cloth")
        q = f(0.5, 0.5)
        o = col(ring((q.x, q.y, -67.5), 1, 1.1, look="y", sx=10.6, sy=5.4), YOLK, 0.0, "cloth")
        bow((q.x + s * 2, q.y, -61.5), 5.4, YOLK)
    # Across the top in three arcs.
    for i in range(3):
        x0, x1 = -78 + i * 32, -46 + i * 32
        def g(u, v, x0=x0, x1=x1):
            h = sin(u * pi) ** 0.8
            return V(x0 + (x1 - x0) * u, ROD + 1.8 - v * (5.5 + 11.5 * h), -63.6 + 1.0 * cos(v * 3 * TAU) * (0.3 + h) + h * 1.0)
        dyed(cloth(g, 70, 60), 1.16)
        edge = [(*(g(u, 1.0) + V(0, 0.5, 0.5)), 0, -1) for u in np.linspace(0, 1, 12)]
        col(frill(edge, 3.8, 8), WHITE, 0.0, "cloth")


def bow(at, r, c, k=None):
    x, y, z = at
    paint = (lambda o: dyed(o, k)) if k else (lambda o: col(o, c, 0.0, "cloth"))
    for s in (-1, 1):
        def f(u, v, s=s):
            a = u * TAU
            w = sin(pi * min(v * 1.02, 1)) ** 0.6
            return V(x + s * r * v, y + sin(a) * r * 0.52 * (0.25 + 0.75 * v) * w + 0.06 * r * v, z + cos(a) * r * 0.25 * (0.3 + w))
        paint(sheet("bow", f, 40, 24, (True, False), True))
        t = cloth(lambda u, v, s=s: V(x + s * r * (0.12 + 0.62 * v) + (u - 0.5) * r * 0.42 * (0.7 + v * 0.6), y - r * 1.25 * v - (abs(u - 0.5) * -0.5 + 0.0) * r * 0.5 * (v > 0.95), z - 0.2 * r + 0.10 * r * sin(v * 7)), 16, 24, 0.5)
        paint(t)
    paint(orb("knot", (x, y, z + r * 0.10), (r * 0.24, r * 0.27, r * 0.24)))


def beads():
    n = 17
    for i in range(n):
        x = -75.5 + i * (91.0 / (n - 1))
        far = abs(i - (n - 1) / 2) / ((n - 1) / 2)
        low = 118 - 38 * far ** 1.5
        y, k = ROD - 3.0, 0
        col(rope("thread", [(x, ROD, -67), (x, low, -67)], 0.35, 6), 0xF2E3C6)
        while y > low + 3:
            big = (k + i) % 4 == 0
            r = 2.35 if big else 1.75
            y -= r
            o = orb("bead", (x, y, -66.5), (r, r * (1.0 if big else 1.15), r), 3)
            if (k + i) % 4 == 2:
                col(o, WHITE if (k + i) % 8 == 2 else YOLK, 0.5)
            else:
                dyed(o, 1.2 if big else (0.95 if k % 2 else 1.05), 0.5, "gloss")
            y -= r + 0.25
            k += 1
        shape_ = i % 3
        if shape_ == 0:
            col(plate(star_pts(4.4), 2.0, (x, y - 3.6, -66), 0.5), YOLK, 0.4)
        elif shape_ == 1:
            dyed(plate(heart_pts(3.8), 2.0, (x, y - 3.4, -66), 0.5), 1.25, 0.4, "gloss")
        else:
            col(orb("drop", (x, y - 3.2, -66), (2.5, 3.6, 2.5), 3), 0x8FD0D8, 0.5)
    col(block("rail", (-30, ROD, -67), (95, 3.6, 4.6), 1.4), 0xE9CFA0, 0.12, "woodx")


def roman():
    def g(u, v):
        # It is drawn up in folds that lie over each other.
        x = -76 + 92 * u
        y = ROD + 1.5 - 13 * min(v / 0.28, 1)
        z = -66.5
        if v > 0.28:
            k = (v - 0.28) / 0.72 * 3
            i = min(int(k), 2)
            t = k - i
            y = ROD - 11.5 - i * 8.6 - (1 - cos(t * pi)) / 2 * 11.6 + (3.0 * smoothstep(0.86, 1, t) if i < 2 else 0)
            z = -66.5 + max(0.0, sin(t * pi)) ** 0.7 * 7.0 + i * 1.0
        return V(x, y, z + 0.35 * sin(u * 40))
    stripes = lambda p: 1.22 if abs(((p.x + 30) / 15.3) % 1.0 - 0.5) > 0.27 else 0.98
    dyed(cloth(g, 150, 150, 1.0), stripes)
    low = ROD - 11.5 - 2 * 8.6 - 11.6
    col(frill([(x, low + 1.5, -63.4, 0, -1) for x in np.linspace(-76, 16, 14)], 5.0, 24), CREAM, 0.0, "cloth")
    col(block("rail", (-30, ROD + 2.2, -67), (96, 4.2, 5.4), 1.4), 0xE9CFA0, 0.12, "woodx")
    for x in (-60, 0):
        col(rope("cord", [(x, low + 2, -58.5), (x, low - 4, -58.5)], 0.45, 8), YOLK)
        tassel((x, low - 4, -58.5), 1.1)
    bow((-30, low + 1.0, -58.5), 6.4, YOLK)


def tassel(at, k, c=YOLK):
    x, y, z = at
    col(orb("bead", (x, y, z), 1.5 * k, 3), c, 0.3)
    col(turned((x, y - 7.5 * k, z), [(0, 0), (2.1 * k, 0.1), (1.9 * k, 3 * k), (1.1 * k, 6 * k), (0, 7 * k)], 40, 24, lambda a, r, y_, v: (r * (1 + 0.12 * cos(a * 9)), y_)), c, 0.0, "cloth")


def lights_():
    def star_in(u, v):
        # Small stars all over it. In its folds it is much wider than it looks.
        x, y = u * 52.0, v * 72.0
        j = math.floor(y / 12.0)
        x += 6.5 * (j % 2)
        return five((x % 13.0) - 6.5, 6.0 - (y % 12.0), 2.5)
    for s in (-1, 1):
        a, b = (-78, -51) if s < 0 else (-9, 18)
        f = folds(a, b, ROD - 1, SILL, 5, 2.0, -67.5, None, 0.05)
        printed(f, 300, 260, 0.8, lambda u, v: not star_in(u, v))
        col(rope("hem", [tuple(f(u, 0.965) + V(0, 0, 0.7)) for u in np.linspace(0, 1, 70)], 0.8, 8), WHITE, 0.0, "cloth")
    # A chain of small lights, over the rod and down at both sides.
    way = [(-75, 92, -62), (-70, 108, -61.5), (-77, 124, -62), (-70, 140, -62), (-74, ROD + 1, -63), (-60, 143, -62.5), (-45, 139, -62.5), (-31, 147, -62.5), (-30, ROD + 1, -63), (-29, 147, -62.5), (-15, 139, -62.5), (0, 143, -62.5), (14, ROD + 1, -63), (10, 140, -62), (17, 124, -62), (10, 108, -61.5), (15, 92, -62)]
    line = [curve(way, t) for t in np.linspace(0, 1, 160)]
    col(rope("wire", line, 0.38, 8), 0x4F6B52)
    bulbs = []
    for i, c in zip(range(6, 160, 7), [0xFFD66B, 0xFF9D8A, 0x9EE0D0, 0xFFF0B8, 0xC7B4F2] * 6):
        x, y, z = line[i]
        col(post((x, y - 1.6, z), 0.85, 1.8, 0.2, None, 20), 0x4F6B52)
        bulbs.append((x, y - 3.4))
        col(orb("bulb", (x, y - 3.4, z), (1.75, 2.3, 1.75), 3), c, 0.5, "gloss", (0.30, 0.95))
    print("bulbs", [(round(x, 1), round(y * cos(0.33) + 62 * sin(0.33), 1)) for x, y in bulbs])


# ---- Rugs ----

RX, RZ = -20.0, 4.0


def tufted(x, z):
    return 0.16 * sin(x * 2.6 + sin(z * 0.8)) * sin(z * 2.6)


def braid(pts, r, c, k=None):
    """Two strands around each other."""
    n = len(pts)
    for s in (0, pi):
        o = rope("braid", [(x + cos(i * 0.9 + s) * r * 0.45, y + sin(i * 0.9 + s) * r * 0.45, z) for i, (x, y, z) in enumerate(pts)], r * 0.75, 10, True)
        dyed(o, k) if k else col(o, c, 0.0, "cloth")


def rug_fish():
    body = lambda a: 1 / math.sqrt((cos(a) / 37) ** 2 + (sin(a) / 26) ** 2) * (1 + 0.05 * cos(a))
    cx, cz = RX - 8, RZ

    def pattern(p):
        x, z = p.x - cx, (p.z - cz)
        rim = math.hypot(x / 37, z / 26)
        if rim > 0.90:
            return "white"
        if x < -15 - z * z * 0.02:
            return 1.28 if x > -17.2 - z * z * 0.02 else 1.02
        # Scales, each half over the next.
        i = math.floor((x + 15) / 7.5)
        zz = z / 9.0 + (0.5 if i % 2 else 0)
        t = (zz - math.floor(zz) - 0.5) * 2
        u = ((x + 15) / 7.5 - i)
        d = u - math.sqrt(max(0.0, 1 - t * t)) * 0.9
        return 1.32 if abs(d) < 0.13 else (1.10 if d < 0 else 0.92)
    o = pad((cx, 0, cz), body, 2.4, 360, 150, 2.2, lambda x, z, q: tufted(x, z))
    both(o, CREAM, lambda p: pattern(p) if pattern(p) != "white" else 1, lambda p: pattern(p) != "white")
    # The tail and the fins lie under it.
    tail = around([(10, -13, 12), (10, 13, 12), (0, 0, 9), (6, -7, 9), (6, 7, 9)])
    o = pad((cx + 43, 0, cz), tail, 1.8, 260, 80, 2.0, lambda x, z, q: 0.35 * cos(math.atan2(z, x + 14) * 26) * smoothstep(0.1, 0.5, q))
    both(o, CREAM, lambda p: 0.88 + 0.22 * cos(math.atan2(p.z - cz, p.x - cx - 27) * 26), lambda p: math.hypot(p.x - cx - 43, p.z - cz) < tail(math.atan2(p.z - cz, p.x - cx - 43)) - 2.6)
    for s in (-1, 1):
        o = pad((cx + 2, 0, cz + s * 24), around([(4, s * 2, 8), (-4, 0, 7), (9, s * 3, 5)]), 1.5, 160, 40, 1.6, lambda x, z, q: 0.3 * cos(x * 2.4))
        dyed(o, lambda p: 0.86 + 0.16 * cos(p.x * 2.4))
    col(orb("eye", (cx - 23, 2.4, cz - 7), (4.6, 1.0, 4.2), 4), WHITE, 0.0, "cloth")
    col(orb("eye", (cx - 24, 3.0, cz - 6.6), (2.5, 0.9, 2.4), 4), INK, 0.2)
    col(orb("eye", (cx - 24.8, 3.7, cz - 7.6), (0.9, 0.5, 0.8), 3), WHITE)
    col(rope("mouth", [(cx - 33 + 1.0 * t, 2.7, cz + 3.5 + 4.5 * t - 2.2 * t * t) for t in np.linspace(0, 1.6, 14)], 0.55, 8), INK)


def rug_flower():
    for i in range(8):
        a = i / 8 * TAU + pi / 8
        cx, cz = cos(a) * 31, sin(a) * 18.5
        # Lying flat, a round one is as deep as it is wide.
        r = lambda b, a=a: 1 / math.sqrt((cos(b) / 17.5) ** 2 + (sin(b) / 13.5) ** 2)
        o = pad((RX + cx, 0.25 * (i % 2), RZ + cz), r, 2.0, 200, 60, 2.0, lambda x, z, q: tufted(x, z) - 0.5 * math.exp(-((x * sin(a) - z * cos(a)) / 1.3) ** 2) * (q < 0.8))
        both(o, CREAM, lambda p, cx=cx, cz=cz: 1.18 - 0.34 * (1 - smoothstep(18, 46, math.hypot(p.x - RX, (p.z - RZ) * 1.6))), lambda p, cx=cx, cz=cz, r=r: math.hypot(p.x - RX - cx, p.z - RZ - cz) < 0.86 * r(math.atan2(p.z - RZ - cz, p.x - RX - cx)))
    o = pad((RX, 0.6, RZ), lambda b: 1 / math.sqrt((cos(b) / 19) ** 2 + (sin(b) / 12.5) ** 2), 3.0, 260, 90, 3.0, lambda x, z, q: 0.5 * math.sin(math.hypot(x, z * 1.5) * 1.9) + 0.2 * sin(math.atan2(z * 1.5, x) * 40))
    col(o, lambda p: mix(0xE8A92E, 0xFFD968, 0.5 + 0.5 * math.sin(math.hypot(p.x - RX, (p.z - RZ) * 1.5) * 1.9)), 0.0, "cloth")


def rug_cloud():
    ring_ = [(-36, 4, 17), (-20, -10, 19), (4, -14, 21), (26, -7, 19), (40, 6, 15), (20, 13, 17), (-2, 14, 19), (-23, 13, 17), (0, 0, 22)]
    far = around(ring_)
    inner = lambda a: far(a) * 0.90
    o = pad((RX, 0, RZ), far, 2.6, 420, 60, 2.6, lambda x, z, q: 0.5 * tufts(V(x, 0, z), 2.6))
    col(o, WHITE, 0.0, "fluff")
    o = pad((RX, 1.2, RZ), inner, 3.6, 420, 130, 3.4, lambda x, z, q: 1.1 * tufts(V(x, 0, z), 3.0) * (1 - smoothstep(0.93, 1.0, q)))
    dyed(o, lambda p: 1.22, 0.0, "fluff")
    # It sleeps.
    for s in (-1, 1):
        col(rope("eye", [(RX + s * 13 + 5.0 * cos(a), 5.9, RZ + 3.2 * sin(a) + 1) for a in np.linspace(0.15, pi - 0.15, 16)], 0.75, 10), INK)
        col(orb("cheek", (RX + s * 23, 5.2, RZ + 6.5), (4.6, 1.2, 3.1), 4), 0xF7B5B0, 0.0, "cloth")
    for s in (-1, 1):
        col(rope("mouth", [(RX + s * 2.2 + 2.2 * cos(a), 5.9, RZ + 6.4 + 2.2 * sin(a)) for a in np.linspace(0, pi, 12)], 0.6, 8), INK)


def rug_melon():
    # Half a slice, with the rind towards you.
    z0 = RZ - 23
    edge = lambda a: min(58.0 if sin(a) >= -0.02 else 58.0, 3.0 / max(-sin(a), 1e-3) if sin(a) < 0 else 1e9, 1 / math.sqrt((cos(a) / 58) ** 2 + (max(sin(a), 0) / 50) ** 2))
    seeds = [(x, z) for z, xs in ((8, (-40, -24, -8, 8, 24, 40)), (19, (-32, -16, 0, 16, 32)), (30, (-20, -6.5, 6.5, 20))) for x in xs]

    def what(p):
        x, z = p.x - RX, p.z - z0
        r = math.hypot(x / 58, max(z, 0) / 50)
        if r > 0.93:
            return 0x2F7A44 if (math.atan2(z, x) * 11) % 1.0 > 0.42 else 0x4FA35C
        if r > 0.865:
            return 0xA9D98A
        if r > 0.81:
            return 0xF3F6DC
        return None
    o = pad((RX, 0, z0), edge, 2.6, 420, 170, 2.2, lambda x, z, q: tufted(x, z))
    both(o, lambda p: what(p) or 0, lambda p: 1.10 - 0.16 * math.hypot((p.x - RX) / 58, (p.z - z0) / 50) + 0.06 * sin(p.x * 0.9) * sin(p.z * 0.9), lambda p: what(p) is None)
    for x, z in seeds:
        o = put(orb("seed", (0, 0, 0), (1.5, 0.7, 2.6), 3), (RX + x, 2.9, z0 + z), [("y", -x * 0.012)])
        col(o, INK, 0.35, "gloss")
        col(orb("shine", (RX + x - 0.4, 3.5, z0 + z - 0.8), (0.35, 0.2, 0.7), 2), 0x9A8878)


# ---- Wardrobes ----

CX, CZ = -132.0, -64.0
HALF = 37.0


def carcass(low, high, k=1.0, gloss=0.16, stuff="wood", inside=0.62):
    """What stands without its doors."""
    mid, tall = (low + high) / 2, high - low
    dyed(block("back", (CX, mid, CZ - 11.5), (HALF * 2, tall, 3), 0.5), inside, gloss, stuff)
    for s in (-1, 1):
        dyed(block("side", (CX + s * (HALF - 1.4), mid, CZ), (3.4, tall, 26), 0.8), k, gloss, stuff)
    for y in (low, high):
        dyed(block("board", (CX, y, CZ), (HALF * 2, 3.4, 26), 0.8), k, gloss, stuff if stuff != "wood" else "woodx")


def doors(low, high, make, open_, turn=1.72):
    """`make(s, x, w, z)` builds the door on the side `s`: its middle, how wide, and where its front is."""
    zf = CZ + 13.6
    w = HALF - 0.6
    for s in (-1, 1):
        before = set(bpy.context.scene.objects)
        make(s, CX + s * (w / 2 + 0.3), w, zf)
        if open_:
            hinge = V(CX + s * (HALF - 0.4), 0, zf)
            m = Matrix.Rotation(s * turn, 3, "Y")
            for o in [o for o in bpy.context.scene.objects if o not in before]:
                shape(o, lambda p: m @ (p - hinge) + hinge)


def filled(low, high):
    """What a cat has to wear."""
    rail = high - 9
    col(rope("rail", [(CX - 34, rail, CZ), (CX + 34, rail, CZ)], 1.1, 16), 0xD9C08A, 0.5)
    for i, (dx, c) in enumerate(((-22, 0x4F8A5B), (0, 0x3A7CA5), (22, 0x7B5EA7))):
        x, z = CX + dx, CZ + 1
        col(rope("hook", [(x, rail - 5, z), (x, rail - 1, z), (x + 1.6, rail + 1.8, z), (x - 0.4, rail + 2.4, z)], 0.45, 8), 0xD9C08A, 0.5)
        stripes = (lambda p, c=c: WHITE if (p.y / 5.2) % 1 > 0.5 else c) if i == 1 else c
        if i < 2:
            col(cloth(lambda u, v, x=x, z=z: V(x + (u * 2 - 1) * (7.4 + 0.8 * v), rail - 5.5 - 21 * v + 1.6 * (1 - abs(u * 2 - 1)) * (v < 0.03), z + 3.2 * math.sqrt(max(0, 1 - (u * 2 - 1) ** 2)) + 0.4 * sin(u * 25) * v), 60, 60), stripes, 0.0, "cloth")
            for s in (-1, 1):
                col(rope("sleeve", [(x + s * 6.4, rail - 7.5, z + 1), (x + s * 9.0, rail - 13, z + 1.6), (x + s * 9.4, rail - 19, z + 2)], [2.8, 2.5, 2.2], 16), stripes, 0.0, "cloth")
        else:
            col(cloth(lambda u, v, x=x, z=z: V(x + (u * 2 - 1) * (4.6 + 5.2 * v), rail - 5.5 - 27 * v, z + 2 + 1.5 * cos(u * 5 * TAU) * v + 1.6), 90, 40), c, 0.0, "cloth")
            col(orb("clasp", (x, rail - 7.6, z + 4.6), 1.7, 3), YOLK, 0.5)
    b = low + 20
    dyed(block("board", (CX, b, CZ), (69, 2.6, 23), 0.6), 0.95, 0.16, "woodx")
    for dx, c, c2 in ((-21, 0xD9534A, 0xE67A70),):
        col(turned((CX + dx, b + 2, CZ + 3), [(0, 11.5), (4, 11), (7.6, 7), (8.6, 2), (8.6, 0), (0, 0)][::-1], 60, 40, lambda a, r, y, v: (r * (1 + 0.035 * cos(a * 14)), y)), c, 0.0, "cloth")
        col(ring((CX + dx, b + 3, CZ + 3), 8.6, 1.9, look="y"), c2, 0.0, "cloth")
        col(pom((CX + dx, b + 15, CZ + 3), 2.6, 0.3, 4), WHITE)
    col(turned((CX + 3, b + 1.4, CZ + 3), [(0, 0), (11, 0), (11.6, 0.9), (7, 1.8), (6.4, 5), (5, 8), (0, 8.8)], 60, 50, lambda a, r, y, v: (r, y + 0.25 * sin(r * 5))), lambda p: 0xD9534A if 3.0 < p.y - b < 5.4 and math.hypot(p.x - CX - 3, p.z - CZ - 3) < 7.6 else 0xE9C46A, 0.0, "cloth")
    for i, c in enumerate((0xE86A92, WHITE, 0xE86A92)):
        col(block("folded", (CX + 24, b + 2.9 + i * 2.9, CZ + 2), (16, 2.9, 12), 1.3), c, 0.0, "cloth")
    for dx, c, w in ((-17, 0xF2E3C6, 24), (17, YOLK, 20)):
        col(block("box", (CX + dx, low + 6.6, CZ + 2), (w, 10, 17), 0.8), c)
        col(block("lid", (CX + dx, low + 11.6, CZ + 2), (w + 1.2, 2.4, 18), 0.8), c)
    return b


def closet_cat(open_=False):
    low, high = 11.0, 104.0
    mid, tall = (low + high) / 2, high - low
    carcass(low, high)
    dyed(block("top", (CX, 108.4, CZ + 0.6), (81, 6.4, 31), 2.8), 1.08, 0.16, "woodx")
    dyed(block("foot", (CX, 7.6, CZ + 0.4), (76, 5.2, 28), 2.0), 0.92, 0.16, "woodx")
    for sx in (-1, 1):
        # Its ears, and the paws it stands on.
        ear = [(0, 13.5), (2.0, 13.0), (9.5, 0), (-9.5, 0), (-2.0, 13.0)] if False else [(-9.5, 0), (9.5, 0), (sx * 4 + 2.0, 12.6), (sx * 4 + 0.6, 13.8), (sx * 4 - 1.0, 13.2)]
        dyed(plate(ear, 6, (CX + sx * 29, 110.6, CZ - 9), 1.6), 1.0, 0.16, "wood")
        inner = [(x * 0.58, y * 0.60) for x, y in ear]
        col(plate(inner, 1.4, (CX + sx * 29, 111.6, CZ - 5.7), 0.4), 0xF2A9A0, 0.1)
        dyed(orb("paw", (CX + sx * 25, 3.8, CZ + 11), (9.6, 5.2, 8.0)), 1.1, 0.16, "wood")
        for d in (-3.2, 3.2):
            dyed(rope("toe", [(CX + sx * 25 + d, 6.4, CZ + 17.4), (CX + sx * 25 + d, 2.2, CZ + 19.0)], 0.5, 8), 0.45)

    def door(s, x, w, z):
        dyed(block("door", (x, mid, z), (w, tall - 1.2, 2.8), 0.9), 1.02, 0.16, "wood")
        z1 = z + 1.4
        cx = CX - x  # where the middle of the face is, from here
        # Half of a face on each: when they are shut, it looks at you.
        half = [(0.6 * -s * 0 + -s * (w / 2 - 0.2), -14.0)]
        out = [(-s * (w / 2 - 0.2), 15.5)] + [(-s * (w / 2 - 0.2) + s * 31.5 * sin(a), 1 + 18.0 * cos(a) - 0) for a in np.linspace(0.25, pi - 0.12, 24)] + [(-s * (w / 2 - 0.2), -17.0)]
        ear = [(-s * (w / 2 - 0.2) + s * 28.5, 6), (-s * (w / 2 - 0.2) + s * 27.5, 27), (-s * (w / 2 - 0.2) + s * 11.0, 16.0)]
        dyed(plate(out, 2.2, (x, mid + 13, z1 + 0.6), 0.8), 1.42, 0.16, "wood")
        dyed(plate(ear, 2.0, (x, mid + 13, z1 + 0.5), 0.7), 1.42, 0.16, "wood")
        col(plate([(-s * (w / 2 - 0.2) + s * (24.5 + (px - 24.5) * 0.55), 17 + (py - 17) * 0.55) for px, py in ((28.5, 8), (27.5, 27), (13.5, 17.5))], 0.8, (x, mid + 13.4, z1 + 1.6), 0.3), 0xF2A9A0, 0.1)
        ex = x - s * (w / 2) + s * 13.5
        col(orb("eye", (ex, mid + 15.5, z1 + 2.0), (3.4, 4.6, 1.2), 4), INK, 0.7, "gloss")
        col(orb("shine", (ex - 1.1, mid + 17.5, z1 + 3.0), (1.1, 1.3, 0.4), 3), WHITE, 0.0, "paint", (0.2, 0.2))
        col(orb("cheek", (ex + s * 7.5, mid + 8.5, z1 + 1.9), (3.4, 2.0, 0.6), 3), 0xF2A9A0)
        for i in (-1, 0, 1):
            col(rope("whisker", [(ex + s * 8, mid + 9.5 + i * 2.6, z1 + 2.2), (ex + s * 18.5, mid + 9.0 + i * 5.2, z1 + 2.6)], 0.42, 8), INK)
        # Each half of its nose is a knob.
        col(orb("nose", (x - s * (w / 2 - 2.0), mid + 9.8, z1 + 2.6), (2.0, 1.7, 1.9), 4), 0xE8837C, 0.4, "gloss")
        col(rope("mouth", [(x - s * (w / 2 - 0.5) + s * (3.2 - 3.2 * cos(a)), mid + 6.6 - 2.8 * sin(a), z1 + 2.0) for a in np.linspace(0, pi, 14)], 0.55, 8), INK)
        dyed(plate([(-w / 2 + 4, -13), (w / 2 - 4, -13), (w / 2 - 4, 13), (-w / 2 + 4, 13)], 1.2, (x, mid - 28, z1 + 0.3), 0.6), 1.14, 0.16, "wood")
        for o in paw((0, 0, 0), 7.0, 0.9):
            dyed(front(o, (x, mid - 28.5, z1 + 1.0)), 1.7, 0.16, "wood")
    doors(low, high, door, open_)
    if open_:
        filled(low, high)


def closet_rattan(open_=False):
    low, high = 16.0, 106.0
    mid, tall = (low + high) / 2, high - low
    carcass(low, high)
    dyed(block("top", (CX, 109.4, CZ + 0.6), (80, 4.6, 30), 2.2), 1.1, 0.16, "woodx")
    for x, z in ((-1, 9), (1, 9), (-1, -9), (1, -9)):
        dyed(rope("leg", [(CX + x * 30.5, 15.5, CZ + z), (CX + x * 33.5, 1.2, CZ + z + (1.5 if z > 0 else 0))], [2.8, 1.7], 20), 0.85, 0.16, "wood")

    def door(s, x, w, z):
        for y in (low + 3.2, high - 3.4):
            dyed(block("rail", (x, y, z), (w, 6.0, 3.0), 0.9), 1.05, 0.16, "woodx")
        for e in (-1, 1):
            dyed(block("stile", (x + e * (w / 2 - 2.6), mid, z), (5.2, tall - 12.4, 3.0), 0.9), 1.05, 0.16, "wood")
        wx, wy = w - 9.4, tall - 11.5
        cell = 3.0

        def g(u, v):
            # Over and under, in both ways.
            px, py = (u - 0.5) * wx, (v - 0.5) * wy
            i, j = math.floor(px / cell), math.floor(py / cell)
            fx, fy = px / cell - i - 0.5, py / cell - j - 0.5
            k = 1 if (i + j) % 2 else -1
            h = max(0.85 * math.sqrt(max(0, 1 - (fy * 2) ** 2)) + 0.45 * k * cos(fx * pi), 0.85 * math.sqrt(max(0, 1 - (fx * 2) ** 2)) - 0.45 * k * cos(fy * pi))
            return V(x + px, mid + py, z - 0.4 + h * 0.8)
        o = sheet("cane", g, 150, 330, (False, False))
        zz = z - 0.4
        col(o, lambda p: mix(0x9C6B35, 0xF0D49A, (p.z - zz) / 0.95), 0.08, "cloth")
        # An arch of wood over it.
        arch = [(-wx / 2 - 0.5, wy / 2 + 0.5), (-wx / 2 - 0.5, wy / 2 - 9)] + [(-wx / 2 * cos(a), wy / 2 - 9 + 8.0 * sin(a)) for a in np.linspace(0, pi, 24)] + [(wx / 2 + 0.5, wy / 2 - 9), (wx / 2 + 0.5, wy / 2 + 0.5)]
        dyed(plate(arch, 2.2, (x, mid, z + 0.4), 0.5), 1.05, 0.16, "woodx")
        kx = x - s * (w / 2 - 2.6)
        col(ring((kx, mid - 3.4, z + 2.6), 2.6, 0.55, n=40), 0xB5763C, 0.3)
        col(orb("knob", (kx, mid - 0.6, z + 2.2), 1.3, 3), GOLD, 0.5, "gloss")
    doors(low, high, door, open_)
    if open_:
        filled(low, high)


def closet_locker(open_=False):
    low, high = 9.0, 106.0
    mid, tall = (low + high) / 2, high - low
    carcass(low, high, 1.0, 0.4, "gloss", 0.55)
    dyed(block("top", (CX, 109.2, CZ + 0.4), (77, 4.6, 29), 1.8), 1.12, 0.4, "gloss")
    for x in (-1, 1):
        col(post((CX + x * 31, 0, CZ + 9), 2.6, 8, 0.6), 0x4B4F58, 0.4, "gloss")
        col(post((CX + x * 31, 0, CZ - 8), 2.6, 8, 0.6), 0x4B4F58, 0.4, "gloss")

    def door(s, x, w, z):
        dyed(block("door", (x, mid, z), (w - 0.6, tall - 1.6, 3.0), 1.3), 1.04, 0.4, "gloss")
        # A pressed edge.
        r = [(x + a * (w / 2 - 3.4), mid + b * (tall / 2 - 4.6), z + 1.5) for a, b in ((-1, -1), (1, -1), (1, 1), (-1, 1))]
        pts = [tuple(V(*r[i]) + (V(*r[(i + 1) % 4]) - V(*r[i])) * t) for i in range(4) for t in np.linspace(0, 1, 12, False)]
        dyed(rope("edge", pts, 0.55, 8, True), 1.10, 0.4, "gloss")
        for y0 in (mid + 25, mid - 38):
            for i in range(4):
                y = y0 + i * 4.0
                o = block("slot", (0, 0, 0), (w - 15, 2.5, 1.6), 0.7)
                dyed(put(o, (x, y, z + 1.9), [("x", 0.55)]), 1.18, 0.4, "gloss")
                col(block("dark", (x, y - 1.7, z + 1.36), (w - 15.5, 0.9, 0.6), 0.1), 0x2B2320)
        col(block("plate", (x, mid + 16, z + 1.7), (13, 6.6, 1.0), 0.4), 0xC9CDD2, 0.5, "gloss")
        col(block("card", (x, mid + 16, z + 2.25), (10.6, 4.2, 0.3), 0.1), CREAM)
        for o in paw((0, 0, 0), 1.7, 0.4):
            col(front(o, (x, mid + 16, z + 2.4)), INK)
        hx = x - s * (w / 2 - 5.6)
        col(block("lock", (hx, mid - 1, z + 1.9), (5.2, 14, 1.4), 0.7), 0xC9CDD2, 0.5, "gloss")
        col(rope("grip", [(hx, mid + 3.8, z + 2.2), (hx, mid + 3.4, z + 4.6), (hx, mid - 3.4, z + 4.6), (hx, mid - 3.8, z + 2.2)], 0.9, 14), 0xE8EBEE, 0.5, "gloss")
        # Stickers.
        if s < 0:
            col(plate([(px, py) for px, py in star_pts(6.2, 0.5, 5, 0.15)], 0.7, (x - 2, mid - 3.5, z + 1.8), 0.2), YOLK, 0.3)
            face((x - 2, mid - 3.8, z + 2.3), 3.6, cheeks=0xF2A0A0)
        else:
            col(plate(oval_pts(6.0, 6.0), 0.7, (x + 2, mid - 3.5, z + 1.8), 0.2), WHITE, 0.3)
            col(plate(heart_pts(4.0), 0.5, (x + 2, mid - 3.6, z + 2.3), 0.15), 0xE86A72, 0.3)
    doors(low, high, door, open_)
    if open_:
        filled(low, high)


def closet_royal(open_=False):
    low, high = 12.0, 103.0
    mid, tall = (low + high) / 2, high - low
    carcass(low, high, 1.25)
    for y, w, d, h, k in ((105.2, 78, 28.6, 3.0, 1.22), (108.0, 82, 31.0, 3.4, 1.35), (110.8, 79, 29.0, 2.4, 1.25)):
        dyed(block("cornice", (CX, y, CZ + 0.4), (w, h, d), 1.2), k, 0.3, "woodx")
    col(block("line", (CX, 106.4, CZ + 15.2), (79, 1.0, 1.4), 0.4), GOLD, 0.6, "gloss")
    dyed(block("plinth", (CX, 9.4, CZ + 0.4), (78, 5.4, 28.4), 1.3), 1.22, 0.3, "woodx")
    col(block("line", (CX, 11.8, CZ + 14.4), (77, 0.9, 1.2), 0.3), GOLD, 0.6, "gloss")
    for x in (-1, 1):
        for z in (-9, 10):
            col(turned((CX + x * 31, 0, CZ + z), [(0, 0), (2.0, 0.1), (3.8, 1.6), (4.2, 3.4), (3.2, 5.6), (2.6, 7.2), (0, 7.4)], 50, 40), GOLD, 0.6, "gloss")

    def door(s, x, w, z):
        dyed(block("door", (x, mid, z), (w, tall - 1.2, 2.8), 0.9), 1.32, 0.3, "wood")
        z1 = z + 1.5
        a, b = w / 2 - 5.2, tall / 2 - 6
        # A long frame, arched at the top.
        way = [(-a, -b), (0, -b), (a, -b), (a, b - 11)] + [(a * cos(t), b - 11 + 9 * sin(t)) for t in np.linspace(0.2, pi - 0.2, 14)] + [(-a, b - 11)]
        out = []
        for i in range(len(way)):
            p, q = way[i], way[(i + 1) % len(way)]
            m = max(2, int(math.hypot(q[0] - p[0], q[1] - p[1]) / 1.2))
            out += [(x + p[0] + (q[0] - p[0]) * j / m, mid + p[1] + (q[1] - p[1]) * j / m, z1) for j in range(m)]
        col(rope("gold", out, 0.95, 12, True), GOLD, 0.6, "gloss")
        inner = [(px * 0.93, (py + 2) * 0.955 - 2) for px, py in way]
        dyed(plate(inner, 1.4, (x, mid, z + 1.1), 0.5), 1.12, 0.3, "wood")
        # An oval with a crowned cat, and leaves above and below.
        col(ring((x, mid + 8, z1 + 0.9), 1, 0.8, sx=9.4, sy=12.0), GOLD, 0.6, "gloss")
        dyed(disc((x, mid + 8, z1 + 0.5), 1, 0.8, sx=9.2, sy=11.8), 1.6, 0.2)
        head = plate([(-5.6, -1.6), (-6.4, 6.6), (-2.6, 3.4), (2.6, 3.4), (6.4, 6.6), (5.6, -1.6), (3.8, -4.6), (0, -5.6), (-3.8, -4.6)], 1.4, (x, mid + 4.4, z1 + 1.5), 0.6)
        col(head, GOLD, 0.6, "gloss")
        for sx in (-1, 1):
            col(orb("eye", (x + sx * 2.3, mid + 4.8, z1 + 2.3), (0.75, 1.0, 0.4), 2), 0x6B4712)
        col(orb("nose", (x, mid + 2.8, z1 + 2.3), (0.7, 0.5, 0.4), 2), 0x6B4712)
        col(plate([(-3.0, 0), (-3.8, 4.4), (-1.5, 2.4), (0, 5.4), (1.5, 2.4), (3.8, 4.4), (3.0, 0)], 1.2, (x, mid + 11.6, z1 + 1.4), 0.3), GOLD, 0.6, "gloss")
        for sy in (-1, 1):
            for lean, long in ((-1.05, 6.5), (-0.55, 9.0), (0, 11.5), (0.55, 9.0), (1.05, 6.5)):
                o = turned((0, 0, 0), [(0, 0), (0.7, 0.4), (1.5, long * 0.62), (0.9, long * 0.9), (0, long)], 20, 24)
                col(put(o, (x, mid + 8 + sy * 13.0, z1 + 0.5), [("z", -lean if sy > 0 else pi + lean)]), GOLD, 0.6, "gloss")
            col(orb("curl", (x, mid + 8 + sy * 13.4, z1 + 0.9), (1.9, 1.9, 1.3), 3), GOLD, 0.6, "gloss")
        kx = x - s * (w / 2 - 2.7)
        col(ring((kx, mid - 5.0, z + 2.8), 2.2, 0.55, n=40), GOLD, 0.6, "gloss")
        col(orb("knob", (kx, mid - 2.6, z + 2.6), 1.6, 3), GOLD, 0.6, "gloss")
    doors(low, high, door, open_)
    if open_:
        filled(low, high)


# ---- For climbing ----

TZ = -6.0


def sisal(x, z, y0, y1, r):
    """A post with a cord round and round it."""
    n = int((y1 - y0) / 1.9)
    pts = [(x + cos(t * TAU) * r, y0 + 1 + t * 1.9, z + sin(t * TAU) * r) for t in np.linspace(0, n - 0.4, n * 22)]
    col(post((x, y0, z), r, y1 - y0, 0.3), 0xB9975E)
    col(rope("cord", pts, 1.02, 8), lambda p: mix(0xCBAA74, 0xEAD3A6, 0.5 + 0.5 * sin(math.atan2(p.z - z, p.x - x) * 5 + p.y * 9)), 0.0, "cloth")


def tree_mushroom():
    # Moss, with small ones and flowers on it.
    far = around([(-22, 0, 20), (0, -3, 24), (20, 0, 21), (0, 8, 20)])
    o = pad((134, 0, TZ), far, 5.0, 220, 60, 4.0, lambda x, z, q: 1.2 * tufts(V(x, 0, z), 3.4) + 1.0 * (1 - q * q))
    col(o, lambda p: mix(0x4F8A4A, 0x8CC26A, (p.y - 3) / 4.5), 0.0, "fluff")

    def one(x, z, top, r, stem):
        def bump(a, q, y, v):
            return q * (1 + 0.03 * sin(a * 5) * (v < 0.7)), y
        col(turned((x, 3, z), [(0, 0), (stem * 1.45, 0.2), (stem * 1.25, 4), (stem, top * 0.35), (stem * 1.02, top * 0.62), (stem * 1.25, top - 11), (0, top - 11)], 72, 60, bump), CREAM, 0.0, "cloth")
        # Below the hat it has folds.
        col(turned((x, top - 11, z), [(0, 2), (stem, 1.2), (r * 0.6, 0.4), (r * 0.93, 1.4), (r * 0.95, 2.6), (0, 3)], 180, 40, lambda a, q, y, v: (q, y + 0.5 * cos(a * 44) * (v < 0.6))), 0xF3E2C4, 0.0, "cloth")
        # A hat that is almost flat above, so that one can sit there.
        cap = [(0, 0), (r * 0.86, -0.6), (r, 1.4), (r * 1.0, 4.0), (r * 0.90, 7.6), (r * 0.62, 9.8), (r * 0.3, 10.6), (0, 10.7)]
        dyed(turned((x, top - 10.6, z), cap, 120, 80), 1.0, 0.1)
        prof = lambda t: curve(cap, t)
        for a, t, q in ((1.6, 0.60, 3.3), (0.6, 0.55, 2.2), (2.5, 0.54, 2.6), (1.15, 0.78, 2.0), (2.1, 0.80, 2.4), (0.05, 0.60, 2.6), (3.1, 0.62, 2.4), (0.6, 0.82, 1.7), (1.95, 0.50, 1.6), (4.4, 0.8, 2.4), (5.3, 0.78, 2.2)):
            far_, y = prof(t)
            n = V(cos(a) * (0.35 if t > 0.7 else 1.0), 1.0 if t > 0.7 else 0.35, sin(a) * (0.35 if t > 0.7 else 1.0)).normalized()
            q *= r / 21
            o = orb("spot", (0, 0, 0), (q, q * 0.34, q), 4)
            m = V(0, 1, 0).rotation_difference(n).to_matrix()
            col(shape(o, lambda p: m @ p + V(x + cos(a) * far_, top - 10.4 + y, z + sin(a) * far_) + n * 0.15), WHITE, 0.0, "cloth")
    one(112, TZ + 4, 31, 17.5, 5.6)
    one(150, TZ - 2, 73, 22.5, 7.0)
    sisal(150, TZ - 2, 14, 46, 7.4)
    for x, z, h in ((131, TZ + 15, 11), (126, TZ + 19, 7)):
        col(post((x, 3, z), 1.4, h - 3, 0.4, None, 24), CREAM)
        dyed(turned((x, h, z), [(0, -0.4), (3.6, 0), (3.4, 1.8), (1.8, 3.6), (0, 4.2)], 40, 30), 1.0, 0.1)
        for dx in (-1.4, 1.2):
            col(orb("spot", (x + dx, h + 2.6, z + 2.0), 0.7, 2), WHITE)
    for x, z, c in ((99, TZ + 12, WHITE), (170, TZ + 14, 0xF7B5C0), (121, TZ + 20, YOLK), (164, TZ + 19, WHITE)):
        daisy((x, 6.6, z), 2.3, c)


def daisy(at, r, c, n=6, core=YOLK):
    for i in range(n):
        a = i / n * TAU
        col(orb("petal", (at[0] + cos(a) * r * 0.72, at[1], at[2] + sin(a) * r * 0.60), (r * 0.46, r * 0.22, r * 0.40), 2), c)
    col(orb("core", (at[0], at[1] + r * 0.12, at[2]), (r * 0.36, r * 0.26, r * 0.34), 2), core if c != core else 0xE08A2E)


def tree_sakura():
    col(turned((136, 0, TZ), [(0, 0), (23, 0.2), (26, 2), (27, 6), (25.5, 9), (23.5, 9), (22.5, 7.0), (0, 7.0)], 90, 60), 0x6F8FA6, 0.35, "gloss")
    o = pad((136, 5.5, TZ), lambda a: 23.0, 2.4, 160, 40, 2.0, lambda x, z, q: 1.0 * tufts(V(x, 0, z), 3.0))
    col(o, lambda p: mix(0x4F8A4A, 0x93C66E, (p.y - 7.0) / 2.6), 0.0, "fluff")
    bark = lambda p: mix(0x5E3E2A, 0x9A6B48, 0.5 + 0.5 * sin(p.y * 0.9 + sin(p.x * 1.7) * 2))
    way = [(133, 6, TZ), (131, 20, TZ), (135, 34, TZ), (143, 46, TZ), (147, 60, TZ), (148, 68, TZ)]
    line = [curve(way, t) for t in np.linspace(0, 1, 60)]
    col(rope("trunk", line, [8.6 * (1 - 0.45 * t) + 3.0 * math.exp(-t * 14) for t in np.linspace(0, 1, 60)], 30), bark, 0.0, "cloth")
    way = [(133, 25, TZ), (125, 31, TZ + 2), (114, 34, TZ + 3)]
    col(rope("branch", [curve(way, t) for t in np.linspace(0, 1, 30)], [4.6 - 1.8 * t for t in np.linspace(0, 1, 30)], 24), bark, 0.0, "cloth")
    sisal(133.6, TZ, 11, 24, 8.6)
    # A slice of wood to sit on.
    rings = lambda p: mix(0xE8C48E, 0xC4935A, 0.5 + 0.5 * sin(math.hypot(p.x - 111.5, p.z - TZ - 3) * 2.4)) if math.hypot(p.x - 111.5, p.z - TZ - 3) < 15.2 and p.y > 37.5 else 0x7A5238
    col(turned((111.5, 34.6, TZ + 3), [(0, 0), (15.6, 0), (16.6, 1.0), (16.6, 3.6), (15.4, 4.4), (0, 4.4)], 90, 130, lambda a, r, y, v: (r * (1 + 0.012 * sin(a * 7)), y)), rings, 0.08)
    # Blossoms, flat above.
    noise.seed_set(5)
    puffs = [(148, 70, TZ - 2, 21, 9.5, 17), (133, 66, TZ + 3, 12, 8.5, 11), (163, 67, TZ + 2, 12, 8.5, 11), (148, 64, TZ + 11, 14, 8.0, 9)]
    for x, y, z, rx, ry, rz in puffs:
        o = orb("puff", (x, y, z), (rx, ry, rz), 5)
        fluff(o, 1.4, 4.2)
        dyed(o, lambda p: 0.72 + 0.34 * smoothstep(58, 78, p.y), 0.0, "felt")
    seen = []
    for x, y, z, rx, ry, rz in puffs:
        for s in SEEDS:
            if s.z < -0.25 or noise.random() < 0.42:
                continue
            p = V(x + s.x * rx, y + s.y * ry, z + s.z * rz)
            if any(((p.x - a) / (b - 0.4)) ** 2 + ((p.y - c) / (d - 0.4)) ** 2 + ((p.z - e) / (f - 0.4)) ** 2 < 1 for a, c, e, b, d, f in puffs) or any((p - q).length < 4.6 for q in seen):
                continue
            seen.append(p)
            n = V(s.x / rx, s.y / ry, s.z / rz).normalized()
            blossom(p, n, 2.9 + 0.9 * noise.random(), noise.random() * TAU)
    for x, y, z in ((116, 9.8, TZ + 9), (150, 9.6, TZ + 13), (139, 9.8, TZ + 17), (125, 9.7, TZ + 15)):
        blossom(V(x, y, z), V(0, 1, 0.2).normalized(), 2.0, x)
    for x, y, z in ((121, 36.5, TZ + 8), (123, 34, TZ + 9.5)):
        blossom(V(x, y, z), V(0.2, 0.5, 1).normalized(), 2.4, x)


def blossom(p, n, r, a0):
    m = V(0, 1, 0).rotation_difference(n).to_matrix()
    for i in range(5):
        a = a0 + i / 5 * TAU
        o = orb("petal", (0, 0, 0), (r * 0.50, r * 0.16, r * 0.40), 2)
        c = Matrix.Rotation(-a, 3, "Y")
        dyed(shape(o, lambda q: m @ (c @ (V(q.x + r * 0.55, q.y + 0.18 * (q.x + r * 0.55), q.z))) + p), lambda q: 1.92, 0.0)
    col(orb("core", tuple(p + n * r * 0.12), r * 0.20, 2), 0xE0703A)


def tree_castle():
    z = TZ
    col(block("moat", (136, 2, z), (80, 4, 46), 1.8), lambda p: 0x7FB565, 0.0, "fluff")

    def tower(x, r, h, n):
        def stones(a, q, y, v):
            row = math.floor(y / 6.0)
            fy = abs(y / 6.0 - row - 0.5) * 2
            fa = abs(((a / TAU * n + 0.5 * (row % 2)) % 1.0) - 0.5) * 2
            deep = max(smoothstep(0.80, 0.97, fy), smoothstep(0.90, 0.985, fa))
            return q - 0.55 * deep * (0.05 < v < 0.93), y
        tone_ = lambda p: 1.0 + 0.16 * noise.cell(V(math.floor((math.atan2(p.z - z, p.x - x) / TAU * n + 0.5 * (math.floor((p.y - 3) / 6.0) % 2)) % n), math.floor((p.y - 3) / 6.0), x))
        dyed(grid("tower", lambda u, v: cat(*(lambda q: V(x + cos(u * TAU) * q[0], 3 + q[1], z + sin(u * TAU) * q[0]))(stones(u * TAU, r, v * (h - 7), v))), 260, 200), tone_, 0.02, "paint")
        # A wider crown with notches, and the floor one sits on.
        dyed(turned((x, h - 6, z), [(0, 0), (r, 0), (r + 2.4, 2.0), (r + 2.4, 4.6), (r + 0.6, 5.4), (0, 5.4)], 90, 50), 1.22, 0.02, "paint")
        col(disc((x, h - 0.4, z), r + 0.4, 0.8, "y"), lambda p: mix(0xD9A76C, 0xB98552, (p.x * 0.23) % 1.0 > 0.92), 0.05, "woodz")
        m = max(8, int(r * 0.62))
        for i in range(m):
            a = (i + 0.5) / m * TAU
            if sin(a) > 0.2 and False:
                continue
            o = block("merlon", (0, 0, 0), (3.0, 4.8, TAU * (r + 1) / m * 0.56), 0.7)
            dyed(put(o, (x + cos(a) * (r + 0.9), h + 1.2, z + sin(a) * (r + 0.9)), [("y", -a)]), 1.22, 0.02, "paint")
    tower(112, 14.0, 38, 16)
    tower(150, 18.0, 70, 20)
    # A gate, with a small one beside it, windows and ivy.
    zf = z + 18.0
    arch = [(-6.5, 0), (6.5, 0), (6.5, 11)] + [(6.5 * cos(a), 11 + 6.5 * sin(a)) for a in np.linspace(0.15, pi - 0.15, 16)] + [(-6.5, 11)]
    col(plate([(x * 1.32, y * 1.12) for x, y in arch], 3.0, (150, 3.4, zf - 0.8), 0.7), 0xE9DCC3)
    col(plate(arch, 2.0, (150, 3.4, zf + 0.6), 0.4), 0x9A6438, 0.1, "wood")
    for dx in (-3.2, 0, 3.2):
        col(block("gap", (150 + dx, 12, zf + 1.6), (0.5, 15, 0.4), 0.1), 0x4A2E1C)
    for y in (7.5, 15):
        col(block("iron", (150, y, zf + 1.8), (11.6, 1.2, 0.6), 0.2), 0x3D3A40, 0.3)
    col(ring((153.4, 11.2, zf + 2.4), 1.3, 0.35, n=24), GOLD, 0.6, "gloss")
    for x, y, r in ((150, 46, 18), (112, 23, 14)):
        zz = z + math.sqrt(max(r * r - (x - (150 if x > 125 else 112)) ** 2, 1)) if x not in (150, 112) else z + r
        w = [(-2.6, -4), (2.6, -4), (2.6, 2)] + [(2.6 * cos(a), 2 + 2.6 * sin(a)) for a in np.linspace(0.2, pi - 0.2, 12)] + [(-2.6, 2)]
        col(plate([(p * 1.45, q * 1.28) for p, q in w], 2.2, (x, y, zz - 0.3), 0.5), 0xE9DCC3)
        col(plate(w, 1.4, (x, y, zz + 0.7), 0.2), 0xFFD98A, 0.2, "paint", (0.12, 0.9))
        col(block("bar", (x, y + 0.2, zz + 1.6), (0.6, 9.4, 0.4), 0.1), 0x6B4A33)
    for i in range(26):
        t = i / 25
        a = 2.35 + 0.35 * sin(t * 7)
        p = (112 + cos(a) * 14.4, 5 + t * 24, z + sin(a) * 14.4)
        o = put(leaf(3.2, 1.5, 0.2, 3, 0.3), p, [("x", (i % 3 - 1) * 0.9 + 0.3), ("y", -a)])
        col(o, 0x5B9A56 if i % 2 else 0x79B765, 0.1)
    # The flag.
    col(rope("pole", [(150, 68, z - 13), (150, 92, z - 13)], 0.7, 12), WALNUT)
    col(orb("tip", (150, 92.6, z - 13), 1.5, 3), GOLD, 0.6, "gloss")
    f = cloth(lambda u, v: V(150.6 + 15 * u, 91 - 9.5 * v * (1 - 0.0 * u) + (abs(v - 0.5) * 2 - 1) * -0.0, z - 13 + 1.6 * sin(u * 6)), 60, 30, 0.6)
    shape(f, lambda p: V(p.x - (3.6 * (1 - abs((p.y - 86.2) / 4.8)) if p.x > 162 else 0), p.y, p.z))
    dyed(f, 1.3)
    return {"flag": [f]}


def tree_cake():
    z = TZ
    col(turned((136, 0, z), [(0, 0), (30, 0), (24, 1.2), (24, 2.2), (39, 3.0), (40, 4.0), (39, 4.8), (0, 4.8)], 110, 60), WHITE, 0.5, "gloss")

    def tier(x, zz, r, y0, y1, drips, seed):
        noise.seed_set(seed)
        dyed(turned((x, y0, zz), [(0, 0), (r - 0.6, 0), (r, 0.8), (r, y1 - y0 - 2.4), (r - 2.4, y1 - y0), (0, y1 - y0)], 110, 60), lambda p: 1.0 if ((p.y - y0) / (y1 - y0)) % 1.0 < 0.42 or ((p.y - y0) / (y1 - y0)) > 0.54 else 1.45, 0.05, "cloth")
        long = [0.35 + 0.65 * noise.random() for _ in range(drips)]

        def icing(u, v):
            a = u * TAU
            k = u * drips
            i = int(k) % drips
            t = (k - int(k) - 0.5) * 2
            deep = 1.5 + (y1 - y0) * 0.42 * long[i] * max(0.0, 1 - abs(t) ** 2.2) ** 0.7
            if v < 0.45:
                q, y = (r - 1.2) * v / 0.45, y1 + 0.9
            elif v < 0.6:
                b = (v - 0.45) / 0.15 * pi / 2
                q, y = r - 1.2 + 2.4 * sin(b), y1 - 1.5 + 2.4 * cos(b)
            else:
                w = (v - 0.6) / 0.4
                q, y = r + 1.2 - 1.3 * smoothstep(0.75, 1.0, w) + 0.35 * sin(w * pi), y1 - 1.5 - deep * w
            return V(x + cos(a) * q, y, zz + sin(a) * q)
        col(sheet("icing", icing, 300, 70), CREAM, 0.35, "gloss")
        # A string of cream at its foot.
        n = int(r * 1.25)
        for i in range(n):
            a = i / n * TAU
            if sin(a) > -0.4:
                col(turned((x + cos(a) * (r + 1.0), y0 - 0.4, zz + sin(a) * (r + 1.0)), [(0, 0), (2.3, 0.2), (2.5, 1.4), (1.5, 2.8), (0.5, 4.0), (0, 4.4)], 30, 24, lambda b, q, y, v: (q * (1 + 0.13 * cos(b * 6 + y * 1.3)), y)), WHITE, 0.15)
    tier(136, z, 35, 4.8, 30, 17, 3)
    tier(148, z - 4, 22, 31, 58, 12, 8)

    def berry(x, y, zz, r):
        o = col(turned((x, y, zz), [(0, 0), (r * 0.75, 0.1 * r), (r, 0.6 * r), (r * 0.72, 1.4 * r), (0, 2.1 * r)], 40, 30), 0xE0404A, 0.45, "gloss")
        for i in range(14):
            a, t = i * 2.4, 0.3 + 0.045 * i
            q = r * (1.0 - 0.45 * t)
            col(orb("seed", (x + cos(a) * q * 0.98, y + r * 2.0 * t, zz + sin(a) * q * 0.98), 0.28, 1), YOLK)
    for x, zz in ((106, z + 6), (112, z + 17), (122, z + 24), (105, z - 8)):
        berry(x, 30.8, zz, 3.5)
    for x, zz in ((130, z + 1), (168, z - 2)):
        berry(x, 58.8, zz, 3.4)
    for i in range(34):
        a, q = i * 2.4, 6 + (i * 7) % 25
        x, zz = 136 + cos(a) * q, z + sin(a) * q
        if math.hypot(x - 148, zz - z + 4) > 24:
            col(put(orb("sprinkle", (0, 0, 0), (1.5, 0.4, 0.4), 2), (x, 31.2, zz), [("y", a * 3)]), [0xF28AA0, 0x6FC1C9, YOLK, 0x9A7BD0][i % 4])
    for i, (x, c) in enumerate(((141, 0x6FC1C9), (150, 0xF28AA0), (159, 0x9A7BD0))):
        zz = z - 17 + (i == 1) * -2
        o = col(post((x, 57, zz), 1.5, 15, 0.4, None, 28), lambda p, c=c: WHITE if ((p.y * 0.24 + math.atan2(p.z - zz, p.x - x) / TAU) % 1.0) > 0.55 else c, 0.2)
        col(rope("wick", [(x, 71, zz), (x + 0.2, 73.6, zz)], 0.25, 6), INK)
    return {"flame": [flame((x, 73, z - 17 + (i == 1) * -2), 1.5) for i, x in enumerate((141, 150, 159))]}


def flame(at, r):
    o = turned(at, [(0, 0), (r * 0.8, 0.5 * r), (r, 1.3 * r), (r * 0.6, 2.6 * r), (r * 0.15, 4.0 * r), (0, 4.4 * r)], 30, 30)
    y = at[1]
    return col(o, lambda p: mix(0xFFF6C8, 0xFF9A2E, (p.y - y) / (4.4 * r)), 0.0, "gloss", (0.9, 1.3))


# ---- On the wall ----

PX, PY, PZ = -132.0, 146.0, -78.0


def frame(w, h, thick=3.2, k=1.0, stuff=("woodx", "wood"), gloss=0.16):
    """A frame of wood around something `w` by `h`."""
    for s in (-1, 1):
        dyed(block("frame", (PX, PY + s * (h / 2 + thick / 2 - 0.4), PZ + 0.8), (w + thick * 2, thick, 4.0), 1.1), k, gloss, stuff[0])
        dyed(block("frame", (PX + s * (w / 2 + thick / 2 - 0.4), PY, PZ + 0.8), (thick, h + thick * 1.2, 4.0), 1.1), k * 0.97, gloss, stuff[1])


def picture_moon():
    w, h = 42.0, 27.0

    def sky(p):
        x, y = p.x - PX, p.y - PY
        c = mix(0x33457E, 0x141C44, (y + h / 2) / h)
        hill = -9.0 + 2.2 * sin(x * 0.16 + 1)
        if y < hill:
            return 0x0E1430
        for sx, sy, r in ((-14, 8, 0.9), (-17, -1, 0.7), (-7, 10.5, 0.6), (12, 9.5, 0.9), (17, 2, 0.7), (15.5, -4, 0.5), (-10.5, -5, 0.6), (8.5, -6, 0.5)):
            d = math.hypot(x - sx, y - sy)
            if d < r * 1.3:
                return 0xFFF2C4
        return c
    o = sheet("sky", lambda u, v: V(PX + (u - 0.5) * w, PY + (v - 0.5) * h, PZ + 0.4), 170, 110, (False, False))
    col(o, sky, 0.05, "gloss", (0.10, 0.35))
    # The moon in relief, and a cat that looks at it.
    a0, a1 = pi * 0.30, pi * 1.70
    outer = [(8.4 * cos(a), 8.4 * sin(a)) for a in np.linspace(a0, a1, 40)]
    ex, ey = 8.4 * cos(a0), 8.4 * sin(a0)
    th, rr = math.atan2(ey, ex - 4.2), math.hypot(ey, ex - 4.2)
    inner = [(4.2 + rr * cos(a), rr * sin(a)) for a in np.linspace(TAU - th, th, 36)[1:-1]]
    col(put(plate(outer + inner, 1.8, (0, 0, 0), 0.5), (PX + 2, PY + 1.6, PZ + 1.4), [("z", 0.35)]), 0xFFE08A, 0.1, "gloss", (0.15, 0.75))
    cat_ = [(-4.4, -5), (4.2, -5), (4.4, -2), (2.8, 2.4), (3.2, 4.4), (3.4, 8.2), (1.4, 6.8), (-0.8, 6.8), (-2.6, 8.4), (-2.6, 4.4), (-2.4, 2.4), (-4.2, -1)]
    col(plate([(x * 0.62, y * 0.62) for x, y in cat_], 1.4, (PX - 11, PY - 6.4, PZ + 1.4), 0.4), 0x0B0F26)
    col(rope("tail", [(PX - 9, PY - 9, PZ + 1.8), (PX - 5.5, PY - 9.4, PZ + 1.8), (PX - 4.4, PY - 7, PZ + 1.8)], 0.7, 8), 0x0B0F26)
    frame(w, h)


def picture_portrait():
    # An oval frame with beads around it.
    k = 1.32
    col(disc((PX, PY, PZ), 13.6, 1.4, sx=1.0, sy=k), lambda p: mix(0x5FA39A, 0x2F6A6B, math.hypot(p.x - PX, (p.y - PY - 5) / k) / 15), 0.05, "cloth")
    dyed(ring((PX, PY, PZ + 0.8), 14.6, 2.5, sy=1.0 + 3.6 / 14.6 * 1.0), 1.0, 0.3, "wood")
    col(ring((PX, PY, PZ + 2.2), 12.9, 0.6, sy=1.27), GOLD, 0.6, "gloss")
    for i in range(36):
        a = i / 36 * TAU
        col(orb("bead", (PX + cos(a) * 14.9, PY + sin(a) * 18.5, PZ + 3.1), 0.85, 2), GOLD, 0.6, "gloss")
    bow((PX, PY + 20.4, PZ + 2.4), 5.0, GOLD)
    y = PY - 1.0
    # The lady herself.
    fur, light = 0xF0A35A, 0xFFF3DF
    col(orb("body", (PX, y - 13.5, PZ + 1.4), (9.6, 7.0, 2.4)), lambda p: light if abs(p.x - PX) < 4.2 else fur)
    for s in (-1, 1):
        ear = [(-3.6, 0), (3.6, 0), (s * 1.9 + 0.7, 7.0), (s * 1.9 - 0.7, 7.0)]
        col(plate(ear, 2.2, (PX + s * 5.6, y + 5.2, PZ + 2.0), 0.6), fur)
        col(plate([(q * 0.55, r * 0.62) for q, r in ear], 0.8, (PX + s * 5.7, y + 5.8, PZ + 3.3), 0.2), 0xF2A9A0)
    col(orb("head", (PX, y + 1, PZ + 2.0), (9.6, 7.9, 3.4)), lambda p: light if math.hypot((p.x - PX) / 5.6, (p.y - y + 3.4) / 4.4) < 1 or abs(p.x - PX) < 1.3 and p.y > y else (0xC97434 if p.y > y + 5 and abs(abs(p.x - PX) - 3.0) < 0.8 else fur))
    face((PX, y + 0.6, PZ + 5.1), 8.4)
    for i in range(9):
        a = pi + (i + 0.5) / 9 * pi
        col(orb("ruff", (PX + cos(a) * 8.6, y - 6.6 + sin(a) * 3.8, PZ + 3.8), (2.2, 1.9, 1.5), 3), WHITE, 0.0, "cloth")
    col(orb("gem", (PX, y - 9.6, PZ + 5.6), (1.6, 1.9, 1.0), 3), 0xD9405A, 0.7, "gloss")
    crown = [(-4.6, 0), (4.6, 0), (5.6, 5.2), (2.7, 2.7), (0, 6.6), (-2.7, 2.7), (-5.6, 5.2)]
    col(plate(crown, 1.6, (PX, y + 7.2, PZ + 3.6), 0.4), GOLD, 0.6, "gloss")
    for q, r in ((-5.6, 5.4), (0, 6.8), (5.6, 5.4)):
        col(orb("gem", (PX + q, y + 7.2 + r, PZ + 3.8), 0.9, 2), 0xD9405A if q == 0 else 0x6FC1C9, 0.6, "gloss")


CLOCK = (PX, PY + 3.0)


def picture_clock():
    x, y = CLOCK
    z = PZ
    dyed(disc((x, y, z), 15.0, 4.0), 0.9, 0.3, "gloss")
    dyed(ring((x, y, z + 2.4), 14.4, 2.0), 1.12, 0.4, "gloss")
    for s in (-1, 1):
        ear = [(-6.0, -4), (6.0, -4), (s * 3.4 + 1.0, 8.6), (s * 3.4 - 1.0, 8.6)]
        dyed(plate(ear, 3.4, (x + s * 9.6, y + 12.0, z), 0.9), 1.0, 0.3, "gloss")
        col(plate([(q * 0.55, r * 0.6) for q, r in ear], 1.0, (x + s * 9.9, y + 13.2, z + 2.0), 0.3), 0xF2A9A0)
        # Its feet.
        dyed(orb("foot", (x + s * 7.5, y - 15.2, z + 1.6), (3.6, 2.6, 3.0)), 1.12, 0.3, "gloss")
    col(disc((x, y, z + 2.2), 12.6, 0.8), CREAM, 0.05)
    for i in range(12):
        a = i / 12 * TAU
        r = 10.6
        if i % 3 == 0:
            for o in paw((0, 0, 0), 1.35, 0.35):
                col(front(o, (x + sin(a) * r * 0.97, y + cos(a) * r * 0.97, z + 2.9)), 0xC96A4C)
        else:
            col(orb("mark", (x + sin(a) * r, y + cos(a) * r, z + 2.8), 0.6, 2), INK)
    for s in (-1, 1):
        col(rope("whisker", [(x + s * 4.4, y - 4.6, z + 2.9), (x + s * 8.4, y - 4.0, z + 2.9)], 0.25, 6), 0xB9A58C)
        col(rope("whisker", [(x + s * 4.4, y - 5.8, z + 2.9), (x + s * 8.0, y - 6.6, z + 2.9)], 0.25, 6), 0xB9A58C)
    col(orb("nose", (x, y - 4.0, z + 2.9), (1.2, 0.9, 0.5), 2), 0xE8837C)
    # A tail that goes to and fro. It hangs behind the clock.
    way = [(x, y - 12, z - 1.4), (x, y - 20, z - 1.0), (x - 1.0, y - 26, z - 0.6), (x + 1.4, y - 31.0, z - 0.4), (x + 5.0, y - 30.0, z - 0.4)]
    tail = [dyed(rope("tail", [curve(way, t) for t in np.linspace(0, 1, 40)], [1.5 + 0.7 * t for t in np.linspace(0, 1, 40)], 20), lambda p: 1.0 if p.y > y - 27.6 else 1.65, 0.3, "gloss")]
    return {"tail": tail}


def picture_photos():
    line = [(PX - 28 + 56 * t, PY + 13 - 9.0 * (1 - (t * 2 - 1) ** 2), PZ + 0.4) for t in np.linspace(0, 1, 50)]
    col(rope("cord", line, 0.55, 8), 0xC9A56B, 0.0, "cloth")
    for s in (0, -1):
        col(orb("pin", line[s], 1.6, 3), GOLD, 0.6, "gloss")
        bow((line[s][0], line[s][1], PZ + 1.6), 2.6, None, 1.15)

    def sun(x, y):
        return 0xFFD968 if math.hypot(x - 2, y - 2) < 2.0 else (0x6FAE62 if y < -1.8 + sin(x * 0.8) * 0.9 else 0xA9D8E6)

    def fish(x, y):
        x, y = x + 0.4, y
        if math.hypot((x) / 3.4, y / 2.0) < 1 or (3.0 < x + 0.0 < 5.0 and abs(y) < (x - 2.6) * 0.9):
            return INK if math.hypot(x + 1.8, y - 0.5) < 0.42 else 0xF08A4B
        return 0x7CC4D4

    def kitty(x, y):
        y += 0.8
        if math.hypot(x / 3.6, y / 3.0) < 1 or any(abs(x - s * 2.3) < (4.6 - y) * 0.55 and 0 < y < 4.6 for s in (-1, 1)):
            if any(math.hypot(x - s * 1.4, y - 0.4) < 0.48 for s in (-1, 1)) or math.hypot(x, y + 0.7) < 0.36:
                return INK
            return 0xF7F1E6 if y < -0.9 and abs(x) < 1.7 else 0x8C8FA0
        return 0xF2C4C9

    def love(x, y):
        q, r = x / 3.3, (y + 0.4) / 3.3
        return 0xE0525E if (q * q + r * r - 0.62) ** 3 - q * q * r ** 3 * 1.4 < 0 else 0xFBE3B0
    for i, (t, draw, lean) in enumerate(((0.125, sun, 0.08), (0.375, kitty, -0.06), (0.625, fish, 0.05), (0.875, love, -0.08))):
        x = PX - 28 + 56 * t
        y = PY + 13 - 9.0 * (1 - (t * 2 - 1) ** 2)
        m = [("z", lean)]
        card = block("card", (0, -8.8, 0), (12.2, 14.8, 0.7), 0.3)
        col(put(card, (x, y, PZ + 1.3), m), WHITE, 0.05)
        o = sheet("photo", lambda u, v: V((u - 0.5) * 10.6, -7.6 + (v - 0.5) * 10.4, 0.5), 60, 60, (False, False))
        o = col(o, lambda p, d=draw: d(p.x, p.y + 7.6), 0.25, "gloss")
        put(o, (x, y, PZ + 1.3), m)
        dyed(put(block("peg", (0, 0.2, 0), (1.9, 5.4, 1.8), 0.5), (x, y, PZ + 2.2), m), 1.1, 0.16, "wood")


# ---- On the shelf ----

SY, SZ = 102.4, -67.0


def shelf_bowl():
    x, z, r = 57.0, SZ + 1, 13.5
    y = SY + 12.2

    def look(p):
        # Glass is not seen: what one sees is the water in it, lighter above.
        t = (p.y - y) / r
        if t > 0.52:
            return mix(0xE4F4F4, 0xF8FFFF, (t - 0.52) * 2)
        if t < -0.62 + 0.05 * sin(p.x * 1.1):
            return [0xF2D7A0, 0xE8B98A, 0xF7E6C4, 0xD99A8A][int(noise.cell(V(p.x * 0.9, p.y * 0.9, p.z * 0.9)) * 3.99) % 4] if True else 0
        return mix(0x4FA9C4, 0xA9E0E8, (t + 0.6) / 1.1)
    o = turned((x, y, z), [(0, -r * 0.92), (r * 0.55, -r * 0.90), (r * 0.97, -r * 0.40), (r, r * 0.1), (r * 0.80, r * 0.66), (r * 0.62, r * 0.84), (0, r * 0.84)], 110, 110)
    col(o, look, 0.8, "gloss", (0.16, 0.22))
    col(ring((x, y + r * 0.86, z), r * 0.64, 0.75, look="y"), 0xEFFFFF, 0.8, "gloss", (0.15, 0.15))
    col(ring((x, y + r * 0.50, z), r * 0.895, 0.28, look="y"), 0xF4FFFF, 0.6, "gloss", (0.2, 0.2))
    # Weeds, and where the light sits on the glass.
    for dx, h, c in ((-7.0, 10, 0x4F9A5B), (-4.8, 7, 0x79B765), (7.6, 8.5, 0x4F9A5B)):
        zz = z + math.sqrt(max(1, r * r - dx * dx)) - 1.0
        pts = [(x + dx + 0.9 * sin(t * 6), y - r * 0.60 + h * t, zz - 2.8 * (1 - t) * 1.0 - 0.6) for t in np.linspace(0, 1, 16)]
        col(rope("weed", pts, [1.0 - 0.6 * t for t in np.linspace(0, 1, 16)], 10), c, 0.1)
    col(rope("shine", [(x - r * 0.80 * cos(a) * 0.93, y + r * 0.80 * sin(a), z + r * 0.52) for a in np.linspace(0.1, 0.9, 14)], [0.3 + 0.6 * sin(t * pi) for t in np.linspace(0, 1, 14)], 8), 0xFFFFFF, 0.0, "gloss", (0.4, 0.35))
    fish = []
    fz = z + r * 0.98
    body = orb("fish", (x + 0.6, y - 0.4, fz), (4.3, 2.8, 1.7), 4)
    fish.append(col(body, lambda p: WHITE if abs(p.x - x - 0.4) < 0.7 else 0xF07A35, 0.3, "gloss"))
    tail = plate([(0, 0.9), (4.6, 3.6), (3.6, 0), (4.6, -3.6), (0, -0.9)], 0.8, (x + 4.2, y - 0.4, fz - 0.4), 0.25)
    fish.append(col(tail, 0xF7A24B, 0.2))
    fish.append(col(plate([(-2, 0), (2.4, 0), (1.4, 2.4), (-0.6, 1.9)], 0.7, (x + 1.0, y + 1.9, fz - 0.4), 0.2), 0xF7A24B, 0.2))
    fish.append(col(orb("eye", (x - 2.2, y + 0.3, fz + 1.4), 0.75, 2), INK, 0.6, "gloss"))
    # Its food, and a shell.
    jar((108, SY, SZ + 1), 6.0, 13.0)
    col(put(plate([(-1.6, -3)] + [(5.2 * sin(a), -1.5 + 5.2 * cos(a) * (1 + 0.05 * cos(a * 14))) for a in np.linspace(-1.5, 1.5, 30)] + [(1.6, -3)], 1.8, (0, 0, 0), 0.5), (96.5, SY + 3.6, SZ + 5), [("x", -0.35)]), lambda p: mix(0xF2A9A0, 0xFBE3D0, 0.5 + 0.5 * cos(math.atan2(p.x - 96.5, p.y - SY - 0.4) * 14)), 0.2)
    return {"fish": fish}


def jar(at, r, h):
    x, y, z = at
    dyed(post((x, y, z), r, h, 0.8), 1.0, 0.4, "gloss")
    col(post((x, y + h - 0.4, z), r + 0.7, 3.2, 0.8), WHITE, 0.3)
    f = lambda px, py: math.hypot((px + 0.4) / 3.0, py / 1.8) < 1 or (2.2 < px < 4.2 and abs(py) < (px - 1.8) * 0.9)
    o = sheet("label", lambda u, v: V(x + sin((u - 0.5) * 2.2) * (r + 0.25), y + 2.6 + v * (h - 6.0), z + cos((u - 0.5) * 2.2) * (r + 0.25)), 90, 60, (False, False))
    col(o, lambda p: 0xE9785C if f(p.x - x, p.y - y - 2.6 - (h - 6.0) / 2) else CREAM, 0.05)


def shelf_lucky():
    x, z = 57.0, SZ + 1
    y = SY
    body = [(0, 0), (9.2, 0), (11.0, 2.5), (10.8, 8), (8.4, 14), (6.6, 17), (0, 18)]
    col(turned((x, y, z), body, 100, 70), WHITE, 0.4, "gloss")
    hy = y + 21.5
    col(orb("head", (x, hy, z + 0.6), (10.2, 8.4, 8.0)), WHITE, 0.4, "gloss")
    for s in (-1, 1):
        ear = [(-4.0, -2), (4.0, -2), (s * 1.6 + 0.7, 6.4), (s * 1.6 - 0.7, 6.4)]
        col(plate(ear, 3.4, (x + s * 6.0, hy + 6.4, z + 0.4), 0.9), WHITE if s < 0 else 0xF0A35A, 0.4)
        col(plate([(q * 0.55, r * 0.6) for q, r in ear], 1.0, (x + s * 6.1, hy + 7.0, z + 2.4), 0.3), 0xE8636A, 0.3)
        col(orb("foot", (x + s * 5.6, y + 1.8, z + 9.6), (3.9, 2.3, 3.4)), WHITE, 0.4, "gloss")
        for d in (-1.1, 1.1):
            col(rope("toe", [(x + s * 5.6 + d, y + 2.8, z + 12.2), (x + s * 5.6 + d, y + 1.0, z + 13.0)], 0.24, 6), INK)
    face((x, hy - 0.6, z + 8.2), 8.4, sleepy=True)
    dyed(ring((x, y + 15.4, z + 0.6), 7.7, 1.3, look="y"), 1.0, 0.1)
    # A golden plate with what it wishes you, a bell, and a bib.
    dyed(cloth(lambda u, v: V(x + (u * 2 - 1) * 5.4 * math.sqrt(max(0.02, 1 - v ** 3)), y + 14.6 - 7.4 * v, z + 8.0 + 3.0 * sin(v * 1.6) - abs(u * 2 - 1) ** 2 * 1.6), 40, 30, 0.6), 1.2)
    col(orb("bell", (x, y + 13.2, z + 9.8), 1.9, 3), GOLD, 0.7, "gloss")
    col(disc((x + 1.2, y + 6.8, z + 12.0), 4.6, 1.4, sy=1.3), GOLD, 0.7, "gloss")
    for o in paw((0, 0, 0), 2.6, 0.5):
        col(front(o, (x + 1.2, y + 6.8, z + 12.9)), 0xA8741E, 0.3)
    col(rope("arm", [(x + 9.0, y + 12, z + 3), (x + 9.4, y + 8.6, z + 7.5), (x + 5.8, y + 7.4, z + 11.6)], [3.0, 2.8, 2.6], 20), WHITE, 0.4, "gloss")
    # The other paw calls the luck.
    arm = [col(rope("arm", [(x - 8.6, y + 13, z + 3.4), (x - 12.2, y + 17, z + 4.4), (x - 13.0, y + 24, z + 5.0), (x - 12.2, y + 27.4, z + 5.6)], [2.7, 2.7, 2.7, 3.2], 24), WHITE, 0.4, "gloss")]
    arm.append(col(orb("paw", (x - 12.1, y + 27.6, z + 6.0), (3.5, 3.4, 3.1)), WHITE, 0.4, "gloss"))
    arm.append(col(orb("pad", (x - 12.1, y + 27.0, z + 8.9), (1.5, 1.2, 0.5), 2), 0xF2A9A0))
    for d in (-1.7, 0, 1.7):
        arm.append(col(orb("pad", (x - 12.1 + d, y + 29.2 - abs(d) * 0.35, z + 8.6), (0.62, 0.7, 0.4), 2), 0xF2A9A0))
    # Coins beside it.
    noise.seed_set(4)
    for px, pz, n in ((105, SZ - 1, 7), (113, SZ + 3, 4), (99, SZ + 6, 2)):
        for i in range(n):
            dx, dz = (noise.random() - 0.5) * 1.3, (noise.random() - 0.5) * 1.3
            o = turned((px + dx, SY + i * 1.75, pz + dz), [(0, 0), (4.2, 0), (4.5, 0.4), (4.5, 1.3), (4.2, 1.7), (3.5, 1.5), (0, 1.5)], 60, 40, lambda a, q, h, v: (q * (1 + 0.012 * cos(a * 30)), h))
            col(o, lambda p: mix(GOLD, 0xC98F2A, abs(math.hypot(p.x - px, p.z - pz) - 3.5) < 0.4), 0.7, "gloss")
    o = turned((0, 0, 0), [(0, 0), (4.2, 0), (4.5, 0.4), (4.5, 1.3), (4.2, 1.7), (0, 1.5)], 60, 40)
    col(put(o, (107.6, SY + 4.6, SZ + 9), [("x", 1.25), ("y", 0.25)]), GOLD, 0.7, "gloss")
    return {"arm": arm}


def shelf_radio():
    x, z = 60.0, SZ
    y = SY
    col(block("case", (x, y + 11.8, z), (36, 21, 14), 4.2, 8), 0xB4794A, 0.2, "woodx")
    dyed(block("front", (x, y + 11.8, z + 6.4), (32.5, 17.6, 3.0), 3.2, 8), 1.05, 0.3, "gloss")
    for s in (-1, 1):
        col(post((x + s * 13, y, z + 2), 1.8, 2.2, 0.4), INK)
    # Where the sound comes out.
    col(disc((x - 7.4, y + 11.6, z + 7.6), 7.0, 0.8), 0x4A3428)
    for i in range(-2, 3):
        w = 2 * math.sqrt(max(0.5, 6.6 ** 2 - (i * 2.5) ** 2))
        col(block("bar", (x - 7.4, y + 11.6 + i * 2.5, z + 8.4), (w, 1.1, 1.0), 0.4), CREAM, 0.1)
    col(ring((x - 7.4, y + 11.6, z + 8.2), 7.2, 0.8), GOLD, 0.6, "gloss")
    # The scale, and two knobs.
    scale = sheet("scale", lambda u, v: V(x + 8.0 + (u - 0.5) * 12.4, y + 15.6 + (v - 0.5) * 5.8, z + 8.3), 90, 30, (False, False))
    col(block("window", (x + 8.0, y + 15.6, z + 7.8), (13.8, 7.0, 0.9), 0.6), GOLD, 0.6, "gloss")
    col(scale, lambda p: 0xD9534A if abs(p.x - x - 5.2) < 0.32 else (0x7A5A3C if (abs((p.x - x) % 1.6 - 0.8) < 0.22 and abs(p.y - y - 14.6) < (1.6 if int((p.x - x) / 1.6) % 3 == 0 else 0.8)) else 0xFFE9B8), 0.1, "gloss", (0.15, 0.75))
    for dx in (4.0, 12.0):
        o = turned((0, 0, 0), [(0, 0), (2.7, 0), (2.7, 1.8), (2.1, 2.6), (0, 2.7)], 48, 30, lambda a, q, h, v: (q * (1 + 0.04 * cos(a * 14)), h))
        col(put(o, (x + dx, y + 7.6, z + 7.8), [("x", pi / 2)]), CREAM, 0.4, "gloss")
        col(block("mark", (x + dx, y + 8.8, z + 10.6), (0.5, 1.8, 0.4), 0.1), INK)
    col(rope("grip", [(x - 13, y + 21, z), (x - 12, y + 26, z), (x, y + 27.4, z), (x + 12, y + 26, z), (x + 13, y + 21, z)], 1.1, 14), WALNUT, 0.2)
    col(rope("rod", [(x + 14, y + 21, z - 4), (x + 21, y + 39, z - 4)], [0.75, 0.5], 10), 0xC9CDD2, 0.7, "gloss")
    col(orb("tip", (x + 21, y + 39, z - 4), 1.1, 3), 0xE8EBEE, 0.7, "gloss")
    # A small plant that likes music.
    px, pz = 108.0, SZ + 1
    col(turned((px, y, pz), [(0, 0), (5.0, 0), (6.4, 7.6), (7.0, 8.0), (7.0, 9.8), (6.0, 9.8), (5.6, 8.6), (0, 8.6)], 70, 60), CREAM, 0.3, "gloss")
    face((px, y + 4.4, pz + 6.1), 4.0)
    for i in range(16):
        a, q = i * 2.4, 0.9 + i * 0.05
        o = put(leaf(8.6 - i * 0.28, 2.5, -0.35, 2, 0.8), (px, y + 8.8 + i * 0.12, pz), [("z", -(1.25 - i * 0.065)), ("y", a)])
        col(o, mix(0x5FA36A, 0xA9D98A, i / 15), 0.15, "gloss")


def candle(x, z, r, h, c=None):
    y = SY + 1.8
    o = turned((x, y, z), [(0, 0), (r, 0), (r, 0.4), (r, h - 0.8), (r * 0.92, h), (r * 0.6, h - 0.9), (0, h - 1.0)], 60, 60, lambda a, q, t, v: (q * (1 + 0.012 * sin(a * 3 + t)), t + 0.35 * sin(a * 2 + x) * (t > h * 0.8)))
    (dyed(o, 1.35, 0.25, "gloss") if c is None else col(o, c, 0.25, "gloss", (0.06, 0.12)))
    for a, l in ((1.2, 0.42), (2.3, 0.26), (0.5, 0.20)):
        q = rope("drip", [(x + cos(a) * r, y + h - 0.6, z + sin(a) * r), (x + cos(a) * r * 1.03, y + h * (1 - l), z + sin(a) * r * 1.03)], [0.7, 1.0], 10)
        dyed(q, 1.4, 0.25, "gloss") if c is None else col(q, c, 0.25, "gloss", (0.06, 0.12))
    col(rope("wick", [(x, y + h - 1.2, z), (x + 0.3, y + h + 1.2, z)], 0.32, 6), INK)
    return flame((x, y + h + 0.6, z), 1.6)


def shelf_candles():
    col(block("tray", (57, SY + 0.9, SZ + 1), (33, 1.8, 19), 0.8), OAK, 0.16, "woodx")
    col(ring((57, SY + 1.9, SZ + 1), 1, 0.7, look="y", sx=15.4, sy=8.2), GOLD, 0.6, "gloss")
    lit = [candle(49.5, SZ + 2, 4.0, 12, None), candle(58.5, SZ - 2, 4.6, 21, CREAM), candle(66.4, SZ + 4, 3.8, 8.5, None)]
    for a, b, c in ((53.6, SZ + 8.6, 0xE8F0E4), (62, SZ + 8.8, 0xE8F0E4)):
        o = put(leaf(6.5, 2.0, 0.2, 3, 0.4), (a, SY + 2.6, b), [("x", 1.2), ("y", 1.2 if a < 58 else -1.4)])
        col(o, 0x7FA878, 0.1)
    # A lantern like a small house.
    x, z, y = 108.0, SZ + 1, SY
    dyed(block("foot", (x, y + 1.0, z), (16, 2.0, 14), 0.7), 0.95, 0.16, "woodx")
    for sx in (-1, 1):
        for sz in (-1, 1):
            dyed(block("post", (x + sx * 6.6, y + 9, z + sz * 5.6), (1.8, 15, 1.8), 0.5), 1.05, 0.16, "wood")
    col(block("glass", (x, y + 9, z), (12.4, 14, 10.4), 0.3), lambda p: mix(0xFFE9A8, 0xF2B45A, abs(p.y - y - 7) / 9), 0.6, "gloss", (0.12, 0.85))
    for sx in (0,):
        dyed(block("bar", (x, y + 9, z + 5.4), (0.9, 14, 0.8), 0.2), 1.05, 0.16, "wood")
        dyed(block("bar", (x, y + 9, z + 5.4), (12, 0.9, 0.8), 0.2), 1.05, 0.16, "woodx")
    roof = plate([(-9.4, 0), (9.4, 0), (1.4, 8.4), (-1.4, 8.4)], 15.5, (x, y + 16.2, z), 0.8)
    dyed(roof, 1.12, 0.16, "woodx")
    col(ring((x, y + 27.0, z), 2.6, 0.55, n=40), GOLD, 0.6, "gloss")
    return {"flame": lit}


# ---- In the corner ----

GX, GZ = 64.0, -56.0


def corner_lamp():
    x, z = GX, GZ
    col(turned((x, 0, z), [(0, 0), (14, 0), (15, 1), (14.6, 2.4), (6, 4.0), (2.4, 7), (1.7, 10), (0, 10)], 90, 60), GOLD, 0.6, "gloss")
    col(rope("pole", [(x, 8, z), (x, 74, z)], 1.45, 20), GOLD, 0.6, "gloss")
    for y in (24, 48):
        col(orb("ring", (x, y, z), (2.6, 1.5, 2.6), 3), GOLD, 0.6, "gloss")
    # A shade in folds, with bobbles below.
    prof = [(12.5, 104), (13.0, 103.4), (15.5, 95), (18.6, 84), (22.4, 73.4), (22.0, 72.6)]
    f = lambda u, v: (lambda q, a: V(x + cos(a) * q[0] * (1 + 0.018 * cos(a * 44)), q[1] - 0.0, z + sin(a) * q[0] * (1 + 0.018 * cos(a * 44))))(curve(prof, v), u * TAU)
    o = sheet("shade", f, 360, 60, (True, False))
    _shine(dyed(o, lambda p: 1.22 + 0.25 * math.exp(-((p.y - 86) / 9) ** 2)), 0.10, 0.62)
    for y, r in ((103.4, 13.0), (73.4, 22.6)):
        col(ring((x, y, z), r, 0.95, look="y"), CREAM, 0.0, "cloth")
    col(disc((x, 103.6, z), 12.4, 0.4, "y"), 0xFFF0C4, 0.0, "gloss", (0.2, 0.9))
    for i in range(30):
        a = i / 30 * TAU
        col(orb("bobble", (x + cos(a) * 22.4, 70.6, z + sin(a) * 22.4), 1.7, 2), CREAM, 0.0, "cloth")
    chain = [col(orb("bead", (x + 9, 72 - i * 2.0, z + 12), 0.75, 2), GOLD, 0.6, "gloss") for i in range(8)]
    chain += [col(plate(star_pts(3.6), 1.6, (x + 9, 53.6, z + 12), 0.4), YOLK, 0.5)]
    # Something to sit with below it: a pile of books and a cup.
    for i, (w, c, dx, turn) in enumerate(((22, 0x4F8A8B, 0, 0.10), (20, 0xD9695A, -1, -0.14), (17, 0xE8B84A, 1, 0.22))):
        y0 = 2.2 + i * 4.2
        m = [("y", turn)]
        at = (x + 22 + dx, y0, z + 8)
        col(put(block("pages", (0, 0, 0), (w - 1.4, 3.0, 13.4), 0.2), at, m), CREAM)
        for q in (-1.75, 1.75):
            col(put(block("cover", (0, q, 0), (w, 0.8, 15), 0.3), at, m), c)
        col(put(block("spine", (-w / 2 + 0.4, 0, 0), (1.0, 4.2, 15), 0.4), at, m), c)
    cx, cz, cy = x + 23, z + 8, 12.8
    col(turned((cx, cy, cz), [(0, 0), (3.0, 0), (4.0, 2.0), (4.3, 6.4), (3.8, 6.6), (3.6, 5.6), (0, 5.4)], 60, 50), lambda p: 0x7A4A2C if p.y > cy + 5.0 and math.hypot(p.x - cx, p.z - cz) < 3.6 else WHITE, 0.5, "gloss")
    col(rope("ear", [(cx + 4.0, cy + 5.2, cz), (cx + 7.0, cy + 4.6, cz), (cx + 6.6, cy + 1.8, cz), (cx + 3.7, cy + 1.6, cz)], 0.65, 10), WHITE, 0.5, "gloss")
    return {"chain": chain}


def _shine(o, day, night):
    a = o.data.attributes["how"]
    px = np.zeros(len(a.data) * 4, np.float32)
    a.data.foreach_get("color", px)
    px[2::4], px[3::4] = day, night
    a.data.foreach_set("color", px)
    return o


def corner_tent():
    x, z = GX, GZ + 6
    top, r = 84.0, 34.0
    apex = V(x, top, z - 2)
    # Poles that cross above it.
    for a in (0.62, 2.52, 3.95, 5.47):
        foot = V(x + cos(a) * r * 1.03, 0, z + sin(a) * r * 0.62)
        end = apex + (apex - foot) * 0.20
        col(rope("pole", [tuple(foot), tuple(end)], 1.35, 16), 0xC4935A, 0.1, "wood")
        col(orb("cap", tuple(end), 1.6, 3), 0xC4935A)
    col(rope("tie", [(x + 3.0 * cos(t), top - 1 + 0.12 * t, z - 2 + 3.0 * sin(t)) for t in np.linspace(0, 6 * pi, 90)], 0.8, 8), ROPE, 0.0, "cloth")

    def star_in(px, py):
        gx, gy = px / 11.0, py / 11.0
        j = math.floor(gy)
        i = math.floor(gx + 0.5 * (j % 2))
        dx, dy = (gx + 0.5 * (j % 2) - i - 0.5) * 11, (gy - j - 0.5) * 11
        return math.hypot(dx, dy) < 1.9 * (1 + 0.42 * cos(5 * math.atan2(dx, dy)))

    def wall(a, v):
        """All around, from the top down."""
        c, s = se(cos(a), 0.8), se(sin(a), 0.8)
        q = 0.045 + 0.955 * v
        sag = 1 - 0.10 * sin(v * pi) * abs(sin(2 * a))
        return V(apex.x + (x - apex.x) * v + c * r * q * sag, top - 2 - (top - 2.4) * v, apex.z + (z - apex.z) * v + s * r * 0.62 * q * sag + 0.35 * sin(a * 24) * v)
    # The way in, in front: it begins some way down, and its two sides are held back.
    gap = lambda v: 0.0 if v < 0.36 else 0.86 * smoothstep(0.36, 0.80, v) ** 0.8
    def skin(u, v):
        g = gap(v)
        a = pi / 2 + g / 2 * 1.0 + u * (TAU - g)
        return wall(a, v)
    o = cloth(skin, 420, 200, 0.7)
    both(o, WHITE, 1.0, lambda p: not star_in(p.x + p.z * 0.7, p.y) )
    # Dark inside, with a cushion and a small light.
    col(cloth(lambda u, v: wall(pi / 2 + 0.5 + u * (TAU - 1.0), 0.30 + 0.70 * v) * 0.93 + V(x * 0.07, 0.2, (z - 4) * 0.07), 80, 40, 0.3), 0x4A3230)
    for s in (0, 1):
        edge = [tuple(skin(s, v) + V(0, 0, 0.5)) for v in np.linspace(0.36, 1, 40)]
        col(rope("hem", edge, 1.15, 10), CREAM, 0.0, "cloth")
    base = [tuple(skin(u, 1.0) + V(0, 0.6, 0)) for u in np.linspace(0, 1, 120)]
    col(rope("hem", base, 1.1, 10), CREAM, 0.0, "cloth")
    o = orb("cushion", (x, 5.4, z + 13), (21, 5.6, 11))
    shape(o, lambda p: V(p.x, max(p.y, 0.3) - 1.4 * math.exp(-((p.x - x) / 11) ** 2 - ((p.z - z - 13) / 6) ** 2) * (p.y > 5), p.z))
    dyed(o, lambda p: 1.34)
    col(ring((x, 5.0, z + 13), 1, 0.7, look="y", sx=21.0, sy=11.0), CREAM, 0.0, "cloth")
    # Small flags across the front.
    way = [(x - 15, 47, z + 13.5), (x, 40.5, z + 17.5), (x + 15, 47, z + 13.5)]
    way = [curve([(x - 17.5, 45, z + 12.5), (x - 9, 40, z + 16.0), (x, 38.4, z + 17.4), (x + 9, 40, z + 16.0), (x + 17.5, 45, z + 12.5)], t) for t in np.linspace(0, 1, 40)]
    flags = [col(rope("cord", way, 0.4, 8), ROPE)]
    for i, c in enumerate((0xF7C948, 0x6FC1C9, 0xF28AA0, 0x9BC96B, 0xF7C948)):
        px, py, pz = way[4 + i * 8 - (i == 4)]
        flags.append(col(plate([(-2.9, 0), (2.9, 0), (0, -5.6)], 0.6, (px, py, pz + 0.3), 0.15), c, 0.0, "cloth"))


def corner_gramophone():
    x, z = GX, GZ
    # A small table.
    col(turned((x, 34, z), [(0, 0), (24, 0), (25.4, 1.0), (25.4, 2.8), (24.4, 3.8), (0, 3.8)], 90, 50), 0x9A6438, 0.2, "woodx")
    for a in (0.55, pi - 0.55, pi * 1.3, pi * 1.7):
        col(rope("leg", [(x + cos(a) * 17, 34, z + sin(a) * 13), (x + cos(a) * 20.5, 16, z + sin(a) * 15), (x + cos(a) * 23, 1.4, z + sin(a) * 16)], [2.3, 1.9, 1.5], 18), 0x8A5A33, 0.2, "wood")
    col(turned((x, 14, z), [(0, 0), (16, 0), (17, 0.8), (16.4, 2.0), (0, 2.0)], 80, 40), 0x9A6438, 0.2, "woodx")
    for i, c in enumerate((0xD9695A, 0x4F8A8B, 0xE8B84A, 0x7B5EA7, 0xF2E3C6)):
        o = put(block("sleeve", (0, 0, 0), (1.1, 14, 14), 0.3), (x - 7 + i * 2.6, 23, z + 1), [("z", 0.10)])
        col(o, c)
    # Its case.
    y = 37.8
    dyed(block("case", (x, y + 6.2, z + 1), (34, 10.4, 28), 1.6), 0.95, 0.25, "woodx")
    dyed(block("lid", (x, y + 11.8, z + 1), (37, 2.6, 31), 1.1), 1.12, 0.25, "woodx")
    dyed(block("foot", (x, y + 1.2, z + 1), (36.4, 2.4, 30), 1.0), 1.08, 0.25, "woodx")
    col(ring((x - 6, y + 6.4, z + 15.2), 1, 0.5, sx=5.4, sy=2.6), GOLD, 0.6, "gloss")
    for o in paw((0, 0, 0), 2.0, 0.4):
        col(front(o, (x - 6, y + 6.4, z + 15.4)), GOLD, 0.6, "gloss")
    col(rope("crank", [(x + 17, y + 6, z + 6), (x + 21.5, y + 6, z + 6), (x + 21.8, y + 0.6, z + 6.6), (x + 25.6, y + 0.4, z + 6.6)], 0.8, 12), GOLD, 0.6, "gloss")
    col(orb("grip", (x + 26, y + 0.4, z + 6.6), (2.3, 1.4, 1.4), 3), CREAM, 0.3)
    # The record.
    dy = y + 13.6
    col(turned((x - 1, dy, z + 3), [(0, 0), (13.6, 0), (14, 0.4), (13.6, 1.0), (0, 1.0)], 100, 110), lambda p: 0xE9785C if math.hypot(p.x - x + 1, p.z - z - 3) < 4.4 else (0x2A2628 if (math.hypot(p.x - x + 1, p.z - z - 3) * 0.9) % 1.0 > 0.3 else 0x4A4446), 0.6, "gloss")
    col(orb("pin", (x - 1, dy + 1.4, z + 3), 0.8, 2), GOLD, 0.6, "gloss")
    # The horn: it opens to the left and to you, like a flower.
    a = V(x + 13.5, dy + 1, z - 8)
    col(rope("neck", [curve([tuple(a), (x + 14.5, dy + 9, z - 9.5), (x + 9.5, dy + 16.5, z - 8.5), (x + 3.5, dy + 19.5, z - 5.5)], t) for t in np.linspace(0, 1, 40)], [1.5 + 1.2 * t for t in np.linspace(0, 1, 40)], 24), GOLD, 0.7, "gloss")
    axis = V(-0.52, 0.42, 0.74).normalized()
    m = V(0, 1, 0).rotation_difference(axis).to_matrix()
    def horn(inside):
        def f(u, v):
            b = u * TAU
            r = 2.6 + 17.5 * v ** 2.6 + 2.6 * v
            lobes = 1 + 0.085 * abs(cos(b * 4)) ** 0.6 * v ** 2 - 0.04 * v
            r = r * lobes - (0.5 if inside else 0)
            h = 27.0 * v - 2.0 * v ** 8 * 1.0
            return m @ V(cos(b) * r, h, sin(b) * r) + V(x + 4.0, dy + 19.2, z - 5.8)
        return sheet("horn", f, 260, 70, (True, False))
    dyed(horn(False), 0.85, 0.5, "gloss")
    fold = lambda p: (lambda q: abs(cos(math.atan2(q.z, q.x) * 4)))(m.transposed() @ (p - V(x + 4.0, dy + 19.2, z - 5.8)))
    deep = lambda p: (m.transposed() @ (p - V(x + 4.0, dy + 19.2, z - 5.8))).y / 25
    dyed(horn(True), lambda p: (0.55 + 0.80 * min(max(deep(p), 0), 1)) * (0.90 + 0.16 * fold(p)), 0.5, "gloss")
    rim = []
    for i in range(240):
        b = i / 240 * TAU
        r = (2.6 + 17.5 + 2.6) * (1 + 0.085 * abs(cos(b * 4)) ** 0.6 - 0.04)
        rim.append(tuple(m @ V(cos(b) * r, 25.0, sin(b) * r) + V(x + 4.0, dy + 19.2, z - 5.8)))
    col(rope("rim", rim, 0.7, 10, True), GOLD, 0.7, "gloss")
    # The arm that goes with it, down to the record.
    col(rope("arm", [(x + 13.5, dy + 3.4, z - 8), (x + 13.0, dy + 3.6, z + 3), (x + 8.0, dy + 2.4, z + 8.5)], 0.8, 12), GOLD, 0.7, "gloss")
    col(orb("head", (x + 7.6, dy + 2.0, z + 8.8), (1.8, 1.2, 1.8), 3), GOLD, 0.7, "gloss")


def corner_gumball():
    x, z = GX, GZ + 2
    dyed(turned((x, 0, z), [(0, 0), (15, 0), (16, 1.2), (15.4, 3.0), (6.4, 5.4), (4.2, 9), (4.0, 24), (4.6, 28), (9, 31), (0, 31)], 100, 90), 0.95, 0.5, "gloss")
    col(ring((x, 16, z), 4.3, 0.8, look="y"), GOLD, 0.6, "gloss")
    dyed(turned((x, 30, z), [(0, 0), (12.5, 0), (13.6, 1.0), (15.6, 12), (15.4, 20.5), (16.6, 21.6), (16.4, 24.0), (0, 24.0)], 110, 80), 1.05, 0.5, "gloss")
    # Where the coin goes in, and where the ball comes out.
    zf = z + 14.6
    col(disc((x, 43.6, zf), 5.6, 2.2), 0xC9CDD2, 0.7, "gloss")
    col(ring((x, 43.6, zf + 1.1), 5.4, 0.7), 0xE8EBEE, 0.7, "gloss")
    knob = [col(put(block("knob", (0, 0, 0), (8.6, 2.4, 2.4), 1.0), (x, 43.6, zf + 2.6), [("z", 0.5)]), 0xE8EBEE, 0.7, "gloss")]
    col(block("slot", (x, 50.6, zf + 1.0), (4.4, 1.2, 1.0), 0.3), INK)
    col(block("chute", (x, 34.4, zf - 0.6), (9.4, 6.4, 3.6), 1.2), 0xC9CDD2, 0.7, "gloss")
    col(block("chute", (x, 34.2, zf + 1.2), (6.6, 4.2, 0.8), 0.3), 0x2B2320)
    # The globe, full of balls.
    cy, r = 73.5, 21.5
    col(orb("back", (x, cy, z - 3), (r - 1.0, r - 1.0, r - 6)), lambda p: mix(0xCDE8EC, 0xF4FCFC, (p.y - cy) / r), 0.2, "gloss", (0.10, 0.10))
    noise.seed_set(11)
    cs = [0xE8505B, 0xF7C948, 0x5FB0E0, 0x7CC47F, 0xF28AC0, 0xF08A4B, 0x9A7BD0, WHITE]
    seen = []
    tries = 0
    while len(seen) < 150 and tries < 24000:
        tries += 1
        a, y = noise.random() * pi, cy - r + 3 + noise.random() * (r * 1.52)
        q = math.sqrt(max(0.0, (r - 3.0) ** 2 - (y - cy) ** 2)) * noise.random() ** 0.25
        p = V(x + cos(a) * q, y + 0.0, z + sin(a) * q)
        if p.y > cy + 8 + 1.8 * sin(p.x * 0.4) or any((p - s).length < 4.9 for s in seen):
            continue
        seen.append(p)
        col(orb("ball", tuple(p), 2.75, 3), cs[int(noise.random() * 7.99)], 0.6, "gloss", (0.05, 0.05))
    # Light on the glass, and its lid.
    for a0, a1, k, w in ((2.2, 2.95, 0.90, 0.95), (3.12, 3.3, 0.90, 0.8), (-0.75, -0.25, 0.93, 0.45)):
        n = 20
        pts = [(x + cos(a) * r * k, cy + sin(a) * r * k, z + r * 0.52) for a in np.linspace(a0, a1, n)]
        col(rope("shine", pts, [0.25 + w * sin(t * pi) for t in np.linspace(0, 1, n)], 8), 0xFFFFFF, 0.0, "gloss", (0.5, 0.4))
    col(ring((x, cy, z - 1), r - 0.2, 0.5, sides=10), 0xEFFFFF, 0.6, "gloss", (0.15, 0.15))
    dyed(turned((x, cy + r - 5.4, z), [(0, 0), (12.6, 0), (13.4, 1.0), (12.6, 3.0), (8.4, 5.6), (2.6, 7.4), (0, 7.6)], 90, 50), 1.05, 0.5, "gloss")
    col(orb("tip", (x, cy + r + 3.4, z), 2.5, 3), GOLD, 0.7, "gloss")
    return {"knob": knob}


THINGS = {
    ("curtain", "lace"): lace, ("curtain", "beads"): beads, ("curtain", "roman"): roman, ("curtain", "lights"): lights_,
    ("rug", "fish"): rug_fish, ("rug", "flower"): rug_flower, ("rug", "cloud"): rug_cloud, ("rug", "melon"): rug_melon,
    ("closet", "cat"): closet_cat, ("closet", "rattan"): closet_rattan, ("closet", "locker"): closet_locker, ("closet", "royal"): closet_royal,
    ("closet", "cat-open"): lambda: closet_cat(True), ("closet", "rattan-open"): lambda: closet_rattan(True), ("closet", "locker-open"): lambda: closet_locker(True), ("closet", "royal-open"): lambda: closet_royal(True),
    ("tree", "mushroom"): tree_mushroom, ("tree", "sakura"): tree_sakura, ("tree", "castle"): tree_castle, ("tree", "cake"): tree_cake,
    ("picture", "moon"): picture_moon, ("picture", "portrait"): picture_portrait, ("picture", "clock"): picture_clock, ("picture", "photos"): picture_photos,
    ("shelf", "bowl"): shelf_bowl, ("shelf", "lucky"): shelf_lucky, ("shelf", "radio"): shelf_radio, ("shelf", "candles"): shelf_candles,
    ("corner", "lamp"): smaller(corner_lamp, 0.86, (GX, 0, GZ)), ("corner", "tent"): smaller(corner_tent, 0.89, (GX, 0, GZ)), ("corner", "gramophone"): smaller(corner_gramophone, 0.86, (GX, 0, GZ)), ("corner", "gumball"): smaller(corner_gumball, 0.89, (GX, 0, GZ)),
}

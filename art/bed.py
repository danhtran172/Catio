# The cushion of the cat. Run it with Blender, it writes the picture that the program carries with it:
#   blender -b --factory-startup -P art/bed.py -- res/bed.png [dots to one unit] [samples]
# One unit here is one unit of the cat. The paws stand at (0, 0, FLOOR), and that point lies in the middle of the picture from left
# to right and UP units below its upper edge. `src/nest.rs` knows these numbers too.
# There are two layers side by side: at the left what keeps its colour, at the right the cloth of the rim, which is grey and is dyed
# in the colour you choose.
import bisect, bpy, math, os, sys
import numpy as np
from mathutils import Vector, noise

args = sys.argv[sys.argv.index("--") + 1:]
OUT, DOTS, LOOKS = args[0], float(args[1]) if len(args) > 1 else 6.0, int(args[2]) if len(args) > 2 else 160
WIDE, HIGH, UP = 100.0, 42.0, 25.0
ABOVE = 0.33          # The eye of the cat's pictures: `cat::ABOVE`.
FLOOR = 4.6
# The middle of the rim is an oval, much less deep than wide: what reaches towards you hides the bar below it.
RX, RY, PUFFS = 36.0, 17.5, 13


def linear(c):
    v = [(c >> s & 255) / 255 for s in (16, 8, 0)]
    return tuple(x / 12.92 if x <= 0.04045 else ((x + 0.055) / 1.055) ** 2.4 for x in v) + (1,)


bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene


def cloth(name, base, deep, grain, bump, sheen):
    """Fabric: darker down in its folds, with a grain and a soft bloom at its edge."""
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    t = m.node_tree
    p = next(n for n in t.nodes if n.type == "BSDF_PRINCIPLED")
    new, link = t.nodes.new, t.links.new
    p.inputs["Roughness"].default_value = 0.92
    p.inputs["Specular IOR Level"].default_value = 0.12
    p.inputs["Sheen Weight"].default_value = sheen
    p.inputs["Sheen Roughness"].default_value = 0.45
    ao = new("ShaderNodeAmbientOcclusion")
    ao.inputs["Distance"].default_value = 5.0
    ao.samples = 12
    curve = new("ShaderNodeMapRange")
    curve.inputs["From Min"].default_value, curve.inputs["From Max"].default_value = 0.35, 0.95
    mix = new("ShaderNodeMix")
    mix.data_type = "RGBA"
    sock = [i for i in mix.inputs if i.type == "RGBA"]
    sock[0].default_value, sock[1].default_value = linear(deep), linear(base)
    link(ao.outputs["AO"], curve.inputs["Value"])
    link(curve.outputs["Result"], mix.inputs[0])
    link(next(o for o in mix.outputs if o.type == "RGBA"), p.inputs["Base Color"])
    n = new("ShaderNodeTexNoise")
    n.inputs["Scale"].default_value = grain
    n.inputs["Detail"].default_value = 4
    where = new("ShaderNodeTexCoord")
    link(where.outputs["Object"], n.inputs["Vector"])
    b = new("ShaderNodeBump")
    b.inputs["Strength"].default_value = bump
    b.inputs["Distance"].default_value = 0.6
    link(n.outputs["Fac"], b.inputs["Height"])
    link(b.outputs["Normal"], p.inputs["Normal"])
    return m


def mesh(name, verts, faces, mat):
    me = bpy.data.meshes.new(name)
    me.from_pydata(verts, [], faces)
    me.polygons.foreach_set("use_smooth", [True] * len(faces))
    o = bpy.data.objects.new(name, me)
    scene.collection.objects.link(o)
    me.materials.append(mat)
    return o


def grid(n, m, at, wrap_m=True):
    v = [at(i, j) for i in range(n) for j in range(m)]
    f = [(i * m + j, (i + 1) % n * m + j, (i + 1) % n * m + (j + 1) % m, i * m + (j + 1) % m) for i in range(n) for j in range(m if wrap_m else m - 1)]
    return v, f


# Half of the light comes back from it: `diorama::GREY`. The program does the rest.
dyed = cloth("Dyed", 0xBCBCBC, 0x8A8A8A, 2.6, 0.22, 0.35)
piping = cloth("Piping", 0xFFF6E4, 0xD9BE94, 2.0, 0.2, 0.2)
wool = cloth("Wool", 0xFFF5E4, 0xDDBF98, 1.6, 0.5, 0.3)


# The way along the oval, so that all puffs are equally long. It begins in front.
STEPS = 7200
_way = [0.0]
for _i in range(STEPS):
    _a = math.tau * (_i + 0.5) / STEPS - math.pi / 2
    _way.append(_way[-1] + math.hypot(RX * math.sin(_a), RY * math.cos(_a)))


def along(p):
    """The angle where `p` of the way round is behind you, 0 to 1."""
    want = p % 1.0 * _way[-1]
    i = min(max(bisect.bisect_right(_way, want) - 1, 0), STEPS - 1)
    return math.tau * (i + (want - _way[i]) / (_way[i + 1] - _way[i])) / STEPS - math.pi / 2


def out(a, by):
    """The place on the oval at this angle, and `by` further out."""
    nx, ny = math.cos(a) / RX, math.sin(a) / RY
    n = math.hypot(nx, ny)
    return math.cos(a) * RX + nx / n * by, math.sin(a) * RY + ny / n * by


def tall(a):
    """How high the rim is: low in front, where the cat gets in, and high behind its back."""
    t = (math.sin(a) + 1) / 2
    return 4.3 + 4.0 * t * t * (3 - 2 * t)


def seam(p):
    """How near to a seam between two puffs, 0 to 1. One puff looks at you from the middle."""
    u = p * PUFFS
    return abs(math.cos(math.pi * u)), u


def ring(i, j, n=700, m=56):
    p, b = i / n, math.tau * j / m
    a = along(p)
    s, u = seam(p)
    # cos is 0 at a seam: there the thread pulls it in.
    pull = 1 - 0.24 * math.exp(-(s / 0.17) ** 2) - 0.15 * (1 - s) ** 1.6
    high = tall(a)
    # Little gathers beside each seam.
    crease = math.exp(-(s / 0.45) ** 2) * 0.24 * math.sin(b * 11 + math.floor(u) * 1.7) * (s > 0.02)
    c, d = math.cos(b), math.sin(b)
    lump = noise.noise(Vector((math.cos(a) * 3.2, math.sin(a) * 3.2, b))) * 0.45
    x, y = out(a, c * ((6.0 + 0.3 * high) * pull + crease + lump))
    z = high * 0.95 + 0.4 + d * (high * pull + crease + lump)
    # It lies on the ground and gets flat there.
    z = z if z > 1.2 else 1.2 - (1.2 - z) * 0.25
    return (x, y, z)


v, f = grid(700, 56, ring)
rim = mesh("Rim", v, f, dyed)

# A cord runs round it at the foot of the rim.
def cord(i, j, n=900, m=20):
    p, b = i / n, math.tau * j / m
    a = along(p)
    s, _ = seam(p)
    r = 1.15 + 0.15 * math.sin(p * math.tau * 110 + b)
    x, y = out(a, (4.5 + 0.22 * tall(a)) * (1 - 0.13 * (1 - s) ** 1.6) + math.cos(b) * r)
    return (x, y, 1.2 + math.sin(b) * r)


v, f = grid(900, 20, cord)
mesh("Cord", v, f, piping)

# The soft inside, with a hollow where the cat lies.
N, M = 130, 640
def pad(i, j):
    p, a = i / N, math.tau * j / M
    x, y = math.cos(a) * (RX - 4.0) * p, math.sin(a) * (RY - 4.0) * p
    z = FLOOR + 1.4 * p ** 3 - 3.0 * max(0.0, p - 0.86) / 0.14
    # Curls of lambswool: little round heaps.
    d = noise.voronoi(Vector((x * 0.27 + noise.noise(Vector((x, y, 0)) * 0.3), y * 0.27, 0.3)))[0]
    z += 1.25 * math.sqrt(max(0.0, 1 - (d[0] / 0.8) ** 2)) + noise.noise(Vector((x, y, 5)) * 1.3) * 0.22
    return (x, y, z)


v = [pad(i, j) for i in range(N + 1) for j in range(M)]
f = [(i * M + j, i * M + (j + 1) % M, (i + 1) * M + (j + 1) % M, (i + 1) * M + j) for i in range(N) for j in range(M)]
inside = mesh("Inside", v, f, wool)


# The print of a paw on the puff that looks at you.
def dot(x, z, w, h):
    n, m = 24, 40
    def at(i, j):
        p, a = i / n, math.tau * j / m
        px, pz = x + math.cos(a) * w * p, z + math.sin(a) * h * p
        # Where the front of the rim is, and a little out of it.
        hit, spot, *_ = rim.ray_cast(Vector((px, -90, pz)), Vector((0, 1, 0)))
        return (px, (spot.y if hit else -RY - 7) - 0.45 * math.sqrt(max(0.0, 1 - p ** 4)) + 0.12, pz)
    v = [at(i, j) for i in range(n + 1) for j in range(m)]
    f = [(i * m + j, (i + 1) * m + j, (i + 1) * m + (j + 1) % m, i * m + (j + 1) % m) for i in range(n) for j in range(m)]
    mesh("Print", v, f, piping)


bpy.context.view_layer.update()
dot(0, 4.0, 1.9, 1.35)
for x, z in ((-2.6, 5.5), (-0.95, 6.6), (0.95, 6.6), (2.6, 5.5)):
    dot(x, z, 0.75, 0.85)

# Light as in `solid::light`: a big soft lamp up on the left, and some from everywhere.
def area(at, size, power, colour):
    l = bpy.data.lights.new("Lamp", "AREA")
    l.shape, l.size, l.energy, l.color = "DISK", size, power, colour
    o = bpy.data.objects.new("Lamp", l)
    o.location = at
    o.rotation_euler = (Vector((0, 0, 5)) - Vector(at)).to_track_quat("-Z", "Y").to_euler()
    scene.collection.objects.link(o)


area((-105, -85, 150), 90, 265000, (1.0, 0.96, 0.90))
area((120, -130, 60), 120, 60000, (0.92, 0.95, 1.0))
world = bpy.data.worlds.new("World")
scene.world = world
world.use_nodes = True
back = next(n for n in world.node_tree.nodes if n.type == "BACKGROUND")
back.inputs["Color"].default_value = (1.0, 0.97, 0.94, 1)
back.inputs["Strength"].default_value = 0.50

cam = bpy.data.cameras.new("Eye")
cam.type, cam.ortho_scale, cam.clip_end = "ORTHO", WIDE, 1000
eye = bpy.data.objects.new("Eye", cam)
way = Vector((0, -math.cos(ABOVE), math.sin(ABOVE)))
up = Vector((0, math.sin(ABOVE), math.cos(ABOVE)))
# The paws are UP units below the upper edge.
eye.location = Vector((0, 0, FLOOR)) + up * (UP - HIGH / 2) + way * 300
eye.rotation_euler = (math.pi / 2 - ABOVE, 0, 0)
scene.collection.objects.link(eye)
scene.camera = eye

r = scene.render
r.engine = "CYCLES"
r.resolution_x, r.resolution_y = round(WIDE * DOTS), round(HIGH * DOTS)
r.film_transparent = True
r.filter_size = 1.2
r.image_settings.file_format, r.image_settings.color_mode = "PNG", "RGBA"
r.filepath = OUT + ".all.png"
scene.view_settings.view_transform = "Standard"
c = scene.cycles
c.samples, c.use_denoising, c.transparent_max_bounces = LOOKS, True, 16
c.device = "CPU"
bpy.ops.render.render(write_still=True)


# Once more, and now only which dot belongs to the cloth.
def flat(name, v):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    t = m.node_tree
    t.nodes.clear()
    e, o = t.nodes.new("ShaderNodeEmission"), t.nodes.new("ShaderNodeOutputMaterial")
    e.inputs["Color"].default_value = (v, v, v, 1)
    t.links.new(e.outputs["Emission"], o.inputs["Surface"])
    return m


yes, no = flat("Yes", 1), flat("No", 0)
for o in scene.objects:
    if o.type == "MESH":
        o.data.materials[0] = yes if o == rim else no
c.samples, c.use_denoising = 64, False
r.filepath = OUT + ".mine.png"
bpy.ops.render.render(write_still=True)


def dots(path):
    i = bpy.data.images.load(path)
    i.colorspace_settings.name = "Non-Color"
    a = np.empty(len(i.pixels), dtype=np.float32)
    i.pixels.foreach_get(a)
    w, h = i.size
    bpy.data.images.remove(i)
    os.remove(path)
    return a.reshape(h, w, 4)


whole, mine = dots(OUT + ".all.png"), dots(OUT + ".mine.png")
much = np.clip(mine[..., 0], 0, 1) * (mine[..., 3] > 0)
plain, grey = whole.copy(), whole.copy()
plain[..., 3] *= 1 - much
grey[..., 3] *= much
grey[..., :3] = whole[..., 1:2]
both = np.concatenate([plain, grey], axis=1)
both[both[..., 3] < 0.5 / 255] = 0
h, w = both.shape[:2]
i = bpy.data.images.new("Both", w, h, alpha=True)
i.colorspace_settings.name = "Non-Color"
i.pixels.foreach_set(both.astype(np.float32).ravel())
i.filepath_raw, i.file_format = OUT, "PNG"
i.save()
print("done", OUT, c.device)

"""What the Blender scripts share. Run them with: blender -b --factory-startup --python art/wear.py -- OUT"""
import math
import os
import sys

import bpy
import numpy as np
from mathutils import Vector

HERE = os.path.dirname(os.path.abspath(__file__))
RES = os.path.join(os.path.dirname(HERE), "res")
ARGS = sys.argv[sys.argv.index("--") + 1:] if "--" in sys.argv else []


def fresh(samples=128):
    bpy.ops.wm.read_factory_settings(use_empty=True)
    s = bpy.context.scene
    s.render.engine = "CYCLES"
    prefs = bpy.context.preferences.addons["cycles"].preferences
    try:
        prefs.compute_device_type = "OPTIX"
        prefs.get_devices()
        for d in prefs.devices:
            d.use = d.type == "OPTIX"
        s.cycles.device = "GPU"
    except TypeError:
        s.cycles.device = "CPU"
    s.cycles.samples = samples
    s.cycles.use_denoising = True
    s.render.film_transparent = True
    s.render.filter_size = 1.5
    s.view_settings.view_transform = "Standard"
    s.render.image_settings.file_format = "PNG"
    s.render.image_settings.color_mode = "RGBA"
    s.render.image_settings.compression = 100
    s.world = bpy.data.worlds.new("w")
    return s


def lin(c):
    """0xrrggbb as light."""
    v = [(c >> s & 255) / 255 for s in (16, 8, 0)]
    return tuple(x / 12.92 if x <= 0.04045 else ((x + 0.055) / 1.055) ** 2.4 for x in v)


def mesh(name, verts, faces, smooth=True):
    m = bpy.data.meshes.new(name)
    m.from_pydata([tuple(v) for v in verts], [], [tuple(f) for f in faces])
    m.update()
    if smooth:
        m.polygons.foreach_set("use_smooth", [True] * len(m.polygons))
    o = bpy.data.objects.new(name, m)
    bpy.context.scene.collection.objects.link(o)
    return o


def grid(name, f, nu, nv, around=(True, False), caps=False):
    """A surface `f(u, v)` with u and v from 0 to 1, closed `around` one or both of them."""
    cu, cv = nu if around[0] else nu + 1, nv if around[1] else nv + 1
    vs = [f(i / nu, j / nv) for j in range(cv) for i in range(cu)]
    at = lambda i, j: (j % cv) * cu + i % cu
    fs = [(at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)) for j in range(nv) for i in range(nu)]
    if caps:
        fs.append([at(i, 0) for i in range(cu)][::-1])
        fs.append([at(i, cv - 1) for i in range(cu)])
    o = mesh(name, vs, fs)
    outwards(o)
    return o


def outwards(o):
    import bmesh
    b = bmesh.new()
    b.from_mesh(o.data)
    bmesh.ops.recalc_face_normals(b, faces=b.faces)
    b.to_mesh(o.data)
    b.free()


def tube(name, pts, r, sides=10, closed=False):
    """A round string through these points. `r` is a number, or one for every point."""
    pts = [Vector(p) for p in pts]
    n = len(pts)
    rs = r if hasattr(r, "__len__") else [r] * n
    up = None
    vs = []
    for i, p in enumerate(pts):
        a, b = (pts[(i - 1) % n], pts[(i + 1) % n]) if closed else (pts[max(i - 1, 0)], pts[min(i + 1, n - 1)])
        t = (b - a).normalized()
        if up is None:
            up = t.orthogonal().normalized()
        up = (up - t * up.dot(t)).normalized()
        side = t.cross(up)
        vs += [p + (up * math.cos(k / sides * math.tau) + side * math.sin(k / sides * math.tau)) * rs[i] for k in range(sides)]
    rows = n if closed else n - 1
    fs = [(i * sides + k, i * sides + (k + 1) % sides, (i + 1) % n * sides + (k + 1) % sides, (i + 1) % n * sides + k) for i in range(rows) for k in range(sides)]
    if not closed:
        fs.append(list(range(sides))[::-1])
        fs.append([(n - 1) * sides + k for k in range(sides)])
    o = mesh(name, vs, fs)
    outwards(o)
    return o


def ball(name, at, r, sub=4):
    bpy.ops.mesh.primitive_ico_sphere_add(subdivisions=sub, radius=1, location=(0, 0, 0))
    o = bpy.context.object
    o.name = name
    r = r if hasattr(r, "__len__") else (r, r, r)
    for v in o.data.vertices:
        v.co = Vector((v.co.x * r[0] + at[0], v.co.y * r[1] + at[1], v.co.z * r[2] + at[2]))
    o.data.polygons.foreach_set("use_smooth", [True] * len(o.data.polygons))
    return o


def modify(o, kind, **how):
    m = o.modifiers.new(kind, kind)
    for k, v in how.items():
        setattr(m, k, v)
    bpy.context.view_layer.objects.active = o
    bpy.ops.object.modifier_apply(modifier=m.name)
    return o


def box(name, at, size, bevel=0.2, segments=4):
    bpy.ops.mesh.primitive_cube_add(size=1, location=(0, 0, 0))
    o = bpy.context.object
    o.name = name
    for v in o.data.vertices:
        v.co = Vector([v.co[i] * size[i] + at[i] for i in range(3)])
    modify(o, "BEVEL", width=bevel, segments=segments, limit_method="NONE")
    o.data.polygons.foreach_set("use_smooth", [True] * len(o.data.polygons))
    return o


def smoothstep(a, b, x):
    t = min(max((x - a) / (b - a), 0), 1)
    return t * t * (3 - 2 * t)

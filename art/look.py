"""All the things to wear on one picture, to look at while working on them: KEEP=folder of wear.py, then -- PICTURE."""
import glob
import math
import os
import sys

import bpy
from mathutils import Vector

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from common import *  # noqa: E402,F403

COLOURS = dict(beanie=(0xd9534a, 0xf7edd6), straw=(0xe9c46a, 0xb5453c), bow=(0xe86a92, 0xb04a6c), tie=(0xe86a92, 0xf7edd6), bell=(0xf2b838, 0x3a2208), clasp=(0xf2b838, 0x8a5510), end=(0x3a7ca5, 0xf7edd6), knot=(0x3a7ca5, 0xf7edd6))
s = fresh(48)
for i, f in enumerate(sorted(glob.glob(os.path.join(os.environ["KEEP"], "*.blend")))):
    name = os.path.splitext(os.path.basename(f))[0]
    with bpy.data.libraries.load(f) as (a, b):
        b.objects = a.objects
    o = next(o for o in b.objects if o and o.type == "MESH")
    s.collection.objects.link(o)
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    n, l = m.node_tree.nodes, m.node_tree.links
    p = next(x for x in n if x.type == "BSDF_PRINCIPLED")
    p.inputs["Roughness"].default_value = 0.7
    t = n.new("ShaderNodeAttribute")
    t.attribute_name = "tint"
    x = n.new("ShaderNodeMix")
    x.data_type = "RGBA"
    c = [q for q in x.inputs if q.type == "RGBA"]
    for q, v in zip(c, COLOURS[name]):
        q.default_value = (*lin(v), 1)
    l.new(t.outputs["Fac"], x.inputs[0])
    l.new(next(q for q in x.outputs if q.type == "RGBA"), p.inputs["Base Color"])
    o.data.materials.clear()
    o.data.materials.append(m)
    box = [Vector(v) for v in o.bound_box]
    mid, big = sum(box, Vector()) / 8, max((a - b).length for a in box for b in box)
    k = 9.5 / big
    o.scale = (k, k, k)
    o.rotation_euler = (0, 0, math.radians(-62))
    o.location = Vector(((i % 4 - 1.5) * 9, 0, (0.5 - i // 4) * 9)) - o.rotation_euler.to_matrix() @ mid * k
sun = bpy.data.objects.new("sun", bpy.data.lights.new("sun", "SUN"))
sun.data.energy, sun.data.angle, sun.rotation_euler = 3, 0.4, (math.radians(50), 0, math.radians(-35))
s.collection.objects.link(sun)
s.world.use_nodes = True
g = next(n for n in s.world.node_tree.nodes if n.type == "BACKGROUND")
g.inputs["Strength"].default_value = 0.7
g.inputs["Color"].default_value = (1, 1, 1, 1)
cam = bpy.data.objects.new("cam", bpy.data.cameras.new("cam"))
cam.data.type, cam.data.ortho_scale = "ORTHO", 37
cam.location, cam.rotation_euler = (0, -60, 14), (math.radians(77), 0, 0)
s.collection.objects.link(cam)
s.camera = cam
s.render.film_transparent = False
s.render.resolution_x, s.render.resolution_y = 1400, 720
s.render.filepath = ARGS[0]
bpy.ops.render.render(write_still=True)

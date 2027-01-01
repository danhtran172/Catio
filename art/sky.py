"""The weather, for a cat to wear: a cloud that hangs over its head. Run it like `wear.py`. What rains out of it, and the suits that go with it, are made in `sky` in `src/dress.rs`."""
import os
import random
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import bpy  # noqa: E402
from kit import *  # noqa: E402,F403


def cloud():
    """Large puffs, and small ones strewn over them, but not below: there it is flat. Its origin is in the middle, above that."""
    big = [((0, 2.6, 0), 8.2), ((0.6, 0.4, -9.2), 6.5), ((0, 0.0, 9.6), 6.2), ((0.4, -1.8, -15.6), 4.5), ((0.6, -2.0, 15.6), 4.2), ((4.2, -1.4, -4.3), 6.2), ((4.4, -1.6, 5.0), 6.0), ((-1.5, 5.4, 4.5), 5.8), ((-4.5, -1.0, -5.0), 6.0), ((-4.5, -1.0, 5.0), 6.0)]
    rnd = random.Random(5)
    small = []
    for _ in range(4000):
        if len(small) >= 46:
            break
        c, q = rnd.choice(big)
        way = V(rnd.gauss(0, 1), rnd.gauss(0, 1), rnd.gauss(0, 1)).normalized()
        p = V(*c) + way * q * 0.93
        r = rnd.uniform(1.8, 3.1)
        if way.y < -0.15 or any((p - V(*c2)).length - q2 < -0.5 for c2, q2 in big if c2 != c) or any((p - o).length < (r + s) * 0.62 for o, s in small):
            continue
        small.append((p, r))

    def flat(p):
        # Pressed together below, in soft bulges.
        low = -4.4 - 0.5 * math.sin(p.z * 0.55) * math.cos(p.x * 0.5)
        return V(p.x, low - (low - p.y) * 0.22 if p.y < low else p.y, p.z)
    parts = [orb("puff", c, r, 5) for c, r in big + [(tuple(p), r) for p, r in small]]
    # One skin round all of them, and soft where two of them meet.
    bpy.ops.object.select_all(action="DESELECT")
    for o in parts:
        o.select_set(True)
    bpy.context.view_layer.objects.active = parts[0]
    bpy.ops.object.join()
    one = parts[0]
    modify(one, "REMESH", mode="VOXEL", voxel_size=0.42)
    modify(one, "SMOOTH", factor=0.6, iterations=7)
    return [ink(shape(one, flat), 0)], dict(voxel=0.45, reach=3.0, floor=0.1, inks=True)


THINGS = dict(cloud=cloud)
if __name__ == "__main__":
    run(THINGS, {})

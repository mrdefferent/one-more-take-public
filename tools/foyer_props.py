"""Run with blender -b -t 2 -P tools/foyer_props.py from the project root."""
import bpy
from math import pi, sin, cos
from pathlib import Path
from struct import pack

# Export quads in metres, converting Blender's Z-up coordinates to Bevy Y-up.
def export(name, faces):
    mesh = bpy.data.meshes.new(name)
    vertices = [(x, -z, y) for _, face in faces for x, y, z in face]
    mesh.from_pydata(vertices, [], [tuple(range(i, i+4)) for i in range(0,len(vertices),4)])
    assert not mesh.validate()
    obj = bpy.data.objects.new(name, mesh)
    bpy.context.collection.objects.link(obj)
    with Path('assets/models', name + '.quads').open('wb') as dest:
        for (color, _), poly in zip(faces, mesh.polygons, strict=True):
            dest.write(pack('<I', color))
            for i in poly.vertices:
                x, y, z = mesh.vertices[i].co
                dest.write(pack('<fff', x, z, -y))

leaves = []
for j in range(22):
    angle = j*2.39996
    length = .73 - .018*j
    height = .37 + .034*j
    color = [0x507451, 0x829453, 0x456446, 0x779460][j%4]
    def leaf(t, side):
        w = side*(.004+.082*sin(pi*t)**.8)
        u = length*t
        h = .557 + height*t + .32*sin(pi*t) - .35*abs(w)
        return u*cos(angle)-w*sin(angle), h, u*sin(angle)+w*cos(angle)
    for i in range(8):
        t, u = i/8, (i+1)/8
        for s in (-1,0):
            leaves.append((color if s else color+0x101508,
                           [leaf(t,s),leaf(u,s),leaf(u,s+1),leaf(t,s+1)]))
export('aspidistra',leaves)

shade = []
profile = [(-.189,.045),(-.182,.087),(-.158,.112),(-.131,.115),(.131,.115),(.158,.112),(.182,.087),(.189,.045)]
def point(p,i):
    x,r=p
    a = (i/16-.5)*pi
    return x,r*cos(a),r*sin(a)
for j,(a,b) in enumerate(zip(profile,profile[1:])):
    for i in range(16):
        c = 0xcea466 if j in (0,6) else [0x2c9861,0x398560,0x166444,0x125941][min(3,i//4)]
        shade.append((c,[point(a,i),point(b,i),point(b,i+1),point(a,i+1)]))
export('opal',shade)

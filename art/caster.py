"""Rebuild the Rift induction gauntlet with blender -b -t 4 -P art/caster.py."""
from math import cos, sin, pi
from pathlib import Path
from collections import defaultdict
import bpy
from mathutils import Vector, Euler

root = Path(__file__).resolve().parent
bpy.ops.wm.read_factory_settings(use_empty=True)
scene = bpy.context.scene
bpy.context.preferences.filepaths.save_version = 0
parts = defaultdict(lambda: ([], []))


def finish(name, rgb, metallic, rough, lum=0.0):
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    mat.diffuse_color = (*rgb, 1)
    bs = mat.node_tree.nodes.get('Principled BSDF').inputs
    bs['Base Color'].default_value = (*rgb, 1)
    bs['Metallic'].default_value = metallic
    bs['Roughness'].default_value = rough
    bs['Emission Color'].default_value = (*rgb, 1)
    bs['Emission Strength'].default_value = lum
    return mat


void = finish('Vulcanized carbon', (.008, .011, .019), .1, .41, .1)
ink = finish('Graphite', (.038, .057, .086), .46, .31, .13)
steel = finish('Brushed titanium', (.22, .29, .37), .72, .28, .075)
shell = finish('Ceramic', (.48, .55, .62), .29, .31, .12)
orange = finish('Signal orange', (.95, .135, .008), .23, .36, .4)
blue = finish('Phase plasma', (.002, .68, 1), .08, .25, 4)
white = finish('Arc', (.38, .95, 1), .05, .26, 7)
lamp = finish('Charge indicator', (1, .19, .01), .12, .23, 4)


def shape(mat, verts, faces, bevel):
    vs, fs = parts[mat, bevel]
    off = len(vs)
    vs.extend(verts)
    fs.extend(tuple(off + v for v in f) for f in faces)


def panel(mat, pos, dims, cut=.002, rot=(0, 0, 0)):
    a, b, c = (d / 2 for d in dims)
    m = Euler(rot).to_matrix()
    vs = [Vector(pos) + m @ Vector((x, y, z)) for z in [-c, c]
          for x, y in [(-a, -b), (a, -b), (a, b), (-a, b)]]
    shape(mat, vs, [(3, 2, 1, 0), (4, 5, 6, 7)] +
          [(i, (i+1)%4, (i+1)%4+4, i+4) for i in range(4)], cut)


def collar(mat, y, depth, radius, bore=0, n=12, cut=.001, z=.015, x=0):
    # The profile wraps around the induction axis in the XZ plane.
    vs, fs = [], []
    for i in range(n):
        t = (i+.5)*2*pi/n
        for r, h in [(radius, -1), (radius, 1), (bore, 1), (bore, -1)]:
            vs.append((x+r*sin(t), y+h*depth/2, z+r*cos(t)))
        for j in range(4):
            if bore == 0 and j != 0:
                continue
            k, l = i*4, ((i+1)%n)*4
            fs.append((k+j, l+j, l+(j+1)%4, k+(j+1)%4))
    if not bore:
        vs = [v for i, v in enumerate(vs) if i % 4 < 2]
        fs = [tuple(i//4*2+i%4 for i in f) for f in fs]
        fs.extend([tuple(range(2*n-2, -1, -2)), tuple(range(1, 2*n, 2))])
    shape(mat, vs, fs, cut)


# Recessed grip, collar and launch cradle
panel(void, (0,-.265,-.116), (.117,.144,.164), .019, (.22,0,0))
for i in range(5):
    panel(ink, (0,-.26+i*.005,-.172+i*.022), (.13,.153,.014), .004, (.22,0,0))
panel(steel,(0,-.265,-.194), (.137,.167,.034),.009,(.22,0,0))
panel(ink,(0,.032,-.09),(.135,.758,.065),.018)
panel(void,(0,.025,-.124),(.082,.53,.025),.008)
collar(void,-.256,.357,.128,n=8,cut=.009)
collar(ink,-.289,.257,.146,n=8,cut=.009)
collar(steel,-.162,.022,.143,n=8,cut=.003)
collar(orange,-.139,.022,.139,n=8)
collar(ink,-.109,.036,.148,n=8,cut=.004)
collar(void,-.079,.028,.114)
collar(blue,-.065,.012,.109,n=32)
collar(steel,-.049,.018,.112,n=16)
collar(ink,-.027,.029,.101)
collar(blue,.112,.259,.046,n=20)
for i in range(8):
    a=i*pi/4
    panel(white, (.048*sin(a),.115,.015+.048*cos(a)),(.008,.258,.007),.001,(0,a,0))
for i in range(3):
    y=.027+i*.081
    collar(steel,y,.027,.099,.075,24,.002)
    collar(ink,y,.021,.108,.096,24)
    collar(blue,y,.01,.11,.106,24,0)
    collar(blue,y,.023,.08,.067,24,0)
    for j in range(4):
        a=pi/4+j*pi/2
        panel(ink,(.106*sin(a),y,.015+.106*cos(a)),(.036,.045,.027),.004,(0,a,0))

# Floating split crown
collar(ink,.253,.045,.13,.059,12,.004)
collar(blue,.287,.019,.127,.064,24)
collar(void,.317,.043,.134,.072,12,.005)
collar(steel,.352,.022,.128,.084,12,.002)
collar(blue,.371,.012,.116,.083,24)
collar(ink,.403,.05,.119,.08,12,.004)
collar(blue,.439,.016,.106,.075,24)
collar(steel,.462,.027,.111,.086,12,.002)
for s in (-1,1):
    panel(ink,(s*.123,.096,-.023),(.042,.47,.055),.009)
    panel(steel,(s*.144,.097,-.026),(.012,.382,.03),.005)
    panel(blue,(s*.151,.094,-.026),(.003,.293,.006),0)
    panel(ink,(s*.107,.361,.092),(.065,.259,.084),.013,(-.045,0,0))
    panel(shell,(s*.113,.372,.121),(.059,.236,.048),.011,(-.045,0,0))
    panel(orange,(s*.112,.322,.144),(.057,.038,.007),.002,(-.045,0,0))
    panel(blue,(s*.077,.375,.098),(.009,.234,.021))
    for j in range(4):
        panel(void,(s*.114,.373+j*.022,.146-j*.001),(.032,.01,.004),.001,(-.045,0,s*.29))
    panel(steel,(s*.118,.355,-.058),(.057,.232,.088),.011,(.08,0,0))
    panel(ink,(s*.131,.372,-.067),(.047,.251,.054),.01,(.08,0,0))
    panel(orange,(s*.13,.405,-.042),(.035,.11,.013),.004,(.08,0,0))

# Shoulder plates with vents and inlaid fins
for s in (-1,1):
    panel(steel,(s*.136,-.298,.015),(.029,.249,.137),.012)
    panel(ink,(s*.149,-.302,.013),(.018,.193,.095),.007)
    for i in range(6):
        panel(orange if i<2 else void,(s*.158,-.37+.026*i,.015),(.006,.014,.069),.001,(-.33,0,0))
    panel(shell,(s*.094,-.3,.109),(.12,.251,.046),.011,(0,s*pi/4,0))
    panel(orange,(s*.11,-.229,.125),(.102,.041,.008),.002,(0,s*pi/4,0))
    panel(void,(s*.104,-.34,.132),(.057,.099,.009),.003,(0,s*pi/4,0))
    for i in range(4):
        panel(steel,(s*.108,-.37+.02*i,.136),(.048,.008,.008),.001,(0,s*pi/4,0))
    panel(ink,(s*.046,-.284,.153),(.027,.329,.034),.005)
    panel(blue,(s*.046,-.263,.17),(.009,.197,.004),.001)
    for i in range(3):
        panel(lamp,(s*.046,-.394-.016*i,.17),(.011,.008,.004),0)
panel(void,(0,-.292,.154),(.06,.327,.024),.004)
for i in range(9):
    panel(steel,(0,-.197-i*.025,.166),(.044,.013,.007),.001)

# Rear power dial
collar(void,-.439,.047,.137,n=8,cut=.004)
collar(steel,-.465,.017,.115,.093,16)
collar(ink,-.476,.018,.102,n=24,cut=.003)
collar(blue,-.487,.005,.08,.073,48,0)
collar(void,-.489,.009,.069,n=32)
for i in range(32):
    t = i*pi/16
    panel(lamp if i in (0,1,31) else steel,(.091*sin(t),-.486,.015+.091*cos(t)),(.006,.004,.012 if i%4==0 else .006),.0006,(0,t,0))
for s in (-1,1):
    for i in range(2):
        panel(blue,(s*.016,-.496,.012+.022*i),(.036,.004,.008),.0005,(0,s*.46,0))
for i in range(4):
    t=pi/4+i*pi/2
    collar(steel,-.466,.012,.009,n=6,x=.121*sin(t),z=.015+.121*cos(t))

# Bake the bevels and combine geometry by finish to limit draw calls.
groups = defaultdict(list)
for (mat, cut), (verts, faces) in parts.items():
    mesh = bpy.data.meshes.new(mat.name)
    mesh.from_pydata(verts, [], faces)
    mesh.update()
    obj = bpy.data.objects.new(mat.name, mesh)
    scene.collection.objects.link(obj)
    obj.data.materials.append(mat)
    bpy.context.view_layer.objects.active = obj
    if cut:
        mod = obj.modifiers.new('Edge chamfer', 'BEVEL')
        mod.width = cut
        mod.segments = 1
        mod.angle_limit = .55
        bpy.ops.object.modifier_apply(modifier=mod.name)
    groups[mat].append(obj)
for mat, group in groups.items():
    bpy.ops.object.select_all(action='DESELECT')
    for obj in group:
        obj.select_set(True)
    bpy.context.view_layer.objects.active = group[0]
    bpy.ops.object.join()
    group[0].name = mat.name
bpy.ops.object.select_all(action='DESELECT')
bpy.ops.wm.save_as_mainfile(filepath=str(root/'caster.blend'),compress=True)
bpy.ops.export_scene.gltf(filepath=str(root.parent/'assets'/'caster.glb'),
    export_format='GLB',export_yup=True,export_animations=False)

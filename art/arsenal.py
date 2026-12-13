"""Generate Nova and Arc with blender -b -t 4 -P art/arsenal.py."""
import sys
from collections import defaultdict
from math import cos, sin, pi, tau
from pathlib import Path

import bpy
import bmesh
from mathutils import Euler, Vector

ROOT = Path(__file__).resolve().parent
FACETS = defaultdict(lambda: ([], []))


def surface(name, rgb, metal, gloss, glow=.10):
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    mat.diffuse_color = (*rgb, 1)
    bsdf = mat.node_tree.nodes["Principled BSDF"].inputs
    bsdf["Base Color"].default_value = (*rgb, 1)
    bsdf["Metallic"].default_value = metal
    bsdf["Roughness"].default_value = gloss
    bsdf["Emission Color"].default_value = (*rgb, 1)
    bsdf["Emission Strength"].default_value = glow
    return mat


def shape(mat, verts, faces, bevel=0):
    vs, fs = FACETS[mat, bevel]
    start = len(vs)
    vs.extend(verts)
    fs.extend(tuple(start + i for i in f) for f in faces)


def box(mat, pos, size, cut=.002, rot=(0,0,0)):
    m = Euler(rot).to_matrix()
    q = Vector(pos)
    w,d,h = [e*.5 for e in size]
    vs = [q + m @ Vector((x,y,z)) for z in [-h,h]
          for x,y in [(-w,-d), (w,-d), (w,d), (-w,d)]]
    shape(mat,vs,[(0,3,2,1), (4,5,6,7)] +
          [(i,(i+1)%4,(i+1)%4+4,i+4) for i in range(4)],cut)


def ring(mat,y,rad,thick,inner=0,n=12,x=0,z=0,edge=.001,turn=0):
    profile = [(rad,-1), (rad,1)]
    if inner:
        profile += [(inner,1),(inner,-1)]
    vs,fs = [],[]
    k = len(profile)
    for i in range(n):
        t = (i+.5)*tau/n+turn
        for j,(r,h) in enumerate(profile):
            vs.append((x+r*sin(t),y+thick*.5*h,z+r*cos(t)))
            if j==0 or inner:
                a,b = i*k, ((i+1)%n)*k
                fs.append((a+j, b+j, b+(j+1)%k, a+(j+1)%k))
    if not inner:
        fs += [tuple(range(0,2*n,2)),tuple(range(1,2*n,2))]
    shape(mat,vs,fs,edge)


def crystal(mat,base,tip,r,twist=.2,n=5):
    p,q = Vector(base),Vector(tip)
    axis = (q-p).normalized()
    u = axis.orthogonal().normalized()
    v = u.cross(axis)
    vs, fs = [p,q],[]
    for i in range(n):
        t=twist+tau*i/n
        vs.append(p.lerp(q,.38+.09*sin(i*13)) + r*(u*cos(t)+v*sin(t)))
        j = 2+(i+1)%n
        fs.extend([(0,2+i,j),(1,j,2+i)])
    shape(mat,vs,fs)


def bridge(mat,points,width,depth,cut):
    # Each section sets the spine and two dimensions of a swept plate.
    vs,fs = [],[(3,2,1,0)]
    for k,(x,y,z) in enumerate(points):
        w,h=width[k]/2,depth[k]/2
        vs.extend((x+dx,y,z+dz) for dx,dz in [(-w,-h),(w,-h),(w,h),(-w,h)])
        if k:
            for i in range(4):
                a,b = (k-1)*4+i,(k-1)*4+(i+1)%4
                fs.append((a,b,b+4,a+4))
    fs.append(tuple(range(len(vs)-4,len(vs))))
    shape(mat,vs,fs,cut)


def stroke(mat,a,b,w):
    d=Vector(b)-Vector(a)
    box(mat,(Vector(a)+Vector(b))*.5,(w,w,d.length+.001),0,
        d.to_track_quat('Z','Y').to_euler())


def harness():
    box(carbon,(0,-.283,-.116),(.117,.167,.163),.02,(.25,0,0))
    for i in range(5):
        box(ink,(0,-.296+i*.005,-.174+i*.022),(.127,.171,.013),.004,(.25,0,0))
    box(steel,(0,-.296,-.185),(.125,.166,.031),.007,(.25,0,0))
    box(ink,(0,-.14,-.085),(.126,.44,.068),.013)
    box(carbon,(0,-.185,-.116),(.077,.318,.028),.005)


def nova():
    harness()
    ring(carbon,-.207,.146,.47,n=10,edge=.009)
    ring(ink,-.308,.163,.291,n=10,edge=.008)
    for y,r,t,m in [(-.469,.142,.033,steel),(-.451,.157,.023,ink),
                    (-.423,.166,.012,ember),(-.397,.172,.036,chrome),
                    (-.194,.171,.038,chrome),(-.165,.167,.011,ember),
                    (-.135,.163,.035,ink),(-.092,.14,.023,steel),
                    (-.064,.143,.012,hot),(-.029,.156,.038,ink)]:
        ring(m,y,r,t,n=10,edge=.002)
    for i in range(10):
        a=tau*i/10
        def scale(m,r,y,w,d,h,cut=.002):
            box(m,(r*sin(a),y,r*cos(a)),(w,d,h),cut,(0,a,0))
        scale(ruby,.153,-.294,.088,.167,.019,.005)
        scale(carbon,.165,-.294,.068,.146,.011)
        for j in range(5):
            scale(ember if j<3 else steel,.171,-.24-.026*j,.05,.012,.004,.0006)
        scale(ink,.153,-.104,.035,.105,.029)
    ring(carbon,-.484,.115,.023,n=10)
    ring(ember,-.495,.086,.004,.079,n=10)
    ring(ink,-.496,.075,.006,n=10)
    for j in (-1,1):
        stroke(hot,(0,-.499,.045),(j*.041,-.499,-.028),.006)
        stroke(ember,(0,-.499,-.045),(j*.021,-.499,-.009),.005)
    # The open middle reveals a volcanic lattice between the two housings.
    ring(ember,.071,.074,.147,n=8)
    for i in range(9):
        a=tau*i/9
        def at(y,r,offset=0):
            return (r*sin(a+offset),y,r*cos(a+offset))
        crystal(hot,at(-.043,.056),at(.156,.125,.29),.032)
        crystal(ruby,at(-.07,.09),at(.161,.179,.19),.037)
        crystal(ember,at(-.04,.107),at(.102,.169,-.09),.028)
    ring(ink,.175,.176,.091,n=10,edge=.009)
    ring(chrome,.215,.172,.025,n=10)
    ring(ember,.141,.169,.014,n=10)
    for i in range(3):
        a=tau*i/3+pi/3
        x,z=.098*sin(a),.098*cos(a)
        for m,y,r,t,inside in [(carbon,.322,.087,.21,0),(ruby,.279,.09,.071,0),
                              (ember,.322,.088,.012,0),(ink,.373,.09,.072,0),
                              (chrome,.418,.085,.032,.058),(hot,.429,.065,.012,.046),
                              (ink,.46,.08,.053,.053),(ember,.47,.055,.044,.041),
                              (chrome,.489,.073,.021,.046)]:
            ring(m,y,r,t,inside,n=8,x=x,z=z,edge=.002)
        for s in (-1,1):
            box(steel,(x+s*.033,.352,z+.079),(.019,.123,.011),.002)
    for s in (-1,1):
        box(ink,(s*.144,.092,-.046),(.047,.202,.064),.011)
        box(chrome,(s*.167,.079,-.049),(.014,.164,.033),.003)
        for i in range(3):
            box(ember,(s*.175,.03+.03*i,-.05),(.004,.012,.017),.001,(-.3,0,0))
        box(ink,(s*.069,-.031,.143),(.055,.201,.043),.009,(-.11,0,0))
        crystal(chrome,(s*.067,-.041,.135),(s*.086,.187,.193),.032)
        box(ember,(s*.066,-.083,.17),(.015,.076,.005),.001,(-.11,0,0))


def arc():
    harness()
    ring(carbon,-.29,.112,.372,n=8)
    ring(ink,-.29,.129,.285,n=8,edge=.012)
    ring(chrome,-.456,.116,.062,n=8,edge=.006)
    ring(ink,-.476,.097,.028,n=8,edge=.004)
    ring(ember,-.49,.075,.016,.062,n=8)
    ring(carbon,-.492,.06,.013,n=8)
    stroke(hot,(-.021,-.500,-.03),(.021,-.500,.03),.005)
    for y,r,t,m in [(-.425,.132,.015,ember),(-.192,.136,.021,steel),
                    (-.17,.137,.013,hot),(-.138,.143,.044,ink),
                    (-.101,.131,.024,chrome),(-.084,.118,.014,ember)]:
        ring(m,y,r,t,n=8)
    box(carbon,(0,-.288,.117),(.102,.244,.024),.005)
    for i in range(7):
        box(ember if i<5 else steel,(0,-.22-.026*i,.132),(.056,.012,.006),.001)
    for s in (-1,1):
        box(chrome,(s*.09,-.297,.088),(.081,.213,.023),.005,(0,s*.785,0))
        box(ember,(s*.101,-.286,.099),(.011,.152,.005),.001,(0,s*.785,0))
        box(ruby,(s*.129,-.294,0),(.023,.215,.09),.008)
        box(carbon,(s*.14,-.294,0),(.01,.135,.061),.003)
        for j in range(4):
            box(steel,(s*.145,-.335+.028*j,0),(.005,.014,.047),.001,(-.44,0,0))
        # Ceramic tines cradle an open energy well.
        rail=[(s*x,y,z) for x,y,z in [(.092,-.171,0),(.135,-.039,.003),
                (.148,.216,.035),(.112,.412,.058),(.088,.498,.087)]]
        w=[.059,.069,.055,.043,.014]
        bridge(ink,rail,w,[.163,.144,.119,.091,.016],.009)
        bridge(chrome,[(x,y,z+h) for (x,y,z),h in zip(rail,[.073,.07,.056,.044,.008])],
               w,[.054,.048,.035,.025,.005],.008)
        bridge(ember,[(x-s*h,y,z) for (x,y,z),h in zip(rail,[.029,.035,.028,.021,.008])],
               [.009,.013,.012,.01,.004],[.078,.067,.05,.035,.01],.002)
        bridge(ember,[(x+s*h,y,z) for (x,y,z),h in zip(rail,[.029,.035,.028,.021,.008])],
               [.006,.009,.008,.006,.002],[.011,.016,.014,.012,.005],.001)
        for j in range(5):
            box(ruby,(s*(.137+j*.0024),.003+j*.042,.091+j*.004),(.062,.014,.014),.003,(.15,0,0))
        for i in range(3):
            box(steel,(s*(.142+i*.007),.013+i*.084,-.03+i*.01),(.069,.022,.061),.004)
        crystal(chrome,(s*.139,.224,.001),(s*.149,.454,-.049),.026)
        crystal(ember,(s*.143,.236,.012),(s*.149,.433,-.027),.013)
    # Alternating facets and zigzags mark the free-floating charge.
    ring(ink,.027,.109,.032,.093,n=16,z=.026)
    ring(ember,.033,.099,.014,.09,n=16,z=.026)
    ring(steel,.286,.106,.021,.095,n=16,z=.039)
    ring(hot,.283,.098,.011,.093,n=16,z=.039)
    crystal(ember,(0,-.077,.021),(0,.369,.064),.061,n=7)
    crystal(hot,(0,.003,.067),(0,.304,.087),.031,n=5)
    for i in range(6):
        ps=[]
        for j in range(10):
            a=i*tau/6+j*.55
            r=(.066+.016*sin(4*j+2*i))*sin(.255*j+.33)
            ps.append((r*sin(a),-.05+.051*j,.038+.004*j+r*cos(a)))
        for a,b in zip(ps,ps[1:]):
            stroke(hot if i%2 else ember,a,b,.004 if i%2 else .007)


def bake(name):
    scene = bpy.context.scene
    groups = defaultdict(list)
    for (mat,cut),(verts,faces) in FACETS.items():
        mesh=bpy.data.meshes.new(mat.name)
        mesh.from_pydata(verts,[],faces)
        bm=bmesh.new()
        bm.from_mesh(mesh)
        bmesh.ops.recalc_face_normals(bm,faces=bm.faces[:])
        bm.to_mesh(mesh)
        bm.free()
        obj=bpy.data.objects.new(mat.name,mesh)
        scene.collection.objects.link(obj)
        mesh.materials.append(mat)
        bpy.context.view_layer.objects.active=obj
        if cut:
            mod=obj.modifiers.new("Chamfer","BEVEL")
            mod.width=cut
            mod.segments=1
            mod.angle_limit=.52
            bpy.ops.object.modifier_apply(modifier=mod.name)
        groups[mat].append(obj)
    for mat,objects in groups.items():
        bpy.ops.object.select_all(action='DESELECT')
        for obj in objects:
            obj.select_set(True)
        bpy.context.view_layer.objects.active=objects[0]
        if len(objects)>1:
            bpy.ops.object.join()
        objects[0].name=mat.name
    bpy.ops.object.select_all(action='DESELECT')
    bpy.ops.wm.save_as_mainfile(filepath=str(ROOT/f'{name}.blend'),compress=True)
    bpy.ops.export_scene.gltf(filepath=str(ROOT.parent/'assets'/f'{name}.glb'),
        export_format='GLB',export_yup=True,export_animations=False)


def preview(name,folder):
    scene=bpy.context.scene
    scene.render.engine='CYCLES'
    scene.cycles.samples=6
    scene.render.resolution_x=760
    scene.render.resolution_y=540
    scene.render.resolution_percentage=100
    scene.world=bpy.data.worlds.new('Night')
    scene.world.color=(.013,.018,.041)
    for p,color in [((-.9,-.7,1.4),(.64,.79,1.)),((.9,.5,.5),(.95,.34,.24))]:
        bpy.ops.object.light_add(type='AREA',location=p)
        light=bpy.context.object
        light.rotation_euler=(-Vector(p)).to_track_quat('-Z','Y').to_euler()
        light.data.color=color
        light.data.energy=42
        light.data.size=1.26
    bpy.ops.object.camera_add(location=(-.73,-1.22,.87))
    cam=scene.camera=bpy.context.object
    cam.rotation_euler=(-cam.location).to_track_quat('-Z','Y').to_euler()
    cam.data.lens=46
    scene.render.filepath=str(folder/f'{name}.png')
    bpy.ops.render.render(write_still=True)


for name,model in [('nova',nova),('arc',arc)]:
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.context.preferences.filepaths.save_version=0
    FACETS.clear()
    carbon=surface('Carbon',(.006,.009,.019),.32,.4)
    ink=surface('Graphite',(.035,.055,.088),.58,.32)
    steel=surface('Gunmetal',(.185,.235,.29),.67,.3)
    if name=='nova':
        chrome=surface('Oxidized brass',(.71,.29,.069),.6,.34,.18)
        ruby=surface('Obsidian',(.3,.032,.009),.34,.29,.24)
        ember=surface('Magma',(1,.067,.003),.1,.23,3.6)
        hot=surface('Sun',(1,.47,.026),.1,.24,6.8)
    else:
        chrome=surface('Porcelain',(.63,.68,.79),.41,.28,.16)
        ruby=surface('Amethyst',(.22,.043,.49),.42,.36,.35)
        ember=surface('Corona',(.34,.008,1),.1,.26,4.3)
        hot=surface('Plasma',(.78,.42,1),.1,.22,7)
    model()
    bake(name)
    if '--preview' in sys.argv:
        preview(name,Path(sys.argv[sys.argv.index('--preview')+1]))

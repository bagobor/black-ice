"""Rebuild both game props with blender -b -P art/containers.py."""
from math import cos, sin, pi, tau
from pathlib import Path
from collections import defaultdict
import bpy
import bmesh
from mathutils import Vector, Matrix

ROOT = Path(__file__).resolve().parent.parent
parts = defaultdict(lambda: ([], []))
frame = Matrix.Identity(3)


def start():
    global frame
    frame = Matrix.Identity(3)
    parts.clear()
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.context.preferences.filepaths.save_version = 0


def surface(name, color, metallic=.45, glow=.15):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    m.diffuse_color = (*color,1)
    inputs = m.node_tree.nodes['Principled BSDF'].inputs
    inputs['Base Color'].default_value = m.diffuse_color
    inputs['Metallic'].default_value = metallic
    inputs['Roughness'].default_value = .34
    inputs['Emission Color'].default_value = m.diffuse_color
    inputs['Emission Strength'].default_value = glow
    return m


def shape(m, points, faces):
    vertices, polygons = parts[m]
    offset = len(vertices)
    vertices.extend(frame @ Vector(p) for p in points)
    polygons.extend(tuple(offset + i for i in face) for face in faces)


def loft(m, rows):
    n = len(rows[0])
    faces = [tuple(range(n))]
    for k in range(1,len(rows)):
        for i in range(n):
            a, b = k*n+i, k*n+(i+1)%n
            faces.append((a-n,b-n,b,a))
    faces.append(tuple(range(n*(len(rows)-1),n*len(rows))))
    shape(m, [p for row in rows for p in row], faces)


def panel(m, x, h, d, width, height, depth, cut=0., bevel=0.):
    def contour(level, inset):
        a,b=width/2-inset,height/2-inset
        c=max(cut-inset*.5,0.)
        corners=[(-a+c,-b),(a-c,-b),(a,-b+c),(a,b-c),
                 (a-c,b),(-a+c,b),(-a,b-c),(-a,-b+c)]
        return [(x+i,-d-level,h+j) for i,j in (corners if c else corners[::2])]
    rows=[contour(-depth/2,0.)]
    if bevel:
        rows.append(contour(depth/2-bevel,0.))
    rows.append(contour(depth/2,bevel))
    loft(m,rows)


def stripe(m, a, b, d, width, taper=1.):
    a,b=Vector(a),Vector(b)
    v=b-a
    u=Vector((-v.y,v.x)).normalized()*(width/2)
    shape(m, [(p.x,-d,p.y) for p in [a-u,b-taper*u,b+taper*u,a+u]],[(0,1,2,3)])


def ring(m, levels, n=6, rotation=pi/6):
    loft(m, [[(r*sin(rotation+i*tau/n),-r*cos(rotation+i*tau/n),z)
              for i in range(n)] for z,r in levels])


def write(name):
    for material,(vertices,polygons) in parts.items():
        mesh=bpy.data.meshes.new(material.name)
        mesh.from_pydata(vertices,[],polygons)
        bm=bmesh.new()
        bm.from_mesh(mesh)
        bmesh.ops.recalc_face_normals(bm,faces=list(bm.faces))
        bmesh.ops.triangulate(bm,faces=list(bm.faces))
        bm.to_mesh(mesh)
        bm.free()
        mesh.update()
        mesh.materials.append(material)
        bpy.context.collection.objects.link(bpy.data.objects.new(material.name,mesh))
    bpy.ops.wm.save_as_mainfile(filepath=str(ROOT/'art'/f'{name}.blend'))
    bpy.ops.export_scene.gltf(filepath=str(ROOT/'assets'/f'{name}.glb'),export_format='GLB',export_yup=True)


def cargo():
    global frame
    start()
    shell=surface("Cargo_Shell",(.081,.107,.177))
    corners=surface("Cargo_Corners",(.29,.375,.485),.59,.21)
    gaskets=surface("Cargo_Seals",(.009,.016,.032),.17)
    plate=surface("Cargo_Panels",(.16,.213,.29),.57)
    light=surface("Cargo_Light",(.002,.717,1.),.2,3.9)
    cross=surface("Cargo_Cross",(.107,1.,.85),.08,6.4)
    silver=surface("Cargo_Etch",(.62,.778,.79),.52,.27)
    amber=surface("Cargo_Latch",(.923,.225,.018),.49,.32)
    # The central chassis shares a footprint with the lower and upper shock frames.
    hull=[(-.498,-.646),(.498,-.646),(.646,-.498),(.646,.498),
          (.498,.646),(-.498,.646),(-.646,.498),(-.646,-.498)]
    loft(shell,[[(x,y,z) for x,y in hull] for z in [.043,1.373]])
    for low,high in [(.0,.305),(1.148,1.397)]:
        loft(gaskets,[[(x*r,y*r,z) for x,y in hull]
                      for z,r in [(low,.98),(low+.056,1.066),(high-.053,1.066),(high,.98)]])
    for side in range(4):
        frame=Matrix.Rotation(side*pi/2,3,"Z")
        panel(plate,0,.718,.667,1.136,.818,.08,.1,.025)
        panel(gaskets,0,.718,.706,.743,.738,.031,.163,.009)
        panel(shell,0,.718,.721,.684,.681,.016,.152)
        for dx in [-1,1]:
            # Stackable corner bumpers with worn faces and tiny orientation marks.
            for h in [.176,1.274]:
                panel(corners,dx*.515,h,.662,.45,.337,.146,.058,.031)
                panel(shell,dx*.515,h,.705,.245,.174,.057,.038,.013)
                panel(silver,dx*.515,h,.736,.066,.066,.003,.019)
                panel(gaskets,dx*.515,h,.7385,.035,.016,.003)
                for k in range(3):
                    a=dx*(.404+k*.019)
                    stripe(silver,(a,h+.125),(a+dx*.025,h+.084),.739,.005,.14)
            panel(corners,.61*dx,.723,.639,.161,.85,.108,.035,.018)
            panel(gaskets,.61*dx,.723,.696,.09,.67,.017,.026)
            panel(light,.61*dx,.723,.706,.036,.562,.012,.01)
            for k in range(5):
                z=.51+k*.096
                panel(gaskets,dx*.466,z,.71,.129,.044,.012,.018)
                stripe(silver,(.42*dx,z-.024),(.496*dx,z-.024),.718,.005)
            for dz in [-1,1]:
                stripe(light,(.11*dx,.718+.299*dz),(.174*dx,.718+.299*dz),.731,.014)
                stripe(light,(.174*dx,.718+.299*dz),(.299*dx,.718+.174*dz),.731,.014)
                panel(plate,dx*.251,.724+dz*.545,.695,.093,.169,.052,.022,.012)
        for h in [.178,1.274]:
            panel(shell,0,h,.68,.58,.24,.046,.044,.012)
            panel(gaskets,0,h,.715,.362,.119,.026,.022)
            for k in [-1,0,1]:
                panel(amber if k==0 else light,k*.09,h,.73,.064,.038,.008,.006)
        panel(cross,0,.718,.734,.16,.5,.011,.016)
        for dx in [-.165,.165]:
            panel(cross,dx,.718,.734,.17,.16,.011,.014)
    # The top inset stays legible when viewed from a balcony.
    frame=Matrix.Rotation(-pi/2,3,'X')
    panel(plate,0,0,1.408,1.13,1.13,.068,.132,.014)
    panel(gaskets,0,0,1.44,.81,.81,.008,.133)
    panel(light,0,0,1.447,.155,.58,.006,.013)
    for dx in [-.184,.184]:
        panel(light,dx,0,1.447,.211,.155,.006,.012)
    write('cargo')


def flux():
    global frame
    start()
    cage=surface("Flux_Cage",(.028,.029,.067),.63,.093)
    caps=surface("Flux_Caps",(.22,.222,.284),.73,.16)
    amber=surface("Flux_Hatch",(.96,.39,.013),.45,.72)
    cold=surface("Flux_Edges",(.47,.455,.467),.7,.2)
    fire=surface("Flux_Core",(1.,.018,.002),.074,4.4)
    spark=surface("Flux_Splinters",(1.,.09,.013),.035,2.57)
    ruby=surface("Flux_Facets",(.86,.003,.013),.23,.68)
    warn=surface("Flux_Warnings",(1.,.44,.016),.025,6.5)
    hot=surface("Flux_Light",(1.,.053,.007),.1,8.)
    ring(cage,[(0,.491),(.079,.59),(.196,.59),(.257,.514),(.36,.55),(.412,.47)])
    ring(caps,[(.11,.589),(.12,.59),(.138,.59),(.149,.589)])
    ring(caps,[(.257,.538),(.31,.556),(.382,.556),(.416,.49)])
    ring(hot,[(.216,.576),(.237,.576)])
    ring(ruby,[(.38,.33),(.49,.405),(.53,.414)])
    ring(cage,[(1.45,.429),(1.486,.565),(1.705,.565),(1.73,.492),(1.841,.524),(1.87,.444)])
    ring(caps,[(1.608,.58),(1.656,.58),(1.668,.541)])
    ring(hot,[(1.72,.554),(1.751,.554)])
    ring(caps,[(1.797,.534),(1.828,.534),(1.879,.463)])
    ring(cage,[(1.86,.397),(1.886,.375)])
    ring(fire,[(1.882,.35),(1.892,.35)])
    ring(hot,[(1.895,.185),(1.9,.185)])
    # Fractured, double-ended prism with a ring of detached facets.
    def shard(x,y,z,r,h,turn):
        vs=[(x,y,z-h*.49),(x+r*.13,y-r*.06,z+h*.51)]
        for i in range(6):
            a=turn+i*pi/3
            vs.append((x+r*cos(a),y+r*sin(a),z+h*(.04+.11*sin(7.24*i+turn))))
        for i in range(6):
            a,b=2+i,2+(i+1)%6
            for j in range(2):
                m=(fire,spark,ruby,hot,spark,fire)[(i+2*j)%6]
                shape(m,[vs[j],vs[a],vs[b]],[(0,1,2) if j else (0,2,1)])
    shard(0,0,.986,.371,1.29,.07)
    for i in range(6):
        a=i*tau/6
        shard(.37*sin(a),-.37*cos(a),.824+.21*sin(a*2),.098,.65+.12*cos(a),a)
    for side in range(6):
        frame=Matrix.Rotation(side*pi/3+pi/6,3,"Z")
        panel(cage,0,.94,.528,.119,1.25,.103,.025,.012)
        panel(caps,0,.56,.538,.157,.476,.088,.052,.025)
        panel(caps,0,1.392,.538,.157,.419,.088,.052,.025)
        panel(fire,0,.972,.578,.039,.483,.01,.01)
        for h in [.43,.736,1.221,1.503]:
            panel(cold,0,h,.58,.079,.042,.006,.012)
        frame=Matrix.Rotation(side*pi/3,3,"Z")
        for h in [.111,1.55]:
            for j in range(5):
                x=j*.072-.179
                stripe(amber,(x,h-.026),(x+.062,h+.033),.494 if h>1 else .513,.047)
        for x in [-.195,.195]:
            panel(hot,x,.403,.436,.108,.042,.064,.01)
            panel(hot,x,1.473,.469,.095,.025,.036,.007)
        panel(cage,0,1.305,.448,.427,.312,.054,.055,.01)
        triangle=[(-.158,1.197),(.158,1.197),(0,1.446)]
        for i in range(3):
            stripe(warn,triangle[i],triangle[(i+1)%3],.486,.025)
        panel(warn,0,1.315,.485,.03,.104,.008,.006)
        panel(warn,0,1.234,.485,.029,.026,.008,.007)
        for x in [-.181,.181]:
            panel(cold,x,1.346,.483,.021,.021,.013,.005)
        for h in [.346,1.827]:
            panel(cage,0,h,.481 if h<1. else .46,.322,.068,.015,.01)
            panel(hot,0,h,.491 if h<1. else .471,.195,.032,.008,.006)
    write('flux')


cargo()
flux()

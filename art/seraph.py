"""Run blender -b -P art/seraph.py to create the guardian of the nave."""
from math import cos, sin, tau, pi
from pathlib import Path
import bpy
import bmesh
from mathutils import Vector

root = Path(__file__).resolve().parent.parent
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.context.preferences.filepaths.save_version = 0
parts = {}

# Work in game coordinates, then convert to Blender axes when creating meshes.
def material(name, rgb, metal=.35, power=.04):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    m.diffuse_color = (*rgb, 1.)
    shader = m.node_tree.nodes.get('Principled BSDF').inputs
    shader['Base Color'].default_value = m.diffuse_color
    shader['Metallic'].default_value = metal
    shader['Roughness'].default_value = .34
    shader['Emission Color'].default_value = m.diffuse_color
    shader['Emission Strength'].default_value = power
    parts[m] = [], []
    return m


def add(m, verts, faces):
    pts, polygons = parts[m]
    offset = len(pts)
    pts.extend((x, -d, h) for x,h,d in verts)
    polygons.extend(tuple(i + offset for i in face) for face in faces)


def rod(m, *nodes, n=6, depth=1):
    verts = []
    faces = [tuple(range(n))]
    pts = [Vector(p[:3]) for p in nodes]
    for i, p in enumerate(pts):
        along = (pts[min(len(pts)-1, i+1)]-pts[max(0,i-1)]).normalized()
        axis = along.cross(Vector((0,0,1)))
        if axis.length < .02:
            axis = Vector((1,0,0))
        axis.normalize()
        side = axis.cross(along)
        for j in range(n):
            a = tau*j/n
            verts.append(p + nodes[i][3]*(cos(a)*axis+depth*sin(a)*side))
            if i:
                u, v = n*i+j, n*i+(j+1)%n
                faces.append((u-n,v-n,v,u))
    faces.append(tuple(range(len(verts)-n,len(verts))))
    add(m, verts, faces)


def shell(m, x, y, z, rx, ry, rz, n=12, k=7):
    # Build latitude rings from bottom to top.
    rod(m, *((x,y-ry*cos(pi*i/k),z,rx*max(.001,sin(pi*i/k))) for i in range(k+1)), n=n,depth=rz/rx)


def plate(m, points, ridge, depth=.06):
    count = len(points)
    faces = [tuple(range(count,2*count))]
    for i in range(count):
        j = (i+1)%count
        faces.extend(((i,j,count*2),(i,i+count,j+count,j)))
    add(m, points + [(x,y,z-depth) for x,y,z in points] + [ridge],faces)


obsidian = material("Obsidian",(.018,.025,.049),.58,.14)
steel = material("Night alloy",(.07,.107,.16),.62,.17)
shadow = material("Carbon veil",(.0017,.002,.006),.22,.1)
silk = material("Ceremonial silk",(.044,.051,.096),.26,.2)
gold = material("Antique gold",(.76,.36,.063),.71,.28)
shine = material("Sunlight",(1.,.411,.044),.22,7.)
trace = material("Sea glass",(.004,.68,.92),.2,2.35)


def link(mat,pts,w,facets=5):
    rod(mat,*[(*p,w) for p in pts],n=facets)


def blade(mat,sign,start,bend,tip,radius,angle=0):
    x,y,d=start
    xx,yy,dd=bend
    x1,y1,d1=tip
    z=radius
    plate(mat,[(sign*(x-.37*z),y,d),(sign*(x+.37*z),y,d),
               (sign*(xx+.85*z),yy+.43*z,dd+.01),
               (sign*(x1+.23*z),y1+.44*z,d1-.008),(sign*x1,y1,d1),
               (sign*(xx-.79*z),yy-.38*z,dd)],
          (sign*xx,yy,dd+.19),depth=.077)
    tipline=[(sign*(xx+.38*z),yy-.03,dd+.121),
             (sign*(x1+.05*z),y1+.24*z,d1+.022)]
    link(gold if angle==0 else steel,tipline,.021)
    if angle!=2:
        rod(trace,(sign*xx,yy-.02,dd+.196,.018),
            (sign*(.69*xx+.31*x1),yy*.69+y1*.31,.69*(dd+.196)+d1*.31,.016),
            (sign*x1,y1,d1,.001),n=4)


# The wing spars spring upward. Three rows of vanes hang below them.
for s in [-1,1]:
    rod(obsidian,(s*.49,1.16,-.42,.28),(s*1.53,1.83,-.57,.32),
        (s*3.11,3.57,-.92,.33),(s*4.43,4.0,-1.21,.004),n=6)
    rod(gold,(s*.68,1.16,-.318,.07),(s*1.62,1.79,-.29,.10),
        (s*3.04,3.62,-.58,.112),(s*4.49,3.997,-1.09,.002),n=4)
    for k in range(8):
        u=k/7
        x=1.23+u*2.36
        y=.46+2.89*u
        xx=1.38+u*2.56
        yy=-.83+u*3.16
        start=(x,y,-.76-u*.28)
        middle=(xx,yy,-.72-u*.18)
        end=(1.51+2.93*u,-3.56+u**1.47*5.94,-.38-u*.41)
        blade(steel if k%3==0 else obsidian,s,start,middle,end,.304,1 if k%2 else 2)
        x=1.04+u*2.29
        y=1.51+u*2.18
        xx=1.24+u*2.66
        yy=.24+u*2.70
        blade(obsidian if k%2==0 else silk,s,(x,y,-.48-u*.28),(xx,yy,-.42-u*.21),
              (1.64+2.69*u,-1.99+u**1.47*5.20,-.18-u*.26),.321,0 if k in (1,5,7) else 2)
        x=.87+u*2.25
        y=1.64+u*2.05
        xx=1.24+u*2.22
        yy=.94+u*2.45
        blade(steel if k%2==0 else obsidian,s,(x,y,-.24-u*.42),(xx,yy,-.14-u*.42),
              (1.49+2.52*u,-.21+u**1.23*3.58,-.025-u*.41),.29,1 if k in (2,4,6) else 0)
    for k in range(3):
        x=1.13+k*.194
        y=1.57+k*.27
        rod(gold,(s*x,y,-.17,.068),(s*(x+.11),y+.43,-.34,.107),
            (s*(x+.22),y+1.18,-.64,.002),n=4)
        rod(trace,(s*(x+.058),y+.213,-.167,.019),
            (s*(x+.158),y+.59,-.326,.004),n=4)


# The veil fans out below the waist in uneven, weighted folds.
rod(shadow,(0,-3.34,-.14,.51),(0,-2.69,-.15,.82),(0,-1.51,0,.77),
    (0,-.29,0,.55),(0,1.12,0,.79),(0,1.75,0,.986),(0,2.21,0,.385),n=18,depth=.61)
for j in range(16):
    a=tau*j/16
    length=3.02+.61*abs(cos(a))+.255*cos(a*3)+.115*cos(a*7)
    def turn(r,h,k,sw):
        return ((r+sw)*sin(a+k)+.16*(h/4)**2,h,.025+(r+sw)*.71*cos(a+k))
    rows=[(.57,.53,0),(.61,-.31,-.047),(.82,-1.43,-.141),(.988,-2.41,-.16)]
    surface=[turn(r,h,k,.05) for r,h,k in rows]
    end=turn(1.023,-length,-.122,.07)
    profile=[turn(r,h,k-.22,-.037) for r,h,k in rows]
    profile+=[end]+[turn(r,h,k+.22,-.037) for r,h,k in reversed(rows)]
    plate(silk if j%3 else obsidian,profile,turn(.94,-1.66,-.157,.123),depth=.045)
    if j%2==0:
        link(gold if j%4==0 else steel,[surface[0],turn(.94,-1.66,-.157,.13),end],.014,4)
    else:
        link(steel,[profile[3],end],.012)
for s in [-1,1]:
    for j in range(3):
        x=.35+.125*j
        rod(obsidian,(s*x,.32,.34,.12),(s*(x+.14),-.8,.54,.11),
             (s*(x+.24),-2.01,.621,.155),(s*(x+.62),-3.76+j*.47,.4,.005),n=4,depth=.22)
        link(gold,[(s*x,.25,.43),(s*(x+.11),-.83,.61),
                   (s*(x+.23),-2.,.66),(s*(x+.62),-3.73+j*.47,.425)],.012)
    # Suspended strands of metal beads and a weighted reliquary.
    points=[]
    for i in range(16):
        t=i/15
        p=(s*(.58+.62*t),.31-t*2.32-1.06*sin(pi*t),.37+.25*sin(t*pi))
        points.append(p)
        if i%2==0:
            shell(gold,*p,.035,.054,.035,n=5,k=3)
    link(steel,points,.013)
    x,y,z=points[-1]
    rod(gold,(x,y,z,.01),(x,y-.23,z,.078),(x,y-.54,z,.001),n=4)
    shell(shine,x,y-.23,z+.075,.03,.058,.021,6,4)

# Vertebrae, chest plates and golden exoskeleton.
rod(obsidian,(0,-.35,0,.42),(0,.19,0,.61),(0,.84,.01,.70),
    (0,1.53,0,.93),(0,1.87,0,.73),(0,2.31,0,.29),n=12,depth=.74)
for j in range(7):
    y=-.33+j*.184
    w=.49+j*.029
    for s in [-1,1]:
        link(gold,[(0,y-.1,.541),(s*w*.65,y-.04,.427),(s*w,y+.15,.273),
                   (s*(w-.062),y+.28,.065)],.048)
    shell(steel,0,y-.084,.551,.094,.096,.064,6,4)
    if j%2==0:
        shell(trace,0,y-.075,.608,.027,.03,.013,6,3)
for s in [-1,1]:
    for j in range(3):
        rod(gold,(s*.045,1.51-j*.15,.66,.04),(s*.51,1.88-j*.134,.526,.068),
            (s*.82,1.92-j*.16,.124,.079),(s*.93,1.64-j*.13,-.193,.01))
    # Articulated arm, slatted shoulder and braces.
    rod(shadow,(s*.69,1.59,.081,.3),(s*.906,1.49,.041,.347),
             (s*.921,.55,.31,.213),n=10)
    for j in range(3):
        x=1.045-j*.052
        y=1.63-j*.19
        plate(obsidian,[(s*.58,y+.234,.12),(s*.96,y+.295,.22),
             (s*1.45,y+.18,.025),(s*1.31,y-.22,.125),(s*.92,y-.355,.29),
             (s*.73,y-.067,.23)],(s*x,y+.021,.488),.42)
        link(gold,[(s*.697,y+.01,.324),(s*.948,y-.32,.338),
                   (s*1.294,y-.19,.171)],.036)
    shell(steel,s*.893,.49,.333,.234,.227,.245,10,5)
    shell(gold,s*.91,.494,.547,.115,.103,.033,8,4)
    shell(trace,s*.91,.494,.582,.046,.046,.022,8,4)
    d=.773+s*.131
    rod(shadow,(s*.888,.471,.369,.21),(s*.628,.54,d,.224),
        (-s*.462,1.34,d,.138),n=9)
    for i in range(4):
        k=i*.25
        xx=.731-1.07*k
        y=.497+.808*k
        rod(steel,(s*xx,y,d,.234-k*.064),(s*(xx-.196),y+.132,d,.217-k*.065),
            (s*(xx-.267),y+.177,d,.194-k*.06),n=8)
        rod(gold,(s*xx,y,d,.239-k*.064),(s*(xx-.04),y+.03,d,.236-k*.065),n=8)
    rod(gold,(-s*.327,1.269,d,.184),(-s*.456,1.371,d,.173),n=8)
    rod(shadow,(-s*.408,1.34,d,.145),(-s*.665,1.56,.625,.147),n=8)
    for j in range(4):
        xx=.597+.064*j
        y=1.49-.023*j
        rod(gold,(-s*xx,y,.721,.042),(-s*(xx+.081),y+.148,.663,.044),
            (-s*(xx+.15),y+.212,.542,.033),(-s*(xx+.205),y+.202,.445,.012),n=5)
    plate(silk,[(s*.113,2.078,.186),(s*.49,2.336,.178),(s*1.046,2.077,.221),
               (s*1.444,1.795,.047),(s*.623,1.681,.405)],(s*.607,1.999,.556))
    link(gold,[(s*.274,2.162,.388),(s*.622,1.684,.412),(s*1.425,1.811,.091)],.026)

# Hood folds wrap over a featureless visor.
shell(shadow,0,2.609,.095,.596,.826,.51,16,9)
for s in [-1,1]:
    plate(silk,[(0,3.61,-.064),(s*.494,3.273,-.163),
        (s*.665,2.866,-.25),(s*.746,2.294,-.267),(s*.892,1.919,.025),
        (s*.515,1.612,.5),(s*.418,2.182,.49),(s*.485,2.72,.519),
        (s*.31,3.094,.567),(0,3.388,.681)],(s*.57,2.88,.384),.289)
    plate(obsidian,[(0,3.61,-.021),(s*.568,3.243,-.037),(s*.764,2.55,.084),
                   (s*.508,2.626,.512),(s*.324,3.043,.626),(0,3.326,.692)],
          (s*.314,3.291,.441),.136)
    link(gold,[(0,3.311,.714),(s*.34,3.029,.629),(s*.517,2.651,.528),
               (s*.44,2.174,.515),(s*.506,1.639,.506)],.027)
    link(steel,[(0,3.441,.516),(s*.451,3.106,.516),(s*.579,2.621,.492),
               (s*.5,2.173,.485),(s*.673,1.813,.445)],.032)
    plate(shadow,[(0,3.306,.681),(s*.345,3.015,.585),(s*.485,2.672,.516),
                  (s*.438,2.144,.479),(0,1.95,.501)],(s*.105,2.56,.671))
    link(gold,[(s*.082,2.933,.705),(s*.147,2.63,.669),(s*.059,2.267,.638)],.015)
plate(shine,[(0,3.134,.734),(.055,2.66,.712),(0,2.145,.672),(-.055,2.66,.712)],(0,2.659,.753))
plate(gold,[(0,1.981,.642),(.186,1.798,.679),(0,1.545,.722),(-.186,1.798,.679)],(0,1.798,.839))
shell(shine,0,1.8,.819,.059,.113,.044,8,5)

for mat,(verts,faces) in parts.items():
    mesh=bpy.data.meshes.new(mat.name)
    mesh.from_pydata(verts,[],faces)
    bm=bmesh.new()
    bm.from_mesh(mesh)
    bmesh.ops.recalc_face_normals(bm,faces=list(bm.faces))
    bmesh.ops.triangulate(bm,faces=list(bm.faces))
    bm.to_mesh(mesh)
    bm.free()
    mesh.update()
    mesh.materials.append(mat)
    obj=bpy.data.objects.new(mat.name,mesh)
    bpy.context.collection.objects.link(obj)

bpy.ops.wm.save_as_mainfile(filepath=str(root/'art/seraph.blend'))
bpy.ops.export_scene.gltf(filepath=str(root/'assets/seraph.glb'),export_format='GLB',export_yup=True)

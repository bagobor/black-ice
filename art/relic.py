"""Run blender -b -P art/relic.py to rebuild the reliquary and game mesh."""
from pathlib import Path
from math import sin, cos, pi, tau
from mathutils import Vector
import bpy
import bmesh

root = Path(__file__).resolve().parents[1]
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.context.preferences.filepaths.save_version = 0
parts = {}


def material(name, rgb, metal=0.5, lum=.1):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    m.diffuse_color = (*rgb, 1)
    bs = m.node_tree.nodes["Principled BSDF"].inputs
    bs["Base Color"].default_value = (*rgb, 1)
    bs["Metallic"].default_value = metal
    bs["Roughness"].default_value = .32
    bs["Emission Color"].default_value = (*rgb, 1)
    bs["Emission Strength"].default_value = lum
    parts[m] = ([], [])
    return m


shell = material("Basalt", (.033, .043, .07))
iron = material("Nickel", (.18, .23, .32), .74)
void = material("Rubber", (.004, .008, .018), .15)
bone = material("Bone china", (.75, .78, .89), .28, .29)
pale = material("Pearl", (.33, .36, .47), .38, .16)
aqua = material("Cryo", (.003, .68, 1.), .15, 5)
red = material("Fail", (1., .025, .005), .2, 4)


def rings(m, rows):
    # Input coordinates measure distance right, up and toward the visitor.
    verts, faces = parts[m]
    n = len(rows[0])
    for row, pts in enumerate(rows):
        start = len(verts)
        verts.extend((x, -d, z) for x, z, d in pts)
        if row == 0:
            faces.append(tuple(range(start, start+n)))
        else:
            for i in range(n):
                a, b = start+i, start+(i+1)%n
                faces.append((a-n,b-n,b,a))
    faces.append(tuple(range(start+n-1, start-1, -1)))


def block(m,x,z,d,w,h,l,b=0):
    points=[(-w/2+b,-h/2), (w/2-b,-h/2), (w/2,-h/2+b), (w/2,h/2-b),
            (w/2-b,h/2),(-w/2+b,h/2),(-w/2,h/2-b),(-w/2,-h/2+b)]
    if not b:
        points=points[::2]
    rings(m,[[(x+i,z+j,d+k) for i,j in points] for k in (-l/2,l/2)])


def skin(m, sections, n=10):
    rings(m,[[(x+rx*sin(tau*i/n),z,d+rd*cos(tau*i/n)) for i in range(n)]
             for x,z,d,rx,rd in sections])


def pipe(m,path,r,n=6):
    points = [Vector(p) for p in path]
    u = Vector((0.,0.,1.))
    rows = []
    for i,p in enumerate(points):
        t = (points[min(i+1,len(path)-1)]-points[max(i-1,0)]).normalized()
        if abs(u.dot(t)) > .999:
            u = Vector((1.,0.,0.))
        v = t.cross(u).normalized()
        u = v.cross(t).normalized()
        w = r[i] if isinstance(r,list) else r
        rows.append([p+w*(u*cos(tau*j/n)+v*sin(tau*j/n)) for j in range(n)])
    rings(m,rows)


def bezier(m,a,b,c,d,r,wrap=False):
    path=[]
    for i in range(13):
        t=i/12
        path.append(tuple((1-t)**3*p+3*t*(1-t)**2*q+3*t*t*(1-t)*s+t**3*f
                          for p,q,s,f in zip(a,b,c,d)))
    pipe(m,path,r)
    if wrap:
        for i in (1,3,6,10):
            pipe(iron,path[i:i+2],r*1.15)


# Armored sarcophagus with chamfered ribs.
edge = [(.42,.11),(.58,.28),(.96,2.83),(.54,3.65),(.43,3.74)]
edge = edge + [(-x,z) for x,z in reversed(edge)]


def hull(rad,depth):
    return [(x*rad,1.92+(z-1.92)*rad,depth) for x,z in edge]


rings(shell,[hull(.93,-.63),hull(1,-.49),hull(1,-.31),hull(.96,-.29)])
rings(void,[hull(.93,-.3),hull(.93,-.245)])
for m,inner,outer,base,front in [(iron,.92,.984,-.45,.26),(shell,.79,.974,-.32,.43),
                                (iron,.775,.818,.1,.49),(aqua,.823,.844,.39,.44),
                                (void,.949,1,.15,.34)]:
    a,b,c,d=hull(outer,base),hull(outer,front),hull(inner,front),hull(inner,base)
    for i in range(len(edge)):
        j=(i+1)%len(edge)
        rings(m,[[row[k] for row in (a,b,c,d)] for k in (i,j)])

block(shell,0,.175,.005,1.52,.35,1.25,.08)
block(iron,0,.075,.006,1.62,.13,1.28,.03)
block(void,0,.16,.62,1.29,.068,.04)
block(aqua,0,.165,.65,.57,.021,.02)
block(shell,0,3.59,0,1.02,.42,1.04,.12)
block(iron,0,3.57,.53,.66,.26,.084,.066)
block(void,0,3.57,.59,.54,.18,.052,.041)
for i in range(-4,5):
    block(red if i==0 else aqua,i*.046,3.57,.623,.019,.1 if i%2==0 else .06,.014)
for s in (-1,1):
    for i in range(4):
        h=.55+i*.65
        x=s*(.51+.15*(h-.55))
        block(shell,x,h,.19,.185,.27,.83,.047)
        block(iron,x,h,.614,.122,.16,.022,.021)
        block(void,x,h,.631,.081,.11,.018,.014)
        block(aqua,x,h,.642,.043,.019,.012)
    block(shell,s*.87,2.81,.02,.26,.5,.98,.07)
    block(iron,s*.87,2.81,.52,.21,.41,.068,.043)
    for i in range(4):
        block(void,s*.87,2.7+i*.075,.56,.141,.044,.024)
    pipe(aqua,[(s*.71,2.76,.33),(s*.41,3.36,.33)],.021)
    pipe(iron,[(s*.48,.27,-.22),(s*.82,2.79,-.22)],.058)
    for i in range(3):
        x=s*(.61+.04*i)
        bezier(void,(s*.9,2.93,.03),(s*1.,3.35,.02),(x,3.27,.15),(s*.41,3.68,.09),.027)
    for i in range(11):
        h=1.62+.074*i
        block(iron,s*(.48+.013*i),h,-.16,.143,.042,.085)
# Segmented halo behind the face.
for k in range(12):
    for m,r,w in [(shell,.44,.05),(aqua,.427,.012)]:
        pipe(m,[(r*sin(tau*(k+i*.178)/12),2.815+r*cos(tau*(k+i*.178)/12),
                 -.055 if m==shell else .009) for i in range(6)],w)
    a=tau*k/12
    pipe(iron,[(r*sin(a),2.815+r*cos(a),-.041) for r in (.32,.52)],.017)

# Suspended armored figure.
skin(void,[(0,1.36,.07,.129,.125),(0,1.59,.08,.246,.173),
           (0,1.99,.08,.195,.143),(0,2.29,.101,.326,.183),
           (0,2.46,.079,.349,.155),(0,2.56,.097,.117,.111),
           (0,2.8,.1,.107,.106)])
skin(pale,[(0,2.01,.089,.168,.16),(0,2.31,.128,.313,.17),
           (0,2.46,.112,.275,.135),(0,2.51,.101,.134,.133)])
for i in range(5):
    z=1.6+.085*i
    w=.222-.015*sin(i*.66)
    skin(iron,[(0,z,.07,w,.179),(0,z+.07,.07,w+.009,.166)])
    block(void,0,z+.025,.25,.106,.067,.021,.012)
    block(aqua,0,z+.025,.267,.025,.016,.014)
for s in (-1,1):
    # Legs, kneepads and suspended boots.
    pipe(void,[(s*.099,.49,.1),(s*.129,.97,.123),(s*.125,1.53,.075)], [.075,.115,.121],8)
    skin(pale,[(s*.13,1.095,.08,.092,.115),(s*.132,1.375,.109,.124,.129),
               (s*.107,1.504,.096,.118,.112)])
    skin(iron,[(s*.1,.55,.1,.066,.094),(s*.137,.893,.098,.11,.117),
               (s*.13,.965,.094,.103,.11)])
    block(pale,s*.135,1.032,.225,.146,.195,.082,.037)
    pipe(aqua,[(s*.111,.641,.204),(s*.134,.892,.225)],.009)
    skin(shell,[(s*.088,.385,.18,.078,.121),(s*.09,.442,.197,.095,.148),
                (s*.093,.52,.103,.088,.099),(s*.097,.637,.098,.078,.081)])
    # Folded arms with layered wrist plates and individual fingers.
    depth=.335+.046*s
    pipe(void,[(s*.238,2.375,.093),(s*.36,2.319,.122),(s*.335,1.981,.202),
               (-s*.153,2.285,depth)],[.109,.103,.098,.079],8)
    skin(pale,[(s*.34,2.24,.12,.102,.12),(s*.325,2.4,.115,.147,.147),
               (s*.291,2.478,.11,.099,.101)])
    pipe(iron,[(s*.35,2.063,.181),(s*.359,2.218,.15)], [.089,.11],8)
    pipe(bone,[(s*.34,1.983,.217),(s*.285,2.011,.301),
               (s*.186,2.079,depth+.024),(-s*.117,2.283,depth+.031)],
              [.108,.113,.112,.071],8)
    pipe(iron,[(-s*.098,2.265,depth+.031),(-s*.15,2.299,depth+.034)],.081,8)
    pipe(void,[(-s*.151,2.304,depth+.031),(-s*.244,2.366,.341)], [.059,.073])
    for j in range(4):
        dx=.019*j
        pipe(bone,[(-s*(.186+dx),2.328-dx,.39),(-s*(.242+dx),2.426-dx,.331),
                   (-s*(.248+dx),2.462-dx,.275)],[.017,.015,.011])
    # Umbilical harness.
    for i in range(3):
        bezier(void,(s*.19,1.52+.092*i,.097),(s*.52,.53+.21*i,.22),
               (s*.435,.89+.34*i,.311),(s*(.527+.034*i),1.4+i*.22,.12),.019,i==1)
    bezier(iron,(s*.102,.487,.1),(s*.288,.258,.135),(s*.367,.37,.241),
           (s*.364,.315,.316),.024)
# Smooth, featureless mask with inset cable ports.
skin(void,[(0,2.58,.141,.105,.121),(0,2.757,.115,.205,.211),
           (0,2.948,.098,.209,.197),(0,3.061,.08,.133,.122),(0,3.09,.079,.07,.067)],14)
skin(bone,[(0,2.563,.279,.044,.057),(0,2.594,.28,.09,.077),
           (0,2.72,.249,.148,.112),(0,2.824,.23,.172,.149),
           (0,2.959,.188,.171,.181),(0,3.052,.175,.133,.125),
           (0,3.088,.146,.074,.078)],16)
pipe(void,[(0,3.084,.224),(0,3.039,.317),(0,2.954,.37),
           (0,2.826,.38),(0,2.728,.364),(0,2.588,.356)],.005)
for s in (-1,1):
    for j in range(2):
        x=s*(.087+.056*j)
        z=2.748+j*.117
        pipe(iron,[(x,z,.275),(x,z,.359)],.039,8)
        pipe(void,[(x,z,.36),(x,z,.377)],.032,8)
        bezier(void,(x,z,.369),(s*.358,2.26+j*.44,.78),
               (s*.654,2.412+j*.472,.416),(s*.693,2.608+j*.225,.201),.024,True)
    bezier(iron,(s*.179,2.78,.142),(s*.334,2.92,.209),
           (s*.191,3.236,.24),(s*.203,3.481,.173),.027)
    bezier(void,(s*.089,3.,.119),(s*.19,3.36,.22),(s*.391,3.22,.22),(s*.37,3.51,.18),.038)
    block(red,s*.2,2.832,.211,.024,.073,.038)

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

bpy.ops.wm.save_as_mainfile(filepath=str(root/"art/relic.blend"))
bpy.ops.export_scene.gltf(filepath=str(root/"assets/relic.glb"),export_format="GLB",export_yup=True)

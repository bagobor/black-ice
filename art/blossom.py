"""Rebuild the Glass Garden's memory tree with blender -b -P art/blossom.py."""
import os
from math import cos, sin, tau, pi, sqrt
from random import Random
from pathlib import Path
import bpy
import bmesh
from mathutils import Vector as V

root=Path(__file__).resolve().parent.parent
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.context.preferences.filepaths.save_version=0
rng=Random(2217)
rnd=rng.uniform
parts={}


def finish(label,rgb,metal,power):
    m=bpy.data.materials.new(label)
    m.use_nodes=True
    m.diffuse_color=(*rgb,1)
    node=m.node_tree.nodes.get('Principled BSDF').inputs
    node['Base Color'].default_value=m.diffuse_color
    node['Metallic'].default_value=metal
    node['Roughness'].default_value=.39
    node['Emission Color'].default_value=m.diffuse_color
    node['Emission Strength'].default_value=power
    parts[m]=[],[]
    return m


bark=finish('Lacquer', (.059,.026,.057),.71,.024)
silver=finish('Inlaid metal', (.23,.138,.172),.75,.065)
gold=finish('Brass',(.84,.34,.047),.65,.24)
lamp=finish('Paper lantern', (1.,.354,.058),.03,3.5)
ice=finish('Current',(.011,.784,1.),.07,3.)
wine=finish('Plum',(.317,.004,.074),.13,.16)
red=finish('Vermilion',(.769,.014,.104),.12,.28)
rose=finish('Sakura',(1.,.067,.337),.08,.42)
shell=finish('Dawn',(1.,.348,.416),.04,.59)
light=finish('Petal tips',(1.,.391,.589),.02,1.67)


def add(mat,verts,faces):
    points,polys=parts[mat]
    j=len(points)
    points.extend((x,-z,y) for x,y,z in verts)
    polys.extend([tuple(v+j for v in f) for f in faces])


def along(nodes):
    """Transport a circular frame along the branch."""
    axis=V((0,0,1))
    for i,p in enumerate(nodes):
        a=(nodes[min(i+1,len(nodes)-1)]-nodes[max(0,i-1)]).normalized()
        b=a.cross(axis)
        if b.length<.001:
            b=a.cross(V((1,0,0)))
        b.normalize()
        axis=b.cross(a).normalized()
        yield p,b,axis


def tube(m,pts,radii,n=6):
    pts=list(map(V,pts))
    verts=[]
    faces=[tuple(range(n))]
    for i,(p,b,axis) in enumerate(along(pts)):
        for j in range(n):
            angle=tau*j/n
            verts.append(p+radii[i]*(cos(angle)*b+sin(angle)*axis))
            if i:
                u,v=n*i+j,n*i+(j+1)%n
                faces.append((u-n,v-n,v,u))
    faces.append(tuple(range(len(verts)-n,len(verts))))
    add(m,verts,faces)


def trunk(nodes,rad,wires):
    pts=list(map(V,nodes))
    tube(bark,pts,rad,11)
    for j in range(wires):
        path=[]
        for i,(p,b,axis) in enumerate(along(pts)):
            t=tau*j/wires+.315*i
            path.append(p+rad[i]*(cos(t)*b+sin(t)*axis))
        luminous=j%4==1
        m=ice if j%8==1 else lamp if luminous else gold if j%4==0 else silver if j%2==1 else bark
        tube(m,path,[r*(.034 if luminous else .091 if j%4==0 else .18) for r in rad],4 if luminous else 6)


def gem(m,p,size,n=5):
    x,y,z=p
    a,b,c=size
    rot=rnd(0,pi)
    pts=[(x+a*cos(rot+tau*i/n),y+b*rnd(-.2,.2),z+c*sin(rot+tau*i/n)) for i in range(n)]
    pts.extend([(x,y+b,z),(x,y-b,z)])
    add(m,pts,[(i,(i+1)%n,j) for i in range(n) for j in (n,n+1)])


def sprig(p,k,m):
    a=rnd(0,tau)
    side=V((cos(a),rnd(-.6,.6),sin(a)))*k
    tangent=V((-sin(a)*.57,rnd(-.32,.61),cos(a)*.57))*k
    pts=[p+side,p-tangent,p-.76*side,p+tangent,p+V((0,k*.58,0)),p-V((0,k*.31,0))]
    add(m,pts,[(i,(i+1)%4,j) for i in range(4) for j in [4,5]])


def pendant(p,height):
    end=p-V((0,height,0))
    tube(gold,[p,end],[.012,.011],4)
    tube(lamp,[end-V((0,u,0)) for u in [0,.11,.28,.4]],[.08,.153,.153,.08],8)
    for u in [0,.4]:
        tube(bark,[end-V((0,u-.034,0)),end-V((0,u+.034,0))],[.129,.129],8)
    tube(gold,[end-V((0,u,0)) for u in [.42,.52,.73]],[.04,.022,.043],5)
    gem(lamp,end-V((0,.523,0)),(.045,.054,.045))


def canopy(p,r):
    for j in range(9):
        a=tau*j/9
        b=p+r*V((.57*cos(a),rnd(-.14,.15),.5*sin(a)))
        gem(rng.choice([wine,red,rose]),b,(r*.61,r*rnd(.32,.48),r*.56),7)
    for i in range(79):
        a=rnd(0,tau)
        rr=sqrt(rnd(.02,1.53))
        y=(1.-rr*.69)*rnd(-.49,.71)
        b=p+r*V((rr*cos(a),y,rr*.87*sin(a)))
        m=rng.choice([rose,rose,shell,light,shell,red] if y>0 else [rose,red,rose,shell,light,wine,red])
        sprig(b,rnd(.122,.336)*r,m)
    for i in range(3):
        a=rnd(0,tau)
        first=p+r*V((.96*cos(a),-.044,.79*sin(a)))
        length=min(first.y-3.69,rnd(.56,2.05))
        end=first-V((0,length,0))
        tube(wine,[first,end],[.018,.011],3)
        for j in range(8):
            f=j/7
            off=V((.13*cos(j*2.6),0,.11*sin(j*2.6)))*(1.-.57*f)
            sprig(first.lerp(end,f)+off,(.151-.064*f),rng.choice([rose,rose,shell,light,red]))


# A ring of flared buttress roots holds the trunk above the reservoir.
for j in range(12):
    a=tau*j/12
    def root_pt(l,h,q):
        return (l*cos(a+q),h,l*sin(a+q))
    pts=[root_pt(.16,1.8,.66),root_pt(.64,.94,.43),root_pt(1.09,.38,.16),root_pt(1.68,.096,0.)]
    tube(bark,pts,[.263,.307,.254,.085],7)
    tube(ice if j%3==0 else gold,[(x,y+u,z) for (x,y,z),u in zip(pts,[.18,.24,.24,.074])],[.023,.03,.035,.016],4)

spine=[(0,.21,0),(-.16,1,.06),(-.55,1.87,.07),(-.43,2.68,-.04),(.22,3.49,-.14),
       (.62,4.13,-.27),(.73,4.85,-.4),(.37,5.65,-.19),(-.5,6.43,.13),
       (-.65,7.23,-.11),(-.24,7.83,-.27),(.65,8.55,-.18),(1.13,9.05,.08)]
trunk(spine,[.848,.773,.626,.564,.533,.477,.39,.33,.248,.174,.142,.104,.039],14)
# A golden seal covers the break in the front of the trunk.
for s in [-1,1]:
    for i in range(3):
        a=tau*i/3
        path=[(-.39+.448*cos(a+t*.18),2.34+.513*sin(a+t*.18),s*.582) for t in range(11)]
        tube(gold,path,[.042]*11,5)
    gem(ice,(-.39,2.34,s*.602),(.123,.339,.105),5)
    for j in range(6):
        a=tau*j/6
        gem(lamp,(-.39+.44*cos(a),2.34+.51*sin(a),s*.634),(.042,.052,.035),4)

branches=[
    (4,(-5.65,5.76,1.31),1.11),(5,(5.64,5.56,.47),1.23),
    (5,(3.25,6.02,4.25),1.08),(5,(-3.31,5.72,-4.31),1.16),
    (6,(3.92,6.57,-3.38),1.24),(6,(-4.63,6.81,2.89),1.21),
    (7,(-4.55,7.51,-1.07),1.31),(7,(4.43,7.37,1.48),1.31),
    (7,(-.72,6.89,4.55),1.21),(8,(.51,7.63,-3.94),1.25),
    (8,(-2.99,8.41,1.63),1.31),(9,(1.23,8.63,2.83),1.13),
    (9,(3.09,8.81,-1.46),1.19),(10,(-1.69,9.18,-1.03),1.24),
    (11,(.59,9.41,.21),1.11)
]
clusters=[]
for j,(idx,tip,r) in enumerate(branches):
    start=V(spine[idx])
    tip=V(tip)
    d=tip-start
    side=V((-d.z,0,d.x)).normalized()*(-1 if j%2 else 1)
    pts=[start,start+d*.23+side*.34+V((0,.52,0)),start+d*.54+side*.15+V((0,.085,0)),
         start+d*.72-side*.32+V((0,.36,0)),tip]
    base=.304 if j<6 else .19 if j<10 else .142
    trunk(pts,[base,base*.76,base*.57,base*.38,.042],4)
    clusters.append((tip,r))
    for k in range(2 if j<7 else 1):
        a=pts[2+k]
        new=a+side*(1. if k==0 else -1.)*rnd(1.14,1.72)+V((0,rnd(.52,1.13),0))
        new.y=min(9.33,new.y)
        new.x=max(-5.54,min(5.54,new.x))
        tube(bark,[a,a.lerp(new,.4)+V((0,.46,.08)),new],[.12,.092,.034],6)
        clusters.append((new,r*rnd(.71,.97)))
    if j<9:
        anchor=pts[3]
        pendant(anchor,min(anchor.y-4.45,rnd(.68,1.62)))
for p,r in clusters:
    canopy(p,r)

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
    bpy.context.collection.objects.link(bpy.data.objects.new(mat.name,mesh))
bpy.ops.wm.save_as_mainfile(filepath=str(root/'art/blossom.blend'))
bpy.ops.export_scene.gltf(filepath=str(root/'assets/blossom.glb'),export_format='GLB',export_yup=True)
if os.environ.get('BLOSSOM_PREVIEW'):
    scene=bpy.context.scene
    scene.render.engine='CYCLES'
    scene.cycles.samples=4
    scene.render.resolution_x=900
    scene.render.resolution_y=700
    scene.render.resolution_percentage=100
    scene.world=bpy.data.worlds.new('Dusk')
    scene.world.color=(.043,.057,.085)
    for p,c,power in [((-3,-7,11),(1,.52,.423),1400),((6,4,8),(.16,.79,1),2500)]:
        bpy.ops.object.light_add(type='AREA',location=p)
        light_obj=bpy.context.object
        light_obj.data.color=c
        light_obj.data.energy=power
        light_obj.data.size=5
        light_obj.rotation_euler=(V((0,0,4))-V(p)).to_track_quat('-Z','Y').to_euler()
    bpy.ops.object.camera_add(location=(2.4,-21,3.2))
    scene.camera=bpy.context.object
    scene.camera.rotation_euler=(V((0,0,5))-scene.camera.location).to_track_quat('-Z','Y').to_euler()
    scene.camera.data.lens=41
    scene.render.filepath=os.environ['BLOSSOM_PREVIEW']
    bpy.ops.render.render(write_still=True)

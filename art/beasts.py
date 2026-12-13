"""Rebuild the three Black Ice creatures with blender -b -P art/beasts.py."""
from math import cos, sin, tau, pi
from pathlib import Path
import bpy
import bmesh
from mathutils import Vector

root = Path(__file__).resolve().parent.parent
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
    return m


def joint(name='Body', pivot=(0, 0, 0)):
    # All joints share a model-space rest pose, with local geometry around each pivot.
    global active
    if name not in parts:
        x, y, z = pivot
        parts[name] = (Vector((x, -z, y)), [], [], [], [])
    active = parts[name]


def add(m, verts, faces):
    pivot, pts, polygons, slots, indices = active
    if m not in slots:
        slots.append(m)
    offset = len(pts)
    pts.extend(Vector((x, -d, h))-pivot for x,h,d in verts)
    polygons.extend(tuple(i + offset for i in face) for face in faces)
    indices.extend([slots.index(m)]*len(faces))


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


def arc(m, center, radius, thick, start=0, length=tau, segments=48, tilt=0):
    x,y,z = center
    rod(m, *((x+radius*cos(start+length*i/segments), y+radius*sin(start+length*i/segments),
              z+tilt*cos(start+length*i/segments), thick) for i in range(segments+1)))


def build_hound():
    # Ruptured furnace, spine and articulated jaws
    shell(dark,0,.06,-.24,.405,.435,.605)
    shell(iron,0,.06,-.49,.35,.37,.36,8)
    for i in range(5):
        rod(bone,(0,.27,-.09-i*.143,.119),(0,.5-i*.019,-.28-i*.139,.069),
            (0,.67-i*.019,-.38-i*.139,.001),n=4)
    shell(dark,0,.06,.215,.43,.414,.44)
    joint('Throat', (0, -.013, .574))
    shell(lit,0,-.013,.574,.271,.27,.106)
    shell(hot,0,-.035,.625,.15,.164,.09)
    for s in [-1,1]:
        side = 'L' if s < 0 else 'R'
        for i in range(4):
            # Staggered legs and outriggers
            u = .72+i*.116
            a = .65-i*.305
            h = .24+i*.092
            base = .54-i*.28
            joint(f'Leg{side}{i}', (s*.2, 0, base))
            rod(dark,(s*.2,.0,base,.135),(s*.42,.01,base,.094),(s*u,h,a,.095))
            rod(bone,(s*.37,.03,base+.024,.09),(s*(u-.07),h+.012,a+.03,.069),n=5)
            shell(iron,s*u,h,a,.12,.13,.13,7,4)
            shell(lit,s*u,h,a+.107,.046,.047,.036,7,4)
            knee = u+.05+.093*cos(i)
            rod(dark,(s*u,h,a,.118),(s*knee,-.17,a+.04,.067),(s*(u+.07),-.79,a+.24,.002),n=4)
            plate(bone,[(s*(u-.074),h-.052,a+.081),(s*(u+.068),h+.045,a+.08),
                       (s*(knee+.036),-.155,a+.091),(s*(u+.07),-.79,a+.24),
                       (s*(knee-.048),-.14,a+.1)],(s*knee,-.11,a+.151))
            rod(lit,(s*(u-.039),h-.11,a+.12,.015),(s*(knee-.057),-.21,a+.122,.007),
                (s*(u+.066),-.75,a+.23,.001))
            rod(iron,(s*u,h,a,.106),(s*(u+.12),h+.249,a-.05,.001),n=4)
        joint()
        plate(bone,[(s*.002,.48,.24),(s*.25,.423,.27),(s*.442,.282,.28),
                    (s*.33,.219,.50),(s*.05,.189,.665)],(s*.15,.339,.513))
        for j in range(3):
            x = s*(.08+.101*j)
            y = .195+.062*j
            z = .632-.095*j
            shell(dark,x,y,z,.088,.087,.086,8,5)
            shell(lit,x,y,z+.058,.058,.058,.042,8,5)
            shell(hot,x,y,z+.095,.021,.029,.011,6,4)
        joint('Fang'+side, (s*.27, .128, .267))
        rod(iron,(s*.27,.128,.267,.153),(s*.431,.043,.448,.104),
            (s*.506,-.16,.637,.084),(s*.269,-.456,.84,.002),n=4)
        rod(bone,(s*.3,.09,.53,.098),(s*.338,-.181,.657,.09),
            (s*.243,-.337,.761,.063),(s*.068,-.519,.835,.001),n=5)
        for j in range(4):
            x = .041+j*.055
            y = .184-.015*j
            z = .695-j*.012
            joint()
            rod(bone,(s*x,y,z,.047),(s*x*.9,y-.08,z+.013,.033),
                (s*x*.73,y-.17-.1*(j==3),z+.031,.001),n=4)
            joint('Fang'+side)
            rod(bone,(s*x,-y-.073,z,.045),(s*x*.92,-y+.039,z+.061,.001),n=4)
        rod(iron,(s*.052,-.273,.647,.076),(s*.273,-.233,.537,.095),(s*.34,-.026,.29,.08))
        joint()
        for j in range(3):
            rod(bone,(s*.297,.286,-.19*j,.127),(s*(.535+j*.074),.568,.02-.253*j,.059),
                (s*(.491+j*.116),.793,.005-.32*j,.001),n=5)


def build_oracle():
    # Clockwork iris, suspended halo and six broken telemetry ribbons
    shell(dark,0,.249,0,.663,.654,.493,16,10)
    shell(iron,0,.249,.15,.603,.622,.416,16,10)
    shell(lit,0,.249,.282,.518,.462,.378,20,12)
    shell(bone,0,.249,.381,.463,.405,.311,20,12)
    joint('Iris', (0, .249, .525))
    shell(lit,0,.249,.525,.323,.337,.211,24,10)
    shell(dark,0,.249,.657,.152,.298,.1,16,8)
    shell(hot,0,.249,.747,.042,.221,.032,10,6)
    for i in range(30):
        a = tau*i/30
        rod(iron if i%2==0 else lit,(.186*cos(a),.249+.2*sin(a),.688,.009),
            (.433*cos(a),.249+.381*sin(a),.503,.02),n=4)
    joint('Crown', (0, .249, -.089))
    arc(lit,(0,.249,.074),.686,.028)
    arc(iron,(0,.249,-.089),.855,.085,tilt=.205)
    arc(lit,(0,.249,-.023),.873,.014,tilt=.205)
    for j in range(12):
        a = tau*j/12
        arc(bone,(0,.249,-.09),.886,.046,a+.05,.414,6,.205)
        arc(lit,(0,.249,-.185),1.028,.016,a,.32,5)
        r = 1.271 if j%3==0 else 1.109
        rod(iron,(.72*cos(a),.249+.72*sin(a),-.1,.073),(.903*cos(a),.249+.903*sin(a),.03,.107),
            (r*cos(a),.249+r*sin(a),-.158,.001),n=4)
        shell(hot,.898*cos(a),.249+.898*sin(a),.131,.046,.048,.049,6,4)
    for s in [-1,1]:
        side = 'L' if s < 0 else 'R'
        for j in range(3):
            path = []
            for i in range(18):
                t = i/17
                path.append((s*(.14+j*.125+(.064+.14*t)*sin(t*8+j*2+s*.43)+.17*j*t),
                            -.184-t*(1.298-.133*j+.053*s), .041+.199*sin(t*5+j*1.4),
                            .079*(1-t*.946)))
            joint(f'Tendril{side}{j}', path[0][:3])
            rod(dark,*path)
            for k in range(0,17,2):
                rod(lit if k%6==2 else iron,*[(x,y,z,w*1.183) for x,y,z,w in path[k:k+2]])
            x,y,z,_=path[-1]
            rod(lit,(x,y,z,.026),(x+s*.105,y-.098,z+.094,.002))
        joint()
        for j in range(3):
            rod(dark,(s*.255,.647,.419,.098),(s*(.503+.113*j),.703-j*.122,.226,.097),
                (s*(.809+j*.14),1.055-j*.16,.166,.001),n=4)
            rod(lit,(s*.261,.637,.516,.013),(s*(.566+.126*j),.747-j*.107,.317,.023),
                (s*(.809+j*.14),1.055-j*.16,.167,.001),n=4)


def build_warden():
    # Halo and central chassis
    joint('Halo', (0, 1.15, -.425))
    arc(iron,(0,1.15,-.425),1.073,.071)
    for j in range(16):
        a = tau*j/16
        arc(lit,(0,1.15,-.327),1.092,.029,a,.315,6)
        rod(lit,(1.176*cos(a),1.15+1.176*sin(a),-.435,.019),
            (1.317*cos(a),1.15+1.317*sin(a),-.441,.002))
    joint()
    rod(dark,(0,-1.048,-.076,.212),(0,-.378,-.015,.362),
        (0,.491,-.022,.711),(0,.875,-.086,.747),(0,1.176,-.107,.258),n=10,depth=.705)
    shell(dark,0,1.282,.095,.423,.554,.432,10)
    joint('Core', (0, .405, .396))
    shell(lit,0,.405,.396,.467,.499,.303)
    arc(iron,(0,.405,.636),.425,.064)
    arc(hot,(0,.405,.693),.334,.019)
    shell(dark,0,.405,.68,.259,.271,.122)
    for s in [-1,1]:
        side = 'L' if s < 0 else 'R'
        joint('Core')
        plate(hot,[(0,.807,.869),(s*.14,.405,.872),(0,.002,.881)],(s*.041,.405,.917))
        joint()
        plate(iron,[(s*.018,1.825,.202),(s*.251,1.674,.268),(s*.434,1.415,.243),
                    (s*.269,1.309,.509),(s*.011,1.183,.619)],(s*.121,1.45,.556))
        plate(lit,[(s*.025,1.203,.597),(s*.354,1.357,.421),(s*.214,1.185,.538),
                  (s*.044,1.106,.593)],(s*.136,1.211,.589))
        plate(bone,[(s*.396,1.346,.385),(s*.112,1.077,.586),(s*.069,.873,.548),
                    (s*.308,1.001,.381)],(s*.268,1.181,.557))
        rod(iron,(s*.309,1.442,.033,.187),(s*.581,1.821,.027,.138),
            (s*.443,2.343,-.084,.005),n=5)
        rod(lit,(s*.417,1.501,.15,.035),(s*.652,1.822,.101,.02),
            (s*.443,2.342,-.081,.002))
        rod(dark,(s*.096,1.531,.217,.13),(s*.218,2.001,.206,.076),
            (s*.077,2.442,.103,.002),n=5)
        for j in range(4):
            rod(iron,(s*.019,.071-j*.226,.522,.075),(s*(.508-.059*j),.216-j*.201,.388,.13),
                (s*(.745-.105*j),.416-j*.175,.065,.009),n=5)
            rod(lit,(s*.019,.036-j*.226,.48,.022),(s*(.547-.061*j),.192-j*.214,.355,.013))
        # Bladed shoulder, hanging arms and claws
        shell(dark,s*.859,.685,-.07,.406,.448,.375,8)
        plate(iron,[(s*.301,.882,.175),(s*.957,1.221,.111),(s*1.473,.931,-.008),
                    (s*1.16,.363,.138),(s*.745,.443,.386)],(s*.912,.915,.499),.132)
        for j in range(3):
            rod(dark,(s*(.578+.259*j),.906,.066,.178),
                (s*(1.081+.413*j),1.627-.19*j,.01,.002),n=5)
        joint('Arm'+side, (s*.968, .59, .05))
        rod(dark,(s*.968,.59,.05,.24),(s*1.239,-.014,-.031,.209),
            (s*1.397,-.576,.318,.253),(s*1.518,-.836,.427,.151))
        plate(iron,[(s*1.568,.377,.032),(s*1.637,-.411,.209),(s*1.551,-.839,.591),
                   (s*1.146,-.292,.363)],(s*1.419,-.302,.593))
        rod(lit,(s*1.562,.301,.073,.016),(s*1.412,-.292,.602,.047),
            (s*1.538,-.806,.588,.012))
        shell(iron,s*1.518,-.858,.432,.22,.212,.177,8,4)
        for i in range(4):
            x=1.368+.105*i
            rod(bone,(s*x,-.892,.442,.084),(s*(x-.005),-1.106-.031*i,.61,.065),
                (s*(x-.162),-1.455+.041*i,.78,.002),n=4)
        # Serrated outer wings with missing feathers
        joint('Wing'+side, (s*.6, .327, -.459))
        rod(iron,(s*.6,.327,-.459,.211),(s*1.79,1.418,-.642,.207),
            (s*2.891,2.249,-.421,.002),n=5)
        for j in range(8):
            x = .625+.172*j
            h = .512+.147*j
            tip = 1.563+j*.172+.1*cos(j*.81)
            end = -.816+.335*j-.464*(j in (1,4,6))
            plate(dark,[(s*x,h,-.522),(s*(x+.207),h+.161,-.66),
                      (s*(tip-.15),end+.658,-.624),(s*tip,end,-.521),
                      (s*(tip-.291),end+.419,-.492)],(s*(tip-.371),end+.716,-.308),.095)
            rod(iron,(s*(x+.064),h,-.44,.083),(s*(tip-.278),end+.462,-.411,.066),
                (s*tip,end,-.52,.001),n=4)
            if j%2==0:
                rod(lit,(s*(x+.082),h-.088,-.355,.021),
                    (s*(tip-.33),end+.619,-.253,.031),(s*tip,end,-.483,.004))
        for j in range(4):
            rod(iron,(s*(1.266+.221*j),1.038+.219*j,-.632,.142),
                (s*(1.755+.256*j),1.953+.172*j,-.618,.002),n=4)
        joint()
        for i in range(5):
            x=.112+.135*i
            end = -2.47+.234*i-.237*(i==2)
            plate(iron if i%2 else dark,[(s*(x-.133),-.382,-.25*i+.28),
                (s*(x+.102),-.246,-.2*i+.164),(s*(x+.289),-1.232,-.14*i+.062),
                (s*x*1.72,end,-.48),(s*(x-.022),-1.149,.092-.23*i)],(s*x,-.975,.182-.119*i))
            rod(lit,(s*x,-.991,.197-.117*i,.019),(s*x*1.72,end,-.469,.003))

for name, build, color, flare in [
    ('hound',build_hound,(1.,.115,.001),(1.,.466,.028)),
    ('oracle',build_oracle,(.382,.008,1.),(.986,.242,1.)),
    ('warden',build_warden,(1.,.001,.016),(1.,.064,.074))
]:
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.context.preferences.filepaths.save_version=0
    parts.clear()
    dark=material('Graphite',(.016,.019,.039),.55)
    iron=material('Chrome',(.209,.213,.313),.612,.105)
    bone=material('Fossil',(.815,.747,.651),.218,.132)
    lit=material('Arc',color,.02,4.)
    hot=material('Plasma',flare,.005,16.)
    joint()
    build()
    for label,(pivot,verts,faces,slots,indices) in parts.items():
        mesh=bpy.data.meshes.new(label)
        mesh.from_pydata(verts,[],faces)
        for mat in slots:
            mesh.materials.append(mat)
        mesh.polygons.foreach_set('material_index',indices)
        bm=bmesh.new()
        bm.from_mesh(mesh)
        bmesh.ops.recalc_face_normals(bm,faces=list(bm.faces))
        bmesh.ops.triangulate(bm,faces=list(bm.faces))
        bm.to_mesh(mesh)
        bm.free()
        mesh.update()
        obj=bpy.data.objects.new(label,mesh)
        obj.location=pivot
        bpy.context.collection.objects.link(obj)
    bpy.ops.wm.save_as_mainfile(filepath=str(root/'art'/f'{name}.blend'))
    bpy.ops.export_scene.gltf(filepath=str(root/'assets'/f'{name}.glb'),export_format='GLB',export_yup=True)

"""Run with blender -b -t 2 -P art/ice.py to rebuild the sentinel."""
from pathlib import Path
from math import sin, cos, tau
import bpy
import bmesh
from mathutils import Vector

root = Path(__file__).resolve().parent.parent
bpy.ops.wm.read_factory_settings(use_empty=True)
bpy.context.preferences.filepaths.save_version = 0
parts = {}


def finish(name, rgb, metal, glow=0):
    mat = bpy.data.materials.new(name)
    mat.use_nodes = True
    mat.diffuse_color = (*rgb, 1)
    shader = mat.node_tree.nodes.get("Principled BSDF")
    shader.inputs["Base Color"].default_value = (*rgb, 1)
    shader.inputs["Metallic"].default_value = metal
    shader.inputs["Roughness"].default_value = 0.36
    shader.inputs["Emission Color"].default_value = (*rgb, 1)
    shader.inputs["Emission Strength"].default_value = glow
    return mat


bone = finish("Porcelain", (0.76, 0.79, 0.84), 0.20, 0.22)
ash = finish("Titanium", (0.19, 0.23, 0.3), 0.63, 0.054)
black = finish("Obsidian", (0.016, 0.021, 0.038), 0.5)
red = finish("Alarm", (1, 0.002, 0.016), 0.1, 6)
hot = finish("Retina", (1, 0.04, 0.022), 0, 35)


def part(name, x=0, height=0, depth=0):
    global active
    active = name
    parts.setdefault(name, (Vector((s*x, -depth, height)), {}, [], [], []))


def add(mat, verts, faces):
    _, slots, v, f, indices = parts[active]
    slot = slots.setdefault(mat, len(slots))
    indices.extend([slot] * len(faces))
    i = len(v)
    v.extend(verts)
    f.extend(tuple(i + x for x in face) for face in faces)


def plate(mat, coords, peak, thickness=.095):
    # x, height, forward offset
    pts = [(s*x, -d, z) for x, z, d in coords]
    n = len(pts)
    verts = pts + [(x, y+thickness, z) for x, y, z in pts] + [(s*peak[0], -peak[2], peak[1])]
    faces = [tuple(range(n, 2*n))]
    for i in range(n):
        j = (i+1) % n
        faces.extend([(i, j, 2*n), (i, j, j+n, i+n)])
    add(mat, verts, faces)


def rail(mat, path, n=5, aspect=1):
    pts = [Vector((s*x, -d, z)) for x, z, d, r in path]
    verts, faces = [], [tuple(range(n))]
    for i, p in enumerate(pts):
        along = (pts[min(len(pts)-1, i+1)] - pts[max(0, i-1)]).normalized()
        a = along.cross(Vector((0, -1, 0)))
        if a.length_squared < .0001:
            a = Vector((1, 0, 0))
        a.normalize()
        b = a.cross(along)
        for j in range(n):
            t = j*tau/n
            verts.append(p + path[i][3]*(cos(t)*a + aspect*sin(t)*b))
            if i:
                k, l = i*n+j, i*n+(j+1)%n
                faces.append((k-n, l-n, l, k))
    faces.append(tuple(range(len(verts)-n, len(verts))))
    add(mat, verts, faces)


def arc(mat, center, radius, width, angle=0., extent=tau, segments=24):
    x, h, d = center
    rail(mat, [(x+radius*cos(a), h+radius*sin(a), d, width)
               for a in (angle+extent*i/segments for i in range(segments+1))], 4)


def socket(x, h, d, radius):
    arc(black, (x, h, d), radius, .27*radius, segments=10)
    arc(ash, (x, h, d+.19*radius), .64*radius, .24*radius, segments=8)
    rail(black, [(x-.58*radius,h,d+.29*radius,.18*radius),
                 (x+.58*radius,h,d+.29*radius,.18*radius)], 4)


def shell(mat, border, boss):
    # A bevel ring and a recessed dark gasket separate adjoining face plates.
    plate(black, border, boss)
    cap = [Vector(point).lerp(Vector(boss), .055)+Vector((0,0,.012)) for point in border]
    top = [v.lerp(Vector(boss), .078)+Vector((0,0,.013)) for v in cap]
    verts = [(s*x,-d,h) for x,h,d in cap+top+[Vector(boss)+Vector((0,0,.025))]]
    n = len(border)
    faces = [tuple(range(n))]
    for i in range(n):
        j = (i+1)%n
        faces.extend([(i,j,j+n,i+n), (i+n,j+n,2*n)])
    add(mat, verts, faces)


def etch(border, boss, path, radius, mat=black):
    # Barycentric coordinates follow the exact slope of each triangular facet.
    a,b,c = (Vector(p) for p in (border[0],border[1],boss))
    rail(mat, [(*(a*(1-u-v)+b*u+c*v+Vector((0,0,.028))),radius) for u,v in path], 4)


s = 1
part("Skull")
rail(black, [(0,-.57,.04,.17),(0,-.21,0,.45),(0,.15,0,.555),
             (0,.48,-.03,.5),(0,.67,-.05,.33),(0,.735,-.05,.14)], 12, .92)
# Sockets, optics and short radial marks on the aft cooling fan.
for r,d,mat,w in [(.41,-.335,ash,.048),(.365,-.386,red,.009),(.29,-.444,ash,.044),
                  (.21,-.479,black,.054),(.158,-.512,red,.017),(.123,-.524,ash,.028)]:
    arc(mat, (0,.122,d), r,w,segments=30)
for j in range(12):
    a=tau*j/12
    rail(ash,[(.146*cos(a),.122+.146*sin(a),-.532,.012),
              (.282*cos(a+.19),.122+.282*sin(a+.19),-.46,.034)],4)
    arc(black,(0,.122,-.391),.336,.016,a,.285,4)
# A motorised optical wheel sits between the two brow shields.
rail(black,[(0,.474,.442,.126),(0,.474,.583,.116)],12)
arc(ash,(0,.474,.574),.117,.017,segments=18)
arc(red,(0,.474,.596),.074,.007,segments=18)
part("Reticle",0,.474,.555)
for j in range(3):
    a=j*tau/3
    arc(bone,(0,.474,.611),.094,.012,a+.14,1.46,7)
    arc(red,(0,.474,.614),.094,.009,a+1.68,.45,3)
    rail(ash,[(.055*cos(a),.474+.055*sin(a),.61,.016),
              (.029*cos(a+.32),.474+.029*sin(a+.32),.619,.008)],4)
rail(red,[(0,.445,.618,.015),(0,.474,.621,.027),(0,.503,.618,.015)],6)
# The recessed throat flares behind the teeth as the mandibles rotate.
part("Mouth", 0, -.337, .47)
rail(red, [(0,-.444,.47,.001),(0,-.351,.47,.091),
           (0,-.298,.47,.073),(0,-.242,.47,.001)], 8, .58)
rail(hot, [(0,-.398,.52,.001),(0,-.337,.52,.031),
           (0,-.274,.52,.001)], 6, .44)
for s in (-1, 1):
    side = "L" if s < 0 else "R"
    part("Horn" + side, .34, .4, 0)
    # Three porcelain sections wrap a carbon horn with a red filament.
    horn = [(.34,.4,0,.226),(.685,.71,-.08,.171),(.833,1,-.17,.09),
            (.74,1.41,-.18,.003)]
    rail(black,horn,8)
    for b,c,pieces in [(horn[0],horn[1],2),(horn[1],horn[2],3),(horn[2],horn[3],4)]:
        for j in range(pieces):
            collar=[]
            for u,r in [(.04,1.04),(.16,1.11),(.8,1.07),(.91,1.01)]:
                x,h,d,radius=Vector(b).lerp(Vector(c),(j+u)/pieces)
                collar.append((x,h,d,radius*r))
            rail(bone if j==pieces-1 else ash, collar,8)
    rail(red,[(.422,.424,.23,.024),(.717,.707,.12,.019),(.865,1,-.056,.011),
              (.766,1.34,-.146,.004)],5)
    rail(ash,[(.724,.77,-.091,.099),(.974,.921,-.21,.048),(1.06,1.2,-.31,.003)])
    rail(bone,[(.976,.94,-.213,.054),(1.016,1.045,-.247,.038),(1.061,1.2,-.309,.002)])
    rail(ash,[(.13,.56,-.14,.163),(.33,.82,-.225,.103),(.29,1.13,-.37,.002)])
    rail(red,[(.105,.635,.032,.038),(.297,.858,-.094,.017),(.29,1.13,-.36,.002)])
    for j in range(3):
        h = .3-j*.245
        part(f"Vane{side}{j}",.418,h,-.04)
        end = (1.032-j*.045,h+.39-j*.3,-.53)
        ridge = (.724,h+.11-j*.115,-.22)
        plate(ash,[(.41,h+.137,-.061),(.76,h+.152-j*.109,-.277),end,
                   (.686,h-.048-j*.108,-.244),(.415,h-.105,-.032)],
              (.68,h+.09-j*.115,-.114), .075)
        rail(red,[(.506,h,-.016,.025),(.75,h+.103-j*.115,-.129,.019),(*end,.002)],4)
        rail(ash,[(.457,h-.12,.051,.029),(*ridge,.041),(*end,.002)],4)
    part("Skull")
    # Cheek hinges and braided traces connect the mask to the fan.
    for j in range(3):
        h = .17-j*.124
        rail(ash,[(.428,h,.17,.067),(.578,h-.06,.034,.042),
                  (.476,h-.24,-.22,.039),(.28,h-.27,-.29,.024)],7)
        rail(red,[(.496,h+.015,.162,.012),(.593,h-.05,.031,.014),
                  (.507,h-.226,-.215,.007)],4)
    rail(ash,[(.29,.358,.162,.16),(.502,.33,.217,.13),(.578,.308,.189,.079)],9)
    socket(.538,.318,.292,.066)
    # Separate etched porcelain shells, a central ridge and dark orbital cavity.
    brow=[(.011,.748,.183),(.291,.683,.198),(.551,.489,.267),
          (.405,.344,.454),(.068,.098,.631),(.009,.16,.656)]
    crest=(.172,.43,.554)
    shell(bone,brow,crest)
    etch(brow[1:3],crest,[(.12,.13),(.12,.47),(.37,.48),(.41,.38),(.71,.14)],.0072)
    etch(brow[1:3],crest,[(.16,.17),(.16,.42),(.34,.43)],.0038,red)
    etch(brow[3:5],crest,[(.099,.11),(.28,.19),(.53,.18),(.69,.09)],.007)
    if s>0:
        for i in range(3):
            etch(brow[:2],crest,[(.315+i*.109,.149),(.334+i*.09,.308)],.008)
    else:
        etch(brow[:2],crest,[(.25,.21),(.4,.21),(.49,.284),(.629,.284)],.007)
    shell(ash,[(.271,.642,.26),(.609,.623,.11),(.552,.467,.3),
               (.404,.345,.455)], (.473,.487,.327))
    plate(black, [(.03,.108,.612),(.458,.386,.409),(.55,.227,.35),
                  (.332,-.048,.509),(.098,-.078,.57)], (.252,.136,.546))
    rail(ash,[(.013,.723,.22,.019),(.018,.576,.468,.028),(.018,.499,.54,.021)])
    rail(red,[(.005,.739,.227,.009),(.006,.595,.459,.012),(.006,.52,.54,.008)])
    part("Brow"+side,.47,.376,.304)
    plate(ash,[(.048,.118,.652),(.198,.276,.613),(.559,.458,.337),
               (.443,.314,.458),(.235,.186,.57)],(.26,.29,.575),.043)
    rail(black,[(.056,.105,.65,.014),(.242,.203,.584,.026),
                (.436,.316,.474,.035),(.552,.44,.356,.002)],5)
    rail(red,[(.087,.132,.661,.003),(.233,.209,.603,.008),
              (.432,.316,.496,.011),(.507,.392,.419,.002)],4)
    for i in range(3):
        x=.277+.041*i
        h=.257+.022*i
        d=.594-.023*i
        rail(black,[(x,h,d,.007),(x+.022,h+.058,d-.009,.011)],4)
    part("Eye" + side, .24, .15, .56)
    plate(red, [(.066,.086,.625),(.461,.305,.444),(.35,.099,.512),
                (.138,.013,.607)], (.202,.116,.595))
    rail(hot, [(.092,.078,.63,.006),(.185,.101,.616,.027),
               (.318,.172,.546,.025),(.425,.262,.473,.003)], 6)
    # Narrow split pupil inside the diagonal optical strip.
    plate(black,[(.241,.171,.623),(.261,.138,.607),(.249,.058,.619),
                 (.229,.101,.636)],(.243,.117,.638),.016)
    rail(hot,[(.242,.124,.642,.006),(.244,.149,.642,.002)],4)
    part("Skull")
    shell(bone,[(.003,.21,.661),(.086,.089,.635),(.161,-.094,.594),
                (.07,-.183,.65),(.007,-.07,.684)],(.034,.026,.706))
    rail(black,[(.035,-.006,.727,.002),(.078,-.08,.696,.024),(.067,-.153,.672,.011)],4)
    part("Jaw" + side, .446, .026, .32)
    cheek = [(.128,-.063,.596),(.363,.031,.518),(.535,.221,.358),
             (.586,-.033,.283),(.364,-.196,.42),(.27,-.27,.504),(.107,-.229,.646)]
    edge = (.366,-.064,.556)
    shell(bone,cheek,edge)
    rail(black,[(.115,-.045,.606,.017),(.338,.03,.532,.033),(.522,.206,.366,.032)],5)
    rail(red,[(.143,-.044,.637,.004),(.34,.034,.58,.012),(.493,.19,.408,.006)],4)
    for j in range(4):
        etch((cheek[6],cheek[0]),edge,
             [(.13,.1+j*.12),(.36,.079+j*.12)],.012)
    etch(cheek[2:4],edge,[(.19,.11),(.29,.44),(.366,.459),(.53,.26)],.012)
    socket(.445,-.071,.523,.044)
    shell(ash,[(.555,.178,.318),(.584,-.083,.256),(.335,-.378,.363),
               (.351,-.198,.411)],(.502,-.141,.377))
    rail(red,[(.127,-.235,.59,.012),(.319,-.267,.47,.014),(.49,-.16,.32,.007)])
    rail(bone,[(.454,-.177,.311,.115),(.334,-.45,.392,.085),
               (.143,-.694,.464,.003)],5)
    rail(black,[(.476,-.181,.411,.027),(.342,-.441,.483,.022),
                (.184,-.651,.477,.004)],4)
    rail(red,[(.477,-.196,.437,.013),(.345,-.442,.508,.007),(.184,-.651,.482,.002)],4)
    for j in range(4):
        x = .047+j*.07
        d = .595-j*.025
        rail(ash,[(x,-.196,d,.05),(x,-.294+j*.014,d+.008,.039)],6)
        rail(bone,[(x,-.281+j*.014,d+.008,.039),(x,-.348+j*.014,d+.028,.036),
                   (x*.89,-.461-.111*(j==3),d-.03,.002)],5)
        rail(red,[(x,-.333,d-.078,.014),(x*.81,-.462,d-.135,.006)],4)
    for j in range(3):
        tail = []
        for k in range(14):
            t = k / 13
            tail.append((.13+.13*j+.113*sin(6*t+.81*j)+t*.118*j,
                         -.32-t*(1.086-.159*j-.06*s*sin(j+1)),
                         .028-.132*j-.35*t+.087*cos(8*t+j),
                         .063*(1-.8*t)))
        part(f"Tail{side}{j}", *tail[0][:3])
        rail(black,tail[:8],6)
        for k in (1,3,5):
            rail(ash,[(x,z,d,r*1.27) for x,z,d,r in tail[k:k+2]],6)
        part(f"Barb{side}{j}", *tail[7][:3])
        rail(black,tail[7:],5)
        for k in (7,10):
            rail(red,[(x,z,d,r*1.24) for x,z,d,r in tail[k:k+2]],5)
        x,z,d,_ = tail[-1]
        rail(red,[(x,z+.025,d,.023),(x,z-.011,d,.034),(x,z-.106,d-.015,.002)],4)
        rail(black,[(x,z+.098,d,.029),(x+.041,z+.031,d,.017),
                    (x+.02,z-.037,d,.002)],4)

for name, (pivot, slots, verts, faces, indices) in parts.items():
    mesh = bpy.data.meshes.new(name)
    mesh.from_pydata([Vector(v) - pivot for v in verts], [], faces)
    for mat in slots:
        mesh.materials.append(mat)
    mesh.polygons.foreach_set("material_index", indices)
    bm = bmesh.new()
    bm.from_mesh(mesh)
    bmesh.ops.recalc_face_normals(bm, faces=list(bm.faces))
    bmesh.ops.triangulate(bm, faces=list(bm.faces))
    bm.to_mesh(mesh)
    bm.free()
    mesh.update()
    obj = bpy.data.objects.new(name, mesh)
    if name != "Skull":
        parent = "Tail"+name[4:] if name.startswith("Barb") else "Skull"
        obj.parent = bpy.data.objects[parent]
        obj.location = pivot-parts[parent][0]
    else:
        obj.location = pivot
    bpy.context.collection.objects.link(obj)

bpy.ops.wm.save_as_mainfile(filepath=str(root / "art/ice.blend"))
bpy.ops.export_scene.gltf(filepath=str(root / "assets/ice.glb"), export_format="GLB", export_yup=True)

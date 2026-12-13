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


bone = finish("Porcelain", (0.76, 0.79, 0.84), 0.18, 0.17)
ash = finish("Titanium", (0.19, 0.23, 0.3), 0.55, 0.07)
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


def plate(mat, coords, peak):
    # x, height, forward offset
    pts = [(s*x, -d, z) for x, z, d in coords]
    n = len(pts)
    verts = pts + [(x, y+0.095, z) for x, y, z in pts] + [(s*peak[0], -peak[2], peak[1])]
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
        a = along.cross(Vector((0, -1, 0))).normalized()
        b = a.cross(along)
        for j in range(n):
            t = j*tau/n
            verts.append(p + path[i][3]*(cos(t)*a + aspect*sin(t)*b))
            if i:
                k, l = i*n+j, i*n+(j+1)%n
                faces.append((k-n, l-n, l, k))
    faces.append(tuple(range(len(verts)-n, len(verts))))
    add(mat, verts, faces)


s = 1
part("Skull")
rail(black, [(0,-.57,.04,.17),(0,-.21,0,.45),(0,.15,0,.555),
             (0,.48,-.03,.5),(0,.67,-.05,.33),(0,.735,-.05,.14)], 12, 0.92)
# The recessed throat flares behind the teeth as the mandibles rotate.
part("Mouth", 0, -.337, .47)
rail(red, [(0,-.444,.47,.001),(0,-.351,.47,.091),
           (0,-.298,.47,.073),(0,-.242,.47,.001)], 8, .58)
rail(hot, [(0,-.398,.52,.001),(0,-.337,.52,.031),
           (0,-.274,.52,.001)], 6, .44)
for s in (-1, 1):
    side = "L" if s < 0 else "R"
    part("Horn" + side, .34, .4, 0)
    # Swept crown and secondary tines
    rail(black, [(.34,.4,0,.226),(.685,.71,-.08,.171),(.833,1,-.17,.09),
                 (.74,1.41,-.18,.003)], 6)
    plate(bone, [(.4,.51,.265),(.694,.68,.104),(.858,1,-.089),
                 (.74,1.41,-.17),(.765,1,-.046),(.533,.747,.078)], (.675,.835,.113))
    rail(red, [(.415,.42,.211,.028),(.737,.704,.065,.018),(.898,.997,-.118,.006)])
    rail(ash, [(.724,.77,-.091,.099),(.974,.921,-.21,.048),(1.06,1.2,-.31,.003)])
    rail(ash, [(.13,.56,-.14,.163),(.33,.82,-.225,.103),(.29,1.13,-.37,.002)])
    rail(red, [(.105,.635,.032,.038),(.297,.858,-.094,.017),(.29,1.13,-.36,.002)])
    part("Skull")
    for j in range(3):
        z = .3-j*.245
        rail(ash, [(.418,z,-.04,.157),(.73,z+.12-j*.115,-.25,.102),
                   (1.032-j*.045,z+.39-j*.3,-.53,.003)], 4)
        rail(red, [(.55,z,-.008,.02),(.739,z+.099-j*.115,-.142,.016),
                   (1.032-j*.045,z+.39-j*.3,-.53,.002)], 4)
    # Brow, recessed eye sockets and optical elements
    plate(bone, [(.008,.735,.195),(.291,.683,.198),(.551,.489,.267),
                 (.405,.344,.454),(.068,.098,.631),(.009,.16,.656)], (.172,.43,.554))
    plate(ash, [(.271,.642,.26),(.609,.623,.11),(.552,.467,.3),
                (.404,.345,.455)], (.473,.487,.327))
    plate(black, [(.03,.108,.612),(.458,.386,.409),(.55,.227,.35),
                  (.332,-.048,.509),(.098,-.078,.57)], (.252,.136,.546))
    part("Eye" + side, .24, .15, .56)
    plate(red, [(.066,.086,.625),(.461,.305,.444),(.35,.099,.512),
                (.138,.013,.607)], (.202,.116,.595))
    rail(hot, [(.092,.078,.63,.006),(.185,.101,.616,.032),
               (.318,.172,.546,.026),(.425,.262,.473,.003)], 6)
    part("Skull")
    rail(red, [(.019,.472,.548,.011),(.019,.579,.414,.017),(.019,.69,.278,.008)])
    # Split nasal blade, zygomatic shield and open mandible
    plate(bone, [(.003,.21,.661),(.086,.089,.635),(.161,-.094,.594),
                 (.07,-.183,.65),(.007,-.07,.684)], (.034,.026,.706))
    part("Jaw" + side, .446, .026, .32)
    plate(bone, [(.128,-.063,.596),(.363,.031,.518),(.535,.221,.358),
                 (.586,-.033,.283),(.364,-.196,.42),(.27,-.27,.504),
                 (.107,-.229,.646)], (.366,-.064,.556))
    plate(ash, [(.555,.178,.318),(.584,-.083,.256),(.335,-.378,.363),
                (.351,-.198,.411)], (.502,-.141,.377))
    rail(red, [(.129,-.223,.553,.019),(.334,-.267,.425,.014),(.49,-.16,.32,.007)])
    rail(bone, [(.454,-.177,.311,.115),(.334,-.45,.392,.085),
                (.143,-.694,.464,.003)], 4)
    for j in range(4):
        x = .045+j*.069
        d = .595-j*.025
        rail(bone, [(x,-.196,d,.048),(x,-.324+j*.014,d+.008,.04),
                    (x*.89,-.461-.111*(j==3),d-.054,.002)], 4)
        rail(red, [(x,-.332,d-.078,.014),(x*.81,-.462,d-.135,.006)], 4)
    # Segmented tails
    for j in range(3):
        tail = []
        for k in range(14):
            t = k / 13
            tail.append((.13+.13*j+.113*sin(6*t+.81*j)+t*.118*j,
                         -.32-t*(1.086-.159*j-.06*s*sin(j+1)),
                         .028-.132*j-.35*t+.087*cos(8*t+j),
                         .063*(1-.8*t)))
        part(f"Tail{side}{j}", *tail[0][:3])
        rail(black,tail,6)
        for k in range(1,13,2):
            rail(red if (k+j)%5==0 else ash, [(x,z,d,r*1.21) for x,z,d,r in tail[k:k+2]],6)
        x,z,d,_ = tail[-1]
        rail(red,[(x,z+.025,d,.02),(x,z-.071,d-.015,.002)],4)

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
    obj.location = pivot
    bpy.context.collection.objects.link(obj)

bpy.ops.wm.save_as_mainfile(filepath=str(root / "art/ice.blend"))
bpy.ops.export_scene.gltf(filepath=str(root / "assets/ice.glb"), export_format="GLB", export_yup=True)

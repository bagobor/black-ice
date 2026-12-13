"""Rebuild the three interactive machines with blender -b -P art/machinery.py."""
from math import cos, sin, pi, tau
from pathlib import Path
import bpy
import bmesh
from mathutils import Vector, Euler

root = Path(__file__).resolve().parents[1]
V = Vector
X, Y, Z = V((1,0,0)), V((0,1,0)), V((0,0,1))


def finish(name, rgb, metal, emission):
    m = bpy.data.materials.new(name)
    m.use_nodes = True
    m.diffuse_color = (*rgb,1)
    s = m.node_tree.nodes['Principled BSDF'].inputs
    s['Base Color'].default_value = m.diffuse_color
    s['Metallic'].default_value = metal
    s['Roughness'].default_value = .33
    s['Emission Color'].default_value = m.diffuse_color
    s['Emission Strength'].default_value = emission
    return m


def reset():
    global dark, steel, edge, brass, blue, frost, fire
    bpy.ops.wm.read_factory_settings(use_empty=True)
    bpy.context.preferences.filepaths.save_version = 0
    dark = finish('Carbon',(.013,.022,.046),.38,.12)
    steel = finish('Gunmetal',(.077,.128,.19),.61,.15)
    edge = finish('Pearl',(.47,.598,.688),.53,.13)
    brass = finish('Saffron',(.853,.293,.039),.52,.23)
    blue = finish('Ion',(.006,.157,1.),.21,3.2)
    frost = finish('Cryo',(.017,.832,1.),.13,5.)
    fire = finish('Amber',(1.,.277,.017),.12,6.)


def group(name, xyz=(0,0,0)):
    global label, pivot, points, polygons, indices, materials
    label, pivot = name, V(xyz)
    points, polygons, indices, materials = [], [], [], []


def geom(m, verts, faces):
    if m not in materials:
        materials.append(m)
    n = len(points)
    for p in verts:
        x,y,z = V(p)-pivot
        points.append((x,-z,y))
    polygons.extend(tuple(n+i for i in face) for face in faces)
    indices.extend([materials.index(m)]*len(faces))


def done():
    mesh = bpy.data.meshes.new(label)
    mesh.from_pydata(points,[],polygons)
    for material in materials:
        mesh.materials.append(material)
    for face,idx in zip(mesh.polygons,indices):
        face.material_index=idx
    bm=bmesh.new()
    bm.from_mesh(mesh)
    bmesh.ops.recalc_face_normals(bm,faces=list(bm.faces))
    bmesh.ops.triangulate(bm,faces=list(bm.faces))
    bm.to_mesh(mesh)
    bm.free()
    mesh.update()
    obj=bpy.data.objects.new(label,mesh)
    obj.location=(pivot.x,-pivot.z,pivot.y)
    bpy.context.collection.objects.link(obj)


def save(name):
    bpy.ops.wm.save_as_mainfile(filepath=str(root/'art'/f'{name}.blend'))
    bpy.ops.export_scene.gltf(filepath=str(root/'assets'/f'{name}.glb'),export_format='GLB',export_yup=True)


def skin(m, sections, closed=False):
    n = len(sections[0])
    k = len(sections)
    faces=[]
    for j in range(k if closed else k-1):
        a,b=n*j,n*((j+1)%k)
        for i in range(n):
            h=(i+1)%n
            faces.append((a+i,a+h,b+h,b+i))
    if not closed:
        faces.extend([tuple(range(n)), tuple(range(n*(k-1), n*k))])
    geom(m,[p for cross in sections for p in cross],faces)


def panel(m,p,size,cut=.04,rotation=(0,0,0)):
    x,y,z=[a*.5 for a in size]
    b=min(cut,x*.65,y*.65)
    a=min(b*.38,z*.5)
    r=Euler(rotation).to_matrix()
    c=V(p)
    layers=[]
    for h,d in [(-z,a),(-z+a,0.),(z-a,0.),(z,a)]:
        u,v=x-d,y-d
        corners=[(-u+b,-v),(u-b,-v),(u,-v+b),(u,v-b),(u-b,v),(-u+b,v),(-u,v-b),(-u,-v+b)]
        layers.append([c+r@V((i,j,h)) for i,j in corners])
    skin(m,layers)


def wheel(m,p,outer,inner,depth,n=40,axis=Z,start=0.,angle=tau):
    basis=X if abs(axis.x)<.99 else Z
    a,b=basis,axis.cross(basis)
    c=V(p)
    h=depth*.5
    rings=[]
    closed=angle==tau
    for j in range(n if closed else n+1):
        t=start+angle*j/n
        v=a*cos(t)+b*sin(t)
        rings.append([c+v*r+axis*z for r,z in [(outer,-h),(outer,h),(inner,h),(inner,-h)]])
    skin(m,rings,closed)


def pipe(m,nodes,r,n=10):
    nodes=[V(p) for p in nodes]
    sections=[]
    ref=(nodes[1]-nodes[0]).normalized().orthogonal()
    for i,p in enumerate(nodes):
        v=(nodes[min(i+1,len(nodes)-1)]-nodes[max(0,i-1)]).normalized()
        u=v.cross(ref).normalized()
        ref=u.cross(v).normalized()
        sections.append([p+r*(ref*cos(tau*j/n)+u*sin(tau*j/n)) for j in range(n)])
    skin(m,sections)


def bar(m,p,q,r,n=10):
    pipe(m,[p,q],r,n)


def pump():
    reset()
    group('Base')
    h=1.15
    def focus(z): return (0,h,z)
    panel(dark,(0,.12,-.026),(2.51,.24,1.45),.075)
    panel(steel,(0,.337,-.06),(2.29,.25,1.31),.073)
    panel(steel,focus(-.22),(2.,1.77,.96),.245)
    panel(dark,focus(-.69),(1.78,1.61,.245),.16)
    for i in range(-4,5):
        panel(steel,(i*.182,h,-.817),(.088,1.29,.053),.018)
    for s in (-1,1):
        # Supply lines, return coils and buttresses.
        pipe(steel,[(s*.71,1.8,-.4),(s*.82,2.119,-.4),(s*1.09,2.119,-.4),
            (s*1.234,1.922,-.4),(s*1.234,.5,-.4),(s*1.04,.282,-.4)],.142,12)
        pipe(dark,[(s*.72,1.64,.05),(s*.88,1.97,.061),(s*1.11,1.97,.15),
            (s*1.224,1.78,.267),(s*1.224,.64,.267),(s*.96,.354,.18)],.154,12)
        bar(blue,(s*1.224,.67,.267),(s*1.224,1.75,.267),.157,12)
        for y in (.63,.707,1.13,1.26,1.682,1.781):
            bar(steel,(s*1.224,y-.038,.267),(s*1.224,y+.038,.267),.176,12)
            panel(brass,(s*1.229,y,.434),(.145,.045,.044),.012)
        for y in (.788,.85,1.43,1.492):
            wheel(frost,(s*1.224,y,.267),.16,.149,.021,12,Y)
        for y in (.62,1.72):
            wheel(brass,(s*1.234,y,-.4),.161,.139,.138,12,Y)
        panel(dark,(s*.915,h,.112),(.26,1.74,.764),.11)
        for j in range(7):
            panel(edge,(s*.919,.72+.147*j,.511),(.132,.058,.056),.012)
        for y in (.243,2.03):
            panel(brass,(s*.8,y,.134),(.413,.204,.89),.06)
            panel(dark,(s*.8,y,.604),(.28,.099,.08),.032)
            panel(frost,(s*.8,y,.65),(.16,.027,.026),.008)
    for material,z,r,d in [(dark,.245,.957,.55),(steel,.423,.922,.26),(dark,.532,.834,.106)]:
        bar(material,(0,h,z-d*.5),(0,h,z+d*.5),r,48)
    wheel(edge,focus(.572),.902,.853,.102)
    wheel(blue,focus(.59),.744,.072,.022)
    wheel(dark,focus(.613),.642,.421,.02)
    wheel(frost,focus(.619),.68,.658,.019)
    wheel(frost,focus(.619),.401,.358,.012)
    for j in range(12):
        t=j*tau/12
        wheel(steel,focus(.626),.629,.438,.056,4,Z,t+.03,.415)
    done()
    group('Rotor',focus(.54))
    wheel(frost,focus(.699),.628,.606,.035)
    for j in range(9):
        t=j*tau/9
        def blade(m,r1,r2,w,z):
            cross=[]
            for i in range(8):
                k=i/7
                r=r1+(r2-r1)*k
                u=t+k*k*.513
                cross.append([(r*cos(u+b),h+r*sin(u+b),z+a) for a,b in
                             [(0.,0.),(0.,w),(.024,w),(.061,0.)]])
            skin(m,cross)
        blade(edge,.17,.586,.382,.646)
        blade(frost if j%3==0 else steel,.296,.589,.044,.683)
    bar(dark,focus(.62),focus(.765),.21,12)
    wheel(brass,focus(.761),.174,.13,.035,12)
    bar(frost,focus(.76),focus(.8),.099,6)
    done()
    group('Housing',focus(.78))
    wheel(steel,focus(.73),.919,.66,.124,40)
    wheel(blue,focus(.805),.889,.853,.036)
    for j in range(8):
        t=j*tau/8
        wheel(edge if j%2==0 else steel,focus(.813),.931,.689,.083,7,Z,t+.059,tau/8-.118)
        wheel(dark,focus(.861),.846,.743,.019,5,Z,t+.115,tau/8-.23)
        wheel(frost,focus(.879),.812,.788,.02,4,Z,t+.145,tau/8-.29)
        bar(brass,(.781*cos(t),h+.781*sin(t),.781),(.781*cos(t),h+.781*sin(t),.874),.052,6)
        if j%2==0:
            panel(steel,(.584*cos(t),h+.584*sin(t),.809),(.296,.105,.083),.026,(0,0,t))
            panel(brass,(.514*cos(t),h+.514*sin(t),.857),(.07,.092,.021),.019,(0,0,t))
    done()
    save('pump')


def breaker():
    reset()
    group('Base')
    panel(dark,(0,.141,-.114),(1.346,.282,.651),.119)
    panel(steel,(0,.482,-.134),(1.,.47,.499),.114)
    panel(steel,(0,1.154,-.161),(1.237,1.417,.521),.186)
    panel(edge,(0,1.163,.111),(1.123,1.27,.07),.111)
    panel(dark,(0,1.163,.148),(.992,1.14,.061),.081)
    panel(steel,(0,1.143,.177),(.41,.804,.045),.073)
    panel(dark,(0,1.143,.201),(.25,.771,.014),.046)
    for s in (-1,1):
        pipe(brass,[(s*.43,.39,-.051),(s*.64,.57,-.067),(s*.64,1.593,-.067),
             (s*.482,1.791,-.067)],.056)
        bar(edge,(s*.21,1.12,.18),(s*.39,1.12,.18),.092,12)
        for j in range(4):
            panel(blue if j==3 else frost,(s*.383,.704+.073*j,.19),(.111,.041,.024),.009)
        for j in range(4):
            panel(brass,(s*.366,1.31+.093*j,.185),(.142,.047,.035),.012,(0,0,s*.24))
        for j in range(5):
            panel(dark,(s*(.064+.077*j),.377,.121),(.043,.121,.036),.009)
        panel(frost,(s*.41,.14,.221),(.32,.028,.039),.012)
        panel(dark,(s*.33,1.147,-.428),(.117,.98,.033),.017)
    panel(steel,(0,1.786,-.045),(.652,.203,.462),.036)
    panel(frost,(0,1.797,.197),(.477,.064,.048),.019)
    group_pivot=(0,1.12,.166)
    done()
    group('Switch',group_pivot)
    for s in (-1,1):
        bar(brass,(s*.168,1.12,.166),(s*.168,1.464,.347),.055,8)
        bar(steel,(s*.246,1.464,.347),(s*.328,1.464,.347),.094,8)
        bar(edge,(s*.167,1.12,.166),(s*.27,1.12,.166),.074,10)
    bar(fire,(-.25,1.464,.347),(.25,1.464,.347),.085,12)
    for x in (-.182,0,.182):
        bar(brass,(x-.016,1.464,.347),(x+.016,1.464,.347),.09,12)
    done()
    save('breaker')


def regulator():
    reset()
    group('Base')
    for y,h,r,mat in [(.1,.2,.789,dark),(.232,.075,.72,brass),(.374,.232,.635,steel),
                      (.493,.065,.701,dark),(.546,.05,.712,fire),(.629,.114,.664,steel)]:
        bar(mat,(0,y-h/2,0),(0,y+h/2,0),r,12)
    for j in range(12):
        a=tau*j/12
        panel(brass,(.616*sin(a),.381,.616*cos(a)),(.211,.213,.094),.033,(0,a,0))
        panel(dark,(.668*sin(a),.381,.668*cos(a)),(.154,.162,.032),.023,(0,a,0))
        panel(fire,(.693*sin(a),.381,.693*cos(a)),(.045,.102,.011),.012,(0,a,0))
    wheel(fire,(0,.689,0),.523,.449,.034,36,Y)
    for s in (-1,1):
        pipe(steel,[(s*.467,.376,0),(s*.813,.589,0),(s*.921,1.12,0),
            (s*.921,1.683,0),(s*.875,1.936,0)],.119,8)
        for y in (1.212,1.47,1.74):
            wheel(brass,(s*.918,y,0),.131,.092,.12,12,Y)
            panel(fire,(s*.918,y,.119),(.085,.056,.055),.014)
        panel(edge,(s*.866,.928,.065),(.239,.62,.24),.065,(0,0,-s*.18))
        bar(brass,(s*.876,1.927,0),(s*.804,2.2,0),.098,8)
        bar(fire,(s*.804,2.2,0),(s*.783,2.282,0),.082,8)
    c=(0,1.565,0)
    # Stable eight-point energy crystal
    for i in range(8):
        def point(j,z): return (.215*cos(tau*j/8),1.565+z,.215*sin(tau*j/8))
        geom(fire if i%2==0 else brass,[(0,2.013,0),point(i,0),point(i+1,0),(0,1.117,0)],
             [(0,1,2),(3,2,1),(0,3,1),(3,0,2)])
    done()
    group('Coil',c)
    for axis,radius,mat in [(Z,.738,brass),(V((.89,.46,0)).normalized(),.593,steel),
                            (V((0,.847,.53)).normalized(),.472,fire)]:
        wheel(mat,c,radius,radius-.055,.08,48,axis)
        for i in range(10):
            a=tau*i/10
            wheel(fire,c,radius-.059,radius-.084,.092,5,axis,a+.05,.442)
            wheel(edge,c,radius+.022,radius-.064,.11,3,axis,a-.062,.124)
    for i in range(12):
        a=tau*i/12
        panel(brass,(.743*cos(a),1.565+.743*sin(a),0),(.088,.156,.128),.022,(0,0,a))
        panel(fire,(.78*cos(a),1.565+.78*sin(a),.074),(.037,.103,.042),.009,(0,0,a))
    done()
    save('regulator')


pump()
breaker()
regulator()

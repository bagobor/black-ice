"""Rebuild the three Black Ice creatures with blender -b -P art/beasts.py."""
from math import cos, sin, tau, pi
from pathlib import Path
import bpy
import bmesh
from mathutils import Vector

root = Path(__file__).resolve().parent.parent
parts = {}
parents = {}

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


def joint(name='Body', pivot=(0, 0, 0), parent='Body'):
    # All joints share a model-space rest pose, with local geometry around each pivot.
    global active
    if name not in parts:
        if name != 'Body':
            assert parent in parts
            parents[name] = parent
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
    axis = None
    for i, p in enumerate(pts):
        along = (pts[min(len(pts)-1, i+1)]-pts[max(0,i-1)]).normalized()
        # Parallel transport keeps the cable cross sections stable through sharp bends.
        if axis is None:
            axis = along.cross(Vector((0,0,1)))
        else:
            axis -= along * axis.dot(along)
        if axis.length < .02:
            axis = along.orthogonal()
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


def cable(m, width, *points, n=5):
    rod(m, *((*p,width) for p in points), n=n)


def disc(m, x, y, z, radius, depth, n=10):
    rod(m,(x,y,z-depth,radius*.86),(x,y,z,radius),
        (x,y,z+depth*.48,radius*.76),n=n)


def build_hound():
    # The armored thorax stays low as the hips spread out either side.
    shell(dark,0,.06,-.24,.405,.435,.605)
    shell(enamel,0,.06,-.49,.36,.381,.369,10)
    for i in range(5):
        z = -.09-i*.143
        rod(bone,(0,.27,z,.119),(0,.5-i*.019,z-.137,.069),
            (0,.67-i*.019,z-.224,.002),n=4)
        for s in [-1,1]:
            rib = [(s*.02,.426,z+.04),(s*.25,.36,z+.12),
                   (s*.41,.19,z),(s*.341,-.147,z-.072),(s*.282,.097,z-.21)]
            plate(iron if i%2 else enamel,rib,(s*.31,.296,z-.046),.042)
            cable(ember,.013,(s*.03,.444,z+.027),(s*.222,.398,z+.103),(s*.39,.265,z+.042))
    for s in [-1,1]:
        for i in range(4):
            side = 'L' if s < 0 else 'R'
            label = f'{side}{i}'
            u, h, a = .72+i*.116, .24+i*.092, .65-i*.305
            base = .54-i*.28
            hip = (s*.2,0,base)
            knee = (s*u,h,a)
            foot = (s*(.86+i*.116),-.81,.88-i*.5)
            shell(dark,*hip,.151,.124,.118,8,4)
            joint('Leg'+label, hip)
            rod(dark,(*hip,.116),(s*.411,.018,base,.091),(*knee,.093),n=7)
            rod(iron,(s*.316,.019,base,.116),(s*.415,.074,base,.129),
                (s*(u-.048),h+.016,a,.081),n=6)
            cable(bone,.025,(s*.364,.058,base+.101),(s*(u-.054),h+.04,a+.071))
            cable(ember,.013,(s*.31,-.041,base+.078),(s*.411,.008,base+.116),
                  (s*(u-.047),h-.018,a+.082))
            shell(enamel,*knee,.137,.134,.132,8,5)
            disc(iron,s*u,h,a+.108,.091,.037)
            disc(lit,s*u,h,a+.125,.053,.031)
            rod(iron,(*knee,.115),(s*(u+.098),h+.17,a-.038,.061),
                (s*(u+.172),h+.287,a-.11,.003),n=4)
            joint('Knee'+label,knee,'Leg'+label)
            x,y,z = foot
            shin = (s*(u+.103),-.081,.61*a+.39*z)
            rod(dark,(*knee,.111),(*shin,.09),(x,-.603,z,.045),(*foot,.064),n=6)
            # A long tapered shin blade covers the twin piston rods.
            plate(bone,[(s*(u-.061),h-.062,a+.074),(s*(u+.083),h+.014,a+.084),
                        (shin[0]+s*.081,shin[1],shin[2]+.066),
                        (x+s*.013,y+.014,z+.021),
                        (shin[0]-s*.062,shin[1]-.11,shin[2]+.046)],
                  (shin[0],shin[1],shin[2]+.14),.09)
            cable(iron,.034,(s*(u-.075),h-.059,a),(x-s*.044,y+.044,z-.03))
            cable(lit,.013,(s*(u-.015),h-.116,a+.122),
                  (shin[0]-.024*s,-.069,shin[2]+.137),(x,-.697,z+.043))
            joint('Foot'+label,foot,'Knee'+label)
            shell(iron,*foot,.074,.071,.073,7,4)
            for dx in [-.037,.037]:
                rod(dark,(x+dx,y,z,.043),(x+dx*1.26,-.883,z+.068,.052),
                    (x+dx*1.4,-.91,z+.156,.014),n=5)
                rod(bone,(x+dx*1.26,-.882,z+.042,.029),(x+dx*1.4,-.928,z+.193,.003),n=4)
            disc(lit,x,y+.006,z+.068,.025,.014,7)
            joint()
    # A folding row of interlocked vertebrae leads to a bladed counterweight.
    spine = [(0,.18,-.679),(0,.3,-.929),(0,.499,-1.135),
             (0,.757,-1.238),(0,.975,-1.178),(0,1.097,-.919)]
    for i in range(5):
        x,y,z=spine[i]
        nx,ny,nz=spine[i+1]
        joint(f'Tail{i}',spine[i],f'Tail{i-1}' if i else 'Body')
        shell(dark,x,y,z,.097,.097,.097,8,4)
        rod(iron,(x,y,z,.094),(0,(y+ny)*.5,(z+nz)*.5,.109),
            (nx,ny,nz,.068 if i<4 else .006),n=5)
        for s in [-1,1]:
            cable(ember,.012,(s*.085,y,z),(s*.101,(y+ny)*.5,(z+nz)*.5),(s*.048,ny,nz))
    rod(bone,(0,.971,-1.18,.091),(0,1.102,-.924,.08),(0,.923,-.693,.002),n=5)
    rod(hot,(0,1.08,-.937,.049),(0,.943,-.725,.002),n=4)
    joint('Head',(0,.04,.23))
    shell(dark,0,.067,.258,.439,.416,.438)
    shell(enamel,0,-.095,.422,.37,.321,.263)
    for s in [-1,1]:
        side='L' if s<0 else 'R'
        joint('Head')
        plate(bone,[(s*.009,.498,.247),(s*.264,.455,.253),(s*.483,.315,.284),
                    (s*.358,.266,.555),(s*.061,.265,.695)],(s*.157,.395,.571),.103)
        plate(iron,[(s*.026,.499,.256),(s*.13,.522,.335),(s*.173,.388,.631),
                    (s*.031,.281,.716)],(s*.064,.433,.61))
        # Three recessed optical sockets and a split nose guard.
        for j in range(3):
            x=s*(.092+.124*j)
            y=.207+.041*j
            z=.685-.099*j
            disc(dark,x,y,z,.107-.012*j,.072)
            disc(trim,x,y,z+.046,.079-.008*j,.023)
            shell(lit,x,y,z+.06,.066-.008*j,.064-.008*j,.041,9,4)
            shell(hot,x,y,z+.096,.017,.032-.005*j,.013,7,4)
        for j in range(3):
            rod(enamel,(s*.289,.285,-.12*j,.13),(s*(.542+.065*j),.536,.02-.226*j,.086),
                (s*(.465+.124*j),.802-.033*j,.029-.32*j,.003),n=5)
            cable(ember,.015,(s*.324,.303,.083-.119*j),(s*(.554+.065*j),.52,.091-.226*j),
                  (s*(.465+.124*j),.802-.033*j,.029-.32*j))
        for j in range(4):
            x = .042+j*.054
            y = .149-.017*j
            z = .73-j*.012
            rod(bone,(s*x,y,z,.04),(s*x*.91,y-.072,z+.035,.025),
                (s*x*.73,y-.119-.081*(j==3),z+.047,.002),n=5)
        joint('Fang'+side,(s*.27,.128,.267),'Head')
        rod(iron,(s*.27,.128,.267,.146),(s*.457,.043,.461,.11),
            (s*.522,-.17,.658,.081),(s*.286,-.47,.887,.002),n=5)
        rod(bone,(s*.302,.102,.555,.097),(s*.353,-.182,.692,.077),
            (s*.244,-.341,.797,.063),(s*.086,-.516,.893,.002),n=6)
        cable(lit,.017,(s*.388,.09,.557),(s*.424,-.163,.688),(s*.341,-.322,.823))
        rod(iron,(s*.038,-.314,.663,.072),(s*.269,-.23,.567,.093),
            (s*.349,-.017,.332,.089))
        for j in range(4):
            x = .044+j*.055
            y = -.294+.013*j
            z = .695-j*.014
            rod(bone,(s*x,y,z,.042),(s*x*.91,y+.13+.047*(j==2),z+.087,.002),n=4)
    joint('Throat',(0,-.039,.574),'Head')
    shell(lit,0,-.039,.574,.25,.235,.117)
    shell(hot,0,-.056,.638,.133,.132,.078)
    arc(iron,(0,-.039,.693),.172,.026,segments=20)


def build_oracle():
    # A mineral lens hangs inside a floating gimbal.
    shell(dark,0,.249,-.057,.666,.657,.514,16,10)
    shell(enamel,0,.249,.156,.615,.623,.416,16,10)
    shell(lit,0,.249,.282,.518,.462,.378,20,12)
    arc(iron,(0,.249,.376),.529,.093,segments=36)
    arc(trim,(0,.249,.451),.536,.018,segments=36)
    arc(lit,(0,.249,.348),.632,.019,segments=36)
    for j in range(16):
        a=j*tau/16
        arc(iron,(0,.249,-.187),.669,.05,a+.034,.312,6)
        arc(ember,(0,.249,-.274),.67,.018,a+.12,.218,5)
    joint('Iris',(0,.249,.525))
    shell(lit,0,.249,.525,.32,.329,.195,20,10)
    shell(dark,0,.249,.657,.16,.298,.105,16,8)
    shell(hot,0,.249,.758,.038,.219,.032,10,6)
    for i in range(28):
        a=tau*i/28
        rod(iron if i%2==0 else hot,(.176*cos(a),.249+.176*sin(a),.693,.009),
            (.317*cos(a),.249+.313*sin(a),.557,.015),n=4)
    for a in [0,pi]:
        arc(hot,(0,.249,.753),.11,.01,a-.36,.72,6)
    # Each leaf pivots at its brass drive hub. Local (r,v) is radial and tangential.
    for j in range(8):
        a=j*tau/8
        def polar(r,v,z):
            return (r*cos(a)-v*sin(a),.249+r*sin(a)+v*cos(a),z)
        joint(f'Petal{j}',polar(.568,0,.55))
        blade=[polar(.56,-.116,.515),polar(.638,.043,.455),polar(.466,.302,.504),
               polar(.217,.244,.689),polar(.17,.162,.746),polar(.326,-.037,.607)]
        plate(iron if j%2==0 else enamel,blade,polar(.421,.111,.671),.053)
        plate(dark,[polar(.523,-.097,.553),polar(.557,.021,.583),
                    polar(.315,.164,.697),polar(.238,.152,.739)],
              polar(.46,.039,.692),.031)
        cable(lit,.014,polar(.522,-.101,.561),polar(.338,-.027,.638),polar(.173,.153,.748))
        disc(trim,*polar(.568,0,.568),.069,.029)
        disc(dark,*polar(.568,0,.583),.046,.021)
        disc(hot,*polar(.568,0,.597),.022,.011)
    joint('Crown',(0,.249,-.089))
    arc(lit,(0,.249,.074),.706,.018)
    arc(iron,(0,.249,-.089),.854,.065,tilt=.205)
    arc(lit,(0,.249,-.023),.869,.015,tilt=.205)
    arc(ember,(0,.249,-.21),.96,.011,tilt=-.264)
    for j in range(12):
        a=tau*j/12
        arc(bone,(0,.249,-.09),.886,.046,a+.05,.414,6,.205)
        arc(lit,(0,.249,-.185),1.028,.016,a,.32,5)
        r=1.283 if j%3==0 else 1.114
        rod(enamel,(.72*cos(a),.249+.72*sin(a),-.1,.073),
            (.903*cos(a),.249+.903*sin(a),.03,.107),(r*cos(a),.249+r*sin(a),-.158,.003),n=4)
        cable(trim,.012,(.69*cos(a),.249+.69*sin(a),.091),
              (.918*cos(a),.249+.918*sin(a),.11),(r*cos(a),.249+r*sin(a),-.158))
        disc(hot,.898*cos(a),.249+.898*sin(a),.131,.033,.03,6)
        for k in range(4):
            b=a+.087*(k+1)
            r0=1.079 if k==1 else 1.023
            cable(ember,.008,(.974*cos(b),.249+.974*sin(b),.09),
                  (r0*cos(b),.249+r0*sin(b),.09),n=4)
    # The six cable chains terminate in small sampling forks.
    for s in [-1,1]:
        side='L' if s<0 else 'R'
        for j in range(3):
            path=[]
            for i in range(19):
                t=i/18
                path.append((s*(.097+j*.157+(.039+.125*t)*sin(t*8+j*2+s*.43)+.175*j*t),
                             -.184-t*(1.55-.176*j+.053*s),.041+.199*sin(t*5+j*1.4),
                             .067*(1-t*.767)))
            parent='Body'
            for k,label in enumerate(['Tendril','Coil','Tip']):
                link=f'{label}{side}{j}'
                nodes=path[k*6:k*6+7]
                joint(link,nodes[0][:3],parent)
                parent=link
                rod(dark,*nodes)
                rim=nodes[0][3]*1.16
                shell(iron,*nodes[0][:3],rim,rim,rim,7,4)
                for m in (0,2,4):
                    rod(ember if m==2 else iron,*[(x,y,z,w*1.136) for x,y,z,w in nodes[m:m+2]])
                cable(lit,.009,*[(x+.027*s,y,z+w*.94) for x,y,z,w in nodes],n=4)
            x,y,z,_=path[-1]
            for tip in [-1,1]:
                rod(lit,(x,y,z,.014),(x+tip*.039,y-.073,z+.045,.022),
                    (x+tip*.021,y-.158,z+.096,.002),n=4)
        joint()
        # Asymmetrical vanes silhouette the upper hemisphere.
        for j in range(3):
            rod(enamel,(s*.255,.647,.419,.098),(s*(.503+.113*j),.703-j*.122,.226,.097),
                (s*(.809+j*.14),1.055-j*.16,.166,.003),n=4)
            cable(lit,.014,(s*.261,.637,.516),(s*(.566+.126*j),.747-j*.107,.317),
                  (s*(.809+j*.14),1.055-j*.16,.167))


def build_warden():
    # Halo and central chassis
    joint('Halo', (0, 1.15, -.425))
    arc(iron,(0,1.15,-.425),1.073,.071)
    arc(ember,(0,1.15,-.451),1.342,.012,segments=72)
    arc(trim,(0,1.15,-.52),.971,.032,segments=64)
    for j in range(16):
        a = tau*j/16
        arc(lit,(0,1.15,-.327),1.092,.029,a,.315,6)
        rod(lit,(1.176*cos(a),1.15+1.176*sin(a),-.435,.019),
            (1.317*cos(a),1.15+1.317*sin(a),-.441,.002))
        for k in (1,2,3):
            b = a+k*tau/64
            cable(lit,.011,(1.152*cos(b),1.15+1.152*sin(b),-.373),
                  (1.011*cos(b),1.15+1.011*sin(b),-.373))
        if j%2==0:
            plate(trim,[(1.23*cos(a-.056),1.15+1.23*sin(a-.056),-.437),
                        (1.521*cos(a),1.15+1.521*sin(a),-.547),
                        (1.23*cos(a+.056),1.15+1.23*sin(a+.056),-.437)],
                  (1.37*cos(a),1.15+1.37*sin(a),-.349),.037)
    joint()
    rod(dark,(0,-1.048,-.076,.212),(0,-.378,-.015,.362),
        (0,.491,-.022,.711),(0,.875,-.086,.747),(0,1.176,-.107,.258),n=10,depth=.705)
    for j in range(6):
        y=-.981+j*.275
        shell(enamel,0,y,-.128,.261+j*.047,.176,.223+j*.056,9,4)
        disc(ember,0,y,.118+j*.072,.071,.042,5)
    joint('Head',(0,1.03,.03))
    shell(dark,0,1.282,.095,.423,.554,.432,10)
    joint('Core', (0, .405, .396))
    shell(lit,0,.405,.396,.467,.499,.303)
    arc(iron,(0,.405,.636),.425,.064)
    arc(hot,(0,.405,.693),.334,.019)
    shell(dark,0,.405,.68,.259,.271,.122)
    arc(ember,(0,.405,.726),.404,.022,segments=42)
    for j in range(14):
        a=j*tau/14
        rod(trim,(.283*cos(a),.405+.283*sin(a),.745,.02),
            (.363*cos(a),.405+.363*sin(a),.757,.032),
            (.45*cos(a),.405+.45*sin(a),.576,.059),n=5)
    for s in [-1,1]:
        side = 'L' if s < 0 else 'R'
        joint('Core')
        plate(hot,[(0,.807,.869),(s*.14,.405,.872),(0,.002,.881)],(s*.041,.405,.917))
        joint('Head')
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
        # A split death mask frames the two recessed embers.
        plate(enamel,[(s*.024,1.82,.222),(s*.256,1.69,.304),
                      (s*.324,1.421,.529),(s*.037,1.297,.672)],
              (s*.126,1.581,.528),.112)
        cable(trim,.016,(s*.033,1.778,.298),(s*.13,1.565,.546),
              (s*.073,1.344,.665))
        cable(lit,.021,(s*.037,1.751,.339),(s*.014,1.523,.581),
              (s*.014,1.246,.656))
        cable(hot,.024,(s*.051,1.203,.62),(s*.24,1.286,.529),(s*.337,1.349,.43))
        for j in range(3):
            x=.047+j*.066
            rod(iron,(s*x,1.152-j*.017,.565,.052),
                (s*x,1.056-j*.037,.629,.04),
                (s*(x+.04),.967-j*.073,.561,.002),n=4)
        joint()
        for j in range(4):
            rod(iron,(s*.019,.071-j*.226,.522,.075),(s*(.508-.059*j),.216-j*.201,.388,.13),
                (s*(.745-.105*j),.416-j*.175,.065,.009),n=5)
            rod(lit,(s*.019,.036-j*.226,.48,.022),(s*(.547-.061*j),.192-j*.214,.355,.013))
        # Layered armor on the sternum. A gap around the rotating core reveals the ribs.
        for j in range(3):
            x=.429-.04*j
            y=.258-.251*j
            plate(enamel,[(s*x,y+.118,.439),(s*(x+.322),y+.23,.19),
                          (s*(x+.244),y-.05,.212),(s*x,y-.145,.421)],
                  (s*(x+.19),y+.073,.447),.093)
            cable(trim,.022,(s*x,y+.094,.466),(s*(x+.19),y+.068,.461),
                  (s*(x+.312),y+.181,.231))
        for k in range(4):
            y=.782-.284*k
            cable(ember,.024,(s*.459,y,.121),(s*.575,y-.201,.167),
                  (s*.51,y-.486,.164))
        # Bladed shoulder, hanging arms and claws
        shell(dark,s*.859,.685,-.07,.406,.448,.375,8)
        plate(iron,[(s*.301,.882,.175),(s*.957,1.221,.111),(s*1.473,.931,-.008),
                    (s*1.16,.363,.138),(s*.745,.443,.386)],(s*.912,.915,.499),.132)
        for j in range(3):
            rod(dark,(s*(.578+.259*j),.906,.066,.178),
                (s*(1.081+.413*j),1.627-.19*j,.01,.002),n=5)
        plate(enamel,[(s*.414,.927,.297),(s*.965,1.143,.31),(s*1.332,.927,.152),
                      (s*1.147,.577,.306),(s*.746,.524,.433)],(s*.911,.865,.559),.095)
        cable(trim,.027,(s*.429,.918,.318),(s*.966,1.15,.332),
              (s*1.328,.939,.169),(s*1.151,.557,.323))
        disc(trim,s*.936,.868,.551,.129,.052)
        disc(dark,s*.936,.868,.585,.106,.039)
        disc(lit,s*.936,.868,.607,.071,.031)
        joint('Arm'+side,(s*.968,.59,.05))
        rod(dark,(s*.968,.59,.05,.251),(s*1.147,.321,.038,.228),(s*1.239,-.014,-.031,.201))
        for k in [-1,1]:
            x=1.084+.092*k
            cable(iron,.057,(s*x,.522,.19),(s*(x+.186),.023,.135),n=7)
            cable(ember,.013,(s*x,.522,.252),(s*(x+.186),.023,.194))
        shell(iron,s*1.239,-.014,-.031,.246,.23,.241,10,5)
        joint('Elbow'+side,(s*1.239,-.014,-.031),'Arm'+side)
        rod(dark,(s*1.239,-.014,-.031,.191),(s*1.397,-.576,.318,.253),
            (s*1.518,-.836,.427,.151))
        plate(iron,[(s*1.568,.228,.032),(s*1.637,-.411,.209),(s*1.551,-.839,.591),
                   (s*1.146,-.292,.363)],(s*1.419,-.302,.593),.154)
        plate(enamel,[(s*1.563,.122,.173),(s*1.589,-.367,.421),
                      (s*1.527,-.73,.621),(s*1.214,-.322,.467)],
              (s*1.424,-.345,.671),.102)
        cable(lit,.023,(s*1.556,.099,.198),(s*1.425,-.345,.677),(s*1.535,-.719,.642))
        for j in range(3):
            y=-.283-.126*j
            x=1.55+.022*j
            rod(trim,(s*x,y,.201+j*.064,.081),(s*(x+.208),y+.116,.155+j*.045,.064),
                (s*(x+.325),y+.248,.104+j*.042,.002),n=5)
        joint('Hand'+side,(s*1.518,-.836,.427),'Elbow'+side)
        shell(iron,s*1.518,-.858,.432,.254,.222,.209,9,4)
        disc(dark,s*1.518,-.869,.615,.146,.06)
        disc(ember,s*1.518,-.869,.653,.111,.05)
        disc(hot,s*1.518,-.869,.689,.048,.02)
        rod(iron,(s*1.342,-.842,.452,.085),(s*1.166,-.973,.556,.068),
            (s*1.113,-1.164,.667,.005),n=5)
        for i in range(4):
            x=1.356+.111*i
            joint(f'Claw{side}{i}',(s*x,-.954,.445),'Hand'+side)
            rod(dark,(s*x,-.909,.442,.079),(s*(x-.005),-1.126-.031*i,.608,.061),
                (s*(x-.069),-1.312+.026*i,.736,.051))
            rod(bone,(s*(x-.005),-1.126-.031*i,.61,.067),
                (s*(x-.076),-1.348+.034*i,.757,.042),
                (s*(x-.162),-1.455+.041*i,.78,.003),n=5)
            cable(ember,.01,(s*x,-.953,.512),(s*(x-.011),-1.136-.031*i,.667),
                  (s*(x-.106),-1.347+.034*i,.792))
        # Serrated outer wings with missing feathers
        joint('Wing'+side, (s*.6, .327, -.459))
        rod(iron,(s*.6,.327,-.459,.211),(s*1.79,1.418,-.642,.207),
            (s*2.891,2.249,-.421,.002),n=5)
        for j in range(8):
            x = .625+.172*j
            h = .512+.147*j
            joint(f'Blade{side}{j}',(s*x,h,-.522),'Wing'+side)
            tip = 1.563+j*.172+.1*cos(j*.81)
            end = -.816+.335*j-.464*(j in (1,4,6))
            plate(dark,[(s*x,h,-.522),(s*(x+.207),h+.161,-.66),
                      (s*(tip-.15),end+.658,-.624),(s*tip,end,-.521),
                      (s*(tip-.291),end+.419,-.492)],(s*(tip-.371),end+.716,-.308),.095)
            rod(iron,(s*(x+.064),h,-.44,.083),(s*(tip-.278),end+.462,-.411,.066),
                (s*tip,end,-.52,.001),n=4)
            # Secondary feather catches the light as the wing folds inward.
            plate(enamel,[(s*(x+.055),h-.017,-.372),(s*(x+.168),h+.083,-.469),
                          (s*(tip-.146),end+.681,-.478),(s*(tip-.036),end+.172,-.512),
                          (s*(tip-.332),end+.793,-.269)],
                  (s*(tip-.447),end+.912,-.219),.061)
            cable(trim,.018,(s*(x+.045),h+.017,-.348),
                  (s*(tip-.447),end+.912,-.201),(s*(tip-.094),end+.217,-.452))
            if j%2==0:
                rod(lit,(s*(x+.082),h-.088,-.355,.021),
                    (s*(tip-.33),end+.619,-.253,.031),(s*tip,end,-.483,.004))
            else:
                cable(ember,.014,(s*(x+.143),h+.013,-.362),
                      (s*(tip-.346),end+.811,-.244),(s*(tip-.091),end+.235,-.462))
        joint('Wing'+side)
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
    parents.clear()
    objects = {}
    dark=material('Graphite',(.026,.035,.068),.48,.067)
    enamel=material('Ceramic',(.118,.126,.195),.38,.129)
    trim=material('Pale gold',(.682,.396,.169),.65,.167)
    ember=material('Filament',color,.09,1.8)
    iron=material('Chrome',(.282,.314,.453),.57,.142)
    bone=material('Fossil',(.815,.747,.651),.218,.132)
    lit=material('Arc',color,.02,3.35)
    hot=material('Plasma',flare,.005,11.5)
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
        if label in parents:
            parent = parents[label]
            obj.parent = objects[parent]
            obj.location = pivot - parts[parent][0]
        else:
            obj.location = pivot
        objects[label] = obj
        bpy.context.collection.objects.link(obj)
    bpy.context.view_layer.update()
    for label, obj in objects.items():
        assert (obj.matrix_world.translation - parts[label][0]).length < .00001
    bpy.ops.wm.save_as_mainfile(filepath=str(root/'art'/f'{name}.blend'), compress=True)
    bpy.ops.export_scene.gltf(filepath=str(root/'assets'/f'{name}.glb'),export_format='GLB',export_yup=True)

"""Render Six Floors Down with Blender. Each part spans 32 bars at 120 BPM."""
from pathlib import Path
import runpy
import sys
import aud
import numpy as np
from numpy import sin, cos, exp, tanh, pi

lib = runpy.run_path(str(Path(__file__).with_name("echoes.py")))
RATE, ASSETS, TAU, clock, note, env, pan, air, mix, hall = (
    lib[n] for n in ("RATE", "ASSETS", "TAU", "clock", "note", "env",
                     "pan", "air", "mix", "hall")
)
TRACK = RATE * 64
BEAT = .5
# Pitches relative to D3. Bass, sustained voices and the upper sequencer
# change together every two bars. Mara answers across the gaps in the melody.
CHORDS = [
    (-12, (0, 7, 14, 15), (12, 19, 26, 27)),
    (-16, (-4, 3, 9, 12), (8, 15, 21, 24)),
    (-19, (-5, 2, 7, 10), (7, 14, 19, 22)),
    (-11, (1, 8, 12, 17), (13, 20, 24, 29)),
    (-12, (0, 3, 7, 14), (12, 19, 26, 27)),
    (-15, (-3, 3, 7, 12), (9, 15, 19, 24)),
    (-16, (-4, 3, 10, 12), (8, 15, 22, 24)),
    (-14, (-2, 5, 7, 14), (10, 17, 19, 26)),
    (-12, (-5, 0, 3, 12), (7, 12, 19, 27)),
    (-11, (1, 5, 8, 12), (13, 17, 20, 24)),
    (-12, (0, 7, 14, 15), (12, 19, 26, 27)),
    (-17, (-5, 0, 7, 10), (7, 12, 19, 22)),
    (-16, (-4, 3, 9, 12), (8, 15, 21, 24)),
    (-19, (-5, 2, 7, 10), (7, 14, 19, 22)),
    (-11, (1, 8, 12, 17), (13, 20, 24, 29)),
    (-17, (-5, 2, 7, 11), (7, 14, 19, 23)),
]


def phase(hz):
    return TAU*np.cumsum(hz)/RATE


def add(dst, beat, x, amp=1, pos=0):
    mix(dst, beat*BEAT, amp*(pan(x, pos) if x.ndim == 1 else x))


def room(x, beat, width, feedback):
    # Alternating stereo repeats wrap into bar one along with the hall tail.
    return sum(np.roll(x[:, ::-1] if i % 2 else x,
                       round(RATE*BEAT*(beat*i+width*(i%2))), axis=0)*feedback**i
               for i in range(5))


def pad(n, i):
    t = clock(5.25)
    swell = np.minimum(t/.79, 1.)*np.clip((5.25-t)/1.45, 0, 1)
    swell = sin(swell*pi/2)**2
    tone = np.zeros((len(t), 2))
    for side in [-1, 1]:
        p = phase(note(n)*(1+side*.0026+.0021*sin(t*2.03+i)+.0009*sin(t*21.1+side)))
        brightness = .4+.28*sin(t*1.86+.7*i+.7*side)
        y = sin(p+.23*sin(p*2.005))
        for h in range(2, 11):
            y += sin(p*h+.09*h*sin(2.2*t+i))*(brightness**(.35*(h-1)))/h
        tone += pan(y*swell*(.81+.17*sin(t*3.2+i)), .72*side)
    return tone


def key(n, length=2.6):
    t = clock(length)
    p = TAU*note(n)*t
    strike = sin(p+.62*exp(-17*t)*sin(p*2.007))+.31*sin(p*1.004)
    for h, weight in [(2.006,.43),(3.018,.25),(5.27,.082),(8.13,.04)]:
        strike += weight*sin(p*h)*exp(-1.67*t*h)
    return strike*env(t,.0026,length*.255)*np.clip((length-t)*6,0,1)


def memory(y):
    # Long pad attacks start before each change. A muted electric piano
    # plays the same two short notes and delayed reply as the opening knock.
    keys = np.zeros_like(y)
    for i, (_, chord, upper) in enumerate(CHORDS):
        for j, n in enumerate(chord):
            add(y,i*8-1.07+j*.056,pad(n,i+j),.145/(1+.27*j))
        if i in [3,7,11,15]:
            add(keys,8*i+6.97,key(upper[2],2.9)[::-1],.29, .36)
        motif = {
            0: [(0,24),(.5,26),(2,19),(5.5,15),(6,14),(7,12)],
            1: [(2,12),(3.5,10),(5,9)],
            2: [(0,22),(.5,24),(2,19),(6,14)],
            3: [(2,13),(4,12)],
            4: [(0,12),(.5,14),(2,19),(5,24),(6.5,26)],
            5: [(0,27),(1.5,24),(3,19),(6,15)],
            6: [(0,17),(.5,15),(2,12)],
            7: [(3,10),(4,14),(6.5,17)],
            8: [(0,24),(.5,24),(2,19)],
            9: [(0,25),(.5,24),(2,20)],
            10: [(4,14),(4.5,15),(6,19)],
            11: [(1,22),(3,19),(5,14)],
            12: [(0,24),(.5,26),(2,27),(5,22),(6.5,19)],
            13: [(0,17),(2.5,14),(4,10)],
            14: [(0,13),(.5,15),(2,12),(6,8)],
            15: [(0,7),(3,14),(4,11)]
        }[i]
        for j, (beat,n) in enumerate(motif):
            strength = (1.,.61,.92,.65,.48,.44)[j]
            add(keys,8*i+beat+.024,key(n),.58*strength,.21*sin(i*3+j))
    y += room(keys,.75,.024,.32)


def glass(y):
    # Bending unison synth, high plucked harmonics and a dotted stereo delay.
    notes = [(0,19,1.27),(1.5,26,.55),(2,24,3.8),(6,19,1.32),
             (8,21,2.9),(11.5,15,1.36),(13,12,2.3),
             (16,14,.49),(16.5,17,.93),(18,19,2.98),(21.5,22,1.64),
             (24,20,2.38),(27,17,.78),(28,12,2.43),
             (36,15,1.5),(38,19,2.2),(42,24,3.79),
             (48,22,2.7),(51,21,1.6),(53,15,2.6),(58,14,3.05),
             (64,12,1.03),(65.5,19,.48),(66,24,3.63),
             (73,25,2.67),(76,24,2.61),(80,26,2.75),(83,27,1.31),
             (85,31,2.68),(88,29,1.36),(89.5,26,1.08),(91,22,2.89),
             (96,24,1.5),(97.5,27,.45),(98,31,3.91),(102,27,1.44),
             (104,29,1.99),(106.5,26,.55),(107,22,3.13),(112,20,3.94),
             (116,17,2.78),(120,19,2.95),(123.5,14,1.55),(125,11,1.42)]
    lead = np.zeros_like(y)
    previous = 19
    for start,n,duration in notes:
        t = clock(duration*BEAT+.48)
        contour = env(t,.034,3.05)*exp(-np.maximum(0,t-duration*BEAT)*10)
        glide = np.clip(previous-n,-2,2)*exp(-t*43)
        for s in [-1,1]:
            p = phase(note(n+glide+s*.045+.087*sin(33*t)*np.minimum(1,t*3)))
            x = sin(p)+.42*sin(2*p)+.22*sin(3*p+.3)+.083*sin(5*p)+.049*sin(7*p)
            add(lead,start+.032,tanh(x*1.22)*contour,.22,.58*s)
        previous = n
    y += room(lead,.75,.011,.29)
    arp = np.zeros_like(y)
    for i, (_,_,upper) in enumerate(CHORDS):
        for j in range(16):
            if (i%4 == 0 and j < 8) or (j%8==7 and i%2): continue
            n = upper[[0,2,1,3,2,1,2,1,0,1,3,2,1,2,3,1][j]]
            at = 8*i+j*.5+.018*(j%2)
            add(arp,at,key(n+12,.49),.038+.081*(j%3==0),.72*sin(j*1.54+i))
    y += room(arp,.75,.018,.42)


def voices(y):
    # Parallel formants turn the narrow pulse train into a slow ah / oh vowel.
    t = clock(5.5)
    for i, (_,chord,_) in enumerate(CHORDS):
        for j in [0,1,3]:
            n = chord[j] - (12 if j==0 else 0)
            pitch = note(n)
            p = phase(pitch*(1+.005*sin(29*t+j)+.002*sin(6.4*t+i)-.021*exp(-4*t)))
            formant = .5+.5*cos(t*1.27+i*.87)
            x = np.zeros_like(p)
            for h in range(1,min(36, int(3300/pitch)+1)):
                f = pitch*h
                w = .27/h + .69*exp(-((f-740)/151)**2) + .33*exp(-((f-1160)/192)**2)
                v = .33/h + .74*exp(-((f-430)/115)**2) + .18*exp(-((f-870)/136)**2)
                w += .084*exp(-((f-2540)/236)**2)
                x += sin(p*h+.12*h*sin(t*3.1+i))*(w*formant+v*(1-formant))
            gate = sin(pi*t/5.5)**1.63
            add(y,8*i-1.52+j*.21,gate*x,.44-.065*j,.53*sin(i+j*2.5))
        if i in (1,4,9,14):
            u = clock(3.4)
            hiss = air(u,1060,518)*sin(pi*u/3.4)**4
            add(y,i*8+1.4,hiss,.062,.83*cos(u*1.06))
    y[:] = room(y,1.5,0.,.23)


def finish(name, y, target, decay, wet):
    if wet:
        y = hall(y,decay,wet,True)
    # Keep very low frequencies centered. Remove subsonic energy before saturation.
    f = np.fft.rfftfreq(TRACK,1/RATE)
    mono = y.mean(axis=1)
    for ch in range(2):
        sig = y[:,ch]
        sig -= np.fft.irfft(np.fft.rfft(sig-mono)*exp(-(f/129)**4),TRACK)
        sig[:] = np.fft.irfft(np.fft.rfft(sig)*(1-exp(-(f/25)**4))*exp(-(f/15800)**6),TRACK)
    y = .82*tanh((target/.79)*y/y.std())
    fade = sin(np.linspace(0,pi/2,130))[:,None]**2
    y[:130] *= fade
    y[-130:] *= fade[::-1]
    dest = str(ASSETS/(name+'.ogg'))
    aud.Sound.buffer(np.ascontiguousarray(y,dtype=np.float32),RATE).write(
        dest,RATE,aud.CHANNELS_STEREO,aud.FORMAT_FLOAT32,aud.CONTAINER_OGG,aud.CODEC_VORBIS,224000,4096)
    pcm = aud.Sound(dest).data().copy()
    peak = abs(pcm).max()
    rms = pcm.std()
    edge = abs(pcm[0]-pcm[-1]).max()
    print(f"{name}: {pcm.shape} rms {rms:.3f} peak {peak:.3f} seam {edge:.4f}",flush=True)
    assert pcm.shape[1]==2 and abs(len(pcm)-TRACK)<2048
    assert .095 < rms < .25 and peak < .99 and edge < .04 and np.isfinite(pcm).all()


def render(parts):
    global rng
    choice = sys.argv[sys.argv.index('--')+1:] if '--' in sys.argv else []
    for name, generate, seed, level, decay, wet in parts:
        if choice and name not in choice:
            continue
        rng = np.random.default_rng(seed)
        lib['air'].__globals__['rng'] = rng
        bus = np.zeros((TRACK,2))
        generate(bus)
        finish(name,bus,level,decay,wet)


# Sixteenth-note positions. The soft sequence stays audible under exploration
# while the harder beat can enter at any point in a bar.
KICKS = [(0,3,6,10,12), (0,4,7,10,14), (0,3,6,8,11,14), (0,6,9,10,14),
         (0,4,8,12), (0,4,8,11,12), (0,4,8,12), (0,3,7,10,11,14)]


def kicks(bar):
    if bar in (15,31):
        return (0,3,6,8)
    if 16 <= bar < 20:
        return (0,6,10,13) if bar%2==0 else (0,3,7,10)
    return KICKS[bar%8]


def pump(y, depth):
    # Key the compressor off the same kick pattern as the drum stem.
    t = clock(.32)
    lift = 1.-depth*env(t,.002,.112)
    for b in range(32):
        for s in kicks(b):
            start = int(RATE*(2*b+s/8))
            sl = y[start:start+len(t)]
            sl *= lift[:len(sl),None]


def pulse(y):
    ticks = np.zeros_like(y)
    for bar in range(32):
        bass, _, up = CHORDS[bar//2]
        for s in range(0,16,2):
            if bar in (15,31) and s>8: continue
            n = bass + (12 if s==14 or s==6 and bar%4==2 else 0)
            dur = .28 if s%4==2 else .22
            t = clock(dur)
            amp = env(t,.006,.21)*np.clip((dur-t)*32,0,1)
            p = phase(note(n)*(1+.08*exp(-66*t)))
            # The sub stays in the middle, the two detuned octaves move apart.
            cutoff = .87*exp(-11*t)+.16
            center = sin(p)+.5*sin(2*p)+.23*sin(3*p)+.15*sin(4*p)
            x = tanh(center*1.26+cutoff*sin(6*p+.92*sin(2*p)))
            at = 4*bar+s/4
            add(y,at,x*amp,.66 if s%4==2 else .54)
            for side in (-1,1):
                q = (2+side*.019)*p
                bite = sum(sin(h*q)*cutoff**(.22*h)/h for h in range(1,12))
                add(y,at,bite*amp,.32,side*.65)
        steps = (1,3,6,9,10,14) if bar%2==0 else (2,5,7,10,13,15)
        for j,s in enumerate(steps):
            if 16 <= bar < 20 and s%3: continue
            n = up[[0,1,2,0,3,1][j]]-12
            t = clock(.32)
            p = note(n)*TAU*t
            chime = sin(p+(.19+1.06*exp(-25*t))*sin(2*p))+.23*sin(3*p)
            add(ticks,4*bar+s/4+.013,chime*env(t,.003,.079),.13+.12*(j%3==0),.44*sin(j*2+bar))
    y += room(ticks,.75,.017,.36)
    pump(y,.66)


def pursuit(y):
    t = clock(.49)
    p = phase(49+85*exp(-34*t)+229*exp(-172*t))
    kick = 1.2*tanh(2.8*(sin(p)+.27*sin(2*p))*env(t,.001,.129))
    kick += .49*tanh(air(t,2200,1720))*env(t,.0004,.008)
    snare = np.zeros_like(t)
    for dt in [0,.012,.023]:
        snare += .8*air(t,1660,1130)*env(t-dt,.0004,.019)
    body = phase(181+203*exp(-90*t))
    snare += 1.75*(sin(body)+.4*sin(1.57*body))*env(t,.0007,.072)
    snare += .83*air(t,3510,2440)*env(t,.002,.103)
    snare = tanh(snare)
    steel = sum(sin(t*TAU*f)*exp(-t*d) for f,d in [(439,17),(828,22),(1517,29),(2481,32)])
    clap = np.zeros_like(y)
    for b in range(32):
        for s in kicks(b):
            add(y,4*b+s/4,kick,1 if s%4==0 else .81)
        for s in ([8] if 16<=b<20 or b in (15,31) else [4,12]):
            add(clap,4*b+s/4+.009,snare,.8)
            add(clap,4*b+s/4+.011,steel,.173)
        # Fills, chain clicks and reversed swells break up repeated backbeats.
        if b%4==3:
            pattern = (9,11,12,13.5,14,15) if b%8==7 else (11,14,14.5,15)
            for j,s in enumerate(pattern):
                p = phase(146-j*12+105*exp(-44*t))
                tom = tanh(1.6*sin(p)+.45*sin(2*p)+.51*air(t,414,192)*exp(-t*17))
                add(clap,b*4+s/4,tom*env(t,.001,.09),.53,.51-.18*j)
            sweep = clock(1.21)
            rush = (air(sweep,3400,2160)+.52*air(sweep,514,233))*env(1.21-sweep,.004,.29)
            add(clap,b*4+1.58,rush,.25,.69*sin(sweep*4))
        for s in range(16):
            if s%2 and b%4<2: continue
            t_hat = clock(.31)
            open_hat = s in (6,14) and b%4!=3
            decay = .078 if open_hat else rng.uniform(.014,.03)
            noise = air(t_hat,8090,2810)+.42*air(t_hat,4460,1140)
            hat = tanh(noise*1.84)*env(t_hat,.0006,decay)
            gain = .245 if s%4==2 else (.121 if s%2==0 else .074)
            add(y,4*b+s/4+.015*(s%2),hat,gain,.45*sin(b*2+s*.77))
        if b%8==0:
            wash = clock(2.62)
            add(clap,4*b,(air(wash,5910,2410)+.58*air(wash,2230,1400))*env(wash,.004,.51),.19,.5)
        for s in [3,7,11,15]:
            add(y,4*b+s/4,steel,.041,.63 if s in (7,11) else -.63)
    y += hall(clap,.17,.34,True)


def iron(y):
    # Two distorted low synth strings. Each phrase has a different mute and slide.
    for bar in range(32):
        n = CHORDS[bar//2][0]
        fig = [
            [(0,2,0),(3,1.5,0),(6,3,12),(10,1,0),(12,2,7),(15,.8,0)],
            [(0,3,0),(4,1,0),(5,1,0),(7,3,7),(10,2,12),(14,2,0)],
            [(0,2,0),(3,3,7),(6,1,0),(8,2,0),(11,3,12),(14,1,7)],
            [(0,5,0),(6,2,0),(9,1,12),(10,3,0),(14,2,7)]][bar%4]
        if bar in (15,31):
            fig = [(0,1,0),(3,2,0),(6,1,0),(8,6,12)]
        if 16<=bar<20:
            fig = [(0,6,0),(6,2,12),(10,5,7)]
        for s,length,offset in fig:
            dur = length/8
            t = clock(dur+.085)
            decay = .069 if length>=3 else .025
            shape = (1-exp(-t*830))*exp(-np.maximum(t-dur+.036,0)/decay)
            shape *= np.minimum(1,(dur+.085-t)*39)
            for side in [-1,1]:
                pitch = note(n+offset+12+side*.071)
                p = phase(pitch*(1+.04*exp(-72*t)+.004*sin(t*46+bar)))
                buzz = 1.33*sin(p)+sin(p*1.498)+.55*sin(p*2.002)
                buzz += .51*sin(3*p+.8*sin(2*p))+.18*sin(4.501*p)
                edge = .62*air(t,1436,963)*exp(-t*34)
                riff = tanh(3.4*(buzz+edge))-.63*tanh(buzz)
                add(y,bar*4+s/4+.012*side,riff*shape,.76,side*.78)
        if bar%4 in (0,2):
            t = clock(1.88)
            # A rising harmonic drags into the last muted note.
            q = phase(note(n+31)*(1+.27*(1-exp(-1.44*t))+.018*sin(41*t)))
            add(y,4*bar+.2,sin(q+1.6*sin(q*.5))*sin(pi*t/1.88)**4,.094,.57*cos(3.7*t))
    f = np.fft.rfftfreq(TRACK,1/RATE)
    cabinet = (1-exp(-(f/105)**3))*(.61+exp(-((f-1390)/1130)**2))*exp(-(f/4400)**4)
    for i in (0,1):
        y[:,i] = np.fft.irfft(np.fft.rfft(y[:,i])*cabinet, TRACK)
    pump(y,.51)


render([('music',memory,97,.185,.73,.51),('glass',glass,112,.145,.47,.31),
        ('voices',voices,396,.166,1.03,.73),('pulse',pulse,105,.197,.12,.096),
        ('pursuit',pursuit,542,.185,0,0),('iron',iron,71,.173,.21,.19)])

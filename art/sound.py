"""Run with blender --background --factory-startup --python art/sound.py."""
from pathlib import Path
import aud
import numpy as np
from numpy import pi, exp, sin, tanh

RATE = 44100
ASSETS = Path(__file__).resolve().parents[1] / 'assets'
tau = 2*pi


def clock(length):
    return np.arange(round(RATE*length))/RATE


def noise(t, width=1):
    a = rng.normal(size=t.size)
    return np.convolve(a, np.ones(width)/np.sqrt(width), 'same')


def osc(freq):
    return sin(np.cumsum(freq)*(tau/RATE))


def save(name, x, volume, loop=False):
    # Keep a little headroom for Vorbis peaks and simultaneous effects.
    x = x.reshape(len(x), -1)
    x = x-x.mean(axis=0)
    edge = 250 if loop else 60
    x[:edge] *= np.linspace(0, 1, edge)[:,None]
    x[-edge:] *= np.linspace(1, 0, edge)[:,None]
    x *= volume / np.max(np.abs(x))
    data = np.ascontiguousarray(x, dtype=np.float32)
    filename = str(ASSETS/(name+'.ogg'))
    stereo = data.shape[1] == 2
    channels = aud.CHANNELS_STEREO if stereo else aud.CHANNELS_MONO
    aud.Sound.buffer(data, RATE).write(filename, RATE, channels,
        aud.FORMAT_FLOAT32, aud.CONTAINER_OGG, aud.CODEC_VORBIS, 192000 if stereo else 112000, 4096)
    check = aud.Sound(filename).data().copy()
    rms = np.sqrt(np.mean(check**2))
    print(name, check.shape, 'peak', np.abs(check).max(), 'rms', rms)
    assert np.isfinite(check).all() and np.abs(check).max() < .99
    assert abs(len(check)-len(x)) < 2048 and .01 < rms < .5


def tail(x, delays):
    out = x.copy()
    for seconds, gain in delays:
        n = round(RATE*seconds)
        out[n:] += gain*x[:-n]
    return out


t = clock(2.75)
win = np.zeros_like(t)
for i, key in enumerate([0,7,12,15,22,26]):
    n = int(.112*i*RATE)
    u = t[:len(t)-n]
    p = tau*146.83*2**(key/12)*u
    win[n:] += (sin(p)+.25*sin(2.009*p)+.16*sin(4.03*p))*exp(-2.8*u)*(1-exp(-130*u))
save('win', tail(win, [(.29,.35),(.48,.22)]), .67)

# Build smooth resonant bands in the frequency domain.
rng = np.random.default_rng(75113)


def band(t, frequency, width):
    bins = np.fft.rfftfreq(t.size, 1/RATE)
    spec = np.fft.rfft(rng.normal(size=t.size))
    x = np.fft.irfft(spec * exp(-.5*((bins-frequency)/width)**2), n=t.size)
    return x / (x.std()+1e-9)


def env(t, start, attack, release):
    u = np.maximum(0, t-start)
    return (1-exp(-u/attack))*exp(-u/release)


def room(x, duration, amount):
    # Dense, dark late reflections behind three hard early returns.
    t = clock(duration)
    ir = (band(t, 580, 640)+.3*band(t, 3000, 1000))*env(t, .029, .015, duration/6)
    ir /= np.linalg.norm(ir)
    n = 1 << (len(x)+len(ir)-1).bit_length()
    wet = np.fft.irfft(np.fft.rfft(x,n)*np.fft.rfft(ir,n),n)[:len(x)]
    wet *= x.std() / (wet.std()+1e-8)
    return tail(x, [(.023, .31*amount), (.056, .23*amount), (.096, .19*amount)]) + amount*wet


def thump(t, pitch, fall):
    f = pitch+fall*exp(-39*t)
    return osc(f)+.43*osc(1.98*f)+.27*osc(3.03*f)


def glass(t, count, spread):
    x = np.zeros_like(t)
    for _ in range(count):
        start = rng.uniform(0,1)**2 * spread
        pitch = rng.uniform(1050, 4400)
        a = rng.uniform(.015,.06)
        n = int(round(start*RATE))
        u = t[:min(int(a*6*RATE), len(t)-n)]
        piece = sin(tau*pitch*u)+.4*sin(tau*1.683*pitch*u)
        x[n:n+len(u)] += rng.uniform(.32,.88)*piece*env(u,0,.0005,a)*exp(-start/spread)
    return x


def voice(t, f, vowels):
    # A rough glottal source drives several sliding formants.
    phase = np.cumsum(f)*tau/RATE
    source = tanh(2*sin(phase)+1.3*sin(phase*1.503)+.79*sin(phase*.503))
    for center, strength in vowels:
        h = np.maximum(1, np.round(center/f))
        source += strength*tanh(2*sin(phase*.5))*sin(np.cumsum(h*f)*tau/RATE)
    return source


# A crisp downward chirp leaves a short gap before the next pulse.
t = clock(.44)
transient = (.8*band(t, 2100, 1450)+.43*band(t,6900,2100))*env(t,0,.0003,.012)
punch = thump(t,68,294)*env(t,0,.0006,.043)
zap = osc(136+1940*exp(-54*t)+18*sin(251*t))*env(t,0,.0002,.055)
shot = tanh(1.25*punch + 1.13*transient + .7*zap + .37*band(t, 400, 290)*env(t,0,.001,.05))
save('shot', room(shot,.25,.21), .67)

t = clock(1.34)
blast = np.zeros_like(t)
for i in range(4):
    burst = band(t,1450,1160)+.4*band(t,5700,1900)+1.15*band(t,315,205)
    blast += .74*burst*env(t,i*.013,.0005,.028+i*.004)
flame = (band(t,210,150)+.5*band(t,880,370))*env(t,.018,.016,.19)
nova = tanh(blast+1.75*thump(t,44,224)*env(t,0,.001,.17)+.62*flame)
save('nova', room(nova,.86,.36), .81)

t = clock(.98)
slide = 530*exp(-14*t)+62+1470*exp(-((t-.042)/.018)**2)
bolt = osc(slide+60*sin(810*t))+.5*osc(2.014*slide)+.25*osc(slide*3.98)
sizzle = band(t,3700,2270)*(.1+.9*sin(177*t)**10)
arc = tanh((1.2*bolt+1.14*sizzle)*env(t,0,.002,.083)
           + 1.67*thump(t,59,253)*env(t,.025,.001,.091)
           + .53*band(t,860,480)*env(t,.026,.002,.1))
save('arc',room(arc,.7,.36),.73)

t = clock(.27)
crunch = band(t,2340,1900)*env(t,0,.0005,.014)
impact = thump(t,213,573)*env(t,0,.0003,.024)
hits = .64*glass(t,8,.058)+1.41*crunch+.82*impact
save('hit',tanh(hits),.53)

t = clock(1.14)
splinters = glass(t,70,.61)+.14*band(t,4600,3130)*env(t,0,.001,.16)
breakup = 1.24*band(t,620,528)*env(t,.009,.0004,.096)
shatter = tanh(.4*splinters+breakup+1.8*thump(t,54,215)*env(t,0,.001,.103))
save('shatter',room(shatter,.67,.29),.71)

t = clock(.4)
swap = .45*osc(130+740*(1-exp(-14*t)))*env(t,.021,.02,.079)
for start, freq in [(0,690),(.112,1010),(.154,190)]:
    swap += (band(t,freq,400)+.35*band(t,3610,1550))*env(t,start,.0015,.016)
save('switch',tanh(swap),.49)

t = clock(.76)
wind = band(t,460,340)+.4*band(t,1640,640)
sweep = osc(95+630*exp(-9*t))
dash = (.86*wind+.47*sweep+thump(t,74,115))*env(t,0,.075,.079)
save('dash',room(tanh(dash*2.5),.35,.27),.55)

t = clock(.31)
step = (.73*band(t,180,115)+.56*thump(t,72,22))*env(t,0,.0018,.041)
step += (.43*band(t,1240,1030)+.21*band(t,5110,1690))*env(t,.027,.001,.022)
step += .24*band(t,730,65)*env(t,.024,.003,.056)
save('step',room(tanh(step),.18,.27),.45)

t = clock(.93)
rust = (band(t,420,320)+.42*band(t,1500,730))*env(t,.018,.002,.106)
pulse = thump(t,61,167)*(env(t,0,.001,.089)+.48*env(t,.16,.008,.108))
ache = voice(t,173+143*exp(-7*t),[(540,.7),(1340,.29)])*env(t,0,.006,.123)
save('hurt',room(tanh(rust+1.98*pulse+.69*ache),.42,.24),.72)

t = clock(1.38)
f = (91+380*exp(-5.2*t))*(1+.076*sin(t*83)+.056*noise(t,125))
shriek = voice(t,f,[(679,.55),(1350,.4),(3020,.12)])
dust = .24*band(t,1280,850)*env(t,0,.005,.22)
death = tanh((shriek+.6*band(t,310,222))*env(t,0,.008,.144)+dust+.19*glass(t,19,.43))
save('death',room(death,.86,.44),.61)

t=clock(.93)
f=247+624*exp(-8*t)+175*sin(37*t)*exp(-5*t)
bolt=(osc(f)+.43*osc(f*1.51)+.25*osc(f*2.98)+.4*band(t,556,370))*env(t,0,.004,.102)
save('bolt',room(tanh(bolt),.55,.38),.53)

t=clock(1.43)
f=(67+112*exp(-5*t)+46*exp(-((t-.245)/.08)**2))*(1+.094*noise(t,199))
snarl = voice(t,f,[(410,.8),(1250,.46),(2410,.27)])+.61*band(t,650,440)
growl = tanh(snarl*(env(t,0,.014,.093)+1.3*env(t,.166,.017,.166))*(1+.47*sin(t*153)))
save('growl',room(growl,.91,.32),.65)

t=clock(3.85)
f=(39+73*exp(-1.38*t)+14*sin(5.75*t)*exp(-1.5*t))*(1+.073*noise(t,395)+.06*sin(110*t))
roar = voice(t,f,[(245,.73),(585,.48),(1190,.47)])+.55*band(t,480,400)
width = .47*env(t,0,.035,.21)+1.5*env(t,.27,.044,.67)
boss=tanh(roar*width+1.5*thump(t,41,75)*env(t,.284,.011,.478))
save('boss',room(boss,1.7,.59),.75)

t=clock(1.92)
chime=np.zeros_like(t)
for i,note in enumerate((0,12,19,26)):
    p=tau*293.66*2**(note/12)*t
    chime+=(sin(p)+.27*sin(2.006*p)+.12*sin(4.09*p))*env(t,i*.081,.0039,.32)
chime+=.33*band(t,2830,1500)*env(t,0,.001,.044)
save('terminal',room(chime,.92,.41),.53)

t=clock(2.87)
breath = band(t,1490,680)*.5+band(t,4400,1380)*.14
whisper = np.zeros_like(t)
for i,(at,fc,formant) in enumerate([(0,410,2250),(.27,670,1530),(.75,380,1970),(1.04,255,2170)]):
    vowel=.63*band(t,fc,100)+.41*band(t,formant,175)+.16*band(t,2920,133)
    whisper+=breath*env(t,at,.019,.061)+vowel*env(t,at+.063,.032,.128)
whisper+=.35*osc(220+56*exp(-t*5)+6*sin(22*t))*env(t,.098,.073,.495)
save('whisper',room(tanh(whisper),1.36,.72),.54)

t=clock(2.74)
scrape=(band(t,138,76)+.22*band(t,1513,598))*(.76+.22*sin(92*t))
scrape+=.63*osc(57+49*(1-exp(-4*t)))+.22*osc(618+117*exp(-3*t)+12*sin(49*t))
gate=scrape*.68*env(t,.164,.073,.91)*np.clip((1.46-t)*11,0,1)
for at in [0,.133,1.41]:
    gate+=(1.52*thump(t,53,106)+1.25*band(t,340,283)+.47*band(t,2520,2010))*env(t,at,.001,.113)
save('gate',room(tanh(gate),1.32,.55),.71)

# Periodic tones sit underneath distant knocks and spectral swells.
seconds=32
t=clock(seconds)
def ambience(side):
    phase=tau*t/seconds
    hum=.52*sin(phase*1175+.91*sin(phase*4))+.26*sin(phase*2351+.85*sin(phase*9+side))
    grumble=.41*band(t,88,28)*(.52+.26*sin(phase*6)+.17*sin(phase*13+side))
    glassy=.099*sin(phase*9386+.88*sin(phase*24+side))*(.42+.38*sin(phase*3+side))
    hiss=.092*band(t,740,230)*(.47+.23*sin(phase*7+side))
    roomtone=hum+grumble+glassy+hiss
    for at in (2,9.5,17.1,24.2):
        roomtone+=.23*band(t,412,29)*env(t,at+side*.22,.34,1.15)
        roomtone+=.18*band(t,1400,300)*env(t,at+1.25,.29,.44)
    for at in (5.3,5.6,13.6,22.,27.2,27.61):
        roomtone+=.52*band(t,192,75)*env(t,at+.03*side,.01,.17)
    return roomtone

save('drone',np.column_stack((ambience(-1),ambience(1))),.58,loop=True)

# The family code on the old tape returns at the final pod.
t=clock(2.14)
knock=np.zeros_like(t)
for at,force in [(0.03,1.0),(0.235,.8),(.993,1.05)]:
    u=t-at
    tap=.72*band(t,1250,700)*env(t,at,.0007,.011)
    wood=(sin(tau*151*u)+.53*sin(tau*270*u)+.24*sin(tau*429*u))
    knock+=force*(tap+wood*env(t,at,.001,.073))
save('knock',room(tanh(knock),.72,.36),.67)

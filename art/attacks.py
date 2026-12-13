"""Render monster cues with blender -b --factory-startup -P art/attacks.py."""
from pathlib import Path
import aud
import numpy as np
from numpy import exp, sin, tanh

RATE = 44100
TAU = np.pi * 2
ASSETS = Path(__file__).resolve().parents[1] / 'assets'
rng = np.random.default_rng(40911)


def clock(seconds):
    return np.arange(round(seconds * RATE))/RATE


def osc(f):
    return sin(TAU*np.cumsum(f)/RATE)


def band(t, hz, width):
    f = np.fft.rfftfreq(len(t), 1/RATE)
    spectrum = np.fft.rfft(rng.normal(size=len(t)))
    spectrum *= exp(-.5*((f-hz)/width)**2)*(1-exp(-(f/38)**2))
    y = np.fft.irfft(spectrum, n=len(t))
    return y/y.std()


def env(t, at, rise, decay):
    u = np.maximum(0, t-at)
    return (1-exp(-u/rise))*exp(-u/decay)


def swell(t, at, width):
    return exp(-.5*((t-at)/width)**2)


def render(name, x, gain, release=.04, reflections=.18):
    y = tanh(x)
    for at, strength in [(.027, 1.), (.047, -.57), (.074, .45), (.108, .31)]:
        n = round(at*RATE)
        y[n:] += reflections*strength*tanh(x[:-n])
    y -= y.mean()
    n = round(release*RATE)
    y[-n:] *= np.cos(np.linspace(0, np.pi/2, n))**2
    y[:38] *= np.linspace(0, 1, 38)
    y *= gain/np.max(np.abs(y))
    filename = str(ASSETS / (name+'.ogg'))
    sound = aud.Sound.buffer(np.ascontiguousarray(y[:, None], dtype=np.float32), RATE)
    sound.write(filename, RATE, aud.CHANNELS_MONO, aud.FORMAT_FLOAT32,
                aud.CONTAINER_OGG, aud.CODEC_VORBIS, 128000, 4096)
    pcm = aud.Sound(filename).data().copy()
    # Verify the intended sample count independently of decoder block rounding.
    raw = Path(filename).read_bytes()
    index = raw.rindex(b'OggS')+6
    assert int.from_bytes(raw[index:index+8], 'little') == len(y)
    peak, rms = np.max(np.abs(pcm)), np.sqrt(np.mean(pcm**2))
    print(name, f'{len(y)/RATE:.3f}s  decoded={len(pcm)} peak={peak:.4f} rms={rms:.4f}')
    assert abs(len(pcm)-len(y)) < 2048 and pcm.shape[1] == 1 and np.isfinite(pcm).all()
    assert .06 < rms < .39 and peak < .92


# Hound. Two ragged glottal pulses rise together before the lunge.
t = clock(.55)
pitch = (74+67*(t/.55)**2+23*exp(-18*t))*(1+.067*band(t,83,43))
p = TAU*np.cumsum(pitch)/RATE
throat = tanh(2.2*sin(p)+.82*sin(1.493*p+.42)+.42*sin(2.96*p))
rough = .49*band(t,395,154)+.22*band(t,1140,344)+.11*band(t,2830,465)
chop = .58+.33*sin(.27*p)+.16*sin(.51*p)
snarl = (throat*1.11 + rough)*chop*(.54*swell(t,.082,.045)+swell(t,.355,.14))
snarl += .48*osc(54+33*t)*env(t,0,.026,.4)
render('snarl',snarl,.68)

# Air tears past the player, then the two rows of teeth close.
t = clock(.42)
whoosh = .63*band(t,375,220)+.28*band(t,1870,1010)
pounce = (whoosh+.51*osc(128+835*exp(-16*t)))*swell(t,.079,.052)
for onset, force in [(.119,1.18),(.16,.74)]:
    click = 1.17*band(t,1200,1200)+.81*band(t,5800,2200)
    pounce += force*click*env(t,onset,.0004,.012)
    pounce += force*osc(76+292*exp(-61*np.maximum(0,t-onset)))*env(t,onset,.001,.055)
pounce += .49*band(t,176,92)*env(t,.13,.008,.074)
render('pounce',pounce,.72)

# Sentinel. Ratchets accelerate as the two halves of the jaw unlock.
t = clock(.56)
motor = osc(97+386*t*t+6*sin(177*t))
grind = .41*(tanh(2.85*motor)+.34*osc(398+877*t*t))*swell(t,.355,.178)
for i, at in enumerate([0,.106,.192,.264,.322,.368,.405,.434,.456,.472]):
    ratchet = band(t,740+49*i,400)+.52*band(t,3800,1390)
    grind += .68*ratchet*env(t,at,.0003,.011)
    grind += .37*sin(TAU*(540+29*i)*(t-at))*env(t,at,.001,.046)
grind += 1.05*band(t,185,78)*env(t,.469,.002,.033)
render('grind',grind,.64,.032)

# Oracle. Several voices converge on the same note as the pupil narrows.
t = clock(.95)
chant = np.zeros_like(t)
for i, offset in enumerate([-41,-4,6,31]):
    f = 293.66 + offset*(1-t/.95)**1.55 + 2.6*sin(33*t+i) + 10*t
    phase = TAU*np.cumsum(f)/RATE + i*.38
    vowel = .58*sin(phase)+.32*sin(phase*2)+.15*sin(phase*4)+.09*sin(phase*8)
    chant += vowel*env(t,.065*i,.095,.86)*(.44+.21*t)
for i, frequency in enumerate([587.33,880,1174.66,1760,2349]):
    bell = sin(TAU*frequency*t+.15*sin(32*t))+.32*sin(TAU*frequency*2.016*t)
    chant += .18*bell*env(t,i*.147,.005,.217)
chant += (.26*band(t,1040,171)+.078*band(t,3750,1700))*swell(t,.757,.129)
render('chant',chant,.67,.085,.32)

# Warden. A wing pulse opens into an ascending, detuned low brass chord.
t = clock(.95)
root = 39+42*(t/.95)**2 + 3*exp(-14*t)
p = TAU*np.cumsum(root)/RATE
brass = .82*sin(p)+.49*sin(p*1.508)+.47*sin(p*2.014)+.28*sin(p*3.002)
wing = .64*band(t,174,83)+.28*band(t,718,492)
overload = .84*wing*(env(t,0,.008,.128)+env(t,.161,.009,.14))
overload += (.19+.88*t)*tanh(2.34*brass+.24*sin(9*p))*(.8+.19*sin(71*t))
overload += .44*(osc(139+617*t*t)+.43*band(t,1480,910))*swell(t,.83,.08)
render('overload',overload,.74,.054,.27)

# Warden. An abrupt crack, a floor resonance and delayed ceramic debris.
t = clock(1.3)
floor = 44+166*exp(-43*t)+32*exp(-9*t)
boom = 1.49*osc(floor)+.63*osc(floor*1.993)+.45*osc(floor*3.02)
crack = 1.35*band(t,510,340)+.74*band(t,2100,1250)+.54*band(t,5900,2100)
impact = crack*env(t,0,.0006,.032)+boom*env(t,.006,.003,.222)
impact += (.61*band(t,102,46)+.32*band(t,394,202))*env(t,.045,.035,.319)
for _ in range(35):
    at = .04 + .52*rng.random()**2
    f = rng.uniform(580,3370)
    shard = sin(TAU*f*t)+.43*sin(TAU*f*1.713*t)
    impact += rng.uniform(.05,.21)*shard*env(t,at,.0005,rng.uniform(.014,.062))
render('impact',impact,.79,.16,.32)

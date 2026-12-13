"""Render the interaction cues with blender -b --factory-startup -P art/ops_audio.py."""
from pathlib import Path
import aud
import numpy as np
from numpy import exp, sin, tanh

ASSETS = Path(__file__).resolve().parents[1] / "assets"
RATE = 44100
TAU = 2*np.pi
rng = np.random.default_rng(120912)


def clock(seconds):
    return np.arange(round(seconds*RATE))/RATE


def phase(hz):
    return TAU*np.cumsum(hz)/RATE


def hit(t, at, decay, rise=.0008):
    u = np.maximum(t-at, 0)
    return (1-exp(-u/rise))*exp(-u/decay)


def band(t, center, width):
    bins = np.fft.rfftfreq(len(t), 1/RATE)
    spectrum = np.fft.rfft(rng.normal(size=len(t)))
    spectrum *= exp(-.5*((bins-center)/width)**2)*(1-exp(-(bins/35)**2))
    x = np.fft.irfft(spectrum, len(t))
    return x/x.std()


def tap(t, at, pitch):
    f = pitch*(1+2.68*exp(-np.maximum(t-at, 0)*57))
    noise = band(t, 1780, 1360)+.65*band(t, 5070, 1840)
    return (sin(phase(f))+.43*band(t, 392, 215))*hit(t, at, .066) + noise*hit(t, at, .009)


def ping(t, at, pitch, life):
    u = np.maximum(t-at, 0)
    base = TAU*pitch*u
    return hit(t, at, life, .003)*(
        .77*sin(base)+.34*sin(base*1.006)+.34*sin(base*2.017)*exp(-12*u)
        + .17*sin(base*3.577)*exp(-9*u))


def render(name, dry, gain, space=.24, tail=.09):
    y = tanh(dry)
    for delay, weight in [(.026, .82), (.047, -.62), (.069, .49), (.137, .34), (.203, -.25)]:
        n = round(delay*RATE)
        y[n:] += tanh(dry[:-n])*space*weight
    y -= y.mean()
    y[:25] *= np.linspace(0, 1, 25)
    n = round(tail*RATE)
    y[-n:] *= np.cos(np.linspace(0, np.pi/2, n))**2
    y *= gain / np.max(np.abs(y))
    path = ASSETS / (name+".ogg")
    source = aud.Sound.buffer(np.ascontiguousarray(y[:, None], dtype=np.float32), RATE)
    source.write(str(path), RATE, aud.CHANNELS_MONO, aud.FORMAT_FLOAT32, aud.CONTAINER_OGG,
                 aud.CODEC_VORBIS, 128000, 4096)
    pcm = aud.Sound(str(path)).data().copy()
    raw = path.read_bytes()
    offset = raw.rindex(b"OggS")+6
    frames = int.from_bytes(raw[offset:offset+8], "little")
    peak = abs(pcm).max()
    rms = np.sqrt(np.mean(pcm**2))
    print(f"{name:8} {frames/RATE:.3f}s  samples={len(pcm)}  peak={peak:.4f}  RMS={rms:.4f}")
    assert frames == len(y) and abs(len(pcm)-frames) < 2048 and pcm.shape[1] == 1
    assert np.isfinite(pcm).all() and .04 < rms < .36 and .42 < peak < .95


# Crystal shell collapse, descending subharmonics and scattered glass.
t = clock(1.94)
p = phase(43 + 266*exp(-t*53) + 42*exp(-t*6.1))
pressure = 1.59*sin(p)+.72*sin(2.01*p)+.36*sin(3.022*p)
fire = .65*band(t, 174, 127)+.41*band(t, 513, 387)+.12*band(t, 3198, 2041)
rupture = 1.55*tap(t, 0, 85)+pressure*hit(t, .005, .319, .003)
rupture += 1.76*fire*hit(t, .005, .421, .013)*(.92+.19*sin(38*t))
rupture += .57*sin(phase(180+2450*exp(-11*t)))*hit(t, .003, .116)
rupture += .56*band(t, 97, 57)*hit(t, .26, .58, .061)
for i in range(54):
    at = .024+1.01*rng.random()**2
    rupture += rng.uniform(.06, .35)*ping(t, at, rng.uniform(681, 3467), rng.uniform(.014, .114))
render("rupture", rupture, .81, .37, .33)

# A tinny latch splits, followed by broad metal panels striking the deck.
t = clock(.94)
crack = band(t, 1830, 1340)+.44*band(t, 5130, 1860)
cargo = 1.21*crack*hit(t, 0, .034)+1.27*tap(t, .018, 125)
for delay, force in [(.031, 1.), (.132, .76), (.282, .53), (.421, .29), (.495, .13)]:
    cargo += .74*force*tap(t, delay, 153)
    for hz in [231, 425, 637, 1048, 1274]:
        cargo += force*.195*ping(t, delay, hz*rng.uniform(.982, 1.018), .096)
render("break", cargo, .72)

# Rising D-minor signature resolves at a bright octave.
t = clock(.89)
access = .36*tap(t, .002, 162)
for i, hz in enumerate([587.33, 698.46, 880., 1174.66]):
    access += .63*ping(t, .003+i*.061, hz, .16 if i < 3 else .235)
access += .25*sin(phase(293+775*(1-exp(-7*t))))*hit(t, .009, .098, .022)
render("access", access, .65, .35, .17)

# Start interlock, acceleration, cruise, braking and the two landing notes.
t = clock(2.4)
speed = np.clip((t-.075)/.37, 0, 1)*np.clip((1.94-t)/.42, 0, 1)
p = phase(46+71*speed+1.16*sin(30*t))
lift = tap(t, .009, 88)+.64*tap(t, .084, 134)
lift += speed*(.46*sin(p)+.19*sin(2.015*p)+.086*sin(6.04*p)+.21*band(t, 165, 128))
lift += speed*.13*band(t, 1370, 930)*(.45+.55*sin(p*.093)**4)
for at in [.29, .54, .77, 1., 1.23, 1.46, 1.72]:
    lift += .31*tap(t, at, 112)
lift += .36*band(t, 842, 510)*hit(t, 1.68, .144, .041)
lift += .91*tap(t, 1.91, 76)+.52*tap(t, 1.985, 124)
lift += .46*ping(t, 2.03, 880, .126)+.61*ping(t, 2.14, 1174.66, .113)
render("lift", lift, .68, .24, .079)

t = clock(1.21)
clunk = tap(t, 0, 190)+.64*tap(t, .064, 150)+1.63*tap(t, .12, 61)
p = phase(41+69*(1-exp(-5.3*np.maximum(t-.107, 0))))
clunk += (sin(p)+.3*sin(2*p)+.25*sin(3.01*p))*hit(t, .119, .396, .05)
clunk += .4*band(t, 349, 218)*hit(t, .131, .21, .037)
clunk += .21*ping(t, .306, 587.33, .223)
render("engage", clunk, .73, .26, .19)

# Retrieval arm spins down with short, uneven impacts and a pressure release.
t = clock(1.05)
p = phase(115+338*np.clip(t/.19, 0, 1)*np.clip((.68-t)/.29, 0, 1))
release = (.39*sin(p)+.21*sin(2.04*p)+.12*sin(4*p))*hit(t, 0, .45, .046)
for i, at in enumerate([.02, .108, .17, .218, .26, .299, .338, .384, .439, .52]):
    release += (.41+.24*(i%2))*tap(t, at, 185+9*i)
release += (band(t, 2460, 1380)*.4+.35*band(t, 978, 570))*hit(t, .528, .132, .028)
release += tap(t, .609, 109)+.65*tap(t, .683, 190)
render("unbolt", release, .71)

t = clock(2.8)
u = np.minimum(t/1.7, 1)
p = phase(84+709*u**2.2+8*sin(21*t))
motor = .61*sin(p+.73*sin(1.985*p))+.32*sin(2.007*p)+.15*sin(3.99*p)
surge = (.24+.47*u)*motor*(1-exp(-23*t))*np.clip((1.715-t)/.028, 0, 1)
surge += .33*sin(phase(51+83*u**2))*np.exp(-((t-1.16)/.62)**2)
for at in [.083, .52, .88, 1.166, 1.39, 1.54, 1.64]:
    surge += .47*tap(t, at, 239)
arc = band(t, 2980, 2540)*.5+band(t, 929, 581)*.37
surge += arc*(.53+.47*sin(127*t)**2)*hit(t, 1.16, .55, .24)
surge += tap(t, 1.70, 77)*1.4+arc*hit(t, 1.701, .147)*1.49
surge += 1.37*sin(phase(50+92*exp(-np.maximum(t-1.70, 0)*10)))*hit(t, 1.70, .207)
surge += .37*ping(t, 1.717, 440., .32)+.23*ping(t, 1.745, 587.33, .41)
render("surge", surge, .78, .38, .27)

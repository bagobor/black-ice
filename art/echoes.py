"""Render the lost line with blender -b --factory-startup -P art/echoes.py."""
from pathlib import Path
import aud
import numpy as np

ASSETS = Path(__file__).resolve().parents[1] / "assets"
RATE = 44100
TAU = np.pi * 2
D = 146.83238
rng = np.random.default_rng(30709)
sin, exp = np.sin, np.exp


def clock(length):
    return np.arange(round(length * RATE)) / RATE


def note(steps):
    return D * 2 ** (steps / 12)


def osc(freq):
    return sin(np.cumsum(freq) * TAU / RATE)


def pan(mono, pos=0):
    return np.column_stack((mono * np.sqrt(1-pos), mono * np.sqrt(1+pos)))


def gaussian(t, at, width):
    return exp(-.5*((t-at) / width)**2)


def env(t, attack, decay):
    t = np.maximum(0, t)
    return (1-exp(-t/attack)) * exp(-t/decay)


def air(t, hz, spread):
    # Bands of periodic noise for wind, tireless machines and radio carriers.
    bins = np.fft.rfftfreq(len(t), 1/RATE)
    amp = gaussian(bins, hz, spread) * (1-exp(-(bins/38)**2))
    y = np.fft.irfft(amp*np.fft.rfft(rng.normal(size=len(t))), len(t))
    return y / y.std()


def mix(track, at, signal):
    # Fold each note's full release through the loop boundary.
    start = round(at*RATE) % len(track)
    count = min(len(track)-start, len(signal))
    track[start:start+count] += signal[:count]
    if count < len(signal):
        track[:len(signal)-count] += signal[count:]


def hall(track, decay, gain, loop):
    size = len(track)
    t = clock(6*decay)
    wet = np.zeros_like(track)
    # Circular convolution on ambience keeps the tails present across the seam.
    n = size if loop else 1 << (size+len(t)-1).bit_length()
    for c in range(2):
        impulse = env(t-.019, .027, decay) * (air(t, 630, 535)+.36*air(t, 2890, 1380))
        source = .84*track[:, c]+.16*track[:, 1-c]
        wet[:, c] = np.fft.irfft(np.fft.rfft(source, n)*np.fft.rfft(impulse, n), n)[:size]
    return track + wet*(gain*track.std()/wet.std())


def render(name, track, decay, wet, loop=False):
    x = hall(track, decay, wet, loop)
    x -= x.mean(axis=0)
    x = np.tanh(x*.235/x.std())*.82
    if not loop:
        x[:240] *= np.linspace(0, 1, 240)[:, None]
        n = round(.33*RATE)
        x[-n:] *= np.cos(np.linspace(0, np.pi/2, n))[:, None]**2
    else:
        # Four milliseconds of edge easing prevent a click after lossy coding.
        edge = np.sin(np.linspace(0, np.pi/2, 176))[:, None]**2
        x[:176] *= edge
        x[-176:] *= edge[::-1]
    path = str(ASSETS / (name+".ogg"))
    aud.Sound.buffer(np.ascontiguousarray(x, dtype=np.float32), RATE).write(
        path, RATE, aud.CHANNELS_STEREO, aud.FORMAT_FLOAT32, aud.CONTAINER_OGG,
        aud.CODEC_VORBIS, 192000, 4096)
    check = aud.Sound(path).data().copy()
    peak = abs(check).max()
    rms = np.sqrt(np.mean(check**2))
    seam = abs(check[-1]-check[0]).max()
    print(name, "shape", check.shape, "peak", peak, "rms", rms, "seam", seam)
    assert np.isfinite(check).all() and peak < .94 and .075 < rms < .365
    assert check.shape[1] == 2 and abs(len(check)-len(track)) < 2048
    if loop:
        assert seam < .045


def glass(t, key, decay=1., detune=.002):
    phase = t*TAU*note(key)
    return (sin(phase)*.62 + .24*sin(phase*(1+detune)) +
            .23*sin(phase*2.017)*exp(-t*4) + .12*sin(phase*5.13)*exp(-t*11)
            + .06*air(t, 1890, 1100)*exp(-t*31)) * env(t, .004, decay)


def bed(keys, pitch, spread):
    t = clock(24)
    q = t * TAU / 24
    y = np.zeros((len(t), 2))
    for i, key in enumerate(keys):
        # Quantize all drone partials to whole cycles per loop.
        for side in [-1, 1]:
            phase = q*round(24*note(key)*(1+.0015*side))
            phase += .45*sin(q*(i+4)+side)+.23*sin(q*31+3*i)
            tone = sin(phase)+.223*sin(phase*2+.55*sin(q*4))+.08*sin(phase*3.0)
            y += pan(tone*(.42+.25*sin(q*(i+1)+i*2.6))/(1+.36*i), .57*side)
    for side in [-1, 1]:
        y += pan(.24*air(t, pitch, spread)*(.64+.3*sin(q*3+side)), .82*side)
    return y


def train(t, peak, scale):
    s = (t-peak)/scale
    speed = np.tanh(3.9*s)
    pitch = 74-15*speed+2.4*sin(6.7*s)
    whine = osc(5.24*pitch)+.37*osc(7.98*pitch)+.17*osc(14.74*pitch)
    coils = (.89*osc(pitch)+.31*osc(2*pitch)+.23*whine)
    rail = .56*air(t, 144, 115) + .22*air(t, 1032, 840)
    rail *= .66+.28*sin(s*69)+.06*sin(s*140)
    return pan((rail+coils)*gaussian(s, 0, .31), speed*.83)


def platform():
    t = clock(24)
    q = t*TAU/24
    y = bed([-12, -5, 0, 13], 183, 124)
    y += pan(.13*air(t, 680, 440)*(.6+.35*sin(q*5)))
    y += 1.18*train(t, 9.7, 5.8)
    # A damaged announcement chime cuts out before the last note.
    u = clock(3.3)
    for at,k in [(1.53, 19), (2.04, 24), (2.75, 27), (17.8, 19), (18.31, 24)]:
        sig = glass(u, k, .58)
        if k==27:
            sig *= np.maximum(0, sin(53*u+.65))*exp(-u*5)
        mix(y, at, pan(.71*sig, -.5))
        mix(y, at+.287, pan(.2*sig, .62))
    for at in [2.7, 19.06]:
        click = air(u, 2250, 810)*(.83*env(u,.003,.022)+.14*env(u,.008,.43))
        mix(y, at, pan(click, -.43))
    render("platform", y, .81, .33, True)


def garden():
    t = clock(24)
    q = t*TAU/24
    y = bed([-5, 3, 7, 12], 484, 252)*.46
    for side in [-1,1]:
        wind = .11*air(t, 1283, 737)+.047*air(t, 5300, 2050)
        y += pan(wind*(.34+.29*sin(4*q+side)+.1*sin(36*q)), side*.78)
    u = clock(4.8)
    phrase = [(0,24), (.45,31), (1.42,27), (2.38,26), (3.85,19), (5.25,15)]
    for offset, change in [(1.,0),(13.03, -5)]:
        for j,(at,key) in enumerate(phrase):
            p = sin(1.2*j)*.62
            line = glass(u, key+change, decay=.72+.07*j)
            mix(y, at+offset, pan(line*(.67-.053*j), p))
            mix(y, at+offset+.404, pan(line*.17,-p))
    # Water droplets scattered among the suspended glass leaves.
    u = clock(.21)
    for _ in range(57):
        f = rng.uniform(430, 1320)
        drop = osc(f*(1.63-.63*exp(-u*96)))*env(u,.002,.041)
        mix(y, rng.uniform(0,24),pan(drop*rng.uniform(.025,.12),rng.uniform(-.93,.93)))
    render("garden", y, 1.04, .58, True)


def belfry():
    t = clock(24)
    q = t*TAU/24
    y = bed([-12, -4, -1, 7], 235, 165)*.73
    for side in [-1,1]:
        wind=.29*air(t, 520, 450)+.078*air(t, 2730, 1853)
        y += pan(wind*(.7+.21*sin(4*q+side)+.09*sin(q*21)), side*.71)
    u = clock(11)
    for at in [3.1, 16.2]:
        bell = np.zeros(len(u))
        for ratio,volume,decay in [(.5,.61,2.55),(1.,1.,2.04),(1.191,.33,1.28),
                                   (1.47,.39,1.53),(2.01,.42,.86),(2.66,.17,.39)]:
            bell += volume*sin(TAU*u*D*ratio+.16*sin(u*2.7))*env(u,.003,decay)
        mix(y, at, pan(.92*bell, .31))
    u = clock(6.8)
    storm = air(u, 96, 54)*env(u,.39,1.54)+.4*air(u, 192, 114)*env(u,.18,.83)
    storm += .35*air(u, 1156, 730)*env(u,.012,.21)+.78*air(u, 55, 28)*env(u-.43,.51,1.72)
    mix(y, 10.31, pan(1.54*storm, .53*np.tanh(u-1.)))
    for at in [1.5,7.3,14.8,21.2]:
        static = .176*air(u, 2000, 847)+.072*osc(830+106*sin(u*9))
        gate = (env(u,.008,.08)+env(u-.18,.004,.067)+env(u-.92,.03,.34))
        mix(y,at,pan(static*gate,-.6))
    render("belfry", y, 1.25, .43, True)


def passage():
    t = clock(6)
    y = train(t,2.5,3.64)
    y += pan(osc(38+23*t+128*gaussian(t,2.98,.25))*.65*gaussian(t,2.37,.53))
    for j,k in enumerate([-12,0,7,12,15,19]):
        w = note(k)
        y += pan(.36*osc(w+.6*sin(t*5+j))*env(t,.37,4.2),.61*sin(j))
    y += pan((osc(46+186*exp(-np.maximum(t-3,0)*37))+air(t,140,67)) * env(t-3,.002,.29))
    for at,k in [(3.,19),(3.49,24),(4.25,27)]:
        u = clock(6-at)
        mix(y,at,pan(1.28*glass(u,k,.92),.19*(at-3.5)))
    render("passage", y, .72, .39)


def answer():
    t = clock(2.6)
    y = np.zeros((len(t),2))
    for at,key in [(0.,3),(.192,7),(.856,12)]:
        u = np.maximum(t-at,0)
        tap = .63*air(t,1152,613)*env(u,.001,.017)
        tap += (sin(TAU*note(key)*u)+.46*sin(TAU*376*u))*env(u,.001,.065)
        y += pan(tap, .36 if at>.5 else -.25)
    for at,key in [(.94,12),(1.07,19),(1.23,26)]:
        u = clock(2.6-at)
        mix(y,at,pan(.49*glass(u,key,.79),sin(4*key)*.5))
    render("answer", y, .45, .34)


if __name__ == "__main__":
    platform()
    garden()
    belfry()
    passage()
    answer()

"""Render the film cues with blender --background --factory-startup --python art/cues.py."""
from pathlib import Path
import aud
import numpy as np

RATE = 44100
TAU = 2*np.pi
ASSETS = Path(__file__).resolve().parents[1] / 'assets'
rng = np.random.default_rng(188929)
sin, exp = np.sin, np.exp


def clock(seconds):
    return np.arange(round(seconds*RATE))/RATE


def env(t, at, rise, decay):
    u = np.maximum(t-at, 0)
    return (1-exp(-u/rise))*exp(-u/decay)


def swell(t, at, spread):
    return exp(-((t-at)/spread)**2)


def osc(f):
    return sin(TAU*np.cumsum(f)/RATE)


def band(t, hz, width):
    f = np.fft.rfftfreq(len(t), 1/RATE)
    spectrum = np.fft.rfft(rng.normal(size=len(t)))
    spectrum *= exp(-.5*((f-hz)/width)**2)*(1-exp(-(f/44)**2))
    y = np.fft.irfft(spectrum, n=len(t))
    return y/y.std()


def stereo(x, pan=0):
    return np.column_stack([x*np.sqrt(1-pan), x*np.sqrt(1+pan)])


def hall(x, duration, wet):
    # Separate reflection patterns keep the center clear for the melody.
    output = x.copy()
    t = clock(duration)
    n = 1 << (len(t)+len(x)-1).bit_length()
    for side in range(2):
        r = band(t, 780, 790)+.15*band(t, 3200, 1100)
        impulse = r*env(t, .026+.007*side, .017, duration/6)
        a = np.fft.rfft(x[:,side]+.26*x[:,1-side], n)
        tail = np.fft.irfft(a*np.fft.rfft(impulse, n), n)[:len(x)]
        output[:,side] += wet*tail*x.std()/tail.std()
    return output


def write(name, y, peak=.77, loop=False):
    y -= y.mean(axis=0)
    if loop:
        # Ease the codec boundaries over the last and first 4 ms.
        fade = np.sin(np.linspace(0, np.pi/2, 176))[:,None]**2
        y[:176] *= fade
        y[-176:] *= fade[::-1]
    else:
        n = int(.35*RATE)
        y[-n:] *= np.cos(np.linspace(0, np.pi/2, n))[:,None]**2
        y[:80] *= np.linspace(0, 1, 80)[:,None]
    y = np.tanh(y*.24/y.std())
    y *= peak/np.max(np.abs(y))
    path = str(ASSETS/(name+'.ogg'))
    wave = aud.Sound.buffer(np.ascontiguousarray(y, dtype=np.float32), RATE)
    wave.write(path, RATE, aud.CHANNELS_STEREO, aud.FORMAT_FLOAT32,
               aud.CONTAINER_OGG, aud.CODEC_VORBIS, 192000, 4096)
    check = aud.Sound(path).data().copy()
    rms = np.sqrt(np.mean(check**2))
    print(name, check.shape, 'peak', np.max(np.abs(check)), 'rms', rms,
          'join', np.max(np.abs(check[-1]-check[0])))
    assert check.shape == y.shape and np.isfinite(check).all()
    assert .06 < rms < .4 and np.max(np.abs(check)) < .94
    if loop:
        assert np.max(np.abs(check[-1]-check[0])) < .05


def impact(t, at, pitch):
    u = np.maximum(t-at, 0)
    bass = osc(pitch + 28*exp(-6*u) + 220*exp(-38*u))
    clang = (band(t, 290, 160)+.59*band(t, 1900, 1350))*env(t, at, .001, .072)
    return (.93*bass+.45*np.tanh(4*bass))*env(t, at, .002, .58)+.84*clang


def choir(t, chord):
    out = np.zeros((len(t), 2))
    for i, key in enumerate(chord):
        f = 146.83*2**(key/12)
        for side in [-1, 1]:
            pitch = f*(1+.0019*side+.0036*sin((28+i)*t+i)+.003*sin(1.13*t+side))
            p = TAU*np.cumsum(pitch)/RATE
            voice = sum(a*sin(p*k+.2*sin(1.8*t*k+i)) for k, a in
                        [(1,.7),(2,.45),(3,.4),(5,.15),(7,.09)])
            out += stereo(voice, side*.67)
    out += stereo(.28*band(t, 860, 170)+.14*band(t, 2510, 470), .29*sin(t))
    return out/np.sqrt(len(chord))


def key(t, at, hz, decay):
    u = np.maximum(t-at, 0)
    y = np.zeros_like(t)
    for k, gain in enumerate([1,.42,.19,.13,.073,.05,.04], 1):
        p = TAU*hz*k*(1+.00012*k*k)*u
        y += gain*(sin(p)+.43*sin(1.0017*p))*env(t,at,.003,decay/k**.58)
    return y


# The twin's knock interrupts the flyover at the first cut.
t = clock(9)
d = sin(TAU*36.708*t)+.62*sin(TAU*73.45*t+.4*sin(2*t))
x = stereo((.48*d+.16*band(t, 104, 58))*env(t,0,.38,13))
x += choir(t,[0,7,14])*(.23*swell(t,2.77,1.43))[:,None]
x += stereo(.52*impact(t,3.,39.))
for at, force in [(3.57,.77),(3.79,.72),(4.53,1.)]:
    knock = (sin(TAU*149*t)+.59*sin(TAU*286*t)+.33*band(t,1040,900))*env(t,at,.002,.063)
    x += stereo(force*knock, -.27)
x += stereo((.20*band(t,390,300)+.071*band(t,2070,930))*swell(t,5.9,.47), .79*sin(t*2))
x += choir(t,[0,3,10,19])*(.31*swell(t,6.84,1.31))[:,None]
x += stereo(.97*impact(t,6.,36.7)+.28*key(t,6.09,587.33,1.5),.16)
write('arrival',hall(x,2.9,.56))

t = clock(5)
x = np.zeros((len(t),2))
for k, hz in enumerate([293.66,440.,622.25,587.33]):
    x += stereo(.37*key(t,.055+k*.266,hz,1.06), -.42+.28*k)
x += stereo(.34*osc(49+128*t)*swell(t,1.87,.66))
x += stereo(1.23*impact(t,2.,43.)+.61*impact(t,4.10,61.))
scrape = (.36*band(t,218,88)+.17*band(t,1200,910)+.44*osc(58+9*sin(2.3*t)))
x += stereo(scrape*env(t,2.025,.12,5)*(1+.28*sin(73*t))*np.clip((4.14-t)*12,0,1),.61*sin(t*2))
write('unseal',hall(x,2.2,.48))

t = clock(5)
x = stereo((.47*band(t,75,33)+.14*band(t,380,216))*swell(t,2.,1.18))
x += choir(t,[-12,-5,1,7])*(.33*swell(t,1.91,.65))[:,None]
x += stereo(.67*impact(t,.10,40.)+.36*impact(t,.42,35.)+2*impact(t,2.4,38.))
u = np.maximum(t-2.4,0)
p = TAU*np.cumsum((47+68*exp(-2.95*u))*(1+.052*sin(45*t)+.016*band(t,33,16)))/RATE
growl = np.tanh(5*sin(p)+2.6*sin(.505*p)+1.1*sin(3.03*p))
mouth = .38*band(t,396,80)+.32*band(t,962,145)+.11*band(t,2400,400)
roar = (growl+mouth)*(1+.32*sin(103*t)+.18*sin(47*t))*env(t,2.43,.046,.82)
x += stereo(1.18*roar,.24*sin(8*t))
x += stereo(.34*osc(38+6*exp(-2*u))*env(t,2.39,.05,2.5))
write('awakening',hall(x,2.5,.51),.81)

t = clock(6)
radio = (.54*band(t,1370,520)+.22*band(t,3910,1030)+.5*sin(2510*t+1.1*sin(24*t)))
gate = sum(env(t,at,.0011,release) for at,release in
           [(.06,.077),(.31,.022),(.41,.18),(.89,.042),(1.03,.37),(1.29,.04)])
x = stereo(.44*radio*gate, .62*sin(17*t))
x += choir(t,[-12,7,15])*(.104*swell(t,2.7,1.8))[:,None]
for at, hz, gain, pan in [(1.44,146.83,.44,-.22),(1.47,293.66,.42,.14),
                           (1.76,440,.31,.37),(2.30,659.26,.31,.24),
                           (2.92,587.33,.49,.07),(2.97,220,.3,-.38)]:
    x += stereo(gain*key(t,at,hz,1.24),pan)
write('transmit',hall(x,2.75,.52),.67)

# Integer-cycle modulation and periodic noise prevent a seam in the rooftop loop.
t = clock(20)
p = TAU*t/20
x = stereo(.48*band(t,127,93)*(.79+.17*sin(3*p)))
for side in [-1,1]:
    breeze = .36*band(t,373,245)+.12*band(t,1263,370)+.05*band(t,3020,1040)
    x += stereo(breeze*(.67+.25*sin(5*p+side)+.11*sin(13*p)),side*.82)
for at, direction, hz in [(3.38,1,103.),(10.48,-1,154.),(16.53,1,90.)]:
    u = t-at
    f = hz*(1-.17*np.tanh(u*1.55))
    vehicle = .42*osc(f)+.17*osc(3.03*f)+.56*band(t,440,307)
    x += stereo(vehicle*swell(t,at,.86),direction*.91*np.tanh(u*1.51))
write('wind',x,.54,loop=True)

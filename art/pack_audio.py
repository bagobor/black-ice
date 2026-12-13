"""Render the positional cues with blender -b --factory-startup -P art/pack_audio.py."""
from pathlib import Path
import runpy
import aud
import numpy as np
from numpy import exp, sin, tanh

engine = runpy.run_path(str(Path(__file__).with_name("echoes.py")))
rate, tau, assets, clock, osc, air, swell, envelope = (
    engine[k] for k in ("RATE", "TAU", "ASSETS", "clock", "osc", "air", "gaussian", "env")
)
rng = np.random.default_rng(74211)


def env(t, at, attack, decay):
    return envelope(t-at, attack, decay)


def write(name, x, level=.69, echo=.2):
    y = tanh(x)
    for dt, weight in [(.018, 1.), (.042, -.71), (.087, .44), (.144, .3)]:
        n = round(rate*dt)
        y[n:] += echo*weight*tanh(x[:-n])
    y -= y.mean()
    y[:42] *= np.linspace(0,1,42)
    n = min(len(y)//4, round(rate*.09))
    y[-n:] *= np.cos(np.linspace(0,np.pi*.5,n))**2
    y *= level/np.max(np.abs(y))
    path = assets/(name+".ogg")
    pcm = np.ascontiguousarray(y[:,None], dtype=np.float32)
    aud.Sound.buffer(pcm,rate).write(str(path),rate,aud.CHANNELS_MONO,aud.FORMAT_FLOAT32,
                                    aud.CONTAINER_OGG,aud.CODEC_VORBIS,128000,4096)
    data = aud.Sound(str(path)).data().copy()
    raw = path.read_bytes()
    pos = raw.rindex(b'OggS')+6
    samples = int.from_bytes(raw[pos:pos+8],'little')
    rms,peak = np.sqrt(np.mean(data**2)),np.max(np.abs(data))
    print(f'{name} {samples/rate:.3f} s mono peak {peak:.4f}, rms {rms:.4f}')
    assert samples==len(y) and abs(len(data)-samples)<2048 and data.shape[1]==1
    assert np.isfinite(data).all() and .05<rms<.4 and peak<.92


def voice(t, f, roughness):
    p = tau*np.cumsum(f*(1+roughness*air(t,75,48)))/rate
    tone = 1.31*sin(p)+.61*sin(2.03*p)+.58*sin(1.493*p+.5*sin(p*.31))
    rasp = .27*air(t,448,165)+.11*air(t,1830,757)
    return (tanh(tone)+rasp)*(.79+.23*sin(p*.28)+.11*sin(1.127*p))


def alert():
    t = clock(.8)
    x = .44*air(t,1820,730)*env(t,0,.001,.029)
    for i, (at, hz) in enumerate([(0.,582),(.108,767),(.229,986)]):
        u = np.maximum(t-at,0)
        f = hz*(1-.27*exp(-56*u)+.012*sin(t*221))
        chirp = tanh(2*osc(f)+.63*osc(f*1.065))
        x += (.86*chirp+.26*air(t,hz*1.3,457))*env(t,at,.003,.043+i*.014)
    x += voice(t,93+127*swell(t,.36,.099),.056)*env(t,.22,.026,.19)
    write("alert",x,.65)


def flank():
    t = clock(.7)
    x = .49*air(t,125,85)*env(t,.044,.006,.203)
    for i,at in enumerate((0,.041,.127,.157,.226,.251,.333)):
        clack = air(t,2320,928)+.37*air(t,4700,1300)
        x += .47*clack*env(t,at,.0005,.009)
        x += .66*sin(tau*t*(790-41*i))*env(t,at,.001,.021)
    x += voice(t,71+99*exp(-6*t)+80*swell(t,.328,.065),.059)*env(t,.138,.052,.2)
    write("flank",x,.68)


def cover():
    t = clock(.8)
    x = .24*air(t,487,181)*env(t,.08,.021,.14)
    for i,f in enumerate([98,146.83,196,294.4,391]):
        bend = f*(1-.056*exp(-8*t)+.022*sin(17*t+i))
        pulse = env(t,0,.022,.099)+.78*env(t,.245,.011,.159)
        x += .63*osc(bend)*pulse/(1+.33*i)
    x += .26*osc(1174+52*exp(-12*t))*env(t,.259,.004,.114)
    write("cover",x,.62,.34)


def rally():
    t = clock(1.25)
    f = 41+77*swell(t,.125,.16)+51*swell(t,.604,.217)
    bellow = voice(t,f,.047)
    shout = .63*env(t,.01,.019,.11)+1.34*env(t,.27,.033,.354)
    brassy = tanh(1.17*osc(f*.67)+.92*osc(f*1.34)+.46*osc(f*3.786))
    throat = air(t,388,113)*.33 + air(t,1070,267)*.21
    x = (1.24*bellow+.43*brassy+throat)*shout
    x += .47*osc(41.2+26*exp(-t*5))*env(t,.24,.044,.367)
    write("rally",x,.76,.38)


def lost():
    t = clock(.9)
    x = np.zeros_like(t)
    for at, gain in [(0,1.),(.251,.54),(.5,.26),(.726,.12)]:
        u = np.maximum(t-at,0)
        scan = osc(247+468*exp(-u*11)+42*sin(43*u)*exp(-u*8))
        carrier = .21*air(t,1303,426)+.15*osc(934+147*exp(-27*u))
        x += gain*(scan+carrier)*env(t,at,.006,.074)
    x += .23*air(t,485,211)*env(t,.011,.06,.32)
    write("lost",x,.57,.32)


def crack():
    t = clock(.36)
    grit = 1.22*air(t,2290,1768)+.56*air(t,5566,2275)+.9*air(t,592,320)
    x = grit*env(t,0,.00036,.013)
    x += .94*osc(94+371*exp(-60*t))*env(t,.003,.001,.051)
    for _ in range(13):
        f = rng.uniform(790,4190)
        x += .17*sin(tau*t*f)*env(t,rng.random()**2*.085,.0004,.03)
    write("crack",x,.72,.16)


def parry():
    t = clock(.41)
    x = (.86*air(t,3750,1460)+1.43*osc(109+1610*exp(-38*t)))*env(t,0,.001,.036)
    for i,f in enumerate([786,1171,1760,2643,3514]):
        x += .37*sin(tau*t*f+.28*sin(t*93))*env(t,.007*i,.001,.11-i*.012)
    write("parry",x,.68,.2)


def steam():
    t = clock(1.3)
    x = (.88*air(t,928,418)+.41*air(t,3560,1663)+.12*air(t,6400,2639))
    x *= (.81+.13*sin(t*84)+.08*sin(t*61))*env(t,.017,.022,.365)
    x += .34*osc(782+610*exp(-t*2))*env(t,.032,.029,.22)
    x += .87*air(t,541,170)*env(t,0,.0008,.018)
    write("steam",x,.64)


def drain():
    t = clock(2.4)
    f = 38+64*(1-exp(-4*t)) - 34*swell(t,2.53,.39)
    motor = tanh(osc(f)+.49*osc(f*2.97)+.3*osc(f*4.05))
    foam = .53*air(t,134,86)+.32*air(t,576,280)+.15*air(t,2077,934)
    x = .55*motor*env(t,.097,.18,1.52)
    x += foam*(.86+.23*sin(31*t)+.08*sin(60*t))*swell(t,1.12,.516)
    for at in (0,.167,1.958):
        x += (1.21*air(t,307,185)+.67*air(t,1562,704))*env(t,at,.002,.055)
    for _ in range(39):
        at = rng.uniform(.24,2.18)
        u = np.maximum(t-at,0)
        bubble = osc(rng.uniform(175,614)*(1+.7*(1-exp(-47*u))))
        x += rng.uniform(.12,.37)*bubble*env(t,at,.003,.031)
    write("drain",x,.74,.32)


def align():
    t = clock(.8)
    x = .27*air(t,1520,802)*env(t,.001,.001,.025)
    for i,f in enumerate((440,659.25,880,1320,1763)):
        strike = sin(tau*t*f)+.39*sin(tau*t*f*1.004)
        x += .47/(1+.23*i)*strike*env(t,.038*i,.002,.195)
    x += .32*osc(1184+377*exp(-t*25))*env(t,.083,.012,.127)
    write("align",x,.65,.28)



def footfalls():
    t = clock(.38)
    heel = .74*air(t,128,69)*env(t,0,.002,.059)
    heel += .58*osc(54+110*exp(-45*t))*env(t,0,.005,.071)
    grate = heel + .29*air(t,2124,746)*env(t,.006,.001,.023)
    for f in (309,698,1302,2218):
        grate += .18*sin(tau*f*t)*(env(t,.004,.001,.105)+.57*env(t,.057,.001,.079))
    write("grate",grate,.63,.19)

    splash = .7*heel + air(t,741,422)*env(t,.019,.011,.08)
    splash += .38*air(t,2998,1228)*env(t,.071,.034,.107)
    for _ in range(14):
        at = rng.uniform(.002,.23)
        f = rng.uniform(396,1873)
        splash += .22*osc(f*(1-.54*exp(-74*np.maximum(0,t-at))))*env(t,at,.001,.02)
    write("splash",splash,.67,.08)

    claws = .23*heel
    for at,hz in ((0,1003),(.023,743),(.091,879),(.106,516)):
        u = np.maximum(0,t-at)
        strike = .51*air(t,2633,801) + .61*osc(hz*(1+.66*exp(-128*u)))
        claws += strike*env(t,at,.0005,.019)
    write("claws",claws,.7,.28)

    ping = air(t,1520,905)*env(t,0,.0003,.021)
    ping += .58*osc(663+2256*exp(-18*t))*env(t,.005,.001,.061)
    ping += .23*air(t,3721,1514)*env(t,.067,.012,.089)
    write("ricochet",ping,.58,.32)


if __name__=="__main__":
    for cue in (alert,flank,cover,rally,lost,crack,parry,steam,drain,align,footfalls):
        cue()

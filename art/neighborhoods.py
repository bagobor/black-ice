"""Render four stereo loops with blender -b --factory-startup -P art/neighborhoods.py."""
from pathlib import Path
import runpy
import numpy as np

engine = runpy.run_path(str(Path(__file__).with_name("echoes.py")))
clock, note, osc, pan, env, air, mix, render, gaussian = (
    engine[k] for k in ("clock", "note", "osc", "pan", "env", "air", "mix", "render", "gaussian")
)
TAU = np.pi * 2
sin, exp = np.sin, np.exp
rng = np.random.default_rng(9417)


def loop():
    t = clock(24)
    return TAU*t/24, np.zeros((len(t), 2))


def tunnel():
    q, y = loop()
    # Vents on opposite walls beat against each other at slightly different rates.
    for s in (-1, 1):
        fan = q*(55+s) + .12*sin(4*q+s) + .04*sin(23*q)
        blade = 1 + .17*sin(9*fan) + .13*sin(17*fan)
        motor = .31*sin((1296+s)*q + .47*sin(fan)) + .11*sin((2592+3*s)*q)
        duct = .32*air(q, 187, 54) + .12*air(q, 558, 162) + .052*air(q, 1294, 91)
        y += pan((motor + duct)*blade*(.71+.21*sin(3*q+s)), .66*s)
    # Chain teeth drag against a housing. Every fourth return catches.
    phase = q*16 + .091*sin(7*q)
    teeth = .53*air(q, 379, 224) + .24*air(q, 1266, 430)
    teeth += .11*sin(phase*565+.2*sin(47*phase))
    y += pan(teeth*(.66+.34*sin(37*phase))*(.5+.5*sin(phase))**3, -.27)
    u = clock(1.3)
    for j in range(16):
        thump = sin(TAU*u*83 + 8*sin(TAU*12*u)*exp(-12*u))
        contact = (.78*thump+.34*air(u, 416, 200))*env(u,.001,.073)
        ping = .22*sin(TAU*u*728)*env(u,.002,.233)
        gain = .78 if j%4 else 1.26
        mix(y, j*1.5+.48, pan((contact+ping)*gain,-.53))
        mix(y, j*1.5+.62+.017*(j%3), pan(contact*.26,.68))
    for at, length, side in [(2.71,.31,.77),(5.84,1.47,-.84),(7.6,.21,-.84),
                             (13.75,.63,.54),(19.57,.46,-.56),(23.32,1.31,.67)]:
        u = clock(length+1.5)
        pressure = (1-exp(-u*68))*np.clip(1-(u-length)*5,0,1)*exp(-.67*u)
        hiss = air(u,3840,1860)*.33 + air(u,1030,427)*.28
        whine = osc(2380-547*u+.9*sin(u*199))
        release = (.58*air(u,624,192)+.14*whine)*env(u,.0015,.05)
        mix(y, at, pan((hiss+.067*whine)*pressure+release,side))
    render("tunnel",y,.295,.47,True)


def tenements():
    q, y = loop()
    y += pan(.22*sin(1200*q+.05*sin(q)) + .14*air(q,97,38))
    # A disused television across the court fades in and out of reception.
    tv = .059*air(q,3860,2096)+.04*air(q,721,240)+.014*sin(73741*q)
    y += pan(tv*(.47+.47*sin(5*q+.6*sin(6*q)))**2,-.69)
    for s in (-1,1):
        y += pan(.068*air(q,271,145)*(.54+.43*sin(q*3+s)),s*.8)
    # A child winds the broken music box twice. One tooth barely catches.
    u = clock(2.7)
    for start, side, notes in [(1.07,-.59,[19,24,22,15,14,19,17]),
                                (14.68,.42,[19,24,22,15,14,19,12])]:
        at = start
        for i, key in enumerate(notes):
            freq = note(key)*(1 if i!=3 else .968)
            tine = np.zeros_like(u)
            for ratio, amp, d in [(1.,1.,.51),(1.006,.28,.42),(2.65,.12,.14),
                                  (4.08,.052,.21),(.5,.1,.23)]:
                tine += amp*sin(TAU*freq*ratio*u)*env(u,.003,d)
            tick = .087*air(u,1976,975)*env(u,.001,.031)
            mix(y,at,pan(.27*tine*(.14 if i==4 else 1.)+tick,side))
            at += [.448,.531,.687,.467,.284,.772,.73][i]*(1+i*.042)
    # Steps on the landing stop at the door before the two-note intercom.
    u=clock(1.49)
    for i,at in enumerate([7.33,7.97,8.62,9.26,10.01,10.83]):
        heel = osc(68+83*exp(-27*u))+.63*air(u,148,95)
        sole = .37*air(u,797,495)*env(u-.067,.005,.065)
        shoe = .2*air(u,310,101)*env(u-.097,.039,.136)
        mix(y,at,pan((heel*env(u,.002,.076)+sole+shoe)*(.14+.047*i),.71-.24*i))
    for at,hz in [(11.99,718),(12.45,538)]:
        bell = sin(TAU*hz*u)+.34*sin(TAU*hz*2.003*u)+.11*sin(TAU*hz*3.08*u)
        mix(y,at,pan(.22*bell*env(u,.011,.27),.48))
    click = (.41*air(u,603,267)+.17*air(u,2146,1053))*env(u,.001,.023)
    mix(y,12.99,pan(click,.61))
    mix(y,20.73,pan(.67*click,.69))
    render("tenements",y,.676,.68,True)


def spillway():
    q,y = loop()
    for s in (-1,1):
        swell = .76+.16*sin(3*q+.7*s)+.065*sin(13*q+s)+.047*sin(36*q-s)
        rush = .39*air(q,133,102)+.244*air(q,410,273)+.109*air(q,1256,919)
        spray = .069*air(q,5036,2069)*(.8+.16*sin(48*q+s)+.13*sin(53*q))
        y += pan((rush+spray)*swell,s*.82)
    # Small splashes and bubbles sit above the continuous sheet of water.
    u=clock(.22)
    for _ in range(295):
        at=rng.uniform(0,24)
        size=rng.uniform(.22,1.2)
        pitch=290/size
        bubble=osc(pitch*(1+.47*(1-exp(-40*u))))
        rain=air(u,1900+pitch,1050)
        signal = (.86*bubble*env(u,.002,.034)+.36*rain*env(u,.001,.016))
        mix(y,at,pan(signal*size*rng.uniform(.14,.46),rng.uniform(-.96,.96)))
    # The second warning horn is shorter and comes from the far bank.
    for at,duration,gain,side in [(4.8,3.21,.78,-.34),(16.1,1.74,.51,.47)]:
        u=clock(duration+2.)
        tone = np.zeros_like(u)
        for f,w in [(92.2,.8),(123.4,.56)]:
            vibration = f*(1-.05*exp(-u*6)+.0019*sin(u*12)-.017*np.clip(u-duration+.31,0,.4))
            for n in range(1,7):
                tone+=w*osc(vibration*n)*(.52 if n==2 else .26/n)
        horn = tone*(1-exp(-u*8))*np.clip(1-(u-duration+.45)*2.25,0,1)
        mix(y,at,pan(gain*horn,side))
        mix(y,at+.73,pan(gain*.29*horn,-side))
    render("spillway",y,1.02,.38,True)


def needle():
    q,y=loop()
    # Wind shear from the lift shaft and Aeolian tones from suspension cables.
    for s in (-1,1):
        gust=(.5+.5*sin(3*q+s*.57+.45*sin(q*7)))**2
        buffeting=air(q,74,39)*(.19+.47*gust)
        edge=(.15*air(q,640,238)+.034*air(q,2702,1424))*(.34+gust)
        y+=pan((buffeting+edge)*(.88+.12*sin(q*59+s)),.78*s)
        for j,k in enumerate([2,9,15,21]):
            phase=round(24*note(k))*q+1.95*sin((6+j)*q+s)+.29*sin(q*(47+j)+j)
            whistle=sin(phase)+.22*sin(phase*2)
            opening=(.5+.5*sin(q*(j+3)+j*1.87+s*.63))**5
            y+=pan(whistle*opening*.21/(1+.6*j),s*.64)
    for at,direction in [(2.52,1),(15.91,-1)]:
        u=clock(8)
        rise=np.tanh((u-3.3)*1.14)
        f=74-9.6*rise + .55*sin(8*u)
        rolling=.28*osc(f)+.27*osc(f*2)+.092*osc(f*4.066)+.28*air(u,176,102)
        wheel = .47*air(u,450,173)*(.5+.5*sin(TAU*u*6.1))**15
        passby=(rolling+wheel)*gaussian(u,3.3,1.07)
        mix(y,at,pan(passby,rise*.58*direction))
    u=clock(3)
    for at,base,side in [(1.5,246,.69),(9.4,313,-.75),(10.24,294,-.64),(21.98,189,.67)]:
        groan=osc(base+41*sin(u*6)*exp(-u*1.9)+3.3*sin(u*68))
        vibration=groan*.38+air(u,base*2.17,15)*.1+air(u,base*3.1,68)*.056
        mix(y,at,pan(vibration*env(u,.038,.42),side))
    render("needle",y,.89,.4,True)


if __name__=="__main__":
    tunnel()
    tenements()
    spillway()
    needle()

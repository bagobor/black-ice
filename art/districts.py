"""Rebuild with blender -b --factory-startup -P art/districts.py."""
from pathlib import Path
import runpy
import numpy as np

# Share the chapter audio engine without rerendering its five tracks.
engine = runpy.run_path(str(Path(__file__).with_name("echoes.py")))
clock, note, osc, pan, env, air, mix, render = (
    engine[k] for k in ("clock", "note", "osc", "pan", "env", "air", "mix", "render")
)
gaussian, glass = engine["gaussian"], engine["glass"]
tau = 2 * np.pi
sin, exp = np.sin, np.exp


def wastes():
    t = clock(24)
    q = tau * t / 24
    y = np.zeros((len(t), 2))
    # An octave pair and rolling wind sit below the flying machinery.
    for s in (-1, 1):
        gust = .56 + .22*sin(3*q + s) + .16*sin(5*q - s) + .06*sin(16*q)
        wind = .50*air(t, 121, 78) + .19*air(t, 506, 224) + .066*air(t, 2210, 1130)
        y += pan(wind*gust, .79*s)
        for i, k in enumerate((-24, -12, -5)):
            phase = q*round(24*note(k)*(1 + s*.0016)) + .23*sin(q*(i+5) + s)
            y += pan((.45 - i*.15)*sin(phase)*(.63+.32*sin(q*(i+2)+s)), .35*s)
    # Each passing carrier bends down as it leaves the listener behind.
    u = clock(10)
    for at, pitch, side in [(2.36, 7, 1), (15.31, 0, -1)]:
        v = np.tanh((u - 4.9)*.91)
        bend = note(pitch)*(1.022-.21*v) + 1.55*sin(u*2.91)
        carrier = .37*osc(bend) + .22*osc(2.006*bend) + .136*osc(3.014*bend)
        carrier += .18*air(u, 236, 137) + .08*air(u, 953, 574)
        carrier *= .82+.15*sin(29*u)*sin(41*u)
        mix(y, at, pan(carrier*gaussian(u,4.9,1.3), side*.86*v))
    u = clock(3.9)
    for at, side, level in [(1.25,-.7,.7), (1.68,-.64,.43), (10.4,.57,.8),
                            (12.24,.72,.58), (18.9,-.24,1.), (23.63,.31,.5)]:
        drive = osc(43.5+76*exp(-u*31)) + .43*air(u,117,48)
        strike = drive*env(u,.003,.28)+.36*air(u,1580,738)*env(u,.002,.044)
        resonant = .31*sin(tau*u*96.8)*env(u,.077,.68)
        mix(y, at, pan(level*(strike+resonant),side))
        mix(y, at+.4, pan(level*.18*strike,-side))
    render("wastes", y, .66, .45, True)


def crypt():
    t = clock(24)
    q = tau*t/24
    y = np.zeros((len(t),2))
    # Quantized partials preserve phase across the seam. The two vowel
    # spectra trade places across the nave over the full loop.
    for i, key in enumerate((-12, -5, 0, 3, 7)):
        side = (-1)**i
        f = note(key)
        phase = q*round(24*f) + .093*sin(121*q+i) + .66*sin(6*q + i*.61)
        o = np.zeros_like(t)
        a = np.zeros_like(t)
        for k in range(1, 15):
            harmonic = sin(k*phase + i*.63)
            o += harmonic*(.33*gaussian(k*f,367,95)+.125*gaussian(k*f,812,118)+.15/k)
            a += harmonic*(.21*gaussian(k*f,670,140)+.10*gaussian(k*f,1350,155)+.13/k)
        vowel = .5+.5*sin(2*q+1.91*i)
        breath = (.5+.5*sin((i%3+2)*q+1.7*i))**1.7
        y += pan((a*vowel+o*(1-vowel))*(.06+.56*breath),side*.59)
    y += pan(.24*sin(q*881+.25*sin(3*q))+.081*air(t,128,92))
    u = clock(8)
    for at, key, side, level in [(3.55,12,-.52,.58),(4.13,15,.1,.35),
                                 (12.85,7,.57,.46),(21.25,0,.31,.75)]:
        bell = np.zeros_like(u)
        for ratio, amp, decay in [(.5,.4,1.35),(1.,1.,1.64),(1.205,.37,1.13),
                                  (2.031,.33,.86),(2.746,.15,.54),(4.2,.08,.26)]:
            bell += amp*sin(tau*note(key)*ratio*u)*env(u,.005,decay)
        mix(y, at, pan(level*bell,side))
    u = clock(2.6)
    for at, side in [(1.2,.57),(8.01,-.62),(16.8,.18),(23.2,-.45)]:
        whisper = np.zeros_like(u)
        for off, f, length in [(0,734,.18),(.32,454,.12),(.61,613,.32)]:
            syllable = air(u,f,128)+.52*air(u,2260-f*.4,257)+.31*air(u,4560,1740)
            whisper += syllable*env(u-off,.056,length)
        mix(y,at,pan(.22*whisper,side-.32*sin(3*u)))
    render("crypt", y, 1.27, .92, True)


def route():
    t = clock(1.6)
    y = pan((.5*osc(83+122*exp(-t*39))+.41*air(t,1240,570))*env(t,.001,.059))
    y += pan(.32*osc(78+579*(1-exp(-t*5)))*env(t,.047,.14),.52*sin(t*7))
    for j, (at, k) in enumerate([(0.,0),(.083,7),(.176,12),(.29,19),(.43,24),(.585,31)]):
        u = clock(1.6-at)
        melody = glass(u,k,.21+j*.022)
        mix(y,at,pan(melody*(1.-j*.079),-.55+j*.21))
    for k in (-12,0,3,7):
        y += pan(.46*sin(t*tau*note(k))*env(t-.43,.054,.34),.21*sin(k))
    render("route", y, .302, .35)


if __name__ == "__main__":
    wastes()
    crypt()
    route()

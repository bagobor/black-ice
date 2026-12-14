"""Render alternate attack cues with blender -b --factory-startup -P art/nightmare_audio.py."""
from pathlib import Path
import runpy

import numpy as np
from numpy import exp, sin, tanh

kit = runpy.run_path(str(Path(__file__).with_name("pack_audio.py")))
clock, env, swell, air, osc, voice, write, tau = (
    kit[k] for k in ("clock", "env", "swell", "air", "osc", "voice", "write", "tau")
)


def rake():
    # The front pair plants first. The rear claws chatter against the deck.
    t = clock(.66)
    x = np.zeros_like(t)
    for i, at in enumerate((0, .037, .132, .171, .194, .258)):
        u = np.maximum(0, t-at)
        chip = osc((940-63*i)*(1+.78*exp(-138*u)))
        x += (.67*chip+.52*air(t, 3210, 1310))*env(t, at, .0005, .013)
        x += .68*osc(107+140*exp(-82*u))*env(t, at, .001, .029)
    rasp = .42*air(t, 1620, 677)+.19*air(t, 4910, 1670)
    f = 331+1780*t**2+69*air(t, 73, 39)
    rasp += .33*tanh(1.9*osc(f)+.5*osc(2.31*f))
    x += rasp*swell(t, .421, .117)*(.81+.26*osc(27+117*t))
    x += .79*voice(t, 68+144*t**2, .068)*swell(t, .477, .107)
    write("rake", x, .69, .15)


def twin():
    # Each eye lights on its own pitched tick. A shared motor winds up below.
    t = clock(.78)
    x = np.zeros_like(t)
    for at, pitch in ((.005, 1174.66), (.179, 1760.)):
        u = np.maximum(0, t-at)
        tone = osc(pitch*(1+.89*exp(-96*u)))
        click = .63*air(t, 3480, 1350)+.35*air(t, 6890, 1740)
        x += click*env(t, at, .0004, .009)
        x += (1.08*tone+.38*osc(pitch*.5+168*exp(-60*u)))*env(t, at, .0008, .042)
        x += .77*osc(125+429*exp(-55*u))*env(t, at, .001, .041)
    f = 76+332*t**2+5*sin(t*127)
    motor = tanh(1.51*osc(f)+.55*osc(f*2.993)+.47*osc(f*5.007))
    teeth = .49+.4*osc(12+55*t**2)
    x += (.71*motor+.34*air(t, 1690, 530))*teeth*swell(t, .59, .185)
    x += .3*osc(408+819*t**2)*swell(t, .67, .078)
    write("twin", x, .65, .19)


def implode():
    # Reverse the room as well as the voices. The detuned formants converge
    # before the floor mark closes, leaving a gap for the impact.
    t = clock(1.32)
    choir = np.zeros_like(t)
    for i, ratio in enumerate((.5, 1., 1.005, 1.5, 2.)):
        f = 293.66*ratio + (i-2)*61*t**1.7 + 2.1*sin(30*t+i)
        p = tau*np.cumsum(f)/kit["rate"] + i*.94
        vowel = np.zeros_like(t)
        for h in range(1, 10):
            color = .28/h+.48*swell(h*f, 583, 165)+.17*swell(h*f, 1350, 282)
            vowel += color*sin(h*p+.13*h*sin(t*5.7+i))
        choir += vowel*env(t, .074, .014, .51)
    for d, gain in ((.041, .74), (.093, .47), (.188, .32), (.276, .23)):
        n = round(d*kit["rate"])
        choir[n:] += gain*choir[:-n].copy()
    intake = (.32*air(t, 578, 278)+.18*air(t, 2210, 742))*env(t, .069, .035, .32)
    x = (.76*choir+intake)[::-1].copy()
    x += .46*osc(48+63*t**2)*swell(t, 1.13, .186)
    for at, f in ((0, 587.33), (.16, 622.25), (.299, 1174.66)):
        x += .39*sin(tau*f*t)*env(t, at, .003, .141)
    write("implode", x, .68, .12)


def wave():
    # The expanding edge excites a chain of inharmonic metal resonances.
    t = clock(1.55)
    f = 44+221*exp(-62*t)+38*exp(-7*t)
    boom = 1.46*osc(f)+.64*osc(2.008*f)+.53*osc(3.04*f)
    x = boom*env(t, 0, .002, .267)
    x += (1.29*air(t, 340, 192)+.83*air(t, 2970, 1480))*env(t, 0, .0005, .04)
    for at, gain in ((.086, .87), (.253, .57), (.473, .31), (.742, .19)):
        u = np.maximum(0, t-at)
        x += gain*(air(t, 192, 107)+.48*air(t, 2250, 957))*env(t, at, .017, .076)
        x += gain*osc(69+390*exp(-36*u))*env(t, at, .003, .12)
    for i, hz in enumerate((146.83, 293.66, 441.7, 758., 1281., 2183., 3407.)):
        pitch = hz*(.91+.13*exp(-2.8*t)+.003*sin(37*t+i))
        ring = osc(pitch)+.49*osc(1.007*pitch)
        x += .29*ring*env(t, .067+i*.019, .017, .67-.056*i)
    write("wave", x, .76, .27)


def land():
    t = clock(.31)
    mass = osc(71+226*exp(-71*t))+.46*osc(137+260*exp(-53*t))
    x = (mass+.63*air(t, 331, 180))*env(t, 0, .0009, .049)
    for at, hz in ((.013, 680), (.037, 1230), (.114, 1051)):
        u = np.maximum(0, t-at)
        click = .79*osc(hz*(1+.47*exp(-159*u)))+.55*air(t, 3280, 1580)
        x += click*env(t, at, .0004, .013)
    x += .35*air(t, 1338, 692)*env(t, .035, .016, .056)
    write("land", x, .64, .12)


if __name__ == "__main__":
    for cue in (rake, twin, implode, wave, land):
        cue()

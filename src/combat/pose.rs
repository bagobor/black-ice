//! Animate the exported pivots from combat time. Each pose starts from rest,
//! so pausing on a windup cannot advance the model or change its aim.
use super::hunt::{Attack, Brain, Phase};
use super::*;
use std::collections::HashMap;
use std::f32::consts::PI;

mod footing;
use footing::Leg;

fn ease(x: f32) -> f32 {
    let x = x.clamp(0., 1.);
    x * x * (3. - 2. * x)
}

fn rotation(x: f32, y: f32, z: f32) -> Quat {
    Quat::from_euler(EulerRot::XYZ, x, y, z)
}

#[derive(Default)]
struct Motion {
    open: f32,
    snap: f32,
    swing: f32,
}

fn motion(phase: Phase, u: f32) -> Motion {
    let (open, snap, swing) = match phase {
        Phase::Hunt => (0., 0., 0.),
        Phase::Windup => (ease(u), 0., 0.),
        Phase::Release => (1. - ease(u * 1.9), (u * PI).sin(), ease(u * 2.8)),
        Phase::Recover => (0., 0., 1. - ease(u)),
    };
    Motion { open, snap, swing }
}

// The first impulse peaks just after release. The second uses the same
// timing as the opposite eye or arm in the combat system.
fn recoil(phase: Phase, u: f32, side: f32, second: f32) -> f32 {
    if phase != Phase::Release {
        return 0.;
    }
    let offset = if side < 0. { 0. } else { second };
    let t = ((u - offset) / 0.41).clamp(0., 1.);
    (PI * t).sin() * (1. - t)
}

struct Pose<'a> {
    brain: &'a Brain,
    action: Motion,
    body: Quat,
    hit: Vec3,
    time: f32,
    scan: f32,
    pulse: f32,
    shield: f32,
    alt: f32,
    blink: f32,
}

impl<'a> Pose<'a> {
    fn new(b: &'a Brain, root: &Transform, kind: Kind, clock: f32, g: &Game) -> Self {
        let title = g.mode == Mode::Title;
        let mut m = motion(b.phase, b.progress());
        if b.attack == Attack::Slam {
            (m.open, m.swing) = hunt::slam_motion(b.phase, b.progress());
        }
        // A cancelled attack never reached release. Keep the follow-through
        // suppressed even after the shorter flinch has faded.
        if b.phase == Phase::Recover && b.cancelled {
            m.swing = 0.;
        }
        let pulse = (clock * 3.7).sin();
        let breath = (clock * 1.57).sin();
        if title {
            m.open = 0.035 + 0.19 * ease(0.5 + 0.5 * breath);
        } else if kind == Warden && g.mode == Mode::Film(SceneId::Warden) {
            m.open = (g.film_time * PI / 5.).sin().max(0.);
        }

        let shield = if g.shield && kind == Warden { 1. } else { 0. };
        let alt = if b.variant { 1. } else { 0. };
        let scan = if title { 0.34 } else { b.search }
            * (0.39 * (clock * 2.17).sin() + 0.11 * (clock * 4.91).sin());
        let hit = root.rotation.inverse() * b.impact;
        let travel = (root.rotation.inverse() * b.velocity).clamp_length_max(5.);
        let pitch = match kind {
            Hound => 0.19 * b.landing + 0.048 * (b.stride * 2.).sin() * b.moving,
            Oracle => -0.21 * alt * m.open,
            Warden => -0.11 * m.open + 0.19 * m.swing + 0.13 * shield,
            Sentinel => 0.042 * breath + 0.07 * m.open - 0.13 * m.snap,
        };
        let bank = -0.035 * travel.x - 0.21 * b.evasion + 0.026 * pulse;
        let yaw = 0.026 * travel.x + 0.14 * hit.x + if kind == Sentinel { scan } else { 0. };
        let body = rotation(
            pitch + 0.18 * hit.z - 0.19 * hit.y - 0.22 * b.interrupted,
            yaw,
            bank - 0.29 * hit.x,
        );
        let blink = 1. - ease(((clock + 0.1).rem_euclid(4.7) - 2.35).abs() / 0.108);
        Self {
            brain: b,
            action: m,
            body,
            hit,
            time: clock,
            scan,
            pulse,
            shield,
            alt,
            blink,
        }
    }

    fn apply(&self, kind: Kind, part: &str, s: f32, i: f32, t: &mut Transform) {
        let b = self.brain;
        let Motion { open, snap, swing } = self.action;
        let h = self.hit;
        let a = self.alt;
        let mut scale = Vec3::ONE;
        let r = match part {
            "Body" | "Skull" => self.body,
            "Head" => {
                let sniff = if kind == Hound {
                    0.073 * (self.time * 7.3).sin() + 0.25 * open - 0.32 * snap
                } else {
                    0.18 * self.shield - 0.13 * open
                };
                rotation(
                    sniff + 0.15 * b.landing + 0.18 * h.z,
                    self.scan - 0.3 * h.x,
                    0.045 * self.pulse + 0.24 * h.x - 0.18 * a * open,
                )
            }
            "Jaw" => rotation(
                0.28 * open - 0.09 * snap,
                -s * (open * 0.15 + 0.08 * h.z),
                s * ((0.57 - 0.2 * a) * open - 0.07 * snap + 0.028 * self.pulse) - h.x * 0.24,
            ),
            "Brow" => rotation(
                0.096 * snap,
                0.,
                -s * (0.23 * open - 0.09 * b.interrupted - 0.1 * self.blink),
            ),
            "Horn" => rotation(
                -0.23 * open,
                0.,
                -s * (0.3 * open - 0.084 * swing + 0.034 * self.pulse),
            ),
            "Vane" => {
                let flare = (0.44 + 0.31 * a) * open + 0.28 * b.evasion * s;
                rotation(
                    0.15 * self.pulse,
                    -s * (flare + 0.095 * (self.time * 3.7 - i).sin()),
                    s * (1. - i) * (0.3 * open - 0.17 * swing),
                )
            }
            "Eye" => {
                let kick = recoil(b.phase, b.progress(), s, 0.56) * a;
                let wink =
                    self.blink * (1. - open) * if b.phase == Phase::Hunt { 0.86 } else { 0. };
                scale = vec3(
                    1. + 0.13 * open + 0.38 * kick,
                    (1. + open * (0.55 + 0.89 * a) + 0.75 * kick - 0.28 * snap) * (1. - wink),
                    1. + kick,
                );
                rotation(0., 0., s * 0.11 * open)
            }
            "Reticle" => Quat::from_rotation_z(self.time * 0.47 + b.spin * 0.82 + 1.2 * open),
            "Mouth" | "Throat" => {
                let flare = if kind == Hound { 0.42 } else { 1.53 - 1.22 * a };
                scale = Vec3::splat(1. + open * flare + 0.051 * self.pulse - 0.36 * snap);
                Quat::IDENTITY
            }
            "Fang" => rotation(
                0.25 * open - 0.21 * snap,
                s * (0.32 * open - 0.14 * snap),
                s * ((0.68 + 0.22 * a) * open - 0.21 * snap
                    + 0.085 * b.landing
                    + 0.035 * self.pulse),
            ),
            "Tail" if kind == Hound => {
                let wave = (self.time * 4.2 + b.stride * 0.39 - i * 0.79).sin();
                rotation(
                    0.087 * wave + 0.17 * open - 0.18 * snap,
                    0.116 * wave - 0.36 * b.bank + 0.063 * a * snap,
                    0.,
                )
            }
            "Crown" => {
                scale = Vec3::splat(1. + (0.21 + a * 0.19) * open - 0.12 * snap);
                rotation(
                    0.22 * (self.time * 2.).sin() + 0.44 * a * open,
                    0.24 * open,
                    b.spin,
                )
            }
            "Iris" => {
                scale = vec3(
                    1. - 0.67 * open + 0.56 * snap,
                    1. + 0.11 * open - 0.32 * a * open,
                    1. + 0.14 * open,
                );
                rotation(
                    -0.15 * h.z,
                    self.scan - 0.22 * h.x + 0.12 * b.evasion,
                    0.19 * self.pulse + PI * 0.5 * open,
                )
            }
            "Petal" => {
                let theta = i * TAU / 8.;
                let hinge = vec3(-theta.sin(), theta.cos(), 0.);
                let ripple = 0.06 * (self.time * 4.8 - theta).sin();
                let spread = open * (0.83 - 1.35 * a) + 0.43 * snap + 0.15 * b.interrupted;
                Quat::from_axis_angle(hinge, spread + ripple)
                    * Quat::from_rotation_z(0.53 * open - 0.22 * snap)
            }
            "Tendril" | "Coil" | "Tip" | "Tail" | "Barb" => {
                let lag = match part {
                    "Barb" | "Coil" => 1.,
                    "Tip" => 2.,
                    _ => 0.,
                };
                let wave = (self.time * 3.11 + i * 1.43 + s - lag * 1.13).sin();
                let fold = if lag == 0. { 0.39 } else { -0.14 };
                rotation(
                    0.21 * wave - fold * open + 0.32 * snap - 0.27 * b.interrupted,
                    0.136 * self.pulse,
                    s * (fold * (0.69 + 0.76 * i) * open + 0.135 * wave + 0.11 * snap)
                        + 0.39 * b.bank
                        + 0.15 * b.evasion,
                )
            }
            "Halo" => rotation(
                0.26 * open - 0.24 * self.shield,
                0.,
                -b.spin * 0.61 - self.time * 0.25,
            ),
            "Core" => {
                scale = Vec3::splat(
                    1. + 0.34 * open + 0.044 * self.pulse - 0.15 * snap - 0.27 * self.shield,
                );
                Quat::from_rotation_z(b.spin * 0.45 + open * 0.46)
            }
            "Arm" | "Elbow" | "Hand" | "Claw" => {
                let slam = b.attack == Attack::Slam;
                let kick = if slam {
                    snap
                } else {
                    recoil(b.phase, b.progress(), s, 0.27 / 0.46)
                };
                let lift = if slam { 2.53 - 0.58 * a } else { 1.12 };
                let thrust = if slam { 0.32 } else { 1.19 };
                let fold = self.shield;
                match part {
                    "Arm" => rotation(
                        -lift * open - thrust * swing + 0.4 * kick - 0.83 * fold,
                        s * (0.12 * open - 0.23 * swing - 0.58 * fold),
                        s * (0.13 + (0.5 + 0.48 * a) * open + 0.053 * self.pulse - 0.71 * fold),
                    ),
                    "Elbow" => rotation(
                        -0.3 * open - 0.36 * fold + 0.31 * kick,
                        s * (0.15 * swing - 0.59 * fold),
                        0.,
                    ),
                    "Hand" => rotation(
                        0.16 + 0.29 * open - 0.32 * kick,
                        0.,
                        s * (0.3 * open - 0.16 * swing),
                    ),
                    _ => rotation(
                        0.37 + 0.1 * (self.time * 3.1 + i).sin()
                            + if slam {
                                0.81 * open - 0.31 * swing
                            } else {
                                -0.57 * open + 0.36 * kick
                            },
                        s * (1.5 - i) * 0.15 * open,
                        0.,
                    ),
                }
            }
            "Wing" => rotation(
                0.092 * self.pulse,
                s * (0.23 + 0.41 * open - 0.79 * swing - 0.63 * self.shield),
                s * (0.088 * self.pulse + 0.46 * open - 0.47 * swing + 0.17 * self.shield),
            ),
            "Blade" => {
                let ripple = (self.time * 3.2 - i * 0.46).sin();
                let fan = (i - 3.5) * 0.081;
                rotation(
                    0.075 * ripple + s * 0.41 * b.bank,
                    s * (0.21 * snap - 0.09 * swing),
                    s * (0.036 * ripple
                        + fan * ((1. + a * 0.48) * open - 0.5 * swing - 0.33 * self.shield)),
                )
            }
            _ => return,
        };
        t.rotation = r;
        t.scale = scale;
    }
}

// Numbered joints use a single decimal index. Read the side only at the
// end of the stem, so the L in "LegR0" never changes its handedness.
fn split(name: &str) -> (&str, usize, f32) {
    let (base, i) = match name.as_bytes().last() {
        Some(c) if c.is_ascii_digit() => (&name[..name.len() - 1], (c - b'0') as usize),
        _ => (name, 0),
    };
    match base.strip_suffix('L') {
        Some(left) => (left, i, -1.),
        None => (base.strip_suffix('R').unwrap_or(base), i, 1.),
    }
}

type Actors = Or<(With<Enemy>, With<Idol>)>;
type Joints = (Without<Enemy>, Without<Idol>);

pub(crate) fn animate(
    g: Res<Game>,
    time: Res<Time>,
    actors: Query<(Entity, &Transform, Option<&Enemy>), Actors>,
    children: Query<&Children>,
    mut joints: Query<(&Name, &mut Transform), Joints>,
    mut feet: Local<HashMap<Entity, [Leg; 8]>>,
) {
    let title = g.mode == Mode::Title;
    let intro = g.mode == Mode::Film(SceneId::Warden);
    if !g.running() && !intro && !title {
        return;
    }
    feet.retain(|id, _| actors.contains(*id));
    let idle = Brain::new(0);
    for (entity, root, foe) in &actors {
        if title != foe.is_none() {
            continue;
        }
        let (b, kind, clock) = match foe {
            Some(f) => (
                &f.brain,
                f.kind,
                if intro {
                    g.film_time
                } else {
                    g.clock + f.phase
                },
            ),
            None => (&idle, Sentinel, time.elapsed_secs()),
        };
        let pose = Pose::new(b, root, kind, clock, &g);
        let mut legs = (kind == Hound).then(|| feet.entry(entity).or_default());
        for child in children.iter_descendants(entity) {
            let Ok((name, mut t)) = joints.get_mut(child) else {
                continue;
            };
            let (part, index, side) = split(name.as_str());
            let link = match part {
                "Leg" => Some(0),
                "Knee" => Some(1),
                "Foot" => Some(2),
                _ => None,
            };
            if let (Some(chain), Some(link)) = (&mut legs, link) {
                if index < 4 {
                    chain[index + if side > 0. { 4 } else { 0 }].bind(link, child, t.translation);
                }
                continue;
            }
            pose.apply(kind, part, side, index as f32, &mut t);
        }
        if let Some(legs) = legs {
            for (index, leg) in legs.iter_mut().enumerate() {
                if let Some(parts) = leg.solve(index, root, pose.body, b) {
                    for (actor, rot) in parts {
                        if let Ok((_, mut t)) = joints.get_mut(actor) {
                            t.rotation = rot;
                        }
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn windup_flows_into_release_and_settles() {
        assert_eq!(
            motion(Phase::Windup, 1.).open,
            motion(Phase::Release, 0.).open
        );
        assert_eq!(
            motion(Phase::Release, 1.).swing,
            motion(Phase::Recover, 0.).swing
        );
        assert_eq!(motion(Phase::Recover, 1.).swing, 0.);
    }
    #[test]
    fn indices_and_side_come_from_the_suffix() {
        assert_eq!(split("LegR2"), ("Leg", 2, 1.));
        assert_eq!(split("BladeL7"), ("Blade", 7, -1.));
        assert_eq!(split("Crown"), ("Crown", 0, 1.));
    }
    #[test]
    fn cancelling_a_windup_suppresses_follow_through_after_the_flinch() {
        let mut b = Brain::new(0);
        b.phase = Phase::Recover;
        b.cancelled = true;
        for interrupted in [1., 0.3, 0.] {
            b.interrupted = interrupted;
            let pose = Pose::new(&b, &Transform::IDENTITY, Sentinel, 0., &Game::default());
            assert_eq!(pose.action.swing, 0.);
        }
        b.cancelled = false;
        let pose = Pose::new(&b, &Transform::IDENTITY, Sentinel, 0., &Game::default());
        assert_eq!(pose.action.swing, 1.);
    }
    #[test]
    fn eye_and_arm_impulses_follow_their_own_release() {
        for second in [0.56, 0.27 / 0.46] {
            assert!(recoil(Phase::Release, 0.14, -1., second) > 0.5);
            assert_eq!(recoil(Phase::Release, 0.14, 1., second), 0.);
            assert_eq!(recoil(Phase::Release, 0.7, -1., second), 0.);
            assert!(recoil(Phase::Release, 0.7, 1., second) > 0.5);
            assert_eq!(recoil(Phase::Recover, 0.14, -1., second), 0.);
        }
    }
}

//! Blender exports the articulated pieces at their joint origins. Drive them
//! from combat time so a paused game also holds the exact attack pose.
use super::hunt::{Attack, Phase};
use super::*;
use std::f32::consts::PI;

fn ease(x: f32) -> f32 {
    let x = x.clamp(0., 1.);
    x * x * (3. - 2. * x)
}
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
fn rotation(x: f32, y: f32, z: f32) -> Quat {
    Quat::from_euler(EulerRot::XYZ, x, y, z)
}

pub(crate) fn animate(
    g: Res<Game>,
    actors: Query<(Entity, &Enemy)>,
    children: Query<&Children>,
    mut joints: Query<(&Name, &mut Transform)>,
) {
    let intro = g.mode == Mode::Film(SceneId::Warden);
    if !g.running() && !intro {
        return;
    }
    for (entity, foe) in &actors {
        let b = &foe.brain;
        let Motion {
            mut open,
            snap,
            mut swing,
        } = motion(b.phase, b.progress());
        let time = if intro { g.film_time } else { g.clock };
        let pulse = (time * 3.7 + foe.phase).sin();
        if b.attack == Attack::Slam {
            (open, swing) = hunt::slam_motion(b.phase, b.progress());
        }
        if intro && foe.kind == Warden {
            open = (time * PI / 5.).sin().max(0.);
        }
        for child in children.iter_descendants(entity) {
            let Ok((name, mut t)) = joints.get_mut(child) else {
                continue;
            };
            let name = name.as_str();
            let side = if name.contains('L') { -1. } else { 1. };
            let index = name
                .as_bytes()
                .last()
                .and_then(|c| c.is_ascii_digit().then(|| (c - b'0') as f32))
                .unwrap_or(0.);
            let mut scale = Vec3::ONE;
            let r = match name {
                "JawL" | "JawR" => rotation(
                    0.24 * open,
                    -side * open * 0.1,
                    side * (0.5 * open - 0.06 * snap + 0.016 * pulse),
                ),
                "HornL" | "HornR" => {
                    rotation(-0.19 * open, 0., -side * (0.25 * open - 0.074 * swing))
                }
                "EyeL" | "EyeR" => {
                    scale = vec3(1. + 0.13 * open, 1. + open * 0.55 - 0.28 * snap, 1.);
                    Quat::IDENTITY
                }
                "Mouth" | "Throat" => {
                    scale = Vec3::splat(
                        1. + open * if foe.kind == Hound { 0.42 } else { 1.53 } + 0.04 * pulse
                            - 0.37 * snap,
                    );
                    Quat::IDENTITY
                }
                "FangL" | "FangR" => rotation(
                    0.25 * open,
                    side * (0.32 * open - 0.14 * snap),
                    side * (0.64 * open - 0.14 * snap),
                ),
                n if n.starts_with("Leg") => {
                    // Alternating leg groups lift on the return stroke and fold for the leap.
                    let gait = b.stride + PI * index + if side < 0. { PI } else { 0. };
                    let weight = b.moving * (1. - open) * (1. - snap);
                    let fore = 1. - index / 1.5;
                    rotation(
                        -fore * snap * 0.37,
                        side * (gait.sin() * weight * 0.31 - fore * (0.28 * open + 0.65 * snap)),
                        side * (gait.cos().max(0.) * weight * 0.35 + 0.38 * open + 0.66 * snap
                            - 0.06 * swing),
                    )
                }
                "Crown" => {
                    scale = Vec3::splat(1. + 0.21 * open - 0.095 * snap);
                    rotation(0.22 * (time * 2.).sin(), 0.24 * open, b.spin)
                }
                "Iris" => {
                    scale = vec3(
                        1. - 0.63 * open + 0.55 * snap,
                        1. + 0.1 * open,
                        1. + 0.14 * open,
                    );
                    Quat::from_rotation_z(0.22 * pulse + PI * 0.5 * open)
                }
                n if n.starts_with("Tendril") || n.starts_with("Tail") => {
                    let wave = (time * 3. + index * 1.43 + side).sin();
                    rotation(
                        0.22 * wave - 0.38 * open + 0.66 * snap,
                        0.12 * pulse,
                        side * ((0.27 + index * 0.24) * open + 0.16 * wave + 0.21 * snap),
                    )
                }
                "Halo" => rotation(0.22 * open, 0., -b.spin * 0.61 - time * 0.25),
                "Core" => {
                    scale = Vec3::splat(1. + 0.31 * open + 0.04 * pulse - 0.15 * snap);
                    Quat::from_rotation_z(b.spin * 0.45 + open * 0.46)
                }
                "ArmL" | "ArmR" => {
                    let slam = b.attack == Attack::Slam;
                    let lift = if slam { 2.59 } else { 1.16 };
                    let thrust = if slam { 0.28 } else { 1.24 };
                    let recoil = if side > 0. {
                        1. - b.progress()
                    } else {
                        b.progress()
                    };
                    rotation(
                        -lift * open - thrust * swing
                            + snap * if slam { 0.52 } else { 0.35 * recoil },
                        side * (0.12 * open - 0.23 * swing),
                        side * (0.14 + 0.53 * open + 0.045 * pulse),
                    )
                }
                "WingL" | "WingR" => rotation(
                    0.09 * pulse,
                    side * (0.25 + 0.4 * open - 0.78 * swing),
                    side * (0.08 * pulse + 0.46 * open - 0.47 * swing),
                ),
                _ => continue,
            };
            t.rotation = r;
            t.scale = scale;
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
}

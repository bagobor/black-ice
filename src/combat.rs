pub(crate) mod hunt;
mod pose;
mod squad;
use super::*;
pub(crate) use pose::animate;
use std::f32::consts::TAU;
pub const WARDEN_HP: i32 = 88;
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Sentinel,
    Hound,
    Oracle,
    Warden,
}
use Kind::*;
impl Kind {
    fn height(self) -> f32 {
        match self {
            Hound => 0.93,
            Oracle => 2.36,
            Sentinel => 1.8,
            Warden => 3.28,
        }
    }
    fn radius(self) -> f32 {
        match self {
            Hound => 0.84,
            Oracle => 1.06,
            Sentinel => 0.97,
            Warden => 1.95,
        }
    }
}
#[derive(Component)]
pub struct Enemy {
    pub kind: Kind,
    pub hp: i32,
    brain: hunt::Brain,
    phase: f32,
    stun: f32,
    pop: Option<f32>,
}
impl Enemy {
    pub fn winding_up(&self) -> bool {
        self.brain.phase == hunt::Phase::Windup
    }
    pub fn warning(&self, player: Vec3) -> Option<&'static str> {
        self.brain.warning(player)
    }
    pub fn special(&self) -> bool {
        self.brain.variant
    }
}

#[derive(Resource)]
pub struct Cast([Handle<WorldAsset>; 4]);
impl Cast {
    pub fn load(a: &AssetServer) -> Self {
        Self(["ice.glb", "hound.glb", "oracle.glb", "warden.glb"].map(|file| model(a, file).0))
    }
}
pub fn spawn(c: &mut Commands, cast: &Cast, kind: Kind, p: Vec3, i: usize) {
    let hp = match kind {
        Sentinel => 7,
        Hound => 5,
        Oracle => 10,
        Warden => WARDEN_HP,
    };
    c.spawn((
        Enemy {
            kind,
            hp,
            brain: hunt::Brain::new(i),
            phase: 3.71 * i as f32,
            stun: 0.,
            pop: None,
        },
        WorldAssetRoot(cast.0[kind as usize].clone()),
        Transform::from_translation(p.with_y(ops::stairs(p) + kind.height())),
    ));
}
#[derive(Component, Default)]
pub struct Spark {
    life: f32,
    vel: Vec3,
    gravity: f32,
    growth: f32,
    bolt: i32,
}
pub(crate) fn hurt(g: &mut Game, c: &mut Commands, a: &AssetServer, damage: i32) {
    if g.hurt <= 0. && g.dash_left <= 0. {
        g.hp = (g.hp - damage).max(0);
        g.hurt = 0.53;
        sound(c, a, "hurt.ogg");
        if g.hp == 0 {
            g.mode = Mode::Dead;
        }
    }
}

impl Fx {
    pub fn overload(&self, c: &mut Commands) {
        let p = ops::REGULATOR + Vec3::Y * 0.4;
        self.spray(c, p, 1, 52);
        self.halo(c, p, Vec3::Y, 1, 14.);
        self.halo(c, p, Vec3::Z, 0, 7.);
        self.flash(c, p + Vec3::Z, 1, 18000.);
    }
    fn tint(&self, w: usize) -> &Handle<StandardMaterial> {
        match w {
            0 => &self.cold,
            1 => &self.amber,
            2 => &self.violet,
            3 => &self.hot,
            _ => &self.white,
        }
    }
    fn particle(&self, c: &mut Commands, t: Transform, w: usize, s: Spark) {
        c.spawn((
            Mesh3d(self.cube.clone()),
            MeshMaterial3d(self.tint(w).clone()),
            t,
            s,
        ));
    }
    fn beam(&self, c: &mut Commands, p: Vec3, q: Vec3, w: usize, width: f32) {
        let len = p.distance(q);
        if len < 0.001 {
            return;
        }
        self.particle(
            c,
            Transform::from_translation((p + q) * 0.5)
                .looking_at(q, Vec3::Y)
                .with_scale(vec3(width, width, len)),
            w,
            Spark {
                life: if w == 2 { 0.116 } else { 0.07 },
                ..default()
            },
        );
    }
    fn flash(&self, c: &mut Commands, p: Vec3, w: usize, power: f32) {
        let color = [
            Color::srgb(0.08, 0.87, 1.),
            Color::srgb(1., 0.32, 0.05),
            Color::srgb(0.72, 0.14, 1.),
            Color::srgb(1., 0.03, 0.08),
            Color::WHITE,
        ][w];
        c.spawn((
            PointLight {
                color,
                intensity: power,
                range: 5.4,
                ..default()
            },
            Transform::from_translation(p),
            Spark {
                life: 0.094,
                ..default()
            },
        ));
    }
    fn halo(&self, c: &mut Commands, p: Vec3, normal: Vec3, w: usize, growth: f32) {
        c.spawn((
            Mesh3d(self.ring.clone()),
            MeshMaterial3d(self.tint(w).clone()),
            Transform::from_translation(p)
                .with_rotation(Quat::from_rotation_arc(Vec3::Y, normal))
                .with_scale(Vec3::splat(0.12)),
            Spark {
                life: 0.205,
                growth,
                ..default()
            },
        ));
    }
    fn spray(&self, c: &mut Commands, p: Vec3, w: usize, count: usize) {
        for i in 0..count {
            let f = i as f32;
            let d = vec3(
                (2.4 * f).cos(),
                (4.73 * f + 0.7).sin() + 0.26,
                (2.4 * f).sin(),
            )
            .normalize();
            let size = if count > 25 { 0.074 } else { 0.034 };
            self.particle(
                c,
                Transform::from_translation(p)
                    .looking_to(d, Vec3::Y)
                    .with_scale(vec3(size, size, size * (1.2 + f % 6.))),
                if i % 4 == 0 {
                    4
                } else if i % 3 == 0 {
                    3
                } else {
                    w
                },
                Spark {
                    life: if count > 25 { 0.45 } else { 0.17 } + 0.029 * (f % 7.),
                    vel: d * (2.5 + f % 9.),
                    gravity: 16.,
                    ..default()
                },
            );
        }
    }
}
fn pop_scale(age: f32) -> Vec3 {
    let u = (age / 0.2).clamp(0., 1.);
    let swell = (u * std::f32::consts::PI).sin();
    let snap = (1. - u).powi(3);
    vec3(
        1. - 0.64 * snap + 0.135 * swell,
        1. - 0.36 * snap + 0.06 * swell,
        1. - 0.44 * snap,
    )
}
fn strike(kind: Kind, v: Vec3, dir: Vec3, weapon: usize, melee: bool) -> i32 {
    if melee {
        return if v.length() < 3.8 && v.normalize_or_zero().dot(dir) > 0.32 {
            if kind == Warden { 9 } else { 15 }
        } else {
            0
        };
    }
    let depth = v.dot(dir);
    let miss = (v - dir * depth).length();
    let radius = kind.radius();
    if depth <= 0. {
        return 0;
    }
    match weapon {
        0 if ray(Vec3::ZERO, dir, v * (0.97 / radius)).is_some() => 2,
        1 if depth < 14. && miss < radius + depth * 0.225 => {
            if depth < 6. {
                10
            } else if depth < 10. {
                6
            } else {
                3
            }
        }
        2 if miss < radius + 0.1 => 9,
        _ => 0,
    }
}

#[allow(clippy::too_many_arguments)]
pub fn fight(
    mut c: Commands,
    mut g: ResMut<Game>,
    a: Res<AssetServer>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    fx: Res<Fx>,
    cam: Single<&Transform, With<Camera3d>>,
    mut enemies: Query<(Entity, &mut Enemy, &mut Transform), Without<Camera3d>>,
    projectiles: Query<(Entity, &Spark)>,
) {
    if !g.running() {
        return;
    }
    let origin = cam.translation;
    let dir = *cam.forward();
    let melee = keys.just_pressed(KeyCode::KeyE) && g.blade <= 0.;
    let w = g.weapon;
    let shoot = mouse.pressed(MouseButton::Left) && g.cool[w] <= 0. && g.swapped <= 0.12;
    if w == 2 && g.arc == 0 && g.kick <= 0. && !melee {
        g.weapon = 0;
        g.swapped = 0.18;
        g.notify("PULSE    /    Collect cyan charges to refill Arc", 1.7);
        sound(&mut c, &a, "switch.ogg");
        return;
    }
    if shoot || melee || g.field.pending != 0 {
        let mut hits = Vec::new();
        for (e, foe, t) in &enemies {
            if !shoot && !melee {
                break;
            }
            let v = t.translation - origin;
            let damage = strike(foe.kind, v, dir, w, melee);
            if damage > 0 && level::visible(origin, t.translation, g.access()) {
                hits.push((e, v.length(), damage));
            }
        }
        hits.sort_by(|a, b| a.1.total_cmp(&b.1));
        if melee || w == 0 {
            hits.truncate(1);
        }
        let mut struck = 0u128;
        if melee {
            if let Some((i, d)) = objects::trace(&g, origin, dir, 3.8)
                && hits.first().is_none_or(|h| d < h.1)
            {
                struck |= 1 << i;
                hits.clear();
            }
            g.blade = 0.42;
            sound(
                &mut c,
                &a,
                if hits.is_empty() {
                    "dash.ogg"
                } else {
                    "shatter.ogg"
                },
            );
        } else if shoot {
            g.cool[w] = [0.13, 0.73, 0.86][w];
            if w == 2 {
                g.arc -= 1;
            }
            g.noise = Some((g.clock, origin));
            g.kick = [0.42, 1., 0.78][w];
            sound(&mut c, &a, ["shot.ogg", "nova.ogg", "arc.ogg"][w]);
            let start = origin + cam.rotation * vec3(0.17, -0.17, -0.87);
            fx.flash(&mut c, start, w, [3800., 10500., 7800.][w]);
            let range = match w {
                0 => hits.first().map_or(52., |h| h.1),
                1 => 14.,
                _ => 72.,
            };
            for i in 0..if w == 1 { 10 } else { 1 } {
                let angle = i as f32 * TAU / 9.;
                let d = if i == 0 {
                    dir
                } else {
                    (dir + cam.rotation * vec3(angle.cos(), angle.sin(), 0.) * 0.207).normalize()
                };
                let dist = level::trace(origin, d, range, g.access());
                let end = origin + d * dist;
                if dist < range
                    && let Some(index) = objects::overlap(end + d * 0.052, 0., g.field.intact)
                {
                    struck |= 1 << index;
                    if w == 0 {
                        hits.clear();
                    }
                }
                fx.beam(&mut c, start, end, w, [0.025, 0.022, 0.082][w]);
                if w == 2 {
                    let mut prev = start;
                    for j in 1..=16 {
                        let t = j as f32 / 16.;
                        let next = start.lerp(end, t)
                            + cam.rotation * vec3((t * 68.).cos(), (t * 49.).sin(), 0.) * 0.135;
                        fx.beam(&mut c, prev, next, 4, 0.025);
                        prev = next;
                    }
                }
                if dist < range && i == 0 {
                    fx.spray(&mut c, end - d * 0.13, w, 8);
                    if struck == 0 && hits.is_empty() {
                        soundscape::play(&mut c, &a, &g, end - d * 0.13, "ricochet.ogg");
                    }
                }
            }
        }
        while struck != 0 {
            let i = struck.trailing_zeros() as usize;
            struck &= struck - 1;
            g.field.hit(i, if melee { 8 } else { [2, 6, 9][w] });
            g.hit = 0.12;
            if g.field.pending & (1 << i) == 0 {
                fx.spray(&mut c, objects::MAP[i].center() - dir * 0.66, w, 10);
                sound(&mut c, &a, "hit.ogg");
            }
        }
        let doors = g.access();
        let broken = g.field.resolve(doors);
        let direct = hits.len();
        for obj in broken {
            let center = obj.center();
            if !obj.flux {
                soundscape::play(&mut c, &a, &g, center, "break.ogg");
                fx.spray(&mut c, center, 0, 41);
                fx.halo(&mut c, center, Vec3::Y, 0, 5.8);
                rewards::drop_charge(&mut c, center);
                continue;
            }
            soundscape::play(&mut c, &a, &g, center, "rupture.ogg");
            fx.flash(&mut c, center + Vec3::Y * 0.8, 1, 98000.);
            fx.spray(&mut c, center, 1, 68);
            fx.halo(&mut c, obj.base + 0.18 * Vec3::Y, Vec3::Y, 1, 23.);
            fx.halo(&mut c, center, Vec3::Z, 3, 9.);
            for i in 0..24 {
                let f = i as f32;
                let vel = vec3((f * 2.4).sin(), 0.1 + 0.14 * (f % 5.), (f * 2.4).cos());
                fx.particle(
                    &mut c,
                    Transform::from_translation(center)
                        .with_scale(Vec3::splat(0.23 + 0.04 * (f % 4.))),
                    if i % 4 == 0 { 3 } else { 1 },
                    Spark {
                        life: 0.18 + 0.026 * (f % 6.),
                        vel: vel * (4. + f % 8.),
                        gravity: 12.,
                        ..default()
                    },
                );
            }
            if obj.reaches(g.pos, 4.95, doors) {
                hurt(&mut g, &mut c, &a, 22);
            }
            for (e, _, t) in &enemies {
                let distance = center.distance(t.translation);
                if obj.reaches(t.translation, 5.65, doors) {
                    hits.push((e, distance, if distance < 3.8 { 14 } else { 7 }));
                }
            }
        }
        let mut warden_down = false;
        let mut kill = false;
        let mut kill_point = origin;
        let mut hit = false;
        for (idx, (e, _, damage)) in hits.into_iter().enumerate() {
            let (_, mut foe, mut t) = enemies.get_mut(e).unwrap();
            if foe.hp <= 0 {
                continue;
            }
            let melee = melee && idx < direct;
            if foe.kind == Warden && g.shield {
                fx.halo(&mut c, t.translation - dir * 1.8, -dir, 0, 6.);
                continue;
            }
            let interrupted =
                idx < direct && w == 0 && !melee && foe.kind != Warden && foe.brain.interrupt();
            if interrupted {
                g.dash = 0.;
                g.notify("INTERRUPT    /    Dash ready", 1.15);
                soundscape::play(&mut c, &a, &g, t.translation, "parry.ogg");
            }
            let damage = if g.boost > 0. {
                damage + ((damage + 1) / 2)
            } else {
                damage
            };
            foe.hp -= damage;
            if foe.kind == Warden {
                if g.encounters & 16 != 0 && g.encounters & 32 == 0 && foe.hp <= WARDEN_HP / 2 {
                    foe.hp = WARDEN_HP / 2;
                    g.shield = true;
                    g.encounters |= 32;
                    g.dash = 0.;
                    g.notice_time = 0.;
                    g.relay_ready = relay::PADS
                        .iter()
                        .all(|p| p.xz().distance(g.pos.xz()) >= 1.8);
                    sound(&mut c, &a, "gate.ogg");
                }
                g.boss_hp = foe.hp.max(0);
            }
            hit = true;
            g.hit = 0.145;
            let dead = foe.hp <= 0;
            let normal = (origin - t.translation).normalize_or_zero();
            let impact = t.translation + normal * 0.57;
            fx.spray(&mut c, impact, w, if dead { 22 } else { 14 });
            fx.flash(
                &mut c,
                impact + normal * 0.58,
                if dead { 3 } else { 4 },
                if dead { 33000. } else { 12300. },
            );
            fx.halo(
                &mut c,
                impact,
                normal,
                if dead { 3 } else { w },
                if dead { 8.6 } else { 2.6 },
            );
            if dead {
                kill = true;
                kill_point = t.translation;
                g.slain = 0.19;
                g.kills += 1;
                if melee {
                    g.hp = (g.hp + 25).min(100);
                    g.dash = 0.;
                    g.arc = (g.arc + 1).min(3);
                    g.notify("SHATTER    /    +25 health   +1 Arc   Dash ready", 1.3);
                } else if foe.kind != Warden {
                    rewards::drop_charge(&mut c, t.translation);
                    if !g.warned {
                        g.warned = true;
                        g.notify("Collect cyan charges for health, dash and Arc", 3.);
                    }
                }
                if foe.kind == Warden {
                    warden_down = true;
                    sound(&mut c, &a, "gate.ogg");
                    fx.halo(&mut c, impact, Vec3::Y, 4, 30.);
                }
                c.entity(e).remove::<Enemy>().insert((
                    fracture::Remains,
                    fracture::Falling::new(foe.kind, *t, -normal),
                ));
            } else {
                foe.brain.react(-normal, damage, interrupted);
                foe.stun = if interrupted { 0.27 } else { 0.11 };
                if foe.kind != Warden && !foe.brain.leaping() {
                    let y = t.translation.y;
                    t.translation = level::slide(
                        t.translation,
                        dir.with_y(0.) * [0.15, 0.74, 0.44][w],
                        0.85,
                        g.access(),
                    )
                    .with_y(y);
                }
            }
        }
        if warden_down {
            // Resolve the victory after all hits, including a simultaneous
            // lethal blast. Keep the player in place while the guards dissolve.
            g.secure_core();
            for (id, guard, pose) in &enemies {
                if guard.hp > 0 && pose.translation.z < level::GATE {
                    c.entity(id).remove::<Enemy>().insert((
                        fracture::Remains,
                        fracture::Falling::new(guard.kind, *pose, Vec3::ZERO),
                    ));
                }
            }
            for (id, spark) in &projectiles {
                if spark.bolt != 0 {
                    c.entity(id).despawn();
                }
            }
        }
        if kill {
            g.freeze = if melee { 0.072 } else { 0.043 };
            soundscape::play(&mut c, &a, &g, kill_point, "death.ogg");
        } else if hit {
            sound(&mut c, &a, if w == 0 { "hit.ogg" } else { "crack.ogg" });
        }
    }
}
pub fn effects(
    mut c: Commands,
    mut g: ResMut<Game>,
    time: Res<Time>,
    a: Res<AssetServer>,
    mut dust: Query<(&Dust, &mut Transform)>,
    mut sparks: Query<(Entity, &mut Spark, &mut Transform), Without<Dust>>,
) {
    let dt = time.delta_secs().min(0.05);
    for (d, mut t) in &mut dust {
        t.translation.y = (t.translation.y + dt * d.0) % 15.;
    }
    if !g.running() {
        return;
    }
    for (e, mut s, mut t) in &mut sparks {
        s.vel.y -= s.gravity * dt;
        let previous = t.translation;
        t.translation += dt * s.vel;
        t.scale += Vec3::splat(s.growth * dt);
        s.life -= dt;
        if s.bolt != 0 {
            if let Some(i) = objects::overlap(t.translation, 0., g.field.intact) {
                g.field.hit(i, 3);
                s.life = 0.;
            } else if !level::shot_clear(t.translation, g.access())
                || !level::visible(previous, t.translation, g.access())
            {
                s.life = 0.;
            } else if t.translation.distance(g.pos) < 0.79 {
                hurt(&mut g, &mut c, &a, s.bolt);
                s.life = 0.;
            }
        }
        if s.life <= 0. || t.translation.y < 0. {
            c.entity(e).despawn();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn arrival_is_immediate_and_settles_at_full_size() {
        assert!(pop_scale(0.).min_element() > 0.);
        assert!(pop_scale(0.12).x > 1.);
        assert!(pop_scale(0.2).abs_diff_eq(Vec3::ONE, 1e-6));
    }
    #[test]
    fn nova_cone_falls_off_and_arc_reaches() {
        let d = Vec3::NEG_Z;
        assert_eq!(strike(Hound, vec3(1.3, 0., -4.), d, 0, false), 0);
        assert_eq!(strike(Hound, vec3(1.3, 0., -4.), d, 1, false), 10);
        assert_eq!(strike(Oracle, d * 20., d, 1, false), 0);
        assert_eq!(strike(Oracle, d * 20., d, 2, false), 9);
    }
    #[test]
    fn shatter_requires_close_frontal_target() {
        let d = Vec3::NEG_Z;
        assert_eq!(strike(Sentinel, d * 2., d, 0, true), 15);
        assert_eq!(strike(Sentinel, -d * 2., d, 0, true), 0);
        assert_eq!(strike(Sentinel, d * 5., d, 0, true), 0);
    }
}

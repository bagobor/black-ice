//! Alternate attacks share their geometry with the warning and damage checks.
use super::*;

const BLOOM: f32 = 2.48;
const WAVE_SPEED: f32 = 10.6;

pub(super) fn eye(second: bool) -> Vec3 {
    vec3(if second { 0.36 } else { -0.36 }, 0.145, 0.758)
}

pub(super) fn curve(start: Vec3, travel: Vec3, offset: Vec3, u: f32) -> Vec3 {
    start + travel * u + offset * (4. * u * (1. - u))
}

fn sweep(start: Vec3, target: Vec3, side: f32, open: level::Doors) -> Option<Vec3> {
    let d = (target - start).with_y(0.);
    if !(3.4..=6.85).contains(&d.length()) {
        return None;
    }
    let travel = d.normalize() * (d.length() + 0.55);
    for sign in [side, -side] {
        let offset = d.normalize().cross(Vec3::Y) * sign * 1.86;
        let mut old = start;
        if (1..=18).all(|i| {
            let p = curve(start, travel, offset, i as f32 / 18.);
            let clear =
                level::fits(p, 0.92, open) && (ops::stairs(p) - ops::stairs(old)).abs() < 0.52;
            old = p;
            clear
        }) {
            return Some(offset);
        }
    }
    None
}

impl Brain {
    pub(super) fn plan_attack(
        &mut self,
        me: Member,
        g: &Game,
        order: &squad::Order,
        wounded: bool,
    ) {
        let side = order.side;
        let paired = order.teamed;
        self.cover_side = order.cover.then_some(side);
        let dist = me.pos.distance(g.pos);
        let repeat = self.sequence > 0;
        // Give an interrupted attacker a different follow-up. Leave a recovery
        // between specials so a player can learn both versions of the tell.
        if self.last_variant {
            return;
        }
        self.variant = match self.attack {
            Pounce => {
                let arc = sweep(me.pos, self.target, side, g.access());
                if let Some(offset) = arc
                    && (repeat || wounded || paired && side < 0.)
                {
                    self.bend = offset;
                    true
                } else {
                    false
                }
            }
            Spit => {
                (repeat || wounded || order.cover || paired && g.velocity.xz().length() > 3.5)
                    && dist > 4.2
            }
            Fan => {
                (repeat || paired || wounded) && dist > 4.8 && level::fits(g.pos, 0.2, g.access())
            }
            Slam => wounded && self.sequence.is_multiple_of(3),
            Salvo => false,
        };
    }

    pub(super) fn lock_at(&self) -> f32 {
        if self.attack == Fan && self.variant {
            0.35
        } else {
            0.57
        }
    }

    pub(super) fn cue(&self) -> &'static str {
        match (self.variant, self.attack) {
            (true, Pounce) => "rake.ogg",
            (true, Spit) => "twin.ogg",
            (true, Fan) => "implode.ogg",
            _ => self.attack.sound(),
        }
    }

    pub(in crate::combat) fn warning(&self, player: Vec3) -> Option<&'static str> {
        if self.phase != Windup {
            return None;
        }
        match (self.attack, self.variant) {
            (Slam, true) => Some("SHOCKWAVE   /   WATCH THE FLOOR"),
            (Slam, false) if self.target.xz().distance(player.xz()) < SLAM_RADIUS + 0.45 => {
                Some("JUMP   /   LEAVE THE RING")
            }
            (Fan, true) if self.target.xz().distance(player.xz()) < BLOOM => {
                Some("DASH OUT   /   INTERRUPT THE EYE")
            }
            _ => None,
        }
    }
}

fn floor(p: Vec3) -> Vec3 {
    p.with_y(ops::stairs(p) + 0.102)
}

pub(super) fn tell(c: &mut Commands, fx: &Fx, b: &Brain, pose: &Transform) {
    let u = b.progress();
    let core = pose.translation;
    match b.attack {
        Pounce => {
            let delta = (b.target - core).with_y(0.);
            let travel = delta + delta.normalize_or_zero() * 0.55;
            for i in 0..10 {
                let v = (i as f32 + (u * 2.).fract()) / 10.;
                let p = floor(curve(core, travel, b.bend, v));
                let d = travel + 4. * b.bend * (1. - 2. * v);
                let r = Quat::from_rotation_y(d.x.atan2(d.z));
                for side in [-1., 1.] {
                    bar(
                        c,
                        fx,
                        p + r * Vec3::X * side * 0.16,
                        r * Quat::from_rotation_y(-side * 0.91),
                        vec3(0.065, 0.04, 0.39),
                        if i % 3 == 0 { 4 } else { 1 },
                    );
                }
            }
            ring(c, fx, floor(b.target), Vec3::Y, 1.25 - 0.69 * u, 1);
        }
        Spit => {
            for second in [false, true] {
                let p = core + pose.rotation * eye(second);
                let aim = if second { b.second } else { b.target };
                let dir = (aim - p).normalize_or_zero();
                let radius = 0.32 * (1. - u) + 0.13;
                ring(c, fx, p, dir, radius, 3);
                bar(c, fx, p, pose.rotation, Vec3::splat(0.09 + 0.13 * u), 4);
                for i in 0..6 {
                    let d = 0.24 + ((i as f32 + (u * 3.).fract()) / 6.) * p.distance(aim) * 0.79;
                    bar(
                        c,
                        fx,
                        p + d * dir,
                        Quat::from_rotation_arc(Vec3::Z, dir),
                        vec3(0.023, 0.023, 0.36),
                        3,
                    );
                }
            }
        }
        Fan => {
            let center = floor(b.target);
            let eye = core + pose.rotation * socket(Fan);
            ring(
                c,
                fx,
                eye,
                pose.rotation * Vec3::Z,
                0.81 + 0.10 * (u * TAU * 2.).sin(),
                2,
            );
            ring(c, fx, center, Vec3::Y, BLOOM, 2);
            ring(
                c,
                fx,
                center + 0.02 * Vec3::Y,
                Vec3::Y,
                BLOOM * (1. - u) + 0.025,
                4,
            );
            for i in 0..12 {
                let r = Quat::from_rotation_y(i as f32 * TAU / 12. + u * 2.);
                let edge = center + r * Vec3::Z * BLOOM;
                let height = 0.37 + 0.9 * u;
                bar(
                    c,
                    fx,
                    edge + Vec3::Y * height * 0.5,
                    r * Quat::from_rotation_z(0.35),
                    vec3(0.05, height, 0.05),
                    2,
                );
                let f = (i as f32 / 12. + u * 1.9).fract();
                let spiral = center.lerp(eye, f) + r * Vec3::Z * BLOOM * (1. - f) * (1. - 0.62 * u);
                bar(
                    c,
                    fx,
                    spiral,
                    r * Quat::from_rotation_x(0.8),
                    Vec3::splat(0.105),
                    if i % 2 == 0 { 2 } else { 4 },
                );
            }
        }
        Slam => {
            let origin = floor(core);
            for i in 0..3 {
                ring(
                    c,
                    fx,
                    origin + Vec3::Y * (0.065 * i as f32),
                    Vec3::Y,
                    1.1 + (1. - u) * (1.5 + i as f32),
                    if i == 1 { 1 } else { 3 },
                );
            }
            for i in 0..16 {
                let r = Quat::from_rotation_y(i as f32 * TAU / 16. + u * 0.71);
                let p = origin + r * Vec3::Z * (1.65 + 1.05 * (1. - u));
                bar(
                    c,
                    fx,
                    p + Vec3::Y * 0.7,
                    r * Quat::from_rotation_x(-0.41),
                    vec3(0.08, 1.44, 0.08),
                    1,
                );
            }
        }
        Salvo => unreachable!(),
    }
}

fn bloom_hits(center: Vec3, caster: Vec3, player: Vec3, open: level::Doors) -> bool {
    center.xz().distance(player.xz()) < BLOOM
        && (center.y - player.y).abs() < 2.7
        && level::visible(caster, center, open)
        && level::visible(center, player, open)
}
pub(super) fn implode(
    c: &mut Commands,
    fx: &Fx,
    g: &mut Game,
    a: &AssetServer,
    center: Vec3,
    caster: Vec3,
) {
    let p = floor(center);
    if !level::visible(caster, center, g.access()) {
        return;
    }
    if bloom_hits(center, caster, g.pos, g.access()) {
        hurt(g, c, a, 14);
    }
    soundscape::play(c, a, g, p, "crack.ogg");
    fx.beam(c, caster, p, 2, 0.094);
    fx.spray(c, p, 2, 28);
    fx.halo(c, p, Vec3::Y, 2, 12.);
    fx.flash(c, p + Vec3::Y, 2, 23500.);
    for i in 0..14 {
        let r = Quat::from_rotation_y(i as f32 * TAU / 14.);
        fx.particle(
            c,
            Transform::from_translation(p + r * Vec3::Z * BLOOM)
                .with_scale(vec3(0.057, 0.75, 0.057)),
            2,
            Spark {
                life: 0.29,
                vel: r * vec3(0., 3., -8.3),
                gravity: 14.,
                ..default()
            },
        );
    }
}

#[derive(Component)]
pub struct Wave {
    owner: Entity,
    radius: f32,
    spent: bool,
}

pub(super) fn launch_wave(
    c: &mut Commands,
    fx: &Fx,
    g: &Game,
    a: &AssetServer,
    p: Vec3,
    owner: Entity,
) {
    let p = floor(p);
    soundscape::play(c, a, g, p, "wave.ogg");
    fx.spray(c, p, 1, 27);
    fx.flash(c, p + Vec3::Y, 1, 25500.);
    c.spawn((
        Wave {
            owner,
            radius: 0.,
            spent: false,
        },
        Transform::from_translation(p),
        Visibility::default(),
    ))
    .with_children(|b| {
        for (scale, h, tint) in [(1., 0., 1), (0.97, 0.19, 3), (0.93, 0.32, 1)] {
            b.spawn((
                Mesh3d(fx.ring.clone()),
                MeshMaterial3d(fx.tint(tint).clone()),
                Transform::from_xyz(0., h, 0.).with_scale(vec3(scale, 2., scale)),
            ));
        }
    });
}

fn crossed(from: f32, to: f32, origin: Vec3, player: Vec3) -> bool {
    let distance = origin.xz().distance(player.xz());
    distance >= from - 0.24 && distance <= to + 0.24 && player.y < origin.y + 2.37
}

impl Wave {
    pub(crate) fn approaching(&self, origin: Vec3, player: Vec3) -> bool {
        let remaining = origin.xz().distance(player.xz()) - self.radius;
        !self.spent && (0. ..5.8).contains(&remaining) && player.y < origin.y + 2.37
    }
}

pub fn waves(
    mut c: Commands,
    mut g: ResMut<Game>,
    time: Res<Time>,
    a: Res<AssetServer>,
    actors: Query<(), With<Enemy>>,
    mut waves: Query<(Entity, &mut Wave, &mut Transform)>,
) {
    for (e, mut w, mut t) in &mut waves {
        if !actors.contains(w.owner) || g.shield || w.radius > 21. {
            c.entity(e).despawn();
            continue;
        }
        if !g.running() {
            continue;
        }
        let before = w.radius;
        w.radius += time.delta_secs().min(0.05) * WAVE_SPEED;
        t.scale = vec3(w.radius, 1., w.radius);
        if !w.spent
            && crossed(before, w.radius, t.translation, g.pos)
            && level::visible(t.translation + Vec3::Y * 0.44, g.pos, g.access())
        {
            hurt(&mut g, &mut c, &a, 15);
            w.spent = true;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn shockwave_uses_swept_radius_and_can_be_jumped() {
        let p = vec3(0., 1.75, 7.3);
        assert!(crossed(7., 7.55, Vec3::ZERO, p));
        assert!(!crossed(7., 7.55, Vec3::ZERO, p + Vec3::Y));
        assert!(!crossed(8., 8.5, Vec3::ZERO, p));
    }
    #[test]
    fn floor_mark_locks_early_and_does_not_hit_after_a_dodge() {
        let mut brain = Brain::new(0);
        let pos = vec3(0., 1.75, 9.);
        let caster = vec3(0., 2.36, 0.);
        let open = level::Doors::empty(level::Passage::Open);
        brain.begin(Fan, pos);
        brain.variant = true;
        brain.elapsed = 0.6;
        let escaped = pos + Vec3::X * 3.;
        brain.aim(caster, escaped, Vec3::ZERO, open);
        assert_eq!(brain.target, pos);
        assert!(bloom_hits(pos, caster, pos, open));
        assert!(!bloom_hits(pos, caster, escaped, open));
        assert!(brain.interrupt());
    }
    #[test]
    fn curved_leaps_have_the_same_fixed_endpoint_and_require_space() {
        let start = vec3(0., 0.93, 1.);
        let end = vec3(0., 1.75, 6.);
        let open = level::Doors::empty(level::Passage::Open);
        let bend = sweep(start, end, 1., open).unwrap();
        assert_eq!(curve(start, end - start, bend, 1.), end);
        assert!((curve(start, end - start, bend, 0.5).x).abs() > 1.5);
        let narrow = vec3(0., 0.93, 17.);
        assert!(sweep(narrow, narrow + Vec3::Z * 5., 1., open).is_none());
    }
}

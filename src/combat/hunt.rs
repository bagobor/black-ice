//! Enemy decisions and attack timing. The same phase drives poses, warnings and damage.
mod mind;
mod special;
use super::*;
pub use special::{Wave, waves};
use squad::{Comms, Member};
use std::f32::consts::PI;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Attack {
    Pounce,
    Spit,
    Fan,
    Salvo,
    Slam,
}
use Attack::*;

impl Attack {
    fn choose(kind: Kind, sequence: u32, dist: f32) -> Self {
        match kind {
            Hound => Pounce,
            Sentinel => Spit,
            Oracle => Fan,
            Warden if sequence % 2 == 1 || dist < 4. => Slam,
            Warden => Salvo,
        }
    }
    fn charge(self) -> f32 {
        match self {
            Pounce => 0.57,
            Spit => 0.58,
            Fan => 0.92,
            Salvo => 0.95,
            Slam => 1.14,
        }
    }
    fn active(self) -> f32 {
        match self {
            Pounce => 0.39,
            Spit => 0.17,
            Fan => 0.25,
            Salvo => 0.46,
            Slam => 0.28,
        }
    }
    fn recovery(self) -> f32 {
        match self {
            Pounce => 0.65,
            Spit => 0.39,
            Fan => 0.5,
            Salvo => 0.49,
            Slam => 0.64,
        }
    }
    fn range(self) -> f32 {
        match self {
            Pounce => 6.85,
            Spit => 21.,
            Fan => 23.,
            Salvo | Slam => 27.,
        }
    }
    fn sound(self) -> &'static str {
        match self {
            Pounce => "snarl.ogg",
            Spit => "grind.ogg",
            Fan => "chant.ogg",
            Salvo | Slam => "overload.ogg",
        }
    }
    fn tint(self) -> usize {
        match self {
            Pounce => 1,
            Fan => 2,
            _ => 3,
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Phase {
    Hunt,
    Windup,
    Release,
    Recover,
}
use Phase::*;

pub(super) struct Brain {
    pub phase: Phase,
    pub attack: Attack,
    elapsed: f32,
    delay: f32,
    sequence: u32,
    target: Vec3,
    launch: Vec3,
    travel: Vec3,
    mind: mind::Mind,
    pub velocity: Vec3,
    pub impact: Vec3,
    pub interrupted: f32,
    pub cancelled: bool,
    pub landing: f32,
    pub search: f32,
    pub evasion: f32,
    pub variant: bool,
    bend: Vec3,
    second: Vec3,
    cover_side: Option<f32>,
    last_variant: bool,
    momentum: Vec3,
    side: f32,
    pub stride: f32,
    pub moving: f32,
    pub bank: f32,
    pub spin: f32,
    contact: bool,
    volley: bool,
}
impl Brain {
    pub fn new(slot: usize) -> Self {
        Self {
            phase: Hunt,
            attack: Spit,
            elapsed: 0.,
            delay: 0.51 + 0.21 * (slot % 4) as f32,
            sequence: 0,
            target: Vec3::ZERO,
            launch: Vec3::ZERO,
            travel: Vec3::ZERO,
            mind: default(),
            velocity: Vec3::ZERO,
            impact: Vec3::ZERO,
            interrupted: 0.,
            cancelled: false,
            landing: 0.,
            search: 0.,
            evasion: 0.,
            variant: false,
            bend: Vec3::ZERO,
            second: Vec3::ZERO,
            cover_side: None,
            last_variant: false,
            momentum: Vec3::ZERO,
            side: if slot.is_multiple_of(2) { 1. } else { -1. },
            stride: slot as f32,
            moving: 0.,
            bank: 0.,
            spin: 0.,
            contact: false,
            volley: false,
        }
    }
    pub(super) fn react(&mut self, dir: Vec3, damage: i32, interrupted: bool) {
        self.impact = dir * (0.53 + 0.086 * damage as f32).min(1.);
        if interrupted {
            self.interrupted = 1.;
        }
        // Don't erase a well-timed interrupt or sidestep while airborne.
        self.mind.reacted = self.phase == Hunt;
    }
    pub(super) fn interrupt(&mut self) -> bool {
        if self.phase != Windup {
            return false;
        }
        self.cancelled = true;
        self.enter(Recover);
        self.side = -self.side;
        true
    }
    pub fn leaping(&self) -> bool {
        self.phase == Release && self.attack == Pounce
    }
    fn enter(&mut self, phase: Phase) {
        self.phase = phase;
        self.elapsed = 0.;
    }
    pub fn progress(&self) -> f32 {
        let duration = if self.variant {
            let (windup, fire, recover) = match self.attack {
                Pounce => (0.66, 0.50, 0.72),
                Spit => (0.78, 0.43, 0.49),
                Fan => (1.32, 0.32, 0.75),
                Slam => (1.22, 0.36, 0.72),
                Salvo => unreachable!(),
            };
            match self.phase {
                Hunt => return 0.,
                Windup => windup,
                Release => fire,
                Recover => recover,
            }
        } else {
            match self.phase {
                Hunt => return 0.,
                Windup => self.attack.charge(),
                Release => self.attack.active(),
                Recover => self.attack.recovery(),
            }
        };
        (self.elapsed / duration).min(1.)
    }
    fn tension(&self) -> f32 {
        match self.phase {
            Windup => self.progress().powi(2),
            Release => (1. - self.progress() * 3.).max(0.).powi(2),
            _ => 0.,
        }
    }
    fn begin(&mut self, attack: Attack, aim: Vec3) {
        self.attack = attack;
        self.cancelled = false;
        self.target = aim;
        self.second = aim;
        self.cover_side = None;
        self.bend = Vec3::ZERO;
        self.variant = false;
        self.momentum = Vec3::ZERO;
        self.contact = false;
        self.volley = false;
        self.enter(Windup);
    }
    fn commit(&mut self, p: Vec3) {
        self.launch = p;
        let d = (self.target - p).with_y(0.);
        self.travel = d.normalize_or_zero() * (d.length() + 0.55).min(7.25);
        self.enter(Release);
    }
    fn aim(&mut self, p: Vec3, player: Vec3, velocity: Vec3, open: level::Doors) {
        if self.phase != Windup
            || self.attack == Slam
            || self.progress() >= self.lock_at()
            || (self.variant && self.attack == Pounce)
        {
            return;
        }
        let lead = match self.attack {
            Spit => 0.16,
            Fan => 0.25,
            Salvo => 0.22,
            Pounce => 0.12,
            Slam => 0.,
        };
        let guess = player
            + velocity
                * if self.variant && self.attack == Fan {
                    0.18
                } else {
                    lead
                };
        self.target = if level::visible(p, guess, open) && level::fits(guess, 0.12, open) {
            guess
        } else {
            player
        };
        if self.attack == Spit && self.variant {
            let across = (player - p).with_y(0.).normalize_or_zero().cross(Vec3::Y);
            let delta = (velocity.dot(across) * 0.28).clamp(-2.3, 2.3);
            let delta = if let Some(cover_side) = self.cover_side {
                cover_side * 2.1
            } else if delta.abs() < 0.6 {
                self.side * 1.35
            } else {
                delta
            };
            let lane = player + across * delta;
            self.second = if level::fits(lane, 0.24, open) && level::visible(p, lane, open) {
                lane
            } else {
                player
            };
        }
    }
    // A stride follows ground distance. Turning in place must stay silent.
    fn advance_stride(&mut self, displacement: Vec3) -> bool {
        let previous = self.stride;
        self.stride += displacement.xz().length() * 3.4;
        (previous / TAU).floor() != (self.stride / TAU).floor()
    }
    fn finish(&mut self, enraged: bool) {
        self.delay = match self.attack {
            Spit => 0.92,
            Fan => 1.,
            Pounce => 0.69,
            Salvo | Slam if enraged => 0.16,
            _ => 0.51,
        };
        self.side = -self.side;
        self.last_variant = self.variant;
        self.sequence += 1;
        self.enter(Hunt);
    }
}
pub(super) fn slam_motion(stage: Phase, u: f32) -> (f32, f32) {
    let blend = |v: f32| {
        let v = v.clamp(0., 1.);
        v * v * (3. - 2. * v)
    };
    match stage {
        Windup => {
            let drop = blend((u - 0.81) / 0.19);
            (blend(u * 1.65) * (1. - drop), drop)
        }
        Release => (0., 1.),
        Recover => (0., 1. - blend(u)),
        Hunt => (0., 0.),
    }
}
fn steer(kind: Kind, distance: f32, forward: Vec3, side: f32, phase: f32) -> Vec3 {
    let tangent = forward.cross(Vec3::Y) * side;
    let (closing, flank) = match kind {
        Hound => (
            if distance < 1.9 { -0.45 } else { 1. },
            if distance > 4.5 { 0.54 } else { 0.18 },
        ),
        Sentinel => (((distance - 6.1) * 0.66).clamp(-0.83, 1.), 0.61),
        Oracle => (((distance - 10.4) * 0.55).clamp(-1., 1.), 0.93),
        Warden => (((distance - 8.8) * 0.48).clamp(-0.76, 1.), 0.75),
    };
    (forward * closing + tangent * flank * (0.84 + 0.16 * phase.cos())).clamp_length_max(1.)
}
fn legal_step(p: Vec3, delta: Vec3, radius: f32, open: level::Doors) -> Vec3 {
    level::slide(p, delta, radius, open).with_y(p.y)
}

#[derive(Component)]
pub struct Tell;

fn ring(c: &mut Commands, fx: &Fx, p: Vec3, axis: Vec3, size: f32, tint: usize) {
    c.spawn((
        Tell,
        Mesh3d(fx.ring.clone()),
        MeshMaterial3d(fx.tint(tint).clone()),
        Transform::from_translation(p)
            .with_scale(Vec3::splat(size))
            .with_rotation(Quat::from_rotation_arc(Vec3::Y, axis)),
    ));
}
fn bar(c: &mut Commands, fx: &Fx, p: Vec3, q: Quat, size: Vec3, tint: usize) {
    c.spawn((
        Tell,
        Mesh3d(fx.cube.clone()),
        MeshMaterial3d(fx.tint(tint).clone()),
        Transform::from_translation(p)
            .with_scale(size)
            .with_rotation(q),
    ));
}
const SLAM_RADIUS: f32 = 3.35;
fn warn(c: &mut Commands, fx: &Fx, b: &Brain, pose: &Transform) {
    if b.variant {
        special::tell(c, fx, b, pose);
        return;
    }
    let u = b.progress();
    let tint = b.attack.tint();
    let forward = pose.rotation * Vec3::Z;
    let mut core = pose.translation;
    match b.attack {
        Pounce => {
            let start = core.with_y(ops::stairs(core) + 0.09);
            let end = b.target.with_y(ops::stairs(b.target) + 0.09);
            let v = end - start;
            let rot = Quat::from_rotation_y(v.x.atan2(v.z));
            for i in 0..6 {
                let p = start + v * ((i as f32 + u * 2.).fract() / 6. + i as f32 / 6.);
                for side in [-1., 1.] {
                    bar(
                        c,
                        fx,
                        p + rot * vec3(0.13 * side, 0., 0.),
                        rot * Quat::from_rotation_y(-side * 0.89),
                        vec3(0.043, 0.022, 0.34),
                        tint,
                    );
                }
            }
            ring(c, fx, end, Vec3::Y, 1.18 - 0.61 * u, tint);
        }
        Slam => {
            let p = b.target.with_y(0.088);
            ring(c, fx, p, Vec3::Y, SLAM_RADIUS, tint);
            ring(c, fx, p, Vec3::Y, SLAM_RADIUS * (1. - u) + 0.04, 1);
            for i in 0..16 {
                let r = Quat::from_rotation_y(TAU * i as f32 / 16. + u);
                bar(
                    c,
                    fx,
                    p + r * Vec3::Z * (SLAM_RADIUS - 0.21),
                    r,
                    vec3(0.062, 0.055, 0.37),
                    tint,
                );
            }
            // Vertical markers stay visible when the first-person camera is inside the ring.
            for i in 0..8 {
                let r = Quat::from_rotation_y(i as f32 * TAU / 8.);
                bar(
                    c,
                    fx,
                    p + r * Vec3::Z * SLAM_RADIUS + Vec3::Y * 0.66,
                    r,
                    vec3(0.034, 1.3, 0.034),
                    tint,
                );
            }
        }
        _ => {
            core += pose.rotation * socket(b.attack);
            let radius = match b.attack {
                Salvo => 1.63,
                Fan => 1.04,
                _ => 0.65,
            };
            ring(c, fx, core, forward, radius * (1. - 0.83 * u), tint);
            let count = match b.attack {
                Spit => 4,
                Fan => 5,
                _ => 7,
            };
            for i in 0..count {
                let rot =
                    pose.rotation * Quat::from_rotation_z(i as f32 * TAU / count as f32 + u * 4.);
                let p = core + rot * Vec3::X * radius * (1.2 - 0.67 * u);
                bar(
                    c,
                    fx,
                    p,
                    rot * Quat::from_rotation_z(0.785),
                    Vec3::splat(0.045 + 0.115 * u),
                    tint,
                );
            }
            bar(
                c,
                fx,
                core,
                pose.rotation * Quat::from_rotation_z(PI * u),
                Vec3::splat(0.065 + 0.17 * u),
                4,
            );
        }
    }
}
fn socket(attack: Attack) -> Vec3 {
    match attack {
        Spit => vec3(0., -0.31, 0.72),
        Fan => vec3(0., 0.249, 0.86),
        _ => vec3(0., 0.405, 1.02),
    }
}
#[allow(clippy::too_many_arguments)]
fn volley(
    c: &mut Commands,
    fx: &Fx,
    a: &AssetServer,
    g: &Game,
    b: &Brain,
    t: &Transform,
    enraged: bool,
) {
    let (count, spread, speed, power) = match b.attack {
        Fan => (5, 0.19, 9.5, 10),
        Salvo => (if enraged { 7 } else { 5 }, 0.157, 11.8, 13),
        Spit if b.variant => (1, 0., 16., 10),
        _ => (1, 0., 13., 12),
    };
    let mut p = t.translation + t.rotation * socket(b.attack);
    if b.attack == Salvo {
        p += t.rotation * Vec3::X * if b.volley { 1.23 } else { -1.23 };
    }
    let mut target = b.target;
    if b.attack == Spit && b.variant {
        p = t.translation + t.rotation * special::eye(b.volley);
        if b.volley {
            target = b.second;
        }
    }
    let aim = (target - p).normalize_or_zero();
    if aim == Vec3::ZERO {
        return;
    }
    let tint = b.attack.tint();
    soundscape::play(c, a, g, p, "bolt.ogg");
    fx.flash(c, p, tint, 8500.);
    fx.halo(c, p, aim, tint, 4.3);
    for i in -(count / 2)..=count / 2 {
        let angle = (i as f32 + if b.volley { 0.5 } else { 0. }) * spread;
        let dir = Quat::from_rotation_y(angle) * aim;
        let q = Transform::from_translation(p)
            .looking_to(dir, Vec3::Y)
            .rotation;
        c.spawn((
            Mesh3d(fx.cube.clone()),
            MeshMaterial3d(fx.tint(tint).clone()),
            Transform::from_translation(p)
                .with_rotation(q * Quat::from_rotation_z(PI / 4.))
                .with_scale(vec3(0.21, 0.21, 0.48)),
            Spark {
                life: 3.4,
                vel: dir * speed,
                bolt: power,
                ..default()
            },
        ))
        .with_children(|parent| {
            parent.spawn((
                Mesh3d(fx.cube.clone()),
                MeshMaterial3d(fx.white.clone()),
                Transform::from_xyz(0., 0., -0.51).with_scale(Vec3::splat(0.52)),
            ));
            parent.spawn((
                Mesh3d(fx.cube.clone()),
                MeshMaterial3d(fx.tint(tint).clone()),
                Transform::from_xyz(0., 0., 1.37).with_scale(vec3(0.23, 0.23, 1.8)),
            ));
        });
    }
}

fn slam_hits(center: Vec3, player: Vec3, open: level::Doors) -> bool {
    player.y < 2.48
        && center.xz().distance(player.xz()) < SLAM_RADIUS
        && level::visible(center.with_y(0.99), player, open)
}
fn impact(c: &mut Commands, fx: &Fx, g: &mut Game, a: &AssetServer, center: Vec3) {
    let p = center.with_y(0.14);
    soundscape::play(c, a, g, p, "impact.ogg");
    fx.flash(c, p + Vec3::Y, 3, 44000.);
    fx.halo(c, p, Vec3::Y, 3, SLAM_RADIUS / 0.205);
    fx.halo(c, p + Vec3::Y * 0.21, Vec3::Y, 1, 10.);
    for i in 0..32 {
        let r = Quat::from_rotation_y(i as f32 * TAU / 32.);
        let h = 0.7 + 1.4 * (i as f32 * 3.83).sin().abs();
        fx.particle(
            c,
            Transform::from_translation(p + r * Vec3::Z * (SLAM_RADIUS - 0.19))
                .with_scale(vec3(0.09, h, 0.09)),
            if i % 3 == 0 { 1 } else { 3 },
            Spark {
                life: 0.32,
                vel: Vec3::Y * h * 3.,
                gravity: 14.,
                ..default()
            },
        );
    }
    if slam_hits(p, g.pos, g.access()) {
        hurt(g, c, a, 19);
    }
}

// Several pursuers often need the same route. Retain a few reverse
// searches per gate state, while local steering checks live obstacles.
type Field = std::collections::HashMap<IVec2, IVec2>;
#[derive(Default)]
pub(crate) struct Pursuit {
    entries: std::collections::VecDeque<(IVec2, level::Passage, bool, Field)>,
}
impl Pursuit {
    fn next(&mut self, from: IVec2, to: IVec2, doors: level::Doors) -> IVec2 {
        if let Some((_, _, _, map)) = self
            .entries
            .iter()
            .find(|(v, path, power, _)| *v == to && *path == doors.path && *power == doors.power)
        {
            return map.get(&from).copied().unwrap_or(from);
        }
        let map = level::routes(to, doors);
        let next = map.get(&from).copied().unwrap_or(from);
        if self.entries.len() >= 6 {
            self.entries.pop_front();
        }
        self.entries.push_back((to, doors.path, doors.power, map));
        next
    }
}

#[allow(clippy::too_many_arguments)]
pub fn update(
    mut c: Commands,
    mut g: ResMut<Game>,
    time: Res<Time>,
    a: Res<AssetServer>,
    fx: Res<Fx>,
    cam: Single<&Transform, With<Camera3d>>,
    mut enemies: Query<(Entity, &mut Enemy, &mut Transform), Without<Camera3d>>,
    tells: Query<Entity, With<Tell>>,
    mut paths: Local<Pursuit>,
    mut comm: Local<Comms>,
) {
    if !g.running() {
        return;
    }
    for e in &tells {
        c.entity(e).despawn();
    }
    let origin = cam.translation;
    let dir = *cam.forward();
    let dt = time.delta_secs().min(0.05);
    let members: Vec<_> = enemies
        .iter()
        .filter(|(_, _, t)| t.translation.distance(origin) <= 76.)
        .map(|(id, f, t)| Member {
            id,
            pos: t.translation,
            kind: f.kind,
            sees: {
                let d = origin - t.translation;
                (f.brain.mind.alert()
                    || d.length() < 7.
                    || f.brain.elapsed == 0.
                    || (t.rotation * Vec3::Z).dot(d.normalize_or_zero()) > 0.1)
                    && level::visible(t.translation, origin, g.access())
            },
            phase: f.brain.phase,
            ready: f.brain.phase == Hunt && f.brain.delay <= dt && !f.brain.mind.shifting,
            relocating: f.brain.mind.shifting,
        })
        .collect();
    comm.begin(&g, &members, &mut c, &a);
    for (id, mut foe, mut t) in &mut enemies {
        let p = t.translation;
        let v = origin - p;
        let kind = foe.kind;
        let dist = v.length();
        if dist > 76. && kind != Warden {
            c.entity(id).despawn();
            continue;
        }
        let open = g.access();
        let Some(&me) = members.iter().find(|m| m.id == id) else {
            continue;
        };
        let sees = me.sees;
        let order = squad::orders(me, &members, &g, &comm, foe.brain.side);
        let phase = g.clock * 1.9 + foe.phase;
        foe.stun = (foe.stun - dt).max(0.);
        let stun = foe.stun;
        let enraged = kind == Warden && foe.hp <= WARDEN_HP / 2;
        let wounded = foe.hp
            <= match kind {
                Hound => 3,
                Sentinel => 4,
                Oracle => 6,
                Warden => WARDEN_HP / 2,
            };
        let b = &mut foe.brain;
        b.landing = (b.landing - dt * 4.).max(0.);
        b.interrupted = (b.interrupted - dt * 3.33).max(0.);
        b.impact *= (-dt * 8.1).exp();
        if kind == Warden && g.shield {
            b.enter(Hunt);
            b.delay = 0.72;
            b.sequence = 0;
            b.last_variant = false;
            b.variant = false;
            b.velocity = Vec3::ZERO;
            b.momentum = Vec3::ZERO;
            t.translation.y = 3.28 + 0.13 * phase.sin();
            continue;
        }
        b.elapsed += dt;
        let normal_goal = b.mind.investigate(me, &g, order.contact, order.side, dt);
        let evasive = b.mind.evasive_goal(me, &members, &g, order.side, dt);
        let searching = !order.contact && evasive.is_none();
        b.search += ((if searching { 1. } else { 0. }) - b.search) * (1. - (-dt * 5.).exp());
        let goal = evasive.or(order.approach).unwrap_or(normal_goal);
        let radius = if kind == Warden { 1.75 } else { 0.88 };
        let clear = level::corridor(p, goal, radius - 0.015, open);
        let forward = (goal - p).with_y(0.).normalize_or_zero();
        let close = sees && clear && order.approach.is_none() && evasive.is_none();
        let mut direction = Vec3::ZERO;
        if b.phase == Hunt {
            b.delay = (b.delay - dt).max(0.);
            let attack = if kind == Warden && enraged && b.sequence.is_multiple_of(3) {
                Slam
            } else {
                Attack::choose(kind, b.sequence, dist)
            };
            if order.allow
                && evasive.is_none()
                && dist < attack.range()
                && b.delay <= 0.
                && (kind != Hound || close)
            {
                b.begin(attack, origin);
                b.plan_attack(me, &g, &order, wounded);
                comm.announce(me, &g, &mut c, &a, order.teamed);
                soundscape::play(&mut c, &a, &g, p, b.cue());
            } else if close {
                direction = steer(kind, dist, forward, order.side, phase);
            } else if clear {
                if (goal - p).xz().length() > 0.27 {
                    direction = forward;
                }
            } else {
                let here = level::cell(p);
                let next = paths.next(here, level::cell(goal), open);
                let target = level::world(next);
                let waypoint = if level::corridor(p, target, 0.87, open) {
                    target
                } else {
                    level::world(here)
                };
                direction = (waypoint - p).with_y(0.).normalize_or_zero();
            }
        }
        if b.phase == Windup {
            // An ally can cross the lane after the windup starts.
            let hold_fire = matches!(b.attack, Spit | Fan)
                && b.progress() >= 1.
                && squad::obstructed(me, b.target, &members);
            if hold_fire || (!sees && b.attack != Slam && b.progress() < b.lock_at()) {
                b.enter(Hunt);
                b.delay = 0.3;
            } else {
                b.aim(p, origin, g.velocity, open);
                if b.progress() >= 1. {
                    b.commit(p);
                    match b.attack {
                        Pounce => soundscape::play(&mut c, &a, &g, p, "pounce.ogg"),
                        Fan if b.variant => special::implode(&mut c, &fx, &mut g, &a, b.target, p),
                        Slam if b.variant => special::launch_wave(&mut c, &fx, &g, &a, p, id),
                        Slam => impact(&mut c, &fx, &mut g, &a, b.target),
                        _ => volley(&mut c, &fx, &a, &g, b, &t, enraged),
                    }
                }
            }
        } else if b.phase == Release {
            if b.attack == Spit && b.variant && !b.volley && b.progress() >= 0.56 {
                b.volley = true;
                if !squad::obstructed(me, b.second, &members) && level::visible(p, b.second, open) {
                    volley(&mut c, &fx, &a, &g, b, &t, enraged);
                }
            }
            if b.attack == Salvo && !b.volley && b.elapsed >= 0.27 {
                b.volley = true;
                volley(&mut c, &fx, &a, &g, b, &t, enraged);
            }
            if b.progress() >= 1. {
                if b.attack == Pounce {
                    b.landing = 1.;
                    let foot = p.with_y(ops::stairs(p) + 0.08);
                    soundscape::play(&mut c, &a, &g, foot, "land.ogg");
                    fx.halo(&mut c, foot, Vec3::Y, 1, 4.8);
                    fx.spray(&mut c, foot, 1, 7);
                }
                b.enter(Recover);
            }
        } else if b.phase == Recover {
            if b.progress() >= 1. {
                b.finish(enraged);
            } else if kind == Hound || (kind == Oracle && dist < 8.) {
                direction = -forward * 0.62;
            }
        }
        if matches!(b.phase, Hunt | Recover) {
            for &Member {
                id: other, pos: q, ..
            } in &members
            {
                if id == other {
                    continue;
                }
                let d = (p - q).with_y(0.);
                direction += d.normalize_or_zero() * (2.34 - d.length()).max(0.) * 0.73;
            }
            let speed = match kind {
                Hound => 4.5,
                Sentinel => 3.26,
                Oracle => 3.4,
                Warden => {
                    if enraged {
                        4.3
                    } else {
                        3.
                    }
                }
            };
            let speed = if stun > 0. && kind != Warden {
                speed * 0.27
            } else {
                speed
            };
            let speed = if b.mind.shifting {
                8.15
            } else if searching {
                speed * 0.62
            } else {
                speed
            };
            let desired = direction.clamp_length_max(1.) * speed;
            let response = if b.mind.shifting {
                23.
            } else if kind == Hound {
                16.
            } else {
                9.5
            };
            b.momentum = b.momentum.lerp(desired, 1. - (-response * dt).exp());
            let delta = b.momentum * dt;
            t.translation = legal_step(p, delta, radius, open);
            if desired.length() > 0.5
                && delta.length() > 0.01
                && p.distance(t.translation) < delta.length() * 0.28
            {
                b.side = -b.side;
                t.translation = legal_step(
                    p,
                    forward * dt * speed * if dist < 3. { -1. } else { 1. },
                    radius,
                    open,
                );
            }
        }
        if b.leaping() {
            let u = b.progress();
            let v = if b.variant {
                u * u * (3. - 2. * u)
            } else {
                u * (2. - u)
            };
            let destination = special::curve(b.launch, b.travel, b.bend, v);
            if !b.contact {
                t.translation = legal_step(p, (destination - p).with_y(0.), radius, open);
            }
            if !b.contact
                && (origin.y - 1.75 - ops::stairs(t.translation)).abs() < 1.
                && t.translation.xz().distance(origin.xz()) < 1.49
                && sees
            {
                b.contact = true;
                let away = (p - origin).with_y(0.).normalize_or_zero();
                let separation = origin.with_y(p.y) + away * 1.35;
                t.translation = legal_step(p, separation - p, radius, open);
                hurt(&mut g, &mut c, &a, 16);
            }
        }
        if kind == Warden {
            t.translation.z = t.translation.z.min(9.);
        }
        let velocity = (t.translation - p) / dt.max(0.0001);
        b.velocity = b.velocity.lerp(velocity, 1. - (-dt * 21.).exp());
        if (b.mind.shifting || b.leaping()) && t.translation.distance_squared(p) > 0.001 {
            // Two short trails follow the body through a dodge, preserving the silhouette.
            for sign in [-1., 1.] {
                let tip = t.rotation * vec3(kind.radius() * sign * 0.68, -0.17, 0.);
                fx.beam(
                    &mut c,
                    p + tip,
                    t.translation + tip,
                    if kind == Oracle {
                        2
                    } else if kind == Hound {
                        1
                    } else {
                        3
                    },
                    0.027,
                );
            }
        }
        let evade = if b.mind.shifting {
            (b.momentum.dot(t.rotation * Vec3::X) / 6.).clamp(-1., 1.)
        } else {
            0.
        };
        b.evasion += (evade - b.evasion) * (1. - (-dt * 12.).exp());
        let footfall = b.advance_stride(t.translation - p);
        if kind == Hound && b.phase == Hunt && dist < 17. && footfall {
            soundscape::play(&mut c, &a, &g, t.translation, "claws.ogg");
        }
        b.moving = b
            .moving
            .lerp((velocity.length() / 3.).min(1.), (dt * 15.).min(1.));
        b.bank = b.bank.lerp(
            velocity.dot(forward.cross(Vec3::Y)).clamp(-4., 4.) * 0.062,
            (dt * 7.).min(1.),
        );
        let u = b.progress();
        let charge = b.tension();
        let kick = if b.phase == Release {
            (u * PI).sin()
        } else {
            0.
        };
        b.spin += dt * (0.84 + charge * 7. + kick * 3.);
        t.translation.y = ops::stairs(t.translation)
            + kind.height()
            + match kind {
                Hound => {
                    -charge * 0.26 + kick * 0.83 - b.landing * 0.17
                        + 0.044 * (b.stride * 2.).cos() * b.moving
                }
                Sentinel => phase.sin() * 0.18 + charge * 0.24 - kick * 0.19,
                Oracle => phase.sin() * 0.34 + charge * 0.39 - kick * 0.15,
                Warden => {
                    let drop = if b.attack == Slam {
                        slam_motion(b.phase, u).1
                    } else {
                        0.
                    };
                    phase.sin() * 0.16 + charge * 0.75 * (1. - drop) - drop * 0.55 - kick * 0.1
                }
            };
        let focus = if matches!(b.phase, Windup | Release) {
            if b.variant && b.attack == Spit && b.volley {
                b.second
            } else {
                b.target
            }
        } else if sees {
            origin
        } else {
            goal
        };
        let look = if b.leaping() {
            let along = u * u * (3. - 2. * u);
            b.travel + b.bend * 4. * (1. - 2. * along)
        } else if kind == Hound {
            (focus - t.translation).with_y(0.)
        } else {
            focus - t.translation
        };
        let look = if b.search > 0.1 && (goal - p).xz().length() < 1.1 && b.phase == Hunt {
            let heading = if look.xz().length() > 0.15 {
                look.with_y(0.)
            } else {
                Vec3::Z
            };
            Quat::from_rotation_y((phase * 1.23).sin() * 1.47 * b.search) * heading
        } else {
            look
        };
        if look.length_squared() > 0.001 {
            let mut pose = Transform::default();
            pose.look_to(-look, Vec3::Y);
            let lean = match kind {
                Hound => charge * 0.13 + kick * (u - 0.42) * 1.2,
                Oracle => 0.,
                _ => -0.18 * charge + 0.23 * kick,
            };
            let rotation = pose.rotation
                * Quat::from_euler(EulerRot::XYZ, lean, 0., -b.bank - 0.23 * b.evasion + stun);
            t.rotation = if b.stride == 0. && b.elapsed <= dt || b.leaping() && !b.variant {
                rotation
            } else {
                t.rotation.slerp(rotation, 1. - (-dt * 17.).exp())
            };
        }
        if b.phase == Windup {
            warn(&mut c, &fx, b, &t);
        }
        // Pop once on first sight, even for an ambush that began behind a wall.
        if foe.pop.is_none()
            && dir.dot(-v.normalize_or_zero()) > 0.48
            && (sees || level::visible(p, origin, open))
        {
            foe.pop = Some(0.);
            let tint = match kind {
                Oracle => 2,
                Hound => 1,
                _ => 3,
            };
            fx.halo(
                &mut c,
                p.with_y(ops::stairs(p) + 0.09),
                Vec3::Y,
                tint,
                kind.radius() * 7.,
            );
            fx.flash(&mut c, p + Vec3::Y * 0.45, tint, 16000.);
            for i in 0..16 {
                let angle = TAU * i as f32 / 16.;
                let radial = vec3(angle.cos(), 0., angle.sin()) * kind.radius();
                fx.particle(
                    &mut c,
                    Transform::from_translation(p.with_y(ops::stairs(p) + 0.25) + radial)
                        .with_scale(vec3(0.024, 0.12 + 0.086 * (i % 4) as f32, 0.024)),
                    tint,
                    Spark {
                        life: 0.135 + 0.052 * (i % 3) as f32,
                        vel: Vec3::Y * kind.height() * 5. - radial * 2.,
                        ..default()
                    },
                );
            }
        }
        t.scale = Vec3::splat(1. + foe.stun * 0.62);
        if let Some(age) = &mut foe.pop
            && *age < 0.2
        {
            *age = (*age + dt).min(0.2);
            t.scale *= pop_scale(*age);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_charge_carries_into_the_first_frame_of_release() {
        let mut b = Brain::new(0);
        b.begin(Pounce, Vec3::Z * 6.);
        b.elapsed = b.attack.charge();
        let held = b.tension();
        b.commit(Vec3::ZERO);
        assert_eq!(held, b.tension());
        b.elapsed = 0.18;
        assert_eq!(b.tension(), 0.);
    }
    #[test]
    fn running_footfalls_follow_distance_at_any_frame_rate() {
        for fps in [30, 60, 144] {
            let mut b = Brain::new(0);
            let mut steps = 0;
            for _ in 0..fps * 4 {
                steps += u32::from(b.advance_stride(Vec3::Z * (4.5 / fps as f32)));
            }
            assert_eq!(steps, 9);
            assert!(!b.advance_stride(Vec3::Y * 2.));
        }
    }
    #[test]
    fn both_eyes_commit_to_their_lanes_before_the_player_dodges() {
        let mut brain = Brain::new(0);
        brain.begin(Spit, Vec3::Z * 8.);
        brain.variant = true;
        brain.cover_side = Some(1.);
        let from = vec3(0., 1.75, 0.);
        let player = vec3(0., 1.75, 8.);
        let open = level::Doors::empty(level::Passage::Open);
        brain.aim(from, player, Vec3::ZERO, open);
        let lanes = (brain.target, brain.second);
        assert!(lanes.0.distance(lanes.1) > 2.);
        brain.elapsed = 0.7;
        brain.aim(from, player + Vec3::X * 4., Vec3::X * 6., open);
        assert_eq!(lanes, (brain.target, brain.second));
    }

    #[test]
    fn aim_leads_during_charge_but_cannot_follow_a_late_dodge() {
        let mut b = Brain::new(0);
        let origin = vec3(0., 1.75, 0.);
        let p = vec3(0., 1.75, 6.);
        b.begin(Fan, p);
        b.aim(
            origin,
            p,
            Vec3::X * 8.,
            level::Doors::empty(level::Passage::Open),
        );
        let locked = b.target;
        assert!(locked.x > 0.);
        b.elapsed = 0.83;
        b.aim(
            origin,
            p - Vec3::X * 3.,
            Vec3::NEG_X * 8.,
            level::Doors::empty(level::Passage::Open),
        );
        assert_eq!(b.target, locked);
    }
    #[test]
    fn hound_leap_has_a_fixed_landing_point() {
        let mut b = Brain::new(2);
        b.begin(Pounce, Vec3::Z * 5.);
        b.commit(Vec3::ZERO);
        b.aim(
            Vec3::ZERO,
            Vec3::X * 4.,
            Vec3::X,
            level::Doors::empty(level::Passage::Open),
        );
        assert_eq!(b.travel.x, 0.);
        assert!(b.leaping());
        b.enter(Recover);
        assert!(!b.leaping());
    }
    #[test]
    fn warden_alternates_and_ground_strike_is_avoidable() {
        assert_eq!(Attack::choose(Warden, 0, 12.), Salvo);
        assert_eq!(Attack::choose(Warden, 1, 12.), Slam);
        assert_eq!(Attack::choose(Warden, 2, 2.), Slam);
        let center = Vec3::ZERO;
        assert!(slam_hits(
            center,
            vec3(1., 1.75, 1.),
            level::Doors::empty(level::Passage::Open)
        ));
        assert!(!slam_hits(
            center,
            vec3(1., 3., 1.),
            level::Doors::empty(level::Passage::Open)
        ));
        assert!(!slam_hits(
            center,
            vec3(4., 1.75, 1.),
            level::Doors::empty(level::Passage::Open)
        ));
    }
    #[test]
    fn interrupt_cancels_a_windup_but_never_an_attack_in_flight() {
        let mut brain = Brain::new(0);
        brain.begin(Spit, Vec3::Z);
        assert!(brain.interrupt());
        assert!(brain.cancelled);
        assert_eq!(brain.phase, Recover);
        assert!(!brain.interrupt());
        brain.begin(Pounce, Vec3::Z);
        brain.commit(Vec3::ZERO);
        assert!(!brain.interrupt());
    }
    #[test]
    fn hands_reach_impact_as_slam_is_released() {
        assert_eq!(slam_motion(Windup, 0.74), (1., 0.));
        assert_eq!(slam_motion(Windup, 1.), slam_motion(Release, 0.));
        assert_eq!(slam_motion(Release, 0.), (0., 1.));
        assert_eq!(slam_motion(Recover, 1.), (0., 0.));
    }
    #[test]
    fn different_flanks_and_spacing() {
        let d = Vec3::NEG_Z;
        assert!(steer(Oracle, 4., d, 1., 0.).dot(d) < 0.);
        assert!(steer(Sentinel, 12., d, 1., 0.).dot(d) > 0.);
        assert!(steer(Hound, 6., d, 1., 0.).x * steer(Hound, 6., d, -1., 0.).x < 0.);
    }
}

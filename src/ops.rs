//! Operator assignments and vertical traversal. Coordinates are shared by the
//! world, the navigation chart and the interaction prompts.
use super::*;
use std::f32::consts::TAU;
pub const SWITCH: Vec3 = vec3(3.4, 1.2, 51.);
pub const KEY: Vec3 = vec3(196., 4.35, -0.8);
pub const PUMP: Vec3 = vec3(192., 1.15, -48.);
pub const LIFT: Vec3 = vec3(188., 0., -72.);
pub const REGULATOR: Vec3 = vec3(188., 6., -80.);
pub const LOGS: [Vec3; 3] = [
    vec3(-3.5, 1., 52.),
    vec3(208., 1., 9.),
    vec3(212., 1., -48.),
];
pub const TOP: f32 = 4.8;
const RIDE: f32 = 2.4;
const CHARGE: f32 = 1.7;

#[derive(Default, Clone, Copy)]
pub struct Ops {
    pub power: bool,
    pub key: bool,
    pub logs: u8,
    pub pump: u8,
    pub overloaded: bool,
    pub charge: f32,
    pub lift: f32,
    pub motor: f32,
    pub riding: bool,
    down: bool,
    service: f32,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Power,
    Key,
    Log(usize),
    Cover,
    Rotor,
    Ride,
    Recall,
    Overload,
}
impl Action {
    pub fn prompt(self, g: &Game) -> String {
        match self {
            Self::Power => "Q    /    RESTORE INTAKE POWER".into(),
            Self::Key => "Q    /    TAKE ACCESS KEY".into(),
            Self::Log(i) => format!("Q    /    OPERATOR LOG   0{}", i + 1),
            Self::Cover => "Q    /    REMOVE PUMP HOUSING".into(),
            Self::Rotor => "Q    /    EXTRACT ROTOR".into(),
            Self::Ride => if g.ops.lift > 2. {
                "Q    /    DESCEND"
            } else {
                "Q    /    RIDE LIFT"
            }
            .into(),
            Self::Recall => "Q    /    CALL LIFT".into(),
            Self::Overload => format!(
                "HOLD Q   /   OVERLOAD   {:02}%",
                (g.ops.charge * 100. / CHARGE) as i32
            ),
        }
    }
}

impl Ops {
    pub fn task(self, g: &Game) -> Option<&'static str> {
        if !g.in_transit() {
            return (!self.power && g.signals & 3 == 0)
                .then_some("Power up Intake   /   right of the exit");
        }
        if !self.key {
            return Some("Take the west stairs for the access key");
        }
        if g.trip.found & 1 != 0 && self.pump < 2 {
            return Some(if self.pump == 0 {
                "Dismantle the northwest cooling pump"
            } else {
                "Extract the pump rotor   /   Q"
            });
        }
        if g.trip.found == 7 && !self.overloaded {
            return Some(if self.riding {
                "Lift in motion"
            } else if g.pos.y > 5. {
                "Hold Q at the regulator"
            } else {
                "Ride the west lift to the regulator"
            });
        }
        None
    }
    pub fn allows(self, i: usize) -> bool {
        match i {
            0 => self.key,
            1 | 2 => self.pump == 2,
            _ => self.overloaded,
        }
    }
    pub fn action(self, g: &Game) -> Option<Action> {
        let p = g.pos;
        let near =
            |node: Vec3| p.distance(node) < 2.55 && level::visible(p, node, g.access().bare());
        if !self.power && near(SWITCH) {
            return Some(Action::Power);
        }
        if !self.key && p.y >= 4.7 && near(KEY) {
            return Some(Action::Key);
        }
        if self.pump < 2 && near(PUMP) {
            return Some(if self.pump == 0 {
                Action::Cover
            } else {
                Action::Rotor
            });
        }
        if !self.overloaded && p.y > 6.2 && near(REGULATOR) {
            return Some(Action::Overload);
        }
        if self.motor <= 0. && (p.x - LIFT.x).abs() < 1.67 && (p.z - LIFT.z).abs() < 1.67 {
            if (p.y - self.lift - 1.75).abs() < 0.25 {
                return Some(Action::Ride);
            }
            if p.y < 2. && self.lift > 4. {
                return Some(Action::Recall);
            }
        }
        LOGS.iter()
            .enumerate()
            .find_map(|(i, &q)| (self.logs & (1 << i) == 0 && near(q)).then_some(Action::Log(i)))
    }
    pub fn checkpoint(mut self) -> Self {
        self.motor = 0.;
        self.lift = 0.;
        self.riding = false;
        self.charge = 0.;
        self.service = 0.;
        self
    }
    fn move_lift(&mut self, dt: f32) {
        self.motor = (self.motor - dt).max(0.);
        let u = 1. - self.motor / RIDE;
        let y = u * u * (3. - 2. * u);
        self.lift = TOP * if self.down { 1. - y } else { y };
    }
}
pub fn interact(
    g: &mut Game,
    c: &mut Commands,
    a: &AssetServer,
    fx: &Fx,
    keys: &ButtonInput<KeyCode>,
    dt: f32,
) -> bool {
    g.ops.service = (g.ops.service - dt).max(0.);
    let action = g.ops.action(g);
    if action != Some(Action::Overload) || !keys.pressed(KeyCode::KeyQ) {
        g.ops.charge = 0.;
    }
    let Some(action) = action else { return false };
    if action == Action::Overload && keys.pressed(KeyCode::KeyQ) {
        if g.ops.charge == 0. {
            sound(c, a, "surge.ogg");
        }
        g.ops.charge += dt;
        if g.ops.charge >= CHARGE {
            g.ops.overloaded = true;
            g.ops.charge = 0.;
            g.notify("REGULATOR OVERLOADED    /    Bell online", 3.);
            g.boost = 10.;
            fx.overload(c);
        }
        return true;
    }
    if !keys.just_pressed(KeyCode::KeyQ) {
        return false;
    }
    match action {
        Action::Power => {
            g.ops.power = true;
            g.notify("INTAKE ONLINE    /    Find the two signals", 2.5);
            sound(c, a, "engage.ogg");
        }
        Action::Key => {
            g.ops.key = true;
            g.notify("ACCESS KEY    /    Dispatch terminal unlocked", 2.8);
            sound(c, a, "access.ogg");
        }
        Action::Log(i) => {
            g.ops.logs |= 1 << i;
            g.memory = 9 + i;
            g.mode = Mode::Memory;
            sound(c, a, "answer.ogg");
        }
        Action::Cover | Action::Rotor => {
            if g.ops.service > 0. {
                return true;
            }
            g.ops.pump += 1;
            g.ops.service = 0.42;
            sound(c, a, "unbolt.ogg");
            if g.ops.pump == 1 {
                g.notify("Housing removed. Press Q to take the rotor.", 1.4);
            } else {
                g.notify("ROTOR ACQUIRED    /    Memorials online", 2.);
            }
        }
        Action::Ride | Action::Recall => {
            g.ops.down = g.ops.lift > 2.;
            g.ops.riding = action == Action::Ride;
            g.ops.motor = RIDE;
            g.vertical = 0.;
            g.dash_left = 0.;
            sound(c, a, "lift.ogg");
        }
        Action::Overload => {}
    }
    true
}

pub fn stairs(p: Vec3) -> f32 {
    if let h = district::height(p)
        && h > 0.
    {
        return h;
    }
    if (p.x - 196.).abs() > 1.8 || !(-2.0..10.).contains(&p.z) {
        return 0.;
    }
    ((10. - p.z) * 2.).ceil().clamp(0., 16.) * 0.2
}
fn deck(p: Vec3, lift: f32) -> Option<f32> {
    if (p.x - 188.).abs() > 1.85 {
        return None;
    }
    if (-82.0..-73.85).contains(&p.z) {
        Some(TOP)
    } else if (-73.85..=-70.15).contains(&p.z) {
        Some(lift)
    } else {
        None
    }
}
pub fn floor(p: Vec3, lift: f32) -> f32 {
    deck(p, lift)
        .filter(|&y| p.y - 1.75 >= y - 0.29)
        .unwrap_or_else(|| stairs(p))
}
pub fn blocks_ray(p: Vec3, lift: f32) -> bool {
    p.y < stairs(p) || deck(p, lift).is_some_and(|y| p.y < y && p.y >= y - 0.31)
}
fn machine_collision(p: Vec3) -> bool {
    [
        (SWITCH, 1., 0.76),
        (PUMP, 1.62, 1.25),
        (REGULATOR, 1.31, 1.1),
    ]
    .into_iter()
    .any(|(q, w, d)| (q.x - p.x).abs() < w && (q.z - p.z).abs() < d && (q.y - p.y).abs() < 2.6)
}
pub fn walk(g: &mut Game, speed: Vec3, dt: f32, jump: bool) {
    if g.ops.motor > 0. {
        g.ops.move_lift(dt);
        if g.ops.riding {
            g.pos.y = g.ops.lift + 1.75;
            g.ops.riding = g.ops.motor > 0.;
            return;
        }
    }
    let old = floor(g.pos, g.ops.lift);
    if jump && g.pos.y <= old + 1.751 {
        g.vertical = 8.8;
    }
    g.vertical -= 24. * dt;
    let delta = speed * dt;
    let steps = (delta.length() / 0.19).ceil().max(1.) as usize;
    let access = g.access();
    for _ in 0..steps {
        for axis in [Vec3::X, Vec3::Z] {
            let q = g.pos + axis * delta / steps as f32;
            if !machine_collision(q)
                && level::fits(q, 0.63, access)
                && stairs(q) <= g.pos.y - 1.75 + 0.26
            {
                g.pos = q;
                g.pos.y = g.pos.y.max(stairs(q) + 1.75);
            }
        }
    }
    let base = floor(g.pos, g.ops.lift) + 1.75;
    g.pos.y = (g.pos.y + g.vertical * dt).max(base);
    if g.pos.y <= base {
        g.vertical = 0.;
    }
}

#[derive(Component)]
pub enum Machine {
    Breaker,
    Pump,
    Reactor,
    Card,
    Log(usize),
    Door,
    Trail(usize),
}
pub fn setup(
    mut c: Commands,
    a: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    let bar = meshes.add(Cuboid::default());
    let glow = |r, g, b| StandardMaterial {
        emissive: LinearRgba::rgb(r, g, b),
        base_color: Color::BLACK,
        ..default()
    };
    let gold = mats.add(glow(7., 3.4, 0.08));
    let pink = mats.add(glow(6., 0.065, 2.2));
    let red = mats.add(glow(6., 0.012, 0.04));
    let metal = mats.add(Color::srgb(0.11, 0.14, 0.22));
    for (kind, asset, p, y) in [
        (Machine::Breaker, "breaker.glb", SWITCH, 0.),
        (Machine::Pump, "pump.glb", PUMP, 0.),
        (Machine::Reactor, "regulator.glb", REGULATOR, TOP),
    ] {
        c.spawn((
            kind,
            model(&a, asset),
            Transform::from_translation(p.with_y(y)),
        ));
    }
    for (i, p) in LOGS.into_iter().chain([KEY]).enumerate() {
        let card = i == 3;
        c.spawn((
            if card { Machine::Card } else { Machine::Log(i) },
            Transform::from_translation(p),
            Visibility::default(),
        ))
        .with_children(|b| {
            let mut part = |m: &Handle<StandardMaterial>, at: Vec3, size: Vec3| {
                b.spawn((
                    Mesh3d(bar.clone()),
                    MeshMaterial3d(m.clone()),
                    Transform::from_translation(at).with_scale(size),
                ));
            };
            let light = if card { &gold } else { &pink };
            part(&metal, Vec3::ZERO, vec3(0.93, 0.62, 0.14));
            for side in [-1., 1.] {
                part(light, vec3(0., side * 0.31, 0.), vec3(1., 0.05, 0.16));
                part(light, vec3(side * 0.47, 0., 0.), vec3(0.05, 0.64, 0.16));
                for j in 0..if card { 8 } else { 3 } {
                    let n = j as f32;
                    part(
                        light,
                        vec3(
                            if card { -0.31 + n * 0.083 } else { 0. },
                            if card { 0. } else { 0.135 - 0.13 * n },
                            side * 0.082,
                        ),
                        if card {
                            vec3(0.041, 0.16 + 0.21 * (n * 0.82).sin().abs(), 0.033)
                        } else {
                            vec3(0.61 - 0.098 * n, 0.046, 0.02)
                        },
                    );
                }
            }
        });
    }
    c.spawn((
        Machine::Door,
        Visibility::default(),
        Transform::from_xyz(0., 0., 50.),
    ))
    .with_children(|b| {
        for i in -5..=5 {
            b.spawn((
                Mesh3d(bar.clone()),
                MeshMaterial3d(metal.clone()),
                Transform::from_xyz(i as f32 * 0.37, 2.8, 0.).with_scale(vec3(0.34, 5.6, 0.3)),
            ));
            b.spawn((
                Mesh3d(bar.clone()),
                MeshMaterial3d(red.clone()),
                Transform::from_xyz(i as f32 * 0.37, 1.85, 0.18).with_scale(vec3(0.28, 0.11, 0.1)),
            ));
        }
    });
    for i in 0..5 {
        c.spawn((
            Machine::Trail(i),
            Mesh3d(bar.clone()),
            MeshMaterial3d(gold.clone()),
            Transform::from_scale(vec3(0.085, 0.85, 0.085)),
        ));
    }
}

#[allow(clippy::type_complexity)]
pub fn animate(
    g: Res<Game>,
    mut q: Query<(Entity, &Machine, &mut Transform, &mut Visibility)>,
    kids: Query<&Children>,
    mut joints: Query<(&Name, &mut Transform, &mut Visibility), Without<Machine>>,
) {
    let time = g.ambient_time;
    for (e, m, mut t, mut v) in &mut q {
        match *m {
            Machine::Card | Machine::Log(_) => {
                let (p, taken) = match *m {
                    Machine::Log(i) => (LOGS[i], g.ops.logs & (1 << i) != 0),
                    _ => (KEY, g.ops.key),
                };
                *v = if taken {
                    Visibility::Hidden
                } else {
                    Visibility::Visible
                };
                t.translation = p + Vec3::Y * 0.11 * (time * 2.6).sin();
                t.rotation = Quat::from_euler(EulerRot::YXZ, (time * 1.6).sin() * 0.5, 0.14, -0.12);
            }
            Machine::Door => {
                *v = if g.ops.power {
                    Visibility::Hidden
                } else {
                    Visibility::Visible
                }
            }
            Machine::Trail(i) => {
                let (p, done) = match i {
                    0 => (SWITCH + Vec3::Y * 1.58, g.ops.power),
                    1 => (KEY + Vec3::Y * 1.12, g.ops.key),
                    2 => (PUMP + Vec3::Y * 1.83, g.ops.pump == 2),
                    3 => (LIFT.with_y(g.ops.lift + 1.08), g.ops.overloaded),
                    _ => (REGULATOR + Vec3::Y * 1.87, g.ops.overloaded),
                };
                *v = if done {
                    Visibility::Hidden
                } else {
                    Visibility::Visible
                };
                t.translation = p + Vec3::Y * 0.15 * (time * 3.).sin();
                t.rotation = Quat::from_rotation_z(TAU / 8.);
                t.scale = vec3(0.31, 0.31, 0.31);
            }
            _ => {
                for child in kids.iter_descendants(e) {
                    let Ok((name, mut joint, mut vis)) = joints.get_mut(child) else {
                        continue;
                    };
                    match name.as_str() {
                        "Switch" => {
                            joint.rotation =
                                Quat::from_rotation_x(if g.ops.power { 1.64 } else { 0. })
                        }
                        "Housing" => {
                            let off = if g.ops.pump == 0 {
                                0.
                            } else if g.ops.pump == 1 {
                                1. - g.ops.service / 0.42
                            } else {
                                1.
                            };
                            joint.translation.z = 0.78 + off * 0.56;
                            joint.scale = Vec3::splat((1. - off * off).max(0.001));
                            *vis = if off >= 1. {
                                Visibility::Hidden
                            } else {
                                Visibility::Inherited
                            }
                        }
                        "Rotor" => {
                            let off = if g.ops.pump == 2 {
                                1. - g.ops.service / 0.42
                            } else {
                                0.
                            };
                            joint.translation.z = 0.54 + off * 0.78;
                            joint.scale = Vec3::splat((1. - off * off).max(0.001));
                            *vis = if off >= 1. {
                                Visibility::Hidden
                            } else {
                                Visibility::Inherited
                            };
                            joint.rotation = Quat::from_rotation_z(time * 2.6);
                        }
                        "Coil" => {
                            joint.rotation =
                                Quat::from_rotation_y(time * 1.64 + g.ops.charge * 11.);
                            joint.scale = Vec3::splat(if g.ops.overloaded {
                                0.48
                            } else {
                                1. + 0.095 * g.ops.charge
                            });
                        }
                        _ => {}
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
    fn step_up_from_south_then_drop_to_the_concourse() {
        let mut g = Game {
            pos: vec3(196., 1.75, 10.1),
            ..default()
        };
        let mut top = 0.;
        for _ in 0..35 {
            walk(&mut g, Vec3::NEG_Z * 8.5, 1. / 30., false);
            top = g.pos.y;
        }
        assert!((top - 4.95).abs() < 0.01);
        assert_eq!(g.ops.action(&g), Some(Action::Key));
        for _ in 0..30 {
            walk(&mut g, Vec3::X * 8.5, 1. / 30., false);
        }
        assert_eq!(g.pos.y, 1.75);
    }
    #[test]
    fn ride_both_ways_and_recall_after_dropping() {
        let mut g = Game {
            pos: LIFT.with_y(1.75),
            ..default()
        };
        assert_eq!(g.ops.action(&g), Some(Action::Ride));
        g.ops.motor = RIDE;
        g.ops.riding = true;
        for _ in 0..80 {
            walk(&mut g, Vec3::ZERO, 1. / 30., false);
        }
        assert_eq!(g.pos.y, TOP + 1.75);
        for _ in 0..24 {
            walk(&mut g, Vec3::NEG_Z * 8., 1. / 30., false);
        }
        assert_eq!(g.ops.action(&g), Some(Action::Overload));
        g.pos = LIFT.with_y(1.75);
        assert_eq!(g.ops.action(&g), Some(Action::Recall));
        g.ops.down = true;
        g.ops.motor = RIDE;
        for _ in 0..80 {
            walk(&mut g, Vec3::ZERO, 1. / 30., false);
        }
        assert_eq!(g.ops.lift, 0.);
        assert_eq!(g.pos.y, 1.75);
    }
    #[test]
    fn switch_opens_intake_and_machines_cannot_be_skipped() {
        let mut g = Game::default();
        let p = vec3(0., 1.75, 52.);
        assert!(!level::visible(p, p - Vec3::Z * 4., g.access()));
        g.ops.power = true;
        assert!(level::visible(p, p - Vec3::Z * 4., g.access()));
        g.signals = 3;
        g.pos = journey::POINTS[0];
        assert_eq!(g.nearby(), None);
        g.ops.key = true;
        assert_eq!(g.nearby(), None);
        g.net.active = (1 << 12) | (1 << 13);
        assert_eq!(g.nearby(), Some(4));
        g.trip.found = 1;
        g.pos = journey::POINTS[1];
        assert_eq!(g.nearby(), None);
        g.ops.pump = 1;
        assert_eq!(g.nearby(), None);
        g.ops.pump = 2;
        assert_eq!(g.nearby(), Some(5));
        g.trip.found = 7;
        g.pos = journey::POINTS[3];
        assert_eq!(g.nearby(), None);
        g.ops.overloaded = true;
        assert_eq!(g.nearby(), Some(7));
    }
    #[test]
    fn operator_progress_survives_death_and_gates_are_ordered() {
        let mut g = Game {
            pos: vec3(200., 1.75, -68.),
            signals: 7,
            ..default()
        };
        assert!(!g.ops.allows(0) && !g.ops.allows(1) && !g.ops.allows(3));
        g.ops = Ops {
            logs: 7,
            key: true,
            power: true,
            pump: 2,
            lift: TOP,
            ..default()
        };
        g.trip.found = 7;
        g.retry();
        assert!(g.ops.allows(0) && g.ops.allows(1) && !g.ops.allows(3));
        assert!(g.has_recording(9) && g.has_recording(10) && g.has_recording(11));
        assert_eq!(g.ops.lift, 0.);
    }
}

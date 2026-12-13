//! The second half of the call contains a train announcement. Follow it into
//! Mara's memories, then bring the outcome back to the cathedral.
use super::*;
use Kind::{Hound, Oracle, Sentinel};
use std::f32::consts::TAU;

pub const POINTS: [Vec3; 4] = [
    vec3(200., 1.52, -9.),
    vec3(188., 1.52, -40.),
    vec3(212., 1.52, -40.),
    vec3(200., 1.52, -89.),
];
pub const DURATION: f32 = 8.;
const RADIUS: f32 = 5.;
#[derive(Clone, Copy, Default)]
pub struct Journey {
    pub found: u8,
    pub broadcast: bool,
    pub elapsed: f32,
    pub rescued: bool,
    pub entered: u8,
}

impl Journey {
    pub fn checkpoint(self) -> Vec3 {
        let z = match self.found {
            0 => 11.5,
            7 => -68.5,
            _ => -28.6,
        };
        vec3(200., 1.75, z)
    }
    pub fn task(self) -> &'static str {
        if self.broadcast {
            return "Stay inside the gold ring";
        }
        match self.found {
            0 => "Find the clock and read the log   /   TAB",
            1 => "Find both memories beneath the tree   /   TAB",
            3 => "Find the east memory   /   TAB",
            5 => "Find the west memory   /   TAB",
            _ => "Follow the bridge to the bell   /   TAB",
        }
    }
    pub fn available(self, i: usize) -> bool {
        match i {
            0 => self.found == 0,
            1 | 2 => self.found & 1 != 0 && self.found & (1 << i) == 0,
            _ => self.found == 7 && !self.broadcast,
        }
    }
    pub fn nearby(self, p: Vec3, access: level::Doors) -> Option<usize> {
        POINTS
            .iter()
            .enumerate()
            .position(|(i, &node)| {
                self.available(i) && p.distance(node) < 2.85 && level::visible(p, node, access)
            })
            .map(|i| 4 + i)
    }
    pub fn in_ring(p: Vec3) -> bool {
        p.xz().distance(POINTS[3].xz()) <= RADIUS
    }
    fn tick(&mut self, p: Vec3, dt: f32) {
        if self.broadcast && Self::in_ring(p) {
            self.elapsed = (self.elapsed + dt).min(DURATION);
            if self.elapsed >= DURATION {
                self.broadcast = false;
                self.rescued = true;
            }
        }
    }
}

impl Game {
    pub fn in_transit(&self) -> bool {
        self.pos.x > 100.
    }
    pub fn access(&self) -> level::Doors {
        use level::Passage::*;
        let path = if self.in_transit() {
            if self.trip.found == 0 {
                Locked
            } else if self.trip.found == 7 && self.ops.pump == 2 {
                Open
            } else {
                Garden
            }
        } else if self.open() {
            Open
        } else {
            Locked
        };
        level::Doors {
            path,
            power: self.ops.power || self.signals & 3 != 0,
            intact: self.field.intact,
            lift: self.ops.lift,
        }
    }
    pub fn travel(&mut self, going: bool) {
        self.net.goal = None;
        self.net.last = None;
        self.ops = self.ops.checkpoint();
        self.pos = if going {
            self.trip.checkpoint()
        } else {
            vec3(0., 1.75, 32.)
        };
        self.yaw = 0.;
        self.pitch = 0.;
        self.velocity = Vec3::ZERO;
        self.vertical = 0.;
        self.dash_left = 0.;
        self.dash = 0.;
        self.hurt = 0.;
        self.cool = [0.; 3];
        self.hit = 0.;
        self.kick = 0.;
        self.scare = 0.;
        self.blade = 0.;
        self.hp = 100;
        self.arc = 3;
        self.reinforcements = [None; 2];
        self.encounters = 15;
        self.start_scene(if going {
            SceneId::Passage
        } else {
            SceneId::Gate
        });
    }
}

pub fn advance(c: &mut Commands, g: &mut Game, a: &AssetServer, cast: &combat::Cast, dt: f32) {
    let p = g.pos;
    let mut wave = |group: &[(Kind, i32, i32)]| {
        for (slot, &(kind, x, z)) in group.iter().enumerate() {
            combat::spawn(c, cast, kind, level::world(ivec2(50 + x, z)), slot);
        }
    };
    if g.trip.entered & 1 == 0 && p.z < 7. && g.trip.found == 0 {
        g.trip.entered |= 1;
        wave(&[(Sentinel, 0, -2), (Hound, -3, 0), (Hound, 3, -1)]);
        sound(c, a, "growl.ogg");
        g.notify(
            "DISPATCH    /    Train 09. Forty-six passengers missing.",
            3.8,
        );
    } else if g.trip.entered & 2 == 0 && p.z < -26. && g.trip.found != 7 {
        g.trip.entered |= 2;
        sound(c, a, "answer.ogg");
        g.notify(
            "MARA    /    Remember the tree we climbed to hear the trains?",
            4.2,
        );
    } else if g.trip.entered & 4 == 0 && p.z < -66. {
        g.trip.entered |= 4;
        wave(&[(Oracle, -2, -21), (Sentinel, 2, -22), (Hound, 0, -20)]);
        sound(c, a, "whisper.ogg");
        g.notify(
            "WARDEN    /    Every name you send will cost me a voice.",
            3.8,
        );
    } else if g.trip.broadcast {
        if g.trip.entered & 8 == 0 {
            g.trip.entered |= 8;
            wave(&[(Hound, -2, -19), (Sentinel, 1, -17)]);
            sound(c, a, "growl.ogg");
        } else if g.trip.elapsed > 3.8 && g.trip.entered & 16 == 0 {
            g.trip.entered |= 16;
            wave(&[(Hound, 2, -21), (Oracle, -1, -18)]);
            sound(c, a, "whisper.ogg");
        }
        g.trip.tick(p, dt);
        if g.trip.rescued {
            g.mode = Mode::Memory;
            g.memory = 8;
            sound(c, a, "answer.ogg");
        }
    }
}

#[derive(Component)]
pub enum Prop {
    Gate(u8),
    Marker(usize),
    Timer,
    Tick(usize),
}
#[derive(Component)]
pub struct Ambience(usize);

pub fn setup(
    mut c: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    a: Res<AssetServer>,
) {
    let mut city = City::default();
    let id = Quat::IDENTITY;
    let glow = |r, g, b| StandardMaterial {
        base_color: Color::BLACK,
        emissive: LinearRgba::rgb(r, g, b),
        ..default()
    };
    let palette = [
        mats.add(Color::srgb(0.034, 0.04, 0.093)),
        mats.add(Color::srgb(0.15, 0.18, 0.24)),
        mats.add(glow(0.035, 4., 6.)),
        mats.add(glow(7., 2.4, 0.06)),
        mats.add(glow(8., 0.045, 0.19)),
        mats.add(glow(0.25, 0.05, 0.8)),
    ];
    for (i, file) in ["platform.ogg", "garden.ogg", "belfry.ogg"]
        .into_iter()
        .enumerate()
    {
        c.spawn((
            Ambience(i),
            AudioPlayer::new(a.load(file)),
            PlaybackSettings::LOOP.with_volume(Volume::Linear(0.)),
        ));
    }
    // Windowless maintenance passage, then an exposed catwalk above the storm.
    for (z, roof) in [(-20., true), (-60., false)] {
        let trim = if roof { 2 } else { 3 };
        city.block(0, vec3(200., -0.31, z), vec3(4., 0.54, 12.), id);
        if roof {
            city.block(0, vec3(200., 5.82, z), vec3(4., 0.44, 12.), id);
        }
        for i in 0..12 {
            let d = z - 5.5 + i as f32;
            city.block(1, vec3(200., -0.105, d), vec3(3.88, 0.21, 0.97), id);
            for sign in [-1., 1.] {
                let x = 200. + sign * 1.92;
                city.block(
                    trim,
                    vec3(x - sign * 0.36, 0.012, d),
                    vec3(0.046, 0.023, 0.93),
                    id,
                );
                if roof {
                    city.block(0, vec3(x + 0.16 * sign, 2.8, d), vec3(0.28, 5.6, 1.), id);
                    city.block(1, vec3(x, 2.8, d), vec3(0.14, 5.58, 0.14), id);
                    if i % 3 == 0 {
                        city.block(
                            trim,
                            vec3(x - sign * 0.095, 3.3, d),
                            vec3(0.063, 2.65, 0.08),
                            id,
                        );
                        city.block(2, vec3(200., 5.52, d), vec3(3.82, 0.08, 0.085), id);
                    }
                } else {
                    city.block(1, vec3(x, 0.42, d), vec3(0.14, 1., 0.105), id);
                    city.block(trim, vec3(x, 0.93, d), vec3(0.063, 0.046, 1.), id);
                    city.block(0, vec3(x, -0.94, d), vec3(0.25, 1.8, 1.), id);
                }
            }
        }
    }
    city.finish(&mut c, &mut meshes, &palette);
    let bar = meshes.add(Cuboid::default());
    let ring = meshes.add(Torus::new(0.97, 1.));
    for (bit, z) in [(1, -14.), (7, -54.)] {
        c.spawn((
            Prop::Gate(bit),
            Transform::from_xyz(200., 0., z),
            Visibility::default(),
        ))
        .with_children(|b| {
            for j in -6i32..=6 {
                let x = j as f32 * 0.3;
                b.spawn((
                    Mesh3d(bar.clone()),
                    MeshMaterial3d(palette[0].clone()),
                    Transform::from_xyz(x, 2.8, 0.).with_scale(vec3(0.28, 5.6, 0.33)),
                ));
                b.spawn((
                    Mesh3d(bar.clone()),
                    MeshMaterial3d(palette[4].clone()),
                    Transform::from_xyz(x, 2.36, 0.185).with_scale(vec3(
                        0.048,
                        3.18 - 0.36 * j.abs() as f32,
                        0.052,
                    )),
                ));
            }
        });
    }
    let gem = meshes.add(Sphere::new(0.27).mesh().ico(0).unwrap());
    for (i, p) in POINTS.into_iter().enumerate() {
        let tint = palette[if i == 1 { 2 } else { 3 }].clone();
        c.spawn((
            Prop::Marker(i),
            Visibility::default(),
            Transform::from_translation(p),
        ))
        .with_children(|b| {
            b.spawn((Mesh3d(gem.clone()), MeshMaterial3d(tint.clone())));
            for j in 0..2 {
                let q = Quat::from_euler(EulerRot::YXZ, j as f32 * TAU / 4., 0., TAU / 8.);
                for k in 0..4 {
                    let r = q * Quat::from_rotation_z(TAU * k as f32 / 4.);
                    b.spawn((
                        Mesh3d(bar.clone()),
                        MeshMaterial3d(tint.clone()),
                        Transform::from_translation(r * Vec3::Y * 0.52)
                            .with_rotation(r)
                            .with_scale(vec3(1.04, 0.042, 0.042)),
                    ));
                }
            }
        });
    }
    let middle = POINTS[3].with_y(0.067);
    c.spawn((
        Prop::Timer,
        Mesh3d(ring),
        MeshMaterial3d(palette[3].clone()),
        Visibility::Hidden,
        Transform::from_translation(middle).with_scale(Vec3::splat(RADIUS)),
    ));
    for i in 0..46 {
        let r = Quat::from_rotation_y(TAU * i as f32 / 46.);
        c.spawn((
            Prop::Tick(i),
            Mesh3d(bar.clone()),
            MeshMaterial3d(palette[2].clone()),
            Visibility::Hidden,
            Transform::from_translation(middle + r * Vec3::Z * 4.65)
                .with_rotation(r)
                .with_scale(vec3(0.22, 0.06, 0.38)),
        ));
    }
}

pub fn animate(
    g: Res<Game>,
    time: Res<Time>,
    mut nodes: Query<(&Prop, &mut Transform, &mut Visibility)>,
    mut mix: Query<(&Ambience, &mut AudioSink)>,
) {
    let t = g.ambient_time;
    for (part, mut p, mut v) in &mut nodes {
        let show = match *part {
            Prop::Gate(bits) => g.trip.found & bits != bits || bits == 7 && g.ops.pump < 2,
            Prop::Marker(i) => {
                p.translation.y = 1.5 + 0.12 * (t * 2.1).sin();
                p.rotation = Quat::from_rotation_y(t * 1.4);
                g.net.count(true) >= 2 && g.trip.available(i) && g.ops.allows(i)
            }
            Prop::Timer => g.trip.broadcast,
            Prop::Tick(i) => g.trip.broadcast && i < g.trip.sent(),
        };
        *v = if show && g.in_transit() {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
    }
    let area = if g.pos.z > -20. {
        0
    } else if g.pos.z > -60. {
        1
    } else {
        2
    };
    let station = g.in_transit() && district::index(level::cell(g.pos)).is_none();
    for (ambience, mut sink) in &mut mix {
        let target = if station && ambience.0 == area {
            music::ambience(&g)
        } else {
            0.
        };
        music::fade(&mut sink, target, time.delta_secs());
    }
}
impl Journey {
    pub fn sent(self) -> usize {
        (46. * self.elapsed / DURATION).floor() as usize
    }
}

impl Game {
    pub fn has_recording(&self, page: usize) -> bool {
        match page {
            0..=2 => self.signals & (1 << page) != 0,
            4..=6 => self.trip.found & (1 << (page - 4)) != 0,
            9..=11 => self.ops.logs & (1 << (page - 9)) != 0,
            8 => self.trip.found == 7 && !self.in_transit(),
            _ => false,
        }
    }
    pub fn recording(&self, back: bool) -> Option<usize> {
        (1..=12)
            .map(|i| (self.memory + if back { 12 - i } else { i }) % 12)
            .find(|&page| self.has_recording(page))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn broadcast_only_counts_time_inside_the_ring() {
        let mut trip = Journey {
            found: 7,
            broadcast: true,
            ..default()
        };
        trip.tick(POINTS[3], 4.);
        trip.tick(POINTS[3] + Vec3::Z * 9., 12.);
        assert_eq!(trip.sent(), 23);
        assert!(!trip.rescued);
        trip.tick(POINTS[3], 4.01);
        assert_eq!(trip.sent(), 46);
        assert!(trip.rescued && !trip.broadcast);
    }
    #[test]
    fn both_orders_unlock_the_bell_and_retry_preserves_each_clue() {
        for order in [[0, 1, 2], [0, 2, 1]] {
            let mut g = Game {
                signals: 3,
                ..default()
            };
            g.travel(true);
            for i in order {
                assert!(g.trip.available(i));
                assert!(!g.trip.available(3));
                g.trip.found |= 1 << i;
                g.retry();
                assert!(g.in_transit());
                assert!(!g.trip.available(i));
                assert!(level::fits(g.pos, 0.63, g.access()));
            }
            assert!(g.trip.available(3));
            g.trip.rescued = true;
            g.travel(false);
            g.retry();
            assert!(g.trip.rescued && g.has_recording(8) && !g.in_transit());
        }
    }
    #[test]
    fn journal_wraps_and_skips_unseen_pages() {
        let mut g = Game::default();
        assert!(g.recording(false).is_none());
        g.signals = 3;
        g.trip.found = 1;
        g.memory = 1;
        assert_eq!(g.recording(false), Some(4));
        g.memory = 4;
        assert_eq!(g.recording(false), Some(0));
        g.memory = 0;
        assert_eq!(g.recording(true), Some(4));
    }
}

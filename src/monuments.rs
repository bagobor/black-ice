//! Six suspended landmarks above the cathedral routes. All fittings stay
//! above the player and each moving assembly shares one mesh per material.
use super::*;
use bevy::mesh::PrimitiveTopology;
use std::f32::consts::{PI, TAU};

const IRON: usize = 0;
const BRASS: usize = 1;
const BONE: usize = 2;
const FIRE: usize = 3;
const GOLD: usize = 4;
const VIOLET: usize = 5;
const ICE: usize = 6;
const RUBY: usize = 7;
const GLINT: usize = 8;
const INDIGO: usize = 10;
const VOID: usize = 11;
type Finishes = [Handle<StandardMaterial>; 12];

#[derive(Component)]
pub struct Spindle {
    axis: Vec3,
    speed: f32,
    home: Vec3,
}

fn radial(i: usize, n: usize) -> Vec3 {
    let a = TAU * i as f32 / n as f32;
    vec3(a.cos(), 0., a.sin())
}
fn dial(i: usize, n: usize) -> Vec3 {
    let p = radial(i, n);
    vec3(p.x, p.z, 0.)
}

#[derive(Default)]
struct Assembly([Vec<[f32; 3]>; 12]);

impl Assembly {
    // A faceted frustum. A zero radius at either end makes a point.
    fn taper(&mut self, m: usize, a: Vec3, b: Vec3, r: f32, s: f32, n: usize) {
        let d = (b - a).normalize();
        let u = d.any_orthonormal_vector();
        let v = d.cross(u);
        let ring = |i| {
            let p = radial(i, n);
            u * p.x + v * p.z
        };
        let mut tri = |a: Vec3, b: Vec3, c: Vec3| self.0[m].extend([a, b, c].map(|p| p.to_array()));
        for i in 0..n {
            let (l, h) = (ring(i), ring((i + 1) % n));
            let (p, q, t, k) = (a + l * r, a + h * r, b + l * s, b + h * s);
            if r > 0. {
                tri(a, q, p);
                tri(p, q, t);
            }
            if s > 0. {
                tri(b, t, k);
                tri(t, q, k);
            }
        }
    }
    fn rod(&mut self, m: usize, a: Vec3, b: Vec3, r: f32) {
        self.taper(m, a, b, r, r, 5);
    }
    fn hoop(&mut self, m: usize, r: f32, z: f32, width: f32, n: usize) {
        let p = |i| dial(i, n) * r + Vec3::Z * z;
        for i in 0..n {
            self.rod(m, p(i), p(i + 1), width);
        }
    }
    fn spin(
        self,
        c: &mut Commands,
        meshes: &mut Assets<Mesh>,
        colors: &Finishes,
        home: Vec3,
        axis: Vec3,
        speed: f32,
    ) {
        c.spawn((
            Spindle { axis, speed, home },
            Transform::from_translation(home),
            Visibility::default(),
        ))
        .with_children(|group| {
            for (vertices, material) in self.0.into_iter().zip(colors) {
                if vertices.is_empty() {
                    continue;
                }
                let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, default())
                    .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vertices);
                mesh.compute_flat_normals();
                group.spawn((Mesh3d(meshes.add(mesh)), MeshMaterial3d(material.clone())));
            }
        });
    }
}

fn foundry() -> Assembly {
    let mut f = Assembly::default();
    let y = Vec3::Y;
    for (m, lo, hi, r, s) in [
        (IRON, -6., -5.6, 2.6, 3.2),
        (FIRE, -5.58, -5.51, 2.7, 2.9),
        (GOLD, -5.5, -2.26, 0.21, 0.43),
        (BRASS, -2.3, -1.84, 0.83, 1.1),
        (IRON, -1.85, 0.1, 1.1, 3.75),
        (FIRE, 0.11, 3.81, 3.58, 3.3),
        (IRON, 3.8, 5., 3.8, 2.8),
        (BRASS, 5., 5.4, 2.84, 2.73),
        (FIRE, 5.4, 5.55, 2.51, 2.41),
    ] {
        f.taper(m, y * lo, y * hi, r, s, 16);
    }
    for i in 0..16 {
        let d = radial(i, 16);
        f.taper(IRON, d * 3.61, d * 3.29 + y * 3.87, 0.65, 0.57, 6);
        f.rod(BRASS, d * 4.13, d * 3.74 + y * 3.9, 0.083);
        f.taper(
            FIRE,
            d * 1.45 - y * 5.6,
            d * 2.4 - y * (4.7 + (i as f32 * 1.63).sin() * 0.8),
            0.125,
            0.,
            4,
        );
        if i % 2 == 0 {
            let high = y * (5.75 + (i % 5) as f32 * 0.36);
            let stack = d * 2.36 + high;
            f.taper(IRON, d * 2.36 + y * 4.4, stack, 0.47, 0.36, 8);
            f.rod(FIRE, stack, stack + y * 0.14, 0.34);
            f.rod(IRON, d * 3.18 + y * 3.3, d * 5.06 + y * 4.22, 0.44);
            f.rod(IRON, d * 5.06 + y * 4.22, d * 5.16 - y * 0.56, 0.41);
            f.rod(BRASS, d * 5.16 - y * 0.56, d * 2.8 - y * 0.7, 0.39);
            f.rod(FIRE, d * 5.13 + y * 0.45, d * 5.13 + y * 0.61, 0.48);
        }
    }
    f
}

fn corona() -> Assembly {
    let mut star = Assembly::default();
    star.hoop(GOLD, 4.19, 0., 0.15, 72);
    star.hoop(FIRE, 4.63, 0., 0.049, 72);
    for i in 0..64 {
        let d = dial(i, 64);
        let bend = Vec3::Z.cross(d);
        let len = if i % 8 == 0 {
            8.74
        } else {
            5.6 + 1.23 * (i as f32 * 1.7).sin().abs()
        };
        let root = d * 4.47;
        star.taper(
            if i % 2 == 0 { GOLD } else { BRASS },
            root,
            d * len + bend * 0.86,
            if i % 8 == 0 { 0.4 } else { 0.13 },
            0.,
            4,
        );
        if i % 4 == 0 {
            star.rod(GLINT, d * 6.35, d * 6.7, 0.049);
        }
    }
    star
}

fn reliquary() -> Assembly {
    let mut shrine = Assembly::default();
    shrine.hoop(BRASS, 6.48, 0., 0.25, 48);
    shrine.hoop(GOLD, 6.09, 0., 0.051, 48);
    for i in 0..24 {
        let d = dial(i, 24);
        for s in [-1., 1.] {
            let root = d * 6.53 + Vec3::Z * s * 0.22;
            let bend = d * 7.02 + Vec3::Z * s * 1.89;
            let fang = d * 6.2 + Vec3::Z * s * 3.4;
            shrine.taper(BONE, root, bend, 0.19, 0.33, 6);
            shrine.taper(BONE, bend, fang, 0.33, 0., 6);
            shrine.rod(RUBY, root, bend - d * 0.3, 0.067);
        }
    }
    shrine
}

fn dynamo() -> Assembly {
    let mut engine = Assembly::default();
    for z in [-1.24, 1.24] {
        engine.hoop(IRON, 5.7, z, 0.34, 40);
        engine.hoop(ICE, 5.37, z, 0.097, 48);
        engine.hoop(GLINT, 1.35, z, 0.093, 32);
    }
    for i in 0..20 {
        let d = dial(i, 20);
        let bend = Vec3::Z.cross(d);
        let a = d * 1.7 - Vec3::Z * 0.33;
        let b = d * 4.77 + bend * 1.73 + Vec3::Z * 0.5;
        engine.taper(INDIGO, a, b, 0.21, 0.74, 4);
        engine.rod(ICE, a - bend * 0.1, b - bend * 0.56, 0.069);
        let tip = d * 6.25;
        engine.rod(BRASS, tip - Vec3::Z * 1.36, tip + Vec3::Z * 1.36, 0.26);
        engine.rod(ICE, tip - Vec3::Z * 0.71, tip + Vec3::Z * 0.71, 0.31);
    }
    for s in [-1., 1.] {
        engine.taper(IRON, Vec3::ZERO, Vec3::Z * s * 1.3, 1.92, 1.1, 12);
        engine.taper(ICE, Vec3::Z * s * 1.32, Vec3::Z * s * 3.5, 1.14, 0., 8);
    }
    engine
}

fn crown() -> Assembly {
    let mut relic = Assembly::default();
    for i in 0..12 {
        let d = radial(i, 12);
        let e = radial(i + 1, 12);
        let y = Vec3::Y;
        let a = d * 5.3;
        let b = e * 5.3;
        for (m, h, w) in [
            (BRASS, -1.1, 0.3),
            (RUBY, -0.74, 0.095),
            (IRON, -0.19, 0.5),
            (GOLD, 0.36, 0.099),
        ] {
            relic.rod(m, a + y * h, b + y * h, w);
        }
        let peak = d * 7.1 + y * if i % 2 == 0 { 7.4 } else { 5. };
        relic.taper(IRON, a, peak, 0.87, 0., 6);
        relic.taper(RUBY, a + d * 0.92, peak, 0.23, 0., 4);
        let keystone = (a + b) * 0.56 + y * 2.41;
        for foot in [a, b] {
            relic.rod(BRASS, foot, keystone, 0.146);
            relic.rod(RUBY, foot - y * 0.35, keystone - y * 0.38, 0.075);
        }
        let gem = (a + b) * 0.58;
        relic.taper(RUBY, gem - y * 1.26, gem, 0., 0.48, 5);
        relic.taper(RUBY, gem, gem + y * 1.36, 0.48, 0., 5);
        relic.taper(BRASS, a - y * 1.11, a * 0.76 - y * 3.26, 0.34, 0., 5);
    }
    relic
}

pub fn setup(
    mut c: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    a: Res<AssetServer>,
) {
    let surface = |r, g, b, metallic| StandardMaterial {
        base_color: Color::srgb(r, g, b),
        metallic,
        perceptual_roughness: 0.36,
        ..default()
    };
    let glow = |r, g, b| StandardMaterial {
        base_color: Color::BLACK,
        emissive: LinearRgba::rgb(r, g, b),
        ..default()
    };
    let colors = [
        surface(0.12, 0.15, 0.22, 0.63),
        surface(0.89, 0.49, 0.15, 0.55),
        surface(0.89, 0.86, 0.76, 0.18),
        glow(8., 0.52, 0.033),
        glow(5.7, 3.1, 0.21),
        glow(2.12, 0.045, 5.64),
        glow(0.01, 4.8, 7.),
        glow(9., 0.018, 0.107),
        glow(6., 7., 9.),
        StandardMaterial {
            emissive: LinearRgba::rgb(0.49, 0.013, 1.56),
            ..surface(0.54, 0.24, 0.83, 0.37)
        },
        StandardMaterial {
            emissive: LinearRgba::rgb(0.014, 0.28, 0.57),
            ..surface(0.08, 0.24, 0.52, 0.46)
        },
        StandardMaterial {
            unlit: true,
            fog_enabled: false,
            base_color: Color::BLACK,
            ..default()
        },
    ]
    .map(|m| mats.add(m));
    let origin = |id, y| level::world(district::center(id)).with_y(y);
    let mut trim = arena::City::default();
    for (id, h, axis, speed, accent, construction) in [
        (0, 12., Vec3::Y, 0.16, FIRE, foundry()),
        (4, 14.8, Vec3::Z, 0.095, GOLD, corona()),
        (6, 13.55, Vec3::Z, -0.071, RUBY, reliquary()),
        (8, 12.9, Vec3::Z, 0.685, ICE, dynamo()),
        (10, 10.2, Vec3::Y, 0.117, RUBY, crown()),
    ] {
        let anchor = origin(id, h);
        construction.spin(&mut c, &mut meshes, &colors, anchor, axis, speed);
        for i in 0..24 {
            let d = radial(i, 24);
            let p = anchor + d * 8.31;
            let q = p.with_y(5.9 + (i % 3) as f32 * 0.33);
            let end = q + Vec3::Y * if i % 4 == 0 { 2.8 } else { 0.72 };
            trim.bar(accent, q, end, 0.061);
            trim.block(BRASS, q, Vec3::splat(0.18), Quat::IDENTITY);
        }
        let color = match accent {
            VIOLET => Color::srgb(0.72, 0.13, 1.),
            ICE => Color::srgb(0.035, 0.79, 1.),
            RUBY => Color::srgb(1., 0.047, 0.097),
            _ => Color::srgb(1., 0.41, 0.07),
        };
        c.spawn((
            PointLight {
                color,
                intensity: 58000.,
                range: 13.,
                ..default()
            },
            Transform::from_translation(anchor - Vec3::Y * 4.35),
        ));
    }
    trim.finish(&mut c, &mut meshes, &colors);
    let center = origin(4, 14.8);
    c.spawn((
        Mesh3d(meshes.add(Sphere::new(4.12))),
        MeshMaterial3d(colors[VOID].clone()),
        Transform::from_translation(center),
    ));
    let mut magnet = Assembly::default();
    magnet.hoop(FIRE, 6.45, 0., 0.067, 64);
    magnet.hoop(GOLD, 6.96, 0., 0.041, 64);
    magnet.spin(
        &mut c,
        &mut meshes,
        &colors,
        center,
        vec3(0.5, 0.87, 0.).normalize(),
        -0.27,
    );
    for side in [-1., 1.] {
        c.spawn((
            model(&a, "ice.glb"),
            Transform::from_translation(origin(6, 13.55) + Vec3::Z * side * 1.84)
                .with_rotation(Quat::from_rotation_y(if side > 0. { 0. } else { PI }))
                .with_scale(Vec3::splat(4.34)),
        ));
    }
    // Three phase-shifted arcs interlock above the turbine's axle.
    let mut current = Assembly::default();
    for i in 0..3 {
        let rot = Quat::from_rotation_y(i as f32 * TAU / 3.);
        let mut a = vec3(0., 0., 0.);
        for j in 0..=11 {
            let t = j as f32 / 11.;
            let p = rot
                * vec3(
                    2.5 + (PI * t).sin() * 4.2 + 0.16 * (t * 66.).cos(),
                    (t - 0.5) * 5.,
                    0.18 * (t * 109.).sin(),
                );
            if j != 0 {
                current.rod(GLINT, a, p, 0.042);
            }
            a = p;
        }
    }
    current.spin(&mut c, &mut meshes, &colors, origin(8, 12.9), Vec3::Y, 1.42);
}

pub fn animate(g: Res<Game>, mut moving: Query<(&Spindle, &mut Transform)>) {
    for (spin, mut t) in &mut moving {
        let time = g.ambient_time;
        t.rotation = Quat::from_axis_angle(spin.axis, time * spin.speed);
        t.translation.y = spin.home.y + 0.16 * (time * 1.16).sin();
    }
}

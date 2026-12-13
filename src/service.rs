//! Service Veins. Paired intake doglegs lead into a maze of pump galleries.
use super::*;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, TAU};

pub const MAP: [&str; 17] = [
    ".#############.",
    "....#.....#....",
    "##.~#.###.#..##",
    "#.....#.#...~.#",
    "#.##.~..#.###.#",
    "#.#####.#.....#",
    "#.....#.###.#.#",
    "###.#...#...#.#",
    "....###.##.##..",
    "#.#...#.#.....#",
    "#.#.#.###.~.#.#",
    "#.###.....###.#",
    "#...#####.###.#",
    "#.......#...~.#",
    "#.##.~..###.###",
    "#.....#.....###",
    "#######.#######",
];

pub const GOAL: IVec2 = ivec2(-2, 5);
pub const VIEW: (Vec3, Vec3) = (vec3(0.24, 1.68, -1.05), vec3(0., 1.90, 5.75));
pub const CEILING: f32 = 4.5;

const DARK: usize = 0;
const IRON: usize = 1;
const DECK: usize = 2;
const RUST: usize = 3;
const YELLOW: usize = 4;
const SODIUM: usize = 5;
const COAL: usize = 6;
const STOP: usize = 7;
const WHITE: usize = 8;
const COOL: usize = 9;
const LINE: usize = 10;
const ID: Quat = Quat::IDENTITY;

#[derive(Component)]
pub enum Moving {
    Rotor(Quat, f32),
    Arc(f32),
    Leak(Vec3, f32),
    Lamp(f32),
}

fn drum(r: f32, h: f32) -> Mesh {
    Mesh::from(Cylinder::new(r, h))
}

fn ventilator() -> Mesh {
    let mut rotor =
        drum(0.26, 0.17).transformed_by(Transform::from_rotation(Quat::from_rotation_x(FRAC_PI_2)));
    for i in 0..9 {
        let turn = Quat::from_rotation_z(i as f32 * TAU / 9.);
        let blade = Mesh::from(Cuboid::new(0.355, 1.02, 0.071)).transformed_by(
            Transform::from_translation(turn * Vec3::Y * 0.73)
                .with_rotation(turn * Quat::from_rotation_z(-0.23) * Quat::from_rotation_y(0.49)),
        );
        rotor.merge(&blade).unwrap();
    }
    rotor
}

struct Kit {
    blade: Handle<Mesh>,
    glow: Handle<Mesh>,
    rim: Handle<Mesh>,
    light: Handle<Mesh>,
    drip: Handle<Mesh>,
    m: [Handle<StandardMaterial>; 11],
}

impl Kit {
    fn fan(&self, c: &mut Commands, p: Vec3, r: Quat, phase: f32) {
        let flat = r * Quat::from_rotation_x(FRAC_PI_2);
        let xform = Transform::from_translation(p).with_rotation(flat);
        c.spawn((
            Mesh3d(self.glow.clone()),
            MeshMaterial3d(self.m[STOP].clone()),
            xform,
        ));
        c.spawn((
            Mesh3d(self.rim.clone()),
            MeshMaterial3d(self.m[RUST].clone()),
            xform,
        ));
        for (radius, forward, mat) in [
            (1.32, 0.11, SODIUM),
            (1.53, 0.11, LINE),
            (0.179, 0.397, WHITE),
        ] {
            c.spawn((
                Mesh3d(self.light.clone()),
                MeshMaterial3d(self.m[mat].clone()),
                Transform::from_translation(p + r * Vec3::Z * forward)
                    .with_rotation(flat)
                    .with_scale(Vec3::splat(radius)),
            ));
        }
        c.spawn((
            Moving::Rotor(r, phase),
            Mesh3d(self.blade.clone()),
            MeshMaterial3d(self.m[DARK].clone()),
            Transform::from_translation(p + r * Vec3::Z * 0.204).with_rotation(r),
        ));
    }
}

fn grating(city: &mut City, p: Vec3, orient: Quat, hazard: bool) {
    let mut attach = |m, rel: Vec3, size| city.block(m, p + orient * rel, size, orient);
    attach(DARK, vec3(0., -0.19, 0.), vec3(4., 0.28, 4.));
    for side in [-1., 1.] {
        attach(DECK, vec3(1.49 * side, -0.074, 0.), vec3(0.995, 0.15, 3.98));
        attach(IRON, vec3(1.02 * side, 0., 0.), vec3(0.1, 0.044, 4.));
        attach(
            if hazard { STOP } else { LINE },
            vec3(1.095 * side, 0., 0.),
            vec3(0.056, 0.016, 3.94),
        );
        if hazard {
            attach(STOP, vec3(0., -0.026, side * 0.49), vec3(1.72, 0.03, 0.84));
        } else {
            attach(
                DECK,
                vec3(0., -0.08, side * 0.996),
                vec3(1.914, 0.16, 1.928),
            );
        }
    }
    for j in 0..if hazard { 21 } else { 8 } {
        let z = if hazard {
            j as f32 * 0.19 - 1.90
        } else {
            j as f32 * 0.5 - 1.75
        };
        attach(
            if hazard { IRON } else { DARK },
            vec3(0., 0., z),
            vec3(1.91, 0.019, if hazard { 0.116 } else { 0.035 }),
        );
    }
    if hazard {
        for i in 0..4 {
            let r = Quat::from_rotation_y(i as f32 * FRAC_PI_2);
            city.block(
                DARK,
                p + r * vec3(0., 0.032, 1.69),
                vec3(3.9, 0.038, 0.41),
                r,
            );
            for k in -4..=4 {
                city.block(
                    YELLOW,
                    p + r * vec3(k as f32 * 0.373, 0.059, 1.69),
                    vec3(0.187, 0.018, 0.37),
                    r * Quat::from_rotation_y(0.41),
                );
            }
        }
    }
}

fn overhead(city: &mut City, p: Vec3, r: Quat, hot: bool) {
    let mut attach = |m, rel: Vec3, size| city.block(m, p + r * rel, size, r);
    attach(DARK, vec3(0., CEILING + 0.1, 0.), vec3(4.08, 0.2, 4.08));
    for (x, w, mat) in [
        (-1.38, 0.35, RUST),
        (-0.91, 0.43, IRON),
        (0.83, 0.24, IRON),
        (1.23, 0.39, DARK),
    ] {
        attach(mat, vec3(x, 4.22, 0.), vec3(w, w, 4.04));
        attach(IRON, vec3(x, 4.22, 1.15), vec3(w + 0.08, w + 0.08, 0.11));
    }
    attach(IRON, vec3(0., 3.95, -1.9), vec3(4., 0.15, 0.17));
    if hot {
        attach(IRON, vec3(0., 4.04, -0.16), vec3(1.08, 0.3, 1.64));
        for x in [-0.26, 0., 0.26] {
            attach(
                if x == 0. { WHITE } else { SODIUM },
                vec3(x, 3.88, -0.16),
                vec3(0.135, 0.068, 1.46),
            );
        }
    } else {
        attach(LINE, vec3(-0.91, 3.99, 0.), vec3(0.043, 0.042, 3.91));
    }
}

fn wall(city: &mut City, p: Vec3, q: Quat, fan: bool, side_light: bool) {
    let mut part = |m, rel: Vec3, dims| city.block(m, p + q * rel, dims, q);
    part(DARK, vec3(0., 1.94, -2.045), vec3(4.08, 5.3, 0.092));
    part(IRON, vec3(0., 2.12, -1.994), vec3(3.62, 4.03, 0.079));
    part(RUST, vec3(0., 0.18, -1.83), vec3(4.03, 0.3, 0.34));
    part(LINE, vec3(0., 0.326, -1.642), vec3(3.7, 0.045, 0.046));
    for x in [-1.819, 1.819] {
        part(DARK, vec3(x, 2.01, -1.839), vec3(0.281, 4., 0.32));
        part(IRON, vec3(x, 2.04, -1.64), vec3(0.13, 3.57, 0.09));
        part(YELLOW, vec3(x, 1.11, -1.58), vec3(0.173, 0.21, 0.036));
        part(YELLOW, vec3(x, 0.81, -1.58), vec3(0.173, 0.21, 0.036));
    }
    if !fan {
        part(DARK, vec3(0., 1.58, -1.912), vec3(3.34, 2.28, 0.092));
        // Vertical joints split longitudinal ducts into inspection panels.
        for (height, width, m) in [
            (0.64, 0.22, IRON),
            (1.04, 0.28, RUST),
            (1.51, 0.43, IRON),
            (2.13, 0.35, DARK),
            (2.56, 0.24, RUST),
        ] {
            part(m, vec3(0., height, -1.823), vec3(3.59, width, width * 0.72));
        }
        for x in [-1.194, 1.194] {
            part(IRON, vec3(x, 1.57, -1.622), vec3(0.116, 2.34, 0.066));
        }
        part(
            if side_light { SODIUM } else { LINE },
            vec3(0., 2.87, -1.901),
            vec3(2.7, 0.068, 0.104),
        );
        if side_light {
            part(DARK, vec3(-0.53, 1.78, -1.61), vec3(0.86, 1.14, 0.19));
            part(YELLOW, vec3(-0.53, 1.79, -1.50), vec3(0.795, 1.08, 0.078));
            part(DARK, vec3(-0.53, 1.78, -1.438), vec3(0.617, 0.814, 0.059));
            for j in 0..4 {
                part(
                    if j == 0 { COOL } else { COAL },
                    vec3(-0.548, 1.54 + j as f32 * 0.145, -1.39),
                    vec3(0.436, 0.067, 0.058),
                );
            }
        }
    }
    for x in [-1.80, 1.80] {
        city.bar(
            IRON,
            p + q * vec3(x, 3.08, -1.59),
            p + q * vec3(x, 4.11, -0.69),
            0.196,
        );
        city.bar(
            if side_light { SODIUM } else { COAL },
            p + q * vec3(x, 3.08, -1.44),
            p + q * vec3(x, 3.98, -0.66),
            0.043,
        );
    }
}

pub fn setup(
    mut c: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    let color = |rgb: [f32; 3], rough, metallic| StandardMaterial {
        base_color: Color::srgb(rgb[0], rgb[1], rgb[2]),
        perceptual_roughness: rough,
        metallic,
        ..default()
    };
    let lamp = |r, g, b| StandardMaterial {
        base_color: Color::BLACK,
        emissive: LinearRgba::rgb(r, g, b),
        ..default()
    };
    let kit = Kit {
        blade: meshes.add(ventilator()),
        glow: meshes.add(drum(1.31, 0.042)),
        rim: meshes.add(Torus::new(1.235, 1.488)),
        light: meshes.add(Torus::new(0.985, 1.007)),
        drip: meshes.add(Cuboid::default()),
        m: [
            color([0.046, 0.049, 0.081], 0.46, 0.51),
            color([0.316, 0.295, 0.313], 0.37, 0.61),
            color([0.167, 0.174, 0.21], 0.29, 0.38),
            color([0.54, 0.159, 0.066], 0.51, 0.43),
            color([0.965, 0.6, 0.128], 0.29, 0.27),
            lamp(6., 1.88, 0.203),
            lamp(0.55, 0.045, 0.017),
            lamp(5.7, 0.121, 0.008),
            lamp(4., 3.72, 2.2),
            lamp(0.089, 2.38, 2.64),
            lamp(0.76, 0.19, 0.027),
        ]
        .map(|m| mats.add(m)),
    };
    let anchor = district::center(1);
    let mut city = City::default();
    for (j, row) in MAP.iter().enumerate() {
        for (i, cell) in row.bytes().enumerate() {
            if cell == b'#' {
                continue;
            }
            let rel = ivec2(i as i32 - 7, j as i32 - 8);
            let v = anchor + rel;
            let p = level::world(v).with_y(0.);
            let seed = i * 21 + j * 5;
            let through = |d: IVec2| level::tile(v.x + d.x, v.y + d.y);
            let cross = through(IVec2::X) && through(IVec2::NEG_X) && !through(IVec2::Y);
            let orient = if cross {
                Quat::from_rotation_y(FRAC_PI_2)
            } else {
                ID
            };
            let hazard = cell == b'~';
            let hot = (i + j).is_multiple_of(3);
            grating(&mut city, p, orient, hazard);
            overhead(&mut city, p, orient, hot);
            for (n, d) in level::STEPS.into_iter().enumerate() {
                if through(d) {
                    continue;
                }
                let r = Quat::from_rotation_y(-FRAC_PI_2 * n as f32);
                let fan = (rel == ivec2(0, 1) && n == 2) || (seed + n * 7).is_multiple_of(21);
                wall(&mut city, p, r, fan, (seed + n).is_multiple_of(4));
                if fan {
                    kit.fan(&mut c, p + r * vec3(0., 1.89, -1.876), r, seed as f32);
                }
            }
            if (seed % 13 == 2 || rel == IVec2::ZERO) && !hazard {
                let home = p + orient * vec3(-0.9, 3.81, 0.33);
                c.spawn((
                    Moving::Leak(home, seed as f32),
                    Mesh3d(kit.drip.clone()),
                    MeshMaterial3d(kit.m[COOL].clone()),
                    Transform::from_translation(home).with_scale(vec3(0.015, 0.102, 0.015)),
                ));
                c.spawn((
                    Moving::Arc(seed as f32),
                    Mesh3d(kit.light.clone()),
                    MeshMaterial3d(kit.m[COOL].clone()),
                    Transform::from_translation(home.with_y(0.039)),
                ));
                for x in [-1.30, 1.30] {
                    city.block(
                        RUST,
                        p + orient * vec3(x, 3.64, 0.31),
                        vec3(0.19, 0.15, 0.16),
                        orient * Quat::from_rotation_z(FRAC_PI_4),
                    );
                }
            }
            if (hot && seed.is_multiple_of(4))
                || rel == IVec2::ZERO
                || rel == GOAL
                || rel == ivec2(0, -4)
                || rel == ivec2(0, 6)
            {
                c.spawn((
                    Moving::Lamp(seed as f32),
                    PointLight {
                        color: if rel == IVec2::ZERO {
                            Color::srgb(0.22, 0.78, 1.)
                        } else {
                            Color::srgb(1., 0.422, 0.15)
                        },
                        intensity: 28000.,
                        range: 7.8,
                        ..default()
                    },
                    Transform::from_translation(p + Vec3::Y * 3.24),
                ));
            }
        }
    }
    city.finish(&mut c, &mut meshes, &kit.m);
}
pub fn animate(g: Res<Game>, mut actor: Query<(&Moving, &mut Transform, Option<&mut PointLight>)>) {
    let t = g.ambient_time;
    for (thing, mut p, light) in &mut actor {
        match *thing {
            Moving::Rotor(rest, phase) => {
                let sign = if phase as i32 % 2 == 0 { 1. } else { -1. };
                p.rotation = rest
                    * Quat::from_rotation_z(sign * (2.04 * t + 0.396 * (t * 0.89 + phase).cos()));
            }
            Moving::Leak(home, phase) => {
                let u = (t * 0.72 + phase * 0.23).fract().min(0.68);
                p.translation.y = home.y * (1. - (u / 0.68).powi(2));
            }
            Moving::Arc(phase) => {
                let u = (((t * 0.72 + phase * 0.23).fract() - 0.68) / 0.32).max(0.);
                p.scale = Vec3::splat(0.001 + u * 0.37);
            }
            Moving::Lamp(phase) => {
                if let Some(mut lamp) = light {
                    let hum = (t * 1.58 + phase).sin();
                    let dropout = if hum > 0.9 { 0.34 } else { 1. };
                    lamp.intensity = dropout * (27700. + 4320. * (t * 0.73 + phase).cos());
                }
            }
        }
    }
}

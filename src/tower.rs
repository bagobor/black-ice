//! The Needle. The express shafts are out of service. The maintenance stair
//! winds up from the northwest concourse to the antenna balcony.
use super::*;
use std::f32::consts::{FRAC_PI_2, TAU};

pub const MAP: [&str; 17] = [
    "#######.#######",
    "#.............#",
    "#....#######..#",
    "#.#.#.......#.#",
    "#.#.##..###.#.#",
    "#.#.#######.#.#",
    "#.#.#.#####.#.#",
    "#.#.#.#####.#.#",
    "..#...###...#..",
    "#.#...##....#.#",
    "#.#.####..#.#.#",
    "#.#.#######.#.#",
    "#.#.###.###.#.#",
    "#.#.........#.#",
    "#..#########..#",
    "#.............#",
    "#######.#######",
];
pub const GOAL: IVec2 = ivec2(-1, -5);
pub const VIEW: (Vec3, Vec3) = (vec3(-16., 14.55, 20.), vec3(5., 21., 9.));
pub const CEILING: f32 = 84.;
const STEP: f32 = 0.16;
const STEPS: i32 = 10;
const RISE: f32 = STEP * STEPS as f32;
const ID: Quat = Quat::IDENTITY;
const IRON: usize = 0;
const STEEL: usize = 1;
const DECK: usize = 2;
const BRASS: usize = 3;
const HONEY: usize = 4;
const WHITE: usize = 5;
const ICE: usize = 6;
const RED: usize = 7;
const BLUE: usize = 8;
const PLUM: usize = 9;

#[derive(Component)]
pub enum Motion {
    Counterweight { sign: f32, origin: Vec3 },
    Collar(f32),
    Beacon(f32),
}

// The number is the landing below a flight, or the landing itself if flat.
// Each adjacent stair shares its top edge with the following section.
fn section(v: IVec2) -> (i32, IVec2) {
    use IVec2 as D;
    match (v.x, v.y) {
        (x, z) if x.abs() >= 5 || z.abs() >= 6 => (0, D::ZERO),
        (-4, -5..=-1) => (v.y + 5, D::Y),
        (-4, 2..=4) => (v.y + 3, D::Y),
        (-4, 5) => (8, D::ZERO),
        (-3..=-1, 5) => (v.x + 11, D::X),
        (0, 4..=5) => (11, D::ZERO),
        (1..=3, 5) => (v.x + 10, D::X),
        (4, 5) => (14, D::ZERO),
        (4, 2..=4) => (18 - v.y, D::NEG_Y),
        (4, -3..=-1) => (16 - v.y, D::NEG_Y),
        (4, -5..=-4) => (20, D::ZERO),
        (1..=3, -5) => (23 - v.x, D::NEG_X),
        (-2..=0, -5..=-4) => (23, D::ZERO),
        (-4..=-2, -2..=1) => (5, D::ZERO),
        (1..=4, 0..=1) | (1..=2, 2) => (17, D::ZERO),
        _ => (0, D::ZERO),
    }
}

fn position(cell: IVec2) -> Vec3 {
    vec3(cell.x as f32 * 4., 0., cell.y as f32 * 4.)
}

pub fn height(local: Vec3) -> f32 {
    let cell = (local.xz() / 4.).round().as_ivec2();
    let (n, dir) = section(cell);
    let offset = local - position(cell);
    let along = offset.xz().dot(dir.as_vec2());
    let steps = if dir == IVec2::ZERO {
        0.
    } else {
        ((along + 2.) / 0.4).ceil().clamp(0., STEPS as f32)
    };
    n as f32 * RISE + steps * STEP
}

fn deck(city: &mut City, origin: Vec3) {
    for (row, text) in MAP.iter().enumerate() {
        for (col, mark) in text.bytes().enumerate() {
            if mark == b'#' {
                continue;
            }
            let cell = ivec2(col as i32 - 7, row as i32 - 8);
            let (n, run) = section(cell);
            let base = origin + position(cell) + Vec3::Y * n as f32 * RISE;
            let lit = if n == 0 && run == IVec2::ZERO {
                ICE
            } else {
                HONEY
            };
            if run == IVec2::ZERO {
                city.block(DECK, base - Vec3::Y * 0.20, vec3(3.99, 0.4, 3.99), ID);
                for side in [-1., 1.] {
                    city.block(
                        STEEL,
                        base + vec3(1.75 * side, 0.006, 0.),
                        vec3(0.26, 0.012, 3.95),
                        ID,
                    );
                    city.block(
                        BLUE,
                        base + vec3(0., 0.012, 1.78 * side),
                        vec3(3.23, 0.028, 0.046),
                        ID,
                    );
                }
                if n == 0 && (cell.x + cell.y) % 3 == 0 {
                    city.block(IRON, base - Vec3::Y * 22., vec3(1.86, 43.5, 1.86), ID);
                    for y in [-3., -12., -20.] {
                        city.block(BLUE, base + Vec3::Y * y, vec3(2., 0.1, 2.), ID);
                    }
                }
            } else {
                let r = Quat::from_rotation_y((run.x as f32).atan2(run.y as f32));
                for i in 0..STEPS {
                    let p = base + r * vec3(0., (i + 1) as f32 * STEP, -1.8 + i as f32 * 0.4);
                    city.block(
                        if i % 2 == 0 { DECK } else { STEEL },
                        p - Vec3::Y * 0.155,
                        vec3(3.99, 0.31, 0.4),
                        r,
                    );
                    city.block(
                        if i % 5 == 0 { HONEY } else { BRASS },
                        p + r * vec3(0., -0.038, -0.202),
                        vec3(3.53, 0.061, 0.014),
                        r,
                    );
                    for side in [-1., 1.] {
                        city.block(
                            if i % 3 == 0 { WHITE } else { IRON },
                            p + r * vec3(side * 1.47, 0.005, 0.),
                            vec3(0.22, 0.011, 0.094),
                            r,
                        );
                    }
                }
                for side in [-1., 1.] {
                    let a = base + r * vec3(side * 1.72, -0.2, -2.);
                    let b = base + r * vec3(side * 1.72, RISE - 0.2, 2.);
                    city.bar(IRON, a, b, 0.26);
                    city.bar(HONEY, a - 0.18 * Vec3::Y, b - 0.18 * Vec3::Y, 0.057);
                }
            }

            // Provide rails along void edges and continuous sloped handrails.
            for (i, d) in level::STEPS.iter().enumerate() {
                let adj = crate::district::center(13) + cell + *d;
                if level::tile(adj.x, adj.y) {
                    continue;
                }
                let q = Quat::from_rotation_y(-FRAC_PI_2 * i as f32);
                let point = |x: f32, y: f32| {
                    let local = position(cell) + q * vec3(x, 0., -1.86);
                    origin + local + Vec3::Y * (height(local) + y)
                };
                for x in [-1.83, 1.83] {
                    city.block(IRON, point(x, 0.16), vec3(0.175, 1.81, 0.21), q);
                    city.block(lit, point(x, 1.07), vec3(0.17, 0.085, 0.18), q);
                }
                for (mat, w, y) in [
                    (STEEL, 0.092, 0.93),
                    (lit, 0.039, 1.),
                    (STEEL, 0.051, 0.49),
                    (BRASS, 0.17, 0.065),
                    (IRON, 0.22, -0.45),
                ] {
                    city.bar(mat, point(-1.985, y), point(1.985, y), w);
                }
                city.bar(IRON, point(-1.84, -0.42), point(0., -1.57), 0.146);
                city.bar(IRON, point(1.84, -0.42), point(0., -1.57), 0.146);
                if n > 0 && run == IVec2::ZERO && (i + row + col) % 3 == 0 {
                    let p = point(0., -0.89);
                    city.block(IRON, p - Vec3::Y * 32., vec3(0.61, 64., 0.61), ID);
                    city.block(BLUE, p - Vec3::Y * 32., vec3(0.68, 64., 0.068), ID);
                }
            }
        }
    }
}

// Stripe the outside concourse, with an illuminated canopy at the first ascent.
fn gate(city: &mut City, origin: Vec3) {
    for s in [-1., 1.] {
        let pole = origin + vec3(-16. + s * 1.79, 0., -22.84);
        city.block(IRON, pole + Vec3::Y * 2.85, vec3(0.31, 6., 0.35), ID);
        city.block(
            HONEY,
            pole + vec3(0., 2.9, -0.19),
            vec3(0.14, 5.8, 0.075),
            ID,
        );
        city.bar(
            BRASS,
            pole + Vec3::Y * 4.6,
            pole + vec3(-s * 0.75, 5.75, 0.),
            0.21,
        );
        for j in 0..12 {
            let p = origin + vec3(0., 0.042, -28.) + Vec3::X * (4. * j as f32 - 22.);
            let dir = if p.x > origin.x - 16. { -1. } else { 1. };
            city.bar(
                HONEY,
                p + vec3(-0.3 * dir, 0., s * 0.46),
                p + vec3(0.3 * dir, 0., 0.),
                0.054,
            );
        }
    }
    city.block(
        IRON,
        origin + vec3(-16., 5.92, -22.84),
        vec3(4.2, 0.64, 0.51),
        ID,
    );
    for i in -2..=2 {
        let p = origin + vec3(-16. + i as f32 * 0.76, 5.89, -23.14);
        for s in [-1., 1.] {
            city.bar(
                WHITE,
                p + vec3(s * 0.24, -0.13, 0.),
                p + Vec3::Y * 0.13,
                0.078,
            );
        }
    }
}

fn shaft(city: &mut City, origin: Vec3) {
    let mid = origin + vec3(0., 0., -5.);
    city.block(IRON, mid + Vec3::Y * 5., vec3(9.7, 100., 10.), ID);
    for i in 0..4 {
        let q = Quat::from_rotation_y(FRAC_PI_2 * i as f32);
        let at = |x, y, z| mid + q * vec3(x, y, z);
        for s in [-1., 1.] {
            city.block(STEEL, at(s * 4.64, 5., 5.12), vec3(0.61, 100., 0.56), q);
            city.block(HONEY, at(s * 4.64, 8., 5.46), vec3(0.091, 93., 0.084), q);
            city.block(STEEL, at(s * 1.84, 8., 5.23), vec3(0.23, 93., 0.22), q);
            city.block(ICE, at(s * 1.84, 8., 5.37), vec3(0.05, 93., 0.045), q);
        }
        for j in -9..14 {
            let y = j as f32 * 4.;
            city.block(PLUM, at(0., y, 5.08), vec3(3.36, 3.82, 0.14), q);
            city.block(BLUE, at(0., y + 1.81, 5.19), vec3(3.46, 0.068, 0.058), q);
            for s in [-1., 1.] {
                city.block(IRON, at(s * 3.29, y, 5.31), vec3(2.14, 3.89, 0.32), q);
                for k in 0..5 {
                    city.block(
                        if k == 0 && j % 3 == 0 { RED } else { STEEL },
                        at(s * 3.29, y - 1.03 + k as f32 * 0.5, 5.54),
                        vec3(1.74, 0.116, 0.13),
                        q,
                    );
                }
            }
        }
        let cap = at(0., 55., 4.89);
        city.bar(BRASS, cap, mid + Vec3::Y * 69., 0.33);
        city.bar(HONEY, cap + q * Vec3::Z * 0.2, mid + Vec3::Y * 69., 0.09);
        for (z, h) in [(4.4, 66.), (3.6, 70.5), (2.8, 73.5)] {
            city.bar(STEEL, at(0., 55., z), at(0., h, z), 0.17);
            city.bar(WHITE, at(0., h - 1.26, z), at(0., h, z), 0.21);
        }
    }
    // A suspended rack of high-voltage transmission cables toward high balconies.
    for corner in [
        vec3(-17.82, 12.6, 18.),
        vec3(17.82, 25.4, 18.),
        vec3(17.8, 36.77, -21.84),
        vec3(-7.8, 38.24, -21.86),
    ] {
        let end = origin + corner;
        let head = mid
            + vec3(
                corner.x.signum() * 4.53,
                50.,
                (corner.z + 5.).signum() * 4.8,
            );
        city.block(BRASS, end + Vec3::Y * 1., vec3(0.25, 3.05, 0.25), ID);
        city.bar(STEEL, end, head, 0.089);
        city.bar(RED, end + Vec3::X * 0.14, head + Vec3::X * 0.14, 0.043);
    }
    for y in [1., 17., 33., 51.] {
        for i in 0..4 {
            let q = Quat::from_rotation_y(FRAC_PI_2 * i as f32);
            let p = mid + q * vec3(0., y, 5.97);
            city.block(BRASS, p, vec3(12.53, 0.71, 0.5), q);
            city.block(HONEY, p + Vec3::Y * 0.52, vec3(12.83, 0.081, 0.51), q);
        }
    }
}

// Occupy selected gaps around the perimeter with elevator banks. The other
// gaps stay open to reveal the lower switchbacks from the upper promenade.
fn highrises(city: &mut City, origin: Vec3) {
    for (x, z, h) in [
        (-5, -3, 43.),
        (-5, 1, 23.),
        (-5, 5, 34.),
        (5, -5, 51.),
        (5, -1, 27.),
        (5, 3, 16.),
        (-3, 6, 25.),
        (2, 6, 47.),
    ] {
        let at = origin + position(ivec2(x, z));
        let width = 2.72;
        let tint = if x < 0 { ICE } else { RED };
        city.block(IRON, at.with_y(h - 44.), vec3(width, 88., width), ID);
        for y in [h, h - 1.25, h - 5.3] {
            city.block(STEEL, at.with_y(y), vec3(3.03, 0.39, 3.03), ID);
            city.block(tint, at.with_y(y + 0.21), vec3(3.05, 0.049, 3.05), ID);
        }
        for j in 0..4 {
            let r = Quat::from_rotation_y(FRAC_PI_2 * j as f32);
            city.block(
                STEEL,
                at + r * vec3(-1.15, h - 31., 1.45),
                vec3(0.2, 55., 0.19),
                r,
            );
            city.block(
                BLUE,
                at + r * vec3(-1.15, h - 31., 1.56),
                vec3(0.046, 55., 0.06),
                r,
            );
            for k in 0..14 {
                let p = at + r * vec3(0.19, h - 6.9 - 3.3 * k as f32, 1.41);
                city.block(
                    if (j + 3 * k) % 7 == 0 { tint } else { BLUE },
                    p,
                    vec3(1.5, 0.25, 0.07),
                    r,
                );
            }
        }
        city.block(BRASS, at.with_y(h + 2.2), vec3(0.15, 4.4, 0.15), ID);
        city.block(RED, at.with_y(h + 4.6), Vec3::splat(0.21), ID);
    }
}

fn antenna(city: &mut City, origin: Vec3) {
    let center = origin + vec3(-4., 23. * RISE, -20.);
    for s in [-1., 1.] {
        let p = center + vec3(s * 1.66, 0., -1.72);
        city.block(STEEL, p + Vec3::Y * 3.3, vec3(0.32, 6.6, 0.42), ID);
        city.block(
            ICE,
            p + Vec3::Y * 3.3 + Vec3::Z * 0.24,
            vec3(0.065, 6.54, 0.05),
            ID,
        );
        for k in 0..5 {
            city.block(
                BRASS,
                p + Vec3::Y * (4.5 + 0.51 * k as f32),
                vec3(0.72, 0.14, 0.65),
                ID,
            );
        }
        city.bar(HONEY, p + Vec3::Y * 6.8, p + Vec3::Y * 10.7, 0.095);
        city.bar(
            STEEL,
            p + Vec3::Y * 4.41,
            center + vec3(0., 5.46, -1.75),
            0.144,
        );
    }
    for i in 0..64 {
        let q = Quat::from_rotation_y(TAU * i as f32 / 64.);
        let p = center + q * vec3(0., 0.036, 1.6);
        city.block(
            if i % 4 == 0 { WHITE } else { ICE },
            p,
            vec3(0.133, 0.052, 0.194),
            q,
        );
    }
}

pub fn setup(
    mut c: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    let origin = position(district::center(13));
    let metal = |r, g, b| StandardMaterial {
        base_color: Color::srgb(r, g, b),
        metallic: 0.62,
        perceptual_roughness: 0.31,
        ..default()
    };
    let neon = |r, g, b| StandardMaterial {
        base_color: Color::BLACK,
        emissive: LinearRgba::rgb(r, g, b),
        ..default()
    };
    let palette = [
        metal(0.028, 0.026, 0.058),
        metal(0.26, 0.29, 0.38),
        metal(0.11, 0.15, 0.235),
        metal(0.65, 0.38, 0.17),
        neon(6., 1.67, 0.036),
        neon(4., 7., 8.),
        neon(0.012, 3.6, 7.),
        neon(6., 0.012, 0.065),
        neon(0.02, 0.29, 0.64),
        neon(0.28, 0.025, 0.61),
    ]
    .map(|m| mats.add(m));
    let mut city = City::default();
    deck(&mut city, origin);
    gate(&mut city, origin);
    shaft(&mut city, origin);
    antenna(&mut city, origin);
    highrises(&mut city, origin);
    city.finish(&mut c, &mut meshes, &palette);
    let cube = meshes.add(Cuboid::default());
    let hoop = meshes.add(Torus::new(7.34, 7.44));
    let mid = origin + vec3(0., 0., -5.);
    for side in [-1., 1.] {
        let at = mid + vec3(side * 6.84, 0., 0.);
        c.spawn((
            Motion::Counterweight {
                sign: side,
                origin: at,
            },
            Transform::from_translation(at),
            Visibility::default(),
        ))
        .with_children(|b| {
            for (m, s, y) in [
                (IRON, vec3(1.44, 5.9, 2.71), 0.),
                (STEEL, vec3(1.57, 0.58, 2.87), -2.6),
                (BRASS, vec3(1.56, 0.58, 2.89), 2.6),
                (ICE, vec3(1.58, 0.072, 2.88), 2.05),
                (RED, vec3(1.58, 0.07, 2.88), -2.08),
            ] {
                b.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(palette[m].clone()),
                    Transform::from_xyz(0., y, 0.).with_scale(s),
                ));
            }
        });
        for h in [9., 29., 48.] {
            c.spawn((
                Motion::Beacon(side),
                PointLight {
                    intensity: 121000.,
                    range: 19.,
                    color: if side > 0. {
                        Color::srgb(0.08, 0.54, 1.)
                    } else {
                        Color::srgb(1., 0.27, 0.08)
                    },
                    ..default()
                },
                Transform::from_translation(mid + vec3(10.4 * side, h, 0.)),
            ));
        }
    }
    for (y, rate) in [(12., 0.18), (24., -0.21), (41., 0.25)] {
        c.spawn((
            Motion::Collar(rate),
            Mesh3d(hoop.clone()),
            MeshMaterial3d(palette[if rate > 0. { HONEY } else { ICE }].clone()),
            Transform::from_translation(mid.with_y(y)),
        ));
    }
}

pub fn animate(
    g: Res<Game>,
    mut moving: Query<(&Motion, &mut Transform, Option<&mut PointLight>)>,
) {
    let t = g.ambient_time;
    for (motion, mut pose, light) in &mut moving {
        match *motion {
            Motion::Counterweight { sign, origin } => {
                pose.translation =
                    origin + Vec3::Y * (19. + 25. * (sign * t * 0.38 + sign * 0.8).sin())
            }
            Motion::Collar(rate) => {
                pose.rotation = Quat::from_euler(
                    EulerRot::YXZ,
                    rate * t,
                    0.125 * (rate * t).sin(),
                    0.168 * (rate * t).cos(),
                )
            }
            Motion::Beacon(side) => {
                if let Some(mut light) = light {
                    light.intensity = 104000. + 23000. * (side * t * 2.1).sin();
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stair_flights_are_continuous_in_each_direction() {
        let floor = |v: IVec2| {
            (-7..=7).contains(&v.x)
                && (-8..=8).contains(&v.y)
                && MAP[(v.y + 8) as usize].as_bytes()[(v.x + 7) as usize] == b'.'
        };
        for z in -8..=8 {
            for x in -7..=7 {
                let v = ivec2(x, z);
                if !floor(v) {
                    continue;
                }
                for delta in level::STEPS {
                    if !floor(v + delta) {
                        continue;
                    }
                    let mut y = height(position(v));
                    for n in 1..=20 {
                        let next = height(position(v) + position(delta) * n as f32 / 20.);
                        assert!((next - y).abs() < 0.201, "{v:?} to {delta:?}");
                        y = next;
                    }
                }
            }
        }
        for p in [ivec2(0, -8), ivec2(0, 8), ivec2(-7, 0), ivec2(7, 0)] {
            assert_eq!(height(position(p)), 0.);
        }
        assert!((height(position(GOAL)) - 36.8).abs() < 0.001);
    }
}

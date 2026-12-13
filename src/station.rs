//! The station owns the concourse and both tracks. The north arch meets the tunnel.
use super::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const CENTER: Vec3 = vec3(200., 0., 0.);
const CLOCK: Vec3 = vec3(0., 7.46, -13.59);
const STONE: usize = 0;
const BLACK: usize = 1;
const STEEL: usize = 2;
const TILE: usize = 3;
const GOLD: usize = 4;
const ICE: usize = 5;
const GLASS: usize = 6;
const RED: usize = 7;
const BRASS: usize = 8;
const WHITE: usize = 9;
const INK: usize = 10;
const WINDOW: usize = 11;

#[derive(Component)]
pub enum StationMotion {
    ClockHand,
    Runner(f32),
    Ballast(f32),
}

fn slab(city: &mut City, mat: usize, p: Vec3, size: Vec3) {
    city.block(mat, CENTER + p, size, Quat::IDENTITY);
}

// Amber dot-matrix signs face into the concourse. A space occupies one cell.
fn sign(city: &mut City, p: Vec3, heading: Quat, text: &str, step: f32, mat: usize) {
    let width = step * (text.len() * 4 + 2) as f32;
    city.block(INK, CENTER + p, vec3(width, step * 7., 0.11), heading);
    for (i, letter) in text.bytes().enumerate() {
        let rows = match letter {
            b'L' => [4, 4, 4, 4, 7],
            b'A' => [2, 5, 7, 5, 5],
            b'S' => [7, 4, 7, 1, 7],
            b'T' => [7, 2, 2, 2, 2],
            b'P' => [7, 5, 7, 4, 4],
            b'F' => [7, 4, 6, 4, 4],
            b'O' | b'0' => [7, 5, 5, 5, 7],
            b'R' => [7, 5, 6, 5, 5],
            b'M' => [5, 7, 7, 5, 5],
            b'9' => [7, 5, 7, 1, 7],
            _ => continue,
        };
        for (y, row) in rows.iter().enumerate() {
            for x in 0..3 {
                if row & (4 >> x) != 0 {
                    let dot = vec3(
                        (i * 4 + x + 2) as f32 * step - width * 0.5,
                        (2. - y as f32) * step,
                        0.07,
                    );
                    city.block(
                        mat,
                        CENTER + p + heading * dot,
                        vec3(step * 0.83, step * 0.83, 0.036),
                        heading,
                    );
                }
            }
        }
    }
}

fn platforms(city: &mut City) {
    slab(city, BLACK, vec3(0., -0.57, 0.), vec3(28., 0.94, 28.));
    for x in -7..7 {
        for z in -7..7 {
            let p = vec3(2. * x as f32 + 1., -0.062, 2. * z as f32 + 1.);
            slab(city, STONE, p, vec3(1.971, 0.124, 1.971));
        }
    }
    for s in [-1., 1.] {
        for x in [2.8, 5.56, 10.47, 13.55] {
            slab(city, STEEL, vec3(x * s, 0.009, 0.), vec3(0.172, 0.015, 28.));
            slab(
                city,
                if x == 2.8 { ICE } else { GLASS },
                vec3(x * s, 0.022, 0.),
                vec3(0.043, 0.011, 28.),
            );
        }
        slab(city, BRASS, vec3(12.83 * s, 0.02, 0.), vec3(0.5, 0.03, 28.));
        for i in 0..56 {
            let z = i as f32 * 0.5 - 13.75;
            slab(
                city,
                BLACK,
                vec3(12.83 * s, 0.046, z),
                vec3(0.4, 0.028, 0.19),
            );
        }
        for z in [-11., -6., -1., 4., 9.] {
            city.bar(
                GOLD,
                CENTER + vec3(0., 0.026, z - 0.36),
                CENTER + vec3(0.67 * s, 0.026, z),
                0.042,
            );
        }
        // Low glassless rails leave a view of the carriage doors from the edge.
        for z in -7..=7 {
            slab(
                city,
                STEEL,
                vec3(s * 13.94, 0.47, z as f32 * 2.),
                vec3(0.12, 0.94, 0.14),
            );
        }
        for y in [0.19, 0.88] {
            slab(city, STEEL, vec3(s * 13.94, y, 0.), vec3(0.14, 0.09, 28.));
        }
        slab(
            city,
            GLASS,
            vec3(s * 13.94, 0.939, 0.),
            vec3(0.101, 0.03, 28.),
        );
        slab(city, BLACK, vec3(s * 16.5, -1.3, 0.), vec3(5., 0.41, 30.));
        slab(city, BLACK, vec3(s * 19., 4., 0.), vec3(0.6, 12., 30.));
        for x in [15., 17.] {
            slab(city, STEEL, vec3(s * x, -0.8, 0.), vec3(0.24, 0.23, 30.));
        }
    }
}

fn train(city: &mut City, s: f32) {
    for car in -1..=1 {
        let mut panel =
            |mat, x, y, z, size| slab(city, mat, vec3(s * x, y, car as f32 * 9.15 + z), size);
        panel(BLACK, 16., 1.33, 0., vec3(2.95, 3.95, 9.02));
        panel(TILE, 16., 0.36, 0., vec3(3.12, 1.04, 8.97));
        panel(TILE, 16., 2.91, 0., vec3(3.12, 0.58, 8.97));
        panel(STEEL, 16., 3.37, 0., vec3(2.66, 0.36, 8.61));
        panel(BLACK, 16., 3.6, 0., vec3(1.41, 0.24, 5.28));
        panel(BRASS, 14.4, 0.61, 0., vec3(0.11, 0.32, 8.96));
        panel(ICE, 14.35, 0.53, 0., vec3(0.055, 0.051, 8.96));
        for k in [-1., 1.] {
            for j in 0..2 {
                let z = k * (2.1 + j as f32 * 1.53);
                panel(STEEL, 14.48, 1.76, z, vec3(0.18, 1.56, 1.46));
                panel(BLACK, 14.376, 1.76, z, vec3(0.048, 1.42, 1.32));
                let warm = s > 0. && car != 0;
                panel(
                    if warm { WINDOW } else { GLASS },
                    14.342,
                    1.76,
                    z,
                    vec3(0.022, 1.33, 1.21),
                );
                panel(
                    if warm { GOLD } else { ICE },
                    14.32,
                    2.31,
                    z,
                    vec3(0.024, 0.033, 1.06),
                );
                // A few silhouettes remain behind the carriage glass.
                if (j + car) % 2 == 0 {
                    panel(BLACK, 14.31, 1.31, z - 0.09, vec3(0.031, 0.43, 0.46));
                    panel(BLACK, 14.31, 1.65, z - 0.09, vec3(0.033, 0.315, 0.26));
                }
                panel(STEEL, 14.285, 1.42, z, vec3(0.046, 0.046, 1.28));
            }
            panel(STEEL, 14.39, 1.31, k * 0.55, vec3(0.19, 2.71, 1.05));
            panel(BLACK, 14.28, 1.69, k * 0.55, vec3(0.061, 1.56, 0.83));
            panel(GLASS, 14.24, 1.73, k * 0.55, vec3(0.027, 1.23, 0.66));
            panel(GOLD, 14.234, 1.24, k * 0.14, vec3(0.051, 2.32, 0.047));
            for j in 0..6 {
                panel(
                    BLACK,
                    14.423,
                    2.89,
                    k * (3.12 + 0.15 * j as f32),
                    vec3(0.064, 0.31, 0.08),
                );
            }
        }
        panel(INK, 14.37, 2.95, 0., vec3(0.18, 0.42, 1.92));
        panel(RED, 14.266, 2.95, 0., vec3(0.061, 0.09, 1.36));
    }
}

fn shell(city: &mut City) {
    // South end and north bulkhead. The exit is four metres wide.
    slab(city, BLACK, vec3(0., 8.7, 14.25), vec3(38., 6.2, 0.5));
    for side in [-1., 1.] {
        slab(
            city,
            BLACK,
            vec3(10.5 * side, 2.25, 14.25),
            vec3(17., 6.7, 0.5),
        );
        slab(
            city,
            GOLD,
            vec3(2.09 * side, 2.8, 13.86),
            vec3(0.105, 5.6, 0.17),
        );
    }
    slab(city, GOLD, vec3(0., 5.56, 13.86), vec3(4.2, 0.09, 0.16));
    slab(city, BLACK, vec3(0., 8.7, -14.25), vec3(38., 6.2, 0.5));
    for s in [-1., 1.] {
        slab(
            city,
            BLACK,
            vec3(s * 10.5, 2.25, -14.25),
            vec3(17., 6.7, 0.5),
        );
        slab(
            city,
            STEEL,
            vec3(s * 2.19, 2.8, -13.82),
            vec3(0.38, 5.6, 0.36),
        );
        slab(
            city,
            ICE,
            vec3(s * 2.08, 2.8, -13.61),
            vec3(0.062, 5.6, 0.07),
        );
        for z in [-14., 14.] {
            for j in 0..5 {
                let x = (3.61 + 2.25 * j as f32) * s;
                slab(
                    city,
                    STEEL,
                    vec3(x, 2.86, z * 0.995),
                    vec3(2.18, 5.41, 0.19),
                );
                slab(
                    city,
                    STONE,
                    vec3(x, 2.56, z * 0.987),
                    vec3(2.02, 4.58, 0.13),
                );
                slab(
                    city,
                    GOLD,
                    vec3(x, 4.93, z * 0.984),
                    vec3(1.91, 0.073, 0.07),
                );
                for y in [0.77, 1.06, 1.35, 1.64] {
                    slab(city, BLACK, vec3(x, y, z * 0.981), vec3(1.67, 0.19, 0.052));
                }
            }
        }
        slab(city, STEEL, vec3(s * 12., 6.02, 0.), vec3(13.7, 0.36, 28.));
        slab(
            city,
            WHITE,
            vec3(s * 11.4, 5.79, 0.),
            vec3(0.18, 0.056, 27.88),
        );
        for z in [-4., 4.] {
            let base = vec3(8. * s, 0., z);
            slab(city, BLACK, base + Vec3::Y * 3., vec3(4., 6., 4.));
            for turn in 0..4 {
                let r = Quat::from_rotation_y(FRAC_PI_2 * turn as f32);
                let mut panel = |mat, p, size| city.block(mat, CENTER + base + r * p, size, r);
                for j in 0..6 {
                    panel(
                        TILE,
                        vec3(0., 0.83 + 0.72 * j as f32, 2.),
                        vec3(3.57, 0.692, 0.056),
                    );
                }
                panel(STONE, vec3(0., 2.49, 2.05), vec3(3.35, 2.93, 0.12));
                panel(INK, vec3(0., 2.49, 2.13), vec3(2.94, 2.48, 0.06));
                panel(BRASS, vec3(0., 4.92, 2.02), vec3(4., 0.45, 0.14));
                for side in [-1., 1.] {
                    panel(STEEL, vec3(side * 1.88, 3., 2.05), vec3(0.22, 6., 0.17));
                    panel(ICE, vec3(side * 1.88, 2.62, 2.16), vec3(0.051, 4.54, 0.048));
                }
                sign(city, base + r * vec3(0., 2.49, 2.19), r, "09", 0.293, GOLD);
            }
        }
    }
    slab(city, ICE, vec3(0., 5.67, -13.61), vec3(4.22, 0.09, 0.07));
    sign(
        city,
        vec3(0., 3., 13.83),
        Quat::from_rotation_y(PI),
        "LAST PLATFORM",
        0.145,
        GOLD,
    );
    // Semicircular vault with transverse ribs, seams and narrow light wells.
    let point = |i: usize, r: f32, z: f32| {
        let t = PI * i as f32 / 20.;
        CENTER + vec3(r * t.cos(), 5. + r * t.sin(), z)
    };
    for i in 0..20 {
        let theta = PI * (i as f32 + 0.5) / 20.;
        let r = Quat::from_rotation_z(theta);
        city.block(
            if i % 2 == 1 { STONE } else { BLACK },
            CENTER + vec3(6.25 * theta.cos(), 5. + 6.25 * theta.sin(), 0.),
            vec3(0.32, 1.052, 28.2),
            r,
        );
        for j in -3..=3 {
            let z = j as f32 * 4.4;
            city.bar(STEEL, point(i, 5.97, z), point(i + 1, 5.97, z), 0.28);
            if j % 2 == 0 {
                city.bar(ICE, point(i, 5.79, z), point(i + 1, 5.79, z), 0.057);
            }
        }
        if i % 4 == 1 {
            city.bar(GLASS, point(i, 5.98, -14.), point(i, 5.98, 14.), 0.112);
        }
    }
    for s in [-1., 1.] {
        slab(city, STEEL, vec3(s * 5.94, 5.3, 0.), vec3(0.48, 0.63, 28.));
        slab(city, GOLD, vec3(s * 5.93, 5., 0.), vec3(0.2, 0.11, 27.8));
        for k in 0..4 {
            let hook = |j: f32| {
                CENTER
                    + vec3(
                        s * (3.34 + k as f32 * 0.34),
                        9.1 - 0.45 * k as f32 - (j * PI / 16.).sin() * 2.25,
                        j * 1.64 - 13.12,
                    )
            };
            for j in 0..16 {
                city.bar(
                    if k == 1 { BRASS } else { BLACK },
                    hook(j as f32),
                    hook(j as f32 + 1.),
                    0.059 + k as f32 * 0.015,
                );
            }
        }
    }
    for x in [-2.47, 2.47] {
        slab(city, STEEL, vec3(x, 7.68, -0.6), vec3(0.077, 4.88, 0.094));
    }
    for turn in [0., PI] {
        let r = Quat::from_rotation_y(turn);
        sign(
            city,
            vec3(0., 5.22, -0.6) + r * Vec3::Z * 0.075,
            r,
            "LAST PLATFORM",
            0.111,
            GOLD,
        );
    }
}

pub fn setup(
    mut c: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    let metal = |r, g, b, rough| StandardMaterial {
        base_color: Color::srgb(r, g, b),
        metallic: 0.47,
        perceptual_roughness: rough,
        ..default()
    };
    let glow = |r, g, b| StandardMaterial {
        base_color: Color::BLACK,
        emissive: LinearRgba::rgb(r, g, b),
        ..default()
    };
    let palette = [
        metal(0.18, 0.21, 0.28, 0.23),
        metal(0.045, 0.049, 0.07, 0.42),
        metal(0.34, 0.4, 0.46, 0.29),
        metal(0.56, 0.61, 0.63, 0.45),
        glow(5.5, 1.62, 0.082),
        glow(0.035, 3.4, 4.1),
        glow(0.012, 0.33, 0.55),
        glow(6., 0.035, 0.06),
        metal(0.72, 0.38, 0.1, 0.37),
        glow(3., 4.5, 5.),
        glow(0.005, 0.008, 0.012),
        glow(0.76, 0.27, 0.037),
    ]
    .map(|m| mats.add(m));
    let mut city = City::default();
    platforms(&mut city);
    shell(&mut city);
    for s in [-1., 1.] {
        train(&mut city, s);
    }
    for j in 0..60 {
        let r = Quat::from_rotation_z(j as f32 * TAU / 60.);
        let major = j % 5 == 0;
        city.block(
            if major { WHITE } else { GOLD },
            CENTER + CLOCK + r * Vec3::Y * 1.31,
            vec3(0.046, if major { 0.29 } else { 0.091 }, 0.08),
            r,
        );
    }
    city.bar(
        WHITE,
        CENTER + CLOCK,
        CENTER + CLOCK - Vec3::X * 0.76,
        0.088,
    );
    city.finish(&mut c, &mut meshes, &palette);
    c.spawn((
        Mesh3d(meshes.add(Torus::new(1.48, 1.52))),
        MeshMaterial3d(palette[GOLD].clone()),
        Transform::from_translation(CENTER + CLOCK).with_rotation(Quat::from_rotation_x(FRAC_PI_2)),
    ));
    let cube = meshes.add(Cuboid::default());
    c.spawn((
        StationMotion::ClockHand,
        Mesh3d(cube.clone()),
        MeshMaterial3d(palette[RED].clone()),
        Transform::default(),
    ));
    for side in [-1., 1.] {
        for i in 0..5 {
            c.spawn((
                StationMotion::Runner(i as f32 * 5.6),
                Mesh3d(cube.clone()),
                MeshMaterial3d(palette[GOLD].clone()),
                Transform::from_xyz(CENTER.x + side * 13.28, 0.026, 0.)
                    .with_scale(vec3(0.098, 0.024, 1.27)),
            ));
        }
        for z in [-9., 0., 9.] {
            c.spawn((
                StationMotion::Ballast(0.71 * z + side),
                PointLight {
                    color: if z == 0. {
                        Color::srgb(1., 0.39, 0.083)
                    } else {
                        Color::srgb(0.066, 0.69, 1.)
                    },
                    intensity: 51000.,
                    range: 12.,
                    ..default()
                },
                Transform::from_translation(CENTER + vec3(side * 4.72, 3.66, z)),
            ));
        }
    }
}

pub fn animate(
    g: Res<Game>,
    mut actors: Query<(&StationMotion, &mut Transform, Option<&mut PointLight>)>,
) {
    let t = g.ambient_time;
    for (part, mut pose, light) in &mut actors {
        match *part {
            StationMotion::Runner(offset) => {
                pose.translation.z = 13.31 - (offset + t * 5.4).rem_euclid(26.62)
            }
            StationMotion::ClockHand => {
                let a = -TAU * (16. + (t * 2.).floor().rem_euclid(4.)) / 60.;
                let r = Quat::from_rotation_z(a);
                *pose = Transform::from_translation(
                    CENTER + CLOCK + r * Vec3::Y * 0.5 + Vec3::Z * 0.093,
                )
                .with_rotation(r)
                .with_scale(vec3(0.059, 1.06, 0.055));
            }
            StationMotion::Ballast(seed) => {
                if let Some(mut l) = light {
                    let stutter = (11.3 * t + seed).sin() > 0.89 && (2.34 * t + seed).cos() > 0.55;
                    l.intensity = if stutter {
                        2900.
                    } else {
                        53500. + (t * 3. + seed).sin() * 5500.
                    };
                }
            }
        }
    }
}

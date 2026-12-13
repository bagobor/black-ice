//! The Belfry. A swinging bronze transmitter hangs from a pair of antenna masts.
use super::*;
use crate::arena::City;
use bevy::mesh::PrimitiveTopology;
use std::f32::consts::{PI, TAU};

const BASE: Vec3 = Vec3::new(200., 0., -80.);
const HOOK: Vec3 = Vec3::new(200., 11.8, -89.);
const STEEL: usize = 0;
const INK: usize = 1;
const BRASS: usize = 2;
const GOLD: usize = 3;
const ICE: usize = 4;
const WHITE: usize = 5;
const BLUE: usize = 6;
const WINDOW: usize = 7;
const TRIM: usize = 8;

#[derive(Component)]
pub enum Clockwork {
    Bell,
    Clapper,
    Dial(f32),
    Arc { from: Vec3, to: Vec3, phase: f32 },
    Pulse { side: f32, offset: f32 },
}

fn platform(i: i32, j: i32) -> bool {
    i.abs() <= 3 && j.abs() <= 3 && !(i.abs() == 3 && j.abs() == 3)
}

fn deck(city: &mut City) {
    let id = Quat::IDENTITY;
    for i in -3..=3 {
        for j in -3..=3 {
            if !platform(i, j) {
                continue;
            }
            let p = BASE + vec3(i as f32 * 4., 0., j as f32 * 4.);
            city.block(INK, p - Vec3::Y * 0.57, vec3(4., 1., 4.), id);
            for x in [-1., 1.] {
                for z in [-1., 1.] {
                    let tile = p + vec3(x, -0.08, z);
                    city.block(STEEL, tile, vec3(1.96, 0.16, 1.96), id);
                    city.block(
                        TRIM,
                        tile + vec3(x * 0.86, 0.08, 0.),
                        vec3(0.032, 0.018, 1.54),
                        id,
                    );
                    for k in 0..5 {
                        let slot = tile + vec3(x * (0.72 - 0.085 * k as f32), 0.08, z * 0.54);
                        city.block(
                            if k == 0 && j % 2 == 0 { WINDOW } else { INK },
                            slot,
                            vec3(0.044, 0.023, 0.51),
                            id,
                        );
                    }
                }
            }
            for (n, [dx, dz]) in [[0, -1], [1, 0], [0, 1], [-1, 0]].into_iter().enumerate() {
                if platform(i + dx, j + dz) || (i == 0 && j == 3 && dz == 1) {
                    continue;
                }
                let rot = Quat::from_rotation_y(-TAU * n as f32 / 4.);
                for k in [-1.84, 0., 1.84] {
                    city.block(
                        BRASS,
                        p + rot * vec3(k, 0.26, -1.9),
                        vec3(0.11, 1.2, 0.13),
                        rot,
                    );
                }
                for (mat, y, w) in [
                    (INK, 0.12, 0.28),
                    (TRIM, 0.43, 0.05),
                    (BRASS, 0.83, 0.12),
                    (ICE, 0.9, 0.025),
                    (BLUE, -0.58, 0.13),
                ] {
                    city.block(mat, p + rot * vec3(0., y, -1.94), vec3(4., w, 0.15), rot);
                }
            }
        }
    }
    let center = BASE - Vec3::Z * 9.;
    for i in 0..96 {
        let rot = Quat::from_rotation_y(i as f32 * TAU / 96.);
        for (mat, r, w) in [(BRASS, 3.9, 0.14), (GOLD, 3.66, 0.045), (ICE, 2.96, 0.032)] {
            city.block(
                mat,
                center + rot * vec3(0., 0.025, r),
                vec3(TAU * r / 96., 0.025, w),
                rot,
            );
        }
        let major = i % 8 == 0;
        city.block(
            if major { WHITE } else { TRIM },
            center + rot * vec3(0., 0.03, 3.33),
            vec3(0.055, 0.032, if major { 0.48 } else { 0.2 }),
            rot,
        );
    }
    for s in [-1., 1.] {
        for i in 0..19 {
            city.block(
                if i % 4 == 0 { WHITE } else { GOLD },
                BASE + vec3(s * 1.46, 0.019, 13.5 - i as f32),
                vec3(0.065, 0.024, 0.87),
                id,
            );
        }
    }
}

fn masts(city: &mut City) {
    let id = Quat::IDENTITY;
    for side in [-1., 1.] {
        let p = BASE + Vec3::X * side * 8.;
        city.block(INK, p + Vec3::Y * 4., vec3(3.96, 12., 3.96), id);
        for y in [0.31, 1.1, 5.25, 9.95] {
            for (mat, dy, h) in [(BRASS, 0., 0.33), (GOLD, 0.24, 0.045), (TRIM, 0.43, 0.19)] {
                city.block(mat, p + Vec3::Y * (y + dy), vec3(4., h, 4.), id);
            }
        }
        for j in 0..4 {
            let rot = Quat::from_rotation_y(TAU * j as f32 / 4.);
            let panel = |x, y, z| p + rot * vec3(x, y, z);
            for x in [-1.58, 1.58] {
                city.block(TRIM, panel(x, 5., 2.), vec3(0.26, 10., 0.18), rot);
                city.block(ICE, panel(x, 5., 2.1), vec3(0.054, 9.47, 0.02), rot);
            }
            for k in 0..9 {
                let x = k as f32 * 0.267 - 1.07;
                let len = 1.5 + 1.25 * (x * 2.).cos();
                city.block(BRASS, panel(x, 3.3, 2.), vec3(0.18, 3.1, 0.13), rot);
                city.block(GOLD, panel(x, 3.3, 2.08), vec3(0.054, len, 0.035), rot);
                city.block(BLUE, panel(x, 7.6, 2.), vec3(0.087, 1.7 + len, 0.065), rot);
            }
            for k in 0..6 {
                let y = 10.17 + k as f32 * 2.;
                city.bar(TRIM, panel(1., y, 1.), panel(1., y + 2., 1.), 0.18);
                city.bar(BRASS, panel(-1., y, 1.), panel(1., y + 2., 1.), 0.1);
                city.bar(TRIM, panel(-1., y + 2., 1.), panel(1., y + 2., 1.), 0.095);
            }
        }
        city.block(BRASS, p + Vec3::Y * 18., vec3(0.43, 16., 0.43), id);
        city.block(WHITE, p + Vec3::Y * 25., vec3(0.15, 4., 0.15), id);
        let anchor = HOOK + vec3(side * 6.1, 3., 0.);
        // Rear towers stand outside the deck. Cantilevers carry the upper pulley.
        let rear = anchor - Vec3::Z * 6.;
        city.block(INK, rear - Vec3::Y * 8., vec3(1.22, 50., 1.27), id);
        city.block(GOLD, rear + vec3(0., 3., 0.67), vec3(0.075, 23., 0.06), id);
        city.bar(BRASS, rear, anchor, 0.91);
        city.bar(TRIM, rear - Vec3::Y * 5., anchor, 0.38);
        city.bar(BRASS, anchor, HOOK + Vec3::Y * 6., 0.66);
        city.bar(GOLD, anchor - Vec3::Y * 0.45, HOOK + Vec3::Y * 5.55, 0.063);
        for k in 0..5 {
            let start = p + vec3((k as f32 - 2.) * 0.52, 21. - k as f32 * 0.93, 0.);
            let end = anchor + vec3(0., 0., k as f32 * 0.35);
            let at = |i: usize| {
                let u = i as f32 / 20.;
                start.lerp(end, u) - Vec3::Y * (PI * u).sin() * (3. + k as f32 * 0.64)
            };
            for j in 0..20 {
                city.bar(
                    if k == 2 { BLUE } else { INK },
                    at(j),
                    at(j + 1),
                    if k == 2 { 0.044 } else { 0.105 },
                );
            }
        }
    }
    city.block(TRIM, HOOK + Vec3::Y * 3., vec3(0.49, 6., 0.49), id);
    city.block(BRASS, HOOK + Vec3::Y * 1.3, vec3(12.8, 0.47, 0.76), id);
    city.block(
        GOLD,
        HOOK + vec3(0., 1.35, 0.4),
        vec3(11.6, 0.051, 0.04),
        id,
    );
}

fn horizon(city: &mut City) {
    let mut seed = 1795u32;
    let mut random = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as f32 / 16777216.
    };
    for k in 0..95 {
        let r = Quat::from_rotation_y((random() - 0.5) * 4.27);
        let p = BASE + r * Vec3::NEG_Z * (24. + random() * 32.);
        let size = 1.58 + random() * 4.;
        let top = if (p.x - BASE.x).abs() < 7. {
            random() * 5. - 5.
        } else {
            random() * 32. - 7.
        };
        let h = top + 40.;
        city.block(INK, p.with_y(top - h * 0.5), vec3(size, h, size), r);
        city.block(
            STEEL,
            p.with_y(top - 0.76),
            vec3(size * 1.1, 1.23, size * 1.1),
            r,
        );
        city.block(
            if k % 4 == 1 { ICE } else { BLUE },
            p.with_y(top - 0.33),
            vec3(size * 1.13, 0.064, size * 1.13),
            r,
        );
        city.block(TRIM, p.with_y(top + 1.5), vec3(0.1, 4., 0.1), r);
        city.block(WHITE, p.with_y(top + 3.6), Vec3::splat(0.134), r);
        for _ in 0..22 {
            let q = p + r * vec3(
                (random() - 0.5) * size * 0.76,
                top - 1.6 - random() * 26.,
                size * 0.51,
            );
            city.block(
                if k % 5 == 0 { WINDOW } else { BLUE },
                q,
                vec3(size * 0.26, 0.113, 0.09),
                r,
            );
        }
        city.block(
            BLUE,
            p + r * vec3(size * 0.44, top - 10., size * 0.51),
            vec3(0.05, 17., 0.09),
            r,
        );
    }
}

// Revolve a double-walled bell profile around the pivot of the yoke.
fn bell() -> Mesh {
    let profile = [
        (0.06, -0.26),
        (0.82, -0.28),
        (0.85, -0.69),
        (1.67, -0.98),
        (1.79, -1.22),
        (1.75, -1.54),
        (1.88, -3.7),
        (2.07, -4.58),
        (2.64, -5.42),
        (3.02, -5.77),
        (3.12, -6.06),
        (3.09, -6.32),
        (2.87, -6.32),
        (2.76, -6.04),
        (2.39, -5.59),
        (1.98, -4.94),
        (1.53, -3.74),
        (1.42, -1.64),
        (0.04, -1.37),
    ];
    let mut points = vec![];
    for i in 0..48 {
        let point = |n: i32, (radius, height): (f32, f32)| {
            let angle = n as f32 * TAU / 48.;
            [radius * angle.cos(), height, radius * angle.sin()]
        };
        for pair in profile.windows(2) {
            let a = point(i, pair[0]);
            let b = point(i + 1, pair[0]);
            let c = point(i + 1, pair[1]);
            let d = point(i, pair[1]);
            points.extend([a, b, c, a, c, d]);
        }
    }
    let mut shell = Mesh::new(PrimitiveTopology::TriangleList, default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points);
    shell.compute_flat_normals();
    shell
}

fn clock_face() -> Mesh {
    let mut mesh = Mesh::from(Torus::new(4.75, 4.8));
    for k in 0..60 {
        let r = Quat::from_rotation_y(k as f32 * TAU / 60.);
        let len = if k % 5 == 0 { 0.61 } else { 0.24 };
        let mark = Mesh::from(Cuboid::new(0.053, 0.063, len)).transformed_by(
            Transform::from_translation(r * Vec3::Z * (4.9 + len * 0.5)).with_rotation(r),
        );
        mesh.merge(&mark).unwrap();
    }
    mesh
}

pub fn setup(
    mut c: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    let metal = |r, g, b, roughness| StandardMaterial {
        base_color: Color::srgb(r, g, b),
        metallic: 0.57,
        perceptual_roughness: roughness,
        ..default()
    };
    let neon = |r, g, b| StandardMaterial {
        base_color: Color::BLACK,
        emissive: LinearRgba::rgb(r, g, b),
        ..default()
    };
    let palette = [
        metal(0.085, 0.135, 0.22, 0.23),
        metal(0.021, 0.034, 0.06, 0.54),
        metal(0.67, 0.41, 0.11, 0.31),
        neon(5., 2.71, 0.41),
        neon(0.14, 2.15, 7.),
        neon(8., 6.7, 3.47),
        neon(0.045, 0.23, 0.84),
        neon(1.04, 0.59, 0.16),
        metal(0.26, 0.32, 0.45, 0.33),
    ]
    .map(|m| mats.add(m));
    let mut city = City::default();
    deck(&mut city);
    masts(&mut city);
    horizon(&mut city);
    city.finish(&mut c, &mut meshes, &palette);
    let bar = meshes.add(Cuboid::default());
    let bead = meshes.add(Sphere::new(1.).mesh().ico(2).unwrap());
    let rim = meshes.add(Torus::new(0.986, 1.));
    let shell = meshes.add(bell());
    c.spawn((
        Clockwork::Bell,
        Visibility::default(),
        Transform::from_translation(HOOK),
    ))
    .with_children(|b| {
        b.spawn((Mesh3d(shell), MeshMaterial3d(palette[BRASS].clone())));
        for (y, size, m) in [
            (-0.41, 0.92, ICE),
            (-1.21, 1.84, GOLD),
            (-1.43, 1.84, INK),
            (-1.68, 1.81, WHITE),
            (-3.71, 1.97, GOLD),
            (-4.55, 2.15, GOLD),
            (-4.69, 2.23, INK),
            (-5.92, 3.15, INK),
            (-6.07, 3.18, GOLD),
            (-6.29, 3.15, WHITE),
        ] {
            b.spawn((
                Mesh3d(rim.clone()),
                MeshMaterial3d(palette[m].clone()),
                Transform::from_xyz(0., y, 0.).with_scale(Vec3::splat(size)),
            ));
        }
        for k in 0..24 {
            let r = Quat::from_rotation_y(k as f32 * TAU / 24.);
            for (m, d, y, w, h, pitch) in [
                (INK, 1.815, -2.67, 0.23, 1.83, -0.06),
                (GOLD, 1.87, -2.67, 0.045, 1.29, -0.06),
                (WINDOW, 2.46, -5.11, 0.13, 0.71, -0.58),
            ] {
                b.spawn((
                    Mesh3d(bar.clone()),
                    MeshMaterial3d(palette[m].clone()),
                    Transform::from_translation(r * vec3(0., y, d))
                        .with_rotation(r * Quat::from_rotation_x(pitch))
                        .with_scale(vec3(w, h, 0.08)),
                ));
            }
        }
        b.spawn((
            Clockwork::Clapper,
            Transform::default(),
            Visibility::default(),
        ))
        .with_children(|b| {
            b.spawn((
                Mesh3d(bead.clone()),
                MeshMaterial3d(palette[WHITE].clone()),
                Transform::from_xyz(0., -6.31, 0.).with_scale(Vec3::splat(0.56)),
            ));
            b.spawn((
                Mesh3d(bar.clone()),
                MeshMaterial3d(palette[ICE].clone()),
                Transform::from_xyz(0., -3.3, 0.).with_scale(vec3(0.19, 6., 0.19)),
            ));
        });
    });
    let face = meshes.add(clock_face());
    for (scale, rate, material) in [(1., 1., GOLD), (1.12, -0.27, ICE)] {
        c.spawn((
            Clockwork::Dial(rate),
            Mesh3d(face.clone()),
            MeshMaterial3d(palette[material].clone()),
            Transform::from_translation(HOOK + vec3(0., -3.72, -2.6))
                .with_scale(Vec3::splat(scale)),
        ));
    }
    for side in [-1., 1.] {
        let mut from = BASE + vec3(side * 8., 18., 0.);
        for i in 1..=23 {
            let u = i as f32 / 23.;
            let to = (BASE + vec3(side * 8., 18., 0.)).lerp(HOOK + Vec3::Y * 2., u);
            c.spawn((
                Clockwork::Arc {
                    from,
                    to,
                    phase: i as f32 * 2.89 + side,
                },
                Mesh3d(bar.clone()),
                MeshMaterial3d(palette[ICE].clone()),
                Transform::default(),
            ));
            from = to;
        }
        for i in 0..6 {
            c.spawn((
                Clockwork::Pulse {
                    side,
                    offset: i as f32 / 6.,
                },
                Mesh3d(bar.clone()),
                MeshMaterial3d(palette[WHITE].clone()),
                Transform::default(),
            ));
        }
    }
    for (x, y, z, power, color) in [
        (0., 6., -5., 154000., Color::srgb(1., 0.68, 0.26)),
        (0., 9., -12., 125000., Color::srgb(0.08, 0.46, 1.)),
        (-5.1, 3.4, 1.8, 91000., Color::srgb(0.16, 0.49, 1.)),
        (5.1, 3.4, 1.8, 91000., Color::srgb(0.16, 0.49, 1.)),
        (0., 2.8, 9., 64000., Color::srgb(0.19, 0.39, 1.)),
    ] {
        c.spawn((
            PointLight {
                color,
                intensity: power,
                range: 14.,
                ..default()
            },
            Transform::from_translation(BASE + vec3(x, y, z)),
        ));
    }
}

pub fn animate(g: Res<Game>, mut nodes: Query<(&Clockwork, &mut Transform)>) {
    let t = g.ambient_time;
    let arc_point = |p: Vec3, phase: f32| {
        let envelope = ((p.z - HOOK.z) / 9. * PI).sin();
        p + vec3(
            (phase + 17. * t).sin() * 0.23,
            (phase * 1.7 - 20. * t).cos() * 0.32,
            0.,
        ) * envelope
    };
    for (part, mut pose) in &mut nodes {
        match *part {
            Clockwork::Bell => pose.rotation = Quat::from_rotation_z(0.14 * (t * 1.17).sin()),
            Clockwork::Clapper => {
                pose.rotation = Quat::from_rotation_z(-0.22 * (t * 1.17 - 0.38).sin())
            }
            Clockwork::Dial(rate) => {
                let tick = t.floor() + ((t.fract() - 0.84) / 0.16).clamp(0., 1.);
                pose.rotation = Quat::from_rotation_x(TAU * 0.25)
                    * Quat::from_rotation_y(rate * TAU * tick / 60.);
            }
            Clockwork::Arc { from, to, phase } => {
                let a = arc_point(from, phase - 2.89);
                let b = arc_point(to, phase);
                let w = 0.026 + 0.022 * (t * 3.4).sin().powi(6);
                pose.translation = (a + b) * 0.5;
                pose.rotation = Quat::from_rotation_arc(Vec3::Z, (b - a).normalize_or(Vec3::Z));
                pose.scale = vec3(w, w, a.distance(b) + w);
            }
            Clockwork::Pulse { side, offset } => {
                let u = (t * 0.45 + offset).fract();
                pose.translation = BASE + vec3(side * 5.92, 1.3 + 8.5 * u, 0.);
                pose.scale = vec3(0.07, 0.55, 0.92) * (PI * u).sin().max(0.001);
            }
        }
    }
}

use crate::{Game, Mode, level, model};
use bevy::prelude::*;
use std::f32::consts::TAU;

#[derive(Component)]
pub struct Dust(pub f32);

#[derive(Resource)]
pub struct Fx {
    pub cube: Handle<Mesh>,
    pub hot: Handle<StandardMaterial>,
    pub cold: Handle<StandardMaterial>,
    pub amber: Handle<StandardMaterial>,
    pub violet: Handle<StandardMaterial>,
    pub white: Handle<StandardMaterial>,
    pub ring: Handle<Mesh>,
}

// Batch the skyline and floor into one mesh per surface.
#[derive(Default)]
pub(crate) struct City([Option<Mesh>; 12]);
impl City {
    pub(crate) fn finish(
        self,
        c: &mut Commands,
        meshes: &mut Assets<Mesh>,
        palette: &[Handle<StandardMaterial>],
    ) {
        for (batch, mat) in self.0.into_iter().zip(palette) {
            if let Some(mesh) = batch {
                c.spawn((Mesh3d(meshes.add(mesh)), MeshMaterial3d(mat.clone())));
            }
        }
    }
    pub(crate) fn block(&mut self, m: usize, p: Vec3, size: Vec3, rot: Quat) {
        let mesh = Mesh::from(Cuboid::default()).transformed_by(Transform {
            translation: p,
            rotation: rot,
            scale: size,
        });
        if let Some(batch) = &mut self.0[m] {
            batch.merge(&mesh).unwrap();
        } else {
            self.0[m] = Some(mesh);
        }
    }
    pub(crate) fn bar(&mut self, m: usize, a: Vec3, b: Vec3, w: f32) {
        self.block(
            m,
            (a + b) * 0.5,
            vec3(w, w, a.distance(b)),
            Quat::from_rotation_arc(Vec3::Z, (b - a).normalize()),
        );
    }
}
pub fn build(
    mut c: Commands,
    a: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    let mut city = City::default();
    let mut seed = 18473u32;
    let mut rand = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as f32 / 16777216.
    };
    let metal = |r, g, b, rough| StandardMaterial {
        base_color: Color::srgb(r, g, b),
        metallic: 0.56,
        perceptual_roughness: rough,
        ..default()
    };
    let neon = |r, g, b| StandardMaterial {
        emissive: LinearRgba::rgb(r, g, b),
        base_color: Color::BLACK,
        ..default()
    };
    let palette = [
        metal(0.105, 0.135, 0.2, 0.29),
        metal(0.04, 0.05, 0.09, 0.43),
        metal(0.21, 0.23, 0.32, 0.34),
        neon(0., 5., 8.),
        neon(12., 0.015, 0.29),
        neon(0.015, 0.25, 0.46),
        neon(1.8, 0.025, 3.9),
        neon(0.6, 0.008, 0.045),
        neon(8., 1.55, 0.025),
        neon(6., 8., 10.),
        neon(0.29, 0.036, 0.002),
        neon(0.14, 0.006, 0.36),
    ]
    .map(|s| mats.add(s));
    let id = Quat::IDENTITY;
    city.block(1, vec3(0., -0.4, 0.), vec3(33., 0.5, 33.), id);
    for i in -8..8 {
        for j in -8..8 {
            let p = vec3(i as f32 * 2. + 1., -0.1, j as f32 * 2. + 1.);
            city.block(0, p, vec3(1.968, 0.2, 1.968), id);
            city.block(5, p + vec3(0.99, 0.077, 0.), vec3(0.02, 0.04, 2.), id);
            city.block(5, p + vec3(0., 0.077, 0.99), vec3(2., 0.04, 0.02), id);
            for k in [-1., 1.] {
                city.block(
                    2,
                    p + vec3(0.88 * k, 0.1, 0.88),
                    vec3(0.125, 0.007, 0.035),
                    id,
                );
            }
        }
    }
    for side in 0..4 {
        let r = Quat::from_rotation_y(side as f32 * TAU / 4.);
        let mut slab = |m, p, s| city.block(m, r * p, s, r);
        if side != 2 {
            slab(1, vec3(0., 0.35, -16.25), vec3(33., 1., 0.55));
            slab(3, vec3(0., 0.82, -15.95), vec3(32., 0.04, 0.055));
        }
        for i in -8..8 {
            let x = 2. * i as f32 + 1.;
            if side == 2 && x.abs() < 2. {
                continue;
            }
            slab(2, vec3(x, 0.37, -16.), vec3(1.92, 0.6, 0.27));
            slab(1, vec3(x, 0.45, -15.84), vec3(1.61, 0.21, 0.07));
            slab(3, vec3(x, 0.45, -15.79), vec3(0.94, 0.045, 0.055));
            for z in [-13.6, -3.65] {
                slab(1, vec3(x, 0., z), vec3(2., 0.02, 0.24));
                slab(
                    if i % 3 == 0 { 3 } else { 5 },
                    vec3(x, 0.015, z),
                    vec3(1.88, 0.012, 0.038),
                );
                for k in 0..5 {
                    slab(
                        2,
                        vec3(x - 0.9 + k as f32 * 0.1, 0.012, z - 0.073),
                        vec3(0.04, 0.01, 0.08),
                    );
                }
            }
        }
        for x in [-14.0_f32, -8., 8., 14.] {
            let h = if x.abs() > 10. { 23. } else { 15. };
            slab(1, vec3(x, h * 0.4, -17.6), vec3(2.2, h, 2.6));
            slab(2, vec3(x, h * 0.4, -16.28), vec3(1.7, h, 0.19));
            slab(1, vec3(x, h * 0.4, -16.16), vec3(1.38, h, 0.19));
            for dx in [-0.56, 0.56] {
                slab(3, vec3(x + dx, h * 0.4, -16.04), vec3(0.043, h, 0.06));
            }
            for j in 0..9 {
                slab(
                    0,
                    vec3(x, j as f32 * 1.5 + 0.6, -16.02),
                    vec3(0.91, 1.36, 0.2),
                );
                slab(
                    4,
                    vec3(x, j as f32 * 1.5 + 0.85, -15.91),
                    vec3(0.36, 0.052, 0.02),
                );
            }
        }
        for _ in 0..74 {
            let x = rand() * 96. - 48.;
            let z = -21. - rand() * 43.;
            let h = rand() * 49. + 5.;
            if (side == 2 && (x.abs() < 47. || z < -58.))
                || (side == 1 || side == 3) && x.abs() > 17.
                || side == 0 && x.abs() < 10.
            {
                continue;
            }
            let w = rand() * 3.3 + 1.;
            slab(1, vec3(x, h * 0.5 - 5., z), vec3(w, h, w));
            slab(
                0,
                vec3(x, h * 0.5 - 6., z + w * 0.5),
                vec3(w * 0.76, h, 0.28),
            );
            let lit = if rand() < 0.26 { 6 } else { 5 };
            slab(
                lit,
                vec3(x - w * 0.43, h * 0.5, z + w * 0.51),
                vec3(0.073, h * 0.77, 0.05),
            );
            for _ in 0..12 {
                slab(
                    lit,
                    vec3(x + rand() * w * 0.5, h * rand() - 5., z + w * 0.5 + 0.15),
                    vec3(0.45, 0.105, 0.05),
                );
            }
        }
        for k in 0..7 {
            let mut prev = None;
            for j in 0..=24 {
                let t = j as f32 / 24.;
                let p = r * vec3(
                    32. * t - 16.,
                    17. + k as f32 * 0.65 - (t * TAU * 0.5).sin() * (5. + k as f32 * 0.41),
                    -13. - k as f32 * 0.68,
                );
                if let Some(a) = prev {
                    city.bar(if k == 3 { 5 } else { 1 }, a, p, 0.085);
                }
                prev = Some(p);
            }
        }
    }
    let eye = vec3(0., 6.6, -19.);
    for (radius, thick, m, n) in [
        (6.3, 0.08, 4, 100),
        (5.77, 0.38, 1, 100),
        (5.44, 0.11, 4, 100),
        (4.95, 0.42, 4, 100),
        (4.4, 0.06, 7, 100),
        (6.98, 0.08, 7, 128),
    ] {
        for i in 0..n {
            if radius > 6. && i % 9 < 2 {
                continue;
            }
            let a = i as f32 * TAU / n as f32;
            let rot = Quat::from_rotation_z(a);
            city.block(
                m,
                eye + rot * Vec3::Y * radius,
                vec3(TAU * radius / n as f32 * 1.01, thick, 0.18),
                rot,
            );
            if radius > 6.9 {
                city.block(
                    if i % 4 == 0 { 4 } else { 7 },
                    eye + rot * Vec3::Y * 7.54,
                    vec3(0.05, if i % 4 == 0 { 0.81 } else { 0.23 }, 0.06),
                    rot,
                );
            }
        }
    }
    c.spawn((
        Mesh3d(meshes.add(Sphere::new(4.75))),
        MeshMaterial3d(palette[1].clone()),
        Transform::from_translation(eye),
    ));
    for i in -16..=16 {
        let x = i as f32 * 0.075;
        city.block(
            if i % 4 == 0 { 4 } else { 7 },
            eye + vec3(x, 0., 4.82),
            vec3(0.044, 6.7 * (1. - x.abs() / 1.3), 0.045),
            id,
        );
    }
    let cube = meshes.add(Cuboid::default());
    let ring = meshes.add(Torus::new(0.96, 1.));
    skyline(&mut city);
    halls(&mut city, &mut c, &a, &palette, &cube, &ring);
    city.finish(&mut c, &mut meshes, &palette);
    for x in [-12., 0., 12.] {
        for z in [-12., 0., 12.] {
            c.spawn((
                PointLight {
                    intensity: if x == 0. { 180000. } else { 160000. },
                    range: 18.,
                    color: if x == 0. {
                        Color::srgb(1., 0.035, 0.13)
                    } else {
                        Color::srgb(0.02, 0.63, 1.)
                    },
                    ..default()
                },
                Transform::from_xyz(x, 3.6, z),
            ));
        }
    }
    c.spawn((
        DirectionalLight {
            illuminance: 720.,
            color: Color::srgb(0.66, 0.77, 1.),
            ..default()
        },
        Transform::from_xyz(5., 9., 7.).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    for i in 0..780 {
        c.spawn((
            Dust(0.4 + rand() * 2.),
            Mesh3d(cube.clone()),
            MeshMaterial3d(palette[if i % 3 == 0 { 4 } else { 3 }].clone()),
            Transform::from_xyz(
                rand() * if i < 350 { 36. } else { 88. } - if i < 350 { 18. } else { 44. },
                rand() * 10.,
                if i < 350 {
                    rand() * 36. - 18.
                } else {
                    rand() * 48. + 18.
                },
            )
            .with_scale(vec3(0.017, rand() * 0.125 + 0.014, 0.017)),
        ));
    }
    c.insert_resource(Fx {
        cube,
        hot: palette[4].clone(),
        cold: palette[3].clone(),
        amber: palette[8].clone(),
        violet: palette[6].clone(),
        white: palette[9].clone(),
        ring,
    });
}

#[derive(Component)]
pub struct Gate;
#[derive(Component)]
pub struct Memory(usize);
#[derive(Component)]
pub struct Lamp(f32);
#[derive(Component)]
pub struct Apparition;

fn halls(
    city: &mut City,
    c: &mut Commands,
    a: &AssetServer,
    palette: &[Handle<StandardMaterial>],
    cube: &Handle<Mesh>,
    ring: &Handle<Mesh>,
) {
    let id = Quat::IDENTITY;
    let purple = Color::srgb(0.7, 0.085, 1.);
    let cyan = Color::srgb(0.06, 0.72, 1.);
    let gold = Color::srgb(1., 0.26, 0.035);
    for x in -11..=11 {
        for z in 4..=16 {
            if !level::home(x, z) {
                continue;
            }
            let v = ivec2(x, z);
            let base = level::world(v).with_y(0.);
            let h = level::roof(v);
            let (lit, dim, color) = if x <= -3 && z < 13 {
                (8, 10, gold)
            } else if x >= 3 {
                (6, 11, purple)
            } else if z >= 14 && x <= -2 || z <= 7 && x == 0 {
                (4, 7, Color::srgb(1., 0.02, 0.05))
            } else {
                (3, 5, cyan)
            };
            city.block(1, base - Vec3::Y * 0.21, vec3(4., 0.32, 4.), id);
            for dx in [-1., 1.] {
                for dz in [-1., 1.] {
                    city.block(0, base + vec3(dx, -0.062, dz), vec3(1.958, 0.124, 1.96), id);
                    city.block(
                        2,
                        base + vec3(dx, 0.005, dz + 0.83),
                        vec3(1.54, 0.01, 0.035),
                        id,
                    );
                }
                city.block(
                    dim,
                    base + vec3(1.54 * dx, 0.014, 0.),
                    vec3(0.044, 0.014, 4.),
                    id,
                );
                for j in 0..4 {
                    city.block(
                        if j == 0 { lit } else { 2 },
                        base + vec3(1.68 * dx, 0.014, -1.6 + 0.12 * j as f32),
                        vec3(0.17, 0.02, 0.047),
                        id,
                    );
                }
            }
            if level::exterior(v) {
                deck(city, v, lit);
                if (x + z) % 3 == 0 {
                    c.spawn((
                        Lamp((x * 7 + z * 9) as f32),
                        PointLight {
                            color,
                            intensity: 44000.,
                            range: 11.,
                            ..default()
                        },
                        Transform::from_translation(base + Vec3::Y * 3.),
                    ));
                }
                continue;
            }
            city.block(1, base + Vec3::Y * (h + 0.16), vec3(4., 0.32, 4.), id);
            let r = if x.abs() >= 3 && z != 6 {
                Quat::from_rotation_y(TAU / 4.)
            } else {
                id
            };
            for dx in [-1.0, 1.] {
                city.block(
                    0,
                    base + r * vec3(1.47 * dx, h - 0.18, 0.),
                    vec3(0.42, 0.37, 4.),
                    r,
                );
                city.block(
                    dim,
                    base + r * vec3(1.47 * dx, h - 0.375, 0.),
                    vec3(0.05, 0.032, 4.),
                    r,
                );
            }
            if (x + z) % 2 == 0 {
                city.block(2, base + Vec3::Y * (h - 0.14), vec3(1.34, 0.23, 0.63), r);
                for j in -1..=1 {
                    city.block(
                        lit,
                        base + r * vec3(0., h - 0.261, j as f32 * 0.185),
                        vec3(1.05, 0.031, 0.065),
                        r,
                    );
                }
            }
            if (x + 2 * z) % 4 == 0 || x == 0 && z % 2 == 0 {
                c.spawn((
                    Lamp((x * 31 + z * 13) as f32),
                    PointLight {
                        color,
                        intensity: 46000.,
                        range: 10.,
                        ..default()
                    },
                    Transform::from_translation(base + Vec3::Y * 3.88),
                ));
            }
            for (i, d) in level::STEPS.iter().enumerate() {
                let rot = Quat::from_rotation_y(-(i as f32) * TAU * 0.25);
                let mut panel = |m, p, s| city.block(m, base + rot * p, s, rot);
                if level::tile(x + d.x, z + d.y) {
                    let other = level::roof(v + *d);
                    if h > other {
                        panel(
                            1,
                            vec3(0., (h + other) * 0.5, -2.),
                            vec3(4., h - other, 0.3),
                        );
                    }
                    if h < other || i == 0 && x == 0 && (z == 12 || z == 5) {
                        for side in [-1., 1.] {
                            panel(2, vec3(1.86 * side, h / 2., -1.86), vec3(0.3, h, 0.28));
                            panel(lit, vec3(1.68 * side, h / 2., -1.86), vec3(0.048, h, 0.29));
                        }
                        panel(lit, vec3(0., h - 0.24, -1.86), vec3(3.5, 0.06, 0.29));
                    }
                    continue;
                }
                panel(1, vec3(0., h / 2., -2.28), vec3(4.12, h, 0.56));
                // Give the enclosed rooms a visible street-facing elevation.
                panel(0, vec3(0., h * 0.5, -2.61), vec3(3.48, h - 0.47, 0.13));
                panel(2, vec3(0., h - 0.22, -2.68), vec3(3.94, 0.28, 0.17));
                panel(dim, vec3(0., h - 0.42, -2.7), vec3(3.87, 0.086, 0.15));
                for sx in [-1., 1.] {
                    panel(2, vec3(1.76 * sx, h * 0.5, -2.75), vec3(0.16, h, 0.38));
                    panel(
                        dim,
                        vec3(1.76 * sx, h * 0.5, -2.955),
                        vec3(0.048, h - 0.55, 0.05),
                    );
                }
                for j in 0..4 {
                    panel(
                        if j == 2 && (x + z) % 3 == 0 { lit } else { dim },
                        vec3(-0.63, 1.93 + j as f32 * 0.33, -2.76),
                        vec3(1.39, 0.083, 0.085),
                    );
                }
                panel(0, vec3(0., h / 2., -1.98), vec3(3.77, h - 0.43, 0.12));
                panel(1, vec3(0., h / 2., -1.89), vec3(3.24, h - 1., 0.08));
                for side in [-1., 1.] {
                    panel(2, vec3(1.86 * side, h / 2., -1.81), vec3(0.23, h, 0.46));
                    panel(dim, vec3(1.71 * side, h / 2., -1.65), vec3(0.08, h, 0.08));
                    panel(lit, vec3(1.63 * side, 1.12, -1.58), vec3(0.046, 1.65, 0.04));
                    panel(2, vec3(1.72 * side, 0.4, -1.67), vec3(0.42, 0.8, 0.24));
                }
                panel(lit, vec3(0., 0.15, -1.8), vec3(3.1, 0.037, 0.085));
                let pod = x.abs() == 1 && z >= 13 && d.x == x
                    || x == -11 && d.x == -1
                    || z == 16 && x == -4 && d.y == 1
                    || x == 11 && d.x == 1;
                if pod {
                    c.spawn((
                        model(a, "relic.glb"),
                        Transform::from_translation(base + rot * vec3(0., 0., -1.42))
                            .with_rotation(rot),
                    ));
                } else if x >= 4 {
                    for k in -4..=4i32 {
                        let ht = h - 1.8 - (k.abs() as f32) * 0.45;
                        panel(
                            2,
                            vec3(k as f32 * 0.33, 0.6 + ht / 2., -1.72),
                            vec3(0.22, ht, 0.24),
                        );
                        panel(
                            lit,
                            vec3(k as f32 * 0.33, ht + 0.53, -1.58),
                            vec3(0.14, 0.15, 0.04),
                        );
                    }
                } else {
                    for k in 0..(h as i32 - 1) {
                        let y = k as f32 + 0.96;
                        panel(0, vec3(0., y, -1.81), vec3(2.8, 0.79, 0.22));
                        panel(1, vec3(-0.36, y, -1.69), vec3(1.86, 0.6, 0.06));
                        panel(dim, vec3(-0.36, y + 0.23, -1.645), vec3(1.74, 0.028, 0.03));
                        for l in 0..3 {
                            panel(
                                if (x + z + k + l) % 5 == 0 { lit } else { dim },
                                vec3(0.86 + 0.14 * l as f32, y + 0.18, -1.67),
                                vec3(0.067, 0.08, 0.07),
                            );
                        }
                    }
                }
                for side in [-1., 1.] {
                    city.bar(
                        0,
                        base + rot * vec3(1.8 * side, h - 1.6, -1.64),
                        base + rot * vec3(1.8 * side, h - 0.14, -0.22),
                        0.31,
                    );
                }
            }
        }
    }
    // Slack bundles descend over the nave and the two chapels.
    for (x, z, w, h) in [
        (-38., 32., 7.8, 9.8),
        (38., 36., 7.8, 9.8),
        (0., 56., 5.8, 7.35),
    ] {
        for n in 0..12 {
            let mut prev = None;
            for t in 0..=22 {
                let k = t as f32 / 22.;
                let p = vec3(
                    x + w * (2. * k - 1.),
                    h - (k * std::f32::consts::PI).sin() * (1.3 + (n % 4) as f32 * 0.58),
                    z - 4.4 + n as f32 * 0.72,
                );
                if let Some(q) = prev {
                    city.bar(
                        if n % 5 == 0 { 5 } else { 1 },
                        q,
                        p,
                        if n % 5 == 0 { 0.034 } else { 0.116 },
                    );
                }
                prev = Some(p);
            }
        }
    }
    c.spawn((
        model(a, "relic.glb"),
        Transform::from_xyz(0., 0., -13.75).with_scale(Vec3::splat(1.32)),
    ));
    for (i, node) in level::NODES.iter().enumerate() {
        let mat = palette[[8, 6, 3, 4][i]].clone();
        c.spawn((
            Memory(i),
            Transform::from_translation(*node),
            Visibility::default(),
        ))
        .with_children(|b| {
            b.spawn((
                Mesh3d(cube.clone()),
                MeshMaterial3d(mat.clone()),
                Transform::from_rotation(Quat::from_rotation_z(0.785))
                    .with_scale(Vec3::splat(0.55)),
            ));
            for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
                b.spawn((
                    Mesh3d(ring.clone()),
                    MeshMaterial3d(mat.clone()),
                    Transform::from_rotation(Quat::from_rotation_arc(Vec3::Y, axis))
                        .with_scale(Vec3::splat(0.84)),
                ));
            }
            b.spawn((
                PointLight {
                    color: [gold, purple, cyan, cyan][i],
                    intensity: 28000.,
                    range: 6.,
                    ..default()
                },
                Transform::default(),
            ));
        });
        for j in 0..40 {
            let rot = Quat::from_rotation_y(j as f32 * TAU / 40.);
            city.block(
                [8, 6, 3, 4][i],
                node.with_y(0.028) + rot * Vec3::Z * 1.42,
                vec3(0.155, 0.023, 0.068),
                rot,
            );
        }
    }
    c.spawn((
        Gate,
        Visibility::default(),
        Transform::from_xyz(0., 0., 16.),
    ))
    .with_children(|b| {
        for j in -5i32..=5 {
            b.spawn((
                Mesh3d(cube.clone()),
                MeshMaterial3d(palette[1].clone()),
                Transform::from_xyz(j as f32 * 0.38, 2.8, 0.).with_scale(vec3(0.35, 5.6, 0.32)),
            ));
            b.spawn((
                Mesh3d(cube.clone()),
                MeshMaterial3d(palette[4].clone()),
                Transform::from_xyz(j as f32 * 0.38, 2.4, 0.19).with_scale(vec3(
                    0.073,
                    3.8 - j.abs() as f32 * 0.51,
                    0.03,
                )),
            ));
        }
    });
    c.spawn((
        Apparition,
        model(a, "ice.glb"),
        Transform::from_xyz(0., 1.83, 43.),
        Visibility::Hidden,
    ));
}

#[allow(clippy::type_complexity)]
pub fn haunt(
    g: Res<Game>,

    mut lamps: Query<(&Lamp, &mut PointLight)>,
    mut memories: Query<(&Memory, &mut Transform, &mut Visibility), Without<Gate>>,
    mut ghost: Single<&mut Visibility, (With<Apparition>, Without<Memory>, Without<Gate>)>,
) {
    let t = g.ambient_time;

    **ghost = if g.scare > 0. && g.mode == Mode::Live {
        Visibility::Visible
    } else {
        Visibility::Hidden
    };
    for (lamp, mut l) in &mut lamps {
        let pulse = (t * 1.37 + lamp.0).sin();
        l.intensity = if g.scare > 0. || pulse > 0.94 {
            5400.
        } else {
            43000. + pulse * 13500.
        };
    }
    for (m, mut tform, mut v) in &mut memories {
        *v = if (m.0 < 2 && g.net.count(false) < 2)
            || (m.0 == 3 && (!g.cleared || g.mode != Mode::Live))
            || g.signals & (1 << m.0) != 0
        {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
        tform.rotation = Quat::from_euler(EulerRot::YXZ, t * 1.54, t * 0.65, 0.7);
        tform.translation.y = 1.65 + 0.16 * (t * 2.).sin();
    }
}

// The floor, map and edge lights all use the same footprint as collision.
fn deck(city: &mut City, v: IVec2, lit: usize) {
    let center = level::world(v).with_y(0.);
    let id = Quat::IDENTITY;
    let span = level::bridge(v);
    city.block(1, center - Vec3::Y * 0.72, vec3(4., 1., 4.), id);
    for (i, d) in level::STEPS.iter().enumerate() {
        let other = v + *d;
        let r = Quat::from_rotation_y(-(i as f32) * TAU * 0.25);
        let mut part = |m, p, size| city.block(m, center + r * p, size, r);
        if level::tile(other.x, other.y) {
            // Exterior lintel above an open door, never through the walkway.
            if !level::exterior(other) && other.y >= 4 {
                let roof = level::roof(other);
                part(0, vec3(0., roof, -1.88), vec3(4., 0.43, 0.35));
                part(lit, vec3(0., roof - 0.18, -1.66), vec3(3.3, 0.06, 0.12));
            }
            continue;
        }
        part(2, vec3(0., -0.06, -1.9), vec3(4., 0.21, 0.24));
        for x in [-1.74, 0., 1.74] {
            part(0, vec3(x, 0.41, -1.9), vec3(0.13, 1., 0.18));
            part(lit, vec3(x, 0.54, -1.787), vec3(0.039, 0.37, 0.038));
        }
        for y in [0.25, 0.8] {
            part(2, vec3(0., y, -1.91), vec3(4., 0.088, 0.11));
        }
        part(lit, vec3(0., 0.86, -1.91), vec3(3.87, 0.044, 0.135));
        part(lit, vec3(0., -0.54, -2.04), vec3(3.92, 0.055, 0.098));
        for j in [-1., 1.] {
            city.bar(
                2,
                center + r * vec3(j * 2., -0.23, -2.),
                center + r * vec3(0., -1.72, -2.),
                0.16,
            );
        }
    }
    if span {
        let r = if v.x == 0 || v.x.abs() == 6 && (10..=11).contains(&v.y) {
            id
        } else {
            Quat::from_rotation_y(TAU * 0.25)
        };
        for s in [-1., 1.] {
            city.block(
                1,
                center + r * vec3(1.27 * s, 0., 0.),
                vec3(0.24, 0.04, 4.),
                r,
            );
            city.block(
                lit,
                center + r * vec3(1.27 * s, 0.026, 0.),
                vec3(0.052, 0.025, 3.84),
                r,
            );
            for i in 0..8 {
                city.block(
                    2,
                    center + r * vec3(1.27 * s, 0.047, -1.94 + 0.165 * i as f32),
                    vec3(0.24, 0.038, 0.041),
                    r,
                );
            }
        }
    } else if (v.x + v.y) % 2 == 0 {
        city.block(1, center - Vec3::Y * 13., vec3(2.25, 25., 2.25), id);
        city.block(2, center - Vec3::Y * 2.6, vec3(3.55, 2.7, 3.55), id);
        for y in [4., 4.26, 10., 19.] {
            city.block(lit, center - Vec3::Y * y, vec3(2.41, 0.071, 2.41), id);
        }
    }
}

fn span(city: &mut City, p: Vec3, r: Quat, length: f32, accent: usize) {
    let point = |x, y, z| p + r * vec3(x, y, z);
    for side in [-1., 1.] {
        let x = 2.24 * side;
        for end in [-1., 1.] {
            let z = end * length * 0.5;
            city.block(1, point(x, 1.5, z), vec3(0.63, 12., 0.66), r);
            city.block(2, point(x, 3.5, z), vec3(0.72, 6.2, 0.37), r);
            city.block(accent, point(x, 3.5, z), vec3(0.106, 6.9, 0.72), r);
            city.block(9, point(x, 7.55, z), vec3(0.27, 0.21, 0.27), r);
            city.bar(0, point(x, 6.6, z), point(0., 7.7, z), 0.28);
            city.bar(accent, point(x, 6.35, z), point(0., 7.45, z), 0.045);
        }
        let at = |j: i32| {
            let t = j as f32 / 28. - 0.5;
            point(x, 2.55 + 16.6 * t * t, length * t)
        };
        for j in 0..28 {
            let here = at(j);
            city.bar(1, here, at(j + 1), 0.134);
            city.bar(
                accent,
                here + Vec3::Y * 0.11,
                at(j + 1) + Vec3::Y * 0.11,
                0.044,
            );
            let cell = level::cell(here);
            if j % 2 == 0 && !level::tile(cell.x, cell.y) {
                city.bar(2, here, here.with_y(0.), 0.049);
            }
        }
    }
}
fn skyline(city: &mut City) {
    let id = Quat::IDENTITY;
    span(
        city,
        vec3(-20., 0., 36.),
        Quat::from_rotation_y(TAU / 4.),
        16.,
        8,
    );
    span(
        city,
        vec3(20., 0., 36.),
        Quat::from_rotation_y(TAU / 4.),
        16.,
        6,
    );
    span(city, vec3(0., 0., 20.), id, 9., 4);
    for (center, radius, accent) in [
        (vec3(0., 0., 36.), 6.95, 3),
        (vec3(-28., 0., 52.), 4.2, 8),
        (vec3(28., 0., 52.), 4.2, 6),
    ] {
        for i in 0..96 {
            let r = Quat::from_rotation_y(TAU * i as f32 / 96.);
            let place = |d| center + r * vec3(0., 0.04, radius + d);
            let width = radius * TAU / 96.;
            city.block(1, place(0.), vec3(width * 1.03, 0.03, 0.58), r);
            city.block(
                if i % 4 == 0 { 9 } else { accent },
                place(0.18) + Vec3::Y * 0.02,
                vec3(width * 0.86, 0.03, 0.066),
                r,
            );
            city.block(
                2,
                place(-0.15) + Vec3::Y * 0.02,
                vec3(0.074, 0.035, 0.22),
                r,
            );
            if i % 12 == 0 {
                city.block(accent, place(-0.78), vec3(0.108, 0.024, 0.72), r);
            }
        }
    }
    // A second city hangs far below the deck. Build the windows in batches.
    let mut seed = 88551u32;
    let mut noise = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (seed >> 8) as f32 / 16777216.
    };
    for i in 0..204 {
        let a = i as f32 * 2.39996;
        let d = if i < 110 {
            49. + noise() * 26.
        } else {
            noise() * 46.
        };
        let p = vec3(a.sin() * d * 1.16, 0., 37. + a.cos() * d * 0.75);
        let top = if i < 110 {
            8. + noise() * 50.
        } else {
            -6. - noise() * 17.
        };
        if top > 0. && (p.z < 20. || p.z > 67. || p.x.abs() < 49. || (p.z > 56. && p.x.abs() < 35.))
        {
            continue;
        }
        let w = 1.8 + noise() * 3.7;
        let r = Quat::from_rotation_y(a + TAU / 2.);
        let m = [5, 11, 6, 7, 5, 3][i % 6];
        let height = top + 44.;
        city.block(1, p.with_y(top - height * 0.5), vec3(w, height, w), r);
        city.block(0, p.with_y(top), vec3(w * 0.68, 1.63, w * 0.68), r);
        city.block(m, p.with_y(top - 0.65), vec3(w + 0.1, 0.093, w + 0.1), r);
        for side in [-1., 1.] {
            city.block(
                m,
                p + r * vec3(side * w * 0.456, top - height * 0.45, w * 0.51),
                vec3(0.073, height * 0.86, 0.068),
                r,
            );
        }
        for j in 0..13 {
            let y = top - 1.4 - j as f32 * 1.15;
            city.block(
                if j % 5 == 0 { 5 } else { m },
                p + r * vec3(w * (noise() - 0.5) * 0.54, y, w * 0.51),
                vec3(0.33 * w, 0.084, 0.055),
                r,
            );
        }
    }
    for x in [-21.0_f32, 21., -15., 15.] {
        // The great spires frame the north approach without blocking a walkway.
        let p = vec3(x, 0., if x.abs() > 16. { 46. } else { 30. });
        if level::tile(level::cell(p).x, level::cell(p).y) {
            continue;
        }
        let a = if x < 0. { 8 } else { 6 };
        city.block(1, p, vec3(1.52, 29., 1.52), id);
        for z in [-0.79, 0.79] {
            city.block(a, p + vec3(0., 5., z), vec3(0.09, 17., 0.072), id);
        }
    }
}

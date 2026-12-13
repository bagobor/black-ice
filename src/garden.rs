//! The Glass Garden. Water between the paving stones is ankle-deep.
use super::*;
use crate::arena::City;
use std::f32::consts::{PI, TAU};

const CENTER: Vec3 = vec3(200., 0., -40.);
const IRON: usize = 0;
const SLATE: usize = 1;
const BRASS: usize = 2;
const GLASS: usize = 3;
const WATER: usize = 4;
const STEM: usize = 5;
const LEAF: usize = 6;
const MINT: usize = 7;
const JADE: usize = 8;
const GOLD: usize = 9;
const ROSE: usize = 10;
const PINK: usize = 11;
const ID: Quat = Quat::IDENTITY;

#[derive(Component)]
pub enum GardenMotion {
    Petal { home: Vec3, speed: f32 },
    Ripple(f32),
}

fn finishes(mats: &mut Assets<StandardMaterial>) -> [Handle<StandardMaterial>; 12] {
    let solid = |r, g, b, metallic, perceptual_roughness| StandardMaterial {
        base_color: Color::srgb(r, g, b),
        metallic,
        perceptual_roughness,
        ..default()
    };
    let glow = |r, g, b| StandardMaterial {
        emissive: LinearRgba::rgb(r, g, b),
        base_color: Color::BLACK,
        ..default()
    };
    [
        solid(0.11, 0.23, 0.24, 0.72, 0.32),
        solid(0.12, 0.19, 0.23, 0.45, 0.28),
        solid(0.73, 0.43, 0.18, 0.66, 0.35),
        StandardMaterial {
            base_color: Color::srgba(0.035, 0.32, 0.38, 0.24),
            emissive: LinearRgba::rgb(0.004, 0.12, 0.15),
            alpha_mode: AlphaMode::Blend,
            perceptual_roughness: 0.18,
            ..default()
        },
        solid(0.024, 0.113, 0.147, 0.72, 0.105),
        solid(0.035, 0.156, 0.097, 0.1, 0.52),
        solid(0.12, 0.55, 0.31, 0.1, 0.54),
        glow(0.04, 3.5, 2.35),
        glow(0.012, 0.48, 0.35),
        glow(3.8, 1.34, 0.19),
        glow(4.5, 0.06, 0.57),
        glow(1.32, 0.25, 0.45),
    ]
    .map(|mat| mats.add(mat))
}

fn arch(a: f32, z: f32) -> Vec3 {
    CENTER + vec3(18. * a.cos(), 6.25 + 10.1 * a.sin(), z)
}

fn glasshouse(city: &mut City) {
    // Elliptical trusses and a second layer of diagonal glazing bars.
    const STEPS: usize = 24;
    for i in 0..STEPS {
        let a = i as f32 * PI / STEPS as f32;
        let b = (i + 1) as f32 * PI / STEPS as f32;
        let l = arch(a, 0.);
        let r = arch(b, 0.);
        let mid = (l + r) * 0.5;
        let slope = Quat::from_rotation_arc(Vec3::X, (r - l).normalize());
        city.block(GLASS, mid, vec3(l.distance(r), 0.042, 28.), slope);
        city.bar(IRON, arch(a, -14.), arch(a, 14.), 0.095);
        if i % 4 == 0 {
            city.bar(
                JADE,
                arch(a, -14.) - Vec3::Y * 0.086,
                arch(a, 14.) - Vec3::Y * 0.086,
                0.034,
            );
        }
        for j in 0..8 {
            let z = j as f32 * 4. - 14.;
            let p = arch(a, z);
            let q = arch(b, z);
            city.bar(IRON, p, q, 0.19);
            city.bar(BRASS, p - Vec3::Y * 0.15, q - Vec3::Y * 0.15, 0.058);
            if j == 2 || j == 5 {
                city.bar(MINT, p - Vec3::Y * 0.215, q - Vec3::Y * 0.215, 0.042);
            }
            if j < 7 {
                let (s, e) = if (i + j) % 2 == 0 { (a, b) } else { (b, a) };
                city.bar(IRON, arch(s, z), arch(e, z + 4.), 0.044);
            }
        }
    }
    for s in [-1., 1.] {
        city.block(
            GLASS,
            CENTER + vec3(s * 18.06, 3.13, 0.),
            vec3(0.055, 6.25, 20.),
            ID,
        );
        city.block(
            IRON,
            CENTER + vec3(s * 18.06, 0.43, 0.),
            vec3(0.3, 0.86, 20.),
            ID,
        );
        city.block(
            MINT,
            CENTER + vec3(s * 17.9, 0.91, 0.),
            vec3(0.055, 0.035, 20.),
            ID,
        );
        for j in 0..6 {
            let p = CENTER + vec3(s * 18., 0., j as f32 * 4. - 10.);
            city.block(IRON, p + Vec3::Y * 3.15, vec3(0.45, 6.48, 0.38), ID);
            city.block(
                BRASS,
                p + vec3(-s * 0.24, 3.26, 0.),
                vec3(0.068, 4.52, 0.15),
                ID,
            );
            city.block(
                GOLD,
                p + vec3(-s * 0.3, 2.84, 0.),
                vec3(0.08, 1.52, 0.058),
                ID,
            );
            city.bar(IRON, p + Vec3::Y * 4., p + vec3(-3.2 * s, 10.2, 0.), 0.18);
        }
        // Arched end windows leave both 4 x 5.6 m passages clear.
        let face = CENTER + Vec3::Z * s * 14.;
        for x in -17i32..=17 {
            let xx = x as f32;
            let top = 6.25 + 10.1 * (1. - (xx / 18.).powi(2)).max(0.).sqrt();
            let y = if x.abs() <= 2 { 5.72 } else { 0. };
            city.block(
                GLASS,
                face + vec3(xx, (top + y) * 0.5, 0.),
                vec3(0.99, top - y, 0.053),
                ID,
            );
            city.bar(
                if x % 4 == 0 { BRASS } else { IRON },
                face + vec3(xx, y, 0.),
                face + vec3(xx, top, 0.),
                0.072,
            );
        }
        for y in [6.25, 8.5, 11.25, 13.65] {
            let w = 36. * (1. - ((y - 6.25_f32) / 10.1).powi(2)).sqrt();
            city.block(IRON, face + Vec3::Y * y, vec3(w, 0.15, 0.21), ID);
        }
        for k in [-1., 1.] {
            city.block(
                IRON,
                face + vec3(k * 8., 0.53, 0.),
                vec3(12., 1.06, 0.31),
                ID,
            );
            city.block(
                JADE,
                face + vec3(k * 8., 1.08, -s * 0.12),
                vec3(12., 0.058, 0.14),
                ID,
            );
            city.block(
                IRON,
                face + vec3(k * 2.18, 3., 0.),
                vec3(0.34, 6., 0.53),
                ID,
            );
            city.block(
                MINT,
                face + vec3(k * 2.04, 2.84, -s * 0.28),
                vec3(0.059, 5.68, 0.06),
                ID,
            );
            let corner = CENTER + vec3(k * 16., 0., s * 12.);
            city.block(IRON, corner + Vec3::Y * 3.15, vec3(4., 6.3, 4.), ID);
            for j in 0..7 {
                city.block(
                    if j % 3 == 0 { JADE } else { BRASS },
                    corner + Vec3::Y * (0.31 + j as f32 * 0.94),
                    vec3(4.04, 0.05, 4.04),
                    ID,
                );
            }
        }
        for j in 0..16 {
            let a = PI * j as f32 / 16.;
            let b = PI * (j + 1) as f32 / 16.;
            for (r, mat, w) in [
                (2.09, MINT, 0.061),
                (2.43, BRASS, 0.132),
                (4.14, JADE, 0.043),
            ] {
                let pos =
                    |angle: f32| face + vec3(r * angle.cos(), 5.64 + r * angle.sin(), -s * 0.28);
                city.bar(mat, pos(a), pos(b), w);
            }
        }
        // The silhouettes behind the glass have detached glowing crowns.
        for i in 0..19 {
            let h = 6. + ((i * 11) % 19) as f32;
            let p = CENTER + vec3(s * (24. + (i % 3) as f32 * 3.), 0., i as f32 * 3. - 27.);
            city.block(SLATE, p, vec3(2.7, h * 2., 2.6), ID);
            city.block(JADE, p + Vec3::Y * (h - 0.35), vec3(2.76, 0.085, 2.68), ID);
            city.block(
                if i % 3 == 0 { ROSE } else { JADE },
                p + vec3(-s * 1.4, h * 0.45, 0.64),
                vec3(0.082, h, 0.073),
                ID,
            );
        }
    }
}

fn lily(city: &mut City, p: Vec3, seed: f32, scale: f32) {
    let origin = p + Vec3::Y * scale * 0.28;
    city.bar(STEM, p, origin, 0.03 * scale);
    for n in 0..6 {
        let rot = Quat::from_rotation_y(seed + n as f32 * TAU / 6.);
        city.block(
            if n % 2 == 0 { STEM } else { LEAF },
            p + rot * vec3(0., 0.074, 0.29) * scale,
            vec3(0.12, 0.045, 0.51) * scale,
            rot * Quat::from_rotation_x(-0.26),
        );
        city.block(
            if seed.sin() > 0. { MINT } else { PINK },
            origin + rot * vec3(0., 0.08, 0.124) * scale,
            vec3(0.091, 0.048, 0.265) * scale,
            rot * Quat::from_rotation_x(-0.53),
        );
    }
    city.block(
        GOLD,
        origin + Vec3::Y * (scale * 0.115),
        Vec3::splat(scale * 0.105),
        ID,
    );
}

fn paths(city: &mut City) {
    city.block(WATER, CENTER - Vec3::Y * 0.2, vec3(36., 0.34, 28.), ID);
    for x in -9..9 {
        for z in -7..7 {
            let dx = x as f32 * 2. + 1.;
            let dz = z as f32 * 2. + 1.;
            let p = CENTER + vec3(dx, -0.083, dz);
            let d = dx.abs().max(dz.abs());
            if dx.abs() < 2. || dz.abs() < 2. || d == 5. || dx.abs() >= 15. || dz.abs() >= 11. {
                city.block(SLATE, p, vec3(1.965, 0.166, 1.965), ID);
                city.block(IRON, p + vec3(0., 0.09, 0.81), vec3(1.72, 0.02, 0.059), ID);
            } else {
                if (x + z) % 3 != 0 {
                    lily(
                        city,
                        p + Vec3::Y * 0.084,
                        dx + dz * 0.32,
                        0.62 + 0.22 * dz.sin(),
                    );
                }
                for s in [-1., 1.] {
                    city.block(
                        JADE,
                        p + vec3(s * 0.54, 0.061, 0.49 * dz.cos()),
                        vec3(0.41, 0.009, 0.019),
                        ID,
                    );
                }
            }
        }
    }
    for s in [-1., 1.] {
        city.block(
            BRASS,
            CENTER + vec3(s * 1.93, 0.014, 0.),
            vec3(0.11, 0.05, 28.),
            ID,
        );
        city.block(
            BRASS,
            CENTER + vec3(0., 0.014, s * 1.93),
            vec3(36., 0.05, 0.11),
            ID,
        );
        for k in 0..14 {
            city.block(
                if k % 3 == 0 { MINT } else { JADE },
                CENTER + vec3(s * 1.76, 0.023, k as f32 * 2. - 13.),
                vec3(0.036, 0.03, 1.78),
                ID,
            );
        }
        for k in 0..18 {
            city.block(
                if k % 3 == 0 { MINT } else { JADE },
                CENTER + vec3(k as f32 * 2. - 17., 0.023, s * 1.76),
                vec3(1.78, 0.03, 0.036),
                ID,
            );
        }
        for j in 0..21 {
            let x = -13. + j as f32 * 1.3;
            if x.abs() < 2.5 {
                continue;
            }
            lily(
                city,
                CENTER + vec3(x, 0., s * 13.35),
                x * 0.81,
                1.3 + 0.35 * (x * 2.1).cos(),
            );
        }
    }
    for (radius, height, width, mat) in [
        (1.85, 0.07, 0.24, IRON),
        (1.91, 0.19, 0.057, BRASS),
        (1.83, 0.28, 0.055, MINT),
    ] {
        for i in 0..44 {
            let r = Quat::from_rotation_y(TAU * i as f32 / 44.);
            city.block(
                mat,
                CENTER + r * vec3(0., height, radius),
                vec3(radius * 0.15, width, width),
                r,
            );
        }
    }
    for i in 0..25 {
        let a = i as f32 * TAU / 25.;
        lily(
            city,
            CENTER + vec3(1.55 * a.cos(), 0.1, 1.55 * a.sin()),
            a * 3.,
            1.06 + 0.61 * (2.32 * a).sin(),
        );
    }
}

fn vines(city: &mut City) {
    for i in 0..56 {
        let f = i as f32;
        let side = if i % 2 == 0 { 1. } else { -1. };
        let mut start = arch(
            0.21 + 0.63 * (0.5 + 0.5 * (f * 1.8).sin()),
            -13. + (i * 17 % 28) as f32 * 0.95,
        );
        start.x = CENTER.x + (start.x - CENTER.x) * side;
        let len = (start.y - 3.94) * (0.48 + 0.46 * (f * 2.75).cos().abs());
        let mut prev = start;
        for j in 1..=11 {
            let k = j as f32;
            let node = start
                + vec3(
                    0.22 * (k * 0.8 + f).sin(),
                    -len * k / 11.,
                    0.24 * (k * 0.54).cos(),
                );
            city.bar(STEM, prev, node, 0.046);
            let q = Quat::from_euler(EulerRot::YXZ, k * 2.4 + f, 0.73, -0.37);
            city.block(
                if j % 3 == 0 { LEAF } else { STEM },
                node + q * Vec3::Z * 0.19,
                vec3(0.165, 0.035, 0.38),
                q,
            );
            if j == 11 || j == 7 {
                city.block(
                    if i % 5 == 0 { GOLD } else { JADE },
                    node - Vec3::Y * 0.086,
                    vec3(0.069, 0.18, 0.069),
                    q,
                );
            }
            prev = node;
        }
    }
}

pub fn setup(
    mut c: Commands,
    a: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    let palette = finishes(&mut mats);
    let mut city = City::default();
    glasshouse(&mut city);
    paths(&mut city);
    vines(&mut city);
    city.finish(&mut c, &mut meshes, &palette);
    c.spawn((
        model(&a, "blossom.glb"),
        Transform::from_translation(CENTER),
    ));
    for x in [-12., 0., 12.] {
        for z in [-5., 5.] {
            c.spawn((
                PointLight {
                    color: if x == 0. {
                        Color::srgb(1., 0.17, 0.35)
                    } else {
                        Color::srgb(0.03, 0.96, 0.66)
                    },
                    intensity: if x == 0. { 103000. } else { 82000. },
                    range: 14.,
                    ..default()
                },
                Transform::from_translation(CENTER + vec3(x, 4.1, z)),
            ));
        }
    }
    let petal = meshes.add(Sphere::new(1.).mesh().ico(0).unwrap());
    for i in 0..172 {
        let f = i as f32;
        let r = 1.4 + 5.97 * (f * 3.41).sin().abs();
        let home = vec3(
            r * (f * 2.4).cos(),
            (f * 4.51).rem_euclid(9.),
            r * (f * 2.4).sin(),
        );
        c.spawn((
            GardenMotion::Petal {
                home,
                speed: 0.42 + 0.56 * (f * 1.77).sin().abs(),
            },
            Mesh3d(petal.clone()),
            MeshMaterial3d(palette[if i % 7 == 0 { ROSE } else { PINK }].clone()),
            Transform::from_translation(CENTER + home).with_scale(vec3(0.07, 0.018, 0.04)),
        ));
    }
    let ripple = meshes.add(Torus::new(0.983, 1.));
    for i in 0..16 {
        let x = if i % 2 == 0 { 1. } else { -1. };
        let z = if i % 4 < 2 { 1. } else { -1. };
        c.spawn((
            GardenMotion::Ripple(i as f32 * 0.317),
            Mesh3d(ripple.clone()),
            MeshMaterial3d(palette[JADE].clone()),
            Transform::from_translation(
                CENTER + vec3(x * (7. + 2. * (i / 4) as f32), -0.012, z * 7.85),
            ),
        ));
    }
}

pub fn animate(g: Res<Game>, mut actors: Query<(&GardenMotion, &mut Transform)>) {
    let t = g.ambient_time;
    for (motion, mut pose) in &mut actors {
        match *motion {
            GardenMotion::Petal { home, speed } => {
                let angle = t * speed + home.x;
                pose.translation = CENTER
                    + home.with_y((home.y - t * speed).rem_euclid(9.))
                    + vec3(0.71 * angle.cos(), 0., 0.52 * (angle * 1.3).sin());
                pose.rotation =
                    Quat::from_euler(EulerRot::YXZ, angle * 2.5, angle * 1.35, angle * 1.86);
            }
            GardenMotion::Ripple(offset) => {
                let u = (t * 0.53 + offset).fract().max(0.002);
                pose.scale = vec3(u, 0.11, u) * (1. - u.powi(8)).max(0.004) * 0.89;
            }
        }
    }
}

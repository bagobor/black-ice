//! Stair treads, upper deck and lift carriage.
use super::*;
use crate::arena::City;
use std::f32::consts::FRAC_PI_2;

const DARK: usize = 0;
const STEEL: usize = 1;
const DECK: usize = 2;
const BRASS: usize = 3;
const AMBER: usize = 4;
const BLUE: usize = 5;
const WHITE: usize = 6;
const ID: Quat = Quat::IDENTITY;
use crate::ops::{LIFT, TOP};

#[derive(Component)]
pub enum Motion {
    Carriage,
    Beacon(f32),
}

fn stairs(city: &mut City) {
    let base = vec3(196., 0., 10.);
    for step in 0..16 {
        let h = (step + 1) as f32 * 0.2;
        let edge = base + vec3(0., h, -0.5 * step as f32);
        let middle = edge - Vec3::Z * 0.25;
        city.block(
            DARK,
            middle - Vec3::Y * (h * 0.5 + 0.025),
            vec3(3.58, h - 0.05, 0.5),
            ID,
        );
        city.block(DECK, middle - Vec3::Y * 0.028, vec3(3.48, 0.056, 0.485), ID);
        city.block(STEEL, edge - Vec3::Y * 0.038, vec3(3.58, 0.076, 0.048), ID);
        city.block(
            if step % 4 == 0 { AMBER } else { BRASS },
            edge + vec3(0., -0.05, 0.029),
            vec3(3.26, 0.026, 0.014),
            ID,
        );
        for side in [-1., 1.] {
            let end = middle + Vec3::X * side * 1.66;
            city.block(BRASS, end, vec3(0.25, 0.018, 0.46), ID);
            city.block(BLUE, end + Vec3::Y * 0.015, vec3(0.054, 0.014, 0.38), ID);
            for z in [-0.12, 0., 0.12] {
                city.block(
                    DARK,
                    middle + vec3(side * 0.92, 0.004, z),
                    vec3(0.96, 0.01, 0.023),
                    ID,
                );
            }
            if step % 4 == 0 {
                city.bar(
                    AMBER,
                    middle + vec3(0., 0.016, -0.13),
                    middle + vec3(0.35 * side, 0.016, 0.12),
                    0.04,
                );
            }
        }
    }
    let landing = vec3(196., 3.2, 0.);
    city.block(DARK, landing - 1.61 * Vec3::Y, vec3(3.58, 3.18, 4.), ID);
    for x in [-0.89, 0.89] {
        for z in [-1.5, -0.5, 0.5, 1.5] {
            city.block(
                DECK,
                landing + vec3(x, -0.04, z),
                vec3(1.75, 0.08, 0.98),
                ID,
            );
        }
    }
    for side in [-1., 1.] {
        let foot = base + vec3(1.74 * side, 0.23, 0.);
        let rim = landing + vec3(1.74 * side, 0.23, 2.);
        city.bar(STEEL, foot, rim, 0.114);
        city.bar(BLUE, foot + Vec3::Y * 0.064, rim + Vec3::Y * 0.064, 0.032);
        city.bar(STEEL, rim, rim - Vec3::Z * 3.95, 0.114);
        city.bar(
            BLUE,
            rim + Vec3::Y * 0.064,
            rim + vec3(0., 0.064, -3.95),
            0.032,
        );
        let x = side * 1.81;
        for z in [-1.81, 0., 1.81] {
            city.block(STEEL, vec3(196. + x, 1.58, z), vec3(0.11, 3.16, 0.17), ID);
            city.block(
                AMBER,
                vec3(196. + x * 1.035, 2.56, z),
                vec3(0.028, 0.54, 0.066),
                ID,
            );
        }
        for j in 0..4 {
            let z0 = 2. + j as f32 * 2.;
            city.bar(
                BRASS,
                vec3(196. + x, 2.96 - j as f32 * 0.8, z0),
                vec3(196. + x, 0.08, z0 + 1.94),
                0.074,
            );
        }
    }
    city.block(
        AMBER,
        landing + vec3(0., 0.012, -1.84),
        vec3(3.36, 0.025, 0.043),
        ID,
    );
}

fn gantry(city: &mut City) {
    let upper = LIFT + Vec3::Y * TOP;
    let east = Quat::from_rotation_y(FRAC_PI_2);
    // The car runs between the gold channels, leaving both doors open.
    for side in [-1., 1.] {
        for z in [-1.74, 1.74] {
            let p = LIFT + vec3(side * 1.73, 0., z);
            city.block(DARK, p + Vec3::Y * 3.5, vec3(0.23, 7., 0.23), ID);
            city.block(BRASS, p + Vec3::Y * 3.5, vec3(0.275, 7., 0.135), ID);
            city.block(
                BLUE,
                p + vec3(side * 0.145, 3.52, 0.),
                vec3(0.024, 6.91, 0.052),
                ID,
            );
            for y in [0.17, TOP, 6.97] {
                city.block(STEEL, p + Vec3::Y * y, vec3(0.34, 0.21, 0.34), ID);
                city.block(AMBER, p + Vec3::Y * (y + 0.03), vec3(0.36, 0.038, 0.36), ID);
            }
        }
        city.block(
            STEEL,
            LIFT + vec3(side * 1.73, 7.05, 0.),
            vec3(0.218, 0.25, 3.7),
            ID,
        );
        city.block(
            STEEL,
            LIFT + vec3(0., 7.05, side * 1.74),
            vec3(3.7, 0.25, 0.218),
            ID,
        );
        city.block(
            WHITE,
            LIFT + vec3(0., 6.9, side * 1.74),
            vec3(1.55, 0.04, 0.06),
            ID,
        );
    }
    // Dot matrix lettering faces the approach from the main bridge.
    let sign = LIFT + vec3(1.79, 7.12, 0.);
    city.block(DARK, sign, vec3(0.16, 1.02, 3.34), ID);
    for j in [-1., 1.] {
        city.block(
            AMBER,
            sign + vec3(0.088, j * 0.46, 0.),
            vec3(0.028, 0.043, 3.27),
            ID,
        );
    }
    for (i, glyph) in [
        [4, 4, 4, 4, 7],
        [7, 2, 2, 2, 7],
        [7, 4, 6, 4, 4],
        [7, 2, 2, 2, 2],
    ]
    .iter()
    .enumerate()
    {
        for (row, bits) in glyph.iter().enumerate() {
            for col in 0..3 {
                if bits & (4 >> col) != 0 {
                    let cell = vec3(
                        (i as f32 * 4. + col as f32 - 7.) * 0.163,
                        (2. - row as f32) * 0.163,
                        0.091,
                    );
                    city.block(AMBER, sign + east * cell, vec3(0.136, 0.136, 0.041), east);
                }
            }
        }
    }
    for i in 0..8 {
        let center = upper - Vec3::Z * (1.85 + 8.15 * (i as f32 + 0.5) / 8.);
        city.block(
            DARK,
            center - Vec3::Y * 0.185,
            vec3(3.7, 0.33, 8.15 / 8.),
            ID,
        );
        city.block(DECK, center - Vec3::Y * 0.024, vec3(3.37, 0.048, 0.993), ID);
        for side in [-1., 1.] {
            let p = center + Vec3::X * (side * 1.74);
            city.block(BRASS, p, vec3(0.16, 0.09, 1.01), ID);
            city.block(BLUE, p + Vec3::Y * 0.054, vec3(0.05, 0.022, 0.94), ID);
            city.block(STEEL, p - Vec3::Y * 0.22, vec3(0.27, 0.3, 0.185), ID);
            if i < 5 && i % 2 == 0 {
                city.bar(
                    AMBER,
                    center + vec3(0., 0.015, -0.2),
                    center + vec3(0.58 * side, 0.015, 0.19),
                    0.055,
                );
            }
        }
    }
}

pub fn setup(
    mut c: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    let metal = |r, g, b| StandardMaterial {
        base_color: Color::srgb(r, g, b),
        metallic: 0.52,
        perceptual_roughness: 0.37,
        ..default()
    };
    let glow = |r, g, b| StandardMaterial {
        emissive: LinearRgba::rgb(r, g, b),
        base_color: Color::BLACK,
        ..default()
    };
    let palette = [
        metal(0.044, 0.051, 0.086),
        metal(0.35, 0.425, 0.51),
        metal(0.174, 0.233, 0.32),
        metal(0.86, 0.49, 0.13),
        glow(5.1, 1.78, 0.081),
        glow(0.036, 2.62, 5.52),
        glow(3., 3.9, 4.85),
    ]
    .map(|m| mats.add(m));
    let mut city = City::default();
    stairs(&mut city);
    gantry(&mut city);
    city.finish(&mut c, &mut meshes, &palette);
    let cube = meshes.add(Cuboid::default());
    c.spawn((
        Motion::Carriage,
        Transform::from_translation(LIFT),
        Visibility::default(),
    ))
    .with_children(|b| {
        let mut slab = |m: usize, p: Vec3, s: Vec3, r: Quat| {
            b.spawn((
                Mesh3d(cube.clone()),
                MeshMaterial3d(palette[m].clone()),
                Transform::from_translation(p)
                    .with_rotation(r)
                    .with_scale(s),
            ));
        };
        slab(DARK, vec3(0., -0.21, 0.), vec3(3.7, 0.42, 3.7), ID);
        slab(DECK, vec3(0., 0.022, 0.), vec3(3.2, 0.036, 3.2), ID);
        for i in 0..4 {
            let r = Quat::from_rotation_y(i as f32 * FRAC_PI_2);
            slab(
                AMBER,
                r * vec3(0., -0.145, 1.85),
                vec3(3.45, 0.05, 0.022),
                r,
            );
            slab(BRASS, r * vec3(0., 0.029, 1.69), vec3(3.2, 0.045, 0.225), r);
            for j in 0..12 {
                slab(
                    DARK,
                    r * vec3(-1.395 + j as f32 * 0.254, 0.068, 1.69),
                    vec3(0.113, 0.022, 0.246),
                    r * Quat::from_rotation_y(-0.48),
                );
            }
            slab(BLUE, r * vec3(0., 0.056, 1.45), vec3(2.86, 0.023, 0.06), r);
        }
        for y in [-0.125, -0.34] {
            slab(STEEL, vec3(0., y, 0.), vec3(3.69, 0.057, 3.69), ID);
        }
        for side in [-1., 1.] {
            for z in [-0.32, 0.48] {
                slab(
                    AMBER,
                    vec3(side * 0.447, 0.063, z),
                    vec3(1.1, 0.034, 0.12),
                    Quat::from_rotation_y(-side * 0.63),
                );
            }
        }
    });
    for j in 0..3 {
        c.spawn((
            Motion::Beacon(j as f32 * 0.68),
            Mesh3d(cube.clone()),
            MeshMaterial3d(palette[AMBER].clone()),
            Transform::from_xyz(186.37, 1., -72.).with_scale(vec3(0.05, 0.069, 1.1)),
        ));
    }
}

pub fn animate(g: Res<Game>, mut q: Query<(&Motion, &mut Transform)>) {
    for (part, mut t) in &mut q {
        match *part {
            Motion::Carriage => t.translation.y = g.ops.lift,
            Motion::Beacon(phase) => {
                let u = (g.ambient_time * 0.85 + phase).rem_euclid(2.04);
                t.translation.y = g.ops.lift + 0.21 + u;
                t.scale.z = 1.22 * (1. - u / 2.04) + 0.14;
            }
        }
    }
}

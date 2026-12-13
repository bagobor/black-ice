//! Five overhead landmarks for Line 09. Their motion has no collision or combat state.
use super::*;
use bevy::mesh::PrimitiveTopology;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

const INK: usize = 0;
const PLATE: usize = 1;
const BRASS: usize = 2;
const GOLD: usize = 3;
const IVORY: usize = 4;
const CYAN: usize = 5;
const BLUE: usize = 6;
const JADE: usize = 7;
const ROSE: usize = 8;
const INDIGO: usize = 9;
const ID: Quat = Quat::IDENTITY;
type Palette = [Handle<StandardMaterial>; 10];

#[derive(Component)]
pub enum Motion {
    Rotor(f32),
    Rain(Vec3, f32),
    Dish(f32),
    Arm(f32, f32),
    Orbit(f32),
}

fn hub(id: usize, height: f32) -> Vec3 {
    level::world(crate::district::center(id)).with_y(height)
}

fn assembly(boxes: impl IntoIterator<Item = (Vec3, Vec3, Quat)>) -> Mesh {
    let mut parts = boxes.into_iter().map(|(p, size, r)| {
        Mesh::from(Cuboid::from_size(size))
            .transformed_by(Transform::from_translation(p).with_rotation(r))
    });
    let mut mesh = parts.next().unwrap();
    for piece in parts {
        mesh.merge(&piece).unwrap();
    }
    mesh
}

fn rain_engine(city: &mut City, c: &mut Commands, meshes: &mut Assets<Mesh>, mats: &Palette) {
    let p = hub(14, 12.9);
    for (m, r, y, w) in [
        (INK, 6.7, 0.65, 0.54),
        (CYAN, 6.72, 0.29, 0.05),
        (BLUE, 5.86, 1.63, 0.13),
        (CYAN, 2.12, -0.78, 0.085),
    ] {
        c.spawn((
            Mesh3d(meshes.add(Torus::new(r - w, r + w))),
            MeshMaterial3d(mats[m].clone()),
            Transform::from_translation(p + Vec3::Y * y),
        ));
    }
    for i in 0..24 {
        let r = Quat::from_rotation_y(i as f32 * TAU / 24.);
        let base = p + r * Vec3::X * 6.69;
        city.block(PLATE, base, vec3(0.86, 1.88, 0.77), r);
        city.block(CYAN, base - Vec3::Y, vec3(0.48, 0.11, 0.29), r);
        if i % 3 == 0 {
            city.bar(PLATE, base, p + Vec3::Y * 3.43, 0.23);
            city.bar(BLUE, base + Vec3::Y * 0.27, p + Vec3::Y * 3.7, 0.078);
        }
    }
    for (i, speed) in [(0, 0.73), (1, -0.94)] {
        let blades = assembly((0..20).map(|j| {
            let r = Quat::from_rotation_y(j as f32 * TAU / 20.);
            (
                r * Vec3::X * 4.16,
                vec3(4.08, 0.18, 0.48),
                r * Quat::from_rotation_x(0.62),
            )
        }));
        c.spawn((
            Motion::Rotor(speed),
            Mesh3d(meshes.add(blades)),
            MeshMaterial3d(mats[if i == 0 { PLATE } else { BLUE }].clone()),
            Transform::from_translation(p + Vec3::Y * (i as f32 * 0.94 - 0.25)),
        ));
    }
    c.spawn((
        Mesh3d(meshes.add(Sphere::new(1.7).mesh().ico(2).unwrap())),
        MeshMaterial3d(mats[CYAN].clone()),
        Transform::from_translation(p),
    ));
    let streak = meshes.add(Cuboid::default());
    for i in 0..80 {
        let a = 2.39996 * i as f32;
        let offset = vec3(a.cos(), 0., a.sin()) * (1.8 + (i % 11) as f32 * 0.48);
        c.spawn((
            Motion::Rain(p + offset, a),
            Mesh3d(streak.clone()),
            MeshMaterial3d(mats[if i % 4 == 0 { CYAN } else { BLUE }].clone()),
            Transform::from_scale(vec3(0.042, 0.33 + (i % 6) as f32 * 0.172, 0.042)),
        ));
    }
}

fn orchard(
    city: &mut City,
    c: &mut Commands,
    meshes: &mut Assets<Mesh>,
    mats: &Palette,
    a: &AssetServer,
) {
    let p = hub(16, 10.4);
    c.spawn((
        model(a, "blossom.glb"),
        Transform::from_translation(p).with_rotation(Quat::from_rotation_y(PI)),
    ));
    for i in 0..32 {
        let r = Quat::from_rotation_y(TAU * i as f32 / 32.);
        let reach = 4.26 + (i * 13 % 7) as f32 * 0.19;
        let drop = 1.43 + (i * 19 % 9) as f32 * 0.26;
        city.block(
            INK,
            p + r * vec3(reach * 0.5, -0.51, 0.),
            vec3(reach, 0.97, 0.988),
            r,
        );
        city.bar(
            PLATE,
            p + r * vec3(reach, -0.45, 0.),
            p + r * vec3(1.32, -2.8, 0.),
            0.46,
        );
        let leaf = p + r * Vec3::X * reach;
        city.block(JADE, leaf - Vec3::Y * 0.1, vec3(0.37, 0.16, 0.72), r);
        city.bar(JADE, leaf, leaf - Vec3::Y * drop, 0.039);
        city.block(ROSE, leaf - Vec3::Y * drop, vec3(0.145, 0.4, 0.145), r);
        if i % 2 == 0 {
            city.bar(BRASS, leaf, p + r * vec3(1.56, 1.84, 0.), 0.058);
        }
    }
    for (radius, y, mat) in [
        (4.05, -1.32, JADE),
        (2.41, -2.36, ROSE),
        (1.38, -3.11, JADE),
    ] {
        c.spawn((
            Mesh3d(meshes.add(Torus::new(radius - 0.058, radius + 0.058))),
            MeshMaterial3d(mats[mat].clone()),
            Transform::from_translation(p + Vec3::Y * y),
        ));
    }
    let ornaments = assembly((0..23).map(|j| {
        let r = Quat::from_rotation_y(j as f32 * TAU / 23.);
        (
            r * Vec3::X * 6.4,
            vec3(0.19, 0.43, 0.19),
            r * Quat::from_rotation_z(PI * 0.25),
        )
    }));
    c.spawn((
        Motion::Rotor(-0.22),
        Mesh3d(meshes.add(ornaments)),
        MeshMaterial3d(mats[ROSE].clone()),
        Transform::from_translation(p - Vec3::Y * 0.75),
    ));
}

// Each dish has two faces. The gold ribs follow the same parabolic section.
fn bowl_point(i: usize, k: usize) -> Vec3 {
    let a = i as f32 * TAU / 48.;
    let d = k as f32 * 0.125;
    vec3(d * a.cos(), 0.37 * d * d, d * a.sin())
}

fn dish_mesh() -> Mesh {
    let mut points = Vec::new();
    for i in 0..48 {
        for k in 0..8 {
            let a = bowl_point(i, k).to_array();
            let b = bowl_point(i + 1, k).to_array();
            let c = bowl_point(i + 1, k + 1).to_array();
            let d = bowl_point(i, k + 1).to_array();
            if k > 0 {
                points.extend([a, b, c, c, b, a]);
            }
            points.extend([a, c, d, d, c, a]);
        }
    }
    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, points);
    mesh.compute_flat_normals();
    mesh
}

fn array(city: &mut City, c: &mut Commands, meshes: &mut Assets<Mesh>, mats: &Palette) {
    let dish = meshes.add(dish_mesh());
    let rim = meshes.add(Torus::new(0.973, 1.017));
    let inner = meshes.add(Torus::new(0.63, 0.645));
    let cap = meshes.add(Sphere::new(0.085));
    let braces = meshes.add(assembly((0..12).flat_map(|i| {
        let n = if i % 3 == 0 { 9 } else { 8 };
        (0..n).map(move |j| {
            let a = bowl_point(i * 4, j);
            let b = if j == 8 {
                Vec3::Y * 0.94
            } else {
                bowl_point(i * 4, j + 1)
            };
            (
                (a + b) * 0.5 + Vec3::Y * 0.009,
                vec3(0.018, 0.018, a.distance(b)),
                Quat::from_rotation_arc(Vec3::Z, (b - a).normalize()),
            )
        })
    })));
    let base = hub(18, 6.15);
    city.block(INK, base, vec3(17., 0.86, 3.6), ID);
    for side in [-1., 1.] {
        city.block(
            GOLD,
            base + vec3(0., -0.478, side * 1.64),
            vec3(16.36, 0.065, 0.073),
            ID,
        );
    }
    for i in -1i32..=1 {
        let x = i as f32;
        let p = base
            + vec3(
                x * 6.11,
                if i == 0 { 6.31 } else { 3.03 },
                if i == 0 { 1. } else { -0.61 },
            );
        let size = if i == 0 { 4.12 } else { 2.61 };
        for s in [-1., 1.] {
            let foot = vec3(p.x + s * 1.25, base.y, p.z);
            city.bar(BRASS, foot, p, 0.39);
            city.bar(GOLD, foot - Vec3::Z * 0.24, p - Vec3::Z * 0.24, 0.055);
        }
        c.spawn((
            Motion::Dish(x),
            Visibility::default(),
            Transform::from_translation(p).with_scale(Vec3::splat(size)),
        ))
        .with_children(|children| {
            for (part, mat, y) in [
                (&dish, PLATE, 0.),
                (&rim, GOLD, 0.37),
                (&inner, IVORY, 0.16),
                (&cap, IVORY, 0.94),
                (&braces, BRASS, 0.),
            ] {
                children.spawn((
                    Mesh3d(part.clone()),
                    MeshMaterial3d(mats[mat].clone()),
                    Transform::from_xyz(0., y, 0.),
                ));
            }
        });
    }
}

fn clock(city: &mut City, c: &mut Commands, meshes: &mut Assets<Mesh>, mats: &Palette) {
    let p = hub(20, 13.2);
    let vertical = Quat::from_rotation_x(FRAC_PI_2);
    for (r, w, m) in [
        (6.45, 0.29, INK),
        (6.72, 0.039, CYAN),
        (6.24, 0.08, BLUE),
        (5.14, 0.058, BLUE),
        (2.55, 0.043, INDIGO),
        (0.81, 0.15, GOLD),
    ] {
        c.spawn((
            Mesh3d(meshes.add(Torus::new(r - w, r + w))),
            MeshMaterial3d(mats[m].clone()),
            Transform::from_translation(p).with_rotation(vertical),
        ));
    }
    for i in 0..60 {
        let r = Quat::from_rotation_z(i as f32 * TAU / 60.);
        let major = i % 5 == 0;
        city.block(
            if major { IVORY } else { BLUE },
            p + r * Vec3::Y * 5.67,
            vec3(
                if major { 0.16 } else { 0.05 },
                if major { 0.78 } else { 0.32 },
                0.16,
            ),
            r,
        );
        if major {
            city.block(
                GOLD,
                p + r * Vec3::Y * 6.89,
                Vec3::splat(0.29),
                r * Quat::from_rotation_z(0.785),
            );
        }
    }
    for i in 0..2 {
        let length = if i == 0 { 3.2 } else { 4.91 };
        let speed = if i == 0 { 0.053 } else { 0.636 };
        let hand = assembly([
            (
                Vec3::Y * (length * 0.5 - 0.54),
                vec3(0.105, length + 1.08, 0.16),
                ID,
            ),
            (
                Vec3::Y * length,
                vec3(0.37, 0.37, 0.22),
                Quat::from_rotation_z(PI / 4.),
            ),
        ]);
        c.spawn((
            Motion::Arm(speed, if i == 0 { 2.5 } else { 0.12 }),
            Mesh3d(meshes.add(hand)),
            MeshMaterial3d(mats[if i == 0 { GOLD } else { CYAN }].clone()),
            Transform::from_translation(p + Vec3::Z * (i as f32 * 0.22 - 0.11)),
        ));
    }
    let ring = meshes.add(Torus::new(4.11, 4.148));
    let star = meshes.add(Sphere::new(0.22));
    for i in 0..3 {
        c.spawn((
            Motion::Orbit(i as f32),
            Transform::from_translation(p),
            Visibility::default(),
        ))
        .with_children(|b| {
            b.spawn((Mesh3d(ring.clone()), MeshMaterial3d(mats[INDIGO].clone())));
            for k in 0..5 {
                let a = k as f32 * TAU / 5.;
                b.spawn((
                    Mesh3d(star.clone()),
                    MeshMaterial3d(mats[IVORY].clone()),
                    Transform::from_xyz(4.13 * a.cos(), 0., 4.13 * a.sin()),
                ));
            }
        });
    }
}

pub fn setup(
    mut c: Commands,
    a: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    let surface = |r, g, b, metal, power| StandardMaterial {
        base_color: Color::srgb(r, g, b),
        metallic: metal,
        emissive: LinearRgba::rgb(r * power, g * power, b * power),
        perceptual_roughness: 0.33,
        ..default()
    };
    let palette = [
        surface(0.029, 0.04, 0.083, 0.68, 0.09),
        surface(0.29, 0.34, 0.47, 0.5, 0.19),
        surface(0.62, 0.31, 0.059, 0.47, 0.3),
        surface(1., 0.35, 0.032, 0., 5.8),
        surface(0.98, 0.89, 0.71, 0., 6.3),
        surface(0.01, 0.83, 1., 0., 6.),
        surface(0.016, 0.127, 1., 0., 3.5),
        surface(0.031, 1., 0.49, 0., 3.9),
        surface(1., 0.045, 0.36, 0., 4.7),
        surface(0.16, 0.05, 1., 0., 2.3),
    ]
    .map(|material| mats.add(material));
    let mut city = City::default();

    rain_engine(&mut city, &mut c, &mut meshes, &palette);
    std::mem::take(&mut city).finish(&mut c, &mut meshes, &palette);
    orchard(&mut city, &mut c, &mut meshes, &palette, &a);
    std::mem::take(&mut city).finish(&mut c, &mut meshes, &palette);
    array(&mut city, &mut c, &mut meshes, &palette);
    std::mem::take(&mut city).finish(&mut c, &mut meshes, &palette);
    clock(&mut city, &mut c, &mut meshes, &palette);
    city.finish(&mut c, &mut meshes, &palette);
}

pub fn animate(g: Res<Game>, mut q: Query<(&Motion, &mut Transform)>) {
    let t = g.ambient_time;
    for (motion, mut pose) in &mut q {
        match *motion {
            Motion::Rotor(speed) => pose.rotation = Quat::from_rotation_y(speed * t),
            Motion::Rain(base, seed) => {
                let d = (t * (0.44 + 0.125 * seed.cos()) + seed).rem_euclid(1.);
                pose.translation = base - Vec3::Y * (1.39 + d * 5.31);
            }
            Motion::Dish(phase) => {
                pose.rotation =
                    Quat::from_rotation_y(phase * 0.4 + 0.43 * (0.44 * t + phase).sin())
                        * Quat::from_rotation_x(-1.04 + 0.25 * (0.87 * t + phase).cos());
            }
            Motion::Arm(rate, start) => pose.rotation = Quat::from_rotation_z(start + rate * t),
            Motion::Orbit(phase) => {
                pose.rotation = Quat::from_euler(
                    EulerRot::YXZ,
                    phase * 2.095 + t * 0.28,
                    0.85 + phase * 0.42,
                    t * 0.32,
                )
            }
        }
    }
}

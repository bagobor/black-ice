//! Spillway. A central jetty cuts into a flooded channel. Two long stairways
//! flank the dam, with the pump control on the upper western service deck.
use super::*;
use crate::arena::City;
use std::f32::consts::{FRAC_PI_2, TAU};

pub const MAP: [&str; 17] = [
    "###############",
    "#.............#",
    "#..##....##...#",
    "#..##....##...#",
    "#.............#",
    "#..#######....#",
    "#..~~~~~~~....#",
    "#..~~~####....#",
    "#..~~~~~~~~....",
    "#..~~...~~....#",
    "#..~~~~.~~.##.#",
    "#..~~~~.~~.##.#",
    "#..~~~..~~....#",
    "#.............#",
    "###...##..###.#",
    "#####.........#",
    "#######.#######",
];
pub const GOAL: IVec2 = ivec2(-5, -6);
pub const VIEW: (Vec3, Vec3) = (vec3(0., 1.75, 20.), vec3(-3., 6., -14.));
pub const CEILING: f32 = 65.;
pub fn height(local: Vec3) -> f32 {
    ((-local.z - 10.) * 2.).ceil().clamp(0., 24.) * 0.18
}

const ROCK: usize = 0;
const STEEL: usize = 1;
const BLACK: usize = 2;
const RUST: usize = 3;
const AMBER: usize = 4;
const MINT: usize = 5;
const GREEN: usize = 6;
const WHITE: usize = 7;
const SICK: usize = 8;
const STAIN: usize = 9;
const WATER: usize = 10;
const ID: Quat = Quat::IDENTITY;
type Palette = [Handle<StandardMaterial>; 11];

#[derive(Component)]
pub enum Flow {
    Reservoir,
    Foam(f32),
    Runoff(f32),
    Fan(f32),
}

fn finishes(mats: &mut Assets<StandardMaterial>) -> Palette {
    let metal = |r, g, b, m, q| StandardMaterial {
        base_color: Color::srgb(r, g, b),
        metallic: m,
        perceptual_roughness: q,
        ..default()
    };
    let glow = |r, g, b| StandardMaterial {
        emissive: LinearRgba::rgb(r, g, b),
        base_color: Color::BLACK,
        ..default()
    };
    [
        metal(0.32, 0.35, 0.36, 0.1, 0.83),
        metal(0.24, 0.30, 0.33, 0.76, 0.24),
        metal(0.033, 0.048, 0.063, 0.38, 0.42),
        metal(0.74, 0.265, 0.052, 0.54, 0.46),
        glow(5., 1.43, 0.012),
        glow(0.08, 2.6, 1.76),
        glow(0.04, 0.46, 0.32),
        glow(4.3, 5.2, 6.),
        glow(0.81, 2.86, 0.08),
        metal(0.08, 0.132, 0.116, 0.37, 0.48),
        StandardMaterial {
            base_color: Color::srgb(0.035, 0.28, 0.188),
            metallic: 0.42,
            perceptual_roughness: 0.12,
            emissive: LinearRgba::rgb(0.012, 0.165, 0.044),
            ..default()
        },
    ]
    .map(|m| mats.add(m))
}
fn local_tile(x: i32, z: i32) -> u8 {
    if (-7..=7).contains(&x) && (-8..=8).contains(&z) {
        MAP[(z + 8) as usize].as_bytes()[(x + 7) as usize]
    } else {
        b'#'
    }
}

fn floors(
    c: &mut Commands,
    city: &mut City,
    meshes: &mut Assets<Mesh>,
    paint: &Palette,
    origin: Vec3,
) {
    let mut water: Option<Mesh> = None;
    let mut foam: Option<Mesh> = None;
    let add = |batch: &mut Option<Mesh>, p: Vec3, s: Vec3| {
        let part = Mesh::from(Cuboid::from_size(s)).transformed_by(Transform::from_translation(p));
        if let Some(b) = batch {
            b.merge(&part).unwrap()
        } else {
            *batch = Some(part)
        }
    };
    let root = district::center(12);
    for z in -8..=8 {
        for x in -7..=7 {
            let tile = local_tile(x, z);
            if tile == b'#' {
                continue;
            }
            let pos = vec3(x as f32 * 4., 0., z as f32 * 4.);
            let p = origin + pos;
            let wet = tile == b'~';
            let stairs = (-5..=-3).contains(&z);
            let y = height(pos);
            let count = if stairs { 8 } else { 1 };
            for n in 0..count {
                let depth = 4. / count as f32;
                let offset = -2. + (n as f32 + 0.5) * depth;
                let h = height(pos + Vec3::Z * offset);
                city.block(
                    if wet {
                        STAIN
                    } else if stairs {
                        STEEL
                    } else {
                        ROCK
                    },
                    p + vec3(0., h - 0.22, offset),
                    vec3(4., 0.44, depth),
                    ID,
                );
                if stairs {
                    city.block(
                        if n % 4 == 0 { AMBER } else { BLACK },
                        p + vec3(0., h + 0.006, offset + 0.18),
                        vec3(3.72, 0.012, 0.076),
                        ID,
                    );
                }
            }
            city.block(BLACK, p.with_y(y * 0.5 - 1.18), vec3(4., y + 1.9, 4.), ID);
            if wet {
                add(&mut water, pos, vec3(4., 0.065, 4.));
                for k in 0..7 {
                    let seed = (x * 197 + z * 263 + k * 157).unsigned_abs();
                    let dx = (seed % 33) as f32 * 0.094 - 1.5;
                    let dz = (seed % 73) as f32 * 0.035 - 1.25;
                    add(
                        &mut foam,
                        pos + vec3(dx, 0.036, dz),
                        vec3(0.26 + (seed % 9) as f32 * 0.061, 0.013, 0.041),
                    );
                }
            } else if !stairs {
                for s in [-1., 1.] {
                    city.block(
                        BLACK,
                        p + vec3(1.74 * s, y + 0.009, 0.),
                        vec3(0.21, 0.018, 4.),
                        ID,
                    );
                    for j in 0..4 {
                        city.block(
                            STEEL,
                            p + vec3(s * 1.74, y + 0.016, j as f32 - 1.82),
                            vec3(0.29, 0.023, 0.065),
                            ID,
                        );
                    }
                }
                city.block(
                    STEEL,
                    p + vec3(0., y + 0.008, -1.96),
                    vec3(4., 0.016, 0.072),
                    ID,
                );
            }
            for (n, d) in level::STEPS.into_iter().enumerate() {
                let near = ivec2(x, z) + d;
                let next = local_tile(near.x, near.y);
                let rot = Quat::from_rotation_y(-(n as f32) * FRAC_PI_2);
                if !wet && next == b'~' {
                    for j in 0..8 {
                        city.block(
                            if j % 2 == 0 { SICK } else { BLACK },
                            p + rot * vec3(j as f32 * 0.5 - 1.75, y + 0.023, -1.82),
                            vec3(0.51, 0.023, 0.26),
                            rot,
                        );
                    }
                }
                let world = root + near;
                if level::tile(world.x, world.y) {
                    continue;
                }
                let edge = |sx: f32, h: f32| {
                    let pt = pos + rot * vec3(sx, 0., -1.92);
                    origin + pt + Vec3::Y * (height(pt) + h)
                };
                // A dark concrete curb and two top rails follow each flight.
                if !matches!((near.x, near.y), (-4..=2, -3) | (-1..=2, -1)) {
                    for sx in [-1.82, 1.82] {
                        city.block(RUST, edge(sx, 0.52), vec3(0.16, 1.12, 0.15), rot);
                    }
                    for (h, w, m) in [
                        (0.13, 0.24, BLACK),
                        (0.55, 0.079, STEEL),
                        (1., 0.092, RUST),
                        (1.07, 0.028, AMBER),
                    ] {
                        city.bar(m, edge(-2., h), edge(2., h), w);
                    }
                }
            }
        }
    }
    for (batch, mat, mode) in [
        (water, WATER, Flow::Reservoir),
        (foam, GREEN, Flow::Foam(0.)),
    ] {
        c.spawn((
            mode,
            Mesh3d(meshes.add(batch.unwrap())),
            MeshMaterial3d(paint[mat].clone()),
            Transform::from_translation(origin),
        ));
    }
}

fn sluice(c: &mut Commands, city: &mut City, meshes: &mut Assets<Mesh>, paint: &Palette, o: Vec3) {
    let rim = meshes.add(Torus::new(2.54, 2.95));
    let lip = meshes.add(Torus::new(2.48, 2.54));
    let well = meshes.add(Cylinder::new(2.6, 0.52));
    let blade = meshes.add(Cuboid::new(0.51, 2.2, 0.14));
    let drip = meshes.add(Cuboid::new(0.095, 2.35, 0.085));
    let axle = meshes.add(Cylinder::new(0.48, 0.43));
    let front = Quat::from_rotation_x(FRAC_PI_2);
    city.block(ROCK, o + vec3(-4., 3.42, -12.), vec3(27.94, 8.8, 3.94), ID);
    for y in [0.72, 7.72, 8.15] {
        city.block(BLACK, o + vec3(-4., y, -12.), vec3(28., 0.46, 3.99), ID);
        city.block(
            RUST,
            o + vec3(-4., y + 0.19, -12.),
            vec3(28., 0.13, 4.07),
            ID,
        );
    }
    for i in 0..4 {
        let dx = -17.6 + 9.1 * i as f32;
        city.block(STEEL, o + vec3(dx, 5., -12.), vec3(0.74, 10., 4.07), ID);
        city.block(MINT, o + vec3(dx, 4., -9.925), vec3(0.112, 5.7, 0.043), ID);
    }
    // Turbines embedded in the retaining wall with rust-streaked spill lips.
    for i in -1..=1 {
        let p = o + vec3(-4. + 9. * i as f32, 4.32, -9.99);
        for (m, mesh, z) in [
            (BLACK, &well, 0.04),
            (STEEL, &rim, 0.12),
            (MINT, &lip, 0.37),
            (RUST, &axle, 0.39),
        ] {
            c.spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(paint[m].clone()),
                Transform::from_translation(p + Vec3::Z * z).with_rotation(front),
            ));
        }
        let speed = if i == 0 { -0.81 } else { 0.64 };
        c.spawn((
            Flow::Fan(speed),
            Transform::from_translation(p + Vec3::Z * 0.34),
            Visibility::default(),
        ))
        .with_children(|b| {
            for n in 0..8 {
                let q = Quat::from_rotation_z(TAU * n as f32 / 8.);
                b.spawn((
                    Mesh3d(blade.clone()),
                    MeshMaterial3d(paint[if n == 0 { RUST } else { STEEL }].clone()),
                    Transform::from_translation(q * Vec3::Y * 1.28).with_rotation(
                        q * Quat::from_rotation_y(0.5) * Quat::from_rotation_z(-0.17),
                    ),
                ));
            }
        });
        for n in 0..12 {
            let q = Quat::from_rotation_z(n as f32 * TAU / 12.);
            city.block(
                if n % 3 == 0 { WHITE } else { BLACK },
                p + q * vec3(0., 2.75, 0.344),
                vec3(0.12, 0.12, 0.09),
                q,
            );
        }
        for n in 0..10 {
            let k = n as f32;
            c.spawn((
                Flow::Runoff(k * 0.734),
                Mesh3d(drip.clone()),
                MeshMaterial3d(paint[if n % 4 == 0 { SICK } else { GREEN }].clone()),
                Transform::from_translation(p + vec3(0.19 * k - 0.86, -3.01, 0.63)),
            ));
        }
    }
    for y in [8.66, 9.39] {
        city.block(RUST, o + vec3(-4., y, -12.), vec3(28., 0.46, 0.46), ID);
        for x in -6..=6 {
            city.block(
                BLACK,
                o + vec3(-4. + x as f32 * 2., y, -12.),
                vec3(0.19, 0.62, 0.65),
                ID,
            );
        }
    }
    // Reinforced pipe bridge opposite the main spillway.
    city.block(ROCK, o + vec3(2., 1.21, -4.), vec3(15.92, 3.04, 3.93), ID);
    for z in [-5.76, -2.24] {
        city.block(RUST, o + vec3(2., 2.88, z), vec3(15.94, 0.48, 0.52), ID);
        city.block(AMBER, o + vec3(2., 3.2, z), vec3(15.94, 0.07, 0.08), ID);
        for j in 0..8 {
            city.block(
                BLACK,
                o + vec3(-5. + j as f32 * 2., 2.85, z),
                vec3(0.22, 0.65, 0.61),
                ID,
            );
        }
    }
}

fn silos(city: &mut City, o: Vec3) {
    for (x, y, z, h) in [
        (-14., 4., -22., 26.),
        (10., 4., -22., 20.),
        (18., 0., 10., 15.),
    ] {
        let center = o + vec3(x, y, z);
        let radial = |i: i32| Quat::from_rotation_y(TAU * i as f32 / 24.);
        for i in 0..24 {
            let q = radial(i);
            city.block(
                if i % 3 == 0 { STEEL } else { ROCK },
                center + q * vec3(0., h * 0.5 - 2., 3.23),
                vec3(0.89, h + 6., 0.25),
                q,
            );
            for top in [1., h * 0.52, h] {
                city.block(
                    BLACK,
                    center + q * vec3(0., top, 3.36),
                    vec3(0.93, 0.57, 0.31),
                    q,
                );
                city.block(
                    if top == h { MINT } else { RUST },
                    center + q * vec3(0., top - 0.33, 3.52),
                    vec3(0.95, 0.095, 0.06),
                    q,
                );
            }
            if i % 4 == 0 {
                city.block(
                    AMBER,
                    center + q * vec3(0., h * 0.5, 3.51),
                    vec3(0.064, h * 0.63, 0.095),
                    q,
                );
                city.block(
                    WHITE,
                    center + q * vec3(0., h + 1.3, 3.3),
                    Vec3::splat(0.16),
                    q,
                );
            }
        }
        for sx in [-1.8, 0., 1.8] {
            let base = center + Vec3::X * sx;
            let high = h + 6. + 2. * sx;
            city.block(
                BLACK,
                base + Vec3::Y * (high * 0.5),
                vec3(1.13, high, 1.13),
                ID,
            );
            for y in [high - 4., high - 2., high] {
                city.block(RUST, base + Vec3::Y * y, vec3(1.23, 0.72, 1.23), ID);
                city.block(
                    AMBER,
                    base + Vec3::Y * (y + 0.41),
                    vec3(1.19, 0.099, 1.19),
                    ID,
                );
            }
        }
    }
    for side in [-1., 1.] {
        let x = side * 28.;
        // Far-side stacks. Keep the eastern entrance and the southern jetty open.
        for z in [-24., -12., 15., 26.] {
            let p = o + vec3(x, 0., z);
            let top = 21. + 9. * (z * 0.31).sin();
            city.block(ROCK, p.with_y(top * 0.5), vec3(3.55, top, 4.), ID);
            for y in [top - 1., top - 4., top - 7.] {
                city.block(AMBER, p.with_y(y), vec3(3.74, 0.24, 4.1), ID);
            }
            for k in [-1., 1.] {
                city.block(
                    BLACK,
                    p + vec3(k * 1.1, top * 0.5, 0.),
                    vec3(0.52, top + 3., 4.14),
                    ID,
                );
            }
        }
        for j in -1..=1 {
            let mut prev = o + vec3(x, 16., -12.);
            for i in 1..=24 {
                let t = i as f32 / 24.;
                let p = o + vec3(
                    x * (1. - 2. * t),
                    16. + j as f32 * 0.54 - 5.7 * (t * TAU / 2.).sin(),
                    -12.,
                );
                city.bar(
                    if j == 0 { AMBER } else { BLACK },
                    prev,
                    p,
                    if j == 0 { 0.061 } else { 0.17 },
                );
                prev = p;
            }
        }
    }
}

pub fn setup(
    mut c: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    let o = level::world(district::center(12)).with_y(0.);
    let mut city = City::default();
    let paint = finishes(&mut mats);
    floors(&mut c, &mut city, &mut meshes, &paint, o);
    sluice(&mut c, &mut city, &mut meshes, &paint, o);
    silos(&mut city, o);
    city.finish(&mut c, &mut meshes, &paint);
    for (dx, dz, color) in [
        (-11., -5., Color::srgb(0.37, 1., 0.37)),
        (6., -6., Color::srgb(0.12, 0.98, 0.72)),
        (15., 13., Color::srgb(1., 0.43, 0.055)),
        (-20., -23., Color::srgb(1., 0.55, 0.17)),
        (-8., 18., Color::srgb(0.13, 0.91, 0.72)),
    ] {
        c.spawn((
            PointLight {
                color,
                intensity: 97300.,
                range: 21.,
                ..default()
            },
            Transform::from_translation(o + vec3(dx, 3.8 + height(vec3(dx, 0., dz)), dz)),
        ));
    }
}

pub fn animate(
    g: Res<Game>,
    time: Res<Time>,
    mut drain: Local<f32>,
    mut fan_clock: Local<f32>,
    mut parts: Query<(&Flow, &mut Transform)>,
) {
    let t = g.ambient_time;
    let dest = if g.net.drained { 1. } else { 0. };
    *drain += (dest - *drain) * (time.delta_secs() * 1.78).min(1.);
    *fan_clock += time.delta_secs().min(0.05) * (1. - *drain);
    let surface = 0.37 + 0.044 * (t * 1.75).sin() - 0.57 * *drain;
    for (part, mut pose) in &mut parts {
        match *part {
            Flow::Reservoir => pose.translation.y = surface,
            Flow::Foam(phase) => {
                pose.translation.y = surface + 0.016;
                pose.translation.z = 0.41 * (t * 1.53 + phase).sin();
            }
            Flow::Runoff(phase) => {
                let u = (t * 1.32 + phase).fract();
                pose.scale.y = (0.32 + 0.54 * u) * (1. - *drain).max(0.001);
                pose.translation.y = 1.35 - u;
            }
            Flow::Fan(speed) => pose.rotation = Quat::from_rotation_z(*fan_clock * speed),
        }
    }
}

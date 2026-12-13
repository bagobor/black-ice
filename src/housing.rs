//! The Tenements. Three flats face a crooked lane and a pair of laundry courts.
use super::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub const MAP: [&str; 17] = [
    "###############",
    "#...#.........#",
    "#...#.###.....#",
    "#...#...###.#.#",
    "##..........###",
    "#..#..##.##...#",
    "#.##..#.....#.#",
    "#.##..#.......#",
    "......##...##.#",
    "#.....#.......#",
    "##.#........#.#",
    "#..#......###.#",
    "#.##.....#....#",
    "#....##..#.#..#",
    "#.##..........#",
    "#....#..##....#",
    "#######.#######",
];
pub const CEILING: f32 = 60.;
pub const GOAL: IVec2 = ivec2(6, -7);
pub const VIEW: (Vec3, Vec3) = (vec3(-10.4, 1.75, 7.), vec3(-10.7, 4.8, -19.));
const ASPHALT: usize = 0;
const STEEL: usize = 1;
const PLASTER: usize = 2;
const INK: usize = 3;
const BRICK: usize = 4;
const WOOD: usize = 5;
const CLOTH: usize = 6;
const TEAL: usize = 7;
const PEACH: usize = 8;
const GOLD: usize = 9;
const PINK: usize = 10;
const WHITE: usize = 11;
const ID: Quat = Quat::IDENTITY;

fn flat(v: IVec2) -> Option<&'static str> {
    match (v.x, v.y) {
        (-6..=-4, -7..=-5) => Some("07"),
        (3..=6, -7..=-5) => Some("14A"),
        (3..=6, 4..=7) => Some("09"),
        _ => None,
    }
}
pub fn inside(v: IVec2) -> bool {
    flat(v).is_some()
}

#[derive(Component)]
pub enum Detail {
    Linen(Vec3, f32),
    Screen(usize),
    Vacancy,
    Lamp(f32),
}

fn word(city: &mut City, p: Vec3, r: Quat, s: &str, step: f32, mat: usize, vertical: bool) {
    for (i, b) in s.bytes().enumerate() {
        let rows = match b {
            b'0' => [7, 5, 5, 5, 7],
            b'1' => [2, 6, 2, 2, 7],
            b'4' => [5, 5, 7, 1, 1],
            b'7' => [7, 1, 2, 2, 2],
            b'9' => [7, 5, 7, 1, 7],
            b'A' => [2, 5, 7, 5, 5],
            b'H' => [5, 5, 7, 5, 5],
            b'O' => [7, 5, 5, 5, 7],
            b'M' => [5, 7, 7, 5, 5],
            b'E' => [7, 4, 7, 4, 7],
            _ => continue,
        };
        let shift = i as f32 - (s.len() - 1) as f32 * 0.5;
        for (y, row) in rows.iter().enumerate() {
            for x in 0..3 {
                if row & (4 >> x) == 0 {
                    continue;
                }
                let mut offset = vec3(x as f32 - 1., 2. - y as f32, 0.);
                if vertical {
                    offset.y -= shift * 6.;
                } else {
                    offset.x += shift * 4.;
                }
                city.block(
                    mat,
                    p + r * offset * step,
                    vec3(step * 0.89, step * 0.89, 0.045),
                    r,
                );
            }
        }
    }
}

// A facade occupies the back of a four-metre-wide bay. Its front points along local +Z.
fn facade(city: &mut City, p: Vec3, r: Quat, seed: usize, ground: bool) {
    let mut piece = |m, x, y, z, size| city.block(m, p + r * vec3(x, y, z), size, r);
    let brick = if seed % 5 < 2 { BRICK } else { PLASTER };
    let base = if ground { 0. } else { 4.8 };
    let height = 18. + 3. * (seed % 4) as f32;
    piece(
        brick,
        0.,
        base + height / 2.,
        -0.31,
        vec3(4.01, height, 0.62),
    );
    piece(
        STEEL,
        1.9,
        base + height / 2.,
        0.06,
        vec3(0.12, height, 0.2),
    );
    for level in 0..((height / 3.) as usize - 1) {
        let y = base + 1.47 + 3. * level as f32;
        let k = (seed * 41 + level * 19 + level * seed * 7) % 23;
        if level == 0 && ground {
            piece(INK, 0., 1.55, 0.01, vec3(3.82, 3.1, 0.16));
            piece(STEEL, 0., 1.36, 0.09, vec3(3.34, 2.62, 0.11));
            if k % 3 == 1 {
                for i in 0..9 {
                    piece(
                        INK,
                        0.,
                        0.2 + 0.283 * i as f32,
                        0.154,
                        vec3(3.32, 0.04, 0.055),
                    );
                }
                piece(GOLD, 0., 2.84, 0.22, vec3(2., 0.047, 0.1));
            } else {
                piece(WOOD, -0.68, 1.26, 0.2, vec3(1.38, 2.5, 0.16));
                piece(GOLD, -0.2, 1.21, 0.31, vec3(0.14, 0.087, 0.12));
                piece(
                    if k < 11 { PEACH } else { TEAL },
                    0.91,
                    1.81,
                    0.16,
                    vec3(1.13, 0.78, 0.09),
                );
                piece(INK, 0.94, 1.81, 0.23, vec3(0.052, 0.79, 0.06));
                piece(
                    if k < 11 { GOLD } else { TEAL },
                    -0.67,
                    2.72,
                    0.32,
                    vec3(0.68, 0.12, 0.31),
                );
            }
            piece(STEEL, -0.09, 3.01, 0.35, vec3(3.76, 0.14, 0.82));
            continue;
        }
        let tint = match k {
            0..=5 => PEACH,
            6..=8 => TEAL,
            9 => GOLD,
            10 => PINK,
            _ => INK,
        };
        piece(INK, 0., y, 0.015, vec3(2.96, 1.86, 0.12));
        piece(tint, 0., y, 0.089, vec3(2.72, 1.59, 0.05));
        piece(STEEL, 0., y, 0.14, vec3(0.092, 1.7, 0.08));
        piece(STEEL, 0., y + 0.51, 0.14, vec3(2.8, 0.059, 0.08));
        if k < 6 {
            // Silhouettes of residents linger behind the lit curtains.
            let x = if k.is_multiple_of(2) { 0.57 } else { -0.57 };
            piece(INK, x, y - 0.5, 0.137, vec3(0.42, 0.73, 0.04));
            piece(INK, x, y + 0.002, 0.137, vec3(0.242, 0.33, 0.042));
            piece(WOOD, -x * 1.98, y, 0.139, vec3(0.42, 1.6, 0.056));
        }
        if (level + seed).is_multiple_of(3) {
            piece(PLASTER, 0., y - 1.13, 0.56, vec3(3.8, 0.19, 1.24));
            for i in -3..=3 {
                piece(
                    STEEL,
                    i as f32 * 0.56,
                    y - 0.64,
                    1.13,
                    vec3(0.05, 0.85, 0.05),
                );
            }
            piece(STEEL, 0., y - 0.19, 1.13, vec3(3.5, 0.072, 0.092));
            piece(INK, 1.28, y - 0.64, 0.68, vec3(0.86, 0.74, 0.67));
            piece(PLASTER, 1.28, y - 0.64, 1.02, vec3(0.73, 0.52, 0.032));
        } else {
            piece(STEEL, 0., y - 0.89, 0.18, vec3(3.18, 0.092, 0.29));
        }
    }
    piece(INK, 0., base + height - 0.16, 0., vec3(4., 0.32, 0.74));
}

// Furnish only the margins. The middle of every floor tile remains traversable.
fn room(city: &mut City, p: Vec3, r: Quat, kind: i32) {
    let mut part = |m, x, y, z, s| city.block(m, p + r * vec3(x, y, z), s, r);
    part(PLASTER, 0., 2.39, -0.16, vec3(4.05, 4.78, 0.32));
    part(WOOD, 0., 0.56, 0.018, vec3(4., 1.12, 0.08));
    part(CLOTH, 0., 1.12, 0.074, vec3(4., 0.065, 0.044));
    match kind {
        0 => {
            // Stripped bed and two pillows.
            part(WOOD, 0., 0.24, 0.57, vec3(3.5, 0.45, 1.16));
            part(CLOTH, 0., 0.57, 0.57, vec3(3.4, 0.29, 1.17));
            part(BRICK, -0.46, 0.716, 0.56, vec3(2.47, 0.115, 1.24));
            for z in [0.29, 0.89] {
                part(PLASTER, 1.31, 0.83, z, vec3(0.57, 0.235, 0.52));
            }
            for i in 0..3 {
                let x = -0.91 + i as f32 * 0.92;
                part(INK, x, 2.31, 0.095, vec3(0.76, 0.98, 0.12));
                part(CLOTH, x, 2.31, 0.16, vec3(0.64, 0.87, 0.035));
                part(WOOD, x, 2.28, 0.205, vec3(0.33, 0.41, 0.04));
                part(INK, x, 2., 0.22, vec3(0.51, 0.23, 0.045));
            }
        }
        1 => {
            // Kitchen: refrigerator, counter, open shelves and abandoned cups.
            part(CLOTH, -1.24, 1.19, 0.49, vec3(1.04, 2.38, 0.97));
            part(INK, -1.24, 1.67, 1., vec3(1.04, 0.038, 0.044));
            part(STEEL, -0.93, 1., 1.04, vec3(0.09, 0.75, 0.08));
            part(WOOD, 0.57, 0.46, 0.4, vec3(2.41, 0.92, 0.78));
            part(CLOTH, 0.57, 0.955, 0.43, vec3(2.52, 0.09, 0.87));
            for y in [1.91, 2.52] {
                part(WOOD, 0.53, y, 0.24, vec3(2.42, 0.11, 0.5));
                for j in 0..4 {
                    part(
                        if j % 2 == 0 { CLOTH } else { BRICK },
                        j as f32 * 0.49 - 0.28,
                        y + 0.21,
                        0.24,
                        vec3(0.18, 0.31, 0.16),
                    );
                }
            }
            part(PEACH, 0.53, 1.81, 0.42, vec3(1.41, 0.03, 0.03));
            part(CLOTH, 0.63, 1.14, 0.47, vec3(0.19, 0.28, 0.19));
        }
        2 => {
            // Half-dead television and radio.
            part(WOOD, 0., 0.42, 0.44, vec3(2.73, 0.83, 0.82));
            part(INK, 0., 1.43, 0.48, vec3(1.87, 1.26, 0.76));
            part(TEAL, -0.11, 1.43, 0.89, vec3(1.41, 0.99, 0.05));
            for i in 0..8 {
                part(
                    STEEL,
                    -0.11,
                    0.98 + i as f32 * 0.13,
                    0.925,
                    vec3(1.38, 0.016, 0.03),
                );
            }
            for y in [1.67, 1.34] {
                part(CLOTH, 0.76, y, 0.9, vec3(0.12, 0.12, 0.15));
            }
            part(PINK, 0.76, 1., 0.9, vec3(0.07, 0.055, 0.1));
            for s in [-1., 1.] {
                city.bar(
                    STEEL,
                    p + r * vec3(0., 2.01, 0.54),
                    p + r * vec3(s * 0.66, 2.69, 0.54),
                    0.025,
                );
            }
        }
        3 => {
            part(INK, 0., 2.01, 0.08, vec3(2.86, 1.56, 0.17));
            part(PEACH, 0., 2.01, 0.19, vec3(2.69, 1.43, 0.06));
            for x in [-0.48, 0.48] {
                part(STEEL, x, 2.01, 0.26, vec3(0.058, 1.49, 0.065));
            }
            for s in [-1., 1.] {
                part(BRICK, s * 1.36, 2., 0.32, vec3(0.47, 2.22, 0.1));
            }
        }
        _ => {}
    }
}

pub fn setup(
    mut c: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    let base = level::world(district::center(2)).with_y(0.);
    let mut city = City::default();
    let solid = |r, g, b, rough| StandardMaterial {
        base_color: Color::srgb(r, g, b),
        perceptual_roughness: rough,
        ..default()
    };
    let neon = |r, g, b| StandardMaterial {
        base_color: Color::BLACK,
        emissive: LinearRgba::rgb(r, g, b),
        ..default()
    };
    let palette = [
        solid(0.09, 0.11, 0.145, 0.18),
        solid(0.19, 0.26, 0.28, 0.43),
        solid(0.36, 0.35, 0.38, 0.71),
        solid(0.025, 0.025, 0.052, 0.54),
        solid(0.38, 0.11, 0.125, 0.65),
        solid(0.31, 0.17, 0.102, 0.65),
        solid(0.78, 0.77, 0.69, 0.78),
        neon(0.023, 0.66, 0.78),
        neon(1.24, 0.43, 0.13),
        neon(6., 1.97, 0.13),
        neon(8., 0.026, 0.25),
        neon(2.9, 3.2, 3.3),
    ]
    .map(|m| mats.add(m));
    let cube = meshes.add(Cuboid::default());
    for (j, row) in MAP.iter().enumerate() {
        for (i, ch) in row.bytes().enumerate() {
            if ch == b'#' {
                continue;
            }
            let tile = ivec2(i as i32 - 7, j as i32 - 8);
            let p = base + vec3(tile.x as f32 * 4., 0., tile.y as f32 * 4.);
            let home = flat(tile);
            let floor = if home.is_some() { WOOD } else { ASPHALT };
            city.block(floor, p - Vec3::Y * 0.11, vec3(4., 0.22, 4.), ID);
            if home.is_some() {
                for k in 0..6 {
                    city.block(
                        INK,
                        p + vec3(-1.75 + 0.67 * k as f32, 0.002, 0.),
                        vec3(0.018, 0.005, 4.),
                        ID,
                    );
                }
                city.block(PLASTER, p + Vec3::Y * 4.91, vec3(4., 0.42, 4.), ID);
                if (i + j) % 3 == 1 {
                    city.block(INK, p + Vec3::Y * 4.59, vec3(1.14, 0.18, 0.66), ID);
                    city.block(PEACH, p + Vec3::Y * 4.48, vec3(0.97, 0.053, 0.52), ID);
                }
                if (i + j) % 4 == 2 {
                    city.block(BRICK, p + Vec3::Y * 0.014, vec3(2.42, 0.025, 2.98), ID);
                    for x in [-1.1, 1.1] {
                        city.block(CLOTH, p + vec3(x, 0.032, 0.), vec3(0.043, 0.01, 2.9), ID);
                    }
                }
            } else {
                city.block(STEEL, p + vec3(0., 0., 1.96), vec3(3.91, 0.025, 0.042), ID);
                if matches!(tile.x, -3 | 2) {
                    city.block(WOOD, p + vec3(1.85, 0.011, 0.), vec3(0.14, 0.02, 2.36), ID);
                    city.block(
                        INK,
                        p + vec3(-1.35, 0.013, -0.1),
                        vec3(0.53, 0.022, 1.13),
                        ID,
                    );
                    for k in 0..6 {
                        city.block(
                            STEEL,
                            p + vec3(-1.35, 0.03, 0.35 - 0.18 * k as f32),
                            vec3(0.5, 0.012, 0.04),
                            ID,
                        );
                    }
                }
            }
            for (d, offset) in level::STEPS.into_iter().enumerate() {
                let v = tile + offset;
                let rot = Quat::from_rotation_y(-(d as f32) * FRAC_PI_2);
                let edge = p + rot * vec3(0., 0., -2.);
                let seed = 17 * i + 115 * j + 31 * d;
                let other = district::center(2) + v;
                if !level::tile(other.x, other.y) {
                    if home.is_some() {
                        let decor = if tile == GOAL && d == 0 {
                            4
                        } else {
                            (seed % 7) as i32
                        };
                        room(&mut city, edge, rot, decor);
                    } else {
                        facade(&mut city, edge, rot, seed, true);
                    }
                } else if let Some(unit) = home
                    && !inside(v)
                {
                    // Flat fronts look outward. Door numbers are visible from the lane.
                    let r = rot * Quat::from_rotation_y(PI);
                    facade(&mut city, edge, r, seed, false);
                    for side in [-1., 1.] {
                        city.block(
                            INK,
                            edge + r * vec3(side * 1.83, 2.33, 0.),
                            vec3(0.32, 4.66, 0.38),
                            r,
                        );
                        city.block(
                            TEAL,
                            edge + r * vec3(side * 1.65, 1.71, 0.19),
                            vec3(0.046, 3.37, 0.063),
                            r,
                        );
                    }
                    city.block(INK, edge + r * vec3(0., 4.02, 0.), vec3(4., 1.53, 0.41), r);
                    word(
                        &mut city,
                        edge + r * vec3(0., 4., 0.236),
                        r,
                        unit,
                        0.196,
                        GOLD,
                        false,
                    );
                }
            }
        }
    }
    // Hotel blade signs and loose power cables span the narrower alleys.
    for (x, z) in [(-13., -5.), (5.15, -7.), (2.8, 16.)] {
        let at = base + vec3(x, 6.18, z);
        city.block(INK, at, vec3(1.53, 6.42, 0.27), ID);
        for side in [-1., 1.] {
            let r = Quat::from_rotation_y(if side < 0. { PI } else { 0. });
            word(
                &mut city,
                at + r * Vec3::Z * 0.16,
                r,
                "HOME",
                0.234,
                PINK,
                true,
            );
            city.block(
                TEAL,
                at + Vec3::X * (side * 0.718),
                vec3(0.045, 6.32, 0.39),
                ID,
            );
        }
    }
    for (x, z, w) in [
        (-10., -9., 8.),
        (-10., -2., 8.),
        (0., 9.6, 19.),
        (9., 2.7, 11.),
        (-2., 23., 14.),
    ] {
        let y = 5.98 + z * 0.038;
        for k in 0..10 {
            let at =
                |j: f32| base + vec3(x + w * (j / 10. - 0.5), y - 0.63 * (PI * j / 10.).sin(), z);
            city.bar(INK, at(k as f32), at((k + 1) as f32), 0.046);
        }
        for i in 0..5 {
            let a = (i as f32 + 1.) / 6.;
            let at = base + vec3(x + w * (a - 0.5), y - 0.63 * (PI * a).sin() - 0.64, z);
            c.spawn((
                Detail::Linen(at, i as f32 + z),
                Transform::from_translation(at),
                Visibility::default(),
            ))
            .with_children(|b| {
                let color = palette[[CLOTH, BRICK, PLASTER][i % 3]].clone();
                b.spawn((
                    Mesh3d(cube.clone()),
                    MeshMaterial3d(color.clone()),
                    Transform::from_scale(vec3(0.84, 1.25, 0.063)),
                ));
                if i % 2 == 0 {
                    b.spawn((
                        Mesh3d(cube.clone()),
                        MeshMaterial3d(color),
                        Transform::from_xyz(0., 0.32, 0.).with_scale(vec3(1.39, 0.39, 0.069)),
                    ));
                }
            });
        }
    }
    let entry = base + vec3(-10.3, 3.55, -13.34);
    city.block(INK, entry, vec3(5.5, 1.72, 0.3), ID);
    word(
        &mut city,
        entry + Vec3::Z * 0.18,
        ID,
        "HOME",
        0.276,
        WHITE,
        false,
    );
    c.spawn((
        Detail::Vacancy,
        Mesh3d(cube.clone()),
        MeshMaterial3d(palette[PINK].clone()),
        Transform::from_translation(entry - Vec3::Y * 0.88).with_scale(vec3(5.48, 0.095, 0.36)),
    ));
    // An old answering machine still takes calls in 14A.
    let phone = base + vec3(24., 1.52, -29.78);
    city.block(INK, phone, vec3(1.3, 1.8, 0.49), ID);
    city.block(
        TEAL,
        phone + vec3(0., 0.44, 0.25),
        vec3(0.85, 0.49, 0.056),
        ID,
    );
    for i in 0..9 {
        city.block(
            CLOTH,
            phone
                + vec3(
                    (i % 3) as f32 * 0.18 - 0.18,
                    (i / 3) as f32 * 0.165 - 0.57,
                    0.281,
                ),
            vec3(0.098, 0.1, 0.034),
            ID,
        );
    }
    for i in 0..5 {
        c.spawn((
            Detail::Screen(i),
            Mesh3d(cube.clone()),
            MeshMaterial3d(palette[WHITE].clone()),
            Transform::from_translation(phone + vec3(i as f32 * 0.132 - 0.264, 0.41, 0.29))
                .with_scale(vec3(0.057, 0.075, 0.019)),
        ));
    }
    city.finish(&mut c, &mut meshes, &palette);
    for (i, (x, y, z)) in [
        (-10.8, 3., -8.),
        (-10., 3., 1.),
        (-20., 3.3, -24.),
        (22., 3.3, -25.),
        (16., 3.2, 22.),
        (9., 3., -3.),
        (-18., 3., 11.),
        (0., 3.3, 21.),
    ]
    .into_iter()
    .enumerate()
    {
        c.spawn((
            Detail::Lamp(i as f32),
            PointLight {
                color: if i % 2 == 0 {
                    Color::srgb(1., 0.31, 0.17)
                } else {
                    Color::srgb(0.08, 0.68, 1.)
                },
                intensity: 59000.,
                range: 11.,
                ..default()
            },
            Transform::from_translation(base + vec3(x, y, z)),
        ));
    }
}
pub fn animate(
    g: Res<Game>,
    mut q: Query<(
        &Detail,
        &mut Transform,
        &mut Visibility,
        Option<&mut PointLight>,
    )>,
) {
    let t = g.ambient_time;
    for (detail, mut pose, mut vis, light) in &mut q {
        match *detail {
            Detail::Linen(home, phase) => {
                let pitch = 0.23 * (t * 2.7 + phase).sin() + 0.07 * (t * 4.1 + phase).sin();
                pose.translation = home + Vec3::Z * (pitch * 0.63);
                pose.rotation = Quat::from_rotation_x(-pitch);
            }
            Detail::Vacancy => {
                *vis = if (t * 2.4).fract() < 0.04 {
                    Visibility::Hidden
                } else {
                    Visibility::Visible
                }
            }
            Detail::Lamp(phase) => {
                if let Some(mut light) = light {
                    let flicker =
                        (t * 13.8 + phase).sin() > 0.973 && (t * 0.92 + phase).sin() > 0.1;
                    light.intensity = if flicker {
                        8100.
                    } else {
                        57000. + 4900. * (t * 0.74 + phase).sin()
                    };
                }
            }
            Detail::Screen(i) => {
                pose.scale.y = 0.134 + 0.115 * (t * 7.3 + i as f32 * TAU / 5.).sin()
            }
        }
    }
}

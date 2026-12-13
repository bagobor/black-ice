//! District decks use the same height profile as movement and shot tracing.
use super::*;
use district::{center, height, index};
use std::f32::consts::TAU;

const IRON: usize = 0;
const VOID: usize = 1;
const TRIM: usize = 2;
const LIGHT: usize = 3;
const DIM: usize = 4;
const WHITE: usize = 5;
const EDGE: usize = 6;

type Paint = [Handle<StandardMaterial>; 7];
const HUES: [[f32; 3]; 21] = [
    [1., 0.17, 0.012],
    [0.56, 0.054, 1.],
    [0.69, 0.06, 1.],
    [1., 0.25, 0.025],
    [1., 0.61, 0.09],
    [0.34, 0.15, 1.],
    [0.15, 0.86, 0.92],
    [0.06, 0.46, 1.],
    [0.03, 0.94, 0.84],
    [1., 0.4, 0.06],
    [1., 0.03, 0.14],
    [1., 0.017, 0.08],
    [1., 0.45, 0.09],
    [0.09, 0.77, 1.],
    [0.13, 0.42, 1.],
    [0.07, 0.85, 1.],
    [0.09, 0.95, 0.54],
    [1., 0.1, 0.48],
    [1., 0.67, 0.12],
    [1., 0.3, 0.02],
    [0.16, 0.51, 1.],
];
fn neon(rgb: [f32; 3], gain: f32) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::BLACK,
        emissive: LinearRgba::rgb(rgb[0] * gain, rgb[1] * gain, rgb[2] * gain),
        ..default()
    }
}
fn plating(rgb: [f32; 3], rough: f32) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::srgb(rgb[0], rgb[1], rgb[2]),
        metallic: 0.54,
        perceptual_roughness: rough,
        ..default()
    }
}
fn deck(city: &mut City, v: IVec2, id: usize) {
    let p = level::world(v).with_y(0.);
    let local = v - center(id);
    let h = level::roof(v);
    let inside = h < 45.;
    let at = |x, z| height(p + vec3(x, 0., z));
    let test = [-1.9, 0., 1.9];
    let nx = if test.iter().any(|&z| at(-1.9, z) != at(1.9, z)) {
        8
    } else {
        1
    };
    let nz = if test.iter().any(|&x| at(x, -1.9) != at(x, 1.9)) {
        8
    } else {
        1
    };
    let step = vec3(4. / nx as f32, 0., 4. / nz as f32);
    let y = height(p);
    let plain = nx == 1 && nz == 1;
    let mut block = |m, x: f32, z: f32, dy: f32, s: Vec3| {
        city.block(m, p + vec3(x, at(x, z) + dy, z), s, Quat::IDENTITY)
    };
    for i in 0..nx {
        for j in 0..nz {
            let x = -2. + step.x * (i as f32 + 0.5);
            let z = -2. + step.z * (j as f32 + 0.5);
            block(
                IRON,
                x,
                z,
                -0.245,
                vec3(step.x - 0.011, 0.49, step.z - 0.011),
            );
            if !plain && nx * nz == 8 {
                let size = if nx == 8 {
                    vec3(0.042, 0.012, 3.45)
                } else {
                    vec3(3.45, 0.012, 0.042)
                };
                block(if (i + j) % 4 == 0 { DIM } else { TRIM }, x, z, 0.01, size);
            }
        }
    }
    block(VOID, 0., 0., -1.06, vec3(4., 1.35, 4.));
    if plain {
        match id {
            0 | 3 | 8 | 15 => {
                // Ribbed steel grates over furnace channels.
                for i in 0..7 {
                    block(
                        if i == 3 { DIM } else { VOID },
                        0.,
                        -1.56 + i as f32 * 0.52,
                        0.011,
                        vec3(3.28, 0.02, 0.103),
                    );
                }
                for s in [-1., 1.] {
                    block(TRIM, 1.77 * s, 0., 0.03, vec3(0.21, 0.06, 3.92));
                }
            }
            5 | 6 | 9 | 10 => {
                // Broad stone slabs and brass inlay.
                block(VOID, 0., 0., 0.01, vec3(0.052, 0.018, 4.));
                block(VOID, 0., 0., 0.01, vec3(4., 0.018, 0.052));
                block(
                    if id == 6 { TRIM } else { DIM },
                    0.,
                    0.,
                    0.017,
                    vec3(0.36, 0.015, 0.36),
                );
            }
            7 | 17 | 11 | 19 => {
                for s in [-1., 1.] {
                    block(VOID, s * 1.83, 0., 0.01, vec3(0.14, 0.015, 4.));
                    block(DIM, s * 1.83, 1.22, 0.023, vec3(0.062, 0.015, 1.24));
                }
            }
            16 => {
                for i in 0..5 {
                    block(
                        TRIM,
                        0.,
                        -1.6 + i as f32 * 0.8,
                        0.011,
                        vec3(3.92, 0.02, 0.73),
                    );
                }
            }
            _ => {
                for s in [-1., 1.] {
                    block(DIM, s * 1.89, 0., 0.014, vec3(0.038, 0.018, 3.96));
                    block(TRIM, 0., s * 1.89, 0.012, vec3(3.81, 0.02, 0.041));
                }
            }
        }
    }
    if inside {
        block(VOID, 0., 0., h - y + 0.2, vec3(4., 0.4, 4.));
        if (local.x + local.y) % 2 == 0 {
            block(TRIM, 0., 0., h - y - 0.08, vec3(4., 0.18, 0.24));
            block(
                if id == 17 { WHITE } else { DIM },
                0.,
                0.,
                h - y - 0.19,
                vec3(1.9, 0.055, 0.17),
            );
        }
    }
    for (i, d) in level::STEPS.into_iter().enumerate() {
        let other = v + d;
        let q = Quat::from_rotation_y(-(i as f32) * TAU / 4.);
        let mut wall = |m, offset, s| city.block(m, p + q * offset, s, q);
        if level::tile(other.x, other.y) {
            let h2 = level::roof(other);
            if inside && h2 < h {
                wall(
                    VOID,
                    vec3(0., (h2 + h) * 0.5, -1.94),
                    vec3(4., h - h2, 0.16),
                );
            }
            if (index(other) != Some(id) || district::entry(v) != district::entry(other))
                && !district::entry(v)
            {
                let doorway = h.min(h2).min(6.35);
                for side in [-1., 1.] {
                    wall(
                        TRIM,
                        vec3(1.87 * side, doorway / 2., -1.85),
                        vec3(0.24, doorway, 0.29),
                    );
                    wall(
                        LIGHT,
                        vec3(1.71 * side, doorway / 2., -1.78),
                        vec3(0.047, doorway, 0.24),
                    );
                }
                wall(VOID, vec3(0., doorway, -1.86), vec3(4., 0.32, 0.31));
                wall(
                    WHITE,
                    vec3(0., doorway - 0.16, -1.66),
                    vec3(3.58, 0.054, 0.11),
                );
            }
            continue;
        }
        if inside {
            wall(VOID, vec3(0., h / 2., -2.05), vec3(4.05, h + 0.15, 0.14));
            wall(IRON, vec3(0., h / 2., -1.95), vec3(3.84, h - 0.2, 0.12));
            if local.x.abs() >= 5 || local.y.abs() >= 6 {
                wall(TRIM, vec3(-1.86, h / 2., -2.27), vec3(0.17, h, 0.23));
                wall(DIM, vec3(1.65, h / 2., -2.19), vec3(0.048, h - 0.46, 0.056));
                for j in 0..3 {
                    wall(
                        DIM,
                        vec3(0., h - 1.3 - j as f32 * 0.32, -2.14),
                        vec3(2.52, 0.069, 0.026),
                    );
                }
            }
            match id {
                3 | 15 => {
                    for j in 0..4 {
                        let yy = y + 0.74 + j as f32 * 0.84;
                        wall(TRIM, vec3(0., yy, -1.76), vec3(4., 0.37, 0.32));
                        wall(
                            if j == 1 { LIGHT } else { DIM },
                            vec3(0., yy + 0.15, -1.58),
                            vec3(3.84, 0.032, 0.04),
                        );
                        wall(VOID, vec3(1.16, yy, -1.72), vec3(0.19, 0.48, 0.46));
                    }
                }
                5 | 9 => {
                    for side in [-1., 1.] {
                        wall(TRIM, vec3(side * 1.74, h / 2., -1.77), vec3(0.34, h, 0.31));
                        wall(
                            DIM,
                            vec3(side * 1.46, h / 2., -1.64),
                            vec3(0.065, h - 0.4, 0.05),
                        );
                    }
                    for side in [-1., 1.] {
                        city.bar(
                            LIGHT,
                            p + q * vec3(side * 1.43, h - 2.43, -1.62),
                            p + q * vec3(0., h - 0.38, -1.62),
                            0.08,
                        );
                    }
                }
                7 | 17 => {
                    for k in 0..3 {
                        let x = (k - 1) as f32 * 1.23;
                        wall(TRIM, vec3(x, y + 1.91, -1.77), vec3(1.16, 3.45, 0.25));
                        wall(VOID, vec3(x, y + 1.9, -1.59), vec3(1., 3.12, 0.16));
                        let m = if (v.x + v.y + k) % 4 == 0 { LIGHT } else { DIM };
                        wall(m, vec3(x, y + 2.78, -1.49), vec3(0.65, 0.079, 0.027));
                        if id == 17 {
                            wall(m, vec3(x, y + 2.78, -1.48), vec3(0.079, 0.65, 0.033));
                        }
                    }
                }
                _ => {
                    for k in 0..8 {
                        let yy = y + 0.38 + k as f32 * 0.57;
                        wall(VOID, vec3(0., yy, -1.76), vec3(3.55, 0.42, 0.24));
                        wall(
                            if (k + v.x + v.y) % 5 == 0 { LIGHT } else { DIM },
                            vec3((k % 3) as f32 - 1., yy, -1.61),
                            vec3(0.97, 0.062, 0.06),
                        );
                    }
                }
            }
        } else {
            let point = |x, y| {
                let mut pos = p + q * vec3(x, 0., -1.86);
                pos.y = height(pos) + y;
                pos
            };
            let rail = if matches!(id, 6 | 10 | 16) {
                0.53
            } else {
                0.91
            };
            for j in [-1.78, 1.78] {
                city.block(TRIM, point(j, 0.03), vec3(0.19, rail * 2., 0.19), q);
            }
            city.bar(TRIM, point(-2., rail), point(2., rail), 0.091);
            city.bar(
                if id == 16 { DIM } else { LIGHT },
                point(-2., rail + 0.066),
                point(2., rail + 0.066),
                0.045,
            );
            city.bar(VOID, point(-2., -0.52), point(2., -0.52), 0.58);
            if matches!(id, 6 | 10) {
                city.block(IRON, point(0., 0.58), vec3(1.2, 2.36, 0.29), q);
                city.block(
                    EDGE,
                    point(0., 1.33) + q * Vec3::Z * 0.16,
                    vec3(0.56, 0.065, 0.03),
                    q,
                );
            }
        }
    }
}

fn gaps(city: &mut City, id: usize) {
    // Slim towers in the unwalkable gaps show the depth of the city below.
    if !district::enclosed(id) {
        for i in -6..=6 {
            for j in -7..=7 {
                let cell = center(id) + ivec2(i, j);
                if index(cell).is_some() {
                    continue;
                }
                let at = level::world(cell).with_y(0.);
                let seed = (i * 43 + j * 7 + id as i32 * 37).unsigned_abs();
                let h = if seed.is_multiple_of(6) && i.abs() > 3 {
                    8. + (seed % 18) as f32
                } else {
                    -3. - (seed % 15) as f32
                };
                city.block(
                    VOID,
                    at.with_y(h - 22.),
                    vec3(2.9, 44., 2.9),
                    Quat::IDENTITY,
                );
                city.block(DIM, at.with_y(h - 0.45), vec3(3., 0.09, 3.), Quat::IDENTITY);
                for side in [-1., 1.] {
                    city.block(
                        if seed.is_multiple_of(3) { LIGHT } else { EDGE },
                        at + vec3(side * 1.14, h - 7.2, 1.47),
                        vec3(0.073, 13., 0.053),
                        Quat::IDENTITY,
                    );
                }
            }
        }
    }
}
fn target_floor(id: usize) -> Vec3 {
    level::world(center(id)).with_y(0.)
}
#[derive(Component)]
pub enum Marker {
    Beacon(usize),
    Perimeter(usize),
    Path(usize),
    Vent(Vec3, f32),
}
#[derive(Component)]
pub struct Bed(usize);
// Light glyphs share one set of meshes. Each icon faces the player so the
// key, valve and other shapes remain legible from either approach.
fn icon(
    b: &mut ChildSpawnerCommands,
    id: usize,
    bar: &Handle<Mesh>,
    ring: &Handle<Mesh>,
    gold: &Handle<StandardMaterial>,
) {
    use district::Job;
    let mut part = |mesh: &Handle<Mesh>, x: f32, y: f32, scale: Vec3, angle: f32| {
        let tilt = if mesh == ring { TAU / 4. } else { 0. };
        b.spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(gold.clone()),
            Transform::from_xyz(x, y, 0.)
                .with_scale(scale)
                .with_rotation(Quat::from_rotation_z(angle) * Quat::from_rotation_x(tilt)),
        ));
    };
    match id {
        1 | 12 | 15 => {
            for r in [0.88, 1., 0.23] {
                part(ring, 0., 0., Vec3::splat(r), 0.);
            }
            for j in 0..3 {
                part(bar, 0., 0., vec3(1.8, 0.09, 0.11), TAU * j as f32 / 6.);
            }
        }
        2 => {
            for r in [0.38, 0.47] {
                part(ring, -0.56, 0., Vec3::splat(r), 0.);
            }
            part(bar, 0.46, 0., vec3(1.19, 0.13, 0.1), 0.);
            for x in [0.61, 0.96] {
                part(bar, x, -0.16, vec3(0.13, 0.33, 0.1), 0.);
            }
        }
        13 => {
            part(bar, 0., -0.38, vec3(0.1, 1.17, 0.1), 0.);
            for r in [0.18, 0.52, 0.86] {
                part(ring, 0., 0.27, Vec3::splat(r), 0.);
            }
        }
        _ => match district::job(id) {
            Job::Defend => {
                for j in 0..6 {
                    let a = TAU * j as f32 / 6.;
                    part(
                        bar,
                        0.83 * a.cos(),
                        0.83 * a.sin(),
                        vec3(0.1, 0.99, 0.09),
                        a,
                    );
                }
                part(bar, 0., 0., vec3(0.17, 0.93, 0.14), 0.);
                part(bar, 0., 0., vec3(0.93, 0.17, 0.14), 0.);
            }
            Job::Sync => {
                part(ring, 0., 0., Vec3::ONE, 0.);
                for j in 0..8 {
                    let a = TAU * j as f32 / 8.;
                    part(
                        bar,
                        0.81 * a.cos(),
                        0.81 * a.sin(),
                        vec3(0.24, 0.06, 0.09),
                        a,
                    );
                }
                part(bar, 0., 0.31, vec3(0.1, 0.62, 0.1), 0.);
                part(bar, 0.17, -0.09, vec3(0.45, 0.1, 0.1), -0.48);
            }
            Job::Break => {
                for side in [-1., 1.] {
                    part(bar, -0.14 * side, 0.43 * side, vec3(0.2, 1.16, 0.16), -0.59);
                }
                part(bar, 0., 0., vec3(0.91, 0.19, 0.16), 0.);
            }
            _ => {
                for side in [-1., 1.] {
                    part(bar, side * 0.68, 0., vec3(0.1, 1.84, 0.1), 0.);
                    part(bar, 0., side * 0.87, vec3(1.4, 0.1, 0.1), 0.);
                }
                for j in 0..4 {
                    part(bar, 0., 0.48 - j as f32 * 0.31, vec3(0.86, 0.079, 0.1), 0.);
                }
            }
        },
    }
}

pub fn setup(
    mut c: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    a: Res<AssetServer>,
) {
    let bar = meshes.add(Cuboid::default());
    let ring = meshes.add(Torus::new(0.968, 1.));
    let gold = materials.add(neon([1., 0.59, 0.02], 7.));
    let active = materials.add(neon([0.03, 1., 0.37], 5.));
    for (id, rgb) in HUES.into_iter().enumerate() {
        let mut city = City::default();
        let plate = match id {
            0 | 3 | 9 | 15 => [0.27, 0.17, 0.11],
            7 | 17 => [0.27, 0.39, 0.41],
            16 => [0.16, 0.19, 0.083],
            5 | 6 | 10 => [0.22, 0.18, 0.23],
            11 | 19 => [0.19, 0.08, 0.107],
            _ => [0.102, 0.131, 0.181],
        };
        let palette: Paint = [
            materials.add(plating(
                plate,
                if matches!(id, 5 | 9 | 16) {
                    0.73
                } else {
                    0.315
                },
            )),
            materials.add(plating([0.023, 0.031, 0.057], 0.52)),
            materials.add(plating([0.29, 0.34, 0.41], 0.26)),
            materials.add(neon(rgb, 4.)),
            materials.add(neon(rgb, 0.34)),
            materials.add(neon([0.79, 0.94, 1.], 4.)),
            materials.add(neon([0.026, 0.32, 0.97], 1.1)),
        ];
        for x in -7..=7 {
            for z in -11..=8 {
                let v = center(id) + ivec2(x, z);
                if index(v) == Some(id) && (!district::custom(id) || district::entry(v)) {
                    deck(&mut city, v, id);
                }
            }
        }
        if !district::custom(id) {
            gaps(&mut city, id);
        }
        // Layered high-rises on the outer boundary of each sector.
        for (d, dir) in level::STEPS.iter().enumerate() {
            if district::custom(id) {
                continue;
            }
            if d == 0 || district::region(center(id) + *dir * 17).is_some() {
                continue;
            }
            let r = Quat::from_rotation_y(-(d as f32) * TAU / 4.);
            for j in -6..=6 {
                let k = (id as i32 * 197 + j * 43 + d as i32 * 71).unsigned_abs();
                let dist = 40. + (k % 3) as f32 * 5.;
                let tower = target_floor(id) + r * vec3(j as f32 * 5.1, 0., -dist);
                if level::STEPS
                    .into_iter()
                    .any(|dir| district::region(level::cell(tower) + dir).is_some())
                {
                    continue;
                }
                let top = 9. + (k % 29) as f32;
                city.block(VOID, tower.with_y(top - 32.), vec3(4.4, 64., 4.4), r);
                city.block(DIM, tower.with_y(top - 0.48), vec3(4.52, 0.13, 4.52), r);
                for sx in [-1., 1.] {
                    city.block(
                        EDGE,
                        tower + r * vec3(1.97 * sx, top - 18., 2.26),
                        vec3(0.093, 34., 0.08),
                        r,
                    );
                }
                for row in 0..18 {
                    city.block(
                        if (row + k).is_multiple_of(7) {
                            LIGHT
                        } else {
                            DIM
                        },
                        tower
                            + r * vec3((row % 2) as f32 - 0.75, top - 2. - 1.76 * row as f32, 2.24),
                        vec3(1.61, 0.135, 0.05),
                        r,
                    );
                }
            }
        }
        city.finish(&mut c, &mut meshes, &palette);
        let p = target_floor(id);
        if !district::custom(id) {
            for offset in [Vec3::ZERO, vec3(-12., 0., 14.), vec3(12., 0., -14.)] {
                c.spawn((
                    PointLight {
                        color: Color::srgb(rgb[0], rgb[1], rgb[2]),
                        intensity: 141000.,
                        range: 22.,
                        ..default()
                    },
                    Transform::from_translation(p + offset + Vec3::Y * 4.7),
                ));
            }
        }
        c.spawn((
            Marker::Beacon(id),
            Transform::from_translation(p),
            Visibility::default(),
        ))
        .with_children(|b| icon(b, id, &bar, &ring, &gold));
        if district::job(id) == district::Job::Defend {
            let center = district::target(id);
            c.spawn((
                Marker::Perimeter(id),
                Transform::default(),
                Visibility::Hidden,
            ))
            .with_children(|b| {
                for i in 0..48 {
                    let r = Quat::from_rotation_y(TAU * i as f32 / 48.);
                    let p = center + r * Vec3::Z * district::PERIMETER;
                    if index(level::cell(p)) == Some(id) {
                        b.spawn((
                            Mesh3d(bar.clone()),
                            MeshMaterial3d(gold.clone()),
                            Transform::from_translation(p.with_y(height(p) + 0.1))
                                .with_scale(vec3(0.49, 0.071, 0.15))
                                .with_rotation(r),
                        ));
                    }
                }
            });
        }
    }
    for i in 0..14 {
        c.spawn((Marker::Path(i), Transform::default(), Visibility::Hidden))
            .with_children(|b| {
                for side in [-1., 1.] {
                    b.spawn((
                        Mesh3d(bar.clone()),
                        MeshMaterial3d(gold.clone()),
                        Transform::from_xyz(0.223 * side, 0., 0.)
                            .with_rotation(Quat::from_rotation_y(-0.89 * side))
                            .with_scale(vec3(0.083, 0.037, 0.66)),
                    ));
                }
            });
    }
    for x in -7..=7 {
        for z in -8..=8 {
            let local = ivec2(x, z);
            if district::glyph(1, local) != b'~' {
                continue;
            }
            let home = level::world(center(1) + local).with_y(0.);
            for j in 0..7 {
                c.spawn((
                    Marker::Vent(home, j as f32),
                    Transform::default(),
                    Visibility::Hidden,
                    children![(Mesh3d(bar.clone()), MeshMaterial3d(active.clone()))],
                ));
            }
        }
    }
    for (indoor, file) in [
        (90, "crypt.ogg"),
        (91, "wastes.ogg"),
        (1, "tunnel.ogg"),
        (2, "tenements.ogg"),
        (12, "spillway.ogg"),
        (13, "needle.ogg"),
    ] {
        c.spawn((
            Bed(indoor),
            AudioPlayer::new(a.load(file)),
            PlaybackSettings::LOOP.with_volume(Volume::Linear(0.)),
        ));
    }
    c.insert_resource(BeaconColors { gold, active });
}
#[derive(Resource)]
pub struct BeaconColors {
    gold: Handle<StandardMaterial>,
    active: Handle<StandardMaterial>,
}
#[derive(Default)]
pub struct Trail {
    key: Option<(IVec2, level::Passage, bool)>,
    steps: std::collections::HashMap<IVec2, IVec2>,
}
#[allow(clippy::too_many_arguments)]
pub fn animate(
    g: Res<Game>,
    time: Res<Time>,
    mut trail: Local<Trail>,
    colors: Res<BeaconColors>,
    mut q: Query<(&Marker, &mut Transform, &mut Visibility, &Children)>,
    mut paint: Query<&mut MeshMaterial3d<StandardMaterial>>,
    mut beds: Query<(&Bed, &mut AudioSink)>,
) {
    let here = level::cell(g.pos);
    let location = index(here);
    let want = district::guide(&g);
    let t = g.ambient_time;
    if let Some(goal) = want {
        let end = level::cell(district::waypoint(&g, goal));
        let key = (end, g.access().path, g.ops.power);
        if trail.key != Some(key) {
            trail.steps = level::routes(end, g.access());
            trail.key = Some(key);
        }
    }
    let mut arrow = [None; 14];
    if want.is_some() && g.mode == Mode::Live {
        let mut at = here;
        for path in &mut arrow {
            let Some(&next) = trail.steps.get(&at) else {
                break;
            };
            if next == at {
                break;
            }
            let dir = (level::world(next) - level::world(at))
                .with_y(0.)
                .normalize();
            // Use the downstream tread height at the boundary between two cells.
            let mid = level::world(at).lerp(level::world(next), 0.5);
            *path = Some((mid.with_y(ops::stairs(mid) + 0.115), dir));
            at = next;
        }
    }
    for (marker, mut pose, mut vis, children) in &mut q {
        match *marker {
            Marker::Perimeter(id) => {
                *vis = if g.net.holding == Some(id) {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                };
            }
            Marker::Beacon(id) => {
                let linked = g.net.active & (1 << id) != 0;
                pose.translation = district::waypoint(&g, id)
                    + Vec3::Y
                        * (if district::fuse(&g, id).is_some() {
                            1.9
                        } else {
                            -0.27
                        } + 0.11 * (t * 2. + id as f32).sin());
                let d = g.pos - pose.translation;
                let spin = if matches!(id, 1 | 12 | 15) && !linked {
                    t * 0.52
                } else {
                    0.
                };
                pose.rotation = Quat::from_rotation_y(d.x.atan2(d.z)) * Quat::from_rotation_z(spin);
                pose.scale = Vec3::splat(if district::custom(id) { 0.46 } else { 0.61 });
                let color = if linked
                    || district::job(id) == district::Job::Sync && district::on_beat(&g)
                {
                    &colors.active
                } else {
                    &colors.gold
                };
                for child in children.iter() {
                    if let Ok(mut m) = paint.get_mut(child)
                        && m.0 != *color
                    {
                        m.0 = color.clone();
                    }
                }
            }
            Marker::Vent(p, j) => {
                *vis = if g.net.active & 2 == 0 && t % 2.9 < 0.86 {
                    Visibility::Visible
                } else {
                    Visibility::Hidden
                };
                let u = (t * 2.9 + j * 0.43).fract();
                pose.translation =
                    p + vec3((j * 3.7).sin() * 1.32, 1.98 * u, (j * 6.73).cos() * 1.12);
                pose.scale = vec3(0.034, 0.86 * u, 0.034);
            }
            Marker::Path(i) => {
                *vis = Visibility::Hidden;
                if let Some((p, d)) = arrow[i] {
                    *vis = Visibility::Visible;
                    pose.translation = p;
                    pose.rotation = Quat::from_rotation_y(d.x.atan2(d.z));
                    pose.scale = Vec3::splat(0.94 + 0.15 * (t * 5. - i as f32).cos());
                }
            }
        }
    }
    for (bed, mut sink) in &mut beds {
        let target = if location.is_some_and(|id| {
            bed.0
                == if district::custom(id) {
                    id
                } else if district::enclosed(id) {
                    90
                } else {
                    91
                }
        }) {
            music::ambience(&g)
        } else {
            0.
        };
        music::fade(&mut sink, target, time.delta_secs());
    }
}

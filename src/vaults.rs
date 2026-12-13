//! Mechanical landmarks hang above the playable space in the enclosed districts.
use super::*;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4, TAU};

const ID: Quat = Quat::IDENTITY;
const BLACK: usize = 0;
const STEEL: usize = 1;
const BRASS: usize = 2;
const VIOLET: usize = 3;
const FIRE: usize = 4;
const ICE: usize = 5;
const GOLD: usize = 6;
const RED: usize = 7;
const PINK: usize = 8;
const WHITE: usize = 9;
const DUSK: usize = 10;
const SIGNAL: usize = 11;
const SIDES: [f32; 2] = [-1., 1.];

#[derive(Component)]
pub enum Mechanism {
    Rotor(Vec3, f32),
    Ember(Vec3),
    Platen(Vec3, f32),
    Meter(Vec3, f32),
    Scanner(Vec3, f32),
}

// A catenary approximation between ceiling anchors and the machinery.
fn cable(city: &mut City, start: Vec3, end: Vec3, sag: f32, mat: usize) {
    let mut prev = start;
    for j in 1..=10 {
        let t = j as f32 * 0.1;
        let p = start.lerp(end, t) - Vec3::Y * (4. * sag * t * (1. - t));
        city.bar(mat, prev, p, if mat == BLACK { 0.104 } else { 0.047 });
        prev = p;
    }
}

fn circle(city: &mut City, p: Vec3, axis: Quat, radius: f32, width: f32, mat: usize) {
    for j in 0..40 {
        let q = axis * Quat::from_rotation_z(TAU * j as f32 / 40.);
        city.block(
            mat,
            p + q * Vec3::Y * radius,
            vec3(0.159 * radius, width, width),
            q,
        );
    }
}

struct Kit {
    block: Handle<Mesh>,
    tube: Handle<Mesh>,
    rim: Handle<Mesh>,
    mats: [Handle<StandardMaterial>; 12],
}

impl Kit {
    fn part(&self, m: usize, p: Vec3, s: Vec3, r: Quat) -> impl Bundle + use<> {
        (
            Mesh3d(self.block.clone()),
            MeshMaterial3d(self.mats[m].clone()),
            Transform::from_translation(p)
                .with_scale(s)
                .with_rotation(r),
        )
    }
}

fn ember(c: &mut Commands, city: &mut City, base: Vec3, kit: &Kit) {
    let center = base + Vec3::Y * 8.76;
    for j in 0..4 {
        let r = Quat::from_rotation_y(FRAC_PI_2 * j as f32 + FRAC_PI_4);
        let anchor = center + r * Vec3::X * 4.;
        city.bar(STEEL, anchor.with_y(13.28), anchor.with_y(5.84), 0.36);
        city.bar(
            FIRE,
            anchor.with_y(11.8) - r * Vec3::X * 0.2,
            anchor.with_y(6.) - r * Vec3::X * 0.2,
            0.063,
        );
        cable(
            city,
            anchor.with_y(12.8),
            base + r * vec3(0., 12.8, 4.),
            2.4,
            BRASS,
        );
    }
    for y in [6., 11.89] {
        circle(
            city,
            base.with_y(y),
            Quat::from_rotation_x(FRAC_PI_2),
            4.,
            0.09,
            FIRE,
        );
    }
    c.spawn((
        Mechanism::Ember(center),
        Transform::from_translation(center),
        Visibility::default(),
    ))
    .with_children(|b| {
        b.spawn(kit.part(FIRE, Vec3::ZERO, Vec3::splat(3.12), ID));
        for x in -1..=1 {
            for y in -1..=1 {
                for z in -1..=1 {
                    if x == 0 && y == 0 && z == 0 {
                        continue;
                    }
                    let p = vec3(x as f32, y as f32, z as f32) * 1.13;
                    b.spawn(kit.part(
                        if x * y * z == 0 { BLACK } else { STEEL },
                        p,
                        Vec3::splat(1.024),
                        ID,
                    ));
                }
            }
        }
    });
}

fn chapel(c: &mut Commands, city: &mut City, base: Vec3, kit: &Kit) {
    let p = base.with_y(9.33);
    for s in SIDES {
        for i in 0..3 {
            let x = (3.19 + i as f32 * 0.58) * s;
            let y = 5.45 + 0.24 * i as f32;
            let m = if i == 1 { VIOLET } else { STEEL };
            city.bar(m, p + vec3(x, y - 9.33, 0.), p + vec3(x, 0.53, 0.), 0.13);
            city.bar(m, p + vec3(x, 0.53, 0.), p + vec3(x * 0.72, 2.15, 0.), 0.13);
            city.bar(
                m,
                p + vec3(x * 0.72, 2.15, 0.),
                p + Vec3::Y * (3.62 + 0.12 * i as f32),
                0.13,
            );
        }
        for i in 0..8 {
            let a = i as f32 * 0.34;
            let bottom = 5.45 + a * 0.31;
            let top = 11.93 - a * 0.79;
            city.block(
                DUSK,
                base + vec3((a + 0.29) * s, (top + bottom) * 0.5, 0.),
                vec3(0.266, top - bottom, 0.13),
                ID,
            );
        }
    }
    for (mat, w, d) in [
        (BLACK, 0.83, 0.41),
        (VIOLET, 0.43, 0.51),
        (WHITE, 0.081, 0.62),
    ] {
        city.block(mat, p - Vec3::Y * 0.41, vec3(w, 6.68, d), ID);
        city.block(mat, p, vec3(4.62, w, d), ID);
    }
    for s in SIDES {
        circle(city, p + Vec3::Z * 0.38 * s, ID, 2.18, 0.061, VIOLET);
        let center = p + Vec3::Z * 0.52 * s;
        c.spawn((
            Mechanism::Rotor(center, 0.24),
            Transform::from_translation(center),
            Visibility::default(),
        ))
        .with_children(|b| {
            for j in 0..8 {
                let r = Quat::from_rotation_z(j as f32 * TAU / 8.);
                b.spawn(kit.part(
                    VIOLET,
                    r * Vec3::Y * 1.56,
                    vec3(0.22, 0.22, 0.1),
                    r * Quat::from_rotation_z(FRAC_PI_4),
                ));
            }
        });
    }
}

fn cryobank(c: &mut Commands, city: &mut City, base: Vec3, kit: &Kit, a: &AssetServer) {
    for j in 0..6 {
        let angle = j as f32 * TAU / 6.;
        let q = Quat::from_rotation_y(angle);
        let p = base + q * vec3(0., 5.67 + 0.65 * (j % 2) as f32, 3.46);
        c.spawn((
            model(a, "relic.glb"),
            Transform::from_translation(p).with_rotation(q),
        ));
        city.block(STEEL, p - Vec3::Y * 0.12, vec3(2.16, 0.22, 1.55), q);
        city.block(ICE, p - Vec3::Y * 0.27, vec3(1.87, 0.057, 1.21), q);
        for s in SIDES {
            let top = p + q * vec3(s * 0.66, 3.74, 0.);
            city.bar(BLACK, top, top.with_y(13.32), 0.13);
            cable(city, top, base + q * vec3(s * 1.79, 13.12, 6.7), 1.53, ICE);
        }
        let sweep = p + q * Vec3::Z * 0.695;
        c.spawn((
            Mechanism::Scanner(sweep, angle),
            kit.part(WHITE, sweep, vec3(1.72, 0.035, 0.028), q),
        ));
    }
    circle(
        city,
        base.with_y(11.3),
        Quat::from_rotation_x(FRAC_PI_2),
        3.45,
        0.33,
        STEEL,
    );
}

fn clock(c: &mut Commands, city: &mut City, base: Vec3, kit: &Kit) {
    let p = base.with_y(9.1);
    for s in SIDES {
        city.bar(
            BRASS,
            p + Vec3::X * (2.6 * s),
            base + vec3(5.4 * s, 13.3, 0.),
            0.24,
        );
        cable(
            city,
            p + Vec3::X * (5.3 * s),
            base + vec3(6.7 * s, 13.25, 0.),
            1.64,
            STEEL,
        );
    }
    for (r, m, w) in [
        (3.16, BRASS, 0.25),
        (2.91, GOLD, 0.046),
        (2.52, BRASS, 0.09),
        (0.42, GOLD, 0.06),
    ] {
        circle(city, p, ID, r, w, m);
    }
    for i in 0..60 {
        let q = Quat::from_rotation_z(TAU * i as f32 / 60.);
        let major = i % 5 == 0;
        city.block(
            if major { GOLD } else { STEEL },
            p + q * Vec3::Y * 2.72,
            vec3(
                if major { 0.11 } else { 0.052 },
                if major { 0.36 } else { 0.18 },
                0.17,
            ),
            q,
        );
    }
    for (x, rate, radius) in [(-4.39, -0.78, 1.38), (0., 0.31, 2.17), (4.39, -0.78, 1.38)] {
        let pivot = p + Vec3::X * x;
        c.spawn((
            Mechanism::Rotor(pivot, rate),
            Visibility::default(),
            Transform::from_translation(pivot),
        ))
        .with_children(|b| {
            b.spawn((
                Mesh3d(kit.rim.clone()),
                MeshMaterial3d(kit.mats[BRASS].clone()),
                Transform::from_rotation(Quat::from_rotation_x(FRAC_PI_2))
                    .with_scale(Vec3::splat(radius)),
            ));
            for j in 0..18 {
                let q = Quat::from_rotation_z(j as f32 * TAU / 18.);
                b.spawn(kit.part(
                    BRASS,
                    q * Vec3::Y * radius,
                    vec3(0.13 * radius, 0.13 * radius, 0.21),
                    q,
                ));
                if j % 3 == 0 {
                    b.spawn(kit.part(
                        STEEL,
                        q * Vec3::Y * (radius * 0.5),
                        vec3(0.12, radius, 0.19),
                        q,
                    ));
                }
            }
        });
    }
    for (z, speed, length) in [
        (0.28, -0.94, 2.64),
        (-0.28, -0.94, 2.64),
        (0.53, -0.15, 1.82),
        (-0.53, -0.15, 1.82),
    ] {
        let pivot = p + Vec3::Z * z;
        c.spawn((
            Mechanism::Rotor(pivot, speed),
            Visibility::default(),
            Transform::from_translation(pivot),
        ))
        .with_child(kit.part(
            GOLD,
            Vec3::Y * (length * 0.42),
            vec3(0.105, length * 1.16, 0.12),
            ID,
        ));
    }
}

fn press(c: &mut Commands, city: &mut City, base: Vec3, kit: &Kit) {
    let q = Quat::from_rotation_x(FRAC_PI_2);
    let center = base.with_y(8.85);
    for i in 0..8 {
        let r = Quat::from_rotation_y(i as f32 * TAU / 8.);
        let point = base + r * Vec3::X * 3.93;
        city.bar(STEEL, point.with_y(5.31), point.with_y(13.24), 0.27);
        for y in [5.65, 12.05] {
            city.block(RED, point.with_y(y), Vec3::splat(0.39), r);
        }
    }
    for side in SIDES {
        circle(city, center + Vec3::Y * 3.32 * side, q, 3.94, 0.24, BLACK);
        c.spawn((
            Mechanism::Platen(center, side),
            Visibility::default(),
            Transform::from_translation(center + Vec3::Y * side * 2.),
        ))
        .with_children(|b| {
            b.spawn(kit.part(STEEL, Vec3::ZERO, vec3(5., 1.06, 5.), ID));
            b.spawn(kit.part(RED, Vec3::Y * side * -0.54, vec3(4.7, 0.044, 4.7), ID));
            b.spawn(kit.part(BLACK, Vec3::Y * side * 0.7, vec3(4.27, 0.33, 4.27), ID));
            for i in -3..=3 {
                b.spawn(kit.part(RED, Vec3::X * (i as f32 * 0.51), vec3(0.12, 0.23, 5.08), ID));
            }
        });
    }
    for i in 0..5 {
        city.block(
            RED,
            center + Vec3::Y * (i as f32 - 2.) * 0.13,
            vec3(2.38, 0.04, 2.38),
            Quat::from_rotation_y(0.4),
        );
    }
}

fn pumps(c: &mut Commands, city: &mut City, base: Vec3, kit: &Kit) {
    for i in -2i32..=2 {
        let p = base + vec3(2.52 * i as f32, 8.67, if i % 2 == 0 { 0.9 } else { -0.9 });
        let h = 5.5 - 0.63 * i.abs() as f32;
        for (m, y, d, l) in [
            (BLACK, 0., 1.04, h),
            (STEEL, -h / 2., 1.17, 0.51),
            (STEEL, h / 2., 1.17, 0.51),
            (ICE, -h / 2. - 0.28, 0.88, 0.08),
        ] {
            c.spawn((
                Mesh3d(kit.tube.clone()),
                MeshMaterial3d(kit.mats[m].clone()),
                Transform::from_translation(p + Vec3::Y * y).with_scale(vec3(d, l, d)),
            ));
        }
        let top = p + Vec3::Y * h / 2.;
        city.bar(BRASS, top, top.with_y(12.61), 0.58);
        for s in SIDES {
            let b = p + vec3(0., -h / 2. + 0.22, 1.05 * s);
            c.spawn((
                Mechanism::Meter(b, i as f32),
                kit.part(ICE, b, vec3(0.33, 1., 0.051), ID),
            ));
            for k in 0..6 {
                city.block(
                    STEEL,
                    b + vec3(0.42, 0.53 * k as f32, 0.),
                    vec3(0.33, 0.076, 0.11),
                    ID,
                );
            }
        }
        let scan = p - Vec3::Y * 1.9;
        c.spawn((
            Mechanism::Scanner(scan, i as f32),
            Mesh3d(kit.rim.clone()),
            MeshMaterial3d(kit.mats[ICE].clone()),
            Transform::from_translation(p).with_scale(Vec3::splat(1.21)),
        ));
    }
    for s in SIDES {
        city.bar(
            STEEL,
            base + vec3(-6.6, 12.5, s * 0.89),
            base + vec3(6.6, 12.5, s * 0.89),
            0.68,
        );
    }
}

fn dream(c: &mut Commands, city: &mut City, base: Vec3, kit: &Kit) {
    for i in -2i32..=2 {
        let p = base
            + vec3(
                2.48 * i as f32,
                7.72 + 0.65 * i.abs() as f32,
                0.4 * (i * i) as f32,
            );
        for (m, d) in [(STEEL, 1.), (PINK, 0.917), (BLACK, 0.846)] {
            c.spawn((
                Mesh3d(kit.tube.clone()),
                MeshMaterial3d(kit.mats[m].clone()),
                Transform::from_translation(p).with_scale(vec3(d, 3.28 / d, d)),
            ));
        }
        for s in SIDES {
            let top = p + vec3(s * 0.56, 1.59, 0.);
            cable(
                city,
                top,
                base + vec3(1.26 * i as f32, 13.2, s * 1.25),
                1.52,
                PINK,
            );
            let q = p + Vec3::Z * s * 1.02;
            city.block(PINK, q, vec3(1.04, 0.27, 0.076), ID);
            city.block(PINK, q, vec3(0.27, 1.04, 0.078), ID);
        }
        let b = p - Vec3::Y * 1.84;
        c.spawn((
            Mechanism::Scanner(b, i as f32),
            Mesh3d(kit.rim.clone()),
            MeshMaterial3d(kit.mats[PINK].clone()),
            Transform::from_translation(p).with_scale(Vec3::splat(1.145)),
        ));
    }
}

fn exchange(c: &mut Commands, city: &mut City, base: Vec3, kit: &Kit) {
    for i in -3i32..=3 {
        let p = base + vec3(i as f32 * 1.59, 8.28, 0.27 * (i * i) as f32);
        city.block(BLACK, p, vec3(1.47, 5.77, 0.96), ID);
        city.block(STEEL, p, vec3(1.26, 5.86, 1.), ID);
        for s in SIDES {
            for j in 0..13 {
                let q = p + vec3(0., j as f32 * 0.38 - 2.32, s * 0.536);
                city.block(BLACK, q, vec3(1.14, 0.314, 0.042), ID);
                city.block(
                    if (i + j) % 3 == 0 { GOLD } else { SIGNAL },
                    q + vec3(-0.16, 0., s * 0.035),
                    vec3(0.66, 0.064, 0.061),
                    ID,
                );
                city.block(
                    if (j + i) % 5 == 0 { RED } else { GOLD },
                    q + vec3(0.437, 0., s * 0.035),
                    vec3(0.073, 0.084, 0.067),
                    ID,
                );
            }
            let top = p + vec3(0., 2.87, s * 0.24);
            cable(
                city,
                top,
                base + vec3(-i as f32 * 1.45, 13.26, s * 4.44),
                2.43,
                BLACK,
            );
            cable(
                city,
                top,
                base + vec3(-i as f32 * 1.45, 13.23, s * 4.5),
                2.2,
                GOLD,
            );
        }
        let b = p - Vec3::Y * 1.78;
        c.spawn((
            Mechanism::Scanner(b, 1.2 * i as f32),
            kit.part(WHITE, b, vec3(1.35, 0.065, 1.15), ID),
        ));
    }
}

pub fn setup(
    mut c: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    a: Res<AssetServer>,
) {
    let metal = |r, g, b| StandardMaterial {
        base_color: Color::srgb(r, g, b),
        metallic: 0.48,
        perceptual_roughness: 0.31,
        ..default()
    };
    let glow = |r, g, b| StandardMaterial {
        base_color: Color::BLACK,
        emissive: LinearRgba::rgb(r, g, b),
        ..default()
    };
    let kit = Kit {
        block: meshes.add(Cuboid::default()),
        tube: meshes.add(Cylinder::new(1., 1.)),
        rim: meshes.add(Torus::new(0.91, 1.)),
        mats: [
            mats.add(metal(0.06, 0.055, 0.098)),
            mats.add(metal(0.34, 0.39, 0.49)),
            mats.add(metal(0.68, 0.39, 0.19)),
            mats.add(glow(2.93, 0.047, 6.)),
            mats.add(glow(10., 0.61, 0.043)),
            mats.add(glow(0.019, 4., 6.)),
            mats.add(glow(5.8, 2.53, 0.048)),
            mats.add(glow(9., 0.022, 0.076)),
            mats.add(glow(7., 0.065, 2.31)),
            mats.add(glow(7., 8., 9.)),
            mats.add(glow(0.31, 0.015, 0.56)),
            mats.add(glow(0.86, 0.208, 0.018)),
        ],
    };
    for id in [3, 5, 7, 9, 11, 15, 17, 19] {
        let mut city = City::default();
        let base = level::world(crate::district::center(id)).with_y(0.);
        match id {
            3 => ember(&mut c, &mut city, base, &kit),
            5 => chapel(&mut c, &mut city, base, &kit),
            7 => cryobank(&mut c, &mut city, base, &kit, &a),
            9 => clock(&mut c, &mut city, base, &kit),
            11 => press(&mut c, &mut city, base, &kit),

            15 => pumps(&mut c, &mut city, base, &kit),
            17 => dream(&mut c, &mut city, base, &kit),
            19 => exchange(&mut c, &mut city, base, &kit),
            _ => unreachable!(),
        }
        city.finish(&mut c, &mut meshes, &kit.mats);
    }
}

pub fn animate(g: Res<Game>, mut actors: Query<(&Mechanism, &mut Transform)>) {
    let t = g.ambient_time;
    for (motion, mut p) in &mut actors {
        match *motion {
            Mechanism::Rotor(origin, speed) => {
                p.translation = origin;
                p.rotation = Quat::from_rotation_z(t * speed);
            }
            Mechanism::Ember(origin) => {
                p.translation = origin + Vec3::Y * (0.23 * (t * 1.71).sin());
                p.rotation =
                    Quat::from_euler(EulerRot::YXZ, t * 0.44, 0.62, (t * 0.38).sin() * 0.48);
            }
            Mechanism::Platen(origin, side) => {
                p.translation =
                    origin + Vec3::Y * (side * (0.76 + 1.68 * (0.5 + 0.5 * (t * 2.).cos()).powi(3)))
            }
            Mechanism::Meter(origin, phase) => {
                let h = 0.22 + 1.74 * (0.5 + 0.5 * (t * 3.3 + phase).cos());
                p.scale.y = h;
                p.translation = origin.with_y(origin.y + h * 0.5);
            }
            Mechanism::Scanner(origin, phase) => {
                p.translation = origin + Vec3::Y * (1.76 + 1.53 * (t * 1.53 + phase).sin())
            }
        }
    }
}

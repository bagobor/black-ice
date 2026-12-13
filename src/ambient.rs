//! Transit, inspection drones and intake machinery. These never enter navigation or combat.
use super::*;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

#[derive(Component)]
pub enum Motion {
    Train { lane: Vec3, speed: f32 },
    Patrol(f32),
    Rotor(f32),
}

// All copies of a vehicle share one mesh per finish.
const HULL: usize = 0;
const TRIM: usize = 1;
const STRIPE: usize = 2;
const LAMP: usize = 3;
type Finishes = [Handle<StandardMaterial>; 4];

#[derive(Default)]
struct Parts([Option<Mesh>; 4]);

impl Parts {
    fn add(&mut self, finish: usize, shape: impl Into<Mesh>, p: Vec3, rot: Quat) {
        let mesh = shape
            .into()
            .transformed_by(Transform::from_translation(p).with_rotation(rot));
        if let Some(batch) = &mut self.0[finish] {
            batch.merge(&mesh).unwrap();
        } else {
            self.0[finish] = Some(mesh);
        }
    }

    fn panel(&mut self, finish: usize, p: Vec3, size: Vec3) {
        self.add(finish, Cuboid::from_size(size), p, Quat::IDENTITY);
    }

    fn build(
        self,
        meshes: &mut Assets<Mesh>,
    ) -> impl Fn(&mut ChildSpawnerCommands, &Finishes) + use<> {
        let handles = self.0.map(|m| m.map(|mesh| meshes.add(mesh)));
        move |children, materials| {
            for (mesh, material) in handles.iter().zip(materials) {
                if let Some(h) = mesh {
                    children.spawn((Mesh3d(h.clone()), MeshMaterial3d(material.clone())));
                }
            }
        }
    }
}

fn express() -> Parts {
    let mut p = Parts::default();
    for car in -1..=1 {
        let x = car as f32 * 7.6;
        p.panel(HULL, vec3(x, 0., 0.), vec3(7.22, 1.81, 2.46));
        p.panel(TRIM, vec3(x, 0.965, 0.), vec3(7.24, 0.19, 2.16));
        p.panel(TRIM, vec3(x, -0.96, 0.), vec3(7.24, 0.16, 2.06));
        for dx in [-2.75, 2.75] {
            p.panel(HULL, vec3(x + dx, -1.125, 0.), vec3(0.78, 0.28, 1.36));
        }
        for side in [-1., 1.] {
            let z = side * 1.24;
            // Window band, door jambs, skirting and induction strips on the belly.
            for i in -4..=4 {
                if i == -2 || i == 2 {
                    p.panel(
                        TRIM,
                        vec3(x + i as f32 * 0.72, 0., z),
                        vec3(0.62, 1.61, 0.07),
                    );
                }
                let light = if (i + car) % 5 == 0 { LAMP } else { STRIPE };
                p.panel(
                    light,
                    vec3(x + i as f32 * 0.72, 0.17, z * 1.04),
                    vec3(0.51, 0.43, 0.04),
                );
            }
            p.panel(STRIPE, vec3(x, -0.66, z * 1.04), vec3(7.14, 0.075, 0.043));
            p.panel(
                STRIPE,
                vec3(x, -1.065, side * 0.87),
                vec3(6.62, 0.046, 0.092),
            );
            for dx in [-2.75, 2.75] {
                p.panel(
                    LAMP,
                    vec3(x + dx, -1.28, side * 0.44),
                    vec3(0.56, 0.043, 0.09),
                );
            }
        }
    }
    for side in [-1., 1.] {
        p.panel(TRIM, vec3(3.8 * side, 0., 0.), vec3(0.5, 1.36, 1.95));
        p.panel(
            LAMP,
            vec3(12.22, -0.45, side * 0.75),
            vec3(0.16, 0.18, 0.44),
        );
        for n in 0..4 {
            let len = 2.3 - n as f32 * 0.38;
            p.panel(
                STRIPE,
                vec3(-12.38 - 2.4 * n as f32, -0.54, side * 0.94),
                vec3(len, 0.094 - n as f32 * 0.02, 0.07),
            );
        }
    }
    p.panel(TRIM, vec3(11.69, -0.56, 0.), vec3(1.12, 0.59, 2.09));
    p.add(
        HULL,
        Cuboid::new(1.72, 0.32, 2.06),
        vec3(11.57, 0.22, 0.),
        Quat::from_rotation_z(-1.01),
    );
    p
}

fn inspector() -> Parts {
    let mut p = Parts::default();
    p.add(TRIM, Cylinder::new(0.41, 0.39), Vec3::ZERO, Quat::IDENTITY);
    p.add(HULL, Cylinder::new(0.47, 0.21), Vec3::ZERO, Quat::IDENTITY);
    p.add(
        LAMP,
        Cylinder::new(0.25, 0.12),
        Vec3::NEG_Y * 0.23,
        Quat::IDENTITY,
    );
    for side in [-1., 1.] {
        let center = Vec3::X * side * 0.72;
        p.panel(HULL, center * 0.7, vec3(0.59, 0.13, 0.18));
        p.add(TRIM, Torus::new(0.26, 0.38), center, Quat::IDENTITY);
        p.add(
            STRIPE,
            Torus::new(0.24, 0.28),
            center - Vec3::Y * 0.035,
            Quat::IDENTITY,
        );
        p.panel(STRIPE, vec3(0., 0., side * 0.465), vec3(0.37, 0.086, 0.06));
    }
    p
}

fn impeller() -> Parts {
    let mut p = Parts::default();
    let axis = Quat::from_rotation_x(FRAC_PI_2);
    p.add(TRIM, Cylinder::new(0.28, 0.18), Vec3::ZERO, axis);
    p.add(LAMP, Torus::new(0.14, 0.176), Vec3::NEG_Z * 0.097, axis);
    for blade in 0..8 {
        let r = Quat::from_rotation_z(blade as f32 * TAU / 8.);
        let pitch = r * Quat::from_rotation_z(-0.25) * Quat::from_rotation_y(0.41);
        p.add(
            TRIM,
            Cuboid::new(0.29, 0.85, 0.045),
            r * Vec3::Y * 0.66,
            pitch,
        );
        p.add(
            STRIPE,
            Cuboid::new(0.23, 0.044, 0.052),
            r * vec3(0.08, 1.02, -0.02),
            pitch,
        );
    }
    p
}

pub fn setup(
    mut c: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    let glow = |r, g, b| StandardMaterial {
        base_color: Color::BLACK,
        emissive: LinearRgba::rgb(r, g, b),
        ..default()
    };
    let hull = mats.add(Color::srgb(0.042, 0.05, 0.11));
    let trim = mats.add(Color::srgb(0.32, 0.41, 0.56));
    let white = mats.add(glow(2.7, 3.5, 4.4));
    let frost = [
        hull.clone(),
        trim.clone(),
        mats.add(glow(0.035, 2.1, 3.6)),
        white.clone(),
    ];
    let rose = [
        hull.clone(),
        trim.clone(),
        mats.add(glow(3.6, 0.035, 0.76)),
        white,
    ];
    let train = express().build(&mut meshes);
    for (z, height, speed, offset, paint) in [
        (29., 11.9, 13.5, -22., &frost),
        (40., 16., -16.5, 35., &rose),
    ] {
        for spacing in [0., 93.] {
            let lane = vec3(offset + spacing, height, z);
            c.spawn((
                Motion::Train { lane, speed },
                Transform::default(),
                Visibility::default(),
            ))
            .with_children(|b| train(b, paint));
        }
    }

    let drone = inspector().build(&mut meshes);
    let beam = meshes.add(Cone::new(1.52, 5.9));
    let haze = mats.add(StandardMaterial {
        base_color: Color::srgba(0.23, 0.85, 1., 0.074),
        unlit: true,
        alpha_mode: AlphaMode::Add,
        ..default()
    });
    for phase in [0., PI] {
        c.spawn((
            Motion::Patrol(phase),
            Transform::default(),
            Visibility::default(),
        ))
        .with_children(|b| {
            drone(b, &frost);
            b.spawn((
                Mesh3d(beam.clone()),
                MeshMaterial3d(haze.clone()),
                Transform::from_xyz(0., -3.15, 0.),
            ));
        });
    }

    let rotor = impeller().build(&mut meshes);
    let bezel = meshes.add(Torus::new(1.14, 1.32));
    let backing = meshes.add(Cylinder::new(1.25, 0.105));
    let halo = meshes.add(Torus::new(1.10, 1.14));
    for side in [-1., 1.] {
        let center = vec3(side * 4., 2.58, 65.29);
        for (mesh, mat, dz) in [
            (&bezel, &trim, 0.),
            (&backing, &hull, 0.18),
            (&halo, &frost[STRIPE], 0.07),
        ] {
            c.spawn((
                Mesh3d(mesh.clone()),
                MeshMaterial3d(mat.clone()),
                Transform::from_translation(center + Vec3::Z * dz)
                    .with_rotation(Quat::from_rotation_x(FRAC_PI_2)),
            ));
        }
        c.spawn((
            Motion::Rotor(side),
            Transform::from_translation(center),
            Visibility::default(),
        ))
        .with_children(|b| rotor(b, &frost));
    }
}

pub fn animate(g: Res<Game>, mut actors: Query<(&Motion, &mut Transform)>) {
    let t = g.ambient_time;
    for (motion, mut pose) in &mut actors {
        match *motion {
            Motion::Train { lane, speed } => {
                pose.translation = lane.with_x((lane.x + speed * t + 93.).rem_euclid(186.) - 93.);
                pose.rotation = Quat::from_rotation_y(if speed > 0. { 0. } else { PI });
            }
            Motion::Patrol(phase) => {
                let a = t * 0.226 + phase;
                pose.translation = vec3(
                    19.5 * a.cos(),
                    6.83 + 0.42 * (2.4 * t + phase).sin(),
                    35.5 + 9.4 * a.sin(),
                );
                pose.rotation = Quat::from_euler(
                    EulerRot::YXZ,
                    -a,
                    0.12 * (2. * a).cos(),
                    0.23 * (t * 1.28 + phase).sin(),
                );
            }
            Motion::Rotor(side) => pose.rotation = Quat::from_rotation_z(side * t * 0.89),
        }
    }
}

//! The two shield relays share one visible root, including their lighting.
use super::*;
use bevy::mesh::PrimitiveTopology;
use std::f32::consts::{FRAC_PI_2, PI, TAU};

pub const PADS: [Vec3; 2] = [vec3(-8., 0., 0.), vec3(8., 0., 0.)];
const STEPS: usize = 16;

#[derive(Component)]
pub struct Relays;

#[derive(Component)]
pub enum Element {
    Dial(usize),
    Glyph(usize),
    Beam(usize),
    Pulse(usize),
    Field(usize),
    Wire(usize, usize),
    Packet(usize, f32),
}

// Merge the notches so each dial rotates as one mesh.
fn dial() -> Mesh {
    let mut mesh = Mesh::from(Torus::new(1.27, 1.312));
    for i in 0..48 {
        let q = Quat::from_rotation_y(TAU * i as f32 / 48.);
        let length = if i % 4 == 0 { 0.28 } else { 0.112 };
        let notch = Mesh::from(Cuboid::new(0.064, 0.036, length))
            .transformed_by(Transform::from_translation(q * Vec3::Z * 1.545).with_rotation(q));
        mesh.merge(&notch).unwrap();
    }
    mesh
}

fn bolt() -> Mesh {
    let points = [
        [0.49, 0.91, 0.],
        [-0.53, -0.06, 0.],
        [-0.05, -0.06, 0.],
        [-0.45, -0.92, 0.],
        [0.56, 0.13, 0.],
        [0.09, 0.13, 0.],
    ];
    let vertices: Vec<[f32; 3]> = [0, 1, 5, 1, 2, 5, 5, 2, 4, 2, 3, 4]
        .into_iter()
        .map(|i| points[i])
        .collect();
    let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, default())
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, vertices);
    mesh.compute_flat_normals();
    mesh
}

pub fn setup(
    mut c: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    let cube = meshes.add(Cuboid::default());
    let ring = meshes.add(Torus::new(0.987, 1.));
    let dial = meshes.add(dial());
    let bolt = meshes.add(bolt());
    let column = meshes.add(Cylinder::new(1., 1.));
    let spark = meshes.add(Sphere::new(0.1));
    c.spawn((Relays, Transform::default(), Visibility::Hidden))
        .with_children(|root| {
            for (i, p) in PADS.into_iter().enumerate() {
                let color = if i == 0 {
                    Color::srgb(0.014, 0.88, 1.)
                } else {
                    Color::srgb(1., 0.57, 0.03)
                };
                let light = color.to_linear();
                let glow = mats.add(StandardMaterial {
                    base_color: Color::BLACK,
                    emissive: light * 4.8,
                    cull_mode: None,
                    ..default()
                });
                let haze = mats.add(StandardMaterial {
                    base_color: color.with_alpha(0.095),
                    unlit: true,
                    alpha_mode: AlphaMode::Add,
                    ..default()
                });
                root.spawn((
                    PointLight {
                        color,
                        intensity: 32500.,
                        range: 5.4,
                        ..default()
                    },
                    Transform::from_translation(p + Vec3::Y * 1.9),
                ));
                root.spawn((
                    Mesh3d(ring.clone()),
                    MeshMaterial3d(glow.clone()),
                    Transform::from_translation(p + Vec3::Y * 0.073).with_scale(Vec3::splat(1.75)),
                ));
                root.spawn((
                    Element::Dial(i),
                    Mesh3d(dial.clone()),
                    MeshMaterial3d(glow.clone()),
                    Transform::from_translation(p + Vec3::Y * 0.095),
                ));
                root.spawn((
                    Element::Beam(i),
                    Mesh3d(column.clone()),
                    MeshMaterial3d(haze),
                    Transform::default(),
                ));
                root.spawn((
                    Element::Pulse(i),
                    Mesh3d(ring.clone()),
                    MeshMaterial3d(glow.clone()),
                    Transform::default(),
                ));
                root.spawn((
                    Element::Glyph(i),
                    Transform::default(),
                    Visibility::default(),
                ))
                .with_children(|icon| {
                    icon.spawn((
                        Mesh3d(ring.clone()),
                        MeshMaterial3d(glow.clone()),
                        Transform::from_rotation(Quat::from_rotation_x(FRAC_PI_2))
                            .with_scale(Vec3::splat(1.10)),
                    ));
                    if i == 0 {
                        for size in [vec3(1.4, 0.36, 0.076), vec3(0.36, 1.4, 0.082)] {
                            icon.spawn((
                                Mesh3d(cube.clone()),
                                MeshMaterial3d(glow.clone()),
                                Transform::from_scale(size),
                            ));
                        }
                    } else {
                        icon.spawn((Mesh3d(bolt.clone()), MeshMaterial3d(glow.clone())));
                    }
                });
                root.spawn((
                    Element::Field(i),
                    Mesh3d(ring.clone()),
                    MeshMaterial3d(glow.clone()),
                    Transform::default(),
                ));
                for j in 0..STEPS {
                    root.spawn((
                        Element::Wire(i, j),
                        Mesh3d(cube.clone()),
                        MeshMaterial3d(glow.clone()),
                        Transform::default(),
                    ));
                }
                for offset in [0., 0.5] {
                    root.spawn((
                        Element::Packet(i, offset),
                        Mesh3d(spark.clone()),
                        MeshMaterial3d(glow.clone()),
                        Transform::default(),
                    ));
                }
            }
        });
}

fn wire(i: usize, center: Vec3, t: f32, u: f32) -> Vec3 {
    let start = PADS[i] + Vec3::Y * 3.74;
    let side = 2. * i as f32 - 1.;
    let end = center + vec3(1.22 * side, 0.92, 0.);
    let arc = (PI * u).sin();
    start.lerp(end, u)
        + vec3(
            0.,
            arc * (1.43 + 0.22 * (t * 3. + u * TAU).cos()),
            arc * 0.37 * (u * TAU - t * 2.).sin(),
        )
}

pub fn animate(
    g: Res<Game>,
    mut root: Single<&mut Visibility, With<Relays>>,
    enemies: Query<(&Enemy, &Transform), Without<Element>>,
    mut nodes: Query<(&Element, &mut Transform)>,
) {
    let Some((_, boss)) = enemies
        .iter()
        .find(|(enemy, _)| g.shield && enemy.kind == Kind::Warden)
    else {
        **root = Visibility::Hidden;
        return;
    };
    **root = Visibility::Visible;
    let t = g.ambient_time;
    let center = boss.translation;
    for (element, mut pose) in &mut nodes {
        match *element {
            Element::Dial(i) => pose.rotation = Quat::from_rotation_y(t * (2. * i as f32 - 1.)),
            Element::Glyph(i) => {
                pose.translation = PADS[i] + Vec3::Y * (2.21 + 0.145 * (t * 2.75).sin());
                let d = g.pos - PADS[i];
                pose.rotation = Quat::from_rotation_y(d.x.atan2(d.z));
            }
            Element::Beam(i) => {
                let h = 4.58 + 0.58 * (t * 3.77).sin();
                pose.translation = PADS[i] + Vec3::Y * (0.5 * h);
                pose.scale = vec3(1.17, h, 1.17);
            }
            Element::Pulse(i) => {
                let u = (t * 0.7).fract();
                pose.translation = PADS[i] + Vec3::Y * (0.12 + u * 3.63);
                pose.scale = Vec3::splat(1.15 * (1. - u.powi(5)));
            }
            Element::Field(i) => {
                let a = t * 1.48 + i as f32 * PI;
                pose.translation = center;
                pose.scale = Vec3::splat(2.68);
                pose.rotation = Quat::from_euler(EulerRot::YXZ, a, 0.7 + 0.08 * a.sin(), 0.);
            }
            Element::Wire(i, j) => {
                let path = |k| wire(i, center, t, k as f32 / STEPS as f32);
                let (a, b) = (path(j), path(j + 1));
                pose.translation = (a + b) * 0.5;
                pose.rotation = Quat::from_rotation_arc(Vec3::Z, (b - a).normalize_or(Vec3::Z));
                pose.scale = vec3(0.032, 0.032, a.distance(b) + 0.015);
            }
            Element::Packet(i, offset) => {
                pose.translation = wire(i, center, t, (t * 0.52 + offset).fract())
            }
        }
    }
}

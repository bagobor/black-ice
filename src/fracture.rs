//! Split the triangles of the defeated model into rigid pieces. Keep each
//! material separate so eyes, armor and cables retain their original finish.
use super::*;
use bevy::mesh::PrimitiveTopology;
use std::collections::{BTreeMap, HashMap};

#[derive(Component)]
pub struct Remains;

#[derive(Component)]
pub struct Falling {
    pub kind: Kind,
    pose: Transform,
    push: Vec3,
    age: f32,
}
impl Falling {
    pub fn new(kind: Kind, pose: Transform, push: Vec3) -> Self {
        Self {
            kind,
            pose,
            push,
            age: 0.,
        }
    }
}

pub(super) struct Piece {
    center: Vec3,
    mesh: Handle<Mesh>,
}
type Pieces = HashMap<AssetId<Mesh>, Vec<Piece>>;

fn split(source: &Mesh, step: f32) -> Vec<(Vec3, Mesh)> {
    let Some(vertices) = source
        .attribute(Mesh::ATTRIBUTE_POSITION)
        .and_then(|v| v.as_float3())
    else {
        return vec![];
    };
    let order: Vec<_> = match source.indices() {
        Some(list) => list.iter().collect(),
        None => (0..vertices.len()).collect(),
    };
    let mut groups = BTreeMap::<[i32; 3], Vec<Vec3>>::new();
    for tri in order.as_chunks::<3>().0 {
        let points = tri.map(|i| Vec3::from(vertices[i]));
        let center = (points[0] + points[1] + points[2]) / 3.;
        // A skewed lattice avoids rows of square, axis-aligned cuts.
        let cell = vec3(
            center.x + 0.32 * center.y,
            center.y - 0.25 * center.z,
            center.z + 0.21 * center.x,
        );
        groups
            .entry((cell / step).round().as_ivec3().to_array())
            .or_default()
            .extend(points);
    }
    groups
        .into_values()
        .map(|points| {
            let center = points.iter().copied().sum::<Vec3>() / points.len() as f32;
            let positions: Vec<[f32; 3]> = points
                .into_iter()
                .map(|p| (p - center).to_array())
                .collect();
            let mut mesh = Mesh::new(PrimitiveTopology::TriangleList, default())
                .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, positions);
            mesh.compute_flat_normals();
            (center, mesh)
        })
        .collect()
}

#[derive(Component)]
pub struct Shard {
    age: f32,
    life: f32,
    delay: f32,
    pose: Transform,
    velocity: Vec3,
    spin: Vec3,
    glow: Handle<StandardMaterial>,
}

fn jitter(i: f32) -> f32 {
    (i * 47.317 + 1.42).sin() * 0.5 + 0.5
}

#[allow(clippy::too_many_arguments)]
pub fn break_apart(
    mut c: Commands,
    g: Res<Game>,
    time: Res<Time>,
    fx: Res<Fx>,
    mut bodies: Query<(Entity, &mut Falling, &mut Transform)>,
    children: Query<&Children>,
    surfaces: Query<(&Mesh3d, &MeshMaterial3d<StandardMaterial>, &GlobalTransform)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut pieces: Local<Pieces>,
) {
    if !g.running() {
        return;
    }
    for (root, mut body, mut t) in &mut bodies {
        body.age += time.delta_secs().min(0.05);
        let boss = body.kind == Kind::Warden;
        let duration = if boss { 0.29 } else { 0.125 };
        let u = (body.age / duration).min(1.);
        let response = u * (2. - u);
        t.translation = body.pose.translation
            + body.push * response * if boss { 0.9 } else { 0.42 }
            - Vec3::Y * (0.18 * u * u);
        t.rotation =
            body.pose.rotation * Quat::from_euler(EulerRot::XYZ, -0.34 * response, 0., 0.22 * u);
        if u < 1. {
            continue;
        }
        let tint = match body.kind {
            Kind::Oracle => &fx.violet,
            Kind::Hound => &fx.amber,
            _ => &fx.hot,
        };
        let mut count = 0;
        for child in children.iter_descendants(root) {
            let Ok((mesh, material, global)) = surfaces.get(child) else {
                continue;
            };
            let parts = pieces.entry(mesh.0.id()).or_insert_with(|| {
                let Some(source) = meshes.get(&mesh.0) else {
                    return vec![];
                };
                split(source, if boss { 0.65 } else { 0.43 })
                    .into_iter()
                    .map(|(center, m)| Piece {
                        center,
                        mesh: meshes.add(m),
                    })
                    .collect()
            });
            for part in parts.iter() {
                let pose = global
                    .compute_transform()
                    .with_translation(global.transform_point(part.center));
                let offset = pose.translation - t.translation;
                let f = count as f32 + body.pose.translation.x * 3.4;
                let scatter = vec3(jitter(f) - 0.5, jitter(f + 4.), jitter(f + 2.) - 0.5);
                let outward = (offset + scatter * 0.46).normalize_or_zero();
                let velocity =
                    body.push * 1.6 + outward * (1.7 + 2.95 * jitter(f + 5.)) + scatter * 1.65;
                let delay = (0.055 + 0.14 * jitter(f + 3.) - 0.048 * offset.y).max(0.);
                let life = if boss { 1.02 } else { 0.54 } + 0.38 * jitter(f + 6.);
                c.spawn((
                    Remains,
                    Shard {
                        pose,
                        delay,
                        age: 0.,
                        life,
                        velocity,
                        spin: vec3(f.sin(), (f * 2.6).cos(), (f + 0.3).cos()) * 6.,
                        glow: if count % 6 == 0 {
                            fx.white.clone()
                        } else {
                            tint.clone()
                        },
                    },
                    Mesh3d(part.mesh.clone()),
                    material.clone(),
                    pose,
                ));
                count += 1;
            }
        }
        // A point-blank kill may precede asynchronous scene instantiation.
        if count > 0 || body.age > duration + 0.35 {
            c.entity(root).despawn();
        }
    }
}

pub fn scatter(
    mut c: Commands,
    g: Res<Game>,
    time: Res<Time>,
    mut shards: Query<(
        Entity,
        &mut Shard,
        &mut Transform,
        &mut MeshMaterial3d<StandardMaterial>,
    )>,
) {
    if !g.running() {
        return;
    }
    let dt = time.delta_secs().min(0.05);
    for (e, mut shard, mut t, mut material) in &mut shards {
        shard.age += dt;
        let s = shard.age - shard.delay;
        if s <= 0. {
            continue;
        }
        let u = s / shard.life;
        if u >= 1. {
            c.entity(e).despawn();
            continue;
        }
        let flight = s * (1. - 0.39 * u);
        t.translation = shard.pose.translation + shard.velocity * flight - Vec3::Y * 3.9 * s * s;
        if t.translation.y < 0.045 {
            t.translation.y = 0.045 + 0.23 * (t.translation.y - 0.045).abs() * (1. - u);
        }
        t.rotation = Quat::from_scaled_axis(shard.spin * flight) * shard.pose.rotation;
        let burn = ((u - 0.32) / 0.68).clamp(0., 1.);
        t.scale = shard.pose.scale * (1. - burn * burn * (3. - 2. * burn));
        if u >= 0.55 && material.0 != shard.glow {
            material.0 = shard.glow.clone();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn fracture_preserves_each_triangle_and_recenters_shards() {
        let source = Mesh::from(Cuboid::default());
        let pieces = split(&source, 0.43);
        assert!(pieces.len() > 1);
        assert_eq!(
            pieces
                .iter()
                .map(|(_, m)| m.count_vertices())
                .sum::<usize>(),
            source.indices().unwrap().len()
        );
        for (center, m) in pieces {
            for v in m
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .unwrap()
                .as_float3()
                .unwrap()
            {
                assert!(((Vec3::from(*v) + center).abs() - Vec3::splat(0.5)).length() < 1e-5);
            }
        }
    }
}

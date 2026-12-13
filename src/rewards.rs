//! Gold rooftop caches persist across retries. Loose charge expires in combat time.
use super::*;
use std::f32::consts::{FRAC_PI_2, FRAC_PI_4};

#[derive(Component)]
pub struct DropCharge;

#[derive(Component)]
pub enum Pickup {
    Cache(u8),
    Loose(f32),
}

pub fn setup(
    mut c: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    let gold = mats.add(StandardMaterial {
        base_color: Color::srgb(0.8, 0.32, 0.02),
        emissive: LinearRgba::rgb(6.2, 2.18, 0.065),
        ..default()
    });
    let core = meshes.add(Sphere::new(1.).mesh().ico(0).unwrap());
    let frame = meshes.add(Cuboid::default());
    let halo = meshes.add(Torus::new(0.61, 0.635));
    for (x, bit) in [(-28., 1), (28., 2)] {
        c.spawn((
            Pickup::Cache(bit),
            Transform::from_xyz(x, 1.3, 52.),
            Visibility::default(),
        ))
        .with_children(|b| {
            b.spawn((
                Mesh3d(core.clone()),
                MeshMaterial3d(gold.clone()),
                Transform::from_scale(vec3(0.24, 0.55, 0.24)),
            ));
            b.spawn((Mesh3d(halo.clone()), MeshMaterial3d(gold.clone())));
            for i in 0..4 {
                let r = Quat::from_rotation_y(i as f32 * FRAC_PI_2);
                for up in [-1., 1.] {
                    b.spawn((
                        Mesh3d(frame.clone()),
                        MeshMaterial3d(gold.clone()),
                        Transform::from_translation(r * vec3(0.32, 0.37 * up, 0.))
                            .with_rotation(r * Quat::from_rotation_z(up * 0.61))
                            .with_scale(vec3(0.034, 0.69, 0.034)),
                    ));
                }
            }
        });
    }
}

pub fn drop_charge(c: &mut Commands, p: Vec3) {
    let cell = level::cell(p);
    if !level::tile(cell.x, cell.y) {
        return;
    }
    let center = level::world(cell);
    let inside = center + (p - center).clamp(Vec3::splat(-1.42), Vec3::splat(1.42));
    c.spawn((
        DropCharge,
        Pickup::Loose(8.),
        Transform::from_translation(inside.with_y(0.79)),
        Visibility::default(),
    ));
}

fn collect(g: &mut Game, item: &Pickup) {
    g.dash = 0.;
    match item {
        Pickup::Loose(_) => {
            g.hp = (g.hp + 12).min(100);
            g.arc = (g.arc + 1).min(3);
            if g.notice_time <= 0. {
                g.notify("CHARGE   /   Dash ready", 0.85);
            }
        }
        Pickup::Cache(bit) => {
            g.caches |= *bit;
            g.hp = (g.hp + 35).min(100);
            g.arc = 3;
            g.boost = 10.;
            g.notify("GOLD CHARGE   /   Full Arc and 10s damage boost", 2.5);
        }
    }
}

pub fn update(
    mut c: Commands,
    mut g: ResMut<Game>,
    time: Res<Time>,
    a: Res<AssetServer>,
    fx: Res<Fx>,
    mut items: Query<(Entity, &mut Pickup, &mut Transform, &mut Visibility)>,
) {
    let dt = if g.running() {
        time.delta_secs().min(0.05)
    } else {
        0.
    };
    g.boost = (g.boost - dt).max(0.);
    let t = g.ambient_time;
    let mut collected = false;
    for (e, mut item, mut pose, mut visibility) in &mut items {
        let fresh = item.is_added();
        match &mut *item {
            Pickup::Cache(bit) => {
                if g.caches & *bit != 0 {
                    *visibility = Visibility::Hidden;
                    continue;
                }
                *visibility = Visibility::Visible;
                pose.translation.y = 1.3 + 0.13 * (t * 2.7).sin();
                pose.rotation = Quat::from_rotation_y(1.4 * t);
            }
            Pickup::Loose(left) => {
                if fresh {
                    c.entity(e).with_children(|b| {
                        for rotation in [Quat::IDENTITY, Quat::from_rotation_y(FRAC_PI_2)] {
                            b.spawn((
                                Mesh3d(fx.ring.clone()),
                                MeshMaterial3d(fx.cold.clone()),
                                Transform::from_rotation(
                                    rotation * Quat::from_rotation_x(FRAC_PI_2),
                                )
                                .with_scale(Vec3::splat(0.34)),
                            ));
                        }
                        for size in [
                            vec3(0.46, 0.11, 0.11),
                            vec3(0.11, 0.46, 0.11),
                            vec3(0.11, 0.11, 0.46),
                        ] {
                            b.spawn((
                                Mesh3d(fx.cube.clone()),
                                MeshMaterial3d(fx.cold.clone()),
                                Transform::from_scale(size),
                            ));
                        }
                    });
                }
                *left -= dt;
                if *left <= 0. {
                    c.entity(e).despawn();
                    continue;
                }
                pose.translation.y =
                    district::height(pose.translation) + 0.79 + 0.1 * (t * 4.8).sin();
                pose.rotation = Quat::from_rotation_y(t * 2. + FRAC_PI_4);
                pose.scale = Vec3::splat((*left / 0.85).min(1.));
            }
        }
        if dt > 0.
            && pose.translation.xz().distance_squared(g.pos.xz()) < 1.9 * 1.9
            && level::visible(g.pos, pose.translation, g.access())
        {
            collect(&mut g, &item);
            collected = true;
            if matches!(*item, Pickup::Cache(_)) {
                *visibility = Visibility::Hidden;
            } else {
                c.entity(e).despawn();
            }
        }
    }
    if collected {
        sound(&mut c, &a, "terminal.ogg");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn charge_resets_dash_and_caps_resources() {
        let mut g = Game {
            dash: 1.,
            dash_left: 0.12,
            hp: 76,
            arc: 2,
            ..default()
        };
        collect(&mut g, &Pickup::Loose(5.));
        assert_eq!(g.dash_left, 0.12);
        assert_eq!((g.hp, g.arc, g.dash), (88, 3, 0.));
        collect(&mut g, &Pickup::Cache(2));
        assert_eq!((g.hp, g.arc, g.boost, g.caches), (100, 3, 10., 2));
    }
}

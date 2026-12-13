//! Progress lives in the run state. The same intact bit controls rendering,
//! player collision, sight and projectile hits.
use super::*;
#[derive(Clone, Copy)]
pub struct Object {
    pub base: Vec3,
    pub flux: bool,
}
impl Object {
    pub fn reaches(self, point: Vec3, range: f32, doors: level::Doors) -> bool {
        self.flux
            && self.center().distance(point) < range
            && level::visible(self.center(), point, doors.bare())
    }
    fn half(self) -> Vec3 {
        if self.flux {
            vec3(0.59, 0.95, 0.55)
        } else {
            vec3(0.74, 0.725, 0.74)
        }
    }
    pub fn center(self) -> Vec3 {
        self.base + Vec3::Y * self.half().y
    }
    fn bounds(self, p: Vec3, r: f32) -> bool {
        let d = (self.center() - p).abs();
        let h = self.half();
        d.x < h.x + r
            && d.z < h.z + r
            && if r == 0. {
                d.y <= h.y
            } else {
                p.y < self.base.y + 4.
            }
    }
}
const fn cache(x: f32, z: f32) -> Object {
    Object {
        base: vec3(x, 0., z),
        flux: false,
    }
}
const fn pod(x: f32, z: f32) -> Object {
    Object {
        base: vec3(x, 0., z),
        flux: true,
    }
}
const CORE: [Object; 26] = [
    cache(-2., 58.),
    cache(2.02, 62.04),
    pod(5.92, 34.),
    pod(5.92, 37.9),
    cache(-6., 41.75),
    pod(-6., 30.1),
    cache(-1.95, 42.1),
    cache(-41.95, 38.),
    pod(-42., 33.92),
    pod(-42., 30.23),
    cache(38., 26.),
    pod(38., 42.),
    pod(38., 45.9),
    cache(-9.96, 6.15),
    pod(-6.1, -5.9),
    pod(6.1, -6.),
    cache(10.05, 5.86),
    cache(202., 9.9),
    pod(202., -2.),
    pod(202., 2.),
    cache(190., -9.92),
    cache(194., -33.9),
    cache(210., -45.94),
    pod(205.8, -74.),
    pod(202., -74.),
    cache(193.9, -86.),
];

// Select clear four-tile corners on the authored floor, never a stair
// or the center of a route. The choices are deterministic per district.
pub static MAP: std::sync::LazyLock<[Object; 89]> = std::sync::LazyLock::new(|| {
    let mut items = [cache(0., 0.); 89];
    items[..26].copy_from_slice(&CORE);
    for id in 0..21 {
        let mut spots = vec![];
        for z in -7..=6 {
            for x in -6..=5 {
                let cell = ivec2(x, z);
                let tiles = [cell, cell + IVec2::X, cell + IVec2::Y, cell + IVec2::ONE];
                if !tiles.iter().all(|v| district::glyph(id, *v) == b'.') {
                    continue;
                }
                let mut p = district::origin(id) + vec3(4. * x as f32 + 2., 0., 4. * z as f32 + 2.);
                p.y = district::height(p);
                if [Vec3::X, Vec3::NEG_X, Vec3::Z, Vec3::NEG_Z]
                    .iter()
                    .all(|d| (district::height(p + *d) - p.y).abs() < 0.01)
                {
                    spots.push(p);
                }
            }
        }
        let goal = district::target(id);
        spots.sort_by(|a, b| {
            a.distance_squared(goal)
                .total_cmp(&b.distance_squared(goal))
        });
        assert!(
            spots.len() >= 3,
            "no supply positions in {}",
            district::NAMES[id]
        );
        let len = spots.len();
        for (i, spot) in [len * 2 / 3, 0, len / 3].into_iter().enumerate() {
            items[26 + id * 3 + i] = Object {
                base: spots[spot],
                flux: i != 0,
            };
        }
    }
    items
});

#[derive(Clone, Copy)]
pub struct Field {
    pub intact: u128,
    hp: [u8; 89],
    pub pending: u128,
}
impl Default for Field {
    fn default() -> Self {
        Self {
            intact: (1 << MAP.len()) - 1,
            hp: MAP.map(|o| if o.flux { 3 } else { 4 }),
            pending: 0,
        }
    }
}
pub fn overlap(p: Vec3, r: f32, mut mask: u128) -> Option<usize> {
    if mask == 0 {
        return None;
    }
    // Every district owns three props.
    mask &= if let Some(id) = district::region(level::cell(p)) {
        7u128 << (26 + id * 3)
    } else {
        (1 << 26) - 1
    };
    while mask != 0 {
        let i = mask.trailing_zeros() as usize;
        if MAP[i].bounds(p, r) {
            return Some(i);
        }
        mask &= mask - 1;
    }
    None
}

pub fn trace(g: &Game, origin: Vec3, dir: Vec3, reach: f32) -> Option<(usize, f32)> {
    let d = level::trace(origin, dir, reach, g.access());
    if d >= reach {
        return None;
    }
    overlap(origin + dir * (d + 0.052), 0., g.field.intact).map(|i| (i, d))
}
impl Field {
    pub fn hit(&mut self, i: usize, amount: u8) {
        if self.intact & (1 << i) != 0 {
            self.hp[i] = self.hp[i].saturating_sub(amount);
            if self.hp[i] == 0 {
                self.pending |= 1 << i;
            }
        }
    }
    pub fn resolve(&mut self, doors: level::Doors) -> Vec<Object> {
        let mut broken = Vec::new();
        while self.pending != 0 {
            let i = self.pending.trailing_zeros() as usize;
            self.pending &= self.pending - 1;
            if self.intact & (1 << i) == 0 {
                continue;
            }
            self.intact &= !(1 << i);
            let item = MAP[i];
            broken.push(item);
            if item.flux {
                for (j, other) in MAP.iter().enumerate() {
                    if self.intact & (1 << j) != 0 && item.reaches(other.center(), 4.7, doors) {
                        self.hit(j, 10);
                    }
                }
            }
        }
        broken
    }
}

#[derive(Component)]
pub struct Container(usize);
pub fn setup(mut c: Commands, a: Res<AssetServer>) {
    for (i, item) in MAP.iter().enumerate() {
        let file = if item.flux { "flux.glb" } else { "cargo.glb" };
        c.spawn((
            Container(i),
            model(&a, file),
            Transform::from_translation(item.base),
            Visibility::default(),
        ));
    }
}
pub fn animate(g: Res<Game>, mut q: Query<(&Container, &mut Visibility, &mut Transform)>) {
    for (item, mut v, mut t) in &mut q {
        let index = item.0;
        *v = if g.field.intact & (1 << index) == 0 {
            Visibility::Hidden
        } else {
            Visibility::Visible
        };
        let damaged = g.field.hp[index] <= 2;
        t.rotation = Quat::from_rotation_y(if damaged {
            (g.ambient_time * 28.).sin() * 0.044
        } else {
            0.
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn energy_blast_cannot_cross_a_sealed_gate() {
        let f = pod(0., 18.);
        let player = vec3(0., 1.75, 14.);
        assert!(!f.reaches(player, 4.95, level::Doors::empty(level::Passage::Locked)));
        assert!(f.reaches(player, 4.95, level::Doors::empty(level::Passage::Open)));
        assert!(!cache(0., 18.).reaches(player, 4.95, level::Doors::empty(level::Passage::Open)));
    }
    #[test]
    fn loaded_models_have_valid_floor_and_no_overlap() {
        for (i, prop) in MAP.iter().enumerate() {
            assert!(
                level::fits(prop.base, 0.74, level::Doors::empty(level::Passage::Open)),
                "{i} {:?}",
                prop.base
            );
            assert_eq!(overlap(prop.center(), 0., Field::default().intact), Some(i));
        }
    }
    #[test]
    fn every_navigable_lane_keeps_a_clear_centerline() {
        let mut g = Game::default();
        g.ops.power = true;
        g.signals = 7;
        for (i, item) in MAP.iter().enumerate() {
            let cell = level::cell(item.base);
            for next in level::STEPS {
                let a = cell + next;
                if !level::tile(a.x, a.y) {
                    continue;
                }
                assert!(
                    level::corridor(level::world(cell), level::world(a), 0.88, g.access()),
                    "blocked near {i}, {cell:?} to {a:?}"
                );
            }
        }
    }
    #[test]
    fn nearby_flux_chains_once_and_removes_collision() {
        let mut g = Game::default();
        let p = MAP[2].center();
        let start = p + Vec3::Z * 2.;
        assert_eq!(trace(&g, start, Vec3::NEG_Z, 5.).unwrap().0, 2);
        assert!(!level::fits(p, 0.6, g.access()));
        g.field.hit(2, 2);
        assert!(g.field.resolve(g.access()).is_empty());
        g.field.hit(2, 2);
        assert_eq!(g.field.resolve(g.access()).len(), 2);
        assert!(level::fits(p, 0.6, g.access()));
        g.field.hit(3, 10);
        assert!(g.field.resolve(g.access()).is_empty());
    }
}

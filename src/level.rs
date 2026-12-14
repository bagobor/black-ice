//! The floor plan drives rendering, collision, line of sight, pursuit and the chart.
use super::*;
use std::collections::{HashMap, VecDeque};

pub const START: Vec3 = vec3(0., 1.75, 60.);
pub const NODES: [Vec3; 4] = [
    vec3(-40., 1.7, 32.),
    vec3(40., 1.7, 32.),
    vec3(-16., 1.7, 60.),
    vec3(0., 1.7, -11.),
];
pub const GATE: f32 = 16.;
// The Warden wakes at z < 12. Leave a short approach after the gate opens.
pub const CAUSEWAY: Vec3 = vec3(0., 1.75, 20.);
pub const POD_CHECKPOINT: Vec3 = vec3(0., 1.75, 8.);
pub const STEPS: [IVec2; 4] = [IVec2::NEG_Y, IVec2::X, IVec2::Y, IVec2::NEG_X];

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Passage {
    Locked,
    Garden,
    Open,
}
#[derive(Clone, Copy)]
pub struct Doors {
    pub path: Passage,
    pub power: bool,
    pub intact: u128,
    pub lift: f32,
}
impl Doors {
    #[cfg(test)]
    pub fn empty(path: Passage) -> Self {
        Self {
            path,
            power: true,
            intact: 0,
            lift: 0.,
        }
    }
    pub fn bare(self) -> Self {
        Self { intact: 0, ..self }
    }

    fn blocked(self, p: Vec3, r: f32) -> bool {
        if !self.power && (p.z - 50.).abs() < r + 0.16 && p.x.abs() < 2.1 + r {
            return true;
        }
        if self.path == Passage::Open {
            return false;
        }
        if p.x > 100. {
            return (p.x - 200.).abs() < 2.5
                && ((self.path == Passage::Locked && (p.z + 14.).abs() < r + 0.23)
                    || (p.z + 54.).abs() < r + 0.23);
        }
        (p.z - GATE).abs() < r + 0.23 && p.x.abs() < 2.5
    }
}
pub fn tile(x: i32, z: i32) -> bool {
    home(x, z) || district::index(ivec2(x, z)).is_some()
}
pub fn home(x: i32, z: i32) -> bool {
    if x > 25 {
        let i = (x - 50).abs();
        return match z {
            -3..=3 => i <= 3 && !(i == 2 && z.abs() == 1),
            -6..=-4 | -16..=-14 => i == 0,
            -13..=-7 => i <= 4 && !(i == 4 && (z + 10).abs() == 3 || i == 0 && z == -10),
            -23..=-17 => i <= 3 && !(i == 3 && (z + 20).abs() == 3 || i == 2 && z == -20),
            _ => false,
        };
    }
    matches!(
        (x, z),
        // Core and bridge
        (-3..=3,-3..=3)|(0,4..=6)|
        // Intake, vent and morgue
        (-1..=1,13..=16)|(0,12)|(-4..=-2,14)|(-4,15..=16)|
        // Open plaza and three suspension bridges
        (-2..=2,7..=11)|(-7..=7,9)|
        // Lower loops via the two rooftop overlooks
        (-8..=-6,12..=14)|(6..=8,12..=14)|(-5..=-2,12)|(2..=5,12)|(6,10..=11)|
        // Archive with two routes around the stacks
        (-11..=-8,6..=10)|(-10..=-6,11)|(-6,10)|(-7..=-1,6)|
        // Choir and confession booths
        (8..=11,7..=10)|(6..=10,6)|(6,7..=8)|(4..=6,5)|(4,6..=9)|
        (3..=4,11)|(4,10)|(9..=10,11..=12)
    ) && !matches!((x, z), (-9, 7) | (-9, 9) | (9, 8) | (10, 9))
}
pub fn exterior(v: IVec2) -> bool {
    if let Some(id) = district::index(v) {
        return !district::enclosed(id) || district::entry(v);
    }
    if v.x > 25 {
        return v.y <= -14;
    }
    let x = v.x.abs();
    matches!(
        (x, v.y),
        (0, 4..=6) | (0..=2, 7..=11) | (3..=7, 9) | (6, 10..=11) | (2..=8, 12) | (6..=8, 13..=14)
    )
}
pub fn bridge(v: IVec2) -> bool {
    matches!(
        (v.x.abs(), v.y),
        (0, 4..=6) | (3..=7, 9) | (3..=5, 12) | (6, 10..=11)
    )
}
pub fn cell(p: Vec3) -> IVec2 {
    (p.xz() / 4.).round().as_ivec2()
}
pub fn world(v: IVec2) -> Vec3 {
    let p = vec3(v.x as f32 * 4., 1.75, v.y as f32 * 4.);
    p + Vec3::Y * district::height(p)
}
pub fn zone(p: Vec3) -> &'static str {
    let v = cell(p);
    if let Some(id) = district::index(v) {
        return district::NAMES[id];
    }
    if v.x > 25 {
        return match v.y {
            -3..=3 => "LAST PLATFORM",
            -6..=-4 => "SERVICE TUNNEL",
            -13..=-7 => "GLASS GARDEN",
            -16..=-14 => "BELL WALK",
            _ => "THE BELFRY",
        };
    }
    match (v.x, v.y) {
        (_, -3..=3) => "NULL CORE",
        (-8..=-6, 12..=14) => "WEST LOOKOUT",
        (6..=8, 12..=14) => "EAST LOOKOUT",
        (-7..=-3, 9) => "AMBER SPAN",
        (3..=7, 9) => "VIOLET SPAN",
        (_, 12) if v.x.abs() >= 2 && v.x.abs() <= 5 => "SKYWALK",
        (-12..=-6, _) => "ARCHIVE",
        (6..=12, _) => "CHOIR",
        (-4..=-2, 14..=16) => "COLD STORAGE",
        (_, 13..=16) => "INTAKE",
        (0, 4..=6) => "CAUSEWAY",
        _ => "NAVE",
    }
}
pub fn fits(p: Vec3, r: f32, open: Doors) -> bool {
    if open.blocked(p, r) || objects::overlap(p, r, open.intact).is_some() {
        return false;
    }
    [-r, r].iter().all(|&dx| {
        [-r, r].iter().all(|&dz| {
            let v = cell(p + vec3(dx, 0., dz));
            tile(v.x, v.y)
        })
    })
}
pub fn slide(mut p: Vec3, delta: Vec3, r: f32, open: Doors) -> Vec3 {
    let steps = (delta.xz().length() / 0.24).ceil().max(1.) as usize;
    let d = delta / steps as f32;
    for _ in 0..steps {
        if fits(p + Vec3::X * d.x, r, open) {
            p.x += d.x;
        }
        if fits(p + Vec3::Z * d.z, r, open) {
            p.z += d.z;
        }
    }
    p.y += delta.y;
    p
}
// Rails restrain movement, but projectiles can cross the void above them.
pub fn shot_clear(p: Vec3, open: Doors) -> bool {
    let v = cell(p);
    if p.y < 0.
        || open.blocked(p, 0.)
        || ops::blocks_ray(p, open.lift)
        || objects::overlap(p, 0., open.intact).is_some()
    {
        return false;
    }
    if tile(v.x, v.y) {
        return p.y <= roof(v);
    }
    if let Some(id) = district::region(v) {
        if district::custom(id) {
            return match id {
                12 => p.y > 5.,
                13 => p.y > 2. && (v - district::center(id)).x.abs() > 2,
                _ => false,
            };
        }
        let rel = v - district::center(id);
        let seed = (rel.x * 43 + rel.y * 7 + id as i32 * 37).unsigned_abs();
        let tower =
            seed.is_multiple_of(6) && rel.x.abs() > 3 && rel.x.abs() <= 6 && rel.y.abs() <= 7;
        return !tower && !district::enclosed(id) && p.y > district::height(p) + 0.94;
    }
    p.y > 0.93
        && matches!(
            (v.x.abs(), v.y),
            (3..=7, 7..=11) | (1..=7, 5..=6) | (2..=8, 12..=15)
        )
}
pub fn corridor(p: Vec3, q: Vec3, radius: f32, open: Doors) -> bool {
    let count = (p.distance(q) / 0.4).ceil().max(1.) as usize;
    (1..count).all(|i| fits(p.lerp(q, i as f32 / count as f32), radius, open))
}
pub fn trace(p: Vec3, d: Vec3, limit: f32, open: Doors) -> f32 {
    let mut prev = cell(p);
    let mut t = 0.;
    loop {
        let q = p + d * t;
        let next = cell(q);
        if prev != next && tile(prev.x, prev.y) != tile(next.x, next.y) {
            let bank = if tile(next.x, next.y) { next } else { prev };
            if !exterior(bank) || q.y <= 0.93 {
                return (t - 0.05).max(0.);
            }
        }
        if !shot_clear(q, open) {
            return (t - 0.05).max(0.);
        }
        if t >= limit {
            return limit;
        }
        prev = next;
        t = (t + 0.10).min(limit);
    }
}
pub fn visible(p: Vec3, q: Vec3, open: Doors) -> bool {
    let d = q - p;
    trace(p, d.normalize_or_zero(), d.length(), open) >= d.length()
}
pub fn roof(v: IVec2) -> f32 {
    if let Some(id) = district::index(v) {
        return if district::entry(v) {
            60.
        } else {
            district::ceiling(id, v)
        };
    }
    if v.x > 25 {
        return match v.y {
            -3..=3 => 11.,
            -6..=-4 => 5.6,
            -13..=-7 => 16.,
            _ => 60.,
        };
    }
    if v.y < 4 || exterior(v) {
        60.
    } else if v.x.abs() >= 8 || (v.x.abs() <= 2 && (8..=10).contains(&v.y)) {
        10.
    } else if v.y >= 13 && v.x.abs() <= 1 {
        7.5
    } else {
        5.6
    }
}
fn connected(a: IVec2, b: IVec2, open: Doors) -> bool {
    tile(b.x, b.y)
        && !open.blocked((world(a) + world(b)) * 0.5, 0.)
        && !(open.path != Passage::Open
            && a.x == 0
            && b.x == 0
            && a.y.min(b.y) == 3
            && a.y.max(b.y) == 4)
}
/// Each cell points one step closer to the destination.
pub fn routes(to: IVec2, open: Doors) -> HashMap<IVec2, IVec2> {
    let mut queue = VecDeque::from([to]);
    let mut path = HashMap::from([(to, to)]);
    while let Some(here) = queue.pop_front() {
        // The pump can be approached for service but cannot be a through route.
        if here == cell(ops::PUMP) && here != to {
            continue;
        }
        for dir in STEPS {
            let next = here + dir;
            if connected(here, next, open) && !path.contains_key(&next) {
                path.insert(next, here);
                queue.push_back(next);
            }
        }
    }
    path
}

#[cfg(test)]
mod tests {
    use super::*;
    use Passage::{Locked, Open};
    #[test]
    fn both_wings_and_secret_reachable_before_boss() {
        let path = routes(cell(START), Doors::empty(Locked));
        for node in &NODES[..3] {
            assert!(path.contains_key(&cell(*node)));
        }
        assert!(!path.contains_key(&cell(NODES[3])));
        let all = routes(cell(START), Doors::empty(Open));
        for x in -12..=12 {
            for z in -3..=16 {
                if tile(x, z) {
                    assert!(all.contains_key(&ivec2(x, z)), "{x} {z}");
                }
            }
        }
    }
    #[test]
    fn gate_blocks_dash_and_shots_until_unsealed() {
        let p = vec3(0., 1.75, 19.);
        for open in [Locked, Open] {
            assert_eq!(
                slide(p, Vec3::NEG_Z * 6., 0.6, Doors::empty(open)).z < 16.,
                open == Open
            );
            assert_eq!(
                visible(p, p - 6. * Vec3::Z, Doors::empty(open)),
                open == Open
            );
        }
    }
    #[test]
    fn archive_column_stops_shots_and_diagonal_motion() {
        let p = vec3(-40., 1.75, 36.);
        assert!(!visible(p, p + 8. * Vec3::X, Doors::empty(Open)));
        let q = slide(p, vec3(3., 0., 1.), 0.65, Doors::empty(Open));
        assert!(q.x - p.x < 1.36 && q.z > 36.9);
    }

    #[test]
    fn bridge_guardrails_stop_dashes_but_allow_fire_across_open_air() {
        let p = vec3(-16., 1.75, 36.);
        let q = vec3(-16., 1.75, 48.);
        assert!(visible(p, q, Doors::empty(Locked)));
        assert!(!corridor(p, q, 0.87, Doors::empty(Locked)));
        assert!(slide(p, q - p, 0.63, Doors::empty(Locked)).z < 38.);
        assert!(!shot_clear(vec3(-16., 0.5, 39.), Doors::empty(Locked)));
        assert!(corridor(
            vec3(-28., 1.75, 36.),
            vec3(28., 1.75, 36.),
            0.87,
            Doors::empty(Locked)
        ));
    }
    #[test]
    fn indoor_walls_bound_the_open_air_on_both_sides() {
        let hall = vec3(-28., 1.75, 24.);
        let bridge = vec3(-28., 1.75, 36.);
        assert!(!visible(hall, bridge, Doors::empty(Open)));
        assert!(!visible(bridge, hall, Doors::empty(Open)));
        assert!(!visible(
            vec3(-28., 1.75, 25.97),
            vec3(-28., 1.75, 26.03),
            Doors::empty(Open)
        ));
    }
    #[test]
    fn both_scenic_paths_rejoin_main_deck() {
        for sign in [-1, 1] {
            let mut p = vec3(8. * sign as f32, 1.75, 40.);
            for (x, z) in [(2, 12), (7, 12), (7, 13), (6, 13), (6, 9), (0, 9)] {
                let q = world(ivec2(sign * x, z));
                p = slide(p, q - p, 0.64, Doors::empty(Locked));
                assert!(p.distance(q) < 0.01, "{p} to {q}");
            }
        }
    }

    #[test]
    fn routes_keep_the_pump_accessible_but_never_walk_through_it() {
        let gate = Doors::empty(Open);
        let pump = cell(ops::PUMP);
        let approach = pump + IVec2::X;
        assert_eq!(routes(pump, gate)[&approach], pump);
        let walk = routes(cell(journey::POINTS[1]), gate);
        assert_ne!(walk[&approach], pump);
    }

    #[test]
    fn two_doors_control_movement_and_sight_across_the_line() {
        for state in [Locked, Passage::Garden, Open] {
            let paths = routes(ivec2(50, 3), Doors::empty(state));
            for (z, passable) in [(-14., state != Locked), (-54., state == Open)] {
                let p = vec3(200., 1.75, z + 3.);
                assert_eq!(visible(p, p - 6. * Vec3::Z, Doors::empty(state)), passable);
                assert_eq!(
                    slide(p, Vec3::NEG_Z * 6., 0.63, Doors::empty(state)).z < z,
                    passable
                );
                assert_eq!(paths.contains_key(&cell(p - 6. * Vec3::Z)), passable);
            }
            if state == Open {
                for x in 46..=54 {
                    for z in -23..=3 {
                        if tile(x, z) {
                            assert!(paths.contains_key(&ivec2(x, z)));
                        }
                    }
                }
            }
        }
    }
}

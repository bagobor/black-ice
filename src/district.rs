//! Separate the authored central maps from their outlying districts. All
//! geometry, movement, pursuit and atlas rendering query this same tile set.
use super::*;

pub const PERIMETER: f32 = 5.8;
pub const NAMES: [&str; 21] = [
    "VESPER FOUNDRY",
    "SERVICE VEINS",
    "THE TENEMENTS",
    "CINDER VAULT",
    "DEAD SUN",
    "VOID CHAPEL",
    "OSSUARY",
    "COLD STORAGE II",
    "TIDAL DYNAMO",
    "COPPER CRYPT",
    "CROWN OF ASH",
    "BLACK MINT",
    "SPILLWAY",
    "THE NEEDLE",
    "RAIN ENGINE",
    "PUMP HOUSE",
    "QUIET ORCHARD",
    "DREAM WARD",
    "SIGNAL ARRAY",
    "NIGHT EXCHANGE",
    "BLUE HOUR",
];
pub const fn center(id: usize) -> IVec2 {
    let line = id >= 12;
    let i = if line { id - 12 } else { id };
    IVec2::new(
        (if line { 35 } else { -15 }) + 15 * (i % 3) as i32,
        (if line { 14 } else { 26 }) + 17 * (i / 3) as i32,
    )
}
pub fn target(id: usize) -> Vec3 {
    level::world(
        center(id)
            + match id {
                1 => service::GOAL,
                2 => housing::GOAL,
                12 => flood::GOAL,
                13 => tower::GOAL,
                _ => plans::GOALS[id],
            },
    )
}
pub fn bounds(line: bool) -> std::ops::Range<usize> {
    if line { 12..21 } else { 0..12 }
}
pub fn custom(id: usize) -> bool {
    matches!(id, 1 | 2 | 12 | 13)
}
pub fn enclosed(id: usize) -> bool {
    matches!(id, 1 | 3 | 5 | 7 | 9 | 11 | 15 | 17 | 19)
}
pub fn origin(id: usize) -> Vec3 {
    let v = center(id);
    vec3(v.x as f32 * 4., 0., v.y as f32 * 4.)
}
pub fn glyph(id: usize, p: IVec2) -> u8 {
    if p.x.abs() > 7 || p.y.abs() > 8 {
        return b'#';
    }
    let grid = match id {
        1 => &service::MAP,
        2 => &housing::MAP,
        12 => &flood::MAP,
        13 => &tower::MAP,
        _ => &plans::FLOORS[id],
    };
    grid[(p.y + 8) as usize].as_bytes()[(p.x + 7) as usize]
}
pub fn region(v: IVec2) -> Option<usize> {
    let (x, z, first) = if (28..=72).contains(&v.x) && (6..=56).contains(&v.y) {
        (v.x - 28, v.y - 6, 12)
    } else if (-22..=22).contains(&v.x) && (18..=85).contains(&v.y) {
        (v.x + 22, v.y - 18, 0)
    } else {
        return None;
    };
    Some(first + (x / 15 + z / 17 * 3) as usize)
}
pub fn entry(v: IVec2) -> bool {
    matches!((v.x, v.y), (-7 | 7, 15..=17) | (50, 4..=5))
}
pub fn index(v: IVec2) -> Option<usize> {
    if entry(v) {
        return Some(if v.x == 50 { 13 } else { 1 });
    }
    let id = region(v)?;
    (glyph(id, v - center(id)) != b'#').then_some(id)
}
pub fn height(p: Vec3) -> f32 {
    let v = level::cell(p);
    let Some(id) = region(v) else { return 0. };
    let local = p - origin(id);
    let x = local.x;
    let z = local.z;
    let edge = (26. - x.abs()).min(30. - z.abs());
    let run = match id {
        1 | 2 | 7 | 11 | 17 => return 0.,
        12 => return flood::height(local),
        13 => return tower::height(local),
        0 => x - 6.,
        3 => -z - 10.,
        4 => x.abs().max(z.abs()) - 7.,
        5 => z - 9.,
        6 => -x - 4.,
        8 => z.abs() - 5.,
        9 => x.min(z) - 2.,
        10 => -z - 5.,
        14 => x.abs() - 10.,
        15 => -x - 8.,
        16 => z - 7.,
        18 => x + z.min(0.) - 4.,
        19 => z.abs() - 12.,
        20 => -z - 6.,
        _ => 0.,
    };
    (run.min(edge) * 2.).ceil().clamp(0., 22.) * 0.16
}
pub fn ceiling(id: usize, cell: IVec2) -> f32 {
    let d = cell - center(id);
    match id {
        1 => service::CEILING,
        2 if housing::inside(d) => 4.7,
        2 => housing::CEILING,
        12 => flood::CEILING,
        13 => tower::CEILING,
        _ if !enclosed(id) => 60.,
        _ if d.abs().max_element() <= 2 => 13.5,
        3 | 7 | 15 => 8.8,
        11 | 17 => 5.6,
        9 => 11.,
        _ => 13.5,
    }
}
#[derive(Default, Clone, Copy)]
pub struct Network {
    pub active: u32,
    pub prepared: u32,
    pub drained: bool,
    pub holding: Option<usize>,
    pub progress: f32,
    pub vent_beat: u32,
    pub sync_beat: u32,
    pub last_floor: u8,
    pub goal: Option<usize>,
    pub seen: u32,
    pub last: Option<usize>,
}
impl Network {
    pub fn count(self, line: bool) -> u32 {
        (self.active & if line { 0x1ff000 } else { 0xfff }).count_ones()
    }
}
pub fn suggested(g: &Game) -> usize {
    let line = g.in_transit();
    let all = bounds(line);
    if let Some(id) = g.net.goal
        && all.contains(&id)
    {
        return id;
    }
    if let Some(id) = index(level::cell(g.pos))
        && g.net.active & (1 << id) == 0
    {
        return id;
    }
    all.clone()
        .filter(|&i| g.net.active & (1 << i) == 0)
        .min_by(|&a, &b| {
            target(a)
                .distance_squared(g.pos)
                .total_cmp(&target(b).distance_squared(g.pos))
        })
        .unwrap_or(all.start)
}
pub fn task(g: &Game) -> Option<&'static str> {
    let line = g.in_transit();

    if let Some(id) = index(level::cell(g.pos)) {
        if g.net.active & (1 << id) == 0 {
            return Some(instruction(g, id));
        }
        return Some(if g.net.count(line) < 2 {
            "Link two relays   /   TAB atlas"
        } else {
            "Explore or Q at a linked relay to return"
        });
    }
    if !line && !g.ops.power || line && !g.ops.key || g.net.count(line) >= 2 {
        return None;
    }
    Some(if line {
        "Go south of the trains   /   TAB + M"
    } else {
        "Go south from either roof   /   TAB + M"
    })
}

pub fn guide(g: &Game) -> Option<usize> {
    if let Some(goal) = g.net.goal
        && bounds(g.in_transit()).contains(&goal)
    {
        return Some(goal);
    }
    let line = g.in_transit();
    if (index(level::cell(g.pos)).is_some() && g.net.count(line) < bounds(line).len() as u32)
        || (g.net.count(line) < 2 && if line { g.ops.key } else { g.ops.power })
    {
        Some(suggested(g))
    } else {
        None
    }
}
pub fn near(g: &Game) -> Option<usize> {
    let id = index(level::cell(g.pos))?;
    let p = waypoint(g, id);
    (g.pos.distance(p) < 2.8 && level::visible(g.pos, p, g.access().bare())).then_some(id)
}
fn jump_to(g: &Game, id: usize) -> Option<usize> {
    g.net.goal.filter(|&dest| {
        dest != id && bounds(g.in_transit()).contains(&dest) && g.net.active & (1 << dest) != 0
    })
}
fn arrival(g: &Game, id: usize) -> Vec3 {
    jump_to(g, id).map_or_else(
        || {
            if g.in_transit() {
                vec3(200., 1.75, 10.)
            } else {
                vec3(0., 1.75, 36.)
            }
        },
        |n| target(n) + Vec3::Z * 0.76,
    )
}

#[derive(PartialEq, Eq, Clone, Copy)]
pub enum Job {
    Pair,
    Break,
    Defend,
    Sync,
    Direct,
}
pub fn job(id: usize) -> Job {
    match id {
        1 | 2 | 5 | 7 | 15 | 16 | 17 => Job::Pair,
        0 | 8 | 11 | 19 => Job::Break,
        4 | 6 | 10 | 14 => Job::Defend,
        3 | 9 | 18 | 20 => Job::Sync,
        _ => Job::Direct,
    }
}
pub fn first(id: usize) -> Vec3 {
    let local = match id {
        1 => ivec2(0, -4),
        2 => ivec2(-5, -6),
        _ => {
            let final_tile = plans::GOALS[id];
            (-6..=6)
                .flat_map(|x| (-7..=7).map(move |z| ivec2(x, z)))
                .filter(|&p| glyph(id, p) == b'.' && p != final_tile)
                .min_by_key(|p| (*p + final_tile).length_squared())
                .expect("District must have a second interaction point")
        }
    };
    level::world(center(id) + local)
}
pub fn fuse(g: &Game, id: usize) -> Option<usize> {
    if job(id) != Job::Break {
        return None;
    }
    let slot = 27 + id * 3;
    (g.field.intact & (1 << slot) != 0).then_some(slot)
}
pub fn waypoint(g: &Game, id: usize) -> Vec3 {
    if g.net.active & (1 << id) != 0 {
        return target(id);
    }
    if job(id) == Job::Pair && g.net.prepared & (1 << id) == 0 {
        return first(id);
    }
    if let Some(slot) = fuse(g, id) {
        return objects::MAP[slot].center();
    }
    target(id)
}
fn instruction(g: &Game, id: usize) -> &'static str {
    let ready = g.net.prepared & (1 << id) != 0;
    if g.net.holding == Some(id) {
        return "Stay inside the perimeter until it clears";
    }
    if fuse(g, id).is_some() {
        return "Shoot the marked red cell from cover";
    }
    match id {
        0 => "Cut power at the smelter controls",
        1 if !ready => "Close the intake valve. Avoid steam.",
        1 => "Seal the exhaust valve in the south",
        2 if !ready => "Find Ivo's key in apartment 07",
        2 => "Use the intercom in apartment 14A",
        3 => "Time the ignition on the green pulse",
        4 => "Hold the eclipse platform",
        5 if !ready => "Recover the bell tongue",
        5 => "Ring the chapel bell",
        6 => "Guard the bone reliquary",
        7 if !ready => "Locate the frozen patient file",
        7 => "Wake the last sleeper",
        8 => "Stop the dynamo at the regulator",
        9 => "Synchronize the gears on green",
        10 => "Survive the ash storm",
        11 => "Purge the mint ledger",
        12 => "Drain the basin. Live water drains HP.",
        13 => "Climb the west stairs to the antenna",
        14 => "Hold the storm collector",
        15 if !ready => "Open the bypass valve",
        15 => "Restart the pump",
        16 if !ready => "Collect a seed from the tree",
        16 => "Plant the seed at the shrine",
        17 if !ready => "Find the missing chart",
        17 => "Reconnect the patient",
        18 => "Align the antenna on green",
        19 => "Erase the market records",
        _ => "Reset the clock on the green pulse",
    }
}
pub fn on_beat(g: &Game) -> bool {
    (g.clock * 0.62).fract() > 0.55
}
pub fn wading(g: &Game) -> bool {
    let v = level::cell(g.pos);
    !g.net.drained && region(v) == Some(12) && glyph(12, v - center(12)) == b'~' && g.pos.y < 2.12
}
fn unlock(g: &mut Game, id: usize, c: &mut Commands, a: &AssetServer) {
    let line = id >= 12;
    g.net.active |= 1 << id;
    g.net.holding = None;
    g.net.progress = 0.;
    g.net.last = Some(id);
    g.net.goal = None;
    g.hp = 100;
    g.dash = 0.;
    g.arc = 3;
    g.boost = 10.;
    if id == 12 {
        g.net.drained = true;
    }
    g.notify(
        match (line, g.net.count(line)) {
            (false, 2) => "Archive and Choir online. Q here returns to the nave.",
            (true, 2) => "Dispatch online. Q here returns to the platform.",
            (_, 12) | (true, 9) => "All districts in this sector are clear.",
            _ => match id {
                1 => "Steam isolated. Follow the trail to the next job.",
                2 => "IVO   /   Please tell my mother I heard her.",
                12 => "Floodgates open. The channels are safe.",
                13 => "Antenna live. Q here returns to Last Platform.",
                _ => "District secured. Supplies and overdrive restored.",
            },
        },
        3.,
    );
    sound(c, a, if id == 12 { "drain.ogg" } else { "route.ogg" });
}

pub fn prompt(g: &Game, id: usize) -> &'static str {
    if g.net.active & (1 << id) != 0 {
        if jump_to(g, id).is_some() {
            return "Q    /    JUMP TO SELECTED DISTRICT";
        }
        return if g.in_transit() {
            "Q    /    RETURN TO PLATFORM"
        } else {
            "Q    /    RETURN TO NAVE"
        };
    }
    if g.net.holding == Some(id) {
        return "HOLD THE PERIMETER";
    }
    if fuse(g, id).is_some() {
        return "BACK UP    /    SHOOT THE RED CELL";
    }
    if job(id) == Job::Pair && g.net.prepared & (1 << id) == 0 {
        return match id {
            1 | 15 => "Q    /    TURN VALVE",
            2 => "Q    /    TAKE KEY 14A",
            16 => "Q    /    TAKE SEED",
            5 => "Q    /    TAKE BELL TONGUE",
            _ => "Q    /    TAKE FILE",
        };
    }
    match job(id) {
        Job::Defend => "Q    /    START DEFENSE",
        Job::Sync if on_beat(g) => "Q    /    SYNC NOW",
        Job::Sync => "WAIT FOR GREEN",
        _ => match id {
            1 => "Q    /    SHUT OFF STEAM",
            2 => "Q    /    CALL 14A",
            5 => "Q    /    RING BELL",
            7 => "Q    /    WAKE SLEEPER",
            12 => "Q    /    DRAIN SPILLWAY",
            13 => "Q    /    TRANSMIT",
            16 => "Q    /    PLANT SEED",
            17 => "Q    /    RECONNECT",
            _ => "Q    /    OVERRIDE",
        },
    }
}
pub fn link(g: &mut Game, c: &mut Commands, a: &AssetServer) -> bool {
    let Some(id) = near(g) else { return false };
    let flag = 1 << id;
    if g.net.active & flag != 0 {
        let dest = jump_to(g, id);
        g.pos = arrival(g, id);
        g.net.last = dest;
        g.yaw = 0.;
        g.pitch = 0.;
        g.velocity = Vec3::ZERO;
        g.vertical = 0.;
        g.dash_left = 0.;
        g.hurt = 0.55;
        g.net.goal = None;
        g.notify(
            if let Some(n) = dest {
                NAMES[n]
            } else {
                "Return link complete"
            },
            1.45,
        );
        sound(c, a, "route.ogg");
        return true;
    }
    match job(id) {
        Job::Pair if g.net.prepared & flag == 0 => {
            g.net.prepared |= flag;
            g.net.goal = Some(id);
            sound(
                c,
                a,
                if matches!(id, 1 | 15) {
                    "unbolt.ogg"
                } else {
                    "access.ogg"
                },
            );
            g.notify(instruction(g, id), 2.);
        }
        Job::Break if fuse(g, id).is_some() => {
            g.notify("Shoot the red power cell from a safe distance.", 1.5)
        }
        Job::Sync if !on_beat(g) => {
            g.notify("Match the green pulse and press Q.", 1.);
            return false;
        }
        Job::Defend => {
            if g.net.holding != Some(id) {
                g.net.holding = Some(id);
                g.net.goal = Some(id);
                g.net.progress = 0.;
                sound(c, a, "alert.ogg");
            }
        }
        _ => unlock(g, id, c, a),
    }
    true
}
fn wave(g: &Game, c: &mut Commands, cast: &combat::Cast, id: usize, pack: &[Kind], anchor: Vec3) {
    let mut spots = Vec::new();
    for x in -6..=6 {
        for z in -7..=7 {
            let tile = ivec2(x, z);
            if glyph(id, tile) != b'.' {
                continue;
            }
            let p = level::world(center(id) + tile);
            if (7.5..23.).contains(&p.distance(anchor))
                && p.distance(g.pos) > 6.4
                && (p.y - anchor.y).abs() < 5.
            {
                spots.push(p);
            }
        }
    }
    let mut used = Vec::new();
    for (slot, &kind) in pack.iter().enumerate() {
        let score = |p: Vec3| {
            let side = if slot % 2 == 0 { 1. } else { -1. };
            (p.distance(anchor) - 12.).abs()
                + 0.28 * (p.x - anchor.x) * side
                + if level::visible(p, anchor, g.access()) {
                    0.
                } else {
                    7.
                }
        };
        if let Some(&p) = spots
            .iter()
            .filter(|&&p| used.iter().all(|q| p.distance(*q) > 6.))
            .min_by(|&&a, &&b| score(a).total_cmp(&score(b)))
        {
            used.push(p);
            combat::spawn(c, cast, kind, p, slot);
        }
    }
}
pub fn encounter(
    g: &mut Game,
    c: &mut Commands,
    cast: &combat::Cast,
    a: &AssetServer,
    dt: f32,
) -> bool {
    let cell = level::cell(g.pos);
    let Some(id) = index(cell) else {
        g.net.holding = None;
        return false;
    };
    let loc = cell - center(id);
    let flag = 1 << id;
    if g.net.holding.is_some_and(|n| n != id) {
        g.net.holding = None;
    }
    if g.net.holding == Some(id) {
        if g.net.progress == 0. {
            wave(g, c, cast, id, &[Kind::Sentinel, Kind::Hound], target(id));
        }
        if g.pos.xz().distance(target(id).xz()) < PERIMETER {
            g.net.progress += dt;
            if g.net.progress >= 5. {
                unlock(g, id, c, a);
            }
        }
    }
    let beat = 1 + (g.ambient_time / 2.9) as u32;
    if id == 1 && g.net.active & flag == 0 && g.net.vent_beat != beat && g.ambient_time % 2.9 < 0.86
    {
        let nearest = (-3..=3)
            .flat_map(|x| (-3..=3).map(move |z| ivec2(x, z)))
            .filter(|&d| glyph(id, loc + d) == b'~')
            .min_by_key(|d| d.length_squared());
        if let Some(d) = nearest {
            soundscape::play(c, a, g, level::world(cell + d), "steam.ogg");
            g.net.vent_beat = beat;
        }
    }
    if job(id) == Job::Sync
        && g.net.active & flag == 0
        && g.pos.distance(target(id)) < 6.
        && on_beat(g)
    {
        let pulse = 1 + (g.clock * 0.62) as u32;
        if g.net.sync_beat != pulse {
            g.net.sync_beat = pulse;
            soundscape::play(c, a, g, target(id), "align.ogg");
        }
    }
    if glyph(id, loc) == b'~' && g.net.active & flag == 0 {
        let jet = id == 1 && g.ambient_time % 2.9 < 0.86;
        if jet || wading(g) {
            combat::hurt(g, c, a, if jet { 9 } else { 4 });
        }
    }
    if g.net.active & flag != 0 {
        return true;
    }
    if id == 13 {
        let height = height(g.pos);
        for (j, floor) in [6., 16., 25.].into_iter().enumerate() {
            if height >= floor && g.net.last_floor & (1 << j) == 0 {
                g.net.last_floor |= 1 << j;
                wave(g, c, cast, id, &[Kind::Sentinel, Kind::Oracle], g.pos);
            }
        }
    }
    if g.net.seen & flag == 0 && !entry(cell) && loc.x.abs() < 7 && loc.y.abs() < 8 {
        g.net.seen |= flag;
        use Kind::*;
        let pack: &[Kind] = match id {
            1 | 3 | 15 => &[Hound, Hound],
            2 | 7 | 17 => &[Sentinel, Hound],
            4 | 8 | 12 | 14 | 18 => &[Oracle, Sentinel, Hound],
            13 => &[Sentinel],
            5 | 9 | 20 => &[Oracle, Oracle],
            _ => &[Sentinel, Hound, Sentinel],
        };
        wave(g, c, cast, id, pack, g.pos);
        sound(
            c,
            a,
            if enclosed(id) {
                "whisper.ogg"
            } else {
                "growl.ogg"
            },
        );
        g.notify(instruction(g, id), 2.15);
    }
    true
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn measure_and_flood_both_maps() {
        for line in [false, true] {
            let mut g = Game::default();
            g.ops.power = true;
            g.signals = 3;
            g.trip.found = 7;
            g.ops.pump = 2;
            if line {
                g.pos = journey::POINTS[0];
            }
            let routes = level::routes(level::cell(g.pos), g.access());
            let mut baseline = 0;
            let mut area = 0;
            let mut links = 0;
            let range = if line { 26..=80 } else { -30..=25 };
            for x in range {
                for z in -25..90 {
                    baseline += level::home(x, z) as usize;
                    if !level::tile(x, z) {
                        continue;
                    }
                    area += 1;
                    let v = ivec2(x, z);
                    assert!(routes.contains_key(&v), "unreachable tile {v:?}");
                    for d in [IVec2::X, IVec2::Y] {
                        links += level::tile(x + d.x, z + d.y) as usize;
                    }
                }
            }
            eprintln!(
                "{}: {baseline} -> {area} reachable tiles, {} m2, {} independent grid cycles",
                if line { "Line 09" } else { "Cathedral" },
                area * 16,
                links + 1 - area
            );
            assert_eq!(area, baseline * 10);
            assert_eq!(area, routes.len());
        }
    }
    #[test]
    fn each_prerequisite_moves_the_trail_to_the_right_place() {
        for id in 0..NAMES.len() {
            let mut g = Game::default();
            let start = waypoint(&g, id);
            assert_eq!(index(level::cell(start)), Some(id));
            match job(id) {
                Job::Pair => {
                    assert!(start.distance(target(id)) > 5.6);
                    g.pos = start;
                    assert_eq!(near(&g), Some(id));
                    assert!(level::fits(start, 0.64, g.access()));
                    g.net.prepared |= 1 << id;
                }
                Job::Break => {
                    let slot = fuse(&g, id).unwrap();
                    assert!(objects::MAP[slot].flux);
                    assert_eq!(start, objects::MAP[slot].center());
                    g.field.hit(slot, 9);
                    g.field.resolve(g.access());
                }
                _ => (),
            }
            assert_eq!(waypoint(&g, id), target(id));
        }
    }
    #[test]
    fn check_every_relay_and_checkpoint() {
        for id in 0..21 {
            let mut g = Game {
                pos: target(id),
                ..default()
            };
            g.signals = 3;
            g.net.prepared = u32::MAX;
            g.field.intact = 0;
            g.ops.power = true;
            assert_eq!(near(&g), Some(id));
            assert!(level::fits(g.pos, 0.64, g.access()));
            g.net.active |= 1 << id;
            assert_eq!(g.net.count(id >= 12), 1);
            assert_eq!(g.net.count(id < 12), 0);
        }
    }

    #[test]
    fn walk_every_new_connection_both_ways() {
        let mut g = Game::default();
        g.net.active = u32::MAX;
        g.ops.power = true;
        g.signals = 3;
        let mut crossed = 0;
        for x in -22..=72 {
            for z in 4..=85 {
                let v = ivec2(x, z);
                if !level::tile(x, z) {
                    continue;
                }
                for step in level::STEPS {
                    let dest = v + step;
                    if index(v).is_none() && index(dest).is_none() || !level::tile(dest.x, dest.y) {
                        continue;
                    }
                    g.pos = level::world(v);
                    g.vertical = 0.;
                    for _ in 0..16 {
                        ops::walk(
                            &mut g,
                            vec3(step.x as f32 * 7.5, 0., step.y as f32 * 7.5),
                            1. / 30.,
                            false,
                        );
                    }
                    assert!(
                        g.pos.xz().distance(level::world(dest).xz()) < 0.01,
                        "blocked: {v:?} toward {dest:?}"
                    );
                    crossed += 1;
                }
            }
        }
        eprintln!("Traversed {crossed} directed district connections");
        assert!(crossed > 6500);
    }
    #[test]
    fn travel_requires_linked_destination_in_same_network() {
        let mut g = Game {
            pos: target(0),
            ..default()
        };
        g.net.active = 1;
        g.net.goal = Some(3);
        assert!(jump_to(&g, 0).is_none());
        g.net.active |= 1 << 3;
        assert_eq!(arrival(&g, 0), target(3) + Vec3::Z * 0.76);
        g.net.active |= 1 << 14;
        g.net.goal = Some(14);
        assert!(jump_to(&g, 0).is_none());
        assert_eq!(arrival(&g, 0), vec3(0., 1.75, 36.));
        g.net.last = Some(0);
        g.retry();
        assert_eq!(near(&g), Some(0));
    }
}

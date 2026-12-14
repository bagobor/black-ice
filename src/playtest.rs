pub mod aftermath;
use super::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use std::collections::HashSet;

#[derive(Default)]
pub struct Run {
    target: Handle<Image>,
    frame: u32,
    restarted: bool,
    waypoint: Option<Vec3>,
    seen: HashSet<&'static str>,
    reading: u32,
    stage: u8,
    victory: u32,
    fighting: u32,
    weapons: u8,
    journal_step: u8,
    stair_ready: bool,
    test_descent: bool,
}

#[derive(Resource)]
pub struct CameraImage(Handle<Image>);
pub fn setup_target(
    mut c: Commands,
    mut images: ResMut<Assets<Image>>,
    camera: Single<Entity, With<Camera3d>>,
) {
    use bevy::render::render_resource::{TextureFormat, TextureUsages};
    let mut image = Image::new_target_texture(1600, 900, TextureFormat::Rgba8UnormSrgb, None);
    image.texture_descriptor.usage |= TextureUsages::COPY_SRC;
    let target = images.add(image);
    c.entity(*camera).insert((
        bevy::camera::RenderTarget::Image(target.clone().into()),
        IsDefaultUiCamera,
        bevy::camera::ShadowLodOrigin,
    ));
    c.insert_resource(CameraImage(target));
}
impl Run {
    fn snap(&mut self, c: &mut Commands, name: &'static str) {
        if self.seen.insert(name) {
            let dir = std::env::var("ICE_CAPTURE").unwrap();
            c.spawn(Screenshot::image(self.target.clone()))
                .observe(save_to_disk(format!("{dir}/{name}.png")));
            eprintln!("Frame {} / {name}", self.frame);
        }
    }
}

fn face(g: &mut Game, p: Vec3) {
    let d = p - g.pos;
    g.yaw = (-d.x).atan2(-d.z);
    g.pitch = d.normalize_or_zero().y.asin().clamp(-1.38, 1.38);
}

// Finish each grid step before rounding the next corner. A diagonal shortcut can
// pin the player against one of the narrow passages beside the Archive.
fn walk(run: &mut Run, g: &mut Game, goal: Vec3, keys: &mut ButtonInput<KeyCode>) {
    if run
        .waypoint
        .is_none_or(|p| p.xz().distance(g.pos.xz()) < 0.22)
    {
        let cell = level::cell(g.pos);
        let end = level::cell(goal);
        let next = level::routes(end, g.access())[&cell];
        run.waypoint = Some(if next == end {
            goal
        } else {
            level::world(next)
        });
    }
    face(g, run.waypoint.unwrap());
    keys.press(KeyCode::KeyW);
}

#[allow(clippy::too_many_arguments)]
pub fn capture(
    mut c: Commands,
    mut run: Local<Run>,
    target: Res<CameraImage>,
    mut exit: MessageWriter<AppExit>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut g: ResMut<Game>,
    enemies: Query<(&Transform, &Enemy)>,
) {
    if run.frame == 0 {
        run.target = target.0.clone();
    }
    keys.reset_all();
    mouse.reset_all();
    run.frame += 1;
    let n = run.frame;
    assert!(
        n < 15000,
        "Timed out at {:?}, signals {}, {} kills",
        g.pos,
        g.signals,
        g.kills
    );
    if n.is_multiple_of(120) {
        eprintln!(
            "Frame {n} / {} at {:?}, {} HP, {} kills, signals {}",
            level::zone(g.pos),
            g.pos,
            g.hp,
            g.kills,
            g.signals
        );
    }
    if !run.restarted {
        match n {
            48 => run.snap(&mut c, "Title"),
            55 => keys.press(KeyCode::Enter),
            59 => {
                assert!(g.mode == Mode::Film(SceneId::Arrival));
                keys.press(KeyCode::Space);
            }
            66 => run.snap(&mut c, "Intake"),
            70..=78 => {
                keys.press(KeyCode::Tab);
                if n == 76 {
                    run.snap(&mut c, "Chart");
                }
            }
            81 | 89 => keys.press(KeyCode::Escape),
            85 => assert!(g.mode == Mode::Pause),
            93 => {
                keys.press(KeyCode::Space);
                keys.press(KeyCode::ShiftLeft);
            }
            96 => assert!(g.pos.y > 2. && g.dash > 0.),
            // Arrange one failure. After Enter the entire trip uses ordinary controls.
            119 => g.pos = vec3(0., 1.75, 40.),
            _ => {}
        }
        if g.mode == Mode::Dead {
            run.snap(&mut c, "Offline");
            if run.reading >= 6 {
                eprintln!("Verified pause, dash, jump and death at frame {n}");
                run.restarted = true;
                run.reading = 0;
                keys.press(KeyCode::Enter);
            } else {
                run.reading += 1;
            }
        }
        assert!(n < 650, "No failure at the nave, hp {}", g.hp);
        return;
    }
    match g.mode {
        Mode::Film(id) => {
            let name = match id {
                SceneId::Arrival => "Arrival",
                SceneId::Passage => "Passage",
                SceneId::Gate => "Gate",
                SceneId::Warden => "Reveal",
                SceneId::Ending => "LastCall",
            };
            if g.film_time > 1.35 {
                run.snap(&mut c, name);
            }
            return;
        }
        Mode::Won => {
            run.victory += 1;
            if run.victory == 2 {
                mouse.press(MouseButton::Left);
            }
            if run.victory == 4 {
                keys.press(KeyCode::Enter);
            }
            if run.victory == 5 {
                run.snap(&mut c, "Ending");
            }
            if run.victory == 16 {
                assert!(g.cleared && g.signals & 7 == 7);
                assert_eq!(g.trip.found, 7);
                assert!(g.net.count(true) >= 2 && g.net.count(false) >= 2);
                assert!(
                    g.ops.power
                        && g.ops.key
                        && g.ops.overloaded
                        && g.ops.pump == 2
                        && g.ops.logs == 7
                );
                assert!(run.test_descent);
                assert_eq!(run.journal_step, 4);
                assert!(
                    run.seen.contains("Passage")
                        && run.seen.contains("Belfry")
                        && run.seen.contains("Line09")
                );
                assert_eq!(g.trip.rescued, std::env::var_os("ICE_EAST").is_none());
                assert!(
                    ["Gate", "Reveal", "LastCall"]
                        .iter()
                        .all(|n| run.seen.contains(n))
                );
                assert!(run.seen.contains("Relay"));
                if std::env::var_os("ICE_EAST").is_some() {
                    assert_ne!(g.caches & 2, 0);
                }
                assert_eq!(run.weapons, 7, "Not all three emitters equipped");
                eprintln!(
                    "Victory after restart. {} kills, {} HP, all signals and weapons, frame {n}",
                    g.kills, g.hp
                );
                exit.write(AppExit::Success);
            }
            return;
        }
        Mode::Memory | Mode::Choice | Mode::Bell => {
            run.reading += 1;
            if run.reading == 4 {
                let name = if g.memory >= 9 && g.mode == Mode::Memory {
                    ["Log01", "Log02", "Log03"][g.memory - 9]
                } else if g.mode == Mode::Bell {
                    "Belfry"
                } else if g.in_transit() {
                    match g.memory {
                        4 => "Dispatch",
                        5 => "Ivo",
                        6 => "Mara",
                        _ => "RollCall",
                    }
                } else if g.mode == Mode::Choice {
                    "Choice"
                } else {
                    match g.signals & 3 {
                        0 => "Secret",
                        1 => "MemoryWest",
                        _ => "MemoryEast",
                    }
                };
                run.snap(&mut c, name);
            }
            if run.reading >= 9 {
                keys.press(if g.mode == Mode::Bell {
                    if std::env::var_os("ICE_EAST").is_some() {
                        KeyCode::Digit2
                    } else {
                        KeyCode::Digit1
                    }
                } else if g.mode == Mode::Choice {
                    KeyCode::Digit1
                } else {
                    KeyCode::Enter
                });
            }
            return;
        }
        Mode::Journal => {
            match run.journal_step {
                1 => {
                    assert_eq!(g.memory, 4);
                    keys.press(KeyCode::KeyA);
                }
                2 => {
                    assert_eq!(g.memory, 2);
                    run.snap(&mut c, "Journal");
                    keys.press(KeyCode::KeyD);
                }
                _ => {
                    assert_eq!(g.memory, 4);
                    keys.press(KeyCode::KeyJ);
                }
            }
            run.journal_step += 1;
            return;
        }
        Mode::Live => {
            if g.open()
                && !g.in_transit()
                && g.trip.found == 7
                && !run.seen.contains("ArrivalAtGate")
            {
                assert_eq!(g.pos, level::CAUSEWAY);
                assert!(g.ops.power && !g.cleared);
                run.snap(&mut c, "ArrivalAtGate");
            }
            run.reading = 0;
        }
        _ => panic!(
            "Unexpected interruption after retry at {:?}, {} HP",
            g.pos, g.hp
        ),
    }
    if g.in_transit() && g.trip.found == 1 && run.journal_step == 0 {
        keys.press(KeyCode::KeyJ);
        run.journal_step = 1;
        return;
    }
    run.weapons |= 1 << g.weapon;
    let east = std::env::var_os("ICE_EAST").is_some();
    let stage = if g.in_transit() {
        if g.ops.logs & 2 == 0 {
            12
        } else if !g.ops.key && !run.stair_ready {
            13
        } else if !g.ops.key {
            14
        } else if g.net.count(true) < 2 {
            22 + g.net.count(true) as u8
        } else if g.trip.found == 0 {
            6
        } else if g.ops.logs & 4 == 0 {
            15
        } else if g.ops.pump < 2 {
            16
        } else if east && g.trip.found & 4 == 0 {
            8
        } else if g.trip.found & 2 == 0 {
            7
        } else if g.trip.found & 4 == 0 {
            8
        } else if !g.ops.overloaded && (g.ops.lift < 4.7 || g.pos.y < 5.8) {
            17
        } else if !g.ops.overloaded {
            18
        } else if !run.test_descent {
            19
        } else {
            9
        }
    } else if !g.ops.power {
        10
    } else if g.ops.logs & 1 == 0 {
        11
    } else if g.signals & 4 == 0 {
        0
    } else if g.net.count(false) < 2 {
        20 + g.net.count(false) as u8
    } else if east && g.caches & 2 == 0 {
        5
    } else if east && g.signals & 2 == 0 {
        2
    } else if g.signals & 1 == 0 {
        1
    } else if g.signals & 2 == 0 {
        2
    } else if !g.cleared {
        3
    } else {
        4
    };
    if (20..=23).contains(&stage) {
        g.net.goal =
            Some(if east { [2, 1, 14, 12] } else { [1, 0, 13, 12] }[(stage - 20) as usize]);
    }
    if stage != run.stage {
        run.waypoint = None;
        run.stage = stage;
        eprintln!("Stage {stage} at frame {n}, {} kills, {} HP", g.kills, g.hp);
    }
    let line = g.in_transit();
    if district::near(&g).is_some() && g.net.count(line) >= 2 {
        if !run
            .seen
            .contains(if line { "RailLinked" } else { "Linked" })
        {
            run.snap(&mut c, if line { "RailLinked" } else { "Linked" });
            return;
        }
        run.waypoint = None;
        keys.press(KeyCode::KeyQ);
        return;
    }
    let (goal, name) = match stage {
        20 => (
            district::waypoint(&g, if east { 2 } else { 1 }),
            "CathedralLink1",
        ),
        21 => (
            district::waypoint(&g, if east { 1 } else { 0 }),
            "CathedralLink2",
        ),
        22 => (
            district::waypoint(&g, if east { 14 } else { 13 }),
            "LineLink1",
        ),
        23 => (
            district::waypoint(&g, if east { 13 } else { 12 }),
            "LineLink2",
        ),
        10 => (ops::SWITCH, "Switch"),
        11 => (ops::LOGS[0], "Log1"),
        12 => (ops::LOGS[1], "Log2"),
        13 => (vec3(196., 1.75, 11.4), "StairFoot"),
        14 => (ops::KEY, "Key"),
        15 => (ops::LOGS[2], "Log3"),
        16 => (ops::PUMP, "Pump"),
        17 | 19 => (ops::LIFT.with_y(1.75 + g.ops.lift), "Lift"),
        18 => (ops::REGULATOR, "Regulator"),
        0 => (level::NODES[2], "Storage"),
        1 => (level::NODES[0], "Archive"),
        2 => (level::NODES[1], "Choir"),
        3 => (vec3(0., 1.75, 8.), "Core"),
        5 => (vec3(28., 1.75, 52.), "RoofCache"),
        6 => (journey::POINTS[0], "Clock"),
        7 => (journey::POINTS[1], "WestTree"),
        8 => (journey::POINTS[2], "EastTree"),
        9 => (journey::POINTS[3], "Transmitter"),
        _ => (level::NODES[3], "Pod"),
    };
    if g.in_transit() {
        if !run.seen.contains("Line09") {
            keys.press(KeyCode::Tab);
            run.snap(&mut c, "Line09");
            return;
        }
        if stage == 12 && g.pos.z > 10. && !run.seen.contains("Station") {
            g.pitch = 0.11;
            run.snap(&mut c, "Station");
            return;
        }
        if (-30.0..-27.).contains(&g.pos.z) && !run.seen.contains("Garden") {
            g.pitch = 0.235;
            g.yaw = 0.;
            run.snap(&mut c, "Garden");
            return;
        }
        if (-67.0..-64.).contains(&g.pos.z) && !run.seen.contains("Spire") {
            g.pitch = 0.166;
            g.yaw = 0.;
            run.snap(&mut c, "Spire");
            return;
        }
        if g.trip.broadcast && g.trip.elapsed > 3. {
            run.snap(&mut c, "Broadcast");
        }
    }
    if g.pos.x.abs() > 14. && g.pos.x.abs() < 20. && g.pos.z > 34. && g.pos.z < 38. {
        run.snap(
            &mut c,
            if g.pos.x < 0. {
                "AmberBridge"
            } else {
                "VioletBridge"
            },
        );
    }
    if g.pos.z > 38. && g.pos.z < 40. && g.pos.x.abs() < 2. {
        run.snap(&mut c, "Plaza");
    }
    if let Some(id) = district::index(level::cell(g.pos)) {
        let atlas = if line { "RailAtlas" } else { "Atlas" };
        if !run.seen.contains(atlas) {
            keys.press(KeyCode::Tab);
            run.snap(&mut c, atlas);
            return;
        }
        if district::near(&g) == Some(id)
            && g.net.active & (1 << id) == 0
            && goal.distance(district::waypoint(&g, id)) < 1.
            && district::fuse(&g, id).is_none()
            && g.net.holding.is_none()
        {
            if !run.seen.contains(name) {
                run.snap(&mut c, name);
                return;
            }
            keys.press(KeyCode::KeyQ);
            return;
        }
    }
    if g.shield {
        let pad = relay::PADS[if std::env::var_os("ICE_EAST").is_some() {
            1
        } else {
            0
        }]
        .with_y(1.75);
        if !run.seen.contains("Shield") {
            run.snap(&mut c, "Shield");
        }
        if g.pos.x.abs() > 3. {
            run.snap(&mut c, "Relay");
        }
        face(&mut g, pad);
        keys.press(KeyCode::KeyW);
        run.waypoint = None;
        return;
    }
    let target = enemies
        .iter()
        .filter(|(t, e)| e.hp > 0 && level::visible(g.pos, t.translation, g.access()))
        .min_by(|(a, _), (b, _)| {
            a.translation
                .distance_squared(g.pos)
                .total_cmp(&b.translation.distance_squared(g.pos))
        });
    if target.is_none() && (20..=23).contains(&stage) {
        let job = if east { [2, 1, 14, 12] } else { [1, 0, 13, 12] }[(stage - 20) as usize];
        if let Some(i) = district::fuse(&g, job)
            && g.pos.distance(goal) < 12.
            && level::visible(g.pos, goal, g.access().bare())
        {
            face(&mut g, objects::MAP[i].center());
            mouse.press(MouseButton::Left);
            run.waypoint = None;
            return;
        }
    }
    if run.fighting > 0 && stage == 3 && g.boss_hp > 0 && g.boss_hp < combat::WARDEN_HP {
        if g.kick > 0.2 && g.weapon == 2 {
            run.snap(&mut c, "Arc");
        }
        if g.boss_hp < 50 && g.weapon == 2 && g.kick <= 0. {
            run.snap(&mut c, "Duel");
        }
        if g.boss_hp < 20 && g.weapon == 2 && g.kick > 0. {
            run.snap(&mut c, "Finale");
        }
    }
    if run.fighting > 0 && g.weapon == 1 && g.kick > 0. {
        run.snap(&mut c, "Nova");
    }
    let weapon = match target {
        Some((_, e)) if matches!(e.kind, Kind::Warden) => 2,
        Some((t, _)) if t.translation.distance(g.pos) < 6. => 1,
        Some(_) if stage == 1 || stage == 0 => 0,
        Some(_) => 2,
        _ if stage >= 10 => 0,
        _ => [0, 1, 2, 2, 0, 0, 0, 1, 1, 2][stage as usize],
    };
    let weapon = if weapon == 2 && g.arc == 0 { 0 } else { weapon };
    if g.weapon != weapon {
        keys.press([KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3][weapon]);
    }
    if let Some((t, e)) = target {
        let distance = t.translation.distance(g.pos);
        face(&mut g, t.translation);
        run.fighting += 1;
        if run.fighting >= 4 {
            let name = match e.kind {
                Kind::Hound => "Hound",
                Kind::Oracle => "Oracle",
                Kind::Warden => "Warden",
                Kind::Sentinel => "Sentinel",
            };
            run.snap(&mut c, name);
        }
        if run.fighting >= 7 && g.hit > 0. {
            run.snap(&mut c, "Hit");
        }
        if distance < 3.55 {
            keys.press(KeyCode::KeyE);
        }
        mouse.press(MouseButton::Left);
        return;
    }
    run.fighting = 0;
    if g.trip.broadcast || g.net.holding.is_some() {
        return;
    }
    let dist = g.pos.distance(goal);
    if (10..20).contains(&stage) {
        if stage == 13 && g.pos.xz().distance(goal.xz()) < 0.28 {
            run.stair_ready = true;
            return;
        }
        if stage == 19 && g.ops.lift == 0. && g.ops.motor <= 0. {
            run.test_descent = true;
            return;
        }
        if g.ops.motor > 0. {
            if g.ops.lift > 1.8 {
                run.snap(&mut c, "Ride");
            }
            return;
        }
        let use_it = match (stage, g.ops.action(&g)) {
            (10, Some(ops::Action::Power))
            | (14, Some(ops::Action::Key))
            | (16, Some(ops::Action::Cover | ops::Action::Rotor))
            | (18, Some(ops::Action::Overload)) => true,
            (11 | 12 | 15, Some(ops::Action::Log(_))) => true,
            (17 | 19, Some(ops::Action::Ride | ops::Action::Recall)) => {
                g.pos.xz().distance(goal.xz()) < 0.43
            }
            _ => false,
        };
        if use_it {
            face(&mut g, goal);
            if !run.seen.contains(name) {
                run.snap(&mut c, name);
                return;
            }
            if stage == 16 && g.ops.pump == 1 {
                run.snap(&mut c, "Rotor");
            }
            if stage == 18 && g.ops.charge > 0.85 {
                run.snap(&mut c, "Overload");
            }
            keys.press(KeyCode::KeyQ);
            return;
        }
        if stage == 14 || stage == 18 || stage == 19 {
            face(&mut g, goal);
            keys.press(KeyCode::KeyW);
            if stage == 14 && g.pos.z > 7. {
                run.snap(&mut c, "Stairs");
            }
            if stage == 18 {
                run.snap(&mut c, "Catwalk");
            }
            return;
        }
    }
    if dist < 2.65 && stage < 10 && stage != 3 && stage != 5 {
        face(&mut g, goal);
        keys.press(KeyCode::KeyQ);
        return;
    }
    if dist < 4.3 && level::visible(g.pos, goal, g.access()) && !run.seen.contains(name) {
        face(&mut g, goal);
        run.snap(&mut c, name);
        return;
    }
    if stage == 1 && g.pos.z < 47. && g.pos.z > 43. {
        run.snap(&mut c, "Nave");
    }
    if stage == 3 && g.pos.z < 22. && g.pos.z > 19. {
        run.snap(&mut c, "Causeway");
    }
    walk(&mut run, &mut g, goal, &mut keys);
    if let Some((i, _)) = objects::trace(&g, g.pos, Quat::from_rotation_y(g.yaw) * Vec3::NEG_Z, 2.5)
    {
        face(&mut g, objects::MAP[i].center());
        mouse.press(MouseButton::Left);
    }
}

// Run a fixed-camera kill for each model. The regular campaign test turns
// toward the next enemy as soon as the last one loses its hit box.
#[allow(clippy::too_many_arguments)]
pub fn reel(
    mut c: Commands,
    mut frame: Local<u32>,
    mut peak: Local<usize>,
    mut exit: MessageWriter<AppExit>,
    camera: Res<CameraImage>,
    cast: Res<combat::Cast>,
    mut g: ResMut<Game>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    mut enemies: Query<(&Transform, &mut Enemy)>,
    shards: Query<(), With<fracture::Shard>>,
    bodies: Query<(), With<fracture::Falling>>,
) {
    const LENGTH: u32 = 100;
    *frame += 1;
    let Some(n) = frame.checked_sub(60) else {
        return;
    };
    let index = (n / LENGTH) as usize;
    let step = n % LENGTH;
    if index >= 4 {
        if step == 18 {
            exit.write(AppExit::Success);
        }
        return;
    }
    let (kind, player, weapon, distance) = [
        (Kind::Sentinel, vec3(0., 1.75, 8.), 0, 6.8),
        (Kind::Hound, vec3(-40., 1.75, 39.), 1, 6.75),
        (Kind::Oracle, vec3(32., 1.75, 40.), 2, 5.6),
        (Kind::Warden, vec3(0., 1.75, 10.), 2, 9.),
    ][index];
    mouse.reset_all();
    if step == 0 {
        *g = Game {
            mode: Mode::Live,
            signals: 7,
            encounters: u8::MAX,
            pos: player,
            weapon,
            ..default()
        };
        *peak = 0;
    }
    if step == 10 {
        combat::spawn(
            &mut c,
            &cast,
            kind,
            player - Vec3::Z * distance,
            if kind == Kind::Oracle { 2 } else { 0 },
        );
    }
    if let Ok((t, mut enemy)) = enemies.single_mut() {
        if step == 11 && kind == Kind::Warden {
            // Show the last hit of the boss fight.
            enemy.hp = 9;
            g.boss_hp = 9;
        }
        face(&mut g, t.translation);
        if step >= 30 {
            mouse.press(MouseButton::Left);
        }
    }
    if !bodies.is_empty() || !shards.is_empty() {
        assert!(enemies.is_empty() && g.kills == 1);
    }
    *peak = (*peak).max(shards.iter().count());
    if step == LENGTH - 1 {
        eprintln!(
            "{kind:?} / {} fragments, {} left",
            *peak,
            shards.iter().count()
        );
        assert_eq!(g.kills, 1);
        assert!(*peak > 10 && shards.is_empty() && bodies.is_empty());
    }
    let dir = std::env::var("ICE_CAPTURE").unwrap();
    c.spawn(Screenshot::image(camera.0.clone()))
        .observe(save_to_disk(format!("{dir}/{n:03}.png")));
}

// Capture the five camera sequences in order with the optional tape recovered.
#[allow(clippy::too_many_arguments)]
pub fn film(
    mut c: Commands,
    mut n: Local<u32>,
    camera: Res<CameraImage>,
    mut exit: MessageWriter<AppExit>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut g: ResMut<Game>,
    enemies: Query<Entity, With<Enemy>>,
    mut shots: Local<u32>,
) {
    *n += 1;
    keys.reset_all();
    if *n < 60 {
        return;
    }
    let frame = *n - 60;
    match frame {
        0 => keys.press(KeyCode::Enter),
        271 => {
            assert!(g.mode == Mode::Live);
            g.signals = 7;
            g.travel(true);
        }
        452 => {
            assert!(g.mode == Mode::Live && g.in_transit());
            g.trip.found = 7;
            g.trip.rescued = true;
            g.travel(false);
        }
        603 => {
            assert!(g.mode == Mode::Live);
            g.pos = vec3(0., 1.75, 11.);
        }
        754 => {
            assert!(g.mode == Mode::Live && g.hp == 100 && g.boss_hp == combat::WARDEN_HP);
            for e in &enemies {
                c.entity(e).despawn();
            }
            g.cleared = true;
            g.boss_hp = 0;
            g.mode = Mode::Choice;
            keys.press(KeyCode::Digit1);
        }
        952 => {
            assert!(g.mode == Mode::Won);
            assert_eq!(*shots, 930);
            exit.write(AppExit::Success);
        }
        _ => {}
    }
    if frame < 934 && !matches!(frame, 270 | 451 | 602 | 753) {
        let frame = *shots;
        let dir = std::env::var("ICE_CAPTURE").unwrap();
        c.spawn(Screenshot::image(camera.0.clone()))
            .observe(save_to_disk(format!("{dir}/{frame:03}.png")));
        *shots += 1;
    }
}

#[derive(Resource, Default)]
pub struct DemoFrame(u32);

// Two staged groups. All pursuit, shots, damage and dodges run through the live systems.
#[allow(clippy::too_many_arguments)]
pub fn pack(
    mut c: Commands,
    mut n: Local<u32>,
    mut frame: ResMut<DemoFrame>,
    camera: Res<CameraImage>,
    mut exit: MessageWriter<AppExit>,
    mut g: ResMut<Game>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    cast: Res<combat::Cast>,
    enemies: Query<(Entity, &Enemy, &Transform)>,
    sparks: Query<Entity, With<Spark>>,
    mut attacks: Local<[u8; 2]>,
    mut last: Local<Vec<Entity>>,
) {
    *n += 1;
    keys.reset_all();
    let Some(f) = n.checked_sub(64) else { return };
    frame.0 = f;
    if f >= 384 {
        if f == 406 {
            eprintln!("Distinct windups by encounter: {attacks:?}");
            assert!(attacks.iter().all(|n| n.count_ones() >= 3));
            exit.write(AppExit::Success);
        }
        return;
    }
    let group = usize::from(f >= 192);
    let t = f % 192;
    if t == 0 {
        for (e, _, _) in &enemies {
            c.entity(e).despawn();
        }
        for e in &sparks {
            c.entity(e).despawn();
        }
        *g = Game {
            mode: Mode::Live,
            signals: 7,
            encounters: u8::MAX,
            pos: vec3(0., 1.75, 10.),
            weapon: group,
            boss_hp: if group == 1 { combat::WARDEN_HP } else { 0 },
            ..default()
        };
        g.ops.power = true;
        g.net.active = 3;
        use Kind::*;
        let lineup: &[(Kind, f32, f32)] = if group == 0 {
            &[
                (Sentinel, 0., -2.),
                (Hound, -3.5, 1.4),
                (Hound, 4.2, -0.8),
                (Oracle, -7., -4.),
            ]
        } else {
            &[(Warden, 0., -2.), (Hound, 5., 0.), (Oracle, -5.5, -1.)]
        };
        for (i, &(kind, x, z)) in lineup.iter().enumerate() {
            combat::spawn(&mut c, &cast, kind, vec3(x, 1.75, z), i);
        }
    } else {
        let mut winding = vec![];
        for (e, foe, p) in &enemies {
            if foe.winding_up() {
                if !last.contains(&e) {
                    if foe.special() {
                        eprintln!("Special {:?} at {f}", foe.kind);
                    }
                    attacks[group] |= 1 << foe.kind as u8;
                    eprintln!("Frame {f} {:?} windup at {:?}", foe.kind, p.translation);
                }
                winding.push(e);
            }
        }
        *last = winding;
        assert!(g.hp > 0);
        let target = if group == 0 {
            vec3(0., 1.3, 2.)
        } else {
            vec3(0., 2.6, 0.)
        };
        face(&mut g, target);
        match t {
            35..=49 | 120..=144 => keys.press(KeyCode::KeyD),
            72..=99 | 161..=171 => keys.press(KeyCode::KeyA),
            _ => (),
        }
    }
    let dir = std::env::var("ICE_CAPTURE").unwrap();
    c.spawn(Screenshot::image(camera.0.clone()))
        .observe(save_to_disk(format!("{dir}/{f:03}.png")));
}

// Stage each species alone. Real Pulse hits make the first three change
// tactics. The Warden starts at the health it has when its shield drops.
#[allow(clippy::too_many_arguments)]
pub fn evolve(
    mut c: Commands,
    mut ticks: Local<u32>,
    mut frame: ResMut<DemoFrame>,
    camera: Res<CameraImage>,
    mut exit: MessageWriter<AppExit>,
    mut game: ResMut<Game>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    cast: Res<combat::Cast>,
    mut enemies: Query<(Entity, &mut Enemy, &Transform)>,
    sparks: Query<Entity, With<Spark>>,
    mut started: Local<[Option<u32>; 4]>,
    mut dodged: Local<bool>,
) {
    use Kind::*;
    *ticks += 1;
    keys.reset_all();
    mouse.reset_all();
    let Some(f) = ticks.checked_sub(64) else {
        return;
    };
    frame.0 = f;
    if f >= 540 {
        if f == 563 {
            eprintln!(
                "Alternate moves started at {started:?}. Jump cleared the Warden wave: {dodged:?}"
            );
            assert!(started.iter().all(Option::is_some) && *dodged);
            exit.write(AppExit::Success);
        }
        return;
    }
    let (kind, start, player, spawn) = match f {
        0..120 => (Sentinel, 0, vec3(0., 1.75, 41.), vec3(-1., 1.75, 34.)),
        120..240 => (Hound, 120, vec3(0., 1.75, 9.), vec3(0., 1.75, 1.)),
        240..380 => (Oracle, 240, vec3(0., 1.75, 40.), vec3(-1.2, 1.75, 32.)),
        _ => (Warden, 380, vec3(0., 1.75, 9.), vec3(0., 1.75, 0.)),
    };
    let t = f - start;
    if t == 0 {
        if f > 0 {
            assert_eq!(game.hp, 100, "the previous dodge failed before frame {f}");
            assert_eq!(game.kills, 1, "the previous enemy survived at frame {f}");
        }
        for (e, _, _) in &enemies {
            c.entity(e).despawn();
        }
        for e in &sparks {
            c.entity(e).despawn();
        }
        *game = Game {
            mode: Mode::Live,
            signals: 7,
            warned: true,
            encounters: u8::MAX,
            pos: player,
            weapon: if kind == Warden { 2 } else { 0 },
            ..default()
        };
        game.ops.power = true;
        game.net.active = 3;
        game.boss_hp = if kind == Warden {
            combat::WARDEN_HP / 2
        } else {
            0
        };
        combat::spawn(&mut c, &cast, kind, spawn, 0);
        face(&mut game, spawn);
    } else if let Ok((_, mut foe, pose)) = enemies.single_mut() {
        if t == 1 && kind == Warden {
            foe.hp = combat::WARDEN_HP / 2;
        }
        let slot = &mut started[kind as usize];
        if foe.special() && foe.winding_up() && slot.is_none() {
            eprintln!("{kind:?} commits at frame {f} from {:?}", pose.translation);
            *slot = Some(f);
        }
        face(&mut game, pose.translation);
        if (t == 9 && kind != Warden) || (t == 17 && matches!(kind, Oracle | Sentinel)) {
            mouse.press(MouseButton::Left);
        }
        if let Some(first) = *slot {
            let age = f - first;
            match kind {
                Sentinel if (24..=35).contains(&age) => keys.press(KeyCode::KeyD),
                Hound if (17..=26).contains(&age) => keys.press(KeyCode::KeyA),
                Oracle => {
                    if (8..=42).contains(&age) {
                        game.pitch -= 0.43 * (std::f32::consts::PI * (age - 8) as f32 / 34.).sin();
                    }
                    if (25..=38).contains(&age) {
                        keys.press(KeyCode::KeyD);
                    }
                }
                Warden => {
                    if (26..=82).contains(&age) {
                        game.pitch -= 0.57 * (std::f32::consts::PI * (age - 26) as f32 / 56.).sin();
                    }
                    if age == 50 {
                        keys.press(KeyCode::Space);
                    }
                    if age == 75 {
                        *dodged = game.hp == 100;
                    }
                    if (90..=116).contains(&age) {
                        keys.press(KeyCode::KeyD);
                    }
                    if matches!(age, 89 | 119) {
                        mouse.press(MouseButton::Left);
                    }
                }
                _ => (),
            }
            if kind != Warden && age >= 61 {
                mouse.press(MouseButton::Left);
            }
        }
    }
    let dir = std::env::var("ICE_CAPTURE").unwrap();
    c.spawn(Screenshot::image(camera.0.clone()))
        .observe(save_to_disk(format!("{dir}/{f:03}.png")));
}

pub fn log_sounds(
    frame: Res<DemoFrame>,
    g: Res<Game>,
    new: Query<(&AudioPlayer, &PlaybackSettings, Option<&Transform>), Added<AudioPlayer>>,
) {
    for (player, settings, pose) in &new {
        if let Some(path) = player.0.path() {
            let d = pose
                .filter(|_| settings.spatial)
                .map_or(Vec3::ZERO, |t| t.translation - g.pos);
            let pan = (Quat::from_rotation_y(-g.yaw) * d.normalize_or_zero()).x;
            eprintln!(
                "SFX {} {} {} {} {} {}",
                frame.0,
                path,
                settings.volume.to_linear(),
                pan,
                settings.speed,
                d.length()
            );
        }
    }
}

// Use normal combat and movement systems, without player fire, to exercise
// attack timing. Check the named glTF joints on the actual spawned instances.
#[allow(clippy::too_many_arguments)]
pub fn attacks(
    mut c: Commands,
    mut n: Local<u32>,
    mut frame: ResMut<DemoFrame>,
    camera: Res<CameraImage>,
    mut exit: MessageWriter<AppExit>,
    mut g: ResMut<Game>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    cast: Res<combat::Cast>,
    enemies: Query<(Entity, &Enemy, &Transform)>,
    sparks: Query<Entity, With<Spark>>,
    children: Query<&Children>,
    parts: Query<(&Name, &Transform)>,
    mut seen: Local<[bool; 4]>,
) {
    *n += 1;
    keys.reset_all();
    let Some(f) = n.checked_sub(64) else { return };
    frame.0 = f;
    if f >= 458 {
        if f == 482 {
            assert_eq!(g.hp, 87, "the Warden slam should miss the strafe");
            assert!(
                seen.iter().all(|found| *found),
                "missing joint motion {seen:?}"
            );
            eprintln!("Verified joint motion for all four attacks.");
            exit.write(AppExit::Success);
        }
        return;
    }
    let (index, start, kind, player, distance, weapon, part) = match f {
        0..=95 => (0, 0, Kind::Sentinel, vec3(0., 1.75, 40.), 5.9, 0, "JawR"),
        96..=191 => (1, 96, Kind::Hound, vec3(0., 1.75, 9.), 7.65, 1, "FangR"),
        192..=293 => (2, 192, Kind::Oracle, vec3(32., 1.75, 40.), 6.5, 2, "Crown"),
        _ => (3, 294, Kind::Warden, vec3(0., 1.75, 9.), 9., 2, "ArmR"),
    };
    let t = f - start;
    if t == 0 {
        eprintln!("Frame {f}, previous health {}, next {kind:?}", g.hp);
        if f == 96 || f == 192 {
            assert_eq!(g.hp, 100, "late sidestep should evade the committed attack");
        }
        for (e, _, _) in &enemies {
            c.entity(e).despawn();
        }
        for e in &sparks {
            c.entity(e).despawn();
        }
        *g = Game {
            mode: Mode::Live,
            signals: 7,
            encounters: u8::MAX,
            pos: player,
            weapon,
            boss_hp: if kind == Kind::Warden {
                combat::WARDEN_HP
            } else {
                0
            },
            ..default()
        };
        combat::spawn(&mut c, &cast, kind, player - Vec3::Z * distance, 0);
    } else if let Ok((root, _, pose)) = enemies.single() {
        face(&mut g, pose.translation);
        if kind == Kind::Hound && (29..=38).contains(&t) {
            keys.press(KeyCode::KeyD);
        }
        if kind == Kind::Sentinel && (37..=45).contains(&t) {
            keys.press(KeyCode::KeyA);
        }
        if kind == Kind::Warden && (112..=129).contains(&t) {
            keys.press(KeyCode::KeyA);
        }
        if kind == Kind::Warden && (102..=131).contains(&t) {
            g.pitch -= 0.31 * (std::f32::consts::PI * (t - 102) as f32 / 29.).sin();
        }
        if !seen[index] {
            seen[index] = children
                .iter_descendants(root)
                .filter_map(|child| parts.get(child).ok())
                .any(|(name, joint)| {
                    name.as_str() == part && joint.rotation.angle_between(Quat::IDENTITY) > 0.32
                });
        }
    }
    let dir = std::env::var("ICE_CAPTURE").unwrap();
    c.spawn(Screenshot::image(camera.0.clone()))
        .observe(save_to_disk(format!("{dir}/{f:03}.png")));
}

// A spoiler-light location reel. Keep the scripted player on the actual paths.
pub fn tour(
    mut c: Commands,
    mut n: Local<u32>,
    camera: Res<CameraImage>,
    mut exit: MessageWriter<AppExit>,
    mut g: ResMut<Game>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
) {
    *n += 1;
    keys.reset_all();
    let Some(f) = n.checked_sub(70) else { return };
    if f == 0 {
        g.signals = 3;
        g.travel(true);
        g.trip.entered = 31;
    }
    if f == 180 {
        return;
    }
    if f > 180 {
        g.mode = Mode::Live;
        g.trip.found = if f < 406 { 1 } else { 7 };
        let (p, target) = if f < 316 {
            let u = (f - 181) as f32 / 135.;
            (
                vec3(200., 1.75, -27.).lerp(vec3(193.4, 1.75, -33.2), u),
                vec3(200., 4.3, -40.),
            )
        } else if f < 406 {
            g.mode = Mode::Memory;
            g.memory = 5;
            g.trip.found = 3;
            (vec3(188., 1.75, -39.), POINT_GARDEN)
        } else {
            let u = (f - 406) as f32 / 135.;
            (
                vec3(200., 1.75, -59.).lerp(vec3(200., 1.75, -76.), u),
                vec3(200., 5. + 2.3 * u, -89.),
            )
        };
        g.pos = p;
        face(&mut g, target);
    }
    if f < 541 {
        let dir = std::env::var("ICE_CAPTURE").unwrap();
        let i = if f > 180 { f - 1 } else { f };
        c.spawn(Screenshot::image(camera.0.clone()))
            .observe(save_to_disk(format!("{dir}/{i:03}.png")));
    }
    if f == 560 {
        exit.write(AppExit::Success);
    }
}
const POINT_GARDEN: Vec3 = vec3(200., 4., -40.);

// Demonstrate the actual controls, resetting only the starting position between shots.
#[allow(clippy::too_many_arguments)]
pub fn operations(
    mut c: Commands,
    mut n: Local<u32>,
    mut frame: ResMut<DemoFrame>,
    camera: Res<CameraImage>,
    mut g: ResMut<Game>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    cast: Res<combat::Cast>,
    mut exit: MessageWriter<AppExit>,
) {
    *n += 1;
    keys.reset_all();
    mouse.reset_all();
    let Some(f) = n.checked_sub(64) else { return };
    frame.0 = f;
    if f >= 660 {
        if f == 683 {
            assert!(g.ops.overloaded && g.ops.key && g.ops.power && g.ops.pump == 2);
            eprintln!(
                "Verified breaker, supply cache, chain blast, stairs, key, pump, lift and overload"
            );
            exit.write(AppExit::Success);
        }
        return;
    }
    if matches!(f, 63 | 133 | 215 | 317 | 412) {
        g.notice_time = 0.;
    }
    match f {
        0 => {
            *g = Game {
                mode: Mode::Live,
                pos: vec3(3.4, 1.75, 53.33),
                encounters: 255,
                ..default()
            };
        }
        63 => {
            assert!(g.ops.power);
            g.pos = vec3(0., 1.75, 62.);
        }
        133 => {
            assert_eq!(g.field.intact & 1, 0);
            g.pos = vec3(2., 1.75, 44.);
            combat::spawn(&mut c, &cast, Kind::Sentinel, vec3(7.75, 1.75, 38.), 2);
        }
        215 => {
            assert_eq!(g.field.intact & 12, 0);
            assert_eq!(g.kills, 1);
            assert_eq!(g.hp, 100);
            g.pos = vec3(196., 1.75, 12.);
            g.trip.entered = 31;
            g.signals = 7;
        }
        317 => {
            assert!(g.ops.key);
            assert!(g.pos.y > 4.8);
            g.trip.found = 1;
            g.pos = vec3(192., 1.75, -45.68);
        }
        412 => {
            assert_eq!(g.ops.pump, 2);
            g.trip.found = 7;
            g.pos = ops::LIFT.with_y(1.75);
        }
        _ => {}
    }
    match f {
        0..=62 => {
            face(&mut g, ops::SWITCH);
            if f == 23 {
                keys.press(KeyCode::KeyQ);
            }
            if f > 30 {
                g.yaw = (f - 30) as f32 * 0.026;
            }
        }
        63..=132 => {
            face(&mut g, objects::MAP[0].center());
            if (82..=88).contains(&f) {
                mouse.press(MouseButton::Left);
            }
        }
        133..=214 => {
            face(&mut g, objects::MAP[3].center());
            if (157..=163).contains(&f) {
                mouse.press(MouseButton::Left);
            }
        }
        215..=316 => {
            g.yaw = 0.;
            g.pitch = 0.1;
            if (229..=267).contains(&f) {
                keys.press(KeyCode::KeyW);
            }
            if f >= 260 {
                face(&mut g, ops::KEY);
            }
            if f == 282 {
                keys.press(KeyCode::KeyQ);
            }
        }
        317..=411 => {
            face(&mut g, ops::PUMP);
            if f == 343 || f == 378 {
                keys.press(KeyCode::KeyQ);
            }
        }
        412..=511 => {
            g.yaw = -1.28 * (1. - ((f as f32 - 472.) / 39.).clamp(0., 1.));
            g.pitch = -0.08;
            if f == 426 {
                keys.press(KeyCode::KeyQ);
            }
        }
        _ => {
            g.yaw = 0.;
            if f < 533 {
                keys.press(KeyCode::KeyW);
            }
            face(&mut g, ops::REGULATOR);
            if (555..=615).contains(&f) {
                keys.press(KeyCode::KeyQ);
            }
        }
    }
    let dir = std::env::var("ICE_CAPTURE").unwrap();
    c.spawn(Screenshot::image(camera.0.clone()))
        .observe(save_to_disk(format!("{dir}/{f:03}.png")));
}

// A pass through every district center, plus route selection on both maps.
pub fn districts(
    mut c: Commands,
    mut n: Local<u32>,
    mut g: ResMut<Game>,
    camera: Res<CameraImage>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut exit: MessageWriter<AppExit>,
) {
    *n += 1;
    keys.reset_all();
    let Some(frame) = n.checked_sub(55) else {
        return;
    };
    let dir = std::env::var("ICE_CAPTURE").unwrap();
    let tour = std::env::var_os("ICE_TOUR").is_some();
    let length = if tour { 68 } else { 11 };
    let id = (frame / length) as usize;
    let t = frame % length;
    if id >= 21 {
        if id == 21 && t == 0 && !tour {
            g.pos = level::START;
        }
        if !tour && frame < 21 * length + 7 {
            keys.press(KeyCode::Tab);
            if t == 1 {
                keys.press(KeyCode::KeyM);
            }
            if t == 2 {
                keys.press(KeyCode::ArrowRight);
            }
            if t == 3 {
                assert!(g.net.goal.is_some());
            }
            if t == 4 {
                keys.press(KeyCode::Backspace);
            }
            if t == 5 {
                assert!(g.net.goal.is_none());
            }
        }
        let elapsed = frame - 21 * length;
        if tour {
            if elapsed > 22 {
                exit.write(AppExit::Success);
            }
            return;
        }
        if elapsed < 8 {
            return;
        }
        if let Some(id) = (0..21).find(|&i| g.net.active & (1 << i) == 0) {
            assert!(elapsed < 1600, "Timed out on district {id}");
            g.pos = district::waypoint(&g, id);
            if let Some(slot) = district::fuse(&g, id) {
                g.field.hit(slot, 9);
                g.pos = district::target(id);
            } else if g.net.holding.is_none()
                && (district::job(id) != district::Job::Sync || district::on_beat(&g))
            {
                keys.press(KeyCode::KeyQ);
            }
            return;
        }
        match g.net.goal {
            None if g.net.seen == u32::MAX => {
                assert_eq!((g.net.count(false), g.net.count(true)), (12, 9));
                g.net.seen = 0;
                g.net.goal = Some(12);
                keys.press(KeyCode::KeyQ);
            }
            None if g.net.seen == 0 => {
                assert_eq!(district::near(&g), Some(12));
                g.net.seen = 1;
                keys.press(KeyCode::KeyQ);
            }
            None if g.net.seen == 1 => {
                assert_eq!(level::zone(g.pos), "LAST PLATFORM");
                g.pos = district::target(0);
                g.net.seen = 2;
                g.net.goal = Some(10);
                keys.press(KeyCode::KeyQ);
            }
            None if g.net.seen == 2 => {
                assert_eq!(district::near(&g), Some(10));
                g.net.seen = 3;
                keys.press(KeyCode::KeyQ);
            }
            _ => {
                assert_eq!(level::zone(g.pos), "NAVE");
                eprintln!(
                    "Verified 21 district objectives, atlas controls, two jumps and both returns."
                );
                exit.write(AppExit::Success);
            }
        }
        return;
    }
    if frame == 0 {
        g.mode = Mode::Live;
        g.net.seen = u32::MAX;
        g.net.last_floor = 7;
        g.ops.power = true;
        g.ops.key = true;
        g.encounters = 255;
        g.trip.entered = 31;
    }
    let f = t as f32 / length as f32;
    let center = district::origin(id);
    let indoors = district::enclosed(id);
    let (eye, focus) = match id {
        1 => service::VIEW,
        2 => housing::VIEW,
        12 => flood::VIEW,
        13 => tower::VIEW,
        3 => (vec3(-11.5, 1.75, 0.), vec3(0., 7.4, 0.)),
        7 => (vec3(-16., 1.75, 0.), vec3(1., 4.8, 0.)),
        9 => (vec3(0.84, 1.75, -13.), vec3(0., 6.4, 0.)),
        11 => (vec3(-13., 1.75, 0.), vec3(0., 5., 0.)),
        17 => (vec3(16., 1.75, 0.), vec3(-1., 4.8, 0.)),
        _ => {
            let (eye, focus) = if indoors {
                (vec3(0., 1.75, -9.), vec3(0., 6., 0.))
            } else {
                (vec3(0., 1.75, -17.), vec3(0., 9., 0.))
            };
            let mut best = eye;
            let mut score = f32::INFINITY;
            for x in -6..=6 {
                for z in -7..=7 {
                    let mut point = vec3(4. * x as f32, 1.75, 4. * z as f32);
                    point.y += district::height(center + point);
                    if district::glyph(id, ivec2(x, z)) == b'.'
                        && level::visible(center + point, center + focus, g.access().bare())
                        && point.distance(eye) < score
                    {
                        best = point;
                        score = point.distance(eye);
                    }
                }
            }
            (best, focus)
        }
    };
    let from = eye + vec3(f * 1.55 - 0.77, 0., (f - 0.5) * 0.52);
    g.pos = center + from;
    assert_eq!(
        district::index(level::cell(g.pos)),
        Some(id),
        "Tour camera in wall, {from}"
    );
    face(&mut g, center + focus);
    let path = if tour {
        Some(format!("{frame:04}.png"))
    } else if t == 6 {
        Some(format!("area{id:02}.png"))
    } else if matches!(id, 1 | 13) && t == 8 {
        keys.press(KeyCode::Tab);
        Some(format!("atlas{id}.png"))
    } else {
        None
    };
    if let Some(name) = path {
        c.spawn(Screenshot::image(camera.0.clone()))
            .observe(save_to_disk(format!("{dir}/{name}")));
    }
}

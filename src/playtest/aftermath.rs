//! Fire the last shot with a live escort and incoming projectile, then
//! exercise both outcomes through the normal controls and camera systems.
use super::*;

#[derive(Default)]
pub enum Step {
    #[default]
    Stage,
    Aim,
    Clear(u32),
    Offline,
    Retry,
    Approach,
    Decide,
    Skip,
    Won(u32),
    Restart,
}

#[allow(clippy::too_many_arguments)]
pub fn capture(
    mut c: Commands,
    mut run: Local<Run>,
    mut step: Local<Step>,
    camera: Res<CameraImage>,
    mut exit: MessageWriter<AppExit>,
    mut g: ResMut<Game>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut mouse: ResMut<ButtonInput<MouseButton>>,
    cast: Res<combat::Cast>,
    mut enemies: Query<(&mut Enemy, &Transform)>,
    // A bolt has a bright core and tail. Other sparks have no children.
    bolts: Query<Entity, (With<Spark>, With<Children>)>,
) {
    keys.reset_all();
    mouse.reset_all();
    run.frame += 1;
    if run.frame < 60 {
        return;
    }
    assert!(run.frame < 570, "Timed out during post-boss regression");
    let erase = run.restarted;
    let arena = vec3(0., 1.75, 9.);
    *step = match *step {
        Step::Stage => {
            run.target = camera.0.clone();
            *g = Game {
                mode: Mode::Live,
                pos: arena,
                hp: 1,
                signals: 7,
                encounters: u8::MAX,
                boss_hp: 1,
                ..default()
            };
            g.ops.power = true;
            g.net.active = 3;
            g.trip.found = 7;
            combat::spawn(&mut c, &cast, Kind::Sentinel, vec3(7., 1.8, 2.), 0);
            combat::spawn(&mut c, &cast, Kind::Warden, vec3(0., 3.28, -1.), 3);
            Step::Aim
        }
        Step::Aim => {
            let (mut boss, pose) = enemies
                .iter_mut()
                .find(|(e, _)| e.kind == Kind::Warden)
                .unwrap();
            boss.hp = 1;
            face(&mut g, pose.translation);
            if bolts.is_empty() {
                return;
            }
            assert_eq!(enemies.iter().count(), 2);
            mouse.press(MouseButton::Left);
            Step::Clear(0)
        }
        Step::Clear(age) => {
            assert!(g.mode == Mode::Live && g.cleared && g.boss_hp == 0);
            assert_eq!(g.pos, arena);
            if age < 30 {
                if age == 12 {
                    run.snap(&mut c, "WardenDown");
                }
                *step = Step::Clear(age + 1);
                return;
            }
            assert!(enemies.is_empty() && bolts.is_empty());
            // Inject a death after the confirmed victory to test both retry keys.
            g.hp = 0;
            g.mode = Mode::Dead;
            mouse.press(MouseButton::Left);
            Step::Offline
        }
        Step::Offline => {
            assert!(g.mode == Mode::Dead, "a stray click skipped OFFLINE");
            keys.press(if erase { KeyCode::KeyR } else { KeyCode::Enter });
            Step::Retry
        }
        Step::Retry => {
            assert!(g.mode == Mode::Live && g.ops.power && g.cleared);
            assert_eq!(g.pos, level::POD_CHECKPOINT);
            assert_eq!(
                (g.hp, g.signals, g.net.active, g.trip.found),
                (100, 7, 3, 7)
            );
            run.snap(&mut c, "PodCheckpoint");
            Step::Approach
        }
        Step::Approach => {
            assert!(g.mode == Mode::Live && enemies.is_empty() && g.cleared);
            face(&mut g, level::NODES[3]);
            if g.nearby() != Some(3) {
                keys.press(KeyCode::KeyW);
                return;
            }
            keys.press(KeyCode::KeyQ);
            Step::Decide
        }
        Step::Decide => {
            assert!(g.mode == Mode::Choice);
            keys.press(if erase {
                KeyCode::Digit2
            } else {
                KeyCode::Digit1
            });
            Step::Skip
        }
        Step::Skip => {
            assert!(g.mode == Mode::Film(SceneId::Ending));
            keys.press(KeyCode::Enter);
            Step::Won(0)
        }
        Step::Won(age) => {
            assert!(g.mode == Mode::Won && g.cleared && g.ops.power);
            assert_eq!(g.saved, !erase);
            match age {
                2 => keys.press(KeyCode::Enter),
                4 => mouse.press(MouseButton::Left),
                6 => run.snap(&mut c, if erase { "Erase" } else { "Transmit" }),
                24 => {
                    keys.press(KeyCode::KeyR);
                    *step = Step::Restart;
                    return;
                }
                _ => {}
            }
            Step::Won(age + 1)
        }
        Step::Restart => {
            assert!(g.mode == Mode::Film(SceneId::Arrival) && !g.ops.power && !g.cleared);
            assert_eq!(g.pos, level::START);
            if erase {
                eprintln!(
                    "Verified Warden kill under fire, both pod retries, both endings, stray inputs and explicit replay."
                );
                exit.write(AppExit::Success);
                return;
            }
            keys.press(KeyCode::Space);
            run.restarted = true;
            Step::Stage
        }
    };
}

// Run twice with one capture folder. Only the first process presses F2.
// The next must load the same checkpoint from the scratch directory.
pub fn recovery(
    mut c: Commands,
    mut run: Local<Run>,
    g: Res<Game>,
    camera: Res<CameraImage>,
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut exit: MessageWriter<AppExit>,
) {
    keys.reset_all();
    run.frame += 1;
    let mut snap = |run: &mut Run, name| {
        run.target = camera.0.clone();
        run.snap(&mut c, name);
    };
    let step = run.frame;
    if step == 1 {
        run.restarted = g.ops.power;
    }
    if !run.restarted {
        match step {
            50 => snap(&mut run, "Title"),
            52 => keys.press(KeyCode::F2),
            56 => {
                assert_eq!(g.recovery_tape, Some(false));
                snap(&mut run, "Recovery");
            }
            61 => keys.press(KeyCode::KeyT),
            63 => keys.press(KeyCode::Digit1),
            _ => (),
        }
    }
    match step {
        69 => {
            assert!(g.mode == Mode::Title && g.cleared && g.trip.rescued && g.signals == 7);
            snap(&mut run, "Continue");
        }
        74 => keys.press(KeyCode::Enter),
        78 => {
            assert!(g.mode == Mode::Live && g.cleared && g.boss_hp == 0 && g.ops.power);
            assert_eq!(g.pos, level::POD_CHECKPOINT);
            snap(&mut run, "Restored");
        }
        80..=141 => keys.press(KeyCode::KeyW),
        145 => {
            assert_eq!(g.nearby(), Some(3));
            snap(&mut run, "LastPod");
        }
        148 => keys.press(KeyCode::KeyQ),
        160 => {
            assert!(g.mode == Mode::Choice);
            eprintln!(
                "Mara choice available after {}",
                if run.restarted {
                    "disk resume"
                } else {
                    "F2 recovery"
                }
            );
            exit.write(AppExit::Success);
        }
        _ => (),
    }
}

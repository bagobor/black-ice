use super::*;
const CYAN: Color = Color::srgb(0.19, 0.97, 1.);
const RED: Color = Color::srgb(1., 0.14, 0.26);
const WHITE: Color = Color::srgb(0.93, 0.96, 1.);
const INK: Color = Color::srgb(0.012, 0.017, 0.048);
#[derive(Component, PartialEq, Copy, Clone)]
pub enum Part {
    Shade,
    Brand,
    Heading,
    Prompt,
    Help,
    Goal,
    Life,
    Dash,
    Count,
    Zone,
    Task,
    Weapon,
    Swap,
    Boost,
    LogCount,
    Route,
    Threat(usize),
    Subtitle,
    ActionShade,
    Dialogue,
    Hint,
    Boss,
    BossMeter,
    Aim,
    Flash,
    Kill,
    Bar(usize),
    Track,
}
fn rect(x: f32, y: f32, w: f32, h: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: percent(x),
        top: percent(y),
        width: percent(w),
        height: percent(h),
        ..default()
    }
}
pub fn init(mut c: Commands, mut fonts: ResMut<Assets<Font>>) {
    c.spawn((
        ZIndex(-5),
        rect(0., 0., 100., 100.),
        BackgroundGradient::from(RadialGradient::new(
            UiPosition::CENTER,
            RadialGradientShape::FarthestCorner,
            vec![
                ColorStop::auto(INK.with_alpha(0.)),
                ColorStop::auto(INK.with_alpha(0.)),
                ColorStop::auto(INK.with_alpha(0.07)),
                ColorStop::auto(INK.with_alpha(0.69)),
            ],
        )),
    ));
    let bold = std::fs::read("/System/Library/Fonts/Supplemental/Arial Black.ttf")
        .ok()
        .map(|b| fonts.add(Font::from_bytes(b)));
    c.spawn((
        Part::Flash,
        rect(0., 0., 100., 100.),
        BackgroundColor(Color::NONE),
    ));
    c.spawn((
        Part::Shade,
        ZIndex(-3),
        rect(0., 0., 72., 100.),
        BackgroundGradient::from(LinearGradient::to_right(vec![
            ColorStop::auto(INK),
            ColorStop::auto(INK.with_alpha(0.92)),
            ColorStop::auto(INK.with_alpha(0.81)),
            ColorStop::auto(INK.with_alpha(0.)),
        ])),
    ));
    c.spawn((Part::Brand, rect(6., 19., 3.4, 0.55), BackgroundColor(RED)));
    c.spawn((Part::Prompt, rect(6., 61., 21., 7.3), BackgroundColor(CYAN)));
    c.spawn((
        Part::Track,
        ZIndex(-1),
        rect(3., 91., 19., 1.25),
        BackgroundColor(INK),
    ));
    for i in 0..10 {
        c.spawn((
            Part::Bar(i),
            rect(3. + i as f32 * 1.9, 91., 1.72, 1.25),
            BackgroundColor(CYAN),
        ));
    }
    c.spawn((
        Part::BossMeter,
        rect(33., 10., 34., 0.5),
        BackgroundColor(RED),
    ));
    for (part, x, y, size, col, heavy, s) in [
        (
            Part::Brand,
            10.6,
            17.7,
            1.08,
            RED,
            false,
            "N U L L   /   C A T H E D R A L",
        ),
        (Part::Heading, 5.6, 23., 6.11, WHITE, true, "BLACK ICE"),
        (
            Part::Goal,
            6.,
            42.0,
            1.23,
            WHITE,
            false,
            "Your twin died nine years ago.\nTonight, she called from the cathedral.",
        ),
        (
            Part::Prompt,
            7.3,
            62.8,
            1.33,
            INK,
            true,
            "ENTER   /   BREACH",
        ),
        (
            Part::Help,
            6.,
            80.,
            1.04,
            CYAN,
            false,
            "WASD    MOVE        SPACE    JUMP        SHIFT    DASH",
        ),
        (
            Part::Help,
            6.,
            84.3,
            1.04,
            WHITE,
            false,
            "MOUSE    AIM        LMB    FIRE        E    SHATTER        ESC    PAUSE",
        ),
        (Part::Life, 2.8, 82.8, 3.2, WHITE, true, "100"),
        (Part::Track, 11., 86.2, 1.05, CYAN, false, "INTEGRITY"),
        (Part::Dash, 3., 93.6, 1.04, CYAN, false, "DASH   /   READY"),
        (
            Part::LogCount,
            82.,
            7.65,
            1.02,
            Color::srgb(1., 0.56, 0.83),
            false,
            "",
        ),
        (Part::Count, 82., 4., 1.24, WHITE, true, ""),
        (Part::Zone, 3., 4., 1.36, CYAN, true, ""),
        (Part::Task, 3., 7.9, 1.04, WHITE, false, ""),
        (Part::Weapon, 79., 86.5, 1.52, WHITE, true, ""),
        (
            Part::Swap,
            79.,
            91.,
            1.03,
            CYAN,
            false,
            "1   2   3    /    SWAP",
        ),
        (
            Part::Boost,
            79.,
            81.6,
            1.12,
            Color::srgb(1., 0.72, 0.22),
            true,
            "",
        ),
        (Part::Threat(0), 3., 47., 2.25, RED, true, "<<"),
        (Part::Threat(1), 93., 47., 2.25, RED, true, ">>"),
        (
            Part::Route,
            3.,
            11.6,
            1.03,
            Color::srgb(1., 0.78, 0.29),
            false,
            "",
        ),
        (Part::Dialogue, 0., 73., 1.22, WHITE, false, ""),
        (Part::Hint, 0., 63., 1.27, CYAN, true, ""),
        (Part::Boss, 0., 5.5, 1.23, RED, true, "T H E    W A R D E N"),
        (
            Part::Help,
            6.,
            88.6,
            1.04,
            CYAN,
            false,
            "1  2  3   WEAPONS    Q   LINK    J   JOURNAL    TAB   MAP    M   ATLAS    F   FULLSCREEN",
        ),
    ] {
        let mut font = TextFont::from_font_size(FontSize::Vw(size));
        if heavy && let Some(h) = &bold {
            font.font = h.clone().into();
        }
        c.spawn((
            part,
            ZIndex(2),
            Text::new(s),
            TextShadow {
                offset: vec2(0.6, 1.1),
                color: if part == Part::Prompt {
                    Color::NONE
                } else {
                    INK.with_alpha(0.85)
                },
            },
            TextLayout::justify(
                if matches!(part, Part::Dialogue | Part::Hint | Part::Boss) {
                    Justify::Center
                } else {
                    Justify::Left
                },
            ),
            font,
            TextColor(col),
            Node {
                position_type: PositionType::Absolute,
                left: percent(x),
                width: if x == 0. { percent(100.) } else { Val::Auto },
                top: percent(y),
                ..default()
            },
        ));
    }
    c.spawn((
        Part::Subtitle,
        rect(23., 71.95, 54., 4.9),
        BackgroundColor(INK.with_alpha(0.73)),
    ));
    c.spawn((
        Part::ActionShade,
        rect(29., 61.6, 42., 5.35),
        BackgroundColor(INK.with_alpha(0.78)),
    ));
    for i in 0..4 {
        let angle = std::f32::consts::FRAC_PI_2 * (i as f32 + 0.5);
        c.spawn((
            Part::Kill,
            rect(
                49.93 + angle.cos() * 1.02,
                49.41 + angle.sin() * 1.81,
                0.14,
                1.18,
            ),
            UiTransform::from_rotation(Rot2::radians(angle + std::f32::consts::FRAC_PI_2)),
            BackgroundColor(RED),
        ));
    }
    for (x, y, w, h) in [
        (49.91, 49.84, 0.18, 0.32),
        (48.86, 49.89, 0.62, 0.22),
        (50.52, 49.89, 0.62, 0.22),
        (49.93, 48., 0.14, 1.1),
        (49.93, 50.9, 0.14, 1.1),
    ] {
        c.spawn((Part::Aim, rect(x, y, w, h), BackgroundColor(WHITE)));
    }
}
fn story(g: &Game) -> &'static str {
    match g.mode {
        Mode::Title if g.recovery_tape == Some(true) => {
            "Choose what you did at the Belfry.\n1   Sent the names\n2   Cut the feed\n\nT   Hidden tape    FOUND"
        }
        Mode::Title if g.recovery_tape == Some(false) => {
            "Choose what you did at the Belfry.\n1   Sent the names\n2   Cut the feed\n\nT   Hidden tape    NOT FOUND"
        }
        Mode::Title if g.cleared => {
            "The Warden is gone. Mara is waiting.\nWalk to the pod under the red eclipse and press Q.\n\nR   Start a new run"
        }
        Mode::Title if g.ops.power => "Resume from your last checkpoint.\n\nR   Start a new run",
        Mode::Title => {
            "Your twin Mara died nine years ago. Tonight, she called.\n\nRecover both halves of her call inside the cathedral.\n\nF2   Restore an old Warden victory"
        }
        Mode::Pause => {
            "Pulse interrupts a charging enemy. Nova hits groups.\nShatter with E or collect cyan drops to refill Arc.\nGold rooftop caches boost damage for 10 seconds.\n\nR starts a new run."
        }
        Mode::Dead if g.cleared => {
            "The Warden is gone. Your progress is safe.\nReconnect at the last pod in the Null Core."
        }
        Mode::Dead if g.in_transit() => {
            "The signal dropped. Your recordings are safe.\nPress Enter to return to the last checkpoint."
        }
        Mode::Dead if g.open() && g.trip.found == 7 => {
            "Line 09 is complete. The gate is open.\nReconnect on the Causeway to face the Warden."
        }
        Mode::Dead if g.signals & 3 != 0 => {
            "Your last signal survived.\nReconnect at the nave with your memories intact."
        }
        Mode::Dead if g.ops.power => "Intake power is on.\nReconnect at the entrance to the nave.",
        Mode::Dead => "The line went dead.\nRecover a signal to set a checkpoint in the nave.",
        Mode::Memory | Mode::Journal => match g.memory {
            0 => {
                "MARA   /   ARCHIVE\nThey asked me to read our old bedtime story.\nNow every pod calls out in my voice.\n\nSignal saved. Integrity restored."
            }
            1 => {
                "MARA   /   CHOIR\nThe Warden taught them every word I know.\nAsk for something I never said aloud.\n\nSignal saved. Integrity restored."
            }
            4 => {
                "DISPATCH   /   09:17:03\nME, AT DISPATCH    \"Copy my sister first.\"\nMARA, CONDUCTOR    \"All of us. Or none.\"\n\n46 passenger files copied. Names missing."
            }
            5 => {
                "IVO   /   SEAT 14A\nMara told us a story while the carriage filled\nwith smoke. She stopped before the last page.\n\nShe said you always read that part."
            }
            6 => {
                "MARA   /   PRIVATE CHANNEL\nThe Warden stripped our names off the files.\nI hid them here, one in each blossom.\n\nRing the bell so our families know."
            }
            9 => {
                "SYL   /   SHIFT 01   /   INTAKE\nI wired the exit to the amber lever. Pull it.\nMy key is on the west stairs at the station.\n\nRed cells burst. Blue crates hold supplies."
            }
            10 => {
                "SYL   /   SHIFT 02   /   LAST PLATFORM\nThe Warden froze all forty-six names.\nMara hid them in the garden. Take the cover off\nthe northwest pump and pull the rotor free."
            }
            11 => {
                "SYL   /   LAST SHIFT   /   GLASS GARDEN\nI locked the tower before he took my voice.\nRide the west lift. Hold Q at the regulator.\n\nIf Ivo answers, tell him I kept his seat."
            }
            8 if g.trip.rescued && g.ops.logs == 7 => {
                "46 OF 46   /   DELIVERED\nThe last operator answers on the emergency band.\nSyl is still here. So is Ivo.\n\nTwo voices read the last page together."
            }
            8 if g.trip.rescued => {
                "46 OF 46   /   DELIVERED\nA woman answered before the bell went quiet.\n\"Ivo? I've kept your seat at the table.\"\n\nMara's line is still open."
            }
            8 => {
                "TRANSMITTER   /   DISCONNECTED\nThe names vanish from the display.\nFor a moment, a small handprint clouds the glass.\n\nMara's line is still open."
            }
            _ => {
                "COLD STORAGE   /   ORIGINAL TAPE\nRemember our secret knock? Twice, then once.\nThat's how you'll know which voice is mine.\n\nYou pocket the tape."
            }
        },
        Mode::Bell => {
            "The bell can send all 46 names to their families.\nThe Warden will hear it too.\n\n1   Defend the gold ring for eight seconds.\n2   Cut the feed and go straight to Mara."
        }
        Mode::Choice if g.trip.rescued => {
            "With the other voices gone, I hear Mara clearly.\nThis time she wants me to choose for her alone.\n\nTake her copy home or let her rest."
        }
        Mode::Choice if g.signals & 4 != 0 => {
            "A thousand voices beg you to take them home.\nUnder the noise you hear two knocks. Then one.\n\nYou can isolate Mara's voice or erase the entire choir."
        }
        Mode::Choice => {
            "A thousand voices beg you to take them home.\nAll of them sound like Mara.\n\nYou have room for one transmission."
        }
        Mode::Won if g.trip.rescued && !g.saved => {
            "We carved 46 names into the station wall.\nI added a forty-seventh beside them.\n\nThis time I stayed to read the last page."
        }
        Mode::Won if g.trip.rescued && g.signals & 4 != 0 => {
            "I knock twice on the radio. Mara knocks back.\nMara and I finish the story on the air.\n\nForty-six houses leave their lights on."
        }
        Mode::Won if g.trip.rescued => {
            "Mara's voice fills the kitchen.\nShe reads the same page every night at 9:17.\n\nI keep waiting for her to turn it."
        }
        Mode::Won if !g.saved => {
            "The pods fall silent, one row at a time.\nYour phone rings on the way out.\n\nThis time you let it ring."
        }
        Mode::Won if g.signals & 4 != 0 => {
            "You send a single voice through the line.\nAt home, the old radio crackles.\n\nIt's your turn to read tonight."
        }
        Mode::Won => {
            "You carry the loudest voice home.\nAt midnight every phone on your street rings.\n\nA thousand children answer in unison."
        }
        Mode::Live | Mode::Film(_) => "",
    }
}
fn task(g: &Game) -> &'static str {
    if let Some(text) = district::task(g) {
        return text;
    }
    if let Some(text) = g.ops.task(g) {
        return text;
    }
    if g.in_transit() {
        return g.trip.task();
    }
    match g.signals & 3 {
        0 if g.encounters & 2 != 0 && g.kills < 2 => "1   Pulse interrupts charged attacks",
        0 => "Find both signals   /   TAB map",
        1 => "Read the violet signal   /   TAB map",
        2 => "Read the amber signal   /   TAB map",
        _ if g.shield => "Cross the arena   /   TAB map",
        _ if g.cleared => "Q at Mara's pod under the red eclipse",
        _ if g.boss_hp > 0 => "Destroy the Warden",
        _ => "Enter the Null Core   /   TAB map",
    }
}
#[allow(clippy::type_complexity)]
pub fn update(
    g: Res<Game>,
    cam: Single<&Transform, With<Camera3d>>,
    foes: Query<(&Enemy, &Transform)>,
    waves: Query<(&combat::hunt::Wave, &Transform)>,
    mut ui: Query<(
        &Part,
        &mut Visibility,
        Option<&mut Text>,
        Option<&mut BackgroundColor>,
        &mut Node,
        Option<&mut TextColor>,
    )>,
) {
    let live = g.mode == Mode::Live;
    let mut edges = [false; 2];
    let mut warning = None;
    for (foe, pose) in &foes {
        if !foe.winding_up() {
            continue;
        }
        warning = foe.warning(g.pos).or(warning);
        let d = cam.rotation.inverse() * (pose.translation - cam.translation);
        if d.z >= 0. || d.x.abs() > -d.z * 1.25 {
            edges[usize::from(d.x >= 0.)] = true;
        }
    }
    if waves
        .iter()
        .any(|(w, t)| w.approaching(t.translation, g.pos))
    {
        warning = Some("JUMP NOW");
    }
    let link = g.nearby();
    let relay = district::near(&g);
    let route = district::guide(&g);
    let action = g.ops.action(&g);
    let weapon_color = [
        CYAN,
        Color::srgb(1., 0.63, 0.21),
        Color::srgb(0.86, 0.53, 1.),
    ][g.weapon];
    for (part, mut vis, text, bg, mut node, col) in &mut ui {
        let show = !matches!(g.mode, Mode::Film(_))
            && match part {
                Part::Help => matches!(g.mode, Mode::Title | Mode::Pause),
                Part::Goal | Part::Shade | Part::Heading | Part::Brand | Part::Prompt => !live,
                Part::Bar(i) => live && g.hp > *i as i32 * 10,
                Part::Threat(i) => live && edges[*i],
                Part::Route => live && route.is_some() && relay.is_none(),
                Part::Boost => live && g.boost > 0.,
                Part::Boss | Part::BossMeter => live && (g.boss_hp > 0 || g.trip.broadcast),
                Part::Dialogue | Part::Subtitle => live && g.notice_time > 0.,
                Part::ActionShade => {
                    live && (link == Some(3) || action.is_some() || relay.is_some())
                }
                Part::Hint => {
                    live && (relay.is_some()
                        || action.is_some()
                        || link.is_some()
                        || g.shield
                        || warning.is_some()
                        || (g.trip.broadcast && !journey::Journey::in_ring(g.pos)))
                }
                Part::Kill => live && g.hit > 0.,
                _ => live,
            };
        *vis = if show {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        if !show {
            continue;
        }
        if *part == Part::BossMeter {
            node.width = percent(
                34. * if g.trip.broadcast {
                    g.trip.elapsed / journey::DURATION
                } else {
                    g.boss_hp as f32 / combat::WARDEN_HP as f32
                },
            );
        }
        if *part == Part::Prompt && bg.is_some() {
            node.width = percent(
                if matches!(g.mode, Mode::Choice | Mode::Bell | Mode::Journal) {
                    39.
                } else {
                    24.
                },
            );
        }
        if let Some(mut bg) = bg {
            match part {
                Part::BossMeter => {
                    bg.0 = if g.shield || g.trip.broadcast {
                        CYAN
                    } else {
                        RED
                    }
                }
                Part::Aim => bg.0 = if g.hit > 0. { weapon_color } else { WHITE },
                Part::Kill => bg.0 = if g.slain > 0. { RED } else { WHITE },
                Part::Flash => bg.0 = RED.with_alpha(g.hurt * g.hurt * 0.69),
                Part::Bar(_) => bg.0 = if g.hp <= 30 { RED } else { CYAN },
                _ => {}
            }
        }
        if matches!(part, Part::Swap | Part::Weapon)
            && let Some(mut col) = col
        {
            col.0 = weapon_color;
        }
        if let Some(mut t) = text {
            let value = match part {
                Part::Brand if g.mode == Mode::Won => {
                    "C A M P A I G N    /    C O M P L E T E".into()
                }
                Part::Brand if g.mode == Mode::Title && g.recovery_tape.is_some() => {
                    "W A R D E N    /    V I C T O R Y".into()
                }
                Part::Brand if g.mode == Mode::Title && g.ops.power => {
                    format!("CHECKPOINT    /    {}", level::zone(g.pos))
                }
                Part::Brand if g.mode == Mode::Journal => format!(
                    "J O U R N A L    /    {:02} OF {:02}",
                    (0..=g.memory).filter(|i| g.has_recording(*i)).count(),
                    (0..=11).filter(|i| g.has_recording(*i)).count()
                ),
                Part::Brand if g.mode == Mode::Memory && g.memory >= 9 => {
                    "L A S T    O P E R A T O R".into()
                }
                Part::Brand if g.in_transit() => "L I N E    0 9    /    R E C O R D I N G".into(),
                Part::Brand => "N U L L   /   C A T H E D R A L".into(),
                Part::Goal => story(&g).into(),
                Part::Heading => match g.mode {
                    Mode::Title if g.recovery_tape.is_some() => "RESTORE",
                    Mode::Title => "BLACK ICE",
                    Mode::Dead => "OFFLINE",
                    Mode::Won => {
                        if g.saved {
                            "UPLINK"
                        } else {
                            "SILENCE"
                        }
                    }
                    Mode::Memory | Mode::Journal => [
                        "ARCHIVE",
                        "CHOIR",
                        "HIDDEN",
                        "THE CALL",
                        "09:17",
                        "IVO",
                        "MARA",
                        "BELL",
                        if g.trip.rescued {
                            "RECEIVED"
                        } else {
                            "CUT OFF"
                        },
                        "LOG 01",
                        "LOG 02",
                        "LOG 03",
                    ][g.memory],
                    Mode::Bell => "BELFRY",
                    Mode::Choice => "THE CALL",
                    _ => "PAUSED",
                }
                .into(),
                Part::Prompt => match g.mode {
                    Mode::Title if g.recovery_tape.is_some() => "ESC   /   BACK",
                    Mode::Title if g.ops.power => "ENTER   /   CONTINUE",
                    Mode::Title => "ENTER   /   BREACH",
                    Mode::Pause => "ENTER   /   RESUME",
                    Mode::Bell => "1    RING BELL       /       2    CUT FEED",
                    Mode::Choice => "1    TRANSMIT       /       2    ERASE",
                    Mode::Journal => "A / D    PAGES         J    CLOSE",
                    Mode::Memory if g.memory < 2 && g.open() => "ENTER   /   BOARD",
                    Mode::Memory if g.memory == 8 => "ENTER   /   CAUSEWAY",
                    Mode::Memory => "ENTER   /   RETURN",
                    Mode::Won => "R   /   NEW RUN",
                    _ => "ENTER   /   RETRY",
                }
                .into(),
                Part::Boost => format!("OVERDRIVE  {:.1}s", g.boost),
                Part::Boss if g.trip.broadcast => {
                    format!("ON AIR    /    {:02} OF 46", g.trip.sent())
                }
                Part::Boss => if g.shield {
                    "SHIELDED    /    TOUCH ONE RELAY"
                } else {
                    "T H E    W A R D E N"
                }
                .into(),
                Part::Swap => format!("1   2   3    /    ARC {}/3", g.arc),
                Part::Zone => level::zone(g.pos).into(),
                Part::Task if g.net.holding.is_some() => format!(
                    "DEFEND   {:.1}s   /   Stay near the beacon",
                    5. - g.net.progress
                ),
                Part::Task => task(&g).into(),
                Part::Route => {
                    let id = route.unwrap();
                    format!(
                        ">  {}   /   {:.0} m",
                        district::NAMES[id],
                        district::waypoint(&g, id).distance(g.pos)
                    )
                }
                Part::LogCount => format!("J   /   LOGS  {} / 3", g.ops.logs.count_ones()),
                Part::Count if district::index(level::cell(g.pos)).is_some() => format!(
                    "RELAYS  {:02}/{:02}",
                    g.net.count(g.in_transit()),
                    district::bounds(g.in_transit()).len()
                ),
                Part::Count if g.in_transit() => {
                    format!("FILES   {}  /  3", g.trip.found.count_ones())
                }
                Part::Count => format!("SIGNALS   {}  /  2", (g.signals & 3).count_ones()),
                Part::Weapon => ["01   PULSE", "02   NOVA", "03   ARC"][g.weapon].into(),
                Part::Dialogue => g.notice.into(),
                Part::Hint if warning.is_some() => warning.unwrap().into(),
                Part::Hint if relay.is_some() => district::prompt(&g, relay.unwrap()).into(),
                Part::Hint if action.is_some() => action.unwrap().prompt(&g),
                Part::Hint if g.trip.broadcast => "RETURN TO THE GOLD RING".into(),
                Part::Hint if link == Some(7) => "Q    /    ANSWER THE BELL".into(),
                Part::Hint if link == Some(4) => "Q    /    PLAY DISPATCH TAPE".into(),
                Part::Hint if g.in_transit() => "Q    /    HEAR MEMORY".into(),
                Part::Hint => if g.shield && !g.relay_ready {
                    "STEP OFF THE RELAY"
                } else if g.shield {
                    "WEST   /   HEAL          EAST   /   OVERDRIVE"
                } else if link == Some(3) {
                    "Q    /    ANSWER MARA"
                } else {
                    "Q    /    READ SIGNAL"
                }
                .into(),
                Part::Life => format!("{:03}", g.hp),
                Part::Dash => {
                    if g.dash > 0. {
                        format!("DASH   /   {:.1} s", g.dash)
                    } else {
                        "DASH   /   READY".into()
                    }
                }
                _ => continue,
            };
            if t.0 != value {
                t.0 = value;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn three_distinct_endings_per_belfry_choice() {
        let ending = |saved, signals| {
            story(&Game {
                mode: Mode::Won,
                saved,
                signals,
                ..default()
            })
        };
        assert_ne!(ending(true, 3), ending(true, 7));
        assert_ne!(ending(true, 3), ending(false, 3));
        assert_ne!(ending(true, 7), ending(false, 7));
        assert_eq!(ending(false, 7), ending(false, 3));
        let mut texts = std::collections::HashSet::new();
        for rescued in [false, true] {
            for (saved, signals) in [(true, 3), (true, 7), (false, 3)] {
                let g = Game {
                    trip: journey::Journey {
                        rescued,
                        ..default()
                    },
                    mode: Mode::Won,
                    saved,
                    signals,
                    ..default()
                };
                assert!(texts.insert(story(&g)));
            }
        }
    }
}

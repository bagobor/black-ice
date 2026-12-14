use super::*;
use Kind::*;

fn encounter(c: &mut Commands, cast: &combat::Cast, group: &[(Kind, i32, i32)]) {
    for (i, &(kind, x, z)) in group.iter().enumerate() {
        combat::spawn(c, cast, kind, level::world(ivec2(x, z)), i);
    }
}

pub fn advance(
    mut c: Commands,
    mut g: ResMut<Game>,
    a: Res<AssetServer>,
    cast: Res<combat::Cast>,
    time: Res<Time>,
) {
    if !g.running() {
        return;
    }
    if district::encounter(&mut g, &mut c, &cast, &a, time.delta_secs().min(0.05)) {
        return;
    }
    if g.in_transit() {
        journey::advance(&mut c, &mut g, &a, &cast, time.delta_secs().min(0.05));
        return;
    }
    let p = g.pos;
    if p.z < 53. && g.encounters & 1 == 0 {
        g.encounters |= 1;
        g.scare = 1.05;
        sound(&mut c, &a, "whisper.ogg");
        g.notify("MARA    /    You came back. I knew you would.", 3.);
    }
    if p.z < 42. && g.encounters & 2 == 0 {
        g.encounters |= 2;
        encounter(
            &mut c,
            &cast,
            &[(Sentinel, 0, 8), (Hound, 2, 10), (Hound, -2, 9)],
        );
        sound(&mut c, &a, "growl.ogg");
    }
    // Bridge guards engage first. Delay the interior ambush after a rough crossing.
    for wing in 0..2 {
        let west = wing == 0;
        let depth = if west { -p.x } else { p.x };
        let flag = 4 << wing;
        if depth > 19. && g.encounters & flag == 0 {
            g.encounters |= flag;
            g.reinforcements[wing] = Some(g.clock);
            if west {
                encounter(&mut c, &cast, &[(Hound, -7, 9), (Sentinel, -10, 10)]);
                g.notify("ARCHIVE    /    Recover the amber signal", 3.);
                sound(&mut c, &a, "growl.ogg");
            } else {
                encounter(&mut c, &cast, &[(Oracle, 8, 9), (Hound, 9, 11)]);
                g.notify("CHOIR    /    Recover the violet signal", 3.);
                sound(&mut c, &a, "whisper.ogg");
            }
        }
        if let Some(start) = g.reinforcements[wing]
            && depth > 28.
            && p.z < 47.
            && ready(g.clock - start, g.hp, g.hurt)
        {
            g.reinforcements[wing] = None;
            let group = if west {
                [(Oracle, -10, 6), (Hound, -8, 7)]
            } else {
                [(Sentinel, 11, 8), (Oracle, 8, 6)]
            };
            for (i, (kind, x, z)) in group.into_iter().enumerate() {
                let spawn = level::world(ivec2(x, z));
                let fallback = level::world(ivec2(if west { -11 } else { 11 }, 10));
                combat::spawn(
                    &mut c,
                    &cast,
                    kind,
                    if spawn.distance(p) < 3.8 {
                        fallback
                    } else {
                        spawn
                    },
                    i,
                );
            }
            sound(&mut c, &a, if west { "whisper.ogg" } else { "growl.ogg" });
        }
    }
    if g.open() && !g.cleared && p.z < 12. && g.encounters & 16 == 0 {
        g.encounters |= 16;
        g.boss_hp = combat::WARDEN_HP;
        encounter(
            &mut c,
            &cast,
            &[(Warden, 0, -1), (Sentinel, -2, 0), (Hound, 2, 1)],
        );
        g.start_scene(SceneId::Warden);
    }
    if g.shield
        && let Some(choice) = choose_relay(&mut g)
    {
        encounter(&mut c, &cast, &[(Hound, 2, -2), (Oracle, -2, -2)]);
        sound(&mut c, &a, "boss.ogg");
        g.notify(
            if choice == 0 {
                "SHIELD DOWN    /    Integrity restored"
            } else {
                "SHIELD DOWN    /    Overdrive for 10 seconds"
            },
            2.2,
        );
    }
    if p.z < 20. && !g.open() && g.encounters & 64 == 0 {
        g.encounters |= 64;
        g.notify(
            "GATE SEALED    /    Find both signals. Hold TAB for the map.",
            4.,
        );
        sound(&mut c, &a, "whisper.ogg");
    }
    if p.z > 51. && p.x < -9. && p.x > -20. && g.encounters & 128 == 0 {
        g.encounters |= 128;
        g.notify("COLD STORAGE    /    An unlisted recording", 3.);
        sound(&mut c, &a, "whisper.ogg");
    }
}

fn ready(elapsed: f32, hp: i32, hurt: f32) -> bool {
    elapsed > 6. || (hurt <= 0. && elapsed >= if hp < 45 { 4.5 } else { 1.35 })
}
fn choose_relay(g: &mut Game) -> Option<usize> {
    if !g.shield {
        return None;
    }
    let Some(i) = relay::PADS
        .iter()
        .position(|p| p.xz().distance(g.pos.xz()) < 1.8)
    else {
        g.relay_ready = true;
        return None;
    };
    if !g.relay_ready {
        return None;
    }
    g.shield = false;
    g.arc = 3;
    g.dash = 0.;
    if i == 0 {
        g.hp = 100;
    } else {
        g.boost = 10.;
    }
    Some(i)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn crossing_under_pressure_delays_reinforcements() {
        assert!(ready(2., 90, 0.));
        assert!(!ready(2., 25, 0.));
        assert!(!ready(2., 90, 0.2));
        assert!(ready(6.1, 25, 0.2));
    }
    #[test]
    fn only_one_relay_can_be_taken_and_camping_never_breaks_the_shield() {
        for choice in 0..2 {
            let mut g = Game {
                shield: true,
                hp: 23,
                arc: 0,
                pos: vec3(0., 1.75, 11.),
                ..default()
            };
            g.pos = relay::PADS[choice].with_y(1.75);
            assert_eq!(choose_relay(&mut g), None);
            g.pos = vec3(0., 1.75, 10.);
            assert_eq!(choose_relay(&mut g), None);
            g.pos = relay::PADS[choice].with_y(1.75);
            assert_eq!(choose_relay(&mut g), Some(choice));
            assert_eq!(g.arc, 3);
            assert_eq!(
                (g.hp, g.boost),
                if choice == 0 { (100, 0.) } else { (23, 10.) }
            );
            g.pos = relay::PADS[1 - choice];
            assert_eq!(choose_relay(&mut g), None);
        }
    }
}

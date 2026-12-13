//! Six parts of one performance. Keep a brief chase going around corners,
//! but let the music breathe when nothing can see the player.
use super::*;
mod stream;
const FILES: [&str; 6] = [
    "music.ogg",
    "glass.ogg",
    "voices.ogg",
    "pulse.ogg",
    "pursuit.ogg",
    "iron.ogg",
];

#[derive(Resource, Default)]
struct Mix([f32; 6]);
#[derive(Component)]
pub struct Drone;

pub fn install(app: &mut App) {
    app.init_resource::<Mix>().add_systems(PostUpdate, conduct);
    stream::install(app);
}

// Piano and pads, glass lead, choir, bass sequencer, drums, distorted strings.
const TITLE: [f32; 6] = [0.34, 0.18, 0.075, 0.28, 0.22, 0.075];
const WARDEN: [f32; 6] = [0.115, 0.065, 0.206, 0.29, 0.375, 0.208];
const FINAL: [f32; 6] = [0.13, 0.1, 0.17, 0.305, 0.414, 0.334];
const SHIELD: [f32; 6] = [0.215, 0.041, 0.295, 0.162, 0., 0.023];

fn location(g: &Game) -> [f32; 6] {
    let cell = level::cell(g.pos);
    match district::index(cell) {
        Some(1) => [0.055, 0., 0.165, 0.098, 0., 0.032],
        Some(2) => [0.225, 0.13, 0.031, 0.104, 0., 0.],
        Some(12) => [0.128, 0.03, 0.042, 0.177, 0.063, 0.045],
        Some(13) => {
            let climb = (district::height(g.pos) / 36.8).clamp(0., 1.);
            [
                0.13,
                0.034 + climb * 0.164,
                0.086,
                0.137 + climb * 0.05,
                climb * 0.105,
                0.025,
            ]
        }
        Some(16) => [0.217, 0.147, 0., 0.068, 0., 0.],
        Some(id) if district::enclosed(id) => [0.12, 0.01, 0.154, 0.076, 0., 0.019],
        _ if g.in_transit() && (-60. ..-20.).contains(&g.pos.z) => {
            [0.2, 0.121, 0.035, 0.047, 0., 0.]
        }
        _ if g.in_transit() => [0.187, 0.117, 0.048, 0.13, 0.034, 0.],
        _ if level::exterior(cell) => [0.176, 0.102, 0.06, 0.164, 0.056, 0.],
        _ => [0.138, 0.015, 0.153, 0.053, 0., 0.],
    }
}

#[derive(Default)]
struct Director {
    pursuit: f32,
}

impl Director {
    fn update(&mut self, g: &Game, threat: bool, dt: f32, mix: &mut Mix) {
        if g.mode != Mode::Live || g.cleared || g.boss_hp > 0 {
            self.pursuit = 0.;
        } else if !g.map {
            self.pursuit = if threat || g.trip.broadcast || g.net.holding.is_some() {
                2.25
            } else {
                (self.pursuit - dt).max(0.)
            };
        }
        let (levels, rate) = match g.mode {
            Mode::Title => (TITLE, 5.),
            Mode::Film(_) | Mode::Won | Mode::Dead => ([0.; 6], 24.),
            Mode::Pause => ([0.; 6], 12.),
            Mode::Memory | Mode::Journal | Mode::Choice | Mode::Bell => {
                ([0.082, 0.021, 0.038, 0., 0., 0.], 9.)
            }
            Mode::Live if g.map => ([0.057, 0., 0.031, 0., 0., 0.], 10.),
            Mode::Live if g.scare > 0. => ([0.; 6], 29.),
            Mode::Live if g.cleared => ([0.185, 0.045, 0.066, 0., 0., 0.], 5.),
            Mode::Live if g.shield => (SHIELD, 8.),
            Mode::Live if g.boss_hp > combat::WARDEN_HP / 2 => (WARDEN, 4.),
            Mode::Live if g.boss_hp > 0 => (FINAL, 5.),
            Mode::Live if self.pursuit > 0. => {
                let [_, lead, choir, _, _, iron] = location(g);
                (
                    [
                        0.16,
                        0.05 + lead * 0.56,
                        0.045 + choir * 0.55,
                        0.29,
                        0.36,
                        0.17 + iron,
                    ],
                    4.8,
                )
            }
            Mode::Live => (location(g), 1.6),
        };
        let blend = 1. - (-dt * rate).exp();
        for (gain, target) in mix.0.iter_mut().zip(levels) {
            *gain += (target - *gain) * blend;
            if *gain < 0.0001 {
                *gain = 0.;
            }
        }
    }
}

fn threatens(g: &Game, p: Vec3, winding: bool) -> bool {
    let distance = p.distance_squared(g.pos);
    distance < 28. * 28. && (winding || level::visible(p, g.pos, g.access()))
}

fn conduct(
    g: Res<Game>,
    foes: Query<(&Enemy, &Transform)>,
    mut director: Local<Director>,
    mut mix: ResMut<Mix>,
    mut drone: Query<&mut AudioSink, With<Drone>>,
    time: Res<Time>,
) {
    let dt = time.delta_secs().min(0.1);
    let threat = g.mode == Mode::Live
        && !g.map
        && g.boss_hp == 0
        && foes
            .iter()
            .any(|(enemy, t)| threatens(&g, t.translation, enemy.winding_up()));
    director.update(&g, threat, dt, &mut mix);
    if let Ok(mut sink) = drone.single_mut() {
        let target = match g.mode {
            Mode::Title => 0.085,
            Mode::Live if !g.map && g.scare <= 0. => {
                if director.pursuit > 0. || g.boss_hp > 0 {
                    0.053
                } else {
                    0.135
                }
            }
            _ => 0.,
        };
        fade(&mut sink, target, dt);
    }
}

pub fn ambience(g: &Game) -> f32 {
    match g.mode {
        Mode::Live if !g.map && g.scare <= 0. => 0.2,
        Mode::Memory | Mode::Bell | Mode::Choice => 0.09,
        _ => 0.,
    }
}

pub fn fade(sink: &mut AudioSink, target: f32, dt: f32) {
    let old = sink.volume().to_linear();
    let rate = if target == 0. { 8. } else { 2.6 };
    sink.set_volume(Volume::Linear(target + (old - target) * (-dt * rate).exp()));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn live() -> Game {
        Game {
            mode: Mode::Live,
            pos: vec3(0., 1.75, 36.),
            ..default()
        }
    }
    #[test]
    fn enemies_beyond_a_wall_or_out_of_range_do_not_start_the_drums() {
        let g = live();
        assert!(threatens(&g, vec3(0., 1.75, 32.), false));
        assert!(!threatens(&g, vec3(0., 1.75, 12.), false));
        assert!(!threatens(&g, vec3(-32., 1.75, 36.), true));
    }
    #[test]
    fn music_survives_a_corner_but_falls_away_for_cutscenes() {
        let mut g = live();
        let mut d = Director::default();
        let mut m = Mix::default();
        for _ in 0..60 {
            d.update(&g, false, 1. / 60., &mut m);
        }
        d.update(&g, true, 1. / 60., &mut m);
        for _ in 0..90 {
            d.update(&g, false, 1. / 60., &mut m);
        }
        assert!(m.0[4] > 0.33);
        for _ in 0..225 {
            d.update(&g, false, 1. / 60., &mut m);
        }
        assert!(m.0[4] < 0.07);
        g.trip.broadcast = true;
        for _ in 0..60 {
            d.update(&g, false, 1. / 60., &mut m);
        }
        assert!(m.0[4] > 0.33);
        g.mode = Mode::Film(SceneId::Arrival);
        for _ in 0..18 {
            d.update(&g, true, 1. / 60., &mut m);
        }
        assert!(m.0.iter().all(|v| *v < 0.001));
        assert_eq!(ambience(&g), 0.);
    }
    #[test]
    fn districts_keep_their_own_instruments_during_combat() {
        let mut g = live();
        let mut chase = |id| {
            g.pos = district::target(id);
            let mut m = Mix::default();
            let mut d = Director::default();
            for _ in 0..60 {
                d.update(&g, true, 1. / 60., &mut m);
            }
            m.0
        };
        let tunnels = chase(1);
        let tenements = chase(2);
        assert!(tunnels[2] > tenements[2] && tenements[1] > tunnels[1]);
        assert_eq!(tunnels[4], tenements[4]);
        g.pos = district::origin(13) + vec3(0., 1.75, -32.);
        let base = location(&g);
        g.pos = district::target(13);
        let roof = location(&g);
        assert!(roof[1] > base[1] + 0.15 && roof[4] > base[4] + 0.1);
    }

    #[test]
    fn shield_break_changes_the_band_and_pause_silences_it() {
        let mut g = live();
        let mut d = Director::default();
        let mut m = Mix::default();
        g.boss_hp = combat::WARDEN_HP / 2;
        g.shield = true;
        for _ in 0..60 {
            d.update(&g, true, 1. / 60., &mut m);
        }
        assert!(m.0[4] < 0.01 && m.0[2] > 0.28);
        g.shield = false;
        for _ in 0..60 {
            d.update(&g, true, 1. / 60., &mut m);
        }
        assert!(m.0[4] > 0.4 && m.0[5] > 0.32);
        g.mode = Mode::Pause;
        for _ in 0..60 {
            d.update(&g, true, 1. / 60., &mut m);
        }
        assert_eq!(m.0, [0.; 6]);
    }
    #[test]
    fn soundtrack_has_headroom_through_a_full_cycle() {
        let mut g = live();
        let mut d = Director::default();
        let mut mix = Mix::default();
        let clips = FILES.map(|name| AudioSource {
            bytes: std::fs::read(format!("assets/{name}")).unwrap().into(),
        });
        let audio = stream::offline(
            clips,
            |frame| {
                let second = frame / 44100;
                match second {
                    0..=7 => g.mode = Mode::Title,
                    8..=15 => {
                        g.mode = Mode::Live;
                        g.pos = district::target(2);
                    }
                    16..=23 => g.pos = district::target(1),
                    24..=31 => g.pos = district::target(12),
                    32..=39 => g.boss_hp = combat::WARDEN_HP,
                    40..=43 => {
                        g.shield = true;
                        g.boss_hp = combat::WARDEN_HP / 2;
                    }
                    44..=58 => g.shield = false,
                    _ => {
                        g.cleared = true;
                        g.boss_hp = 0;
                    }
                }
                d.update(&g, (24..32).contains(&second), 1. / 90., &mut mix);
                mix.0
            },
            64 * 44100,
        );
        assert!(audio.iter().all(|v| v.is_finite() && v.abs() < 0.85));
        for section in audio.as_chunks::<{ 2 * 44100 * 4 }>().0 {
            let rms = (section.iter().map(|v| v * v).sum::<f32>() / section.len() as f32).sqrt();
            assert!((0.021..0.17).contains(&rms), "RMS {rms}");
        }
        if let Some(dest) = std::env::var_os("ICE_MUSIC_PREVIEW") {
            let pcm: Vec<u8> = audio.iter().flat_map(|v| v.to_le_bytes()).collect();
            std::fs::write(dest, pcm).unwrap();
        }
    }
}

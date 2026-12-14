#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod ambient;
mod checkpoint;
mod cinema;
mod district;
mod flood;
mod garden;
mod housing;
mod journey;
mod landscape;
mod monuments;
mod music;
mod objects;
mod ops;
mod plans;
mod railworks;
mod relay;
mod rewards;
mod service;
mod soundscape;
mod spire;
mod station;
mod tower;
mod vaults;
mod walkways;
use cinema::SceneId;
mod campaign;
mod chart;
mod combat;
mod fracture;
mod level;
use combat::{Enemy, Kind, Spark};
mod arena;
mod hud;
mod playtest;
use arena::*;
use bevy::{
    audio::Volume,
    input::mouse::AccumulatedMouseMotion,
    post_process::bloom::Bloom,
    prelude::*,
    window::{CursorGrabMode, CursorOptions},
};

fn main() {
    let mut app = App::new();
    let mut assets = AssetPlugin::default();
    if let Ok(exe) = std::env::current_exe()
        && let Some(contents) = exe.parent().and_then(|dir| dir.parent())
        && contents.ends_with("Contents")
    {
        assets.file_path = contents
            .join("Resources/assets")
            .to_string_lossy()
            .into_owned();
    }
    let plugins = DefaultPlugins.set(assets).set(WindowPlugin {
        primary_window: Some(Window {
            title: "BLACK ICE   /   Null Cathedral".into(),
            resolution: (1280, 720).into(),
            ..default()
        }),
        ..default()
    });
    if std::env::var_os("ICE_CAPTURE").is_some() {
        app.add_plugins(plugins.disable::<bevy::winit::WinitPlugin>())
            .add_plugins(bevy::app::ScheduleRunnerPlugin::run_loop(
                std::time::Duration::from_millis(3),
            ))
            .add_systems(PostStartup, playtest::setup_target);
    } else {
        app.add_plugins(plugins);
    }
    music::install(&mut app);
    app.insert_resource(ClearColor(Color::srgb(0.046, 0.014, 0.092)))
        .insert_resource(GlobalAmbientLight {
            color: Color::srgb(0.64, 0.7, 1.),
            brightness: 105.,
            ..default()
        })
        .init_resource::<Game>()
        .add_systems(Update, fullscreen)
        .add_systems(
            Startup,
            (
                arena::build,
                setup,
                hud::init,
                chart::init,
                ambient::setup,
                rewards::setup,
                relay::setup,
                cinema::setup,
                station::setup,
                garden::setup,
                spire::setup,
                journey::setup,
                ops::setup,
                walkways::setup,
                objects::setup,
                (
                    (service::setup, housing::setup, tower::setup, flood::setup),
                    landscape::setup,
                    monuments::setup,
                    railworks::setup,
                    vaults::setup,
                ),
            ),
        )
        .add_systems(
            Update,
            (
                control,
                campaign::advance,
                rewards::update,
                combat::fight,
                combat::hunt::update,
                combat::hunt::waves,
                combat::animate,
                combat::effects,
                fracture::break_apart,
                fracture::scatter,
                cinema::direct,
                cinema::stage,
                cinema::captions,
                arena::haunt,
                (
                    ambient::animate,
                    station::animate,
                    garden::animate,
                    spire::animate,
                    journey::animate,
                    ops::animate,
                    walkways::animate,
                    objects::animate,
                    (
                        service::animate,
                        housing::animate,
                        tower::animate,
                        flood::animate,
                    ),
                    landscape::animate,
                    monuments::animate,
                    railworks::animate,
                    vaults::animate,
                ),
                relay::animate,
                hud::update,
                chart::update,
            )
                .chain(),
        );
    checkpoint::install(&mut app);
    if std::env::var_os("ICE_CAPTURE").is_some() {
        app.insert_resource(bevy::time::TimeUpdateStrategy::ManualDuration(
            std::time::Duration::from_secs_f64(1. / 30.),
        ));
        if std::env::var_os("ICE_RECOVERY").is_some() {
            app.add_systems(Update, playtest::aftermath::recovery.before(control));
        } else if std::env::var_os("ICE_AFTERMATH").is_some() {
            app.add_systems(Update, playtest::aftermath::capture.before(control));
        } else if std::env::var_os("ICE_DISTRICTS").is_some() {
            app.add_systems(Update, playtest::districts.before(control));
        } else if std::env::var_os("ICE_EVOLVE").is_some() {
            app.init_resource::<playtest::DemoFrame>()
                .add_systems(Update, playtest::evolve.before(control))
                .add_systems(PostUpdate, playtest::log_sounds);
        } else if std::env::var_os("ICE_PACK").is_some() {
            app.init_resource::<playtest::DemoFrame>()
                .add_systems(Update, playtest::pack.before(control))
                .add_systems(PostUpdate, playtest::log_sounds);
        } else if std::env::var_os("ICE_OPS").is_some() {
            app.init_resource::<playtest::DemoFrame>()
                .add_systems(Update, playtest::operations.before(control))
                .add_systems(PostUpdate, playtest::log_sounds);
        } else if std::env::var_os("ICE_CHAPTERS").is_some() {
            app.add_systems(Update, playtest::tour.before(control));
        } else if std::env::var_os("ICE_ATTACKS").is_some() {
            app.init_resource::<playtest::DemoFrame>()
                .add_systems(Update, playtest::attacks.before(control))
                .add_systems(PostUpdate, playtest::log_sounds);
        } else if std::env::var_os("ICE_FILM").is_some() {
            app.add_systems(Update, playtest::film.before(control));
        } else if std::env::var_os("ICE_REEL").is_some() {
            app.add_systems(Update, playtest::reel.before(control));
        } else {
            app.add_systems(Update, playtest::capture.before(control));
        }
    }
    app.run();
}
#[derive(PartialEq, Default, Clone, Copy)]
enum Mode {
    #[default]
    Title,
    Live,
    Pause,
    Dead,
    Won,
    Memory,
    Choice,
    Bell,
    Journal,
    Film(SceneId),
}
#[derive(Resource)]
struct Game {
    mode: Mode,
    hp: i32,
    signals: u8,
    trip: journey::Journey,
    ops: ops::Ops,
    net: district::Network,
    field: objects::Field,
    memory: usize,
    encounters: u8,
    cleared: bool,
    recovery_tape: Option<bool>,
    saved: bool,
    map: bool,
    weapon: usize,
    scare: f32,
    kick: f32,
    noise: Option<(f32, Vec3)>,
    step: f32,
    boss_hp: i32,
    freeze: f32,
    notice: &'static str,
    notice_time: f32,
    swapped: f32,
    slain: f32,
    kills: usize,
    pos: Vec3,
    yaw: f32,
    pitch: f32,
    vertical: f32,
    velocity: Vec3,
    dash: f32,
    dash_left: f32,
    relay_ready: bool,
    burst: Vec3,
    cool: [f32; 3],
    arc: u8,
    shield: bool,
    boost: f32,
    caches: u8,
    reinforcements: [Option<f32>; 2],
    warned: bool,
    hurt: f32,
    hit: f32,

    ambient_time: f32,
    film_time: f32,
    clock: f32,
    bob: f32,
    blade: f32,
}
impl Default for Game {
    fn default() -> Self {
        Self {
            mode: Mode::Title,
            hp: 100,
            signals: 0,
            trip: default(),
            ops: default(),
            net: default(),
            field: default(),
            memory: 0,
            encounters: 0,
            cleared: false,
            recovery_tape: None,
            saved: false,
            map: false,
            weapon: 0,
            scare: 0.,
            kick: 0.,
            noise: None,
            step: 0.,
            boss_hp: 0,
            freeze: 0.,
            notice: "",
            notice_time: 0.,
            swapped: 0.,
            slain: 0.,
            kills: 0,
            pos: level::START,
            yaw: 0.,
            pitch: 0.,
            vertical: 0.,
            velocity: Vec3::ZERO,
            dash: 0.,
            dash_left: 0.,
            relay_ready: false,
            burst: Vec3::ZERO,
            cool: [0.; 3],
            arc: 3,
            shield: false,
            boost: 0.,
            caches: 0,
            reinforcements: [None; 2],
            warned: false,
            hurt: 0.,
            hit: 0.,

            ambient_time: 0.,
            film_time: 0.,
            clock: 0.,
            bob: 0.,
            blade: 0.,
        }
    }
}
#[derive(Component)]
struct Gun(usize);
#[derive(Component)]
struct Idol;

impl Game {
    fn start_scene(&mut self, scene: SceneId) {
        self.mode = Mode::Film(scene);
        self.film_time = 0.;
        self.map = false;
        self.notice_time = 0.;
    }
    fn open(&self) -> bool {
        self.signals & 3 == 3
    }
    fn running(&self) -> bool {
        self.mode == Mode::Live && !self.map && self.freeze <= 0.
    }
    fn notify(&mut self, text: &'static str, secs: f32) {
        self.notice = text;
        self.notice_time = secs;
    }
    fn nearby(&self) -> Option<usize> {
        if self.in_transit() && self.net.count(true) < 2 {
            return None;
        }
        if self.in_transit() {
            return self
                .trip
                .nearby(self.pos, self.access())
                .filter(|i| self.ops.allows(*i - 4));
        }
        level::NODES.iter().enumerate().position(|(i, &p)| {
            (i >= 2 || self.net.count(false) >= 2)
                && (i < 3 || self.cleared)
                && self.signals & (1 << i) == 0
                && p.distance(self.pos) < 2.85
                && level::visible(self.pos, p, self.access())
        })
    }
    fn secure_core(&mut self) {
        self.cleared = true;
        self.mode = Mode::Live;
        self.boss_hp = 0;
        self.shield = false;
        self.hp = 100;
        self.hurt = 0.;
        self.net.goal = None;
        self.notify("WARDEN DEFEATED    /    Reach Mara's pod", 4.);
    }
    fn retry(&mut self) {
        let transit = self.in_transit();
        let checkpoint = self.net.last.filter(|&id| {
            district::index(level::cell(self.pos)).is_some()
                && district::bounds(transit).contains(&id)
        });
        let entered = self.encounters;
        let signals = self.signals;
        let weapon = self.weapon;
        *self = Self {
            signals,
            weapon,
            cleared: self.cleared,
            kills: self.kills,
            warned: self.warned,
            caches: self.caches,
            net: self.net,
            ops: self.ops.checkpoint(),
            field: self.field,
            trip: journey::Journey {
                found: self.trip.found,
                rescued: self.trip.rescued,
                ..default()
            },
            ..default()
        };
        self.net.seen &= self.net.active;
        self.net.holding = None;
        self.net.progress = 0.;
        self.net.last_floor = 0;
        if self.cleared {
            self.pos = level::POD_CHECKPOINT;
            self.encounters = entered | 63;
            self.net.goal = None;
            self.notify("WARDEN DEFEATED    /    Reach Mara's pod", 3.);
            return;
        }
        if let Some(id) = checkpoint {
            self.pos = district::target(id) + Vec3::Z * 0.76;
            self.encounters = entered & !48;
            self.notify("Relay checkpoint restored", 2.);
            return;
        }
        if transit {
            self.pos = if self.trip.found == 7 && self.ops.pump < 2 {
                vec3(200., 1.75, -28.6)
            } else {
                self.trip.checkpoint()
            };
            self.encounters = 15;
            self.notify("LINK RESTORED    /    LINE 09", 2.);
            return;
        }
        if self.open() && self.trip.found == 7 {
            self.pos = level::CAUSEWAY;
            self.encounters = 15;
            self.notify("CAUSEWAY    /    Enter the Null Core", 2.);
            return;
        }
        if signals & 3 != 0 {
            self.pos = vec3(0., 1.75, 32.);
            self.encounters = 3;
            if signals & 1 != 0 {
                self.encounters |= 4;
            }
            if signals & 2 != 0 {
                self.encounters |= 8;
            }
            self.notify("LINK RESTORED   /   NAVE", 2.5);
        }
    }
}
fn model(a: &AssetServer, name: &'static str) -> WorldAssetRoot {
    WorldAssetRoot(a.load(GltfAssetLabel::Scene(0).from_asset(name)))
}
fn setup(mut c: Commands, a: Res<AssetServer>) {
    c.insert_resource(combat::Cast::load(&a));
    c.spawn((
        Camera3d::default(),
        SpatialListener::new(6.),
        Msaa::Off,
        Projection::Perspective(PerspectiveProjection {
            fov: 1.24,
            near: 0.025,
            far: 102.,
            ..default()
        }),
        Bloom {
            intensity: 0.31,
            ..Bloom::NATURAL
        },
        DistanceFog {
            color: Color::srgb(0.135, 0.047, 0.21),
            falloff: FogFalloff::Linear {
                start: 6.,
                end: 70.,
            },
            ..default()
        },
        Transform::from_xyz(0., 1.75, 10.),
    ))
    .with_children(|b| {
        for (index, name) in ["caster.glb", "nova.glb", "arc.glb"]
            .into_iter()
            .enumerate()
        {
            b.spawn((
                Gun(index),
                model(&a, name),
                Visibility::Hidden,
                Transform::default(),
            ));
        }
        b.spawn((
            PointLight {
                intensity: 310.,
                color: Color::srgb(0.35, 0.83, 1.),
                range: 2.,
                ..default()
            },
            Transform::from_xyz(0.05, 0.17, -0.28),
        ));
    });
    c.spawn((
        Idol,
        model(&a, "ice.glb"),
        Transform::from_xyz(1.57, 2.16, 6.96).with_rotation(Quat::from_rotation_y(-0.44)),
    ));
    c.spawn((
        music::Drone,
        AudioPlayer::new(a.load("drone.ogg")),
        PlaybackSettings::LOOP.with_volume(Volume::Linear(0.)),
    ));
}

fn sound(c: &mut Commands, a: &AssetServer, name: &'static str) {
    c.spawn((
        AudioPlayer::new(a.load(name)),
        PlaybackSettings::DESPAWN.with_volume(Volume::Linear(
            soundscape::EFFECT_GAIN
                * match name {
                    "hit.ogg" | "switch.ogg" => 0.43,
                    _ => 0.66,
                },
        )),
    ));
}
fn fullscreen(keys: Res<ButtonInput<KeyCode>>, mut window: Single<&mut Window>) {
    use bevy::window::{MonitorSelection, WindowMode};
    if keys.just_pressed(KeyCode::KeyF) {
        window.mode = match window.mode {
            WindowMode::Windowed => WindowMode::BorderlessFullscreen(MonitorSelection::Current),
            _ => WindowMode::Windowed,
        };
    }
}
fn lock(cursor: &mut CursorOptions, on: bool) {
    cursor.visible = !on;
    cursor.grab_mode = if on {
        CursorGrabMode::Locked
    } else {
        CursorGrabMode::None
    };
}
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
fn control(
    mut c: Commands,
    mut g: ResMut<Game>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    motion: Res<AccumulatedMouseMotion>,
    fx: Res<Fx>,
    a: Res<AssetServer>,
    mut window: Single<(&Window, &mut CursorOptions)>,
    mut cam: Single<&mut Transform, With<Camera3d>>,
    mut guns: Query<(&Gun, &mut Transform, &mut Visibility), Without<Camera3d>>,
    mut idol: Single<
        (&mut Transform, &mut Visibility),
        (With<Idol>, Without<Camera3d>, Without<Gun>),
    >,
    old: Query<
        Entity,
        Or<(
            With<Enemy>,
            With<Spark>,
            With<fracture::Remains>,
            With<combat::hunt::Tell>,
            With<rewards::DropCharge>,
        )>,
    >,
) {
    let dt = time.delta_secs().min(0.05);
    if matches!(g.mode, Mode::Film(_)) {
        return;
    }
    let was_live = g.mode == Mode::Live;
    let interactive = std::env::var_os("ICE_CAPTURE").is_none();
    let enter = keys.just_pressed(KeyCode::Enter);
    let restart = keys.just_pressed(KeyCode::KeyR);
    let start = enter || mouse.just_pressed(MouseButton::Left);
    if g.mode == Mode::Title && checkpoint::recovery_input(&mut g, &keys) {
        return;
    }
    if g.mode == Mode::Journal {
        if start || keys.any_just_pressed([KeyCode::KeyJ, KeyCode::Escape]) {
            g.mode = Mode::Live;
            if interactive {
                lock(&mut window.1, true);
            }
        } else if keys.any_just_pressed([
            KeyCode::KeyA,
            KeyCode::ArrowLeft,
            KeyCode::KeyD,
            KeyCode::ArrowRight,
        ]) {
            let reverse = keys.any_just_pressed([KeyCode::KeyA, KeyCode::ArrowLeft]);
            g.memory = g.recording(reverse).unwrap_or(g.memory);
            sound(&mut c, &a, "switch.ogg");
        }
        return;
    }
    if g.mode == Mode::Memory {
        if g.memory == 8 && !enter {
            return;
        }
        if start || keys.just_pressed(KeyCode::KeyQ) || keys.just_pressed(KeyCode::Escape) {
            if (g.memory < 2 && g.open()) || g.memory == 8 {
                for e in &old {
                    c.entity(e).despawn();
                }
                let going = g.memory != 8;
                g.travel(going);
                return;
            }
            g.mode = Mode::Live;
            cam.translation = g.pos;
            cam.rotation = Quat::from_euler(EulerRot::YXZ, g.yaw, g.pitch, 0.);
            if interactive {
                lock(&mut window.1, true);
            }
        }
        return;
    }
    if g.mode == Mode::Bell {
        if keys.just_pressed(KeyCode::Digit1) {
            g.trip.broadcast = true;
            g.yaw = std::f32::consts::PI;
            g.pitch = 0.;
            **cam = Transform::from_translation(g.pos).with_rotation(Quat::from_rotation_y(g.yaw));
            g.mode = Mode::Live;
            if interactive {
                lock(&mut window.1, true);
            }
            g.notify(
                "MARA    /    Hold the ring until the last name goes out.",
                2.65,
            );
            sound(&mut c, &a, "answer.ogg");
        } else if keys.just_pressed(KeyCode::Digit2) {
            g.mode = Mode::Memory;
            g.memory = 8;
            sound(&mut c, &a, "whisper.ogg");
        }
        return;
    }
    if g.mode == Mode::Choice {
        if keys.just_pressed(KeyCode::Digit1) || keys.just_pressed(KeyCode::Digit2) {
            g.saved = keys.just_pressed(KeyCode::Digit1);
            g.start_scene(SceneId::Ending);
        }
        return;
    }
    if was_live && ((!window.0.focused && interactive) || keys.just_pressed(KeyCode::Escape)) {
        g.mode = Mode::Pause;
        g.map = false;
    } else if match g.mode {
        Mode::Won => restart,
        Mode::Dead => enter || restart,
        Mode::Pause => start || restart || keys.just_pressed(KeyCode::Escape),
        Mode::Title => start || (g.ops.power && restart),
        _ => false,
    } {
        if g.mode != Mode::Pause || restart {
            for e in &old {
                c.entity(e).despawn();
            }
            if g.mode == Mode::Dead || (g.mode == Mode::Title && g.ops.power && !restart) {
                g.retry();
            } else {
                *g = Game::default();
                g.start_scene(SceneId::Arrival);
                *idol.1 = Visibility::Hidden;
                return;
            }
        }
        g.mode = Mode::Live;
        if interactive {
            lock(&mut window.1, true);
        }
    }
    if g.mode == Mode::Title {
        idol.0.translation.y = 2.1 + 0.075 * (time.elapsed_secs() * 1.7).sin();
        cam.rotation = Quat::from_rotation_x(0.088);
        return;
    }
    *idol.1 = Visibility::Hidden;

    if g.mode != Mode::Live {
        lock(&mut window.1, false);
        return;
    }
    g.map = keys.pressed(KeyCode::Tab);
    if g.map {
        return;
    }
    g.freeze = (g.freeze - dt).max(0.);
    if g.freeze > 0. {
        return;
    }
    if keys.just_pressed(KeyCode::KeyQ) && district::link(&mut g, &mut c, &a) {
        cam.translation = g.pos;
        cam.rotation = Quat::from_euler(EulerRot::YXZ, g.yaw, g.pitch, 0.);
        return;
    }
    if keys.just_pressed(KeyCode::KeyJ) {
        if let Some(page) = g.recording(true) {
            if !g.has_recording(g.memory) {
                g.memory = page;
            }
            g.mode = Mode::Journal;
            lock(&mut window.1, false);
        } else {
            g.notify("No recordings yet. Press Q near a signal.", 2.);
        }
        return;
    }
    let used = ops::interact(&mut g, &mut c, &a, &fx, &keys, dt);
    if g.mode == Mode::Memory {
        lock(&mut window.1, false);
        return;
    }
    if !used
        && keys.just_pressed(KeyCode::KeyQ)
        && let Some(i) = g.nearby()
    {
        g.memory = i;
        if i >= 4 {
            g.mode = if i == 7 { Mode::Bell } else { Mode::Memory };
            if i < 7 {
                g.trip.found |= 1 << (i - 4);
            }
            g.hp = 100;
            g.arc = 3;
            g.notice_time = 0.;
            lock(&mut window.1, false);
            sound(&mut c, &a, "answer.ogg");
            return;
        }
        g.mode = if i == 3 { Mode::Choice } else { Mode::Memory };
        if i < 3 {
            g.signals |= 1 << i;
            g.arc = 3;
            g.hp = 100;
            sound(
                &mut c,
                &a,
                if i == 2 { "knock.ogg" } else { "terminal.ogg" },
            );
        } else {
            sound(
                &mut c,
                &a,
                if g.signals & 4 != 0 {
                    "knock.ogg"
                } else {
                    "whisper.ogg"
                },
            );
            for (_, _, mut vis) in &mut guns {
                *vis = Visibility::Hidden;
            }
        }
        lock(&mut window.1, false);
        return;
    }
    for (n, k) in [KeyCode::Digit1, KeyCode::Digit2, KeyCode::Digit3]
        .into_iter()
        .enumerate()
    {
        if keys.just_pressed(k) && g.weapon != n {
            if n == 2 && g.arc == 0 {
                g.notify(
                    "ARC EMPTY    /    Shatter with E or collect a cyan charge",
                    2.,
                );
                continue;
            }
            g.weapon = n;
            g.swapped = 0.20;
            g.kick = 0.;
            sound(&mut c, &a, "switch.ogg");
        }
    }
    g.clock += dt;
    g.kick = (g.kick - 6.5 * dt).max(0.);
    g.swapped = (g.swapped - dt).max(0.);
    g.slain = (g.slain - dt).max(0.);
    g.step = (g.step - dt).max(0.);
    g.scare = (g.scare - dt).max(0.);
    g.notice_time = (g.notice_time - dt).max(0.);
    g.dash = (g.dash - dt).max(0.);
    g.dash_left = (g.dash_left - dt).max(0.);
    for cd in &mut g.cool {
        *cd = (*cd - dt).max(0.);
    }
    g.hurt = (g.hurt - dt).max(0.);
    g.hit = (g.hit - dt).max(0.);
    g.blade = (g.blade - dt).max(0.);
    if was_live && interactive {
        g.yaw -= motion.delta.x * 0.0023;
        g.pitch = (g.pitch - motion.delta.y * 0.0023).clamp(-1.46, 1.46);
    }
    let held = |k| keys.pressed(k) as i32 as f32;
    let r = Quat::from_rotation_y(g.yaw);
    let walk = r * vec3(
        held(KeyCode::KeyD) - held(KeyCode::KeyA),
        0.,
        held(KeyCode::KeyS) - held(KeyCode::KeyW),
    )
    .normalize_or_zero();
    if !g.ops.riding
        && (keys.just_pressed(KeyCode::ShiftLeft) || mouse.just_pressed(MouseButton::Right))
        && g.dash <= 0.
        && g.dash_left <= 0.
    {
        g.dash = 1.2 - g.net.active.count_ones().saturating_sub(4).min(12) as f32 * 0.035;
        g.dash_left = 0.16;
        g.burst = if walk == Vec3::ZERO {
            r * Vec3::NEG_Z
        } else {
            walk
        };
        sound(&mut c, &a, "dash.ogg");
    }
    let speed = if g.dash_left > 0. {
        g.burst * 31.
    } else {
        walk * if district::wading(&g) { 5.3 } else { 8.5 }
    };
    let old_pos = g.pos;
    ops::walk(&mut g, speed, dt, keys.just_pressed(KeyCode::Space));
    let observed = (g.pos - old_pos).with_y(0.) / dt.max(0.0001);
    g.velocity = g
        .velocity
        .lerp(observed.clamp_length_max(8.5), 1. - (-12. * dt).exp());
    if g.pos.y <= ops::floor(g.pos, g.ops.lift) + 1.751
        && g.step <= 0.
        && old_pos.xz().distance(g.pos.xz()) > dt * 1.
    {
        let surface = match district::index(level::cell(g.pos)) {
            _ if district::wading(&g) => "splash.ogg",
            Some(1 | 12 | 13 | 15) => "grate.ogg",
            _ => "step.ogg",
        };
        soundscape::play(&mut c, &a, &g, g.pos, surface);
        g.step = 0.32;
    }

    g.bob += walk.length() * dt * 13.;
    cam.translation = g.pos + Vec3::Y * g.bob.sin() * 0.032;
    cam.rotation = r
        * Quat::from_rotation_x(g.pitch + g.kick * 0.035)
        * Quat::from_rotation_z(g.hurt * 0.065 * (g.clock * 53.).sin());
    let reach = level::trace(cam.translation, *cam.forward(), 1.35, g.access());
    let scale = (reach * 0.75).clamp(0.37, 1.);
    for (gun, mut trans, mut vis) in &mut guns {
        if gun.0 != g.weapon {
            *vis = Visibility::Hidden;
            continue;
        }
        *vis = Visibility::Visible;
        trans.translation = scale
            * vec3(
                0.253 + 0.009 * (g.bob * 0.5).sin(),
                -0.243 + g.bob.sin() * 0.007 - g.swapped * 0.65,
                -0.575 + g.kick * 0.063,
            );
        trans.rotation = Quat::from_euler(
            EulerRot::YXZ,
            0.22,
            0.12 + g.kick * 0.17,
            -0.05 - g.blade * 1.7,
        );
        trans.scale = Vec3::splat(0.64 * scale);
    }
}
fn ray(origin: Vec3, d: Vec3, p: Vec3) -> Option<f32> {
    let v = p - origin;
    let t = d.dot(v);
    (t > 0. && (v - d * t).length_squared() < 0.94).then_some(t)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn checkpoint_keeps_both_wing_orders_before_the_train() {
        for bits in 1..=7 {
            let mut g = Game {
                signals: bits,
                weapon: 2,
                hp: 0,
                mode: Mode::Dead,
                ..default()
            };
            g.retry();
            assert_eq!(g.signals, bits);
            assert_eq!(g.weapon, 2);
            assert_eq!(g.open(), bits & 3 == 3);
            assert!(!g.cleared && g.boss_hp == 0 && g.hp == 100);
            assert_eq!(g.pos.z, if bits & 3 == 0 { 60. } else { 32. });
        }
    }
    #[test]
    fn final_hit_wins_even_if_the_same_explosion_was_lethal() {
        let mut g = Game {
            mode: Mode::Dead,
            hp: 0,
            pos: vec3(-2., 1.75, 3.),
            ..default()
        };
        let before = g.pos;
        g.secure_core();
        assert!(g.cleared && g.mode == Mode::Live && g.hp > 0 && !g.shield);
        assert_eq!(g.pos, before);
    }
    #[test]
    fn a_defeated_warden_stays_dead_on_retry() {
        let mut g = Game {
            signals: 7,
            cleared: true,
            encounters: 63,
            pos: vec3(-5., 1.75, 2.),
            mode: Mode::Dead,
            hp: 0,
            ..default()
        };
        g.ops.power = true;
        g.trip.found = 7;
        g.trip.rescued = true;
        g.net.active = 3 | (3 << 12);
        g.retry();
        assert!(g.cleared && g.boss_hp == 0 && !g.shield);
        assert!(g.ops.power && g.trip.rescued && g.open());
        assert_eq!(level::zone(g.pos), "NULL CORE");
        assert_ne!(g.encounters & 16, 0);
        g.pos = level::NODES[3];
        assert_eq!(g.nearby(), Some(3));
    }

    #[test]
    fn both_belfry_exits_keep_the_gate_in_front_on_arrival_and_retry() {
        for rescued in [true, false] {
            let mut g = Game {
                signals: 3,
                ..default()
            };
            g.ops.power = true;
            g.ops.overloaded = true;
            g.trip.found = 7;
            g.trip.rescued = rescued;
            g.travel(false);
            let arrival = g.pos;
            assert_eq!(level::zone(arrival), "CAUSEWAY");
            assert!(arrival.z > level::GATE && g.open() && g.ops.power);
            assert!(level::fits(arrival, 0.64, g.access()));
            g.pos = vec3(0., 1.75, 9.);
            g.boss_hp = 20;
            g.encounters |= 16;
            g.retry();
            assert_eq!(g.pos, arrival);
            assert!(!g.cleared && g.encounters & 16 == 0);
            assert_eq!(g.trip.rescued, rescued);
        }
    }
    #[test]
    fn a_memory_can_only_be_read_once_and_the_last_requires_victory() {
        let mut g = Game {
            pos: level::NODES[0],
            net: district::Network {
                active: 3,
                ..default()
            },
            ..default()
        };
        assert_eq!(g.nearby(), Some(0));
        g.signals = 1;
        assert_eq!(g.nearby(), None);
        g.pos = level::NODES[3];
        assert_eq!(g.nearby(), None);
        g.cleared = true;
        assert_eq!(g.nearby(), Some(3));
    }
    #[test]
    fn ray_rejects_objects_behind_player() {
        assert_eq!(ray(Vec3::ZERO, Vec3::NEG_Z, Vec3::Z), None);
    }
    #[test]
    fn ray_orders_overlapping_targets_by_depth() {
        let d = |z| ray(Vec3::ZERO, Vec3::NEG_Z, vec3(0.25, 0., z)).unwrap();
        assert!(d(-4.) < d(-8.));
    }
    #[test]
    fn ray_allows_glancing_hits_but_rejects_wide_misses() {
        let shot = |x| ray(Vec3::Y, Vec3::NEG_Z, vec3(x, 1., -6.));
        assert_eq!(shot(0.8), Some(6.));
        assert_eq!(shot(1.2), None);
    }
}

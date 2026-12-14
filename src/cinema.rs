//! Direct the gameplay camera without advancing combat or moving the player.
use super::*;
use std::f32::consts::TAU;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SceneId {
    Arrival,
    Passage,
    Gate,
    Warden,
    Ending,
}
impl SceneId {
    pub fn duration(self) -> f32 {
        match self {
            Self::Arrival => 9.,
            Self::Passage => 6.,
            Self::Gate | Self::Warden => 5.,
            Self::Ending => 6.,
        }
    }
    fn cue(self) -> &'static str {
        match self {
            Self::Arrival => "arrival.ogg",
            Self::Passage => "passage.ogg",
            Self::Gate => "unseal.ogg",
            Self::Warden => "awakening.ogg",
            Self::Ending => "transmit.ogg",
        }
    }
    fn chapter(self) -> &'static str {
        match self {
            Self::Arrival => "01    /    NULL CATHEDRAL",
            Self::Passage => "02    /    THE LAST TRAIN",
            Self::Gate => "03    /    THE CAUSEWAY",
            Self::Warden => "04    /    KEEPER OF VOICES",
            Self::Ending => "05    /    THE LAST CALL",
        }
    }
    fn line(self, t: f32, g: &Game) -> &'static str {
        match self {
            Self::Arrival if t < 3. => {
                "Nine years after my twin's funeral, her number lit up my phone."
            }
            Self::Arrival if t < 6. => "MARA    /    Follow my voice. Leave the others there.",
            Self::Arrival => "The cathedral split her call between the Archive and the Choir.",
            Self::Passage if t < 3. => {
                "Behind her voice I heard a train. The one that never came home."
            }
            Self::Passage => "MARA    /    Nine seventeen. Play the dispatch tape.",
            Self::Gate if t < 2.35 && g.trip.rescued => {
                "Forty-six names went out. One voice stayed behind."
            }
            Self::Gate if t < 2.35 => "I cut the feed. I could still hear them calling my name.",
            Self::Gate => "MARA    /    The north gate is open. Cross the Causeway.",
            Self::Warden if t < 2.4 => "WARDEN    /    I kept every voice she left behind.",
            Self::Warden => "WARDEN    /    Give me yours.",
            Self::Ending if g.trip.rescued && !g.saved && t < 3. => {
                "MARA    /    You kept your promise. Let me go."
            }
            Self::Ending if g.trip.rescued && !g.saved => {
                "I took my hand off the switch. The last light died."
            }
            Self::Ending if g.trip.rescued && t < 3. => {
                "The line was clear. I could hear her turn a page."
            }
            Self::Ending if g.trip.rescued && g.signals & 4 != 0 => {
                "MARA    /    Two knocks. Then one. Do you remember?"
            }
            Self::Ending if g.trip.rescued => "MARA    /    You missed the last page again.",
            Self::Ending if !g.saved && t < 3. => "I cut the line.",
            Self::Ending if !g.saved => "One by one, the voices stopped.",
            Self::Ending if g.signals & 4 != 0 && t < 3. => {
                "Two knocks, then one. I sent that voice home."
            }
            Self::Ending if g.signals & 4 != 0 => "MARA    /    Do you still have our old radio?",
            Self::Ending if t < 3. => "I chose the voice that sounded most like her.",
            Self::Ending => "Then I heard the others coming through.",
        }
    }
}
#[derive(Component)]
pub struct Cue;
#[derive(Component)]
pub struct Wind;
#[derive(Component)]
pub enum Decoration {
    Seraph,
    Halo(f32),
    Orbit(f32),
    Lane(f32, f32),
    Scanner(Vec3, f32),
    Signal(usize),
}
#[derive(Component)]
pub enum Caption {
    Mask,
    Label,
    Line,
    Skip,
    Fade,
}

fn smooth(t: f32) -> f32 {
    let t = t.clamp(0., 1.);
    t * t * (3. - 2. * t)
}
const ANGEL: Vec3 = vec3(0., 10.1, 26.);
const POD: Vec3 = vec3(0., 2.75, -12.85);

pub fn setup(
    mut c: Commands,
    a: Res<AssetServer>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    let glow = |r, g, b| StandardMaterial {
        base_color: Color::BLACK,
        emissive: LinearRgba::rgb(r, g, b),
        ..default()
    };
    let gold = mats.add(glow(8., 3.2, 0.21));
    let cold = mats.add(glow(0.04, 3.8, 6.));
    let purple = mats.add(glow(2.2, 0.04, 5.1));
    let ring = meshes.add(Torus::new(0.988, 1.));
    let bar = meshes.add(Cuboid::default());
    c.spawn((
        Wind,
        AudioPlayer::new(a.load("wind.ogg")),
        PlaybackSettings::LOOP.with_volume(Volume::Linear(0.)),
    ));
    c.spawn((
        Decoration::Seraph,
        model(&a, "seraph.glb"),
        Transform::from_translation(ANGEL),
    ));
    c.spawn((
        PointLight {
            color: Color::srgb(1., 0.54, 0.24),
            intensity: 136000.,
            range: 10.,
            ..default()
        },
        Transform::from_translation(ANGEL + vec3(1.6, 1.8, 3.1)),
    ));
    for (speed, radius, n) in [(0.27, 1.45, 32), (-0.18, 1.78, 48)] {
        c.spawn((
            Decoration::Halo(speed),
            Transform::default(),
            Visibility::default(),
        ))
        .with_children(|b| {
            b.spawn((
                Mesh3d(ring.clone()),
                MeshMaterial3d(gold.clone()),
                Transform::from_rotation(Quat::from_rotation_x(TAU * 0.25))
                    .with_scale(Vec3::splat(radius)),
            ));
            for j in 0..n {
                let q = Quat::from_rotation_z(TAU * j as f32 / n as f32);
                let h = if j % 4 == 0 { 0.31 } else { 0.103 };
                b.spawn((
                    Mesh3d(bar.clone()),
                    MeshMaterial3d(gold.clone()),
                    Transform::from_translation(q * Vec3::Y * (radius + h * 0.6))
                        .with_scale(vec3(0.022, h, 0.026))
                        .with_rotation(q),
                ));
            }
        });
    }
    // Each observation deck has a slowly precessing astronomical instrument.
    let orb = meshes.add(Sphere::new(0.44));
    for sign in [-1., 1.] {
        c.spawn((
            Decoration::Orbit(sign),
            Visibility::default(),
            Transform::default(),
        ))
        .with_children(|b| {
            let color = if sign < 0. {
                gold.clone()
            } else {
                purple.clone()
            };
            for i in 0..4 {
                let r = Quat::from_euler(EulerRot::YXZ, i as f32 * 0.88, i as f32 * 0.41, 0.48);
                b.spawn((
                    Mesh3d(ring.clone()),
                    MeshMaterial3d(color.clone()),
                    Transform::from_rotation(r).with_scale(Vec3::splat(1.37 + i as f32 * 0.5)),
                ));
                b.spawn((
                    Mesh3d(orb.clone()),
                    MeshMaterial3d(cold.clone()),
                    Transform::from_translation(r * Vec3::X * (1.37 + i as f32 * 0.5))
                        .with_scale(Vec3::splat(0.32)),
                ));
            }
            b.spawn((Mesh3d(orb.clone()), MeshMaterial3d(color)));
        });
    }
    // Status lights run toward the wings. Scanners sweep individual pods.
    for side in [-1., 1.] {
        for z in [-1., 1.] {
            for i in 0..4 {
                c.spawn((
                    Decoration::Lane(side, i as f32 * 5.),
                    Mesh3d(bar.clone()),
                    MeshMaterial3d(if side < 0. {
                        gold.clone()
                    } else {
                        purple.clone()
                    }),
                    Transform::from_xyz(side * 10., 0.42, 36. + 1.84 * z)
                        .with_scale(vec3(1.14, 0.046, 0.055)),
                ));
            }
        }
    }
    for (x, row) in [(-44., 6), (44., 7), (-4., 13), (4., 13)] {
        for j in row..=row + 3 {
            let base = vec3(x, 0., j as f32 * 4.);
            if !level::tile((x / 4.) as i32, j)
                || level::tile((x / 4.) as i32 + x.signum() as i32, j)
            {
                continue;
            }
            let anchor = base + Vec3::X * x.signum() * 0.77;
            c.spawn((
                Decoration::Scanner(anchor, j as f32 * 1.4),
                Mesh3d(bar.clone()),
                MeshMaterial3d(cold.clone()),
                Transform::from_translation(anchor).with_scale(vec3(0.02, 0.017, 1.22)),
            ));
        }
    }
    for i in 0..96 {
        c.spawn((
            Decoration::Signal(i),
            Visibility::Hidden,
            Mesh3d(bar.clone()),
            MeshMaterial3d(if i % 4 == 0 {
                gold.clone()
            } else {
                cold.clone()
            }),
            Transform::default(),
        ));
    }
    for top in [0., 88.5] {
        c.spawn((
            Caption::Mask,
            Visibility::Hidden,
            GlobalZIndex(18),
            BackgroundColor(Color::BLACK),
            Node {
                position_type: PositionType::Absolute,
                top: percent(top),
                width: percent(100.),
                height: percent(11.5),
                ..default()
            },
        ));
    }
    for (part, text, x, y, size, alignment, color) in [
        (
            Caption::Label,
            "",
            4.,
            4.45,
            1.05,
            Justify::Left,
            Color::srgb(0.38, 0.91, 1.),
        ),
        (
            Caption::Skip,
            "SPACE   /   SKIP",
            82.,
            4.45,
            1.05,
            Justify::Right,
            Color::srgb(0.73, 0.75, 0.83),
        ),
        (
            Caption::Line,
            "",
            0.,
            92.2,
            1.35,
            Justify::Center,
            Color::WHITE,
        ),
    ] {
        c.spawn((
            part,
            GlobalZIndex(19),
            Visibility::Hidden,
            Text::new(text),
            TextColor(color),
            TextFont::from_font_size(FontSize::Vw(size)),
            TextLayout::justify(alignment),
            Node {
                position_type: PositionType::Absolute,
                left: percent(x),
                top: percent(y),
                width: percent(if x == 0. {
                    100.
                } else if x > 50. {
                    14.
                } else {
                    53.
                }),
                ..default()
            },
        ));
    }
    c.spawn((
        Caption::Fade,
        GlobalZIndex(17),
        Visibility::Hidden,
        BackgroundColor(Color::BLACK),
        Node {
            position_type: PositionType::Absolute,
            width: percent(100.),
            height: percent(100.),
            ..default()
        },
    ));
}

fn shot(scene: SceneId, t: f32, g: &Game) -> (Transform, f32) {
    let (eye, focus, fov) = match scene {
        SceneId::Arrival if t < 3. => {
            let f = t / 3.;
            (
                vec3(-18.5, 13.8, 50.).lerp(vec3(-5., 7.4, 45.), f),
                vec3(1., 5., 31.).lerp(vec3(0., 8.6, 26.), f),
                1.06,
            )
        }
        SceneId::Arrival if t < 6. => {
            let f = (t - 3.) / 3.;
            (
                vec3(4.4, 9., 33.8).lerp(vec3(-1.45, 12.9, 30.), f),
                ANGEL + Vec3::Y * (1.24 + 1.32 * f),
                0.84 - 0.13 * f,
            )
        }
        SceneId::Arrival => {
            let f = smooth((t - 6.) / 3.);
            (
                vec3(-2.2, 2.72, 63.4).lerp(level::START, f),
                vec3(-4.54, 2.25, 60.).lerp(vec3(0., 1.75, 48.), f),
                0.85 + 0.39 * f,
            )
        }
        SceneId::Passage if t < 3. => {
            let f = t / 3.;
            (
                vec3(211.3, 2.32, 10.).lerp(vec3(211.2, 1.55, -0.4), f),
                vec3(216., 2., -3.8).lerp(vec3(215., 2.3, -10.), f),
                1.12,
            )
        }
        SceneId::Passage => {
            let f = smooth((t - 3.) / 3.);
            (
                vec3(199., 4.8, 3.5).lerp(vec3(200., 1.75, 11.5), f),
                vec3(200., 6.2, -13.).lerp(vec3(200., 1.75, -12.), f),
                0.9 + 0.34 * f,
            )
        }
        SceneId::Gate if t < 2. => {
            let f = t / 2.;
            (
                vec3(-1.32, 0.75, 28.).lerp(vec3(0., 2., 21.), f),
                vec3(0., 2.7, 16.),
                0.89,
            )
        }
        SceneId::Gate => {
            let f = smooth((t - 2.) / 3.);
            (
                vec3(0., 2., 21.).lerp(level::CAUSEWAY, f),
                vec3(0., 2.7, 16.).lerp(level::CAUSEWAY - Vec3::Z * 30., f),
                0.89 + f * 0.35,
            )
        }
        SceneId::Warden if t < 2.4 => {
            let f = t / 2.4;
            (
                vec3(-7.1, 2., 2.).lerp(vec3(-2., 2.52, 1.4), f),
                vec3(0., 4.18 + 6.8 * (1. - smooth(f)), -4.),
                0.98,
            )
        }
        SceneId::Warden => {
            let f = smooth((t - 2.4) / 2.6);
            (
                vec3(0.32, 3.94, 0.3).lerp(g.pos, f),
                vec3(0., 3.92, -4.),
                0.72 + 0.52 * f,
            )
        }
        SceneId::Ending if t < 3. => {
            let f = t / 3.;
            (
                vec3(-2.3, 2.4, -9.4).lerp(vec3(0.62, 3.52, -10.8), f),
                POD + Vec3::Y * (0.71 + 0.11 * f),
                0.87 - 0.13 * f,
            )
        }
        SceneId::Ending => {
            let f = smooth((t - 3.) / 3.);
            (
                vec3(1.2, 2.8, -8.).lerp(vec3(6.6, 6.5, 4.), f),
                POD + Vec3::Y * if g.saved { 5.4 * f } else { 0. },
                0.96,
            )
        }
    };
    (
        Transform::from_translation(eye).looking_at(focus, Vec3::Y),
        fov,
    )
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn direct(
    mut c: Commands,
    mut g: ResMut<Game>,
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    a: Res<AssetServer>,
    mut camera: Single<(&mut Transform, &mut Projection), With<Camera3d>>,
    mut guns: Query<&mut Visibility, With<Gun>>,
    mut cursor: Single<&mut CursorOptions>,
    window: Single<&Window>,
    cues: Query<Entity, With<Cue>>,
    mut wind: Query<&mut AudioSink, With<Wind>>,
) {
    let dt = time.delta_secs().min(0.05);
    let active = window.focused || std::env::var_os("ICE_CAPTURE").is_some();
    if matches!(g.mode, Mode::Film(_) | Mode::Memory | Mode::Bell) && active
        || g.running()
        || g.mode == Mode::Title
    {
        g.ambient_time += dt;
    }
    if let Ok(mut sink) = wind.single_mut() {
        let exterior = level::exterior(level::cell(g.pos)) || (!g.in_transit() && g.pos.z < 14.);
        let target = match g.mode {
            Mode::Live if exterior && !g.map => 0.15,
            Mode::Film(_) => 0.095,
            _ => 0.,
        };
        let old = sink.volume().to_linear();
        sink.set_volume(Volume::Linear(old + (target - old) * (dt * 3.4)));
    }
    if g.memory < 9 && g.in_transit() && matches!(g.mode, Mode::Memory | Mode::Bell) {
        let (from, to) = match g.memory {
            4 => (vec3(198., 2.2, -1.), vec3(195.6, 5.7, -13.5)),
            5 => (vec3(192., 2.5, -29.), vec3(195., 4.4, -38.)),
            6 => (vec3(208., 2.7, -29.), vec3(197., 4.45, -42.)),
            _ => (vec3(198., 2.15, -74.), vec3(194., 6.6, -89.)),
        };
        *camera.0 = Transform::from_translation(from).looking_at(to, Vec3::Y);
        for mut v in &mut guns {
            *v = Visibility::Hidden;
        }
        return;
    }
    let Mode::Film(scene) = g.mode else { return };
    let t = g.film_time;
    if t == 0. {
        c.spawn((
            Cue,
            AudioPlayer::new(a.load(scene.cue())),
            PlaybackSettings::ONCE.with_volume(Volume::Linear(0.64)),
        ));
        for mut v in &mut guns {
            *v = Visibility::Hidden;
        }
        lock(&mut cursor, false);
    }
    let skip = t > 0. && keys.any_just_pressed([KeyCode::Space, KeyCode::Enter, KeyCode::Escape]);
    let (pose, fov) = shot(scene, t, &g);
    *camera.0 = pose;
    if let Projection::Perspective(p) = &mut *camera.1 {
        p.fov = fov;
    }
    g.film_time += dt;
    if !skip && t + 0.0001 < scene.duration() {
        return;
    }
    for e in &cues {
        c.entity(e).despawn();
    }
    if let Projection::Perspective(p) = &mut *camera.1 {
        p.fov = 1.24;
    }
    if scene == SceneId::Ending {
        *camera.0 = shot(scene, scene.duration(), &g).0;
        g.mode = Mode::Won;
        return;
    }
    *camera.0 = Transform::from_translation(g.pos).with_rotation(Quat::from_euler(
        EulerRot::YXZ,
        g.yaw,
        g.pitch,
        0.,
    ));
    if scene == SceneId::Gate {
        g.notify("LINE 09 COMPLETE    /    Cross the open gate", 3.);
    }
    // Let control place the view model before revealing it on the next tick.
    g.mode = if active { Mode::Live } else { Mode::Pause };
    if active && std::env::var_os("ICE_CAPTURE").is_none() {
        lock(&mut cursor, true);
    }
}

pub fn captions(
    g: Res<Game>,
    mut q: Query<(
        &Caption,
        &mut Visibility,
        Option<&mut Text>,
        Option<&mut BackgroundColor>,
    )>,
) {
    for (part, mut v, text, bg) in &mut q {
        let Mode::Film(scene) = g.mode else {
            *v = Visibility::Hidden;
            continue;
        };
        *v = Visibility::Visible;
        let t = g.film_time;
        if let Some(mut text) = text {
            let line = match part {
                Caption::Label => scene.chapter(),
                Caption::Line => scene.line(t, &g),
                _ => continue,
            };
            if text.0 != line {
                text.0 = line.into();
            }
        }
        if let Some(mut bg) = bg
            && matches!(part, Caption::Fade)
        {
            let edge = t.min(scene.duration() - t);
            bg.0 = Color::BLACK.with_alpha(1. - smooth(edge / 0.32));
        }
    }
}

#[allow(clippy::type_complexity)]
pub fn stage(
    g: Res<Game>,
    mut decor: Query<(&Decoration, &mut Transform, &mut Visibility), Without<Enemy>>,
    mut gate: Single<&mut Transform, (With<Gate>, Without<Decoration>, Without<Enemy>)>,
    mut actors: Query<(&Enemy, &mut Transform)>,
) {
    let t = g.ambient_time;
    let s = g.film_time;
    let lift = if g.mode == Mode::Film(SceneId::Gate) {
        smooth((s - 2.) / 1.45)
    } else if g.open() {
        1.
    } else {
        0.
    };
    gate.translation.y = lift * 6.1;
    if g.mode == Mode::Film(SceneId::Warden) {
        for (enemy, mut pose) in &mut actors {
            if enemy.kind == Kind::Warden {
                pose.translation.y = 3.28 + 7.2 * (1. - smooth(s / 2.4)) + 0.18 * (s * 4.).sin();
                pose.rotation = Quat::from_rotation_y(-0.76 * (1. - smooth(s / 2.4)));
            }
        }
    }
    let statue = ANGEL + Vec3::Y * 0.28 * (t * 0.92).sin();
    for (part, mut pose, mut v) in &mut decor {
        match *part {
            Decoration::Seraph => pose.translation = statue,
            Decoration::Halo(rate) => {
                pose.translation = statue + vec3(0., 2.72, -0.45);
                pose.rotation = Quat::from_rotation_z(rate * t);
            }
            Decoration::Orbit(side) => {
                pose.translation = vec3(28. * side, 5.65 + 0.33 * t.sin(), 52.);
                pose.rotation = Quat::from_euler(EulerRot::YXZ, t * side * 0.6, t * 0.46, t * 0.21);
            }
            Decoration::Lane(side, phase) => {
                pose.translation.x = side * (10. + (t * 6. + phase).rem_euclid(20.));
            }
            Decoration::Scanner(p, phase) => {
                pose.translation = p.with_y(1.91 + 1.36 * (t * 1.14 + phase).sin());
            }
            Decoration::Signal(i) => {
                let f = i as f32;
                let age = s - 1.04 - f * 0.025;
                let single = g.saved && (g.trip.rescued || g.signals & 4 != 0);
                if g.mode != Mode::Film(SceneId::Ending) || age < 0. || (single && i > 36) {
                    *v = Visibility::Hidden;
                    continue;
                }
                *v = Visibility::Visible;
                let phase = if single {
                    age * 3.2
                } else {
                    age * 2.6 + f * 2.49
                };
                let radius = if single {
                    0.54
                } else {
                    0.27 + age * (0.2 + (f * 1.7).sin().abs())
                };
                let y = if g.saved {
                    age * age * 0.68
                } else {
                    -age * 1.12
                };
                pose.translation =
                    POD + vec3(radius * phase.cos(), y + 0.32, 0.86 + radius * phase.sin());
                pose.scale = vec3(0.052, 0.12 + age * 0.078, 0.052)
                    * if g.saved { 1. } else { 1. - smooth(age / 2.6) };
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_cut_has_a_finite_camera_and_suspends_combat() {
        let mut g = Game::default();
        for scene in [
            SceneId::Arrival,
            SceneId::Passage,
            SceneId::Gate,
            SceneId::Warden,
            SceneId::Ending,
        ] {
            g.pos = vec3(0., 1.75, 11.);
            g.mode = Mode::Live;
            g.start_scene(scene);
            assert!(!g.running());
            for frame in 0..=(scene.duration() * 30.) as usize {
                let (pose, lens) = shot(scene, frame as f32 / 30., &g);
                assert!(pose.translation.is_finite() && pose.rotation.is_normalized());
                assert!((0.45..1.45).contains(&lens));
            }
        }
    }
    #[test]
    fn ending_tracks_the_choice_and_the_recording() {
        let ending = |saved, signals| {
            SceneId::Ending.line(
                4.,
                &Game {
                    saved,
                    signals,
                    ..default()
                },
            )
        };
        assert_ne!(ending(true, 3), ending(true, 7));
        assert_ne!(ending(true, 7), ending(false, 7));
        assert_eq!(ending(false, 3), ending(false, 7));
    }
}

use super::*;

const PAPER: Color = Color::srgb(0.013, 0.019, 0.047);
const GRID: Color = Color::srgb(0.042, 0.078, 0.127);
const CYAN: Color = Color::srgb(0.21, 0.95, 1.0);
const INK: Color = Color::srgb(0.86, 0.94, 1.0);
const GOLD: Color = Color::srgb(1.0, 0.74, 0.18);
const GREEN: Color = Color::srgb(0.25, 0.96, 0.63);
const RED: Color = Color::srgb(1.0, 0.19, 0.29);
const TILE: f32 = 3.3;
const LINE_TILE: f32 = 2.4;
const BLOSSOM: Color = Color::srgb(1., 0.4, 0.67);
const LOG: Color = Color::srgb(1., 0.55, 0.9);

#[derive(Component)]
pub struct Chart;
#[derive(Component)]
pub struct Pointer;
#[derive(Component)]
pub struct Mission;
#[derive(Component)]
pub enum Layer {
    Core,
    Section(bool),
    Atlas(bool),
    Player,
}
#[derive(Component)]
pub enum Legend {
    Total,
    Listing(usize),
    Destination,
    Location,
    CoreGate,
    Dispatch,
    Memorials,
    Bell,
    Power,
    Pump,
    Logs,
}
#[derive(Component)]
pub enum Pin {
    District(usize),
    Signal(u8),
    Recording(usize),
    Crossing(u8),
    Gate,
    Core,
    Pod,
    Cache(u8),
    Relay(usize),
    Power,
    Key,
    Pump,
    Lift,
    Regulator,
    Log(u8),
}

// The district floor is one RGBA texture per chapter. Regenerate only when
// the route changes. A UI node for every floor tile would swamp the HUD.
const PIXELS: usize = 10;
const WIDTH: usize = 45;
const ATLAS_X: f32 = 25.;
const ATLAS_Y: f32 = 47.;
const ATLAS_YELLOW: Color = Color::srgb(1., 0.78, 0.28);

#[derive(Resource)]
pub struct Atlas {
    images: [Handle<Image>; 2],
    showing: bool,
    selected: usize,
    was_open: bool,
    distance: Option<usize>,
}

fn bounds(line: bool) -> (IVec2, usize, f32) {
    if line {
        (ivec2(28, 4), 53, 1.)
    } else {
        (ivec2(-22, 15), 71, 0.92)
    }
}
fn atlas_project(line: bool, p: Vec3) -> (f32, f32) {
    let (start, height, scale) = bounds(line);
    let local = (p.xz() / 4. - start.as_vec2() + Vec2::splat(0.5))
        - vec2(WIDTH as f32, height as f32) * 0.5;
    (ATLAS_X + local.x * scale, ATLAS_Y + local.y * scale)
}

fn raster(line: bool, route: &[IVec2]) -> Image {
    use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};
    let (base, rows, _) = bounds(line);
    let width = WIDTH * PIXELS;
    let height = rows * PIXELS;
    let mut pixels = vec![0; 4 * width * height];
    let mut set = |x: usize, y: usize, col: [u8; 3]| {
        let i = 4 * (y * width + x);
        pixels[i..i + 3].copy_from_slice(&col);
        pixels[i + 3] = 255;
    };
    let in_map = |v: IVec2| {
        let d = (v - base).as_uvec2();
        d.x < WIDTH as u32 && d.y < rows as u32 && district::index(v).is_some()
    };
    for row in 0..rows {
        for col in 0..WIDTH {
            let v = base + ivec2(col as i32, row as i32);
            if !in_map(v) {
                continue;
            }
            let sector = district::index(v).unwrap_or_default();
            let (fill, edge) = match (sector + sector / 3) % 3 {
                _ if district::glyph(sector, v - district::center(sector)) == b'~' => {
                    ([129, 53, 56], [244, 105, 45])
                }
                _ if sector == 13 && district::height(level::world(v)) > 0. => {
                    ([88, 74, 48], [251, 190, 56])
                }
                0 => ([15, 55, 83], [42, 165, 216]),
                1 => ([21, 76, 84], [66, 197, 183]),
                _ => ([51, 40, 97], [147, 106, 246]),
            };
            let [north, east, south, west] = level::STEPS.map(|d| !in_map(v + d));
            for y in 0..PIXELS {
                for x in 0..PIXELS {
                    let wall = (north && y < 2)
                        || (south && y + 2 >= PIXELS)
                        || (east && x + 2 >= PIXELS)
                        || (west && x < 2);
                    set(
                        col * PIXELS + x,
                        row * PIXELS + y,
                        if wall { edge } else { fill },
                    );
                }
            }
        }
    }
    for &point in route {
        if !in_map(point) {
            continue;
        }
        let d = (point - base).as_uvec2();
        for y in 3..7 {
            for x in 3..7 {
                set(
                    d.x as usize * PIXELS + x,
                    d.y as usize * PIXELS + y,
                    [255, 238, 176],
                );
            }
        }
    }
    Image::new(
        Extent3d {
            width: width as u32,
            height: height as u32,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        pixels,
        TextureFormat::Rgba8UnormSrgb,
        default(),
    )
}
fn draw_atlas(plan: &mut ChildSpawnerCommands, line: bool, image: Handle<Image>) {
    let (_, rows, scale) = bounds(line);
    let w = WIDTH as f32 * scale;
    let h = rows as f32 * scale;
    plan.spawn((
        ImageNode::new(image),
        rect(ATLAS_X - w * 0.5, ATLAS_Y - h * 0.5, w, h),
    ));
    plan.spawn(label(
        3.,
        3.,
        3.15,
        if line {
            "LINE 09  /  DISTRICTS"
        } else {
            "CATHEDRAL  /  DISTRICTS"
        },
        INK,
    ));
    plan.spawn(label(3., 7.3, 1.74, "M   BACK TO CORE MAP", CYAN));
    plan.spawn((Legend::Total, label(72., 4.65, 1.95, "", CYAN)));
    plan.spawn(label(52., 14., 2.05, "RELAY DIRECTORY", CYAN));
    plan.spawn(label(
        52.,
        17.5,
        1.68,
        "LEFT / RIGHT   SET    BKSP   RESET",
        INK,
    ));
    let step = if line { 4.68 } else { 3.72 };
    for id in district::bounds(line) {
        let i = id - district::bounds(line).start;
        let row = 22. + step * i as f32;
        plan.spawn((
            Pin::District(id),
            rect(0., 0., 2.46, 2.46),
            ZIndex(2),
            BackgroundColor(GOLD),
        ))
        .with_child(label(0.30, 0.26, 1.66, &format!("{:02}", i + 1), PAPER));
        plan.spawn((Legend::Listing(id), label(52., row, 1.96, "", INK)));
    }
    for x in if line { &[50][..] } else { &[-7, 7][..] } {
        let (x, y) = atlas_project(line, level::world(ivec2(*x, bounds(line).0.y)));
        plan.spawn(label(x - 0.76, y - 2.35, 2.05, "^", INK));
    }
    if line {
        plan.spawn(label(13., 75.8, 1.72, "NORTH TO LAST PLATFORM", INK));
    }
    plan.spawn((Legend::Destination, label(52., 68., 1.94, "", ATLAS_YELLOW)));
    plan.spawn((Legend::Location, label(52., 72., 1.86, "", CYAN)));
    plan.spawn(label(
        52.,
        77.,
        1.66,
        "FINISH TWO DISTRICTS TO ADVANCE",
        INK,
    ));
    for (x, color, text) in [
        (3., CYAN, "YOU"),
        (14., GOLD, "RELAY"),
        (27., GREEN, "ACTIVE"),
        (43., INK, "ROUTE"),
    ] {
        plan.spawn((rect(x, 91., 1.35, 1.35), BackgroundColor(color)));
        plan.spawn(label(x + 2.25, 90.48, 1.8, text, INK));
    }
    plan.spawn(label(76., 90.48, 1.8, "RELEASE TAB", CYAN));
}

impl Atlas {
    fn refresh(&mut self, keys: &ButtonInput<KeyCode>, g: &mut Game, images: &mut Assets<Image>) {
        let line = g.in_transit();
        let cell = level::cell(g.pos);
        let district = district::index(cell);
        let range = district::bounds(line);
        let mut dirty = !self.was_open;
        if !self.was_open {
            self.was_open = true;
            self.showing = district.is_some();
            self.selected = g
                .net
                .goal
                .filter(|i| range.contains(i))
                .unwrap_or_else(|| district::suggested(g));
        }
        if keys.just_pressed(KeyCode::KeyM) {
            self.showing = !self.showing;
            dirty = true;
        }
        if keys.just_pressed(KeyCode::Backspace) {
            g.net.goal = None;
            self.selected = district::suggested(g);
            dirty = true;
        }
        for (key, shift) in [
            (KeyCode::ArrowRight, 1),
            (KeyCode::ArrowLeft, range.len() - 1),
        ] {
            if keys.just_pressed(key) {
                self.selected = range.start + (self.selected - range.start + shift) % range.len();
                g.net.goal = Some(self.selected);
                self.showing = true;
                dirty = true;
            }
        }
        if !dirty || !self.showing {
            return;
        }
        let end = level::cell(district::waypoint(g, self.selected));
        let steps = level::routes(end, g.access());
        let mut route = Vec::new();
        let mut v = cell;
        self.distance = None;
        while let Some(&next) = steps.get(&v) {
            if v == end {
                self.distance = Some(route.len() * 4);
                break;
            }
            if route.len() >= steps.len() {
                break;
            }
            route.push(v);
            v = next;
        }
        if let Some(mut texture) = images.get_mut(&self.images[usize::from(line)]) {
            *texture = raster(line, &route);
        }
    }
}

// Map units are percentages of the shorter viewport dimension.
fn project(x: f32, z: f32) -> (f32, f32) {
    (48. + x * TILE / 4., 25.5 + z * TILE / 4.)
}

fn line_project(x: f32, z: f32) -> (f32, f32) {
    (
        48. + (x - 200.) * LINE_TILE / 4.,
        47. + (z + 40.) * LINE_TILE / 4.,
    )
}

fn rect(x: f32, y: f32, w: f32, h: f32) -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: vmin(x),
        top: vmin(y),
        width: vmin(w),
        height: vmin(h),
        ..default()
    }
}

fn label(x: f32, y: f32, size: f32, text: &str, color: Color) -> impl Bundle {
    (
        Text::new(text.to_owned()),
        TextFont::from_font_size(FontSize::VMin(size)),
        TextColor(color),
        Node {
            position_type: PositionType::Absolute,
            left: vmin(x),
            top: vmin(y),
            ..default()
        },
        ZIndex(4),
    )
}

fn floor(plan: &mut ChildSpawnerCommands, transit: bool) {
    let (columns, rows, project_cell, width) = if transit {
        (
            46..=54,
            -23..=3,
            line_project as fn(f32, f32) -> (f32, f32),
            LINE_TILE,
        )
    } else {
        (
            -12..=12,
            -3..=16,
            project as fn(f32, f32) -> (f32, f32),
            TILE,
        )
    };
    for i in columns {
        for j in rows.clone() {
            if !level::tile(i, j) || district::index(ivec2(i, j)).is_some() {
                continue;
            }
            let (cx, cy) = project_cell(i as f32 * 4., j as f32 * 4.);
            let x = cx - width / 2.;
            let y = cy - width / 2.;
            let (fill, edge) = if transit {
                match j {
                    -23..=-17 => (Color::srgb(0.25, 0.18, 0.07), GOLD),
                    -13..=-7 => (Color::srgb(0.23, 0.085, 0.17), BLOSSOM),
                    -3..=3 => (Color::srgb(0.035, 0.19, 0.25), CYAN),
                    _ => (Color::srgb(0.34, 0.21, 0.12), GOLD),
                }
            } else if j < 4 {
                (
                    Color::srgb(0.18, 0.055, 0.105),
                    Color::srgb(0.8, 0.17, 0.31),
                )
            } else if level::bridge(ivec2(i, j)) {
                (Color::srgb(0.34, 0.21, 0.12), GOLD)
            } else if level::exterior(ivec2(i, j)) {
                (Color::srgb(0.035, 0.25, 0.28), CYAN)
            } else if i > 5 {
                (Color::srgb(0.14, 0.085, 0.235), Color::srgb(0.67, 0.44, 1.))
            } else {
                (Color::srgb(0.033, 0.137, 0.2), Color::srgb(0.12, 0.63, 0.8))
            };
            plan.spawn((
                rect(x, y, width - 0.09, width - 0.09),
                BackgroundColor(fill),
                ZIndex(1),
            ));
            let t = 0.22;
            for (di, dj, node) in [
                (-1, 0, rect(x, y, t, width)),
                (1, 0, rect(x + width - t, y, t, width)),
                (0, -1, rect(x, y, width, t)),
                (0, 1, rect(x, y + width - t, width, t)),
            ] {
                if !level::tile(i + di, j + dj) {
                    plan.spawn((node, BackgroundColor(edge), ZIndex(2)));
                }
            }
        }
    }
}

fn marker(plan: &mut ChildSpawnerCommands, (x, y): (f32, f32), pin: Pin) {
    let (w, h, angle, color) = match pin {
        Pin::Log(_) => (1.42, 1.86, 0., LOG),
        _ => (1.8, 1.8, 45., GOLD),
    };
    plan.spawn((
        pin,
        rect(x - w / 2., y - h / 2., w, h),
        UiTransform::from_rotation(Rot2::degrees(angle)),
        BackgroundColor(color),
        ZIndex(5),
    ));
}

fn transit(plan: &mut ChildSpawnerCommands) {
    plan.spawn(label(3., 3., 3.4, "LINE 09", INK));
    plan.spawn(label(3., 7.45, 1.65, "SECTOR 02    M   DISTRICTS", CYAN));
    plan.spawn(label(36., 5., 1.65, "PLATFORM TO BELFRY", INK));
    floor(plan, true);
    plan.spawn((
        rect(47.42, 79.5, 1.16, 2.),
        BackgroundColor(CYAN),
        ZIndex(3),
    ));
    plan.spawn(label(50., 78.7, 1.68, "v   DISTRICTS   M", CYAN));
    for (z, number, name, color, legend) in [
        (-80., "03", "THE BELFRY", GOLD, Legend::Bell),
        (-40., "02", "GLASS GARDEN", BLOSSOM, Legend::Memorials),
        (0., "01", "LAST PLATFORM", CYAN, Legend::Dispatch),
    ] {
        let (_, y) = line_project(200., z);
        plan.spawn(label(5., y - 3.85, 1.75, number, color));
        plan.spawn(label(5., y - 1.35, 2.65, name, INK));
        plan.spawn((rect(28., y, 8., 0.14), BackgroundColor(color)));
        plan.spawn((legend, label(62., y - 1.15, 2., "", INK)));
    }
    for (index, p) in journey::POINTS.iter().enumerate() {
        marker(plan, line_project(p.x, p.z), Pin::Recording(index));
    }
    for (p, pin) in [
        (ops::KEY, Pin::Key),
        (ops::PUMP, Pin::Pump),
        (ops::LIFT, Pin::Lift),
        (ops::REGULATOR, Pin::Regulator),
        (ops::LOGS[1], Pin::Log(2)),
        (ops::LOGS[2], Pin::Log(4)),
    ] {
        marker(plan, line_project(p.x, p.z), pin);
    }
    // The stair treads lead to the key landing. The lift serves a separate deck.
    for step in 0..6 {
        let (x, y) = line_project(ops::KEY.x, 2.5 + step as f32 * 1.4);
        plan.spawn((
            rect(x - 0.78, y, 1.56, 0.21),
            BackgroundColor(INK),
            ZIndex(3),
        ));
    }
    let (x, y) = line_project(ops::REGULATOR.x, ops::REGULATOR.z);
    let (_, bottom) = line_project(ops::LIFT.x, ops::LIFT.z);
    plan.spawn((
        rect(x - 0.14, y, 0.28, bottom - y),
        BackgroundColor(INK),
        ZIndex(3),
    ));
    plan.spawn((Legend::Pump, label(62., 49.4, 1.85, "", GOLD)));
    for (z, bits) in [(-14., 1), (-54., 7)] {
        let (x, y) = line_project(200., z);
        plan.spawn((
            Pin::Crossing(bits),
            rect(x - 1.75, y - 0.32, 3.5, 0.64),
            BackgroundColor(RED),
            ZIndex(5),
        ));
    }
}

fn cathedral(plan: &mut ChildSpawnerCommands) {
    plan.spawn(label(3., 3., 3.4, "NULL CATHEDRAL", INK));
    plan.spawn(label(3., 7.45, 1.65, "SECTOR 01    M   DISTRICTS", CYAN));
    plan.spawn(label(
        38.,
        5.,
        1.65,
        "ORANGE   /   ROOFTOP CACHE",
        Color::srgb(1., 0.5, 0.14),
    ));
    floor(plan, false);
    for x in [-28., 28.] {
        let (cx, cy) = project(x, 56.);
        plan.spawn((
            rect(cx - 0.42, cy + 1.05, 0.84, 5.2),
            BackgroundColor(CYAN),
            ZIndex(3),
        ));
        plan.spawn(label(cx - 0.93, cy + 5., 2.3, "v", CYAN));
    }
    plan.spawn(label(4., 76.7, 1.68, "DISTRICTS   M", CYAN));
    plan.spawn(label(76., 76.7, 1.68, "DISTRICTS   M", CYAN));
    marker(plan, project(ops::SWITCH.x, ops::SWITCH.z), Pin::Power);
    marker(plan, project(ops::LOGS[0].x, ops::LOGS[0].z), Pin::Log(1));
    plan.spawn((Legend::Power, label(54.5, 65.9, 1.7, "", GOLD)));
    for (name, x, y) in [
        ("NULL CORE", 24., 24.),
        ("ARCHIVE", 15., 39.),
        ("CHOIR", 81., 39.),
        ("NAVE", 48., 50.6),
        ("WEST ROOF", 14., 69.),
        ("EAST ROOF", 82., 69.),
        ("INTAKE", 60., 73.8),
    ] {
        let w = name.len() as f32 * 1.32 + 2.;
        plan.spawn((
            rect(x - w / 2., y - 0.4, w, 3.25),
            BackgroundColor(PAPER.with_alpha(0.9)),
            ZIndex(3),
        ));
        plan.spawn(label(x - w / 2. + 1., y, 2.15, name, INK));
    }
    for (p, pin) in [
        (level::NODES[0], Pin::Signal(1)),
        (level::NODES[1], Pin::Signal(2)),
        (level::NODES[2], Pin::Signal(4)),
        (level::NODES[3], Pin::Pod),
        (Vec3::ZERO, Pin::Core),
        (vec3(-28., 0., 52.), Pin::Cache(1)),
        (vec3(28., 0., 52.), Pin::Cache(2)),
        (relay::PADS[0], Pin::Relay(0)),
        (relay::PADS[1], Pin::Relay(1)),
    ] {
        marker(plan, project(p.x, p.z), pin);
    }
    let (x, y) = project(0., level::GATE);
    plan.spawn((
        Pin::Gate,
        rect(x - 2., y - 0.45, 4., 0.9),
        BackgroundColor(RED),
        ZIndex(5),
    ));
    plan.spawn((
        Legend::CoreGate,
        label(x + 3., y - 1.05, 1.85, "GATE SEALED", RED),
    ));
}

fn core(plan: &mut ChildSpawnerCommands) {
    plan.spawn(label(73.5, 3.2, 1.9, "NORTH   /   UP", INK));
    plan.spawn((rect(73.55, 7.13, 1.28, 1.65), BackgroundColor(LOG)));
    plan.spawn((Legend::Logs, label(75.8, 6.9, 1.69, "", LOG)));
    for row in 0..=10 {
        plan.spawn((
            rect(6.75, 13.95 + row as f32 * TILE * 2., 82.5, 0.11),
            BackgroundColor(GRID),
        ));
    }
    for col in 0..=12 {
        plan.spawn((
            rect(8.4 + col as f32 * TILE * 2., 13.95, 0.11, 66.),
            BackgroundColor(GRID),
        ));
    }
    plan.spawn((Layer::Section(false), rect(0., 0., 96., 96.)))
        .with_children(cathedral);
    plan.spawn((
        Layer::Section(true),
        rect(0., 0., 96., 96.),
        Visibility::Hidden,
    ))
    .with_children(transit);
    for (x, text, color) in [
        (3., "YOU", CYAN),
        (15., "OBJECTIVE", GOLD),
        (34., "RECOVERED", GREEN),
        (53., "SEALED", RED),
    ] {
        plan.spawn((rect(x, 91., 1.4, 1.4), BackgroundColor(color)));
        plan.spawn(label(x + 2.5, 90.55, 1.78, text, INK));
    }
    plan.spawn((
        rect(65., 91., 1.4, 1.4),
        BackgroundColor(Color::srgb(0.34, 0.21, 0.12)),
    ));
    plan.spawn(label(67., 90.55, 1.78, "BRIDGE", INK));
    plan.spawn(label(80., 90.55, 1.78, "RELEASE TAB", CYAN));
}

fn draw(plan: &mut ChildSpawnerCommands, images: [Handle<Image>; 2]) {
    plan.spawn((rect(3., 10.7, 90., 0.17), BackgroundColor(GRID)));
    plan.spawn((rect(3., 82., 90., 0.17), BackgroundColor(GRID)));
    plan.spawn((Layer::Core, rect(0., 0., 96., 96.)))
        .with_children(core);
    for (line, image) in [false, true].into_iter().zip(images) {
        plan.spawn((
            Layer::Atlas(line),
            rect(0., 0., 96., 96.),
            Visibility::Hidden,
        ))
        .with_children(|b| draw_atlas(b, line, image));
    }
    plan.spawn((Pointer, Layer::Player, rect(0., 0., 3., 3.), ZIndex(8)))
        .with_children(|arrow| {
            for (x, rot) in [(0.56, 33.), (1.78, -33.)] {
                arrow.spawn((
                    rect(x, -0.28, 0.66, 2.65),
                    BackgroundColor(CYAN),
                    UiTransform::from_rotation(Rot2::degrees(rot)),
                ));
            }
            arrow.spawn((rect(1.12, 1.15, 0.76, 1.7), BackgroundColor(Color::WHITE)));
        });
    plan.spawn((Mission, label(3., 84.3, 2.2, "", INK)));
}

pub fn init(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    let maps = [false, true].map(|line| images.add(raster(line, &[])));
    commands.insert_resource(Atlas {
        images: maps.clone(),
        showing: false,
        selected: 0,
        was_open: false,
        distance: None,
    });
    commands
        .spawn((
            Chart,
            GlobalZIndex(12),
            Visibility::Hidden,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(PAPER.with_alpha(0.98)),
        ))
        .with_children(|overlay| {
            overlay
                .spawn(Node {
                    width: vmin(96),
                    height: vmin(96),
                    ..default()
                })
                .with_children(|b| draw(b, maps));
        });
}

#[allow(clippy::too_many_arguments)]
pub fn update(
    keys: Res<ButtonInput<KeyCode>>,
    mut g: ResMut<Game>,
    mut atlas: ResMut<Atlas>,
    mut images: ResMut<Assets<Image>>,
    mut root: Single<&mut Visibility, With<Chart>>,
    mut pointer: Single<(&mut Node, &mut UiTransform), With<Pointer>>,
    mut pins: Query<(&Pin, &mut BackgroundColor, &mut Node), Without<Pointer>>,
    mut layers: Query<(&Layer, &mut Visibility), Without<Chart>>,
    mut legends: Query<(&Legend, &mut Text, &mut TextColor)>,
    mut mission: Single<&mut Text, (With<Mission>, Without<Legend>)>,
) {
    if g.mode != Mode::Live || !keys.pressed(KeyCode::Tab) {
        atlas.was_open = false;
        **root = Visibility::Hidden;
        return;
    }
    **root = Visibility::Visible;
    let line = g.in_transit();
    atlas.refresh(&keys, &mut g, &mut images);
    let location = district::index(level::cell(g.pos));
    let expanded = atlas.showing;
    for (layer, mut visibility) in &mut layers {
        let visible = match *layer {
            Layer::Core => !expanded,
            Layer::Section(l) => !expanded && l == line,
            Layer::Atlas(l) => expanded && l == line,
            Layer::Player => location.is_some() == expanded,
        };
        *visibility = if visible {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    let (x, y) = if expanded {
        atlas_project(line, g.pos)
    } else if line {
        line_project(g.pos.x, g.pos.z)
    } else {
        project(g.pos.x, g.pos.z)
    };
    pointer.0.left = vmin(x - 1.5);
    pointer.0.top = vmin(y - 1.5);
    pointer.1.rotation = Rot2::radians(-g.yaw);
    let open = g.signals & 3 == 3;
    let found = g.trip.found;
    let garden_open = found & 7 == 7 && g.ops.pump == 2;
    let upstairs = g.pos.y > 5.8 || g.ops.lift > 4.6 && g.pos.xz().distance(ops::LIFT.xz()) < 2.;
    for (pin, mut color, mut node) in &mut pins {
        if let Pin::District(id) = *pin {
            let (x, y) = atlas_project(id >= 12, district::waypoint(&g, id));
            node.left = vmin(x - 1.23);
            node.top = vmin(y - 1.23);
        }
        color.0 = match *pin {
            Pin::District(id) if id == atlas.selected => Color::WHITE,
            Pin::District(id) if g.net.active & (1 << id) != 0 => GREEN,
            Pin::District(_) => GOLD,
            Pin::Log(bit) if g.ops.logs & bit == 0 => LOG,
            Pin::Power if !g.ops.power => GOLD,
            Pin::Key if !g.ops.key => GOLD,
            Pin::Pump if g.ops.pump < 2 && found & 1 != 0 => GOLD,
            Pin::Lift if garden_open && !g.ops.overloaded && !upstairs => GOLD,
            Pin::Regulator if garden_open && !g.ops.overloaded && upstairs => GOLD,
            Pin::Recording(i) if i < 3 && found & (1 << i) != 0 => GREEN,
            Pin::Recording(0) if !g.ops.key || g.net.count(true) < 2 => INK,
            Pin::Recording(3) if g.trip.broadcast => CYAN,
            Pin::Recording(3) if !g.ops.overloaded => INK,
            Pin::Recording(1 | 2) if found & 1 == 0 || g.ops.pump < 2 => INK,
            Pin::Recording(_) => GOLD,
            Pin::Crossing(7) if !garden_open => RED,
            Pin::Crossing(bits) if found & bits == bits => GREEN,
            Pin::Crossing(_) => RED,
            Pin::Signal(bit) if g.signals & bit != 0 => GREEN,
            Pin::Signal(4) => Color::NONE,
            Pin::Signal(_) if !g.ops.power || g.net.count(false) < 2 => INK,
            Pin::Signal(_) => GOLD,
            Pin::Gate if open => GREEN,
            Pin::Gate => RED,
            Pin::Core if open && !g.cleared && !g.shield => GOLD,
            Pin::Cache(bit) if g.caches & bit == 0 => Color::srgb(1., 0.5, 0.14),
            Pin::Relay(0) if g.shield => CYAN,
            Pin::Relay(_) if g.shield => GOLD,
            Pin::Pod if g.cleared => GOLD,
            _ => Color::NONE,
        };
    }
    for (legend, mut text, mut tint) in &mut legends {
        let (message, color) = match *legend {
            Legend::Total => {
                let count = district::bounds(line)
                    .filter(|&i| g.net.active & (1 << i) != 0)
                    .count();
                text.0 = format!(
                    "RELAYS   {:02} / {:02}",
                    count,
                    district::bounds(line).len()
                );
                tint.0 = if count >= 2 { GREEN } else { CYAN };
                continue;
            }
            Legend::Listing(id) => {
                let active = g.net.active & (1 << id) != 0;
                let cursor = if id == atlas.selected { ">" } else { " " };
                let n = id - district::bounds(id >= 12).start + 1;
                let status = if active { " +" } else { "" };
                text.0 = format!("{cursor} {n:02}  {}{status}", district::NAMES[id]);
                tint.0 = if id == atlas.selected {
                    GOLD
                } else if active {
                    GREEN
                } else {
                    INK
                };
                continue;
            }
            Legend::Destination => {
                text.0 = if let Some(meters) = atlas.distance {
                    format!(
                        "{}    {meters} m",
                        if g.net.goal == Some(atlas.selected) {
                            "TRACKING"
                        } else {
                            "SUGGESTED"
                        }
                    )
                } else {
                    "ROUTE LOCKED".into()
                };
                continue;
            }
            Legend::Location => {
                let current = location.map_or("CORE MAP", |id| district::NAMES[id]);
                text.0 = format!("YOU   /   {current}");
                continue;
            }
            Legend::Logs => {
                text.0 = format!("LOGS   {} / 3", g.ops.logs.count_ones());
                tint.0 = if g.ops.logs & 7 == 7 { GREEN } else { LOG };
                continue;
            }
            Legend::Power if !g.ops.power => ("BREAKER", GOLD),
            Legend::Power => ("", INK),
            Legend::CoreGate if open => ("GATE OPEN", GREEN),
            Legend::CoreGate => ("GATE SEALED", RED),
            Legend::Dispatch if !g.ops.key => ("KEY UP WEST STAIRS", GOLD),
            Legend::Dispatch if g.net.count(true) < 2 => ("SOUTH DISTRICTS", GOLD),
            Legend::Dispatch if found & 1 == 0 => ("DISPATCH TAPE", GOLD),
            Legend::Dispatch => ("TAPE RECOVERED", GREEN),
            Legend::Pump if found & 1 == 0 => ("", INK),
            Legend::Pump if g.ops.pump == 0 => ("NORTHWEST PUMP", GOLD),
            Legend::Pump if g.ops.pump == 1 => ("REMOVE ROTOR", GOLD),
            Legend::Pump => ("PUMP DISMANTLED", GREEN),
            Legend::Memorials => match found & 6 {
                0 => ("MEMORIALS   0 / 2", if found & 1 == 0 { INK } else { GOLD }),
                6 => ("MEMORIALS   2 / 2", GREEN),
                2 => ("EAST MEMORIAL LEFT", GOLD),
                _ => ("WEST MEMORIAL LEFT", GOLD),
            },
            Legend::Bell if g.trip.broadcast => ("ON AIR", CYAN),
            Legend::Bell if !garden_open => ("AWAITING SIGNAL", INK),
            Legend::Bell if g.ops.overloaded => ("RING THE BELL", GOLD),
            Legend::Bell if upstairs => ("REGULATOR", GOLD),
            Legend::Bell => ("WEST LIFT", GOLD),
        };
        text.0 = message.into();
        tint.0 = color;
    }
    if expanded {
        mission.0 = if location.is_some() {
            if g.net.count(line) >= 2 {
                "Use Q at a linked relay to return, or keep exploring."
            } else {
                "Follow the dots to your current district objective."
            }
        } else if atlas.distance.is_none() {
            if line {
                "Retrieve the access key at Last Platform."
            } else {
                "Restore Intake power to reach the rooftops."
            }
        } else if line {
            "Exit south of Last Platform. Follow the pale dots."
        } else {
            "Exit south of either rooftop. Follow the pale dots."
        }
        .into();
        return;
    }
    if let Some(task) = district::task(&g) {
        mission.0 = task.into();
        return;
    }
    if let Some(task) = g.ops.task(&g) {
        mission.0 = task.into();
        return;
    }
    if line {
        mission.0 = g.trip.task().into();
        return;
    }
    mission.0 = match g.signals & 3 {
        0 => "Recover both signals in the Archive and the Choir.",
        1 => "Find the second signal in the Choir.",
        2 => "Find the second signal in the Archive.",
        _ if g.shield => "West restores health. East grants overdrive. Pick one.",
        _ if g.cleared => "Reach the pod at the north end of the Null Core.",
        _ => "Enter the Null Core and destroy the Warden.",
    }
    .into();
}

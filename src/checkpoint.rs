//! Persist milestones. The normal retry code chooses a safe spawn and rebuilds
//! encounter state, so a save cannot put the player on a moving lift.
use super::*;
use std::path::{Path, PathBuf};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Record {
    transit: bool,
    cleared: bool,
    rescued: bool,
    key: bool,
    overloaded: bool,
    signals: u8,
    found: u8,
    pump: u8,
    logs: u8,
    caches: u8,
    weapon: usize,
    active: u32,
    prepared: u32,
    last: Option<usize>,
    intact: u128,
    kills: usize,
}

impl Record {
    fn capture(g: &Game) -> Self {
        Self {
            transit: g.in_transit(),
            cleared: g.cleared,
            rescued: g.trip.rescued,
            key: g.ops.key,
            overloaded: g.ops.overloaded,
            signals: g.signals,
            found: g.trip.found,
            pump: g.ops.pump,
            logs: g.ops.logs,
            caches: g.caches,
            weapon: g.weapon,
            active: g.net.active,
            prepared: g.net.prepared,
            last: g
                .net
                .last
                .filter(|_| district::index(level::cell(g.pos)).is_some()),
            intact: g.field.intact,
            kills: g.kills,
        }
    }

    fn encode(self) -> String {
        let values = [
            self.transit as u128,
            self.cleared as _,
            self.rescued as _,
            self.key as _,
            self.overloaded as _,
            self.signals as _,
            self.found as _,
            self.pump as _,
            self.logs as _,
            self.caches as _,
            self.weapon as _,
            self.active as _,
            self.prepared as _,
            self.last.map_or(0, |id| id + 1) as _,
            self.intact,
            self.kills as _,
        ];
        let fields = values.map(|n| n.to_string()).join(" ");
        format!("BLACK-ICE-1 {fields}\n")
    }

    fn decode(text: &str) -> Option<Self> {
        let mut numbers = text.strip_prefix("BLACK-ICE-1 ")?.split_whitespace();
        let mut next = |max: u128| numbers.next()?.parse::<u128>().ok().filter(|&x| x <= max);
        let mut flag = || next(1).map(|value| value == 1);
        let (transit, cleared, rescued, key, overloaded) =
            (flag()?, flag()?, flag()?, flag()?, flag()?);
        let record = Self {
            transit,
            cleared,
            rescued,
            key,
            overloaded,
            signals: next(7)? as u8,
            found: next(7)? as u8,
            pump: next(2)? as u8,
            logs: next(7)? as u8,
            caches: next(3)? as u8,
            weapon: next(2)? as usize,
            active: next((1 << 21) - 1)? as u32,
            prepared: next((1 << 21) - 1)? as u32,
            last: (next(21)? as usize).checked_sub(1),
            intact: next((1 << objects::MAP.len()) - 1)?,
            kills: next(usize::MAX as u128)? as usize,
        };
        if numbers.next().is_some()
            || record.last.is_some_and(|id| {
                !district::bounds(transit).contains(&id) || record.active & (1 << id) == 0
            })
            || (cleared && (transit || record.found != 7 || record.signals & 3 != 3))
        {
            return None;
        }
        Some(record)
    }

    fn restore(self) -> Game {
        let mut g = Game {
            signals: self.signals,
            cleared: self.cleared,
            caches: self.caches,
            weapon: self.weapon,
            kills: self.kills,
            ..default()
        };
        g.ops.power = true;
        g.ops.key = self.key;
        g.ops.overloaded = self.overloaded;
        g.ops.pump = self.pump;
        g.ops.logs = self.logs;
        g.trip.found = self.found;
        g.trip.rescued = self.rescued;
        g.net.active = self.active;
        g.net.prepared = self.prepared;
        g.net.drained = self.active & (1 << 12) != 0;
        g.net.last = self.last;
        g.field.intact = self.intact;
        g.pos = if let Some(id) = self.last {
            district::target(id)
        } else if self.transit {
            g.trip.checkpoint()
        } else {
            level::START
        };
        g.retry();
        g
    }
}

#[derive(Resource)]
struct Slot {
    file: PathBuf,
    previous: Option<Record>,
}

fn save_path() -> Option<PathBuf> {
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let base = if cfg!(target_os = "windows") {
        std::env::var_os("LOCALAPPDATA")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| {
                std::env::var_os("APPDATA")
                    .map(PathBuf::from)
                    .filter(|p| p.is_absolute())
            })?
    } else if cfg!(target_os = "macos") {
        home?.join("Library/Application Support")
    } else {
        std::env::var_os("XDG_DATA_HOME")
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
            .or_else(|| home.map(|p| p.join(".local/share")))?
    };
    Some(base.join("black-ice/checkpoint.txt"))
}

fn write(path: &Path, record: Record) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let temp = path.with_extension("tmp");
    std::fs::write(&temp, record.encode())?;
    std::fs::rename(temp, path)
}

pub fn install(app: &mut App) {
    // Scripted captures must never read or replace a player's run.
    let file = match std::env::var_os("ICE_CAPTURE") {
        Some(folder) if std::env::var_os("ICE_RECOVERY").is_some() => {
            PathBuf::from(folder).join("test-checkpoint.txt")
        }
        Some(_) => return,
        None => match save_path() {
            Some(file) => file,
            None => return,
        },
    };
    let previous = std::fs::read_to_string(&file)
        .ok()
        .and_then(|s| Record::decode(&s));
    if let Some(record) = previous {
        app.insert_resource(record.restore());
    }
    app.insert_resource(Slot { file, previous })
        .add_systems(Last, autosave);
}

fn autosave(mut g: ResMut<Game>, mut slot: ResMut<Slot>) {
    if !g.ops.power
        || matches!(g.mode, Mode::Title | Mode::Journal | Mode::Pause)
        || (g.mode == Mode::Memory && (g.memory == 8 || g.open() && g.memory < 2))
    {
        return;
    }
    let record = Record::capture(&g);
    if Some(record) == slot.previous {
        return;
    }
    if let Err(err) = write(&slot.file, record) {
        warn!("Cannot save checkpoint: {err}");
        g.notify("Checkpoint in memory only. Disk save failed.", 4.);
    }
    slot.previous = Some(record);
}

// Older builds had no file to import. Only offer this explicit reconstruction
// on an empty slot. The two story flags below select all six possible endings.
pub fn recovery_input(g: &mut Game, keys: &ButtonInput<KeyCode>) -> bool {
    if g.ops.power {
        return false;
    }
    if keys.just_pressed(KeyCode::F2) {
        g.recovery_tape = Some(false);
        return true;
    }
    let Some(tape) = g.recovery_tape else {
        return false;
    };
    if keys.just_pressed(KeyCode::Escape) {
        g.recovery_tape = None;
    } else if keys.just_pressed(KeyCode::KeyT) {
        g.recovery_tape = Some(!tape);
    } else if keys.any_just_pressed([KeyCode::Digit1, KeyCode::Digit2]) {
        g.signals = if tape { 7 } else { 3 };
        g.ops.power = true;
        g.ops.key = true;
        g.ops.pump = 2;
        g.ops.overloaded = true;
        g.trip.found = 7;
        g.trip.rescued = keys.just_pressed(KeyCode::Digit1);
        g.net.active = (1 << 1) | (1 << 2) | (1 << 12) | (1 << 13);
        g.net.prepared = (1 << 1) | (1 << 2);
        g.net.drained = true;
        g.cleared = true;
        g.recovery_tape = None;
        // Leave the restored location on the title screen until Enter.
        g.retry();
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[cfg(windows)]
    #[test]
    fn windows_uses_the_player_data_directory() {
        let appdata = std::env::var_os("LOCALAPPDATA")
            .or_else(|| std::env::var_os("APPDATA"))
            .unwrap();
        assert_eq!(
            save_path(),
            Some(
                PathBuf::from(appdata)
                    .join("black-ice")
                    .join("checkpoint.txt")
            )
        );
    }

    #[test]
    fn recovery_reaches_the_pod_with_both_story_choices() {
        for sent in [true, false] {
            for tape in [true, false] {
                let mut g = Game::default();
                let press = |g: &mut Game, k| {
                    let mut keys = ButtonInput::default();
                    keys.press(k);
                    recovery_input(g, &keys)
                };
                assert!(press(&mut g, KeyCode::F2));
                assert!(press(&mut g, KeyCode::Escape));
                assert!(!g.ops.power && !g.cleared);
                assert!(press(&mut g, KeyCode::F2));
                if tape {
                    assert!(press(&mut g, KeyCode::KeyT));
                }
                assert!(press(
                    &mut g,
                    if sent {
                        KeyCode::Digit1
                    } else {
                        KeyCode::Digit2
                    }
                ));
                assert!(g.cleared && g.ops.power && g.mode == Mode::Title);
                assert_eq!(g.pos, level::POD_CHECKPOINT);
                assert_eq!(g.trip.rescued, sent);
                assert_eq!(g.signals & 4 != 0, tape);
                assert!(!press(&mut g, KeyCode::F2));
            }
        }
    }
    #[test]
    fn disk_roundtrip_and_retry_keep_the_warden_down() {
        let mut g = Game {
            mode: Mode::Live,
            signals: 7,
            net: district::Network {
                active: 3 | (3 << 12),
                ..default()
            },
            ..default()
        };
        g.ops.power = true;
        g.ops.key = true;
        g.ops.logs = 5;
        g.ops.pump = 2;
        g.ops.overloaded = true;
        g.trip.found = 7;
        g.trip.rescued = true;
        g.field.intact &= !2;
        g.secure_core();
        let name = std::env::temp_dir().join(format!("black-ice-test-{}.txt", std::process::id()));
        let original = Record::capture(&g);
        write(&name, original).unwrap();
        let text = std::fs::read_to_string(&name).unwrap();
        std::fs::remove_file(name).unwrap();
        let restored = Record::decode(&text).unwrap().restore();
        assert_eq!(Record::capture(&restored), original);
        assert_eq!(restored.pos, level::POD_CHECKPOINT);
        assert!(restored.mode == Mode::Title);
        assert!(Record::decode(&text[..10]).is_none());
        assert!(Record::decode(&(text + " 42")).is_none());
    }
    #[test]
    fn valid_district_and_machine_progress_survive_a_restart() {
        let mut g = Game {
            signals: 3,
            pos: district::target(13),
            ..default()
        };
        g.ops.power = true;
        g.ops.key = true;
        g.net.active = 1 << 13;
        g.net.last = Some(13);
        g.net.prepared = 1 << 15;
        let r = Record::capture(&g);
        let restored = Record::decode(&r.encode()).unwrap().restore();
        assert_eq!(district::near(&restored), Some(13));
        assert_eq!(Record::capture(&restored), r);
        assert!(
            Record::decode(
                &Record {
                    last: Some(14),
                    ..r
                }
                .encode()
            )
            .is_none()
        );
    }
}

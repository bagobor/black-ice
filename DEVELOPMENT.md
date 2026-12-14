# Black Ice / Development

[Project overview](README.md) · [Gameplay review](DESIGN.md)

## Build and verify

This build uses Rust 1.100, Bevy 0.20.1 and Blender 5.2.1. Run these commands from the project folder.

```sh
cargo run --release --locked
cargo fmt --check
cargo test --release --locked
cargo clippy --release --all-targets --locked -- -D warnings
```

On Windows x64, build with the MSVC Rust toolchain. The [Windows workflow](.github/workflows/windows-x64.yml) contains the release flags, packaging steps and recovery test. It runs on manual dispatch and stores the ZIP as a build artifact. Publishing to Releases is a separate step.

On Arch Linux x86_64, see [the package recipe and checks](packaging/arch/README.md).

On macOS, run `./package-mac.sh` to rebuild the local app beside this folder. Quit the game before replacing it. Apple has not notarized this locally signed build.

The game renders scripted tests offscreen when you set `ICE_CAPTURE`. Use a fresh directory for each capture. Run the following commands from this folder to test the campaign, then stage the squad showcase.

```sh
mkdir -p captures squad
ICE_CAPTURE="$PWD/captures" cargo run --release --locked
ICE_CAPTURE="$PWD/squad" ICE_PACK=1 cargo run --release --locked
```

The campaign checks pause, jump, dash, death and retry before playing through the mission with simulated input. The squad showcase stages two encounters, one with the Warden. It checks that at least three enemy types wind up in each encounter and that the player survives. It writes 384 frames and logs the source direction, gain, pitch and distance of each sound cue. To run a different scene, replace `ICE_PACK=1` in the second example with the flags below and choose a different output directory.

| Capture flag | What to expect |
|---|---|
| `ICE_AFTERMATH=1` | Defeat the Warden with 1 HP and a bolt in flight, then check both retry keys, endings and explicit replay. |
| `ICE_RECOVERY=1` | Run twice in one fresh capture directory to verify F2 recovery and then a separate launch from the test checkpoint. |
| `ICE_EAST=1` | Alternate campaign route through the eastern rooftop and Choir, the garden memories in reverse order, the cut-feed choice and the overdrive relay. |
| `ICE_DISTRICTS=1` | A staged check of all 21 jobs, atlas selection, fast travel and both hub returns. The test places the player at objectives. It does not walk every route. |
| `ICE_DISTRICTS=1 ICE_TOUR=1` | A 1,428-frame camera tour of all 21 districts. The test skips the initial district patrols. |
| `ICE_EVOLVE=1` | 540 frames showing the four follow-up attacks. Simulated input wounds the first three enemies. The Warden starts at half health. The test checks the three kills, all four alternate windups and the jump over the wave. |
| `ICE_REEL=1` | 400 frames, one kill for each monster. The test checks that the game counts each kill once and removes its debris. |
| `ICE_ATTACKS=1` | 458 frames of individual attack timing and movement on the four Blender rigs. |
| `ICE_CHAPTERS=1` | An 18-second tour of Last Platform, the Glass Garden and the Belfry. |
| `ICE_FILM=1` | 930 frames across five cutscenes, including an ending with the hidden recording. |
| `ICE_OPS=1` | 660 frames covering a crate, a chain reaction, the stairs, access key, cooling pump, lift and regulator. |

Set `ICE_MIX_LOG=1` during capture to log the audio device position in milliseconds and the gain of each part for each frame. A position of −1 means the audio device has no active score yet. To render the 64-second music demo through the game mixer, run `ICE_MUSIC_PREVIEW="$PWD/score.f32" cargo test --release --locked soundtrack_has_headroom`. The output contains interleaved little-endian stereo float samples at 44.1 kHz.

The numeric frame sequences use 30 fps. For the squad showcase, redirect stderr to a log file if you want to keep the sound events alongside the PNGs. See [Gameplay review](DESIGN.md) for the combat design history and test limitations.

## Checkpoints

The game stores one checkpoint per user.

| Platform | Checkpoint |
|---|---|
| Windows | `%LOCALAPPDATA%\black-ice\checkpoint.txt` with `%APPDATA%` as a fallback |
| macOS | `~/Library/Application Support/black-ice/checkpoint.txt` |
| Linux | `$XDG_DATA_HOME/black-ice/checkpoint.txt`, using `~/.local/share` by default |

Scripted captures leave this file alone. The recovery test uses `test-checkpoint.txt` inside its capture directory.

## Project files

- `src/checkpoint.rs` saves milestones and restores the player at a safe point. `src/playtest/aftermath.rs` exercises the post-boss controls and recovery.

- `src/ops.rs` controls Syl’s equipment, mission gates, key, logs and vertical travel. `src/walkways.rs` builds the stairs, lift and catwalk.
- `src/objects.rs` defines the breakable objects and resolves chain reactions.
- `src/main.rs` handles controls, checkpoints and the first-person camera.
- `src/music.rs` chooses the instruments for each scene. `src/music/stream.rs` plays them on one stereo clock. `art/score.py` renders all six parts in Blender.
- `src/district.rs` handles district jobs, hazards, encounters and travel. `src/plans.rs` stores 17 hand-drawn floor plans and their destinations. `src/landscape.rs` builds the shared district geometry and route markers.
- `src/service.rs`, `src/housing.rs`, `src/flood.rs` and `src/tower.rs` define the other four layouts, their architecture and moving scenery.
- `src/monuments.rs`, `src/railworks.rs` and `src/vaults.rs` build the animated landmarks.
- `src/level.rs` defines the floor plan. Collision, sight lines, pursuit and the map share the same grid.
- `src/journey.rs` handles the Line 09 mission, recordings, gates, checkpoints and the broadcast.
- `src/station.rs`, `src/garden.rs` and `src/spire.rs` build and animate the three locations.
- `src/cinema.rs` directs the camera, subtitles, scene cues, gate and Seraph.
- `src/ambient.rs` animates maglev trains, inspection drones and ventilation fans.
- `src/arena.rs` builds the architecture, lights and animated props. Static geometry shares a mesh per material.
- `src/campaign.rs` triggers encounters and story cues. `src/combat.rs` controls attacks and effects.
- `src/combat/hunt.rs` drives movement and attack timing. `src/combat/hunt/mind.rs` handles perception, searching, dodging and cover. `src/combat/hunt/special.rs` defines the alternate attacks and their warnings.
- `src/combat/pose.rs` animates the Blender pivots. `src/combat/pose/footing.rs` anchors the Hound’s feet during each step and solves the knee angles on stairs.
- `src/combat/squad.rs` coordinates sightings, flanks and attack timing. `src/soundscape.rs` positions local sound effects and adjusts their volume behind walls.
- `src/rewards.rs` handles pickups. `src/relay.rs` draws the boss shield and relay effects.
- `src/fracture.rs` groups each model’s triangles into fragments, caches the meshes and animates the breakup.
- `src/chart.rs` draws the map. `src/hud.rs` contains the HUD, story and endings. `src/playtest.rs` drives the scripted run.

The game loads the exported GLBs and Ogg files from `assets/`. Edit the models in `art/*.blend` and export back to the matching GLBs. Creature faces point along Blender −Y. Emitters point along +Y.

The generator scripts overwrite the matching models or audio. Save any manual edits elsewhere first.

```sh
for script in ice caster beasts arsenal relic seraph blossom sound cues attacks echoes machinery containers ops_audio districts neighborhoods pack_audio nightmare_audio score
do
    blender --background --factory-startup --python "art/$script.py"
done
```

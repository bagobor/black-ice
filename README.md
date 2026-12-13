# Black Ice / Null Cathedral

[Download for Apple Silicon](https://github.com/bagobor/black-ice/releases/download/v0.9.0/Black-Ice-0.9.0-macOS-arm64.zip) · [Release notes](https://github.com/bagobor/black-ice/releases/tag/v0.9.0) · [Controls](GUIDE.md#controls) · [Build from source](#build-from-source)

![Black Ice title screen with the red-eyed guardian of the Null Cathedral](docs/title.png)

Your twin Mara died nine years ago. Tonight she called from inside the cathedral.

**Black Ice** is a single-player cyberpunk horror FPS prototype built with Rust, Bevy and Blender. Search the abandoned network for both halves of Mara’s call. Explore a flooded power station, climb a maintenance stair above a neon city and take the last train to the Belfry. Your choices shape the ending.

## Play version 0.9.0

1. On an Apple Silicon Mac, download and unzip the [Mac build](https://github.com/bagobor/black-ice/releases/download/v0.9.0/Black-Ice-0.9.0-macOS-arm64.zip).
2. Open **Black Ice.app** and press **Enter**. The app has a local signature. Apple has not notarized it, so macOS may block the first launch. You can also [build it locally](#build-from-source).
3. Use **WASD** and the mouse to move and look. Press **Q** at the amber lever on your right to power the first gate. Hold **Tab** for the map and press **M** to see the districts.

The game includes bright flashes, sudden sounds, camera shake and a jump scare. Checkpoints last until you quit or restart the campaign.

## Inside the network

- Choose your route through **21 districts** across two maps. Finish two jobs per map to advance. The others hold optional encounters and upgrades.
- Watch the flanks. Hounds leap in turns while Sentinels and Oracles cover them. A close-range shatter restores health and resets your dash.
- Listen for Mara’s knock in *Six Floors Down*. Six synchronized parts change with the district, the height of your climb and the state of the fight.

![Two Hounds closing in from opposite sides while ranged monsters cover the center](docs/squad.png)

[Squad encounter · 13 seconds](https://github.com/bagobor/black-ice/releases/download/v0.9.0/Monster-Squad.mp4) · [District tour · 48 seconds](https://github.com/bagobor/black-ice/releases/download/v0.9.0/District-Tour.mp4) · [Soundtrack · stereo WAV](https://github.com/bagobor/black-ice/releases/download/v0.9.0/Six-Floors-Down.wav)

## Build from source

The repository includes the game assets. You need Blender only to edit or regenerate them. The tested setup uses Rust 1.100 and Bevy 0.20.1 on Apple Silicon.

```sh
git clone https://github.com/bagobor/black-ice.git
cd black-ice
cargo run --release --locked
```

Run `cargo test --release --locked` to check the maps, combat, story progression and audio loops.

- [Player guide](GUIDE.md) with controls, combat tips and a walkthrough with spoilers
- [Development guide](DEVELOPMENT.md) with capture modes, Mac packaging and Blender scripts
- [Gameplay review](DESIGN.md) with earlier playtest findings and design decisions
- [Combined game prompt](PROMPT.md) with a reusable brief and the original 17 requests

[Third-party notices for the Apple Silicon build](docs/THIRD-PARTY-NOTICES.txt)

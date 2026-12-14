# Black Ice / Null Cathedral

[Windows x64](https://github.com/bagobor/black-ice/releases/download/v0.10.1/Black-Ice-0.10.1-Windows-x64.zip) · [Arch Linux x86_64](#arch-linux-x86_64) · [Download for Apple Silicon](https://github.com/bagobor/black-ice/releases/download/v0.10.1/Black-Ice-0.10.1-macOS-arm64.zip) · [Release notes](https://github.com/bagobor/black-ice/releases/tag/v0.10.1) · [Controls](GUIDE.md#controls) · [Build from source](#build-from-source)

![Black Ice title screen with the red-eyed guardian of the Null Cathedral](docs/title.png)

Your twin Mara died nine years ago. Tonight she called from inside the cathedral.

**Black Ice** is a single-player cyberpunk horror FPS prototype built with Rust, Bevy and Blender. Search the abandoned network for both halves of Mara’s call. Explore a flooded power station, climb a maintenance stair above a neon city and take the last train to the Belfry. Your choices shape the ending.

## Play v0.10.1

The game now saves checkpoints on your computer. After defeating the Warden, walk to the pod under the red eclipse and press **Q**. If you lost that fight’s progress in an older build, press **F2** on a fresh title screen to [restore the victory](GUIDE.md#recover-a-warden-victory-from-an-older-build).

### Windows x64

1. Download [Black-Ice-0.10.1-Windows-x64.zip](https://github.com/bagobor/black-ice/releases/download/v0.10.1/Black-Ice-0.10.1-Windows-x64.zip) and choose **Extract All**.
2. In the extracted **Black Ice** folder, open **Black Ice.exe** and press **Enter**. Keep the `assets` folder beside the executable.

The portable build is unsigned. The game saves progress to `%LOCALAPPDATA%\black-ice\checkpoint.txt`.

### Arch Linux x86_64

Download [black-ice-0.10.1-1-x86_64.pkg.tar.zst](https://github.com/bagobor/black-ice/releases/download/v0.10.1/black-ice-0.10.1-1-x86_64.pkg.tar.zst) and [SHA256SUMS.txt](https://github.com/bagobor/black-ice/releases/download/v0.10.1/SHA256SUMS.txt) into the same directory. From that directory, verify the package, install it with pacman and launch the game.

```sh
sha256sum --check --ignore-missing SHA256SUMS.txt &&
sudo pacman -U ./black-ice-0.10.1-1-x86_64.pkg.tar.zst &&
black-ice
```

You can also launch **Black Ice** from the desktop application menu. This is an unsigned package. Use the Vulkan driver for your GPU. The package includes the runtime assets and requires no Rust or Blender installation.

### Apple Silicon

1. Download and unzip the [Mac build](https://github.com/bagobor/black-ice/releases/download/v0.10.1/Black-Ice-0.10.1-macOS-arm64.zip).
2. Open **Black Ice.app** and press **Enter**. The app has a local signature. Apple has not notarized it, so macOS may block the first launch. You can also [build it locally](#build-from-source).

### First steps

Use **WASD** and the mouse to move and look. Press **Q** at the amber lever on your right to power the first gate. Hold **Tab** for the map and press **M** to see the districts.

The game includes bright flashes, sudden sounds, camera shake and a jump scare.

## Inside the network

- Choose your route through **21 districts** across two maps. Finish two jobs per map to advance. The others hold optional encounters and upgrades.
- Watch the flanks. Hounds leap in turns while Sentinels and Oracles cover them. A close-range shatter restores health and resets your dash.
- Listen for Mara’s knock in *Six Floors Down*. Six synchronized parts change with the district, the height of your climb and the state of the fight.

![Two Hounds closing in from opposite sides while ranged monsters cover the center](docs/squad.png)

[Enemy attacks and squad fights · 31 seconds](https://github.com/bagobor/black-ice/releases/download/v0.10.1/Enemy-Evolution.mp4) · [District tour · 48 seconds](https://github.com/bagobor/black-ice/releases/download/v0.10.1/District-Tour.mp4) · [Soundtrack · stereo WAV](https://github.com/bagobor/black-ice/releases/download/v0.10.1/Six-Floors-Down.wav)

## Build from source

The repository includes the game assets. You need Blender only to edit or regenerate them. The tested build uses Rust 1.100 and Bevy 0.20.1. To build a pacman package, follow the [Arch instructions](packaging/arch/README.md).

```sh
git clone https://github.com/bagobor/black-ice.git
cd black-ice
cargo run --release --locked
```

For the exact release sources, use tag `v0.10.1` on macOS and Arch Linux. The [Windows build](https://github.com/bagobor/black-ice/actions/runs/49359215130) uses [commit `044788f`](https://github.com/bagobor/black-ice/commit/044788f10f83306914a365b359251a520eff0a3a), which adds Windows save support and launches the game without a console window.

Run `cargo test --release --locked` to check the maps, combat, story progression and audio loops.

- [Player guide](GUIDE.md) with controls, combat tips and a walkthrough with spoilers
- [Development guide](DEVELOPMENT.md) with capture modes, Mac packaging and Blender scripts
- [Gameplay review](DESIGN.md) with earlier playtest findings and design decisions
- [Combined game prompt](PROMPT.md) with a reusable brief and the original 17 requests

Third-party notices for [Windows](packaging/windows/THIRD-PARTY-NOTICES.txt), [Apple Silicon](docs/THIRD-PARTY-NOTICES.txt) and [Arch Linux](packaging/arch/THIRD-PARTY-NOTICES.txt)

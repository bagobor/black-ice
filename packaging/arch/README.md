# Black Ice on Arch Linux

The [v0.10.1 release](https://github.com/bagobor/black-ice/releases/tag/v0.10.1) includes an unsigned x86_64 package for pacman. See the [installation instructions](../../README.md#arch-linux-x86_64). Use a current Arch system with a working Vulkan driver.

## Build the package

With `base-devel` installed, run the following commands as a regular user from the repository root.

```sh
cd packaging/arch
makepkg -si
```

The recipe downloads [the Arch build source](https://github.com/bagobor/black-ice/releases/download/v0.10.1/black-ice-0.10.1-arch-src.tar.gz) and checks its SHA-256 digest. That archive contains the Rust code, locked dependencies list, player guide and game assets used for the release. The recipe builds the game and runs its Rust tests. To try your own edits, run `cargo run --release --locked` at the repository root instead.

## Check the installation

Run `pacman -Qkk black-ice` to check the installed files. Start `black-ice` outside the checkout and press Enter to reach the opening scene. The launcher sets the asset root to `/usr/share/black-ice`. It requests Bevy’s WebGPU feature profile for compatibility with Vulkan drivers. You can override this for one run with `WGPU_SETTINGS_PRIO=functionality black-ice`.

For this release, we cross-compiled the locked Rust project for `x86_64-unknown-linux-gnu` against Arch libraries, then packaged the result with `makepkg` in an x86_64 Arch container. We tested with a virtual X11 display and software Vulkan. We verified startup, the first playable scene, checkpoint recovery and a second launch from the saved checkpoint. Frame rates on a physical GPU and native Wayland support remain untested.

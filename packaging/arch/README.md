# Black Ice on Arch Linux

The [v0.9.0 release](https://github.com/bagobor/black-ice/releases/tag/v0.9.0) includes an unsigned x86_64 package for pacman. See the [installation instructions](../../README.md#arch-linux-x86_64). Use a current Arch system with a working Vulkan driver.

## Build the package

With `base-devel` installed, run the following commands as a regular user from the repository root.

```sh
cd packaging/arch
makepkg -si
```

The recipe downloads the tagged source archive, checks its SHA-256 checksum, builds the game and runs the Rust tests. It uses the assets from the tag. Local edits to the checkout do not change that archive.

## Check the installation

Run `pacman -Qkk black-ice` to check the installed files. Start `black-ice` outside the checkout and press Enter to reach the opening scene. The launcher sets the asset root to `/usr/share/black-ice`. It requests Bevy’s WebGPU feature profile for compatibility with Vulkan drivers. You can override this for one run with `WGPU_SETTINGS_PRIO=functionality black-ice`.

For this release, we cross-compiled the locked Rust project for `x86_64-unknown-linux-gnu` against Arch libraries, then packaged the result with `makepkg` in an x86_64 Arch container. We tested with a virtual X11 display and software Vulkan. This checks startup, asset loading and the first playable scene. Frame rates on a physical GPU and native Wayland support remain untested.

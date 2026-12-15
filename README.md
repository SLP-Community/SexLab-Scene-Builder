<div align="center">

<img src="crates/scene_builder_app/assets/icons/app-icon-128.png" alt="" width="96">

# SexLab Scene Builder

Create and convert animation packs for [SexLab P+](https://github.com/SLP-Community/SexLabpp)
and legacy SexLab (SLAL).

[![CI](https://github.com/SLP-Community/SexLab-Scene-Builder/actions/workflows/ci.yml/badge.svg)](https://github.com/SLP-Community/SexLab-Scene-Builder/actions/workflows/ci.yml)

[**Download**](https://github.com/SLP-Community/SexLab-Scene-Builder/releases) ·
[Wiki](https://slp-community.github.io/SexLab-Wiki/slsb/creating-packs-using-slsb/) ·
[Discord](https://discord.gg/JPSHb4ebqj)

</div>

## What you can do

- **Make a pack from scratch:** build scenes as stage graphs, with branching paths for P+.
- **Bring an old pack to P+:** import SLAL, with FNIS lists, SLATE logs and tag repair.
- **Ship for legacy SexLab:** export SLAL (linear scenes only).
- **Define each actor:** human or creature race, male/female/futa, submissive, vampire or
  unconscious, plus strap-on, stripping and offsets.
- **Set up scenes and stages:** tags, furniture, climax and fixed-length stages.
- **Preview animations:** play a stage's `.hkx` files on a stick-figure skeleton.
- **Export game files:** FNIS lists and Behavior `.hkx` are generated for you, with optional
  animation bundling.
- **Script it:** convert, build and export from the CLI.

## Install

Get the latest build for Windows or Linux from
[Releases](https://github.com/SLP-Community/SexLab-Scene-Builder/releases).

On Linux, make the AppImage executable and run it:

```bash
chmod +x scene_builder_app-linux-x86_64.AppImage
./scene_builder_app-linux-x86_64.AppImage
```

## CLI

Convert packs, generate behavior files and convert `.hkx` from the terminal:

```bash
# SLAL folder -> ready-to-install SLSB packs (one folder per pack)
scene_builder_cli convert ./packs -o ./out
```

All commands and options are documented in the [CLI README](crates/scene_builder_cli/README.md),
or run `scene_builder_cli --help`.

## Build from source

Needs Rust **1.95+**, plus:

- **Windows:** the Visual Studio Build Tools with "Desktop development with C++".
- **Linux:** the packages for your distro.

```bash
# Arch / CachyOS
sudo pacman -S --needed base-devel gtk3 libxcb libxkbcommon glib2

# Debian / Ubuntu
sudo apt-get install libgtk-3-dev libxcb-render0-dev libxcb-shape0-dev \
  libxcb-xfixes0-dev libxkbcommon-dev libglib2.0-dev pkg-config
```

### Run

```bash
cargo run -p scene_builder_app
```

### Package a release

Files end up in `target/dist/`.

```bash
# Linux: AppImage and CLI
./build-release.sh

# Windows: run this, or double-click it (needs Git for Windows)
build-release.bat
```

### Build Windows executable on Linux

Install the Rust target and MinGW-w64 once:

```bash
rustup target add x86_64-pc-windows-gnu

# Arch / CachyOS
sudo pacman -S mingw-w64-gcc

# Debian / Ubuntu
sudo apt-get install mingw-w64
```

Then build both Linux and Windows files:

```bash
./build-release.sh --windows
```

## Project layout

| Crate | Role |
|-------|------|
| [`scene_builder_app`](crates/scene_builder_app/README.md) | Desktop UI (egui) |
| [`scene_builder_cli`](crates/scene_builder_cli/README.md) | Command line |
| `scene_builder_core` | Package model, import/export, behavior generation |

More: [Behavior generation spec](docs/behavior-gen-interop.md) ·
[Third-party notes](docs/third-party/serde-hkx.md)

## License

[Apache-2.0](LICENSE)

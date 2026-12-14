# SexLab Scene Builder

Desktop tool for authoring SexLab animation packs (`.slsb.json`) and exporting the SLSB, SLAL and
FNIS layouts used by [SexLab P+](https://github.com/SLP-Community/SexLabpp).

Requires Rust **1.95+**.

## Run the app

```bash
cargo run -p scene_builder_app
```

Logs are always written to `scene_builder.log` in the app's local data folder (`SexLabSceneBuilder`);
pass `--console` (or `-c`) on Windows to also see them in a console window.
See [`crates/scene_builder_app/README.md`](crates/scene_builder_app/README.md) for a tour of the UI.

## CLI

```bash
cargo run -p scene_builder_cli -- <command>
```

| Command | What it does |
|---------|--------------|
| `convert -i <pack.json> -o <dir>` | Convert a classic SLAL JSON pack to an SLSB project |
| `build -i <project.slsb.json> -o <dir>` | Compile a project (add `--slal` to also write SLAL registration; linear scenes only) |
| `export-slal -i <project.slsb.json> -o <dir>` | Export classic SLAL JSON (refuses branching scenes) |
| `generate-behaviors -i <meshes root>` | Generate `FNIS_*_Behavior.hkx` from `FNIS_*_List.txt` files under a folder |

## Crates

| Crate | Role |
|-------|------|
| `scene_builder_app` | Native egui + eframe desktop UI |
| `scene_builder_cli` | `convert` / `build` / `export-slal` / `generate-behaviors` |
| `scene_builder_core` | Shared package IR, import/export, behavior generation |

## Building release artifacts

Run the script on Linux or Windows (Git Bash on Windows):

```bash
./build-release.sh            # or build-release.bat on Windows
```

It builds the app and CLI in release mode and packages them into `target/dist/`:

| Platform | Files |
|----------|-------|
| Linux | `scene_builder_app-linux-<arch>.AppImage`, `scene_builder_cli-linux-<arch>` |
| Windows | `scene_builder_app-windows-<arch>.exe`, `scene_builder_cli-windows-<arch>.exe` |

Options: `--skip-build` re-packages binaries you already built with `cargo build --release`;
`--target <triple>` cross-builds (this is what CI runs). The AppImage is created with
`appimagetool`, taken from your `PATH` or downloaded once into `target/appimage/`.

### Cross-compiling for Windows on Linux

A plain `./build-release.sh` on Linux builds the Linux files and then the Windows `.exe` files.
To build only the Windows files:

```bash
./build-release.sh --target x86_64-pc-windows-gnu
```

Requirements:

- Rust **1.95+** installed with `rustup`, plus the Windows target:

  ```bash
  rustup target add x86_64-pc-windows-gnu
  ```

- MinGW-w64: compiler, binutils (includes `windres`, used to embed the icon), C runtime,
  headers and winpthreads:

  ```bash
  # Arch / CachyOS
  sudo pacman -S mingw-w64-gcc mingw-w64-binutils mingw-w64-crt mingw-w64-headers mingw-w64-winpthreads
  # Debian / Ubuntu
  sudo apt-get install mingw-w64
  # Fedora
  sudo dnf install mingw64-gcc mingw64-binutils mingw64-crt mingw64-headers mingw64-winpthreads-static
  ```

- For a plain run, also the Linux development packages listed under [Linux install](#linux-install).

The script skips the Windows step if `x86_64-w64-mingw32-gcc` or the Rust target is missing. If
linking fails with `unable to find library -lkernel32`, the linker cannot find the MinGW-w64
libraries; check that the runtime packages above are installed. This command should print a full
path, not just the file name:

```bash
x86_64-w64-mingw32-gcc -print-file-name=libkernel32.a
```

Release CI builds Windows with MSVC on a Windows runner, so these GNU builds are for local use.

## Linux install

GUI builds need GTK 3 and X11/Wayland. Development packages (Debian/Ubuntu):

```bash
sudo apt-get install -y libgtk-3-dev libxcb-render0-dev libxcb-shape0-dev \
  libxcb-xfixes0-dev libxkbcommon-dev libglib2.0-dev pkg-config
```

Download `scene_builder_app-linux-x86_64.AppImage`, make it executable
(`chmod +x`, or "Allow executing as program" in the file properties) and run it.
The icon is built in; start it from a terminal to see log output.

## Documentation

- [Behavior generation interop spec](docs/behavior-gen-interop.md) — clean-room FNIS behavior format
- [Third-party notes](docs/third-party/serde-hkx.md) — serde-hkx license and provenance

## License

Apache-2.0 — see [LICENSE](LICENSE).

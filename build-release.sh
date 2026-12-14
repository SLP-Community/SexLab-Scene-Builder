#!/usr/bin/env bash
# Builds the release artifacts into target/dist/:
#
#   Linux   scene_builder_app-linux-<arch>.AppImage   (icon + launcher built in)
#           scene_builder_cli-linux-<arch>
#   Windows scene_builder_app-windows-<arch>.exe      (icon embedded by build.rs)
#           scene_builder_cli-windows-<arch>.exe
#
# Usage:  ./build-release.sh [--skip-build] [--target <triple>]
#   --skip-build      package binaries that were already built with `cargo build --release`
#   --target <triple> build for this target (default: the machine's own, using target/release/)
#
# On Linux without --target, the Windows binaries are cross-compiled too if MinGW-w64 and the
# x86_64-pc-windows-gnu rustup target are installed.
#
# On Windows run it from Git Bash. The Linux AppImage
# uses `appimagetool` from PATH if installed, otherwise downloads it once into target/appimage/.
# This is the script .github/workflows/release.yml runs, so CI and local builds match.
# Double-clicking it: on Linux it opens a terminal by itself; on Windows use build-release.bat.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$root"

# Started without a terminal (e.g. double-clicked in a Linux file manager): reopen in one.
# Never done in CI or when output is already going somewhere.
if [ "$(uname -s)" = Linux ] && [ ! -t 1 ] && [ -z "${CI:-}" ] \
   && [ -z "${BUILD_RELEASE_IN_TERMINAL:-}" ] && [ -n "${DISPLAY:-}${WAYLAND_DISPLAY:-}" ]; then
  export BUILD_RELEASE_IN_TERMINAL=1
  self="$root/$(basename "${BASH_SOURCE[0]}")"
  if command -v x-terminal-emulator >/dev/null 2>&1; then exec x-terminal-emulator -e bash "$self" "$@"; fi
  if command -v gnome-terminal     >/dev/null 2>&1; then exec gnome-terminal -- bash "$self" "$@"; fi
  if command -v konsole            >/dev/null 2>&1; then exec konsole -e bash "$self" "$@"; fi
  if command -v xfce4-terminal     >/dev/null 2>&1; then exec xfce4-terminal -x bash "$self" "$@"; fi
  if command -v xterm              >/dev/null 2>&1; then exec xterm -e bash "$self" "$@"; fi
fi
# In a window we opened ourselves, keep it open at the end so the result can be read.
if [ -n "${BUILD_RELEASE_IN_TERMINAL:-}" ]; then
  trap 'echo; read -rp "Press Enter to close..." _' EXIT
fi

skip_build=0
triple=""
while [ $# -gt 0 ]; do
  case "$1" in
    --skip-build) skip_build=1 ;;
    --target) triple="${2:?--target needs a value}"; shift ;;
    -h|--help) sed -n '2,19p' "$0"; exit 0 ;;
    *) echo "Unknown option: $1" >&2; exit 1 ;;
  esac
  shift
done

# An explicit --target builds into target/<triple>/release/ (a separate, fully rebuilt tree);
# without it we use plain target/release/, shared with ordinary `cargo build --release`.
if [ -n "$triple" ]; then
  target_args=(--target "$triple")
  rel="target/$triple/release"
else
  triple="$(rustc -vV | sed -n 's/^host: //p')"
  target_args=()
  rel="target/release"
fi
arch="${triple%%-*}"
case "$triple" in
  *-linux-*)   os=linux;   ext="" ;;
  *-windows-*) os=windows; ext=".exe" ;;
  *) echo "Unsupported target: $triple (only Linux and Windows are packaged)" >&2; exit 1 ;;
esac

if [ "$skip_build" -eq 0 ]; then
  echo "Using $(command -v cargo) | $(rustc --version) | output: $rel"
  cargo build --release -p scene_builder_app -p scene_builder_cli "${target_args[@]}"
fi

dist="target/dist"
app_bin="$rel/scene_builder_app$ext"
cli_bin="$rel/scene_builder_cli$ext"
for f in "$app_bin" "$cli_bin"; do
  [ -f "$f" ] || { echo "Not found: $f (run without --skip-build)" >&2; exit 1; }
done

mkdir -p "$dist"
cp "$cli_bin" "$dist/scene_builder_cli-$os-$arch$ext"

if [ "$os" = windows ]; then
  cp "$app_bin" "$dist/scene_builder_app-$os-$arch$ext"
else
  assets="crates/scene_builder_app/assets"
  work="target/appimage"
  appdir="$work/AppDir"
  out="$dist/scene_builder_app-$os-$arch.AppImage"

  mkdir -p "$work"
  rm -rf "$appdir"
  mkdir -p "$appdir/usr/bin"
  cp "$app_bin" "$appdir/usr/bin/scene_builder_app"
  cp "$assets/linux/scene_builder_app.desktop" "$appdir/"
  # Icon name must match Icon= in the .desktop file.
  cp "$assets/icons/app-icon-256.png" "$appdir/scene_builder_app.png"
  cp "$assets/icons//app-icon-256.png" "$appdir/.DirIcon"
  cat > "$appdir/AppRun" <<'EOF'
#!/bin/sh
exec "${APPDIR:-$(dirname "$(readlink -f "$0")")}/usr/bin/scene_builder_app" "$@"
EOF
  chmod +x "$appdir/AppRun"

  if command -v appimagetool >/dev/null 2>&1; then
    tool="$(command -v appimagetool)"
  else
    tool="$root/$work/appimagetool"
    if [ ! -x "$tool" ]; then
      curl -fsSL -o "$tool" \
        "https://github.com/AppImage/appimagetool/releases/download/continuous/appimagetool-$arch.AppImage"
      chmod +x "$tool"
    fi
  fi

  # Without FUSE (CI runners, containers) the tool must unpack itself and run from there.
  if [ ! -e /dev/fuse ]; then
    export APPIMAGE_EXTRACT_AND_RUN=1
  fi

  rm -f "$out"
  ARCH="$arch" "$tool" "$appdir" "$out"

  # Local convenience: give the file a custom icon in GNOME-family file managers (Files, Nemo,
  # Caja). It is stored on this machine, so it does not travel with a downloaded release.
  if [ -z "${CI:-}" ] && command -v gio >/dev/null 2>&1; then
    gio set "$out" metadata::custom-icon "file://$root/$assets/app-icon-256.png" 2>/dev/null || true
  fi
fi

chmod +x "$dist"/* 2>/dev/null || true
echo "Artifacts in $root/$dist:"
ls -1 "$dist"

# A plain run on Linux also cross-compiles the Windows binaries.
if [ "$os" = linux ] && [ ${#target_args[@]} -eq 0 ]; then
  win=x86_64-pc-windows-gnu
  win_args=(--target "$win")
  if [ "$skip_build" -eq 1 ]; then
    win_args+=(--skip-build)
    if [ ! -f "target/$win/release/scene_builder_app.exe" ]; then
      echo "Skipping Windows: no binaries in target/$win/release/"
      exit 0
    fi
  elif ! command -v x86_64-w64-mingw32-gcc >/dev/null 2>&1 \
      || ! rustup target list --installed 2>/dev/null | grep -x "$win" >/dev/null; then
    echo "Skipping Windows: needs MinGW-w64 and 'rustup target add $win'"
    exit 0
  fi
  # CI=1 and the empty variable stop the second run from opening a terminal or pausing.
  CI=1 BUILD_RELEASE_IN_TERMINAL= bash "$root/build-release.sh" "${win_args[@]}"
fi

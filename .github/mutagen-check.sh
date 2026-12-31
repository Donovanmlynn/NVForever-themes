#!/usr/bin/env bash
# Throwaway, on this fork only: the launcher's own tests and real pictures of the Mutagen Green
# style. Not part of the pull request. Everything it finds goes to out/.
#   bash mutagen-check.sh checks | pictures | verdict
set -uo pipefail
mkdir -p out
say() { echo "$*" | tee -a out/summary.txt; }
step() { # name, command…
  local n=$1 t0=$SECONDS; shift
  if "$@" > "out/$n.txt" 2>&1; then say "$n: ok ($((SECONDS - t0)) s)"; else say "$n: FAILED ($((SECONDS - t0)) s)"; fi
  tail -n 15 "out/$n.txt"
}
BIN=${BIN:-target/release/nvforever-launcher}
SMALL=${SMALL:-target/small/nvforever-launcher}
TMP=${RUNNER_TEMP:-/tmp}/mutagen; mkdir -p "$TMP/samples"
export LIBGL_ALWAYS_SOFTWARE=1 WINIT_UNIX_BACKEND=x11; unset WAYLAND_DISPLAY

home() { # name, theme, news: a home folder of its own, with the style on
  local h="$TMP/home-$1"; rm -rf "$h"; mkdir -p "$h/themes"; cp -r "$TMP/samples/." "$h/themes/"
  printf '[Launcher]\nNews=%s\nTheme=%s\nStyle=%s\n' "$3" "$2" "${STYLE:-mutagen}" > "$h/NVForever.ini"; echo "$h"
}
shot() { # name, theme, page, scale, news: the launcher photographs itself
  local h; h=$(home "$1" "$2" "${5:-0}")
  NVFOREVER_HOME="$h" NVF_LAUNCHER_PAGE="$3" NVF_LAUNCHER_SHOT="$PWD/out/$1.png" WINIT_X11_SCALE_FACTOR="${4:-1}" \
    timeout 120 xvfb-run -a -s "-screen 0 2400x1600x24" "${APP:-$BIN}" > "out/$1.log" 2>&1
  if [ -s "out/$1.png" ]; then say "picture $1: ok"; else say "picture $1: FAILED"; tail -n 5 "out/$1.log"; fi
}
press() { # name, theme, page, x, y, button (0 = only point at it): a picture of the screen after the mouse was there
  local h; h=$(home "$1" "$2" 0)
  NVFOREVER_HOME="$h" NVF_LAUNCHER_PAGE="$3" WINIT_X11_SCALE_FACTOR=1 APP="${APP:-$BIN}" OUT="$PWD/out/$1.png" X=$4 Y=$5 B=$6 \
    timeout 60 xvfb-run -a -s "-screen 0 1180x760x24" bash -c '
      "$APP" & p=$!; sleep 8
      xdotool mousemove "$((X - 3))" "$Y" mousemove "$X" "$Y"; sleep 1
      [ "$B" = 0 ] || xdotool click "$B"; sleep 2
      import -window root "$OUT"; kill "$p"; wait "$p" 2>/dev/null; true' > "out/$1.log" 2>&1
  if [ -s "out/$1.png" ]; then say "picture $1: ok"; else say "picture $1: FAILED"; tail -n 5 "out/$1.log"; fi
}

case ${1:-} in
  checks)
    step launcher-tests cargo test --release --locked -p nvf-launcher
    step launcher-clippy cargo clippy --release --locked -p nvf-launcher --all-targets -- -D warnings
    step launcher-mobile cargo check --release --locked -p nvf-launcher --no-default-features --features mobile --lib
    step workspace-compiles cargo check --workspace --all-targets --release --locked
    ;;
  pictures)
    step launcher-build cargo build --release --locked -p nvf-launcher
    # The light sample theme in the colours of the mockup's page.
    sed -i 's/Color32::from_rgb(0xF4, 0xF1, 0xE8), Color32::from_rgb(0x1F, 0x5F, 0xA8)/Color32::from_rgb(0xF9, 0xF1, 0xDE), Color32::from_rgb(0x8A, 0x5A, 0x1C)/' crates/nvf-launcher/src/custom_theme.rs
    NVF_THEME_SAMPLES="$TMP/samples" step sample-themes cargo test --release --locked -p nvf-launcher --lib write_sample_themes -- --ignored
    # The smallest window: the same launcher, built once more to open at its own least size.
    mkdir -p "$(dirname "$SMALL")"; cp "$BIN" "$TMP/full"
    sed -i 's/with_inner_size(\[1180.0, 760.0\])/with_inner_size([900.0, 560.0])/' crates/nvf-launcher/src/main.rs
    step launcher-build-small cargo build --release --locked -p nvf-launcher
    cp "$BIN" "$SMALL"; git checkout -q -- crates/nvf-launcher/src; cp "$TMP/full" "$BIN"
    "$0" take
    ;;
  take)
    shot mojave-game mojave game; shot mojave-home mojave home 1 1; shot mojave-settings mojave settings; shot mojave-mods mojave mods; shot mojave-coop mojave coop; shot mojave-benchmark mojave benchmark; shot mojave-codemods mojave codemods; shot light-codemods custom:Paper codemods; shot phosphor-home phosphor home 1 1; shot light-home-news custom:Paper home 1 1
    shot classic-game classic game; shot phosphor-game phosphor game; shot light-game custom:Paper game; shot light-home custom:Paper home; shot light-settings custom:Paper settings
    shot mojave-game-2x mojave game 2; APP=$SMALL shot mojave-game-small mojave game; APP=$SMALL shot light-game-small custom:Paper game
    press mojave-menu mojave game 210 51 1; press light-menu custom:Paper game 210 51 1; press mojave-point-play mojave game 1010 733 0; press mojave-point-tab mojave game 95 139 0
    ;;
  verdict) cat out/summary.txt; ! grep -q FAILED out/summary.txt ;;
  *) echo "usage: $0 checks|pictures|take|verdict"; exit 2 ;;
esac

#!/usr/bin/env bash
# Throwaway, on this fork only: the launcher's own tests, and a mouse filmed over its real buttons, without a
# style and in the three that are built in. Not part of the pull request. Everything it finds goes to out/.
#   bash hover-check.sh checks | films | verdict
set -uo pipefail
mkdir -p out
say() { echo "$*" | tee -a out/summary.txt; }
step() { # name, command…
  local n=$1 t0=$SECONDS; shift
  if "$@" > "out/$n.txt" 2>&1; then say "$n: ok ($((SECONDS - t0)) s)"; else say "$n: FAILED ($((SECONDS - t0)) s)"; fi
  tail -n 25 "out/$n.txt"
}
BIN=${BIN:-$PWD/target/release/nvforever-launcher}
TMP=${RUNNER_TEMP:-/tmp}/hover; mkdir -p "$TMP"
export LIBGL_ALWAYS_SOFTWARE=1 WINIT_UNIX_BACKEND=x11; unset WAYLAND_DISPLAY

film() { # name, theme, style: the launcher's window while a mouse goes over it, and three pictures of it
  local h="$TMP/home-$1"; rm -rf "$h"; mkdir -p "$h"
  printf '[Launcher]\nNews=0\nTheme=%s\nStyle=%s\n' "$2" "$3" > "$h/NVForever.ini"
  NVFOREVER_HOME="$h" NVF_LAUNCHER_PAGE=game WINIT_X11_SCALE_FACTOR=1 APP="$BIN" OUT="$PWD/out/$1" \
    timeout 120 xvfb-run -a -s "-screen 0 1180x760x24" bash -c '
      X=600; Y=400
      go() { local x=$1 y=$2 i; for i in $(seq 1 14); do xdotool mousemove $((X + (x - X) * i / 14)) $((Y + (y - Y) * i / 14)); sleep 0.018; done; X=$x; Y=$y; }
      tap() { xdotool mousedown 1; sleep 0.14; xdotool mouseup 1; }
      shot() { import -window root "$OUT-$1.png"; }
      "$APP" & p=$!; sleep 9; xdotool mousemove 600 400; sleep 1; shot rest
      ffmpeg -y -loglevel error -f x11grab -draw_mouse 1 -framerate 30 -video_size 1180x760 -i "$DISPLAY" -t 13 -c:v libx264 -crf 18 -pix_fmt yuv420p "$OUT.mp4" & f=$!
      sleep 0.7
      go 95 95; sleep 0.3; go 95 133; sleep 0.3; tap; sleep 0.6; shot settings
      for x in 250 330 400 470; do go $x 165; sleep 0.2; done; tap; sleep 0.5
      go 1100 38; sleep 0.4; go 1010 733; sleep 0.5; shot play
      xdotool mousedown 1; sleep 0.3; shot play-pressed; go 700 500; xdotool mouseup 1; sleep 0.4
      go 95 247; sleep 0.3; tap; sleep 0.8; go 600 400
      wait $f; kill "$p"; wait "$p" 2>/dev/null; true' > "out/$1.log" 2>&1
  if [ -s "out/$1.mp4" ]; then say "film $1: ok"; else say "film $1: FAILED"; tail -n 5 "out/$1.log"; fi
}

case ${1:-} in
  checks)
    step launcher-tests cargo test --release --locked -p nvf-launcher
    step launcher-clippy cargo clippy --release --locked -p nvf-launcher --all-targets -- -D warnings
    step launcher-mobile cargo check --release --locked -p nvf-launcher --no-default-features --features mobile --lib
    step workspace-compiles cargo check --workspace --all-targets --release --locked
    ;;
  films)
    step launcher-build cargo build --release --locked -p nvf-launcher
    film plain-classic classic ""; film plain-mojave mojave ""; film plain-phosphor phosphor ""
    film riveted mojave riveted; film atomic mojave atomic; film dusk mojave dusk
    ;;
  verdict) cat out/summary.txt; ! grep -q FAILED out/summary.txt ;;
  *) echo "usage: $0 checks|films|verdict"; exit 2 ;;
esac

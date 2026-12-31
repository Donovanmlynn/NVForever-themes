#!/usr/bin/env bash
# Throwaway, on this fork only: the launcher's own tests, a real mouse on its own window frame, and real pictures of
# it in every theme and style. Not part of any pull request. Everything it finds goes to out/.
#   bash window-check.sh checks | mouse | pictures | lights | scanlines | verdict
set -uo pipefail
mkdir -p out
say() { echo "$*" | tee -a out/summary.txt; }
step() { # name, command…
  local n=$1 t0=$SECONDS; shift
  if "$@" > "out/$n.txt" 2>&1; then say "$n: ok ($((SECONDS - t0)) s)"; else say "$n: FAILED ($((SECONDS - t0)) s)"; fi
  tail -n 25 "out/$n.txt"
}
HERE=$(cd "$(dirname "$0")" && pwd)
BIN=${BIN:-$PWD/target/release/nvforever-launcher}
TMP=${RUNNER_TEMP:-/tmp}/window; mkdir -p "$TMP/samples" "$TMP/bin"
export LIBGL_ALWAYS_SOFTWARE=1 WINIT_UNIX_BACKEND=x11 WINIT_X11_SCALE_FACTOR=1; unset WAYLAND_DISPLAY

home() { # name, theme, style: a home folder of its own
  local h="$TMP/home-$1"; rm -rf "$h"; mkdir -p "$h/themes"; cp -r "$TMP/samples/." "$h/themes/"
  printf '[Launcher]\nNews=%s\nIntroSeen=1\nTheme=%s\nStyle=%s\nScanlinesMove=%s\n' "${NEWS:-0}" "$2" "$3" "${MOVE:-0}" > "$h/NVForever.ini"; echo "$h"
}
look() { # name, theme, style: the window at its usual and its smallest size, and with the mouse on Close
  local h; h=$(home "$1" "$2" "$3")
  NVFOREVER_HOME="$h" NVF_LAUNCHER_PAGE="${4:-game}" APP="$BIN" OUT="$PWD/out/$1" \
    timeout 90 xvfb-run -a -s "-screen 0 1180x760x24" bash -c '
      "$APP" & p=$!; sleep 4; xdotool mousemove 600 755; sleep 6
      import -window root "$OUT.png"
      xdotool mousemove 1148 34 mousemove 1152 36; sleep 1; import -window root -crop 420x90+760+0 +repage "$OUT-close.png"
      Y=30; case "$OUT" in *plain*) Y=24 ;; esac; xdotool mousemove 976 $Y mousemove 980 $Y; sleep 0.3; xdotool click 1; sleep 1.5; import -window root "$OUT-menu.png"
      xdotool mousemove 600 755; sleep 0.3; xdotool click 1; sleep 0.8; W=$(xdotool search --onlyvisible --name "NVForever Launcher" | tail -n 1)
      xdotool windowsize "$W" 900 560; sleep 2; import -window root -crop 900x560+0+0 +repage "$OUT-small.png"
      kill "$p"; wait "$p" 2>/dev/null; true' > "out/$1.log" 2>&1
  if [ -s "out/$1.png" ] && [ -s "out/$1-menu.png" ] && [ -s "out/$1-small.png" ]; then say "pictures $1: ok"; else say "pictures $1: FAILED"; tail -n 5 "out/$1.log"; fi
}

case ${1:-} in
  checks)
    step launcher-tests cargo test --release --locked -p nvf-launcher
    step launcher-clippy cargo clippy --release --locked -p nvf-launcher --all-targets -- -D warnings
    step launcher-mobile cargo check --release --locked -p nvf-launcher --no-default-features --features mobile --lib
    step workspace-compiles cargo check --workspace --all-targets --release --locked
    ;;
  mouse)
    step launcher-build cargo build --release --locked -p nvf-launcher
    printf '#!/bin/sh\necho "$@" >> "%s"\n' "$TMP/opened.txt" > "$TMP/bin/xdg-open"; chmod +x "$TMP/bin/xdg-open"
    h=$(home mouse mojave "")
    PATH="$TMP/bin:$PATH" NVFOREVER_HOME="$h" NVF_LAUNCHER_PAGE=game APP="$BIN" OUT="$PWD/out" OPENED="$TMP/opened.txt" FILM=1 \
      timeout 400 xvfb-run -a -s "-screen 0 1600x1000x24" bash "$HERE/window-mouse.sh" > out/window-mouse.txt 2>&1
    ok=$(grep -c '^ok ' out/window-mouse.txt); bad=$(grep -c '^FAILED ' out/window-mouse.txt)
    say "a real mouse on the frame: $ok things ok, $bad not"; grep '^FAILED ' out/window-mouse.txt | while read -r l; do say "  $l"; done
    [ $((ok + bad)) -ge 48 ] || say "  FAILED: it stopped early"
    ;;
  pictures)
    NVF_THEME_SAMPLES="$TMP/samples" step sample-themes cargo test --release --locked -p nvf-launcher --lib write_sample_themes -- --ignored
    look plain-classic classic ""; look plain-mojave mojave ""; look plain-phosphor phosphor ""; look plain-light custom:Paper ""
    for s in ${STYLES:-riveted atomic dusk}; do look "$s" mojave "$s"; look "$s-light" custom:Paper "$s"; done
    # With an update to offer, on Home: the most that ever stands at the right end of the bar.
    export NEWS=1; look plain-update custom:Paper "" home; for s in ${STYLES:-riveted atomic dusk}; do look "$s-update" custom:Paper "$s" home; done
    ;;
  lights) # the try-out of the light fixtures: a film of each style that has some, in a window that has the focus
    [ -x "$BIN" ] || step launcher-build cargo build --release --locked -p nvf-launcher
    NVF_THEME_SAMPLES="$TMP/samples" step sample-themes cargo test --release --locked -p nvf-launcher --lib write_sample_themes -- --ignored
    for s in ${STYLES:-atomic dusk}; do
      # Over a light theme, and in the smallest window: pictures while they play.
      h=$(home "lights-$s-light" custom:Paper "$s")
      NVFOREVER_HOME="$h" NVF_LAUNCHER_PAGE=game APP="$BIN" OUT="$PWD/out/lights-$s-light" timeout 120 xvfb-run -a -s "-screen 0 1180x760x24" bash -c '
        openbox --sm-disable & wm=$!; sleep 2
        "$APP" & p=$!; sleep 8; W=$(xdotool search --onlyvisible --name "NVForever Launcher" | tail -n 1)
        xdotool windowmove "$W" 0 0; xdotool windowfocus "$W"; xdotool mousemove 500 690; sleep 2
        for i in 1 2 3 4; do import -window root "$OUT-$i.png"; sleep 0.9; done
        xdotool windowsize "$W" 900 560; sleep 2; import -window root -crop 900x560+0+0 +repage "$OUT-small.png"
        kill "$p" "$wm"; wait "$p" 2>/dev/null; true' > "out/lights-$s-light.log" 2>&1
      if [ -s "out/lights-$s-light-small.png" ]; then say "lights $s over a light theme: ok"; else say "lights $s over a light theme: FAILED"; tail -n 5 "out/lights-$s-light.log"; fi
      h=$(home "lights-$s" mojave "$s")
      NVFOREVER_HOME="$h" NVF_LAUNCHER_PAGE=game APP="$BIN" OUT="$PWD/out/lights-$s" timeout 120 xvfb-run -a -s "-screen 0 1180x760x24" bash -c '
        openbox --sm-disable & wm=$!; sleep 2
        "$APP" & p=$!; sleep 9; W=$(xdotool search --onlyvisible --name "NVForever Launcher" | tail -n 1)
        xdotool windowmove "$W" 0 0; xdotool windowfocus "$W"; xdotool mousemove 500 690; sleep 2
        a=$(awk "{print \$14+\$15}" "/proc/$p/stat")
        ffmpeg -y -loglevel error -f x11grab -draw_mouse 0 -framerate 30 -video_size 1180x760 -i "$DISPLAY" -t 13 -c:v libx264 -preset ultrafast -crf 12 -pix_fmt yuv444p "$OUT.mp4"
        b=$(awk "{print \$14+\$15}" "/proc/$p/stat"); echo "cpu in 13 s with the lights: $((b - a)) hundredths of a second"
        import -window root "$OUT.png"
        kill "$p" "$wm"; wait "$p" 2>/dev/null; true' > "out/lights-$s.log" 2>&1
      # On a screen that shows everything a tenth larger, where nothing falls on whole pixels.
      [ "$s" != mutagen ] || for z in 1.1 1.5; do
        h=$(home "lights-$s-scaled" phosphor "$s")
        NVFOREVER_HOME="$h" NVF_LAUNCHER_PAGE=home WINIT_X11_SCALE_FACTOR=$z APP="$BIN" OUT="$PWD/out/lights-$s-scaled-$z" timeout 60 xvfb-run -a -s "-screen 0 1900x1240x24" bash -c '
          openbox --sm-disable & wm=$!; sleep 2; "$APP" & p=$!; sleep 9; W=$(xdotool search --onlyvisible --name "NVForever Launcher" | tail -n 1)
          xdotool windowmove "$W" 0 0; xdotool windowfocus "$W"; sleep 3; import -window root "$OUT.png"; kill "$p" "$wm"; wait "$p" 2>/dev/null; true' > "out/lights-$s-scaled-$z.log" 2>&1
        if [ -s "out/lights-$s-scaled-$z.png" ]; then say "lights $s at $z: ok"; else say "lights $s at $z: FAILED"; fi
      done
      if [ -s "out/lights-$s.mp4" ]; then say "lights $s: ok, $(grep cpu "out/lights-$s.log")"; else say "lights $s: FAILED"; tail -n 5 "out/lights-$s.log"; fi
    done
    ;;
  scanlines) # the try-out of moving scanlines: a film without a style and one with
    for l in "phosphor " "mojave mutagen"; do
      t=${l% *} st=${l#* }; h=$(MOVE=1 home "scan-$t" "$t" "$st")
      NVFOREVER_HOME="$h" NVF_LAUNCHER_PAGE=game APP="$BIN" OUT="$PWD/out/scan-$t" timeout 120 xvfb-run -a -s "-screen 0 1180x760x24" bash -c '
        openbox --sm-disable & wm=$!; sleep 2
        "$APP" & p=$!; sleep 9; W=$(xdotool search --onlyvisible --name "NVForever Launcher" | tail -n 1)
        xdotool windowmove "$W" 0 0; xdotool windowfocus "$W"; xdotool mousemove 500 690; sleep 2
        ffmpeg -y -loglevel error -f x11grab -draw_mouse 0 -framerate 30 -video_size 1180x760 -i "$DISPLAY" -t 9 -c:v libx264 -preset ultrafast -crf 12 -pix_fmt yuv444p "$OUT.mp4"
        Y=30; [ -s "$NVFOREVER_HOME/x" ] || xdotool mousemove 980 $Y; sleep 0.3; xdotool click 1; sleep 1.5; import -window root "$OUT-menu.png"
        kill "$p" "$wm"; wait "$p" 2>/dev/null; true' > "out/scan-$t.log" 2>&1
      if [ -s "out/scan-$t.mp4" ]; then say "moving scanlines, $t: ok"; else say "moving scanlines, $t: FAILED"; tail -n 5 "out/scan-$t.log"; fi
    done
    ;;
  verdict) cat out/summary.txt; ! grep -q FAILED out/summary.txt ;;
  *) echo "usage: $0 checks|mouse|pictures|lights|scanlines|verdict"; exit 2 ;;
esac

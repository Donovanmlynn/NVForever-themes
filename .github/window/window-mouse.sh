#!/usr/bin/env bash
# Throwaway: a real mouse on the launcher's own window frame, under a real window manager (openbox).
# Says "ok …" or "FAILED …" for each thing it does. Needs APP (the launcher), OUT (a folder for pictures) and
# OPENED (where the xdg-open of the test writes what it was asked to open).
set -u
openbox --sm-disable & wm=$!
sleep 2
xsetroot -solid '#b8c4cc' # after openbox: the server forgets it when its only client goes
X=800; Y=950; xdotool mousemove $X $Y
film=0
if [ -n "${FILM:-}" ]; then
  ffmpeg -y -loglevel error -f x11grab -draw_mouse 1 -framerate 20 -video_size 1600x1000 -i "$DISPLAY" -c:v libx264 -preset ultrafast -crf 20 -pix_fmt yuv420p "$OUT/window-mouse.mp4" & film=$!
fi
"$APP" & app=$!
sleep 10
W=$(xdotool search --onlyvisible --name 'NVForever Launcher' | tail -n 1)
if [ -z "$W" ]; then echo "FAILED no window"; kill $app $wm; exit; fi

# Where the window is: x y width height.
at() { xwininfo -id "$W" | awk '/Absolute upper-left X/{x=$NF} /Absolute upper-left Y/{y=$NF} /Width:/{w=$NF} /Height:/{h=$NF} END{print x, y, w, h}'; }
full() { xprop -id "$W" _NET_WM_STATE | grep -q MAXIMIZED_VERT && echo full || echo free; }
alive() { kill -0 $app 2>/dev/null && echo runs || echo gone; }
is() { if [ "$2" = "$3" ]; then echo "ok $1: $3"; else echo "FAILED $1: wanted $2, found $3"; fi; } # what, wanted, found
near() { # what, wanted numbers, found numbers, how far off
  if awk -v a="$2" -v b="$3" -v t="$4" 'BEGIN{n=split(a,A," "); m=split(b,B," "); if(n!=m) exit 1; for(i=1;i<=n;i++) if(A[i]-B[i]>t||B[i]-A[i]>t) exit 1}'; then echo "ok $1: $3"; else echo "FAILED $1: wanted $2, found $3"; fi
}
go() { local x=$1 y=$2 i; for i in $(seq 1 14); do xdotool mousemove $((X + (x - X) * i / 14)) $((Y + (y - Y) * i / 14)); sleep 0.03; done; X=$x; Y=$y; }
to() { local x y w h; read -r x y w h < <(at); go $((x + $1)) $((y + $2)); sleep 0.35; } # a place in the window
pull() { to "$1" "$2"; xdotool mousedown 1; sleep 0.2; go $((X + $3)) $((Y + $4)); sleep 0.25; xdotool mouseup 1; sleep 0.8; } # from, by
tap() { local i; to "$1" "$2"; for i in $(seq 1 "${3:-1}"); do xdotool mousedown 1; sleep 0.05; xdotool mouseup 1; sleep 0.09; done; sleep 1.2; } # where, how often
home() { xdotool windowsize "$W" 1180 760; xdotool windowmove "$W" 200 110; sleep 0.9; }
shot() { import -window root "$OUT/$1.png"; }

near "it opens at its usual size" "1180 760" "$(at | cut -d' ' -f3-)" 0
xprop -id "$W" WM_CLASS _MOTIF_WM_HINTS _NET_FRAME_EXTENTS
case $(xprop -id "$W" _NET_FRAME_EXTENTS) in *"= 0, 0, 0, 0") echo "ok no frame of the system's" ;; *) echo "FAILED it has a frame of the system's" ;; esac
home; near "it can be put somewhere" "200 110 1180 760" "$(at)" 0; shot window-free

pull 800 14 90 60; near "the bar moves the window" "290 170 1180 760" "$(at)" 24
tap $((1180 - 64)) 26; is "the first click after that counts" full "$(full)"; tap $((1600 - 64)) 26; is "and so does the next" free "$(full)"
home; pull 800 400 90 60; near "the page does not" "200 110 1180 760" "$(at)" 0
home; tap 800 14; near "one click on the bar does nothing" "200 110 1180 760" "$(at)" 0
tap 800 14 2; is "a double click fills the screen" full "$(full)"; near "all of it" "0 0 1600 1000" "$(at)" 0; shot window-full
pull 2 500 80 0; near "a full window has no edge to pull" "0 0 1600 1000" "$(at)" 0
tap 800 14 2; is "a double click puts it back" free "$(full)"; near "where it was" "200 110 1180 760" "$(at)" 0

tap $((1180 - 64)) 26; is "Maximise fills the screen" full "$(full)"
tap $((1600 - 64)) 0; is "Restore, pressed at the very top of the screen, puts it back" free "$(full)"; near "where it was" "200 110 1180 760" "$(at)" 0
tap $((1180 - 100)) 26; case $(xprop -id "$W" WM_STATE) in *Iconic*) echo "ok Minimise puts it away" ;; *) echo "FAILED Minimise" ;; esac
xdotool windowactivate --sync "$W"; sleep 1; case $(xprop -id "$W" WM_STATE) in *Normal*) echo "ok and it comes back" ;; *) echo "FAILED it stays away" ;; esac
for b in 28 64 100; do home; pull $((1180 - b)) 26 -300 300; near "pulling away from button $b does nothing" "200 110 1180 760" "$(at)" 0; is "it is still free" free "$(full)"; done
is "and it still runs" runs "$(alive)"

edge() { home; pull "$2" "$3" "$4" "$5"; near "$1 edge" "$6" "$(at)" 24; } # which, from, by, what it should be then
edge right 1178 380 60 0 "200 110 1240 760"; edge left 2 380 -50 0 "150 110 1230 760"
edge lower 590 758 0 40 "200 110 1180 800"; edge upper 590 2 0 -40 "200 70 1180 800"
edge lower-right 1177 757 50 30 "200 110 1230 790"; edge lower-left 3 757 -50 30 "150 110 1230 790"
edge upper-right 1177 3 50 -30 "200 80 1230 790"; edge upper-left 3 3 -50 -30 "150 80 1230 790"
home; pull 2 380 -50 0; tap $((1230 - 64)) 26; is "the first click after a pull at an edge counts" full "$(full)"; tap $((1600 - 64)) 26
home; pull 1177 757 -700 -500; near "it gets no smaller than its least size" "900 560" "$(at | cut -d' ' -f3-)" 0; shot window-small

# The theme picker stands to the left of the buttons. Its list opens under it: Classic, Mojave amber, Phosphor green.
theme() { sed -n 's/^Theme=//p' "$NVFOREVER_HOME/NVForever.ini" | tr -d '\r' | tail -n 1; }
home; pull 980 24 -300 300; near "pulling on the theme picker does not move the window" "200 110 1180 760" "$(at)" 0
tap 980 24; shot window-picker; tap 960 124; is "a theme is picked from it" phosphor "$(theme)"; shot window-picked
tap 980 24; tap 960 91; is "and the one before again" mojave "$(theme)"
tap 980 24 2; is "a double click on it does not fill the screen" free "$(full)"; tap 600 740; near "and the window still stands where it was" "200 110 1180 760" "$(at)" 0

# The side bar without a style: 34 high and 4 apart under a bar of 48, the links after a line.
home; : > "$OPENED"; tap 95 465; is "Open folder opens NVForever's own" "$NVFOREVER_HOME" "$(tail -n 1 "$OPENED")"
tap 95 427; shot window-dialog
pull 800 14 90 60; near "the bar moves the window while a dialog is open" "290 170 1180 760" "$(at)" 24; shot window-dialog-moved
home; tap $((1180 - 64)) 26; is "Maximise works then too" full "$(full)"; shot window-dialog-full; tap $((1600 - 64)) 26; is "and Restore" free "$(full)"
home; to $((1180 - 28)) 26; shot window-close; is "it runs until Close is pressed" runs "$(alive)"
xdotool click 1; sleep 3; is "Close closes it, with the dialog open" gone "$(alive)"

# Once more, for Close in the corner of the screen.
"$APP" & app=$!
sleep 8; W=$(xdotool search --onlyvisible --name 'NVForever Launcher' | tail -n 1)
if [ -n "$W" ]; then home; tap 800 14 2; is "full again" full "$(full)"; go 1599 0; sleep 0.4; xdotool click 1; sleep 3; is "a click in the very corner of the screen closes it" gone "$(alive)"; else echo "FAILED no second window"; fi
[ "$film" = 0 ] || { kill -INT $film; wait $film; }
kill $app $wm 2>/dev/null; true

#!/bin/bash
# Run via xvfb-run -a dbus-run-session -- bash tests/x11.sh /path/to/mintlive
set -eu
app=${1:-target/release/mintlive}
export XDG_RUNTIME_DIR=$(mktemp -d)
export XDG_SESSION_TYPE=x11
video="$XDG_RUNTIME_DIR/test.mp4"
ffmpeg -loglevel error -f lavfi -i testsrc2=size=320x180:rate=15 -t 1 "$video"
if "$app" "$video"; then echo "Unexpected playback without WM"; exit 1; fi
xfwm4 --compositor=off &
wm=$!
trap 'kill "$wm" 2>/dev/null || true' EXIT
sleep 1
xmessage -geometry 200x150+10+10 hello &
sleep .4
"$app" "$video" &
pid=$!
sleep 2
stack=$(xprop -root _NET_CLIENT_LIST_STACKING)
id=$(echo "$stack" | awk -F '# |, ' '{print $2}')
xprop -id "$id" _NET_WM_WINDOW_TYPE | grep _NET_WM_WINDOW_TYPE_DESKTOP
xwininfo -id "$id" -tree | grep mpv
"$app" --pause
"$app" --stop
wait "$pid"
test ! -e "$XDG_RUNTIME_DIR/mintlive.stop"
echo 'PASS'

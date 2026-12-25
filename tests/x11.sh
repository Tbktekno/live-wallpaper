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
export XDG_CONFIG_HOME="$XDG_RUNTIME_DIR/config"
mkdir -p "$XDG_CONFIG_HOME/mintlive"
printf "%s" "$video" > "$XDG_CONFIG_HOME/mintlive/default-video"
"$app" &
pid=$!
sleep 2
stack=$(xprop -root _NET_CLIENT_LIST_STACKING)
id=$(echo "$stack" | awk -F '# |, ' '{print $2}')
xprop -id "$id" _NET_WM_WINDOW_TYPE | grep _NET_WM_WINDOW_TYPE_DESKTOP
xwininfo -id "$id" -tree | grep mpv
check_pause() {
    python3 - "$1" <<'CHECK'
import json, os, socket, sys
s = socket.socket(socket.AF_UNIX)
s.settimeout(2)
s.connect(os.environ["XDG_RUNTIME_DIR"] + "/mintlive.sock")
s.sendall(b'{"command":["get_property","pause"]}\n')
assert json.loads(s.makefile().readline())["data"] == (sys.argv[1] == "yes")
CHECK
}
xprop -name xmessage -f _NET_WM_STATE 32a -set _NET_WM_STATE _NET_WM_STATE_FULLSCREEN
sleep 1.5
check_pause yes
"$app" --pause
xprop -name xmessage -remove _NET_WM_STATE
sleep 1.5
check_pause yes
"$app" --pause
sleep .4
check_pause no
"$app" --stop
wait "$pid"
test ! -e "$XDG_RUNTIME_DIR/mintlive.stop"
echo 'PASS'

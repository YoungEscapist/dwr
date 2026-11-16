#!/bin/sh
# Second scenario: layer shell, pointer, session lock, status pipe, SIGTERM.
OUT="$1"
exec 3<&0
cat <&3 > "$OUT/status.log" &
set -x
exec 2>"$OUT/inner.log" 1>&2
sleep 1
swaybg -c '#336633' &
sleep 1
foot &
sleep 1
foot &
sleep 2
grim "$OUT/a-bg-two.png"

# pointer: move over the left (master) window and click -> focus it
wlrctl pointer move -2000 -2000
wlrctl pointer move 200 300
sleep 0.5
wlrctl pointer click left
sleep 0.5
wtype 'echo clicked-left'
wtype -k Return
sleep 1
grim "$OUT/b-click-left.png"

# sloppy focus: move to the right window and type without clicking
wlrctl pointer move 800 0
sleep 0.5
wtype 'echo sloppy-right'
wtype -k Return
sleep 1
grim "$OUT/c-sloppy-right.png"

# floating layout + toggle fullscreen
wtype -M alt -k e -m alt
sleep 1
grim "$OUT/d-fullscreen.png"
wtype -M alt -k e -m alt

# session lock
swaylock -c 990099 &
LOCK=$!
sleep 2
grim "$OUT/e-locked.png"
# keybindings must be ignored while locked
wtype -M alt -M shift -k Return -m shift -m alt
sleep 1
kill -9 $LOCK
sleep 1
grim "$OUT/f-lock-client-died.png"
kill -TERM "$PPID"
sleep 2

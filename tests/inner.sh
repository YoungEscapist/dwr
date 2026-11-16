#!/bin/sh
# Runs inside dwr (-s): stdin is dwl's status pipe.
OUT="$1"
exec 3<&0
cat <&3 > "$OUT/status.log" &
set -x
exec 2>"$OUT/inner.log" 1>&2
sleep 1
wayland-info > "$OUT/wayland-info.txt" 2>&1
wlr-randr > "$OUT/randr.txt" 2>&1
grim "$OUT/0-empty.png"

# Alt+Shift+Return -> spawn foot (TERMCMD)
wtype -M alt -M shift -k Return -m shift -m alt
sleep 2
grim "$OUT/1-one-foot.png"
wtype -M alt -M shift -k Return -m shift -m alt
sleep 2
grim "$OUT/2-two-foot.png"

# type into the focused terminal
wtype 'echo hello-from-dwr'
wtype -k Return
sleep 1
grim "$OUT/3-typed.png"

# Alt+Return (zoom), Alt+l (mfact), Alt+m (monocle), Alt+t (tile)
wtype -M alt -k Return -m alt
wtype -M alt -k l -m alt
wtype -M alt -k l -m alt
sleep 1
grim "$OUT/4-mfact.png"
wtype -M alt -k m -m alt
sleep 1
grim "$OUT/5-monocle.png"
wtype -M alt -k t -m alt

# Xwayland client
xeyes -geometry 300x200 &
sleep 4
grim "$OUT/6-xeyes.png"

# Alt+2 view tag 2 (empty), Alt+1 back
wtype -M alt -k 2 -m alt
sleep 1
grim "$OUT/7-tag2.png"
wtype -M alt -k 1 -m alt
sleep 1

# Alt+Shift+c kill focused client
wtype -M alt -M shift -k c -m shift -m alt
sleep 1
grim "$OUT/8-killed.png"

wlr-randr --output HEADLESS-1 --scale 2 >> "$OUT/randr.txt" 2>&1
sleep 1
grim "$OUT/9-scale2.png"

# quit: Alt+Shift+q
wtype -M alt -M shift -k q -m shift -m alt
sleep 2

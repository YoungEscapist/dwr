#!/bin/sh
# Headless smoke test of dwr.  Usage: run-test.sh <binary> <outdir>
BIN="$1"
OUT="$2"
HERE="$(dirname "$(readlink -f "$0")")"
rm -rf "$OUT"
mkdir -p "$OUT/run"
chmod 700 "$OUT/run"
export XDG_RUNTIME_DIR="$OUT/run"
export WLR_BACKENDS=headless
export WLR_RENDERER=pixman
export WLR_HEADLESS_OUTPUTS=1
unset WAYLAND_DISPLAY DISPLAY
timeout 90 "$BIN" -d -s "sh $HERE/${INNER:-inner.sh} $OUT" 2>"$OUT/dwl.log"
echo "dwr exit code: $?" > "$OUT/exit.txt"

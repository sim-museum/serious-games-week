#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
. "$(dirname "${BASH_SOURCE[0]}")/bob_screen_guard.sh"
: "${BOB_PLAYER_DIR:=${BOB_GATES_DIR:-$HOME/bob-gates}/player}"; export BOB_PLAYER_DIR; mkdir -p "$BOB_PLAYER_DIR"
export BOB_WINDOW_DISPLAY="${BOB_WINDOW_DISPLAY:-1}"
set -u
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
BOB="${BOB:-$ROOT/build/bob}"
GD="${GD:-/home/user/sgl/TUE/BattleOfBritain/WP/drive_c/Program Files/Rowan Software/Battle Of Britain}"
OUT="${OUT:-$HOME/bob-gates/bob_blob_bisect}"; mkdir -p "$OUT"
FRAME="${FRAME:-150}"
BOX="${BOX:-0,45,170,100}"
DARK="${DARK:-180}"
mkdir -p "$OUT"
[ -x "$BOB" ] || { echo "no binary at $BOB" >&2; exit 2; }
pgrep -x bob >/dev/null && { echo "REFUSING: bob already running (pid $(pgrep -x bob|tr '\n' ' '))"; exit 2; }

fly() {
  local tag="$1" set="$2"
  rm -f "$OUT/$tag.ppm"
  ( cd "$GD" && timeout -k 5 300 env DISPLAY="${DISPLAY:?no display: run under tools/bob_gates_headless.sh}" BOB_BOOT_FRONTEND=1 BOB_TRACE_BLOB=1 \
      ${set:+BOB_BLOB_TEX="$set"} \
      BOB_DUMP_FRAME="$FRAME" BOB_DUMP_PATH="$OUT/$tag.ppm" BOB_EXIT_AFTER_DUMP=1 \
      "$BOB" ) >"$OUT/$tag.log" 2>&1
  [ -s "$OUT/$tag.ppm" ] || { echo "  $tag: NO FRAME -- run failed, see $OUT/$tag.log"; return 1; }
}

score() {
  python3 - "$OUT/$1.ppm" "$BOX" "$DARK" <<'PYX'
from PIL import Image; import sys
im=Image.open(sys.argv[1]).convert('RGB'); px=im.load()
x0,y0,x1,y1=[int(v) for v in sys.argv[2].split(',')]; thr=int(sys.argv[3])
n=0
for y in range(y0,y1+1):
    for x in range(x0,x1+1):
        r,g,b=px[x,y]
        if (r*299+g*587+b*114)//1000 < thr: n+=1
print(n)
PYX
}

echo "bob blob bisect — which uploaded texture draws the PO-73 ellipse?"
echo "  ellipse box $BOX at frame $FRAME"

fly baseline "" || exit 2
base=$(score baseline)
echo "  NEGATIVE CONTROL (skip nothing): $base dark pixels = the ellipse"
[ "$base" -ge 400 ] || {
  echo "  CONTROL FAILED: only $base dark pixels — the detector cannot see the ellipse,"
  echo "  so no verdict below it would mean anything. Re-measure BOX/DARK against the frame."
  exit 1; }
GONE=$(( base / 4 ))

CANDS=$(grep -ao "glTex=[0-9]*" "$OUT/baseline.log" | grep -a -A0 . | sed 's/glTex=//' | sort -un | tr '\n' ' ')
CANDS=$(grep -a "^\[blobtex\]" "$OUT/baseline.log" | sed 's/.*glTex=\([0-9]*\).*/\1/' | sort -un | tr '\n' ',' | sed 's/,$//')
echo "  candidates over the blob: $CANDS"
[ -n "$CANDS" ] || { echo "  none logged — nothing to bisect"; exit 2; }

IFS=',' read -ra SET <<< "$CANDS"
round=0
while [ "${#SET[@]}" -gt 1 ]; do
  round=$((round+1))
  half=$(( ${#SET[@]} / 2 ))
  left=$(IFS=,; echo "${SET[*]:0:$half}")
  fly "r${round}" "$left" || exit 2
  sc=$(score "r$round")
  printf '  round %d: skip {%s} -> %s dark px (baseline %s)' "$round" "$left" "$sc" "$base"
  if [ "$sc" -lt "$GONE" ]; then
    echo "  => ELLIPSE GONE: it is in this half"
    SET=("${SET[@]:0:$half}")
  else
    echo "  => ellipse still there"
    SET=("${SET[@]:$half}")
  fi
done
echo "----------------------------------------"
echo "CULPRIT: glTex=${SET[0]}"
grep -a "glTex=${SET[0]} " "$OUT/baseline.log" | head -2
echo "confirm with: BOB_BLOB_SKIP=${SET[0]} and look at the frame"

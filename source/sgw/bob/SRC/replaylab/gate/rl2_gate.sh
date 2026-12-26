#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
BUILD=${1:?build dir}; OUT=${2:?out dir}; shift 2
HERE=$(cd "$(dirname "$0")" && pwd)
PY=$HOME/replaylab/.venv/bin/python
SNAP=$BUILD/SRC/replaylab/replaylab_snap
F1=$HOME/ma-gates/po_1v1.acmi
FAI=$HOME/ma-gates/po-fai.acmi
mkdir -p "$OUT"
declare -A CASES
CASES[ext120]="$F1 --at 120 --camera external"
CASES[sat60]="$F1 --at 60 --camera satellite"
CASES[cockpit60]="$F1 --at 60 --camera cockpit"
CASES[freewhole]="$F1 --at 100 --camera free --frame whole"
CASES[freefight]="$F1 --at 100 --camera free --frame fight"
CASES[dog]="$F1 --at 90 --camera external --secondary R1_E1_lead --dogfight lookat --vectors heading,course,los"
CASES[true1]="$F1 --at 150 --camera external --aircraft-size 0 --distance 400"
CASES[fai60]="$FAI --at 60 --camera external"
CASES[fai200]="$FAI --at 200 --camera satellite"
ORDER="ext120 sat60 cockpit60 freewhole freefight dog true1 fai60 fai200"
[ $# -gt 0 ] && ORDER="$*"
pyrun() {
  local o=$1; shift
  QT_QPA_PLATFORM=xcb QT_XCB_GL_INTEGRATION=xcb_egl PYOPENGL_PLATFORM=egl timeout 120 $PY "$HERE/rl2_py.py" "$o" "$@" --size 1280x800 --channels alt 2>&1 | grep -E "^VIEW|^CAMERA"
}
for c in $ORDER; do
  args=${CASES[$c]//R1_E1_lead/R1 E1 lead}
  for mode in scene overlay; do
    flag=""; [ $mode = scene ] && flag="--no-overlay"
    if [ "$c" = dog ]; then
      v=$(pyrun "$OUT/${c}_${mode}_py.png" $flag $F1 --at 90 --camera external --secondary "R1 E1 lead" --dogfight lookat --vectors heading,course,los)
    else
      v=$(pyrun "$OUT/${c}_${mode}_py.png" $flag $args)
    fi
    size=$(echo "$v" | sed -n 's/^VIEW \(.*\)/\1/p')
    pycam=$(echo "$v" | sed -n 's/^CAMERA //p')
    cflag=""; [ $mode = scene ] && cflag="--no-overlay"
    if [ "$c" = dog ]; then
      SDL_VIDEODRIVER=offscreen $SNAP $F1 --at 90 --camera external --secondary "R1 E1 lead" --dogfight lookat --vectors heading,course,los $cflag --size "$size" --out "$OUT/${c}_${mode}_cpp.png" --dump > "$OUT/${c}_${mode}_cpp.txt" 2>&1
    else
      SDL_VIDEODRIVER=offscreen $SNAP $args $cflag --size "$size" --out "$OUT/${c}_${mode}_cpp.png" --dump > "$OUT/${c}_${mode}_cpp.txt" 2>&1
    fi
    echo "[$c/$mode] $size py: $pycam"
    echo "[$c/$mode] cpp: $(sed -n 2p "$OUT/${c}_${mode}_cpp.txt")"
    echo "[$c/$mode] SCORE $(QT_QPA_PLATFORM=offscreen $PY "$HERE/rl2_score.py" "$OUT/${c}_${mode}_py.png" "$OUT/${c}_${mode}_cpp.png" "$OUT/${c}_${mode}_diff.png")"
  done
  if [ -z "$NONOISE" ]; then
    if [ "$c" = dog ]; then
      pyrun "$OUT/${c}_scene_py2.png" --no-overlay $F1 --at 90 --camera external --secondary "R1 E1 lead" --dogfight lookat --vectors heading,course,los > /dev/null
    else
      pyrun "$OUT/${c}_scene_py2.png" --no-overlay $args > /dev/null
    fi
    echo "[$c/scene] NOISE py-vs-py $(QT_QPA_PLATFORM=offscreen $PY "$HERE/rl2_score.py" "$OUT/${c}_scene_py.png" "$OUT/${c}_scene_py2.png")"
  fi
done

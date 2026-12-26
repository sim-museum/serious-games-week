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
CASES[cockpit60]="$F1 --at 60 --camera cockpit"
CASES[cockpit120]="$F1 --at 120 --camera cockpit"
CASES[cockpit150mks]="$F1 --at 150 --camera cockpit --units mks"
CASES[cockpit30]="$F1 --at 30 --camera cockpit"
CASES[faicock100]="$FAI --at 100 --camera cockpit"
CASES[faicock250mks]="$FAI --at 250 --camera cockpit --units mks"
ORDER="ext120 cockpit60 cockpit120 cockpit150mks cockpit30 faicock100 faicock250mks"
[ $# -gt 0 ] && ORDER="$*"
pyrun() {
  local o=$1; shift
  QT_QPA_PLATFORM=xcb QT_XCB_GL_INTEGRATION=xcb_egl PYOPENGL_PLATFORM=egl timeout 120 $PY "$HERE/rl2_py.py" "$o" "$@" --size 1280x800 --channels alt 2>&1 | grep -E "^VIEW"
}
for c in $ORDER; do
  args=${CASES[$c]}
  for mode in scene overlay; do
    flag=""; [ $mode = scene ] && flag="--no-overlay"
    v=$(pyrun "$OUT/${c}_${mode}_py.png" $flag $args)
    size=$(echo "$v" | sed -n 's/^VIEW \(.*\)/\1/p')
    SDL_VIDEODRIVER=offscreen $SNAP $args $flag --size "$size" --out "$OUT/${c}_${mode}_cpp.png" --dump > "$OUT/${c}_${mode}_cpp.txt" 2>&1
    echo "[$c/$mode] $size SCORE $(QT_QPA_PLATFORM=offscreen $PY "$HERE/rl2_score.py" "$OUT/${c}_${mode}_py.png" "$OUT/${c}_${mode}_cpp.png" "$OUT/${c}_${mode}_diff.png")"
  done
  pyrun "$OUT/${c}_overlay_py2.png" $args > /dev/null
  echo "[$c/overlay] NOISE py-vs-py $(QT_QPA_PLATFORM=offscreen $PY "$HERE/rl2_score.py" "$OUT/${c}_overlay_py.png" "$OUT/${c}_overlay_py2.png")"
done

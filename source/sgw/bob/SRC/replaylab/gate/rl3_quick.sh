#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
BUILD=${1:?}; OUT=${2:?}; shift 2
HERE=$(cd "$(dirname "$0")" && pwd)
PY=$HOME/replaylab/.venv/bin/python
F1=$HOME/ma-gates/po_1v1.acmi
FAI=$HOME/ma-gates/po-fai.acmi
declare -A CASES
CASES[ext120]="$F1 --at 120 --camera external"
CASES[cockpit60]="$F1 --at 60 --camera cockpit"
CASES[cockpit120]="$F1 --at 120 --camera cockpit"
CASES[cockpit150mks]="$F1 --at 150 --camera cockpit --units mks"
CASES[cockpit30]="$F1 --at 30 --camera cockpit"
CASES[faicock100]="$FAI --at 100 --camera cockpit"
CASES[faicock250mks]="$FAI --at 250 --camera cockpit --units mks"
for c in "$@"; do
  SDL_VIDEODRIVER=offscreen $BUILD/SRC/replaylab/replaylab_snap ${CASES[$c]} --size 828x373 --out "$OUT/${c}_overlay_cpp.png" --dump > "$OUT/${c}_overlay_cpp.txt" 2>&1
  echo "[$c/overlay] $(QT_QPA_PLATFORM=offscreen $PY "$HERE/rl2_score.py" "$OUT/${c}_overlay_py.png" "$OUT/${c}_overlay_cpp.png" "$OUT/${c}_overlay_diff.png")"
done

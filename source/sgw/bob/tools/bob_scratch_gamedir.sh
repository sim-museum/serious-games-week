#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -u
REAL="${1:?usage: bob_scratch_gamedir.sh <real-drive-c> <scratch-drive-c>}"
SCRATCH="${2:?usage: bob_scratch_gamedir.sh <real-drive-c> <scratch-drive-c>}"
[ -d "$REAL" ] || { echo "no such drive_c: $REAL" >&2; exit 1; }
GAMEREL="Program Files/Rowan Software/Battle Of Britain"

rm -rf "$SCRATCH"; mkdir -p "$SCRATCH" || exit 1
n=0
mirror() {
  local rd="$1" sd="$2" keep="$3" e b
  mkdir -p "$sd"
  for e in "$rd"/*; do
    b="$(basename "$e")"
    if [ -n "$keep" ] && [ "$b" = "$keep" ]; then continue; fi
    ln -s "$e" "$sd/$b"; n=$((n+1))
  done
}
mirror "$REAL"                                       "$SCRATCH"                                       "Program Files"
mirror "$REAL/Program Files"                         "$SCRATCH/Program Files"                         "Rowan Software"
mirror "$REAL/Program Files/Rowan Software"          "$SCRATCH/Program Files/Rowan Software"          "Battle Of Britain"
REAL="$REAL/$GAMEREL"; SCRATCH="$SCRATCH/$GAMEREL"
mkdir -p "$SCRATCH"
for e in "$REAL"/*; do
  b="$(basename "$e")"
  case "$b" in
    SAVEGAME) cp -a "$e" "$SCRATCH/$b" ;;
    BFIELDS)  ;;
    *)        ln -s "$e" "$SCRATCH/$b"; n=$((n+1)) ;;
  esac
done
if [ -d "$REAL/BFIELDS" ]; then
  mirror "$REAL/BFIELDS" "$SCRATCH/BFIELDS" "RUNPACK"
  [ -d "$REAL/BFIELDS/RUNPACK" ] && cp -a "$REAL/BFIELDS/RUNPACK" "$SCRATCH/BFIELDS/RUNPACK"
  case "$(readlink -f "$SCRATCH/BFIELDS/RUNPACK")" in "$(readlink -f "$REAL")"/*) echo "scratch build FAILED: RUNPACK still in the real tree" >&2; exit 1;; esac
fi
for w in VIDEOS; do
  if [ -e "$REAL/$w" ]; then rm -rf "$SCRATCH/$w"; cp -a "$REAL/$w" "$SCRATCH/$w"; fi
done
rm -f "$SCRATCH/acmi_current.txt"
[ -d "$SCRATCH/SAVEGAME" ] || { echo "scratch build FAILED: no SAVEGAME copy" >&2; exit 1; }
echo "scratch game dir: $SCRATCH  ($n linked, SAVEGAME and BFIELDS/RUNPACK copied$([ -d "$SCRATCH/VIDEOS" ] && echo ', VIDEOS real'))"

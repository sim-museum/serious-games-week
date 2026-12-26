#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -u
RUN=/mnt/sgw.AppImage
L="$HOME/smoke"; mkdir -p "$L"
export SGW_OFF=1 ALSOFT_DRIVERS=null SDL_AUDIODRIVER=dummy
export SGW_LOG=verbose
X="$(ls -d "$HOME"/appimage_extracted_* | head -1)"; echo "extracted: $X" | tee -a "$L/summary.txt"
if [ "${1:-all}" != days ]; then
"$RUN" doctor > "$L/doctor.log" 2>&1; echo "doctor: rc=$?" | tee -a "$L/summary.txt"
SGW_SHOT="$L/week_menu_1920x1080.png" SGW_SHOT_SIZE=1920x1080 timeout 180 "$RUN" > "$L/week_shot.log" 2>&1; echo "week menu shot: rc=$? $(ls -la "$L/week_menu_1920x1080.png" 2>&1)" | tee -a "$L/summary.txt"
S="$X/usr/share/sgw"; R="$S/bin/racer"
export SGW_ROOT="$S" RACER_DATA="$S/SAT/jrpkg/data/gamedata" RACER_GLUE_DIR="$S/SAT/racer/glue" RACER_BUILD_DATA="$S/SAT/racer" SIM_RACING_DIR="$L/simracing"
shot() {
    local n="$1"; shift; local e=(); while [ "$1" != -- ]; do e+=("$1"); shift; done; shift
    env "${e[@]}" timeout -s TERM 300 "$R" --data "$RACER_DATA" --size 1280x720 --out "$L" "$@" > "$L/$n.log" 2>&1; local rc=$?
    echo "racer $n: rc=$rc | $(grep -a -m2 -E '^start:|cars built' "$L/$n.log" | tr '\n' ' ') | $(ls "$L"/"$n"*.png 2>/dev/null | tr '\n' ' ')" | tee -a "$L/summary.txt"
}
shot fresh67 X=1 -- --laps 1 --shots "8:1:fresh67"
shot fresh55 X=1 -- --set 55 --laps 1 --shots "8:1:fresh55"
shot names67 RACER_HUD_BAND=0 RACER_DRIVER_NAMES=1 -- --laps 2 --shots "20:1:names67;45:1:names67b"
shot names55 RACER_HUD_BAND=0 RACER_DRIVER_NAMES=1 -- --set 55 --ai 8 --laps 2 --shots "20:1:names55;45:1:names55b"
RACER_DRIVER_NAMES=1 timeout -s TERM 600 "$R" --data "$RACER_DATA" --smoke > "$L/racer_smoke.log" 2>&1; rc=$?
echo "racer --smoke: rc=$rc | $(grep -a -m1 'smoke ok' "$L/racer_smoke.log")" | tee -a "$L/summary.txt"
fi
if [ "${1:-all}" != pre ]; then
for d in ${DAYS:-menu MON TUE WED THU FRI SAT SUN}; do
    a="$d"; [ "$d" = menu ] && a=""
    t=300; [ "$d" = SUN ] && t=1200
    s=$SECONDS
    SGW_SMOKE=1 timeout -s TERM "$t" "$RUN" $a > "$L/day_$d.log" 2>&1; rc=$?
    if grep -aq 'smoke ok' "$L/day_$d.log"; then v="smoke ok: $(grep -a 'smoke ok' "$L/day_$d.log" | head -1 | cut -c1-140)"
    else v="NO smoke ok: $(grep -a -m2 -iE 'panic|error|failed' "$L/day_$d.log" | tr '\n' ' ' | cut -c1-200)"; fi
    echo "day $d: rc=$rc $((SECONDS - s)) s | $v" | tee -a "$L/summary.txt"
done
fi
echo "fresh check done ${1:-all}" | tee -a "$L/summary.txt"

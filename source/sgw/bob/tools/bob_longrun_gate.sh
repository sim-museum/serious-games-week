#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -u
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ROOT="${BOB_ROOT:-$(cd "$HERE/.." && pwd)}"
OUT="${1:?usage: [BOB=bin] [MINUTES=25] [ARMS=\"qm1v1 campaign\"] bob_longrun_gate.sh OUTDIR}"; mkdir -p "$OUT"; OUT="$(cd "$OUT" && pwd)"
if [ -z "${BOB:-}" ]; then BOB="$ROOT/build64/bob"; [ -x "$BOB" ] || BOB="$ROOT/build/bob"; fi
BOB="$(readlink -f "$BOB")"
[ -x "$BOB" ] || { echo "no binary at $BOB"; exit 2; }
LAB="${LAB:-$(dirname "$BOB")/replaylab-live}"
SCREENS="${BOB_SCREENS_BIN:-/home/user/sgw/rust/target/debug/bob_screens}"
MINUTES="${MINUTES:-25}"; SAMPLE="${SAMPLE:-15}"; ARMS="${ARMS:-qm1v1 campaign}"
TERR="${BOB_PERIOD_GROUND_FILE:-/home/user/sgw/out/bob-terrain/bobluc1.bin}"
[ -f "$TERR" ] || { echo "no period ground at $TERR"; exit 2; }
REAL_DC="${BOB_REAL_DC:-/home/user/sgl/TUE/BattleOfBritain/WP/drive_c}"
command -v gamescope >/dev/null || { echo "no gamescope (headless only)"; exit 2; }
echo "binary $BOB md5=$(md5sum "$BOB" | cut -d' ' -f1) ($(file -b "$BOB" | cut -d, -f1-2))" | tee "$OUT/binary.txt"
[ -x "$LAB" ] && echo "replay lab window: $LAB" | tee -a "$OUT/binary.txt" || echo "replay lab window: none at $LAB (the live window is not exercised)" | tee -a "$OUT/binary.txt"

PREFS="$OUT/bob_prefs.ini"
printf '%s\n' gfx_resolution=desktop gfx_detail=4 gfx_clouds=on gfx_reflections=off gfx_map_scale=2 sound_on=1 sound_volume=100 \
  diff_vulnerable=on diff_collisions=on diff_ground_collisions=on diff_padlock_visible=on gfx.padlockcloud=on diff_tactical_range=off \
  flight.spins=on flight.enginemanagement=off flight.proppitch=off gfx_map_width=0 > "$PREFS"

kb() { awk -v k="$1:" '$1==k{print $2}' "/proc/$2/status" 2>/dev/null; }

arm() {
  local name=$1; shift
  local A="$OUT/$name"; rm -rf "$A"; mkdir -p "$A"; local RT="$A/rt"; mkdir -p "$RT"; chmod 700 "$RT"
  local DC="$A/dc" PL="$A/player" secs=$((MINUTES * 60))
  bash "$ROOT/tools/bob_scratch_gamedir.sh" "$REAL_DC" "$DC" > "$A/scratch.log" 2>&1 || { echo "  $name: scratch game folder failed"; return 2; }
  mkdir -p "$PL"
  local GD="$DC/Program Files/Rowan Software/Battle Of Britain"
  local fromflight="${FROM_FLIGHT:-0}"; [ "$name" = plaincamp ] && fromflight="${FROM_FLIGHT:-1}"
  local front=0; [ "$fromflight" = 1 ] && front="${FRONT_MAX:-1800}"
  (
    t0=$(date +%s); while [ ! -s "$A/pid" ] && [ $(( $(date +%s) - t0 )) -lt "${LOCK_WAIT:-7200}" ]; do sleep 2; done
    p=$(cat "$A/pid" 2>/dev/null); [ -n "$p" ] || exit 0
    t0=$(date +%s); printf 't_s\tVmRSS_kB\tVmHWM_kB\tVmSize_kB\tthreads\tfds\n' > "$A/mem.tsv"
    tf=""
    while kill -0 "$p" 2>/dev/null; do
      el=$(( $(date +%s) - t0 ))
      if [ "$fromflight" = 1 ]; then
        if [ -z "$tf" ] && grep -aq '^\[texq\] flight start' "$A/run.log" 2>/dev/null; then tf=$(date +%s); echo "$el" > "$A/flight_at"; fi
        if [ -n "$tf" ]; then el=$(( $(date +%s) - tf )); elif [ "$el" -ge "$front" ]; then el=$secs; echo none > "$A/flight_at"; else el=0; fi
      fi
      printf '%s\t%s\t%s\t%s\t%s\t%s\n' "$el" "$(kb VmRSS "$p")" "$(kb VmHWM "$p")" "$(kb VmSize "$p")" "$(kb Threads "$p")" \
        "$(ls "/proc/$p/fd" 2>/dev/null | wc -l)" >> "$A/mem.tsv"
      if [ "$el" -ge "$secs" ] && [ ! -e "$A/stopped" ]; then
        echo "$el" > "$A/stopped"; ts=$(date +%s); kill -TERM "$p" 2>/dev/null
        for _ in $(seq 30); do kill -0 "$p" 2>/dev/null || break; sleep 1; done
        if kill -0 "$p" 2>/dev/null; then echo "still running 30 s after SIGTERM: SIGKILL" > "$A/term"; kill -KILL "$p" 2>/dev/null
        else echo "ended $(( $(date +%s) - ts )) s after SIGTERM" > "$A/term"; fi
      fi
      sleep "$SAMPLE"
    done
  ) &
  local sampler=$!
  ( cd "$GD" && flock -w "${LOCK_WAIT:-7200}" /tmp/bob-run.lock env -u DISPLAY -u WAYLAND_DISPLAY XDG_RUNTIME_DIR="$RT" \
    timeout -k 10 -s KILL $((secs + 600 + front)) gamescope --backend headless -W 1920 -H 1080 -- env \
      SGW_OFF=1 BOB_HEADTRACK=0 BOB_NOJOY=1 BOB_JOY=none BOB_NOMOUSE=1 BOB_DPLAY_PORT=2 BOB_DRIVE_C="$DC" BOB_PLAYER_DIR="$PL" \
      HOME="$PL" XDG_CONFIG_HOME="$PL/.config" BOB_RUN_INIT=1 BOB_FRONTEND=1 BOB_OLE_DRAW=1 SDL_AUDIODRIVER=dummy SDL_AUDIO_DRIVER=dummy ALSOFT_DRIVERS=null \
      BOB_GPUWARN=0 BOB_NO_FULLSCREEN=1 BOB_FORCE_RES=1920x1080 BOB_PERIOD_GROUND_FILE="$TERR" BOB_RC_DIR="${BOB_RC_DIR:-$ROOT/SRC}" \
      BOB_PREFS="$PREFS" BOB_RECORD_FLIGHTS=1 BOB_LIVE_REPLAYLAB=1 BOB_LIVE_REPLAYLAB_BIN="$LAB" BOB_LIVE_REPLAYLAB_LOG="$A/replaylab.log" \
      ${EXTRA_ENV:-} "$@" \
      bash -c 'if [ -n "$2" ]; then "$2" --sock "$1/screens.sock" --auto ok $3 > "$1/screens.log" 2>&1 & sleep 1; fi
               "$0" & echo $! > "$1/pid"; wait $!; echo $? > "$1/rc"' "$BOB" "$A" "${SCREENS_ARGS:+$SCREENS}" "${SCREENS_ARGS:-}" ) > "$A/run.log" 2>&1
  for _ in $(seq 40); do kill -0 "$sampler" 2>/dev/null || break; sleep 1; done
  kill "$sampler" 2>/dev/null; wait "$sampler" 2>/dev/null
  rm -rf "$RT"
  local rc stopped fail=0 why=""
  rc=$(cat "$A/rc" 2>/dev/null || echo none); stopped=$(cat "$A/stopped" 2>/dev/null || echo "")
  if [ -n "$stopped" ]; then
    case "$rc" in 143|137) ;; *) [ "$rc" != 0 ] && { fail=1; why="$why exit $rc while the gate stopped it;"; } ;; esac
  elif [ "$rc" != 0 ]; then
    fail=1; why="$why the engine ended by itself with $( [ "$rc" -gt 128 ] 2>/dev/null && echo "signal $((rc - 128)) (rc $rc)" || echo "exit code $rc");"
  fi
  if grep -aq "=== CRASH: signal" "$A/run.log"; then fail=1; why="$why $(grep -a -m1 '=== CRASH: signal' "$A/run.log" | tr -d '=');"; fi
  if grep -aqE '^\*\*\* FATAL|\[handles\] table full|\[handles\] out of memory|stack smashing|malloc\(\)|free\(\): |double free|terminate called|XIO: +fatal' "$A/run.log"; then
    fail=1; why="$why $(grep -a -m1 -E '^\*\*\* FATAL|\[handles\]|stack smashing|malloc\(\)|free\(\): |double free|terminate called|XIO: +fatal' "$A/run.log" | cut -c1-160);"
  fi
  local in3d; in3d=$(grep -ac '^\[texq\] flight start' "$A/run.log")
  [ "$in3d" -ge 1 ] || { fail=1; why="$why never reached the 3D world;"; }
  local rows first last peak
  rows=$(($(wc -l < "$A/mem.tsv" 2>/dev/null || echo 1) - 1))
  if [ "$rows" -ge 2 ]; then
    first=$(awk -F'\t' 'NR==2{print $2}' "$A/mem.tsv"); last=$(awk -F'\t' 'END{print $2}' "$A/mem.tsv")
    peak=$(awk -F'\t' 'NR>1 && $3>m{m=$3} END{print m}' "$A/mem.tsv")
    printf '  %s: %s samples, RSS %s MB -> %s MB (peak %s MB), VmSize last %s MB, threads %s, fds %s\n' "$name" "$rows" \
      $((first / 1024)) $((last / 1024)) $((peak / 1024)) $(( $(awk -F'\t' 'END{print $4}' "$A/mem.tsv") / 1024 )) \
      "$(awk -F'\t' 'END{print $5}' "$A/mem.tsv")" "$(awk -F'\t' 'END{print $6}' "$A/mem.tsv")"
  fi
  [ "$fromflight" = 1 ] && printf '  %s: first flight %s s after the start; %s s counted from it\n' "$name" "$(cat "$A/flight_at" 2>/dev/null || echo never)" "${stopped:-?}"
  [ -e "$A/term" ] && printf '  %s: %s\n' "$name" "$(cat "$A/term")"
  printf '  %s: rc=%s %s, 3D flights started %s, live window starts %s\n' "$name" "$rc" "${stopped:+(stopped by the gate after ${stopped} s)}" "$in3d" \
    "$(grep -ac '\[livelab\].* viewer pid' "$A/run.log")"
  if [ "$fail" = 1 ]; then
    echo "  $name: FAIL:$why"
    grep -a -A14 "=== CRASH: signal" "$A/run.log" | grep -a "\[0x" | head -12 | while read -r l; do
      a=$(echo "$l" | sed -n 's/.*\[\(0x[0-9a-f]*\)\].*/\1/p'); o=$(echo "$l" | sed -n 's/.*(+\(0x[0-9a-f]*\)).*/\1/p')
      echo "      $l  $( [ -n "$a" ] && addr2line -f -C -e "$BOB" "$a" 2>/dev/null | head -1)"
    done
    return 1
  fi
  echo "  $name: PASS"
  return 0
}

gfail=0
for a in $ARMS; do
  echo "### arm $a (${MINUTES} min)"
  case "$a" in
    qm1v1)     arm qm1v1 BOB_AI_PILOT=0 BOB_START=quick BOB_QM_INDEX=12 BOB_AI_SEAT_PURSUE=1 BOB_DEBRIEF_VIEWREPLAY=1 || gfail=1 ;;
    qmweather) arm qmweather BOB_AI_PILOT=0 BOB_START=quick BOB_QM_INDEX=12 BOB_QM_WEATHER=2 BOB_QM_CLOUD=1 BOB_AI_SEAT_PURSUE=1 BOB_DEBRIEF_VIEWREPLAY=1 || gfail=1 ;;
    qmplayer)  arm qmplayer BOB_START=quick BOB_QM_INDEX=12 BOB_DEBRIEF_VIEWREPLAY=1 \
                 BOB_SDL_KEY_MS="$(for i in $(seq 0 29); do k=$((i % 5)); [ $k = 4 ] && printf '%d,32,2000;' $((45000 + i * 37000)) || printf '%d,%d;' $((45000 + i * 37000)) $((1073741886 + k)); done | sed 's/;$//')" \
                 BOB_LIVE_TEST_PADLOCK="$(for i in $(seq 1 60); do printf 'e@%d,r@%d,' $((i * 40 - 20)) $((i * 40)); done | sed 's/,$//')" || gfail=1 ;;
    plaincamp) SCREENS_ARGS="--action briefing=fly" arm plaincamp BOB_AI_PILOT=0 BOB_START=campaign BOB_SIDE=1 BOB_ROLE=commander BOB_CAMP_PHASE=0 \
                 BOB_CAMP_AUTOSCRAMBLE=1 BOB_MAP_TIMER=8 BOB_CAMPAIGN_FLY=30 BOB_PILOT_NAME=gate BOB_CAMP_NAME=gate BOB_SCREENS_SOCK="$OUT/plaincamp/screens.sock" BOB_SCREENS_REQUIRED=1 || gfail=1 ;;
    campaign)  arm campaign BOB_AI_PILOT=0 BOB_AUTOCLICK="1,1,#1000:0,1,1" BOB_MAP_ACCEPTDIR=40 BOB_CAMPAIGN_FLY=30 BOB_CAMPFLY_GO=1 BOB_MAP_TIMER=8 || gfail=1 ;;
    campbail)  arm campbail BOB_AI_PILOT=0 BOB_AUTOCLICK="1,1,#1000:0,1,1" BOB_MAP_ACCEPTDIR=40 BOB_CAMPAIGN_FLY=30 BOB_CAMPFLY_GO=1 BOB_MAP_TIMER=8 \
                 BOB_TEST_BAILOUT_AFTER=180 BOB_TEST_BAILOUT_ALL=1 || gfail=1 ;;
    *) echo "  unknown arm $a"; gfail=1 ;;
  esac
done
echo "----------------------------------------"
[ "$gfail" = 0 ] && echo "PASS: every arm ran its session without an error exit" || { echo "FAIL"; exit 1; }

#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
. "$(dirname "${BASH_SOURCE[0]}")/bob_screen_guard.sh"
: "${BOB_PLAYER_DIR:=${BOB_GATES_DIR:-$HOME/bob-gates}/player}"; export BOB_PLAYER_DIR; mkdir -p "$BOB_PLAYER_DIR"
set -u
. "$(cd "$(dirname "$0")" && pwd)/bob_safe_kill.sh"
bob_snapshot_pids
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
BOB="${BOB:-$ROOT/build/bob}"
. "$(cd "$(dirname "$0")" && pwd)/bob_use_scratch.sh"
GD="${GD:-/home/user/sgl/TUE/BattleOfBritain/WP/drive_c/Program Files/Rowan Software/Battle Of Britain}"
OUT="${OUT:-${BOB_GATES_DIR:-$HOME/bob-gates}/bob_r1}"; mkdir -p "$OUT"
TMO="${TMO:-300}"
MINBYTES="${MINBYTES:-2000}"
CONTROL="${CONTROL:-0}"
REC="$GD/VIDEOS/replay.dat"

MODE="${MODE:-atstart}"
case "$MODE" in
  atstart)   WANTVAL=2; MODECLICKS='#1075,#1075,#1075'; FIREKEYS="" ;;
  ontrigger) WANTVAL=1; MODECLICKS='#1075,#1075'
             FIREKEYS="${FIREKEYS:-8000,32,400;14000,32,400;20000,32,400}" ;;
  *) echo "MODE must be atstart or ontrigger (got '$MODE')" >&2; exit 2 ;;
esac
CLICKS="${CLICKS:-0,1,1,3,$MODECLICKS,6,2}"
if [ "$CONTROL" = 1 ]; then
  if [ "$MODE" = ontrigger ]; then FIREKEYS=""; else CLICKS="0,1,1,3,#1075,6,2"; WANTVAL=0; fi
fi

[ -x "$BOB" ] || { echo "no binary at $BOB" >&2; exit 2; }
pgrep -x bob >/dev/null && { echo "  REFUSING: bob already running (pid $(pgrep -x bob|tr '\n' ' '))"; exit 2; }

echo "bob R1 continuous — one process: Sim Config -> Gun Camera -> Fly -> recording  [MODE=$MODE]"
[ -n "$FIREKEYS" ] && echo "   [trigger will be pulled: BOB_SDL_KEY_MS=$FIREKEYS]"
if [ "$CONTROL" = 1 ]; then
  if [ "$MODE" = ontrigger ]; then
    echo "   [NEGATIVE CONTROL: camera ON (ON-TRIGGER) but the TRIGGER IS NEVER PULLED; must record NOTHING]"
  else
    echo "   [NEGATIVE CONTROL: gun camera never switched on; the flight must still fly and record NOTHING]"
  fi
fi
rm -f "$REC"
log="$OUT/run.log"
( cd "$GD" && timeout -k 5 -s KILL "$TMO" env \
    BOB_RUN_INIT=1 BOB_DRIVE_C="${BOB_DRIVE_C:-/home/user/sgl/TUE/BattleOfBritain/WP/drive_c}" \
    BOB_FRONTEND=1 BOB_OLE_DRAW=1 BOB_STARTFLYING=click BOB_AUTOCLICK="$CLICKS" \
    BOB_TRACE_SETFIELD=1 BOB_TRACE_RECLOG=1 BOB_TRACE_COMBO=1 \
    ${FIREKEYS:+BOB_SDL_KEY_MS="$FIREKEYS"} ${FIREKEYS:+BOB_SDL_KEY_MS_LAUNCHREL=1} \
    "$BOB" ) >"$log" 2>&1
bob_kill_new

fail=0
say(){ printf '  %-46s %s\n' "$1" "$2"; }
bad(){ say "$1" "$2"; fail=1; }

if [ "$CONTROL" != 1 ]; then
  v=$(grep -a '\[setfield\] combo id=1075' "$log" | tail -1 | sed 's/.*val=//')
  st=$(grep -a '\[combo\] SetIndex id=1075' "$log" | head -1 | sed -n 's/.*<- *\([0-9-]*\).*/\1/p')
  nclick=$(printf '%s' "$CLICKS" | grep -ao '#1075' | wc -l)
  if [ -n "${st:-}" ]; then
    exp=$(( ( st + nclick ) % 3 ))
    if [ "$exp" != "$WANTVAL" ]; then
      bad "recipe can reach the arming value" "start=$st + $nclick clicks mod 3 = $exp, not $WANTVAL — RECIPE, not a recording fault"
    fi
    if [ "${v:-}" = "$exp" ]; then say "UI wrote the combo" "start=$st +$nclick -> val=$v"
    else bad "UI wrote the combo" "start=$st +$nclick predicts $exp, got '${v:-none}'"; fi
  else
    say "UI wrote the combo" "start index not observed — cannot verify (need BOB_TRACE_COMBO)"
  fi
  if [ "${v:-}" = "$WANTVAL" ]; then say "UI wrote the $MODE preference" "val=$WANTVAL"
  else bad "UI wrote the $MODE preference" "got '${v:-none}' (want $WANTVAL) — the rest is meaningless"; fi
fi

if grep -aq "View3d interactive\|MakeInteractive" "$log"; then say "flight launched in the same process" "yes"
else bad "flight launched in the same process" "NO"; fi

if grep -aq "StartRecordFlag branch TAKEN\|OpenRecordLog:" "$log"; then say "recorder armed by the preference" "yes"
else say "recorder armed by the preference" "no trace"; fi

sz=$(stat -c%s "$REC" 2>/dev/null || echo 0)
echo "----------------------------------------"
if [ "$CONTROL" = 1 ]; then
  cv=$(grep -ao 'setfield\] combo id=1075 -> val=[0-9]*' "$log" | tail -1 | grep -ao '[0-9]*$')
  if [ "$MODE" = ontrigger ]; then
    nk=$(grep -ac 'sdlkeyms' "$log")
    if [ "${cv:-}" != "1" ] || [ "$nk" != "0" ]; then
      echo "CONTROL INVALID: combo='${cv:-none}' (want 1) keypushes=$nk (want 0)"
      echo "  the control did not hold the ON-TRIGGER mode with the trigger withheld, so it says nothing"; exit 1
    fi
    echo "  control premise: ON-TRIGGER held (val=1) and trigger never pulled (0 key pushes)"
  else
    if [ "${cv:-}" = "2" ] || [ -z "${cv:-}" ]; then
      echo "CONTROL INVALID: gun-camera combo ended at '${cv:-none}' (want 0 or 1, NOT the arming value 2)"
      echo "  the control did not switch the camera off, so its result says nothing"; exit 1
    fi
    echo "  control premise: gun-camera combo ended at val=$cv (not the arming value 2)"
  fi
  if [ "${sz:-0}" -lt "$MINBYTES" ] && [ "$fail" -eq 0 ]; then
    echo "CONTROL OK: flew with the gun camera off and recorded nothing (${sz:-0} bytes)"; exit 0; fi
  echo "CONTROL FAILED: ${sz:-0} bytes recorded with the gun camera never switched on"; exit 1
fi
if [ "${sz:-0}" -ge "$MINBYTES" ]; then say "recording written" "$sz bytes"
else bad "recording written" "only ${sz:-0} bytes (need >= $MINBYTES)"; fi
[ "$fail" -eq 0 ] && { echo "PASS: UI -> preference -> flight -> recording, in one process"; exit 0; }
echo "FAIL — log in $log"; exit 1

#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -u
BIN="${BOB:-/home/user/bob/build64/bob}"
OUT="${OUT:?OUT=<dir>}"; mkdir -p "$OUT"
SECS="${SECS:-300}"; GUEST_DELAY="${GUEST_DELAY:-25}"
PORT="${BOB_DPLAY_PORT:-47741}"
COMMON="BOB_MP_AUTOFLY=1 BOB_RUN_INIT=1 BOB_FRONTEND=1 BOB_OLE_DRAW=1 BOB_NOSOUND=1 SGW_OFF=1 BOB_NOJOY=1 BOB_HEADTRACK=0 BOB_LIVE_REPLAYLAB=0 BOB_RECORD_FLIGHTS=0 BOB_TRACE_DPLAY=1 BOB_TRACE_ADDPLAYER=1 BOB_TRACE_IAMIN=1 BOB_TRACE_AGG=1 BOB_TRACE_MPPOS=1 BOB_TRACE_QMLIST=1 BOB_DPLAY_PORT=$PORT BOB_DPLAY_HOST=127.0.0.1"
inst() {
  local who="$1" dc="$2" secs="$3" env="$4"
  local gd="$dc/Program Files/Rowan Software/Battle Of Britain" pd="$OUT/player-$who"
  rm -rf "$pd"; mkdir -p "$pd"
  local xr; xr=$(mktemp -d "$OUT/xdg.XXXXXX"); chmod 700 "$xr"
  cat > "$OUT/$who.cmd" <<EOF
cd "$gd" && env $COMMON BOB_DRIVE_C="$dc" BOB_PLAYER_DIR="$pd" HOME="$pd" XDG_CONFIG_HOME="$pd/xdg" XDG_DATA_HOME="$pd/xdgdata" $env timeout -k 5 -s KILL $secs "$BIN" > "$OUT/$who.log" 2>&1; echo \$? > "$OUT/$who.rc"
EOF
  env -u WAYLAND_DISPLAY -u DISPLAY XDG_RUNTIME_DIR="$xr" BOB_GATES_IN_CAGE=1 gamescope --backend headless -W 1920 -H 1080 -- bash "$OUT/$who.cmd" > "$OUT/$who.gs.log" 2>&1
  rm -rf "$xr"
}
spid=""
if [ -n "${HOST_SCREENS:-}" ]; then
  sock="$OUT/screens.sock"; rm -f "$sock"
  eval "exec \"${SCREENS_BIN:-/home/user/sgw/rust/target/debug/bob_screens}\" --sock \"$sock\" --auto \"$HOST_SCREENS\" ${HOST_SCREENS_ARGS:-}" > "$OUT/screens.log" 2>&1 &
  spid=$!
  for i in $(seq 1 50); do [ -S "$sock" ] && break; sleep 0.1; done
  HOST_ENV="${HOST_ENV:-} BOB_SCREENS_SOCK=$sock"
fi
spids=()
screens_for() {
  sk="$OUT/screens-$1.sock"; rm -f "$sk"
  eval "exec \"${SCREENS_BIN:-/home/user/sgw/rust/target/debug/bob_screens}\" --sock \"$sk\" --auto \"$2\" $3" > "$OUT/screens-$1.log" 2>&1 &
  spids+=($!)
  for i in $(seq 1 50); do [ -S "$sk" ] && break; sleep 0.1; done
}
if [ -n "${GUEST2_SCREENS:-}" ]; then screens_for guest2 "$GUEST2_SCREENS" "${GUEST2_SCREENS_ARGS:-}"; GUEST2_ENV="${GUEST2_ENV:-${GUEST_ENV:-}} BOB_SCREENS_SOCK=$sk"; fi
if [ -n "${GUEST_SCREENS:-}" ]; then screens_for guest "$GUEST_SCREENS" "${GUEST_SCREENS_ARGS:-}"; GUEST_ENV="${GUEST_ENV:-} BOB_SCREENS_SOCK=$sk"; fi
inst host "${DC_HOST:?}" "$SECS" "${HOST_ENV:-}" &
pids=($!)
sleep "$GUEST_DELAY"
inst guest "${DC_GUEST:?}" "$((SECS - GUEST_DELAY))" "${GUEST_ENV:-}" &
pids+=($!)
if [ -n "${DC_GUEST2:-}" ]; then
  sleep "${GUEST2_DELAY:-10}"
  inst guest2 "$DC_GUEST2" "$((SECS - GUEST_DELAY - ${GUEST2_DELAY:-10}))" "${GUEST2_ENV:-${GUEST_ENV:-}}" &
  pids+=($!)
fi
for p in "${pids[@]}"; do wait "$p"; done
[ -n "$spid" ] && kill "$spid" 2>/dev/null
for p in "${spids[@]}"; do kill "$p" 2>/dev/null; done
for w in host guest guest2; do
  [ -f "$OUT/$w.log" ] || continue
  L="$OUT/$w.log"
  printf '%s rc=%s gametype=%s seat=%s\n' "$w" "$(cat "$OUT/$w.rc" 2>/dev/null)" \
    "$(grep -a -o 'GameType=[0-9]* GameIndex=[0-9]* Side=[0-9]*' "$L" | tail -1)" "$(grep -a -o '\[mp-seat\] .*' "$L" | tail -1)"
done
python3 -I "$(dirname "$0")/bob_mp_pair_check.py" "$OUT"

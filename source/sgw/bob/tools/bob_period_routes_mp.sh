#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -u
name="$1"; HENV="$2"; CENV="$3"
R="${OUTROOT:-/home/user/sgw/out/routes23-runs}"
BIN="${BOB:-$(cd "$(dirname "$0")/.." && pwd)/b32/bob}"
OUT=$R/$name; mkdir -p "$OUT"
SECS=${SECS:-300}; CLIENT_DELAY=${CLIENT_DELAY:-25}
COMMON="BOB_RUN_INIT=1 BOB_FRONTEND=1 BOB_OLE_DRAW=1 BOB_NOSOUND=1 SGW_OFF=1 BOB_QM_INDEX=0 BOB_TRACE_QMLIST=1 BOB_TRACE_DPLAY=1 BOB_TRACE_ADDPLAYER=1 BOB_TRACE_IAMIN=1 BOB_TRACE_AGG=1 BOB_TRACE_MPPOS=1 BOB_DPLAY_PORT=47731 BOB_DPLAY_HOST=127.0.0.1 BOB_STATE_HASH=1 BOB_STATE_HASH_MOB=1 BOB_STATE_HASH_AC=1"
export BOB_MP_MATCHES_OLD="${BOB_MP_MATCHES_OLD:-1}"
inst() {
  local who="$1" dc="$2" clicks="$3" sdl="$4" secs="$5" env="$6"
  local gd="$dc/Program Files/Rowan Software/Battle Of Britain" pd=$R/player/$name-$who
  rm -rf "$pd"; mkdir -p "$pd"
  local xr; xr=$(mktemp -d $R/xdg.XXXXXX); chmod 700 "$xr"
  cat > "$OUT/$who.cmd" <<EOF
cd "$gd" && env $COMMON BOB_DRIVE_C="$dc" BOB_PLAYER_DIR="$pd" XDG_CONFIG_HOME="$pd/xdg" XDG_DATA_HOME="$pd/xdgdata" $env BOB_AUTOCLICK="$clicks" BOB_SDL_CLICK_MS="$sdl" timeout -k 5 -s KILL $secs "$BIN" > "$OUT/$who.log" 2>&1; echo \$? > "$OUT/$who.rc"
EOF
  env -u WAYLAND_DISPLAY -u DISPLAY XDG_RUNTIME_DIR="$xr" BOB_GATES_IN_CAGE=1 gamescope --backend headless -W 1920 -H 1080 -- bash "$OUT/$who.cmd" > "$OUT/$who.gs.log" 2>&1
  rm -rf "$xr"
}
inst host "${HOST_DC:?scratch drive_c (tools/bob_scratch_gamedir.sh)}" "${HOST_CLICKS:-2,1,#2128:0.2,1,1,#2200,1}" "${HOST_FLY_MS:-90000,121,747}" "$SECS" "$HENV" &
hp=$!
sleep "$CLIENT_DELAY"
inst client "${GUEST_DC:?scratch drive_c}" "2,2,1,1,1,#2201,1" "20000,156,747" "$((SECS - CLIENT_DELAY))" "$CENV" &
cp=$!
wait $hp; wait $cp
for w in host client; do
  echo "$w rc=$(cat $OUT/$w.rc 2>/dev/null) 3d=$(grep -a -c 'InThe3D=1\|InThe3D = 1' $OUT/$w.log) csync=$(grep -a -c 'synched=1 csync=1' $OUT/$w.log) ticks=$(grep -a -c '^\[shash\]' $OUT/$w.log) crash=$(grep -a -c '=== CRASH' $OUT/$w.log)"
  grep -a '^\[routes\]' $OUT/$w.log | grep -v '^\[routes\] \(wp\|via\)' | head -5
done
n=$(( $(grep -a -c '^\[shash\]' $OUT/host.log) < $(grep -a -c '^\[shash\]' $OUT/client.log) ? $(grep -a -c '^\[shash\]' $OUT/host.log) : $(grep -a -c '^\[shash\]' $OUT/client.log) ))
for w in host client; do grep -a '^\[shmo\]' $OUT/$w.log | sed 's/ wp=.*//' | grep -v -E ' id=1542[56] ' | awk -v n=$n '{split($2,t,"="); if (t[2]+0<=n) print}' > $OUT/$w.ground; done
if [ "$n" -gt 0 ] && cmp -s $OUT/host.ground $OUT/client.ground; then echo "GROUND SYNC: identical on host and guest over $n ticks ($(wc -l < $OUT/host.ground) lines, md5 $(md5sum < $OUT/host.ground | cut -c1-12))"
else echo "GROUND SYNC: FAIL or no ticks (n=$n)"; diff $OUT/host.ground $OUT/client.ground | head -4; fi

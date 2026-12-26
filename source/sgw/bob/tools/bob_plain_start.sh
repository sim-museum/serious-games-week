#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
. "$(dirname "${BASH_SOURCE[0]}")/bob_screen_guard.sh"
set -u
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
if [ -z "${BOB:-}" ]; then BOB="$ROOT/build64/bob"; [ -x "$BOB" ] || BOB="$ROOT/build/bob"; fi
[ -x "$BOB" ] || { echo "no binary at $BOB" >&2; exit 2; }
OUT="${1:-$HOME/bob-gates/bob_plain_start}"; mkdir -p "$OUT"; OUT="$(cd "$OUT" && pwd)"
export SGW_OFF=1
. "$ROOT/tools/bob_safe_kill.sh"
bob_snapshot_pids
. "$ROOT/tools/bob_use_scratch.sh"
PLAYER="$OUT/player"; rm -rf "$PLAYER"; mkdir -p "$PLAYER"
export BOB_PLAYER_DIR="$PLAYER"
echo "binary: $BOB  md5=$(md5sum "$BOB" | cut -d' ' -f1)"
E="BOB_RUN_INIT=1 BOB_FRONTEND=1 BOB_OLE_DRAW=1 SDL_VIDEODRIVER=dummy BOB_NOSOUND=1"

fail=0
say() { printf '  %-58s %s\n' "$1" "$2"; }
chk()  { if grep -aq -- "$3" "$1"; then say "$2" "yes"; else say "$2" "NO -- FAIL"; fail=1; fi; }
nchk() { if grep -aq -- "$3" "$1"; then say "$2" "NO -- FAIL"; fail=1; else say "$2" "yes"; fi; }
cnt()  { local n; n=$(grep -ac -- "$3" "$1"); if [ "$n" = "$4" ]; then say "$2" "yes ($n)"; else say "$2" "NO ($n, want $4) -- FAIL"; fail=1; fi; }

cat >"$OUT/prefs.txt" <<'EOF'
# launcher settings (BOB_PREFS), ini-style
[settings]
game.hud = 0
game.metric=1
flight.spins=off
gfx.texturequality=2
sound.music=10
no.such.key=1
game.vulnerable=maybe
diff_tactical_range=1
gfx_clouds=0
gfx_fullscreen=1
sound_on=1
sound_volume=50
EOF

echo "== campaign: RAF commander, phase 1 (Radar), launcher settings + names"
L="$OUT/campaign.log"
( cd "$GD" && timeout -k 5 -s KILL 240 env $E BOB_START=campaign BOB_SIDE=raf BOB_ROLE=commander BOB_CAMP_PHASE=1 \
    BOB_PREFS="$OUT/prefs.txt" BOB_PREFS_DUMP="$OUT/prefs_dump.txt" BOB_PILOT_NAME="Plain Test" BOB_CAMP_NAME="Plain Camp" \
    BOB_CAMPAIGN_SAVE=30 BOB_SAVE_NAME="plainstart.BSR" BOB_SHOT=60 BOB_SHOT_PATH="$OUT/campaign.ppm" "$BOB" ) >"$L" 2>&1
echo "  exit=$?"
chk  "$L" "prefs: game.hud applied (1 -> 0)"                   '\[prefs\] frontend: game.hud=0 (was 1, now 0)'
chk  "$L" "prefs: game.metric applied"                          '\[prefs\] frontend: game.metric=1 (was [01], now 1)'
chk  "$L" "prefs: gfx.texturequality applied"                   '\[prefs\] frontend: gfx.texturequality=2 (was [0-9]*, now 2)'
chk  "$L" "prefs: unknown key reported, not applied"            "unknown key 'no.such.key'"
chk  "$L" "prefs: bad value reported, not applied"              "bad value 'maybe' for game.vulnerable"
chk  "$L" "prefs: launcher key diff_tactical_range applied"     '\[prefs\] frontend: diff_tactical_range=1 (was [01], now 1)'
chk  "$L" "prefs: launcher key gfx_clouds applied (on -> off)"  '\[prefs\] frontend: gfx_clouds=0 (was 1, now 0)'
chk  "$L" "prefs: gfx_fullscreen reported as not supported"     'gfx_fullscreen=1: not supported'
chk  "$L" "prefs: sound_volume=50 -> half the default volumes"  'sound_on/sound_volume -> 50% of the default volumes (sfx=62 engine=32 music=32)'
chk  "$L" "prefs: 10 applied"                                   '\[prefs\] frontend: 10 setting(s) applied'
chk  "$OUT/prefs_dump.txt" "dump: game.hud=0"                   '^game.hud=0$'
chk  "$OUT/prefs_dump.txt" "dump: sound.music=32 (sound_volume wins)" '^sound.music=32$'
chk  "$OUT/prefs_dump.txt" "dump: sound_volume=49"             '^sound_volume=49$'
chk  "$OUT/prefs_dump.txt" "dump: gfx_clouds=0"                '^gfx_clouds=0$'
chk  "$L" "BOB_PILOT_NAME applied"                              'player name "Plain Test"'
chk  "$L" "BOB_CAMP_NAME applied"                               'campaign save name "Plain Camp"'
chk  "$L" "start fired while the title was held off the window" '\[start\] BOB_START=campaign at front-end tick'
chk  "$L" "phase 1 chosen"                                      '\[campphase\] whichcamp=1'
chk  "$L" "side/role written directly"                          '\[start\] campaign: side=raf role=commander phase=1'
chk  "$L" "the game holds RAF, commander (Luftwaffe auto)"      '\[start\] campaign map: currcampaignnum=1 .*britishisauto=0 germanisauto=1 gamestate=5(commander) gameside=raf'
chk  "$L" "map entered (first time)"                            '\[map\] LaunchMap done -> strategic map active (firsttime=1'
cnt  "$L" "only one full-screen page entered (the held title)"  '\[fullpane\] ENTER' 1
chk  "$L" "campaign saved"                                      '\[campsave\] CFiling::SaveGame("plainstart.BSR") -> OK'
chk  "$L" "capture is a MAP paint"                              '\[shot\] map paint 60'
nchk "$L" "no front-end capture"                                '\[shot\] frontend'
nchk "$L" "no crash / fatal"                                    'FATAL\|=== CRASH'
sv=$(find "$PLAYER" -iname 'plainstart.bsr' | head -1)
if [ -n "$sv" ]; then say "save file in the scratch player dir" "yes ($sv)"; else say "save file in the scratch player dir" "NO -- FAIL"; fail=1; fi

echo "== pilot: Luftwaffe pilot (BOB_SIDE=1, the launcher's form), phase 0 (Convoys)"
L="$OUT/pilot.log"
( cd "$GD" && timeout -k 5 -s KILL 240 env $E BOB_START=campaign BOB_SIDE=1 BOB_ROLE=pilot BOB_CAMP_PHASE=0 \
    BOB_SHOT=40 BOB_SHOT_PATH="$OUT/pilot.ppm" "$BOB" ) >"$L" 2>&1
echo "  exit=$?"
chk  "$L" "side/role written directly"                          '\[start\] campaign: side=lw role=pilot phase=0'
chk  "$L" "the game holds LW, pilot (both sides auto)"          '\[start\] campaign map: currcampaignnum=0 .*britishisauto=1 germanisauto=1 gamestate=4(pilot) gameside=lw autoscramble=1'
chk  "$L" "map entered"                                         '\[map\] LaunchMap done -> strategic map active (firsttime=1'
cnt  "$L" "only one full-screen page entered (the held title)"  '\[fullpane\] ENTER' 1
chk  "$L" "capture is a MAP paint"                              '\[shot\] map paint 40'
nchk "$L" "no crash / fatal"                                    'FATAL\|=== CRASH'

echo "== load: the campaign arm's save"
L="$OUT/load.log"
( cd "$GD" && timeout -k 5 -s KILL 240 env $E BOB_START=load BOB_SAVE_NAME="plainstart.BSR" BOB_PREFS="$OUT/prefs.txt" \
    BOB_CONFIGSCREEN=load BOB_LOAD_GO=30 \
    BOB_SHOT=40 BOB_SHOT_PATH="$OUT/load.ppm" "$BOB" ) >"$L" 2>&1
echo "  exit=$?"
chk  "$L" "save loaded"                                         '\[start\] load: "plainstart.BSR" -> LoadGame=1 (side=raf role=commander'
chk  "$L" "settings re-applied after the load"                  '\[prefs\] after load: 10 setting(s) applied'
chk  "$L" "the launcher's old load drivers are ignored"         'BOB_START=load: ignoring BOB_LOAD_GO=30'
nchk "$L" "no load-screen scaffold ran"                         '\[configscreen\]\|\[loadgo\]'
cnt  "$L" "exactly one load"                                    '\[start\] load:' 1
chk  "$L" "map entered (not first time)"                        '\[map\] LaunchMap done -> strategic map active (firsttime=0'
chk  "$L" "the loaded game: Radar phase, RAF commander"         '\[start\] loaded map: currcampaignnum=1 .*gamestate=5(commander) gameside=raf'
cnt  "$L" "only one full-screen page entered (the held title)"  '\[fullpane\] ENTER' 1
chk  "$L" "capture is a MAP paint"                              '\[shot\] map paint 40'
nchk "$L" "no crash / fatal"                                    'FATAL\|=== CRASH'

echo "== quick: mission 0 from the Luftwaffe side -> cockpit"
L="$OUT/quick.log"
( cd "$GD" && exec timeout -k 5 -s KILL 180 env $E BOB_START=quick BOB_QM_INDEX=0 BOB_SIDE=lw "$BOB" ) >"$L" 2>&1 &
QP=$!
t0=$SECONDS
while kill -0 "$QP" 2>/dev/null; do
    sleep 2
    if grep -aq 'InThe3D=1' "$L"; then sleep 8; break; fi
    [ $((SECONDS - t0)) -gt 170 ] && break
done
kill -KILL "$QP" 2>/dev/null; wait "$QP" 2>/dev/null
chk  "$L" "start fired while the title was held off the window" '\[start\] BOB_START=quick at front-end tick'
chk  "$L" "BOB_SIDE=lw -> the mission's Luftwaffe side"         '\[boot\] QM: idx=0 .*plside=1'
chk  "$L" "quick mission seeded + flight screen launched"       '\[start\] quick: mission 0 plside=1 gameside=lw'
chk  "$L" "Launch3d reached 3D"                                 'InThe3D=1'
cnt  "$L" "only one full-screen page entered (the held title)"  '\[fullpane\] ENTER' 1
nchk "$L" "no crash / fatal"                                    'FATAL\|=== CRASH'

echo "== negative controls"
L="$OUT/bad_start.log"
( cd "$GD" && timeout -k 5 -s KILL 120 env $E BOB_START=bogus "$BOB" ) >"$L" 2>&1; rc=$?
if [ "$rc" = 3 ]; then say "BOB_START=bogus exits 3" "yes"; else say "BOB_START=bogus exits 3" "NO (exit $rc) -- FAIL"; fail=1; fi
chk  "$L" "and says why"                                        "\[start\] FAILED: BOB_START='bogus'"
L="$OUT/bad_load.log"
( cd "$GD" && timeout -k 5 -s KILL 120 env $E BOB_START=load BOB_SAVE_NAME="nosuch.BSR" "$BOB" ) >"$L" 2>&1; rc=$?
if [ "$rc" = 3 ]; then say "BOB_START=load of a missing save exits 3" "yes"; else say "BOB_START=load of a missing save exits 3" "NO (exit $rc) -- FAIL"; fail=1; fi
nchk "$L" "and never enters the map"                            '\[map\] LaunchMap done'

bob_kill_new
echo "----------------------------------------"
if [ "$fail" -eq 0 ]; then echo "PASS: plain-start hooks (logs in $OUT)"; exit 0; fi
echo "FAIL: see $OUT/*.log"; exit 1

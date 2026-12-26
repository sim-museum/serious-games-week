#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -u
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT="${1:?usage: plain_screens_guard.sh OUTDIR}"; mkdir -p "$OUT"; OUT="$(cd "$OUT" && pwd)"
if [ -z "${PSG_IN_CAGE:-}" ]; then
    RT="$OUT/rt"; rm -rf "$RT"; mkdir -p "$RT"; chmod 700 "$RT"; rm -f "$OUT/rc"
    env -u WAYLAND_DISPLAY -u DISPLAY XDG_RUNTIME_DIR="$RT" PSG_IN_CAGE=1 BOB_GATES_IN_CAGE=1 \
        gamescope --backend headless -W 1920 -H 1080 -- bash -c 'bash "$0" "$1"; echo $? > "$1/rc"' "$0" "$OUT" \
        2> >(grep -avE '^\[gamescope\]|xkbcomp|^> Warning|^>  ' >&2)
    rc=$(cat "$OUT/rc" 2>/dev/null); rm -rf "$RT"
    exit "${rc:-99}"
fi

if [ -z "${BOB:-}" ]; then BOB="$ROOT/build-ps/bob"; [ -x "$BOB" ] || BOB="$ROOT/build64/bob"; fi
[ -f "$BOB" ] || { echo "no engine at $BOB" >&2; exit 2; }
[ -n "${SCR:-}" ] && [ -f "$SCR" ] || { echo "SCR must name the bob_screens binary (or sgw.exe with WIN=1)" >&2; exit 2; }
. "$ROOT/tools/bob_use_scratch.sh"
export BOB_PLAYER_DIR="$OUT/player"; rm -rf "$BOB_PLAYER_DIR"; mkdir -p "$BOB_PLAYER_DIR"
SOCKDIR="$OUT/sock"; rm -rf "$SOCKDIR"; mkdir -p "$SOCKDIR"; chmod 700 "$SOCKDIR"
SHOTS="$OUT/shots"; mkdir -p "$SHOTS"
export BOB_RUN_INIT=1 BOB_FRONTEND=1 BOB_OLE_DRAW=1 BOB_NOSOUND=1 BOB_JOY=none BOB_HEADTRACK=0 SGW_OFF=1
WIN="${WIN:-0}"
echo "engine: $BOB  md5=$(md5sum "$BOB" | cut -d' ' -f1)   screens: $SCR   windows=$WIN   display=$DISPLAY"
fail=0
say() { printf '  %-66s %s\n' "$1" "$2"; }
want() { [ -z "${ARMS:-}" ] && return 0; case " $ARMS " in *" $1 "*) return 0;; esac; return 1; }
cnt() { grep -ac -- "$2" "$1"; }
zero() { local n; n=$(cnt "$1" "$3"); if [ "$n" = 0 ]; then say "$2" "yes"; else say "$2" "NO ($n) -- FAIL"; fail=1; fi; }
some() { local n; n=$(cnt "$1" "$3"); if [ "$n" -gt 0 ]; then say "$2" "yes ($n)"; else say "$2" "NO -- FAIL"; fail=1; fi; }
code() { if [ "$1" = "$2" ]; then say "$3" "yes (exit $1)"; else say "$3" "NO (exit $1, want $2) -- FAIL"; fail=1; fi; }
mapped() { xwininfo -root -tree 2>/dev/null | grep -a "Combat Flight Sim\|Battle of Britain" | head -3; }

winpath() { printf 'Z:%s' "$1" | tr / '\\'; }
sockpath() { if [ "$WIN" = 1 ]; then winpath "$SOCKDIR/$1.sock"; else echo "$SOCKDIR/$1.sock"; fi; }
if [ "$WIN" = 1 ]; then
    export WINEPREFIX="${WINEPREFIX:?WIN=1 needs WINEPREFIX}" WINEDEBUG=-all WINEDLLOVERRIDES="mscoree,mshtml="
    export BOB_DRIVE_C="$(winpath "$BOB_DRIVE_C")" BOB_PLAYER_DIR="$(winpath "$BOB_PLAYER_DIR")" BOB_RC_DIR="$(winpath "$ROOT/SRC")"
fi
LPID=""
lis() {
    local arm="$1"; shift; rm -f "$SOCKDIR/$arm.sock"
    if [ "$WIN" = 1 ]; then
        wine "$SCR" bob-screens --sock "$(sockpath "$arm")" --once --auto ok:300 "$@" >"$OUT/$arm.screens.log" 2>&1 &
    else
        "$SCR" --sock "$SOCKDIR/$arm.sock" --once --auto ok:300 "$@" >"$OUT/$arm.screens.log" 2>&1 &
    fi
    LPID=$!
    local t=0; while [ ! -e "$SOCKDIR/$arm.sock" ] && [ $t -lt 300 ]; do sleep 0.1; t=$((t+1)); done
    [ -e "$SOCKDIR/$arm.sock" ] || { say "$arm: the screens program listens" "NO -- FAIL"; fail=1; }
}
unlis() { [ -n "$LPID" ] && { kill "$LPID" 2>/dev/null; wait "$LPID" 2>/dev/null; }; LPID=""; }
EPID=""
startbob() {
    local l="$1"; shift
    if [ "$WIN" = 1 ]; then
        ( cd "$GD" && exec env BOB_SCREENS_DUMP="$(winpath "$l.requests")" "$@" wine "$BOB" ) >"$l" 2>&1 &
    else
        ( cd "$GD" && exec env BOB_SCREENS_DUMP="$l.requests" "$@" "$BOB" ) >"$l" 2>&1 &
    fi
    EPID=$!
}
waitbob() {
    local cap="$1" t0=$SECONDS
    while kill -0 "$EPID" 2>/dev/null && [ $((SECONDS - t0)) -lt "$cap" ]; do sleep 1; done
    if kill -0 "$EPID" 2>/dev/null; then kill -TERM "$EPID" 2>/dev/null; sleep 3; kill -KILL "$EPID" 2>/dev/null; wait "$EPID" 2>/dev/null; rc=124
    else wait "$EPID"; rc=$?; fi
    [ "$WIN" = 1 ] && { wineserver -k 2>/dev/null; sleep 1; }
    EPID=""
}
shot() { python3 "$ROOT/tools/plain_screens_xgrab.py" "$SHOTS/$1.png" "${2:-}" >>"$OUT/shots.log" 2>&1 || echo "$1: no window to grab (none mapped)" >>"$OUT/shots.log"; echo "== $1" >>"$OUT/windows.log"; mapped >>"$OUT/windows.log"; }
common() {
    zero "$1" "$2: no game screen drawn (ORIGINAL_SCREEN_SHOWN)" 'ORIGINAL_SCREEN_SHOWN'
    zero "$1" "$2: no fallback to the game's own screen" "the game shows its own\|the game's own box\|BOB_SCREENS_GONE"
}
SOCKENV() { echo "BOB_SCREENS_REQUIRED=1 BOB_SCREENS_SOCK=$(sockpath "$1")"; }

if want quick; then
echo "== quick: quick mission -> flight -> plain debrief -> OK -> exit 0"
L="$OUT/quick.log"; lis quick
startbob "$L" $(SOCKENV quick) BOB_START=quick BOB_QM_INDEX=0 BOB_SIDE=raf BOB_AUTOQUIT=debrief
sleep 25; shot quick_25s
waitbob 300; unlis
code "$rc" 0 "quick: the game ends normally"
common "$L" quick
some "$L" "quick: the plain debrief opened" '\[screens\] open debrief'
fi

for k in 0 1 2 3; do
want "title$k" || continue
echo "== title$k: the front end from the title page, the plain page question's item $k first, then the first items"
L="$OUT/title$k.log"; lis "title$k" --action "msgbox=b$k,b0"
startbob "$L" $(SOCKENV "title$k")
sleep 20; shot "title${k}_20s"
waitbob 75; unlis
common "$L" "title$k"
some "$L" "title$k: pages asked as the plain page question (PLAIN_PAGE_GENERIC)" 'PLAIN_PAGE_GENERIC'
grep -a 'PLAIN_PAGE_GENERIC\|ORIGINAL_SCREEN_BLOCKED\|ORIGINAL_MAP_TOOL\|\[screens\] plain page' "$L" | sed 's/^/      /' | head -20
done

if want pilot; then
echo "== pilot: RAF pilot campaign, orders, map, the map's quit box"
L="$OUT/pilot.log"; lis pilot --action "msgbox=b2"
rm -f "$OUT/msgbox.go"
startbob "$L" $(SOCKENV pilot) BOB_START=campaign BOB_SIDE=raf BOB_ROLE=pilot BOB_CAMP_PHASE=0 BOB_SCREENS_MSGBOX_TEST="$OUT/msgbox.go"
sleep 45; shot pilot_45s; : > "$OUT/msgbox.go"; sleep 10; shot pilot_55s
waitbob 100; unlis
common "$L" pilot
some "$L" "pilot: the map's quit box asked as a plain screen" '\[screens\] msgbox: sent'
fi

if want lwcomm; then
echo "== lwcomm: Luftwaffe commander campaign, directives, results, map"
L="$OUT/lwcomm.log"; lis lwcomm
startbob "$L" $(SOCKENV lwcomm) BOB_START=campaign BOB_SIDE=lw BOB_ROLE=commander BOB_CAMP_PHASE=0 BOB_MAP_TIMER=8
sleep 40; shot lwcomm_40s
waitbob 100; unlis
common "$L" lwcomm
some "$L" "lwcomm: plain screens opened" '\[screens\] open '
fi

if want late; then
echo "== late: the screens program starts 4 s after the engine (the start-up race)"
L="$OUT/late.log"; rm -f "$SOCKDIR/late.sock"
startbob "$L" $(SOCKENV late) BOB_START=quick BOB_QM_INDEX=0 BOB_SIDE=raf BOB_AUTOQUIT=debrief
sleep 4; lis late
waitbob 300; unlis
code "$rc" 0 "late: the game ends normally"
common "$L" late
some "$L" "late: the engine waited for the screens" 'not there yet'
some "$L" "late: then connected" '\[screens\] hello ok'
fi

if want none; then
echo "== none: plain screens required, no screens program named"
L="$OUT/none.log"
startbob "$L" BOB_SCREENS_REQUIRED=1 BOB_START=quick BOB_QM_INDEX=0 BOB_SIDE=raf
waitbob 60
code "$rc" 76 "none: the game ends at once with the no-screens code"
some "$L" "none: one plain message" 'BOB_SCREENS_GONE'
zero "$L" "none: nothing of the game's own drawn" 'ORIGINAL_SCREEN_SHOWN'
fi

if want gone; then
echo "== gone: the socket names nothing; waited for 4 s"
L="$OUT/gone.log"
startbob "$L" BOB_SCREENS_REQUIRED=1 BOB_SCREENS_SOCK="$(sockpath nothing)" BOB_SCREENS_WAIT_S=4 BOB_START=quick BOB_QM_INDEX=0 BOB_SIDE=raf
waitbob 90
code "$rc" 76 "gone: the game ends with the no-screens code"
some "$L" "gone: it tried again first" 'not there yet'
some "$L" "gone: one plain message" 'BOB_SCREENS_GONE'
zero "$L" "gone: nothing of the game's own drawn" 'ORIGINAL_SCREEN_SHOWN'
fi

if want killed; then
echo "== killed: the screens program stops while the game runs"
L="$OUT/killed.log"; lis killed
startbob "$L" $(SOCKENV killed) BOB_START=campaign BOB_SIDE=raf BOB_ROLE=pilot BOB_CAMP_PHASE=0
t=0; while ! grep -aq '\[screens\] hello ok' "$L" && [ $t -lt 120 ]; do sleep 1; t=$((t+1)); done
sleep 5; unlis
waitbob 30
code "$rc" 76 "killed: the game ends with the no-screens code"
some "$L" "killed: one plain message" 'BOB_SCREENS_GONE'
zero "$L" "killed: nothing of the game's own drawn" 'ORIGINAL_SCREEN_SHOWN'
fi

if want diag; then
echo "== diag (not asserted): title0 with the guard off: what the guard keeps off the window"
L="$OUT/diag.log"; lis diag --action "msgbox=b0"
startbob "$L" $(SOCKENV diag) BOB_PLAIN_GUARD_OFF=1
sleep 20; shot diag_guard_off_20s
waitbob 75; unlis
grep -a 'ORIGINAL_SCREEN_SHOWN' "$L" | sed 's/^/      /' | head -20
fi

mapgrep='ORIGINAL_SCREEN_BLOCKED map dialog.*\(WayPoint\|RouteTop\|RouteMain\|AircraftUnit\|AcUnitRAF\|SelectTarget\|Thumbnail\)'
maptools_arm() {
    local arm="$1" side="$2"
    echo "== $arm: $side commander campaign, the map tools (Route, waypoint, unit pick, target pick, map overview) on the plain screens"
    L="$OUT/$arm.log"
    lis "$arm" --live-ms 2500 \
        --event 'route#1={"kind":"action","key":"applyalt","id":1001}' \
        --event 'route#1={"kind":"action","key":"wpinsert","id":1001}' \
        --event 'route#1={"kind":"open","id":1001}' \
        --event 'waypoint#1={"kind":"set","key":"alt","value":2}' \
        --event 'waypoint#1={"kind":"button","key":"next"}' \
        --event 'task#1={"kind":"button","key":"units"}' \
        --event 'taskunits#1={"kind":"action","key":"pick","id":1}' \
        --event 'unitpick#1={"kind":"open","id":1}' \
        --event 'taskunits#2={"kind":"action","key":"picktarget","id":1}' \
        --event 'targetpick#1={"kind":"open","id":1}' \
        --event 'thumbnail#1={"kind":"point","x":40,"y":40}'
    startbob "$L" $(SOCKENV "$arm") BOB_START=campaign BOB_SIDE="$side" BOB_ROLE=commander BOB_CAMP_PHASE=0 BOB_SCREENS_MAPTOOLS_TEST=1 ${MAPTOOLS_ENV:-}
    local t=0; while ! grep -aq 'maptools test: step 5' "$L" && [ $t -lt 200 ] && kill -0 "$EPID" 2>/dev/null; do sleep 1; t=$((t+1)); done
    sleep 3; shot "${arm}_overview"
    sleep 5
    waitbob 3; unlis
    common "$L" "$arm"
    zero "$L" "$arm: no map tool drawn as the game's own (ORIGINAL_MAP_TOOL)" 'ORIGINAL_MAP_TOOL'
    zero "$L" "$arm: no map tool kept off the window without its plain screen" "$mapgrep"
    some "$L" "$arm: the plain Route opened" '\[screens\] open route'
    some "$L" "$arm: Route row action: Apply altitude (the page's own button)" 'route: action applyalt'
    some "$L" "$arm: the plain waypoint form opened" '\[screens\] open waypoint'
    some "$L" "$arm: waypoint altitude set (the combo's own TextChanged)" 'waypoint: set alt'
    some "$L" "$arm: waypoint Next (the window's own button)" 'waypoint: next'
    some "$L" "$arm: the plain unit pick opened" '\[screens\] open unitpick'
    some "$L" "$arm: a unit picked (the list's double click)" 'unitpick: open ->'
    some "$L" "$arm: the plain target pick opened" '\[screens\] open targetpick'
    some "$L" "$arm: the plain map overview opened" '\[screens\] open thumbnail'
    some "$L" "$arm: a point on the overview moved the map" 'thumbnail: point ->'
    grep -a 'route: action\|waypoint: \(set\|next\|insert\)\|unitpick: open\|targetpick: \(sent\|open\)\|thumbnail: \(the map picture\|point\)' "$L" | sed 's/^/      /' | head -14
}
want maptools && maptools_arm maptools lw
want maptoolsraf && maptools_arm maptoolsraf raf

if want pages; then
echo "== pages: the front end's settings pages as the plain page form"
L="$OUT/pages.log"
lis pages --live-ms 1500 --action "msgbox=${PAGES_TITLE_ITEMS:-b5,b3,b1,b6}" ${PAGES_EVENTS:-}
startbob "$L" $(SOCKENV pages)
sleep 30; shot pages_30s
waitbob 110; unlis
common "$L" pages
some "$L" "pages: pages asked as the plain page form (PLAIN_PAGE_FORM)" 'PLAIN_PAGE_FORM'
some "$L" "pages: a setting changed on a page form" 'pageform .*: set '
grep -a 'PLAIN_PAGE_FORM\|PLAIN_PAGE_GENERIC\|pageform .*: \(set\|item\)' "$L" | sed 's/^/      /' | head -24
fi

echo "RESULT: $([ $fail = 0 ] && echo PASS || echo FAIL)"
exit $fail

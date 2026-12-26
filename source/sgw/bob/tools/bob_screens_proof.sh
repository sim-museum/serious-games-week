#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
. "$(dirname "${BASH_SOURCE[0]}")/bob_screen_guard.sh"
set -u
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
if [ -z "${BOB:-}" ]; then BOB="$ROOT/build64/bob"; [ -x "$BOB" ] || BOB="$ROOT/build/bob"; fi
[ -x "$BOB" ] || { echo "no binary at $BOB" >&2; exit 2; }
OUT="${1:-$HOME/bob-gates/bob_screens_proof}"; mkdir -p "$OUT"; OUT="$(cd "$OUT" && pwd)"
export SGW_OFF=1
export BOB_ORIGINAL_SCREENS=1
. "$ROOT/tools/bob_safe_kill.sh"
bob_snapshot_pids
. "$ROOT/tools/bob_use_scratch.sh"
PLAYER="$OUT/player"; rm -rf "$PLAYER"; mkdir -p "$PLAYER"
export BOB_PLAYER_DIR="$PLAYER"
SOCKDIR="$(mktemp -d "${TMPDIR:-/tmp}/bobscr.XXXXXX")"
echo "binary: $BOB  md5=$(md5sum "$BOB" | cut -d' ' -f1)"
E="BOB_RUN_INIT=1 BOB_FRONTEND=1 BOB_OLE_DRAW=1 SDL_VIDEODRIVER=dummy BOB_NOSOUND=1"

want() { [ -z "${ARMS:-}" ] && return 0; case " $ARMS " in *" $1 "*) return 0;; esac; return 1; }
fail=0
say() { printf '  %-62s %s\n' "$1" "$2"; }
chk()  { if grep -aq -- "$3" "$1"; then say "$2" "yes"; else say "$2" "NO -- FAIL"; fail=1; fi; }
nchk() { if grep -aq -- "$3" "$1"; then say "$2" "NO -- FAIL"; fail=1; else say "$2" "yes"; fi; }
cnt()  { local n; n=$(grep -ac -- "$3" "$1"); if [ "$n" = "$4" ]; then say "$2" "yes ($n)"; else say "$2" "NO ($n, want $4) -- FAIL"; fail=1; fi; }

LPID=""; LOG=""; SOCK=""
lis() {
    local arm="$1" mode="$2"; SOCK="$SOCKDIR/$arm.sock"; LLOG="$OUT/$arm.listener.log"; rm -f "$SOCK"
    if [ -n "${BOB_SCREENS_BIN:-}" ] && [ -x "${BOB_SCREENS_BIN}" ] && { [ "$mode" = ok ] || [ "$mode" = cancel ] || [ "$mode" = silent ]; }; then
        local x=() kv
        [ -n "${LFOR:-}" ] && x+=(--for "$LFOR")
        [ -n "${LACTION:-}" ] && x+=(--action "$LACTION")
        [ -n "${LDONT:-}" ] && x+=(--dontshow "$LDONT")
        [ -n "${LDELAY:-}" ] && [ "$mode" = ok ] && mode="ok:$LDELAY"
        if [ -n "${LSETS:-}" ]; then for kv in ${LSETS//,/ }; do x+=(--set "$kv"); done; fi
        if [ -n "${LEVENTS:-}" ]; then local IFS=';' ev; for ev in $LEVENTS; do x+=(--event "$ev"); done; fi
        [ -n "${LLIVE:-}" ] && x+=(--live-ms "$LLIVE")
        "$BOB_SCREENS_BIN" --sock "$SOCK" --once --auto "$mode" "${x[@]}" >"$LLOG" 2>&1 &
    else
        STUB_FOR="${LFOR:-}" STUB_ACTION="${LACTION:-}" STUB_SETS="${LSETS:-}" STUB_DONTSHOW="${LDONT:-}" STUB_DELAY="${LDELAY:-}" STUB_EVENTS="${LEVENTS:-}" STUB_LIVE_MS="${LLIVE:-}" \
            python3 "$ROOT/tools/bob_screens_stub.py" "$SOCK" "$LLOG" "$mode" >/dev/null 2>&1 &
    fi
    LPID=$!
    local t=0; while [ ! -S "$SOCK" ] && [ $t -lt 100 ]; do sleep 0.1; t=$((t+1)); done
    [ -S "$SOCK" ] || { echo "listener did not start" >&2; fail=1; }
}
unlis() { kill "$LPID" 2>/dev/null; wait "$LPID" 2>/dev/null; LPID=""; LFOR=""; LACTION=""; LSETS=""; LDONT=""; LDELAY=""; LEVENTS=""; LLIVE=""; }
lno() { local n; n=$(grep -an -m1 -- "$2" "$1" | cut -d: -f1); echo "${n:-0}"; }
before() { local a b; a=$(lno "$1" "$3"); b=$(lno "$1" "$4"); if [ "$a" -gt 0 ] && { [ "$b" -eq 0 ] || [ "$a" -lt "$b" ]; }; then say "$2" "yes (line $a before $b)"; else say "$2" "NO (line $a, then $b) -- FAIL"; fail=1; fi; }
runbob() {
    local l="$1" cap="$2"; shift 2
    ( cd "$GD" && timeout -k 5 -s KILL "$cap" env $E "$@" "$BOB" ) >"$l" 2>&1; rc=$?
    echo "  exit=$rc"
}
untilbob() {
    local l="$1" cap="$2" pat="$3"; shift 3
    ( cd "$GD" && exec timeout -k 5 -s KILL "$cap" env $E "$@" "$BOB" ) >"$l" 2>&1 &
    local p=$! t0=$SECONDS
    while kill -0 "$p" 2>/dev/null; do
        sleep 1
        if grep -aq -- "$pat" "$l"; then sleep 3; break; fi
        [ $((SECONDS - t0)) -gt "$cap" ] && break
    done
    ALIVE=0; kill -0 "$p" 2>/dev/null && ALIVE=1
    kill -KILL "$p" 2>/dev/null; wait "$p" 2>/dev/null
}
PILOT="BOB_START=campaign BOB_SIDE=raf BOB_ROLE=pilot BOB_CAMP_PHASE=0"
QUICK="BOB_START=quick BOB_QM_INDEX=0 BOB_SIDE=raf"
LWC="BOB_START=campaign BOB_SIDE=lw BOB_ROLE=commander BOB_CAMP_PHASE=0 BOB_MAP_TIMER=8"
RAFC="BOB_START=campaign BOB_SIDE=raf BOB_ROLE=commander BOB_CAMP_PHASE=0 BOB_MAP_TIMER=8"

if want debrief; then
echo "== debrief: quick mission -> debrief message -> reply OK -> BoB exits 0"
L="$OUT/debrief.log"; lis debrief ok
runbob "$L" 240 $QUICK BOB_AUTOQUIT=debrief BOB_SCREENS_SOCK="$SOCK"
unlis
if [ "$rc" = 0 ]; then say "BoB exits with status 0 after the reply" yes; else say "BoB exits with status 0 after the reply" "NO (exit $rc) -- FAIL"; fail=1; fi
chk  "$L" "client connected and said hello"                  '\[screens\] connected to .*; hello sent'
chk  "$L" "the screens' hello accepted"                        '\[screens\] hello ok (version 1)'
chk  "$L" "debrief screen opened (from the quick-mission page)" '\[screens\] open debrief id=1'
chk  "$L" "reply read"                                         '\[screens\] reply debrief id=1 action=ok'
chk  "$L" "the reply exits the game normally"                  '\[screens\] debrief: ok -> the game exits normally'
chk  "$LLOG" "listener got the hello (version 1, from bob)"    'recv {"hello":{"from":"bob","version":1'
chk  "$LLOG" "listener got a debrief with real fields"         'open debrief id=1'
chk  "$LLOG" "debrief data has the enemy and the losses"       '"enemy":{"count":".*"lost":{"aircraft"'
nchk "$L" "no crash / fatal"                                   'FATAL\|=== CRASH'
fi
if want orders; then
echo "== orders: Pilot campaign start -> Today's orders -> reply -> map"
L="$OUT/orders.log"; lis orders ok
runbob "$L" 240 $PILOT BOB_SHOT=300 BOB_SHOT_PATH="$OUT/orders.ppm" BOB_SCREENS_SOCK="$SOCK"
unlis
chk  "$L" "orders built from today's packages"                 '\[screens\] orders: [0-9]* raid(s) for the RAF'
chk  "$L" "orders opened after the map was launched (paused)"  '\[map\] LaunchMap done -> strategic map active (firsttime=1, paused)'
chk  "$L" "orders screen opened"                               '\[screens\] open orders id=1'
chk  "$L" "reply read"                                         '\[screens\] reply orders id=1 action=continue'
chk  "$L" "the reply continues to the map"                     '\[screens\] orders: continue -> the map'
chk  "$L" "the map is what runs after it"                      '\[shot\] map paint 300'
chk  "$LLOG" "listener got the orders with the pilot and phase" '"screen":"orders".*"phase":"Convoys"'
nchk "$L" "no crash / fatal"                                   'FATAL\|=== CRASH'
fi
if want endday; then
echo "== endday: a campaign day loop -> end-of-day review message -> reply -> next day"
L="$OUT/endday.log"; lis endday ok
untilbob "$L" 420 'enddayreview: continue' \
    BOB_BOTH_AUTO=1 BOB_HIST_CAMPAIGN=1 BOB_TRACE_HISTCAMP=1 BOB_DAYLOOP=1 BOB_DAYADV=1 BOB_CAMP_STOP=12-Aug BOB_MODAL_AUTO=400 BOB_SIDE=raf \
    BOB_AUTOCLICK="1,1,#1000:0,1,1" BOB_MAP_ACCEPTDIR=40 BOB_MAP_TIMER=8 BOB_SCREENS_SOCK="$SOCK"
unlis
chk  "$L" "end-of-day review opened"                           '\[screens\] open enddayreview id=1'
chk  "$L" "reply read"                                         '\[screens\] reply enddayreview id=1 action=continue'
chk  "$L" "the reply runs ReturnToMapAfterReview"              '\[screens\] enddayreview: continue -> ReturnToMapAfterReview'
nchk "$L" "the day-loop scaffold did not also drive the page"  '\[dayadv\] enddayreview launched'
chk  "$LLOG" "listener got messages with date, title, body"    '"messages":\[{"date":".*","title":".*","body":"'
nchk "$L" "no crash / fatal"                                   'FATAL\|=== CRASH'
fi
if want nolistener; then
echo "== nolistener: BOB_SCREENS_SOCK points at nothing -> BoB's own screens, as today"
L="$OUT/nolistener.log"
runbob "$L" 240 $PILOT BOB_SHOT=60 BOB_SHOT_PATH="$OUT/nolistener.ppm" BOB_SCREENS_SOCK="$SOCKDIR/nothing.sock"
if [ "$rc" = 0 ]; then say "BoB runs to its capture and exits 0" yes; else say "BoB runs to its capture and exits 0" "NO (exit $rc) -- FAIL"; fail=1; fi
chk  "$L" "BoB says it cannot connect"                         '\[screens\] off: cannot connect to .*nothing.sock'
nchk "$L" "no screen was opened"                               '\[screens\] open '
chk  "$L" "the map is shown as today"                          '\[shot\] map paint 60'
fi
if want debrief-nolistener; then
echo "== debrief-nolistener: the quick debrief is BoB's own picture page, and BoB stays in it"
L="$OUT/debrief_nolistener.log"
untilbob "$L" 240 '\[startfly\] flight close' $QUICK BOB_AUTOQUIT=debrief BOB_SCREENS_SOCK="$SOCKDIR/nothing.sock"
chk  "$L" "BoB says it cannot connect"                         '\[screens\] off: cannot connect'
chk  "$L" "the flight ended and the game went to its debrief"  '\[startfly\] flight close'
nchk "$L" "no screen was opened"                               '\[screens\] open '
if [ "$ALIVE" = 1 ]; then say "BoB is still running in its own debrief 3 s later" yes; else say "BoB is still running in its own debrief 3 s later" "NO -- FAIL"; fail=1; fi
fi
if want cancel; then
echo "== cancel: the listener cancels -> BoB keeps its own debrief"
L="$OUT/cancel.log"; lis cancel cancel
untilbob "$L" 240 'fallback debrief' $QUICK BOB_AUTOQUIT=debrief BOB_SCREENS_SOCK="$SOCK"
unlis
chk  "$L" "debrief opened"                                     '\[screens\] open debrief id=1'
chk  "$L" "cancel read"                                        '\[screens\] cancel debrief id=1'
chk  "$L" "fallback to the game's own screen"                  '\[screens\] fallback debrief id=1: the player asked for it'
nchk "$L" "the game did not exit"                              '\[screens\] debrief: ok'
if [ "$ALIVE" = 1 ]; then say "BoB is still running in its own debrief" yes; else say "BoB is still running in its own debrief" "NO -- FAIL"; fail=1; fi
fi
if want timeout; then
echo "== timeout: the listener never answers; BOB_SCREENS_TIMEOUT=2"
L="$OUT/timeout.log"; lis timeout silent
runbob "$L" 240 $PILOT BOB_SHOT=2500 BOB_SHOT_PATH="$OUT/timeout.ppm" BOB_SCREENS_TIMEOUT=2 BOB_SCREENS_SOCK="$SOCK"
unlis
chk  "$L" "orders opened"                                      '\[screens\] open orders id=1'
chk  "$L" "BoB gave up after 2 s"                              '\[screens\] timeout orders id=1 after 2 s'
chk  "$L" "and fell back"                                      '\[screens\] fallback orders id=1: timeout'
chk  "$LLOG" "listener got the close with reason timeout"      '"reason":"timeout"\|close id=1 reason=timeout'
chk  "$L" "the map carries on"                                 '\[shot\] map paint 2500'
fi
if want badhello; then
echo "== badhello: the screens answer with something that is not a hello"
L="$OUT/badhello.log"; lis badhello badhello
runbob "$L" 240 $PILOT BOB_SHOT=60 BOB_SHOT_PATH="$OUT/badhello.ppm" BOB_SCREENS_SOCK="$SOCK"
unlis
chk  "$L" "BoB gives up on the screens"                        '\[screens\] off: the first line from the screens is not a valid hello'
nchk "$L" "no screen line was sent"                            '\[screens\] open orders id=1$'
chk  "$L" "the map is shown"                                   '\[shot\] map paint 60'
fi
if want error; then
echo "== error: the screens answer a screen with a bad_data error"
L="$OUT/error.log"; lis error error
runbob "$L" 240 $PILOT BOB_SHOT=300 BOB_SHOT_PATH="$OUT/error.ppm" BOB_SCREENS_SOCK="$SOCK"
unlis
chk  "$L" "error read"                                         '\[screens\] error orders id=1 code=bad_data'
chk  "$L" "fallback"                                           '\[screens\] fallback orders id=1: error from the screens'
chk  "$L" "the map is shown"                                   '\[shot\] map paint 300'
fi
if want default-off; then
echo "== default-off: no BOB_SCREENS_SOCK"
L="$OUT/defaultoff.log"
runbob "$L" 240 $PILOT BOB_SHOT=60 BOB_SHOT_PATH="$OUT/defaultoff.ppm"
nchk "$L" "no [screens] line at all"                           '\[screens\]'
chk  "$L" "the map is shown as before"                         '\[shot\] map paint 60'
fi

if want orders-first; then
echo "== orders-first: the orders open before the map's first paint (slice 1 showed the map for about a second first)"
L="$OUT/orders_first.log"; LDELAY=1500; lis orders_first ok
runbob "$L" 240 $PILOT BOB_SHOT=300 BOB_SHOT_PATH="$OUT/orders_first.ppm" BOB_SCREENS_SOCK="$SOCK"
unlis
chk  "$L" "the map's first paint was held for the plan"        'its first paint was held'
before "$L" "orders screen opened before the map's first paint" '\[screens\] open orders id=1' '\[screens\] first map paint'
before "$L" "the map stayed unpainted until the player answered (1.5 s later)" '\[screens\] reply orders id=1 action=continue' '\[screens\] first map paint'
chk  "$L" "the map is painted after it"                        '\[screens\] first map paint'
chk  "$L" "and the capture is reached"                         '\[shot\] map paint 300'
nchk "$L" "no crash / fatal"                                   'FATAL\|=== CRASH'
fi

dirarm() {
    local name="$1" envs="$2" scr="$3" sets="$4" applied="$5"
    echo "== $name: Commander $scr: reply accept with changed settings -> applied through the handlers, OK, results step"
    L="$OUT/$name.log"; LSETS="$sets"; lis "$name" ok
    untilbob "$L" 300 'results step done' $envs BOB_SCREENS_SOCK="$SOCK"
    unlis
    chk  "$L" "$scr screen opened"                              "\\[screens\\] open $scr id=1"
    chk  "$L" "reply read: accept"                              "\\[screens\\] reply $scr id=1 action=accept"
    chk  "$L" "the settings reached the dialog's handlers"      "$applied"
    chk  "$L" "the planner's results were shown as a screen"    '\[screens\] open planresults id=2'
    chk  "$L" "reply read: ok"                                  '\[screens\] reply planresults id=2 action=ok'
    chk  "$L" "the results dialog's own OK ran for the player"  '\[screens\] planresults: ok -> its OK of .*Result'
    before "$L" "and only after the screen was answered"        '\[screens\] reply planresults id=2' '\[screens\] results step done'
    chk  "$LLOG" "listener got the plan with columns and rows"  '"screen":"planresults".*"columns":\[".*"rows":\['
    chk  "$L" "the day's packages exist after it"               '\[screens\] results step done: [1-9][0-9]* package(s)'
    chk  "$LLOG" "listener got the form with sections and rows" '"sections":\[{"title":".*"rows":\[{"key":'
    chk  "$LLOG" "and it is the commander form"                 '"mode":"commander","editable":true'
    nchk "$L" "no crash / fatal"                                'FATAL\|=== CRASH'
}

if want lwdir; then
dirarm lwdir "$LWC" lwdirectives "quota_morning=3,ju87_period=1,airfields.second=1" 'lwdirectives: accept ([0-9]* settings, [1-9][0-9]* changed) -> morning=3 .* ju87usage=1 '
fi
if want rafdir; then
dirarm rafdir "$RAFC" rafdirectives "rest_avail=3,unit_size=1,auto_scramble=true" 'rafdirectives: accept ([0-9]* settings) -> .*rest_avail=3 .*unit=1 autoscramble=1 -> OnOK'
fi

backarm() {
    local name="$1" envs="$2" scr="$3" pat="$4"
    echo "== $name: Commander $scr: reply back -> the dialog's Cancel"
    L="$OUT/$name.log"; LACTION=back; lis "$name" ok
    untilbob "$L" 240 "$pat" $envs BOB_SCREENS_SOCK="$SOCK"
    unlis
    chk  "$L" "reply read: back"                                "\\[screens\\] reply $scr id=1 action=back"
    chk  "$L" "the dialog's Cancel ran"                         "\\[screens\\] $scr: back -> OnCancel"
    nchk "$L" "no settings were applied"                        "$scr: accept"
    nchk "$L" "no crash / fatal"                                'FATAL\|=== CRASH'
}
if want lwdir-back; then backarm lwdir-back "$LWC" lwdirectives 'lwdirectives: back -> OnCancel'; fi
if want rafdir-back; then backarm rafdir-back "$RAFC" rafdirectives 'rafdirectives: back -> OnCancel'; fi

fallarm() {
    local name="$1" envs="$2" scr="$3" mode="$4" extra="$5" pat="$6"
    echo "== $name: Commander $scr: $mode -> BoB's own directives dialog stays"
    L="$OUT/$name.log"; LFOR="$scr"; lis "$name" "$mode"
    untilbob "$L" 120 "$pat" $envs $extra BOB_SCREENS_SOCK="$SOCK"
    unlis
    chk  "$L" "$scr opened"                                     "\\[screens\\] open $scr id=1"
    chk  "$L" "fallback to the game's own dialog"               "$pat"
    nchk "$L" "nothing was applied"                             "$scr: accept\\|results step"
    if [ "$ALIVE" = 1 ]; then say "BoB is still running with its own dialog" yes; else say "BoB is still running with its own dialog" "NO -- FAIL"; fail=1; fi
    nchk "$L" "no crash / fatal"                                'FATAL\|=== CRASH'
}
if want dir-cancel; then fallarm dir-cancel "$LWC" lwdirectives cancel "" 'fallback lwdirectives id=1: the player asked for it'; fi
if want dir-timeout; then fallarm dir-timeout "$RAFC" rafdirectives silent "BOB_SCREENS_TIMEOUT=2" 'fallback rafdirectives id=1: timeout'; fi
if want dir-error; then fallarm dir-error "$RAFC" rafdirectives error "" 'fallback rafdirectives id=1: error from the screens'; fi

if want pilotdir; then
echo "== pilotdir: Pilot mode: the computer's plan arrives read only, the clock pauses, ok restores it"
L="$OUT/pilotdir.log"; lis pilotdir ok
untilbob "$L" 300 'directives (pilot): the clock is restored' $PILOT BOB_MAP_TIMER=8 BOB_SCREENS_SOCK="$SOCK"
unlis
chk  "$L" "the orders screen came first (period 1)"           '\[screens\] open orders id=1'
chk  "$L" "the first day's plan waited for the orders"          'directives (pilot): another screen is up'
chk  "$L" "and followed them"                                   'directives (pilot): the orders are answered; the plan follows'
before "$L" "the orders were answered before the plan was sent"  '\[screens\] reply orders id=1' '\[screens\] directives (pilot): read-only'
chk  "$L" "the pilot plan was sent read only, clock paused"    '\[screens\] directives (pilot): read-only RAF plan sent .*the clock is paused'
chk  "$L" "reply read: ok"                                     '\[screens\] reply rafdirectives id=[0-9]* action=ok'
chk  "$L" "the clock is restored on the reply"                 '\[screens\] directives (pilot): ok -> the map'
chk  "$L" "and restored to its earlier rate"                   'directives (pilot): the clock is restored (type='
chk  "$LLOG" "listener got mode pilot, not editable"           '"mode":"pilot","editable":false'
nchk "$LLOG" "and no row was changeable (no commander form)"   '"mode":"commander"'
nchk "$L" "no crash / fatal"                                   'FATAL\|=== CRASH'
fi

intarm() {
    local name="$1" action="$2" call="$3" dont="${4:-}" mode="${5:-ok}" xenv="${6:-}"
    echo "== $name: RAF intercept offered: reply $action -> $call"
    L="$OUT/$name.log"; LACTION="$action"; LDONT="$dont"; [ "$mode" != ok ] && LFOR=intercept; lis "$name" "$mode"
    untilbob "$L" 420 "$call" $RAFC BOB_MAP_TIMER=32 $xenv BOB_SCREENS_SOCK="$SOCK"
    unlis
    chk  "$L" "directives were answered first (commander)"      '\[screens\] reply rafdirectives id=1 action=accept'
    chk  "$L" "an intercept offer was sent"                     '\[screens\] open intercept id=[0-9]*'
    chk  "$L" "offer details logged"                            '\[screens\] intercept: offer 1 of [0-9]*, [0-9]* s left'
    chk  "$LLOG" "listener got raid, text and countdown"        '"screen":"intercept".*"text":".*"countdown":[0-9]'
    nchk "$L" "no crash / fatal"                                'FATAL\|=== CRASH'
}
if want intercept-ok; then
intarm intercept-ok ok 'intercept: ok dontshow=0 -> OnClickedOk'
chk  "$L" "reply read: ok"                                      '\[screens\] reply intercept id=[0-9]* action=ok'
fi
if want intercept-fly; then
intarm intercept-fly fly 'intercept: fly dontshow=0 -> OnClickedFly'
chk  "$L" "reply read: fly"                                     '\[screens\] reply intercept id=[0-9]* action=fly'
fi
if want intercept-task; then
intarm intercept-task task 'intercept: task dontshow=0 -> OnClickedTask'
chk  "$L" "reply read: task"                                    '\[screens\] reply intercept id=[0-9]* action=task'
fi
if want intercept-decline; then
intarm intercept-decline decline 'intercept: decline dontshow=1 -> OnClickedCancel' true
chk  "$L" "the dontshow flag reached the dialog's own tick"     'intercept: decline dontshow=1'
fi
if want intercept-cancel; then
intarm intercept-cancel "" 'fallback intercept id=[0-9]*: the player asked for it' "" cancel
fi
if want intercept-error; then
intarm intercept-error "" 'fallback intercept id=[0-9]*: error from the screens' "" error
fi
if want intercept-timeout; then
intarm intercept-timeout "" 'fallback intercept id=[0-9]*: timeout' "" silent BOB_SCREENS_TIMEOUT=3
chk  "$LLOG" "listener got the close with reason timeout"       '"reason":"timeout"\|close id=[0-9]* reason=timeout'
fi


if want plan-back; then
echo "== plan-back: RAF Commander: accept, then the results screen answers back -> the results dialog's Cancel, directives again"
L="$OUT/plan_back.log"; LACTION="planresults=back"; lis plan-back ok
untilbob "$L" 300 'open rafdirectives id=3' $RAFC BOB_SCREENS_SOCK="$SOCK"
unlis
chk  "$L" "directives accepted"                              '\[screens\] reply rafdirectives id=1 action=accept'
chk  "$L" "the results screen opened"                        '\[screens\] open planresults id=2'
chk  "$L" "reply read: back"                                 '\[screens\] reply planresults id=2 action=back'
chk  "$L" "the results dialog's Cancel ran"                  '\[screens\] planresults: back -> its Cancel of .*Result'
chk  "$L" "the step says it went back to the directives"     '\[screens\] results step: back to the directives'
nchk "$L" "no planner OK ran"                                '\[screens\] results step done'
chk  "$L" "the directives screen came again (id 3)"          '\[screens\] open rafdirectives id=3'
nchk "$L" "no crash / fatal"                                 'FATAL\|=== CRASH'
fi
if want plan-cancel; then
echo "== plan-cancel: the results screen falls back to the game's own results dialog, which stays"
L="$OUT/plan_cancel.log"; LFOR=planresults; lis plan-cancel cancel
untilbob "$L" 300 'fallback planresults id=2' $RAFC BOB_SCREENS_SOCK="$SOCK"
unlis
chk  "$L" "the results screen opened"                        '\[screens\] open planresults id=2'
chk  "$L" "fallback to the game's own results dialog"        '\[screens\] fallback planresults id=2: the player asked for it'
nchk "$L" "nothing was pressed for the player"               'planresults: ok\|planresults: back\|results step'
if [ "$ALIVE" = 1 ]; then say "BoB is still running with its own results dialog" yes; else say "BoB is still running with its own results dialog" "NO -- FAIL"; fail=1; fi
nchk "$L" "no crash / fatal"                                 'FATAL\|=== CRASH'
fi
if want lwsize; then
echo "== lwsize: the Luftwaffe raid size (airfields.size) set on the plain form reaches the dialog's size spinner"
L="$OUT/lwsize.log"; LSETS="airfields.size=4"; lis lwsize ok
untilbob "$L" 300 'results step done' $LWC BOB_SCREENS_SOCK="$SOCK"
unlis
chk  "$L" "exactly one setting changed: the raid size"       'lwdirectives: accept ([0-9]* settings, 1 changed) -> .* airfields .* size=[0-9]* -> OnOK'
nchk "$L" "no setting was refused as unknown"                'unknown setting airfields'
chk  "$L" "the results step followed"                        'results step done'
nchk "$L" "no crash / fatal"                                 'FATAL\|=== CRASH'
fi

briefarm() {
    local name="$1" action="$2" mode="$3" pat="$4"
    echo "== $name: the quick mission's briefing: $mode $action"
    L="$OUT/$name.log"; LACTION="$action"; LSETS="unit=0,seat=1"; [ "$mode" != ok ] && LFOR=briefing; lis "$name" "$mode"
    untilbob "$L" 120 "$pat" BOB_BOBFRAG=1 BOB_START=quick BOB_QM_INDEX=0 BOB_SIDE=raf BOB_SCREENS_SOCK="$SOCK"
    unlis
    chk  "$L" "briefing screen opened"                          '\[screens\] open briefing id=1'
    chk  "$L" "it lists the page's units"                       '\[screens\] briefing: [1-9][0-9]* unit(s), selected [0-9]*, seat [0-9]*'
    chk  "$LLOG" "listener got units with aircraft and slots"   '"units":\[{"unit":".*","aircraft":".*","duty":".*","callsign":".*","slots":\["'
    nchk "$L" "no crash / fatal"                                'FATAL\|=== CRASH'
}
if want brief-fly; then
briefarm brief-fly fly ok '\[screens\] briefing: fly unit='
chk  "$L" "reply read: fly"                                     '\[screens\] reply briefing id=1 action=fly'
chk  "$L" "the unit and seat went through the page's calls"     '\[screens\] briefing: fly unit=0 seat=[01] -> menu item 2; playersquadron=[0-9]'
fi
if want brief-back; then
briefarm brief-back back ok '\[screens\] briefing: back unit='
chk  "$L" "reply read: back"                                    '\[screens\] reply briefing id=1 action=back'
chk  "$L" "Back's menu item ran"                                '\[screens\] briefing: back unit=-1 seat=-1 -> menu item 0'
fi
if want brief-config; then
briefarm brief-config config ok '\[screens\] briefing: config unit='
chk  "$L" "reply read: config"                                  '\[screens\] reply briefing id=1 action=config'
chk  "$L" "Sim Config's menu item ran"                          '\[screens\] briefing: config unit=-1 seat=-1 -> menu item 1'
fi
if want brief-cancel; then
briefarm brief-cancel "" cancel '\[screens\] fallback briefing id=1: the player asked for it'
chk  "$L" "fallback to the game's own page"                     '\[screens\] fallback briefing id=1: the player asked for it'
nchk "$L" "nothing ran for the player"                          'briefing: fly\|briefing: back\|briefing: config'
if [ "$ALIVE" = 1 ]; then say "BoB is still running with its own briefing page" yes; else say "BoB is still running with its own briefing page" "NO -- FAIL"; fail=1; fi
fi
if want campdebrief; then
echo "== campdebrief: the campaign debrief is asked for; a headless run has no flown mission, so BoB says no report was filed"
L="$OUT/campdebrief.log"; lis campdebrief ok
untilbob "$L" 240 'campdebrief: ' $PILOT BOB_SCREENS_CD_TEST=1 BOB_MAP_TIMER=8 BOB_SCREENS_SOCK="$SOCK"
unlis
chk  "$L" "the request was made on the map"                     '\[screens\] campdebrief: test request'
chk  "$L" "no combat report, so no screen and no dialog"        '\[screens\] campdebrief: no combat report was filed for this flight'
nchk "$L" "no campdebrief screen was sent"                      '\[screens\] open campdebrief'
nchk "$L" "no crash / fatal"                                    'FATAL\|=== CRASH'
fi

MAPT="BOB_MAP_TIMER=8"
liveopen() {
    local name="$1" envs="$2" test="$3" mode="${4:-ok}"
    L="$OUT/$name.log"; lis "$name" "$mode"
    untilbob "$L" 240 "$PAT" $envs $MAPT BOB_SCREENS_MAP_TEST="$test" ${XENV:-} BOB_SCREENS_SOCK="$SOCK"
    unlis
}
scrchk() {
    nchk "$L" "no crash / fatal" 'FATAL\|=== CRASH'
}
if want sqlist; then
echo "== sqlist: RAF squadron list: the screen opens over BoB's own dialog, Close closes both"
LLIVE=1500; PAT='squadlist: closed by the player'; liveopen sqlist "$PILOT" squadlist
chk  "$L" "the toolbar button was pressed"                      '\[screens\] map test: pressing the toolbar button for squadlist'
chk  "$L" "the list was sent (live) with squadrons"             '\[screens\] squadlist: sent [1-9][0-9]* squadrons'
chk  "$LLOG" "the listener got a live squadlist request"        '"screen":"squadlist","live":true'
nchk "$LLOG" "and no timeout was asked"                         '"screen":"squadlist","live":true,"timeout"'
chk  "$L" "reply read: close"                                   '\[screens\] reply squadlist id=[0-9]* action=close'
chk  "$L" "the game's own dialog was closed by it"              '\[screens\] squadlist: closed by the player'
scrchk
fi
if want sqlist-filter; then
echo "== sqlist-filter: a filter event runs the dialog's own handler, an update follows at once"
LEVENTS='squadlist={"kind":"filter","key":"min_ac","value":3}'; LLIVE=1500; PAT='squadlist: closed by the player'; liveopen sqlist-filter "$PILOT" squadlist
chk  "$L" "the event was read"                                  '\[screens\] event squadlist id=[0-9]* {"kind":"filter","key":"min_ac","value":3}'
chk  "$L" "the dialog's own handler ran (MMC.sl_min_ac = 3)"    '\[screens\] squadlist: filter min_ac -> OnTextChanged value=3 .*min_ac=3 '
chk  "$L" "an update was sent"                                  '\[screens\] update squadlist id=[0-9]* ('
chk  "$LLOG" "the listener received the update"                 'recv {"id":[0-9]*,"update":'
chk  "$LLOG" "and it is the whole squadron table"               'recv {"id":[0-9]*,"update":{"side":"raf","title":"RAF squadrons"'
scrchk
fi
if want sqlist-row; then
echo "== sqlist-row: a row opens the dossier and the details; Close returns to the list"
LEVENTS='squadlist={"kind":"filter","key":"ac","value":2};squadlist={"kind":"filter","key":"group","value":5};squadlist={"kind":"filter","key":"category","value":0};squadlist={"kind":"open","id":0}'; LLIVE=1500
PAT='squadrondetails: closed by the player'; liveopen sqlist-row "$PILOT" squadlist
chk  "$L" "the row event ran the dialog's own row click"        '\[screens\] squadlist: open -> OnSelectRlistboxctrl1 row=[0-9]* squadron='
chk  "$L" "the list screen was closed with the reason dialog"   'close:\|squadlist: open'
chk  "$LLOG" "listener: close of the list, reason dialog"       '"close":true,"reason":"dialog"'
chk  "$L" "the details screen was sent"                         '\[screens\] squadrondetails: sent squadron='
chk  "$LLOG" "listener: a squadrondetails request"              '"screen":"squadrondetails","live":true'
chk  "$L" "Close on the details goes back to the RAF list"      '\[screens\] squadrondetails: closed by the player -> the RAF list'
cnt  "$L" "the list was sent again"                             '\[screens\] squadlist: sent' 2
scrchk
fi
if want sqdetails-edit; then
echo "== sqdetails-edit: readiness, group and move events run the dialog's own handlers"
LEVENTS='squadlist={"kind":"filter","key":"ac","value":2};squadlist={"kind":"filter","key":"group","value":5};squadlist={"kind":"filter","key":"category","value":0};squadlist={"kind":"open","id":0};squadrondetails={"kind":"set","key":"readiness","value":2};squadrondetails={"kind":"set","key":"group","value":1};squadrondetails={"kind":"set","key":"move","value":1}'; LLIVE=1200
PAT='squadrondetails: closed by the player'; liveopen sqdetails-edit "$PILOT" squadlist
chk  "$L" "readiness: the dialog's handler set the status"      '\[screens\] squadrondetails: readiness -> OnTextChangedRcomborequired index=2 totestatus=[0-9]*'
chk  "$L" "group: browsing group set"                           '\[screens\] squadrondetails: group -> OnTextChangedRcombogroup group=1'
chk  "$L" "move: the squadron got an airfield to move to"       '\[screens\] squadrondetails: move -> OnTextChangedRcomboairfield index=1 moveto=[1-9]'
chk  "$L" "an update followed the events"                       '\[screens\] update squadrondetails id=[0-9]* ('
scrchk
fi
if want sqlist-dialog; then
echo "== sqlist-dialog: the game's own dialog is closed (toolbar button again): BoB closes the screen, reason dialog"
LLIVE=30000; PAT='fallback squadlist id=[0-9]*: the game left that screen itself'; XENV="BOB_SCREENS_MAP_TEST_CLOSE=3"; liveopen sqlist-dialog "$PILOT" squadlist; XENV=""
chk  "$L" "the button was pressed again"                        '\[screens\] map test: pressing the toolbar button again'
chk  "$L" "BoB withdrew the screen"                             'fallback squadlist id=[0-9]*: the game left that screen itself'
chk  "$LLOG" "listener: close, reason dialog"                   '"close":true,"reason":"dialog"'
nchk "$L" "no reply or cancel was waited for"                   '\[screens\] reply squadlist'
scrchk
fi
fallarm2() {
    local name="$1" mode="$2"
    echo "== $name: the RAF squadron list screen: $mode -> BoB's own dialog stays"
    LFOR=squadlist; LLIVE=1500; PAT='fallback squadlist id=[0-9]*'; liveopen "$name" "$PILOT" squadlist "$mode"
    chk  "$L" "squadlist opened"                                  '\[screens\] open squadlist id='
    chk  "$L" "fallback: the game's own dialog stays"             'fallback squadlist id=[0-9]*'
    if [ "$ALIVE" = 1 ]; then say "BoB is still running with its own dialog" yes; else say "BoB is still running with its own dialog" "NO -- FAIL"; fail=1; fi
    scrchk
}
if want sqlist-cancel; then fallarm2 sqlist-cancel cancel; fi
if want sqlist-error; then fallarm2 sqlist-error error; fi
if want sqlist-nolistener; then
echo "== sqlist-nolistener: no listener: the toolbar button opens the game's own list as today"
L="$OUT/sqlist-nolistener.log"
untilbob "$L" 120 'map test: pressing the toolbar button for squadlist' $PILOT $MAPT BOB_SCREENS_MAP_TEST=squadlist BOB_SCREENS_SOCK="$SOCKDIR/nobody.sock"
chk  "$L" "BoB says why it does without the screens"            '\[screens\] .*\(connect\|given up\|no \)'
nchk "$L" "no squadlist request"                                '\[screens\] open squadlist'
if [ "$ALIVE" = 1 ]; then say "BoB is still running" yes; else say "BoB is still running" "NO -- FAIL"; fail=1; fi
scrchk
fi
if want bases; then
echo "== bases: RAF bases and resources: the screen opens with the four group tabs; Close closes both"
LLIVE=1500; PAT='bases: closed by the player'; liveopen bases "$PILOT" bases
chk  "$L" "the bases screen was sent (RAF)"                     '\[screens\] bases: sent (RAF)'
chk  "$L" "four group tabs, with airfield rows"                 '\[screens\] bases: sent (RAF) .*4 tabs (10 Group[^,]*, 11 Group[^,]*, 12 Group[^,]*, 13 Group[^,]*), [1-9][0-9]* rows'
chk  "$L" "reply read: close"                                   '\[screens\] reply bases id=[0-9]* action=close'
scrchk
fi
if want lwlist; then
echo "== lwlist: Luftwaffe Geschwader list: filter, a row to the (read only) details, back to the list"
LEVENTS='geschwaderlist={"kind":"filter","key":"min_ac","value":0};geschwaderlist={"kind":"open","id":0}'; LLIVE=1500
PAT='squadrondetails: closed by the player'; liveopen lwlist "$LWC" squadlist
L="$OUT/lwlist.log"
chk  "$L" "the Luftwaffe list was sent"                         '\[screens\] geschwaderlist: sent [1-9][0-9]* Gruppen'
chk  "$L" "the filter ran the dialog's own handler"             '\[screens\] geschwaderlist: filter min_ac -> OnTextChanged'
chk  "$L" "the row ran the dialog's own row click"              '\[screens\] geschwaderlist: open -> OnSelectRlistboxctrl1'
chk  "$LLOG" "the details are read only"                        '"editable":false'
chk  "$L" "Close goes back to the Luftwaffe list"               '\[screens\] squadrondetails: closed by the player -> the Luftwaffe list'
scrchk
fi
if want lwbases; then
echo "== lwbases: Luftwaffe resources: four Geschwader type tabs"
LLIVE=1500; PAT='bases: closed by the player'; liveopen lwbases "$LWC" bases
chk  "$L" "the resources screen was sent (Luftwaffe)"           '\[screens\] bases: sent (Luftwaffe)'
chk  "$L" "four Geschwader type tabs, with Geschwader rows"     '\[screens\] bases: sent (Luftwaffe) .*4 tabs (Jagd, Stuka, Zerstorer, Kampf), [1-9][0-9]* rows'
scrchk
fi

if [ -n "${ARMS:-}" ] && want debrief-real; then
echo "== debrief-real: an AI-flown quick mission (BOB_AI_PILOT) flies long enough to file a combat report; the debrief has real values"
L="$OUT/debrief_real.log"; lis debrief_real ok
runbob "$L" ${REAL_CAP:-900} $QUICK BOB_AI_PILOT=1 BOB_AUTOQUIT=${REAL_FLIGHT:-90}debrief BOB_SCREENS_SOCK="$SOCK"
unlis
chk  "$L" "debrief screen opened"                              '\[screens\] open debrief id=1'
chk  "$LLOG" "the unit is a real squadron name"                '"unit":"[^"]\+"'
chk  "$LLOG" "enemy count is not empty"                        '"enemy":{"count":"[^"]\+"'
chk  "$LLOG" "attack time is not empty"                        '"attack":{"time":"[^"]\+"'
nchk "$L" "no crash / fatal"                                   'FATAL\|=== CRASH'
grep -a 'recv {"id":1,"screen":"debrief"' "$LLOG" | cut -c1-700
fi
bob_kill_new
rm -rf "$SOCKDIR"
echo "----------------------------------------"
if [ "$fail" -eq 0 ]; then echo "PASS: plain-screens client (logs in $OUT)"; exit 0; fi
echo "FAIL: see $OUT/*.log"; exit 1

#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
if [ -z "${GATES_ON_PO_SCREEN:-}" ] && [ -z "${BOB_GATES_IN_CAGE:-}" ] && \
   { [ "${WAYLAND_DISPLAY:-}" = wayland-0 ] || [ "${DISPLAY:-}" = :0 ] || [ "${XDG_RUNTIME_DIR:-}" = "/run/user/$(id -u)" ]; }; then
  echo "### REFUSED: this would open gate windows on the PO's screen. Run: gl-lock tools/bob_gates_headless.sh OUTDIR (or GATES_ON_PO_SCREEN=1 by hand)" >&2
  exit 3
fi
export BOB_WINDOW_DISPLAY="${BOB_WINDOW_DISPLAY:-1}"
set -u

HERE_ABS="$(cd "$(dirname "$0")" && pwd)"
export BOB="${BOB_GATE_BIN:-/home/user/bob/build/bob}"
export BOB_NOJOY=1 BOB_JOY=none
BOB_DRIVE_C_REAL="/home/user/sgl/TUE/BattleOfBritain/WP/drive_c"
GD="$BOB_DRIVE_C_REAL/Program Files/Rowan Software/Battle Of Britain"
OUT="${1:?usage: bob_gates.sh <outdir> [baseline-dir]}"
BASE="${2:-}"

mkdir -p "$OUT"
export BOB_GATES_DIR="${BOB_GATES_DIR:-$(cd "$OUT" && pwd)/sub}"; mkdir -p "$BOB_GATES_DIR"
export BOB_PLAYER_DIR="${BOB_PLAYER_DIR:-$(cd "$OUT" && pwd)/player}"; mkdir -p "$BOB_PLAYER_DIR"
REAL_PLAYER_DIR="${HOME}/sgw/Flight Sim/Battle of Britain"
real_player_fp() { [ -d "$REAL_PLAYER_DIR" ] && (cd "$REAL_PLAYER_DIR" && find . -type f -printf '%p %s %T@\n' | sort | md5sum | cut -d" " -f1); }
REAL_PLAYER_FP0="$(real_player_fp)"
OUT="$(cd "$OUT" && pwd)"
HASH_BEFORE=$(md5sum "$BOB" | cut -d' ' -f1)
echo "### binary $BOB md5=$HASH_BEFORE"

cd "$GD" || exit 1
E="BOB_RUN_INIT=1 BOB_FRONTEND=1 BOB_OLE_DRAW=1 SDL_VIDEODRIVER=dummy"

PLAYER_GD="$GD"
if [ -z "${BOB_NO_SCRATCH:-}" ]; then
  if bash "$HERE_ABS/bob_scratch_gamedir.sh" "$BOB_DRIVE_C_REAL" "$OUT/drive_c"; then
    export BOB_DRIVE_C="$OUT/drive_c"
    GD="$OUT/drive_c/Program Files/Rowan Software/Battle Of Britain"
    export GD
    cd "$GD" || exit 1
  else
    echo "### SCRATCH BUILD FAILED -- falling back to the player's directory (guard still armed)"
  fi
fi

SAVEDIR="$PLAYER_GD/SAVEGAME"
VIDEODIR="$PLAYER_GD/VIDEOS"
GUARD_BAK="$OUT/_savegame_before"
mkdir -p "$GUARD_BAK"
mkdir -p "$GUARD_BAK/SAVEGAME" "$GUARD_BAK/VIDEOS"
cp -p "$SAVEDIR"/*  "$GUARD_BAK/SAVEGAME/" 2>/dev/null
cp -p "$VIDEODIR"/* "$GUARD_BAK/VIDEOS/"   2>/dev/null
sg_hash() { md5sum "$SAVEDIR"/* "$VIDEODIR"/* 2>/dev/null | sort -k2 | md5sum | cut -d" " -f1; }
guard_prev=$(sg_hash)
guard_hits=0
guard_culprits=""
replay_check() {
  local now; now=$(sg_hash)
  [ "$now" = "$guard_prev" ] && return 0
  local changed="" f b d n
  for d in "$SAVEDIR" "$VIDEODIR"; do
    n="$(basename "$d")"
    for f in "$d"/*; do
      [ -f "$f" ] || continue
      b="$GUARD_BAK/$n/$(basename "$f")"
      if [ ! -f "$b" ] || ! cmp -s "$f" "$b"; then changed="$changed $n/$(basename "$f")"; fi
    done
  done
  for d in SAVEGAME VIDEOS; do
    for b in "$GUARD_BAK/$d"/*; do
      [ -f "$b" ] || continue
      [ -f "$PLAYER_GD/$d/$(basename "$b")" ] || changed="$changed $d/$(basename "$b")(DELETED)"
    done
  done
  echo "###   PLAYER-DATA: $1 wrote SAVEGAME:$changed"
  guard_hits=$((guard_hits+1))
  guard_culprits="$guard_culprits [$1:$changed ]"
  guard_prev="$now"
}
guard_restore() {
  local n=0 d=0 f b dir
  for dir in SAVEGAME VIDEOS; do
    for b in "$GUARD_BAK/$dir"/*; do
      [ -f "$b" ] || continue
      f="$PLAYER_GD/$dir/$(basename "$b")"
      if ! cmp -s "$b" "$f"; then cp -p "$b" "$f"; n=$((n+1)); fi
    done
  done
  for dir in SAVEGAME VIDEOS; do
    for f in "$PLAYER_GD/$dir"/*; do
      [ -f "$f" ] || continue
      [ -f "$GUARD_BAK/$dir/$(basename "$f")" ] && continue
      rm -f "$f"; d=$((d+1))
    done
  done
  [ "$d" -gt 0 ] && echo "###   removed $d file(s) the run created"
  if [ "$(real_player_fp)" != "$REAL_PLAYER_FP0" ]; then
    echo "### PLAYER FOLDER CHANGED: $REAL_PLAYER_DIR was written during this run (a gate ignored BOB_PLAYER_DIR, or the PO played)"
    guard_hits=$((guard_hits+1)); guard_culprits="$guard_culprits [player folder]"
    gates_fail=$((gates_fail+1))
  fi
  if [ "$guard_hits" -eq 0 ]; then echo "### PLAYER DATA: untouched by this run"
  else
    echo "### PLAYER DATA: $guard_hits gate(s) wrote to SAVEGAME --$guard_culprits"
    echo "###   restored $n file(s) from $GUARD_BAK; originals preserved there"
  fi
}

gates_fail=0
checkrun() {
  local label="$1" rc="$2" errf="${3:-}" note=""
  if [ -n "$errf" ] && [ -s "$errf" ] && grep -aq "=== CRASH: signal" "$errf"; then
    note="  <-- CRASHED: $(grep -a '=== CRASH: signal' "$errf" | head -1 | sed 's/^=== //;s/ ===$//')"
    gates_fail=$((gates_fail+1))
  elif [ "$rc" -ne 0 ]; then
    note="  <-- FAIL (exit $rc$([ "$rc" -ge 124 ] && echo '; 124=timeout, >=128=signal'))"
    gates_fail=$((gates_fail+1))
  fi
  echo "  $label exit=$rc$note"
}
echo "### GATE 1: 14-recipe headless sweep"
g1_fail=0
run() { local name="$1"; local shot="$2"; shift 2
  timeout -k 5 240 env $E "$@" BOB_SHOT="$shot" BOB_SHOT_PATH="$OUT/$name.ppm" "$BOB" \
      >"$OUT/$name.out" 2>"$OUT/$name.err"
  local rc=$? before=$gates_fail
  checkrun "$name" "$rc" "$OUT/$name.err"
  [ "$gates_fail" -ne "$before" ] && g1_fail=$((g1_fail+1)); return 0; }
run mainmenu       40
run config-gfx     70 BOB_CONFIGSCREEN=gfx
run config-gfx2    70 BOB_CONFIGSCREEN=gfx2
run config-control 70 BOB_CONFIGSCREEN=control
run config-sound   70 BOB_CONFIGSCREEN=sound
run sim-flight     70 BOB_CONFIGSCREEN=flight
run sim-game       70 BOB_CONFIGSCREEN=game
run sim-mission    70 BOB_CONFIGSCREEN=mission
run sim-views      70 BOB_CONFIGSCREEN=views
run quickshots    220 BOB_STARTFLYING=click BOB_AUTOCLICK=0
run sideselect    250 BOB_AUTOCLICK=1
run phaseselect   380 BOB_AUTOCLICK=1,1
run entername     520 BOB_AUTOCLICK=1,1,1
run bobfrag       120 BOB_BOBFRAG=1
if [ "$g1_fail" -eq 0 ]; then echo "  GATE 1: PASS (14/14 clean exits, no crash banners)"
else echo "  GATE 1: FAIL ($g1_fail of 14 recipes crashed or exited non-zero)"; fi

replay_check "GATE 1"
echo "### GATE 1c: modal message box (Save=0 Yes=1 Cancel=2)"
modal_ok=1
geom=$(cd "$GD" && timeout -k 5 120 env BOB_RUN_INIT=1 BOB_FRONTEND=1 BOB_OLE_DRAW=1 \
       SDL_VIDEODRIVER=dummy BOB_TEST_MODAL=60 BOB_TEST_MODAL_EXIT=1 \
       BOB_CLICKXY="100,387,426" "$BOB" 2>&1 | grep -a -m1 "\[modal\] template" | tr -d '\r')
case "$geom" in
  *"272x104 DLU -> 408x169 px at (308,299)"*) echo "  geometry: $geom" ;;
  *) echo "  geometry CHANGED -> $geom"; echo "  (button coords below are derived from the old template; re-derive them)"; modal_ok=0 ;;
esac
for bx in "387 Save 0" "515 Yes 1" "642 Cancel 2"; do
  set -- $bx
  got=$(cd "$GD" && timeout -k 5 200 env BOB_RUN_INIT=1 BOB_FRONTEND=1 BOB_OLE_DRAW=1 \
        SDL_VIDEODRIVER=dummy BOB_TEST_MODAL=60 BOB_TEST_MODAL_EXIT=1 \
        BOB_CLICKXY="100,$1,426;200,$1,426;400,$1,426" "$BOB" 2>&1 |
        grep -a "RMessageBox returned" | sed "s/.*returned \\([0-9-]*\\).*/\\1/")
  if [ "$got" = "$3" ]; then echo "  $2 -> $got"; else echo "  $2 -> $got (EXPECTED $3)"; modal_ok=0; fi
done
[ $modal_ok -eq 1 ] && echo "  modal: PASS" || echo "  modal: FAIL"

replay_check "GATE 1c"
echo "### GATE 2: safe default (BOB_NO_RUN)"
timeout -k 5 120 env BOB_NO_RUN=1 "$BOB" >/dev/null 2>"$OUT/default.err"; checkrun default $? "$OUT/default.err"

replay_check "GATE 2"
echo "### GATE 3: phase select dummy vs real GL"
rm -f "$OUT/gl_dummy.ppm" "$OUT/gl_real.ppm"
timeout -k 5 300 env $E BOB_AUTOCLICK=1,1,#1000:1 BOB_SHOT=520 \
  BOB_SHOT_PATH="$OUT/gl_dummy.ppm" "$BOB" >/dev/null 2>"$OUT/gl_dummy.err"; checkrun dummy $? "$OUT/gl_dummy.err"
timeout -k 5 300 env DISPLAY="${DISPLAY:?no display: run under tools/bob_gates_headless.sh}" BOB_RUN_INIT=1 BOB_FRONTEND=1 BOB_OLE_DRAW=1 \
  BOB_AUTOCLICK=1,1,#1000:1 BOB_SHOT=520 BOB_SHOT_PATH="$OUT/gl_real.ppm" "$BOB" >/dev/null 2>"$OUT/gl_real.err"
checkrun realGL $? "$OUT/gl_real.err"
if [ ! -s "$OUT/gl_dummy.ppm" ] || [ ! -s "$OUT/gl_real.ppm" ]; then
  echo "  CANNOT COMPARE: dummy=$([ -s "$OUT/gl_dummy.ppm" ] && echo captured || echo MISSING)" \
       "real=$([ -s "$OUT/gl_real.ppm" ] && echo captured || echo MISSING) -- this run took no such shot"
elif cmp -s "$OUT/gl_dummy.ppm" "$OUT/gl_real.ppm"; then echo "  dummy==GL BYTE-IDENTICAL"
else echo "  dummy!=GL DIFFERS"; fi

replay_check "GATE 3"
echo "### GATE 4: flight frame-150 (real GL)"
rm -f "$OUT/flight.ppm"
timeout -k 5 300 env DISPLAY="${DISPLAY:?no display: run under tools/bob_gates_headless.sh}" BOB_BOOT_FRONTEND=1 BOB_DUMP_FRAME=150 \
  BOB_DUMP_PATH="$OUT/flight.ppm" BOB_EXIT_AFTER_DUMP=1 "$BOB" >/dev/null 2>"$OUT/flight.err"
checkrun flight $? "$OUT/flight.err"
python3 - "$OUT/flight.ppm" <<'PY'
import sys
try:
    from PIL import Image
    im = Image.open(sys.argv[1]).convert('RGB')
    d = list(im.getdata())
    print(f"  flight frame-150: {100.0*sum(1 for p in d if p!=(0,0,0))/len(d):.1f}% non-black")
except Exception as e:
    print(f"  flight measure failed: {e}")
PY

replay_check "GATE 4"
echo "### GATE 4b: terrain tiles textured (blackTex must be 0)"
tb=$(cd "$GD" && timeout -k 5 400 env DISPLAY="${DISPLAY:?no display: run under tools/bob_gates_headless.sh}" BOB_BOOT_FRONTEND=1 BOB_QM_INDEX=11 \
      BOB_AUTOFLY=view40 BOB_TRACE_TEXBLACK=20000 BOB_DUMP_FRAME=300 \
      BOB_DUMP_PATH=/dev/null BOB_EXIT_AFTER_DUMP=1 "$BOB" 2>&1 |
      grep -a "quads: blackTex=" | tail -1 | sed "s/.*blackTex=\\([0-9]*\\).*/\\1/")
if [ -z "$tb" ]; then echo "  blackTex: NO SAMPLE (run failed?)"
elif [ "$tb" = "0" ]; then echo "  blackTex=0 Ã¢ÂÂ PASS"
else echo "  blackTex=$tb Ã¢ÂÂ FAIL (expected 0; terrain tiles are uploading black)"; fi

replay_check "GATE 4b"
echo "### GATE 5: German (Luftwaffe) Convoys campaign end to end"
bash "$HERE_ABS"/bob_convoy_campaign.sh 2>&1 | sed 's/^/  /'
cg=${PIPESTATUS[0]}
if [ "$cg" = "0" ]; then echo "  campaign: PASS"; else echo "  campaign: FAIL (exit=$cg)"; gates_fail=$((gates_fail+1)); fi

replay_check "GATE 5"
echo "### GATE 6: combat soak (S201)"
bash "$HERE_ABS"/bob_combat_soak.sh 2>&1 | sed 's/^/  /'
cs=${PIPESTATUS[0]}
if [ "$cs" = "0" ]; then echo "  soak: PASS"; else echo "  soak: FAIL (exit=$cs)"; gates_fail=$((gates_fail+1)); fi

replay_check "GATE 6"
echo "### GATE 7: strategic soak -- the raid flies and the RAF is tasked (S206)"
bash "$HERE_ABS"/bob_strategic_soak.sh 2>&1 | sed 's/^/  /'
ss=${PIPESTATUS[0]}
if [ "$ss" = "0" ]; then echo "  strategic: PASS"; else echo "  strategic: FAIL (exit=$ss)"; gates_fail=$((gates_fail+1)); fi

replay_check "GATE 7"
echo "### GATE 8: R1 continuous -- Sim Config -> Gun Camera -> Fly -> recording (S313-S317)"
bash "$HERE_ABS"/bob_r1_continuous.sh 2>&1 | sed 's/^/  /'
r1=${PIPESTATUS[0]}
if [ "$r1" = "0" ]; then echo "  r1: PASS"; else echo "  r1: FAIL (exit=$r1)"; gates_fail=$((gates_fail+1)); fi

if [ -n "$BASE" ] && [ -d "$BASE" ]; then
  echo "### GATE 5: A/B vs $BASE"
  python3 - "$BASE" "$OUT" <<'PY'
import sys, os
from PIL import Image, ImageChops
base, out = sys.argv[1], sys.argv[2]
names = ['mainmenu','config-gfx','config-gfx2','config-control','config-sound','sim-flight',
         'sim-game','sim-mission','sim-views','quickshots','sideselect','phaseselect',
         'entername','bobfrag']
ident = 0
for n in names:
    a, b = os.path.join(base, n+'.ppm'), os.path.join(out, n+'.ppm')
    if not (os.path.exists(a) and os.path.exists(b)):
        print(f"  {n:16s} MISSING"); continue
    bb = ImageChops.difference(Image.open(a).convert('RGB'), Image.open(b).convert('RGB')).getbbox()
    if bb is None: ident += 1
    else: print(f"  {n:16s} DIFF bbox={bb}")
print(f"  {ident}/{len(names)} byte-identical")
PY
fi

replay_check "GATE 8"
echo "### GATE R9: 1920x1080 canvas placement (default / centre / scale)"
if "$HERE_ABS/bob_r9_layout.sh"; then
  echo "###   R9 PASS"
else
  echo "###   R9 FAIL -- canvas placement regressed"; gates_fail=$((gates_fail+1))
fi

replay_check "GATE R9"
echo "### GATE R11: ACMI export orientation"
_acmi=""
[ -f "$GD/acmi_current.txt" ] && _acmi="$GD/acmi_current.txt"
if [ -z "$_acmi" ]; then
  echo "###   SKIP: no .acmi produced -- nothing to check (fly a sortie with BOB_ACMI unset/on)"
else
  if "$HERE_ABS/bob_acmi_orientation.sh" "$_acmi"; then
    echo "###   R11 PASS"
  else
    _r=$?
    if [ "$_r" -eq 2 ]; then echo "###   R11 INCONCLUSIVE (no east-west leg in these sorties)"
    else echo "###   R11 FAIL -- yaw convention regressed"; gates_fail=$((gates_fail+1)); fi
  fi
fi

HASH_AFTER=$(md5sum "$BOB" | cut -d' ' -f1)
if [ "$HASH_BEFORE" != "$HASH_AFTER" ]; then
  echo "### !!! GATE INVALID: the binary CHANGED during this run"
  echo "###     before=$HASH_BEFORE after=$HASH_AFTER"
  echo "###     The sweep straddled two builds; its captures cannot be read as a code result."
  echo "###     Re-run without rebuilding (treat 'queued' as 'running'). See SP.19 / PORT.md S148."
  echo "### DONE (INVALID)"
  exit 2
fi
echo "### binary unchanged (md5=$HASH_AFTER) Ã¢ÂÂ gate valid"
echo "### GATE MP1: multiplayer front door (DirectPlay object + lobby)"
bash "$HERE_ABS/bob_mp_connect.sh" 2>&1 | sed 's/^/  /'
mp1=${PIPESTATUS[0]}
if [ "$mp1" = "0" ]; then echo "  mp_connect: PASS"; else echo "  mp_connect: FAIL (exit=$mp1)"; gates_fail=$((gates_fail+1)); fi
replay_check "GATE MP1"
echo "### GATE MP2: discovery, join and a packet across two processes"
bash "$HERE_ABS/bob_mp_packet.sh" 2>&1 | sed 's/^/  /'
mp2=${PIPESTATUS[0]}
if [ "$mp2" = "0" ]; then echo "  mp_packet: PASS"; else echo "  mp_packet: FAIL (exit=$mp2)"; gates_fail=$((gates_fail+1)); fi
replay_check "GATE MP2"
echo "### GATE MP3: the Join list is populated from a real host (with a no-host control)"
bash "$HERE_ABS/bob_mp_uijoin.sh" 2>&1 | sed 's/^/  /'
mp3=${PIPESTATUS[0]}
if [ "$mp3" = "0" ]; then echo "  mp_uijoin: PASS"; else echo "  mp_uijoin: FAIL (exit=$mp3)"; gates_fail=$((gates_fail+1)); fi
replay_check "GATE MP3"
echo "### GATE R3.7: the logged-child close path does not fault (two runs, ~14 min)"
bash "$HERE_ABS/bob_dialslots.sh" 2>&1 | sed 's/^/  /'
ds=${PIPESTATUS[0]}
if [ "$ds" = "0" ]; then echo "  dialslots: PASS"; else echo "  dialslots: FAIL (exit=$ds)"; gates_fail=$((gates_fail+1)); fi
replay_check "GATE R3.7"
echo "### GATE SET: the settings UI writes its preference (combo dispatch, S289 hazard)"
bash "$HERE_ABS/bob_settings_nav.sh" 2>&1 | sed 's/^/  /'
sn=${PIPESTATUS[0]}
if [ "$sn" = "0" ]; then echo "  settings_nav: PASS"; else echo "  settings_nav: FAIL (exit=$sn)"; gates_fail=$((gates_fail+1)); fi
replay_check "GATE SET"
echo "### GATE R16: padlock extrapolation must not drift (view_dt clock stamp, two arms)"
bash "$HERE_ABS/bob_r16_viewdt.sh" 2>&1 | sed 's/^/  /'
r16=${PIPESTATUS[0]}
if [ "$r16" = "0" ]; then echo "  r16_viewdt: PASS"; else echo "  r16_viewdt: FAIL (exit=$r16)"; gates_fail=$((gates_fail+1)); fi
replay_check "GATE R16"
echo "### GATE VSYNC: no true vsync must not present faster than the display (three arms)"
bash "$HERE_ABS/bob_vsync_pace.sh" 2>&1 | sed 's/^/  /'
vsp=${PIPESTATUS[0]}
if [ "$vsp" = "0" ]; then echo "  vsync_pace: PASS"; else echo "  vsync_pace: FAIL (exit=$vsp)"; gates_fail=$((gates_fail+1)); fi
replay_check "GATE VSYNC"
echo "### GATE R1: UI -> preference -> flight -> recording, in one process (BOTH arms)"
bash "$HERE_ABS/bob_r1_continuous.sh" 2>&1 | sed 's/^/  /'
r1p=${PIPESTATUS[0]}
if [ "$r1p" = "0" ]; then echo "  r1_continuous(positive): PASS"; else echo "  r1_continuous(positive): FAIL (exit=$r1p)"; gates_fail=$((gates_fail+1)); fi
CONTROL=1 bash "$HERE_ABS/bob_r1_continuous.sh" 2>&1 | sed 's/^/  /'
r1c=${PIPESTATUS[0]}
if [ "$r1c" = "0" ]; then echo "  r1_continuous(control): PASS"; else echo "  r1_continuous(control): FAIL (exit=$r1c)"; gates_fail=$((gates_fail+1)); fi
MODE=ontrigger bash "$HERE_ABS/bob_r1_continuous.sh" 2>&1 | sed 's/^/  /'
r1t=${PIPESTATUS[0]}
if [ "$r1t" = "0" ]; then echo "  r1_continuous(ontrigger): PASS"; else echo "  r1_continuous(ontrigger): FAIL (exit=$r1t)"; gates_fail=$((gates_fail+1)); fi
MODE=ontrigger CONTROL=1 bash "$HERE_ABS/bob_r1_continuous.sh" 2>&1 | sed 's/^/  /'
r1tc=${PIPESTATUS[0]}
if [ "$r1tc" = "0" ]; then echo "  r1_continuous(ontrigger control): PASS"; else echo "  r1_continuous(ontrigger control): FAIL (exit=$r1tc)"; gates_fail=$((gates_fail+1)); fi
replay_check "GATE R1"
echo "### GATE PARITY: screens vs committed references (headless, no display)"
bash "$HERE_ABS/bob_parity.sh" 2>&1 | sed 's/^/  /'
pg=${PIPESTATUS[0]}
if [ "$pg" = "0" ]; then echo "  parity: PASS"
elif [ "$pg" = "2" ]; then echo "  parity: INCONCLUSIVE (references missing -- seed with SEED=1)"
else echo "  parity: FAIL (exit=$pg)"; gates_fail=$((gates_fail+1)); fi

echo "### GATE CLIP: R21 -- the text clip actually clips (headless, no display)"
bash "$HERE_ABS/bob_clip_gate.sh" 2>&1 | sed 's/^/  /'
cg2=${PIPESTATUS[0]}
if [ "$cg2" = "0" ]; then echo "  clip: PASS"; else echo "  clip: FAIL (exit=$cg2)"; gates_fail=$((gates_fail+1)); fi

echo "### GATE R18: the move timer keeps an absolute schedule (two arms)"
bash "$HERE_ABS/bob_r18_timer.sh" 2>&1 | sed 's/^/  /'
r18=${PIPESTATUS[0]}
if [ "$r18" = "0" ]; then echo "  r18_timer: PASS"; else echo "  r18_timer: FAIL (exit=$r18)"; gates_fail=$((gates_fail+1)); fi
replay_check "GATE R18"
echo "### GATE NOTES: cross-port lessons doc in sync with MiG Alley"
bash "$HERE_ABS/check_notes_sync.sh" 2>&1 | sed 's/^/  /'
nt=${PIPESTATUS[0]}
if [ "$nt" = "0" ]; then echo "  notes_sync: PASS"; else echo "  notes_sync: FAIL (exit=$nt)"; gates_fail=$((gates_fail+1)); fi

replay_check "GATE R11"
guard_restore

if [ "$gates_fail" -eq 0 ]; then echo "### RUNS: all clean (no crashes, no non-zero exits)"
else echo "### RUNS: $gates_fail run(s) CRASHED or exited non-zero Ã¢ÂÂ see the notes above"; fi
echo "### DONE"
[ "$gates_fail" -eq 0 ] || exit 1

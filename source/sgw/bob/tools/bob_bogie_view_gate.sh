#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -u
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
OUT="${1:?usage: BOB=<bin> bob_bogie_view_gate.sh OUTDIR}"; mkdir -p "$OUT"; OUT="$(cd "$OUT" && pwd)"
BOB="$(readlink -f "${BOB:-$HERE/../build64/bob}")"
[ -x "$BOB" ] || { echo "no binary at $BOB"; exit 2; }
TERR="${BOB_PERIOD_GROUND_FILE:-/home/user/sgw/out/bob-terrain/bobluc1.bin}"
REAL_DC="${BOB_REAL_DC:-/home/user/sgl/TUE/BattleOfBritain/WP/drive_c}"
DC="$OUT/dc"; rm -rf "$DC"
bash "$HERE/bob_scratch_gamedir.sh" "$REAL_DC" "$DC" > "$OUT/scratch.log" 2>&1 || { echo "scratch game dir failed"; exit 2; }
GD="$DC/Program Files/Rowan Software/Battle Of Britain"
PL="$OUT/player"; rm -rf "$PL"; mkdir -p "$PL"
echo "binary $BOB md5=$(md5sum "$BOB" | cut -d' ' -f1) built $(stat -c %y "$BOB" | cut -c1-19)" | tee "$OUT/binary.txt"

arm() {
  local name=$1 secs=$2; shift 2
  local A="$OUT/$name"; rm -rf "$A"; mkdir -p "$A/shots"; local RT="$A/rt"; mkdir -p "$RT"; chmod 700 "$RT"
  ( cd "$GD" && flock -w "${LOCK_WAIT:-3600}" /tmp/bob-run.lock env -u DISPLAY -u WAYLAND_DISPLAY -u ANTHROPIC_API_KEY XDG_RUNTIME_DIR="$RT" \
    timeout -k 5 -s KILL "$secs" gamescope --backend headless -W 1920 -H 1080 -- env \
      SGW_OFF=1 BOB_HEADTRACK=0 BOB_NOJOY=1 BOB_JOY=none BOB_DPLAY_PORT=2 BOB_DRIVE_C="$DC" BOB_PLAYER_DIR="$PL" HOME="$PL" \
      XDG_CONFIG_HOME="$PL/.config" BOB_RUN_INIT=1 BOB_NOSOUND=1 SDL_AUDIODRIVER=dummy BOB_NOMOUSE=1 BOB_LIVE_REPLAYLAB=0 \
      BOB_GPUWARN=0 BOB_NO_FULLSCREEN=1 BOB_FORCE_RES=1920x1080 BOB_PERIOD_GROUND_FILE="$TERR" \
      BOB_TRACE_PADKEY=1 BOB_TRACE_AIDS=1 BOB_AIDS_FILE="$A/aids.txt" BOB_SHOT3D_EVERY=60 BOB_SHOT3D_PATH="$A/shots/f" \
      "$@" "$BOB" ) > "$A/run.log" 2>&1
  rm -rf "$RT"
}
picture() {
  python3 -I - "$OUT/$1/run.log" "$OUT/$1/bogie.png" <<'EOF'
import re, sys
st = ""
for l in open(sys.argv[1], "rb").read().decode("latin-1").splitlines():
    m = re.search(r'\[padkey\] status: "(.*)"', l)
    if m: st = m.group(1); n = 0
    m = re.search(r"\[shot3d\] frame \d+ -> (\S+)", l)
    if m and st.startswith("Bogie view: the "):
        n += 1
        if n == 2:
            from PIL import Image
            Image.open(m.group(1)).save(sys.argv[2]); print("  picture: " + sys.argv[2]); break
EOF
}
F1=0x3B; CF6="0x40,0x1D"
seq=""; for c in 0 1 2 3 4 5; do t=$((20000 + c * 12000)); seq="$seq$t,$F1;$((t + 2000)),$CF6;$((t + 6000)),$CF6;$((t + 8000)),$F1;$((t + 10000)),$CF6;"; done
gfail=0
echo "### arm flight: QM 12, F1 and Ctrl+F6 every 12 s, Esc at 100 s"
arm flight 220 BOB_START=quick BOB_QM_INDEX=12 BOB_AI_PILOT=0 BOB_AI_SEAT_PURSUE=1 "BOB_DIK_MS=${seq}100000,0x01"
python3 -I "$HERE/bob_bogie_view_gate.py" "$OUT/flight/run.log" flight || gfail=1; picture flight
CAM="$(ls -t "$PL/VIDEOS/"*.cam 2>/dev/null | head -1)"
[ -n "$CAM" ] || { echo "### FAIL: the flight kept no replay (.cam)"; exit 2; }
echo "### arm flightoff: the same under the host's rule (BOB_AIDS_OFF=1)"
arm flightoff 120 BOB_START=quick BOB_QM_INDEX=12 BOB_AI_PILOT=0 BOB_AI_SEAT_PURSUE=1 BOB_AIDS_OFF=1 BOB_RECORD_FLIGHTS=0 "BOB_DIK_MS=20000,$F1;22000,$CF6;32000,$F1;34000,$CF6;60000,0x01"
python3 -I "$HERE/bob_bogie_view_gate.py" "$OUT/flightoff/run.log" flightoff || gfail=1
rseq="2000,0x19;8000,$F1;10000,$CF6;16000,$CF6;18000,$F1;20000,$CF6;24000,$F1;26000,$CF6;34000,$CF6;36000,$F1;45000,0x01"
echo "### arm replay: $(basename "$CAM"), the host's aids off, P, F1 and Ctrl+F6"
arm replay 150 BOB_START=replay "BOB_REPLAY_FILE=$(basename "$CAM")" BOB_AIDS_OFF=1 "BOB_DIK_MS=$rseq"
python3 -I "$HERE/bob_bogie_view_gate.py" "$OUT/replay/run.log" replay aidsoff || gfail=1; picture replay
echo "### arm negctl: the replay arm with BOB_BOGIE_VIEW=0 (must fail)"
arm negctl 150 BOB_START=replay "BOB_REPLAY_FILE=$(basename "$CAM")" BOB_AIDS_OFF=1 BOB_BOGIE_VIEW=0 "BOB_DIK_MS=$rseq"
if python3 -I "$HERE/bob_bogie_view_gate.py" "$OUT/negctl/run.log" replay aidsoff; then echo "  negctl: passed -- the gate cannot tell"; gfail=1; else echo "  negctl: failed as it must"; fi
rm -rf "$OUT"/*/shots "$DC"
echo "----------------------------------------"
[ "$gfail" = 0 ] && echo "PASS" || { echo "FAIL"; exit 1; }

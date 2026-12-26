#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -u
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
OUT="${1:?usage: BOB=<bin> bob_replay_roads_gate.sh OUTDIR}"; mkdir -p "$OUT"; OUT="$(cd "$OUT" && pwd)"
BOB="$(readlink -f "${BOB:-$HERE/../build/bob}")"
[ -x "$BOB" ] || { echo "no binary at $BOB"; exit 2; }
TERR="${BOB_PERIOD_GROUND_FILE:-/home/user/sgw/out/bob-terrain/bobluc1.bin}"
[ -f "$TERR" ] || { echo "no period ground at $TERR"; exit 2; }
QMT="${QMT:-0x34ed}"
POSES="${POSES:-a1000:100000:4551:43159000:25304600:-32768 a3000:300000:2731:43159000:25304600:-32768 a3000far:300000:1365:43159000:25304600:-32768 a600:60000:3641:43400000:24900000:16384}"
SEQF="${SEQF:-600}"; SHOTE="${SHOTE:-150}"
REAL_DC="${BOB_REAL_DC:-/home/user/sgl/TUE/BattleOfBritain/WP/drive_c}"
DC="$OUT/dc"; rm -rf "$DC"
bash "$HERE/bob_scratch_gamedir.sh" "$REAL_DC" "$DC" > "$OUT/scratch.log" 2>&1 || { echo "scratch game dir failed (see $OUT/scratch.log)"; exit 2; }
GD="$DC/Program Files/Rowan Software/Battle Of Britain"
PL="$OUT/player"; rm -rf "$PL"; mkdir -p "$PL"
names="warmup"; seq=""; first=""
for p in $POSES; do IFS=: read -r n y pi x z h <<< "$p"; names="$names $n"
  [ -z "$first" ] && { first="$x:$z"; seq="200000:-10923:$x:$z:$h"; }; seq="$seq,$y:$pi:$x:$z:$h"; done
echo "$names" > "$OUT/names.txt"
echo "binary $BOB md5=$(md5sum "$BOB" | cut -d' ' -f1)" | tee "$OUT/binary.txt"

arm() {
  local name=$1 secs=$2; shift 2
  local A="$OUT/$name"; rm -rf "$A"; mkdir -p "$A/shots"; local RT="$A/rt"; mkdir -p "$RT"; chmod 700 "$RT"
  ( cd "$GD" && flock -w "${LOCK_WAIT:-3600}" /tmp/bob-run.lock env -u DISPLAY -u WAYLAND_DISPLAY -u ANTHROPIC_API_KEY XDG_RUNTIME_DIR="$RT" \
    timeout -k 5 -s KILL "$secs" gamescope --backend headless -W 1920 -H 1080 -- env \
      SGW_OFF=1 BOB_HEADTRACK=0 BOB_NOJOY=1 BOB_JOY=none BOB_DPLAY_PORT=2 BOB_DRIVE_C="$DC" BOB_PLAYER_DIR="$PL" HOME="$PL" \
      XDG_CONFIG_HOME="$PL/.config" BOB_RUN_INIT=1 BOB_NOSOUND=1 SDL_AUDIODRIVER=dummy BOB_NOMOUSE=1 BOB_LIVE_REPLAYLAB=0 \
      BOB_GPUWARN=0 BOB_NO_FULLSCREEN=1 BOB_FORCE_RES=1920x1080 BOB_PERIOD_GROUND_FILE="$TERR" BOB_NO_FPSCAP=1 \
      BOB_QM_WEATHER=0 BOB_NOCLOUDS=1 BOB_NOCOCKPIT=1 BOB_QM_INDEX=0 BOB_QM_TARGET="$QMT" \
      BOB_CAM_VIEWONLY=1 BOB_CAM_X="${first%%:*}" BOB_CAM_Y=200000 BOB_CAM_Z="${first##*:}" BOB_CAM_ROLL=0 \
      "BOB_CAM_SEQ=$seq" BOB_CAM_SEQ_FRAMES="$SEQF" BOB_CAM_SEQ_ESC=1 BOB_SHOT3D_EVERY="$SHOTE" BOB_SHOT3D_PATH="$A/shots/f" \
      ${EXTRA_ENV:-} "$@" "$BOB" ) > "$A/run.log" 2>&1
  rm -rf "$RT"
  echo "  $name: $(grep -ac '^\[shot3d\]' "$A/run.log") shots, $(grep -ac '^\[cam\] step' "$A/run.log") pose steps"
}
np=$(echo $POSES | wc -w)
if [ -n "${REUSE_MAIN:-}" ]; then
  cp -a "$REUSE_MAIN/main" "$OUT/main" && mkdir -p "$PL/VIDEOS" && cp -a "$REUSE_MAIN/player/VIDEOS/." "$PL/VIDEOS/" \
    || { echo "cannot reuse $REUSE_MAIN"; exit 2; }
  echo "### arm main: reused from $REUSE_MAIN"
else
echo "### arm main: the quick mission, recording, the eye through $np poses"
arm main $((200 + np * 80)) BOB_START=quick BOB_AI_PILOT=0 BOB_DEBRIEF_VIEWREPLAY=1
fi
CAM="$(ls -t "$PL/VIDEOS/"*.cam 2>/dev/null | head -1)"
[ -n "$CAM" ] || { echo "### FAIL: the flight kept no replay (.cam) in $PL/VIDEOS -- nothing to replay"; exit 2; }
echo "  kept: $(basename "$CAM") ($(stat -c %s "$CAM") bytes)"
echo "### arm replay: the game's replay of it, played twice (the second = a replay after a flight)"
arm replay $((200 + np * 80)) BOB_START=replay "BOB_REPLAY_FILE=$(basename "$CAM")" BOB_REPLAY_REPEAT=1
python3 -I "$HERE/bob_replay_roads_gate.py" "$OUT"

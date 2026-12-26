#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
. "$(dirname "${BASH_SOURCE[0]}")/bob_screen_guard.sh"
: "${BOB_PLAYER_DIR:=${BOB_GATES_DIR:-$HOME/bob-gates}/player}"; export BOB_PLAYER_DIR; mkdir -p "$BOB_PLAYER_DIR"
set -u
. "$(cd "$(dirname "$0")" && pwd)/bob_safe_kill.sh"
. "$(cd "$(dirname "$0")" && pwd)/bob_use_scratch.sh"
bob_snapshot_pids
ROOT="/home/user/bob"
BOB="${BOB:-$ROOT/build/bob}"
GD="${GD:-/home/user/sgl/TUE/BattleOfBritain/WP/drive_c/Program Files/Rowan Software/Battle Of Britain}"
OUT="${OUT:-${BOB_GATES_DIR:-$HOME/bob-gates}/bob_mp}"; mkdir -p "$OUT"
TMO="${TMO:-90}"
[ -x "$BOB" ] || { echo "no binary at $BOB" >&2; exit 2; }

run() {
  ( cd "$GD" && timeout -k 5 -s KILL "$TMO" env ${2:+$2} \
      SDL_VIDEODRIVER=dummy \
      BOB_RUN_INIT=1 BOB_DRIVE_C="${BOB_DRIVE_C:-/home/user/sgl/TUE/BattleOfBritain/WP/drive_c}" \
      BOB_FRONTEND=1 BOB_OLE_DRAW=1 BOB_TRACE_DPLAY=1 BOB_AUTOCLICK="2" \
      "$BOB" ) >"$1" 2>&1
  bob_kill_new; return 0
}

echo "bob R7.1 -- multiplayer connectivity: Multi-Player -> DirectPlay -> lobby"
fail=0
say(){ printf '  %-46s %s\n' "$1" "$2"; }
bad(){ say "$1" "$2"; fail=1; }

run "$OUT/on.log" ""
grep -aq "CoCreateInstance(CLSID_DirectPlay)" "$OUT/on.log" \
  && say "DirectPlay object created" "yes" || bad "DirectPlay object created" "NO"
grep -aq "EnumConnections -> 1 provider" "$OUT/on.log" \
  && say "service provider enumerated" "yes" || bad "service provider enumerated" "NO"
grep -aq "artnum=27920" "$OUT/on.log" \
  && say "reached the lobby screen (27920)" "yes" || bad "reached the lobby screen (27920)" "NO"

echo "  --- negative control: BOB_NO_DPLAY=1 ---"
run "$OUT/off.log" "BOB_NO_DPLAY=1"
if grep -aq "artnum=27920" "$OUT/off.log"; then
  bad "control stays on the main menu" "NO -- reached the lobby WITHOUT DirectPlay"
  echo "  => the gate proves nothing: the lobby is reachable without the object under test"
else
  say "control stays on the main menu" "yes (no lobby, as before)"
fi

echo "----------------------------------------"
if [ "$fail" -eq 0 ]; then
  echo "PASS: Multi-Player -> DirectPlay -> lobby, and the control cannot reach it"; exit 0
fi
echo "FAIL -- logs in $OUT"; exit 1

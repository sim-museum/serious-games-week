#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
. "$(dirname "${BASH_SOURCE[0]}")/bob_screen_guard.sh"
: "${BOB_PLAYER_DIR:=${BOB_GATES_DIR:-$HOME/bob-gates}/player}"; export BOB_PLAYER_DIR; mkdir -p "$BOB_PLAYER_DIR"
set -u
ROOT="/home/user/bob"
PROBE="${PROBE:-/tmp/dplay_probe}"
OBJ="$ROOT/build/SRC/compat/CMakeFiles/bob_compat.dir/bob_dplay.cpp.o"
if [ ! -x "$PROBE" ] || [ "$ROOT/tools/dplay_probe.cpp" -nt "$PROBE" ] || [ "$OBJ" -nt "$PROBE" ]; then
  echo "  building probe..."
  g++ -m32 -fno-pie -no-pie -w -DBOB_LINUX -DFF_LINUX -I "$ROOT/SRC/compat" -I "$ROOT/SRC/H" \
      "$ROOT/tools/dplay_probe.cpp" "$OBJ" -o "$PROBE" || { echo "  FAIL: probe did not build"; exit 2; }
fi
export BOB_DPLAY_PORT="${BOB_DPLAY_PORT:-47624}"
fail=0
say(){ printf '  %-44s %s\n' "$1" "$2"; }
bad(){ say "$1" "$2"; fail=1; }

echo "bob R7.1 -- two processes exchange a DirectPlay packet (port $BOB_DPLAY_PORT)"

if "$PROBE" solo >/tmp/dp_solo.txt 2>&1; then say "control: no host -> 0 sessions" "yes"
else bad "control: no host -> 0 sessions" "NO -- discovery found a session with no host"; fi

( "$PROBE" host >/tmp/dp_host.txt 2>&1 & )
sleep 2
"$PROBE" join >/tmp/dp_join.txt 2>&1; jrc=$?
sleep 3
grep -q "^PASS host" /tmp/dp_host.txt && say "host RECEIVED the client's packet" "yes" \
                                      || bad "host RECEIVED the client's packet" "NO"
[ "$jrc" -eq 0 ] && say "client found the session and sent" "yes" \
                 || bad "client found the session and sent" "NO (rc=$jrc)"
pkill -x dplay_probe 2>/dev/null

echo "----------------------------------------"
if [ "$fail" -eq 0 ]; then
  echo "PASS: discovery, join and a packet across two processes"
  grep -a "RECEIVED" /tmp/dp_host.txt | sed 's/^/  /'
  exit 0
fi
echo "FAIL -- see /tmp/dp_{solo,host,join}.txt"; exit 1

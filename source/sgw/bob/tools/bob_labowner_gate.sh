#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -u
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
OUT="${1:?usage: bob_labowner_gate.sh OUTDIR}"; mkdir -p "$OUT"; OUT="$(cd "$OUT" && pwd)"
LAB="${LAB:-$HERE/../build64/replaylab-live}"; [ -x "$LAB" ] || LAB="$HERE/../build/replaylab-live"
[ -x "$LAB" ] || { echo "no replaylab-live at $LAB"; exit 2; }
ACMI="${ACMI:-}"
if [ -z "$ACMI" ]; then
  ACMI="$OUT/rec.txt.acmi"
  printf 'FileType=text/acmi/tacview\nFileVersion=2.1\n0,ReferenceTime=1940-07-10T07:00:00Z\n#0\n101,T=1.0|51.0|1000,Type=Air+FixedWing,Name=Spitfire,Coalition=Allies\n#1\n101,T=1.001|51.0|1000\n#2\n101,T=1.002|51.0|1000\n' > "$ACMI"
fi
run_lab() {
  local name=$1 own=$2 secs=$3
  ( if [ -n "$own" ]; then export SGW_LAB_OWNER="$own"; else unset SGW_LAB_OWNER; fi
    exec env -u DISPLAY -u WAYLAND_DISPLAY SDL_VIDEODRIVER=offscreen SDL_AUDIODRIVER=dummy "$LAB" "$ACMI" --secs "$secs" ) > "$OUT/$name.log" 2>&1 &
  echo $! > "$OUT/$name.pid"
}
alive() { kill -0 "$1" 2>/dev/null; }
wait_gone() { local p=$1 n=$2; for _ in $(seq $((n * 10))); do alive "$p" || return 0; sleep 0.1; done; return 1; }
fail=0

sleep 120 & OW=$!
ST=$(awk '{print $22}' "/proc/$OW/stat")
run_lab owner "$OW $ST" 60; V=$(cat "$OUT/owner.pid")
sleep 3
if ! alive "$V"; then echo "  owner: the window did not start (see $OUT/owner.log) -- FAIL"; fail=1
else
  kill "$OW"; wait "$OW" 2>/dev/null
  if wait_gone "$V" 3; then echo "  owner: the owner ended, the window closed within 3 s: yes"
  else echo "  owner: the window outlived its owner -- FAIL"; kill "$V"; fail=1; fi
fi
grep -aq "has ended: this window closes" "$OUT/owner.log" || { echo "  owner: no closing line in the window's log -- FAIL"; fail=1; }

run_lab stale "$$ 1" 60; V=$(cat "$OUT/stale.pid")
if wait_gone "$V" 5; then echo "  stale: a pid whose start time does not match is no owner: the window closed: yes"
else echo "  stale: the window stayed for a reused pid -- FAIL"; kill "$V"; fail=1; fi

run_lab none "" 6; V=$(cat "$OUT/none.pid")
sleep 4
if alive "$V"; then echo "  none: without an owner the window stays: yes"; wait_gone "$V" 10 || kill "$V"
else echo "  none: the window closed without an owner -- FAIL (see $OUT/none.log)"; fail=1; fi

[ "$fail" = 0 ] && echo "PASS: Replay Lab windows close with their owner, and only then" || { echo "FAIL"; exit 1; }

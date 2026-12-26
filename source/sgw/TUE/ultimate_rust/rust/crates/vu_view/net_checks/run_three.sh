#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -u
HERE="$(cd "$(dirname "$0")" && pwd)"
OUT="${1:?OUTDIR}"; PORT="${2:-47070}"; MODE="${3:-headless}"
BIN="${BIN:-$HERE/../../../target/release/vancouver-ultimate}"
newer="$(find "$HERE/../../../crates" -name '*.rs' -newer "$BIN" -print -quit 2>/dev/null)"
if [ -n "$newer" ] && [ -z "${PAIR_STALE_OK:-}" ]; then echo "run_three: $BIN is older than $newer: build it first" >&2; exit 2; fi
mkdir -p "$OUT"; printf "[games]\nsave=false\n" > "$OUT/settings.cfg"
export VU_SETTINGS="$OUT/settings.cfg" VU_DISCOVER_PORT="${VU_DISCOVER_PORT:-47099}" SGW_BUILD=rel1
if [ "$MODE" = app ]; then
  printf "[controls]\nlocal_groups=4\n" >> "$OUT/settings.cfg"
  awk '/^[0-9]/ { $1 += 700 } { print }' "$HERE/host_pick.txt" | sed 's/pad 0/pad 3/' > "$OUT/host_script.txt"
  sed 's/pad 0/pad 3/' "$HERE/join_pick.txt" > "$OUT/join_script.txt"
  sed 's/pad 0/pad 3/' "$HERE/join_pick2.txt" > "$OUT/join2_script.txt"
  HM="VU_NET_APP=${APP_HOST_SECS:-30}"; J1M="VU_NET_APP=${APP_J1_SECS:-26}"; J2M="VU_NET_APP=${APP_J2_SECS:-7.3}"
  HS="$OUT/host_script.txt"; J1S="$OUT/join_script.txt"; J2S="$OUT/join2_script.txt"
else
  HM="VU_INPUT_RUN=1500 VU_NET_WAIT=30"; J1M="VU_INPUT_RUN=1300"; J2M="VU_INPUT_RUN=${JOIN2_FRAMES:-820}"
  HS="$HERE/host_pick.txt"; J1S="$HERE/join_pick.txt"; J2S="$HERE/join_pick2.txt"
fi
env $HM VU_NET_JOINERS=2 VU_NET_SEATS=1,2 VU_PICK_TEST=match VU_INPUT_SCRIPT="$HS" VU_NET_TRACE="$OUT/host.trace" timeout -k 5 120 "$BIN" --host=$PORT --name=Hosta > "$OUT/host.log" 2>&1 &
HP=$!
sleep "${HOST_HEAD_START:-3}"
env $J1M VU_INPUT_SCRIPT="$J1S" VU_NET_TRACE="$OUT/join.trace" timeout -k 5 120 "$BIN" --join=127.0.0.1:$PORT --name=Joiner > "$OUT/join.log" 2>&1 &
J1=$!
sleep "${JOIN2_DELAY:-1}"
env $J2M VU_INPUT_SCRIPT="$J2S" VU_NET_TRACE="$OUT/join2.trace" timeout -k 5 120 "$BIN" --join=127.0.0.1:$PORT --name=Joiner2 > "$OUT/join2.log" 2>&1
echo "joiner2 exit $?"
wait $J1; echo "joiner1 exit $?"
wait $HP; echo "host exit $?"

#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -u
HERE="$(cd "$(dirname "$0")" && pwd)"
OUT="${1:?OUTDIR}"; ADDR="${2:-127.0.0.1}"; LOSS="${3:-0}"; MODE="${4:-headless}"; JB="${5:-}"; PORT="${6:-47070}"
BIN="${BIN:-$HERE/../../../target/release/vancouver-ultimate}"
newer="$(find "$HERE/../../../crates" -name '*.rs' -newer "$BIN" -print -quit 2>/dev/null)"
if [ -n "$newer" ] && [ -z "${PAIR_STALE_OK:-}" ]; then echo "run_pair: $BIN is older than $newer: build it first (PAIR_STALE_OK=1 to run anyway)" >&2; exit 2; fi
mkdir -p "$OUT"; printf "[games]\nsave=false\n" > "$OUT/settings.cfg"
export VU_SETTINGS="$OUT/settings.cfg" VU_DISCOVER_PORT="${VU_DISCOVER_PORT:-47099}" SGW_BUILD=rel1
if [ "$MODE" = app ]; then HM="VU_NET_APP=26"; JM="VU_NET_APP=24"; else HM="VU_INPUT_RUN=1500 VU_NET_WAIT=20"; JM="VU_INPUT_RUN=1300"; fi
HS="$HERE/host_script.txt"; JS_="$HERE/join_script.txt"
if [ -n "${PICK:-}" ]; then HS="$HERE/host_pick.txt"; JS_="$HERE/join_pick.txt"; HM="$HM VU_PICK_TEST=match"
  [ "$PICK" = 2PAD ] && JS_="$HERE/join_pick2pad.txt"
  [ "$MODE" = app ] && printf "[controls]\nlocal_groups=4\n" >> "$OUT/settings.cfg"
fi
if [ -n "${PICK:-}" ] && [ "$MODE" = app ]; then awk '/^[0-9]/ { $1 += 700 } { print }' "$HS" > "$OUT/host_shift.txt"; HS="$OUT/host_shift.txt"; fi
if [ -n "${PICK:-}" ] && [ "$MODE" = app ]; then awk '/^[0-9]/ && $1 >= 600 { $1 += 1300 } { print }' "$JS_" > "$OUT/join_shift.txt"; JS_="$OUT/join_shift.txt"; fi
if [ "$MODE" = app ]; then sed 's/pad 0/pad 3/' "$HS" > "$OUT/host_script.txt"; sed 's/pad 0/pad 3/' "$JS_" > "$OUT/join_script.txt"; HS="$OUT/host_script.txt"; JS_="$OUT/join_script.txt"; fi
[ "$LOSS" != 0 ] && export VU_NET_LOSS="$LOSS"
env $HM VU_INPUT_SCRIPT="$HS" VU_NET_TRACE="$OUT/host.trace" timeout -k 5 120 "$BIN" --host=$PORT --name=Hosta > "$OUT/host.log" 2>&1 &
HP=$!
sleep "${HOST_HEAD_START:-3}"
env $JM ${JB:+SGW_BUILD=$JB} VU_INPUT_SCRIPT="$JS_" VU_NET_TRACE="$OUT/join.trace" timeout -k 5 120 "$BIN" --join=$ADDR:$PORT --name=Joiner > "$OUT/join.log" 2>&1
JS=$?
wait $HP
echo "joiner exit $JS"

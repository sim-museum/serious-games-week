#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -e
out=tools/godot/corpus/stage_trace.txt
tmp=$(mktemp -d)
: > "$out"
for c in "demo 1 0" "demo 2 1" "demo 3 -1" "intro 1 0" "intro 2 1" "intro 3 -1" "intro 4 0"; do
  set -- $c
  timeout -k 5 600 godot --headless --path .. --script rust/tools/godot/stage_trace.gd -- $1 $2 $3 12000 "$tmp/h.txt" > "$tmp/log.txt" 2>&1
  grep -a "^stage_trace" "$tmp/log.txt"
  echo "case $1 $2 $3" >> "$out"
  cat "$tmp/h.txt" >> "$out"
done
rm -rf "$tmp"

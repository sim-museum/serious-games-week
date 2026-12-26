#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
a="$1"; b="$2"; ks="${KEEP:-0}"
na=$(grep -a -c '^\[shash\]' "$a"); nb=$(grep -a -c '^\[shash\]' "$b"); n=$(( na < nb ? na : nb ))
filt() {
  grep -a -E '^\[(shac|shmo|shash)\] f=' "$1" | awk -v n="$n" -v ks="$ks" '
    { split($2, t, "="); if (t[2] + 0 > n) next }
    /^\[shmo\]/ { if (!ks && ($3 == "id=15425" || $3 == "id=15426")) next; sub(/ wp=[^ ]*$/, ""); print; next }
    /^\[shash\]/ { sub(/ mob=[^ ]*/, ""); if (!ks) sub(/ rnd=.*$/, ""); print; next }
    { print }'
}
ta=$(mktemp); tb=$(mktemp)
filt "$a" > "$ta"; filt "$b" > "$tb"
la=$(wc -l < "$ta"); ha=$(md5sum < "$ta" | cut -c1-12); hb=$(md5sum < "$tb" | cut -c1-12)
if cmp -s "$ta" "$tb"; then echo "IDENTICAL over $n ticks ($la lines, md5 $ha)"; rc=0
else echo "DIFFER over $n ticks: md5 $ha vs $hb; first difference:"; diff "$ta" "$tb" | head -6; rc=1; fi
rm -f "$ta" "$tb"; exit $rc

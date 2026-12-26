#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -euo pipefail
home=${HOME:?HOME not set}
roots=("$home/.config/sgw")
for g in "Poker" "Kramnik Chess" "Go" "Bridge" "Sim Racing" "Flight Sim"; do roots+=("$home/sgw/$g"); done

snap() {
    local r
    for r in "${roots[@]}"; do
        if [ -e "$r" ]; then
            find "$r" -printf '%p\t%y\t%s\t%T@\n' 2>/dev/null || true
        fi
    done | LC_ALL=C sort
}

cmd=${1:-}; file=${2:-}
[ -n "$cmd" ] && [ -n "$file" ] || { echo "usage: $0 before|after FILE" >&2; exit 2; }
case "$cmd" in
before)
    snap > "$file"
    echo "fingerprint: $(wc -l < "$file") entries under ${#roots[@]} watched folders -> $file"
    ;;
after)
    [ -f "$file" ] || { echo "no fingerprint $file" >&2; exit 2; }
    now=$(mktemp); trap 'rm -f "$now"' EXIT
    snap > "$now"
    LC_ALL=C awk -F'\t' '
        FILENAME == ARGV[1] { old[$1] = $2 "\t" $3 "\t" $4; next }
        { seen[$1] = 1
          if (!($1 in old)) { print "created\t" $1; n++ }
          else if (old[$1] != $2 "\t" $3 "\t" $4) {
              split(old[$1], o, "\t"); print "changed\t" $1 "\t(size " o[2] " -> " $3 ", mtime " o[3] " -> " $4 ")"; n++ } }
        END { for (p in old) if (!(p in seen)) { print "removed\t" p; n++ }
              printf "fingerprint: %d difference(s)\n", n + 0; exit (n > 0) }
    ' "$file" "$now"
    ;;
*) echo "usage: $0 before|after FILE" >&2; exit 2 ;;
esac

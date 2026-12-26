#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
. "$(dirname "${BASH_SOURCE[0]}")/bob_screen_guard.sh"
set -u
cd "$(dirname "$0")/.." || exit 1
NINJA=build/build.ninja
[ -f "$NINJA" ] || { echo "no $NINJA -- configure the build first (it is the oracle here)"; exit 2; }

live=$(mktemp); pend=$(mktemp)
grep -ao '[A-Za-z0-9_./-]*\.[Cc][Pp][Pp]' "$NINJA" | xargs -r -n1 basename | sort -u > "$live"
for _ in 1 2 3 4 5; do
    : > "$pend"
    while read -r b; do
        f=$(find SRC -name "$b" -type f | head -1); [ -n "$f" ] || continue
        grep -ao '#include[[:space:]]*"[^"]*\.[Cc][Pp][Pp]"' "$f" 2>/dev/null |
            sed 's/.*"\(.*\)"/\1/; s|.*[\\/]||' >> "$pend"
    done < "$live"
    sort -u "$pend" "$live" -o "$pend".all 2>/dev/null
    if cmp -s "$pend".all "$live"; then break; fi
    mv "$pend".all "$live"
done

dead=0; twins=0
while read -r f; do
    b=$(basename "$f")
    if ! grep -qxF "$b" "$live"; then
        t=0
        for o in $(find SRC -iname "$b" -type f); do
            [ "$o" = "$f" ] && continue
            grep -qxF "$(basename "$o")" "$live" && t=1
        done
        if [ "$t" -eq 1 ]; then twins=$((twins+1)); mark="DEAD+twin"; else mark="DEAD     "; fi
        printf '  %s  %-46s %8d bytes\n' "$mark" "$f" "$(stat -c%s "$f")"
        dead=$((dead+1))
    fi
done < <(find SRC -name "*.[cC][pP][pP]" -type f | sort)
tot=$(find SRC -name "*.[cC][pP][pP]" -type f | wc -l)
rm -f "$live" "$pend" "$pend".all
echo "----------------------------------------"
echo "$dead of $tot source file(s) are not compiled."
echo "  $twins of them have a SAME-NAME COMPILED twin -- a grep on those reads frozen import-era code."
echo "  The rest are not built in ANY copy: whole subsystems this port replaced. A doc naming one"
echo "  (e.g. RLISTBOX.CPP) points at nothing live -- the real listbox is SRC/RLISTBOX/bob_ole.cpp."
echo "They match every grep over SRC/. Do not read them as current, and do not cross-port from them."

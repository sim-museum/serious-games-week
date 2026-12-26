#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -u
ROOT="${ROOT:-/home/user/bob}"
cd "$ROOT"
GAME="SRC/MFC SRC/RBUTTON SRC/RCOMBO SRC/RLISTBOX SRC/RSTATIC SRC/RSCRLBAR SRC/REDTBT SRC/REDIT SRC/RRADIO SRC/RSPINBUT SRC/MSCTLBR"
GAME=$(for d in $GAME; do [ -d "$d" ] && printf '%s ' "$d"; done)

printf '  %-18s %4s %5s %s\n' message reg impl delivery
undelivered=0; total=0
for m in $(grep -a -o '#define ON_WM_[A-Z_]*()' SRC/compat/afxwin.h | sed 's/#define ON_WM_//; s/()//' | sort -u); do
    bare=$(echo "$m" | tr -d '_')
    reg=$(grep -a -r -o "ON_WM_${m}()" $GAME 2>/dev/null | wc -l)
    imp=$(grep -a -r -o -i "::On${bare}[[:space:]]*(" $GAME 2>/dev/null | wc -l)
    [ "$reg" -eq 0 ] && [ "$imp" -eq 0 ] && continue
    total=$((total+1))
    deliv=$(grep -a -r -n -i "[->.]On${bare}[[:space:]]*(" SRC/ --include=*.cpp --include=*.CPP --include=*.h 2>/dev/null \
            | grep -av -i "::On${bare}" | grep -av -i "this->On${bare}" \
            | grep -av ':[^:]*:[[:space:]]*//' \
            | grep -aE '(^|/)(bob_|ma_)[^/]*:|^SRC/compat/' | wc -l)
    if [ "$deliv" -eq 0 ]; then
        printf '  %-18s %4d %5d  NEVER DELIVERED\n' "$m" "$reg" "$imp"
        undelivered=$((undelivered+1))
    else
        printf '  %-18s %4d %5d  delivered (%d site(s))\n' "$m" "$reg" "$imp" "$deliv"
    fi
done
echo "  ----------------------------------------"
echo "  $undelivered of $total registered messages are never delivered by the port."
echo "  Not all are defects -- the port replaces some (painting) in its own layer."
echo "  Triage against what the port re-implements before filing any of them."

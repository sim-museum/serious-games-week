#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -u
NAME="$1"; SECS="$2"; SCRIPT="$3"
export WINTOOLS="$(cd "$(dirname "$(readlink -f "$0")")" && pwd)"
export WINRUN="$(mkdir -p "${WINRUN:-winrun}" && readlink -f "${WINRUN:-winrun}")"
B=$WINRUN; T=$WINTOOLS
RT="$B/rt-$NAME"; rm -rf "$RT"; mkdir -p "$RT"; chmod 700 "$RT"
export HOME=$B/winehome WINEPREFIX=$B/wineprefix WINEARCH=win64 WINEDEBUG=${WINEDEBUG:--all} WINEDLLOVERRIDES="mscoree,mshtml="
export SHOTS=$B/shots LOG="$B/logs/$NAME.log"; mkdir -p "$B/logs"; : > "$LOG"
env -u WAYLAND_DISPLAY -u DISPLAY XDG_RUNTIME_DIR="$RT" SECS="$SECS" SCRIPT="$SCRIPT" \
  timeout $((SECS + 600)) gamescope --backend headless -W ${GS_W:-1920} -H ${GS_H:-1080} -- bash -c '
    shot() { python3 $WINTOOLS/xwingrab.py "$SHOTS/$1.png" "${2:-}" >> "$LOG" 2>&1; }
    wins() { xwininfo -root -tree 2>/dev/null | grep -E "^\s+0x[0-9a-f]+ \"" | grep -v "has no name" >> "$LOG"; }
    key() { xdotool "$@"; }
    click() { xdotool mousemove $(($1-6)) $(($2-6)); sleep 0.2; xdotool mousemove "$1" "$2"; sleep 0.4; xdotool mousedown 1; sleep 0.15; xdotool mouseup 1; }
    echo "DISPLAY=$DISPLAY" >> "$LOG"
    source "$SCRIPT"
    /usr/lib/x86_64-linux-gnu/wine/wineserver -k 2>/dev/null; sleep 1
  ' 2> >(grep --line-buffered -avE '^\[gamescope\]|xkbcomp|^> Warning|^>  |Errors from xkbcomp' >> "$LOG")
WINEPREFIX=$B/wineprefix /usr/lib/x86_64-linux-gnu/wine/wineserver -k 2>/dev/null
rm -rf "$RT"
cat "$LOG" | tail -40

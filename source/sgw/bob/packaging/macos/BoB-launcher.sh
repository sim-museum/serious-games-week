#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -u

HERE="$(cd "$(dirname "$0")" && pwd)"
RES="$(cd "$HERE/../Resources" && pwd)"
ENGINE="$HERE/bob"
DOMAIN=org.rowanport.BattleOfBritain
SUPPORT="$HOME/Library/Application Support/Battle of Britain"
LOGDIR="$HOME/Library/Logs/Battle of Britain"
SUB="Program Files/Rowan Software/Battle Of Britain"

alert() {
    /usr/bin/osascript -e "display alert \"Battle of Britain\" message \"$1\" as critical" >/dev/null 2>&1 || echo "Battle of Britain: $1" >&2
}
is_gamedir() { [ -n "$1" ] && { [ -f "$1/bob.exe" ] || [ -f "$1/BOB.EXE" ] || [ -f "$1/bdg.txt" ]; }; }
looks_like_data() { [ -n "$1" ] && { [ -d "$1/$SUB" ] || is_gamedir "$1"; }; }

DATA="${BOB_DATA_DIR:-}"
looks_like_data "$DATA" || DATA="$(/usr/bin/defaults read "$DOMAIN" DataDir 2>/dev/null || true)"
looks_like_data "$DATA" || DATA="$SUPPORT/drive_c"
if ! looks_like_data "$DATA"; then
    DATA="$(/usr/bin/osascript -e 'POSIX path of (choose folder with prompt "Choose your Battle of Britain data: the Wine drive_c folder or the game folder itself (the one with bob.exe):")' 2>/dev/null || true)"
    DATA="${DATA%/}"
    if ! looks_like_data "$DATA"; then
        alert "No Battle of Britain data found. Copy your drive_c folder to ~/Library/Application Support/Battle of Britain/drive_c, or start the app again and choose it."
        exit 1
    fi
    /usr/bin/defaults write "$DOMAIN" DataDir "$DATA"
fi

if [ -d "$DATA/$SUB" ]; then
    DRIVE_C="$DATA"
else
    DRIVE_C="$SUPPORT/linked-drive_c"
    mkdir -p "$DRIVE_C/Program Files/Rowan Software"
    ln -sfn "$DATA" "$DRIVE_C/$SUB"
fi
GAMEDIR="$DRIVE_C/$SUB"
if [ ! -w "$GAMEDIR" ]; then
    alert "The game folder is not writable (saves and settings live there): $GAMEDIR"
    exit 1
fi

[ -z "${BOB_SOUNDFONT:-}" ] && [ -f "$SUPPORT/default.sf2" ] && export BOB_SOUNDFONT="$SUPPORT/default.sf2"
export BOB_DRIVE_C="$DRIVE_C"
export BOB_RC_DIR="${BOB_RC_DIR:-$RES/rc/SRC}"

mkdir -p "$LOGDIR"
[ -f "$LOGDIR/bob.log" ] && mv -f "$LOGDIR/bob.log" "$LOGDIR/bob.prev.log"

ARGS=()
for a in "$@"; do
    case "$a" in -psn_*) ;; *) ARGS+=("$a") ;; esac
done

cd "$GAMEDIR" || exit 1
exec "$ENGINE" ${ARGS[@]+"${ARGS[@]}"} >"$LOGDIR/bob.log" 2>&1

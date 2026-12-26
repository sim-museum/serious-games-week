# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
BOB_REAL_DC="${BOB_REAL_DC:-/home/user/sgl/TUE/BattleOfBritain/WP/drive_c}"
if [ -z "${BOB_DRIVE_C:-}" ]; then
    _scr="${BOB_SCRATCH_DIR:-/tmp/bob_scratch_$$}"
    if bash "$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)/bob_scratch_gamedir.sh" \
            "$BOB_REAL_DC" "$_scr" >/dev/null 2>&1; then
        export BOB_DRIVE_C="$_scr"
        GD="$_scr/Program Files/Rowan Software/Battle Of Britain"
        echo "  [scratch] writing gate -> $_scr (player's tree untouched; set BOB_DRIVE_C to override)"
        if [ -z "${BOB_KEEP_SCRATCH:-}" ]; then
            trap 'rm -rf "'"$_scr"'" 2>/dev/null' EXIT
        fi
    else
        echo "  [scratch] BUILD FAILED -- refusing to run against the player's directory." >&2
        echo "            Set BOB_DRIVE_C explicitly if that is really what you want." >&2
        exit 2
    fi
fi

export BOB_WINDOW_DISPLAY="${BOB_WINDOW_DISPLAY:-1}"

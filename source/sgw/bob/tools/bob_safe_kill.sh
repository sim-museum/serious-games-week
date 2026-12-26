# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
BOB_PRE_PIDS=""
BOB_SNAPSHOT_TAKEN=0

bob_snapshot_pids() {
    BOB_PRE_PIDS=" $(pgrep -x bob 2>/dev/null | tr '\n' ' ') "
    BOB_SNAPSHOT_TAKEN=1
    case "$BOB_PRE_PIDS" in
        *[0-9]*) echo "  [safe-kill] $(echo $BOB_PRE_PIDS | wc -w) bob process(es) already running -- they will NOT be killed" ;;
    esac
}

bob_kill_new() {
    if [ "$BOB_SNAPSHOT_TAKEN" != "1" ]; then
        echo "  [safe-kill] no snapshot taken -- refusing to kill any bob (see tools/bob_safe_kill.sh)" >&2
        return 0
    fi
    local p
    for p in $(pgrep -x bob 2>/dev/null); do
        case "$BOB_PRE_PIDS" in
            *" $p "*) continue ;;
        esac
        kill -9 "$p" 2>/dev/null
    done
}

export BOB_WINDOW_DISPLAY="${BOB_WINDOW_DISPLAY:-1}"

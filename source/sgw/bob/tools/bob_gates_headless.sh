#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
HERE=$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)
OUT="${1:?usage: bob_gates_headless.sh OUTDIR}"; mkdir -p "$OUT"
RT="$(cd "$OUT" && pwd)/headless-rt"; rm -rf "$RT"; mkdir -p "$RT"; chmod 700 "$RT"
rm -f "$RT.rc"
env -u WAYLAND_DISPLAY -u DISPLAY XDG_RUNTIME_DIR="$RT" BOB_GATES_IN_CAGE=1 BOB_HEADLESS_RC="$RT.rc" \
    gamescope --backend headless -W "${BOB_HEADLESS_W:-1920}" -H "${BOB_HEADLESS_H:-1080}" -- \
    bash -c 'bash "$0/bob_gates.sh" "$@"; echo $? > "$BOB_HEADLESS_RC"' "$HERE" "$@" \
    2> >(grep -avE '^\[gamescope\]|xkbcomp|^> Warning|^>  ' >&2)
rc=$(cat "$RT.rc" 2>/dev/null); rc=${rc:-99}
rm -rf "$RT" "$RT.rc"
[ "$rc" = 99 ] && echo "### HEADLESS: the suite never reported an exit code (compositor failed?)" >&2
exit "$rc"

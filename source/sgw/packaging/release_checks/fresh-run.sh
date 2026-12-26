#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -u
HERE="$(cd "$(dirname "$(readlink -f "$0")")" && pwd)"; SGW="$(cd "$HERE/../.." && pwd)"
R="$(readlink -f "${REL:-.}")"; P="${1:?pre|days DAY...}"; shift
IMG="${FRESH_IMAGE:-$(ls -t "$R"/SeriousGamesWeek-x86_64-*.AppImage 2>/dev/null | head -1)}"
[ -f "$IMG" ] || { echo "fresh-run: no AppImage in $R (set FRESH_IMAGE)" >&2; exit 2; }
mkdir -p "$R/fresh-home" && cp "$HERE/fresh-check.sh" "$R/fresh-home/fresh-check.sh"
RT="${TMPDIR:-/tmp}/sgw-rt-fresh-$$"
run() {
  rm -rf "$RT"; mkdir -p "$RT"; chmod 700 "$RT"
  env -u WAYLAND_DISPLAY -u DISPLAY XDG_RUNTIME_DIR="$RT" WLR_BACKENDS=headless WLR_RENDERER=gles2 WLR_HEADLESS_OUTPUTS=1 \
    FRESH_IMAGE="$IMG" FRESH_HOME="$R/fresh-home" FRESH_REUSE=1 \
    FRESH_SHELL="$2" timeout 3600 cage -- "$SGW/packaging/fresh_test.sh" > "$R/fresh-$1.log" 2>&1
  echo "fresh $1 rc=$? $(date +%T)"
  rm -rf "$RT"
}
if [ "$P" = pre ]; then run pre 'bash "$HOME/fresh-check.sh" pre'; else for d in "$@"; do run "$d" "DAYS=$d bash \"\$HOME/fresh-check.sh\" days"; done; fi

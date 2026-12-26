#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SRC="${1:-$HERE/../../INSTALL/nibbler-2.5.3-linux}"
DST="$HERE/nibbler-kramnik"
[ -x "$SRC/nibbler" ] || { echo "no Nibbler release at $SRC" >&2; exit 1; }
rm -rf "${DST:?}"
cp -a "$SRC" "$DST"
patch -s -d "$DST" -p1 < "$HERE/nibbler-kramnik.patch"
echo "made $DST (engine: $HERE/lc0-kramnik)"

#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
TAG=v0.32.1
SRC="${LC0_SRC:-$HERE/lc0}"
[ -d "$SRC/.git" ] || git clone -q https://github.com/LeelaChessZero/lc0.git "$SRC"
cd "$SRC"
git checkout -q -f "$TAG"
git clean -fdq -e build
git apply "$HERE/lc0-kramnik.patch"
meson setup build/kramnik --reconfigure --buildtype release -Dgtest=false -Dcpp_args=-DLC0_KRAMNIK \
  -Dopencl=false -Dcudnn=false -Dplain_cuda=false -Ddx=false -Donednn=false > "$HERE/build_lc0.log" 2>&1
ninja -C build/kramnik -j"${JOBS:-$(nproc)}" >> "$HERE/build_lc0.log" 2>&1
cp build/kramnik/lc0 "$HERE/lc0-kramnik"
git checkout -q -- .
echo "built $HERE/lc0-kramnik"

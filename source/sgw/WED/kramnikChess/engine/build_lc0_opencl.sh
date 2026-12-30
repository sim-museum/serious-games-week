#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -euo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
TAG=v0.32.1
KHRONOS=v2025.07.22
SRC="${LC0_SRC:-$HERE/lc0}"
SDK="$HERE/opencl-sdk"
mkdir -p "$SDK/include/CL" "$SDK/lib"
if [ ! -f "$SDK/include/CL/opencl.hpp" ]; then
  for repo in OpenCL-Headers OpenCL-CLHPP; do
    rm -rf "$SDK/$repo"
    git -c advice.detachedHead=false clone -q --depth 1 -b "$KHRONOS" "https://github.com/KhronosGroup/$repo.git" "$SDK/$repo"
  done
  cp "$SDK"/OpenCL-Headers/CL/*.h "$SDK/include/CL/"
  cp "$SDK/OpenCL-CLHPP/include/CL/opencl.hpp" "$SDK/include/CL/"
fi
LOADER="$(ldconfig -p | awk '/libOpenCL\.so\.1 .*x86-64/ {print $NF; exit}')"
[ -n "$LOADER" ] || { echo "No OpenCL loader (libOpenCL.so.1): sudo apt install ocl-icd-libopencl1" >&2; exit 1; }
ln -sf "$LOADER" "$SDK/lib/libOpenCL.so"
[ -d "$SRC/.git" ] || git clone -q https://github.com/LeelaChessZero/lc0.git "$SRC"
cd "$SRC"
git checkout -q -f "$TAG"
git clean -fdq -e build
git apply "$HERE/lc0-kramnik.patch"
meson setup build/kramnik-opencl --reconfigure --buildtype release -Dgtest=false -Dcpp_args=-DLC0_KRAMNIK \
  -Dopencl=true -Dopencl_include="$SDK/include" -Dopencl_libdirs="$SDK/lib" \
  -Dcudnn=false -Dplain_cuda=false -Ddx=false -Donednn=false > "$HERE/build_lc0_opencl.log" 2>&1
ninja -C build/kramnik-opencl -j"${JOBS:-$(nproc)}" >> "$HERE/build_lc0_opencl.log" 2>&1
cp build/kramnik-opencl/lc0 "$HERE/lc0-kramnik-opencl"
git checkout -q -- .
echo "built $HERE/lc0-kramnik-opencl"
(cd "$HERE/.." && python3 -m kramnikchess.lc0_backend --warm) || true

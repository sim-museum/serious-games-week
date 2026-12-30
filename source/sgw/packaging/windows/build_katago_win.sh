#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -euo pipefail
SGW="$(cd "$(dirname "$(readlink -f "$0")")/../.." && pwd)"
DATA="${SGW_DATA:-$SGW}"
WORK="${WORK:-$SGW/out/katago-win}"
KATAGO_TAG=v1.16.4
KATAGO_GIT="${KATAGO_GIT:-$HOME/src/KataGo}"
[ -d "$KATAGO_GIT/.git" ] || KATAGO_GIT=https://github.com/lightvector/KataGo
EIGEN_DIR="${EIGEN_DIR:-/usr/include/eigen3}"
ZLIB_VER=1.3.1 ZLIB_SHA=9a93b2b7dfdac77ceba5a558a580e74667dd6fede4585b91eefb60f03b72df23
CLH_VER=v2024.10.24 CLH_SHA=159f2a550592bae49859fee83d372acd152328fdf95c0dcd8b9409f8fad5db93
JOBS="${JOBS:-8}"
T="$WORK/katago-win"
say() { printf '\n>> %s  (%s)\n' "$*" "$(date +%T)"; }
need() { command -v "$1" >/dev/null || { echo "missing tool: $1" >&2; exit 2; }; }

step_fetch() {
  say "fetch: KataGo $KATAGO_TAG ($KATAGO_GIT), zlib $ZLIB_VER, OpenCL-Headers $CLH_VER"
  mkdir -p "$WORK/dl" "$WORK/src"
  [ -d "$WORK/src/KataGo/.git" ] || git clone -q --branch "$KATAGO_TAG" "$KATAGO_GIT" "$WORK/src/KataGo"
  local f
  f="$WORK/dl/zlib-$ZLIB_VER.tar.gz"
  [ -s "$f" ] || curl -fsSL -o "$f" "https://github.com/madler/zlib/releases/download/v$ZLIB_VER/zlib-$ZLIB_VER.tar.gz"
  echo "$ZLIB_SHA  $f" | sha256sum -c --quiet
  f="$WORK/dl/OpenCL-Headers-$CLH_VER.tar.gz"
  [ -s "$f" ] || curl -fsSL -o "$f" "https://github.com/KhronosGroup/OpenCL-Headers/archive/refs/tags/$CLH_VER.tar.gz"
  echo "$CLH_SHA  $f" | sha256sum -c --quiet
  rm -rf "$WORK/src/zlib" "$WORK/src/clh"; mkdir -p "$WORK/src/zlib" "$WORK/src/clh"
  tar -xzf "$WORK/dl/zlib-$ZLIB_VER.tar.gz" -C "$WORK/src/zlib" --strip-components=1
  tar -xzf "$WORK/dl/OpenCL-Headers-$CLH_VER.tar.gz" -C "$WORK/src/clh" --strip-components=1
  [ -f "$EIGEN_DIR/Eigen/Core" ] || { echo "no Eigen headers in $EIGEN_DIR (set EIGEN_DIR)" >&2; exit 2; }
}

step_zlib() {
  say "zlib: static libz.a for MinGW-w64"
  need x86_64-w64-mingw32-gcc
  ( cd "$WORK/src/zlib" && make -s -f win32/Makefile.gcc PREFIX=x86_64-w64-mingw32- CFLAGS="-O3" clean >/dev/null 2>&1 || true
    make -s -f win32/Makefile.gcc PREFIX=x86_64-w64-mingw32- CFLAGS="-O3" libz.a >/dev/null )
  mkdir -p "$WORK/deps/zlib/include" "$WORK/deps/zlib/lib"
  cp "$WORK/src/zlib/zlib.h" "$WORK/src/zlib/zconf.h" "$WORK/deps/zlib/include/"
  cp "$WORK/src/zlib/libz.a" "$WORK/deps/zlib/lib/"
}

step_opencl() {
  say "opencl: Khronos headers and an import library for OpenCL.dll"
  local D="$WORK/deps/opencl"; rm -rf "$D"; mkdir -p "$D/include" "$D/lib"
  cp -r "$WORK/src/clh/CL" "$D/include/"
  { echo "LIBRARY OpenCL.dll"; echo "EXPORTS"; grep -ohE '^cl[A-Z][A-Za-z0-9]+\(' "$WORK/src/clh/CL/cl.h" | tr -d '(' | sort -u; } > "$D/OpenCL.def"
  x86_64-w64-mingw32-dlltool -d "$D/OpenCL.def" -l "$D/lib/libOpenCL.a" -D OpenCL.dll
}

toolchain() {
  cat > "$WORK/toolchain-mingw64.cmake" <<'EOF'
set(CMAKE_SYSTEM_NAME Windows)
set(CMAKE_SYSTEM_PROCESSOR x86_64)
set(CMAKE_C_COMPILER x86_64-w64-mingw32-gcc-posix)
set(CMAKE_CXX_COMPILER x86_64-w64-mingw32-g++-posix)
set(CMAKE_RC_COMPILER x86_64-w64-mingw32-windres)
set(CMAKE_FIND_ROOT_PATH /usr/x86_64-w64-mingw32)
set(CMAKE_FIND_ROOT_PATH_MODE_PROGRAM NEVER)
set(CMAKE_FIND_ROOT_PATH_MODE_LIBRARY ONLY)
set(CMAKE_FIND_ROOT_PATH_MODE_INCLUDE ONLY)
EOF
}

build() {
  local name="$1" backend="$2" avx2="$3" B="$WORK/build/$1"
  say "build: $name ($backend, AVX2=$avx2)"
  need x86_64-w64-mingw32-g++-posix; need cmake
  local free; free="$(df -BG --output=avail "$WORK" | tail -1 | tr -dc 0-9)"
  [ "${free:-0}" -ge 50 ] || { echo "only ${free} GB free under $WORK (50 GB needed)" >&2; exit 2; }
  toolchain; rm -rf "$B"; mkdir -p "$B"
  local extra=()
  [ "$backend" = EIGEN ] && extra+=("-DEIGEN3_INCLUDE_DIRS=$EIGEN_DIR")
  [ "$backend" = OPENCL ] && extra+=("-DOpenCL_INCLUDE_DIR=$WORK/deps/opencl/include" "-DOpenCL_LIBRARY=$WORK/deps/opencl/lib/libOpenCL.a")
  ( cd "$B" && cmake "$WORK/src/KataGo/cpp" -DCMAKE_TOOLCHAIN_FILE="$WORK/toolchain-mingw64.cmake" -DCMAKE_BUILD_TYPE=Release \
      -DUSE_BACKEND="$backend" -DUSE_AVX2="$avx2" \
      -DZLIB_INCLUDE_DIR="$WORK/deps/zlib/include" -DZLIB_LIBRARY="$WORK/deps/zlib/lib/libz.a" \
      -DCMAKE_CXX_FLAGS="-Wa,-muse-unaligned-vector-move -w -ffile-prefix-map=$WORK=/build -ffile-prefix-map=$HOME=/home/user" \
      -DCMAKE_EXE_LINKER_FLAGS="-static-libgcc -static-libstdc++ -Wl,--stack,8388608" "${extra[@]}" > cmake.log 2>&1 \
    || { tail -30 cmake.log; exit 1; }
    nice make -j"$JOBS" katago > make.log 2>&1 || { grep -m20 -iE 'error' make.log; exit 1; } )
  ls -la "$B/katago.exe"
}
step_eigen-avx2() { build eigen-avx2 EIGEN 1; }
step_eigen-sse() { build eigen-sse EIGEN 0; }
step_opencl-exe() { build opencl OPENCL 0; }

crlf() { sed 's/\r$//; s/$/\r/' "$1" > "$2"; }

step_tree() {
  say "tree: $T"
  rm -rf "$T"; mkdir -p "$T/THU/katago" "$T/THU/katago-cpu" "$T/doc/katago"
  install -m 755 "$WORK/build/eigen-avx2/katago.exe" "$T/THU/katago-cpu/katago.exe"
  [ -f "$WORK/build/eigen-sse/katago.exe" ] && install -m 755 "$WORK/build/eigen-sse/katago.exe" "$T/THU/katago-cpu/katago-noavx2.exe"
  [ -f "$WORK/build/opencl/katago.exe" ] && install -m 755 "$WORK/build/opencl/katago.exe" "$T/THU/katago/katago.exe"
  install -m 644 "$DATA/THU/katago/main_model.bin.gz" "$DATA/THU/katago/b18c384nbt-humanv0.bin.gz" "$T/THU/katago/"
  crlf "$WORK/src/KataGo/cpp/configs/analysis_example.cfg" "$T/THU/katago/analysis_example.cfg"
  crlf "$WORK/src/KataGo/cpp/configs/gtp_example.cfg" "$T/THU/katago/default_gtp.cfg"
  local S="$WORK/src/KataGo" D="$T/doc/katago"
  crlf "$S/LICENSE" "$D/LICENSE-KataGo.txt"
  crlf "$S/CONTRIBUTORS" "$D/CONTRIBUTORS.txt"
  crlf "$SGW/packaging/windows/katago/LICENSE-KataGo-networks.txt" "$D/LICENSE-KataGo-networks.txt"
  crlf "$WORK/src/zlib/LICENSE" "$D/LICENSE-zlib.txt"
  crlf "$WORK/src/clh/LICENSE" "$D/LICENSE-OpenCL-Headers.txt"
  crlf "$EIGEN_DIR/../../share/doc/libeigen3-dev/copyright" "$D/LICENSE-Eigen.txt" 2>/dev/null \
    || curl -fsSL https://www.mozilla.org/media/MPL/2.0/index.f75d2927d3c1.txt | sed 's/$/\r/' > "$D/LICENSE-Eigen.txt"
  local x; for x in clblast filesystem-1.5.8 half-2.2.0 mozilla-cacerts tclap-1.2.2; do
    local l; l="$(ls "$S/cpp/external/$x"/LICENSE* "$S/cpp/external/$x"/COPYING 2>/dev/null | head -1 || true)"
    [ -n "$l" ] && crlf "$l" "$D/LICENSE-$x.txt"
  done
  local rev; rev="$(git -C "$S" rev-parse HEAD)"
  sed "s/@REV@/$rev/; s/@ZLIB@/$ZLIB_VER/; s/@CLH@/$CLH_VER/" "$SGW/packaging/windows/katago/NOTICE.txt" | sed 's/$/\r/' > "$D/NOTICE.txt"
  du -sh "$T"; (cd "$T" && find . -type f | sort)
}

step_check() {
  say "check: every exe needs only Windows system DLLs"
  local e bad=0
  for e in "$T"/THU/katago-cpu/*.exe "$T"/THU/katago/*.exe; do
    [ -f "$e" ] || continue
    local dlls; dlls="$(x86_64-w64-mingw32-objdump -p "$e" | awk '/DLL Name/ {print $3}' | sort -u | tr '\n' ' ')"
    echo "   ${e#$T/}: $dlls"
    if tr ' ' '\n' <<<"$dlls" | grep -viE '^(kernel32|msvcrt|ws2_32|shlwapi|user32|advapi32|shell32|ole32|OpenCL|api-ms-win-.*)\.dll$' | grep -q .; then
      echo "   ^ needs a DLL beyond the system's" >&2; bad=1
    fi
  done
  return $bad
}

steps="${*:-fetch zlib opencl eigen-avx2 eigen-sse opencl-exe tree check}"
mkdir -p "$WORK"
for s in $steps; do "step_$s"; done
say "done: $steps"

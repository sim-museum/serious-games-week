#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -euo pipefail
SGW="$(cd "$(dirname "$(readlink -f "$0")")/../.." && pwd)"
K="${KRAMNIK_ENGINE_DIR:-${SGW_DATA:-$SGW}/WED/kramnikChess/engine}"
MAIA="${MAIA_DIR:-$(dirname "$(dirname "$K")")/INSTALL/maia_weights}"
[ -s "$K/build_engine.sh" ] || { echo "build_chess_engines: no $K/build_engine.sh: set SGW_DATA to the suite folder (or KRAMNIK_ENGINE_DIR)" >&2; exit 2; }
O="$(mkdir -p "${1:?usage: build_chess_engines.sh OUTDIR}" && cd "$1" && pwd)"
FSF_COMMIT=9f778da667f6e07dae1e85d3e2ea204fc6dee94d
LC0_TAG=v0.32.1
OPENBLAS=0.3.32
KHRONOS=v2025.07.22
JOBS="${JOBS:-16}"
say() { printf '>> %s  (%s)\n' "$*" "$(date +%T)"; }
die() { echo "build_chess_engines: $*" >&2; exit 1; }

grep -q "^COMMIT=$FSF_COMMIT" "$K/build_engine.sh" || die "$K/build_engine.sh builds another Fairy-Stockfish commit"
grep -q "^TAG=$LC0_TAG" "$K/build_lc0.sh" || die "$K/build_lc0.sh builds another lc0 tag"
for t in x86_64-w64-mingw32-gcc-posix x86_64-w64-mingw32-g++-posix x86_64-w64-mingw32-strip x86_64-w64-mingw32-dlltool \
         x86_64-w64-mingw32-objdump meson ninja git python3 curl; do
  command -v "$t" >/dev/null || die "missing tool: $t"
done
free="$(df -BG --output=avail "$O" | tail -1 | tr -dc 0-9)"
[ "${free:-0}" -ge 50 ] || die "only ${free} GB free under $O (50 GB needed)"
mkdir -p "$O"/{src,dl,logs,tools}
S="$O/src" L="$O/logs" B="$O/build"
mkdir -p "$B"

cat > "$O/tools/mingw64-cross.ini" <<'EOF'
[binaries]
c = 'x86_64-w64-mingw32-gcc-posix'
cpp = 'x86_64-w64-mingw32-g++-posix'
ar = 'x86_64-w64-mingw32-ar'
strip = 'x86_64-w64-mingw32-strip'
windres = 'x86_64-w64-mingw32-windres'

[built-in options]
cpp_link_args = ['-static', '-static-libgcc', '-static-libstdc++']
c_link_args = ['-static', '-static-libgcc']

[host_machine]
system = 'windows'
cpu_family = 'x86_64'
cpu = 'x86_64'
endian = 'little'
EOF

clone() {
  [ -d "$1/.git" ] && return 0
  if [ -d "$2/.git" ]; then git clone -q "$2" "$1"; else git clone -q "$3" "$1"; fi
}

say "Fairy-Stockfish $FSF_COMMIT + kramnik-selfcapture.patch"
clone "$S/Fairy-Stockfish" "$K/Fairy-Stockfish" https://github.com/fairy-stockfish/Fairy-Stockfish.git
( cd "$S/Fairy-Stockfish" && git fetch -q origin "$FSF_COMMIT" 2>/dev/null || true
  git checkout -q -f "$FSF_COMMIT" && git clean -fdq && git apply "$K/kramnik-selfcapture.patch"
  cd src && nice make -j"$JOBS" build ARCH=x86-64-modern COMP=mingw EXTRACXXFLAGS="-ffile-prefix-map=$O=/build -ffile-prefix-map=$HOME=/home/user" > "$L/fsf.log" 2>&1 )
install -m 755 "$S/Fairy-Stockfish/src/stockfish.exe" "$B/fairy-stockfish-kramnik.exe"

say "OpenBLAS $OPENBLAS (static, DYNAMIC_ARCH, no Fortran/LAPACK)"
if [ ! -s "$B/openblas/lib/libopenblas.a" ]; then
  [ -s "$O/dl/OpenBLAS-$OPENBLAS.tar.gz" ] || curl -fsSL -o "$O/dl/OpenBLAS-$OPENBLAS.tar.gz" \
      "https://github.com/OpenMathLib/OpenBLAS/releases/download/v$OPENBLAS/OpenBLAS-$OPENBLAS.tar.gz"
  rm -rf "$S/OpenBLAS-$OPENBLAS"; tar -C "$S" -xzf "$O/dl/OpenBLAS-$OPENBLAS.tar.gz"
  OB=(CC=x86_64-w64-mingw32-gcc-posix HOSTCC=gcc AR=x86_64-w64-mingw32-ar RANLIB=x86_64-w64-mingw32-ranlib OSNAME=WINNT
      NOFORTRAN=1 NO_LAPACK=1 NO_LAPACKE=1 C_LAPACK=0 BINARY=64 DYNAMIC_ARCH=1 TARGET=PRESCOTT USE_THREAD=1 NUM_THREADS=64
      NO_SHARED=1)
  ( cd "$S/OpenBLAS-$OPENBLAS" && nice make -j"$JOBS" "${OB[@]}" libs > "$L/openblas.log" 2>&1 \
      && make "${OB[@]}" PREFIX="$B/openblas" install > "$L/openblas-install.log" 2>&1 )
fi

say "lc0 $LC0_TAG + lc0-kramnik.patch"
LS="$S/lc0"
clone "$LS" "$K/lc0" https://github.com/LeelaChessZero/lc0.git
( cd "$LS" && git checkout -q -f "$LC0_TAG" && git clean -fdq -e build -e subprojects && git apply "$K/lc0-kramnik.patch"
  if [ -d "$K/lc0/libs/lczero-common/.git" ] || [ -f "$K/lc0/libs/lczero-common/.git" ]; then
    git config submodule.libs/lczero-common.url "$K/lc0/libs/lczero-common"
  fi
  git -c protocol.file.allow=always submodule update --init -q
  mkdir -p subprojects/packagecache
  [ -d "$K/lc0/subprojects/packagecache" ] && cp -n "$K/lc0/subprojects/packagecache"/* subprojects/packagecache/ || true
  grep -q 'directory = zlib-1.2.11' subprojects/zlib.wrap && meson wrap update zlib > /dev/null
  true )
CPPARGS="['-DLC0_KRAMNIK','-D_WIN32_WINNT=0x0A00','-DNTDDI_VERSION=0x0A000000','-ffile-prefix-map=$O=/build','-ffile-prefix-map=$HOME=/home/user']"
COMMON=(--cross-file "$O/tools/mingw64-cross.ini" --buildtype release --default-library=static -Dgtest=false
        "-Dcpp_args=$CPPARGS" -Dnative_arch=false -Dcudnn=false -Dplain_cuda=false -Ddx=false -Donednn=false -Donnx=false)
( cd "$LS" && rm -rf build/win-cpu && meson setup build/win-cpu "${COMMON[@]}" -Dopencl=false \
    -Dopenblas_include="$B/openblas/include" -Dopenblas_libdirs="$B/openblas/lib" > "$L/lc0-cpu.log" 2>&1 \
  && nice ninja -C build/win-cpu -j"$JOBS" >> "$L/lc0-cpu.log" 2>&1 ) || die "lc0 CPU build failed: $L/lc0-cpu.log"
grep -q 'Library openblas found: YES' "$L/lc0-cpu.log" || die "lc0 did not find the OpenBLAS built here"
install -m 755 "$LS/build/win-cpu/lc0.exe" "$B/lc0-kramnik.exe"

say "lc0 OpenCL (Khronos headers $KHRONOS, OpenCL.dll import library)"
CL="$B/opencl"
mkdir -p "$CL/include/CL" "$CL/lib"
if [ -s "$K/opencl-sdk/include/CL/opencl.hpp" ] && [ -s "$K/opencl-sdk/OpenCL-Headers/LICENSE" ]; then
  cp "$K"/opencl-sdk/include/CL/* "$CL/include/CL/"
  cp "$K/opencl-sdk/OpenCL-Headers/LICENSE" "$CL/LICENSE-OpenCL-Headers"
  cp "$K/opencl-sdk/OpenCL-CLHPP/LICENSE.txt" "$CL/LICENSE-OpenCL-CLHPP"
else
  for repo in OpenCL-Headers OpenCL-CLHPP; do
    rm -rf "$S/$repo"
    git -c advice.detachedHead=false clone -q --depth 1 -b "$KHRONOS" "https://github.com/KhronosGroup/$repo.git" "$S/$repo"
  done
  cp "$S"/OpenCL-Headers/CL/*.h "$S/OpenCL-CLHPP/include/CL/opencl.hpp" "$CL/include/CL/"
  cp "$S/OpenCL-Headers/LICENSE" "$CL/LICENSE-OpenCL-Headers"; cp "$S/OpenCL-CLHPP/LICENSE.txt" "$CL/LICENSE-OpenCL-CLHPP"
fi
python3 -I - "$CL/include/CL/cl.h" "$CL/lib/OpenCL.def" <<'EOF'
import re, sys
names = sorted(set(re.findall(r'CL_API_CALL\s+(cl[A-Za-z0-9_]+)\s*\(', open(sys.argv[1]).read())))
open(sys.argv[2], 'w').write('LIBRARY OpenCL.dll\nEXPORTS\n' + ''.join(f'    {n}\n' for n in names))
EOF
( cd "$CL/lib" && x86_64-w64-mingw32-dlltool -d OpenCL.def -l libOpenCL.dll.a -D OpenCL.dll )
( cd "$LS" && rm -rf build/win-opencl && meson setup build/win-opencl "${COMMON[@]}" -Dblas=false -Dopencl=true \
    -Dopencl_include="$CL/include" -Dopencl_libdirs="$CL/lib" > "$L/lc0-opencl.log" 2>&1 \
  && nice ninja -C build/win-opencl -j"$JOBS" >> "$L/lc0-opencl.log" 2>&1 ) || die "lc0 OpenCL build failed: $L/lc0-opencl.log"
install -m 755 "$LS/build/win-opencl/lc0.exe" "$B/lc0-kramnik-opencl.exe"

say "check: stripped, Windows DLLs only"
for e in fairy-stockfish-kramnik lc0-kramnik lc0-kramnik-opencl; do
  x86_64-w64-mingw32-strip "$B/$e.exe"
  dlls="$(x86_64-w64-mingw32-objdump -p "$B/$e.exe" | awk '/DLL Name:/ {print $3}' | sort -u | tr '\n' ' ')"
  extra="$(tr ' ' '\n' <<<"$dlls" | grep -viE '^(KERNEL32|msvcrt|ADVAPI32)\.dll$' | grep -v '^$' || true)"
  [ "$e" = lc0-kramnik-opencl ] && extra="$(grep -vix 'OpenCL.dll' <<<"$extra" || true)"
  [ -z "$extra" ] || die "$e.exe needs a DLL that Windows does not have: $extra"
  echo "   $e.exe  $(stat -c %s "$B/$e.exe") bytes  needs: $dlls"
done

say "add-on tree: $O/addon"
A="$O/addon"; ED="$A/WED/kramnikChess/engine" D="$A/doc/chess"
rm -rf "$A"; mkdir -p "$ED/nets" "$A/WED/INSTALL/maia_weights" "$D/source"
install -m 755 "$B"/{fairy-stockfish-kramnik,lc0-kramnik,lc0-kramnik-opencl}.exe "$ED/"
install -m 644 "$K/kramnik.ini" "$ED/"
install -m 644 "$K"/nets/kramnik-*.pb.gz "$ED/nets/"
ls "$MAIA"/maia-*.pb.gz >/dev/null 2>&1 || die "no Maia networks in $MAIA"
install -m 644 "$MAIA"/maia-*.pb.gz "$A/WED/INSTALL/maia_weights/"
install -m 644 "$S/Fairy-Stockfish/Copying.txt" "$D/LICENSE-Fairy-Stockfish-GPL-3.0.txt"
install -m 644 "$LS/COPYING" "$D/LICENSE-lc0-GPL-3.0.txt"
install -m 644 "$S/OpenBLAS-$OPENBLAS/LICENSE" "$D/LICENSE-OpenBLAS.txt"
zd="$(ls -d "$LS"/subprojects/zlib-*/ | head -1)"; install -m 644 "$zd/LICENSE" "$D/LICENSE-zlib.txt"
ad="$(ls -d "$LS"/subprojects/abseil-cpp-*/ | head -1)"; install -m 644 "$ad/LICENSE" "$D/LICENSE-abseil-Apache-2.0.txt"
ed="$(ls -d "$LS"/subprojects/eigen-*/ | head -1)"
for f in "$ed"/COPYING.*; do install -m 644 "$f" "$D/LICENSE-Eigen-$(basename "$f" | sed 's/^COPYING\.//').txt"; done
install -m 644 "$CL/LICENSE-OpenCL-Headers" "$D/LICENSE-OpenCL-Headers-Apache-2.0.txt"
install -m 644 "$CL/LICENSE-OpenCL-CLHPP" "$D/LICENSE-OpenCL-CLHPP.txt"
git -C "$S/Fairy-Stockfish" archive --prefix=Fairy-Stockfish/ -o "$D/source/Fairy-Stockfish-${FSF_COMMIT:0:7}.tar.gz" "$FSF_COMMIT"
git -C "$LS" archive --prefix=lc0/ -o "$D/source/lc0-$LC0_TAG.tar.gz" "$LC0_TAG"
git -C "$LS/libs/lczero-common" archive --prefix=lc0/libs/lczero-common/ -o "$D/source/lc0-$LC0_TAG-lczero-common.tar.gz" HEAD
install -m 644 "$K/kramnik-selfcapture.patch" "$K/lc0-kramnik.patch" "$D/source/"
install -m 644 "$LS/subprojects/zlib.wrap" "$D/source/lc0-zlib.wrap"
install -m 644 "$O/dl/OpenBLAS-$OPENBLAS.tar.gz" "$D/source/"
for f in "$LS"/subprojects/packagecache/*; do
  case "$(basename "$f")" in zlib*|abseil*|eigen*) install -m 644 "$f" "$D/source/";; esac
done
install -m 644 "$0" "$D/source/build_chess_engines.sh"
cat > "$D/NOTICE.txt" <<EOT
Kramnik Chess engines for Windows (WED\\kramnikChess\\engine)

fairy-stockfish-kramnik.exe
  Fairy-Stockfish (https://github.com/fairy-stockfish/Fairy-Stockfish), commit $FSF_COMMIT, changed for Kramnik
  chess by Serious Games Week (source\\kramnik-selfcapture.patch: self-capture, the Kramnik chess personalities).
  GNU General Public License version 3 (LICENSE-Fairy-Stockfish-GPL-3.0.txt).
lc0-kramnik.exe, lc0-kramnik-opencl.exe
  Leela Chess Zero (https://github.com/LeelaChessZero/lc0), $LC0_TAG, changed for Kramnik chess by Serious Games Week
  (source\\lc0-kramnik.patch, built with -DLC0_KRAMNIK). GNU General Public License version 3 with the lc0 additional
  permission in its source headers (LICENSE-lc0-GPL-3.0.txt).
  Statically linked: OpenBLAS $OPENBLAS (BSD 3-clause, LICENSE-OpenBLAS.txt; lc0-kramnik.exe only), zlib
  (LICENSE-zlib.txt), Abseil (Apache License 2.0), Eigen 3.4.0 (MPL 2.0 and the licences in LICENSE-Eigen-*), the C/C++
  runtime of MinGW-w64 GCC (GCC runtime library exception) and winpthreads. The OpenCL build uses the Khronos OpenCL
  headers (Apache License 2.0) and the OpenCL.dll of the graphics driver.
nets\\kramnik-*.pb.gz
  Kramnik chess networks made by Serious Games Week by fine-tuning Leela Chess Zero networks; each file names its licence:
  GPL-3.0-or-later.
WED\\INSTALL\\maia_weights\\maia-*.pb.gz
  Maia Chess networks (https://github.com/CSSLab/maia-chess), GNU General Public License version 3.

Source: the folder source\\ holds the complete corresponding source: the upstream source at the built commits, the two
patches, the sources of the libraries linked in, and build_chess_engines.sh, which cross-builds the exes on Linux with
MinGW-w64 (packaging\\windows\\build_chess_engines.sh of the Serious Games Week packaging).
EOT
cat > "$ED/README.txt" <<'EOT'
Kramnik Chess engines (used by sgw.exe chess; you do not start them yourself)

  fairy-stockfish-kramnik.exe   the computer opponents by rating and style, the analysis, the game viewer
  lc0-kramnik.exe               the neural-network opponents (Leela, Maia) on the processor
  lc0-kramnik-opencl.exe        the same on the graphics card, used when the card's driver offers OpenCL and a first
                                test search works (remembered in %LOCALAPPDATA%\Temp\kramnikChess\lc0_backends.json;
                                the card's tuning is kept in %LOCALAPPDATA%\Temp\kramnikChess\lc0)
  kramnik.ini                   the Kramnik chess rules for Fairy-Stockfish
  nets\                         the Kramnik chess networks

Licences and source: doc\chess in the Serious Games Week folder.
EOT
sed -i 's/$/\r/' "$ED/README.txt" "$D/NOTICE.txt"
[ -z "$(find "$A" -type l | head -1)" ] || die "symbolic links in $A"
du -sh "$A"; find "$A" -type f | sed "s#^$A/##" | sort > "$O/addon-files.txt"
say "done: $A ($(wc -l < "$O/addon-files.txt") files)"

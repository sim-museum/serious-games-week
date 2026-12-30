#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -euo pipefail
SGW="$(cd "$(dirname "$(readlink -f "$0")")/.." && pwd)"
OUT="${OUT:-$SGW/out}"
SRC="${HT_SRC:-$OUT/headtrack-src}"
STAGE="$(realpath -m "${1:-$OUT/headtrack-stage}")"
PIN=205f8d65107059061645f9c1a3c7a2c5828383d5
INST="$OUT/headtrack-inst"
PFX=/opt/sgw-headtracker-unused
HT="$SGW/packaging/headtracker"
say() { printf '\n>> headtracker: %s  (%s)\n' "$*" "$(date +%T)"; }
for t in git autoreconf libtool bison flex pkg-config cc c++ make; do command -v "$t" >/dev/null || { echo "missing tool: $t"; exit 1; }; done
pkg-config --exists libusb-1.0 || { echo "missing package: libusb-1.0-0-dev"; exit 1; }
[ -f /usr/include/mxml.h ] || { echo "missing package: libmxml-dev"; exit 1; }
[ -f /usr/include/zlib.h ] || { echo "missing package: zlib1g-dev"; exit 1; }
df -BG --output=avail "$OUT" | tail -1 | tr -d 'G ' | awk '{ if ($1 < 50) { print "under 50 GB free"; exit 1 } }'

say "source $PIN"
[ -d "$SRC/.git" ] || git clone -q https://github.com/uglyDwarf/linuxtrack "$SRC"
git -C "$SRC" cat-file -e "$PIN^{commit}" 2>/dev/null || git -C "$SRC" fetch -q --unshallow origin 2>/dev/null || git -C "$SRC" fetch -q origin
git -C "$SRC" checkout -q -f "$PIN"; git -C "$SRC" clean -fdxq
git -C "$SRC" apply "$HT/linuxtrack-headless.patch"

say "configure + build (headless)"
cd "$SRC"
autoreconf -fi >/dev/null 2>&1
RP="-Wl,-rpath,'\$\$ORIGIN:\$\$ORIGIN/../lib/linuxtrack'"
CC="cc" ./configure -q --prefix="$PFX" --disable-static >/dev/null
make -j"$(nproc)" LDFLAGS="$RP" >/dev/null
rm -rf "$INST"; make install DESTDIR="$INST" LDFLAGS="$RP" >/dev/null

say "stage $STAGE"
rm -rf "$STAGE"; mkdir -p "$STAGE/bin" "$STAGE/lib/linuxtrack" "$STAGE/share/doc" "$STAGE/share/udev"
for b in ltr_server1 ltr_recenter; do install -m 755 "$INST$PFX/bin/$b" "$STAGE/bin/$b"; done
for b in ltr_server1 ltr_recenter; do head -c4 "$STAGE/bin/$b" | grep -q ELF || { echo "$b is not an ELF"; exit 1; }; done
cp -a "$INST$PFX"/lib/linuxtrack/*.so* "$STAGE/lib/linuxtrack/"
cp -L "$(ldconfig -p | awk '/libusb-1.0.so.0 .*x86-64/{print $NF; exit}')" "$STAGE/lib/linuxtrack/libusb-1.0.so.0"; chmod 755 "$STAGE/lib/linuxtrack/libusb-1.0.so.0"
cc -O2 -Wall -o "$STAGE/bin/ltr_udp_bridge" "$HT/ltr_udp_bridge.c" "$SRC/src/linuxtrack.c" -I"$SRC/src" -ldl -lm
install -m 644 "$SRC/LICENSE.md" "$STAGE/share/doc/LICENSE"
install -m 644 "$SRC/src/linuxtrack1.conf" "$STAGE/share/linuxtrack1.conf"
install -m 644 "$SRC/src/99-TIR.rules" "$STAGE/share/udev/99-sgw-headtracker.rules"
strip --strip-unneeded "$STAGE"/bin/* "$STAGE"/lib/linuxtrack/*.so* 2>/dev/null || true
printf '%s\n' "$PIN" > "$STAGE/share/doc/SOURCE-COMMIT"

say "check: no /home, no 'not found'"
bad=0
for f in "$STAGE"/bin/* "$STAGE"/lib/linuxtrack/*.so*; do
  if ldd "$f" 2>&1 | grep -q 'not found'; then echo "not found in: $f"; ldd "$f" | grep 'not found'; bad=1; fi
  if strings -a "$f" | grep -q '/home/'; then echo "/home in: $f"; bad=1; fi
  readelf -d "$f" | grep -E 'RPATH|RUNPATH' | grep -q '/home' && { echo "rpath /home in $f"; bad=1; }
done
[ "$bad" = 0 ] || exit 1
du -sh "$STAGE"

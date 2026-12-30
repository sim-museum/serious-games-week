#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -euo pipefail
TOP="${OPENTRACK_TOP:-$(cd "$(dirname "$(readlink -f "$0")")/../.." && pwd)/out/opentrack}"
B="$TOP/bundle"
OT="$TOP/build/ot-install"
CV="$TOP/build/opencv-dest/sgw-opencv"
ORT="$TOP/src/ext/onnxruntime-linux-x64-1.23.2"
SYSLIB=/usr/lib/x86_64-linux-gnu
QTP="$SYSLIB/qt5/plugins"

rm -rf "$B"
mkdir -p "$B/lib" "$B/plugins" "$B/profiles" "$B/LICENSES"

cp -a "$OT/bin" "$OT/libexec" "$OT/share" "$B/"
rm -f "$B"/libexec/opentrack/*.dll "$B"/libexec/opentrack/*.exe
rm -rf "$B/share/doc/opentrack/contrib"

for f in "$CV"/lib/libopencv_*.so.412; do cp -L "$f" "$B/lib/"; done
cp -L "$ORT/lib/libonnxruntime.so.1" "$B/lib/"

strip --strip-unneeded "$B"/bin/opentrack "$B"/libexec/opentrack/*.so "$B"/lib/libopencv_*.so.412

python3 -I - "$B/lib/libopencv_core.so.412" "-ffile-prefix-map=$TOP=sgw-opentrack" <<'PY'
import sys
p, flag = sys.argv[1], sys.argv[2].encode()
d = open(p, 'rb').read()
open(p, 'wb').write(d.replace(flag, b' ' * len(flag)))
PY

copy_plugin() { mkdir -p "$B/plugins/$1"; cp -L "$QTP/$1/$2" "$B/plugins/$1/"; }
for p in libqxcb.so libqwayland-egl.so libqwayland-generic.so libqoffscreen.so; do copy_plugin platforms $p; done
for p in libqxcb-egl-integration.so libqxcb-glx-integration.so; do copy_plugin xcbglintegrations $p; done
for p in libxdg-shell.so libwl-shell.so; do copy_plugin wayland-shell-integration $p; done
copy_plugin wayland-decoration-client libbradient.so
copy_plugin wayland-graphics-integration-client libqt-plugin-wayland-egl.so
for p in libqgif.so libqico.so libqjpeg.so libqsvg.so; do copy_plugin imageformats $p; done
copy_plugin iconengines libqsvgicon.so
copy_plugin platforminputcontexts libcomposeplatforminputcontextplugin.so

cat > "$B/bin/qt.conf" <<'EOF'
[Paths]
Prefix = ..
Plugins = plugins
Translations = share/qt5/translations
EOF

printf '[Rules]\n*.debug=true\nqt.*.debug=false\n' > "$B/qtlogging.ini"

allowed() {
  case "$1" in
    ld-linux-x86-64.so.2|libc.so.6|libm.so.6|libdl.so.2|libpthread.so.0|librt.so.1|libresolv.so.2|libutil.so.1) return 0;;
    libstdc++.so.6|libgcc_s.so.1) return 0;;
    libX11.so.6|libX11-xcb.so.1|libxcb.so.1|libXau.so.6|libXdmcp.so.6|libXext.so.6) return 0;;
    libGL.so.1|libGLX.so.0|libGLdispatch.so.0|libEGL.so.1|libOpenGL.so.0|libdrm.so.2|libgbm.so.1) return 0;;
    libwayland-client.so.0|libwayland-cursor.so.0|libwayland-egl.so.1) return 0;;
  esac
  return 1
}

export LD_LIBRARY_PATH="$B/lib:$B/libexec/opentrack"
for round in 1 2 3 4 5 6; do
  added=0
  while IFS= read -r elf; do
    while read -r name _ path _; do
      [ -n "${path:-}" ] || continue
      case "$path" in "$B"/*) continue;; esac
      allowed "$name" && continue
      if [ ! -e "$B/lib/$name" ]; then cp -L "$path" "$B/lib/$name"; added=$((added+1)); fi
    done < <(ldd "$elf" 2>/dev/null | grep '=> /')
  done < <(find "$B" -type f \( -name '*.so*' -o -path '*/bin/*' \) -exec sh -c 'head -c4 "$1" | grep -q ELF && echo "$1"' _ {} \;)
  echo "closure round $round: added $added"
  [ "$added" -eq 0 ] && break
done

cp "$TOP"/files/profiles/*.ini "$B/profiles/"
cp "$TOP"/files/run-headtracker.sh "$B/" && chmod 755 "$B/run-headtracker.sh"
cp "$TOP"/files/README-headtracking.md "$B/"
cp -r "$TOP"/files/LICENSES/. "$B/LICENSES/"
mkdir -p "$B/LICENSES/system-libs"
: > "$B/LICENSES/system-libs/PACKAGES.txt"
for f in "$B"/lib/*.so* "$B"/plugins/*/*.so; do
  n="$(basename "$f")"
  case "$n" in libopencv_*|libonnxruntime*) continue;; esac
  src="$( { ls -d "$SYSLIB/$n" "$QTP"/*/"$n" 2>/dev/null || true; } | head -n1)"
  [ -n "$src" ] || continue
  pkg="$( { dpkg -S "$(readlink -f "$src")" 2>/dev/null || true; } | head -n1 | cut -d: -f1)"
  [ -n "$pkg" ] || continue
  ver="$(dpkg-query -W -f='${Version}' "$pkg" 2>/dev/null || true)"
  printf '%s\t%s\t%s\n' "${f#$B/}" "$pkg" "$ver" >> "$B/LICENSES/system-libs/PACKAGES.txt"
  [ -e "$B/LICENSES/system-libs/$pkg.copyright" ] || cp "/usr/share/doc/$pkg/copyright" "$B/LICENSES/system-libs/$pkg.copyright" 2>/dev/null || true
done
sort -o "$B/LICENSES/system-libs/PACKAGES.txt" "$B/LICENSES/system-libs/PACKAGES.txt"

chmod -R u+w,go+rX "$B"
du -sh "$B"

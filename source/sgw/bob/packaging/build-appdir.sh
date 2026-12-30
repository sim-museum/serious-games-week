#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -euo pipefail
REPO="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BIN="${BIN:-$REPO/build/bob}"
APPDIR="${1:-$REPO/BattleOfBritain.AppDir}"
[ -x "$BIN" ] || { echo "build the engine first: cmake -S . -B build -G Ninja && ninja -C build bob" >&2; exit 1; }

case "$(file -b "$BIN")" in
  *"ELF 32-bit"*) : ;;
  *) echo "!! $BIN is not a 32-bit ELF — this script assumes the i386 port." >&2 ;;
esac

DENY='^(libGL\.|libGLX|libGLdispatch|libEGL|libOpenGL|libdrm|libgbm|libc\.|libm\.|libdl|libpthread|librt|ld-linux|libmvec|libstdc\+\+|libgcc_s|libwayland|libX|libxcb|libXau|libXdmcp|libxkb|libdbus|libsystemd|libapparmor|libudev|libasound|libpulse)'

rm -rf "$APPDIR"
mkdir -p "$APPDIR/usr/bin" "$APPDIR/usr/lib" "$APPDIR/usr/share/bob"
cp "$BIN" "$APPDIR/usr/bin/bob"
RLV="${RLV:-$(dirname "$BIN")/replaylab-live}"
if [ -x "$RLV" ]; then install -m 0755 "$RLV" "$APPDIR/usr/bin/replaylab-live"; else echo "!! $RLV not found -- build it: ninja replaylab-live" >&2; exit 1; fi
RLF="${RLF:-$(dirname "$BIN")/replaylab-facts}"
if [ -x "$RLF" ]; then install -m 0755 "$RLF" "$APPDIR/usr/bin/replaylab-facts"; else echo "!! $RLF not found -- build it: ninja replaylab_facts" >&2; exit 1; fi
SGW_SRC="${SGW_SRC:-$HOME/serious-games-week/sgw.py}"
if [ -f "$SGW_SRC" ]; then install -m 0755 "$SGW_SRC" "$APPDIR/usr/bin/sgw"; else echo "note: $SGW_SRC not found -- AppDir has no sgw"; fi

echo ">> bundling i386 libraries (excluding host-provided)..."
n=0
while read -r name _arrow path _addr; do
  [ -f "${path:-}" ] || continue
  if echo "$name" | grep -qE "$DENY"; then continue; fi
  cp -L "$path" "$APPDIR/usr/lib/" && n=$((n+1))
done < <({ ldd "$BIN"; ldd "$APPDIR/usr/bin/replaylab-live"; ldd "$APPDIR/usr/bin/replaylab-facts"; } | sed 's/^[[:space:]]*//' | sort -u)
echo ">> bundled $n libraries"

echo ">> copying runtime-read source resources (.rc / RESOURCE.H / F_GRAFIX.G / ICONNUM*.G)..."
for f in $(cd "$REPO" && find SRC -maxdepth 3 \( -iname '*.rc' -o -iname 'RESOURCE.H' -o -iname 'F_GRAFIX.G' -o -iname 'ICONNUM.G' -o -iname 'ICONNUM2.G' \) 2>/dev/null); do
  mkdir -p "$APPDIR/usr/share/bob/$(dirname "$f")"
  cp "$REPO/$f" "$APPDIR/usr/share/bob/$f"
done

cat > "$APPDIR/AppRun" <<'EOF'
#!/bin/bash
HERE="$(dirname "$(readlink -f "$0")")"
export LD_LIBRARY_PATH="$HERE/usr/lib:${LD_LIBRARY_PATH:-}"
# Runtime-read resources shipped alongside the binary (see packaging/README.md).
export BOB_RC_DIR="${BOB_RC_DIR:-$HERE/usr/share/bob/SRC}"
# Game data is NOT bundled (not redistributable). Point BOB_DRIVE_C at your Wine
# drive_c, or just run the AppRun from inside the install directory — the engine
# derives BOB_DRIVE_C from the cwd's drive_c ancestor.
if [ -n "${BOB_DRIVE_C:-}" ] && [ -z "${BOB_NO_CHDIR:-}" ]; then
  cd "$BOB_DRIVE_C/Program Files/Rowan Software/Battle Of Britain" 2>/dev/null || true
fi
export APPDIR="${APPDIR:-$HERE}"   # the games find the matchmaker client at $APPDIR/usr/bin/sgw
exec "$HERE/usr/bin/bob" "$@"
EOF
chmod +x "$APPDIR/AppRun"

cat > "$APPDIR/bob.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=Battle of Britain (Linux Port)
Exec=AppRun
Icon=bob
Categories=Game;Simulation;
EOF
cp "$REPO/packaging/bob.png" "$APPDIR/bob.png"

echo ">> AppDir ready: $APPDIR"
echo ">> verifying the bundle resolves..."
if LD_LIBRARY_PATH="$APPDIR/usr/lib" ldd "$APPDIR/usr/bin/bob" "$APPDIR/usr/bin/replaylab-live" "$APPDIR/usr/bin/replaylab-facts" | grep -E "not found"; then
  echo "!! unresolved libraries above — add them to the bundle"; exit 1
fi
echo ">> all libraries resolve."
echo
echo "Run locally:  BOB_DRIVE_C=/path/to/WP/drive_c $APPDIR/AppRun"
echo "Package:      appimagetool $APPDIR   # i386 host with multiarch required"

#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -euo pipefail
B="$(cd "$(dirname "$(readlink -f "$0")")/../.." && pwd)"
OUT="${OUT:-$HOME/sgw/out/sun-win}"
SGW_RELEASE="${SGW_RELEASE:?SGW_RELEASE=YYMMDD-HHMM of the Windows release}"
SGW_RUST="${SGW_RUST:?SGW_RUST=the suite rust workspace with the Windows start of the flight sim}"
DEPS="${DEPS:-$OUT/deps}" DL="${DL:-$OUT/dl}"
DATA="${BOB_DATA_DRIVE_C:-$HOME/sgl/TUE/BattleOfBritain/WP/drive_c}"
TD="${BOB_TERRAIN_DIR:-$HOME/sgw/out/bob-terrain}"
BW="$OUT/build-win" TGT="${CARGO_TARGET_DIR:-$OUT/target}" TRIPLE=x86_64-pc-windows-gnu
REL_DIR="SeriousGamesWeek-win-$SGW_RELEASE"
A="$OUT/addon/$REL_DIR" S="$OUT/addon/$REL_DIR/SUN"
STRIP=x86_64-w64-mingw32-strip
say() { printf '\n>> %s  (%s)\n' "$*" "$(date +%T)"; }

stage_engine() {
  say "engine: bob.exe, replaylab-live.exe, replaylab-facts.exe (MinGW-w64, $BW)"
  local free; free="$(df -BG --output=avail "$OUT" | tail -1 | tr -dc 0-9)"
  [ "${free:-0}" -ge 50 ] || { echo "only ${free} GB free under $OUT (50 GB needed)" >&2; exit 2; }
  [ -f "$BW/build.ninja" ] || cmake -S "$B" -B "$BW" -G Ninja -DCMAKE_TOOLCHAIN_FILE="$B/packaging/windows/mingw-w64-x86_64.cmake" -DBOB_WIN_DEPS="$DEPS" >/dev/null
  nice ninja -C "$BW" bob replaylab_live replaylab_facts | tail -1
}

stage_rust() {
  say "rust: sgw.exe and replay-analyst.exe for $TRIPLE (release $SGW_RELEASE)"
  ( cd "$SGW_RUST" && SGW_RELEASE="$SGW_RELEASE" CARGO_PROFILE_RELEASE_DEBUG=0 CARGO_TARGET_DIR="$TGT" nice "$HOME/.cargo/bin/cargo" build -q --release --offline \
      --target $TRIPLE -p sgw -p replay_analyst )
  ls -la "$TGT/$TRIPLE/release/sgw.exe" "$TGT/$TRIPLE/release/replay-analyst.exe"
}

stage_stage() {
  say "stage: $A"
  rm -rf "$A"; mkdir -p "$S"
  install -m 755 "$TGT/$TRIPLE/release/sgw.exe" "$A/sgw.exe"
  local e; for e in bob replaylab-live replaylab-facts; do install -m 755 "$BW/$e.exe" "$S/$e.exe"; done
  install -m 755 "$TGT/$TRIPLE/release/replay-analyst.exe" "$S/replay-analyst.exe"
  for e in "$A/sgw.exe" "$S"/*.exe; do $STRIP "$e"; done
  local SD OD FD; SD="$(ls -d "$DEPS"/sdl2/SDL2-*/x86_64-w64-mingw32)"; OD="$(ls -d "$DEPS"/openal/openal-soft-*-bin)"; FD="$(ls -d "$DEPS"/fluidsynth/fluidsynth-*-win10-x64*)"
  install -m 644 "$SD/bin/SDL2.dll" "$S/SDL2.dll"
  install -m 644 "$OD/bin/Win64/soft_oal.dll" "$S/OpenAL32.dll"
  install -m 644 "$FD/bin/libfluidsynth-3.dll" "$FD/bin/sndfile.dll" "$S/"
  local G="/Program Files/Rowan Software/Battle Of Britain" SG="/Program Files/Rowan Software/Battle Of Britain/SAVEGAME"
  mkdir -p "$S/drive_c/windows" "$S/drive_c$G"
  rsync -a --safe-links --exclude="Auto Save.*" --exclude=dcomms.dat --exclude=dreplay.dat --exclude=Package.dat --exclude=settings.cfg \
      --exclude='settings.cfg.bak*' --exclude=blank_nt.dat --exclude='/VIDEOS/*.cam' --exclude=/VIDEOS/replay.dat --exclude=/VIDEOS/VIDEOS/ \
      "$DATA$G/" "$S/drive_c$G/"
  rsync -a "$DATA/windows/Fonts" "$S/drive_c/windows/"
  python3 - "$S/drive_c" <<'PY'
import os, sys
for root, dirs, files in os.walk(sys.argv[1]):
    groups = {}
    for f in files: groups.setdefault(f.lower(), []).append(f)
    for names in groups.values():
        if len(names) > 1:
            names.sort(key=lambda n: os.path.getmtime(os.path.join(root, n)), reverse=True)
            for old in names[1:]:
                os.remove(os.path.join(root, old)); print("   kept", os.path.join(root, names[0]), "dropped", old)
PY
  ( cd "$B" && find SRC -maxdepth 3 \( -iname '*.rc' -o -iname 'RESOURCE.H' -o -iname 'F_GRAFIX.G' -o -iname 'ICONNUM.G' -o -iname 'ICONNUM2.G' \) ) |
    while IFS= read -r f; do install -D -m 644 "$B/$f" "$S/$f"; done
  local TF=(bobluc1.bin class_textures.txt FORMAT.md roads.json bobrte1.bin bobobj1.bin bobriv1.bin bobmrk1.txt bobafd1.bin
            bobsea1.bin bobshp1.txt bobclf1.txt bobclf2.bin bobstr1.bin bobpav1.bin LICENCES ODbL-1.0.txt) t
  mkdir -p "$S/terrain"; for t in "${TF[@]}"; do install -m 644 "$TD/$t" "$S/terrain/"; done
  stage_doc
  local bad; bad="$(cd "$A" && find . -mindepth 1 -name '*[<>:"\\|?*]*' -o -name '* ' -o -name '*.' | head -5)"
  [ -z "$bad" ] || { echo "   names Windows cannot hold:"; echo "$bad"; return 1; }
  bad="$(cd "$A" && find . | tr 'A-Z' 'a-z' | sort | uniq -d | head -5)"
  [ -z "$bad" ] || { echo "   names that differ only in case:"; echo "$bad"; return 1; }
  [ -z "$(find "$A" -type l | head -1)" ] || { echo "   symbolic links in the add-on"; return 1; }
  for e in "$S"/*.exe; do
    if x86_64-w64-mingw32-objdump -p "$e" | sed -n 's/.*DLL Name: //p' | grep -viE '^(kernel32|user32|gdi32|advapi32|shell32|ole32|oleaut32|ws2_32|iphlpapi|winmm|opengl32|msvcrt|dbghelp|bcrypt|ntdll|userenv|crypt32|secur32|setupapi|imm32|version|dwmapi|uxtheme|comctl32|comdlg32|propsys|d3d11|d3d12|dxgi|dcomp|hid|winhttp|powrprof|cfgmgr32|xinput1_4|api-ms-win-.*|sdl2|openal32|libfluidsynth-3|bcryptprimitives|synchronization|shlwapi|rpcrt4|ntdll)\.dll$'; then
      echo "   $e needs a DLL that is not there"; return 1; fi
  done
  grep -qaF "$SGW_RELEASE" "$A/sgw.exe" || { echo "   sgw.exe was not built as release $SGW_RELEASE"; return 1; }
  du -sh "$A" "$S/drive_c"
}

stage_doc() {
  local D="$S/doc" H; H="$(git -C "$B" rev-parse --short=12 HEAD)"
  mkdir -p "$D/bob" "$D/third-party"
  install -m 644 "$B/LICENSE.md" "$D/bob/LICENSE.md"
  install -m 644 "$TD/LICENCES" "$D/bob/TERRAIN-CREDITS.txt"
  install -m 644 "$TD/ODbL-1.0.txt" "$D/bob/ODbL-1.0.txt"
  git -C "$B" archive --prefix="bob-src-$H/" HEAD SRC CMakeLists.txt LICENSE.md README.md packaging tools | zstd -q -19 -T8 > "$D/bob/bob-src-$H.tar.zst"
  git -C "$B" log --date=short --format='%ad %h %s' | sed 's#/home/[^ ]*#<path>#g' > "$D/bob/CHANGES.txt"
  { echo "This is a MODIFIED version of Rowan's Battle of Britain (source code released by Empire Interactive)."
    echo "Changed for Linux, Windows and the Serious Games Week suite from $(git -C "$B" log --reverse --author=curator --date=short --format=%ad | head -1) to $(git -C "$B" log -1 --date=short --format=%ad)."
    echo "Every change with its date (the 2015 commits are the source as released): CHANGES.txt. The changed source: bob-src-$H.tar.zst. Terms: LICENSE.md."
    echo "Free of charge; it may not be sold. Downloads must make the recipient accept LICENSE.md first."; } > "$D/bob/NOTICE.txt"
  local SD OD; SD="$(ls -d "$DEPS"/sdl2/SDL2-*)"; OD="$(ls -d "$DEPS"/openal/openal-soft-*-bin)"
  install -m 644 "$SD/LICENSE.txt" "$D/third-party/SDL2-LICENSE.txt"
  install -m 644 "$OD/COPYING" "$D/third-party/OpenAL-Soft-COPYING.txt"
  tar -xzOf "$DL/fluidsynth-2.6.4-src.tar.gz" fluidsynth-2.6.4/LICENSE > "$D/third-party/FluidSynth-LICENSE.txt"
  tar -xJOf "$DL/libsndfile-1.2.2.tar.xz" libsndfile-1.2.2/COPYING > "$D/third-party/libsndfile-COPYING.txt"
  mkdir -p "$D/third-party/source"
  cp "$DL/openal-soft-1.24.3-src.tar.gz" "$DL/fluidsynth-2.6.4-src.tar.gz" "$DL/libsndfile-1.2.2.tar.xz" "$D/third-party/source/"
  install -m 644 /usr/share/doc/mingw-w64-x86-64-dev/copyright "$D/third-party/MinGW-w64-runtime-copyright.txt"
  install -m 644 "$B/packaging/windows/THIRD-PARTY.txt" "$D/third-party/README.txt"
}

stage_zip() {
  say "zip: $OUT/sun-win-add-on.zip"
  install -m 644 "$B/packaging/windows/README-SUN.txt" "$OUT/addon/README-SUN-ADD-ON.txt"
  sed -i "s/@RELEASE@/$SGW_RELEASE/g; s/\$/\r/" "$OUT/addon/README-SUN-ADD-ON.txt"
  rm -f "$OUT/sun-win-add-on.zip"
  ( cd "$OUT/addon" && nice zip -q -r -9 -X "$OUT/sun-win-add-on.zip" "README-SUN-ADD-ON.txt" "$REL_DIR" )
  ls -la "$OUT/sun-win-add-on.zip"; sha256sum "$OUT/sun-win-add-on.zip"
}

stages="${*:-engine rust stage zip}"
mkdir -p "$OUT"
for st in $stages; do "stage_$st"; done
say "done: $stages"

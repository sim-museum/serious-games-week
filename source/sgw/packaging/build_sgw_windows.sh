#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -euo pipefail
SGW="$(cd "$(dirname "$(readlink -f "$0")")/.." && pwd)"
SRC="${SGW_SRC:-$SGW}"
DATA="${SGW_DATA:-$SGW}"
OUT="${OUT:-$SGW/out/win}"
TRIPLE=x86_64-pc-windows-gnu
TGT="${CARGO_TARGET_DIR:-$OUT/target}"
export CARGO_TARGET_DIR="$TGT"
CARGO="${CARGO:-$HOME/.cargo/bin/cargo}"
STRIP=x86_64-w64-mingw32-strip
say() { printf '\n>> %s  (%s)\n' "$*" "$(date +%T)"; }
SGW_RELEASE="${SGW_RELEASE:-$(date +%y%m%d-%H%M)}"
[[ "$SGW_RELEASE" =~ ^[0-9]{6}-[0-9]{4}$ ]] || { echo "SGW_RELEASE must be YYMMDD-HHMM (got $SGW_RELEASE)" >&2; exit 2; }
export SGW_RELEASE
export CARGO_PROFILE_RELEASE_DEBUG=0
remap_rust() {
  local p; for p in "$HOME=/home/user" "${CARGO_HOME:-$HOME/.cargo}=/cargo" "${RUSTUP_HOME:-$HOME/.rustup}=/rustup" \
      "$SGW=/sgw" "$SRC=/sgw-src" "$OUT=/sgw-out" "$TGT=/target"; do printf ' --remap-path-prefix=%s' "$p"; done
}
export RUSTFLAGS="${RUSTFLAGS:+$RUSTFLAGS }$(remap_rust)"
export CARGO_INCREMENTAL=0
PREFIX_MAP="-ffile-prefix-map=$HOME=/home/user -ffile-prefix-map=$SGW=/sgw -ffile-prefix-map=$OUT=/sgw-out"
W="$OUT/SGW-$SGW_RELEASE"
export SOURCE_DATE_EPOCH="${SOURCE_DATE_EPOCH:-$(date -u -d "20${SGW_RELEASE:0:2}-${SGW_RELEASE:2:2}-${SGW_RELEASE:4:2} ${SGW_RELEASE:7:2}:${SGW_RELEASE:9:2}" +%s)}"
REL="$TGT/$TRIPLE/release"
DDS_CRATE=dds-bridge-sys DDS_VER=3.4.0

need() { command -v "$1" >/dev/null || { echo "missing tool: $1 ($2)" >&2; exit 2; }; }

stage_build() {
  say "build: the Rust games for $TRIPLE (release $SGW_RELEASE)"
  need x86_64-w64-mingw32-gcc "MinGW-w64: apt install mingw-w64"
  need x86_64-w64-mingw32-windres "MinGW-w64 binutils (the exes' icon: crates/sgw/ui/art/icon/win_icon.rs)"
  (cd "$SRC/rust" && "$HOME/.cargo/bin/rustup" target list --installed) | grep -qx "$TRIPLE" \
    || { echo "the Rust toolchain of $SRC/rust lacks $TRIPLE: rustup target add $TRIPLE" >&2; exit 2; }
  local free; free="$(df -BG --output=avail "$OUT" | tail -1 | tr -dc 0-9)"
  [ "${free:-0}" -ge 50 ] || { echo "only ${free} GB free under $OUT (50 GB needed)" >&2; exit 2; }
  ( cd "$SRC/rust" && nice "$CARGO" build -q --release --target $TRIPLE -p sgw -p racer_launcher -p racer )
  ( cd "$SRC/FRI/bridgeIQ/rust" && nice "$CARGO" build -q --release --target $TRIPLE -p biq_ui --bin biq )
  ( cd "$SRC/TUE/ultimate_rust/rust" && nice "$CARGO" build -q --release --target $TRIPLE -p vu_view )
  ls -la "$REL"/{sgw,biq,racer_launcher,racer,vancouver-ultimate}.exe
}

stage_dds() {
  say "dds: dds.dll from $DDS_CRATE $DDS_VER's vendored DDS source (MinGW-w64, static C++ runtime)"
  need x86_64-w64-mingw32-g++-posix "MinGW-w64 g++ (posix threads)"
  local V; V="$(ls -d "${CARGO_HOME:-$HOME/.cargo}"/registry/src/*/$DDS_CRATE-$DDS_VER/vendor 2>/dev/null | head -1)"
  if [ -z "$V" ]; then
    local F="$OUT/dds-fetch"; mkdir -p "$F/src"
    printf '[package]\nname = "ddsfetch"\nversion = "0.0.0"\nedition = "2021"\n\n[dependencies]\n%s = "=%s"\n' "$DDS_CRATE" "$DDS_VER" > "$F/Cargo.toml"
    echo 'fn main() {}' > "$F/src/main.rs"
    ( cd "$F" && "$CARGO" +stable fetch -q )
    V="$(ls -d "${CARGO_HOME:-$HOME/.cargo}"/registry/src/*/$DDS_CRATE-$DDS_VER/vendor | head -1)"
  fi
  local B="$OUT/dds"; rm -rf "$B"; mkdir -p "$B/obj"
  local S="$V/library/src" CXX=x86_64-w64-mingw32-g++-posix
  ( cd "$S" && find . -name '*.cpp' -printf '%P\n' | sort | xargs -P 8 -n 1 bash -c \
      'exec '"$CXX"' -std=c++20 -O3 -DNDEBUG -DDDS_THREADS_STL -DDDS_NO_DUMP_ON_ERROR -include sstream -include iomanip -I. -Iapi -w \
         -c "$1" -o "'"$B"'/obj/${1//\//_}.o"' _ )
  $CXX -shared -o "$B/dds.dll" "$B"/obj/*.o -static -static-libgcc -static-libstdc++ -s
  local pe; pe="$(x86_64-w64-mingw32-objdump -p "$B/dds.dll")"
  grep -q ' SolveBoardPBN$' <<<"$pe" || { echo "   dds.dll exports no SolveBoardPBN" >&2; return 1; }
  if grep 'DLL Name' <<<"$pe" | grep -viE 'kernel32|msvcrt'; then
    echo "   dds.dll needs a DLL beyond the system's" >&2; return 1
  fi
  cp "$V/LICENSE" "$B/LICENSE-DDS"
  rm -rf "$B/obj"; ls -la "$B/dds.dll"
}

stage_stage() {
  say "stage: $W"
  rm -rf "$W"; mkdir -p "$W"
  local e
  for e in sgw biq racer_launcher racer; do install -m 755 "$REL/$e.exe" "$W/$e.exe"; done
  install -m 644 "$OUT/dds/dds.dll" "$W/dds.dll"
  install -m 644 "$SRC/rust/crates/sgw/ui/art/icon/SeriousGamesWeek.ico" "$W/SeriousGamesWeek.ico"
  sed 's/\r*$/\r/' "$SGW/packaging/windows/Make desktop shortcut.cmd" > "$W/Make desktop shortcut.cmd"
  { echo "$SGW_RELEASE"; echo "Serious Games Week for Windows, release $SGW_RELEASE"; } > "$W/sgw-windows.txt"
  "$SRC/rust/tools/books/stage_books.sh" "$W" >/dev/null
  local f
  for f in framework.md reference.md culture.md; do install -D -m 644 "$SRC/FRI/bridgeIQ/rust/data/books/bridge/$f" "$W/data/books/bridge/$f"; done
  mkdir -p "$W/THU/katrain-fork"
  rsync -a --include=/katrain/ --include='/katrain/learn/***' --exclude='*' "$DATA/THU/katrain-fork/" "$W/THU/katrain-fork/"
  mkdir -p "$W/FRI"
  rsync -a --exclude=__pycache__ --exclude='*.py' --exclude='*.pyc' \
      --include=/bridgeIQ/ --include=/bridgeIQ/backend/ --include='/bridgeIQ/backend/data/***' \
      --include=/bridgeIQ/ui/ --include=/bridgeIQ/ui/assets/ --include=/bridgeIQ/ui/assets/deck/ --include='/bridgeIQ/ui/assets/deck/svg/***' \
      --include=/bridgeIQ/CONFIG/ --include=/bridgeIQ/CONFIG/B-PREFER.CFG --include=/bridgeIQ/CONFIG/B-MATCH.CFG \
      --include=/bridgeIQ/CONFIG/BIDRULE/ --include='/bridgeIQ/CONFIG/BIDRULE/*.json' \
      --exclude='*' "$SRC/FRI/bridgeIQ/" "$W/FRI/bridgeIQ/"
  local LS="$DATA/FRI/bridge_data/learned_infer" LD="$W/FRI/bridge_data/learned_infer"
  mkdir -p "$LD/s15" "$LD/s25"
  cp -p "$LS/model.npz" "$LD/" && cp -p "$LS/s15/decl_infer.npz" "$LD/s15/" && cp -p "$LS/s25/disc_model.npz" "$LD/s25/"
  mkdir -p "$W/TUE/assets"
  install -m 755 "$REL/vancouver-ultimate.exe" "$W/TUE/vancouver-ultimate.exe"
  rsync -a --exclude='*.import' --exclude='*.uid' "$SRC/TUE/ultimate_rust/assets/players" "$SRC/TUE/ultimate_rust/assets/fonts" "$W/TUE/assets/"
  for f in framework.md reference.md culture.md; do install -D -m 644 "$SRC/TUE/ultimate_rust/rust/data/books/ultimate/$f" "$W/TUE/data/books/ultimate/$f"; done
  mkdir -p "$W/SAT"
  rsync -a --exclude=/start/ --exclude='/reference/reference logs/*/*.ld' "$DATA/SAT/racer/" "$W/SAT/racer/"
  local G="$DATA/SAT/jrpkg/data/gamedata" D="$W/SAT/jrpkg/data/gamedata" t
  mkdir -p "$D/tracks" "$D/cars/1967-X"
  for t in nurburg zandvort watglen monza spa67; do rsync -a "$G/tracks/$t/" "$D/tracks/$t/"; done
  rsync -a "$G/cars/cars67/" "$D/cars/cars67/"
  for t in c06 c26 c09 c20 c28 c17; do rsync -a "$G/cars/1967-X/$t/" "$D/cars/1967-X/$t/"; done
  rsync -a "$G/cars/cars55/" "$D/cars/cars55/"
  install -m 644 "$G/driv55.ini" "$D/driv55.ini"
  install -Dm644 "$G/Mods/GEM+/classic55.cst" "$D/Mods/GEM+/classic55.cst"
  rsync -a "$G/sound/" "$D/sound/"
  rsync -a "$G/setups/" "$D/setups/"
  rsync -a "$G/../gamesetups/" "$W/SAT/jrpkg/data/gamesetups/"
  install -m 644 "$G/../JRDATA.txt" "$W/SAT/jrpkg/data/JRDATA.txt"
  python3 - "$W/SAT/jrpkg/data/gamesetups" <<'PY'
import filecmp, os, shutil, sys
def merge(top):
    while True:
        groups = {}
        for root, dirs, _ in os.walk(top):
            for d in dirs:
                groups.setdefault((root, d.lower()), []).append(d)
        dup = sorted((k, sorted(v)) for k, v in groups.items() if len(v) > 1)
        if not dup:
            return
        (root, _), names = dup[0]
        keep = os.path.join(root, names[0])
        for other in names[1:]:
            src = os.path.join(root, other)
            for r, _, files in os.walk(src):
                for f in files:
                    a = os.path.join(r, f); rel = os.path.relpath(a, src); b = os.path.join(keep, rel)
                    if os.path.exists(b) and not filecmp.cmp(a, b, shallow=False):
                        sys.exit(f"   {a} and {b} differ: cannot merge for Windows")
                    os.makedirs(os.path.dirname(b), exist_ok=True); shutil.copy2(a, b)
            shutil.rmtree(src)
            print(f"   merged {src} into {keep}")
merge(sys.argv[1])
PY
  local bad; bad="$(cd "$W" && find . -mindepth 1 -name '*[<>:"\\|?*]*' -o -name '* ' -o -name '*.' | head -5)"
  [ -z "$bad" ] || { echo "   names Windows cannot hold:"; echo "$bad"; return 1; }
  bad="$(cd "$W" && find . | tr 'A-Z' 'a-z' | sort | uniq -d | head -5)"
  [ -z "$bad" ] || { echo "   names that differ only in case (one would overwrite the other on Windows):"; echo "$bad"; return 1; }
  [ -z "$(find "$W" -type l | head -1)" ] || { echo "   symbolic links in the folder (a zip for Windows cannot hold them)"; find "$W" -type l | head; return 1; }
  for e in "$W"/*.exe "$W"/TUE/*.exe; do $STRIP "$e"; done
  for e in "$W"/sgw.exe "$W"/biq.exe "$W"/racer.exe "$W"/racer_launcher.exe "$W"/TUE/vancouver-ultimate.exe; do
    grep -qaF "$SGW_RELEASE" "$e" || { echo "   $e was not built as release $SGW_RELEASE"; return 1; }
  done
  du -sh "$W"
}

stage_base() {
  local BASE="${SGW_BASE:?SGW_BASE=<a staged release folder of $SGW_RELEASE (SGW-$SGW_RELEASE or SeriousGamesWeek-win-$SGW_RELEASE)>}"
  say "base: $BASE"
  [ "$(head -1 "$BASE/sgw-windows.txt" | tr -d '\r')" = "$SGW_RELEASE" ] || { echo "   $BASE is not release $SGW_RELEASE"; return 1; }
  [ "$(readlink -f "$BASE")" != "$(readlink -f "$W")" ] || { echo "   SGW_BASE is the output folder"; return 1; }
  rm -rf "$W"; cp -a "$BASE" "$W"
  [ -s "$OUT/dds/LICENSE-DDS" ] || install -D -m 644 "$BASE/doc/dds/LICENSE" "$OUT/dds/LICENSE-DDS"
  du -sh "$W"
}

stage_sgw() {
  say "sgw: sgw.exe for $TRIPLE (release $SGW_RELEASE) into $W"
  [ -f "$W/sgw-windows.txt" ] || { echo "   $W is not staged: run 'stage' or 'base' first"; return 1; }
  [ -f "$SGW/packaging/tools/source_ship.py" ] || { echo "   skipped: this tree is the published source"; return 0; }
  local free; free="$(df -BG --output=avail "$OUT" | tail -1 | tr -dc 0-9)"
  [ "${free:-0}" -ge 50 ] || { echo "only ${free} GB free under $OUT (50 GB needed)" >&2; exit 2; }
  ( cd "$SRC/rust" && nice "$CARGO" build -q --release --target $TRIPLE -p sgw )
  install -m 755 "$REL/sgw.exe" "$W/sgw.exe"; $STRIP "$W/sgw.exe"
  grep -qaF "$SGW_RELEASE" "$W/sgw.exe" || { echo "   sgw.exe was not built as release $SGW_RELEASE"; return 1; }
  ls -la "$W/sgw.exe"
}

stage_chess() {
  local CE="${SGW_CHESS_ENGINES:-$OUT/chess-engines}"
  say "chess: Kramnik Chess's engines from $CE/addon"
  [ -d "$W" ] || { echo "   no $W: run the stage stage first"; return 1; }
  [ -s "$CE/addon/WED/kramnikChess/engine/lc0-kramnik.exe" ] || SGW_DATA="$DATA" "$SGW/packaging/windows/build_chess_engines.sh" "$CE"
  local e; for e in fairy-stockfish-kramnik lc0-kramnik lc0-kramnik-opencl; do
    [ -s "$CE/addon/WED/kramnikChess/engine/$e.exe" ] || { echo "   $CE/addon has no $e.exe"; return 1; }
  done
  rm -rf "$W/WED" "$W/doc/chess"
  cp -r "$CE/addon/WED" "$W/WED"
  mkdir -p "$W/doc"; cp -r "$CE/addon/doc/chess" "$W/doc/chess"
  [ -z "$(find "$W/WED" "$W/doc/chess" -type l | head -1)" ] || { echo "   symbolic links in the chess engines"; return 1; }
  du -sh "$W/WED" "$W/doc/chess"
}

stage_notices() {
  say "notices: the Slint licence and the third-party notices of each program (the crates of the Windows build), DDS's licence"
  local D="$W/doc"; rm -rf "$D/sgw" "$D/bridge" "$D/ultimate" "$D/dds"; mkdir -p "$D/sgw" "$D/bridge" "$D/ultimate" "$D/dds"
  NOTICES_TARGET=$TRIPLE python3 "$SRC/rust/tools/third_party_notices.py" "$D/sgw" | tail -1
  install -m 644 "$SRC/rust/crates/games/go/LICENSE-KaTrain" "$D/sgw/LICENSE-KaTrain"
  sed 's/$/\r/' "$SGW/packaging/LICENSE-MPL-2.0.txt" > "$D/sgw/LICENSE.txt"
  sed 's/$/\r/' "$SGW/packaging/LICENCE.txt" > "$D/sgw/LICENCE.txt"
  NOTICES_TARGET=$TRIPLE python3 "$SRC/FRI/bridgeIQ/rust/tools/third_party_notices.py" "$D/bridge" | tail -1
  NOTICES_TARGET=$TRIPLE NOTICES_ROOT="$SRC/TUE/ultimate_rust/rust" python3 "$SRC/rust/tools/third_party_notices.py" "$D/ultimate" | tail -1
  install -m 644 "$SRC/TUE/ultimate_rust/LICENSE" "$D/ultimate/LICENSE-Ultimate"
  install -m 644 "$OUT/dds/LICENSE-DDS" "$D/dds/LICENSE"
  cat > "$D/dds/NOTICE.txt" <<EOT
dds.dll is DDS, the double-dummy solver by Bo Haglund and Soren Hein, under the Apache License 2.0 (LICENSE in this folder).
It was built unchanged for Windows with MinGW-w64 from the source vendored in the crate $DDS_CRATE $DDS_VER (crates.io).
EOT
  local d; for d in sgw bridge ultimate; do
    [ -s "$D/$d/THIRD_PARTY_NOTICES.txt" ] && [ -s "$D/$d/LicenseRef-Slint-Royalty-free-2.0.md" ] || { echo "   $d notices missing"; return 1; }
  done
}

stage_readme() {
  say "readme"
  local f; for f in THU/katago-cpu/katago.exe WED/kramnikChess/engine/fairy-stockfish-kramnik.exe SUN/bob.exe; do
    [ -f "$W/$f" ] || { echo "   no $f: the README says it is in (stages katago chess sun)"; return 1; }
  done
  sed "s/@RELEASE@/$SGW_RELEASE/g" "$SGW/packaging/windows/README.txt" | sed 's/$/\r/' > "$W/README.txt"
}

stage_katago() {
  local K="${KATAGO_WIN:-$DATA/THU/katago-win}"
  say "katago: $K into $W"
  [ -f "$K/THU/katago-cpu/katago.exe" ] || { echo "   no $K/THU/katago-cpu/katago.exe: run packaging/windows/build_katago_win.sh and set KATAGO_WIN=<its WORK>/katago-win" >&2; return 1; }
  [ -f "$W/sgw-windows.txt" ] || { echo "   $W is not staged: run the stage 'stage' first" >&2; return 1; }
  mkdir -p "$W/THU" "$W/doc"
  rsync -a "$K/THU/" "$W/THU/"
  rsync -a "$K/doc/katago" "$W/doc/"
  local e pe
  for e in "$W"/THU/katago-cpu/*.exe "$W"/THU/katago/*.exe; do
    [ -f "$e" ] || continue
    pe="$(x86_64-w64-mingw32-objdump -p "$e" | awk '/DLL Name/ {print $3}')"
    if grep -viE '^(kernel32|msvcrt|ws2_32|shlwapi|shell32|user32|advapi32|OpenCL)\.dll$' <<<"$pe" | grep -q .; then
      echo "   $e needs a DLL beyond the system's: $(tr '\n' ' ' <<<"$pe")" >&2; return 1
    fi
  done
  [ -z "$(find "$W/THU/katago" "$W/THU/katago-cpu" -type l | head -1)" ] || { echo "   symbolic links in THU/katago*" >&2; return 1; }
  du -sh "$W/THU/katago" "$W/THU/katago-cpu"
}

stage_sun() {
  local SA="${SGW_SUN_ADDON:-$OUT/sun-win/addon/SeriousGamesWeek-win-$SGW_RELEASE}"
  say "sun: the flight sim from $SA/SUN"
  [ -f "$W/sgw-windows.txt" ] || { echo "   $W is not staged: run 'stage' or 'base' first"; return 1; }
  if [ ! -s "$SA/SUN/bob.exe" ]; then
    CFLAGS="$PREFIX_MAP -ffile-prefix-map=${SGW_BOB:-$HOME/bob}=/bob -UBOB_SRC_DIR" CXXFLAGS="$PREFIX_MAP -ffile-prefix-map=${SGW_BOB:-$HOME/bob}=/bob -UBOB_SRC_DIR" \
    RUSTFLAGS="$RUSTFLAGS --remap-path-prefix=${SGW_BOB:-$HOME/bob}=/bob" \
    OUT="$(dirname "$(dirname "$SA")")" SGW_RUST="$SRC/rust" "${SGW_BOB:-$HOME/bob}/packaging/windows/build_sun_win.sh" engine rust stage
  fi
  local e; for e in bob replaylab-live replaylab-facts replay-analyst; do
    [ -s "$SA/SUN/$e.exe" ] || { echo "   $SA/SUN has no $e.exe"; return 1; }
  done
  [ -d "$SA/SUN/drive_c" ] && [ -d "$SA/SUN/terrain" ] && [ -d "$SA/SUN/doc/bob" ] || { echo "   $SA/SUN is incomplete"; return 1; }
  grep -qaF "installing the game data into" "$W/sgw.exe" || { echo "   $W/sgw.exe cannot start the Windows flight sim (built before SUNWIN-1216)"; return 1; }
  rm -rf "$W/SUN"; cp -r "$SA/SUN" "$W/SUN"
  [ -z "$(find "$W/SUN" -type l | head -1)" ] || { echo "   symbolic links in SUN"; return 1; }
  stage_shortpaths
  local bad; bad="$(cd "$W" && find . | tr 'A-Z' 'a-z' | sort | uniq -d | head -5)"
  [ -z "$bad" ] || { echo "   names that differ only in case:"; echo "$bad"; return 1; }
  du -sh "$W/SUN"
}

stage_source() {
  say "source: $W/source (packaging/tools/source_ship.py --package windows)"
  [ -f "$W/sgw-windows.txt" ] || { echo "   $W is not staged: run 'stage' or 'base' first"; return 1; }
  [ -f "$SGW/packaging/tools/source_ship.py" ] || { echo "   skipped: this tree is the published source"; return 0; }
  local free; free="$(df -BG --output=avail "$OUT" | tail -1 | tr -dc 0-9)"
  [ "${free:-0}" -ge 50 ] || { echo "only ${free} GB free under $OUT (50 GB needed)" >&2; exit 2; }
  SOURCE_SHIP_WORK="$OUT" python3 "$SGW/packaging/tools/source_ship.py" --package windows --release "$SGW_RELEASE" \
      --out "$W/source" | tail -4
  local f t; t="$(mktemp -d "$OUT/source-x.XXXXXX")"
  for f in "$W"/SUN/doc/bob/bob-src-*.tar.zst; do
    [ -f "$f" ] && cp "$W/source/src/bob-src.tar.zst" "$f" && echo "   $f: the stripped flight sim source"
  done
  if [ -d "$W/doc/chess/source" ]; then
    tar --zstd -xf "$W/source/src/packaging-src.tar.zst" -C "$t" sgw/packaging/windows/build_chess_engines.sh
    tar --zstd -xf "$W/source/src/WED_kramnikChess-src.tar.zst" -C "$t" sgw/WED/kramnikChess/engine/kramnik-selfcapture.patch \
        sgw/WED/kramnikChess/engine/lc0-kramnik.patch
    install -m 644 "$t/sgw/packaging/windows/build_chess_engines.sh" "$t"/sgw/WED/kramnikChess/engine/*.patch "$W/doc/chess/source/"
    echo "   doc/chess/source: the stripped build_chess_engines.sh and patches"
  fi
  rm -rf "$t"
  [ -z "$(find "$W/source" -type l | head -1)" ] || { echo "   symbolic links in source/"; return 1; }
  du -sh "$W/source"
}

stage_shortpaths() {
  say "shortpaths: the flight sim's over-long names in $W/SUN"
  python3 "$SGW/packaging/windows/short_paths.py" apply "$W"
}

stage_zip() {
  local Z="SeriousGamesWeek-win-$SGW_RELEASE${SGW_ZIP_SUFFIX:-}.zip"
  say "zip: $OUT/$Z"
  rm -f "$OUT/$Z" "$OUT/$Z.sha256"
  [ ! -f "$SGW/packaging/tools/leak_scan.py" ] || python3 "$SGW/packaging/tools/leak_scan.py" --names "$W" || return 1
  [ ! -f "$SGW/packaging/tools/personal_scan.py" ] || python3 "$SGW/packaging/tools/personal_scan.py" --top 15 --strip-prefix "$W/" "$W" > "$OUT/personal-scan.txt" \
    || { echo "   personal or machine-specific strings in $W ($OUT/personal-scan.txt):"; head -30 "$OUT/personal-scan.txt"; [ -n "${SGW_ALLOW_PERSONAL:-}" ] || return 1; }
  [ ! -f "$SGW/packaging/tools/sat_names_check.sh" ] || SAT_NAMES_GUARD="$SRC/rust/tools/sat_names_guard.py" "$SGW/packaging/tools/sat_names_check.sh" "$W" || return 1
  find "$W" -exec touch -h -d "@$SOURCE_DATE_EPOCH" {} +
  ( cd "$OUT" && find "$(basename "$W")" | LC_ALL=C sort | TZ=UTC nice zip -q -9 -X -@ "$Z" )
  python3 "$SGW/packaging/windows/short_paths.py" gate "$OUT/$Z" --max "${SGW_ZIP_MAX_PATH:-150}" \
    || { rm -f "$OUT/$Z"; echo "   $OUT/$Z deleted: paths too long for Windows Explorer"; return 1; }
  [ ! -f "$SGW/packaging/tools/sat_names_check.sh" ] || SAT_NAMES_GUARD="$SRC/rust/tools/sat_names_guard.py" "$SGW/packaging/tools/sat_names_check.sh" "$OUT/$Z" \
    || { rm -f "$OUT/$Z"; echo "   $OUT/$Z deleted: Sim Racing names check"; return 1; }
  ( cd "$OUT" && sha256sum "$Z" > "$Z.sha256" )
  ls -la "$OUT/$Z"; cat "$OUT/$Z.sha256"
}

stages="${*:-build dds stage katago chess sun notices readme source zip}"
mkdir -p "$OUT"
for st in $stages; do "stage_$st"; done
say "done: $stages"

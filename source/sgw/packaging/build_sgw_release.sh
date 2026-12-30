#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -euo pipefail
SGW="$(cd "$(dirname "$(readlink -f "$0")")/.." && pwd)"
SRC="${SGW_SRC:-$SGW}"
SGW_RELEASE="${SGW_RELEASE:?SGW_RELEASE=YYMMDD-HHMM (the release stamp)}"
[[ "$SGW_RELEASE" =~ ^[0-9]{6}-[0-9]{4}$ ]] || { echo "SGW_RELEASE must be YYMMDD-HHMM (got $SGW_RELEASE)" >&2; exit 2; }
export SGW_RELEASE
S="$SGW_RELEASE"; TOP="SGW-$S"
REL="$(readlink -m "${REL:-$SGW/out/release-$S}")"; WORK="$REL/work"; STAGE="$WORK/stage"
export SOURCE_DATE_EPOCH="${SOURCE_DATE_EPOCH:-$(date -u -d "20${S:0:2}-${S:2:2}-${S:4:2} ${S:7:2}:${S:9:2}" +%s)}"
MAX="${SGW_SIZE_MAX:-2000000000}"; export SGW_SIZE_MAX="$MAX"
LINUX_FILE="${SGW_LINUX_FILE:-SGW-linux-$S.AppImage}" WIN_FILE="SGW-windows-$S.zip"
LIN_IN="${SGW_LIN_APPDIR:-$REL/lin/sgw.AppDir}" WIN_IN="${SGW_WIN_FOLDER:-$REL/win/$TOP}"
export SAT_NAMES_GUARD="${SAT_NAMES_GUARD:-$SRC/rust/tools/sat_names_guard.py}"
export SAT_BANNED_NAMES="${SAT_BANNED_NAMES:-$SRC/out/driver-names-1218/banned.txt}"
data_zips() {
  DATA_ZIPS=()
  if [ -f "$REL/SGW-data-$S.zip" ]; then DATA_ZIPS=("SGW-data-$S.zip")
  else local f; for f in "$REL"/SGW-data-"$S"-*of*.zip; do [ -f "$f" ] && DATA_ZIPS+=("$(basename "$f")"); done; fi
  [ ${#DATA_ZIPS[@]} -gt 0 ] || { echo "   no data file in $REL: run the data stage first" >&2; return 1; }
}
fill() {
  python3 - "$1" "$S" "${DATA_ZIPS[@]}" <<'PY'
import sys
t, s, z = open(sys.argv[1]).read(), sys.argv[2], sys.argv[3:]
one = len(z) == 1
for k, v in {"@RELEASE@": s, "@STAMP@": s, "@DATA_FILES@": " and ".join(z), "@DATA_MD@": " + ".join("`%s`" % n for n in z),
             "@DATA_WORD@": "data file" if one else "data files", "@DATA_IT@": "it" if one else "them",
             "@DATA_EACH@": "the data file" if one else "each data file"}.items():
    t = t.replace(k, v)
sys.stdout.write(t)
PY
}
say() { printf '\n>> %s  (%s)\n' "$*" "$(date +%T)"; }
free_check() {
  local free; free="$(df -BG --output=avail "$REL" | tail -1 | tr -dc 0-9)"
  [ "${free:-0}" -ge 50 ] || { echo "only ${free} GB free under $REL (50 GB needed)" >&2; exit 2; }
}
zip_tree() {
  local d="$1" z="$2"
  rm -f "$z"
  find "$d/$TOP" -exec touch -h -d "@$SOURCE_DATE_EPOCH" {} +
  ( cd "$d" && find "$TOP" | LC_ALL=C sort | TZ=UTC nice zip -q -9 -X -@ "$z" )
  ls -la "$z"
}
scan() {
  [ -f "$SGW/packaging/tools/leak_scan.py" ] || { echo "   no scan of $1: this tree is the published source"; return 0; }
  python3 "$SGW/packaging/tools/leak_scan.py" --names "$2" || return 1
  local log="$WORK/scan-$(basename "$2").txt"
  python3 "$SGW/packaging/tools/personal_scan.py" --top 15 --strip-prefix "$2/" "$2" > "$log" \
    || { echo "   personal or machine-specific strings in $1 ($log):"; head -30 "$log"; [ -n "${SGW_ALLOW_PERSONAL:-}" ] || return 1; }
  echo "   personal scan $1: $(grep -m1 '^files scanned' "$log" || tail -1 "$log")"
  "$SGW/packaging/tools/sat_names_check.sh" "$2" || return 1
  echo "   Sim Racing names check $1: clean"
}

stage_build() {
  say "build: the AppDir and the Windows folder of $S (no packing)"
  free_check
  OUT="$REL/lin" "$SGW/packaging/build_sgw_appimage.sh" base python mon tue wed thu fri sat sun rustgames rustdoc headtracker opentrack source stamp
  OUT="$REL/win" "$SGW/packaging/build_sgw_windows.sh" build dds stage katago chess sun notices readme source
}

stage_import() {
  say "import: the staged trees from $IMPORT_APPIMAGE and $IMPORT_WINZIP"
  free_check
  local L="$WORK/in-lin" Wd="$WORK/in-win"
  rm -rf "$L" "$Wd"; mkdir -p "$L" "$Wd"
  ( cd "$L" && "$(readlink -f "$IMPORT_APPIMAGE")" --appimage-extract >/dev/null )
  unzip -q "$IMPORT_WINZIP" -d "$Wd"
  local t; t="$(ls "$Wd")"
  [ "$(head -1 "$Wd/$t/sgw-windows.txt" | tr -d '\r')" = "$S" ] || { echo "   $IMPORT_WINZIP is not release $S"; return 1; }
  [ "$t" = "$TOP" ] || mv "$Wd/$t" "$Wd/$TOP"
  [ "$(head -1 "$L/squashfs-root/usr/share/sgw/.build-stamp")" = "$S" ] || { echo "   $IMPORT_APPIMAGE is not release $S"; return 1; }
  echo "   use: SGW_LIN_APPDIR=$L/squashfs-root SGW_WIN_FOLDER=$Wd/$TOP"
}

stage_split() {
  say "split: the data parts, the Windows folder's rest, the AppDir without the data"
  free_check
  rm -rf "$STAGE"
  python3 "$SGW/packaging/tools/release_pack.py" split --stamp "$S" --win "$WIN_IN" --lin "$LIN_IN" --out "$STAGE" ${SGW_ALLOW_DATA_DIFF:+--allow-diff}
  local o
  for o in ${SGW_OVERLAY_LIN:-}; do echo "   overlay $o -> the AppDir"; rsync -a "$o/" "$STAGE/linux/sgw.AppDir/"; done
  for o in ${SGW_OVERLAY_WIN:-}; do echo "   overlay $o -> the Windows folder"; rsync -a "$o/" "$STAGE/windows/$TOP/"; done
}

stage_linux() {
  say "linux: $REL/$LINUX_FILE"
  local A="$STAGE/linux/sgw.AppDir" I="$STAGE/linux/sgw.AppDir/usr/share/sgw" b
  [ -d "$A" ] || { echo "   no $A: run split first"; return 1; }
  rm -f "$A/AppRun" "$I/SUN/bob.AppDir/AppRun"
  local r; for r in "AppRun:$A/AppRun" "bob-AppRun:$I/SUN/bob.AppDir/AppRun"; do
    python3 "$SGW/packaging/tools/strip_comments.py" --stdin shell < "$SGW/packaging/${r%%:*}" > "${r#*:}" && [ -s "${r#*:}" ] && chmod 755 "${r#*:}" || return 1
  done
  data_zips; rm -f "$I/DATA_PARTS.txt"; printf '%s\n' "${DATA_ZIPS[@]}" > "$I/DATA_PARTS.txt"
  [ "$(head -1 "$I/.build-stamp")" = "$S" ] || { echo "   the AppDir is not release $S"; return 1; }
  for b in "$I/bin/sgw-rs" "$A/usr/bin/biq" "$I/TUE/vancouver-ultimate" "$I/bin/racer" "$I/bin/racer_launcher"; do
    [ -e "$b" ] || continue
    grep -qaF "$S" "$b" || { echo "   $b was not built as release $S"; return 1; }
  done
  grep -qaF "MANIFEST-data.txt" "$I/bin/sgw-rs" || { echo "   $I/bin/sgw-rs cannot find the data file (built before PACK3-1220)"; return 1; }
  [ ! -e "$I/SAT/jrpkg" ] || { echo "   the AppDir still holds the data"; return 1; }
  rm -f "$I/MANIFEST-linux.txt"
  python3 "$SGW/packaging/tools/release_pack.py" manifest --stamp "$S" --pack linux --into usr/share/sgw "$A"
  chmod -R a+rX "$A"
  find "$A" -exec touch -h -d "@$SOURCE_DATE_EPOCH" {} +
  scan "the AppDir" "$A"
  local T="${APPIMAGETOOL:-$HOME/opt/appimagetool/appimagetool-x86_64.AppImage}"
  rm -f "$REL/$LINUX_FILE"
  ARCH=x86_64 nice -n 10 "$T" -n "$A" "$REL/$LINUX_FILE" > "$WORK/appimagetool.log" 2>&1 || { tail -20 "$WORK/appimagetool.log"; return 1; }
  ls -la "$REL/$LINUX_FILE"
}

stage_data() {
  local d="$STAGE/data" one="$REL/SGW-data-$S.zip" size i n
  [ -d "$d/$TOP" ] || { echo "   no $d/$TOP: run split first"; return 1; }
  say "data: $one"
  rm -f "$REL"/SGW-data-"$S"*.zip "$d/$TOP/DATA_STAMP" "$d/$TOP"/MANIFEST-data*.txt; rm -rf "$STAGE"/data-[0-9]*
  python3 "$SGW/packaging/tools/release_pack.py" manifest --stamp "$S" --part 1 --parts 1 "$d/$TOP"
  zip_tree "$d" "$one"
  size="$(stat -c %s "$one")"
  if [ "$size" -lt "$MAX" ]; then echo "   one data file: $size bytes, $((MAX - size)) below the gate $MAX"; return 0; fi
  echo "   one data file would be $size bytes, $((size - MAX)) over the gate $MAX: the data goes in parts"
  rm -f "$one" "$d/$TOP/DATA_STAMP" "$d/$TOP/MANIFEST-data.txt"
  python3 "$SGW/packaging/tools/release_pack.py" parts --stamp "$S" --out "$STAGE"
  n="$(ls -d "$STAGE"/data-[0-9]* | wc -l)"
  for i in $(seq 1 "$n"); do
    say "data part $i of $n: $REL/SGW-data-$S-${i}of$n.zip"
    python3 "$SGW/packaging/tools/release_pack.py" manifest --stamp "$S" --part "$i" --parts "$n" "$STAGE/data-$i/$TOP"
    zip_tree "$STAGE/data-$i" "$REL/SGW-data-$S-${i}of$n.zip"
  done
}

stage_windows() {
  say "windows: $REL/$WIN_FILE"
  local Wd="$STAGE/windows/$TOP"
  [ -f "$Wd/sgw-windows.txt" ] || { echo "   no $Wd: run split first"; return 1; }
  grep -qaF "MANIFEST-data.txt" "$Wd/sgw.exe" || { echo "   $Wd/sgw.exe cannot check the data (built before PACK3-1220)"; return 1; }
  grep -qaF "$S" "$Wd/sgw.exe" || { echo "   sgw.exe was not built as release $S"; return 1; }
  rm -f "$Wd/README.txt" "$Wd/DATA_PARTS.txt" "$Wd/MANIFEST-windows.txt"
  data_zips
  fill "$SGW/packaging/windows/README.txt" | sed 's/$/\r/' > "$Wd/README.txt"
  printf '%s\r\n' "${DATA_ZIPS[@]}" > "$Wd/DATA_PARTS.txt"
  python3 "$SGW/packaging/tools/release_pack.py" manifest --stamp "$S" --pack windows "$Wd"
  zip_tree "$STAGE/windows" "$REL/$WIN_FILE"
}

stage_verify() {
  say "verify: sizes, paths, personal strings, Sim Racing names"
  local f ok=0
  data_zips
  for f in "${DATA_ZIPS[@]}" "$WIN_FILE" "$LINUX_FILE"; do [ -f "$REL/$f" ] || { echo "   missing $REL/$f"; return 1; }; done
  "$SGW/packaging/tools/size_gate.sh" "${DATA_ZIPS[@]/#/$REL/}" "$REL/$WIN_FILE" "$REL/$LINUX_FILE" || ok=1
  python3 "$SGW/packaging/tools/release_pack.py" gate --max "${SGW_ZIP_MAX_PATH:-150}" "${DATA_ZIPS[@]/#/$REL/}" "$REL/$WIN_FILE" || ok=1
  for f in "${DATA_ZIPS[@]}" "$WIN_FILE"; do scan "$f" "$REL/$f" || ok=1; done
  local X="$WORK/check-appimage"; rm -rf "$X"; mkdir -p "$X"
  ( cd "$X" && "$REL/$LINUX_FILE" --appimage-extract >/dev/null )
  scan "$LINUX_FILE" "$X/squashfs-root" || ok=1
  rm -rf "$X"
  [ "$ok" = 0 ] || { echo "   verify FAILED"; return 1; }
  echo "   verify: every gate passed"
}

stage_sums() {
  say "sums: SHA256SUMS, RELEASE_NOTES.md"
  local f
  data_zips
  ( cd "$REL" && sha256sum "${DATA_ZIPS[@]}" "$LINUX_FILE" "$WIN_FILE" > SHA256SUMS ) && cat "$REL/SHA256SUMS"
  local table=""
  for f in "$LINUX_FILE" "$WIN_FILE" "${DATA_ZIPS[@]}"; do
    table+="| $f | $(awk "BEGIN{printf \"%.2f GB\", $(stat -c %s "$REL/$f")/1e9}") |"$'\n'
  done
  fill "$SGW/packaging/release/RELEASE_NOTES.md" | python3 -c 'import sys; sys.stdout.write(sys.stdin.read().replace("@FILES@", sys.argv[1].rstrip("\n")))' "$table" > "$REL/RELEASE_NOTES.md"
  echo "   $REL/RELEASE_NOTES.md"
  [ -n "${SGW_KEEP_WORK:-}" ] || { rm -rf "$WORK"; echo "   removed $WORK"; }
}

stages="${*:-build split data linux windows verify sums}"
mkdir -p "$REL" "$WORK"
for st in $stages; do "stage_$st"; done
say "done: $stages"

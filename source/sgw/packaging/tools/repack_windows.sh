#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -euo pipefail
SGW="$(cd "$(dirname "$(readlink -f "$0")")/../.." && pwd)"
SUFFIX=-r2-full OVERLAYS=() SOURCE=0 WORK="" KEEP=0 OLD=""
while [ $# -gt 0 ]; do
  case "$1" in
    --suffix) SUFFIX="$2"; shift 2 ;;
    --overlay) OVERLAYS+=("$(readlink -f "$2")"); shift 2 ;;
    --source) SOURCE=1; shift ;;
    --work) WORK="$2"; shift 2 ;;
    --keep) KEEP=1; shift ;;
    -h|--help) sed -n '2,15p' "$0"; exit 0 ;;
    -*) echo "unknown option $1" >&2; exit 2 ;;
    *) OLD="$(readlink -f "$1")"; shift ;;
  esac
done
[ -f "$OLD" ] || { echo "usage: $0 [--suffix S] [--overlay DIR]... [--source] [--work DIR] [--keep] OLD.zip" >&2; exit 2; }
for o in "${OVERLAYS[@]}"; do [ -d "$o" ] || { echo "no overlay folder $o" >&2; exit 2; }; done
DEST="$(dirname "$OLD")"
say() { printf '\n>> %s  (%s)\n' "$*" "$(date +%T)"; }

top="$(zipinfo -1 "$OLD" | cut -d/ -f1 | sort -u)"
[ "$(wc -l <<<"$top")" = 1 ] || { echo "$OLD has more than one top folder" >&2; exit 2; }
rel="$(unzip -p "$OLD" "$top/sgw-windows.txt" | head -1 | tr -d '\r')"
[[ "$rel" =~ ^[0-9]{6}-[0-9]{4}$ ]] || { echo "$OLD: no release stamp in $top/sgw-windows.txt" >&2; exit 2; }
Z="SeriousGamesWeek-win-$rel$SUFFIX.zip"
[ "$DEST/$Z" != "$OLD" ] && [ ! -e "$DEST/$Z" ] || { echo "$DEST/$Z exists: not replaced (another --suffix)" >&2; exit 2; }
WORK="$(readlink -m "${WORK:-$DEST/repack-$rel}")"
[ ! -e "$WORK" ] || { echo "$WORK exists: remove it or give --work" >&2; exit 2; }
mkdir -p "$WORK"
free="$(df -BG --output=avail "$WORK" | tail -1 | tr -dc 0-9)"
[ "${free:-0}" -ge 50 ] || { echo "only ${free} GB free under $WORK (50 GB needed)" >&2; rmdir "$WORK"; exit 2; }
T="$WORK/SGW-$rel"

say "unpack $OLD (release $rel, top folder $top/) into $T"
mkdir "$WORK/unz"; unzip -q "$OLD" -d "$WORK/unz"; mv "$WORK/unz/$top" "$T"; rmdir "$WORK/unz"

for o in "${OVERLAYS[@]}"; do
  say "overlay $o"
  rsync -a --itemize-changes "$o/" "$T/" | { grep -v '^\.d' || true; } | sed 's/^/   /'
done
[ -z "$(find "$T" -type l | head -1)" ] || { echo "   symbolic links in the folder (a zip for Windows cannot hold them)" >&2; exit 1; }
for e in sgw.exe biq.exe racer.exe racer_launcher.exe TUE/vancouver-ultimate.exe; do
  grep -qaF "$rel" "$T/$e" || { echo "   $e was not built as release $rel" >&2; exit 1; }
done
for o in "${OVERLAYS[@]}"; do
  while IFS= read -r e; do
    if x86_64-w64-mingw32-objdump -h "$o/$e" 2>/dev/null | grep -q '\.debug_'; then echo "   warning: $e has debug sections (not stripped)"; fi
  done < <(cd "$o" && find . -iname '*.exe' -o -iname '*.dll')
done

stages="shortpaths"; [ "$SOURCE" = 1 ] && { cp "$T/source/MANIFEST.txt" "$WORK/MANIFEST.old"; stages+=" source"; }
stages+=" zip"
OUT="$WORK" SGW_RELEASE="$rel" SGW_ZIP_SUFFIX="$SUFFIX" "$SGW/packaging/build_sgw_windows.sh" $stages
if [ "$SOURCE" = 1 ]; then
  say "source archives whose commit or contents changed"
  d="$(diff <(tail -n +5 "$WORK/MANIFEST.old") <(tail -n +5 "$T/source/MANIFEST.txt") | grep '^[<>]' || true)"
  sed 's/^/   /' <<<"${d:-none}"
fi
mv "$WORK/$Z" "$WORK/$Z.sha256" "$DEST/"
echo "   personal-string scan: $(grep -m1 '^files scanned' "$WORK/personal-scan.txt")"
say "done: $DEST/$Z"
cat "$DEST/$Z.sha256"
if [ "$KEEP" = 1 ]; then echo "   kept $WORK"; else rm -rf "$WORK"; fi

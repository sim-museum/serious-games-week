#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
# BUILD: ./verify_macos.sh [smoke]   checks out/SGW-macos-<release>.zip with the data zip, unzipped into out/verify (kit folder only)
# BUILD: without "smoke" no window opens; with it each day's game opens its window for a few seconds (HOME is out/verify/home)
set -uo pipefail

KIT="$(cd "$(dirname "$0")" && pwd)"
REL="${SGW_RELEASE:-$(head -1 "$KIT/RELEASE.txt" 2>/dev/null || true)}"
Z="${SGW_MAC_ZIP:-$KIT/out/SGW-macos-$REL.zip}"
V="$KIT/out/verify"
T="$V/SGW-$REL"
H="$V/home"
LOG="$V/logs"
REPORT="$V/REPORT.txt"
SMOKE=0; [ "${1:-}" = smoke ] && SMOKE=1
DATA=""
for f in "${SGW_DATA_ZIP:-}" "$KIT/SGW-data-$REL.zip" "$KIT/../SGW-data-$REL.zip"; do [ -n "$f" ] && [ -f "$f" ] && { DATA="$(cd "$(dirname "$f")" && pwd)/$(basename "$f")"; break; }; done

PASS=0 FAIL=0 SKIP=0
mkdir -p "$LOG"
: > "$REPORT"
res() { printf '%-7s %s\n' "$1" "$2" | tee -a "$REPORT"; case "$1" in PASS) PASS=$((PASS+1));; FAIL) FAIL=$((FAIL+1));; *) SKIP=$((SKIP+1));; esac; }

tmo() {
  local t="$1"; shift
  "$@" <&0 & local pid=$! i=0
  while kill -0 "$pid" 2>/dev/null; do
    if [ "$i" -ge $((t * 10)) ]; then kill -TERM "$pid" 2>/dev/null; sleep 2; kill -KILL "$pid" 2>/dev/null; wait "$pid" 2>/dev/null; return 124; fi
    sleep 0.1; i=$((i + 1))
  done
  wait "$pid"
}

echo "Serious Games Week $REL: verify of $Z" | tee -a "$REPORT"
[ -f "$Z" ] || { res FAIL "no $Z (run ./build_macos.sh first)"; exit 1; }
if [ -f "$Z.sha256" ] && (cd "$(dirname "$Z")" && shasum -a 256 -c --quiet "$(basename "$Z").sha256"); then res PASS "zip checksum ($Z.sha256)"; else res FAIL "zip checksum"; fi
size="$(stat -f %z "$Z")"; [ "$size" -lt 2000000000 ] && res PASS "zip size $size bytes (< 2,000,000,000)" || res FAIL "zip size $size bytes"

rm -rf "$V/SGW-$REL" "$H"; mkdir -p "$H"
(cd "$V" && unzip -n -q "$Z") && res PASS "unzip the Mac file" || res FAIL "unzip the Mac file"
if [ -n "$DATA" ]; then
  python3 "$KIT/build/src/sgw/packaging/tools/release_pack.py" gate --max 150 "$Z" "$DATA" > "$LOG/gate.txt" 2>&1 && res PASS "path gate with $(basename "$DATA") (one top folder, no file in two zips)" || res FAIL "path gate (out/verify/logs/gate.txt)"
  (cd "$V" && unzip -n -q "$DATA") && res PASS "unzip the data file into the same folder" || res FAIL "unzip the data file"
else
  res SKIP "no SGW-data-$REL.zip beside the kit (or SGW_DATA_ZIP): data checks skipped"
fi
[ "$(head -1 "$T/sgw-macos.txt" 2>/dev/null)" = "$REL" ] && res PASS "sgw-macos.txt is release $REL" || res FAIL "sgw-macos.txt"
grep -q "^stamp $REL" "$T/MANIFEST-macos.txt" 2>/dev/null && res PASS "MANIFEST-macos.txt" || res FAIL "MANIFEST-macos.txt"

codesign --verify --deep --strict "$T/Serious Games Week.app" > "$LOG/codesign.txt" 2>&1 && res PASS "codesign --verify the app (ad hoc)" || res FAIL "codesign the app (out/verify/logs/codesign.txt)"
spctl --assess --type execute -vv "$T/Serious Games Week.app" > "$LOG/spctl.txt" 2>&1 && res PASS "Gatekeeper accepts the app" || res SKIP "Gatekeeper: not notarised (expected; xattr -dr com.apple.quarantine, README.txt step 3)"

bad=0
while IFS= read -r f; do
  file "$f" | grep -q 'Mach-O' || continue
  file "$f" | grep -q arm64 || { echo "not arm64: $f" >> "$LOG/libs.txt"; bad=1; }
  codesign --verify "$f" 2>/dev/null || { echo "not signed: $f" >> "$LOG/libs.txt"; bad=1; }
  otool -L "$f" | tail -n +2 | awk '{print $1}' | while IFS= read -r lib; do
    case "$lib" in /usr/lib/*|/System/Library/*|@executable_path/*|@loader_path/*|@rpath/libdds.dylib) ;; *) echo "$f needs $lib" >> "$LOG/libs.txt" ;; esac
  done
done < <(find "$T" -type f \( -perm -u+x -o -name '*.dylib' \) -not -path "$T/source/*")
[ "$bad" = 0 ] && ! grep -q needs "$LOG/libs.txt" 2>/dev/null && res PASS "every program arm64, signed, needing only macOS's and its own libraries" || res FAIL "programs and libraries (out/verify/logs/libs.txt)"

export HOME="$H"
cd "$T" || exit 1
tmo 300 ./sgw doctor > "$LOG/doctor.txt" 2>&1; rc=$?
[ "$rc" = 0 ] && res PASS "sgw doctor (out/verify/logs/doctor.txt)" || res FAIL "sgw doctor rc $rc (out/verify/logs/doctor.txt)"
for w in "found   KataGo CPU build" "found   KataGo OpenCL build" "found   fairy-stockfish-kramnik" "found   lc0 CPU build" "found   Bridge" "Flight Sim: Combat Flight Sim 1940" "found   Ultimate" "found   Sim Racing"; do
  grep -aqF "$w" "$LOG/doctor.txt" && res PASS "doctor: $w" || res FAIL "doctor does not say: $w"
done
if [ -n "$DATA" ]; then
  SGW_DATA_NO_WINDOW=1 tmo 1200 ./sgw data verify > "$LOG/data-verify.txt" 2>&1 && res PASS "sgw data verify: $(head -1 "$LOG/data-verify.txt")" || res FAIL "sgw data verify (out/verify/logs/data-verify.txt)"
fi
printf 'uci\nisready\nquit\n' | tmo 30 ./WED/kramnikChess/engine/fairy-stockfish-kramnik > "$LOG/fsf.txt" 2>&1; grep -q readyok "$LOG/fsf.txt" && res PASS "Fairy-Stockfish answers uci" || res FAIL "Fairy-Stockfish (out/verify/logs/fsf.txt)"
tmo 30 ./THU/katago-cpu/katago version > "$LOG/katago.txt" 2>&1 && res PASS "KataGo (processor) runs: $(head -1 "$LOG/katago.txt")" || res FAIL "KataGo (out/verify/logs/katago.txt)"
tmo 30 ./THU/katago/katago version > "$LOG/katago-opencl.txt" 2>&1 && res PASS "KataGo (OpenCL) runs" || res FAIL "KataGo OpenCL (out/verify/logs/katago-opencl.txt)"
tmo 30 ./WED/kramnikChess/engine/lc0-kramnik --help > "$LOG/lc0.txt" 2>&1; grep -qi "usage\|lc0" "$LOG/lc0.txt" && res PASS "lc0 runs" || res FAIL "lc0 (out/verify/logs/lc0.txt)"
SGW_SMOKE= tmo 60 ./sgw pads > "$LOG/pads.txt" 2>&1 && res PASS "sgw pads: $(grep -a -m1 '^SDL' "$LOG/pads.txt")" || res FAIL "sgw pads (out/verify/logs/pads.txt)"

if [ "$SMOKE" = 1 ] && [ -n "$DATA" ]; then
  for w in menu poker ultimate chess go bridge racing flight; do
    arg="$w"; [ "$w" = menu ] && arg=""
    SGW_SMOKE=1 tmo 180 ./sgw $arg > "$LOG/smoke-$w.txt" 2>&1; rc=$?
    [ "$rc" = 0 ] && res PASS "smoke: sgw $w opens its window and closes" || res FAIL "smoke: sgw $w rc $rc (out/verify/logs/smoke-$w.txt)"
  done
else
  res SKIP "the smoke of the seven days (./verify_macos.sh smoke, with the data file; windows open for a few seconds)"
fi
echo "result: $PASS passed, $FAIL failed, $SKIP skipped (out/verify/REPORT.txt)" | tee -a "$REPORT"
[ "$FAIL" = 0 ]

#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -u
cd "$(dirname "$0")/.." || exit 2
out="${1:-${TMPDIR:-/tmp}/bob_period_rivers_test}"
mkdir -p "$out"
rc=0; pass=0
ok()   { pass=$((pass + 1)); echo "PASS $1"; }
fail() { rc=1; echo "FAIL $1"; }
expect() { local f="$4" miss=0; while IFS= read -r l; do grep -aqxF -- "$l" "$f" || { miss=1; echo "  missing: $l"; }; done <<< "$3"; [ $miss -eq 0 ] && ok "i$1 $2" || fail "i$1 $2"; }

py=""
if command -v python3 >/dev/null && python3 -c "import numpy" 2>/dev/null; then py=python3; fi
if [ -n "$py" ]; then
  cat > "$out/riv.json" <<'EOF'
{"format":"rivers1","km":{},"lines":[
 {"src":"npe","class":"river","width_m":40.0,"pts":[[131200.0,26300.0],[132000.0,26400.0],[133000.0,26350.0]]},
 {"src":"npe","class":"stream","width_m":8.0,"pts":[[131300.0,26900.0],[131900.0,26950.0]]}]}
EOF
  cat > "$out/keep.json" <<'EOF'
{"format":"keep1","zones":[{"id":1,"kind":"radar","poly":[[131800.0,26200.0],[132100.0,26200.0],[132100.0,26500.0],[131800.0,26500.0]]}]}
EOF
  $py -I tools/terrain/rivers_bin.py "$out/riv.json" "$out/keep.json" "$out/clip.bin" > "$out/clip_build.txt" || fail "rivers_bin.py build"
  for b in "100 20" "101 20"; do $py -I tools/terrain/rivers_bin.py dump "$out/clip.bin" $b; done > "$out/clip_py.txt"
  $py -I - "$out/water.npz" <<'PYEOF'
import sys, numpy as np
B = 1310.72; px = 32; cell = B / px; n = 512 * px
w = np.zeros((n, n), bool)
c0, c1 = int(132400 // cell), int(132800 // cell); r1, r0 = n - 1 - int(26200 // cell), n - 1 - int(26600 // cell)
w[r0:r1 + 1, c0:c1 + 1] = True
np.savez_compressed(sys.argv[1], water=np.packbits(w, axis=None), shape=np.array(w.shape), px=px)
PYEOF
  $py -I tools/terrain/rivers_bin.py "$out/riv.json" "$out/keep.json" "$out/water.bin" --water "$out/water.npz" > "$out/water_build.txt" || fail "rivers_bin.py --water"
  $py -I - "$out/water.bin" > "$out/water_check.txt" <<'PYEOF'
import sys, numpy as np
sys.path.insert(0, 'tools/terrain')
import rivers_bin as rb
h, body = rb.read(sys.argv[1]); data = memoryview(body)[rb.IDX.size * rb.NB * rb.NB:]
dmin = 1e9; n = 0
for bx in (100, 101, 102):
    loff, cnt, keep, _, moff = rb.IDX.unpack_from(body, rb.IDX.size * (20 * rb.NB + bx)); o = loff
    for _ in range(cnt):
        c, w, fl, _, np_, _ = rb.LINE.unpack_from(data, o); o += rb.LINE.size
        q = np.frombuffer(data[o:o + 4 * np_], dtype='<i2').reshape(-1, 2).astype(float) / 16 * rb.TEX_M + (bx * rb.BLOCK_M, 20 * rb.BLOCK_M); o += 4 * np_
        n += 1
        for t in np.linspace(0, 1, 50):
            for a, b in zip(q[:-1], q[1:]):
                x, y = a + (b - a) * t
                dx = max(132400 - x, 0, x - 132800); dy = max(26200 - y, 0, y - 26600); dmin = min(dmin, (dx * dx + dy * dy) ** 0.5)
print('lines %d nearest %.0f' % (n, dmin))
PYEOF
else
  echo "SKIP clip + keep cut (no python3 with numpy)"
fi

for arch in 32 64; do
  c++ -m$arch -O2 -std=c++11 -Wall -Wextra -ISRC/compat SRC/compat/bob_period_rivers.cpp tools/bob_period_rivers_test.cpp -lz \
      -o "$out/rv_test$arch" || { echo "FAIL: build -m$arch"; exit 1; }
  t="$out/rv_test$arch"; o="$out/i$arch"; mkdir -p "$o"
  run() { local name="$1"; shift; env -u BOB_PERIOD_RIVERS -u BOB_PERIOD_GROUND_FILE -u BOB_TRACE_PERIOD "$@" > "$o/$name.txt" 2> "$o/$name.err"; }
  "$t" write "$o/t.bin" || fail "i$arch write"
  run b10 "$t" dump "$o/t.bin" 10 20
  expect $arch "parse: lines, classes, widths, points" "begin 1
block 10,20 keep 0 lines 2
line 0 cls 3 w 40 fl 0 n 2: 0,0 4096,4096
line 1 cls 4 w 24 fl 0 n 3: -50,2000 1000,2100 4150,1900" "$o/b10.txt"
  run b11 "$t" dump "$o/t.bin" 11 20
  expect $arch "keep: whole block" "begin 1
block 11,20 keep 1 lines 0" "$o/b11.txt"
  run b12 "$t" dump "$o/t.bin" 12 20
  m=$(printf '1111000000000000 %.0s' $(seq 16)); m="mask ${m% }"
  expect $arch "keep: mask cells" "begin 1
block 12,20 keep 2 lines 1
line 0 cls 3 w 32 fl 0 n 2: 100,2048 4000,2048
$m" "$o/b12.txt"
  run b12c0 "$t" dump "$o/t.bin" 12 20 128 0 256 256
  m=$(printf '1111111111111111 %.0s' $(seq 16)); m="mask ${m% }"
  m2=$(printf '1111000011111111 %.0s' $(seq 16)); m2="mask ${m2% }"
  expect $arch "keep: class 0 (no map data) keeps the game's rivers" "$m2" "$o/b12c0.txt"
  run b13 "$t" dump "$o/t.bin" 13 20
  expect $arch "a line running past the data is refused" "begin 0
block 13,20 keep 1 lines 0" "$o/b13.txt"
  env -u BOB_PERIOD_GROUND_FILE BOB_PERIOD_RIVERS=0 "$t" dump "$o/t.bin" 10 20 > "$o/off.txt" 2> "$o/off.err"
  expect $arch "switch BOB_PERIOD_RIVERS=0: nothing drawn, every river kept" "begin 0
block 10,20 keep 1 lines 0" "$o/off.txt"
  [ -s "$o/off.err" ] && fail "i$arch switch off reads no file" || ok "i$arch switch off reads no file"
  run miss "$t" dump "$o/none.bin" 10 20
  expect $arch "missing file" "begin 0" "$o/miss.txt"
  grep -aq "cannot open" "$o/miss.err" && ok "i$arch missing file message" || fail "i$arch missing file message"
  { printf 'BOBRTE1\0'; tail -c +9 "$o/t.bin"; } > "$o/bad.bin"
  run bad "$t" dump "$o/bad.bin" 10 20
  expect $arch "bad magic (a roads file) refused" "begin 0" "$o/bad.txt"
  head -c 200 "$o/t.bin" > "$o/cut.bin"
  run cut "$t" dump "$o/cut.bin" 10 20
  expect $arch "cut body refused" "begin 0" "$o/cut.txt"
  if [ -n "$py" ]; then
    for b in "100 20" "101 20"; do run clip "$t" dump "$out/clip.bin" $b; grep -av '^begin' "$o/clip.txt"; done > "$o/clip_cpp.txt"
    if cmp -s "$o/clip_cpp.txt" "$out/clip_py.txt"; then ok "i$arch clip + keep cut: reader == rivers_bin.py ($(grep -ac '^line' "$o/clip_cpp.txt") block lines)"
    else fail "i$arch clip + keep cut: reader != rivers_bin.py"; diff "$o/clip_cpp.txt" "$out/clip_py.txt" | head -n 6; fi
  fi
done
if [ -n "$py" ]; then
  n=$(grep -ac '^line' "$out/clip_py.txt"); [ "$n" -ge 3 ] && ok "clip: the zone cuts the river ($n block lines)" || fail "clip: $n block lines"
  grep -aq "cut by keep zones 0.3 km" "$out/clip_build.txt" && ok "keep cut 0.3 km" || { fail "keep cut length"; cat "$out/clip_build.txt"; }
  d=$(awk '{print $4}' "$out/water_check.txt")
  [ -n "$d" ] && [ "$d" -ge 260 ] && grep -aq "cut within 300 m of the game's water" "$out/water_build.txt" \
    && ok "water cut: no map line within 300 m of the game's water (nearest $d m, 41 m cells)" || { fail "water cut"; cat "$out/water_check.txt" "$out/water_build.txt"; }
  m=$(grep -a -A2 '^block 101,20' "$out/clip_py.txt" | grep -a '^mask')
  [ "$(grep -a '^block 101,20' "$out/clip_py.txt" | cut -d' ' -f4)" = 2 ] && [ "${m: -1}" = 1 ] && [ "${m:5:1}" = 0 ] \
    && ok "near mask: no map river within 400 m keeps the game's rivers" || fail "near mask"
fi
d=0; for f in "$out"/i32/*.txt; do cmp -s "$f" "$out/i64/$(basename "$f")" || { d=1; echo "differs: $(basename "$f")"; }; done
[ $d -eq 0 ] && ok "i386 and x86_64 outputs identical ($(ls "$out"/i32/*.txt | wc -l) files)" || fail "i386 / x86_64 outputs differ"
echo "$pass passed, rc $rc"
exit $rc

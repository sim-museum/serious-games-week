#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# The stage-1 gate: the Rust sim against the GDScript sim, tick by tick (tools/godot/sim_trace.gd vs examples/vu_trace).
#   rust/tools/compare_seeds.sh [TICKS] [MODE] [SEEDS...]     e.g.  rust/tools/compare_seeds.sh 60000 match 1 2 3
# Exit 0 only if every seed's two traces are identical. Traces go to $VU_TRACE_DIR (default: a temp dir).
set -u
cd "$(dirname "$0")/../.."
TICKS=${1:-60000}; MODE=${2:-match}; shift 2 2>/dev/null; SEEDS=${*:-1 2 3 4 5 6 7 8}
OUT=${VU_TRACE_DIR:-$(mktemp -d)}
PATH=$HOME/.cargo/bin:$PATH
(cd rust && cargo build --release -q -p vu_sim --features match --example vu_trace) || exit 2
TD=$(cd rust && cargo metadata --format-version 1 --no-deps | python3 -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')
for s in $SEEDS; do
  ( timeout -k 5 1800 godot --headless --path . --script rust/tools/godot/sim_trace.gd -- "$s" "$TICKS" "$OUT/g$s.bin" "$MODE" >"$OUT/g$s.log" 2>&1
    "$TD"/release/examples/vu_trace "$s" "$TICKS" "$OUT/r$s.bin" "$MODE" >"$OUT/r$s.log" 2>&1 ) &
done
wait
rc=0
for s in $SEEDS; do
  r=$(python3 rust/tools/trace_diff.py "$OUT/g$s.bin" "$OUT/r$s.bin") || rc=1
  echo "seed $s ($MODE, $TICKS): $(grep -a sim_trace "$OUT/g$s.log" | sed 's/.*score/score/') | $(echo "$r" | head -1)"
done
echo "traces in $OUT"
exit $rc

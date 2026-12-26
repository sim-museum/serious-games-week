#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -u
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
W="${1:-${XDG_RUNTIME_DIR:-/tmp}/bob_pc_test}"; mkdir -p "$W"
cat > "$W/roads.json" <<'EOF'
{"format": "roads1", "units": "game metres from the world's south-west corner", "source": "hand-made test file",
 "km": {"test": {"main": 0.4, "secondary": 0.5, "bridge": 0.06}},
 "lines": [
  {"src": "npe", "class": "main", "bridge": false, "pts": [[1000.0, 1000.0], [1200.0, 1000.0], [1400.0, 1000.0]]},
  {"src": "npe", "class": "secondary", "bridge": false, "pts": [[2000.0, 1000.0], [2000.0, 1200.0]]},
  {"src": "npe", "class": "secondary", "bridge": true, "pts": [[2000.0, 1200.0], [2000.0, 1230.0], [2000.0, 1260.0]]},
  {"src": "ign50", "class": "secondary", "bridge": false, "pts": [[2000.0, 1260.0, 7.5], [2000.0, 1500.0, 7.5]]},
  {"src": "ign50", "class": "track", "bridge": false, "pts": [[5000.0, 5000.0], [5100.0, 5000.0]], "note": {"x": [1, 2]}}
 ]}
EOF
g++ -O1 -DBOB_PC_SELFTEST -I"$ROOT/SRC/compat" -o "$W/pc_test" "$ROOT/SRC/compat/bob_period_convoys.cpp" -lm || exit 2
"$W/pc_test" "$W/roads.json"

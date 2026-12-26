#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -euo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
ENG="$ROOT/engine"
CONF="${XDG_CONFIG_HOME_KRAMNIK:-$HOME/.config/kramnik-nibbler}"

[ -x "$ENG/lc0-kramnik" ] || { echo "Building lc0 for Kramnik chess (once, a few minutes)..."; bash "$ENG/build_lc0.sh"; }
[ -x "$ENG/nibbler-kramnik/nibbler" ] || { echo "Making the Kramnik Nibbler (once)..."; bash "$ENG/make_nibbler.sh"; }

IFS=$'\t' read -r LC0 BACKEND GPU < <(cd "$ROOT" && python3 -c \
  'from kramnikchess import lc0_backend as L; b, k, g = L.choose(); print(b, k, int(g), sep="\t")')
if [ "$BACKEND" = opencl ] && grep -qs 0x1002 /sys/class/drm/card*/device/vendor; then
  export RUSTICL_ENABLE="${RUSTICL_ENABLE:-radeonsi}"
fi
if [ "$GPU" = 1 ] && [ -f "$ENG/nets/kramnik-t40a1.pb.gz" ]; then DEFNET="$ENG/nets/kramnik-t40a1.pb.gz"
else DEFNET="$ENG/nets/kramnik-sp1.pb.gz"; fi
NET="${KRAMNIK_NET:-$DEFNET}"
[ -f "$NET" ] || { echo "No network found ($NET). Put a Kramnik-chess Leela network in engine/nets/, or set KRAMNIK_NET=<file.pb.gz>." >&2; exit 1; }
mkdir -p "$CONF/Nibbler"
python3 - "$CONF/Nibbler" "$LC0" "$NET" "$(nproc)" "$BACKEND" <<'PYEOF'
import json, os, sys
d, eng, net, cpus, backend = sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4]), sys.argv[5]
cfg_path, eng_path = os.path.join(d, "config.json"), os.path.join(d, "engines.json")
cfg = json.load(open(cfg_path)) if os.path.exists(cfg_path) else {}
cfg["path"] = eng                                             # always the Kramnik lc0
json.dump(cfg, open(cfg_path, "w"), indent=1)
engines = json.load(open(eng_path)) if os.path.exists(eng_path) else {}
e = engines.setdefault(eng, {"args": [], "options": {}, "search_nodes": None, "search_nodes_special": 10000})
e["options"].update({"WeightsFile": net, "Backend": backend, "Threads": max(1, cpus - 1) if backend == "blas" else 2})
json.dump(engines, open(eng_path, "w"), indent=1)
print("network:", os.path.basename(net), "| backend:", backend)
PYEOF

cd "$ENG/nibbler-kramnik"
exec env XDG_CONFIG_HOME="$CONF" ./nibbler --no-sandbox "$@"

#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -uo pipefail
SGW="$(cd "$(dirname "$(readlink -f "$0")")/../.." && pwd)"
P="${1:?usage: sat_names_check.sh PACKAGE}"
export SAT_BANNED_NAMES="${SAT_BANNED_NAMES:-$SGW/out/driver-names-1218/banned.txt}"
G="${SAT_NAMES_GUARD:-$SGW/rust/tools/sat_names_guard.py}"
[ -f "$SAT_BANNED_NAMES" ] || { echo "   names check: no banned list (SAT_BANNED_NAMES)"; exit 1; }
[ -f "$G" ] || { echo "   names check: no $G"; exit 1; }
TOOLS='(^|/)(banned\.txt|mapping\.tsv|renames\.tsv|hist_map\.tsv|contrib_map\.tsv|apply_names\.py|shipped_changed\.txt|driver-names-[0-9]+)(/|$)'
if [ -d "$P" ]; then list="$(cd "$P" && find . -printf '%P\n')"; else list="$(unzip -Z1 "$P")" || { echo "   names check: cannot list $P"; exit 1; }; fi
if grep -E "$TOOLS" <<<"$list" | head -5 | sed 's/^/   renaming tool file in the package: /' | grep .; then exit 1; fi
python3 "$G" --package "$P" || { echo "   names check: banned names in $P"; exit 1; }

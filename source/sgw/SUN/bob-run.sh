#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
B="$(cd "$(dirname "$(readlink -f "$0")")" && pwd)/bob"
DATA="${BOB_DRIVE_C:-$HOME/sgl/TUE/BattleOfBritain/WP/drive_c}/Program Files/Rowan Software/Battle Of Britain"
cd "$DATA" || { echo "bob-run: no game data at $DATA (set BOB_DRIVE_C)" >&2; exit 1; }
export BOB_RUN_INIT=1 BOB_FRONTEND=1 BOB_OLE_DRAW=1
exec "${BOB_BIN:-$B/build64/bob}" "$@"

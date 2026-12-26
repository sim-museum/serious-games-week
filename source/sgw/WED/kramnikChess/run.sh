#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
if [ -z "${SGW_BUILD:-}" ] && b=$(git -C "$ROOT" rev-parse --short=12 HEAD 2>/dev/null); then
    git -C "$ROOT" diff --quiet HEAD -- ":(glob)**/*.py" 2>/dev/null || b="$b-dirty"
    export SGW_BUILD="$b"
fi
cd "$ROOT" && exec python3 -m kramnikchess "$@"

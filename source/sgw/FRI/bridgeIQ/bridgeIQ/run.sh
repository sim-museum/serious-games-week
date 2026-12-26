#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BRIDGE_DIR="$(dirname "$SCRIPT_DIR")"

if [ -x "$BRIDGE_DIR/venv/bin/python" ]; then
    PYBIN="$BRIDGE_DIR/venv/bin/python"
    [ -f "$BRIDGE_DIR/venv/bin/activate" ] && source "$BRIDGE_DIR/venv/bin/activate"
else
    PYBIN="$(command -v python3 || command -v python)"
fi

export PYTHONPATH="$SCRIPT_DIR:$PYTHONPATH"
export QT_AUTO_SCREEN_SCALE_FACTOR=1

cd "$SCRIPT_DIR"
exec "$PYBIN" main.py "$@"

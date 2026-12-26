#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
HTML="$SCRIPT_DIR/kramnik_chess.html"

if [[ ! -f "$HTML" ]]; then
    echo "Error: $HTML not found."
    exit 1
fi

for opener in xdg-open sensible-browser x-www-browser firefox chromium chromium-browser google-chrome; do
    if command -v "$opener" &>/dev/null; then
        "$opener" "$HTML" &>/dev/null &
        disown
        echo "Kramnik chess opened in the browser."
        echo "Use 'Save PGN' in the app to keep finished games; saved PGNs reload"
        echo "and continue exactly as they were being played."
        exit 0
    fi
done

echo "Error: no way to open a browser found (tried xdg-open, firefox, chromium, ...)."
echo "Open this file manually: $HTML"
exit 1

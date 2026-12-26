#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -euo pipefail
SRC="$(cd "$(dirname "$(readlink -f "$0")")/../../data/books" && pwd)"
DEST="${1:?usage: stage_books.sh <bin dir>}/data/books"
rm -rf "$DEST"
for t in chess poker go flight racing; do
  for f in framework.md reference.md culture.md; do
    install -D -m 644 "$SRC/$t/$f" "$DEST/$t/$f"
  done
done
echo "   books: $(find "$DEST" -type f | wc -l) files in $DEST"

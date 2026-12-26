#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -euo pipefail
REPO="$(git -C "$(dirname "$0")" rev-parse --show-toplevel)"
REF="$(git -C "$REPO" rev-parse --abbrev-ref HEAD)"
OUT="$PWD"
while [ $# -gt 0 ]; do
    case "$1" in
        --ref) REF="$2"; shift 2 ;;
        --out) OUT="$2"; shift 2 ;;
        *) echo "unknown argument: $1" >&2; exit 2 ;;
    esac
done
git -C "$REPO" rev-parse --verify -q "refs/heads/$REF" >/dev/null || { echo "no branch $REF" >&2; exit 1; }
mkdir -p "$OUT"
NAME="bob-$(echo "$REF" | tr '/' '-')"
git -C "$REPO" bundle create "$OUT/$NAME.bundle" "refs/heads/$REF"
git -C "$REPO" bundle verify "$OUT/$NAME.bundle" >/dev/null
git -C "$REPO" show "$REF:packaging/macos/build-mac.sh" | sed "s|^REF=\"@BOB_REF@\"|REF=\"$REF\"|" > "$OUT/build-mac.sh"
chmod +x "$OUT/build-mac.sh"
ls -la "$OUT/$NAME.bundle" "$OUT/build-mac.sh"
echo "Copy both files to the Mac, then:  bash build-mac.sh --source <path>/$NAME.bundle"

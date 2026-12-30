#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -euo pipefail
HERE="$(cd "$(dirname "$(readlink -f "$0")")" && pwd)"
REPO="$(cd "$HERE/.." && pwd)"
GAME="$REPO/bridgeIQ"
OUTROOT="${SGW_OUT:-$HOME/sgw/out}"
CARGO="${CARGO:-$HOME/.cargo/bin/cargo}"
LEARNED="${BIQ_LEARNED_SRC:-$HOME/sgw/FRI/bridge_data/learned_infer}"
[ $# -eq 1 ] || { echo "usage: $0 DEST (under $OUTROOT)" >&2; exit 2; }
mkdir -p "$1"; DEST="$(cd "$1" && pwd)"
case "$DEST" in "$OUTROOT"/*) ;; *) echo "DEST must be under $OUTROOT" >&2; exit 2;; esac
mkdir -p "$OUTROOT"; LOG="$OUTROOT/u5_pack.log"
exec > >(tee "$LOG") 2>&1
say() { printf '>> %s\n' "$*"; }
scope() { if command -v systemd-run >/dev/null; then systemd-run --user --scope -q -p MemoryMax=12G -- "$@"; else "$@"; fi; }

say "build biq (release)"
(cd "$HERE" && scope "$CARGO" build -j 8 --release -p biq_ui --bin biq)
BIN="$(cd "$HERE" && "$CARGO" metadata --format-version 1 --no-deps | python3 -c 'import json,sys;print(json.load(sys.stdin)["target_directory"])')/release/biq"
[ -x "$BIN" ] || { echo "no $BIN" >&2; exit 1; }

say "binary and libdds"
mkdir -p "$DEST/usr/bin" "$DEST/usr/lib"
install -m 755 "$BIN" "$DEST/usr/bin/biq"
strip --strip-debug "$DEST/usr/bin/biq" 2>/dev/null || true
DDS="$(ldconfig -p | awk '/libdds\.so\.0 /{print $NF; exit}')"
[ -n "$DDS" ] || { echo "libdds.so.0 is not installed here (apt install libdds0)" >&2; exit 1; }
cp -Ln "$DDS" "$DEST/usr/lib/"
ldd "$DDS" | awk '/=> \//{print $3}' | grep -vE '/(libc|libm|libdl|libpthread|librt|ld-linux|libgcc_s|libstdc\+\+)\.so' \
  | while read -r d; do cp -Ln "$d" "$DEST/usr/lib/"; done

say "data, deck, config"
G="$DEST/usr/share/sgw/FRI/bridgeIQ/bridgeIQ"
mkdir -p "$G/backend" "$G/ui/assets/deck"
rsync -a "$GAME/backend/data/" "$G/backend/data/"
rsync -a "$GAME/ui/assets/deck/svg/" "$G/ui/assets/deck/svg/"
rsync -a --exclude='SAVED-MATCH.qss*' "$GAME/CONFIG/" "$G/CONFIG/"
L="$DEST/usr/share/sgw/FRI/bridge_data/learned_infer"
if [ -f "$LEARNED/model.npz" ]; then
  mkdir -p "$L/s15" "$L/s25"
  cp -p "$LEARNED/model.npz" "$L/"
  cp -p "$LEARNED/s15/decl_infer.npz" "$L/s15/"
  cp -p "$LEARNED/s25/disc_model.npz" "$L/s25/"
else
  echo "   no learned models at $LEARNED: the package plays without them"
fi

say "books (backlog item 2: the AI analysis background)"
rm -rf "$DEST/usr/share/sgw/books/bridge"
for f in framework.md reference.md culture.md; do
  install -D -m 644 "$HERE/data/books/bridge/$f" "$DEST/usr/share/sgw/books/bridge/$f"
done

say "licences"
D="$DEST/usr/share/doc/sgw-bridgeiq"; mkdir -p "$D"
PATH="$(dirname "$CARGO"):$PATH" python3 "$HERE/tools/third_party_notices.py" "$D" | tail -1
cp /usr/share/doc/libdds0/copyright "$D/libdds-copyright"
[ -s "$D/LicenseRef-Slint-Royalty-free-2.0.md" ] && [ -s "$D/THIRD_PARTY_NOTICES.txt" ] || { echo "notices missing" >&2; exit 1; }

say "done: $(du -sh "$DEST" | cut -f1) in $DEST"
du -sh "$DEST"/usr/* "$DEST"/usr/share/*

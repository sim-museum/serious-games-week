#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
# BUILD: SGW_RELEASE=YYMMDD-HHMM packaging/build_sgw_mac.sh [source vendor kit]: makes the Mac build kit folder
# BUILD: $OUT/SGW-macbuild-$SGW_RELEASE from this source tree; then run ./build_macos.sh in it on the Mac (BUILD-macos.txt).
set -euo pipefail
SGW="$(cd "$(dirname "$0")/.." && pwd)"
OUT="${OUT:-$SGW/out/mac}"
SGW_RELEASE="${SGW_RELEASE:-$(date +%y%m%d-%H%M)}"
case "$SGW_RELEASE" in [0-9][0-9][0-9][0-9][0-9][0-9]-[0-9][0-9][0-9][0-9]) ;; *) echo "SGW_RELEASE must be YYMMDD-HHMM" >&2; exit 2 ;; esac
CARGO="${CARGO:-cargo}"
DDS=dds-bridge-sys-3.4.0.crate
mkdir -p "$OUT"; OUT="$(cd "$OUT" && pwd)"
K="$OUT/SGW-macbuild-$SGW_RELEASE"
if command -v sha256sum >/dev/null; then SHA=(sha256sum); else SHA=(shasum -a 256); fi

pack() {
  local name="$1"; shift
  tar -C "$SGW/.." --exclude target --exclude .git --exclude "sgw/packaging/out" -cf - "$@" | zstd -q -10 -f -o "$K/source/src/$name-src.tar.zst"
}

stage_source() {
  echo ">> source: the archives of this tree"
  [ "$(basename "$SGW")" = sgw ] || { echo "the source folder must be named sgw" >&2; exit 2; }
  rm -rf "$K/source"; mkdir -p "$K/source/src"
  pack packaging sgw/packaging sgw/bin
  pack rust sgw/rust
  pack TUE_ultimate_rust sgw/TUE/ultimate_rust
  pack FRI_bridgeIQ sgw/FRI/bridgeIQ
  pack WED_kramnikChess sgw/WED/kramnikChess
  pack bob sgw/bob
  cp "$SGW/packaging/LICENSE-MPL-2.0.txt" "$K/source/LICENSE"
  for f in README.txt BUILD-macos.txt; do if [ -f "$SGW/../$f" ]; then cp "$SGW/../$f" "$K/source/$f"; fi; done
  { echo "Serious Games Week $SGW_RELEASE: the source of the Mac package"; echo
    (cd "$K/source" && for f in src/*.zst; do echo "$("${SHA[@]}" "$f" | cut -c1-64)  $f  source"; done); } > "$K/source/MANIFEST.txt"
}

stage_vendor() {
  echo ">> vendor: the Rust crates of the three workspaces, and $DDS"
  local V="$OUT/vendor-work" c
  rm -rf "$V" "$K/vendor"; mkdir -p "$V" "$K/vendor"
  (cd "$SGW/rust" && "$CARGO" vendor --locked --versioned-dirs -s "$SGW/TUE/ultimate_rust/rust/Cargo.toml" \
    -s "$SGW/FRI/bridgeIQ/rust/Cargo.toml" "$V/crates" > "$V/config.toml")
  tar -C "$V" -cf - crates | zstd -q -10 -f -o "$K/vendor/cargo-vendor.tar.zst"
  c="$(ls "${CARGO_HOME:-$HOME/.cargo}"/registry/cache/*/"$DDS" 2>/dev/null | head -1 || true)"
  if [ -n "$c" ]; then cp "$c" "$K/vendor/$DDS"
  else curl -fsSL -o "$K/vendor/$DDS" https://static.crates.io/crates/dds-bridge-sys/"$DDS"; fi
  rm -rf "$V"
}

stage_kit() {
  echo ">> kit: $K"
  local M="$SGW/packaging/macos" f
  for f in build_macos.sh verify_macos.sh; do cp "$M/$f" "$K/$f"; chmod 755 "$K/$f"; done
  sed "s/@RELEASE@/$SGW_RELEASE/g" "$M/BUILD-macos.txt" > "$K/BUILD-macos.txt"
  echo "$SGW_RELEASE" > "$K/RELEASE.txt"
  echo "SGW-data-$SGW_RELEASE.zip" > "$K/DATA_PARTS.txt"
  (cd "$K" && find source vendor *.sh *.txt -type f | LC_ALL=C sort | while IFS= read -r f; do "${SHA[@]}" "$f"; done > SHA256SUMS-kit)
}

for st in ${*:-source vendor kit}; do "stage_$st"; done
echo ">> done: $K"

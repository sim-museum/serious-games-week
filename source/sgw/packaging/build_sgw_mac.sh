#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -euo pipefail
SGW="$(cd "$(dirname "$(readlink -f "$0")")/.." && pwd)"
ROOT="${SGW_ROOT_DIR:-$SGW}"
OUT="${OUT:-$SGW/out/mac}"
SGW_RELEASE="${SGW_RELEASE:-$(date +%y%m%d-%H%M)}"
[[ "$SGW_RELEASE" =~ ^[0-9]{6}-[0-9]{4}$ ]] || { echo "SGW_RELEASE must be YYMMDD-HHMM (got $SGW_RELEASE)" >&2; exit 2; }
K="$OUT/SGW-macbuild-$SGW_RELEASE"
Z="$OUT/SGW-macbuild-$SGW_RELEASE.zip"
CARGO="${CARGO:-$HOME/.cargo/bin/cargo}"
DDS_CRATE=dds-bridge-sys DDS_VER=3.4.0
export SOURCE_DATE_EPOCH="${SOURCE_DATE_EPOCH:-$(date -u -d "20${SGW_RELEASE:0:2}-${SGW_RELEASE:2:2}-${SGW_RELEASE:4:2} ${SGW_RELEASE:7:2}:${SGW_RELEASE:9:2}" +%s)}"
say() { printf '\n>> %s  (%s)\n' "$*" "$(date +%T)"; }

free_check() {
  local free; free="$(df -BG --output=avail "$OUT" | tail -1 | tr -dc 0-9)"
  [ "${free:-0}" -ge 50 ] || { echo "only ${free} GB free under $OUT (50 GB needed)" >&2; exit 2; }
}

stage_source() {
  say "source: $K/source (packaging/tools/source_ship.py --package mac)"
  mkdir -p "$K"; free_check
  SOURCE_SHIP_WORK="$OUT" SGW_ROOT_DIR="$ROOT" python3 "$SGW/packaging/tools/source_ship.py" --package mac --release "$SGW_RELEASE" --out "$K/source" | tail -4
  du -sh "$K/source"
}

stage_vendor() {
  say "vendor: the crates of rust/, TUE/ultimate_rust/rust and FRI/bridgeIQ/rust (offline), and $DDS_CRATE $DDS_VER"
  free_check
  local V="$OUT/vendor-work" D="$K/vendor"
  rm -rf "$V" "$D"; mkdir -p "$V" "$D"
  ( cd "$ROOT" && CARGO_NET_OFFLINE=true "$CARGO" vendor --locked --versioned-dirs --manifest-path rust/Cargo.toml \
      -s TUE/ultimate_rust/rust/Cargo.toml -s FRI/bridgeIQ/rust/Cargo.toml "$V/crates" > "$V/config.toml" 2> "$V/vendor.log" ) \
    || { tail -5 "$V/vendor.log"; return 1; }
  grep -q 'replace-with = "vendored-sources"' "$V/config.toml" || { echo "   cargo vendor wrote no source replacement"; return 1; }
  if grep -q '^\[source\."git' "$V/config.toml"; then echo "   git dependencies: the kit's config handles crates.io only"; return 1; fi
  ( cd "$V" && find crates -print0 | LC_ALL=C sort -z | tar --no-recursion --owner=0 --group=0 --numeric-owner \
      --mtime="@$SOURCE_DATE_EPOCH" --null -T - -cf - | zstd -q -19 -T8 > "$D/cargo-vendor.tar.zst" )
  local c; c="$(ls "${CARGO_HOME:-$HOME/.cargo}"/registry/cache/*/$DDS_CRATE-$DDS_VER.crate | head -1)"
  [ -s "$c" ] || { echo "   no $DDS_CRATE-$DDS_VER.crate in the cargo cache"; return 1; }
  install -m 644 "$c" "$D/$DDS_CRATE-$DDS_VER.crate"
  {
    echo "Serious Games Week $SGW_RELEASE: the Rust crates the Mac build uses, for an offline build"
    echo
    echo "cargo-vendor.tar.zst   $(ls "$V/crates" | wc -l) crates from crates.io, unchanged, as cargo vendor --locked --versioned-dirs"
    echo "                       writes them for the Cargo.lock files of rust/, TUE/ultimate_rust/rust and FRI/bridgeIQ/rust"
    echo "                       (every platform's crates: cargo vendors them all). Each crate keeps its own licence."
    echo "$DDS_CRATE-$DDS_VER.crate  the crates.io package with DDS's C++ source (Apache-2.0): build_macos.sh dds builds"
    echo "                       libdds.dylib from it, as the Windows build makes dds.dll"
    echo
    echo "sha256"
    ( cd "$D" && sha256sum cargo-vendor.tar.zst "$DDS_CRATE-$DDS_VER.crate" )
  } > "$D/VENDOR.txt"
  rm -rf "$V"
  ls -la "$D"
}

stage_kit() {
  say "kit: $K (the scripts from source/, the texts, RELEASE.txt, DATA_PARTS.txt, SHA256SUMS-kit)"
  [ -f "$K/source/src/packaging-src.tar.zst" ] || { echo "   run the stage source first"; return 1; }
  [ -f "$K/vendor/cargo-vendor.tar.zst" ] || { echo "   run the stage vendor first"; return 1; }
  local t; t="$(mktemp -d "$OUT/kit-x.XXXXXX")"
  zstd -dcq "$K/source/src/packaging-src.tar.zst" | tar -xf - -C "$t" sgw/packaging/macos
  local M="$t/sgw/packaging/macos" f
  for f in build_macos.sh verify_macos.sh; do install -m 755 "$M/$f" "$K/$f"; done
  sed "s/@RELEASE@/$SGW_RELEASE/g" "$M/BUILD-macos.txt" > "$K/BUILD-macos.txt"
  sed "s/@RELEASE@/$SGW_RELEASE/g" "$M/START-HERE-FOR-CLAUDE.md" > "$K/START-HERE-FOR-CLAUDE.md"
  sed "s/@RELEASE@/$SGW_RELEASE/g" "$M/kit-CLAUDE.md" > "$K/CLAUDE.md"
  rm -rf "$t"
  echo "$SGW_RELEASE" > "$K/RELEASE.txt"
  if [ -n "${SGW_DATA_PARTS:-}" ]; then printf '%s\n' $SGW_DATA_PARTS > "$K/DATA_PARTS.txt"
  elif [ -n "${SGW_WIN_FOLDER:-}" ] && [ -f "$SGW_WIN_FOLDER/DATA_PARTS.txt" ]; then tr -d '\r' < "$SGW_WIN_FOLDER/DATA_PARTS.txt" > "$K/DATA_PARTS.txt"
  else echo "SGW-data-$SGW_RELEASE.zip" > "$K/DATA_PARTS.txt"; fi
  grep -q "$SGW_RELEASE" "$K/DATA_PARTS.txt" || { echo "   DATA_PARTS.txt names another release"; return 1; }
  ( cd "$K" && find . -type f ! -name SHA256SUMS-kit -printf '%P\n' | LC_ALL=C sort | xargs -d '\n' sha256sum > SHA256SUMS-kit )
  [ -z "$(find "$K" -type l | head -1)" ] || { echo "   symbolic links in the kit"; return 1; }
  du -sh "$K"; ls "$K"
}

stage_zip() {
  say "zip: $Z"
  [ -f "$K/SHA256SUMS-kit" ] || { echo "   run the stage kit first"; return 1; }
  rm -f "$Z"
  python3 "$SGW/packaging/tools/personal_scan.py" --top 15 --strip-prefix "$K/" "$K" > "$OUT/personal-scan-kit.txt" \
    || { echo "   personal or machine-specific strings in $K ($OUT/personal-scan-kit.txt):"; head -30 "$OUT/personal-scan-kit.txt"; return 1; }
  tail -3 "$OUT/personal-scan-kit.txt"
  SAT_NAMES_GUARD="$ROOT/rust/tools/sat_names_guard.py" "$SGW/packaging/tools/sat_names_check.sh" "$K" || return 1
  find "$K" -exec touch -h -d "@$SOURCE_DATE_EPOCH" {} +
  ( cd "$OUT" && find "$(basename "$K")" | LC_ALL=C sort | TZ=UTC nice zip -q -9 -X -@ "$Z" )
  SAT_NAMES_GUARD="$ROOT/rust/tools/sat_names_guard.py" "$SGW/packaging/tools/sat_names_check.sh" "$Z" || { rm -f "$Z"; return 1; }
  SGW_SIZE_MAX="${SGW_SIZE_MAX:-2000000000}" "$SGW/packaging/tools/size_gate.sh" "$Z" || { rm -f "$Z"; return 1; }
  ls -la "$Z"; sha256sum "$Z"
}

stages="${*:-source vendor kit zip}"
mkdir -p "$OUT"
for st in $stages; do "stage_$st"; done
say "done: $stages"

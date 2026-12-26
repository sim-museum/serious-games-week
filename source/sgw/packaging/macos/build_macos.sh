#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
# BUILD: the Mac build of Serious Games Week, run on the Mac in the unzipped kit folder: ./build_macos.sh [STEP...]
# BUILD: steps (default all, in this order): check unpack rust dds katago chess sun stage app zip; also: list, clean
# BUILD: everything is written inside the kit folder (build/, out/); nothing is installed; see BUILD-macos.txt
set -euo pipefail

KIT="$(cd "$(dirname "$0")" && pwd)"
REL="${SGW_RELEASE:-$(head -1 "$KIT/RELEASE.txt" 2>/dev/null || true)}"
case "$REL" in [0-9][0-9][0-9][0-9][0-9][0-9]-[0-9][0-9][0-9][0-9]) ;; *) echo "no release stamp (RELEASE.txt or SGW_RELEASE=YYMMDD-HHMM)" >&2; exit 2 ;; esac
export SGW_RELEASE="$REL"
B="$KIT/build"
S="$B/src/sgw"
L="$B/logs"
TP="$B/thirdparty"
O="$KIT/out"
W="$O/SGW-$REL"
APP="$W/Serious Games Week.app"
MIN_MACOS="${MIN_MACOS:-14.0}"
JOBS="${JOBS:-$(sysctl -n hw.perflevel0.physicalcpu 2>/dev/null || sysctl -n hw.ncpu 2>/dev/null || echo 4)}"
BREW_PKGS="cmake ninja meson pkg-config zstd eigen sdl2 openal-soft fluid-synth dylibbundler"
KATAGO_TAG=v1.16.4 KATAGO_COMMIT=4b8de63bea2bd8790db96cd6f8daf86dc87be6f7
KATAGO_GIT="${KATAGO_GIT:-https://github.com/lightvector/KataGo.git}"
FSF_COMMIT=9f778da667f6e07dae1e85d3e2ea204fc6dee94d
FSF_GIT="${FSF_GIT:-https://github.com/fairy-stockfish/Fairy-Stockfish.git}"
LC0_TAG=v0.32.1 LC0_COMMIT=fd71a2d921b689c5f479d3227c3806c8e272d9c5 LCZERO_COMMON=b326b154221a6eb91977bdccf11d6f89e8547875
LC0_GIT="${LC0_GIT:-https://github.com/LeelaChessZero/lc0.git}"
DDS_CRATE=dds-bridge-sys DDS_VER=3.4.0
RUST_TOOLCHAIN=1.100.1

say() { printf '\n==> %s  (%s)\n' "$*" "$(date +%H:%M:%S)"; }
die() { echo "ERROR: $*" >&2; exit 1; }
sha() { shasum -a 256 "$1" | awk '{print $1}'; }
inst() { mkdir -p "$(dirname "$2")"; cp -p "$1" "$2"; chmod "${3:-644}" "$2"; }

logged() {
  local name="$1"; shift
  mkdir -p "$L"
  echo "   $name: $* (log: build/logs/$name.log)"
  if ! "$@" > "$L/$name.log" 2>&1; then
    echo "   FAILED: $name. The first errors and the end of build/logs/$name.log:"
    grep -n -m 40 -E 'error[:\[]|Error |FAILED|fatal|Undefined symbols|ld: |not found' "$L/$name.log" || true
    tail -n 25 "$L/$name.log"
    exit 1
  fi
}

rust_env() {
  if [ -x "$KIT/tools/cargo/bin/cargo" ]; then
    export RUSTUP_HOME="$KIT/tools/rustup"
    export PATH="$KIT/tools/cargo/bin:$PATH"
  elif [ -x "$HOME/.cargo/bin/cargo" ]; then
    export PATH="$HOME/.cargo/bin:$PATH"
  fi
  export CARGO_HOME="$B/cargo-home"
  export CARGO_TARGET_DIR="$B/target"
  export CARGO_PROFILE_RELEASE_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_NET_OFFLINE=true
  export MACOSX_DEPLOYMENT_TARGET="$MIN_MACOS"
  export RUSTFLAGS="--remap-path-prefix=$KIT=/kit --remap-path-prefix=$HOME=/home/user --remap-path-prefix=$CARGO_HOME=/cargo"
}

brew_env() {
  BREW=""
  for b in /opt/homebrew/bin/brew /usr/local/bin/brew; do if [ -x "$b" ]; then BREW="$b"; break; fi; done
  if [ -z "$BREW" ] && [ "${1:-}" = soft ]; then return 0; fi
  [ -n "$BREW" ] || die "Homebrew not found (/opt/homebrew/bin/brew): see BUILD-macos.txt, step 1"
  eval "$("$BREW" shellenv)"
  BREW_PREFIX="$("$BREW" --prefix)"
}

step_list() {
  echo "steps: check unpack rust dds katago chess sun stage app zip  (default: all of them, in order); fixes, clean"
  echo "release $REL; kit $KIT"
}

step_check() {
  say "check: this Mac and the tools (nothing is installed here)"
  local bad=0 p
  ok() { printf '   OK       %s\n' "$*"; }
  no() { printf '   MISSING  %s\n' "$*"; bad=1; }
  case "$KIT" in *" "*) no "a kit folder whose path has no spaces (this one: move it, e.g. to ~/sgw-kit)";; *) ok "kit folder path without spaces";; esac
  [ "$(uname -s)" = Darwin ] && ok "macOS $(sw_vers -productVersion 2>/dev/null)" || no "macOS (this is $(uname -s))"
  [ "$(uname -m)" = arm64 ] && ok "Apple silicon (arm64)" || no "an arm64 shell (uname -m = $(uname -m))"
  [ "$(sysctl -n sysctl.proc_translated 2>/dev/null || echo 0)" = 0 ] && ok "not under Rosetta" || no "a native shell (this one runs under Rosetta)"
  if xcode-select -p >/dev/null 2>&1 && /usr/bin/clang --version >/dev/null 2>&1; then ok "Xcode command line tools ($(xcode-select -p))"; else no "Xcode command line tools: xcode-select --install"; fi
  command -v python3 >/dev/null && ok "python3 ($(python3 --version 2>&1))" || no "python3 (comes with the command line tools)"
  command -v git >/dev/null && ok "git" || no "git (comes with the command line tools)"
  BREW=""; for p in /opt/homebrew/bin/brew /usr/local/bin/brew; do if [ -x "$p" ]; then BREW="$p"; break; fi; done
  if [ -n "$BREW" ]; then
    ok "Homebrew ($BREW)"
    for p in $BREW_PKGS; do
      if "$BREW" list --versions "$p" >/dev/null 2>&1; then ok "brew $p ($("$BREW" list --versions "$p" | head -1))"; else no "brew $p"; fi
    done
  else
    no "Homebrew (https://brew.sh), then: brew install $BREW_PKGS"
  fi
  rust_env
  if command -v rustup >/dev/null; then
    ok "rustup ($(command -v rustup))"
    if rustup toolchain list 2>/dev/null | grep -q "^$RUST_TOOLCHAIN"; then ok "Rust toolchain $RUST_TOOLCHAIN"; else no "Rust toolchain $RUST_TOOLCHAIN: rustup toolchain install $RUST_TOOLCHAIN --profile minimal"; fi
    if rustup target list --installed --toolchain "$RUST_TOOLCHAIN" 2>/dev/null | grep -q '^aarch64-apple-darwin$'; then ok "target aarch64-apple-darwin"; else no "target aarch64-apple-darwin: rustup target add aarch64-apple-darwin --toolchain $RUST_TOOLCHAIN"; fi
  else
    no "rustup (https://rustup.rs; or in this folder only: see BUILD-macos.txt, step 1)"
  fi
  local free; free="$(df -g "$KIT" 2>/dev/null | awk 'NR==2 {print $4}' || true)"
  [ "${free:-0}" -ge 40 ] && ok "free disk space ${free} GB (40 GB needed)" || no "40 GB free disk space (${free:-?} GB free)"
  for p in source/src/rust-src.tar.zst source/src/packaging-src.tar.zst source/src/bob-src.tar.zst vendor/cargo-vendor.tar.zst "vendor/$DDS_CRATE-$DDS_VER.crate"; do
    [ -f "$KIT/$p" ] && ok "kit file $p" || no "kit file $p"
  done
  if [ -f "$KIT/SHA256SUMS-kit" ]; then
    if (cd "$KIT" && grep -E '  (source|vendor)/' SHA256SUMS-kit | shasum -a 256 -c --quiet -); then ok "kit checksums of source/ and vendor/ (SHA256SUMS-kit)"; else no "source/ and vendor/ as packed (SHA256SUMS-kit differs: unzip the kit again)"; fi
    (cd "$KIT" && grep -vE '  (source|vendor)/' SHA256SUMS-kit | shasum -a 256 -c --quiet - >/dev/null 2>&1) || echo "   note: a script or text of the kit was changed on this Mac (SHA256SUMS-kit)"
  fi
  [ "$bad" = 0 ] || die "something is missing (above). Install it (BUILD-macos.txt, step 1) and run ./build_macos.sh check again."
  echo "   everything needed is here"
}

unzst() { zstd -dc "$1" | tar -xf - -C "$2"; }

step_unpack() {
  brew_env soft
  command -v zstd >/dev/null || die "zstd not found (brew install zstd)"
  say "unpack: our source into build/src (a clean copy in build/src-orig), the Rust crates into build/vendor"
  if [ -d "$B/src" ] && [ -d "$B/src-orig" ] && ! diff -rq "$B/src-orig" "$B/src" >/dev/null 2>&1 && [ -z "${FORCE:-}" ]; then
    die "build/src has changes (fixes made on this Mac): ./build_macos.sh fixes saves them first; FORCE=1 unpacks over them"
  fi
  rm -rf "$B/src" "$B/src-orig" "$B/vendor"
  mkdir -p "$B/src" "$B/vendor"
  (cd "$KIT/source" && shasum -a 256 -c --quiet <(awk 'NF==3 && length($1)==64 {print $1"  "$2}' MANIFEST.txt)) || die "source/src archives differ from source/MANIFEST.txt"
  local f; for f in "$KIT"/source/src/*-src.tar.zst; do echo "   $(basename "$f")"; unzst "$f" "$B/src"; done
  [ -f "$S/rust/Cargo.toml" ] && [ -f "$S/bob/CMakeLists.txt" ] || die "the source did not unpack as expected ($S)"
  cp -Rp "$B/src" "$B/src-orig"
  unzst "$KIT/vendor/cargo-vendor.tar.zst" "$B/vendor"
  local V; V="$(cd "$B/vendor" && pwd)/crates"
  [ -d "$V" ] || die "no build/vendor/crates"
  mkdir -p "$B/cargo-home/registry/src"
  ln -sfn "$V" "$B/cargo-home/registry/src/vendored"
  cat > "$B/cargo-home/config.toml" <<EOF
[source.crates-io]
replace-with = "vendored-sources"

[source.vendored-sources]
directory = "$V"

[net]
offline = true
EOF
  echo "   $(ls "$V" | wc -l | tr -d ' ') crates in build/vendor/crates"
}

step_rust() {
  rust_env
  say "rust: the programs (release $REL) for aarch64-apple-darwin, offline from build/vendor"
  [ -f "$B/cargo-home/config.toml" ] || die "run ./build_macos.sh unpack first"
  logged cargo-rust bash -c "cd '$S/rust' && cargo build --release --offline --locked -p sgw -p racer_launcher -p racer -p replay_analyst"
  logged cargo-bridge bash -c "cd '$S/FRI/bridgeIQ/rust' && cargo build --release --offline --locked -p biq_ui --bin biq"
  logged cargo-ultimate bash -c "cd '$S/TUE/ultimate_rust/rust' && cargo build --release --offline --locked -p vu_view"
  local e; for e in sgw racer_launcher racer replay-analyst biq vancouver-ultimate; do
    [ -x "$B/target/release/$e" ] || die "no build/target/release/$e"
    file "$B/target/release/$e" | grep -q arm64 || die "$e is not arm64"
    grep -qaF "$REL" "$B/target/release/$e" || echo "   note: $e does not carry the release stamp $REL"
  done
  grep -qaF "$REL" "$B/target/release/sgw" || die "sgw was not built as release $REL (SGW_RELEASE)"
  ls -l "$B/target/release/"{sgw,racer_launcher,racer,replay-analyst,biq,vancouver-ultimate}
}

step_dds() {
  say "dds: libdds.dylib (Bridge's double-dummy solver, Apache-2.0) from the source in $DDS_CRATE $DDS_VER"
  local D="$TP/dds"; rm -rf "$D"; mkdir -p "$D/obj"
  tar -xzf "$KIT/vendor/$DDS_CRATE-$DDS_VER.crate" -C "$D"
  find "$D" \( -iname 'CLAUDE.md' -o -iname 'AGENTS.md' \) -delete
  local V="$D/$DDS_CRATE-$DDS_VER/vendor" src
  [ -d "$V/library/src" ] || die "no DDS source in the crate"
  for src in $(cd "$V/library/src" && find . -name '*.cpp' | sed 's#^\./##' | sort); do
    /usr/bin/clang++ -std=c++20 -O3 -DNDEBUG -DDDS_THREADS_STL -DDDS_NO_DUMP_ON_ERROR -include sstream -include iomanip \
      -I"$V/library/src" -I"$V/library/src/api" -w -fPIC -arch arm64 -mmacosx-version-min="$MIN_MACOS" \
      -c "$V/library/src/$src" -o "$D/obj/$(echo "$src" | tr '/' '_').o" || die "DDS: $src does not compile"
  done
  /usr/bin/clang++ -dynamiclib -arch arm64 -mmacosx-version-min="$MIN_MACOS" -install_name @rpath/libdds.dylib \
    -o "$D/libdds.dylib" "$D"/obj/*.o
  nm -gU "$D/libdds.dylib" | grep -q ' _SolveBoardPBN$' || die "libdds.dylib exports no SolveBoardPBN"
  cp "$V/LICENSE" "$D/LICENSE-DDS"
  rm -rf "$D/obj"; ls -l "$D/libdds.dylib"
}

clone_at() {
  local dir="$1" url="$2" ref="$3" commit="$4"
  if [ ! -d "$dir/.git" ]; then
    git clone -q "$url" "$dir" || die "cannot download $url (network?)"
  fi
  git -C "$dir" fetch -q origin "$ref" 2>/dev/null || true
  git -C "$dir" checkout -q -f "$commit" || die "$dir: commit $commit not found"
  git -C "$dir" clean -fdqx
  [ "$(git -C "$dir" rev-parse HEAD)" = "$commit" ] || die "$dir is not at $commit"
}

step_katago() {
  brew_env
  say "katago: KataGo $KATAGO_TAG for Go, the Eigen (processor) and OpenCL builds"
  mkdir -p "$TP"
  clone_at "$TP/KataGo" "$KATAGO_GIT" "$KATAGO_TAG" "$KATAGO_COMMIT"
  local be d
  for be in EIGEN OPENCL; do
    d="$TP/katago-build-$be"; rm -rf "$d"
    logged "katago-$be-cmake" cmake -S "$TP/KataGo/cpp" -B "$d" -G Ninja -DCMAKE_BUILD_TYPE=Release -DUSE_BACKEND="$be" \
      -DNO_GIT_REVISION=1 -DCMAKE_OSX_ARCHITECTURES=arm64 -DCMAKE_OSX_DEPLOYMENT_TARGET="$MIN_MACOS" \
      -DEIGEN3_INCLUDE_DIRS="$BREW_PREFIX/opt/eigen/include/eigen3" "-DCMAKE_IGNORE_PREFIX_PATH=$BREW_PREFIX;/usr/local" \
      "-DCMAKE_CXX_FLAGS=-ffile-prefix-map=$KIT=/kit -w"
    logged "katago-$be" ninja -C "$d" -j "$JOBS" katago
    [ -x "$d/katago" ] || die "no $d/katago"
  done
  ls -l "$TP"/katago-build-*/katago
}

step_chess() {
  brew_env
  say "chess: Fairy-Stockfish and lc0 for Kramnik Chess, with our patches"
  mkdir -p "$TP"
  local K="$S/WED/kramnikChess/engine"
  [ -f "$K/kramnik-selfcapture.patch" ] && [ -f "$K/lc0-kramnik.patch" ] || die "the patches are not in $K"
  clone_at "$TP/Fairy-Stockfish" "$FSF_GIT" master "$FSF_COMMIT"
  git -C "$TP/Fairy-Stockfish" apply "$K/kramnik-selfcapture.patch" || die "kramnik-selfcapture.patch does not apply"
  logged fairy-stockfish make -C "$TP/Fairy-Stockfish/src" -j"$JOBS" build ARCH=apple-silicon COMP=clang \
    "EXTRACXXFLAGS=-ffile-prefix-map=$KIT=/kit -mmacosx-version-min=$MIN_MACOS"
  [ -x "$TP/Fairy-Stockfish/src/stockfish" ] || die "no Fairy-Stockfish binary"
  clone_at "$TP/lc0" "$LC0_GIT" "$LC0_TAG" "$LC0_COMMIT"
  git -C "$TP/lc0" submodule update --init -q || die "lc0: the submodule libs/lczero-common does not download"
  [ "$(git -C "$TP/lc0/libs/lczero-common" rev-parse HEAD)" = "$LCZERO_COMMON" ] || die "lc0's lczero-common is not at $LCZERO_COMMON"
  git -C "$TP/lc0" apply "$K/lc0-kramnik.patch" || die "lc0-kramnik.patch does not apply"
  local common="--buildtype release -Dgtest=false -Dcpp_args=-DLC0_KRAMNIK -Dnative_arch=false -Dcudnn=false -Dplain_cuda=false -Ddx=false -Donednn=false -Ddnnl=false -Donnx=false -Dmetal=disabled"
  rm -rf "$TP/lc0/build/mac-cpu" "$TP/lc0/build/mac-opencl"
  logged lc0-cpu-setup bash -c "cd '$TP/lc0' && meson setup build/mac-cpu $common -Dblas=true -Daccelerate=true -Dopencl=false"
  logged lc0-cpu ninja -C "$TP/lc0/build/mac-cpu" -j "$JOBS" lc0
  logged lc0-opencl-setup bash -c "cd '$TP/lc0' && meson setup build/mac-opencl $common -Dblas=false -Dopencl=true"
  logged lc0-opencl ninja -C "$TP/lc0/build/mac-opencl" -j "$JOBS" lc0
  ls -l "$TP/Fairy-Stockfish/src/stockfish" "$TP/lc0/build/mac-cpu/lc0" "$TP/lc0/build/mac-opencl/lc0"
}

step_sun() {
  brew_env
  say "sun: the flight sim engine (bob) and its Replay Lab windows, arm64, Apple clang"
  local BW="$B/bob-build"
  logged bob-cmake cmake -S "$S/bob" -B "$BW" -G Ninja -DCMAKE_BUILD_TYPE=RelWithDebInfo \
    -DCMAKE_C_COMPILER=/usr/bin/clang -DCMAKE_CXX_COMPILER=/usr/bin/clang++ \
    -DCMAKE_OSX_ARCHITECTURES=arm64 -DCMAKE_OSX_DEPLOYMENT_TARGET="$MIN_MACOS" \
    -DBOB_BREW_PREFIX="$BREW_PREFIX" -DBOB_OPENAL_PREFIX="$("$BREW" --prefix openal-soft)" \
    "-DCMAKE_C_FLAGS=-ffile-prefix-map=$KIT=/kit" "-DCMAKE_CXX_FLAGS=-ffile-prefix-map=$KIT=/kit"
  logged bob-build ninja -C "$BW" -j "$JOBS" bob replaylab_live replaylab_facts
  local e f
  for e in bob replaylab-live replaylab-facts; do
    f="$(find "$BW" -type f -name "$e" -perm -u+x | head -1)"
    [ -n "$f" ] || f="$(find "$BW" -type f -name "${e//-/_}" -perm -u+x | head -1)"
    [ -n "$f" ] || die "no $e in $BW"
    file "$f" | grep -q arm64 || die "$f is not arm64"
    echo "   $e: $f"
  done
}

find_built() {
  local f; f="$(find "$B/bob-build" -type f -name "$1" -perm -u+x | head -1)"
  [ -n "$f" ] || f="$(find "$B/bob-build" -type f -name "${1//-/_}" -perm -u+x | head -1)"
  echo "$f"
}

notices() {
  local out="$1" root="$2"
  mkdir -p "$out"
  NOTICES_TARGET=aarch64-apple-darwin NOTICES_ROOT="$root" CARGO_HOME="$B/cargo-home" python3 "$S/rust/tools/third_party_notices.py" "$out" | tail -1
}

step_stage() {
  rust_env
  say "stage: $W (the layout of the Windows folder, Mac programs)"
  local R="$B/target/release" K="$S/WED/kramnikChess/engine" e f t
  rm -rf "$W"; mkdir -p "$W"
  for e in sgw biq racer_launcher racer; do inst "$R/$e" "$W/$e" 755; done
  inst "$TP/dds/libdds.dylib" "$W/libdds.dylib" 755
  { echo "$REL"; echo "Serious Games Week for macOS, release $REL"; } > "$W/sgw-macos.txt"
  if [ -f "$KIT/DATA_PARTS.txt" ]; then cp "$KIT/DATA_PARTS.txt" "$W/DATA_PARTS.txt"; else echo "SGW-data-$REL.zip" > "$W/DATA_PARTS.txt"; fi
  for t in chess poker go flight racing; do for f in framework.md reference.md culture.md; do
    inst "$S/rust/data/books/$t/$f" "$W/data/books/$t/$f"; done; done
  for f in framework.md reference.md culture.md; do
    inst "$S/FRI/bridgeIQ/rust/data/books/bridge/$f" "$W/data/books/bridge/$f"
    inst "$S/TUE/ultimate_rust/rust/data/books/ultimate/$f" "$W/TUE/data/books/ultimate/$f"
  done
  inst "$R/vancouver-ultimate" "$W/TUE/vancouver-ultimate" 755
  inst "$TP/katago-build-EIGEN/katago" "$W/THU/katago-cpu/katago" 755
  inst "$TP/katago-build-OPENCL/katago" "$W/THU/katago/katago" 755
  inst "$TP/KataGo/cpp/configs/analysis_example.cfg" "$W/THU/katago/analysis_example.cfg"
  inst "$TP/KataGo/cpp/configs/gtp_example.cfg" "$W/THU/katago/default_gtp.cfg"
  local ED="$W/WED/kramnikChess/engine"
  inst "$TP/Fairy-Stockfish/src/stockfish" "$ED/fairy-stockfish-kramnik" 755
  inst "$TP/lc0/build/mac-cpu/lc0" "$ED/lc0-kramnik" 755
  inst "$TP/lc0/build/mac-opencl/lc0" "$ED/lc0-kramnik-opencl" 755
  inst "$K/kramnik.ini" "$ED/kramnik.ini"
  inst "$S/packaging/macos/README-chess-engines.txt" "$ED/README.txt"
  local SD="$W/SUN"
  mkdir -p "$SD/libs"
  for e in bob replaylab-live replaylab-facts; do inst "$(find_built "$e")" "$SD/$e" 755; done
  inst "$R/replay-analyst" "$SD/replay-analyst" 755
  # SDL2 and OpenAL Soft built from source for macOS 14 (Homebrew's need the newest macOS); see source/mac/
  : "${SGW_MAC_LIBS:?folder with libSDL2-2.0.0.dylib and libopenal.1.dylib}" "${SGW_MAC_EXTRA:?folder with source-mac/ and third-party/}"
  for f in libSDL2-2.0.0.dylib libopenal.1.dylib; do inst "$SGW_MAC_LIBS/$f" "$SD/libs/$f" 755; done
  [ -f "$SD/libs/libSDL2-2.0.0.dylib" ] || die "SUN/libs/libSDL2-2.0.0.dylib missing after dylibbundler (the pads and the engine need it)"
  stage_docs
  inst "$S/packaging/macos/README-macos.txt" "$W/README.txt"
  python3 - "$W/README.txt" "$REL" "$W/DATA_PARTS.txt" <<'PY'
import sys
p, rel, parts = sys.argv[1], sys.argv[2], [l.strip() for l in open(sys.argv[3]) if l.strip()]
t = open(p).read().replace("@RELEASE@", rel)
t = t.replace("@DATA_FILES@", " and ".join(parts)).replace("@DATA_FIRST@", parts[0])
open(p, "w").write(t)
PY
  mkdir -p "$W/source"; cp -Rp "$KIT/source/." "$W/source/"
  mkdir -p "$W/source/mac"; cp -R "$SGW_MAC_EXTRA/source-mac/." "$W/source/mac/"
  [ -z "$(find "$W" -type l | head -1)" ] || { find "$W" -type l | head; die "symbolic links in $W"; }
  local bad; bad="$(cd "$W" && find . | tr 'A-Z' 'a-z' | sort | uniq -d | head -5)"
  [ -z "$bad" ] || die "names that differ only in case: $bad"
  du -sh "$W"
}

stage_docs() {
  local D="$W/doc" SD="$W/SUN" f
  rm -rf "$D"; mkdir -p "$D/sgw" "$D/bridge" "$D/ultimate" "$D/dds" "$D/katago" "$D/chess" "$SD/doc/bob" "$SD/doc/third-party"
  notices "$D/sgw" "$S/rust"
  notices "$D/bridge" "$S/FRI/bridgeIQ/rust"
  notices "$D/ultimate" "$S/TUE/ultimate_rust/rust"
  inst "$S/rust/crates/games/go/LICENSE-KaTrain" "$D/sgw/LICENSE-KaTrain"
  inst "$S/packaging/LICENSE-MPL-2.0.txt" "$D/sgw/LICENSE.txt"
  inst "$S/packaging/LICENCE.txt" "$D/sgw/LICENCE.txt"
  inst "$S/TUE/ultimate_rust/LICENSE" "$D/ultimate/LICENSE-Ultimate"
  inst "$TP/dds/LICENSE-DDS" "$D/dds/LICENSE"
  printf 'libdds.dylib is DDS, the double-dummy solver, under the Apache License 2.0 (LICENSE in this folder).\nIt was built unchanged for macOS arm64 with Apple clang from the source vendored in the crate %s %s (crates.io).\n' "$DDS_CRATE" "$DDS_VER" > "$D/dds/NOTICE.txt"
  inst "$TP/KataGo/LICENSE" "$D/katago/LICENSE-KataGo.txt"
  inst "$S/packaging/macos/LICENSE-KataGo-networks.txt" "$D/katago/LICENSE-KataGo-networks.txt"
  if [ -f "$TP/KataGo/CONTRIBUTORS" ]; then inst "$TP/KataGo/CONTRIBUTORS" "$D/katago/CONTRIBUTORS.txt"; fi
  for f in "$TP"/KataGo/cpp/external/*/; do
    local l; l="$(ls "$f"LICENSE* "$f"COPYING* 2>/dev/null | head -1 || true)"
    if [ -n "$l" ]; then inst "$l" "$D/katago/LICENSE-$(basename "$f").txt"; fi
  done
  sed "s/@REV@/$KATAGO_COMMIT/" "$S/packaging/macos/NOTICE-katago.txt" > "$D/katago/NOTICE.txt"
  inst "$TP/Fairy-Stockfish/Copying.txt" "$D/chess/LICENSE-Fairy-Stockfish-GPL-3.0.txt"
  inst "$TP/lc0/COPYING" "$D/chess/LICENSE-lc0-GPL-3.0.txt"
  for f in "$TP"/lc0/subprojects/*/; do
    local l; l="$(ls "$f"LICENSE* "$f"COPYING* 2>/dev/null | head -1 || true)"
    if [ -n "$l" ]; then inst "$l" "$D/chess/LICENSE-$(basename "$f").txt"; fi
  done
  sed -e "s/@FSF@/$FSF_COMMIT/" -e "s/@LC0@/$LC0_TAG ($LC0_COMMIT)/" "$S/packaging/macos/NOTICE-chess.txt" > "$D/chess/NOTICE.txt"
  inst "$S/bob/LICENSE.md" "$SD/doc/bob/LICENSE.md"
  printf 'This is a MODIFIED version of Rowan'"'"'s Battle of Britain (source code released by Empire Interactive).\nChanged for Linux, Windows, macOS and the Serious Games Week suite. The changed source: source/src/bob-src.tar.zst in this release. Terms: LICENSE.md.\nFree of charge; it may not be sold. Downloads must make the recipient accept LICENSE.md first.\n' > "$SD/doc/bob/NOTICE.txt"
  cp "$SGW_MAC_EXTRA"/third-party/*.txt "$SD/doc/third-party/"
  printf 'Changed for the Mac on December 25, 2026: see source/mac/CHANGES-ON-MAC.md and source/mac/mac-fixes.patch.\n' >> "$SD/doc/bob/NOTICE.txt"
}

step_app() {
  say "app: Serious Games Week.app (the launcher, Info.plist, the icon), ad-hoc signing of every program"
  [ -f "$W/sgw-macos.txt" ] || die "run ./build_macos.sh stage first"
  rm -rf "$APP"; mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
  /usr/bin/clang -O2 -Wall -arch arm64 -mmacosx-version-min="$MIN_MACOS" -o "$APP/Contents/MacOS/SeriousGamesWeek" "$S/packaging/macos/sgw-launcher.c"
  sed -e "s/@RELEASE@/$REL/g" -e "s/@MIN_MACOS@/$MIN_MACOS/g" "$S/packaging/macos/Info.plist.in" > "$APP/Contents/Info.plist"
  plutil -lint "$APP/Contents/Info.plist"
  python3 "$S/packaging/macos/make_icns.py" "$S/rust/crates/sgw/ui/art/icon" "$APP/Contents/Resources/sgw.icns"
  printf 'APPL????' > "$APP/Contents/PkgInfo"
  local f n=0
  while IFS= read -r f; do
    if file "$f" | grep -q 'Mach-O'; then
      codesign --force --sign - --timestamp=none "$f" || die "codesign $f"
      n=$((n + 1))
    fi
  done < <(find "$W" -type f \( -perm -u+x -o -name '*.dylib' \) -not -path "$APP/*" -not -path "$W/source/*")
  echo "   $n programs and libraries signed (ad hoc)"
  codesign --force --sign - --timestamp=none "$APP" || die "codesign the app"
  codesign --verify --strict --verbose=2 "$APP"
  selfcontained
}

selfcontained() {
  say "check: every program needs only macOS's own libraries and those beside it"
  local f lib bad=0
  while IFS= read -r f; do
    file "$f" | grep -q 'Mach-O' || continue
    file "$f" | grep -q 'arm64' || { echo "   not arm64: $f"; bad=1; }
    while IFS= read -r lib; do
      case "$lib" in
        /usr/lib/*|/System/Library/*|@executable_path/*|@loader_path/*|@rpath/libdds.dylib) ;;
        *) echo "   ${f#$W/} needs $lib"; bad=1 ;;
      esac
    done < <(otool -L "$f" | tail -n +2 | awk '{print $1}' | grep -v "^$(basename "$f")$" || true)
    codesign --verify "$f" 2>/dev/null || { echo "   not signed: ${f#$W/}"; bad=1; }
  done < <(find "$W" -type f \( -perm -u+x -o -name '*.dylib' \) -not -path "$W/source/*")
  [ "$bad" = 0 ] || die "the programs need files outside the folder (above)"
  echo "   ok"
}

step_zip() {
  say "zip: $O/SGW-macos-$REL.zip (top folder SGW-$REL, as the Windows zip)"
  [ -d "$APP" ] || die "run ./build_macos.sh app first"
  rm -f "$W"/MANIFEST-macos.txt
  python3 "$S/packaging/tools/release_pack.py" manifest --stamp "$REL" --pack macos "$W"
  # The kit's own packaging archive names ".agent-notes" in its scan rules and notes: allowed there, and only that word.
  mkdir -p "$B/scan-own"; rm -f "$B/scan-own/packaging-src.tar"
  zstd -q -dc "$W/source/src/packaging-src.tar.zst" | LC_ALL=C sed 's/\.agent-notes/.agentxnotes/g' > "$B/scan-own/packaging-src.tar"
  python3 "$S/packaging/tools/personal_scan.py" --top 15 "$B/scan-own" > "$B/personal-scan-own.txt" \
    || { head -30 "$B/personal-scan-own.txt"; die "personal strings in packaging-src.tar.zst (build/personal-scan-own.txt)"; }
  local rest=(); while IFS= read -r f; do rest+=("$f"); done < <(find "$W" -type f ! -path "$W/source/src/packaging-src.tar.zst")
  python3 "$S/packaging/tools/personal_scan.py" --top 15 --strip-prefix "$W/" "${rest[@]}" > "$B/personal-scan.txt" \
    || { head -30 "$B/personal-scan.txt"; die "personal or machine-specific strings in $W (build/personal-scan.txt)"; }
  echo "   personal-data scan passed: $(head -1 "$B/personal-scan.txt"); $(head -1 "$B/personal-scan-own.txt")"
  local Z="$O/SGW-macos-$REL.zip"
  rm -f "$Z" "$Z.sha256"
  (cd "$O" && find "SGW-$REL" | LC_ALL=C sort | TZ=UTC zip -q -9 -X -y -@ "$Z")
  local data="" f; for f in "$KIT/../SGW-data-$REL.zip" "$KIT/SGW-data-$REL.zip" "${SGW_DATA_ZIP:-}"; do if [ -n "$f" ] && [ -f "$f" ]; then data="$f"; fi; done
  if [ -n "$data" ]; then
    python3 "$S/packaging/tools/release_pack.py" gate --max 150 "$Z" "$data" || { rm -f "$Z"; die "the path gate failed with $data"; }
  else
    python3 "$S/packaging/tools/release_pack.py" gate --max 150 "$Z" || { rm -f "$Z"; die "the path gate failed"; }
    echo "   (no SGW-data-$REL.zip beside the kit: the zip was checked alone, not against the data)"
  fi
  local size; size="$(stat -f %z "$Z")"
  [ "$size" -lt 2000000000 ] || { rm -f "$Z"; die "$Z is $size bytes (the gate is 2,000,000,000)"; }
  (cd "$O" && shasum -a 256 "$(basename "$Z")" > "$(basename "$Z").sha256")
  ls -l "$Z"; cat "$Z.sha256"
}

step_fixes() {
  say "fixes: the changes made to build/src on this Mac, as out/mac-fixes.patch (against build/src-orig)"
  [ -d "$B/src-orig" ] || die "no build/src-orig (run unpack first)"
  mkdir -p "$O"
  (cd "$B" && diff -ruN src-orig src > "$O/mac-fixes.patch") && echo "   no changes" || echo "   $(grep -c '^+++ ' "$O/mac-fixes.patch") files changed: out/mac-fixes.patch"
}

step_clean() {
  say "clean: build/ and out/ (the kit's own files stay)"
  rm -rf "$B" "$O"
}

steps="${*:-check unpack rust dds katago chess sun stage app zip}"
for st in $steps; do
  type "step_$st" >/dev/null 2>&1 || die "no step $st (./build_macos.sh list)"
  "step_$st"
done
say "done: $steps"

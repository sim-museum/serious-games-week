#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
# BUILD: packaging/tools/source_proof.sh SOURCE_DIR WORK [STEP...]   steps: unpack fetch cargo bob tu deps win (default: unpack fetch cargo bob tu deps)
set -euo pipefail
S="$(realpath "${1:?SOURCE_DIR}")"
W="$(realpath -m "${2:?WORK}")"
shift 2
STEPS="${*:-unpack fetch cargo bob tu deps}"
HERE="$(cd "$(dirname "$(readlink -f "$0")")" && pwd)"
CARGO="${CARGO:-$HOME/.cargo/bin/cargo}"
export PATH="$(dirname "$CARGO"):$PATH" RUSTUP_HOME="${RUSTUP_HOME:-$HOME/.rustup}"
BOB_REPO="${BOB_REPO:-$HOME/bob}"
JOBS="${JOBS:-8}"
WS="rust TUE/ultimate_rust/rust FRI/bridgeIQ/rust"
say() { printf '\n>> %s  (%s)\n' "$*" "$(date +%T)"; }
free_gb() { df -BG --output=avail "$W" | tail -1 | tr -dc 0-9; }
need_space() { [ "$(free_gb)" -ge "${1:-50}" ] || { echo "only $(free_gb) GB free under $W"; exit 2; }; }
offline() { bwrap --dev-bind / / --unshare-net "$@"; }
mkdir -p "$W"

step_unpack() {
  say "unpack $S/src into $W/tree"
  rm -rf "$W/tree"; mkdir -p "$W/tree"
  local f; for f in "$S"/src/*-src.tar.zst; do tar --zstd -xf "$f" -C "$W/tree"; done
  ls "$W/tree/sgw"
}

step_fetch() {
  local ws; mkdir -p "$W/cargo-home"
  for ws in $WS; do
    say "cargo fetch --locked in sgw/$ws (private CARGO_HOME, network)"
    ( cd "$W/tree/sgw/$ws" && CARGO_HOME="$W/cargo-home" "$CARGO" fetch -q --locked )
  done
  du -sh "$W/cargo-home"
}

step_cargo() {
  local ws
  for ws in $WS; do
    need_space 52
    say "cargo check --workspace --offline in sgw/$ws (no network)"
    ( cd "$W/tree/sgw/$ws" && CARGO_HOME="$W/cargo-home" CARGO_TARGET_DIR="$W/target" CARGO_NET_OFFLINE=true \
        SGW_RELEASE="${SGW_RELEASE:-261217-0000}" offline nice "$CARGO" check -q --workspace --offline -j "$JOBS" )
    echo "   ok: sgw/$ws"
  done
  du -sh "$W/target"
}

step_bob() {
  need_space 52
  say "bob from the stripped tree (cmake + ninja, no network)"
  rm -rf "$W/bob-build"
  offline cmake -S "$W/tree/sgw/bob" -B "$W/bob-build" -G Ninja -DBOB_ARCH64=ON -DCMAKE_BUILD_TYPE=RelWithDebInfo \
      -DCMAKE_EXPORT_COMPILE_COMMANDS=ON > "$W/bob-cmake.log"
  offline nice ninja -C "$W/bob-build" -j "$JOBS" bob replaylab-live replaylab-facts > "$W/bob-ninja.log" || { tail -20 "$W/bob-ninja.log"; exit 1; }
  ls -la "$W/bob-build/bob" "$W/bob-build/replaylab-live" "$W/bob-build/replaylab-facts"
}

step_tu() {
  say "every bob translation unit preprocessed: stripped tree against git archive HEAD of $BOB_REPO"
  rm -rf "$W/bob-orig" "$W/bob-orig-build"; mkdir -p "$W/bob-orig"
  git -C "$BOB_REPO" archive HEAD SRC CMakeLists.txt LICENSE.md README.md packaging tools | tar -x -C "$W/bob-orig"
  [ -f "$W/bob-build/compile_commands.json" ] || { echo "   run the step bob first"; exit 1; }
  cmake -S "$W/bob-orig" -B "$W/bob-orig-build" -G Ninja -DBOB_ARCH64=ON -DCMAKE_BUILD_TYPE=RelWithDebInfo \
      -DCMAKE_EXPORT_COMPILE_COMMANDS=ON > "$W/bob-orig-cmake.log"
  local gen; gen="$(ninja -C "$W/bob-orig-build" -t targets all | awk -F': ' '$2 == "CUSTOM_COMMAND" && $1 !~ /^\// && $1 ~ /\.(c|cc|cpp|h|hpp|inc)$/ {print $1}')"
  [ -z "$gen" ] || ninja -C "$W/bob-orig-build" $gen > /dev/null
  python3 "$HERE/tu_compare.py" "$W/bob-orig" "$W/bob-orig-build" "$W/tree/sgw/bob" "$W/bob-build" "$JOBS"
}

step_deps() {
  say "BUILD.txt's third-party steps: clones at the named versions, our patches, the download URLs"
  local D="$W/deps" E="$W/tree/sgw/WED/kramnikChess/engine"; rm -rf "$D"; mkdir -p "$D"
  git -c advice.detachedHead=false clone -q --filter=blob:none https://github.com/fairy-stockfish/Fairy-Stockfish.git "$D/fsf"
  git -C "$D/fsf" checkout -q 9f778da667f6e07dae1e85d3e2ea204fc6dee94d
  git -C "$D/fsf" apply --check "$E/kramnik-selfcapture.patch" && echo "   Fairy-Stockfish 9f778da: kramnik-selfcapture.patch applies"
  git -c advice.detachedHead=false clone -q --depth 1 --branch v0.32.1 https://github.com/LeelaChessZero/lc0.git "$D/lc0"
  git -C "$D/lc0" apply --check "$E/lc0-kramnik.patch" && echo "   lc0 v0.32.1: lc0-kramnik.patch applies"
  git -c advice.detachedHead=false clone -q --depth 1 --branch v1.16.4 https://github.com/lightvector/KataGo.git "$D/katago"
  echo "   KataGo v1.16.4: $(git -C "$D/katago" rev-parse HEAD)"
  local K="$W/tree/sgw/THU/katrain-fork-changes.patch"
  if [ -f "$K" ]; then
    git -c advice.detachedHead=false clone -q --filter=blob:none https://github.com/sanderland/katrain.git "$D/katrain"
    git -C "$D/katrain" checkout -q f4981cf905cece90085ce4e3967415d0c16d525f
    git -C "$D/katrain" apply --check "$K" && echo "   KaTrain f4981cf: katrain-fork-changes.patch applies"
  fi
  local u bad=0
  for u in $(grep -ohE 'https://[^ )]+\.(tar\.gz|tar\.xz|tar\.bz2|zip|tgz)' "$S/BUILD.txt" | sort -u); do
    if curl -fsIL -o /dev/null --max-time 30 "$u"; then echo "   ok  $u"; else echo "   NO  $u"; bad=1; fi
  done
  rm -rf "$D"
  return $bad
}

step_win() {
  local D="${BOB_WIN_DEPS:-$HOME/sgw/out/sun-win-1216/deps}"
  [ -d "$D/sdl2" ] || { echo "   no Windows libraries in $D: skipped"; return 0; }
  need_space 52
  say "bob.exe from the stripped tree (MinGW-w64, $D, no network)"
  rm -rf "$W/bob-win"
  offline cmake -S "$W/tree/sgw/bob" -B "$W/bob-win" -G Ninja -DCMAKE_TOOLCHAIN_FILE="$W/tree/sgw/bob/packaging/windows/mingw-w64-x86_64.cmake" \
      -DBOB_WIN_DEPS="$D" > "$W/bob-win-cmake.log"
  offline nice ninja -C "$W/bob-win" -j "$JOBS" bob > "$W/bob-win-ninja.log" || { tail -20 "$W/bob-win-ninja.log"; exit 1; }
  ls -la "$W/bob-win/bob.exe"
}

for st in $STEPS; do "step_$st"; done
say "done: $STEPS"

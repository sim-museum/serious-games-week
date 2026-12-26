#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# Copyright 2026 The Vancouver Ultimate Authors
#
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

set -euo pipefail
addr="${1:?usage: pack_for_join.sh ADDRESS [OUT_DIR]}"
here="$(cd "$(dirname "$0")/../.." && pwd)"
out="${2:-$here/../ultimate_builds/net}"
mkdir -p "$out"
stage="$(mktemp -d)"
trap 'rm -rf "$stage"' EXIT
dest="$stage/VancouverUltimate"
mkdir -p "$dest"
rsync -a --exclude='.godot/' --exclude='.git' --exclude='tests/' --exclude='tools/' --exclude='*.md' \
	--exclude='__pycache__/' --exclude='*.tmp' --exclude='export_presets.cfg' --exclude='join.txt' \
	"$here/" "$dest/"
printf '%s\n' "$addr" > "$dest/join.txt"
cat > "$dest/JOIN_README.txt" <<'EOF'
Joining the host's game: a checklist
====================================

Two ways in: the same home network (LAN) as the host, or a private network app all the computers are on. There is
no server: any player's computer can host, and you join it by its plain address (a LAN address like 192.168.1.20,
or the private network's 100.x.y.z address or machine name).

[ ] 1. Same home network: nothing to set up. Play online lists the games it hears on this network: choose one.
       Private network app: it is on, and the HOST'S COMPUTER is in its list of machines (not there? open the
       share link the host sent, signed in as you use the app, and accept it). Test: ping the address in join.txt
       through the app (its "ping" command); it must answer. A game on the private network is not listed (its
       announcement does not cross it): use Join by address.
[ ] 2. The game engine, version 4.7.2 exactly, is installed (first time only).
[ ] 3. This folder is the one the host sent most recently (an older copy will not match the host's game).
[ ] 4. Open the engine, Import this folder's project.godot (first time only; the import takes a few minutes),
       then press Play (top right). Play online: choose the host's game in the list, or Join by address
       (join.txt fills the address in).

The game keeps trying to connect. The line at the bottom says what is wrong if it cannot reach the host.
join.txt holds the host's address (first line) and your name (second line, optional).
If it is laggy, the private network may be relaying (a locked-down network); a VPN app on the same computer can
clash with the private network app: turn the VPN off while you play.

Playing
-------
- Every game, match and drill opens with the pick: everyone chooses the player they will play, on either team,
  in any position (any mix). Point at one (mouse, stick or arrow keys), take it (click, A or Enter); B or
  Backspace: watch instead. The host begins (G or Start on the host's computer) when everyone has chosen.
- A game pad plugged into your computer (up to two) is a player of its own: its D-pad and A pick.
- Your colour is shown on your player all game, and on the map at the bottom left.
- Up on your screen is up the field for your team. C changes the camera.
- Keyboard: W A S D run; arrows throw (hold to choose, let go to throw); the mouse aims. The F-keys are the
  number pad (hold fn on a notebook): F5 = A (ready in the huddle). ? shows every command. Esc twice leaves.
EOF
zip_name="VancouverUltimate_join.zip"
rm -f "$out/$zip_name"
(cd "$stage" && zip -qr "$out/$zip_name" VancouverUltimate)
ls -la "$out/$zip_name"

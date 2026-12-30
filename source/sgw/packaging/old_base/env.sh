# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
export SGW_RELEASE="${SGW_RELEASE:?YYMMDD-HHMM}" SOURCE_DATE_EPOCH=$(date -u -d "20${SGW_RELEASE:0:2}-${SGW_RELEASE:2:2}-${SGW_RELEASE:4:2} ${SGW_RELEASE:7:2}:${SGW_RELEASE:9:2}" +%s) CARGO_INCREMENTAL=0
S=$HOME/sgw; O=/b
RUSTFLAGS=; for p in "$HOME=/home/user" "$HOME/.cargo=/cargo" "$HOME/.rustup=/rustup" "$S=/sgw" "$O=/sgw-out" "$HOME/bob=/bob"; do RUSTFLAGS+=" --remap-path-prefix=$p"; done
export RUSTFLAGS
PM="-ffile-prefix-map=$HOME=/home/user -ffile-prefix-map=$S=/sgw -ffile-prefix-map=$O=/sgw-out -ffile-prefix-map=/third=/third-party -ffile-prefix-map=$HOME/bob=/bob"

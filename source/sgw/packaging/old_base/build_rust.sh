# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -euo pipefail; . /b/env.sh; cd $S/rust; export CARGO_TARGET_DIR=/b/t-rust
cargo build --release -j4 --offline -p sgw 2>&1 | tail -4
cargo build --release -j4 --offline -p racer_launcher -p racer -p racer_coach 2>&1 | tail -3
cargo build --release -j4 --offline -p replay_analyst --bin replay-analyst 2>&1 | tail -3
ls -la /b/t-rust/release/{sgw,racer,racer_launcher,racer_coach,replay-analyst}
cd $S/FRI/bridgeIQ/rust; CARGO_TARGET_DIR=/b/t-biq cargo build --release -j4 --offline -p biq_ui --bin biq 2>&1 | tail -3
cd $S/TUE/ultimate_rust/rust; CARGO_TARGET_DIR=/b/t-vu cargo build --release -j4 --offline -p vu_view 2>&1 | tail -3
ls -la /b/t-biq/release/biq /b/t-vu/release/vancouver-ultimate

#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -euo pipefail
cd "$(dirname "$0")"
export PATH="$HOME/.cargo/bin:$PATH"
cargo build --release -p biq_py
install -m 0755 target/release/libbiq_rs.so ../bridgeIQ/backend/biq_rs.abi3.so
echo "built ../bridgeIQ/backend/biq_rs.abi3.so"

# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -euo pipefail; . /b/env.sh
cmake -S $HOME/bob -B /b/bob -G Ninja -DBOB_ARCH64=ON -DCMAKE_BUILD_TYPE=RelWithDebInfo -DCMAKE_C_FLAGS="$PM -UBOB_SRC_DIR" -DCMAKE_CXX_FLAGS="$PM -UBOB_SRC_DIR" > /b/log/bob-cmake.log 2>&1 || { tail -20 /b/log/bob-cmake.log; exit 1; }
ninja -C /b/bob -j4 -k 20 bob replaylab-live replaylab-facts > /b/log/bob.log 2>&1 || { grep -E 'error|FAILED' /b/log/bob.log | head -40; exit 1; }
ls -la /b/bob/bob /b/bob/replaylab-live /b/bob/replaylab-facts

#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -u
cd "$(dirname "$0")/.." || exit 2
out="${1:-${TMPDIR:-/tmp}/bob_gpuwarn_test}"
mkdir -p "$out"
rc=0
for arch in 32 64; do
  c++ -m$arch -O2 -std=c++11 -Wall -ISRC/compat tools/bob_gpuwarn_test.cpp -o "$out/gw_test$arch" || { echo "FAIL: build -m$arch"; rc=1; continue; }
  echo "== i$arch"; "$out/gw_test$arch" > "$out/test$arch.txt"; r=$?
  tail -n 1 "$out/test$arch.txt"; [ $r -eq 0 ] || { rc=1; grep -a FAIL "$out/test$arch.txt"; }
done
exit $rc

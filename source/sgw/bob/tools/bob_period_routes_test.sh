#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -u
cd "$(dirname "$0")/.." || exit 2
out="${1:-${TMPDIR:-/tmp}/bob_period_routes_test}"
mkdir -p "$out"
rc=0
for arch in 32 64; do
  c++ -m$arch -O2 -std=c++11 -Wall -ISRC/compat SRC/compat/bob_period_routes.cpp tools/bob_period_routes_test.cpp -o "$out/pr_test$arch" || { echo "FAIL: build -m$arch"; exit 1; }
  echo "== i$arch test"; env -u BOB_PERIOD_CONVOY_ROUTES -u BOB_PERIOD_GROUND "$out/pr_test$arch" test "$out" > "$out/test$arch.txt"; r=$?
  tail -n 1 "$out/test$arch.txt"; [ $r -eq 0 ] || { rc=1; grep -a FAIL "$out/test$arch.txt"; }
done
cmp -s "$out/test32.txt" "$out/test64.txt" && echo "unit test output identical i386 / x86_64" || { echo "FAIL: unit test output differs"; rc=1; }
if [ -n "${ROADS:-}" ] && [ -n "${WPFILE:-}" ]; then
  for arch in 32 64; do "$out/pr_test$arch" dump "$ROADS" "$WPFILE" > "$out/dump$arch.txt" 2> "$out/dump$arch.err" || rc=1; done
  if cmp -s "$out/dump32.txt" "$out/dump64.txt"; then echo "route dump identical i386 / x86_64: $(wc -l < "$out/dump32.txt") lines, md5 $(md5sum < "$out/dump32.txt" | cut -c1-32)"
  else echo "FAIL: route dump differs"; rc=1; fi
fi
exit $rc

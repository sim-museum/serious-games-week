#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -u
cd "$(dirname "$0")/.."
PY=../venv/bin/python
jobs=()
for sys in SAYC TwoOverOne StandardAcol StandardFrench Precision90M Rival; do
  for seed in $(seq 1 20); do
    [[ -s corpus/bid/${sys}_${seed}.jsonl.zst ]] || jobs+=("$sys $seed")
  done
done
printf '%s\n' "${jobs[@]}" | xargs -P 16 -L 1 bash -c '
  t=corpus/bid/$0_$1.jsonl
  '"$PY"' tools/gen_bid_corpus.py "$0" "$1" 5000 "$t.tmp" && zstd -q -19 --rm "$t.tmp" -o "$t.zst" && echo "done $0 $1" || echo "FAILED $0 $1"'
echo ALL_DONE

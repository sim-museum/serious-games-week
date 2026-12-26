#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
cd "$(dirname "$0")/../../.." || exit 1
BIN=${BIN:-$PWD/target/release/pokeriq_text}
C=tools/poker/text/corpus
bad=0; n=0
for inp in $C/*.in; do
  b=${inp%.in}
  read -r seed flags < "$b.args"
  work=$(mktemp -d /tmp/piq_cmp_XXXXXX)
  args=(--seed "$seed")
  [[ $flags == *g* ]] && args+=(--god)
  [[ $flags == *t* ]] && args+=(--tells)
  [[ $flags == *m* ]] && args+=(--theoryOfMind)
  (cd "$work" && env -u TERM POKERIQ_FAKE_NOW=20260102_030405 "$BIN" "${args[@]}" < "$OLDPWD/$inp" > out.txt 2>/dev/null)
  sed -i "s#$work#@DIR@#g" "$work/out.txt"
  log="$work/poker_log_20260102_030405.txt"
  [[ -f $log ]] || : > "$log"
  n=$((n+1))
  if ! cmp -s "$work/out.txt" "$b.out" || ! cmp -s "$log" "$b.log"; then
    echo "MISMATCH $b"; bad=$((bad+1))
  fi
  rm -rf "$work"
done
echo "sessions: $n, mismatching: $bad"
[ "$bad" -eq 0 ]

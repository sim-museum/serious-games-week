#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
set -uo pipefail
MAX="${SGW_SIZE_MAX:-2000000000}"
[ $# -gt 0 ] || { echo "usage: size_gate.sh FILE_OR_FOLDER..." >&2; exit 2; }
over=0 n=0
while IFS= read -r -d '' f; do
  s="$(stat -c %s "$f")"; n=$((n + 1))
  if [ "$s" -ge "$MAX" ]; then over=$((over + 1)); m="OVER"; else m="ok  "; fi
  printf '   %s %14d bytes  %7.3f GB  %s\n' "$m" "$s" "$(awk "BEGIN{print $s/1e9}")" "$f"
done < <(find "$@" -type f -print0 | sort -z)
if [ "$over" -gt 0 ]; then echo "   size gate: $over of $n files at or over $MAX bytes"; exit 1; fi
echo "   size gate: $n files, each below $MAX bytes"

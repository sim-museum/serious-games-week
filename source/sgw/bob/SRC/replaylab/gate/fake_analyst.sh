#!/bin/sh
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
facts="$1"; shift
txt=""
while [ $# -gt 0 ]; do
  case "$1" in --txt) txt="$2"; shift 2;; *) echo "$1" >> "${STUB_ARGLOG:-/dev/null}"; shift;; esac
done
stem="${facts%.facts.json}"
cache="$stem.analysis.0123456789abcdef.json"
echo "STATUS asking"
case "${STUB_MODE:-ok}" in
  error)
    sleep 1
    echo "ERROR No local language model is running (nothing answers at 127.0.0.1:11435). Open the week menu, Global settings, AI analysis, to switch Online or Local."
    exit 1;;
  slow) sleep 60;;
  silent) exit 1;;
  cached) echo "STATUS cached";;
  *) sleep 2;;
esac
cp "$(dirname "$0")/fake_analysis.json" "$cache"
[ -n "$txt" ] && printf 'FIGHT ANALYSIS: text written by the fake helper\n\nWHAT HAPPENED\n(canned)\n' > "$txt"
echo "RESULT $cache"
exit 0

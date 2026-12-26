#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# Copyright 2026 The Vancouver Ultimate Authors
#
# This Source Code Form is subject to the terms of the Mozilla Public
# License, v. 2.0. If a copy of the MPL was not distributed with this
# file, You can obtain one at https://mozilla.org/MPL/2.0/.

set -e
D=${CMU_DIR:-~/ultimate_re/cmu}
mkdir -p "$D"
cd "$D"
for t in 09_01 143_01 16_35 35_17 69_42 69_48 76_11 79_92 102_24 102_25; do
    s=${t%%_*}
    [ -f "$s.asf" ] || curl -sSf -o "$s.asf" "http://mocap.cs.cmu.edu/subjects/$s/$s.asf"
    [ -f "$t.amc" ] || curl -sSf -o "$t.amc" "http://mocap.cs.cmu.edu/subjects/$s/$t.amc"
done
echo "CMU trials in $D"

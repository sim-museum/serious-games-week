#!/bin/bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
P=$1; shift
FIGHTS=${*:-"s90t1 s90t2 s90t3 s135t1 s135t2 s135t3 s180t1 s180t2 s180t3 s210t1 s210t2 s210t3"}
HERE=$(cd "$(dirname "$0")" && pwd)
BIN=${BIN:-$HERE/../build64/bob}
G=/home/user/bob-gates/rl2
run1() { f=$1; s=${f#s}; s=${s%t*}; tt=${f##*t}
  SGW_OFF=1 QM=12 SECS=${SECS:-180} AIP=0 BIN=$BIN BOB_QM_ACTYPE=0 BOB_AI_SEAT_PURSUE=1 BOB_QM_SKILL=$s BOB_QM_TIME=$tt bash $G/qm.sh ${P}_$f; }
n=0
for f in $FIGHTS; do run1 $f & n=$((n+1)); if [ $n -ge ${PAR:-3} ]; then wait -n; n=$((n-1)); fi; done
wait
python3 "$HERE/bob_duel_metrics.py" $G/${P}_*/acmi.txt > $G/${P}.metrics
echo DONE $P

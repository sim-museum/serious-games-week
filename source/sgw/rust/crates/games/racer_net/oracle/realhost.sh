#!/usr/bin/env bash
# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
O=/home/user/sgw/out/r3-net
D=/home/user/sgw/SAT/jrpkg/juliaRacer/demo/native
export PATH=$HOME/.cargo/bin:$PATH
rm -f $O/game.log $O/joiner.log
systemd-run --user --scope --quiet -p MemoryMax=16G -- timeout -k 10 900 stdbuf -oL env JM_SMOKE=1 JM_AI=2 JM_NET=host JM_NET_PORT=48700 JM_NET_DIAG=60 JM_SMOKE_FRAMES=${FRAMES:-5000} \
   julia --project=$D $D/drive_native_mtk.jl > $O/game.log 2>&1 &
GP=$!
until grep -aq "HOSTING" $O/game.log; do sleep 1; kill -0 $GP 2>/dev/null || break; done
echo "host announced at $(date +%T)"
echo GO | ROLE=join PORT=48702 PEER=48700 ID=2 CAR=1 DUR=${JDUR:-140} timeout 400 $O/target/debug/netrole > $O/joiner.log 2>&1 &
JP=$!
wait $GP; echo "game exited $?"; wait $JP

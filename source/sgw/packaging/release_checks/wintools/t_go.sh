# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
source $WINTOOLS/common.sh
wine sgw.exe go >> "$LOG" 2>&1 &
sleep 30; wins; shot go1_board
key mousemove 450 430; sleep 0.3; key mousemove 459 442; sleep 0.5; key mousedown 1; sleep 0.2; key mouseup 1; sleep 25
shot go2_after_move
sleep 20; shot go3_later

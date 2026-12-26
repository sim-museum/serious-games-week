# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
source $WINTOOLS/common.sh
wine sgw.exe chess >> "$LOG" 2>&1 &
sleep 25
xwininfo -root -tree 2>/dev/null | grep -E '^\s+0x' | grep -v 'has no name' >> "$LOG"
xdotool mousemove --sync 1160 215; sleep 1; xdotool mousemove --sync 1170 220; sleep 1; xdotool getmouselocation >> "$LOG"; xdotool click 1; sleep 6
echo "=== after click" >> "$LOG"; xwininfo -root -tree 2>/dev/null | grep -E '^\s+0x' | grep -v 'has no name' >> "$LOG"
shot ch2_choose "Choose"; shot ch2_any

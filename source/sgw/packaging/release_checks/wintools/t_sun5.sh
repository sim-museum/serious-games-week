# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
source $WINTOOLS/common.sh
wine sgw.exe flight >> "$LOG" 2>&1 &
sleep 30; key key Return
sleep 60
W=$(xdotool search --classname bob.exe 2>/dev/null | head -1); echo "bob window: $W" >> "$LOG"
xdotool windowactivate --sync $W 2>>"$LOG"; xdotool windowfocus --sync $W 2>>"$LOG"; sleep 1
xdotool mousemove 960 540; sleep 0.3; xdotool key --window $W Escape; sleep 1; xdotool key Escape
sleep 30; wins; shot s10_esc_largest
sleep 30; wins; shot s11_esc_later; shot s11_sgw "sgw.exe"

# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
source $WINTOOLS/common.sh
export BOB_TRACE_PRESENT=1 BOB_SHOT3D_EVERY=600 BOB_SHOT3D_PATH=Z:$WINRUN/shots/sun3d
wine sgw.exe >> "$LOG" 2>&1 &
sleep 15; shot s0_week
click 1015 350; sleep 2; for i in 1 2 3 4; do key key Right; sleep 0.5; done
key key Return; sleep 3; key key Return; sleep 4; shot s1_form
click 725 87; sleep 0.5; click 725 87; sleep 0.5; key type --delay 120 Tester; sleep 0.5; click 833 87; sleep 1; shot s1b_form_filled; click 940 660
sleep 20; wins; shot s2_launcher
key key Return
for i in 1 2 3 4 5 6 7 8 9; do sleep 10; wins; done
shot s3_flight
sleep 20; shot s4_flight

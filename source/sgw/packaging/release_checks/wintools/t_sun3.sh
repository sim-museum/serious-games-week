# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
source $WINTOOLS/common.sh
wine sgw.exe flight >> "$LOG" 2>&1 &
sleep 30; key key Return
for i in 1 2 3 4 5 6 7 8 9 10 11 12; do sleep 10; done; wins; shot s3_flight
sleep 20; shot s4_flight
key key Escape; sleep 15; wins; shot s5_after_esc
sleep 15; shot s6_after_esc_later

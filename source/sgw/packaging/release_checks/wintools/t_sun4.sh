# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
source $WINTOOLS/common.sh
wine sgw.exe flight >> "$LOG" 2>&1 &
sleep 30; key key Return
sleep 60; shot s7_flight
key key Escape; sleep 30; wins; shot s8_esc_largest; shot s8_esc_sgw "sgw"; shot s8_esc_bob "1940"
sleep 30; wins; shot s9_esc_later

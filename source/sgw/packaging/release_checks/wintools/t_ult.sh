# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
source $WINTOOLS/common.sh
wine sgw.exe ultimate >> "$LOG" 2>&1 &
sleep 60; wins; shot u1_first
sleep 30; shot u2_later

# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
source $WINTOOLS/common.sh
wine sgw.exe racing >> "$LOG" 2>&1 &
sleep 40; wins; shot r1_launcher
sleep 20; shot r2_launcher_later

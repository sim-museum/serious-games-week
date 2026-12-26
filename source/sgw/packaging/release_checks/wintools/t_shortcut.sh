# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
source $WINTOOLS/common.sh
L=$WINRUN/logs
timeout 120 wine cmd /c "Make desktop shortcut.cmd" < /dev/null > $L/shortcut.txt 2>&1; echo "shortcut cmd rc $?" >> "$LOG"

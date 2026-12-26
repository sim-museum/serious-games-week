# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
source $WINTOOLS/common.sh
wine sgw.exe doctor > $WINRUN/logs/doctor.txt 2>&1
echo "doctor rc $?" >> "$LOG"
wine cmd /c 'sgw.exe doctor > C:\doctor-cmd.txt 2>&1'
echo "doctor cmd rc $?" >> "$LOG"
cp "$WINEPREFIX/drive_c/doctor-cmd.txt" $WINRUN/logs/ 2>/dev/null

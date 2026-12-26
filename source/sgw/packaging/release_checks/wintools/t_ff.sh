# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
source $WINTOOLS/common.sh
L=$WINRUN/logs
SGW_SDL_VIRTUAL=pad,stick,wheel timeout 120 wine sgw.exe ff-test > $L/ff-test.txt 2>&1; echo "ff-test rc $?" >> "$LOG"
rm -f ff-racer.txt
SGW_SDL_VIRTUAL=wheel timeout 300 wine racer.exe --data 'SAT\jrpkg\data\gamedata' --smoke > $L/racer-smoke-win.txt 2>&1; echo "racer smoke rc $?" >> "$LOG"
ls -la ff-racer.txt >> "$LOG" 2>&1; cp ff-racer.txt $L/ 2>/dev/null

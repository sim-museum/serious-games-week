# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
source $WINTOOLS/common.sh
L=$WINRUN/logs; mkdir -p "$SHOTS"
timeout 300 wine sgw.exe doctor > $L/pack-doctor.txt 2>&1; echo "doctor rc $?: $(grep -a -A1 '^Game data' $L/pack-doctor.txt | tail -1 | tr -d '\r')" >> "$LOG"
timeout 900 wine sgw.exe data verify > $L/pack-verify.txt 2>&1; echo "data verify rc $?: $(head -1 $L/pack-verify.txt | tr -d '\r')" >> "$LOG"
wine sgw.exe >> "$LOG" 2>&1 &
sleep 20; wins; shot pack_week_menu
/usr/lib/x86_64-linux-gnu/wine/wineserver -k 2>/dev/null; sleep 2
for v in NODATA OTHER; do
  d="SGW_${v}_DIR"; [ -n "${!d:-}" ] || continue
  cd "$WINEPREFIX/drive_c/${!d}"
  SGW_DATA_NO_WINDOW=1 timeout 120 wine sgw.exe > $L/pack-$v.txt 2>&1; echo "$v: menu rc $? (want 3): $(grep -a -m1 'Serious Games Week:' $L/pack-$v.txt | tr -d '\r')" >> "$LOG"
  grep -a -m1 -E 'another release|needs its game data|release 26' $L/pack-$v.txt >> "$LOG"
  wine sgw.exe >> "$LOG" 2>&1 &
  sleep 15; wins; shot pack_message_$v
  /usr/lib/x86_64-linux-gnu/wine/wineserver -k 2>/dev/null; sleep 2
done

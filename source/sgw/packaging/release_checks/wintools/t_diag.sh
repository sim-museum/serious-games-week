# SPDX-License-Identifier: MPL-2.0
# This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
# distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
source $WINTOOLS/common.sh
L=$WINRUN/logs
timeout 300 wine sgw.exe doctor > $L/doctor.txt 2>&1; echo "doctor rc $?" >> "$LOG"
timeout 120 wine sgw.exe pads > $L/pads.txt 2>&1; echo "pads rc $?" >> "$LOG"
SGW_SDL_VIRTUAL=pad,stick,wheel timeout 120 wine sgw.exe pads > $L/pads_virtual.txt 2>&1; echo "pads virtual rc $?" >> "$LOG"
timeout 120 wine sgw.exe cameras > $L/cameras.txt 2>&1; echo "cameras rc $?" >> "$LOG"

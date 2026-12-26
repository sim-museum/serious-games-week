// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#ifndef BOB_PERIOD_RIVERS_H
#define BOB_PERIOD_RIVERS_H

int  bob_rv_tile_begin(void);
int  bob_rv_keep(float x, float y);
int  bob_rv_lines(void);
const short* bob_rv_line(int i, int* cls, int* widthq, int* flags, int* npts);
void bob_rv_count(int gameSegs, int mapSegs);
void bob_rv_tile_end(void);

#endif

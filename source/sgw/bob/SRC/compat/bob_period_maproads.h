// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#ifndef BOB_PERIOD_MAPROADS_H
#define BOB_PERIOD_MAPROADS_H

int  bob_mr_tile_begin(void);
int  bob_mr_keep(float x, float y);
int  bob_mr_keepzone(int bx, int bz, const unsigned char** mask);
int  bob_mr_lines(void);
const short* bob_mr_line(int i, int* cls, int* widthq, int* flags, int* npts);
void bob_mr_count(int gameLines, int gamePolys);
void bob_mr_tile_end(void);

#endif

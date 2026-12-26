// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#ifndef BOB_PERIOD_SEA_H
#define BOB_PERIOD_SEA_H

int  bob_sea_tile_begin(int rezTexture);
int  bob_sea_build(const int* xy, int npts, const unsigned char* polys, int npolys, unsigned char* body, unsigned char* pal);
int  bob_sea_poly(int pi);
void bob_sea_tile_end(void);

#endif

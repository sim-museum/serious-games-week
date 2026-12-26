// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#ifndef BOB_PERIOD_SURF_H
#define BOB_PERIOD_SURF_H

int  bob_sf_tile_begin(int rezTexture);
int  bob_sf_build(const int* xy, int npts, const unsigned char* polys, int npolys);
const float* bob_sf_quad(int i, int* band);
void bob_sf_image(unsigned char* body, unsigned char* pal, unsigned char* alpha, int w, int h);
void bob_sf_tile_end(void);

#endif

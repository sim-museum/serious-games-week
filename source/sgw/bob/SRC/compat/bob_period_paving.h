// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#ifndef BOB_PERIOD_PAVING_H
#define BOB_PERIOD_PAVING_H

int  bob_pv_tile_begin(int rezTexture);
int  bob_pv_active(void);
const float* bob_pv_quad(int i, int* u, const int** v4);
void bob_pv_image(unsigned char* body, unsigned char* pal, unsigned char* alpha, int w, int h);
void bob_pv_tile_end(void);

#endif

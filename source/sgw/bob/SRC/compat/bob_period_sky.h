// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#ifndef BOB_PERIOD_SKY_H
#define BOB_PERIOD_SKY_H

int  bob_psky_tint_begin(unsigned short* deepest, unsigned short* otherSun, unsigned short* otherShade,
                         unsigned short* horizSun, unsigned short* horizShade,
                         const unsigned short* fogSun, const unsigned short* fogShade);
void bob_psky_tint_end(void);

void bob_psky_imagemap_loaded(long number, const char* path);
int  bob_psky_cloud_map(const void* mapdesc, const void* surface);
const unsigned char* bob_psky_cloud_rgba(const void* surface, int* w, int* h);
const unsigned char* bob_psky_band_colours(const unsigned char* base, unsigned long nverts, int stride, int colOff,
                                           int fogOn, unsigned long gameFog, unsigned long glFog);
unsigned long bob_psky_clear_colour(unsigned long col);
void bob_psky_surface_gone(const void* surface);

#endif

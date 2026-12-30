// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#ifndef BOB_PERIOD_GROUND_H
#define BOB_PERIOD_GROUND_H
#pragma pack(push)
#pragma pack()

int  bob_pg_enabled(void);
int  bob_pg_wanted(void);
void bob_pg_set_block(int bx, int bz);

void bob_pg_tile_start(void);
int  bob_pg_tile_begin(int rezTexture);
int  bob_pg_swappable(int at);
int  bob_pg_no_hedges(void);
int  bob_pg_tile_towns_only(void);
int  bob_pg_tile_inland_water(void);
int  bob_pg_tile_active(void);
void bob_pg_block(int* bx, int* bz);
int  bob_pg_class_at(int x, int y);
long bob_pg_inflate(const unsigned char* src, unsigned long n, unsigned char* out, unsigned long cap);
void bob_pg_image(int at, const unsigned char* body, const unsigned char* pal, int w, int h);
void bob_pg_poly(int at, int rot, int hirez);
void bob_pg_fan(const int* xy, int n);
void bob_pg_fan_alt(const int* xy, const int* alt, int n);
int  bob_pg_tile_shore(void);
int  bob_pg_tile_build(unsigned char* body, unsigned char* pal);
void bob_pg_tile_end(void);

#pragma pack(pop)
#endif

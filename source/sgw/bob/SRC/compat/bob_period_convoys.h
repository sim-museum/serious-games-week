// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#ifndef BOB_PERIOD_CONVOYS_H
#define BOB_PERIOD_CONVOYS_H

int  bob_pc_enabled(void);
int  bob_pc_trace(void);
int  bob_pc_game_source(void);

#pragma pack(push, 8)
struct BobRoadHit {
	double x, z;
	double dx, dz;
	double dist;
	int    cls;
	int    bridge;
	double deck_y;
	int    has_deck;
};
#pragma pack(pop)
#ifdef __cplusplus
#include <stddef.h>
static_assert(offsetof(BobRoadHit, deck_y) == 48 && offsetof(BobRoadHit, has_deck) == 56, "BobRoadHit layout");
#endif
int  bob_pc_nearest_road(double x, double z, double max_dist, struct BobRoadHit* out);

int  bob_pc_block_state(int bx, int bz);
void bob_pc_block_done(int bx, int bz);
int  bob_pc_add_span(double ax, double az, double bx, double bz);
void bob_pc_add_segment(double ax, double az, double bx, double bz, int cls, int span );
long bob_pc_segment_count(void);
int  bob_pc_load_roads1(const char* path);

typedef int (*bob_pc_ground_fn)(double x, double z, double* y);
void bob_pc_set_ground(bob_pc_ground_fn fn);

int  bob_pc_snap(const void* key, double x, double y, double z, double hdg, double speed,
                 double* ox, double* oy, double* oz, double* ohdg);
void bob_pc_set_clock(double seconds);

#endif

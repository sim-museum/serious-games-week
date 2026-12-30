// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#ifndef BOB_PERIOD_ROUTES_H
#define BOB_PERIOD_ROUTES_H
#include <stdint.h>
#include <vector>
#pragma pack(push, 8)

int         bob_pr_switch_local(void);
int         bob_pr_limit_cm(void);
int         bob_pr_trace(void);
const char* bob_pr_roads_path(void);
uint64_t    bob_pr_roads_hash(void);
int         bob_pr_active(void);

void        bob_pr_session_token(char* out, int n);
int         bob_pr_session_check(const char* peer, const char* who);
void        bob_pr_session_veto(const char* why);
int         bob_pr_vetoed(void);
void        bob_pr_mark_applied(void);
int         bob_pr_applied(void);

int         bob_pr_load(const char* path);
struct BobPrHit {
	int32_t x, z;
	int32_t line;
	int32_t seg;
	int64_t d2;
	int32_t dist;
	int     bridge, cls;
};
int         bob_pr_nearest(int32_t x, int32_t z, int32_t maxcm, BobPrHit* out);
int         bob_pr_candidates(int32_t x, int32_t z, int32_t maxcm, BobPrHit* out, int k);
int         bob_pr_path(const BobPrHit& a, const BobPrHit& b, int64_t maxcost, std::vector<int32_t>* xz, int64_t* cost);

struct BobPrWp  { int32_t x, z; int movable; };
struct BobPrOut {
	int32_t x, z;
	int     moved;
	int32_t dist;
	int32_t line;
	int     bridge;
	int     pathed;
	std::vector<int32_t> via;
};
void        bob_pr_route(const BobPrWp* in, int n, std::vector<BobPrOut>* out);

int64_t     bob_pr_isqrt(int64_t v);
#pragma pack(pop)
#endif

// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <time.h>

extern int bob_aids_off();

static int g_diamondPref = 1;

extern "C" void bob_set_padlock_diamond_pref(int v) { g_diamondPref = v ? 1 : 0; }
extern "C" int bob_get_padlock_diamond_pref(void) { return g_diamondPref; }

extern "C" int bob_padlock_diamond_on(void)
{
	static int env = -2;
	if (env == -2) { const char* e = getenv("BOB_PADLOCK_DIAMOND"); env = (e && *e) ? atoi(e) : -1; }
	if (bob_aids_off()) return 0;
	return env >= 0 ? (env != 0) : g_diamondPref;
}

extern "C" int bob_grid_padlock_on(void)
{
	static int on = -1;
	if (on < 0) { const char* e = getenv("BOB_GRID_PADLOCK"); on = (e && *e && atoi(e) == 0) ? 0 : 1; }
	return on;
}

extern "C" int bob_grid_trace(void)
{
	static int on = -1;
	if (on < 0) on = getenv("BOB_TRACE_GRIDPAD") ? 1 : 0;
	return on;
}

static double now_s(void) { struct timespec t; clock_gettime(CLOCK_MONOTONIC, &t); return double(t.tv_sec) + double(t.tv_nsec) * 1e-9; }

static int g_req = 0;
static double g_shownAt = -1e9;
enum { GRID_MAXC = 64 };
static void* g_cand[GRID_MAXC];
static int g_ncand = 0;
static void* g_target = 0;

extern "C" void bob_grid_request(void) { g_req = 1; g_ncand = 0; g_shownAt = now_s(); }
extern "C" int bob_grid_pending(void) { return g_req; }
extern "C" void bob_grid_add(void* item) { if (g_ncand < GRID_MAXC) g_cand[g_ncand++] = item; }
extern "C" void bob_grid_taken(void) { if (g_req == 1) g_req = 2; }
extern "C" int bob_grid_candidates(void*** out) { if (g_req != 2) return -1; g_req = 0; *out = g_cand; return g_ncand; }
extern "C" void bob_grid_set_target(void* t) { g_target = t; }
extern "C" void* bob_grid_target(void) { return g_target; }

extern "C" double bob_grid_square_alpha(void)
{
	const double t = now_s() - g_shownAt;
	if (t < 0 || t >= 1.2) return 0;
	return t < 0.6 ? 1.0 : (1.2 - t) / 0.6;
}

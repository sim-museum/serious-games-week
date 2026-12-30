// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#ifndef BOB_HISTG_Included
#define BOB_HISTG_Included
#include <stdlib.h>
static inline int bob_hist_guns() { static int r = -1; if (r < 0) { const char* e = getenv("BOB_HIST_GUNS"); r = (e && e[0] == '0') ? 0 : 1; } return r; }
static inline int bob_trace_guns() { static int r = -1; if (r < 0) r = getenv("BOB_TRACE_GUNS") ? 1 : 0; return r; }
extern int bob_gun_now();
class AirStruc;
extern long bob_ai_muzzle(AirStruc* a);

static inline int bob_gunner_checkfire() { static int r = -1; if (r < 0) { const char* e = getenv("BOB_GUNNER_CHECKFIRE"); r = (e && e[0] == '0') ? 0 : 1; } return r; }
static inline int bob_trace_gunner() { static int r = -1; if (r < 0) r = getenv("BOB_TRACE_GUNNER") ? 1 : 0; return r; }
extern int bob_gunner_blocked(AirStruc* shooter, long dx, long dy, long dz, int kind);
extern int bob_gunner_blocked_ang(AirStruc* shooter, long hdg, long pitch, int kind);
extern void bob_gunner_note(int what);

static inline int bob_gun_known(int vis) { return bob_hist_guns() && (vis == int(SPIT) || vis == int(HURR) || vis == int(ME109) || vis == int(ME110) || vis == int(JU87)); }

static inline int bob_gun_rounds(int vis, int cannon, int old)
{	if (!bob_gun_known(vis)) return old;
	if (cannon) return 2;
	return vis == int(ME109) || vis == int(JU87) ? 5 : vis == int(ME110) ? 9 : 18; }

static inline int bob_gun_period(int delay) { return 4 * (delay / 4 + 1); }

static inline long bob_flown_muzzle(long typeMuz, int vis, int cannonLeft)
{	if (!bob_hist_guns()) return typeMuz;
	if (vis == int(SPIT) || vis == int(HURR) || vis == int(DEF) || vis == int(BRISTO)) return 7470000L;
	if (vis == int(ME109) || vis == int(ME110)) return cannonLeft ? 5490000L : 8110000L;
	if (vis == int(JU87) || vis == int(JU88) || vis == int(DO17) || vis == int(HE11)) return 8110000L;
	return typeMuz; }

static inline int bob_gun_stores(int vis, int lt, int stores, int n)
{	if (!bob_hist_guns() || n < 1) return stores;
	int total = 0;
	if (lt == 0  && vis == int(SPIT)) total = 2400;
	else if (lt == 0 && vis == int(HURR)) total = 2672;
	else if (lt == 1  && vis == int(ME109)) total = 2000;
	else if (lt == 1 && vis == int(ME110)) total = 4000;
	else if (lt == 0x10  && vis == int(ME109)) total = 120;
	else if (lt == 0x10 && vis == int(ME110)) total = 360;
	return total ? total / n : stores; }

static inline int bob_gunner_known(int vis) { return bob_hist_guns() && (vis == int(HE11) || vis == int(DO17) || vis == int(JU88) || vis == int(JU87) || vis == int(DEF) || vis == int(BRISTO)); }
static inline int bob_gunner_rounds(int vis) { return vis == int(DEF) ? 9 : 2; }
static inline int bob_gunner_drum(int vis) { return vis == int(DEF) || vis == int(BRISTO) ? 0 : 75; }
static inline int bob_gunner_stores(int vis, int lt, int stores)
{	if (!bob_gunner_known(vis) || (lt & 0xF0) != 0x70) return stores;
	return vis == int(DEF) ? 2400 : vis == int(BRISTO) ? 500 : 750; }
#endif

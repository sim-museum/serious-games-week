// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#ifndef BOB_AIRFIELD_GROUND_H
#define BOB_AIRFIELD_GROUND_H
#include <stdlib.h>

static inline int bob_afg_on(void)
{
	static int on = -1;
	if (on < 0) { const char* e = getenv("BOB_AIRFIELD_GROUND"); on = (e && *e == '0') ? 0 : 1; }
	return on;
}
static inline int bob_afg_span_cm(int pt)
{
	static const int span[13] = { 1123, 1123, 1219, 1219, 1199, 1717, 987, 1625, 1380, 1800, 1825, 2260, 2370 };
	return (pt >= 0 && pt < 13) ? span[pt] : 1800;
}
static inline int bob_afg_twin(int pt) { return pt == 5 || pt == 7 || (pt >= 9 && pt <= 12); }
static inline int bob_afg_lat_cm(int pt) { return bob_afg_span_cm(pt) + 1500; }
static inline int bob_afg_row_cm(int pt) { return bob_afg_twin(pt) ? 5500 : 4500; }
static inline int bob_afg_rowdelay_cs(int pt) { return bob_afg_twin(pt) ? 1000 : 800; }

#endif

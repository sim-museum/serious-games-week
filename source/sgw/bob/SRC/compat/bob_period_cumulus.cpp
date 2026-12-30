// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "bob_period_cumulus.h"
#include <stdio.h>
#include <stdlib.h>

static const int32_t kDefaultBaseCm = 140000;

static int s_on = -1, s_explicit = 0, s_trace = 0;
static int32_t s_base = kDefaultBaseCm;

static void pcu_init(void)
{
	if (s_on >= 0) return;
	const char* e = getenv("BOB_PERIOD_CLOUD_BASE");
	s_on = 1;
	if (e && *e) {
		const long v = atol(e);
		if (v == 0 && e[0] == '0') s_on = 0;
		else if (v >= 200 && v <= 6000) { s_base = (int32_t)(v * 100); s_explicit = 1; }
	}
	s_trace = getenv("BOB_TRACE_PERIOD") ? 1 : 0;
	if (s_trace)
		fprintf(stderr, "[pcu] cumulus base %s (%s %.0f m)\n", s_on ? "flat, on" : "off (BOB_PERIOD_CLOUD_BASE=0): the game's heights",
		        s_explicit ? "BOB_PERIOD_CLOUD_BASE" : "from the weather; without a low sheet", s_base * 0.01);
}

int bob_pcu_on(void) { pcu_init(); return s_on; }
int bob_pcu_set_on(int on) { pcu_init(); const int was = s_on; s_on = on ? 1 : 0; return was; }
int32_t bob_pcu_base_for(float wx_base_m)
{
	pcu_init();
	int32_t b = s_base;
	if (!s_explicit && wx_base_m > 0.f)
		b = wx_base_m < 200.f ? 20000 : wx_base_m > 6000.f ? 600000 : (int32_t)(wx_base_m * 100.f + 0.5f);
	if (s_trace) {
		static int32_t last = -1;
		if (b != last) { last = b; fprintf(stderr, "[pcu] cumulus base %.0f m (weather's low-cloud base %.0f m)\n", b * 0.01, wx_base_m); }
	}
	return b;
}

static inline int32_t noise(const unsigned char* t, int32_t wx, int32_t wy, int32_t wz)
{
	return t[(t[(t[wx & 0xFF] + wy) & 0xFF] + wz) & 0xFF];
}

int bob_pcu_field(int32_t cx, int32_t cz, const unsigned char* t, const int32_t* halfh, int32_t base_cm,
                  int32_t* x, int32_t* y, int32_t* z, int32_t* slot)
{
	pcu_init();
	const int32_t shift = 20, size = 1 << shift, step = size / 2, FT_8000_CM = 243840;
	const int32_t rootX = ((cx >> shift) << shift) - size;
	int32_t cornZ = ((cz >> shift) << shift) - size;
	int n = 0;
	for (int sz = 0; sz < 3; sz++, cornZ += size) {
		int32_t cornX = rootX;
		for (int sx = 0; sx < 3; sx++, cornX += size) {
			int32_t wy = 0, curZ = cornZ;
			for (int k = 0; k < 2; k++, curZ += step) {
				int32_t curX = cornX;
				for (int j = 0; j < 2; j++, curX += step) {
					int32_t wx = cornX, wz = cornZ;
					const int32_t n1 = noise(t, wx++, wy++, wz++);
					const int32_t n2 = noise(t, wx++, wy++, wz++);
					const int32_t newX = curX + ((n1 - 128) << 10);
					const int32_t newZ = curZ + ((n2 - 128) << 10);
					const int32_t newY = noise(t, newX, wy++, newZ) << 10;
					const int32_t idx = (7 * noise(t, newX, newY, newZ)) / 255;
					x[n] = newX; z[n] = newZ; slot[n] = idx;
					y[n] = s_on ? base_cm + halfh[idx] / 2 : FT_8000_CM + newY;
					n++;
				}
			}
		}
	}
	return n;
}

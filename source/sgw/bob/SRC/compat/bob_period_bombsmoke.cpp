// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "bob_period_bombsmoke.h"
#include <SDL.h>
#include <SDL_opengl.h>
#include <stdio.h>
#include <stdlib.h>
#include <math.h>
#include <mutex>
#include <stdint.h>

namespace {
int s_on = -1, s_trace = 0;
const int CAP = 64;
const double LIFE_S = 300.0, MERGE_M = 80.0;
struct Ev { double u, y, v; int size; uint32_t t0; int live; } s_ev[CAP];
std::mutex s_mx;
long s_events = 0;
int on(void)
{
	if (s_on < 0) {
		const char* e = getenv("BOB_PERIOD_BOMBSMOKE"); s_on = e ? (atoi(e) != 0) : 1;
		const char* t = getenv("BOB_TRACE_PERIOD"); s_trace = (t && *t && *t != '0') ? 1 : 0;
		fprintf(stderr, "[pbsmoke] BOMBSMOKE-1 %s (smoke columns at bomb hits and destroyed targets)%s\n", s_on ? "ON" : "OFF",
		        s_on ? "; BOB_PERIOD_BOMBSMOKE=0 turns it off" : "");
	}
	return s_on;
}
}

extern "C" void bob_bombsmoke_event(long x, long y, long z, int size)
{
	if (size <= 0 || !on()) return;
	std::lock_guard<std::mutex> g(s_mx);
	const uint32_t now = SDL_GetTicks();
	const double u = x * 0.01, yy = y * 0.01, v = z * 0.01;
	int slot = -1, oldest = 0;
	for (int i = 0; i < CAP; i++) {
		Ev& e = s_ev[i];
		if (e.live && (now - e.t0) * 0.001 > LIFE_S) e.live = 0;
		if (e.live && fabs(e.u - u) < MERGE_M && fabs(e.v - v) < MERGE_M) {
			if (size > e.size) e.size = size;
			if ((now - e.t0) * 0.001 > 60.0) e.t0 = now - 60000;
			s_events++; return;
		}
		if (!e.live && slot < 0) slot = i;
		if (s_ev[i].t0 < s_ev[oldest].t0) oldest = i;
	}
	if (slot < 0) slot = oldest;
	Ev& e = s_ev[slot]; e.u = u; e.y = yy; e.v = v; e.size = size; e.t0 = now; e.live = 1;
	s_events++;
	if (s_trace) fprintf(stderr, "[pbsmoke] hit %ld: column at (%.0f, %.0f, %.0f) m, size %d\n", s_events, u, yy, v, size);
}

extern "C" int bob_bombsmoke_count(void) { return on() ? CAP : 0; }

extern "C" int bob_bombsmoke_get(int i, double* u, double* y, double* v, int* size, double* age)
{
	if (i < 0 || i >= CAP) return 0;
	std::lock_guard<std::mutex> g(s_mx);
	const Ev& e = s_ev[i];
	if (!e.live) return 0;
	const double a = (SDL_GetTicks() - e.t0) * 0.001;
	if (a > LIFE_S) return 0;
	*u = e.u; *y = e.y; *v = e.v; *size = e.size; *age = a;
	return 1;
}

static double bs_smooth(double e0, double e1, double x) { double t = (x - e0) / (e1 - e0); t = t < 0 ? 0 : (t > 1 ? 1 : t); return t * t * (3 - 2 * t); }

extern "C" void bob_bombsmoke_draw(void (*emit)(void*, double, double, double, float, float), void* ctx, double ex, double ez,
                                   double scroll, double day, const float* fc, double windX, double windZ)
{
	if (!on()) return;
	long drawn = 0;
	for (int bi = 0; bi < CAP; bi++) {
		double bu, byy, bv, age; int bsz;
		if (!bob_bombsmoke_get(bi, &bu, &byy, &bv, &bsz, &age)) continue;
		const double d = sqrt((bu - ex) * (bu - ex) + (bv - ez) * (bv - ez));
		const double fade = (1.0 - bs_smooth(18000.0, 25000.0, d)) * (1.0 - bs_smooth(120.0, 300.0, age)) * bs_smooth(0.0, 4.0, age);
		if (fade <= 0.01) continue;
		double sx = -(bv - ez), sz = (bu - ex); const double sl = sqrt(sx * sx + sz * sz); if (sl < 1.0) continue; sx /= sl; sz /= sl;
		const double H = (bsz >= 2 ? 450.0 : 200.0) * (0.25 + 0.75 * bs_smooth(0.0, 60.0, age)), W0 = bsz >= 2 ? 12.0 : 6.0;
		const double haze = bs_smooth(2000.0, 25000.0, d) * 0.6, g = (0.20 + 0.10 * bs_smooth(60.0, 240.0, age)) * (0.5 + 0.5 * day);
		glColor4f((float)(g * (1 - haze) + fc[0] * haze), (float)(g * (1 - haze) + fc[1] * haze), (float)(g * (1 - haze) + fc[2] * haze),
		          (float)(0.70 * fade));
		const double tv0 = scroll * 0.8 + bi * 0.11;
		glBegin(GL_TRIANGLE_STRIP);
		for (int k = 0; k <= 5; k++) {
			const double f = k / 5.0, h = H * f, lean = h * h / H * 0.8;
			const double cx = bu + windX * lean, cz = bv + windZ * lean, cy = byy + h;
			const double hw = W0 + (bsz >= 2 ? 110.0 : 45.0) * pow(f, 1.2);
			const float tv = (float)(tv0 - f * 1.2);
			emit(ctx, cx - sx * hw, cy, cz - sz * hw, 0.f, tv);
			emit(ctx, cx + sx * hw, cy, cz + sz * hw, 1.f, tv);
		}
		glEnd();
		drawn++;
	}
	if (drawn && s_trace) { static long n = 0; if ((n++ % 600) == 0) fprintf(stderr, "[pbsmoke] %ld bomb-hit columns drawn\n", drawn); }
}

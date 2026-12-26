// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#ifndef BOB_BALLIST_Included
#define BOB_BALLIST_Included
#include <stdlib.h>
#include <math.h>

enum { BR_303 = 0, BR_MG17, BR_MG15, BR_MGFF, BR_COUNT };
static inline int bob_drag_off() { static int r = -1; if (r < 0) { const char* e = getenv("BOB_BULLET_DRAG"); r = (e && e[0] == '0') ? 1 : 0; } return r; }
static inline const char* bob_round_name(int r) { static const char* n[BR_COUNT] = { ".303 Mk VII", "MG 17 sS", "MG 15", "MG FF 20mm" }; return (r >= 0 && r < BR_COUNT) ? n[r] : "?"; }
static inline double bob_round_bc(int r) { static const double bc[BR_COUNT] = { 0.465, 0.59, 0.59, 0.27 }; return bc[r]; }

static inline double bob_g1_cd(double m)
{	static const double M[27] = { 0, .5, .6, .7, .8, .9, .95, 1.0, 1.05, 1.1, 1.15, 1.2, 1.3, 1.4, 1.5, 1.6, 1.7, 1.8, 1.9, 2.0, 2.2, 2.4, 2.6, 2.8, 3.0, 4.0, 99 };
	static const double C[27] = { .2629, .2032, .2034, .2165, .2546, .3415, .4084, .4805, .5427, .5883, .6191, .6393, .6589, .6625, .6573, .6474, .6347, .6210, .6072, .5934, .5685, .5481, .5325, .5211, .5133, .49, .49 };
	if (m <= 0) return C[0];
	for (int i = 1; i < 27; i++) if (m <= M[i]) return C[i - 1] + (C[i] - C[i - 1]) * (m - M[i - 1]) / (M[i] - M[i - 1]);
	return C[26]; }

static inline void bob_isa(double h_m, double& sigma, double& a)
{	static const double SG[14] = { 1.0, .9075, .8217, .7423, .6689, .6012, .5389, .4817, .4292, .3813, .3376, .2971, .2546, .2176 };
	static const double SA[14] = { 340.3, 336.4, 332.5, 328.6, 324.6, 320.5, 316.5, 312.3, 308.1, 303.9, 299.5, 295.1, 295.1, 295.1 };
	if (h_m < 0) h_m = 0;
	if (h_m > 12999.0) h_m = 12999.0;
	const int i = int(h_m / 1000.0); const double f = h_m / 1000.0 - i;
	sigma = SG[i] + (SG[i + 1] - SG[i]) * f; a = SA[i] + (SA[i + 1] - SA[i]) * f; }

static inline double bob_drag_speed(int r, double v, double h_m, double dt)
{	double sg, a; bob_isa(h_m, sg, a);
	const double Kc = 1.225 * sg * 3.14159265358979 / (8.0 * bob_round_bc(r) * 703.07);
	int n = int(dt / 0.01 + 0.999); if (n < 1) n = 1;
	const double h = dt / n;
	for (int i = 0; i < n; i++) v = v / (1.0 + Kc * bob_g1_cd(v / a) * v * h);
	return v; }

static inline void bob_drag_apply(int r, long& vx, long& vy, long& vz, double h_m, long frametime_cs)
{	const double x = vx, y = vy, z = vz, v = sqrt(x * x + y * y + z * z) * 1e-4;
	if (v < 1.0) return;
	const double s = bob_drag_speed(r, v, h_m, frametime_cs * 0.01) / v;
	vx = long(x * s); vy = long(y * s); vz = long(z * s); }

static inline int bob_round_of_mvel(long mv) { return mv >= 7800000L ? BR_MG17 : mv >= 6500000L ? BR_303 : BR_MGFF; }

static inline double bob_tof_factor(int r, double alt_m, double d, double vm, double vme)
{	if (bob_drag_off() || d < 1.0 || vm < 50.0 || r < 0 || r >= BR_COUNT) return 1.0;
	double v = vm + vme, x = 0.0, t = 0.0; const double dt = 0.01;
	while (t < 4.0)
	{	const double nv = bob_drag_speed(r, v, alt_m, dt);
		const double dx = 0.5 * (v + nv) * dt - vme * dt;
		if (x + dx >= d) { t += dt * (d - x) / dx; return t / (d / vm); }
		x += dx; v = nv; t += dt; }
	return 4.0 / (d / vm); }
#endif

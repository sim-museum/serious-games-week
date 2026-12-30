// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "bob_period_surf.h"
#include "bob_period_ground.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <math.h>

enum { SF_GROYNE = 49, SF_OPEN = 60, SF_RT_LOWEST = 128, SF_AT_SEA = 20, SF_AT_STREAM = 21, SF_AT_SAND = 28, SF_AT_CHALK = 29, SF_MAXQ = 3 * 1024 };

static int s_on = -1, s_trace = -1, s_tile = 0;
static float s_w = 1.f;
static int s_lines = 0, s_segs = 0, s_nq = 0;
static float s_q[SF_MAXQ][8];
static unsigned char s_qb[SF_MAXQ];
enum { SF_MAXE = 4096 };
static int s_ne = 0, s_chains = 0, s_ponds = 0;
static unsigned char s_ecnt[256 * 256];
static unsigned short s_ekey[SF_MAXE * 4];
static int s_nk = 0, s_kover = 0;
static int s_ea[SF_MAXE], s_eb[SF_MAXE];
static unsigned char s_eused[SF_MAXE];
static unsigned char s_eland[256 * 256];
static unsigned char s_ek[SF_MAXE];
static int s_bx = 0, s_bz = 0, s_narrow = 0, s_drawn = 0, s_groynes = 0, s_groyne = 1;
static float s_gacc = 0.f;
static int s_far = 0;
enum { SF_MAXTRI = 4096 };
static float s_tri[SF_MAXTRI][6];
static int s_ntri = 0;

static int in_sea(float x, float y)
{
	for (int i = 0; i < s_ntri; i++) {
		const float* t = s_tri[i];
		const float d1 = (x - t[2]) * (t[1] - t[3]) - (t[0] - t[2]) * (y - t[3]);
		const float d2 = (x - t[4]) * (t[3] - t[5]) - (t[2] - t[4]) * (y - t[5]);
		const float d3 = (x - t[0]) * (t[5] - t[1]) - (t[4] - t[0]) * (y - t[1]);
		const bool neg = d1 < 0.f || d2 < 0.f || d3 < 0.f, pos = d1 > 0.f || d2 > 0.f || d3 > 0.f;
		if (!(neg && pos)) return 1;
	}
	return 0;
}

static int sf_on(void)
{
	if (s_on < 0) {
		const char* e = getenv("BOB_PERIOD_SURF");
		s_on = (e && *e == '0') ? 0 : 1;
		const char* w = getenv("BOB_PERIOD_SURF_W");
		if (w && *w) { float v = (float)atof(w); if (v > 0.1f && v < 8.f) s_w = v; }
		const char* g = getenv("BOB_PERIOD_SURF_GROYNES");
		s_groyne = (g && *g == '0') ? 0 : 1;
		const char* t = getenv("BOB_TRACE_PERIOD");
		s_trace = (t && *t && *t != '0') ? 1 : 0;
	}
	return s_on;
}

int bob_sf_tile_begin(int rezTexture)
{
	s_tile = 0; s_lines = s_segs = s_nq = 0; s_ne = s_chains = s_ponds = s_narrow = s_drawn = s_groynes = 0; s_gacc = 0.f;
	if (!sf_on() || rezTexture >= 6 || !bob_pg_enabled()) return 0;
	s_far = rezTexture >= 4;
	s_tile = 1;
	return 1;
}

static void add_quad(const float* a0, const float* b0, const float* b1, const float* a1, int band)
{
	if (s_nq >= SF_MAXQ) return;
	float* q = s_q[s_nq];
	q[0] = a0[0]; q[1] = a0[1]; q[2] = b0[0]; q[3] = b0[1];
	q[4] = b1[0]; q[5] = b1[1]; q[6] = a1[0]; q[7] = a1[1];
	float area = 0.f;
	for (int k = 0; k < 4; k++) { const int j = (k + 1) & 3; area += q[2*k] * q[2*j+1] - q[2*j] * q[2*k+1]; }
	if (area > 0.f) {
		float t0 = q[2], t1 = q[3]; q[2] = q[6]; q[3] = q[7]; q[6] = t0; q[7] = t1;
	}
	s_qb[s_nq++] = (unsigned char)band;
}

static float sf_noise(float x, float y)
{
	const float wx = float(s_bx) * 256.f + x, wy = float(s_bz) * 256.f + y;
	unsigned int h = (unsigned int)(int)(wx * 0.5f) * 73856093u ^ (unsigned int)(int)(wy * 0.5f) * 19349663u;
	h ^= h >> 13; h *= 0x5bd1e995u; h ^= h >> 15;
	return float(h & 0xFFFF) / 65535.f;
}

static const float k_off[3][4] = { { 0.f, 0.f, 1.5f, 3.f }, { 0.f, 0.f, 1.5f, 3.f }, { 0.f, 0.f, 0.f, 2.f } };

static void do_line(const float* p, int n, int closed, const unsigned char* kind)
{
	if (n < 2) return;
	enum { MAXP = 512 };
	if (n > MAXP) n = MAXP;
	float nx[MAXP], ny[MAXP];
	const int ns = closed ? n : n - 1;
	for (int i = 0; i < ns; i++) {
		const int j = (i + 1) % n;
		float dx = p[2*j] - p[2*i], dy = p[2*j+1] - p[2*i+1];
		float l = sqrtf(dx*dx + dy*dy);
		if (l < 1e-3f) { nx[i] = ny[i] = 0.f; continue; }
		nx[i] = -dy / l; ny[i] = dx / l;
	}
	s_lines++;
	float mx[MAXP], my[MAXP];
	for (int j = 0; j < n; j++) {
		const int sp = j > 0 ? j - 1 : (closed ? ns - 1 : -1), sn = j < ns ? j : -1;
		float ax = 0.f, ay = 0.f;
		if (sp >= 0) { ax += nx[sp]; ay += ny[sp]; }
		if (sn >= 0) { ax += nx[sn]; ay += ny[sn]; }
		float l = sqrtf(ax*ax + ay*ay);
		if (l < 1e-3f) { mx[j] = my[j] = 0.f; continue; }
		ax /= l; ay /= l;
		const int s = sn >= 0 ? sn : sp;
		float c = ax*nx[s] + ay*ny[s];
		if (c < 0.5f) c = 0.5f;
		mx[j] = ax / c; my[j] = ay / c;
	}
	float fv[MAXP];
	for (int j = 0; j < n; j++) fv[j] = 0.6f + 0.8f * sf_noise(p[2*j], p[2*j+1]);
	for (int i = 0; i < ns; i++) {
		if (nx[i] == 0.f && ny[i] == 0.f) continue;
		const int j = (i + 1) % n;
		static const float k_far[4] = { 0.f, 0.f, 0.f, 3.f };
		const float* o = s_far ? k_far : k_off[kind[i] < 3 ? kind[i] : 0];
		s_segs++;
		for (int b = 0; b < 3; b++) {
			if (o[b+1] <= o[b]) continue;
			const float oi0 = o[b] * s_w, oj0 = o[b] * s_w;
			float oi1 = o[b+1] * s_w, oj1 = o[b+1] * s_w;
			if (b == 2) { oi1 = (o[2] + (o[3] - o[2]) * fv[i]) * s_w; oj1 = (o[2] + (o[3] - o[2]) * fv[j]) * s_w; }
			const float a0[2] = { p[2*i] + oi0*mx[i], p[2*i+1] + oi0*my[i] };
			const float b0[2] = { p[2*j] + oj0*mx[j], p[2*j+1] + oj0*my[j] };
			const float b1[2] = { p[2*j] + oj1*mx[j], p[2*j+1] + oj1*my[j] };
			const float a1[2] = { p[2*i] + oi1*mx[i], p[2*i+1] + oi1*my[i] };
			add_quad(a0, b0, b1, a1, b);
		}
		if (kind[i] < 2 && s_groyne && !s_far) {
			const float sx = p[2*j] - p[2*i], sy = p[2*j+1] - p[2*i+1], sl = sqrtf(sx*sx + sy*sy);
			float at = s_gacc;
			s_gacc += sl;
			for (float d = float(SF_GROYNE) - at; d < sl; d += float(SF_GROYNE)) {
				if (d < 0.f) continue;
				const float t = d / sl, cx = p[2*i] + sx * t, cy = p[2*i+1] + sy * t;
				const float ux = sx / sl * 0.75f, uy = sy / sl * 0.75f;
				const float gl = (2.5f + 7.5f * sf_noise(cx + 3.f, cy + 7.f)) * s_w;
				const float qx = nx[i], qy = ny[i];
				const float g0[2] = { cx - ux - qx, cy - uy - qy }, g1[2] = { cx + ux - qx, cy + uy - qy };
				const float g2[2] = { cx + ux + qx * gl, cy + uy + qy * gl }, g3[2] = { cx - ux + qx * gl, cy - uy + qy * gl };
				add_quad(g0, g1, g2, g3, 3);
				s_groynes++;
			}
			if (s_gacc >= float(SF_GROYNE)) s_gacc = fmodf(s_gacc, float(SF_GROYNE));
		}
	}
}

static inline void mark(int a, int b, unsigned char bit, unsigned char kind)
{
	const int k = a < b ? a * 256 + b : b * 256 + a;
	if (bit == 4 && kind > s_eland[k]) s_eland[k] = kind;
	if (!s_ecnt[k]) { if (s_nk < SF_MAXE * 4) s_ekey[s_nk++] = (unsigned short)k; else s_kover = 1; }
	if (bit == 1 && (s_ecnt[k] & 1)) s_ecnt[k] |= 2; else s_ecnt[k] |= bit;
}

int bob_sf_build(const int* xy, int npts, const unsigned char* polys, int npolys)
{
	if (!s_tile) return 0;
	const unsigned char* q = polys;
	for (int pi = 0; pi < npolys; pi++) {
		const unsigned char at = *q++;
		int fc = *q++;
		const int t = at < SF_RT_LOWEST ? (at & 0x1F) : -1;
		while (fc--) {
			const int n = 2 + *q++;
			if (t != SF_AT_STREAM)
				for (int k = 0; k < n; k++) {
					const int a = q[k], b = q[(k + 1) % n];
					if (a != b) mark(a, b, t == SF_AT_SEA ? 1 : 4, t == SF_AT_CHALK ? 2 : t == SF_AT_SAND ? 1 : 0);
				}
			q += n;
		}
	}
	q = polys;
	for (int pi = 0; pi < npolys; pi++) {
		const unsigned char at = *q++;
		int fc = *q++;
		const bool sea = at < SF_RT_LOWEST && (at & 0x1F) == SF_AT_SEA;
		while (fc--) {
			const int n = 2 + *q++;
			if (sea && n >= 3) {
				float cx = 0.f, cy = 0.f;
				for (int k = 0; k < n; k++) { cx += float(xy[2*q[k]]); cy += float(xy[2*q[k]+1]); }
				cx /= float(n); cy /= float(n);
				for (int k = 0; k < n && s_ne < SF_MAXE; k++) {
					int a = q[k], b = q[(k + 1) % n];
					if (a == b || a >= npts || b >= npts) continue;
					const int key = a < b ? a * 256 + b : b * 256 + a;
					if (s_ecnt[key] != (1 | 4)) continue;
					const float ex = float(xy[2*b] - xy[2*a]), ey = float(xy[2*b+1] - xy[2*a+1]);
					if ((cx - float(xy[2*a])) * ey - (cy - float(xy[2*a+1])) * ex > 0.f) { int t = a; a = b; b = t; }
					s_ea[s_ne] = a; s_eb[s_ne] = b; s_eused[s_ne] = 0; s_ek[s_ne] = s_eland[key]; s_ne++;
				}
			}
			q += n;
		}
	}
	s_ntri = 0;
	q = polys;
	for (int pi = 0; pi < npolys; pi++) {
		const unsigned char at = *q++;
		int fc = *q++;
		const bool sea = at < SF_RT_LOWEST && (at & 0x1F) == SF_AT_SEA;
		while (fc--) {
			const int n = 2 + *q++;
			if (sea)
				for (int k = 1; k + 1 < n && s_ntri < SF_MAXTRI; k++) {
					const int v0 = q[0], v1 = q[k], v2 = q[k+1];
					if (v0 >= npts || v1 >= npts || v2 >= npts) continue;
					float* t = s_tri[s_ntri++];
					t[0] = float(xy[2*v0]); t[1] = float(xy[2*v0+1]); t[2] = float(xy[2*v1]); t[3] = float(xy[2*v1+1]);
					t[4] = float(xy[2*v2]); t[5] = float(xy[2*v2+1]);
				}
			q += n;
		}
	}
	{
		int w = 0;
		for (int e = 0; e < s_ne; e++) {
			const float ax = float(xy[2*s_ea[e]]), ay = float(xy[2*s_ea[e]+1]), bx = float(xy[2*s_eb[e]]), by = float(xy[2*s_eb[e]+1]);
			const float dx = bx - ax, dy = by - ay, l = sqrtf(dx*dx + dy*dy);
			bool open = l > 1e-3f;
			for (int d = 10; open && d <= SF_OPEN; d += 10) {
				const float px = 0.5f * (ax + bx) - dy / l * float(d), py = 0.5f * (ay + by) + dx / l * float(d);
				if (px < 0.f || px > 256.f || py < 0.f || py > 256.f) { open = d > 30; break; }
				open = in_sea(px, py) != 0;
			}
			if (!open) { s_narrow++; continue; }
			s_ea[w] = s_ea[e]; s_eb[w] = s_eb[e]; s_ek[w] = s_ek[e]; s_eused[w] = 0; w++;
		}
		s_ne = w;
	}
	if (s_kover) { memset(s_ecnt, 0, sizeof s_ecnt); memset(s_eland, 0, sizeof s_eland); }
	else for (int i = 0; i < s_nk; i++) s_ecnt[s_ekey[i]] = s_eland[s_ekey[i]] = 0;
	s_nk = 0; s_kover = 0;
	float pts[2 * 512];
	unsigned char kinds[512];
	bob_pg_block(&s_bx, &s_bz);
	for (int pass = 0; pass < 2; pass++)
		for (int e0 = 0; e0 < s_ne; e0++) {
			if (s_eused[e0]) continue;
			if (pass == 0) {
				bool fed = false;
				for (int f = 0; f < s_ne && !fed; f++) fed = !s_eused[f] && s_eb[f] == s_ea[e0];
				if (fed) continue;
			}
			int m = 0, e = e0;
			const int start = s_ea[e0];
			pts[2*m] = float(xy[2*start]); pts[2*m+1] = float(xy[2*start+1]); m++;
			bool closed = false;
			while (e >= 0 && m < 512) {
				s_eused[e] = 1;
				kinds[m - 1] = s_ek[e];
				const int v = s_eb[e];
				if (v == start) { closed = true; break; }
				pts[2*m] = float(xy[2*v]); pts[2*m+1] = float(xy[2*v+1]); m++;
				int nxt = -1;
				for (int f = 0; f < s_ne; f++) if (!s_eused[f] && s_ea[f] == v) { nxt = f; break; }
				e = nxt;
			}
			s_chains++;
			if (closed) {
				float a2 = 0.f;
				for (int k = 0; k < m; k++) { const int j = (k + 1) % m; a2 += pts[2*k] * pts[2*j+1] - pts[2*j] * pts[2*k+1]; }
				if (fabsf(a2) < 2.f * 4096.f) { s_ponds++; continue; }
			}
			do_line(pts, m, closed ? 1 : 0, kinds);
		}
	return s_nq;
}

const float* bob_sf_quad(int i, int* band)
{
	s_drawn = 1;
	if (i < 0 || i >= s_nq) { *band = 0; return s_q[0]; }
	*band = s_qb[i];
	return s_q[i];
}

void bob_sf_image(unsigned char* body, unsigned char* pal, unsigned char* alpha, int w, int h)
{
	if (alpha) memset(alpha, 255, (size_t)w * h);
	static const unsigned char rgb[4][3] = { { 222, 214, 186 }, { 176, 168, 140 }, { 238, 240, 234 }, { 74, 66, 56 } };
	memset(pal, 0, 768);
	memcpy(pal, rgb[0], 3);
	for (int b = 0; b < 4; b++) memcpy(pal + 3*(b + 1), rgb[b], 3);
	for (int y = 0; y < h; y++) {
		int b = y / 4; if (b > 3) b = 3;
		memset(body + y * w, b + 1, (size_t)w);
	}
}

void bob_sf_tile_end(void)
{
	if (s_tile && s_trace && (s_ne || s_narrow)) {
		int bx = -1, bz = -1;
		bob_pg_block(&bx, &bz);
		fprintf(stderr, "[psurf] b=%d,%d shore_edges=%d narrow_water_edges=%d shore_lines=%d ponds_skipped=%d segs=%d groynes=%d quads_drawn=%d\n",
		        bx, bz, s_ne, s_narrow, s_lines, s_ponds, s_segs, s_groynes, s_drawn ? s_nq : 0);
	}
	s_tile = 0;
}

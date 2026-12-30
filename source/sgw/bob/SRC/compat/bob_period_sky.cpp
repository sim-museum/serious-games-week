// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "bob_period_sky.h"
#include "bob_weather.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <math.h>


static int s_tint = -1, s_trace = 0;

static void psky_init(void)
{
	if (s_tint >= 0) return;
	const char* e = getenv("BOB_PERIOD_SKY_TINT");
	s_tint = (e && *e == '0') ? 0 : 1;
	const char* t = getenv("BOB_TRACE_PERIOD");
	s_trace = (t && *t && *t != '0') ? 1 : 0;
	if (s_trace)
		fprintf(stderr, "[psky] tint %s\n", s_tint ? "on" : "off (BOB_PERIOD_SKY_TINT=0)");
}

static inline float lum3(const float* c) { return 0.30f * c[0] + 0.59f * c[1] + 0.11f * c[2]; }
static inline float clamp255(float x) { return x < 0.f ? 0.f : x > 255.f ? 255.f : x; }

static void get3(const unsigned short* p, float* c) { for (int i = 0; i < 3; i++) c[i] = float(p[i] >> 8); }
static void put3(unsigned short* p, const float* c)
{
	for (int i = 0; i < 3; i++) p[i] = (unsigned short)((unsigned)(clamp255(c[i]) + 0.5f) << 8);
}

static void toward(float* c, const float* pale, float m, float bright)
{
	const float k = bright * lum3(c) / lum3(pale);
	for (int i = 0; i < 3; i++) c[i] = clamp255(c[i] + m * (pale[i] * k - c[i]));
}


static unsigned long s_lastGameFog = 0, s_lastGlFog = 0;
static unsigned short* s_p[5];
static unsigned short s_game[5][3], s_tinted[5][3];
static int s_active = 0;

int bob_psky_tint_begin(unsigned short* deepest, unsigned short* otherSun, unsigned short* otherShade,
                        unsigned short* horizSun, unsigned short* horizShade,
                        const unsigned short* fogSun, const unsigned short* fogShade)
{
	psky_init();
	s_active = 0;
	if (!s_tint || !deepest || !otherSun || !otherShade || !horizSun || !horizShade || !fogSun || !fogShade) return 0;
	s_p[0] = deepest; s_p[1] = otherSun; s_p[2] = otherShade; s_p[3] = horizSun; s_p[4] = horizShade;
	for (int i = 0; i < 5; i++) memcpy(s_game[i], s_p[i], sizeof s_game[i]);

	float fs[3], fh[3], d[3], os[3], oh[3];
	get3(fogSun, fs); get3(fogShade, fh); get3(deepest, d);
	if (s_lastGameFog && s_lastGlFog) {
		const float h[3] = { float((s_lastGlFog >> 16) & 255), float((s_lastGlFog >> 8) & 255), float(s_lastGlFog & 255) };
		for (int i = 0; i < 3; i++) { fs[i] = h[i]; fh[i] = h[i]; }
	}
	put3(horizSun, fs); put3(horizShade, fh);
	static const float rim[3] = { 196.f, 214.f, 238.f };
	int wk = bob_wx_on() ? bob_wx_frame_kind() : -1;
	static const float k_rim[BOB_WX_KINDS]  = { 0.45f, 0.80f, 0.80f, 0.95f, 0.95f, 0.90f, 0.90f };
	static const float k_grey[BOB_WX_KINDS] = { 0.0f, 0.0f, 0.15f, 0.25f, 0.35f, 0.75f, 0.90f };
	static const float k_dim[BOB_WX_KINDS]  = { 1.0f, 1.0f, 0.98f, 1.0f, 1.0f, 0.92f, 0.80f };
	const float rimM = wk >= 0 ? k_rim[wk] : 0.80f;
	get3(otherSun, os); toward(os, rim, rimM, 1.24f);
	get3(otherShade, oh); toward(oh, rim, rimM * 0.875f, 1.15f);
	{
		float bs[3], bh[3];
		for (int i = 0; i < 3; i++) { bs[i] = 0.5f * (fs[i] + os[i]); bh[i] = 0.5f * (fh[i] + oh[i]); }
		put3(otherSun, bs); put3(otherShade, bh);
	}
	{
		static const float zen[3] = { 0.52f, 0.70f, 0.96f }, zenClear[3] = { 0.42f, 0.62f, 0.98f };
		const float* z = wk == BOB_WX_CLEAR ? zenClear : zen;
		const float a = wk == BOB_WX_CLEAR ? 0.85f : 0.75f;
		for (int i = 0; i < 3; i++) d[i] = clamp255(d[i] + a * (os[i] * z[i] - d[i]));
	}
	if (wk >= 0 && k_grey[wk] > 0.f) {
		static const float grey[3] = { 200.f, 202.f, 204.f };
		toward(d, grey, k_grey[wk], k_dim[wk]);
		float bs[3], bh[3]; get3(otherSun, bs); get3(otherShade, bh);
		toward(bs, grey, k_grey[wk], k_dim[wk]); toward(bh, grey, k_grey[wk], k_dim[wk]);
		put3(otherSun, bs); put3(otherShade, bh);
	}
	put3(deepest, d);

	for (int i = 0; i < 5; i++) memcpy(s_tinted[i], s_p[i], sizeof s_tinted[i]);
	s_active = 1;

	if (s_trace) {
		static unsigned short last[5][3]; static int nt = 0;
		if (nt < 12 && memcmp(last, s_game, sizeof last) != 0) {
			nt++; memcpy(last, s_game, sizeof last);
			static const char* nm[5] = { "deepest", "otherSun", "otherShade", "horizSun", "horizShade" };
			fprintf(stderr, "[psky] fogSun=%d,%d,%d fogShade=%d,%d,%d", fogSun[0] >> 8, fogSun[1] >> 8, fogSun[2] >> 8,
			        fogShade[0] >> 8, fogShade[1] >> 8, fogShade[2] >> 8);
			for (int i = 0; i < 5; i++)
				fprintf(stderr, " %s=%d,%d,%d->%d,%d,%d", nm[i], s_game[i][0] >> 8, s_game[i][1] >> 8, s_game[i][2] >> 8,
				        s_tinted[i][0] >> 8, s_tinted[i][1] >> 8, s_tinted[i][2] >> 8);
			fprintf(stderr, "\n");
		}
	}
	return 1;
}

void bob_psky_tint_end(void)
{
	if (!s_active) return;
	s_active = 0;
	for (int i = 0; i < 5; i++)
		if (memcmp(s_p[i], s_tinted[i], sizeof s_tinted[i]) == 0) memcpy(s_p[i], s_game[i], sizeof s_game[i]);
}

extern "C" const void* bob_imagemap_ptr_of(long number);

static int s_clouds = -1;
static long s_cloudNums[16]; static int s_nCloudNums = 0;
#define PSKY_CLOUD_FILES "MSKMAP16/CLOUD2.X8,MASKMAP/CLOUD2.X8"
static char s_cloudFiles[256];
enum { PSKY_TEX = 256, PSKY_MAXSURF = 64, PSKY_VARIANTS = 4 };
static const void* s_surf[PSKY_MAXSURF]; static int s_surfVar[PSKY_MAXSURF];
static unsigned char* s_rgba[PSKY_VARIANTS];

static void clouds_init(void)
{
	if (s_clouds >= 0) return;
	psky_init();
	const char* e = getenv("BOB_PERIOD_CLOUDS");
	s_clouds = (e && *e == '0') ? 0 : 1;
	const char* l = getenv("BOB_PERIOD_CLOUD_FILES");
	snprintf(s_cloudFiles, sizeof s_cloudFiles, "%s", (l && *l) ? l : PSKY_CLOUD_FILES);
	if (s_trace) {
		fprintf(stderr, "[pcloud] %s files=%s\n", s_clouds ? "on" : "off (BOB_PERIOD_CLOUDS=0)", s_cloudFiles);
	}
}

static inline float hash01(unsigned x)
{
	x ^= x >> 16; x *= 0x7feb352du; x ^= x >> 15; x *= 0x846ca68bu; x ^= x >> 16;
	return float(x & 0xFFFFFFu) / 16777216.f;
}
static float vnoise(float x, float y, unsigned seed)
{
	const int xi = (int)(x < 0 ? x - 1 : x), yi = (int)(y < 0 ? y - 1 : y);
	const float fx = x - xi, fy = y - yi;
	const float ux = fx * fx * (3 - 2 * fx), uy = fy * fy * (3 - 2 * fy);
	#define H(a, b) hash01((unsigned)(a) * 73856093u ^ (unsigned)(b) * 19349663u ^ seed * 83492791u)
	const float a = H(xi, yi), b = H(xi + 1, yi), c = H(xi, yi + 1), d = H(xi + 1, yi + 1);
	#undef H
	return (a + (b - a) * ux) + ((c + (d - c) * ux) - (a + (b - a) * ux)) * uy;
}
static float fbm(float x, float y, unsigned seed)
{
	float s = 0.f, amp = 0.5f;
	for (int o = 0; o < 5; o++) { s += amp * vnoise(x, y, seed + o * 17u); x *= 2.03f; y *= 2.03f; amp *= 0.5f; }
	return s;
}
static inline float sstep(float a, float b, float x)
{
	float t = (x - a) / (b - a); t = t < 0.f ? 0.f : t > 1.f ? 1.f : t; return t * t * (3.f - 2.f * t);
}

static void make_puff(unsigned char* px, int N, int ox, int oy, int C, unsigned seed)
{
	struct Puff { float x, y, r; } P[9]; int np = 0;
	P[np++] = { 0.50f, 0.54f, 0.24f };
	const int nl = 5 + (int)(hash01(seed) * 4.f);
	for (int i = 0; i < nl && np < 9; i++) {
		const float ang = 6.2831853f * (i + hash01(seed + 3u * i) * 0.6f) / nl;
		float x = 0.50f + 0.20f * cosf(ang), y = 0.52f - 0.17f * sinf(ang);
		if (y > 0.60f) y = 0.60f;
		const float r = 0.12f + 0.08f * hash01(seed + 7u * i + 1u) + (y < 0.45f ? 0.03f : 0.f);
		P[np++] = { x, y, r };
	}
	float L[3] = { 0.40f, -0.80f, 0.45f };
	const float ll = sqrtf(L[0] * L[0] + L[1] * L[1] + L[2] * L[2]); for (int i = 0; i < 3; i++) L[i] /= ll;
	for (int j = 0; j < C; j++)
		for (int i = 0; i < C; i++) {
			const float x = (i + 0.5f) / C, y = (j + 0.5f) / C;
			const float nz = fbm(x * 6.f, y * 6.f, seed + 501u), nf = fbm(x * 20.f, y * 20.f, seed + 909u);
			float wsum = 0.f, dsum = 0.f, nx = 0.f, ny = 0.f, nzv = 0.f, best = -9.f;
			for (int k = 0; k < np; k++) {
				const float dx = (x - P[k].x) / P[k].r, dy = (y - P[k].y) / P[k].r;
				const float rr = dx * dx + dy * dy, d = 1.f - rr;
				if (d > best) best = d;
				const float w = expf(6.f * (d > -2.f ? d : -2.f));
				const float sz = rr < 1.f ? sqrtf(1.f - rr) : 0.f;
				wsum += w; dsum += w * d; nx += w * dx; ny += w * dy; nzv += w * sz;
			}
			const float field = (best + 0.15f * (dsum / wsum)) / 1.15f + 0.40f * (nz - 0.5f) + 0.20f * (nf - 0.5f);
			nx /= wsum; ny /= wsum; nzv /= wsum;
			const float ex = fabsf(x - 0.5f), ey = fabsf(y - 0.5f), e = ex > ey ? ex : ey;
			const float win = 1.f - sstep(0.40f, 0.48f, e);
			float a = sstep(0.0f, 0.25f, field) * win;
			const float nl2 = sqrtf(nx * nx + ny * ny + nzv * nzv) + 1e-6f;
			float lam = (nx * L[0] + ny * L[1] + nzv * L[2]) / nl2; lam = lam < 0.f ? 0.f : lam;
			const float hgt = sstep(0.72f, 0.28f, y);
			float lit = 0.05f + 0.55f * lam + 0.45f * hgt + 0.30f * (nf - 0.5f) + 0.12f * (nz - 0.5f);
			lit = lit < 0.f ? 0.f : lit > 1.f ? 1.f : lit;
			lit = powf(lit, 0.7f);
			const float sun[3] = { 255.f, 253.f, 247.f }, shd[3] = { 150.f, 158.f, 174.f };
			unsigned char* o = px + ((size_t)(oy + j) * N + (ox + i)) * 4;
			for (int c = 0; c < 3; c++) o[c] = (unsigned char)clamp255(shd[c] + (sun[c] - shd[c]) * lit + 0.5f);
			a = a * (0.78f + 0.22f * sstep(0.05f, 0.5f, field));
			o[3] = (unsigned char)clamp255(a * 255.f + 0.5f);
		}
}
static void make_puff_soft(unsigned char* px, int N, int ox, int oy, int C, unsigned seed)
{
	struct Puff { float x, y, r; } P[10]; int np = 0;
	P[np++] = { 0.50f, 0.52f, 0.30f };
	const int nl = 6 + (int)(hash01(seed) * 4.f);
	for (int i = 0; i < nl && np < 10; i++) {
		const float ang = 6.2831853f * (i + hash01(seed + 3u * i) * 0.6f) / nl;
		float x = 0.50f + 0.24f * cosf(ang), y = 0.50f - 0.19f * sinf(ang);
		if (y > 0.62f) y = 0.62f;
		const float r = 0.15f + 0.09f * hash01(seed + 7u * i + 1u);
		P[np++] = { x, y, r };
	}
	float L[3] = { 0.40f, -0.80f, 0.45f };
	const float ll = sqrtf(L[0] * L[0] + L[1] * L[1] + L[2] * L[2]); for (int i = 0; i < 3; i++) L[i] /= ll;
	const float peak = 196.f / 255.f;
	for (int j = 0; j < C; j++)
		for (int i = 0; i < C; i++) {
			const float x0 = (i + 0.5f) / C, y0 = (j + 0.5f) / C;
			const float x = x0 + 0.10f * (fbm(x0 * 4.f, y0 * 4.f, seed + 11u) - 0.5f) * 2.f;
			const float y = y0 + 0.10f * (fbm(x0 * 4.f, y0 * 4.f, seed + 23u) - 0.5f) * 2.f;
			const float nz = fbm(x0 * 6.f, y0 * 6.f, seed + 501u), nf = fbm(x0 * 20.f, y0 * 20.f, seed + 909u);
			const float bil = fbm(x0 * 10.f, y0 * 10.f, seed + 77u);
			float wsum = 0.f, dsum = 0.f, nx = 0.f, ny = 0.f, nzv = 0.f, best = -9.f;
			for (int k = 0; k < np; k++) {
				const float dx = (x - P[k].x) / P[k].r, dy = (y - P[k].y) / P[k].r;
				const float rr = dx * dx + dy * dy, d = 1.f - rr;
				if (d > best) best = d;
				const float w = expf(4.f * (d > -2.f ? d : -2.f));
				const float sz = rr < 1.f ? sqrtf(1.f - rr) : 0.f;
				wsum += w; dsum += w * d; nx += w * dx; ny += w * dy; nzv += w * sz;
			}
			const float field = (best + 0.3f * (dsum / wsum)) / 1.3f + 0.45f * (nz - 0.5f) + 0.25f * (nf - 0.5f);
			nx /= wsum; ny /= wsum; nzv /= wsum;
			const float ex = fabsf(x0 - 0.5f), ey = fabsf(y0 - 0.5f), e = ex > ey ? ex : ey;
			const float win = 1.f - sstep(0.34f, 0.49f, e);
			float dens = sstep(-0.80f, 1.20f, field);
			dens *= 0.30f + 0.85f * bil;
			const float rim = 1.f - sstep(0.05f, 0.55f, dens);
			dens *= 1.f - rim * (0.85f - 0.85f * nf);
			dens = dens < 0.f ? 0.f : dens > 1.f ? 1.f : dens;
			const float a = dens * peak * win;
			const float nl2 = sqrtf(nx * nx + ny * ny + nzv * nzv) + 1e-6f;
			float lam = (nx * L[0] + ny * L[1] + nzv * L[2]) / nl2; lam = lam < 0.f ? 0.f : lam;
			const float hgt = sstep(0.75f, 0.25f, y0);
			float lit = 0.20f + 0.40f * lam + 0.40f * hgt + 0.20f * (bil - 0.5f) + 0.10f * (nf - 0.5f);
			lit += 0.35f * (1.f - dens);
			lit = lit < 0.f ? 0.f : lit > 1.f ? 1.f : lit;
			const float sun[3] = { 255.f, 254.f, 250.f }, shd[3] = { 192.f, 199.f, 212.f };
			unsigned char* o = px + ((size_t)(oy + j) * N + (ox + i)) * 4;
			for (int c = 0; c < 3; c++) o[c] = (unsigned char)clamp255(shd[c] + (sun[c] - shd[c]) * lit + 0.5f);
			o[3] = (unsigned char)clamp255(a * 255.f + 0.5f);
		}
}
static int s_soft = -1;
static unsigned char* make_cumulus(int v)
{
	const int N = PSKY_TEX, C = N / 2;
	unsigned char* px = (unsigned char*)calloc((size_t)N * N, 4);
	if (!px) return 0;
	if (s_soft < 0) {
		const char* e = getenv("BOB_PERIOD_CLOUDS_SOFT");
		s_soft = (e && *e == '0') ? 0 : 1;
		if (s_trace) fprintf(stderr, "[pcloud] puff %s\n", s_soft ? "soft vapour (default)" : "solid 12-09 (BOB_PERIOD_CLOUDS_SOFT=0)");
	}
	for (int q = 0; q < 4; q++) {
		const unsigned seed = 1940u + 13u * (unsigned)q + 101u * (unsigned)v;
		if (s_soft) make_puff_soft(px, N, (q & 1) * C, (q >> 1) * C, C, seed);
		else        make_puff(px, N, (q & 1) * C, (q >> 1) * C, C, seed);
	}
	return px;
}

void bob_psky_imagemap_loaded(long number, const char* path)
{
	clouds_init();
	if (!s_clouds || !path || s_nCloudNums >= 16) return;
	char up[512]; size_t n = 0;
	for (const char* c = path; *c && n + 1 < sizeof up; c++) up[n++] = (*c == '\\') ? '/' : (char)((*c >= 'a' && *c <= 'z') ? *c - 32 : *c);
	up[n] = 0;
	const char* tail = up + n; int slashes = 0;
	while (tail > up) { if (tail[-1] == '/' && ++slashes == 2) break; tail--; }
	char list[256]; snprintf(list, sizeof list, "%s", s_cloudFiles);
	for (char* t = strtok(list, ","); t; t = strtok(0, ",")) {
		for (char* c = t; *c; c++) if (*c >= 'a' && *c <= 'z') *c -= 32;
		if (strcmp(tail, t) == 0) {
			for (int i = 0; i < s_nCloudNums; i++) if (s_cloudNums[i] == number) return;
			s_cloudNums[s_nCloudNums++] = number;
			if (s_trace) fprintf(stderr, "[pcloud] cloud image 0x%04lx = %s\n", number, path);
			return;
		}
	}
}

int bob_psky_cloud_map(const void* mapdesc, const void* surface)
{
	clouds_init();
	if (!surface) return 0;
	int var = -1;
	if (s_clouds && mapdesc)
		for (int i = 0; i < s_nCloudNums; i++)
			if (bob_imagemap_ptr_of(s_cloudNums[i]) == mapdesc) { var = i % PSKY_VARIANTS; break; }
	int slot = -1, freeSlot = -1;
	for (int i = 0; i < PSKY_MAXSURF; i++) {
		if (s_surf[i] == surface) { slot = i; break; }
		if (!s_surf[i] && freeSlot < 0) freeSlot = i;
	}
	if (var < 0) { if (slot >= 0) s_surf[slot] = 0; return 0; }
	if (slot < 0) slot = freeSlot;
	if (slot < 0) return 0;
	s_surf[slot] = surface; s_surfVar[slot] = var;
	if (s_trace) { static int nt = 0; if (nt++ < 16) fprintf(stderr, "[pcloud] map %p -> surface %p variant %d\n", mapdesc, surface, var); }
	return 1;
}

const unsigned char* bob_psky_cloud_rgba(const void* surface, int* w, int* h)
{
	if (s_clouds <= 0 || !surface) return 0;
	for (int i = 0; i < PSKY_MAXSURF; i++)
		if (s_surf[i] == surface) {
			const int v = s_surfVar[i];
			if (!s_rgba[v]) s_rgba[v] = make_cumulus(v);
			if (!s_rgba[v]) return 0;
			*w = PSKY_TEX; *h = PSKY_TEX;
			return s_rgba[v];
		}
	return 0;
}

void bob_psky_surface_gone(const void* surface)
{
	for (int i = 0; i < PSKY_MAXSURF; i++) if (s_surf[i] == surface) s_surf[i] = 0;
}

static unsigned char* s_vcopy = 0; static size_t s_vcap = 0;

static int on_fog_segment(unsigned int c, unsigned long gf, unsigned long nf)
{
	const int cv[3] = { int((c >> 16) & 255), int((c >> 8) & 255), int(c & 255) };
	const int g[3] = { int((gf >> 16) & 255), int((gf >> 8) & 255), int(gf & 255) };
	const int n[3] = { int((nf >> 16) & 255), int((nf >> 8) & 255), int(nf & 255) };
	int d2 = 0, dot = 0;
	for (int i = 0; i < 3; i++) { const int d = n[i] - g[i]; d2 += d * d; dot += (cv[i] - g[i]) * d; }
	if (d2 == 0) return 0;
	float t = float(dot) / float(d2); if (t < 0.f) t = 0.f; if (t > 1.f) t = 1.f;
	for (int i = 0; i < 3; i++) { const float p = g[i] + t * (n[i] - g[i]); if (fabsf(cv[i] - p) > 3.f) return 0; }
	return 1;
}

const unsigned char* bob_psky_band_colours(const unsigned char* base, unsigned long nverts, int stride, int colOff,
                                           int fogOn, unsigned long gameFog, unsigned long glFog)
{
	psky_init();
	const unsigned long gf = gameFog & 0xFFFFFFul, nf = glFog & 0xFFFFFFul;
	if (gf && nf) { s_lastGameFog = gf; s_lastGlFog = nf; }
	if (!s_tint || fogOn || !base || stride <= 0 || nverts == 0 || gf == 0) return base;
	if (gf == nf) return base;
	unsigned long hit = 0;
	for (unsigned long i = 0; i < nverts; i++) {
		unsigned int c; memcpy(&c, base + i * (size_t)stride + colOff, 4);
		if (on_fog_segment(c, gf, nf)) { hit = 1; break; }
	}
	if (!hit) return base;
	const size_t need = (size_t)nverts * (size_t)stride;
	if (need > s_vcap) { unsigned char* n = (unsigned char*)realloc(s_vcopy, need); if (!n) return base; s_vcopy = n; s_vcap = need; }
	memcpy(s_vcopy, base, need);
	for (unsigned long i = 0; i < nverts; i++) {
		unsigned char* p = s_vcopy + i * (size_t)stride + colOff;
		unsigned int c; memcpy(&c, p, 4);
		if (on_fog_segment(c, gf, nf)) { c = (c & 0xFF000000u) | (unsigned int)nf; memcpy(p, &c, 4); }
	}
	if (s_trace) { static int nt = 0; if (nt++ < 4) fprintf(stderr, "[psky] band colour %06lx -> %06lx (%lu vertices)\n", gf, nf, nverts); }
	return s_vcopy;
}

unsigned long bob_psky_clear_colour(unsigned long col)
{
	psky_init();
	if (!s_tint || s_lastGameFog == 0 || s_lastGameFog == s_lastGlFog) return col;
	if ((col & 0xFFFFFFul) == s_lastGameFog) return (col & 0xFF000000ul) | s_lastGlFog;
	return col;
}

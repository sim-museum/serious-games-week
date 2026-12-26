// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "bob_period_sea.h"
#include "bob_period_ground.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <math.h>
#include <stdint.h>

enum { SE_OPEN = 60, SE_RT_LOWEST = 128, SE_AT_SEA = 20, SE_AT_STREAM = 21, SE_MAXF = 2048, SE_MAXTRI = 4096, SE_MAXK = 16384 };
enum { NBLK = 512, CELLS = 32 };

static int s_on = -1, s_trace = 0, s_tile = 0;
static int s_gbx = -1, s_gbz = -1;
static int s_nf = 0, s_narrowFans = 0, s_shore = 0, s_shoreOpen = 0, s_seaFans = 0;

static FILE* s_f = NULL;
static uint32_t* s_idx = NULL;
static uint32_t s_dataOff = 0, s_unit = 20;
static unsigned char** s_blk = NULL;
static unsigned char s_zero[CELLS * CELLS];

static int se_open_file(void)
{
	char path[1024];
	const char* e = getenv("BOB_PERIOD_SEA_FILE");
	if (e && *e) snprintf(path, sizeof(path), "%s", e);
	else {
		const char* g = getenv("BOB_PERIOD_GROUND_FILE");
		if (!g || !*g) g = "Landscap/bobluc1.bin";
		snprintf(path, sizeof(path), "%s", g);
		char* sl = strrchr(path, '/');
		if (sl) snprintf(sl + 1, sizeof(path) - (size_t)(sl + 1 - path), "bobsea1.bin");
		else snprintf(path, sizeof(path), "bobsea1.bin");
	}
	s_f = fopen(path, "rb");
	if (!s_f) { fprintf(stderr, "[psea] cannot open %s: the game's own sea stays\n", path); return 0; }
	unsigned char h[64];
	uint32_t v[8];
	if (fread(h, 1, 64, s_f) != 64 || memcmp(h, "BOBSEA1\0", 8) != 0) {
		fprintf(stderr, "[psea] %s is not a BOBSEA1 file\n", path); fclose(s_f); s_f = NULL; return 0;
	}
	memcpy(v, h + 8, sizeof(v));
	if (v[0] != 1 || v[1] != NBLK || v[2] != NBLK || v[3] != CELLS || v[4] == 0) {
		fprintf(stderr, "[psea] %s: unsupported header\n", path); fclose(s_f); s_f = NULL; return 0;
	}
	s_unit = v[4]; s_dataOff = v[6];
	s_idx = (uint32_t*)malloc(sizeof(uint32_t) * 2 * NBLK * NBLK);
	s_blk = (unsigned char**)calloc((size_t)NBLK * NBLK, sizeof(unsigned char*));
	if (!s_idx || !s_blk || fseek(s_f, (long)v[5], SEEK_SET) != 0 ||
	    fread(s_idx, sizeof(uint32_t), 2 * NBLK * NBLK, s_f) != (size_t)(2 * NBLK * NBLK)) {
		fprintf(stderr, "[psea] %s: index unreadable\n", path);
		free(s_idx); s_idx = NULL; free(s_blk); s_blk = NULL; fclose(s_f); s_f = NULL; return 0;
	}
	fprintf(stderr, "[psea] %s: open sea depth data, %u m units\n", path, s_unit);
	return 1;
}

static const unsigned char* se_block(int bx, int bz)
{
	if (bx < 0 || bz < 0 || bx >= NBLK || bz >= NBLK) return s_zero;
	const int k = bz * NBLK + bx;
	if (s_blk[k]) return s_blk[k];
	const uint32_t off = s_idx[2 * k], w = s_idx[2 * k + 1], kind = w >> 24;
	unsigned char* b = (unsigned char*)malloc(CELLS * CELLS);
	if (!b) return s_zero;
	if (kind == 1) memset(b, (int)(w & 0xFF), CELLS * CELLS);
	else if (kind == 2) {
		const uint32_t zlen = w & 0xFFFFFF;
		unsigned char* z = (unsigned char*)malloc(zlen ? zlen : 1);
		const bool ok = z && fseek(s_f, (long)(s_dataOff + off), SEEK_SET) == 0 && fread(z, 1, zlen, s_f) == zlen &&
		                bob_pg_inflate(z, zlen, b, CELLS * CELLS) == CELLS * CELLS;
		free(z);
		if (!ok) memset(b, 0, CELLS * CELLS);
	} else memset(b, 0, CELLS * CELLS);
	s_blk[k] = b;
	return b;
}

static int s_fileTried = 0;
static inline int se_cell_water(int bx, int bz, int ci, int cj)
{
	bx += ci >= 0 ? ci / CELLS : -((CELLS - 1 - ci) / CELLS); ci = ((ci % CELLS) + CELLS) % CELLS;
	bz += cj >= 0 ? cj / CELLS : -((CELLS - 1 - cj) / CELLS); cj = ((cj % CELLS) + CELLS) % CELLS;
	return se_block(bx, bz)[cj * CELLS + ci] != 0;
}
double bob_sea_water_at(int bx, int bz, int i, int j)
{
	if (!s_idx) {
		if (s_fileTried) return -1.0;
		s_fileTried = 1;
		if (!se_open_file()) return -1.0;
	}
	const double gx = (double(i) + 0.5 - 4.0) / 8.0, gy = (double(j) + 0.5 - 4.0) / 8.0;
	const int ix = (int)floor(gx), iy = (int)floor(gy);
	const double fx = gx - ix, fy = gy - iy;
	const int a = se_cell_water(bx, bz, ix, iy), b = se_cell_water(bx, bz, ix + 1, iy);
	const int c = se_cell_water(bx, bz, ix, iy + 1), d = se_cell_water(bx, bz, ix + 1, iy + 1);
	return (a * (1.0 - fx) + b * fx) * (1.0 - fy) + (c * (1.0 - fx) + d * fx) * fy;
}

static int se_on(void)
{
	if (s_on < 0) {
		const char* e = getenv("BOB_PERIOD_SEA");
		s_on = (e && *e == '0') ? 0 : 1;
		const char* t = getenv("BOB_TRACE_PERIOD");
		s_trace = (t && *t && *t != '0') ? 1 : 0;
		if (s_on && !s_idx && !se_open_file()) s_on = 0;
	}
	return s_on;
}

int bob_sea_tile_begin(int rezTexture)
{
	(void)rezTexture;
	s_tile = 0; s_nf = s_narrowFans = s_shore = s_shoreOpen = s_seaFans = 0; s_gbx = s_gbz = -1;
	if (!bob_pg_enabled() || !se_on()) return 0;
	s_tile = 1;
	return 1;
}

static unsigned char s_ecnt[256 * 256];
static short s_efan[256 * 256][2];
static unsigned short s_ekey[SE_MAXK];
static int s_nk = 0, s_kover = 0;
static const unsigned char* s_fp[SE_MAXF];
static int s_fn[SE_MAXF];
static unsigned char s_fs[SE_MAXF];
static short s_fpoly[SE_MAXF];
enum { SE_MAXP = 4096 };
static unsigned char s_popen[SE_MAXP];
static float s_tri[SE_MAXTRI][6];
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

static inline void mark(int a, int b, unsigned char bit, int fan)
{
	const int k = a < b ? a * 256 + b : b * 256 + a;
	if (!s_ecnt[k]) {
		if (s_nk < SE_MAXK) s_ekey[s_nk++] = (unsigned short)k; else s_kover = 1;
		s_efan[k][0] = s_efan[k][1] = -1;
	}
	if (bit == 1) {
		if (s_efan[k][0] < 0) s_efan[k][0] = (short)fan; else if (s_efan[k][1] < 0) s_efan[k][1] = (short)fan;
	}
	if (bit == 1 && (s_ecnt[k] & 1)) s_ecnt[k] |= 2; else s_ecnt[k] |= bit;
}

static inline uint32_t hash2(int32_t x, int32_t y)
{
	uint32_t h = (uint32_t)x * 0x8da6b343u ^ (uint32_t)y * 0xd8163841u;
	h ^= h >> 15; h *= 0x2c1b3c6du; h ^= h >> 12; h *= 0x297a2d39u; h ^= h >> 15;
	return h;
}
static float vnoise(double x, double y)
{
	const double fx0 = floor(x), fy0 = floor(y);
	const int32_t ix = (int32_t)fx0, iy = (int32_t)fy0;
	float fx = (float)(x - fx0), fy = (float)(y - fy0);
	fx = fx * fx * (3.f - 2.f * fx); fy = fy * fy * (3.f - 2.f * fy);
	const float a = float(hash2(ix, iy) & 0xFFFF), b = float(hash2(ix + 1, iy) & 0xFFFF);
	const float c = float(hash2(ix, iy + 1) & 0xFFFF), d = float(hash2(ix + 1, iy + 1) & 0xFFFF);
	return ((a + (b - a) * fx) * (1.f - fy) + (c + (d - c) * fx) * fy) / 65535.f;
}
static inline float smooth01(float e0, float e1, float x)
{
	float t = (x - e0) / (e1 - e0); t = t < 0.f ? 0.f : (t > 1.f ? 1.f : t);
	return t * t * (3.f - 2.f * t);
}

enum { NDEP = 32, NSH = 8 };
static const float k_shBase = 0.90f, k_shStep = 0.028f;

static void se_palette(unsigned char* pal)
{
	static const float sh[3] = { 53.f, 65.f, 60.f }, md[3] = { 46.f, 58.f, 59.f }, dp[3] = { 40.f, 52.f, 58.f };
	for (int d = 0; d < NDEP - 1; d++) {
		const float t = float(d) / float(NDEP - 2);
		float c[3];
		for (int k = 0; k < 3; k++)
			c[k] = t < 0.4f ? sh[k] + (md[k] - sh[k]) * (t / 0.4f) : md[k] + (dp[k] - md[k]) * ((t - 0.4f) / 0.6f);
		for (int s = 0; s < NSH; s++) {
			const float f = k_shBase + k_shStep * float(s);
			for (int k = 0; k < 3; k++) {
				float v = c[k] * f + 0.5f;
				pal[3 * (d * NSH + s) + k] = (unsigned char)(v > 255.f ? 255.f : v);
			}
		}
	}
}

static float g[34][34];
static unsigned char s_pal[3 * 256];
static int se_texel(int bx, int bz, int u, int v);
int bob_sea_rgb_at(int u, int v, unsigned char* rgb)
{
	int bx = 0, bz = 0;
	bob_pg_block(&bx, &bz);
	if (!s_tile || bx != s_gbx || bz != s_gbz) return 0;
	const int k = se_texel(bx, bz, u, v);
	rgb[0] = s_pal[3 * k]; rgb[1] = s_pal[3 * k + 1]; rgb[2] = s_pal[3 * k + 2];
	return 1;
}
double bob_pg_shore_f(int bx, int bz, int i, int j);
double bob_pg_foam(double f);
static void se_foam_palette(unsigned char* pal)
{
	static const float FOAM[3] = { 236.f, 239.f, 233.f };
	for (int s = 0; s < NSH; s++) {
		const float w = float(s + 1) / float(NSH);
		for (int k = 0; k < 3; k++) {
			const float base = pal[3 * (0 * NSH + 4) + k];
			pal[3 * ((NDEP - 1) * NSH + s) + k] = (unsigned char)(base + (FOAM[k] - base) * w + 0.5f);
		}
	}
}
static void se_image(unsigned char* body)
{
	int bx = 0, bz = 0;
	bob_pg_block(&bx, &bz);
	s_gbx = bx; s_gbz = bz;
	for (int dz = -1; dz <= 1; dz++)
		for (int dx = -1; dx <= 1; dx++) {
			const unsigned char* b = se_block(bx + dx, bz + dz);
			for (int j = 0; j < 34; j++) {
				const int cj = j - 1 - CELLS * dz;
				if (cj < 0 || cj >= CELLS) continue;
				for (int i = 0; i < 34; i++) {
					const int ci = i - 1 - CELLS * dx;
					if (ci < 0 || ci >= CELLS) continue;
					g[j][i] = float(b[cj * CELLS + ci]) * float(s_unit);
				}
			}
		}
	for (int v = 0; v < 256; v++) {
		unsigned char* row = body + v * 256;
		for (int u = 0; u < 256; u++) row[u] = (unsigned char)se_texel(bx, bz, u, v);
	}
}
static int se_texel(int bx, int bz, int u, int v)
{
	static const unsigned char bayer[4][4] = { { 0, 8, 2, 10 }, { 12, 4, 14, 6 }, { 3, 11, 1, 9 }, { 15, 7, 13, 5 } };
	const double cs = 0.70710678, sn = 0.70710678;
	const float kd = 1.f / (1.f - expf(-4000.f / 1400.f));
	{
		const float gy = (float(v) + 0.5f - 4.f) / 8.f + 1.f;
		int iy = (int)floorf(gy); float fy = gy - float(iy);
		if (iy < 0) { iy = 0; fy = 0.f; } else if (iy > 32) { iy = 32; fy = 1.f; }
		const double wy = double(bz) * 256.0 + double(v) + 0.5;
		{
			const float gx = (float(u) + 0.5f - 4.f) / 8.f + 1.f;
			int ix = (int)floorf(gx); float fx = gx - float(ix);
			if (ix < 0) { ix = 0; fx = 0.f; } else if (ix > 32) { ix = 32; fx = 1.f; }
			const float d = (g[iy][ix] * (1.f - fx) + g[iy][ix + 1] * fx) * (1.f - fy) +
			                (g[iy + 1][ix] * (1.f - fx) + g[iy + 1][ix + 1] * fx) * fy;
			float s = (1.f - expf(-d / 1400.f)) * kd;
			if (s > 1.f) s = 1.f;
			const double wx = double(bx) * 256.0 + double(u) + 0.5;
			const double al = wx * cs + wy * sn, ac = -wx * sn + wy * cs;
			const float rip = (vnoise(al / 0.8, ac / 3.0) - 0.5f) + 0.5f * (vnoise(al / 1.7 + 53.0, ac / 6.0 + 71.0) - 0.5f);
			const float pat = vnoise(wx / 70.0 + 101.0, wy / 70.0 + 37.0) - 0.5f;
			const double ph = al / 20.0 * 6.2831853 + 2.5 * vnoise(wx / 90.0 + 11.0, wy / 90.0 + 23.0);
			const float crest = smooth01(0.6f, 1.f, (float)sin(ph));
			const float mask = smooth01(0.4f, 0.65f, vnoise(wx / 130.0 + 17.3, wy / 130.0 + 5.1));
			const float f = 1.f + 0.28f * rip + 0.03f * pat - 0.03f * crest * mask * (0.5f + 0.5f * s);
			const float th = (float(bayer[v & 3][u & 3]) + 0.5f) / 16.f;
			int di = (int)(s * float(NDEP - 2) + th);
			if (di > NDEP - 2) di = NDEP - 2;
			{ const double f = bob_pg_shore_f(bx, bz, u, v);
			  if (f > 0.15) { const uint32_t hh = (uint32_t)(((uint32_t)((bx * 256 + u) >> 2) * 0x9E3779B1u) ^ ((uint32_t)((bz * 256 + v) >> 2) * 0x85EBCA77u));
				const double w = bob_pg_foam(f) * (0.80 + 0.20 * ((hh >> 8) & 0xFFFF) / 65535.0);
				if (w > 0.07) { int k = (int)(w * NSH + th) - 1; if (k < 0) k = 0; if (k > NSH - 1) k = NSH - 1; return (NDEP - 1) * NSH + k; } } }
			int si = (int)floorf((f - k_shBase) / k_shStep + th);
			if (si < 0) si = 0; else if (si > NSH - 1) si = NSH - 1;
			return di * NSH + si;
		}
	}
}

int bob_sea_build(const int* xy, int npts, const unsigned char* polys, int npolys, unsigned char* body, unsigned char* pal)
{
	if (!s_tile) return 0;
	int nf = 0;
	s_ntri = 0;
	memset(s_popen, 0, sizeof s_popen);
	const unsigned char* q = polys;
	for (int pi = 0; pi < npolys; pi++) {
		const unsigned char at = *q++;
		int fc = *q++;
		const int t = at < SE_RT_LOWEST ? (at & 0x1F) : -1;
		while (fc--) {
			const int n = 2 + *q++;
			const int fan = (t == SE_AT_SEA && nf < SE_MAXF) ? nf : -1;
			if (fan >= 0) { s_fp[nf] = q; s_fn[nf] = n; s_fs[nf] = 0; s_fpoly[nf] = (short)(pi < SE_MAXP ? pi : -1); nf++; }
			if (t != SE_AT_STREAM && (t != SE_AT_SEA || fan >= 0))
				for (int k = 0; k < n; k++) {
					const int a = q[k], b = q[(k + 1) % n];
					if (a != b) mark(a, b, t == SE_AT_SEA ? 1 : 4, fan);
				}
			if (fan >= 0)
				for (int k = 1; k + 1 < n && s_ntri < SE_MAXTRI; k++) {
					const int v0 = q[0], v1 = q[k], v2 = q[k + 1];
					if (v0 >= npts || v1 >= npts || v2 >= npts) continue;
					float* tr = s_tri[s_ntri++];
					tr[0] = float(xy[2*v0]); tr[1] = float(xy[2*v0+1]); tr[2] = float(xy[2*v1]); tr[3] = float(xy[2*v1+1]);
					tr[4] = float(xy[2*v2]); tr[5] = float(xy[2*v2+1]);
				}
			q += n;
		}
	}
	s_seaFans = nf;
	for (int f = 0; f < nf; f++) {
		const unsigned char* p = s_fp[f];
		const int n = s_fn[f];
		if (n < 3) { s_fs[f] = 2; continue; }
		float cx = 0.f, cy = 0.f;
		bool bad = false;
		for (int k = 0; k < n; k++) {
			if (p[k] >= npts) { bad = true; break; }
			cx += float(xy[2*p[k]]); cy += float(xy[2*p[k]+1]);
		}
		if (bad) { s_fs[f] = 2; continue; }
		cx /= float(n); cy /= float(n);
		int nOpen = 0, nNarrow = 0;
		for (int k = 0; k < n; k++) {
			int a = p[k], b = p[(k + 1) % n];
			if (a == b) continue;
			const int key = a < b ? a * 256 + b : b * 256 + a;
			if (s_ecnt[key] != (1 | 4)) continue;
			float ex = float(xy[2*b] - xy[2*a]), ey = float(xy[2*b+1] - xy[2*a+1]);
			if ((cx - float(xy[2*a])) * ey - (cy - float(xy[2*a+1])) * ex > 0.f) { int t2 = a; a = b; b = t2; }
			const float ax = float(xy[2*a]), ay = float(xy[2*a+1]), bx2 = float(xy[2*b]), by = float(xy[2*b+1]);
			const float dx = bx2 - ax, dy = by - ay, l = sqrtf(dx*dx + dy*dy);
			bool open = l > 1e-3f;
			for (int d = 10; open && d <= SE_OPEN; d += 10) {
				const float px = 0.5f * (ax + bx2) - dy / l * float(d), py = 0.5f * (ay + by) + dx / l * float(d);
				if (px < 0.f || px > 256.f || py < 0.f || py > 256.f) break;
				open = in_sea(px, py) != 0;
			}
			if (open) nOpen++; else nNarrow++;
		}
		s_shore += nOpen + nNarrow; s_shoreOpen += nOpen;
		s_fs[f] = nOpen ? 1 : (nNarrow ? 2 : 0);
	}
	for (int pass = 0; pass < 8; pass++) {
		bool changed = false;
		for (int f = 0; f < nf; f++) {
			if (s_fs[f] || s_fn[f] < 3) continue;
			const unsigned char* p = s_fp[f];
			const int n = s_fn[f];
			int o = 0, w = 0;
			for (int k = 0; k < n; k++) {
				const int a = p[k], b = p[(k + 1) % n];
				if (a == b) continue;
				const int key = a < b ? a * 256 + b : b * 256 + a;
				if (!(s_ecnt[key] & 2)) continue;
				const int g2 = s_efan[key][0] == f ? s_efan[key][1] : s_efan[key][0];
				if (g2 < 0) continue;
				if (s_fs[g2] == 1) o++; else if (s_fs[g2] == 2) w++;
			}
			if (o) { s_fs[f] = 1; changed = true; } else if (w) { s_fs[f] = 2; changed = true; }
		}
		if (!changed) break;
	}
	if (s_kover) { memset(s_ecnt, 0, sizeof s_ecnt); }
	else for (int i = 0; i < s_nk; i++) s_ecnt[s_ekey[i]] = 0;
	s_nk = 0; s_kover = 0;
	s_nf = 0;
	for (int f = 0; f < nf; f++) {
		if (s_fs[f] == 2) { s_narrowFans++; continue; }
		if (s_fn[f] < 3 || s_fpoly[f] < 0) continue;
		s_popen[s_fpoly[f]] = 1; s_nf++;
	}
	if (!s_nf) return 0;
	se_palette(pal); se_foam_palette(pal); memcpy(s_pal, pal, sizeof s_pal);
	se_image(body);
	return s_nf;
}

int bob_sea_poly(int pi)
{
	return s_tile && s_nf && pi >= 0 && pi < SE_MAXP ? s_popen[pi] : 0;
}

void bob_sea_tile_end(void)
{
	if (s_tile && s_trace && s_seaFans) {
		int bx = -1, bz = -1;
		bob_pg_block(&bx, &bz);
		fprintf(stderr, "[psea] b=%d,%d sea_fans=%d drawn=%d narrow_left_out=%d shore_edges=%d open=%d\n",
		        bx, bz, s_seaFans, s_nf, s_narrowFans, s_shore, s_shoreOpen);
	}
	s_tile = 0;
}

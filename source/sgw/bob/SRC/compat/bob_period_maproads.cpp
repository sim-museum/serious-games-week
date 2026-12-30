// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "bob_period_maproads.h"
#include "bob_period_ground.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>

enum { NB = 512, IDXSZ = 12, LINESZ = 8, MASKRES = 64 };

static int s_on = -1, s_trace = -1, s_state = 0;
static uint8_t* s_body = NULL;
static uint32_t s_bodyLen = 0;
static const uint8_t* s_data = NULL;
static uint32_t s_dataLen = 0;
static int s_tile = 0, s_bx = -1, s_bz = -1, s_keep = 0, s_n = 0, s_gl = 0, s_gp = 0;
static const uint8_t* s_mask = NULL;
static const uint8_t* s_lines = NULL;

static inline uint32_t rd32(const uint8_t* p) { return p[0] | (p[1] << 8) | (p[2] << 16) | ((uint32_t)p[3] << 24); }
static inline uint16_t rd16(const uint8_t* p) { return (uint16_t)(p[0] | (p[1] << 8)); }

static int mr_open(void)
{
	if (s_state) return s_state > 0;
	s_state = -1;
	char path[1024];
	const char* e = getenv("BOB_PERIOD_ROUTES_FILE");
	if (e && *e) snprintf(path, sizeof(path), "%s", e);
	else {
		const char* r = getenv("BOB_PERIOD_GROUND_FILE");
		if (!r || !*r) r = "Landscap/bobluc1.bin";
		const char* sl = strrchr(r, '/');
		if (sl) snprintf(path, sizeof(path), "%.*s/bobrte1.bin", (int)(sl - r), r);
		else snprintf(path, sizeof(path), "bobrte1.bin");
	}
	FILE* f = fopen(path, "rb");
	if (!f) { fprintf(stderr, "[proutes] cannot open %s: the game's own roads stay\n", path); return 0; }
	uint8_t h[64];
	uint32_t v[11];
	bool ok = fread(h, 1, 64, f) == 64 && memcmp(h, "BOBRTE1\0", 8) == 0;
	if (ok) for (int i = 0; i < 11; i++) v[i] = rd32(h + 8 + 4 * i);
	if (!ok || v[0] != 1 || v[1] != NB || v[2] != NB || v[3] != 131072 || v[4] != 16 || v[5] != MASKRES ||
	    v[10] < (uint32_t)IDXSZ * NB * NB || v[10] > 64u * 1024 * 1024 || v[9] > 64u * 1024 * 1024) {
		fprintf(stderr, "[proutes] %s: not a BOBRTE1 v1 file (or unsupported header): the game's own roads stay\n", path);
		fclose(f); return 0;
	}
	uint8_t* z = (uint8_t*)malloc(v[9] ? v[9] : 1);
	s_body = (uint8_t*)malloc(v[10]);
	ok = z && s_body && fread(z, 1, v[9], f) == v[9] && bob_pg_inflate(z, v[9], s_body, v[10]) == (long)v[10];
	free(z); fclose(f);
	if (!ok) {
		fprintf(stderr, "[proutes] %s: body unreadable: the game's own roads stay\n", path);
		free(s_body); s_body = NULL; return 0;
	}
	s_bodyLen = v[10];
	s_data = s_body + IDXSZ * NB * NB;
	s_dataLen = s_bodyLen - IDXSZ * NB * NB;
	fprintf(stderr, "[proutes] %s: %u map road lines, %u points, %u keep masks\n", path, v[6], v[7], v[8]);
	s_state = 1;
	return 1;
}

static int mr_trace(void)
{
	if (s_trace < 0) { const char* e = getenv("BOB_TRACE_PERIOD"); s_trace = (e && *e && *e != '0') ? 1 : 0; }
	return s_trace;
}

int bob_mr_tile_begin(void)
{
	s_tile = 0; s_n = 0; s_gl = s_gp = 0; s_mask = NULL; s_lines = NULL; s_keep = 0;
	if (s_on < 0) { const char* e = getenv("BOB_PERIOD_ROUTES"); s_on = (e && *e && atoi(e) == 0) ? 0 : 1; }
	if (!s_on || !bob_pg_tile_active() || bob_pg_tile_towns_only() || !mr_open()) return 0;
	bob_pg_block(&s_bx, &s_bz);
	if (s_bx < 0 || s_bz < 0 || s_bx >= NB || s_bz >= NB) return 0;
	const uint8_t* ix = s_body + IDXSZ * (s_bz * NB + s_bx);
	uint32_t loff = rd32(ix), moff = rd32(ix + 8);
	int n = rd16(ix + 4);
	s_keep = ix[6];
	if (s_keep == 2) {
		if (moff + MASKRES * MASKRES / 8 > s_dataLen) return 0;
		s_mask = s_data + moff;
	}
	uint32_t o = loff;
	for (int i = 0; i < n; i++) {
		if (o + LINESZ > s_dataLen) return 0;
		uint32_t np = rd16(s_data + o + 4);
		o += LINESZ + 4 * np;
		if (o > s_dataLen) return 0;
	}
	s_lines = s_data + loff;
	s_n = n;
	s_tile = 1;
	return 1;
}

int bob_mr_keepzone(int bx, int bz, const unsigned char** mask)
{
	*mask = NULL;
	if (bx < 0 || bz < 0 || bx >= NB || bz >= NB || !mr_open()) return 0;
	const uint8_t* ix = s_body + IDXSZ * (bz * NB + bx);
	const int k = ix[6];
	if (k == 2) {
		const uint32_t moff = rd32(ix + 8);
		if (moff + MASKRES * MASKRES / 8 > s_dataLen) return 0;
		*mask = s_data + moff;
	}
	return k == 1 || k == 2 ? k : 0;
}

int bob_mr_keep(float x, float y)
{
	if (!s_tile) return 1;
	if (s_keep == 1) return 1;
	int xi = (int)x, yi = (int)y;
	if (xi < 0) xi = 0; else if (xi > 255) xi = 255;
	if (yi < 0) yi = 0; else if (yi > 255) yi = 255;
	if (s_mask) {
		int b = (yi >> 2) * MASKRES + (xi >> 2);
		if (s_mask[b >> 3] & (1 << (b & 7))) return 1;
	}
	return bob_pg_class_at(xi, yi) == 0;
}

int bob_mr_lines(void) { return s_tile ? s_n : 0; }

const short* bob_mr_line(int i, int* cls, int* widthq, int* flags, int* npts)
{
	static int ci = -1; static const uint8_t* cp = NULL; static const uint8_t* cbase = NULL;
	if (cbase != s_lines || i != ci + 1 || !cp) { cbase = s_lines; ci = -1; cp = s_lines; }
	while (ci + 1 < i) { cp += LINESZ + 4 * rd16(cp + 4); ci++; }
	*cls = cp[0]; *widthq = cp[1]; *flags = cp[2]; *npts = rd16(cp + 4);
	const short* pts = (const short*)(cp + LINESZ);
	cp += LINESZ + 4 * *npts; ci = i;
	return pts;
}

void bob_mr_count(int gameLines, int gamePolys) { s_gl += gameLines; s_gp += gamePolys; }

void bob_mr_tile_end(void)
{
	if (s_tile && mr_trace())
		fprintf(stderr, "[proutes] b=%d,%d keep=%d map_lines=%d game_lines_off=%d game_polys_off=%d\n",
		        s_bx, s_bz, s_keep, s_n, s_gl, s_gp);
	s_tile = 0;
}

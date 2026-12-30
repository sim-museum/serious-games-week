// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "bob_period_rivers.h"
#include "bob_period_ground.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>

enum { RV_NB = 512, RV_IDXSZ = 12, RV_LINESZ = 8, RV_MASKRES = 64 };

static int s_on = -1, s_trace = -1, s_state = 0;
static uint8_t* s_body = NULL;
static const uint8_t* s_data = NULL;
static uint32_t s_dataLen = 0;
static int s_tile = 0, s_bx = -1, s_bz = -1, s_keep = 0, s_n = 0, s_gs = 0, s_ms = 0;
static const uint8_t* s_mask = NULL;
static const uint8_t* s_lines = NULL;
static int s_ci = -1;
static const uint8_t* s_cp = NULL;

static inline uint32_t rd32(const uint8_t* p) { return p[0] | (p[1] << 8) | (p[2] << 16) | ((uint32_t)p[3] << 24); }
static inline uint16_t rd16(const uint8_t* p) { return (uint16_t)(p[0] | (p[1] << 8)); }

static int rv_open(void)
{
	if (s_state) return s_state > 0;
	s_state = -1;
	char path[1024];
	const char* e = getenv("BOB_PERIOD_RIVERS_FILE");
	if (e && *e) snprintf(path, sizeof(path), "%s", e);
	else {
		const char* r = getenv("BOB_PERIOD_GROUND_FILE");
		if (!r || !*r) r = "Landscap/bobluc1.bin";
		const char* sl = strrchr(r, '/');
		if (sl) snprintf(path, sizeof(path), "%.*s/bobriv1.bin", (int)(sl - r), r);
		else snprintf(path, sizeof(path), "bobriv1.bin");
	}
	FILE* f = fopen(path, "rb");
	if (!f) { fprintf(stderr, "[privers] cannot open %s: the game's own rivers stay\n", path); return 0; }
	uint8_t h[64];
	uint32_t v[11];
	bool ok = fread(h, 1, 64, f) == 64 && memcmp(h, "BOBRIV1\0", 8) == 0;
	if (ok) for (int i = 0; i < 11; i++) v[i] = rd32(h + 8 + 4 * i);
	if (!ok || v[0] != 1 || v[1] != RV_NB || v[2] != RV_NB || v[3] != 131072 || v[4] != 16 || v[5] != RV_MASKRES ||
	    v[10] < (uint32_t)RV_IDXSZ * RV_NB * RV_NB || v[10] > 64u * 1024 * 1024 || v[9] > 64u * 1024 * 1024) {
		fprintf(stderr, "[privers] %s: not a BOBRIV1 v1 file (or unsupported header): the game's own rivers stay\n", path);
		fclose(f); return 0;
	}
	uint8_t* z = (uint8_t*)malloc(v[9] ? v[9] : 1);
	s_body = (uint8_t*)malloc(v[10]);
	ok = z && s_body && fread(z, 1, v[9], f) == v[9] && bob_pg_inflate(z, v[9], s_body, v[10]) == (long)v[10];
	free(z); fclose(f);
	if (!ok) {
		fprintf(stderr, "[privers] %s: body unreadable: the game's own rivers stay\n", path);
		free(s_body); s_body = NULL; return 0;
	}
	s_data = s_body + RV_IDXSZ * RV_NB * RV_NB;
	s_dataLen = v[10] - RV_IDXSZ * RV_NB * RV_NB;
	fprintf(stderr, "[privers] %s: %u map river lines, %u points, %u keep masks\n", path, v[6], v[7], v[8]);
	s_state = 1;
	return 1;
}

static int rv_trace(void)
{
	if (s_trace < 0) { const char* e = getenv("BOB_TRACE_PERIOD"); s_trace = (e && *e && *e != '0') ? 1 : 0; }
	return s_trace;
}

int bob_rv_tile_begin(void)
{
	s_tile = 0; s_n = 0; s_gs = s_ms = 0; s_mask = NULL; s_lines = NULL; s_keep = 0; s_ci = -1; s_cp = NULL;
	if (s_on < 0) { const char* e = getenv("BOB_PERIOD_RIVERS"); s_on = (e && *e && atoi(e) == 0) ? 0 : 1; }
	if (!s_on || !bob_pg_tile_active() || !rv_open()) return 0;
	bob_pg_block(&s_bx, &s_bz);
	if (s_bx < 0 || s_bz < 0 || s_bx >= RV_NB || s_bz >= RV_NB) return 0;
	const uint8_t* ix = s_body + RV_IDXSZ * (s_bz * RV_NB + s_bx);
	uint32_t loff = rd32(ix), moff = rd32(ix + 8);
	int n = rd16(ix + 4);
	s_keep = ix[6];
	if (s_keep == 2) {
		if (moff > s_dataLen || s_dataLen - moff < RV_MASKRES * RV_MASKRES / 8) return 0;
		s_mask = s_data + moff;
	}
	uint32_t o = loff;
	for (int i = 0; i < n; i++) {
		if (o > s_dataLen || s_dataLen - o < RV_LINESZ) return 0;
		uint32_t np = rd16(s_data + o + 4);
		o += RV_LINESZ + 4 * np;
		if (o > s_dataLen) return 0;
	}
	s_lines = s_data + loff;
	s_n = n;
	s_tile = 1;
	return 1;
}

int bob_rv_keep(float x, float y)
{
	if (!s_tile) return 1;
	if (s_keep == 1) return 1;
	int xi = (int)x, yi = (int)y;
	if (xi < 0) xi = 0; else if (xi > 255) xi = 255;
	if (yi < 0) yi = 0; else if (yi > 255) yi = 255;
	if (s_mask) {
		int b = (yi >> 2) * RV_MASKRES + (xi >> 2);
		if (s_mask[b >> 3] & (1 << (b & 7))) return 1;
	}
	return bob_pg_class_at(xi, yi) == 0;
}

int bob_rv_lines(void) { return s_tile ? s_n : 0; }

const short* bob_rv_line(int i, int* cls, int* widthq, int* flags, int* npts)
{
	if (i != s_ci + 1 || !s_cp) { s_ci = -1; s_cp = s_lines; }
	while (s_ci + 1 < i) { s_cp += RV_LINESZ + 4 * rd16(s_cp + 4); s_ci++; }
	*cls = s_cp[0]; *widthq = s_cp[1]; *flags = s_cp[2]; *npts = rd16(s_cp + 4);
	const short* pts = (const short*)(s_cp + RV_LINESZ);
	s_cp += RV_LINESZ + 4 * *npts; s_ci = i;
	return pts;
}

void bob_rv_count(int gameSegs, int mapSegs) { s_gs += gameSegs; s_ms += mapSegs; }

void bob_rv_tile_end(void)
{
	if (s_tile && rv_trace())
		fprintf(stderr, "[privers] b=%d,%d keep=%d map_lines=%d map_segs=%d game_segs_off=%d\n",
		        s_bx, s_bz, s_keep, s_n, s_ms, s_gs);
	s_tile = 0;
}

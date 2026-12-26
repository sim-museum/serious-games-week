// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "bob_period_rivers.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <vector>
#include <zlib.h>

static int g_bx = 0, g_bz = 0, g_c0[4] = { -1, -1, -1, -1 };
int  bob_pg_tile_active(void) { return 1; }
void bob_pg_block(int* bx, int* bz) { *bx = g_bx; *bz = g_bz; }
int  bob_pg_class_at(int x, int y) { return (x >= g_c0[0] && y >= g_c0[1] && x < g_c0[2] && y < g_c0[3]) ? 0 : 5; }
long bob_pg_inflate(const unsigned char* src, unsigned long n, unsigned char* out, unsigned long cap)
{
	uLongf len = cap;
	return uncompress(out, &len, src, n) == Z_OK ? (long)len : -1;
}

enum { NB = 512 };
static void put32(std::vector<uint8_t>& v, size_t o, uint32_t x) { for (int i = 0; i < 4; i++) v[o + i] = (uint8_t)(x >> (8 * i)); }
static void app16(std::vector<uint8_t>& v, int x) { v.push_back((uint8_t)(x & 255)); v.push_back((uint8_t)((x >> 8) & 255)); }

static void add_line(std::vector<uint8_t>& d, int cls, int w, int n, const int* xy, int claim = -1)
{
	d.push_back((uint8_t)cls); d.push_back((uint8_t)w); d.push_back(0); d.push_back(0);
	app16(d, claim >= 0 ? claim : n); app16(d, 0);
	for (int i = 0; i < 2 * n; i++) app16(d, xy[i]);
}

static int write_file(const char* path)
{
	std::vector<uint8_t> idx(12u * NB * NB, 0), data;
	int nlines = 0, npts = 0;
	{ size_t e = 12u * (20 * NB + 10); put32(idx, e, (uint32_t)data.size()); idx[e + 4] = 2;
	  const int a[] = { 0, 0, 4096, 4096 }; add_line(data, 3, 40, 2, a);
	  const int b[] = { -50, 2000, 1000, 2100, 4150, 1900 }; add_line(data, 4, 24, 3, b);
	  put32(idx, e + 8, 0xFFFFFFFFu); nlines += 2; npts += 5; }
	{ size_t e = 12u * (20 * NB + 11); idx[e + 6] = 1; put32(idx, e + 8, 0xFFFFFFFFu); }
	{ size_t e = 12u * (20 * NB + 12); put32(idx, e, (uint32_t)data.size()); idx[e + 4] = 1;
	  const int a[] = { 100, 2048, 4000, 2048 }; add_line(data, 3, 32, 2, a); nlines++; npts += 2;
	  idx[e + 6] = 2; put32(idx, e + 8, (uint32_t)data.size());
	  uint8_t m[512] = { 0 };
	  for (int r = 0; r < 64; r++) for (int c = 0; c < 16; c++) { int bit = r * 64 + c; m[bit >> 3] |= (uint8_t)(1 << (bit & 7)); }
	  data.insert(data.end(), m, m + 512); }
	{ size_t e = 12u * (20 * NB + 13); put32(idx, e, (uint32_t)data.size()); idx[e + 4] = 1; put32(idx, e + 8, 0xFFFFFFFFu);
	  const int a[] = { 0, 0, 10, 10 }; add_line(data, 3, 32, 2, a, 60000); nlines++; npts += 2; }
	std::vector<uint8_t> body(idx); body.insert(body.end(), data.begin(), data.end());
	uLongf zl = compressBound(body.size()); std::vector<uint8_t> z(zl);
	if (compress2(z.data(), &zl, body.data(), body.size(), 9) != Z_OK) return 1;
	std::vector<uint8_t> h(64, 0); memcpy(h.data(), "BOBRIV1\0", 8);
	const uint32_t v[11] = { 1, NB, NB, 131072, 16, 64, (uint32_t)nlines, (uint32_t)npts, 1, (uint32_t)zl, (uint32_t)body.size() };
	for (int i = 0; i < 11; i++) put32(h, 8 + 4 * i, v[i]);
	FILE* f = fopen(path, "wb"); if (!f) return 1;
	fwrite(h.data(), 1, 64, f); fwrite(z.data(), 1, zl, f); fclose(f);
	return 0;
}

int main(int argc, char** argv)
{
	if (argc >= 3 && !strcmp(argv[1], "write")) return write_file(argv[2]);
	if (argc < 5 || strcmp(argv[1], "dump")) { fprintf(stderr, "usage: rv_test write OUT | dump FILE BX BZ [X0 Y0 X1 Y1]\n"); return 2; }
	setenv("BOB_PERIOD_RIVERS_FILE", argv[2], 1);
	g_bx = atoi(argv[3]); g_bz = atoi(argv[4]);
	if (argc >= 9) for (int i = 0; i < 4; i++) g_c0[i] = atoi(argv[5 + i]);
	int on = bob_rv_tile_begin();
	int n = bob_rv_lines();
	printf("begin %d\n", on);
	int all = 1, none = 1;
	for (int r = 0; r < 64; r++) for (int c = 0; c < 64; c++) { int k = bob_rv_keep(c * 4 + 2.f, r * 4 + 2.f); all &= k; none &= !k; }
	printf("block %d,%d keep %d lines %d\n", g_bx, g_bz, all ? 1 : none ? 0 : 2, n);
	for (int i = 0; i < n; i++) {
		int cls, w, fl, np;
		const short* q = bob_rv_line(i, &cls, &w, &fl, &np);
		printf("line %d cls %d w %d fl %d n %d:", i, cls, w, fl, np);
		for (int k = 0; k < np; k++) printf(" %d,%d", q[2 * k], q[2 * k + 1]);
		printf("\n");
	}
	printf("mask");
	for (int r = 0; r < 64; r += 4) {
		printf(" ");
		for (int c = 0; c < 64; c += 4) printf("%d", bob_rv_keep(c * 4 + 2.f, r * 4 + 2.f));
	}
	printf("\n");
	bob_rv_count(3, 4);
	bob_rv_tile_end();
	return 0;
}

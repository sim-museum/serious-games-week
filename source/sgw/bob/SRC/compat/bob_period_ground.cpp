// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "bob_cliffs.h"
#include "bob_period_ground.h"
#include "bob_period_maproads.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <math.h>
#include <time.h>
#include <vector>

extern "C" unsigned char* bob_rtt_read_last(int* w, int* h);

static int s_on = -1, s_trace = -1;
int bob_pg_enabled(void)
{
	if (s_on < 0) { const char* e = getenv("BOB_PERIOD_GROUND"); s_on = (e && *e && atoi(e) == 0) ? 0 : 1; }
	return s_on;
}
static int pg_trace(void)
{
	if (s_trace < 0) { const char* e = getenv("BOB_TRACE_PERIOD"); s_trace = (e && *e && *e != '0') ? 1 : 0; }
	return s_trace;
}
int bob_pg_wanted(void) { return bob_pg_enabled() || pg_trace() || getenv("BOB_PERIOD_DUMP") != NULL; }

namespace {
struct Bits { const uint8_t* p; const uint8_t* e; uint32_t buf; int cnt; int err; };
static inline uint32_t getbits(Bits& b, int n)
{
	while (b.cnt < n) {
		if (b.p >= b.e) { b.err = 1; return 0; }
		b.buf |= (uint32_t)(*b.p++) << b.cnt; b.cnt += 8;
	}
	uint32_t v = b.buf & ((1u << n) - 1u);
	b.buf >>= n; b.cnt -= n;
	return v;
}
struct Huff { uint16_t count[16]; uint16_t sym[320]; };
static int huff_build(Huff& h, const uint8_t* len, int n)
{
	uint16_t offs[16];
	memset(h.count, 0, sizeof(h.count));
	for (int i = 0; i < n; i++) h.count[len[i]]++;
	h.count[0] = 0;
	offs[1] = 0;
	for (int i = 1; i < 15; i++) offs[i + 1] = (uint16_t)(offs[i] + h.count[i]);
	for (int i = 0; i < n; i++) if (len[i]) h.sym[offs[len[i]]++] = (uint16_t)i;
	return 0;
}
static int huff_decode(Bits& b, const Huff& h)
{
	int code = 0, first = 0, index = 0;
	for (int l = 1; l < 16; l++) {
		code |= (int)getbits(b, 1);
		int count = h.count[l];
		if (code - count < first) return h.sym[index + (code - first)];
		index += count; first += count; first <<= 1; code <<= 1;
		if (b.err) return -1;
	}
	return -1;
}
static const uint16_t LBASE[29] = {3,4,5,6,7,8,9,10,11,13,15,17,19,23,27,31,35,43,51,59,67,83,99,115,131,163,195,227,258};
static const uint8_t  LEXT[29]  = {0,0,0,0,0,0,0,0,1,1,1,1,2,2,2,2,3,3,3,3,4,4,4,4,5,5,5,5,0};
static const uint16_t DBASE[30] = {1,2,3,4,5,7,9,13,17,25,33,49,65,97,129,193,257,385,513,769,1025,1537,2049,3073,4097,
                                   6145,8193,12289,16385,24577};
static const uint8_t  DEXT[30]  = {0,0,0,0,1,1,2,2,3,3,4,4,5,5,6,6,7,7,8,8,9,9,10,10,11,11,12,12,13,13};

static long zinflate(const uint8_t* src, size_t n, uint8_t* out, size_t cap)
{
	if (n < 2 || (src[0] & 0x0F) != 8 || ((src[0] << 8) | src[1]) % 31 != 0 || (src[1] & 0x20)) return -1;
	Bits b = { src + 2, src + n, 0, 0, 0 };
	size_t o = 0;
	int last;
	static Huff lh, dh;
	do {
		last = (int)getbits(b, 1);
		int type = (int)getbits(b, 2);
		if (b.err) return -1;
		if (type == 0) {
			b.buf = 0; b.cnt = 0;
			if (b.e - b.p < 4) return -1;
			unsigned len = b.p[0] | (b.p[1] << 8), nlen = b.p[2] | (b.p[3] << 8);
			b.p += 4;
			if ((len ^ 0xFFFFu) != nlen || (size_t)(b.e - b.p) < len || o + len > cap) return -1;
			memcpy(out + o, b.p, len); o += len; b.p += len;
			continue;
		}
		if (type == 1) {
			uint8_t l[320];
			int i = 0;
			for (; i < 144; i++) l[i] = 8;
			for (; i < 256; i++) l[i] = 9;
			for (; i < 280; i++) l[i] = 7;
			for (; i < 288; i++) l[i] = 8;
			huff_build(lh, l, 288);
			for (i = 0; i < 30; i++) l[i] = 5;
			huff_build(dh, l, 30);
		} else if (type == 2) {
			static const uint8_t ORD[19] = {16,17,18,0,8,7,9,6,10,5,11,4,12,3,13,2,14,1,15};
			int hlit = (int)getbits(b, 5) + 257, hdist = (int)getbits(b, 5) + 1, hclen = (int)getbits(b, 4) + 4;
			if (hlit > 286 || hdist > 30) return -1;
			uint8_t cl[19]; memset(cl, 0, sizeof(cl));
			for (int i = 0; i < hclen; i++) cl[ORD[i]] = (uint8_t)getbits(b, 3);
			Huff ch; huff_build(ch, cl, 19);
			uint8_t l[320]; int k = 0;
			while (k < hlit + hdist) {
				int s = huff_decode(b, ch);
				if (s < 0 || b.err) return -1;
				if (s < 16) { l[k++] = (uint8_t)s; continue; }
				int rep, val = 0;
				if (s == 16) { if (!k) return -1; val = l[k - 1]; rep = 3 + (int)getbits(b, 2); }
				else if (s == 17) rep = 3 + (int)getbits(b, 3);
				else rep = 11 + (int)getbits(b, 7);
				if (k + rep > hlit + hdist) return -1;
				while (rep--) l[k++] = (uint8_t)val;
			}
			huff_build(lh, l, hlit);
			huff_build(dh, l + hlit, hdist);
		} else return -1;
		for (;;) {
			int s = huff_decode(b, lh);
			if (s < 0 || b.err) return -1;
			if (s < 256) { if (o >= cap) return -1; out[o++] = (uint8_t)s; continue; }
			if (s == 256) break;
			s -= 257;
			if (s >= 29) return -1;
			size_t len = LBASE[s] + getbits(b, LEXT[s]);
			int d = huff_decode(b, dh);
			if (d < 0 || d >= 30 || b.err) return -1;
			size_t dist = DBASE[d] + getbits(b, DEXT[d]);
			if (dist > o || o + len > cap || b.err) return -1;
			for (size_t i = 0; i < len; i++, o++) out[o] = out[o - dist];
		}
	} while (!last);
	return (long)o;
}
}

enum { NBLK = 512, CACHE_N = 16 };
enum { K_ABSENT = 0, K_UNIFORM = 1, K_LO = 2, K_HI = 3 };
static FILE* s_f = NULL;
static int s_fileState = 0;
static uint32_t* s_idx = NULL;
static uint32_t s_dataOff = 0, s_rlo = 128, s_rhi = 256;
struct Chunk { int key; int res; unsigned long use; uint8_t px[256 * 256]; };
static Chunk* s_cache = NULL;
static unsigned long s_useClock = 0;

static int pg_load_table(const char* rasterPath);
static void pgx_split(int slot, int key, uint8_t* px, int n);
static void pgx_tile(void);

static int pg_open(void)
{
	if (s_fileState) return s_fileState > 0;
	s_fileState = -1;
	const char* path = getenv("BOB_PERIOD_GROUND_FILE");
	if (!path || !*path) path = "Landscap/bobluc1.bin";
	if (!pg_load_table(path)) return 0;
	s_f = fopen(path, "rb");
	if (!s_f) { fprintf(stderr, "[pground] cannot open %s: the game's own ground stays\n", path); return 0; }
	uint8_t h[64];
	if (fread(h, 1, 64, s_f) != 64 || memcmp(h, "BOBLUC1\0", 8) != 0) {
		fprintf(stderr, "[pground] %s is not a BOBLUC1 file\n", path); fclose(s_f); s_f = NULL; return 0;
	}
	uint32_t v[11];
	memcpy(v, h + 8, sizeof(v));
	if (v[0] != 1 || v[1] != NBLK || v[2] != NBLK || v[3] != 131072 || (v[4] & 1) || v[9] != 128 || v[10] != 256) {
		fprintf(stderr, "[pground] %s: unsupported header (ver %u, %ux%u, flags %u, res %u/%u)\n",
		        path, v[0], v[1], v[2], v[4], v[9], v[10]);
		fclose(s_f); s_f = NULL; return 0;
	}
	s_dataOff = v[7]; s_rlo = v[9]; s_rhi = v[10];
	uint8_t* z = (uint8_t*)malloc(v[6]);
	s_idx = (uint32_t*)malloc(sizeof(uint32_t) * 2 * NBLK * NBLK);
	s_cache = (Chunk*)calloc(CACHE_N, sizeof(Chunk));
	bool ok = z && s_idx && s_cache && fseek(s_f, (long)v[5], SEEK_SET) == 0 && fread(z, 1, v[6], s_f) == v[6] &&
	          zinflate(z, v[6], (uint8_t*)s_idx, sizeof(uint32_t) * 2 * NBLK * NBLK) == (long)(sizeof(uint32_t) * 2 * NBLK * NBLK);
	free(z);
	if (!ok) {
		fprintf(stderr, "[pground] %s: index unreadable\n", path);
		free(s_idx); s_idx = NULL; free(s_cache); s_cache = NULL; fclose(s_f); s_f = NULL; return 0;
	}
	for (int k = 0; k < CACHE_N; k++) s_cache[k].key = -1;
	long land = 0;
	for (int i = 0; i < NBLK * NBLK; i++) if ((s_idx[2 * i + 1] >> 24) & 15) land++;
	fprintf(stderr, "[pground] %s: %ld blocks with period ground\n", path, land);
	s_fileState = 1;
	return 1;
}

static const uint8_t* pg_chunk(int bx, int bz, int* kind, int* cls, int* res)
{
	*kind = K_ABSENT; *cls = 0; *res = 0;
	if (bx < 0 || bz < 0 || bx >= NBLK || bz >= NBLK || !pg_open()) return NULL;
	uint32_t off = s_idx[2 * (bz * NBLK + bx)], w = s_idx[2 * (bz * NBLK + bx) + 1];
	*kind = (int)((w >> 24) & 15); *cls = (int)(w >> 28);
	if (*kind != K_LO && *kind != K_HI) return NULL;
	int key = bz * NBLK + bx, r = (*kind == K_HI) ? (int)s_rhi : (int)s_rlo;
	*res = r;
	Chunk* best = &s_cache[0];
	for (int k = 0; k < CACHE_N; k++) {
		if (s_cache[k].key == key) { s_cache[k].use = ++s_useClock; return s_cache[k].px; }
		if (s_cache[k].use < best->use) best = &s_cache[k];
	}
	uint32_t zlen = w & 0xFFFFFF;
	uint8_t* z = (uint8_t*)malloc(zlen ? zlen : 1);
	bool ok = z && fseek(s_f, (long)(s_dataOff + off), SEEK_SET) == 0 && fread(z, 1, zlen, s_f) == zlen &&
	          zinflate(z, zlen, best->px, sizeof(best->px)) == (long)r * r;
	free(z);
	if (!ok) { best->key = -1; *kind = -1; return NULL; }
	best->key = key; best->res = r; best->use = ++s_useClock;
	pgx_split((int)(best - s_cache), key, best->px, r * r);
	return best->px;
}

enum { MAXCLS = 24, MAXREG = 64 };
enum { XC0 = 16, XC_FARM0 = 20, XC_END = 24 };
static int s_xbase[MAXCLS];
struct Region { int country; double lat, lon, width, length;
                int furlong; double F, B, scum[5]; int nstr; double split, sole, cum[4]; double hedgeLines, hedgeTrees; };
static int s_clsN[MAXCLS];
static int s_clsAT[MAXCLS][32];
static Region s_reg[MAXREG];
static int s_nreg = 0;
static double s_cline[4], s_ll[6];

static int pg_load_table(const char* rasterPath)
{
	char path[1024];
	const char* e = getenv("BOB_PERIOD_GROUND_TABLE");
	if (e && *e) snprintf(path, sizeof(path), "%s", e);
	else {
		const char* sl = strrchr(rasterPath, '/');
		int n = sl ? (int)(sl - rasterPath) + 1 : 0;
		snprintf(path, sizeof(path), "%.*sclass_textures.txt", n, rasterPath);
	}
	FILE* f = fopen(path, "r");
	if (!f) { fprintf(stderr, "[pground] no class table %s: the game's own ground stays\n", path); return 0; }
	memset(s_clsN, 0, sizeof(s_clsN)); memset(s_xbase, 0, sizeof(s_xbase)); s_nreg = 0;
	int haveLine = 0, haveLL = 0, bad = 0, lineNo = 0;
	char ln[1024];
	while (fgets(ln, sizeof(ln), f)) {
		lineNo++;
		char* h = strchr(ln, '#'); if (h) *h = 0;
		char* tok = strtok(ln, " \t\r\n");
		if (!tok) continue;
		if (tok[0] >= '0' && tok[0] <= '9') {
			int c = atoi(tok);
			strtok(NULL, " \t\r\n");
			char* l = strtok(NULL, " \t\r\n");
			char* xb = (c >= XC0) ? strtok(NULL, " \t\r\n") : NULL;
			if (c < 3 || c >= MAXCLS || !l) { bad = lineNo; break; }
			if (c >= XC0) { const int b = xb ? atoi(xb) : -1; if (b < 3 || b >= XC0) { bad = lineNo; break; } s_xbase[c] = b; }
			int n = 0;
			for (char* a = strtok(l, ","); a && n < 32; a = strtok(NULL, ",")) {
				int at = atoi(a);
				if (at < 0 || at > 31) { n = 0; break; }
				s_clsAT[c][n++] = at;
			}
			if (!n) { bad = lineNo; break; }
			s_clsN[c] = n;
		} else if (!strcmp(tok, "region")) {
			Region r; int k = 0; double v[5];
			for (; k < 5; k++) { char* t = strtok(NULL, " \t\r\n"); if (!t) break; v[k] = atof(t); }
			if (k < 5 || s_nreg >= MAXREG || v[3] <= 0 || v[4] <= 0) { bad = lineNo; break; }
			r.country = (int)v[0]; r.lat = v[1]; r.lon = v[2]; r.width = v[3]; r.length = v[4];
			r.furlong = 0; r.F = 500; r.B = 110; r.nstr = 1; r.scum[0] = 1; r.split = 0; r.sole = 0;
			r.cum[0] = 1; r.cum[1] = r.cum[2] = r.cum[3] = 1; r.hedgeLines = 1.0; r.hedgeTrees = 0.25;
			strtok(NULL, " \t\r\n");
			for (char* kv = strtok(NULL, " \t\r\n"); kv; kv = strtok(NULL, " \t\r\n")) {
				char* eq = strchr(kv, '='); if (!eq) { bad = lineNo; break; }
				*eq = 0; const char* key = kv; char* val = eq + 1;
				double a[5]; int na = 0;
				for (char* p = val; na < 5 && *p; ) { a[na++] = atof(p); char* c = strchr(p, ','); if (!c) break; p = c + 1; }
				if (!strcmp(key, "pattern")) r.furlong = !strcmp(val, "furlong");
				else if (!strcmp(key, "F") && na) r.F = a[0];
				else if (!strcmp(key, "B") && na) r.B = a[0];
				else if (!strcmp(key, "split") && na) r.split = a[0];
				else if (!strcmp(key, "sole") && na) r.sole = a[0];
				else if (!strcmp(key, "hedge_lines") && na) r.hedgeLines = a[0];
				else if (!strcmp(key, "hedge_trees") && na) r.hedgeTrees = a[0];
				else if (!strcmp(key, "strips") && na) {
					double sum = 0; for (int q = 0; q < na; q++) sum += a[q];
					double c = 0; for (int q = 0; q < na; q++) { c += a[q]; r.scum[q] = sum > 0 ? c / sum : 1.0; } r.nstr = na;
				} else if (!strcmp(key, "shares") && na == 4) {
					double sum = a[0] + a[1] + a[2] + a[3], c = 0;
					for (int q = 0; q < 4; q++) { c += a[q]; r.cum[q] = sum > 0 ? c / sum : 1.0; }
				} else { bad = lineNo; break; }
			}
			if (bad) break;
			if (r.furlong && (r.F < 50 || r.B < 10)) { bad = lineNo; break; }
			s_reg[s_nreg++] = r;
		} else if (!strcmp(tok, "country_line") || !strcmp(tok, "latlon")) {
			const int want = tok[0] == 'c' ? 4 : 6;
			double* d = tok[0] == 'c' ? s_cline : s_ll;
			int k = 0;
			for (; k < want; k++) { char* t = strtok(NULL, " \t\r\n"); if (!t) break; d[k] = atof(t); }
			if (k < want) { bad = lineNo; break; }
			if (want == 4) haveLine = 1; else haveLL = 1;
		} else { bad = lineNo; break; }
	}
	fclose(f);
	for (int c = 3; c <= 14 && !bad; c++) if (!s_clsN[c]) bad = -c;
	if (!bad && (!s_nreg || !haveLine || !haveLL)) bad = -100;
	if (bad) {
		if (bad > 0) fprintf(stderr, "[pground] class table %s: bad line %d: the game's own ground stays\n", path, bad);
		else if (bad == -100) fprintf(stderr, "[pground] class table %s: no region, country_line or latlon: the game's own ground stays\n", path);
		else fprintf(stderr, "[pground] class table %s: class %d missing: the game's own ground stays\n", path, -bad);
		return 0;
	}
	if (!s_clsN[15]) { s_clsN[15] = s_clsN[4]; memcpy(s_clsAT[15], s_clsAT[4], sizeof(s_clsAT[4])); }
	fprintf(stderr, "[pground] class table %s: %d regions\n", path, s_nreg);
	return 1;
}

struct Img { const uint8_t* body; const uint8_t* pal; int w, h; };
static Img s_img[32];
void bob_pg_image(int at, const unsigned char* body, const unsigned char* pal, int w, int h)
{
	if (at < 0 || at > 31) return;
	s_img[at].body = body; s_img[at].pal = pal; s_img[at].w = w; s_img[at].h = h;
	static unsigned dumped = 0;
	const char* dd = getenv("BOB_PERIOD_DUMP_IMAGES");
	if (dd && *dd && body && pal && w > 0 && h > 0 && !(dumped & (1u << at))) {
		dumped |= 1u << at;
		char fn[1024]; snprintf(fn, sizeof(fn), "%s/at_%02d.ppm", dd, at);
		if (FILE* f = fopen(fn, "wb")) {
			fprintf(f, "P6\n%d %d\n255\n", w, h);
			for (int k = 0; k < w * h; k++) fwrite(pal + 3 * body[k], 1, 3, f);
			fclose(f);
		}
	}
}
static inline int pg_hirez(int at) { return at >= 22 && at <= 26; }

static int s_woods = -1;
static int pg_woods(void)
{
	if (s_woods < 0) { const char* e = getenv("BOB_PERIOD_GROUND_WOODS"); s_woods = (e && atoi(e) == 1) ? 1 : 0; }
	return s_woods;
}
static int s_towns = -1;
static int pg_towns(void)
{
	if (s_towns < 0) { const char* e = getenv("BOB_PERIOD_GROUND_TOWNS"); s_towns = (e && *e && atoi(e) == 0) ? 0 : 1; }
	return s_towns;
}
static int s_ftint = -1;
static int pg_fieldtint(void)
{
	if (s_ftint < 0) { const char* e = getenv("BOB_PERIOD_GROUND_FIELDTINT"); s_ftint = (e && *e && atoi(e) == 0) ? 0 : 1; }
	return s_ftint;
}
static int s_water = -1;
static int pg_water(void)
{
	if (s_water < 0) { const char* e = getenv("BOB_PERIOD_GROUND_WATER"); s_water = (e && *e && atoi(e) == 0) ? 0 : 1; }
	return s_water;
}
static int s_prom = -1;
static int pg_prom(void)
{
	if (s_prom < 0) { const char* e = getenv("BOB_PERIOD_GROUND_PROMENADE"); s_prom = (e && *e && atoi(e) == 0) ? 0 : 1; }
	return s_prom;
}
static int s_beach = -1;
static int pg_beach(void)
{
	if (s_beach < 0) { const char* e = getenv("BOB_PERIOD_GROUND_BEACH"); s_beach = (e && *e && atoi(e) == 0) ? 0 : 1; }
	return s_beach;
}
static int s_shore = -1;
static int pg_shore(void)
{
	if (s_shore < 0) { const char* e = getenv("BOB_PERIOD_GROUND_SHORE"); s_shore = (e && *e && atoi(e) == 0) ? 0 : 1; }
	return s_shore;
}
static int s_chalk = -1;
static int pg_chalk(void)
{
	if (s_chalk < 0) { const char* e = getenv("BOB_PERIOD_GROUND_CHALK"); s_chalk = (e && *e && atoi(e) == 0) ? 0 : 1; }
	return s_chalk;
}
static int s_gameImg = -1;
static int pg_gameimg_all(void)
{
	if (s_gameImg < 0) { const char* e = getenv("BOB_PERIOD_GROUND_GAMEIMG"); s_gameImg = (e && *e && atoi(e) == 1) ? 1 : 0; }
	return s_gameImg;
}
static inline int pg_game_img_ok(int at)
{
	return pg_gameimg_all() || at <= 2 || (at >= 4 && at <= 9) || (at >= 15 && at <= 19) || at == 20 || at == 21 || (at >= 28 && at <= 30);
}
extern "C" int bob_pg_hirez_off(void)
{
	static int v = -1;
	if (v < 0) {
		const char* e = getenv("BOB_PERIOD_GROUND_HIREZ");
		v = (e && *e && atoi(e) == 1) ? 0 : (bob_pg_enabled() && pg_open()) ? 1 : 0;
		if (pg_trace()) fprintf(stderr, "[period] the game's near town images (hi-rez pass): %s\n", v ? "off (the period tile shows)" : "on");
	}
	return v;
}
static int s_rows = -1;
static int pg_rows(void)
{
	if (s_rows < 0) { const char* e = getenv("BOB_PERIOD_GROUND_FIELDROWS"); s_rows = (e && *e && atoi(e) == 0) ? 0 : 1; }
	return s_rows;
}
static int s_ftex = -1;
static int pg_fieldtex(void)
{
	if (s_ftex < 0) { const char* e = getenv("BOB_PERIOD_GROUND_FIELDTEX"); s_ftex = (e && *e && atoi(e) == 0) ? 0 : 1; }
	return s_ftex;
}
static int s_hedgeLines = -1;
static int pg_hedges(void)
{
	if (s_hedgeLines < 0) { const char* e = getenv("BOB_PERIOD_GROUND_HEDGELINES"); s_hedgeLines = (e && *e && atoi(e) == 0) ? 0 : 1; }
	return s_hedgeLines;
}
static inline int pg_grass_at(int at) { return at <= 2 || at == 4 || at == 18 || at == 19; }
static inline int pg_settle(int at) { return (at >= 22 && at <= 27) || at == 31; }
static inline int pg_settle_raised(int at) { return at == 23 || at == 25 || at == 26; }
static inline int pg_settle_level(int at) { return at == 22 ? 0 : (at == 23 || at == 24) ? 1 : 2; }
enum { SPECK_E_MAX = 28, SPM = 48, SPW = 256 + 2 * SPM };
static int s_spE = -1, s_spA = 200;
static int pg_speck(void)
{
	if (s_spE < 0) {
		s_spE = 28;
		const char* e = getenv("BOB_PERIOD_GROUND_SPECK");
		int E, A;
		if (e && *e && atoi(e) == 0) s_spE = 0;
		else if (!(e && *e) && !pg_towns()) s_spE = 0;
		else if (e && sscanf(e, "%d,%d", &E, &A) == 2 && E > 0 && A > 0) { s_spE = E > SPECK_E_MAX ? SPECK_E_MAX : E; s_spA = A; }
	}
	return s_spE;
}

static inline uint64_t mixstep(uint64_t h, uint64_t v)
{
	h ^= v; h += 0x9E3779B97F4A7C15ull;
	h = (h ^ (h >> 30)) * 0xBF58476D1CE4E5B9ull;
	h = (h ^ (h >> 27)) * 0x94D049BB133111EBull;
	return h ^ (h >> 31);
}
static inline uint64_t mixn(const int64_t* v, int n)
{
	uint64_t h = 0x9E3779B97F4A7C15ull;
	for (int k = 0; k < n; k++) h = mixstep(h, (uint64_t)v[k]);
	return h;
}
static inline int ifloor(double x) { int i = (int)x; return i - (x < (double)i); }
static inline double u01(uint64_t h) { return (double)(h >> 11) * (1.0 / 9007199254740992.0); }

static const double CELL_M = 2000.0, TEX_M = 5.12;
static int pg_region(double u, double v)
{
	const int country = ((u - s_cline[0]) * s_cline[3] - (v - s_cline[1]) * s_cline[2] <= 0.0) ? 0 : 1;
	const double lat = s_ll[0] * u + s_ll[1] * v + s_ll[2];
	const double lon = s_ll[3] * u + s_ll[4] * v + s_ll[5];
	const double kx = 0.6293203910498375;
	int best = 0; double bd = 1e300;
	for (int r = 0; r < s_nreg; r++) {
		if (s_reg[r].country != country) continue;
		double dl = lat - s_reg[r].lat, dn = (lon - s_reg[r].lon) * kx, d = dl * dl + dn * dn;
		if (d < bd) { bd = d; best = r; }
	}
	return best;
}

struct CellE { int64_t cx, cy; double ca, sa; int ok; };
struct RowE  { int64_t cx, cy, row; int reg; double ln, off; int ok; };
struct FldE  { int64_t cx, cy, row, col; int reg; uint64_t t; int ok; };
static CellE s_cc[16];
static RowE  s_rc[256];
static FldE  s_fc[1024];
static inline uint32_t skey(int64_t a, int64_t b, int64_t c, int64_t d, int e)
{
	uint32_t h = (uint32_t)a * 0x9E3779B1u ^ (uint32_t)b * 0x85EBCA77u ^ (uint32_t)c * 0xC2B2AE3Du ^ (uint32_t)d * 0x27D4EB2Fu
	           ^ (uint32_t)e * 0x165667B1u;
	return h ^ (h >> 15);
}

static int s_fuse = 4;
static int8_t s_regA[256 * 256];
static float s_edgeA[256 * 256];
struct FurE { int64_t gx, gy; double F; double sx[9], sy[9]; int64_t cx[9], cy[9]; int ok; };
static FurE s_furc[8];
static inline uint64_t mx2(int64_t a, int64_t b, int64_t c) { int64_t k[3] = { a, b, c }; return mixn(k, 3); }
struct FurA { int64_t fx, fy; int reg; double ca, sa, off; uint64_t fid, tf; int ok; };
struct FurB { int64_t fx, fy, b; int reg, k; double bq[5]; int ok; };
struct FurP { int64_t fx, fy, b, s; int reg, cut; double c; int ok; };
struct FurQ { int64_t fx, fy, b, s, part; int reg, use, k2; uint64_t tt; int ok; };
struct FurW { double x, F; double w; int ok; };
static FurA s_fa[256]; static FurB s_fb[1024]; static FurP s_fp[2048]; static FurQ s_fq[2048]; static FurW s_fwu[512], s_fwv[512];
static inline double fur_warp(FurW* tab, double x, double F, double per, double ph)
{
	uint64_t bits; memcpy(&bits, &x, 8);
	FurW& e = tab[(bits ^ (bits >> 29) ^ (bits >> 41)) & 511];
	if (!e.ok || e.x != x || e.F != F) { e.x = x; e.F = F; e.w = 0.08 * F * sin(x * (2 * M_PI / (per * F)) + ph); e.ok = 1; }
	return e.w;
}
static uint64_t pg_field_furlong(double u, double v, int reg, double* ru, double* rv, double* edge)
{
	static double mU = -1e300, mV = 0, mRu = 0, mRv = 0, mEdge = 0; static int mReg = -1, mUse = 4; static uint64_t mT = 0;
	if (u == mU && v == mV && reg == mReg) { *ru = mRu; *rv = mRv; if (edge) *edge = mEdge; s_fuse = mUse; return mT; }
	double edgeL = 0; if (!edge) edge = &edgeL;
	const Region& R = s_reg[reg];
	const double F = R.F, B = R.B;
	const double wu = u + fur_warp(s_fwv, v, F, 3.1, 0.7);
	const double wv = v + fur_warp(s_fwu, u, F, 2.7, 2.1);
	const int64_t gx = (int64_t)ifloor(wu / F), gy = (int64_t)ifloor(wv / F);
	FurE& ce = s_furc[(skey(gx, gy, (int64_t)F, 0, reg) >> 3) & 7];
	if (!ce.ok || ce.gx != gx || ce.gy != gy || ce.F != F) {
		int n = 0;
		for (int dy = -1; dy <= 1; dy++)
			for (int dx = -1; dx <= 1; dx++, n++) {
				const int64_t cx = gx + dx, cy = gy + dy;
				ce.cx[n] = cx; ce.cy[n] = cy;
				ce.sx[n] = ((double)cx + 0.1 + 0.8 * u01(mx2(cx, cy, 21))) * F;
				ce.sy[n] = ((double)cy + 0.1 + 0.8 * u01(mx2(cx, cy, 22))) * F;
			}
		ce.gx = gx; ce.gy = gy; ce.F = F; ce.ok = 1;
	}
	int bi = 0; double bd = 1e300, bd2 = 1e300; int bi2 = 0;
	for (int n = 0; n < 9; n++) {
		const double d = (wu - ce.sx[n]) * (wu - ce.sx[n]) + (wv - ce.sy[n]) * (wv - ce.sy[n]);
		if (d < bd) { bd2 = bd; bi2 = bi; bd = d; bi = n; } else if (d < bd2) { bd2 = d; bi2 = n; }
	}
	const int64_t fx = ce.cx[bi], fy = ce.cy[bi];
	const double sx = ce.sx[bi], sy = ce.sy[bi];
	FurA& fa = s_fa[skey(fx, fy, 0, 0, reg) & 255];
	if (!fa.ok || fa.fx != fx || fa.fy != fy || fa.reg != reg) {
		const int64_t ax = (int64_t)ifloor(sx / (5 * F)), ay = (int64_t)ifloor(sy / (5 * F));
		const double ang = u01(mx2(ax, ay, 24)) * M_PI + (u01(mx2(fx, fy, 25)) < 0.40 ? 0.5 * M_PI : 0.0) +
		                   (u01(mx2(fx, fy, 26)) - 0.5) * 0.2;
		fa.ca = cos(ang); fa.sa = sin(ang); fa.off = u01(mx2(fx, fy, 27)) * B;
		fa.fid = mx2(fx, fy, 34);
		int64_t kf[2] = { (int64_t)fa.fid, 6 }; fa.tf = mixn(kf, 2);
		fa.fx = fx; fa.fy = fy; fa.reg = reg; fa.ok = 1;
	}
	const double lu = u - sx, lv = v - sy;
	*ru = lu * fa.ca + lv * fa.sa; *rv = -lu * fa.sa + lv * fa.ca;
	const double w = *rv + fa.off;
	const int64_t b = (int64_t)ifloor(w / B);
	const double t = w / B - (double)b;
	FurB& fb = s_fb[skey(fx, fy, b, 0, reg) & 1023];
	if (!fb.ok || fb.fx != fx || fb.fy != fy || fb.b != b || fb.reg != reg) {
		int64_t k4[4] = { fx, fy, b, 28 };
		const double xk = u01(mixn(k4, 4));
		int k = 0; while (k < R.nstr && R.scum[k] <= xk) k++;
		if (k > R.nstr - 1) k = R.nstr - 1;
		k += 1;
		fb.k = k;
		for (int q = 1; q <= 4; q++) {
			int64_t k5[5] = { fx, fy, b, q, 29 };
			fb.bq[q] = q < k ? ((double)q + 0.4 * (u01(mixn(k5, 5)) - 0.5)) / (double)k : 2.0;
		}
		fb.fx = fx; fb.fy = fy; fb.b = b; fb.reg = reg; fb.ok = 1;
	}
	const int k = fb.k;
	int64_t sidx = 0; double lo = 0.0, hi = 1.0;
	for (int q = 1; q < k; q++) { const double bq = fb.bq[q]; if (t >= bq) { sidx++; lo = bq; } else if (bq < hi) hi = bq; }
	FurP& fp = s_fp[skey(fx, fy, b, sidx, reg) & 2047];
	if (!fp.ok || fp.fx != fx || fp.fy != fy || fp.b != b || fp.s != sidx || fp.reg != reg) {
		int64_t k5a[5] = { fx, fy, b, sidx, 30 }, k5b[5] = { fx, fy, b, sidx, 31 };
		fp.cut = u01(mixn(k5a, 5)) < R.split;
		fp.c = (u01(mixn(k5b, 5)) - 0.5) * 0.7 * F;
		fp.fx = fx; fp.fy = fy; fp.b = b; fp.s = sidx; fp.reg = reg; fp.ok = 1;
	}
	const int cut = fp.cut; const double c = fp.c;
	const int64_t part = (cut && *ru >= c) ? 1 : 0;
	FurQ& fq = s_fq[(skey(fx, fy, b, sidx, reg) ^ (uint32_t)part * 0x9E3779B1u) & 2047];
	if (!fq.ok || fq.fx != fx || fq.fy != fy || fq.b != b || fq.s != sidx || fq.part != part || fq.reg != reg) {
		int64_t k6[6] = { fx, fy, b, sidx, part, 32 };
		const uint64_t pid = mixn(k6, 6);
		int64_t kp[2] = { (int64_t)pid, 33 };
		const int sole = u01(mixn(kp, 2)) < R.sole;
		int64_t ku[2] = { (int64_t)(sole ? fa.fid : pid), 5 };
		const double xu = u01(mixn(ku, 2));
		int use = 0; while (use < 4 && R.cum[use] <= xu) use++;
		if (use > 3) use = 3;
		static const int USECLS[4] = { 4, 5, 8, 7 };
		int64_t kt[2] = { (int64_t)pid, 6 };
		uint64_t tt = mixn(kt, 2);
		if (sole) tt = (tt & ~(0xFull << 44)) | (fa.tf & (0xFull << 44));
		if (k >= 2) tt &= ~1ull;
		fq.use = USECLS[use]; fq.tt = tt;
		fq.fx = fx; fq.fy = fy; fq.b = b; fq.s = sidx; fq.part = part; fq.reg = reg; fq.ok = 1;
	}
	s_fuse = fq.use;
	{
		double d = (t - lo < hi - t ? t - lo : hi - t) * B;
		if (cut) { const double dc = fabs(*ru - c); if (dc < d) d = dc; }
		const double ex = ce.sx[bi2] - sx, ey = ce.sy[bi2] - sy, el = sqrt(ex * ex + ey * ey);
		if (el > 1e-6) { const double df = (bd2 - bd) / (2.0 * el); if (df < d) d = df; }
		*edge = d;
	}
	mU = u; mV = v; mReg = reg; mRu = *ru; mRv = *rv; mEdge = *edge; mUse = s_fuse; mT = fq.tt;
	return fq.tt;
}

static uint64_t pg_field(double u, double v, double wuoff, double wvoff, int reg, double* ru, double* rv,
                         double* edge = NULL)
{
	if (s_reg[reg].furlong) return pg_field_furlong(u, v, reg, ru, rv, edge);
	const double width = s_reg[reg].width, length = s_reg[reg].length;
	const double wu = u + wuoff, wv = v + wvoff;
	const int64_t cx = (int64_t)ifloor(wu / CELL_M), cy = (int64_t)ifloor(wv / CELL_M);
	CellE& ce = s_cc[skey(cx, cy, 0, 0, 0) & 15];
	if (!ce.ok || ce.cx != cx || ce.cy != cy) {
		int64_t k[3] = { cx, cy, 1 };
		double ang = u01(mixn(k, 3)) * M_PI;
		ce.cx = cx; ce.cy = cy; ce.ca = cos(ang); ce.sa = sin(ang); ce.ok = 1;
	}
	const double lu = u - cx * CELL_M, lv = v - cy * CELL_M;
	*ru = lu * ce.ca + lv * ce.sa; *rv = -lu * ce.sa + lv * ce.ca;
	const int64_t row = (int64_t)ifloor(*rv / width);
	RowE& re = s_rc[skey(cx, cy, row, 0, reg) & 255];
	if (!re.ok || re.cx != cx || re.cy != cy || re.row != row || re.reg != reg) {
		int64_t k2[4] = { cx, cy, row, 2 }, k3[4] = { cx, cy, row, 3 };
		re.ln = length * (0.6 + 0.8 * u01(mixn(k2, 4)));
		re.off = u01(mixn(k3, 4)) * re.ln;
		re.cx = cx; re.cy = cy; re.row = row; re.reg = reg; re.ok = 1;
	}
	const int64_t col = (int64_t)ifloor((*ru + re.off) / re.ln);
	if (edge) {
		const double fr = *rv - (double)row * width, fc = *ru + re.off - (double)col * re.ln;
		double d = fr < width - fr ? fr : width - fr;
		const double dc = fc < re.ln - fc ? fc : re.ln - fc;
		*edge = d < dc ? d : dc;
	}
	FldE& fe = s_fc[skey(cx, cy, row, col, reg) & 1023];
	if (!fe.ok || fe.cx != cx || fe.cy != cy || fe.row != row || fe.col != col || fe.reg != reg) {
		int64_t k4[5] = { cx, cy, row, col, 4 };
		fe.t = mixstep(mixstep(0x9E3779B97F4A7C15ull, mixn(k4, 5)), 6);
		fe.cx = cx; fe.cy = cy; fe.row = row; fe.col = col; fe.reg = reg; fe.ok = 1;
	}
	return fe.t;
}

struct Poly { int at, rot, hirez; };
enum { MAXPOLY = 4095 };
static Poly s_poly[MAXPOLY + 1];
static int s_npoly = 0;
static uint16_t s_pix[256 * 256];
static float s_h[256 * 256];
static int s_hAny = 0;
static int s_bx = -1, s_bz = -1, s_kind = 0, s_cls = 0, s_res = 0, s_rez = 0, s_active = 0, s_townsOnly = 0, s_inlandWater = 0;
static const uint8_t* s_chunk = NULL;
static struct timespec s_t0;
static double s_buildMs = 0;
static unsigned char* s_lastBody = NULL;
static unsigned char* s_lastPal = NULL;

void bob_pg_set_block(int bx, int bz) { s_bx = bx; s_bz = bz; }
int bob_pg_swappable(int at)
{
	if (at == 20  && pg_water() && s_inlandWater) return 1;
	if (at == 20  || at == 21  || at == 30 ) return 0;
	if (at == 15  && !pg_woods()) return 0;
	if (pg_settle(at) && !pg_towns()) return 0;
	return 1;
}
int bob_pg_no_hedges(void) { return bob_pg_enabled() && pg_open(); }
extern "C" uint64_t bob_pg_field_at(double u, double v)
{
	if (!bob_pg_enabled() || !pg_open() || s_nreg <= 0) return 0;
	const double wuoff = 250.0 * sin(v * (2 * M_PI / 1700.0) + 1.3), wvoff = 250.0 * sin(u * (2 * M_PI / 2300.0) + 0.4);
	double ru, rv;
	return pg_field(u, v, wuoff, wvoff, pg_region(u, v), &ru, &rv) | 1ull;
}
int bob_pg_tile_active(void) { return s_active; }
void bob_pg_block(int* bx, int* bz) { *bx = s_bx; *bz = s_bz; }
int bob_pg_class_at(int x, int y)
{
	if (!s_active) return -1;
	if (x < 0) x = 0; else if (x > 255) x = 255;
	if (y < 0) y = 0; else if (y > 255) y = 255;
	if (!s_chunk) return s_cls;
	const int jr = 255 - y;
	return s_res == 128 ? s_chunk[(jr >> 1) * 128 + (x >> 1)] : s_chunk[jr * 256 + x];
}
long bob_pg_inflate(const unsigned char* src, unsigned long n, unsigned char* out, unsigned long cap)
{
	return zinflate(src, n, out, cap);
}

static uint8_t s_tcls[256 * 256];
static uint8_t s_wc[SPW * SPW];
struct SRun { int16_t y, x0, x1; int32_t parent, next; };
static SRun s_run[SPW * (SPW / 2 + 1)];
static int32_t s_rowFirst[SPW + 1];
static int s_nSpeck = 0, s_nSpeckPx = 0, s_nKeepSet = 0, s_nSwapSet = 0;
static double s_speckMs = 0;
static inline int pg_built(int c) { return c >= 9 && c <= 11; }
static inline int32_t run_find(int32_t r)
{
	while (s_run[r].parent != r) { s_run[r].parent = s_run[s_run[r].parent].parent; r = s_run[r].parent; }
	return r;
}
struct SGrp { int16_t mnx, mxx, mny, mxy; int32_t area, first; int edge; };
static SGrp s_grp[SPW * (SPW / 2 + 1)];

static void pg_classes(void)
{
	s_nSpeck = s_nSpeckPx = 0; s_speckMs = 0;
	const int lo = (s_res == 128);
	int any = 0;
	for (int j = 0; j < 256; j++) {
		const int jr = 255 - j;
		for (int i = 0; i < 256; i++) {
			const int c = s_chunk ? s_chunk[lo ? ((jr >> 1) * 128 + (i >> 1)) : (jr * 256 + i)] : s_cls;
			s_tcls[j * 256 + i] = (uint8_t)c;
			any |= pg_built(c);
		}
	}
	const int E = pg_speck(), A = s_spA;
	if (!any || !E || (!s_chunk && pg_built(s_cls))) return;
	struct timespec t0, t1; clock_gettime(CLOCK_MONOTONIC, &t0);
	for (int dz = -1; dz <= 1; dz++)
		for (int dx = -1; dx <= 1; dx++) {
			int kind, cls, res;
			const uint8_t* ch = pg_chunk(s_bx + dx, s_bz + dz, &kind, &cls, &res);
			const int u = (!ch && kind == K_UNIFORM) ? cls : 0, l = (res == 128);
			int x0 = SPM + 256 * dx, y0 = SPM + 256 * dz;
			int wx0 = x0 < 0 ? 0 : x0, wx1 = x0 + 256 > SPW ? SPW : x0 + 256;
			int wy0 = y0 < 0 ? 0 : y0, wy1 = y0 + 256 > SPW ? SPW : y0 + 256;
			for (int wy = wy0; wy < wy1; wy++) {
				const int jr = 255 - (wy - y0);
				uint8_t* row = s_wc + wy * SPW;
				if (!ch) memset(row + wx0, u, (size_t)(wx1 - wx0));
				else if (!l) memcpy(row + wx0, ch + jr * 256 + (wx0 - x0), (size_t)(wx1 - wx0));
				else {
					const uint8_t* src = ch + (jr >> 1) * 128;
					for (int wx = wx0; wx < wx1; wx++) row[wx] = src[(wx - x0) >> 1];
				}
			}
		}
	{ int k2, c2, r2; s_chunk = pg_chunk(s_bx, s_bz, &k2, &c2, &r2); }
	int32_t nr = 0;
	for (int y = 0; y < SPW; y++) {
		s_rowFirst[y] = nr;
		const uint8_t* row = s_wc + y * SPW;
		for (int x = 0; x < SPW; ) {
			if (!pg_built(row[x])) { x++; continue; }
			int x1 = x;
			while (x1 + 1 < SPW && pg_built(row[x1 + 1])) x1++;
			SRun& r = s_run[nr];
			r.y = (int16_t)y; r.x0 = (int16_t)x; r.x1 = (int16_t)x1; r.parent = nr; r.next = -1;
			if (y > 0)
				for (int32_t q = s_rowFirst[y - 1]; q < s_rowFirst[y]; q++) {
					if (s_run[q].x1 < x - 1) continue;
					if (s_run[q].x0 > x1 + 1) break;
					int32_t a = run_find(q), b = run_find(nr);
					if (a != b) { if (a < b) s_run[b].parent = a; else s_run[a].parent = b; }
				}
			nr++;
			x = x1 + 1;
		}
	}
	s_rowFirst[SPW] = nr;
	for (int32_t r = 0; r < nr; r++) {
		const int32_t g = run_find(r);
		SGrp& G = s_grp[g];
		const SRun& R = s_run[r];
		const int edge = R.y == 0 || R.y == SPW - 1 || R.x0 == 0 || R.x1 == SPW - 1;
		if (g == r) { G.mnx = R.x0; G.mxx = R.x1; G.mny = G.mxy = R.y; G.area = 0; G.first = -1; G.edge = 0; }
		G.mnx = R.x0 < G.mnx ? R.x0 : G.mnx; G.mxx = R.x1 > G.mxx ? R.x1 : G.mxx;
		G.mny = R.y < G.mny ? R.y : G.mny; G.mxy = R.y > G.mxy ? R.y : G.mxy;
		G.area += R.x1 - R.x0 + 1; G.edge |= edge;
		s_run[r].next = G.first; G.first = r;
	}
	static uint8_t mask[(SPECK_E_MAX + 22) * (SPECK_E_MAX + 22)];
	for (int32_t g = 0; g < nr; g++) {
		if (s_run[g].parent != g) continue;
		const SGrp& G = s_grp[g];
		const int mnx = G.mnx, mxx = G.mxx, mny = G.mny, mxy = G.mxy;
		if (G.edge || mxx - mnx + 1 > E || mxy - mny + 1 > E || G.area >= A) continue;
		if (mxx + 5 < SPM || mnx - 5 > SPM + 255 || mxy + 5 < SPM || mny - 5 > SPM + 255) continue;
		int hist[16]; memset(hist, 0, sizeof(hist));
		for (int y = mny - 6; y <= mxy + 6; y++)
			for (int x = mnx - 6; x <= mxx + 6; x++) {
				const int c = s_wc[y * SPW + x];
				if (c >= 3 && c < 16 && !pg_built(c)) hist[c]++;
			}
		int fill = 5, best = 0;
		for (int c = 3; c < 16; c++) if (c != 8 && hist[c] > best) { best = hist[c]; fill = c; }
		if (!best && hist[8]) fill = 8;
		const int mw = mxx - mnx + 21, ox = mnx - 10, oy = mny - 10;
		memset(mask, 0, (size_t)mw * (size_t)(mxy - mny + 21));
		for (int32_t r = G.first; r >= 0; r = s_run[r].next)
			for (int x = s_run[r].x0; x <= s_run[r].x1; x++) {
				mask[(s_run[r].y - oy) * mw + (x - ox)] = 1;
				const int tx = x - SPM, ty = s_run[r].y - SPM;
				if (tx >= 0 && tx < 256 && ty >= 0 && ty < 256) { s_tcls[ty * 256 + tx] = (uint8_t)fill; s_nSpeckPx++; }
			}
		if (fill != 8)
			for (int y = mny - 5; y <= mxy + 5; y++)
				for (int x = mnx - 5; x <= mxx + 5; x++) {
					if (s_wc[y * SPW + x] != 8) continue;
					const int tx = x - SPM, ty = y - SPM;
					if (tx < 0 || tx > 255 || ty < 0 || ty > 255) continue;
					int near = 0, other = 0;
					for (int yy = y - 5; yy <= y + 5 && !other; yy++)
						for (int xx = x - 5; xx <= x + 5; xx++) {
							if (!pg_built(s_wc[yy * SPW + xx])) continue;
							if (mask[(yy - oy) * mw + (xx - ox)]) near = 1; else { other = 1; break; }
						}
					if (near && !other) s_tcls[ty * 256 + tx] = (uint8_t)fill;
				}
		s_nSpeck++;
	}
	clock_gettime(CLOCK_MONOTONIC, &t1);
	s_speckMs = (t1.tv_sec - t0.tv_sec) * 1e3 + (t1.tv_nsec - t0.tv_nsec) * 1e-6;
}

void bob_pg_tile_start(void)
{
	s_active = 0; s_kind = -2; s_npoly = 0; s_buildMs = 0;
	clock_gettime(CLOCK_MONOTONIC, &s_t0);
}

int bob_pg_tile_begin(int rezTexture)
{
	s_rez = rezTexture;
	s_active = 0; s_npoly = 0; s_chunk = NULL;
	if (!bob_pg_enabled()) { s_kind = -2; return 0; }
	s_inlandWater = 0;
	struct WE { int bx, bz, v; };
	static WE wcache[64]; static int winit = 0;
	if (!winit) { for (int k = 0; k < 64; k++) wcache[k].v = -1; winit = 1; }
	WE& we = wcache[((s_bx * 31) ^ (s_bz * 17)) & 63];
	if ((pg_water() || pg_beach()) && we.v >= 0 && we.bx == s_bx && we.bz == s_bz) s_inlandWater = we.v;
	else if ((pg_water() || pg_beach()) && pg_shore()) {
		int coastal = 0;
		for (int dz = -2; dz <= 2 && !coastal; dz++)
			for (int dx = -2; dx <= 2 && !coastal; dx++) {
				int kind, cls, res;
				const uint8_t* ch = pg_chunk(s_bx + dx, s_bz + dz, &kind, &cls, &res);
				if (ch) { long n = 0; for (int q = 0; q < res * res; q++) n += ch[q] == 2; coastal = n * 4 >= 3L * res * res; }
				else coastal = kind == K_ABSENT || kind < 0 || (kind == K_UNIFORM && cls == 2);
			}
		s_inlandWater = !coastal;
		we.bx = s_bx; we.bz = s_bz; we.v = s_inlandWater;
	}
	else if (pg_water() || pg_beach()) {
		long sea = 0;
		for (int dz = -1; dz <= 1; dz++)
			for (int dx = -1; dx <= 1; dx++) {
				int kind, cls, res;
				const uint8_t* ch = pg_chunk(s_bx + dx, s_bz + dz, &kind, &cls, &res);
				if (ch) { long n = 0; for (int q = 0; q < res * res; q++) n += ch[q] == 2; sea += res == 128 ? 4 * n : n; }
				else if (kind == K_ABSENT || kind < 0 || (kind == K_UNIFORM && cls == 2)) sea += 65536;
			}
		s_inlandWater = sea * 2 < 9L * 65536;
		we.bx = s_bx; we.bz = s_bz; we.v = s_inlandWater;
	}
	s_chunk = pg_chunk(s_bx, s_bz, &s_kind, &s_cls, &s_res);
	s_townsOnly = 0;
	if (s_kind == K_UNIFORM && s_cls >= 3) s_active = 1;
	else if (s_chunk) s_active = 1;
	else if (s_kind >= 0 && pg_towns() && pg_open()) {
		s_active = 1; s_townsOnly = 1; s_cls = 0;
	}
	if (s_active) { memset(s_pix, 0, sizeof(s_pix)); s_hAny = 0; pg_classes(); pgx_tile(); }
	return s_active;
}

void bob_pg_poly(int at, int rot, int hirez)
{
	if (!s_active) return;
	if (s_npoly >= MAXPOLY) { s_npoly = MAXPOLY + 1; return; }
	Poly& p = s_poly[s_npoly++];
	p.at = at & 31; p.rot = rot & 3; p.hirez = hirez;
}

static const float* s_triAlt = NULL;
static void raster_tri(int x0, int y0, int x1, int y1, int x2, int y2, uint16_t id)
{
	x0 *= 2; y0 *= 2; x1 *= 2; y1 *= 2; x2 *= 2; y2 *= 2;
	long area = (long)(x1 - x0) * (y2 - y0) - (long)(y1 - y0) * (x2 - x0);
	if (area == 0) return;
	int mnx = x0 < x1 ? x0 : x1; if (x2 < mnx) mnx = x2;
	int mxx = x0 > x1 ? x0 : x1; if (x2 > mxx) mxx = x2;
	int mny = y0 < y1 ? y0 : y1; if (y2 < mny) mny = y2;
	int mxy = y0 > y1 ? y0 : y1; if (y2 > mxy) mxy = y2;
	int i0 = mnx / 2 - 1, i1 = mxx / 2 + 1, j0 = mny / 2 - 1, j1 = mxy / 2 + 1;
	if (i0 < 0) i0 = 0;
	if (j0 < 0) j0 = 0;
	if (i1 > 255) i1 = 255;
	if (j1 > 255) j1 = 255;
	for (int j = j0; j <= j1; j++) {
		int py = 2 * j + 1;
		for (int i = i0; i <= i1; i++) {
			int px = 2 * i + 1;
			long e0 = (long)(x1 - x0) * (py - y0) - (long)(y1 - y0) * (px - x0);
			long e1 = (long)(x2 - x1) * (py - y1) - (long)(y2 - y1) * (px - x1);
			long e2 = (long)(x0 - x2) * (py - y2) - (long)(y0 - y2) * (px - x2);
			if (area > 0 ? (e0 >= 0 && e1 >= 0 && e2 >= 0) : (e0 <= 0 && e1 <= 0 && e2 <= 0)) {
				s_pix[j * 256 + i] = id;
				if (s_triAlt)
					s_h[j * 256 + i] = (float)((e1 * (double)s_triAlt[0] + e2 * (double)s_triAlt[1] + e0 * (double)s_triAlt[2]) / (double)area);
			}
		}
	}
}

void bob_pg_fan(const int* xy, int n)
{
	if (!s_active || s_npoly < 1 || s_npoly > MAXPOLY || n < 3) return;
	uint16_t id = (uint16_t)s_npoly;
	for (int k = 1; k + 1 < n; k++)
		raster_tri(xy[0], xy[1], xy[2 * k], xy[2 * k + 1], xy[2 * k + 2], xy[2 * k + 3], id);
}
void bob_pg_fan_alt(const int* xy, const int* alt, int n)
{
	if (!s_active || s_npoly < 1 || s_npoly > MAXPOLY || n < 3) return;
	uint16_t id = (uint16_t)s_npoly;
	float a[3];
	s_triAlt = a; s_hAny = 1;
	for (int k = 1; k + 1 < n; k++) {
		a[0] = alt[0] * 0.04f; a[1] = alt[k] * 0.04f; a[2] = alt[k + 1] * 0.04f;
		raster_tri(xy[0], xy[1], xy[2 * k], xy[2 * k + 1], xy[2 * k + 2], xy[2 * k + 3], id);
	}
	s_triAlt = NULL;
}

enum { SRC_GREY = 32 * 256, SRC_TINT = SRC_GREY + 1, SRC_FTINT = SRC_TINT + 4 * 8192, NFTINT = 8,
       NFTSET = 2 * NFTINT,
       SRC_STREET = SRC_FTINT + NFTSET * 8192, NSTREET = 8, SRC_HEDGE = SRC_STREET + NSTREET, NHEDGE = 4,
       SRC_PROM = SRC_HEDGE + NHEDGE, NPROM = 3, SRC_WATER = SRC_PROM + NPROM, NWATER = 4, SRC_PATH = SRC_WATER + NWATER,
       NPATH = 2,
       SRC_XTINT = SRC_PATH + NPATH, NXTINT = 8, SRC_XFLAT = SRC_XTINT + NXTINT * 8192, NXFLAT = 2,
       SRC_FTEX = SRC_XFLAT + NXFLAT, NFXC = 8, NFXL = 6,
       SRC_RGB = SRC_FTEX + NFXC * NFXL * 8192,
       NSRC = SRC_RGB + 64 * 64 * 64 };
static const uint8_t PATH_RGB[NPATH][3] = { {204, 194, 164}, {192, 182, 152} };
static const uint8_t WATER_RGB[NWATER][3] = { {46, 58, 66}, {50, 62, 70}, {43, 55, 63}, {55, 67, 74} };
static const uint8_t PROM_RGB[NPROM][3] = { {180, 178, 168}, {170, 168, 160}, {188, 186, 176} };
static const uint8_t HEDGE_RGB[NHEDGE][3] = { {40, 56, 26}, {34, 50, 22}, {46, 62, 30}, {24, 36, 17} };
static const uint32_t SRC_NONE = 0xFFFFFFFFu;
static const uint8_t FT_RGB[NFTINT][3] = { {182, 150, 78}, {204, 186, 120}, {118, 90, 64}, {160, 112, 98},
                                           {98, 142, 54}, {60, 94, 42}, {152, 160, 78}, {112, 114, 58} };
static const double FT_F[NFTINT] = { 0.55, 0.50, 0.60, 0.60, 0.45, 0.45, 0.45, 0.45 };
enum { FX_PLOUGH = 0, FX_PLOUGH2 = 1, FX_STUBBLE = 2, FX_WHEAT = 3, FX_PASTURE = 4, FX_PASTURE2 = 5, FX_HAY = 6, FX_GREEN = 7 };
static const uint8_t FX_RGB[NFXC][3] = { {164, 114, 98}, {128, 96, 70}, {212, 192, 132}, {198, 164, 86},
                                         {96, 138, 56}, {70, 104, 46}, {160, 166, 86}, {116, 150, 64} };
static const double FX_F[NFXC] = { 0.62, 0.62, 0.60, 0.58, 0.45, 0.45, 0.50, 0.45 };
static const double FX_LUM[NFXL] = { 0.82, 0.89, 0.95, 1.00, 1.05, 1.11 };
static const double TINT_F[4] = { 0.15, 0.22, 0.30, 0.38 };
static const uint8_t BUILT_GREY[3] = { 100, 114, 76 };
static const uint8_t STREET_RGB[NSTREET][3] = { {120, 118, 108}, {126, 123, 112}, {114, 112, 104}, {130, 126, 116},
                                                 {90, 90, 88}, {96, 95, 92}, {85, 85, 83}, {101, 99, 95} };
static inline int pmod(long a, int m) { long r = a % m; return (int)(r < 0 ? r + m : r); }
static inline uint32_t img_src(int at, long iu, long iv)
{
	const Img& g = s_img[at];
	if (!g.body || !g.pal || g.w <= 0 || g.h <= 0) return SRC_GREY;
	return (uint32_t)(at * 256 + g.body[pmod(iv, g.h) * g.w + pmod(iu, g.w)]);
}
static void pgx_rgb(int s, uint8_t* rgb);
static inline void src_rgb(int s, uint8_t* rgb)
{
	if (s >= SRC_RGB) { const int q = s - SRC_RGB; rgb[0] = (uint8_t)(((q >> 12) & 63) * 4 + 2); rgb[1] = (uint8_t)(((q >> 6) & 63) * 4 + 2); rgb[2] = (uint8_t)((q & 63) * 4 + 2); return; }
	if (s >= SRC_FTEX) {
		const int k = (s - SRC_FTEX) / 8192, b = (s - SRC_FTEX) % 8192, kc = k / NFXL, l = k % NFXL;
		uint8_t c[3]; src_rgb(b, c);
		for (int a = 0; a < 3; a++) {
			const double x = (c[a] + (FX_RGB[kc][a] - c[a]) * FX_F[kc]) * FX_LUM[l] + 0.5;
			rgb[a] = (uint8_t)(x > 255.0 ? 255.0 : x);
		}
		return;
	}
	if (s >= SRC_XTINT) { pgx_rgb(s, rgb); return; }
	if (s >= SRC_PATH) { const uint8_t* q = PATH_RGB[(s - SRC_PATH) % NPATH]; rgb[0] = q[0]; rgb[1] = q[1]; rgb[2] = q[2]; return; }
	if (s >= SRC_WATER) { const uint8_t* q = WATER_RGB[(s - SRC_WATER) % NWATER]; rgb[0] = q[0]; rgb[1] = q[1]; rgb[2] = q[2]; return; }
	if (s >= SRC_PROM) { const uint8_t* q = PROM_RGB[(s - SRC_PROM) % NPROM]; rgb[0] = q[0]; rgb[1] = q[1]; rgb[2] = q[2]; return; }
	if (s >= SRC_HEDGE) { const uint8_t* q = HEDGE_RGB[(s - SRC_HEDGE) % NHEDGE]; rgb[0] = q[0]; rgb[1] = q[1]; rgb[2] = q[2]; return; }
	if (s >= SRC_STREET) { const uint8_t* q = STREET_RGB[(s - SRC_STREET) % NSTREET]; rgb[0] = q[0]; rgb[1] = q[1]; rgb[2] = q[2]; return; }
	if (s >= SRC_FTINT) {
		const int k = (s - SRC_FTINT) / 8192, b = (s - SRC_FTINT) % 8192, kc = k & 7;
		const double f = k < NFTINT ? FT_F[kc] : (FT_F[kc] + 0.2 > 0.85 ? 0.85 : FT_F[kc] + 0.2);
		uint8_t c[3]; src_rgb(b, c);
		for (int a = 0; a < 3; a++) rgb[a] = (uint8_t)(c[a] + (FT_RGB[kc][a] - c[a]) * f + 0.5);
		return;
	}
	if (s >= SRC_TINT) {
		const int k = (s - SRC_TINT) / 8192, b = (s - SRC_TINT) % 8192;
		uint8_t c[3]; src_rgb(b, c);
		for (int a = 0; a < 3; a++) rgb[a] = (uint8_t)(c[a] + (BUILT_GREY[a] - c[a]) * TINT_F[k] + 0.5);
		return;
	}
	if (s >= SRC_GREY || !s_img[s >> 8].pal) { rgb[0] = rgb[1] = rgb[2] = 128; return; }
	const uint8_t* p = s_img[s >> 8].pal + 3 * (s & 255);
	rgb[0] = p[0]; rgb[1] = p[1]; rgb[2] = p[2];
}
static const int BUILT_AT[5] = { 3, 1, 3, 19, 1 };
static const double ST_D = 56.0, ST_HW = 4.0, ST_X = 112.0, REG_M = 1310.72 / 4.0;
static inline uint64_t pg_smix(uint64_t x)
{
	x += 0x9E3779B97F4A7C15ull;
	uint64_t z = x;
	z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9ull;
	z = (z ^ (z >> 27)) * 0x94D049BB133111EBull;
	return z ^ (z >> 31);
}
static FILE* s_of = NULL;
static int s_ofState = 0;
static uint32_t s_oIdx2 = 0;
static int pg_obj_open(void)
{
	if (s_ofState) return s_ofState > 0;
	s_ofState = -1;
	char path[1024];
	const char* e = getenv("BOB_SCENERY_FILE");
	if (e && *e) snprintf(path, sizeof(path), "%s", e);
	else {
		const char* r = getenv("BOB_PERIOD_GROUND_FILE");
		if (!r || !*r) r = "Landscap/bobluc1.bin";
		const char* sl = strrchr(r, '/');
		if (sl) snprintf(path, sizeof(path), "%.*s/bobobj1.bin", (int)(sl - r), r);
		else snprintf(path, sizeof(path), "bobobj1.bin");
	}
	s_of = fopen(path, "rb");
	uint8_t h[64];
	if (!s_of || fread(h, 1, 64, s_of) != 64 || memcmp(h, "BOBOBJ1\0", 8) != 0) {
		fprintf(stderr, "[pground] %s: no street frames (towns streets from the hash directions)\n", path);
		if (s_of) fclose(s_of);
		s_of = NULL; return 0;
	}
	uint32_t v[11]; memcpy(v, h + 8, sizeof(v));
	if (v[0] != 1 || v[1] != 512 || v[2] != 512 || (v[8] & 3) != 3 || !v[9]) {
		fprintf(stderr, "[pground] %s: no street frames in this file (flags %u)\n", path, v[8]);
		fclose(s_of); s_of = NULL; return 0;
	}
	s_oIdx2 = v[9];
	s_ofState = 1;
	return 1;
}
struct BFrame { double cu, cv, ea_u, ea_v, eb_u, eb_v, phase; uint64_t rkey; mutable double bk[25], bo[25]; mutable uint8_t bkok[25]; };
static BFrame s_bf[16];
static int s_bfFromFile = 0;
static void pg_frames(int bx, int bz)
{
	uint8_t fr[32]; int have = 0;
	s_bfFromFile = 0;
	if (pg_obj_open() && bx >= 0 && bz >= 0 && bx < 512 && bz < 512) {
		uint8_t ie[8];
		if (fseek(s_of, (long)(s_oIdx2 + 8u * (uint32_t)(bz * 512 + bx)), SEEK_SET) == 0 && fread(ie, 1, 8, s_of) == 8) {
			uint32_t off, len; memcpy(&off, ie, 4); memcpy(&len, ie + 4, 4);
			if (len > 32 && fseek(s_of, (long)off, SEEK_SET) == 0 && fread(fr, 1, 32, s_of) == 32) have = 1;
		}
	}
	for (int r = 0; r < 16; r++) {
		const int rx = r & 3, rz = r >> 2;
		BFrame& f = s_bf[r];
		f.rkey = ((uint64_t)(bz * 512 + bx) << 4) | (uint64_t)r;
		double thd;
		if (have && fr[2 * r] != 255) { thd = fr[2 * r]; f.phase = fr[2 * r + 1] / 256.0 * ST_D; s_bfFromFile++; }
		else { thd = (pg_smix(f.rkey ^ 0xB10C000000000000ull) & 0xFFFF) / 65536.0 * 180.0; f.phase = 0.0; }
		const double th = thd * 3.141592653589793 / 180.0;
		f.ea_u = sin(th); f.ea_v = cos(th); f.eb_u = cos(th); f.eb_v = -sin(th);
		f.cu = (rx + 0.5) * REG_M; f.cv = (rz + 0.5) * REG_M;
		memset(f.bkok, 0, sizeof(f.bkok));
	}
}
static int s_gardens = -1;
static int pg_gardens(void)
{
	if (s_gardens < 0) {
		const char* e = getenv("BOB_SCENERY_GARDENS"), *l = getenv("BOB_PERIOD_GROUND_LONDONBLOCKS");
		s_gardens = (e && *e && atoi(e) == 0) ? 0 : (l && *l && atoi(l) == 0) ? 0 : 1;
	}
	return s_gardens;
}
static inline double pg_b8(uint64_t h, int i) { return (double)((h >> (8 * i)) & 0xFF) / 255.0; }
static inline uint64_t pg_hk(uint64_t rkey, int k, uint64_t salt)
{
	return pg_smix(((rkey << 32) | ((uint64_t)(k & 0xFFF) << 20)) ^ salt);
}
static inline double pg_bk(const BFrame& f, int k)
{
	const int q = k + 12;
	if (q >= 0 && q < 25 && f.bkok[q]) return f.bk[q];
	const uint64_t hk = pg_hk(f.rkey, k, 0xB0B8000000000000ull);
	const double v = ST_D * k + f.phase + (pg_b8(hk, 0) - 0.5) * 8.0;
	if (q >= 0 && q < 25) { f.bk[q] = v; f.bo[q] = pg_b8(hk, 1) * ST_X; f.bkok[q] = 1; }
	return v;
}
static inline double pg_boff(const BFrame& f, int k)
{
	const int q = k + 12;
	if (q >= 0 && q < 25) { pg_bk(f, k); return f.bo[q]; }
	return pg_b8(pg_hk(f.rkey, k, 0xB0B8000000000000ull), 1) * ST_X;
}
static uint32_t pg_lawn_src(double a, double b, uint64_t t)
{
	const int at = (t >> 7) & 1 ? 2 : 1;
	double tu = a / TEX_M + (double)((t >> 8) & 1023), tv = b / TEX_M + (double)((t >> 20) & 1023);
	return img_src(at, (long)ifloor(tu), (long)ifloor(tv));
}
static int s_streets = -1;
static int pg_streets(void)
{
	if (s_streets < 0) { const char* e = getenv("BOB_PERIOD_GROUND_STREETS"); s_streets = (e && *e && atoi(e) == 1) ? 1 : 0; }
	return s_streets;
}
static const int PLAIN_AT = 1;
static uint32_t pg_built_src(int lvl, int i, int j, int32_t gx, int32_t gz)
{
	if (!pg_streets()) return img_src(PLAIN_AT, (long)gx, (long)gz);
	const double du = (i + 0.5) * TEX_M, dv = (j + 0.5) * TEX_M;
	int rx = (int)(du / REG_M), rz = (int)(dv / REG_M);
	rx = rx > 3 ? 3 : rx; rz = rz > 3 ? 3 : rz;
	const BFrame& f = s_bf[rz * 4 + rx];
	const double x = du - f.cu, y = dv - f.cv;
	const double a = x * f.ea_u + y * f.ea_v, b = x * f.eb_u + y * f.eb_v;
	const double cu = s_bx * 1310.72 + f.cu, cv = s_bz * 1310.72 + f.cv;
	const int inLondon = cu >= 276000.0 && cu <= 298000.0 && cv >= 343000.0 && cv <= 359000.0;
	const uint32_t street = (uint32_t)(SRC_STREET + (inLondon ? 4 : 0) + (((uint32_t)gx * 0x9E3779B1u) ^ ((uint32_t)gz * 0x85EBCA77u)) % 4);
	int sj = ifloor((b - f.phase) / ST_D);
	double bj = pg_bk(f, sj);
	if (b < bj) { sj--; bj = pg_bk(f, sj); }
	double bj1 = pg_bk(f, sj + 1);
	if (b >= bj1) { sj++; bj = bj1; bj1 = pg_bk(f, sj + 1); }
	if (b - bj < ST_HW || bj1 - b < ST_HW) return street;
	const int blocks = pg_gardens() && lvl > 0;
	int c, lawn = 0;
	if (blocks) {
		const uint64_t hj = pg_hk(f.rkey, sj, 0xB0BA000000000000ull);
		const double XL = 84.0 + 56.0 * pg_b8(hj, 2), xo = pg_b8(hj, 1) * XL;
		c = ifloor((a - xo) / XL);
		const double a0 = xo + c * XL, a1 = a0 + XL;
		if (a - a0 < ST_HW || a1 - a < ST_HW) return street;
		const uint64_t hb = pg_smix(hj ^ ((uint64_t)(c & 0xFFFFF) * 0x9E3779B97F4A7C15ull));
		if (inLondon && pg_b8(hb, 0) < 0.08) lawn = b > bj + 4.0 && b < bj1 - 4.0;
		else lawn = b > bj + 20.5 && b < bj1 - 20.5 && a > a0 + 16.0 && a < a1 - 16.0;
	} else {
		const int kn = (b - bj < bj1 - b) ? sj : sj + 1;
		const double off = pg_boff(f, kn);
		c = ifloor((a - off) / ST_X + 0.5);
		if (lvl > 0 && fabs(a - off - c * ST_X) < ST_HW) return street;
		lawn = b > bj + 20.5 && b < bj1 - 20.5;
	}
	int64_t key[4] = { (int64_t)f.rkey, sj, c, 31 + lvl };
	const uint64_t t = mixn(key, 4);
	if (lawn) { const uint32_t ls = pg_lawn_src(a, b, t); if (ls < SRC_GREY) return ls; }
	const int at = BUILT_AT[(t >> 33) % 5];
	double tu = a / TEX_M + (double)((t >> 8) & 1023), tv = b / TEX_M + (double)((t >> 20) & 1023);
	if (t & 1) { double q = tu; tu = tv; tv = q; }
	const uint32_t s2 = img_src(at, (long)ifloor(tu), (long)ifloor(tv));
	if (s2 >= SRC_GREY) return s2;
	int kk = lvl + (int)((t >> 40) & 1); kk = kk > 3 ? 3 : kk;
	return (uint32_t)(SRC_TINT + kk * 8192 + s2);
}

static int s_parks = -1;
static int pg_parks(void)
{
	if (s_parks < 0) { const char* e = getenv("BOB_PERIOD_GROUND_PARKS"); s_parks = (e && *e && atoi(e) == 0) ? 0 : 1; }
	return s_parks;
}
static int pg_urban(int bx, int bz)
{
	struct UE { int bx, bz, v; };
	static UE cache[64]; static int init = 0;
	if (!init) { for (int k = 0; k < 64; k++) cache[k].v = -1; init = 1; }
	UE& e = cache[((bx * 31) ^ (bz * 17)) & 63];
	if (e.v >= 0 && e.bx == bx && e.bz == bz) return e.v;
	long built = 0, all = 0;
	for (int dz = -1; dz <= 1; dz++)
		for (int dx = -1; dx <= 1; dx++) {
			int kind, cls, res;
			const uint8_t* ch = pg_chunk(bx + dx, bz + dz, &kind, &cls, &res);
			all += 65536;
			if (ch) { long n = 0; for (int q = 0; q < res * res; q++) n += pg_built(ch[q]); built += res == 128 ? 4 * n : n; }
			else if (kind == K_UNIFORM && pg_built(cls)) built += 65536;
		}
	e.bx = bx; e.bz = bz; e.v = built * 100 >= all * 35;
	return e.v;
}
static const int PARK_AT[4] = { 1, 2, 4, 0 };
static uint32_t pg_park_src(int i, int j, int32_t gx, int32_t gz, uint64_t t, double ru, double rv)
{
	const double du = (i + 0.5) * TEX_M, dv = (j + 0.5) * TEX_M;
	int rx = (int)(du / REG_M), rz = (int)(dv / REG_M);
	rx = rx > 3 ? 3 : rx; rz = rz > 3 ? 3 : rz;
	const BFrame& f = s_bf[rz * 4 + rx];
	const double x = du - f.cu, y = dv - f.cv;
	const double a = x * f.ea_u + y * f.ea_v, b = x * f.eb_u + y * f.eb_v;
	const double p1 = a * 0.819152 + b * 0.573576, p2 = a * 0.819152 - b * 0.573576;
	const double m1 = p1 - 150.0 * ifloor(p1 / 150.0), m2 = p2 - 150.0 * ifloor(p2 / 150.0);
	if (pg_streets() && (m1 < 2.5 || m1 > 147.5 || m2 < 2.5 || m2 > 147.5))
		return (uint32_t)(SRC_PATH + (((uint32_t)gx * 0x9E3779B1u) ^ ((uint32_t)gz * 0x85EBCA77u)) % NPATH);
	const int at = PARK_AT[(t >> 33) & 3];
	double tu = ru / TEX_M + (double)((t >> 8) & 1023), tv = rv / TEX_M + (double)((t >> 20) & 1023);
	if (t & 1) { double q = tu; tu = tv; tv = q; }
	return img_src(at, (long)ifloor(tu), (long)ifloor(tv));
}

static int s_xHeath = -1, s_xFarm = -1;
static int pgx_heath(void)
{
	if (s_xHeath < 0) { const char* e = getenv("BOB_PERIOD_HEATH"); s_xHeath = (e && *e && atoi(e) == 0) ? 0 : 1; }
	return s_xHeath;
}
static int pgx_farms(void)
{
	if (s_xFarm < 0) { const char* e = getenv("BOB_PERIOD_FARMYARDS"); s_xFarm = (e && *e && atoi(e) == 0) ? 0 : 1; }
	return s_xFarm;
}
static uint8_t* s_xov[CACHE_N];
static int s_xovKey[CACHE_N];
static void pgx_split(int slot, int key, uint8_t* px, int n)
{
	s_xovKey[slot] = -1;
	int any = 0;
	for (int k = 0; k < n && !any; k++) any = px[k] >= XC0 && px[k] < XC_END && s_xbase[px[k]];
	if (!any) return;
	if (!s_xov[slot]) s_xov[slot] = (uint8_t*)malloc(256 * 256);
	uint8_t* ov = s_xov[slot];
	for (int k = 0; k < n; k++) {
		const uint8_t c = px[k];
		const int x = c >= XC0 && c < XC_END && s_xbase[c];
		if (ov) ov[k] = x ? c : 0;
		if (x) px[k] = (uint8_t)s_xbase[c];
	}
	if (ov) s_xovKey[slot] = key;
}
static uint8_t s_xt[256 * 256];
static uint8_t s_xm[256 * 256];
static int s_xany = 0, s_xfarm = 0, s_xnH = 0, s_xnF = 0;
static void pgx_tile(void)
{
	s_xany = s_xfarm = s_xnH = s_xnF = 0;
	if (!s_chunk || (!pgx_heath() && !pgx_farms())) return;
	const int key = s_bz * NBLK + s_bx;
	const uint8_t* ov = NULL;
	for (int k = 0; k < CACHE_N; k++) if (s_cache[k].key == key && s_xovKey[k] == key && s_xov[k]) { ov = s_xov[k]; break; }
	if (!ov) return;
	const int lo = (s_res == 128);
	int nh = 0, nf = 0;
	for (int j = 0; j < 256; j++) {
		const int jr = 255 - j;
		for (int i = 0; i < 256; i++) {
			int x = ov[lo ? ((jr >> 1) * 128 + (i >> 1)) : (jr * 256 + i)];
			if (x >= XC_FARM0 ? !pgx_farms() : !pgx_heath()) x = 0;
			s_xt[j * 256 + i] = (uint8_t)x;
			nh += x && x < XC_FARM0; nf += x >= XC_FARM0;
		}
	}
	s_xany = nh + nf > 0; s_xfarm = nf > 0;
	if (!s_xfarm) return;
	static uint8_t col[256 * 256];
	for (int j = 0; j < 256; j++)
		for (int i = 0; i < 256; i++) {
			int n = 0;
			for (int d = -2; d <= 2; d++) { int jj = j + d; jj = jj < 0 ? 0 : jj > 255 ? 255 : jj; n += s_xt[jj * 256 + i] >= XC_FARM0; }
			col[j * 256 + i] = (uint8_t)n;
		}
	for (int j = 0; j < 256; j++)
		for (int i = 0; i < 256; i++) {
			int n = 0;
			for (int d = -2; d <= 2; d++) { int ii = i + d; ii = ii < 0 ? 0 : ii > 255 ? 255 : ii; n += col[j * 256 + ii]; }
			s_xm[j * 256 + i] = n >= 13;
		}
}
static const uint8_t XT_RGB[NXTINT][3] = { {116, 92, 90}, {176, 154, 100}, {202, 178, 126}, {220, 204, 160},
                                           {142, 122, 92}, {128, 126, 84}, {108, 92, 70}, {44, 60, 32} };
static const double XT_F[NXTINT] = { 0.55, 0.50, 0.60, 0.70, 0.60, 0.40, 0.55, 0.62 };
static const uint8_t XF_RGB[NXFLAT][3] = { {54, 66, 34}, {40, 52, 30} };
static void pgx_rgb(int s, uint8_t* rgb)
{
	if (s >= SRC_XFLAT) { const uint8_t* q = XF_RGB[(s - SRC_XFLAT) % NXFLAT]; rgb[0] = q[0]; rgb[1] = q[1]; rgb[2] = q[2]; return; }
	const int k = (s - SRC_XTINT) / 8192, b = (s - SRC_XTINT) % 8192;
	uint8_t c[3]; src_rgb(b, c);
	for (int a = 0; a < 3; a++) rgb[a] = (uint8_t)(c[a] + (XT_RGB[k][a] - c[a]) * XT_F[k] + 0.5);
}
static double pgx_noise(int32_t gx, int32_t gz, int cell, int salt)
{
	const int64_t cx = gx / cell, cz = gz / cell;
	double fx = ((gx % cell) + 0.5) / cell, fz = ((gz % cell) + 0.5) / cell;
	fx = fx * fx * (3 - 2 * fx); fz = fz * fz * (3 - 2 * fz);
	int64_t k[3];
	k[0] = cx; k[1] = cz; k[2] = salt; const double a = u01(mixn(k, 3));
	k[0] = cx + 1; const double b = u01(mixn(k, 3));
	k[1] = cz + 1; const double d = u01(mixn(k, 3));
	k[0] = cx; const double c = u01(mixn(k, 3));
	return (a + (b - a) * fx) + ((c + (d - c) * fx) - (a + (b - a) * fx)) * fz;
}
static inline uint32_t pgx_tint(int k, uint32_t b) { return b >= SRC_GREY ? b : (uint32_t)(SRC_XTINT + k * 8192) + b; }
static uint32_t pgx_src(int o, int i, int j, int c, int32_t gx, int32_t gz)
{
	const int x = s_xt[o];
	if (s_xfarm && s_xm[o] && (c == 4 || c == 5 || c == 7 || c == 8 || c == 15)) {
		const int edge = (i > 0 && !s_xm[o - 1]) || (i < 255 && !s_xm[o + 1]) || (j > 0 && !s_xm[o - 256]) ||
		                 (j < 255 && !s_xm[o + 256]);
		s_xnF++;
		if (edge) return pgx_tint(7, img_src(s_clsN[6] ? s_clsAT[6][0] : 15, gx, gz));
		const int nat = s_clsN[XC_FARM0];
		const int at = nat ? s_clsAT[XC_FARM0][pgx_noise(gx, gz, 4, 33) < 0.5 ? 0 : (nat - 1)] : 3;
		const double n = pgx_noise(gx, gz, 3, 31);
		return pgx_tint(n < 0.45 ? 4 : n < 0.75 ? 5 : 6, img_src(at, gx, gz));
	}
	if (x >= XC0 && x < XC_FARM0 && c == s_xbase[x]) {
		s_xnH++;
		const double v = 0.65 * pgx_noise(gx, gz, 7, 41) + 0.35 * pgx_noise(gx, gz, 2, 43);
		int64_t kk[3] = { gx, gz, 45 };
		const uint64_t h = mixn(kk, 3);
		if (v < 0.80 && (h % 1000) < 70) return (uint32_t)(SRC_XFLAT + ((h >> 20) & 3 ? 0 : 1));
		const int at = s_clsN[x] ? s_clsAT[x][0] : 17;
		const int k = v < 0.30 ? 0 : v < 0.55 ? 1 : v < 0.80 ? 2 : 3;
		return pgx_tint(k, img_src(at, gx, gz));
	}
	return SRC_NONE;
}

static int pg_open_shore(int i, int j)
{
	double sx = 0, sy = 0; int n = 0;
	for (int dy = -3; dy <= 3; dy++)
		for (int dx = -3; dx <= 3; dx++) {
			const int x = i + dx, y = j + dy;
			if (x < 0 || x > 255 || y < 0 || y > 255 || s_tcls[y * 256 + x] != 2) continue;
			sx += x; sy += y; n++;
		}
	if (!n) return 0;
	sx /= n; sy /= n;
	double nx = sx - i, ny = sy - j;
	const double l = sqrt(nx * nx + ny * ny);
	if (l < 1e-6) return 0;
	nx /= l; ny /= l;
	for (int d = 10; d <= 60; d += 10) {
		const double px = sx + nx * d, py = sy + ny * d;
		if (px < 0 || px >= 256 || py < 0 || py >= 256) break;
		if (s_tcls[(int)py * 256 + (int)px] != 2) return 0;
	}
	return 1;
}

static inline uint32_t poly_src(const Poly& p, int i, int j)
{
	float X = i + 0.5f, Y = j + 0.5f, u, v;
	switch (p.rot) {
	case 0:  u = X;          v = Y;          break;
	case 1:  u = Y;          v = 256.f - X;  break;
	case 2:  u = 256.f - X;  v = 256.f - Y;  break;
	default: u = X;          v = 256.f - Y;  break;
	}
	if (p.hirez) { u *= 2.f; v *= 2.f; }
	return img_src(p.at, (long)ifloor(u), (long)ifloor(v));
}

struct CE { uint8_t c[3]; uint32_t w; uint32_t s; };
struct Box { int s, e, axis; double score; };
static CE s_ce[NSRC], s_ceTmp[NSRC];
static void ce_sort(int s, int e, int a)
{
	int cnt[257];
	memset(cnt, 0, sizeof(cnt));
	for (int k = s; k < e; k++) cnt[s_ce[k].c[a] + 1]++;
	for (int v = 0; v < 256; v++) cnt[v + 1] += cnt[v];
	for (int k = s; k < e; k++) s_ceTmp[cnt[s_ce[k].c[a]]++] = s_ce[k];
	memcpy(s_ce + s, s_ceTmp, sizeof(CE) * (size_t)(e - s));
}
static void box_stats(Box& b)
{
	int mn[3] = {255, 255, 255}, mx[3] = {0, 0, 0}; double w = 0;
	for (int k = b.s; k < b.e; k++) {
		for (int a = 0; a < 3; a++) { if (s_ce[k].c[a] < mn[a]) mn[a] = s_ce[k].c[a]; if (s_ce[k].c[a] > mx[a]) mx[a] = s_ce[k].c[a]; }
		w += s_ce[k].w;
	}
	double r0 = (mx[0] - mn[0]) * 0.9, r1 = (mx[1] - mn[1]) * 1.2, r2 = (mx[2] - mn[2]) * 0.7;
	b.axis = r1 >= r0 && r1 >= r2 ? 1 : (r0 >= r2 ? 0 : 2);
	double r = b.axis == 0 ? r0 : b.axis == 1 ? r1 : r2;
	b.score = (b.e - b.s < 2 || r <= 0) ? -1.0 : r * sqrt(w);
}
static uint8_t s_lut[NSRC];
static void median_cut(int n, unsigned char* pal)
{
	static Box box[256];
	int nb = 1; box[0].s = 0; box[0].e = n; box_stats(box[0]);
	while (nb < 256) {
		int bi = -1; double bs = 0;
		for (int b = 0; b < nb; b++) if (box[b].score > bs) { bs = box[b].score; bi = b; }
		if (bi < 0) break;
		Box& b = box[bi];
		ce_sort(b.s, b.e, b.axis);
		double tot = 0, acc = 0;
		for (int k = b.s; k < b.e; k++) tot += s_ce[k].w;
		int m = b.s + 1;
		for (int k = b.s; k < b.e - 1; k++) { acc += s_ce[k].w; m = k + 1; if (acc >= tot * 0.5) break; }
		Box nbx; nbx.s = m; nbx.e = b.e; b.e = m;
		box_stats(b); box_stats(nbx);
		box[nb++] = nbx;
	}
	memset(pal, 0, 768);
	for (int b = 0; b < nb; b++) {
		double w = 0, r = 0, g = 0, bl = 0;
		for (int k = box[b].s; k < box[b].e; k++) {
			double q = s_ce[k].w; w += q; r += q * s_ce[k].c[0]; g += q * s_ce[k].c[1]; bl += q * s_ce[k].c[2];
			s_lut[s_ce[k].s] = (uint8_t)b;
		}
		if (w > 0) { pal[3 * b] = (uint8_t)(r / w + 0.5); pal[3 * b + 1] = (uint8_t)(g / w + 0.5); pal[3 * b + 2] = (uint8_t)(bl / w + 0.5); }
	}
}

static inline uint32_t fx_h32(uint32_t a, uint32_t b, uint32_t s)
{
	uint32_t h = a * 0x9E3779B1u ^ b * 0x85EBCA77u ^ s * 0xC2B2AE3Du;
	h ^= h >> 15; h *= 0x2C1B3C6Du; h ^= h >> 12; h *= 0x297A2D39u; h ^= h >> 15;
	return h;
}
static inline double fx_u(uint32_t h) { return (double)(h >> 8) * (1.0 / 16777216.0); }
enum { FXN = 3, FXNC = 56 };
static const int FXN_CELL[FXN] = { 5, 14, 30 };
static const uint32_t FXN_SALT[FXN] = { 0x6F1E0005u, 0x6F1E0014u, 0x6F1E0030u };
struct FxGrid { int ok, nc; float cor[FXNC * FXNC]; float wx[256], wz[256]; uint8_t ix[256], iz[256]; };
static FxGrid s_fxg[FXN];
static int32_t s_fxgx0 = 0, s_fxgz0 = 0;
static void fx_tile_begin(int32_t gx0, int32_t gz0)
{
	s_fxgx0 = gx0; s_fxgz0 = gz0;
	for (int k = 0; k < FXN; k++) s_fxg[k].ok = 0;
}
static inline double fx_gnoise(int k, int i, int j)
{
	FxGrid& g = s_fxg[k];
	if (!g.ok) {
		const int cell = FXN_CELL[k];
		const int32_t cx0 = s_fxgx0 / cell, cz0 = s_fxgz0 / cell;
		g.nc = (s_fxgx0 + 255) / cell - cx0 + 2;
		const int ncz = (s_fxgz0 + 255) / cell - cz0 + 2, n = g.nc > ncz ? g.nc : ncz;
		g.nc = n;
		for (int b = 0; b < n; b++)
			for (int a = 0; a < n; a++) g.cor[b * n + a] = (float)fx_u(fx_h32((uint32_t)(cx0 + a), (uint32_t)(cz0 + b), FXN_SALT[k]));
		for (int q = 0; q < 256; q++) {
			const int32_t gx = s_fxgx0 + q, gz = s_fxgz0 + q;
			double fx = ((gx % cell) + 0.5) / cell, fz = ((gz % cell) + 0.5) / cell;
			g.ix[q] = (uint8_t)(gx / cell - cx0); g.wx[q] = (float)(fx * fx * (3 - 2 * fx));
			g.iz[q] = (uint8_t)(gz / cell - cz0); g.wz[q] = (float)(fz * fz * (3 - 2 * fz));
		}
		g.ok = 1;
	}
	const float* c = g.cor + g.iz[j] * g.nc + g.ix[i];
	const float fx = g.wx[i], fz = g.wz[j];
	const float ab = c[0] + (c[1] - c[0]) * fx, cd = c[g.nc] + (c[g.nc + 1] - c[g.nc]) * fx;
	return ab + (cd - ab) * fz;
}
static inline double fx_wave(double x, double P)
{
	double p = x / P; p -= ifloor(p);
	const double t = 4.0 * fabs(p - 0.5) - 1.0;
	return t * (1.5 - 0.5 * t * t);
}
static uint32_t pg_fieldtex_src(uint32_t s, int c, uint64_t t, double ru, double rv, double edge, int i, int j, int32_t gx,
                                int32_t gz)
{
	static const int8_t AR[16] = { FX_PLOUGH, FX_PLOUGH, FX_PLOUGH, FX_PLOUGH2, FX_PLOUGH2, FX_STUBBLE, FX_STUBBLE,
	                               FX_STUBBLE, FX_WHEAT, FX_WHEAT, FX_WHEAT, FX_HAY, FX_HAY, FX_GREEN, FX_PASTURE,
	                               FX_PASTURE2 };
	static const int8_t PA[16] = { FX_PASTURE, FX_PASTURE, FX_PASTURE, FX_PASTURE, FX_PASTURE, FX_PASTURE, FX_PASTURE,
	                               FX_PASTURE, FX_PASTURE, FX_PASTURE2, FX_PASTURE2, FX_PASTURE2, FX_HAY, FX_HAY, FX_HAY,
	                               FX_HAY };
	const int k = (c == 5 ? PA : AR)[(t >> 44) & 15];
	const double ax = (t & 1) ? ru : rv;
	const double inv = (t >> 40) & 1 ? -1.0 : 1.0;
	double lv = 3.0 + ((double)((t >> 52) & 3) - 1.5) * 0.3;
	switch (k) {
	case FX_PLOUGH: case FX_PLOUGH2:
		lv += 1.7 * fx_wave(ax, 15.0) + 1.2 * inv * (fx_gnoise(2, i, j) - 0.5);
		break;
	case FX_STUBBLE: case FX_WHEAT:
		lv += 1.1 * fx_wave(ax, 16.0);
		if (edge < 14.0) lv += edge < 10.0 ? 1.3 : 0.6;
		break;
	case FX_PASTURE: case FX_PASTURE2: {
		lv += inv * (1.2 * (fx_gnoise(0, i, j) - 0.5) + 0.8 * (fx_gnoise(1, i, j) - 0.5));
		const double p = fx_gnoise(2, i, j);
		if (p > 0.72) lv -= (p - 0.72) * 8.0 > 1.6 ? 1.6 : (p - 0.72) * 8.0;
		break;
	}
	case FX_HAY:
		lv += 1.0 * fx_wave(ax, 24.0) + 0.6 * inv * (fx_gnoise(0, i, j) - 0.5);
		break;
	default:
		lv += 0.5 * fx_wave(ax, 16.0);
		break;
	}
	int l = ifloor(lv + fx_u(fx_h32((uint32_t)gx, (uint32_t)gz, 0xD17E0001u)) - 0.5);
	l = l < 0 ? 0 : l >= NFXL ? NFXL - 1 : l;
	return (uint32_t)(SRC_FTEX + (k * NFXL + l) * 8192) + s;
}

int bob_pg_tile_towns_only(void) { return s_active && s_townsOnly; }
int bob_pg_tile_inland_water(void) { return s_active && pg_water() && s_inlandWater; }

static double hedge_share_g(void) { static double v = -1.0; if (v < 0.0) { const char* e = getenv("BOB_SCENERY_HEDGESHARE"); v = (e && *e) ? atof(e) : 0.25; if (v < 0.0) v = 0.0; } return v; }
static int pg_boundary_pick(uint64_t f0, uint64_t f1, uint64_t salt, double share)
{
	const uint64_t lo = f0 < f1 ? f0 : f1, hi = f0 < f1 ? f1 : f0;
	const uint64_t h = pg_smix(pg_smix(lo ^ salt) ^ hi);
	return (double)(h >> 11) * (1.0 / 9007199254740992.0) < share;
}
static int pg_boundary_trees(uint64_t f0, uint64_t f1, double share) { return pg_boundary_pick(f0, f1, 0x4ED9E00000000000ull, share); }
static double pg_hedge_trees_share(const Region& r)
{
	static int env = -1; if (env < 0) { const char* e = getenv("BOB_SCENERY_HEDGESHARE"); env = (e && *e) ? 1 : 0; }
	return env ? hedge_share_g() : r.hedgeTrees;
}
extern "C" double bob_pg_hedge_trees_at(double u, double v, int* furlong)
{
	if (!bob_pg_enabled() || !pg_open() || s_nreg <= 0) return -1.0;
	const int r = pg_region(u, v);
	if (furlong) *furlong = s_reg[r].furlong;
	return pg_hedge_trees_share(s_reg[r]);
}

static const double SH_TSEA = 0.15, SH_TSAND = 0.02;
static int s_shoreOn = 0, s_chalkOn = 0;
static float s_sf[258 * 258];
static inline float sfa(int i, int j) { return s_sf[(j + 1) * 258 + (i + 1)]; }
int bob_sea_rgb_at(int i, int j, unsigned char* rgb);
static float s_sand13[258 * 258];
static uint8_t* s_hasCls[2] = { NULL, NULL };
static int pg_block_has(int bx, int bz, int cls)
{
	if (bx < 0 || bz < 0 || bx >= NBLK || bz >= NBLK) return 0;
	const int t = cls == 2 ? 0 : 1;
	if (!s_hasCls[t]) s_hasCls[t] = (uint8_t*)calloc((size_t)NBLK * NBLK, 1);
	uint8_t& v = s_hasCls[t][bz * NBLK + bx];
	if (!v) {
		int kind, c, res; const uint8_t* ch = pg_chunk(bx, bz, &kind, &c, &res);
		int any = 0;
		if (ch) { for (int q = 0; q < res * res && !any; q++) any = ch[q] == cls; }
		else any = kind == K_UNIFORM && c == cls;
		v = any ? 2 : 1;
	}
	return v == 2;
}
double bob_sea_water_at(int bx, int bz, int i, int j);
static int pg_sea_nodata(void)
{
	static int on = -1;
	if (on < 0) { const char* e = getenv("BOB_PERIOD_SEA_NODATA"); on = (e && *e == '0') ? 0 : 1; }
	return on;
}
static int pg_field_of(int cls, double sigma, float* out)
{
	{ int any = 0;
	  for (int dz = -1; dz <= 1 && !any; dz++) for (int dx = -1; dx <= 1 && !any; dx++) any = pg_block_has(s_bx + dx, s_bz + dz, cls);
	  int k2, c2, r2; s_chunk = pg_chunk(s_bx, s_bz, &k2, &c2, &r2);
	  if (!any) return 0; }
	enum { P = 8, W = 256 + 2 * P };
	static float ind[W * W], tmp[W * W];
	double K[15]; { double sum = 0;
		for (int k = -7; k <= 7; k++) { K[k + 7] = exp(-(double)(k * k) / (2.0 * sigma * sigma)); sum += K[k + 7]; }
		for (int k = 0; k < 15; k++) K[k] /= sum; }
	const uint8_t* ch[3][3]; int kd[3][3], cl[3][3], rs[3][3];
	for (int dz = -1; dz <= 1; dz++) for (int dx = -1; dx <= 1; dx++)
		ch[dz + 1][dx + 1] = pg_chunk(s_bx + dx, s_bz + dz, &kd[dz + 1][dx + 1], &cl[dz + 1][dx + 1], &rs[dz + 1][dx + 1]);
	{ int k2, c2, r2; s_chunk = pg_chunk(s_bx, s_bz, &k2, &c2, &r2); }
	int any = 0;
	for (int jj = 0; jj < W; jj++) {
		const int j = jj - P, dz = j < 0 ? -1 : (j > 255 ? 1 : 0), jl = j - 256 * dz, jr = 255 - jl;
		for (int ii = 0; ii < W; ii++) {
			const int i = ii - P, dx = i < 0 ? -1 : (i > 255 ? 1 : 0), il = i - 256 * dx;
			const uint8_t* c = ch[dz + 1][dx + 1];
			float v;
			int raw;
			if (c) raw = rs[dz + 1][dx + 1] == 128 ? c[(jr >> 1) * 128 + (il >> 1)] : c[jr * 256 + il];
			else raw = kd[dz + 1][dx + 1] == K_UNIFORM ? cl[dz + 1][dx + 1] : -1;
			v = raw == cls ? 1.f : 0.f;
			if (cls == 2 && (raw == 0 || raw < 0) && pg_sea_nodata()) {
				const double w = bob_sea_water_at(s_bx + dx, s_bz + dz, il, jl);
				if (w >= 0.0) v = (float)w;
			}
			ind[jj * W + ii] = v; any |= v > 0.f;
		}
	}
	if (!any) return 0;
	for (int jj = 0; jj < W; jj++)
		for (int ii = 7; ii < W - 7; ii++) {
			double a = 0; for (int k = -7; k <= 7; k++) a += K[k + 7] * ind[jj * W + ii + k];
			tmp[jj * W + ii] = (float)a;
		}
	for (int j = -1; j <= 256; j++)
		for (int i = -1; i <= 256; i++) {
			double a = 0; for (int k = -7; k <= 7; k++) a += K[k + 7] * tmp[(j + P + k) * W + i + P];
			out[(j + 1) * 258 + i + 1] = (float)a;
		}
	return 1;
}
static int s_sfBx = -1, s_sfBz = -1, s_sfOk = 0;
static int pg_shore_field(void)
{
	if (s_sfBx == s_bx && s_sfBz == s_bz) return s_sfOk;
	s_sfOk = pg_field_of(2, 12.0 / TEX_M, s_sf); s_sfBx = s_bx; s_sfBz = s_bz;
	return s_sfOk;
}
double bob_pg_foam(double f) { const double b = 1.0 - fabs(f - 0.38) / 0.18; return b > 0 ? b : 0; }
double bob_pg_shore_f(int bx, int bz, int i, int j)
{
	if (!bob_pg_enabled() || !pg_shore() || !pg_open()) return -1.0;
	const int obx = s_bx, obz = s_bz; s_bx = bx; s_bz = bz;
	const int ok = pg_shore_field();
	s_bx = obx; s_bz = obz;
	if (!ok) return -1.0;
	return s_sf[(j + 1) * 258 + i + 1];
}
static inline uint32_t rgb_src(double r, double g, double b)
{
	const int R = r < 0 ? 0 : r > 255 ? 63 : (int)(r / 4.0), G = g < 0 ? 0 : g > 255 ? 63 : (int)(g / 4.0), B = b < 0 ? 0 : b > 255 ? 63 : (int)(b / 4.0);
	return (uint32_t)(SRC_RGB + ((R > 63 ? 63 : R) << 12) + ((G > 63 ? 63 : G) << 6) + (B > 63 ? 63 : B));
}
static inline double clamp01(double x) { return x < 0 ? 0 : x > 1 ? 1 : x; }
static void pg_set_src(uint32_t* src, uint32_t* hist, uint32_t* used, int* nused, int o, uint32_t s)
{
	src[o] = s;
	if (!hist[s]) used[(*nused)++] = s;
	hist[s]++;
}
static int pg_sandable(int c, int at)
{
	if (at == 30) return 0;
	return c <= 2 || c == 4 || c == 5 || c == 6 || c == 7 || c == 8 || c == 13 || c == 15 || (c >= 16 && c <= 23);
}
static int s_sandOn = 0;
static void pg_sand_edge_pass(uint32_t* src, uint32_t* hist, uint32_t* used, int* nused, int32_t gx0, int32_t gz0)
{
	static uint32_t orig[256 * 256];
	memcpy(orig, src, sizeof orig);
	for (int j = 0; j < 256; j++)
		for (int i = 0; i < 256; i++) {
			const int o = j * 256 + i;
			if (!s_pix[o] || orig[o] == SRC_NONE || s_poly[s_pix[o] - 1].at == 15) continue;
			const double I = s_sand13[(j + 1) * 258 + i + 1];
			if (I <= 0.02 || I >= 0.98) continue;
			const int is13 = s_tcls[o] == 13;
			uint32_t other = orig[o];
			if (is13) {
				other = SRC_NONE;
				for (int d = 1; d <= 3 && other == SRC_NONE; d++)
					for (int dj = -d; dj <= d && other == SRC_NONE; dj++)
						for (int di = -d; di <= d; di++) {
							const int x = i + di, y = j + dj; if (x < 0 || y < 0 || x > 255 || y > 255) continue;
							const int q = y * 256 + x;
							if (s_tcls[q] != 13 && s_tcls[q] >= 3 && orig[q] != SRC_NONE && s_pix[q]) { other = orig[q]; break; }
						}
				if (other == SRC_NONE) continue;
			}
			double t = clamp01((I - 0.3) / 0.4); t = t * t * (3 - 2 * t);
			uint8_t a[3], b[3]; src_rgb((int)other, a);
			if (is13) src_rgb((int)orig[o], b); else src_rgb((int)img_src(28, (long)(gx0 + i), (long)(gz0 + j)), b);
			pg_set_src(src, hist, used, nused, o, rgb_src(a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t));
		}
}
static void pg_shore_pass(uint32_t* src, uint32_t* hist, uint32_t* used, int* nused, const int8_t* lvlA, int32_t gx0, int32_t gz0)
{
	for (int j = 0; j < 256; j++)
		for (int i = 0; i < 256; i++) {
			const int o = j * 256 + i;
			if (!s_pix[o] || src[o] == SRC_NONE || s_poly[s_pix[o] - 1].at == 15) continue;
			const double f = sfa(i, j);
			if (f < SH_TSAND - 0.02) continue;
			const double gx = 0.5 * (sfa(i + 1, j) - sfa(i - 1, j)), gy = 0.5 * (sfa(i, j + 1) - sfa(i, j - 1));
			const double g = sqrt(gx * gx + gy * gy) + 1e-4;
			const double aSand = clamp01(0.5 + (f - SH_TSAND) / g), aSea = clamp01(0.5 + (f - SH_TSEA) / g);
			if (aSand <= 0.0) continue;
			uint8_t b[3]; src_rgb((int)src[o], b);
			double c[3] = { (double)b[0], (double)b[1], (double)b[2] };
			const Poly& pp = s_poly[s_pix[o] - 1];
			const int32_t wx = gx0 + i, wz = gz0 + j;
			if (lvlA[o] >= 0) {
				const uint8_t* q = PROM_RGB[(((uint32_t)wx * 0x9E3779B1u) ^ ((uint32_t)wz * 0x85EBCA77u)) % NPROM];
				for (int k = 0; k < 3; k++) c[k] += (q[k] - c[k]) * aSand;
			} else if (pg_sandable(s_tcls[o], pp.at)) {
				uint8_t q[3]; src_rgb((int)img_src(28, (long)wx, (long)wz), q);
				for (int k = 0; k < 3; k++) c[k] += (q[k] - c[k]) * aSand;
			}
			if (aSea > 0.0) {
				uint8_t q[3];
				if (!bob_sea_rgb_at(i, j, q)) src_rgb((int)img_src(20, (long)wx, (long)wz), q);
				double sc[3] = { (double)q[0], (double)q[1], (double)q[2] };
				const double fo = bob_pg_foam(f);
				if (fo > 0.0) {
					const uint32_t h = fx_h32((uint32_t)(wx >> 2), (uint32_t)(wz >> 2), 0x5E4F0A01u);
					const double nz = 0.80 + 0.20 * fx_u(h);
					static const double FOAM[3] = { 236.0, 239.0, 233.0 };
					for (int k = 0; k < 3; k++) sc[k] += (FOAM[k] - sc[k]) * fo * nz;
				}
				for (int k = 0; k < 3; k++) c[k] += (sc[k] - c[k]) * aSea;
			}
			pg_set_src(src, hist, used, nused, o, rgb_src(c[0], c[1], c[2]));
		}
}

struct ChalkPt { float u, v; };
static std::vector<ChalkPt>* s_chalkPts = NULL;
static void pg_chalk_load(void)
{
	if (s_chalkPts) return;
	s_chalkPts = new std::vector<ChalkPt>();
	char path[1024];
	const char* e = getenv("BOB_PERIOD_CLIFFS_FILE");
	if (e && *e) snprintf(path, sizeof path, "%s", e);
	else {
		const char* g = getenv("BOB_PERIOD_GROUND_FILE"); if (!g || !*g) g = "Landscap/bobluc1.bin";
		snprintf(path, sizeof path, "%s", g); char* sl = strrchr(path, '/');
		if (sl) snprintf(sl + 1, sizeof(path) - (size_t)(sl + 1 - path), "bobclf1.txt"); else snprintf(path, sizeof path, "bobclf1.txt");
	}
	for (int file = 0; file < 2; file++) {
		if (file == 1) { char* sl = strrchr(path, '/'); if (sl) snprintf(sl + 1, sizeof(path) - (size_t)(sl + 1 - path), "bobmrk1.txt"); else snprintf(path, sizeof path, "bobmrk1.txt");
			const char* m = getenv("BOB_LANDMARKS_FILE"); if (m && *m) snprintf(path, sizeof path, "%s", m); }
		FILE* f = fopen(path, "r");
		if (!f) { fprintf(stderr, "[pground] CHALK-1214: %s: cannot open\n", path); continue; }
		char line[1024]; double U = 0, V = 0, H = 0;
		while (fgets(line, sizeof line, f)) {
			if (!strncmp(line, "landmark ", 9)) { char id[256]; if (sscanf(line + 9, "%255s %lf %lf %lf", id, &U, &V, &H) != 4) U = V = 0; }
			else if (!strncmp(line, "part box ", 9) && (file == 0 || strstr(line, " chalk cliff"))) {
				double x, y, z; if (sscanf(line + 9, "%lf %lf %lf", &x, &y, &z) != 3) continue;
				const double th = H * M_PI / 180.0, c = cos(th), sn = sin(th);
				ChalkPt p; p.u = (float)(U + c * x + sn * z); p.v = (float)(V - sn * x + c * z); s_chalkPts->push_back(p);
			}
		}
		fclose(f);
	}
	fprintf(stderr, "[pground] CHALK-1214: %s: %zu chalk coast points\n", path, s_chalkPts->size());
}
static void pg_chalk_pass(uint32_t* src, uint32_t* hist, uint32_t* used, int* nused, int32_t gx0, int32_t gz0)
{
	const double u0 = gx0 * TEX_M, v0 = gz0 * TEX_M, R = 260.0;
	static std::vector<ChalkPt> near; near.clear();
	for (const ChalkPt& p : *s_chalkPts)
		if (p.u > u0 - R && p.u < u0 + 1310.72 + R && p.v > v0 - R && p.v < v0 + 1310.72 + R) near.push_back(p);
	if (near.empty()) return;
	static double S0 = -1, S1 = -1;
	if (S0 < 0) { const char* a = getenv("BOB_PERIOD_GROUND_CHALK_S0"); const char* b = getenv("BOB_PERIOD_GROUND_CHALK_S1");
		S0 = a && *a ? atof(a) : 0.20; S1 = b && *b ? atof(b) : 0.42; }
	static float Sr[256 * 256], Wr[256 * 256], St[256 * 256], Wt[256 * 256];
	for (int j = 0; j < 256; j++)
		for (int i = 0; i < 256; i++) {
			const int o = j * 256 + i; Sr[o] = Wr[o] = 0.f;
			if (i < 1 || j < 1 || i > 254 || j > 254) continue;
			if (!s_pix[o] || !s_pix[o - 1] || !s_pix[o + 1] || !s_pix[o - 256] || !s_pix[o + 256]) continue;
			const double sx = (s_h[o + 1] - s_h[o - 1]) / (2.0 * TEX_M), sz = (s_h[o + 256] - s_h[o - 256]) / (2.0 * TEX_M);
			Sr[o] = (float)sqrt(sx * sx + sz * sz); Wr[o] = 1.f;
		}
	for (int pass = 0; pass < 2; pass++) {
		for (int j = 0; j < 256; j++) { float a = 0, w = 0;
			for (int i = -3; i < 256 + 3; i++) {
				if (i + 3 < 256) { a += Sr[j * 256 + i + 3]; w += Wr[j * 256 + i + 3]; }
				if (i - 4 >= 0) { a -= Sr[j * 256 + i - 4]; w -= Wr[j * 256 + i - 4]; }
				if (i >= 0 && i < 256) { St[j * 256 + i] = a; Wt[j * 256 + i] = w; } } }
		for (int i = 0; i < 256; i++) { float a = 0, w = 0;
			for (int j = -3; j < 256 + 3; j++) {
				if (j + 3 < 256) { a += St[(j + 3) * 256 + i]; w += Wt[(j + 3) * 256 + i]; }
				if (j - 4 >= 0) { a -= St[(j - 4) * 256 + i]; w -= Wt[(j - 4) * 256 + i]; }
				if (j >= 0 && j < 256) { Sr[j * 256 + i] = a; Wr[j * 256 + i] = w; } } }
		if (pass == 0) for (int o = 0; o < 256 * 256; o++) { Sr[o] = Wr[o] > 0.5f ? Sr[o] / Wr[o] : 0.f; Wr[o] = Wr[o] > 0.5f ? 1.f : 0.f; }
	}
	for (int o = 0; o < 256 * 256; o++) Sr[o] = Wr[o] > 0.5f ? Sr[o] / Wr[o] : 0.f;
	for (int j = 1; j < 255; j++)
		for (int i = 1; i < 255; i++) {
			const int o = j * 256 + i;
			if (!s_pix[o] || src[o] == SRC_NONE) continue;
			const double h = s_h[o];
			if (h < 2.0) continue;
			const double S = Sr[o];
			if (S < S0 - 0.08) continue;
			const double u = (gx0 + i + 0.5) * TEX_M, v = (gz0 + j + 0.5) * TEX_M;
			double dmin2 = R * R;
			for (const ChalkPt& p : near) { const double du = u - p.u, dv = v - p.v, d2 = du * du + dv * dv; if (d2 < dmin2) dmin2 = d2; }
			if (dmin2 >= R * R) continue;
			const double fall = clamp01((R - sqrt(dmin2)) / (0.35 * R));
			const int32_t wx = gx0 + i, wz = gz0 + j;
			const double n = pgx_noise(wx, wz, 4, 91), n2 = pgx_noise(wx, wz, 9, 93);
			double t = (S + 0.12 * (n - 0.5) - S0) / (S1 - S0); t = clamp01(t); const double w = t * t * (3 - 2 * t) * fall;
			if (w <= 0.0) continue;
			const double bed = sin((h + 1.5 * n2) * (2 * M_PI / 3.2)), flint = fabs(sin((h + 1.5 * n2) * (2 * M_PI / 3.2) * 0.5)) < 0.06 ? 0.80 : 1.0;
			const uint32_t hs = fx_h32((uint32_t)wx, (uint32_t)(wz >> 3), 0xC4A1C001u);
			const double streak = 0.95 + 0.05 * fx_u(hs);
			double L = (0.92 + 0.05 * bed) * flint * streak;
			if (h < 6.0) L *= 0.80 + 0.20 * (h - 2.0) / 4.0;
			double c[3] = { 228.0 * L, 226.0 * L, 214.0 * L };
			const double top = clamp01((S1 + 0.10 - S) / 0.25) * 0.35;
			c[0] += (104 - c[0]) * top; c[1] += (124 - c[1]) * top; c[2] += (74 - c[2]) * top;
			uint8_t b[3]; src_rgb((int)src[o], b);
			for (int k = 0; k < 3; k++) c[k] = b[k] + (c[k] - b[k]) * w;
			pg_set_src(src, hist, used, nused, o, rgb_src(c[0], c[1], c[2]));
		}
}
static void pg_clifftop_pass(uint32_t* src, uint32_t* hist, uint32_t* used, int* nused, int32_t gx0, int32_t gz0)
{
	if (!bob_cliffs_block_has(s_bx, s_bz)) return;
	static int tr = -1; if (tr < 0) tr = getenv("BOB_TRACE_CLIFFS") ? 1 : 0;
	long nTop = 0, nSet = 0, nPix = 0, hc[32] = { 0 };
	for (int j = 0; j < 256; j++)
		for (int i = 0; i < 256; i++) {
			const int o = j * 256 + i;
			if (!s_pix[o]) { nPix++; continue; }
			const int c = s_tcls[o];
			const int chalk = c == 14 || s_poly[s_pix[o] - 1].at == 29;
			long m;
			const int def = bob_cliffs_height_cm((long)(gx0 + i) * 512 + 256, (long)(gz0 + j) * 512 + 256, &m);
			if (!def && !chalk) continue;
			nTop++;
			hc[c & 31]++;
			if (!(chalk || c <= 3 || c == 13)) continue;
			nSet++;
			const double n = pgx_noise(gx0 + i, gz0 + j, 6, 97), n2 = pgx_noise(gx0 + i, gz0 + j, 2, 98);
			const double L = 0.90 + 0.14 * n + 0.06 * n2;
			pg_set_src(src, hist, used, nused, o, rgb_src(98 * L, 120 * L, 66 * L));
		}
	if (tr) { fprintf(stderr, "[cliffs] tile %d %d: clifftop texels %ld, turf %ld, no polygon %ld; classes", s_bx, s_bz, nTop, nSet, nPix);
		for (int c = 0; c < 32; c++) if (hc[c]) fprintf(stderr, " %d:%ld", c, hc[c]); fprintf(stderr, "\n"); }
}
int bob_pg_tile_shore(void) { return s_active && s_shoreOn; }

int bob_pg_tile_build(unsigned char* body, unsigned char* pal)
{
	if (!s_active) return 0;
	if (s_townsOnly) {
		int any = 0;
		for (int k = 0; k < s_npoly && k < MAXPOLY && !any; k++) any = pg_settle(s_poly[k].at) || !pg_game_img_ok(s_poly[k].at);
		if (!any) { s_active = 0; return 0; }
	}
	struct timespec t0, t1; clock_gettime(CLOCK_MONOTONIC, &t0);
	static uint32_t hist[NSRC];
	static uint32_t used[NSRC];
	static uint32_t src[256 * 256];
	static uint32_t fid[256 * 256];
	static uint64_t fid64[256 * 256];
	static int8_t lvlA[256 * 256];
	static double colU[256], colWv[256];
	static int8_t reg8[32];
	int nused = 0;
	s_nKeepSet = s_nSwapSet = 0;
	s_shoreOn = pg_shore() && !s_inlandWater && !s_townsOnly && pg_shore_field();
	s_sandOn = pg_shore() && !s_townsOnly && pg_field_of(13, 1.6, s_sand13);
	if (pg_chalk()) pg_chalk_load();
	s_chalkOn = pg_chalk() && s_hAny && s_chalkPts && !s_chalkPts->empty() && !bob_cliffs_on();
	if (pg_towns()) pg_frames(s_bx, s_bz);
	const unsigned char* kmask = NULL;
	const int kz = bob_mr_keepzone(s_bx, s_bz, &kmask);
	int urban = 0;
	if (pg_towns() && pg_parks()) {
		urban = pg_urban(s_bx, s_bz);
		int k2, c2, r2; s_chunk = pg_chunk(s_bx, s_bz, &k2, &c2, &r2);
	}
	static uint8_t nearSea[256 * 256];
	int anySea = 0;
	if ((pg_towns() && pg_prom()) || pg_beach()) {
		static uint8_t rowd[256 * 256];
		for (int o = 0; o < 256 * 256 && !anySea; o++) anySea = s_tcls[o] == 2;
		if (anySea) {
			for (int j = 0; j < 256; j++)
				for (int i = 0; i < 256; i++) {
					int m = 0;
					for (int d = -3; d <= 3 && !m; d++) { const int x = i + d; if (x >= 0 && x < 256) m = s_tcls[j * 256 + x] == 2; }
					rowd[j * 256 + i] = (uint8_t)m;
				}
			for (int j = 0; j < 256; j++)
				for (int i = 0; i < 256; i++) {
					int m = 0;
					for (int d = -3; d <= 3 && !m; d++) { const int y = j + d; if (y >= 0 && y < 256) m = rowd[y * 256 + i]; }
					nearSea[j * 256 + i] = (uint8_t)m;
				}
		}
	}
	const int32_t gx0 = s_bx * 256, gz0 = s_bz * 256;
	fx_tile_begin(gx0, gz0);
	for (int i = 0; i < 256; i++) {
		colU[i] = (gx0 + i + 0.5) * TEX_M;
		colWv[i] = 250.0 * sin(colU[i] * (2 * M_PI / 2300.0) + 0.4);
	}
	for (int j = 0; j < 256; j++) {
		const int32_t gz = gz0 + j;
		const double v = (gz + 0.5) * TEX_M;
		const double wuoff = 250.0 * sin(v * (2 * M_PI / 1700.0) + 1.3);
		if (!(j & 7))
			for (int k = 0; k < 32; k++) reg8[k] = -1;
		for (int i = 0; i < 256; i++) {
			int c = s_tcls[j * 256 + i];
			const int o = j * 256 + i;
			uint32_t s;
			fid[o] = 0; fid64[o] = 0; lvlA[o] = -1; s_edgeA[o] = 1e9f;
			const Poly* pp = s_pix[o] ? &s_poly[s_pix[o] - 1] : NULL;
			const int setPoly = pp && pg_settle(pp->at);
			int lvl = -1;
			if (pg_towns()) {
				if (pg_built(c)) lvl = c - 9;
				else if (setPoly && (pg_settle_raised(pp->at) || c < 3)) lvl = pg_settle_level(pp->at);
			}
			if (pp && s_inlandWater && pg_water() && (pp->at == 20 || c == 2)) {
				const uint32_t h = (uint32_t)(((uint32_t)((gx0 + i) >> 3) * 0x9E3779B1u) ^ ((uint32_t)(gz >> 1) * 0x85EBCA77u));
				s = (uint32_t)(SRC_WATER + ((h ^ (h >> 15)) * 0x2C1B3C6Du >> 30));
			} else if (lvl >= 0) {
				lvlA[o] = (int8_t)lvl;
				if (anySea && nearSea[o] && c != 2 && !s_shoreOn)
					s = (uint32_t)(SRC_PROM + (((uint32_t)(gx0 + i) * 0x9E3779B1u) ^ ((uint32_t)gz * 0x85EBCA77u)) % NPROM);
				else
					s = pg_built_src(lvl, i, j, gx0 + i, gz);
				s_nKeepSet++;
			} else if (c >= 3 && pp && kz && pg_game_img_ok(pp->at) &&
			           (kz == 1 || pg_grass_at(pp->at) ||
			            (kmask && (kmask[(((j >> 2) * 64 + (i >> 2)) >> 3)] >> (((j >> 2) * 64 + (i >> 2)) & 7) & 1)))) {
				s = poly_src(*pp, i, j);
			} else if (anySea && nearSea[o] && pg_beach() && !s_shoreOn && (c == 4 || c == 5 || c == 7 || c == 15) && pg_open_shore(i, j)) {
				s = img_src(28, (long)(gx0 + i), (long)gz);
			} else if (s_xany && !urban && c >= 3 && (s = pgx_src(o, i, j, c, gx0 + i, gz)) != SRC_NONE) {
			} else if (c >= 3) {
				s_nSwapSet += setPoly;
				if (c == 13 && pp && pp->at == 15 && pg_shore()) c = 6;
				if ((c == 4 || c == 5 || c == 7) && !urban) {
					int8_t& rg = reg8[i >> 3];
					if (rg < 0) rg = (int8_t)pg_region((gx0 + (i & ~7) + 4) * TEX_M, (gz0 + (j & ~7) + 4) * TEX_M);
					if (s_reg[rg].furlong) { double ru0, rv0; pg_field_furlong(colU[i], v, rg, &ru0, &rv0, NULL); c = s_fuse; }
				}
				if (c >= MAXCLS || !s_clsN[c]) c = 4;
				const int nat = s_clsN[c];
				if (nat > 1) {
					const double u = colU[i];
					double ru, rv, edge = 1e9;
					int8_t& rg = reg8[i >> 3];
					if (rg < 0) rg = (int8_t)pg_region((gx0 + (i & ~7) + 4) * TEX_M, (gz0 + (j & ~7) + 4) * TEX_M);
					const uint64_t t = pg_field(u, v, wuoff, colWv[i], rg, &ru, &rv, &edge);
					if (urban) { s = pg_park_src(i, j, gx0 + i, gz, t, ru, rv); goto have_src; }
					s_regA[o] = rg;
					if (s_reg[rg].furlong) s_edgeA[o] = (float)edge;
					fid[o] = (uint32_t)(t ^ (t >> 32)) | 1u;
					fid64[o] = t | 1ull;
					const int at = s_clsAT[c][(uint32_t)(t >> 33) % (uint32_t)nat];
					double tu = ru / TEX_M + (double)((t >> 8) & 1023), tv = rv / TEX_M + (double)((t >> 20) & 1023);
					if (t & 1) { double q = tu; tu = tv; tv = q; }
					s = img_src(at, (long)ifloor(tu), (long)ifloor(tv));
					if (pg_fieldtint() && s < SRC_GREY && pg_fieldtex() && (c == 4 || c == 5)) {
						s = pg_fieldtex_src(s, c, t, ru, rv, edge, i, j, gx0 + i, gz);
					} else if (pg_fieldtint() && s < SRC_GREY) {
						static const int8_t AR[8] = { -1, 0, 1, 2, 3, 2, 4, 6 }, PA[8] = { -1, 4, 5, 6, 7, 4, 5, 7 };
						static const int8_t AR2[8] = { 0, 1, 0, 1, 2, 3, 4, 6 };
						const int rows = pg_rows() && c != 5;
						int k = (c == 5 ? PA : rows ? AR2 : AR)[(t >> 44) & 7];
						if (rows && k >= 0 && k <= 3 && (ifloor(((t & 1) ? ru : rv) / 7.0) & 1)) k += NFTINT;
						if (k >= 0) s = (uint32_t)(SRC_FTINT + k * 8192) + s;
					}
				} else if (urban && (c == 7 || c == 8)) {
					const double u = colU[i];
					double ru, rv;
					int8_t& rg = reg8[i >> 3];
					if (rg < 0) rg = (int8_t)pg_region((gx0 + (i & ~7) + 4) * TEX_M, (gz0 + (j & ~7) + 4) * TEX_M);
					const uint64_t t = pg_field(u, v, wuoff, colWv[i], rg, &ru, &rv);
					s = pg_park_src(i, j, gx0 + i, gz, t, ru, rv);
				} else {
					const int at = s_clsAT[c][0], sc = pg_hirez(at) ? 2 : 1;
					s = img_src(at, (long)(gx0 + i) * sc, (long)gz * sc);
				}
			} else if (c == 1 && anySea && nearSea[o] && pg_beach() && !s_shoreOn && pp && (pp->at <= 14 || (pp->at >= 17 && pp->at <= 19)) &&
			           pg_open_shore(i, j)) {
				s = img_src(28, (long)(gx0 + i), (long)gz);
			} else if (s_pix[o]) {
				s = pg_game_img_ok(s_poly[s_pix[o] - 1].at) ? poly_src(s_poly[s_pix[o] - 1], i, j) : img_src(PLAIN_AT, (long)(gx0 + i), (long)gz);
			} else {
				src[o] = SRC_NONE;
				continue;
			}
		have_src:
			src[o] = s;
			if (!hist[s]) used[nused++] = s;
			hist[s]++;
		}
	}
	{
		static int aa = -1; if (aa < 0) { const char* e = getenv("BOB_PERIOD_GROUND_FIELDAA"); aa = (e && *e == '0') ? 0 : 1; }
		if (aa) {
			static uint32_t orig[256 * 256];
			memcpy(orig, src, sizeof orig);
			static const int NB8[8][2] = { { -1, 0 }, { 1, 0 }, { 0, -1 }, { 0, 1 }, { -1, -1 }, { 1, -1 }, { -1, 1 }, { 1, 1 } };
			for (int j = 0; j < 256; j++)
				for (int i = 0; i < 256; i++) {
					const int o = j * 256 + i;
					const float e = s_edgeA[o];
					if (e >= 0.5f * (float)TEX_M || !fid[o] || orig[o] == SRC_NONE) continue;
					int q = -1;
					for (int k = 0; k < 8 && q < 0; k++) {
						const int x = i + NB8[k][0], y = j + NB8[k][1];
						if (x < 0 || y < 0 || x > 255 || y > 255) continue;
						const int r = y * 256 + x;
						if (fid[r] && fid[r] != fid[o] && orig[r] != SRC_NONE) q = r;
					}
					if (q < 0) continue;
					const double w = 0.5 - (double)e / TEX_M;
					uint8_t a[3], b[3]; src_rgb((int)orig[o], a); src_rgb((int)orig[q], b);
					pg_set_src(src, hist, used, &nused, o, rgb_src(a[0] + (b[0] - a[0]) * w, a[1] + (b[1] - a[1]) * w, a[2] + (b[2] - a[2]) * w));
				}
		}
	}
	if (pg_hedges())
		for (int j = 1; j < 256; j++)
			for (int i = 1; i < 256; i++) {
				const int o = j * 256 + i;
				const uint32_t f = fid[o];
				if (!f) continue;
				const uint32_t fw = fid[o - 1], fs = fid[o - 256];
				if (!((fw && fw != f) || (fs && fs != f))) continue;
				const Region& HR = s_reg[s_regA[o]];
				if (HR.hedgeLines < 1.0) {
					const uint64_t fn = (fw && fw != f) ? fid64[o - 1] : fid64[o - 256];
					if (!fid64[o] || !fn || !pg_boundary_pick(fid64[o], fn, 0x4ED7100000000000ull, HR.hedgeLines)) continue;
				}
				const uint64_t h = pg_smix(((uint64_t)(uint32_t)((gx0 + i) >> 2) << 32) ^ (uint64_t)(uint32_t)((gz0 + j) >> 2) ^
				                           0x4ED6E00000000000ull);
				if ((h & 15) < 2) continue;
				const uint32_t hs = (h >> 12) % 3 == 0 ? SRC_HEDGE : (h >> 12) % 3 == 1 ? SRC_HEDGE + 1 : SRC_HEDGE + 2;
				int tree = ((h >> 8) & 0xFFFF) % 12 == 0;
				if (tree && pg_hedge_trees_share(HR) < 1.0) {
					const uint64_t fn = (fw && fw != f) ? fid64[o - 1] : fid64[o - 256];
					if (fid64[o] && fn) tree = pg_boundary_trees(fid64[o], fn, pg_hedge_trees_share(HR));
				}
				const uint32_t sv = tree ? (uint32_t)(SRC_HEDGE + 3) : hs;
				int os[4] = { o, -1, -1, -1 }, n = 1;
				if (tree || ((h >> 4) & 7) < 4) { if (i < 255) os[n++] = o + 1; }
				if (tree) { if (j < 255) os[n++] = o + 256; if (i < 255 && j < 255) os[n++] = o + 257; }
				for (int q = 0; q < n; q++) {
					const int oq = os[q];
					if (!fid[oq] || src[oq] == SRC_NONE) continue;
					src[oq] = sv;
					if (!hist[sv]) used[nused++] = sv;
					hist[sv]++;
				}
			}
	if (s_chalkOn) pg_chalk_pass(src, hist, used, &nused, gx0, gz0);
	if (s_sandOn) pg_sand_edge_pass(src, hist, used, &nused, gx0, gz0);
	if (s_shoreOn) pg_shore_pass(src, hist, used, &nused, lvlA, gx0, gz0);
	if (s_hAny && bob_cliffs_on()) pg_clifftop_pass(src, hist, used, &nused, gx0, gz0);
	int top = SRC_GREY; uint32_t topn = 0;
	for (int t = 0; t < nused; t++) if (hist[used[t]] > topn) { topn = hist[used[t]]; top = used[t]; }
	if (!nused) { used[nused++] = SRC_GREY; hist[SRC_GREY] = 1; }
	for (int pass = 0; pass < 2; pass++)
		for (int j = 0; j < 256; j++)
			for (int i = 0; i < 256; i++) {
				int o = j * 256 + i;
				if (src[o] != SRC_NONE) continue;
				int n = -1;
				if (i > 0 && src[o - 1] != SRC_NONE) n = o - 1;
				else if (i < 255 && src[o + 1] != SRC_NONE) n = o + 1;
				else if (j > 0 && src[o - 256] != SRC_NONE) n = o - 256;
				else if (j < 255 && src[o + 256] != SRC_NONE) n = o + 256;
				if (n >= 0) src[o] = src[n];
				else if (pass == 1) src[o] = (uint32_t)top;
			}
	for (int t = 0; t < nused; t++) {
		CE& e = s_ce[t];
		src_rgb(used[t], e.c); e.w = hist[used[t]]; e.s = used[t];
	}
	median_cut(nused, pal);
	for (int o = 0; o < 256 * 256; o++) body[o] = s_lut[src[o]];
	for (int t = 0; t < nused; t++) hist[used[t]] = 0;
	clock_gettime(CLOCK_MONOTONIC, &t1);
	s_buildMs = (t1.tv_sec - t0.tv_sec) * 1e3 + (t1.tv_nsec - t0.tv_nsec) * 1e-6;
	s_lastBody = body; s_lastPal = pal;
	return 1;
}

static void dump_tex(const char* path)
{
	FILE* f = fopen(path, "wb");
	if (!f) return;
	fprintf(f, "P6\n256 256\n255\n");
	for (int o = 0; o < 256 * 256; o++) fwrite(s_lastPal + 3 * s_lastBody[o], 1, 3, f);
	fclose(f);
}

void bob_pg_tile_end(void)
{
	struct timespec t1; clock_gettime(CLOCK_MONOTONIC, &t1);
	double ms = (t1.tv_sec - s_t0.tv_sec) * 1e3 + (t1.tv_nsec - s_t0.tv_nsec) * 1e-6;
	if (pg_trace()) {
		static const char* KN[] = {"absent", "uniform", "lo", "hi"};
		const char* k = s_kind == -2 ? "off" : s_kind == -1 ? "error" : (s_kind >= 0 && s_kind <= 3) ? KN[s_kind] : "?";
		fprintf(stderr, "[pground] b=%d,%d kind=%s%s rez=%d polys=%d build_ms=%.3f ms=%.3f towns built=%d open=%d specks=%d/%d speck_ms=%.3f\n",
		        s_bx, s_bz, k, (!s_active && s_kind == K_UNIFORM) ? "(keep)" : "", s_rez,
		        s_active ? (s_npoly > MAXPOLY ? MAXPOLY : s_npoly) : 0, s_buildMs, ms,
		        s_active ? s_nKeepSet : 0, s_active ? s_nSwapSet : 0, s_active ? s_nSpeck : 0, s_active ? s_nSpeckPx : 0,
		        s_active ? s_speckMs : 0.0);
		if (s_active && s_xany)
			fprintf(stderr, "[pground] b=%d,%d farmheath heath=%d farmyard=%d\n", s_bx, s_bz, s_xnH, s_xnF);
	}
	static int dx = -2, dz = -2, dn = 1; static char dir[400] = "/tmp";
	if (dx == -2) {
		dx = -1;
		const char* e = getenv("BOB_PERIOD_DUMP");
		if (e && sscanf(e, "%d,%d", &dx, &dz) == 2) {
			const char* c = strchr(e, ','); c = c ? strchr(c + 1, ',') : NULL;
			if (c && c[1]) snprintf(dir, sizeof(dir), "%s", c + 1);
		} else dx = -1;
		const char* n = getenv("BOB_PERIOD_DUMP_N");
		if (n && atoi(n) > 1 && atoi(n) <= 8) dn = atoi(n);
	}
	if (dx >= 0 && s_bx >= dx && s_bx < dx + dn && s_bz >= dz && s_bz < dz + dn) {
		char p[512];
		snprintf(p, sizeof(p), "%s/pg_%d_%d_r%d_tile.ppm", dir, s_bx, s_bz, s_rez);
		int w = 0, h = 0, ok = 0;
		unsigned char* rgb = bob_rtt_read_last(&w, &h);
		if (rgb) {
			FILE* f = fopen(p, "wb");
			if (f) { fprintf(f, "P6\n%d %d\n255\n", w, h); fwrite(rgb, 3, (size_t)w * h, f); fclose(f); ok = 1; }
			free(rgb);
		}
		if (s_active && s_lastBody) {
			char q[512]; snprintf(q, sizeof(q), "%s/pg_%d_%d_r%d_tex.ppm", dir, s_bx, s_bz, s_rez);
			dump_tex(q);
		}
		fprintf(stderr, "[pground] dump b=%d,%d rez=%d -> %s%s\n", s_bx, s_bz, s_rez, p, ok ? "" : " (no read-back)");
	}
	s_lastBody = NULL; s_active = 0;
}

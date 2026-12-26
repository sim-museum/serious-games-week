// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "bob_cliffs.h"
#include "bob_scenery.h"
#include "bob_landmarks.h"
#include "bob_airfield_dress.h"
#include <SDL.h>
#include <SDL_opengl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <math.h>
#include <fcntl.h>
#include <unistd.h>
#include <time.h>
#include <vector>
#include <unordered_map>
#include <algorithm>
long bob_pg_inflate(const unsigned char* src, unsigned long n, unsigned char* out, unsigned long cap);
extern "C" uint64_t bob_pg_field_at(double u, double v);
extern "C" double bob_pg_hedge_trees_at(double u, double v, int* furlong);
#include <string>

namespace {

const int DEFAULT_ON = 1;
int s_on = -1, s_parts = 0, s_trace = -1, s_nocull = 0;
double s_dist = 4000.0;
enum { PART_TREES = 1, PART_DECKS = 2, PART_BUILD = 4, PART_CHURCH = 8, PART_FARM = 16, PART_SPECIES = 32 };
int slabs_on(void) { static int v = -1; if (v < 0) { const char* e = getenv("BOB_SCENERY_SLABS"); v = (e && *e == '1') && !bob_sim_towns_flat();    } return v; }
double s_bdist = 12000.0, s_bFull = 2000.0, s_bPow = 1.6;
double s_bGrowFar = 1.6;
const double BFADE = 0.15, BGROW = 0.25;
double bkeep(double d)
{
	if (d >= s_bdist) return 0.0;
	double k = d <= s_bFull ? 1.0 : pow(s_bFull / d, s_bPow);
	if (d > s_bdist * (1.0 - BFADE)) k *= (s_bdist - d) / (s_bdist * BFADE);
	return k;
}
int scn_on(void)
{
	if (s_on < 0) {
		const char* e = getenv("BOB_SCENERY3D");
		s_on = e ? (atoi(e) != 0) : DEFAULT_ON;
		const char* p = getenv("BOB_SCENERY_PARTS"); if (!p) p = "tdbcfs";
		s_parts = (strchr(p, 't') ? PART_TREES : 0) | (strchr(p, 'd') ? PART_DECKS : 0) | (strchr(p, 'b') ? PART_BUILD : 0) |
		          (strchr(p, 'c') ? PART_CHURCH : 0) | (strchr(p, 'f') ? PART_FARM : 0) | (strchr(p, 's') ? PART_SPECIES : 0);
		const char* bd = getenv("BOB_SCENERY_BDIST"); if (bd && atof(bd) > 100.0) s_bdist = atof(bd);
		const char* bf = getenv("BOB_SCENERY_BFULL"); if (bf && atof(bf) > 100.0) s_bFull = atof(bf);
		const char* bp = getenv("BOB_SCENERY_BPOW"); if (bp && atof(bp) > 0.1) s_bPow = atof(bp);
		const char* bg = getenv("BOB_SCENERY_BGROWFAR"); if (bg && atof(bg) >= 1.0) s_bGrowFar = atof(bg);
		if (s_bFull > s_bdist) s_bFull = s_bdist;
		const char* d = getenv("BOB_SCENERY_DIST"); if (d && atof(d) > 100.0) s_dist = atof(d);
		s_nocull = getenv("BOB_SCENERY_NOCULL") ? 1 : 0;
		fprintf(stderr, "[scenery] TERRAIN-3D-1 %s (trees=%d decks=%d buildings=%d dist=%.0f m, buildings %.0f m: all to %.0f m, then (d0/d)^%.2f; slabs %d)%s\n", s_on ? "ON" : "OFF",
		        (s_parts & PART_TREES) ? 1 : 0, (s_parts & PART_DECKS) ? 1 : 0, (s_parts & PART_BUILD) ? 1 : 0, s_dist, s_bdist, s_bFull, s_bPow, slabs_on(),
		        s_on ? "; BOB_SCENERY3D=0 turns it off" : "");
	}
	return s_on;
}
int scn_trace(void) { if (s_trace < 0) { const char* e = getenv("BOB_TRACE_SCENERY"); s_trace = (e && *e && *e != '0') ? 1 : 0; } return s_trace; }

const int NBLK = 512, CELLS = 64;
const double BLOCK_M = 1310.72, CELL_M = BLOCK_M / CELLS;
struct ObjRec { uint16_t kind, flags; float u, v, heading, length, width, height; uint32_t src; };
int s_fd = -1, s_fileState = 0;
std::vector<uint32_t> s_index;
std::vector<uint32_t> s_index2;
int s_treeZ = 0;
int s_bFrames = 0;
int s_shoreBand = 0;
std::vector<ObjRec> s_objs;
long s_cellsBlocks = 0;
std::string s_objPath;
uint32_t rd32(const unsigned char* p) { return p[0] | (p[1] << 8) | (p[2] << 16) | ((uint32_t)p[3] << 24); }
int scn_file(void)
{
	if (s_fileState) return s_fileState > 0;
	s_fileState = -1;
	std::string path;
	if (const char* f = getenv("BOB_SCENERY_FILE")) path = f;
	else if (const char* g = getenv("BOB_PERIOD_GROUND_FILE")) { path = g; size_t sl = path.rfind('/'); path = (sl == std::string::npos ? std::string() : path.substr(0, sl + 1)) + "bobobj1.bin"; }
	else path = "Landscap/bobobj1.bin";
	s_objPath = path;
	int fd = ::open(path.c_str(), O_RDONLY);
	if (fd < 0) { fprintf(stderr, "[scenery] %s: cannot open -- no scenery trees or decks; the game's raised woods stay\n", path.c_str()); return 0; }
	unsigned char h[64];
	if (pread(fd, h, 64, 0) != 64 || memcmp(h, "BOBOBJ1\0", 8) != 0 || rd32(h + 8) != 1 || rd32(h + 12) != (uint32_t)NBLK ||
	    rd32(h + 16) != (uint32_t)NBLK || rd32(h + 20) != 131072u || rd32(h + 24) != (uint32_t)CELLS) {
		fprintf(stderr, "[scenery] %s: not a BOBOBJ1 v1 file -- no scenery trees or decks\n", path.c_str()); ::close(fd); return 0; }
	const uint32_t ioff = rd32(h + 28), nobj = rd32(h + 32), ooff = rd32(h + 36);
	s_index.assign((size_t)NBLK * NBLK * 2, 0);
	const size_t ib = s_index.size() * 4;
	std::vector<unsigned char> buf(ib);
	if (pread(fd, buf.data(), ib, ioff) != (ssize_t)ib) { fprintf(stderr, "[scenery] %s: short index\n", path.c_str()); ::close(fd); return 0; }
	for (size_t i = 0; i < s_index.size(); i++) s_index[i] = rd32(&buf[i * 4]);
	for (size_t i = 0; i < s_index.size(); i += 2) if (s_index[i + 1]) s_cellsBlocks++;
	s_bFrames = (rd32(h + 40) & 2) ? 1 : 0; s_treeZ = (rd32(h + 40) & 4) ? 1 : 0; s_shoreBand = (rd32(h + 40) & 16) ? 1 : 0;
	if (rd32(h + 40) & 1) {
		const uint32_t i2 = rd32(h + 44);
		if (pread(fd, buf.data(), ib, i2) == (ssize_t)ib) { s_index2.assign(s_index.size(), 0); for (size_t i = 0; i < s_index2.size(); i++) s_index2[i] = rd32(&buf[i * 4]); }
	}
	if (nobj > 0 && nobj < 100000) {
		std::vector<unsigned char> ob((size_t)nobj * 32);
		if (pread(fd, ob.data(), ob.size(), ooff) == (ssize_t)ob.size())
			for (uint32_t k = 0; k < nobj; k++) { ObjRec r; memcpy(&r, &ob[(size_t)k * 32], 32); s_objs.push_back(r); }
	}
	s_fd = fd; s_fileState = 1;
	fprintf(stderr, "[scenery] %s: %ld blocks with woods, %zu objects\n", path.c_str(), s_cellsBlocks, s_objs.size());
	return 1;
}

uint64_t splitmix64(uint64_t x)
{
	x += 0x9E3779B97F4A7C15ull;
	uint64_t z = x;
	z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9ull;
	z = (z ^ (z >> 27)) * 0x94D049BB133111EBull;
	return z ^ (z >> 31);
}

struct Inst { float du, dv, y, yaw, sxz, sy, sz, kind; };
struct Block { int state = 0; int tries = 0; int coarse = 0; long lastUsed = 0; std::vector<Inst> inst, bld;
	unsigned vbo = 0; int vboN = -1; int grp[8] = { 0, 0, 0, 0, 0, 0, 0, 0 }; };
std::vector<unsigned> s_vboFree;
std::unordered_map<int, Block> s_blocks;
struct Deck { int ready = 0; int coarse = 0; std::vector<Inst> parts; double u0 = 0, v0 = 0; };
std::vector<Deck> s_decks;
struct TestBox { double u, v, s, h; int ready; float y; };
std::vector<TestBox> s_test;
long s_groundCalls = 0, s_groundMiss = 0, s_rebuilt = 0;
extern "C" int bob_coarse_ground_cm(long x_cm, long z_cm);

int s_coarseHit = 0;
long s_coarseReads = 0;
int ground_m(double u, double v, float* y, unsigned char* type, int allowCoarse = 0)
{
	long a = 0; unsigned char t = 0; s_groundCalls++;
	const int r = bob_scenery_ground_cm((long)floor(u * 100.0), (long)floor(v * 100.0), &a, &t);
	if (r < 1) {
		if (allowCoarse) { const int c = bob_coarse_ground_cm((long)floor(u * 100.0), (long)floor(v * 100.0));
			if (c >= 0) { *y = (float)(c * 0.01); if (type) *type = 0; s_coarseHit = 1; s_coarseReads++; return 1; } }
		s_groundMiss++; return 0; }
	*y = (float)(a * 0.01); if (type) *type = t; return 1;
}

int decode_cells(uint32_t off, uint32_t len, int vbits, unsigned char* cell, int z = 0)
{
	if (!len) { memset(cell, 0, CELLS * CELLS); return 1; }
	std::vector<unsigned char> rl(len);
	if (pread(s_fd, rl.data(), len, off) != (ssize_t)len) return 0;
	if (z) { std::vector<unsigned char> raw(CELLS * CELLS + 16); const long n = bob_pg_inflate(rl.data(), len, raw.data(), raw.size());
		if (n <= 0) return 0; raw.resize((size_t)n); rl.swap(raw); len = (uint32_t)n; }
	const int rmask = (1 << vbits) - 1; int n = 0;
	for (uint32_t k = 0; k < len && n < CELLS * CELLS; k++) { const int val = rl[k] >> vbits, run = (rl[k] & rmask) + 1;
		for (int r = 0; r < run && n < CELLS * CELLS; r++) cell[n++] = (unsigned char)val; }
	return n == CELLS * CELLS;
}
int in_england(double u, double v) { return (u - 337948.0) * 129703.0 - (v - 235685.0) * 89883.0 <= 0.0; }
int in_london(double u, double v) { return u > 276000.0 && u < 298000.0 && v > 343000.0 && v < 359000.0; }
inline double hb8(uint64_t h, int k) { return ((h >> (8 * k)) & 0xFF) / 255.0; }
inline long fdiv(long a, long b) { long q = a / b; if ((a % b) && ((a < 0) != (b < 0))) q--; return q; }
inline long fmod_l(long a, long b) { long r = a % b; return r < 0 ? r + b : r; }
int pick(double r, const double* cum, int n) { for (int k = 0; k < n - 1; k++) if (r < cum[k]) return k; return n - 1; }
void paint(double u, double v, uint64_t h, int* wall, int* roof)
{
	static const int Wl[3][6] = { { 1, 0, 2, 5, 3, 4 }, { 0, 2, 5, 3, 1, 4 }, { 3, 4, 2, 0, 1, 5 } };
	static const double Wc[3][6] = { { .42, .66, .84, .90, .97, 1 }, { .55, .75, .85, .95, 1, 1 }, { .45, .80, .90, 1, 1, 1 } };
	static const int Rl[3][4] = { { 0, 1, 2, 3 }, { 1, 0, 2, 3 }, { 0, 3, 1, 2 } };
	static const double Rc[3][4] = { { .75, .93, 1, 1 }, { .55, .80, 1, 1 }, { .45, .80, 1, 1 } };
	const int reg = in_london(u, v) ? 0 : in_england(u, v) ? 1 : 2;
	*wall = Wl[reg][pick(hb8(h, 2), Wc[reg], 6)];
	*roof = Rl[reg][pick(hb8(h, 3), Rc[reg], 4)];
}
long s_bPlaced = 0, s_bSlab = 0, s_bTypeRej = 0, s_bRejAt[32];
struct Excl { double u, v, r; };
std::vector<Excl> s_excl;
int excluded(double u, double v)
{
	for (const Excl& e : s_excl) { const double du = u - e.u, dv = v - e.v; if (du * du + dv * dv < e.r * e.r) return 1; }
	return 0;
}
const double ST_D = 56.0, ST_W = 4.0, PLOT = 5.5, REG_M = BLOCK_M / 4.0, XSTREET = 112.0;
inline int cell_at(const unsigned char* bcell, double du, double dvn)
{
	if (du < 0 || dvn < 0 || du >= BLOCK_M || dvn >= BLOCK_M) return -1;
	const int i = (int)(du / CELL_M), j = CELLS - 1 - (int)(dvn / CELL_M);
	return bcell[j * CELLS + i];
}
void put_bld(Block& b, int xb, int zb, double pu, double pv, double yaw, double depth, double front, double H, int mk,
             int wall, int roof, double tint, float y0, double lift = 0.0)
{
	float gy; unsigned char t = 0;
	if (!ground_m(xb * BLOCK_M + pu, zb * BLOCK_M + pv, &gy, &t, 1)) gy = y0;
	Inst q; q.du = (float)pu; q.dv = (float)pv; q.yaw = (float)yaw; q.sxz = (float)depth; q.sz = (float)front;
	q.kind = (float)(32 * mk + wall + 6 * roof) + (float)(tint * 0.9); q.y = (float)(gy - 0.8 + lift); q.sy = (float)(H + 0.8);
	b.bld.push_back(q); s_bPlaced++;
}
inline int in_kent(double u, double v) { return in_england(u, v) && u > 292000.0 && u < 365000.0 && v > 300000.0 && v < 346000.0; }
int streets_on(void) { static int v = -1; if (v < 0) { const char* e = getenv("BOB_SCENERY_STREETS"); v = !(e && *e == '0'); } return v; }
int s_strFd = -1, s_strState = 0; uint32_t s_strData = 0; std::vector<uint32_t> s_strIndex;
long s_strBlocks = 0, s_strHouses = 0;
int str_file(void)
{
	if (s_strState) return s_strState > 0;
	s_strState = -1;
	if (!streets_on()) return 0;
	std::string path;
	if (const char* f = getenv("BOB_SCENERY_STREETS_FILE")) path = f;
	else { size_t sl = s_objPath.rfind('/'); path = (sl == std::string::npos ? std::string() : s_objPath.substr(0, sl + 1)) + "bobstr1.bin"; }
	const int fd = ::open(path.c_str(), O_RDONLY);
	if (fd < 0) { fprintf(stderr, "[scenery] %s: cannot open -- houses on the P4 frame rows\n", path.c_str()); return 0; }
	unsigned char h[64];
	if (pread(fd, h, 64, 0) != 64 || memcmp(h, "BOBSTR1\0", 8) != 0 || rd32(h + 8) != 1 || rd32(h + 12) != (uint32_t)NBLK ||
	    rd32(h + 16) != (uint32_t)NBLK || rd32(h + 20) != 131072u || rd32(h + 24) != 16u) {
		fprintf(stderr, "[scenery] %s: not a BOBSTR1 v1 file -- houses on the P4 frame rows\n", path.c_str()); ::close(fd); return 0; }
	const uint32_t ioff = rd32(h + 36); s_strData = rd32(h + 40);
	s_strIndex.assign((size_t)NBLK * NBLK * 2, 0);
	std::vector<unsigned char> buf(s_strIndex.size() * 4);
	if (pread(fd, buf.data(), buf.size(), ioff) != (ssize_t)buf.size()) { ::close(fd); return 0; }
	for (size_t i = 0; i < s_strIndex.size(); i++) s_strIndex[i] = rd32(&buf[i * 4]);
	for (size_t i = 0; i < s_strIndex.size(); i += 2) if (s_strIndex[i + 1]) s_strBlocks++;
	s_strFd = fd; s_strState = 1;
	fprintf(stderr, "[scenery] %s: streets in %ld blocks (%u pieces)\n", path.c_str(), s_strBlocks, rd32(h + 28));
	return 1;
}
struct SPiece { int cls, flags; uint32_t id; std::vector<double> x, y, a; };
int load_streets(int xb, int zb, std::vector<SPiece>& out)
{
	out.clear();
	if (!str_file()) return 0;
	const size_t e = ((size_t)zb * NBLK + xb) * 2; const uint32_t off = s_strIndex[e], len = s_strIndex[e + 1];
	if (len < 8) return 0;
	std::vector<unsigned char> z(len);
	if (pread(s_strFd, z.data(), len, (off_t)s_strData + off) != (ssize_t)len) return 0;
	const uint32_t rawn = rd32(z.data());
	if (rawn < 4 || rawn > (64u << 20)) return 0;
	std::vector<unsigned char> r(rawn + 16);
	const long n = bob_pg_inflate(z.data() + 4, len - 4, r.data(), r.size());
	if (n != (long)rawn) return 0;
	const uint32_t np = rd32(r.data()); size_t p = 4;
	for (uint32_t k = 0; k < np && p + 12 <= (size_t)n; k++) {
		SPiece s; s.cls = r[p]; s.flags = r[p + 1]; const int cnt = r[p + 2] | (r[p + 3] << 8); s.id = rd32(&r[p + 4]);
		float a0; memcpy(&a0, &r[p + 8], 4); p += 12;
		if (p + 4 * (size_t)cnt > (size_t)n) break;
		double acc = a0;
		for (int i = 0; i < cnt; i++, p += 4) {
			const int16_t xi = (int16_t)(r[p] | (r[p + 1] << 8)), yi = (int16_t)(r[p + 2] | (r[p + 3] << 8));
			const double x = xi / 16.0, y = yi / 16.0;
			if (i) acc += hypot(x - s.x.back(), y - s.y.back());
			s.x.push_back(x); s.y.push_back(y); s.a.push_back(acc);
		}
		if (cnt >= 2) out.push_back(std::move(s));
	}
	return (int)out.size();
}
inline double street_hw(int cls) { return cls == 1 ? 5.5 : cls == 2 ? 4.5 : 3.5; }
struct StreetCtx {
	std::vector<SPiece> pc;
	std::vector<std::vector<std::pair<int, int>>> g;
	struct Box { double cx, cy, ax, ay, hf, hd; };
	std::vector<Box> box; std::vector<std::vector<int>> bg;
	void init() {
		g.assign(CELLS * CELLS, {}); bg.assign(CELLS * CELLS, {}); box.clear();
		for (int p = 0; p < (int)pc.size(); p++) for (size_t s = 0; s + 1 < pc[p].x.size(); s++) {
			const double x0 = fmin(pc[p].x[s], pc[p].x[s + 1]) - 12.0, x1 = fmax(pc[p].x[s], pc[p].x[s + 1]) + 12.0;
			const double y0 = fmin(pc[p].y[s], pc[p].y[s + 1]) - 12.0, y1 = fmax(pc[p].y[s], pc[p].y[s + 1]) + 12.0;
			const int i0 = std::max(0, (int)floor(x0 / CELL_M)), i1 = std::min(CELLS - 1, (int)floor(x1 / CELL_M));
			const int j0 = std::max(0, (int)floor(y0 / CELL_M)), j1 = std::min(CELLS - 1, (int)floor(y1 / CELL_M));
			for (int j = j0; j <= j1; j++) for (int i = i0; i <= i1; i++) g[j * CELLS + i].push_back(std::make_pair(p, (int)s));
		}
	}
	static int cellOf(double x, double y) { const int i = std::max(0, std::min(CELLS - 1, (int)floor(x / CELL_M))), j = std::max(0, std::min(CELLS - 1, (int)floor(y / CELL_M))); return j * CELLS + i; }
	bool clear(double x, double y, double need) const {
		for (const auto& r : g[cellOf(x, y)]) {
			const SPiece& q = pc[r.first]; const int s = r.second;
			const double dx = q.x[s + 1] - q.x[s], dy = q.y[s + 1] - q.y[s], L2 = dx * dx + dy * dy;
			double t = L2 > 1e-9 ? ((x - q.x[s]) * dx + (y - q.y[s]) * dy) / L2 : 0.0; t = t < 0 ? 0 : t > 1 ? 1 : t;
			const double ex = x - q.x[s] - t * dx, ey = y - q.y[s] - t * dy, lim = street_hw(q.cls) + need;
			if (ex * ex + ey * ey < lim * lim) return false;
		}
		return true;
	}
	static bool overlap(const Box& A, const Box& B) {
		const double dx = B.cx - A.cx, dy = B.cy - A.cy;
		const double axA[2][2] = { { A.ax, A.ay }, { -A.ay, A.ax } }, axB[2][2] = { { B.ax, B.ay }, { -B.ay, B.ax } };
		const double hA[2] = { A.hf, A.hd }, hB[2] = { B.hf, B.hd };
		for (int k = 0; k < 4; k++) {
			const double* n = k < 2 ? axA[k] : axB[k - 2];
			const double ra = hA[0] * fabs(axA[0][0] * n[0] + axA[0][1] * n[1]) + hA[1] * fabs(axA[1][0] * n[0] + axA[1][1] * n[1]);
			const double rb = hB[0] * fabs(axB[0][0] * n[0] + axB[0][1] * n[1]) + hB[1] * fabs(axB[1][0] * n[0] + axB[1][1] * n[1]);
			if (fabs(dx * n[0] + dy * n[1]) >= ra + rb) return false;
		}
		return true;
	}
	bool free(const Box& b) const {
		const int c = cellOf(b.cx, b.cy), ci = c % CELLS, cj = c / CELLS;
		for (int j = std::max(0, cj - 2); j <= std::min(CELLS - 1, cj + 2); j++) for (int i = std::max(0, ci - 2); i <= std::min(CELLS - 1, ci + 2); i++)
			for (int k : bg[j * CELLS + i]) if (overlap(b, box[k])) return false;
		return true;
	}
	bool inside(double x, double y) const {
		const int c = cellOf(x, y), ci = c % CELLS, cj = c / CELLS;
		for (int j = std::max(0, cj - 1); j <= std::min(CELLS - 1, cj + 1); j++) for (int i = std::max(0, ci - 1); i <= std::min(CELLS - 1, ci + 1); i++)
			for (int k : bg[j * CELLS + i]) { const Box& b = box[k]; const double px = x - b.cx, py = y - b.cy;
				if (fabs(px * b.ax + py * b.ay) < b.hf + 1.0 && fabs(-px * b.ay + py * b.ax) < b.hd + 1.0) return true; }
		return false;
	}
	void add(const Box& b) { box.push_back(b); bg[cellOf(b.cx, b.cy)].push_back((int)box.size() - 1); }
	bool at(const SPiece& q, double a, double* x, double* y, double* tx, double* ty) const {
		if (a < q.a.front() || a > q.a.back()) return false;
		size_t s = 0; while (s + 2 < q.a.size() && q.a[s + 1] < a) s++;
		const double L = q.a[s + 1] - q.a[s], t = L > 1e-9 ? (a - q.a[s]) / L : 0.0;
		const double dx = q.x[s + 1] - q.x[s], dy = q.y[s + 1] - q.y[s], dl = hypot(dx, dy);
		*x = q.x[s] + t * dx; *y = q.y[s] + t * dy; *tx = dl > 1e-9 ? dx / dl : 0.0; *ty = dl > 1e-9 ? dy / dl : 1.0;
		return true;
	}
};
void paint_village(double u, double v, uint64_t h, int* wall, int* roof)
{
	if (!in_england(u, v)) { paint(u, v, h, wall, roof); return; }
	static const int Wl[5] = { 0, 2, 3, 5, 1 }; static const double Wc[5] = { .38, .56, .74, .90, 1 };
	static const int Rl[3] = { 1, 2, 0 }; static const double Rc[3] = { .62, .86, 1 };
	*wall = Wl[pick(hb8(h, 2), Wc, 5)]; *roof = Rl[pick(hb8(h, 3), Rc, 3)];
}
struct SHouse { double x, f, d, H, sb, turn; int mk, paintKind, wall, roof; double garden; uint64_t hp, hpaint; };
void street_patterns(int cls, int road, int lon, uint64_t hG, uint64_t hS, std::vector<SHouse>& out)
{
	out.clear();
	auto H = [&](double x, double f, double d, double h, double sb, int mk, int pk, double gar, uint64_t hp) {
		SHouse s; s.x = x; s.f = f; s.d = d; s.H = h; s.sb = sb; s.turn = 0.0; s.mk = mk; s.paintKind = pk; s.wall = 0; s.roof = 0; s.garden = gar; s.hp = hp; s.hpaint = hp; out.push_back(s); };
	const double r = hb8(hG, 0);
	if (cls == 0) {
		if (road <= 2 && r < 0.08) {
			SHouse s; s.x = 30.0; s.f = 12.0 + 3.0 * hb8(hG, 1); s.d = 9.0; s.H = 8.0; s.sb = 2.0 + 2.0 * hb8(hG, 2); s.turn = 0.0; s.mk = 3;
			s.paintKind = 2; s.wall = hb8(hG, 3) < 0.6 ? 3 : 2; s.roof = hb8(hG, 4) < 0.7 ? 1 : 0; s.garden = 0.3; s.hp = hG; s.hpaint = hG; out.push_back(s);
		} else if (r < 0.24) {
			const uint64_t h2 = splitmix64(hG);
			H(12.0, 8.5 + 2.0 * hb8(h2, 1), 8.0, 7.0 + 0.8 * hb8(h2, 2), 4.0 + 4.0 * hb8(h2, 3), 3, 1, 0.5, h2);
			SHouse b; b.x = 42.0 + 6.0 * hb8(h2, 4); b.f = 17.0 + 6.0 * hb8(h2, 5); b.d = 8.5 + 2.0 * hb8(h2, 6); b.H = 7.0 + 1.2 * hb8(h2, 7);
			b.sb = 6.0 + 10.0 * hb8(hG, 5); b.turn = hb8(hG, 6) < 0.35 ? 1.5707963267948966 : 0.0; b.mk = 1; b.paintKind = 2; b.wall = 5;
			b.roof = hb8(hG, 7) < 0.6 ? 1 : 2; b.garden = 0.0; b.hp = splitmix64(h2); b.hpaint = b.hp; out.push_back(b);
		} else if (r < 0.36) {
			const int n = 3 + (int)((hG >> 9) & 1); const double f = 5.0 + 0.6 * hb8(hG, 1), sb = 1.5 + 3.5 * hb8(hG, 2), h = 6.0 + 1.2 * hb8(hG, 3);
			for (int i = 0; i < n; i++) H(14.0 + (i + 0.5) * f, f, 6.5, h, sb, 3, 1, 0.25, hG);
		} else if (r < 0.52) {
			const double sb = 4.0 + 4.0 * hb8(hG, 2), h = 7.2 + 0.8 * hb8(hG, 3);
			H(16.75, 6.5, 8.0, h, sb, 3, 1, 0.45, hG); H(23.25, 6.5, 8.0, h, sb, 3, 1, 0.45, hG);
			const uint64_t h2 = splitmix64(hG ^ 0x51ull);
			if (hb8(h2, 0) < 0.85) H(48.0 + 6.0 * (hb8(h2, 1) - 0.5), 7.0 + 2.0 * hb8(h2, 2), 6.5 + 1.5 * hb8(h2, 3), 6.0 + 1.5 * hb8(h2, 4), 3.0 + 6.0 * hb8(h2, 5), 3, 1, 0.5, h2);
		} else {
			for (int k = 0; k < 3; k++) {
				const uint64_t h2 = splitmix64(hG ^ (uint64_t)(k + 0x61));
				if (hb8(h2, 0) >= 0.75) continue;
				H(11.0 + 22.0 * k + 6.0 * (hb8(h2, 1) - 0.5), 7.0 + 3.0 * hb8(h2, 2), 6.5 + 2.0 * hb8(h2, 3), 6.0 + 1.8 * hb8(h2, 4),
				  3.0 + 7.0 * hb8(h2, 5), hb8(h2, 6) < 0.85 ? 3 : 1, 1, 0.55, h2);
			}
		}
		return;
	}
	const double q = hb8(hS, 0) < 0.75 ? hb8(hS, 1) : hb8(hG, 1);
	enum { SHOPS, TERRACE, SEMIS, DETACHED, HALL, BLOCKS };
	int pat;
	if (lon) pat = road <= 2 ? (q < 0.70 ? BLOCKS : q < 0.95 ? TERRACE : HALL) : (q < 0.93 ? TERRACE : HALL);
	else if (cls == 2) pat = road <= 2 ? (q < 0.55 ? BLOCKS : q < 0.92 ? TERRACE : HALL) : (q < 0.80 ? TERRACE : q < 0.95 ? SEMIS : HALL);
	else pat = road <= 2 ? (q < 0.55 ? SHOPS : q < 0.80 ? TERRACE : q < 0.92 ? SEMIS : HALL)
	                     : (q < 0.55 ? TERRACE : q < 0.83 ? SEMIS : q < 0.95 ? DETACHED : HALL);
	if (pat == HALL && hb8(hG, 2) >= 0.25) pat = road <= 2 && !lon && cls == 1 ? SHOPS : TERRACE;
	const uint64_t hr = splitmix64(hG ^ 0x7E77ull);
	switch (pat) {
	case SHOPS: {
		const double d = 11.0 + 3.0 * hb8(hr, 1), sb = 0.5;
		for (int o = 0; o < 12; o++) { if (o == 11 && hb8(hr, 2) < 0.5) continue;
			const uint64_t hp = splitmix64(hr ^ (uint64_t)(o + 1)); H((o + 0.5) * 5.5, 5.5, d, 8.5 + 2.5 * hb8(hp, 1), sb, 3, 0, 0.0, hp); }
		break; }
	case TERRACE: {
		const int gap = hb8(hr, 2) < 0.35 ? 5 + (int)(hr % 3) : -1;
		double d, h0, hv, sb; int mk = 3;
		if (lon) { d = 10.0 + 2.0 * hb8(hr, 1); h0 = 10.5; hv = 4.0; sb = 1.5 + 1.5 * hb8(hr, 6); if (hb8(hr, 3) < 0.6) mk = 7; }
		else if (cls == 2) { d = 9.5 + 2.5 * hb8(hr, 1); h0 = 8.5; hv = 2.5; sb = 1.5 + 2.0 * hb8(hr, 6); }
		else { d = 8.5 + 1.5 * hb8(hr, 1); h0 = 7.3; hv = 1.2; sb = 2.0 + 2.5 * hb8(hr, 6); }
		const double h = h0 + hv * hb8(hr, 4);
		for (int o = 0; o < 12; o++) { if (o == gap || (o == 11 && !lon && cls == 1)) continue;
			const uint64_t hp = splitmix64(hr ^ (uint64_t)(o + 1)); H((o + 0.5) * 5.5, 5.5, d, h + 0.4 * (hb8(hp, 5) - 0.5), sb, mk, 0, cls == 1 ? 0.15 : 0.08, hp);
			out.back().hpaint = hr; }
		break; }
	case SEMIS: {
		for (int k = 0; k < 3; k++) {
			const uint64_t hp = splitmix64(hr ^ (uint64_t)(k + 0x31)); if (hb8(hp, 0) >= 0.9) continue;
			const double c = 11.0 + 22.0 * k + 2.0 * (hb8(hp, 1) - 0.5), f = 6.3 + 0.8 * hb8(hp, 2), d = 8.0 + 1.5 * hb8(hp, 3), h = 7.6 + 0.8 * hb8(hp, 4), sb = 5.0 + 3.0 * hb8(hp, 6);
			const int mk = hb8(hp, 7) < 0.5 ? 2 : 3;
			H(c - f * 0.5, f, d, h, sb, mk, 0, 0.35, hp); H(c + f * 0.5, f, d, h, sb, mk, 0, 0.35, hp);
		}
		break; }
	case DETACHED: {
		for (int k = 0; k < 3; k++) {
			const uint64_t hp = splitmix64(hr ^ (uint64_t)(k + 0x41)); if (hb8(hp, 0) >= 0.85) continue;
			H(11.0 + 22.0 * k + 4.0 * (hb8(hp, 1) - 0.5), 8.5 + 2.5 * hb8(hp, 2), 8.0 + 2.0 * hb8(hp, 3), 7.5 + 1.0 * hb8(hp, 4), 6.0 + 4.0 * hb8(hp, 6),
			  hb8(hp, 7) < 0.4 ? 2 : 3, 0, 0.5, hp);
		}
		break; }
	case HALL: {
		SHouse s; s.x = 33.0; s.f = 16.0 + 6.0 * hb8(hr, 1); s.d = 13.0 + 5.0 * hb8(hr, 3); s.H = 10.0 + 3.0 * hb8(hr, 4); s.sb = 4.0; s.turn = 0.0;
		s.mk = lon ? 7 : 1; s.paintKind = lon ? 2 : 0; s.wall = 4; s.roof = 0; s.garden = 0.0; s.hp = hr; s.hpaint = hr; out.push_back(s);
		break; }
	case BLOCKS: {
		for (int k = 0; k < 6; k++) {
			const uint64_t hp = splitmix64(hr ^ (uint64_t)(k + 0x21));
			H((k + 0.5) * 11.0, 11.0, lon ? 14.0 + 4.0 * hb8(hp, 3) : 12.0 + 4.0 * hb8(hp, 3), lon ? 13.0 + 5.0 * hb8(hp, 4) : 10.5 + 4.0 * hb8(hp, 4), 1.0,
			  lon ? (hb8(hp, 5) < 0.75 ? 7 : 3) : (hb8(hp, 5) < 0.6 ? 2 : 3), 0, 0.0, hp);
		}
		break; }
	}
}
struct Clear { double u, v, r; };
void build_street_houses(int xb, int zb, const unsigned char* bcell, float y0, Block& b, StreetCtx& C, const unsigned char* regOK,
                         const std::vector<Clear>& keep, int wantTrees)
{
	const double PL = 5.5, GL = 12 * PL;
	struct TreeC { double x, y, h, w; uint64_t ht; };
	std::vector<TreeC> trees;
	std::vector<SHouse> pat;
	for (int road = 1; road <= 3; road++)
	for (int p = 0; p < (int)C.pc.size(); p++) {
		const SPiece& q = C.pc[p];
		if (q.cls != road || (q.flags & 1)) continue;
		const double hw = street_hw(q.cls);
		const uint64_t hS = splitmix64((uint64_t)q.id ^ 0x5751000000000000ull);
		for (int side = 0; side < 2; side++) {
			const double sg = side ? -1.0 : 1.0;
			const long g0 = (long)floor((q.a.front() - 40.0) / GL), g1 = (long)floor((q.a.back() + 40.0) / GL);
			for (long gI = g0; gI <= g1; gI++) {
				const uint64_t hG = splitmix64(((uint64_t)q.id << 24) ^ ((uint64_t)(gI & 0x3FFFFF) << 1) ^ (uint64_t)side ^ 0x5752000000000000ull);
				int val = 0;
				for (int k = 0; k < 12 && val <= 0; k++) {
					const int o = 6 + ((k & 1) ? -(k + 1) / 2 : k / 2);
					double x, y, tx, ty; if (!C.at(q, (gI * 12 + o + 0.5) * PL, &x, &y, &tx, &ty)) continue;
					val = cell_at(bcell, x - ty * sg * (hw + 8.0), y + tx * sg * (hw + 8.0));
				}
				if (val <= 0 || val > 12) continue;
				const double gu = xb * BLOCK_M + C.pc[p].x[0], gv = zb * BLOCK_M + C.pc[p].y[0];
				const int lon = in_london(gu, gv);
				const int cls = (val == 1) ? 0 : (val == 3 || (val >= 8 && val <= 11)) ? 2 : 1;
				street_patterns(cls, road, lon, hG, hS, pat);
				for (const SHouse& hs : pat) {
					double x, y, tx, ty;
					if (!C.at(q, gI * GL + hs.x, &x, &y, &tx, &ty)) continue;
					const double nx = -ty * sg, ny = tx * sg;
					const double off = hw + hs.sb + (hs.turn != 0.0 ? hs.f : hs.d) * 0.5;
					const double cx = x + nx * off, cy = y + ny * off;
					if (cx < 0 || cy < 0 || cx >= BLOCK_M || cy >= BLOCK_M) continue;
					const int rx = (int)(cx / REG_M), rz = (int)(cy / REG_M);
					if (!regOK[rz * 4 + rx]) continue;
					const int v0 = cell_at(bcell, cx, cy); if (v0 <= 0 || v0 > 12) continue;
					double ax = tx, ay = ty, f = hs.f, d = hs.d;
					if (hs.turn != 0.0) { ax = nx; ay = ny; }
					StreetCtx::Box bx; bx.cx = cx; bx.cy = cy; bx.ax = ax; bx.ay = ay; bx.hf = f * 0.5 - 0.4; bx.hd = d * 0.5 - 0.4;
					int ok = 1;
					for (int c = 0; c < 4 && ok; c++) {
						const double ca = ((c & 1) ? 0.5 : -0.5) * f, cb = ((c & 2) ? 0.5 : -0.5) * d;
						const double px = cx + ax * ca - ay * cb, py = cy + ay * ca + ax * cb;
						if (cell_at(bcell, px, py) == 0 || !C.clear(px, py, 0.8)) ok = 0;
					}
					if (!ok || !C.clear(cx, cy, 1.0)) continue;
					const double u = xb * BLOCK_M + cx, v = zb * BLOCK_M + cy;
					for (const Clear& k : keep) if ((cx - k.u) * (cx - k.u) + (cy - k.v) * (cy - k.v) < k.r * k.r) { ok = 0; break; }
					if (!ok || (!s_excl.empty() && excluded(u, v)) || !C.free(bx)) continue;
					double H = hs.H;
					if (v0 <= 2 && !lon && H > 8.0) H = 8.0;
					int wall = hs.wall, roof = hs.roof;
					if (hs.paintKind == 0) paint(u, v, hs.hpaint, &wall, &roof);
					else if (hs.paintKind == 1) paint_village(u, v, hs.hpaint, &wall, &roof);
					float gy; unsigned char t = 0;
					if (!ground_m(u, v, &gy, &t, 1)) gy = y0;
					Inst in; in.du = (float)cx; in.dv = (float)cy; in.yaw = (float)atan2(ax, ay); in.sxz = (float)d; in.sz = (float)f;
					in.kind = (float)(32 * hs.mk + wall + 6 * roof) + (float)(hb8(splitmix64(hs.hp), 6) * 0.9);
					in.y = (float)(gy - 0.8); in.sy = (float)(H + 0.8);
					b.bld.push_back(in); s_bPlaced++; s_strHouses++;
					C.add(bx);
					if (wantTrees && hs.garden > 0.0) {
						const uint64_t ht = splitmix64(hs.hp ^ 0x6A4E000000000000ull ^ (uint64_t)(gI * 131 + p));
						if (hb8(ht, 0) < hs.garden) {
							const double back = d * 0.5 + 5.0 + 8.0 * hb8(ht, 1), along = (hb8(ht, 2) - 0.5) * f;
							TreeC tc; tc.x = cx + nx * back + ax * along; tc.y = cy + ny * back + ay * along;
							tc.h = 6.0 + 4.0 * hb8(ht, 3); tc.w = 5.0 + 4.0 * hb8(ht, 4); tc.ht = ht; trees.push_back(tc);
						}
					}
				}
			}
			if (wantTrees && road == 3 && hb8(hS, 4) < 0.25 && in_london(xb * BLOCK_M + q.x[0], zb * BLOCK_M + q.y[0])) {
				const double step = 11.0 + 2.0 * hb8(hS, 5);
				for (long k = (long)ceil(q.a.front() / step); k * step <= q.a.back(); k++) {
					const uint64_t ht = splitmix64(hS ^ ((uint64_t)(k & 0xFFFFF) << 4) ^ (uint64_t)side ^ 0x71A8000000000000ull);
					if (hb8(ht, 0) >= 0.85) continue;
					double x, y, tx, ty; if (!C.at(q, k * step + (hb8(ht, 5) - 0.5) * 3.0, &x, &y, &tx, &ty)) continue;
					TreeC tc; tc.x = x - ty * sg * (hw + 0.9); tc.y = y + tx * sg * (hw + 0.9);
					tc.h = 9.0 + 2.5 * hb8(ht, 1); tc.w = 6.0 + 2.0 * hb8(ht, 2); tc.ht = ht | 1ull; trees.push_back(tc);
				}
			}
		}
	}
	for (const TreeC& t : trees) {
		if (t.x < 0 || t.y < 0 || t.x >= BLOCK_M || t.y >= BLOCK_M || cell_at(bcell, t.x, t.y) <= 0) continue;
		const int pave = (int)(t.ht & 1);
		if (!C.clear(t.x, t.y, pave ? 0.3 : 2.0) || C.inside(t.x, t.y)) continue;
		const double u = xb * BLOCK_M + t.x, v = zb * BLOCK_M + t.y;
		if (!s_excl.empty() && excluded(u, v)) continue;
		float gy; unsigned char ty = 0; if (!ground_m(u, v, &gy, &ty, 1)) gy = y0;
		Inst q; q.du = (float)t.x; q.dv = (float)t.y; q.y = gy; q.yaw = (float)(hb8(t.ht, 3) * 6.283185307179586);
		q.sy = (float)t.h; q.sxz = q.sz = (float)t.w; q.kind = (float)(12 + (int)(t.ht >> 61) % 3) + (float)(hb8(t.ht, 4) * 0.9);
		b.inst.push_back(q);
	}
}

void build_buildings(int xb, int zb, const unsigned char* bcell, const unsigned char* frames, float y0, Block& b)
{
	static const double RT[4] = { 6, 9, 12, 15 }, RC[4] = { 12, 15, 20, 25 };
	static int s_gard = -1, s_aven = -1;
	if (s_gard < 0) { const char* e = getenv("BOB_SCENERY_GARDENS"); s_gard = !(e && *e == '0');
	                  e = getenv("BOB_SCENERY_AVENUES"); s_aven = !(e && *e == '0'); }
	const int wantTrees = (s_parts & PART_TREES) ? 1 : 0;
	unsigned char bcl[CELLS * CELLS];
	for (int q = 0; q < CELLS * CELLS; q++) bcl[q] = bcell[q] == 13 ? 0 : bcell[q];
	bcell = bcl;
	StreetCtx C; unsigned char regOK[16]; memset(regOK, 0, sizeof regOK);
	std::vector<Clear> keepC;
	if (load_streets(xb, zb, C.pc) > 0) {
		C.init();
		double rl[16] = { 0 };
		for (const SPiece& q : C.pc) { if (q.flags & 1) continue;
			for (size_t k = 0; k + 1 < q.x.size(); k++) {
				const double mx = 0.5 * (q.x[k] + q.x[k + 1]), my = 0.5 * (q.y[k] + q.y[k + 1]), L = hypot(q.x[k + 1] - q.x[k], q.y[k + 1] - q.y[k]);
				for (int r = 0; r < 16; r++) { const double x0 = (r & 3) * REG_M, y0r = (r >> 2) * REG_M;
					if (mx > x0 - 30.0 && mx < x0 + REG_M + 30.0 && my > y0r - 30.0 && my < y0r + REG_M + 30.0) rl[r] += L; } } }
		for (int r = 0; r < 16; r++) regOK[r] = rl[r] >= 40.0;
	}
	for (int r = 0; r < 16; r++) {
		const int rx = r & 3, rz = r >> 2;
		int any = 0;
		for (int j = CELLS - (rz + 1) * 16; j < CELLS - rz * 16 && !any; j++) for (int i = rx * 16; i < rx * 16 + 16; i++) if (bcell[j * CELLS + i]) { any = 1; break; }
		if (!any) continue;
		const uint64_t rkey = ((uint64_t)(zb * NBLK + xb) << 4) | (uint64_t)r;
		double thd, phase;
		if (frames && frames[2 * r] != 255) { thd = frames[2 * r]; phase = frames[2 * r + 1] / 256.0 * ST_D; }
		else { const uint64_t hr = splitmix64(rkey ^ 0xB10C000000000000ull); thd = (hr & 0xFFFF) / 65536.0 * 180.0; phase = 0.0; }
		const double th = thd * 3.141592653589793 / 180.0;
		const double ea_u = sin(th), ea_v = cos(th), eb_u = cos(th), eb_v = -sin(th);
		const double cu = (rx + 0.5) * REG_M, cv = (rz + 0.5) * REG_M;
		const int lon = in_london(xb * BLOCK_M + cu, zb * BLOCK_M + cv);
		const int L = s_gard;
		auto street_b = [&](int k) { const uint64_t hk = splitmix64(((rkey << 32) | ((uint64_t)(k & 0xFFF) << 20)) ^ 0xB0B8000000000000ull);
		                             return k * ST_D + (hb8(hk, 0) - 0.5) * 8.0 + phase; };
		struct Strip { double XL, xo; uint64_t h; };
		auto strip = [&](int j) { Strip t; t.h = splitmix64(((rkey << 32) | ((uint64_t)(j & 0xFFF) << 20)) ^ 0xB0BA000000000000ull);
		                          t.XL = 84.0 + 56.0 * hb8(t.h, 2); t.xo = hb8(t.h, 1) * t.XL; return t; };
		auto blk_hash = [&](const Strip& t, long c) { return splitmix64(t.h ^ ((uint64_t)(c & 0xFFFFF) * 0x9E3779B97F4A7C15ull)); };
		auto is_square = [&](const Strip& t, long c) { return lon && hb8(blk_hash(t, c), 0) < 0.08; };
		double chU = -1e9, chV = -1e9;
		double gU = -1e9, gV = -1e9, gAu = 1.0, gAv = 0.0, gRa = 0.0, gRb = 0.0;
		if (s_parts & PART_CHURCH) {
			int nv = 0, nt = 0; double svu = 0, svv = 0, stu = 0, stv = 0;
			for (int j = CELLS - (rz + 1) * 16; j < CELLS - rz * 16; j++) for (int i = rx * 16; i < rx * 16 + 16; i++) {
				const int v = bcell[j * CELLS + i]; if (!v) continue;
				const double u0 = (i + 0.5) * CELL_M, v0c = (CELLS - j - 0.5) * CELL_M;
				if (v == 1) { nv++; svu += u0; svv += v0c; } else { nt++; stu += u0; stv += v0c; } }
			const uint64_t hc = splitmix64(rkey ^ 0xC4C4000000000000ull);
			const int vill = nv >= 8, town = !vill && nt >= 40 && hb8(hc, 0) < 0.6;
			if (vill || town) {
				const double mu = vill ? svu / nv : stu / nt, mv = vill ? svv / nv : stv / nt;
				double best = 1e18; int bi = -1, bj = -1;
				const double cy0 = 1.5707963267948966 + (hb8(hc, 1) - 0.5) * 0.35, cfx = sin(cy0), cfz = cos(cy0);
				for (int j = CELLS - (rz + 1) * 16; j < CELLS - rz * 16; j++) for (int i = rx * 16; i < rx * 16 + 16; i++) {
					const int v = bcell[j * CELLS + i]; if (!v || (vill && v != 1)) continue;
					if (regOK[r]) {
						const double tu = (i + 0.5) * CELL_M, tv = (CELLS - j - 0.5) * CELL_M;
						if (!C.clear(tu, tv, 10.0) || !C.clear(tu + cfx * 20.0, tv + cfz * 20.0, 8.0) || !C.clear(tu + cfx * 34.0, tv + cfz * 34.0, 6.0)) continue; }
					const double du = (i + 0.5) * CELL_M - mu, dv = (CELLS - j - 0.5) * CELL_M - mv, d2 = du * du + dv * dv;
					if (d2 < best) { best = d2; bi = i; bj = j; } }
				if (bi >= 0) {
					const int v = bcell[bj * CELLS + bi];
					const double R = bob_sim_towns_flat() ? 0.0 : (v >= 4 && v <= 7) ? RT[v - 4] : (v >= 8 && v <= 11) ? RC[v - 8] : 0.0;
					chU = (bi + 0.5) * CELL_M; chV = (CELLS - bj - 0.5) * CELL_M;
					const double cyaw = 1.5707963267948966 + (hb8(hc, 1) - 0.5) * 0.35;
					const double fx = sin(cyaw), fz = cos(cyaw);
					const int spire = hb8(hc, 2) < 0.55, eng = in_england(xb * BLOCK_M + chU, zb * BLOCK_M + chV);
					const int wall = eng ? (hb8(hc, 3) < 0.6 ? 4 : 5) : 4, roof = 0;
					const double tw = vill ? 6.0 : 7.0, th = spire ? (vill ? 28.0 : 34.0) + 6.0 * hb8(hc, 4) : (vill ? 17.0 : 21.0) + 4.0 * hb8(hc, 4);
					put_bld(b, xb, zb, chU, chV, cyaw, tw, tw, slabs_on() ? th : fmax(th, R + 8.0), spire ? 4 : 6, wall, roof, hb8(hc, 5), y0, slabs_on() ? R : 0.0);
					const double nl = vill ? 22.0 : 30.0, nw = vill ? 9.0 : 12.0;
					put_bld(b, xb, zb, chU + fx * (tw * 0.5 + nl * 0.5), chV + fz * (tw * 0.5 + nl * 0.5), cyaw, nw, nl,
					        slabs_on() ? (vill ? 11.0 : 14.0) : fmax(vill ? 11.0 : 14.0, R + 1.5), 1, wall, roof, hb8(hc, 6), y0, slabs_on() ? R : 0.0);
					chU += fx * nl * 0.45; chV += fz * nl * 0.45;
					if (vill && s_gard) {
						const double sd0 = hb8(hc, 7) < 0.5 ? -1.0 : 1.0, hg = hb8(splitmix64(hc), 0), hg2 = hb8(splitmix64(hc), 1);
						const double ra = 22.0 + 8.0 * hg, rb = 15.0 + 5.0 * hg2;
						for (int tr = 0; tr < 4 && gRa <= 0.0; tr++) {
							const double sd = (tr & 1) ? -sd0 : sd0, off = tr < 2 ? 48.0 : 36.0;
							const double u0 = chU + sd * fz * off, v0 = chV - sd * fx * off;
							int ok = cell_at(bcell, u0, v0) == 1;
							for (int c = 0; c < 4 && ok; c++) {
								const double ca = (c == 0 ? ra : c == 1 ? -ra : 0.0), cb = (c == 2 ? rb : c == 3 ? -rb : 0.0);
								if (cell_at(bcell, u0 + fx * ca + fz * cb, v0 + fz * ca - fx * cb) != 1) ok = 0; }
							if (ok) { gAu = fx; gAv = fz; gRa = ra; gRb = rb; gU = u0; gV = v0; }
						}
					}
				}
			}
		}
		auto place = [&](double pu, double pv, double axis, double yaw, double d, double f, double H, int mesh, int chim, int pub,
		                 int cls, uint64_t hp, uint64_t hpaint, double kH, double kD) -> int {
			if ((int)floor(pu / REG_M) != rx || (int)floor(pv / REG_M) != rz) return 0;
			const int val = cell_at(bcell, pu, pv); if (val <= 0) return 0;
			if ((pu - chU) * (pu - chU) + (pv - chV) * (pv - chV) < 30.0 * 30.0) return 0;
			if (gRa > 0.0) {
				const double ga = (pu - gU) * gAu + (pv - gV) * gAv, gb = (pu - gU) * gAv - (pv - gV) * gAu;
				if ((ga * ga) / ((gRa + 4.0) * (gRa + 4.0)) + (gb * gb) / ((gRb + 4.0) * (gRb + 4.0)) < 1.0) return 0; }
			const double au = sin(axis), av = cos(axis), bu = cos(axis), bv = -sin(axis);
			for (int c = 0; c < 4; c++) {
				const double ca = ((c & 1) ? 0.5 : -0.5) * f, cb = ((c & 2) ? 0.5 : -0.5) * d;
				if (cell_at(bcell, pu + au * ca + bu * cb, pv + av * ca + bv * cb) == 0) return 0;
			}
			const double u = xb * BLOCK_M + pu, v = zb * BLOCK_M + pv;
			if (!s_excl.empty() && excluded(u, v)) return 0;
			double slabBase = 0.0;
			float gy; unsigned char t = 0;
			if (!ground_m(u, v, &gy, &t, 1)) { gy = y0; t = 0; }
			if (val >= 4 && val <= 11 && !bob_sim_towns_flat()) {
				const int at = t & 0x1F;
				double R = val <= 7 ? RT[val - 4] : RC[val - 8];
				if (t && (at == 23 || at == 25 || at == 26)) R = at == 23 ? RT[(t >> 5) & 3] : RC[(t >> 5) & 3];
				if (slabs_on()) slabBase = R;
				else if (R >= 9.0) { mesh = lon ? 7 : 2; chim = 0; H = R + 1.0 + (lon ? 3.0 : 2.0) * hb8(hp, 5); }
				else H = fmax(H, R + 1.5);
				s_bSlab++;
			}
			if (mesh == 1 && cls < 2 && !pub && !(val >= 4 && val <= 11)) { H *= kH; d *= kD; }
			if (val <= 3 && H > 8.0 && val != 3 && !lon) H = 8.0;
			int wall, roof; paint(u, v, hpaint, &wall, &roof);
			if (pub) { wall = 4; roof = 0; }
			Inst q; q.du = (float)pu; q.dv = (float)pv; q.yaw = (float)yaw;
			q.sxz = (float)d; q.sz = (float)f;
			const int mk = mesh == 7 ? 7 : mesh == 2 ? 2 : (chim ? 3 : 1);
			q.kind = (float)(32 * mk + wall + 6 * roof) + (float)(hb8(splitmix64(hp), 6) * 0.9);
			q.y = (float)(gy - 0.8 + slabBase); q.sy = (float)(H + 0.8);
			b.bld.push_back(q); s_bPlaced++;
			return 1;
		};
		auto tree_at = [&](double pu, double pv, double H, double W, uint64_t ht) {
			if ((int)floor(pu / REG_M) != rx || (int)floor(pv / REG_M) != rz) return;
			if (cell_at(bcell, pu, pv) <= 0) return;
			if ((pu - chU) * (pu - chU) + (pv - chV) * (pv - chV) < 30.0 * 30.0) return;
			const double u = xb * BLOCK_M + pu, v = zb * BLOCK_M + pv;
			if (!s_excl.empty() && excluded(u, v)) return;
			float gy; unsigned char t = 0;
			if (!ground_m(u, v, &gy, &t, 1)) gy = y0;
			Inst q; q.du = (float)pu; q.dv = (float)pv; q.y = gy; q.yaw = (float)(hb8(ht, 3) * 6.283185307179586);
			{ const int cvl = cell_at(bcell, pu, pv); if (slabs_on() && cvl >= 4 && cvl <= 11) q.y += (float)(cvl <= 7 ? RT[cvl - 4] : RC[cvl - 8]); }
			q.sy = (float)H; q.sxz = q.sz = (float)W;
			q.kind = (float)(12 + (int)(ht >> 61) % 3) + (float)(hb8(ht, 4) * 0.9);
			b.inst.push_back(q);
		};
		auto london_blocks = [&]() {
			for (int j = -6; j <= 5; j++) {
				const Strip t = strip(j); const double bj = street_b(j), bj1 = street_b(j + 1);
				const double lo = bj + 20.5, hi = bj1 - 20.5;
				for (long c = (long)floor((-262.0 - t.xo) / t.XL); c * t.XL + t.xo < 262.0; c++) {
					const double m0 = c * t.XL + t.xo, m1 = m0 + t.XL;
					const uint64_t hb = blk_hash(t, c);
					auto at_ab = [&](double a, double bb, double* pu, double* pv) { *pu = cu + ea_u * a + eb_u * bb; *pv = cv + ea_v * a + eb_v * bb; };
					double pu, pv;
					at_ab(0.5 * (m0 + m1), 0.5 * (bj + bj1), &pu, &pv);
					if (cell_at(bcell, pu, pv) == 1) continue;
					if (is_square(t, c)) {
						if (!wantTrees) continue;
						const double ia0 = m0 + ST_W + 3.0, ia1 = m1 - ST_W - 3.0, ib0 = bj + ST_W + 3.0, ib1 = bj1 - ST_W - 3.0;
						if (ia1 - ia0 < 10.0 || ib1 - ib0 < 10.0) continue;
						const double sp = 8.0 + 2.0 * hb8(hb, 1);
						const int na = (int)floor((ia1 - ia0) / sp) + 1, nbb = (int)floor((ib1 - ib0) / sp) + 1;
						int q = 0;
						for (int e = 0; e < 2; e++) for (int i = 0; i < na; i++) {
							const uint64_t ht = splitmix64(hb ^ (uint64_t)(++q) ^ 0x5A0E000000000000ull); if (hb8(ht, 0) >= 0.88) continue;
							at_ab(ia0 + i * (ia1 - ia0) / (na - 1), e ? ib1 : ib0, &pu, &pv);
							tree_at(pu, pv, 9.0 + 3.0 * hb8(ht, 1), 7.0 + 3.0 * hb8(ht, 2), ht);
						}
						for (int e = 0; e < 2; e++) for (int i = 1; i < nbb - 1; i++) {
							const uint64_t ht = splitmix64(hb ^ (uint64_t)(++q) ^ 0x5A0E000000000000ull); if (hb8(ht, 0) >= 0.88) continue;
							at_ab(e ? ia1 : ia0, ib0 + i * (ib1 - ib0) / (nbb - 1), &pu, &pv);
							tree_at(pu, pv, 9.0 + 3.0 * hb8(ht, 1), 7.0 + 3.0 * hb8(ht, 2), ht);
						}
						for (int i = 0; i < 3; i++) {
							const uint64_t ht = splitmix64(hb ^ (uint64_t)(++q) ^ 0x5A0E000000000000ull);
							at_ab(ia0 + 10.0 + (ia1 - ia0 - 20.0) * hb8(ht, 5), ib0 + 10.0 + (ib1 - ib0 - 20.0) * hb8(ht, 6), &pu, &pv);
							if (ia1 - ia0 > 24.0 && ib1 - ib0 > 24.0) tree_at(pu, pv, 10.0 + 3.0 * hb8(ht, 1), 9.0 + 3.0 * hb8(ht, 2), ht);
						}
						continue;
					}
					const int nb = hi - lo >= PLOT ? (int)floor((hi - lo) / PLOT) : 0;
					for (int e = 0; e < 2 && nb > 0; e++) {
						const uint64_t he = splitmix64(hb ^ (uint64_t)(e + 1) ^ 0xE4D0000000000000ull);
						const double de = 9.0 + 2.0 * hb8(he, 1), sbe = 1.5 + 1.5 * hb8(he, 2);
						const double ae = e ? m1 - (ST_W + sbe + de * 0.5) : m0 + (ST_W + sbe + de * 0.5);
						const double He = lon ? 10.5 + 4.0 * hb8(he, 4) : 7.0 + 1.5 * hb8(he, 4); const int me = lon && hb8(he, 3) < 0.6 ? 7 : 1;
						const double yaw = th + 1.5707963267948966 + (hb8(he, 5) - 0.5) * 0.04;
						for (int i = 0; i < nb; i++) {
							const double bb = (lo + hi) * 0.5 + (i - (nb - 1) * 0.5) * PLOT;
							const uint64_t hp = splitmix64(he ^ (uint64_t)(i + 7));
							at_ab(ae, bb, &pu, &pv);
							place(pu, pv, th + 1.5707963267948966, yaw, de, PLOT, He + 0.4 * (hb8(hp, 5) - 0.5), me, 1, 0, 1, hp, he, 1.0, 1.0);
						}
					}
					if (!wantTrees || hi - lo < 4.0) continue;
					const double ga0 = m0 + 16.0, ga1 = m1 - 16.0;
					for (int i = 0; ga0 + i * 12.0 <= ga1; i++) {
						const uint64_t ht = splitmix64(hb ^ (uint64_t)(i + 1) ^ 0x6A4D000000000000ull);
						if (hb8(ht, 0) >= 0.45) continue;
						at_ab(ga0 + i * 12.0 + (hb8(ht, 5) - 0.5) * 6.0, (lo + hi) * 0.5 + (hb8(ht, 6) - 0.5) * fmax(0.0, hi - lo - 4.0), &pu, &pv);
						tree_at(pu, pv, 6.5 + 2.0 * hb8(ht, 1), 5.0 + 3.0 * hb8(ht, 2), ht);
					}
				}
			}
		};
		if (chU > -1e8) keepC.push_back(Clear{ chU, chV, 30.0 });
		if (gRa > 0.0) keepC.push_back(Clear{ gU, gV, fmax(gRa, gRb) + 4.0 });
		const unsigned char* bcellAll = bcell; unsigned char bcellFar[CELLS * CELLS];
		const size_t bldStart = b.bld.size();
		if (regOK[r]) {
			memset(bcellFar, 0, sizeof bcellFar);
			for (int j = CELLS - (rz + 1) * 16; j < CELLS - rz * 16; j++) for (int i = rx * 16; i < rx * 16 + 16; i++) {
				const int v = bcellAll[j * CELLS + i];
				if (v >= 2 && v <= 12 && C.clear((i + 0.5) * CELL_M, (CELLS - j - 0.5) * CELL_M, 40.0)) bcellFar[j * CELLS + i] = (unsigned char)v; }
			bcell = bcellFar;
		}
		for (int k = -6; k <= 6; k++) for (int s = 0; s < 2; s++) {
			const uint64_t hk = splitmix64(((rkey << 32) | ((uint64_t)(k & 0xFFF) << 20)) ^ 0xB0B8000000000000ull);
			const double kshift = (hb8(hk, 0) - 0.5) * 8.0, xoff = hb8(hk, 1) * XSTREET;
			const double kH = 0.85 + 0.35 * hb8(hk, 2), kD = 0.85 + 0.30 * hb8(hk, 3);
			const double sgn = s ? 1.0 : -1.0;
			const Strip SR = L ? strip(s ? k : k - 1) : Strip{ 1.0, 0.0, 0 };
			if (lon && L && s_aven && wantTrees && hb8(hk, 4) < 0.35) {
				const double step = 11.0 + 2.0 * hb8(hk, 5), off = hb8(hk, 6) * step, bt = k * ST_D + kshift + phase + sgn * (ST_W + 0.7);
				for (int t = 0; t < 64; t++) {
					const double at = -253.0 + off + t * step; if (at > 253.0) break;
					const double ca = (at - SR.xo) / SR.XL, mm = floor(ca + 0.5) * SR.XL + SR.xo;
					if (fabs(at - mm) < 9.0) continue;
					const uint64_t ht = splitmix64(hk ^ ((uint64_t)(t + 1) << 8) ^ ((uint64_t)s << 40) ^ 0x71A7000000000000ull);
					if (hb8(ht, 0) >= 0.9) continue;
					const double aj = at + (hb8(ht, 5) - 0.5) * 4.0, big = hb8(ht, 6) < 0.125;
					tree_at(cu + ea_u * aj + eb_u * bt, cv + ea_v * aj + eb_v * bt, big ? 11.5 + 1.5 * hb8(ht, 1) : 9.0 + 2.5 * hb8(ht, 1),
					        big ? 8.5 + 1.5 * hb8(ht, 2) : 6.0 + 2.0 * hb8(ht, 2), ht);
				}
			}
			for (int n = -46; n <= 45; n++) {
				const double a0 = (n + 0.5) * PLOT;
				const double bn = k * ST_D + kshift + phase + sgn * (ST_W + 7.0);
				const int v0 = cell_at(bcell, cu + ea_u * a0 + eb_u * bn, cv + ea_v * a0 + eb_v * bn);
				if (v0 <= 0 || v0 > 12) continue;
				const int raised = v0 >= 4 && v0 <= 11;
				const int cls = (v0 == 1) ? 0 : (v0 == 3 || (v0 >= 8 && v0 <= 11)) ? 2 : 1;
				const uint64_t pk = (rkey << 32) | ((uint64_t)(k & 0xFFF) << 20) | ((uint64_t)s << 19);
				double a, f, d, H, sb, jit = 0.0; int mesh = 1, chim = 0, pub = 0; uint64_t hp, hpaint;
				if (cls == 0) {
					if (fmod_l(n, 3) != 0) continue;
					hp = splitmix64((pk | (uint64_t)(n & 0x7FFFF)) ^ 0xB0B5000000000000ull); hpaint = hp;
					if (hb8(hp, 0) >= 0.62) continue;
					a = (n + 1.5) * PLOT; f = 7.0 + 2.5 * hb8(hp, 1); d = 7.5 + 2.0 * hb8(hp, 4); H = 6.5 + 2.0 * hb8(hp, 5); sb = 5.0 + 4.0 * hb8(hp, 6);
					chim = hb8(hp, 7) < 0.85; jit = (hb8(hp, 3) - 0.5) * 0.14;
				} else if (cls == 1) {
					const long b10 = fdiv(n, 10); const int o = (int)fmod_l(n, 10);
					const uint64_t hB = splitmix64((pk | (uint64_t)(b10 & 0x7FFFF)) ^ 0xB0B7000000000000ull);
					const int g1 = 2 + (int)(hB % 6);
					if (!L && (o == g1 || o == 9)) continue;
					const int part = o > g1, r0 = part ? g1 + 1 : 0, r1 = part ? 8 : g1 - 1;
					const long run = b10 * 2 + part;
					const uint64_t hr = splitmix64((pk | (uint64_t)(run & 0x7FFFF)) ^ 0xB0B6000000000000ull);
					if (!L && hb8(hr, 0) >= (v0 == 12 ? 0.78 : 0.93)) continue;
					hp = splitmix64((pk | (uint64_t)(n & 0x7FFFF)) ^ 0xB0B5000000000000ull); hpaint = hr;
					if (r1 - r0 >= 2 && hb8(hB, part ? 7 : 3) < 0.12) {
						if (o != r0) continue;
						a = (b10 * 10 + (r0 + r1 + 1) * 0.5) * PLOT; f = (r1 - r0 + 1) * PLOT - 1.0; d = 13.0 + 5.0 * hb8(hB, 4);
						H = 10.0 + 4.0 * hb8(hB, 5); sb = 4.0; chim = 0; hpaint = hB;
						if (lon) { mesh = 7; d += 5.0; H += 6.0; pub = 1; }
					} else {
						a = a0; f = PLOT; d = 8.5 + 1.5 * hb8(hr, 1); H = 7.5 + 1.5 * hb8(hr, 4) + 0.5 * (hb8(hp, 5) - 0.5); sb = 2.0 + 2.5 * hb8(hr, 6);
						chim = 1;
						if (lon) { d = 10.0 + 2.0 * hb8(hr, 1); H = 10.5 + 4.0 * hb8(hr, 4) + 0.4 * (hb8(hp, 5) - 0.5); if (hb8(hr, 2) < 0.6) mesh = 7; }
					}
					jit = (hb8(hr, 7) - 0.5) * 0.06;
					if (raised) d += 2.0;
				} else {
					if (fmod_l(n, 2) != 0 || (!L && fmod_l(n, 16) == 14)) continue;
					hp = splitmix64((pk | (uint64_t)(n & 0x7FFFF)) ^ 0xB0B5000000000000ull); hpaint = hp;
					if (hb8(hp, 0) >= 0.96) continue;
					a = (n + 1) * PLOT; f = 2 * PLOT - 0.3; d = 15.0 + 4.0 * hb8(hp, 4); H = 11.0 + 5.0 * hb8(hp, 5); sb = 2.0;
					mesh = hb8(hp, 1) < 0.55 ? 1 : 2; chim = mesh == 1; jit = (hb8(hp, 3) - 0.5) * 0.04;
					if (lon) { mesh = hb8(hp, 1) < 0.7 ? 7 : 1; chim = 1; H = 13.0 + 6.0 * hb8(hp, 5); if (L) d = 12.0 + 3.0 * hb8(hp, 4); }
					if (raised) d += 2.0;
				}
				if (L && cls > 0) {
					const double ca = (a - SR.xo) / SR.XL, m = floor(ca + 0.5) * SR.XL + SR.xo;
					if (fabs(a - m) < ST_W + 1.0 + f * 0.5 || is_square(SR, (long)floor(ca))) continue;
				} else if (cls > 0) { const double m = floor((a - xoff) / XSTREET + 0.5) * XSTREET + xoff; if (fabs(a - m) < 6.0) continue; }
				const double bc = k * ST_D + kshift + phase + sgn * (ST_W + sb + d * 0.5);
				place(cu + ea_u * a + eb_u * bc, cv + ea_v * a + eb_v * bc, th, th + jit, d, f, H, mesh, chim, pub, cls, hp, hpaint, kH, kD);
			}
		}
		if (L) london_blocks();
		bcell = bcellAll;
		if (regOK[r]) for (size_t q = bldStart; q < b.bld.size(); q++) {
			const Inst& in = b.bld[q]; StreetCtx::Box bx; bx.cx = in.du; bx.cy = in.dv; bx.ax = sin(in.yaw); bx.ay = cos(in.yaw);
			bx.hf = in.sz * 0.5; bx.hd = in.sxz * 0.5; C.add(bx); }
		if (gRa > 0.0 && wantTrees) {
			const double per = 6.283185307179586 * sqrt((gRa * gRa + gRb * gRb) * 0.5);
			const int nt = (int)(per / 11.0);
			const uint64_t hg = splitmix64(rkey ^ 0x64EE000000000000ull);
			for (int t = 0; t < nt; t++) {
				const uint64_t ht = splitmix64(hg ^ (uint64_t)(t + 1)); if (hb8(ht, 0) >= 0.7) continue;
				const double ang = 6.283185307179586 * (t + 0.3 * hb8(ht, 5)) / nt, ca = cos(ang) * (gRa - 2.0), cb = sin(ang) * (gRb - 2.0);
				tree_at(gU + gAu * ca + gAv * cb, gV + gAv * ca - gAu * cb, 7.0 + 1.0 * hb8(ht, 1), 7.0 + 4.0 * hb8(ht, 2), ht);
			}
			const uint64_t ht = splitmix64(hg ^ 0x99ull);
			tree_at(gU + gAu * (hb8(ht, 5) - 0.5) * gRa, gV + gAv * (hb8(ht, 5) - 0.5) * gRa, 8.0, 12.0 + 3.0 * hb8(ht, 2), ht);
		}
	}
	if (!C.pc.empty()) build_street_houses(xb, zb, bcell, y0, b, C, regOK, keepC, wantTrees);
}

int shore_on(void) { static int on = -1; if (on < 0) { const char* e = getenv("BOB_SCENERY_SHORE"); on = !(e && *e == '0'); } return on && s_shoreBand; }
long s_shoreDropT = 0, s_shoreDropB = 0;
std::unordered_map<int, std::vector<unsigned char>> s_bandCache;
const std::vector<unsigned char>& band_block(int xb, int zb)
{
	static const std::vector<unsigned char> none;
	if (xb < 0 || zb < 0 || xb >= NBLK || zb >= NBLK || s_index2.empty()) return none;
	const int key = zb * NBLK + xb;
	auto it = s_bandCache.find(key);
	if (it != s_bandCache.end()) return it->second;
	if (s_bandCache.size() > 4096) s_bandCache.clear();
	std::vector<unsigned char>& v = s_bandCache[key];
	const size_t e = (size_t)key * 2; const uint32_t len2 = s_index2[e + 1];
	const int fr = len2 && s_bFrames && len2 > 32;
	unsigned char bc[CELLS * CELLS];
	if (len2 && decode_cells(s_index2[e] + (fr ? 32 : 0), len2 - (fr ? 32 : 0), 4, bc)) {
		int any = 0; for (int q = 0; q < CELLS * CELLS; q++) any |= bc[q] == 14;
		if (any) { v.resize(CELLS * CELLS); for (int q = 0; q < CELLS * CELLS; q++) v[q] = bc[q] == 14; } }
	return v;
}
int band_at(double u, double v)
{
	const int xb = (int)floor(u / BLOCK_M), zb = (int)floor(v / BLOCK_M);
	const std::vector<unsigned char>& b = band_block(xb, zb);
	if (b.empty()) return 0;
	int i = (int)((u - xb * BLOCK_M) / CELL_M), jn = (int)((v - zb * BLOCK_M) / CELL_M);
	if (i < 0) i = 0; else if (i >= CELLS) i = CELLS - 1;
	if (jn < 0) jn = 0; else if (jn >= CELLS) jn = CELLS - 1;
	return b[(CELLS - 1 - jn) * CELLS + i];
}
int inst_in_band(int xb, int zb, const Inst& q, int bld)
{
	const double cu = xb * BLOCK_M + q.du, cv = zb * BLOCK_M + q.dv;
	if (band_at(cu, cv)) return 1;
	if (bld) {
		const double au = sin(q.yaw), av = cos(q.yaw), bu = av, bv = -au, ha = 0.5 * q.sz, hb = 0.5 * q.sxz;
		for (int c = 0; c < 4; c++) { const double sa = (c & 1) ? ha : -ha, sb = (c & 2) ? hb : -hb;
			if (band_at(cu + au * sa + bu * sb, cv + av * sa + bv * sb)) return 1; }
	} else {
		const double r = 0.5 * q.sxz;
		if (band_at(cu + r, cv) || band_at(cu - r, cv) || band_at(cu, cv + r) || band_at(cu, cv - r)) return 1;
	}
	return 0;
}
int cliffedge_on(void) { static int on = -1; if (on < 0) { const char* e = getenv("BOB_SCENERY_CLIFFEDGE"); on = !(e && *e == '0'); } return on && bob_cliffs_on(); }
long s_cliffDropT = 0, s_cliffDropB = 0;
int inst_at_cliff(int xb, int zb, const Inst& q, int bld)
{
	const double cu = xb * BLOCK_M + q.du, cv = zb * BLOCK_M + q.dv;
	auto at = [](double u, double v) { return bob_cliffs_face_near((long)floor(u * 100.0), (long)floor(v * 100.0), 400) != 0; };
	if (at(cu, cv)) return 1;
	if (bld) {
		const double au = sin(q.yaw), av = cos(q.yaw), bu = av, bv = -au, ha = 0.5 * q.sz, hb = 0.5 * q.sxz;
		for (int c = 0; c < 4; c++) { const double sa = (c & 1) ? ha : -ha, sb = (c & 2) ? hb : -hb;
			if (at(cu + au * sa + bu * sb, cv + av * sa + bv * sb)) return 1; }
	} else {
		const double r = 0.5 * q.sxz;
		if (at(cu + r, cv) || at(cu - r, cv) || at(cu, cv + r) || at(cu, cv - r)) return 1;
	}
	return 0;
}
double hedge_share(void) { static double s = -1.0; if (s < 0.0) { const char* e = getenv("BOB_SCENERY_HEDGESHARE"); s = (e && *e) ? atof(e) : 0.25; if (s < 0.0) s = 0.0; } return s; }
int hedge_boundary_trees(uint64_t f0, uint64_t f1, double share)
{
	const uint64_t lo = f0 < f1 ? f0 : f1, hi = f0 < f1 ? f1 : f0;
	const uint64_t h = splitmix64(splitmix64(lo ^ 0x4ED9E00000000000ull) ^ hi);
	return (double)(h >> 11) * (1.0 / 9007199254740992.0) < share;
}
int hedge_boundary_trees(uint64_t f0, uint64_t f1) { return hedge_boundary_trees(f0, f1, hedge_share()); }
void (*g_hedgeStat)(uint64_t f0, uint64_t f1, int trees) = 0;

int build_block(int xb, int zb, Block& b)
{
	const size_t e = ((size_t)zb * NBLK + xb) * 2;
	const uint32_t len = (s_parts & PART_TREES) ? s_index[e + 1] : 0;
	const uint32_t len2 = ((s_parts & PART_BUILD) && !s_index2.empty()) ? s_index2[e + 1] : 0;
	if (!len && !len2) { b.state = -1; return 1; }
	unsigned char cell[CELLS * CELLS], bcell[CELLS * CELLS];
	unsigned char frames[32]; const int fr = len2 && s_bFrames && len2 > 32;
	if (fr && pread(s_fd, frames, 32, s_index2[e]) != 32) { b.state = -1; return 1; }
	if (!decode_cells(s_index[e], len, 6, cell, s_treeZ) || !decode_cells(len2 ? s_index2[e] + (fr ? 32 : 0) : 0, len2 ? len2 - (fr ? 32 : 0) : 0, 4, bcell)) { b.state = -1; return 1; }
	if (s_shoreBand) for (int q = 0; q < CELLS * CELLS; q++) if (bcell[q] == 14) bcell[q] = 0;
	s_coarseHit = 0;
	float y0; if (!ground_m(xb * BLOCK_M + BLOCK_M * 0.5, zb * BLOCK_M + BLOCK_M * 0.5, &y0, 0, 1)) return 0;
	b.inst.clear(); b.bld.clear();
	build_buildings(xb, zb, bcell, fr ? frames : NULL, y0, b);
	if (slabs_on() && len2) {
		static const double RTs[4] = { 6, 9, 12, 15 }, RCs[4] = { 12, 15, 20, 25 };
		for (int j = 0; j < CELLS; j++) for (int i = 0; i < CELLS; ) {
			const int v = bcell[j * CELLS + i]; if (v < 4 || v > 11) { i++; continue; }
			int i1 = i; while (i1 + 1 < CELLS && bcell[j * CELLS + i1 + 1] == v) i1++;
			const double R = v <= 7 ? RTs[v - 4] : RCs[v - 8];
			float gmin = 1e9f, gmax = -1e9f;
			for (int k = i; k <= i1; k++) {
				float gy; unsigned char t = 0;
				if (!ground_m(xb * BLOCK_M + (k + 0.5) * CELL_M, zb * BLOCK_M + (CELLS - j - 0.5) * CELL_M, &gy, &t, 1)) gy = y0;
				gmin = fminf(gmin, gy); gmax = fmaxf(gmax, gy);
			}
			const double pu = (i + i1 + 1) * 0.5 * CELL_M, pv = (CELLS - j - 0.5) * CELL_M;
			Inst q; q.du = (float)pu; q.dv = (float)pv; q.yaw = 0.f; q.sxz = (float)((i1 - i + 1) * CELL_M + 0.06); q.sz = (float)(CELL_M + 0.06);
			q.y = gmin - 1.5f; q.sy = (float)(gmax - gmin + R + 1.5); q.kind = (float)(32 * 8);
			b.bld.push_back(q);
			i = i1 + 1;
		}
	}
	static int s_line = -1;
	if (s_line < 0) { const char* e = getenv("BOB_SCENERY_AVENUES"); s_line = !(e && *e == '0'); }
	for (int j = 0; j < CELLS; j++) for (int i = 0; i < CELLS; i++) {
		const int val = cell[j * CELLS + i]; if (val < 1 || val > 3) continue;
		const uint64_t key = ((uint64_t)(zb * NBLK + xb) << 12) | (uint64_t)(j * CELLS + i);
		const uint64_t h = splitmix64(key ^ 0x7EE5194000000000ull);
		double du = (i + 0.5) * CELL_M + (((h & 0xFFFF) / 65536.0) - 0.5) * 0.5 * CELL_M;
		double dvn = (CELLS - j - 0.5) * CELL_M + ((((h >> 16) & 0xFFFF) / 65536.0) - 0.5) * 0.5 * CELL_M;
		const int line = val == 3 && s_line;
		uint64_t f0 = 0, f1 = 0;
		double lu = 0.0, lv = 1.0;
		if (line) {
			double C = 0.0, S = 0.0; int nn = 0;
			for (int dj = -1; dj <= 1; dj++) for (int di = -1; di <= 1; di++) {
				if ((!di && !dj) || i + di < 0 || j + dj < 0 || i + di >= CELLS || j + dj >= CELLS || cell[(j + dj) * CELLS + i + di] != 3) continue;
				const double a2 = 2.0 * atan2((double)di, (double)-dj); C += cos(a2); S += sin(a2); nn++; }
			const double la = (nn && C * C + S * S > 1e-6) ? 0.5 * atan2(S, C) : (((h >> 32) & 0xFFFF) / 65536.0) * 3.141592653589793;
			lu = sin(la); lv = cos(la);
			const double al = ((h & 0xFFFF) / 65536.0 - 0.5) * 10.0, ac = (((h >> 16) & 0xFFFF) / 65536.0 - 0.5) * 2.4;
			du = (i + 0.5) * CELL_M + lu * al + lv * ac; dvn = (CELLS - j - 0.5) * CELL_M + lv * al - lu * ac;
			static int s_snap = -1; if (s_snap < 0) { const char* e = getenv("BOB_SCENERY_HEDGESNAP"); s_snap = !(e && *e == '0'); }
			const double U0 = xb * BLOCK_M, V0 = zb * BLOCK_M, cxm = (i + 0.5) * CELL_M, cym = (CELLS - j - 0.5) * CELL_M;
			f0 = s_snap ? bob_pg_field_at(U0 + cxm, V0 + cym) : 0;
			if (f0) {
				static const double D[4][2] = { { 1, 0 }, { 0, -1 }, { -1, 0 }, { 0, 1 } };
				for (int k = 0; k < 4; k++) {
					{ const uint64_t fk = bob_pg_field_at(U0 + cxm + D[k][0] * CELL_M, V0 + cym + D[k][1] * CELL_M);
					  if (fk == f0) continue;
					  if (!f1) f1 = fk; }
					const double ox = -D[k][1], oy = D[k][0];
					double P[2][2]; int okp = 1;
					for (int e2 = 0; e2 < 2 && okp; e2++) {
						const double sx0 = cxm + ox * (e2 ? 6.0 : -6.0), sy0 = cym + oy * (e2 ? 6.0 : -6.0);
						double t0 = 0.0, t1 = CELL_M; const uint64_t fa = bob_pg_field_at(U0 + sx0, V0 + sy0);
						if (bob_pg_field_at(U0 + sx0 + D[k][0] * t1, V0 + sy0 + D[k][1] * t1) == fa) { okp = 0; break; }
						for (int it = 0; it < 7; it++) { const double tm = 0.5 * (t0 + t1);
							if (bob_pg_field_at(U0 + sx0 + D[k][0] * tm, V0 + sy0 + D[k][1] * tm) == fa) t0 = tm; else t1 = tm; }
						P[e2][0] = sx0 + D[k][0] * 0.5 * (t0 + t1); P[e2][1] = sy0 + D[k][1] * 0.5 * (t0 + t1);
					}
					if (!okp) continue;
					double dx = P[1][0] - P[0][0], dy = P[1][1] - P[0][1]; const double dl = hypot(dx, dy);
					if (dl < 1e-3) continue;
					lu = dx / dl; lv = dy / dl;
					const double mx = 0.5 * (P[0][0] + P[1][0]), my = 0.5 * (P[0][1] + P[1][1]), ac2 = ac / 3.0;
					du = mx + lu * al + lv * ac2; dvn = my + lv * al - lu * ac2;
					break;
				}
			}
		}
		const double yaw = (((h >> 32) & 0xFFFF) / 65536.0) * 6.283185307179586;
		const int variant = (int)(((h >> 48) & 0xFF) % 3);
		const double r = ((h >> 56) & 0xFF) / 255.0;
		if (val == 3 && f0) {
			int fur = 0;
			const double rsh = bob_pg_hedge_trees_at(xb * BLOCK_M + (i + 0.5) * CELL_M, zb * BLOCK_M + (CELLS - j - 0.5) * CELL_M, &fur);
			if (fur && !f1) continue;
			static int s_envShare = -1; if (s_envShare < 0) { const char* e = getenv("BOB_SCENERY_HEDGESHARE"); s_envShare = (e && *e) ? 1 : 0; }
			const int tr = hedge_boundary_trees(f0, f1, (rsh >= 0.0 && !s_envShare) ? rsh : hedge_share());
			if (g_hedgeStat) g_hedgeStat(f0, f1, tr);
			if (!tr) continue; }
		if (val == 3 && (splitmix64(h) & 0xFF) >= 218) continue;
		Inst q; q.du = (float)du; q.dv = (float)dvn; q.yaw = (float)yaw;
		if (line) { q.sy = (float)(6.5 + 1.5 * r); q.sxz = (float)(7.0 + 3.5 * r); }
		else if (val == 3) { q.sy = (float)(8.0 * (0.72 + 0.28 * r)); q.sxz = (float)(CELL_M * (0.45 + 0.15 * r)); }
		else if (val == 1) { q.sy = (float)(15.0 * (0.93 + 0.14 * r)); q.sxz = (float)(CELL_M * (1.0 + 0.15 * r)); }
		else          { q.sy = (float)(8.0 * (0.72 + 0.28 * r)); q.sxz = (float)(CELL_M * (0.9 + 0.2 * r)); }
		q.sz = q.sxz;
		q.kind = (float)(val == 3 ? 12 + variant : (val == 1 ? 0 : 1) * 4 + variant) + (float)(r * 0.9);
		if (s_parts & PART_SPECIES) {
			const uint64_t hs = splitmix64(h ^ 0x5BEC000000000000ull); const double sp = ((hs >> 8) & 0xFF) / 255.0;
			if (val == 3) {
				if (sp < 0.12) { q.kind = (float)(20 + variant) + (float)(r * 0.9); q.sxz = q.sz = (float)(3.0 + 1.5 * r); q.sy = (float)(7.0 + 1.0 * r); }
				else if (sp < 0.20) { q.kind = (float)(16 + variant) + (float)(r * 0.9); q.sxz = q.sz = (float)(5.0 + 2.0 * r); }
				else if (sp < 0.30) { q.sxz = q.sz = (float)(13.0 + 3.0 * r); q.sy = 8.0f; }
			} else if (val == 2 && sp < 0.25) q.kind = (float)(24 + variant) + (float)(r * 0.9);
		}
		float gy; unsigned char t;
		if (!ground_m(xb * BLOCK_M + du, zb * BLOCK_M + dvn, &gy, &t, 1)) gy = y0;
		q.y = gy;
		b.inst.push_back(q);
		if (val == 3) {
			const uint64_t h3 = splitmix64(h ^ 0x4EDCE00000000000ull);
			if ((h3 & 0xFF) < (line ? 77 : 128)) {
				const double ang = line ? atan2(lu, lv) + (((h3 >> 8) & 1) ? 3.141592653589793 : 0.0) : ((h3 >> 8) & 0xFFFF) / 65536.0 * 6.283185307179586;
				const double dd = line ? 9.0 + 3.0 * (((h3 >> 24) & 0xFF) / 255.0) : 5.0 + 5.0 * (((h3 >> 24) & 0xFF) / 255.0);
				const double r2 = ((h3 >> 32) & 0xFF) / 255.0;
				Inst q2 = q; q2.du = (float)(du + sin(ang) * dd); q2.dv = (float)(dvn + cos(ang) * dd);
				q2.sy = (float)(8.0 * (0.62 + 0.30 * r2)); q2.sxz = q2.sz = (float)(line ? 6.0 + 3.0 * r2 : CELL_M * (0.36 + 0.16 * r2));
				q2.kind = (float)(12 + variant) + (float)(r2 * 0.9);
				float gy2; unsigned char t2;
				if (!ground_m(xb * BLOCK_M + q2.du, zb * BLOCK_M + q2.dv, &gy2, &t2, 1)) gy2 = gy;
				q2.y = gy2; b.inst.push_back(q2);
			}
		}
	}
	if ((s_parts & PART_TREES) && len2) {
		static int s_oldOrch = -1; if (s_oldOrch < 0) { const char* e = getenv("BOB_SCENERY_ORCHARD_OLD"); s_oldOrch = (e && *e == '1'); }
		const double OS = s_oldOrch ? 12.0 : 7.5;
		for (int j = 0; j < CELLS; j++) for (int i = 0; i < CELLS; i++) {
			if (bcell[j * CELLS + i] != 13) continue;
			const int rx = i / 16, rz = (CELLS - 1 - j) / 16;
			const uint64_t ho = splitmix64((((uint64_t)(zb * NBLK + xb) << 4) | (uint64_t)(rz * 4 + rx)) ^ 0x0C4A000000000000ull);
			const double oa = hb8(ho, 0) * 3.141592653589793, au = sin(oa), av = cos(oa), bu = cos(oa), bv = -sin(oa);
			const double ou = rx * REG_M, ov = rz * REG_M;
			const double c0u = i * CELL_M, c0v = (CELLS - 1 - j) * CELL_M;
			double amin = 1e9, amax = -1e9, bmin = 1e9, bmax = -1e9;
			for (int c = 0; c < 4; c++) {
				const double pu = c0u + ((c & 1) ? CELL_M : 0.0) - ou, pv = c0v + ((c & 2) ? CELL_M : 0.0) - ov;
				const double a = pu * au + pv * av, bb = pu * bu + pv * bv;
				amin = fmin(amin, a); amax = fmax(amax, a); bmin = fmin(bmin, bb); bmax = fmax(bmax, bb); }
			for (long ka = (long)ceil(amin / OS); ka * OS <= amax; ka++) for (long kb = (long)ceil(bmin / OS); kb * OS <= bmax; kb++) {
				double pu = ou + au * ka * OS + bu * kb * OS, pv = ov + av * ka * OS + bv * kb * OS;
				if (pu < c0u || pu >= c0u + CELL_M || pv < c0v || pv >= c0v + CELL_M) continue;
				const uint64_t ht = splitmix64(ho ^ ((uint64_t)(ka & 0xFFFFF) << 20) ^ (uint64_t)(kb & 0xFFFFF) ^ 0x0C4B000000000000ull);
				if (hb8(ht, 0) >= (s_oldOrch ? 0.92 : 0.94)) continue;
				if (!s_oldOrch) { const double ja = (hb8(ht, 5) - 0.5) * 3.6, jb = (hb8(ht, 6) - 0.5) * 3.6; pu += au * ja + bu * jb; pv += av * ja + bv * jb; }
				Inst q; q.du = (float)pu; q.dv = (float)pv; q.yaw = (float)(hb8(ht, 1) * 6.283185307179586);
				q.sy = (float)(4.0 + 1.5 * hb8(ht, 2)); q.sxz = q.sz = (float)(s_oldOrch ? 4.5 + 1.5 * hb8(ht, 3) : 7.0 + 2.0 * hb8(ht, 3));
				q.kind = (float)(12 + (int)(ht >> 62) % 3) + (float)(hb8(ht, 4) * 0.9);
				float gy; unsigned char t;
				if (!ground_m(xb * BLOCK_M + pu, zb * BLOCK_M + pv, &gy, &t, 1)) gy = y0;
				q.y = gy; b.inst.push_back(q);
			}
		}
	}
	if ((s_parts & PART_FARM) && len) {
		double fu[8], fv[8]; int nf = 0;
		for (int j = 0; j < CELLS && nf < 8; j++) for (int i = 0; i < CELLS && nf < 8; i++) {
			if (cell[j * CELLS + i] != 3) continue;
			const uint64_t key = ((uint64_t)(zb * NBLK + xb) << 12) | (uint64_t)(j * CELLS + i);
			const uint64_t hf = splitmix64(key ^ 0xFA4E000000000000ull);
			if ((hf & 0xFFFF) >= 260) continue;
			int clear = 1;
			for (int dj = -5; dj <= 5 && clear; dj++) for (int di = -5; di <= 5; di++) {
				const int jj = j + dj, ii = i + di; if (jj < 0 || ii < 0 || jj >= CELLS || ii >= CELLS) continue;
				if (bcell[jj * CELLS + ii] || (abs(dj) <= 1 && abs(di) <= 1 && (cell[jj * CELLS + ii] == 1 || cell[jj * CELLS + ii] == 2))) { clear = 0; break; } }
			if (!clear) continue;
			const double cu0 = (i + 0.5) * CELL_M, cv0 = (CELLS - j - 0.5) * CELL_M;
			int nearOther = 0; for (int k = 0; k < nf; k++) if ((fu[k] - cu0) * (fu[k] - cu0) + (fv[k] - cv0) * (fv[k] - cv0) < 300.0 * 300.0) nearOther = 1;
			if (nearOther) continue;
			fu[nf] = cu0; fv[nf] = cv0; nf++;
			const double fy = hb8(hf, 2) * 3.141592653589793, ax = sin(fy), az = cos(fy), bx = cos(fy), bz = -sin(fy);
			auto at = [&](double la, double lb, double* pu, double* pv) { *pu = cu0 + ax * la + bx * lb; *pv = cv0 + az * la + bz * lb; };
			const double U = xb * BLOCK_M + cu0, V = zb * BLOCK_M + cv0;
			const int eng = in_england(U, V), hw = eng ? (hb8(hf, 3) < 0.7 ? 0 : 2) : 3, hr = eng ? (hb8(hf, 4) < 0.6 ? 1 : 0) : 3;
			double pu, pv;
			at(-12, 0, &pu, &pv); put_bld(b, xb, zb, pu, pv, fy, 8.0, 10.0, 7.5, 3, hw, hr, hb8(hf, 5), y0);
			at(9, 7, &pu, &pv);   put_bld(b, xb, zb, pu, pv, fy, 10.0, 22.0, 8.0, 1, 5, hb8(hf, 6) < 0.5 ? 2 : 0, hb8(hf, 7), y0);
			at(8, -9, &pu, &pv);  put_bld(b, xb, zb, pu, pv, fy + 1.5707963267948966, 6.0, 12.0, 4.5, 1, 5, 2, 0.3, y0);
			if (in_kent(U, V) && hb8(splitmix64(hf), 0) < 0.5) {
				at(-3, 14, &pu, &pv); put_bld(b, xb, zb, pu, pv, fy, 6.5, 6.5, 11.0, 5, 0, 1, 0.5, y0);
				if (hb8(splitmix64(hf), 1) < 0.5) { at(4.5, 14, &pu, &pv); put_bld(b, xb, zb, pu, pv, fy, 6.5, 6.5, 11.0, 5, 0, 1, 0.6, y0); }
			}
		}
	}
	if (shore_on()) {
		const size_t nt = b.inst.size(), nb = b.bld.size();
		b.inst.erase(std::remove_if(b.inst.begin(), b.inst.end(), [&](const Inst& q) { return q.kind >= 4.0f && inst_in_band(xb, zb, q, 0) != 0; }), b.inst.end());
		b.bld.erase(std::remove_if(b.bld.begin(), b.bld.end(), [&](const Inst& q) { return inst_in_band(xb, zb, q, 1) != 0; }), b.bld.end());
		s_shoreDropT += (long)(nt - b.inst.size()); s_shoreDropB += (long)(nb - b.bld.size());
	}
	if (cliffedge_on() && bob_cliffs_block_has(xb, zb) + bob_cliffs_block_has(xb + 1, zb) + bob_cliffs_block_has(xb - 1, zb) + bob_cliffs_block_has(xb, zb + 1) + bob_cliffs_block_has(xb, zb - 1)) {
		const size_t nt = b.inst.size(), nb = b.bld.size();
		b.inst.erase(std::remove_if(b.inst.begin(), b.inst.end(), [&](const Inst& q) { return inst_at_cliff(xb, zb, q, 0) != 0; }), b.inst.end());
		b.bld.erase(std::remove_if(b.bld.begin(), b.bld.end(), [&](const Inst& q) { return inst_at_cliff(xb, zb, q, 1) != 0; }), b.bld.end());
		s_cliffDropT += (long)(nt - b.inst.size()); s_cliffDropB += (long)(nb - b.bld.size());
	}
	b.coarse = s_coarseHit;
	{ auto grp = [](const Inst& q) { const int mk = ((int)q.kind) >> 5; return mk == 3 ? 0 : mk == 1 ? 1 : mk == 2 ? 2 : mk == 4 ? 3 : mk == 5 ? 4 : mk == 6 ? 5 : mk == 8 ? 7 : 6; };
	  std::stable_sort(b.bld.begin(), b.bld.end(), [&](const Inst& x, const Inst& y) {
		const int gx = grp(x), gy = grp(y); if (gx != gy) return gx < gy;
		return (x.kind - floorf(x.kind)) < (y.kind - floorf(y.kind)); });
	  for (int gI = 0; gI < 8; gI++) b.grp[gI] = 0;
	  for (const Inst& q : b.bld) b.grp[grp(q)]++; b.vboN = -1;
	  size_t i0 = 0;
	  for (int gI = 0; gI < 8; gI++) { const int n = b.grp[gI];
		for (int i = 0; i < n; i++) { Inst& q = b.bld[i0 + i]; q.kind = floorf(q.kind) + 0.9f * ((float)i + 0.5f) / (float)n; }
		i0 += (size_t)n; } }
	b.state = (b.inst.empty() && b.bld.empty()) ? -1 : 1;
	return 1;
}

int build_deck(const ObjRec& o, Deck& d)
{
	const double th = o.heading * 3.141592653589793 / 180.0, fx = sin(th), fz = cos(th);
	const double hl = o.length * 0.5;
	float y1, y2, yc;
	s_coarseHit = 0;
	if (!ground_m(o.u + fx * hl, o.v + fz * hl, &y1, 0, 1) || !ground_m(o.u - fx * hl, o.v - fz * hl, &y2, 0, 1) ||
	    !ground_m(o.u, o.v, &yc, 0, 1)) return 0;
	d.coarse = s_coarseHit;
	const float top = (y1 > y2 ? y1 : y2) + o.height, thick = 1.8f;
	d.u0 = o.u; d.v0 = o.v; d.parts.clear();
	auto box = [&](double ox, double oz, float base, float sx, float sy, float sz, float kind) {
		Inst q;
		q.du = (float)(oz * fx + ox * fz); q.dv = (float)(oz * fz - ox * fx);
		q.y = base; q.yaw = (float)th; q.sxz = sx; q.sy = sy; q.sz = sz; q.kind = kind; d.parts.push_back(q); };
	box(0, 0, top - thick, o.width, thick, o.length + 8.0f, 9.0f);
	box(-o.width * 0.5 + 0.4, 0, top, 0.8f, 1.1f, o.length + 8.0f, 10.0f);
	box(o.width * 0.5 - 0.4, 0, top, 0.8f, 1.1f, o.length + 8.0f, 10.0f);
	const int truss = (o.flags & 2) != 0;
	const int nsp = o.length > 200 ? 5 : o.length > 120 ? 4 : o.length > 70 ? 3 : 2;
	const float soffit = top - thick, water = yc - 4.0f;
	for (int k = 1; k < nsp; k++) {
		const double s = -hl + o.length * k / (double)nsp;
		const float h = soffit - water;
		if (h > 1.0f) { box(0, s, water, o.width * 1.05f, h, 4.0f, 10.0f); box(0, s, soffit - 0.8f, o.width * 1.12f, 0.8f, 4.6f, 9.0f); }
	}
	if (!truss) {
		const double span = o.length / nsp; const float rise = (float)fmin(span * 0.32, fmax(2.0, (double)(soffit - water) - 1.0));
		for (int k = 0; k < nsp; k++) {
			const double s0 = -hl + span * k;
			for (int i = 0; i < 9; i++) {
				const double f0 = i / 9.0, f1 = (i + 1) / 9.0, fm = (f0 + f1) * 0.5;
				const float archY = soffit - 0.6f - rise * (float)(4.0 * (fm - 0.5) * (fm - 0.5));
				const float hh = soffit - archY; if (hh < 0.2f) continue;
				box(0, s0 + span * fm, archY, o.width * 0.98f, hh, (float)(span * (f1 - f0)) + 0.05f, 9.0f);
			}
		}
	} else {
		const float tH = 6.0f; const int nv = (int)(o.length / 7.0);
		for (int side = -1; side <= 1; side += 2) {
			const double x = side * (o.width * 0.5 + 0.3);
			box(x, 0, top + tH - 0.7f, 0.7f, 0.7f, (float)o.length, 10.0f);
			for (int i = 0; i <= nv; i++) box(x, -hl + o.length * i / (double)nv, top, 0.45f, tH, 0.45f, 10.0f);
		}
	}
	for (int i = 0; i <= (int)(o.length / 24.0); i++) {
		const double sl = -hl + 3.0 + 24.0 * i; if (sl > hl) break;
		for (int side = -1; side <= 1; side += 2) {
			box(side * (o.width * 0.5 - 0.4), sl, top + 1.5f, 0.22f, 4.2f, 0.22f, 9.0f);
			box(side * (o.width * 0.5 - 0.4), sl, top + 5.6f, 0.7f, 0.45f, 0.7f, 9.0f); }
	}
	for (int i = 0; i <= (int)(o.length / 6.0); i++) {
		const double s = -hl + 6.0 * i;
		box(-o.width * 0.5 + 0.4, s, top, 1.0f, 1.5f, 0.9f, 10.0f); box(o.width * 0.5 - 0.4, s, top, 1.0f, 1.5f, 0.9f, 10.0f);
	}
	d.ready = 1;
	return 1;
}

struct Vtx { float x, y, z, nx, ny, nz, shade, pad; };
struct Mesh { int first = 0, count = 0; };
std::vector<Vtx> s_vtx;
enum { M_BOX = 0, M_CLUMP0 = 1, M_CLUMP_FAR0 = 4, M_HOUSE = 7, M_BLOCK = 8, M_HOUSE_CH = 9, M_BLOCK_CH = 10, M_TREE = 11, M_SPIRE = 12, M_OAST = 13, M_CONIFER = 14, M_POPLAR = 15, M_CONIFER_CLUMP = 16, M_TOWER = 17, M_FLAT = 18, M_FLAT_CH = 19, M_SLAB = 20, M_HOUSE_FAR = 21, M_COUNT = 22 };
Mesh s_mesh[M_COUNT];

void tri(const float* a, const float* b, const float* c, const float* na, const float* nb, const float* nc,
         const float* outward, float shade)
{
	const float e1[3] = { b[0]-a[0], b[1]-a[1], b[2]-a[2] }, e2[3] = { c[0]-a[0], c[1]-a[1], c[2]-a[2] };
	const float n[3] = { e1[1]*e2[2]-e1[2]*e2[1], e1[2]*e2[0]-e1[0]*e2[2], e1[0]*e2[1]-e1[1]*e2[0] };
	const bool flip = n[0]*outward[0] + n[1]*outward[1] + n[2]*outward[2] > 0.f;
	const float* p[3] = { a, flip ? c : b, flip ? b : c }; const float* q[3] = { na, flip ? nc : nb, flip ? nb : nc };
	for (int k = 0; k < 3; k++) { Vtx v = { p[k][0], p[k][1], p[k][2], q[k][0], q[k][1], q[k][2], shade, 0.f }; s_vtx.push_back(v); }
}
void make_box(void)
{
	s_mesh[M_BOX].first = (int)s_vtx.size();
	static const float N[6][3] = { {1,0,0},{-1,0,0},{0,1,0},{0,-1,0},{0,0,1},{0,0,-1} };
	for (int f = 0; f < 6; f++) {
		const float* n = N[f]; float c[4][3];
		int ax = n[0] != 0 ? 0 : n[1] != 0 ? 1 : 2, u = (ax + 1) % 3, w = (ax + 2) % 3;
		for (int k = 0; k < 4; k++) {
			float p[3]; p[ax] = n[ax] > 0 ? 0.5f : -0.5f; p[u] = (k == 1 || k == 2) ? 0.5f : -0.5f; p[w] = (k >= 2) ? 0.5f : -0.5f;
			c[k][0] = p[0]; c[k][1] = p[1] + 0.5f; c[k][2] = p[2]; }
		tri(c[0], c[1], c[2], n, n, n, n, 1.f); tri(c[0], c[2], c[3], n, n, n, n, 1.f);
	}
	s_mesh[M_BOX].count = (int)s_vtx.size() - s_mesh[M_BOX].first;
}
void quad(const float* a, const float* b, const float* c, const float* d, const float* n, float shade)
{ tri(a, b, c, n, n, n, n, shade); tri(a, c, d, n, n, n, n, shade); }
void make_house(void)
{
	s_mesh[M_HOUSE].first = (int)s_vtx.size();
	const float e = 0.60f, o = 0.56f;
	const float A[3] = {-.5f,0,-.5f}, B[3] = {.5f,0,-.5f}, C[3] = {.5f,0,.5f}, D[3] = {-.5f,0,.5f};
	const float Ae[3] = {-.5f,e,-.5f}, Be[3] = {.5f,e,-.5f}, Ce[3] = {.5f,e,.5f}, De[3] = {-.5f,e,.5f};
	const float nx[3] = {1,0,0}, mx[3] = {-1,0,0}, nz[3] = {0,0,1}, mz[3] = {0,0,-1};
	quad(B, C, Ce, Be, nx, 0.95f); quad(D, A, Ae, De, mx, 0.95f);
	quad(C, D, De, Ce, nz, 0.85f); quad(A, B, Be, Ae, mz, 0.85f);
	const float Rn[3] = {0,1,.5f}, Rs[3] = {0,1,-.5f};
	tri(Ce, De, Rn, nz, nz, nz, nz, 0.85f); tri(Ae, Be, Rs, mz, mz, mz, mz, 0.85f);
	const float hl = 1.f - e;
	const float Le0[3] = {-o, e - hl * (o - .5f) / .5f, -.52f}, Le1[3] = {-o, e - hl * (o - .5f) / .5f, .52f};
	const float Re0[3] = { o, e - hl * (o - .5f) / .5f, -.52f}, Re1[3] = { o, e - hl * (o - .5f) / .5f, .52f};
	const float Rn2[3] = {0,1,.52f}, Rs2[3] = {0,1,-.52f};
	const float nl[3] = {-hl, .5f, 0}, nr[3] = {hl, .5f, 0};
	quad(Le0, Le1, Rn2, Rs2, nl, 2.f + 0.92f); quad(Re1, Re0, Rs2, Rn2, nr, 2.f + 1.0f);
	s_mesh[M_HOUSE].count = (int)s_vtx.size() - s_mesh[M_HOUSE].first;
}
void make_house_far(void)
{
	s_mesh[M_HOUSE_FAR].first = (int)s_vtx.size();
	const float e = 0.60f, o = 0.56f;
	const float A[3] = {-.5f,0,-.5f}, B[3] = {.5f,0,-.5f}, C[3] = {.5f,0,.5f}, D[3] = {-.5f,0,.5f};
	const float Ae[3] = {-.5f,e,-.5f}, Be[3] = {.5f,e,-.5f}, Ce[3] = {.5f,e,.5f}, De[3] = {-.5f,e,.5f};
	const float nx[3] = {1,0,0}, mx[3] = {-1,0,0};
	quad(B, C, Ce, Be, nx, 0.95f); quad(D, A, Ae, De, mx, 0.95f);
	const float hl = 1.f - e;
	const float Le0[3] = {-o, e - hl * (o - .5f) / .5f, -.52f}, Le1[3] = {-o, e - hl * (o - .5f) / .5f, .52f};
	const float Re0[3] = { o, e - hl * (o - .5f) / .5f, -.52f}, Re1[3] = { o, e - hl * (o - .5f) / .5f, .52f};
	const float Rn2[3] = {0,1,.52f}, Rs2[3] = {0,1,-.52f};
	const float nl[3] = {-hl, .5f, 0}, nr[3] = {hl, .5f, 0};
	quad(Le0, Le1, Rn2, Rs2, nl, 2.f + 0.92f); quad(Re1, Re0, Rs2, Rn2, nr, 2.f + 1.0f);
	s_mesh[M_HOUSE_FAR].count = (int)s_vtx.size() - s_mesh[M_HOUSE_FAR].first;
}
void chimney(float x0, float x1, float z0, float z1, float y0, float y1);
void make_house_ch(void)
{
	const int first = (int)s_vtx.size();
	make_house();
	s_mesh[M_HOUSE_CH].first = first;
	s_mesh[M_HOUSE].first = first; s_mesh[M_HOUSE].count = (int)s_vtx.size() - first;
	chimney(-.08f, .08f, .33f, .47f, .78f, 1.20f);
	s_mesh[M_HOUSE_CH].count = (int)s_vtx.size() - first;
}
void chimney(float x0, float x1, float z0, float z1, float y0, float y1)
{
	const float A[3] = {x0,y0,z0}, B[3] = {x1,y0,z0}, C[3] = {x1,y0,z1}, D[3] = {x0,y0,z1};
	const float At[3] = {x0,y1,z0}, Bt[3] = {x1,y1,z0}, Ct[3] = {x1,y1,z1}, Dt[3] = {x0,y1,z1};
	const float nx[3] = {1,0,0}, mx[3] = {-1,0,0}, nz[3] = {0,0,1}, mz[3] = {0,0,-1}, ny[3] = {0,1,0};
	quad(B, C, Ct, Bt, nx, 0.80f); quad(D, A, At, Dt, mx, 0.70f); quad(C, D, Dt, Ct, nz, 0.75f); quad(A, B, Bt, At, mz, 0.72f);
	quad(At, Bt, Ct, Dt, ny, 0.45f);
}
void make_block(void)
{
	const int first = (int)s_vtx.size();
	const float e = 0.78f;
	const float A[3] = {-.5f,0,-.5f}, B[3] = {.5f,0,-.5f}, C[3] = {.5f,0,.5f}, D[3] = {-.5f,0,.5f};
	const float Ae[3] = {-.5f,e,-.5f}, Be[3] = {.5f,e,-.5f}, Ce[3] = {.5f,e,.5f}, De[3] = {-.5f,e,.5f};
	const float nx[3] = {1,0,0}, mx[3] = {-1,0,0}, nz[3] = {0,0,1}, mz[3] = {0,0,-1};
	quad(B, C, Ce, Be, nx, 0.95f); quad(D, A, Ae, De, mx, 0.9f); quad(C, D, De, Ce, nz, 0.85f); quad(A, B, Be, Ae, mz, 1.0f);
	const float R0[3] = {0,1,-.28f}, R1[3] = {0,1,.28f};
	const float nl[3] = {-.4f,.9f,0}, nr[3] = {.4f,.9f,0}, nf[3] = {0,.9f,.4f}, nb[3] = {0,.9f,-.4f};
	quad(Ae, De, R1, R0, nl, 2.f + 0.92f); quad(Ce, Be, R0, R1, nr, 2.f + 1.0f);
	tri(Ce, De, R1, nf, nf, nf, nf, 2.f + 0.88f); tri(Ae, Be, R0, nb, nb, nb, nb, 2.f + 0.95f);
	s_mesh[M_BLOCK].first = first; s_mesh[M_BLOCK].count = (int)s_vtx.size() - first;
	chimney(-.06f, .06f, .14f, .24f, .80f, 1.12f); chimney(-.06f, .06f, -.24f, -.14f, .80f, 1.12f);
	s_mesh[M_BLOCK_CH].first = first; s_mesh[M_BLOCK_CH].count = (int)s_vtx.size() - first;
}
void crown(float cx, float cy, float cz, float rx, float ry, float rz, int slices, int stacks, float shade, unsigned& seed)
{
	auto rnd = [&seed]() { seed = seed * 1664525u + 1013904223u; return ((seed >> 8) & 0xFFFF) / 65535.f; };
	std::vector<float> P((size_t)(stacks + 1) * slices * 6);
	for (int s = 0; s <= stacks; s++) for (int k = 0; k < slices; k++) {
		const float th = 3.14159265f * s / stacks, ph = 6.2831853f * (k + (s & 1) * 0.5f) / slices;
		const float j = (s == 0 || s == stacks) ? 1.f : 0.86f + 0.28f * rnd();
		float n[3] = { sinf(th) * cosf(ph), cosf(th), sinf(th) * sinf(ph) };
		float* q = &P[((size_t)s * slices + k) * 6];
		q[0] = cx + rx * n[0] * j; q[1] = cy + ry * n[1] * j; q[2] = cz + rz * n[2] * j;
		float nn[3] = { n[0] / rx, n[1] / ry, n[2] / rz }; const float l = sqrtf(nn[0]*nn[0] + nn[1]*nn[1] + nn[2]*nn[2]);
		q[3] = nn[0] / l; q[4] = nn[1] / l; q[5] = nn[2] / l;
	}
	const float ctr[3] = { cx, cy, cz };
	for (int s = 0; s < stacks; s++) for (int k = 0; k < slices; k++) {
		const float* a = &P[((size_t)s * slices + k) * 6]; const float* b = &P[((size_t)s * slices + (k + 1) % slices) * 6];
		const float* c = &P[((size_t)(s + 1) * slices + k) * 6]; const float* d = &P[((size_t)(s + 1) * slices + (k + 1) % slices) * 6];
		const float m[3] = { (a[0]+b[0]+c[0]+d[0])*0.25f - ctr[0], (a[1]+b[1]+c[1]+d[1])*0.25f - ctr[1], (a[2]+b[2]+c[2]+d[2])*0.25f - ctr[2] };
		const float sh = shade * (0.9f + 0.2f * rnd());
		if (s > 0) tri(a, b, c, a + 3, b + 3, c + 3, m, sh);
		if (s < stacks - 1) tri(b, d, c, b + 3, d + 3, c + 3, m, sh);
	}
}
void make_tree(void)
{
	s_mesh[M_TREE].first = (int)s_vtx.size();
	unsigned seed = 0x7EE1u;
	crown(0.f, 0.60f, 0.f, 0.48f, 0.40f, 0.46f, 9, 5, 1.0f, seed);
	crown(0.12f, 0.78f, -0.08f, 0.26f, 0.22f, 0.26f, 6, 3, 1.08f, seed);
	const float w = .045f, y1 = .34f;
	const float A[3] = {-w,0,-w}, B[3] = {w,0,-w}, C[3] = {w,0,w}, D[3] = {-w,0,w};
	const float At[3] = {-w,y1,-w}, Bt[3] = {w,y1,-w}, Ct[3] = {w,y1,w}, Dt[3] = {-w,y1,w};
	const float nx[3] = {1,0,0}, mx[3] = {-1,0,0}, nz[3] = {0,0,1}, mz[3] = {0,0,-1};
	quad(B, C, Ct, Bt, nx, 2.95f); quad(D, A, At, Dt, mx, 2.8f); quad(C, D, Dt, Ct, nz, 2.85f); quad(A, B, Bt, At, mz, 2.9f);
	s_mesh[M_TREE].count = (int)s_vtx.size() - s_mesh[M_TREE].first;
}
void lathe(float cx, float cz, const float* prof, int np, int slices, float shade)
{
	for (int s2 = 0; s2 + 1 < np; s2++) {
		const float r0 = prof[2 * s2], y0 = prof[2 * s2 + 1], r1 = prof[2 * s2 + 2], y1 = prof[2 * s2 + 3];
		const float dr = r1 - r0, dy = y0 - y1;
		const float nl = sqrtf(dy * dy + dr * dr) + 1e-6f, nr = dy / nl, ny = dr / nl;
		for (int k = 0; k < slices; k++) {
			const float a0 = 6.2831853f * k / slices, a1 = 6.2831853f * (k + 1) / slices, am = (a0 + a1) * 0.5f;
			const float P00[3] = { cx + r0 * cosf(a0), y0, cz + r0 * sinf(a0) }, P01[3] = { cx + r0 * cosf(a1), y0, cz + r0 * sinf(a1) };
			const float P10[3] = { cx + r1 * cosf(a0), y1, cz + r1 * sinf(a0) }, P11[3] = { cx + r1 * cosf(a1), y1, cz + r1 * sinf(a1) };
			const float n0[3] = { nr * cosf(a0), ny, nr * sinf(a0) }, n1[3] = { nr * cosf(a1), ny, nr * sinf(a1) };
			const float out[3] = { cosf(am), ny, sinf(am) };
			if (r0 > 1e-4f) tri(P00, P01, P10, n0, n1, n0, out, shade);
			if (r1 > 1e-4f) tri(P01, P11, P10, n1, n1, n0, out, shade);
		}
	}
}
void square_tower(float top, float capTop, float wallShade, float roofShade)
{
	const float A[3] = {-.5f,0,-.5f}, B[3] = {.5f,0,-.5f}, C[3] = {.5f,0,.5f}, D[3] = {-.5f,0,.5f};
	const float At[3] = {-.5f,top,-.5f}, Bt[3] = {.5f,top,-.5f}, Ct[3] = {.5f,top,.5f}, Dt[3] = {-.5f,top,.5f};
	const float nx[3] = {1,0,0}, mx[3] = {-1,0,0}, nz[3] = {0,0,1}, mz[3] = {0,0,-1};
	quad(B, C, Ct, Bt, nx, wallShade); quad(D, A, At, Dt, mx, wallShade * 0.9f); quad(C, D, Dt, Ct, nz, wallShade * 0.85f); quad(A, B, Bt, At, mz, wallShade);
	const float T[3] = {0, capTop, 0};
	const float o1[3] = {1,.5f,0}, o2[3] = {-1,.5f,0}, o3[3] = {0,.5f,1}, o4[3] = {0,.5f,-1};
	tri(Bt, Ct, T, o1, o1, o1, o1, roofShade); tri(Dt, At, T, o2, o2, o2, o2, roofShade - 0.08f);
	tri(Ct, Dt, T, o3, o3, o3, o3, roofShade - 0.05f); tri(At, Bt, T, o4, o4, o4, o4, roofShade);
}
void make_flat(void)
{
	const int first = (int)s_vtx.size();
	const float e = 0.86f, m = 0.38f;
	const float A[3] = {-.5f,0,-.5f}, B[3] = {.5f,0,-.5f}, C[3] = {.5f,0,.5f}, D[3] = {-.5f,0,.5f};
	const float Ae[3] = {-.5f,e,-.5f}, Be[3] = {.5f,e,-.5f}, Ce[3] = {.5f,e,.5f}, De[3] = {-.5f,e,.5f};
	const float At[3] = {-m,1,-.5f}, Bt[3] = {m,1,-.5f}, Ct[3] = {m,1,.5f}, Dt[3] = {-m,1,.5f};
	const float nx[3] = {1,0,0}, mx[3] = {-1,0,0}, nz[3] = {0,0,1}, mz[3] = {0,0,-1}, ny[3] = {0,1,0};
	quad(B, C, Ce, Be, nx, 0.95f); quad(D, A, Ae, De, mx, 0.9f); quad(C, D, De, Ce, nz, 0.85f); quad(A, B, Be, Ae, mz, 1.0f);
	const float sl[3] = {-.6f,.8f,0}, sr[3] = {.6f,.8f,0};
	quad(Ae, De, Dt, At, sl, 2.f + 0.85f); quad(Ce, Be, Bt, Ct, sr, 2.f + 0.95f);
	quad(Ce, De, Dt, Ct, nz, 0.83f); quad(Ae, Be, Bt, At, mz, 0.97f);
	quad(At, Bt, Ct, Dt, ny, 2.f + 0.62f);
	s_mesh[M_FLAT].first = first; s_mesh[M_FLAT].count = (int)s_vtx.size() - first;
	chimney(-.10f, .10f, .40f, .50f, .90f, 1.14f); chimney(-.10f, .10f, -.50f, -.40f, .90f, 1.14f);
	s_mesh[M_FLAT_CH].first = first; s_mesh[M_FLAT_CH].count = (int)s_vtx.size() - first;
}
void make_slab(void)
{
	s_mesh[M_SLAB].first = (int)s_vtx.size();
	const float A[3] = {-.5f,0,-.5f}, B[3] = {.5f,0,-.5f}, C[3] = {.5f,0,.5f}, D[3] = {-.5f,0,.5f};
	const float At[3] = {-.5f,1,-.5f}, Bt[3] = {.5f,1,-.5f}, Ct[3] = {.5f,1,.5f}, Dt[3] = {-.5f,1,.5f};
	const float nx[3] = {1,0,0}, mx[3] = {-1,0,0}, nz[3] = {0,0,1}, mz[3] = {0,0,-1}, ny[3] = {0,1,0};
	quad(B, C, Ct, Bt, nx, 0.92f); quad(D, A, At, Dt, mx, 0.86f); quad(C, D, Dt, Ct, nz, 0.82f); quad(A, B, Bt, At, mz, 0.96f);
	quad(At, Bt, Ct, Dt, ny, 1.0f);
	s_mesh[M_SLAB].count = (int)s_vtx.size() - s_mesh[M_SLAB].first;
}
void make_variety(void)
{
	s_mesh[M_SPIRE].first = (int)s_vtx.size(); square_tower(0.55f, 1.0f, 0.95f, 2.92f);
	s_mesh[M_SPIRE].count = (int)s_vtx.size() - s_mesh[M_SPIRE].first;
	s_mesh[M_TOWER].first = (int)s_vtx.size(); square_tower(0.93f, 1.0f, 0.95f, 2.92f);
	s_mesh[M_TOWER].count = (int)s_vtx.size() - s_mesh[M_TOWER].first;
	s_mesh[M_OAST].first = (int)s_vtx.size();
	{ const float wall[4] = { .5f, .55f, .5f, 0.f }; lathe(0, 0, wall, 2, 14, 0.92f);
	  const float cone[4] = { .07f, .92f, .53f, .55f }; lathe(0, 0, cone, 2, 14, 2.92f);
	  const float cowl[6] = { 0.f, 1.0f, .10f, .96f, .10f, .90f }; lathe(0.03f, 0, cowl, 3, 6, 1.35f); }
	s_mesh[M_OAST].count = (int)s_vtx.size() - s_mesh[M_OAST].first;
	auto trunk = [](float cx, float cz, float w, float y1) {
		const float A[3] = {cx-w,0,cz-w}, B[3] = {cx+w,0,cz-w}, C[3] = {cx+w,0,cz+w}, D[3] = {cx-w,0,cz+w};
		const float At[3] = {cx-w,y1,cz-w}, Bt[3] = {cx+w,y1,cz-w}, Ct[3] = {cx+w,y1,cz+w}, Dt[3] = {cx-w,y1,cz+w};
		const float nx[3] = {1,0,0}, mx[3] = {-1,0,0}, nz[3] = {0,0,1}, mz[3] = {0,0,-1};
		quad(B, C, Ct, Bt, nx, 2.95f); quad(D, A, At, Dt, mx, 2.8f); quad(C, D, Dt, Ct, nz, 2.85f); quad(A, B, Bt, At, mz, 2.9f); };
	s_mesh[M_CONIFER].first = (int)s_vtx.size();
	{ const float c1[4] = { 0.f, .72f, .5f, .12f }, c2[4] = { 0.f, 1.0f, .34f, .45f };
	  lathe(0, 0, c1, 2, 9, 0.95f); lathe(0, 0, c2, 2, 9, 1.05f); trunk(0, 0, .05f, .14f); }
	s_mesh[M_CONIFER].count = (int)s_vtx.size() - s_mesh[M_CONIFER].first;
	s_mesh[M_POPLAR].first = (int)s_vtx.size();
	{ unsigned seed = 0x9091u; crown(0.f, 0.58f, 0.f, 0.5f, 0.44f, 0.5f, 8, 6, 1.0f, seed); trunk(0, 0, .09f, .16f); }
	s_mesh[M_POPLAR].count = (int)s_vtx.size() - s_mesh[M_POPLAR].first;
	s_mesh[M_CONIFER_CLUMP].first = (int)s_vtx.size();
	{ static const float P[6][3] = { {-.22f,-.18f,1.0f}, {.2f,-.2f,.85f}, {.0f,.22f,.95f}, {-.3f,.2f,.75f}, {.3f,.15f,.8f}, {.02f,-.02f,.7f} };
	  for (int k = 0; k < 6; k++) { const float h = P[k][2];
		const float c1[4] = { 0.f, h * .75f, .17f, h * .12f }, c2[4] = { 0.f, h, .12f, h * .45f };
		lathe(P[k][0], P[k][1], c1, 2, 7, 0.9f + 0.03f * k); lathe(P[k][0], P[k][1], c2, 2, 7, 1.0f); } }
	s_mesh[M_CONIFER_CLUMP].count = (int)s_vtx.size() - s_mesh[M_CONIFER_CLUMP].first;
}
void make_clumps(void)
{
	for (int v = 0; v < 3; v++) {
		unsigned seed = 0x1940u + 77u * v;
		auto rnd = [&seed]() { seed = seed * 1664525u + 1013904223u; return ((seed >> 8) & 0xFFFF) / 65535.f; };
		s_mesh[M_CLUMP0 + v].first = (int)s_vtx.size();
		const int nc = 4 + v;
		for (int c = 0; c < nc; c++) {
			const float a = 6.2831853f * (c + 0.3f * rnd()) / nc, rr = (c == 0 && v > 0) ? 0.f : 0.24f + 0.08f * rnd();
			const float h = 0.80f + 0.20f * rnd();
			const float ry = 0.42f + 0.08f * rnd(), rx = 0.24f + 0.07f * rnd(), rz = 0.24f + 0.07f * rnd();
			crown(rr * cosf(a), h - ry, rr * sinf(a), rx, ry, rz, 7, 4, 0.85f + 0.3f * rnd(), seed);
		}
		s_mesh[M_CLUMP0 + v].count = (int)s_vtx.size() - s_mesh[M_CLUMP0 + v].first;
		s_mesh[M_CLUMP_FAR0 + v].first = (int)s_vtx.size();
		crown(-0.12f, 0.50f, 0.05f, 0.40f, 0.48f, 0.36f, 5, 3, 0.95f, seed);
		crown(0.16f, 0.46f, -0.08f, 0.34f, 0.44f, 0.38f, 5, 3, 1.05f, seed);
		s_mesh[M_CLUMP_FAR0 + v].count = (int)s_vtx.size() - s_mesh[M_CLUMP_FAR0 + v].first;
	}
}

typedef void (*PGenBuffers)(GLsizei, GLuint*); typedef void (*PBindBuffer)(GLenum, GLuint);
typedef void (*PBufferData)(GLenum, ptrdiff_t, const void*, GLenum); typedef void (*PBufferSubData)(GLenum, ptrdiff_t, ptrdiff_t, const void*);
typedef void (*PVertexAttribPointer)(GLuint, GLint, GLenum, GLboolean, GLsizei, const void*);
typedef void (*PEnableVAA)(GLuint); typedef void (*PVertexAttribDivisor)(GLuint, GLuint);
typedef void (*PDrawArraysInstanced)(GLenum, GLint, GLsizei, GLsizei);
typedef GLuint (*PCreateShader)(GLenum); typedef void (*PShaderSource)(GLuint, GLsizei, const char* const*, const GLint*);
typedef void (*PCompileShader)(GLuint); typedef void (*PGetShaderiv)(GLuint, GLenum, GLint*);
typedef void (*PGetInfoLog)(GLuint, GLsizei, GLsizei*, char*); typedef GLuint (*PCreateProgram)(void);
typedef void (*PAttachShader)(GLuint, GLuint); typedef void (*PLinkProgram)(GLuint); typedef void (*PUseProgram)(GLuint);
typedef void (*PBindAttribLocation)(GLuint, GLuint, const char*); typedef GLint (*PGetUniformLocation)(GLuint, const char*);
typedef void (*PUniform4f)(GLint, GLfloat, GLfloat, GLfloat, GLfloat); typedef void (*PUniform3f)(GLint, GLfloat, GLfloat, GLfloat);
typedef void (*PUniform1f)(GLint, GLfloat);
typedef void (*PGenQueries)(GLsizei, GLuint*); typedef void (*PBeginQuery)(GLenum, GLuint); typedef void (*PEndQuery)(GLenum);
typedef void (*PGetQueryObjectuiv)(GLuint, GLenum, GLuint*);
struct {
	PGenBuffers GenBuffers, DeleteBuffers; PBindBuffer BindBuffer; PBufferData BufferData; PBufferSubData BufferSubData;
	PVertexAttribPointer VertexAttribPointer; PEnableVAA EnableVertexAttribArray, DisableVertexAttribArray;
	PVertexAttribDivisor VertexAttribDivisor; PDrawArraysInstanced DrawArraysInstanced;
	PCreateShader CreateShader; PShaderSource ShaderSource; PCompileShader CompileShader; PGetShaderiv GetShaderiv;
	PGetInfoLog GetShaderInfoLog; PCreateProgram CreateProgram; PAttachShader AttachShader; PLinkProgram LinkProgram;
	PGetShaderiv GetProgramiv; PGetInfoLog GetProgramInfoLog; PUseProgram UseProgram; PBindAttribLocation BindAttribLocation;
	PGetUniformLocation GetUniformLocation; PUniform4f Uniform4f; PUniform3f Uniform3f; PUniform1f Uniform1f;
	PGenQueries GenQueries; PBeginQuery BeginQuery; PEndQuery EndQuery; PGetQueryObjectuiv GetQueryObjectuiv;
} g;
int s_gl = 0;
GLuint s_prog = 0, s_vbo = 0, s_ibo = 0, s_q[2] = { 0, 0 }; int s_qPending[2] = { 0, 0 };
GLint u_Off, u_C0, u_C1, u_C2, u_Proj, u_Clip, u_Clip2, u_Sun, u_Fog, u_FogCol, u_Haze, u_Glow, u_Cam, u_Misc, u_Bld, u_BldG;
size_t s_iboCap = 0;

const char* VS =
	"#version 120\n"
	"attribute vec3 aPos; attribute vec3 aNrm; attribute float aShade; attribute vec4 aI0; attribute vec4 aI1;\n"
	"uniform vec3 uC0, uC1, uC2;\n"
	"uniform vec3 uOff;\n"
	"uniform vec4 uCam;\n"
	"uniform vec4 uProj;\n"
	"uniform vec4 uClip;\n"
	"uniform vec4 uClip2;\n"
	"uniform vec4 uBld;\n"
	"uniform float uBldG;\n"
	"varying vec3 vRel; varying vec3 vN; varying vec3 vCol; varying float vW; varying vec4 vWin;\n"
	"void main() {\n"
	"  float c = cos(aI0.w), s = sin(aI0.w);\n"
	"  float sc = 1.0, gf = 1.0;\n"
	"  if (uBld.z > 0.0 && aI1.w >= 32.0) {\n"
	"    float mk0 = floor(floor(aI1.w) / 32.0 + 0.01);\n"
	"    if (mk0 < 3.5 || (mk0 > 6.5 && mk0 < 7.5)) {\n"
	"      float d = length(aI0.xyz + uOff);\n"
	"      float k = d >= uBld.z ? 0.0 : (d <= uBld.x ? 1.0 : pow(uBld.x / d, uBld.y));\n"
	"      if (d > uBld.z * 0.85) k *= (uBld.z - d) / (uBld.z * 0.15);\n"
	"      sc = clamp((k * (1.0 + uBld.w) - fract(aI1.w) / 0.9) / max(k * uBld.w, 1e-4), 0.0, 1.0);\n"
	"      if (k > 0.0 && k < 1.0) gf = min(uBldG, inversesqrt(k));\n"
	"    }\n"
	"  }\n"
	"  vec3 p = aPos * vec3(aI1.x * gf, aI1.y, aI1.z * gf) * sc;\n"
	"  vec3 r = vec3(c * p.x + s * p.z, p.y, -s * p.x + c * p.z);\n"
	"  vec3 n = vec3(c * aNrm.x + s * aNrm.z, aNrm.y, -s * aNrm.x + c * aNrm.z);\n"
	"  vec3 rel = (r + aI0.xyz + uOff) * 100.0;\n"
	"  vec3 v = vec3(dot(rel, uC0), dot(rel, uC1), dot(rel, uC2));\n"
	"  float w = v.z * uProj.z + uProj.w;\n"
	"  float zc = v.z * uClip.z + uClip.w;\n"
	"  float zz = uClip2.y > 0.5 ? (2.0 * zc * uClip2.x - 1.0) * w : 2.0 * zc - w;\n"
	"  gl_Position = vec4(v.x * uProj.x + uClip.x * w, -(v.y * uProj.y) + uClip.y * w, zz, w);\n"
	"  vRel = rel * 0.01; vN = n; vW = w; vWin = vec4(0.0);\n"
	"  float kind = floor(aI1.w), t = fract(aI1.w);\n"
	"  vec3 col;\n"
	"  if (kind >= 32.0) {\n"
	"    float k = mod(kind, 32.0); bool roof = aShade > 1.5;\n"
	"    float mk = floor(kind / 32.0 + 0.01);\n"
	"    float ef = mk > 7.5 ? 0.0 : mk < 1.5 || (mk > 2.5 && mk < 3.5) ? 0.58 : mk < 2.5 ? 0.76 : mk > 6.5 ? 0.84 : (mk > 3.5 && mk < 4.5) || mk > 5.5 ? 0.50 : 0.0;\n"
	"    if (!roof && aShade < 1.05 && abs(aNrm.y) < 0.5 && ef > 0.0) vWin = vec4(abs(aNrm.x) > abs(aNrm.z) ? p.z : p.x, p.y, ef * aI1.y, t);\n"
	"    vec2 wuv = vec2(rel.x * 0.01 + uCam.x, rel.z * 0.01 + uCam.z);\n"
	"    if (vWin.z > 1.0 && (mk > 1.5 && mk < 2.5 || mk > 6.5) && wuv.x > 276000.0 && wuv.x < 298000.0 && wuv.y > 343000.0 && wuv.y < 359000.0) vWin.z += 1000.0;\n"
	"    if (roof && aShade > 2.7) vWin = vec4(p.x + p.z, p.y, -1.0 - aI1.y, t + (mk > 6.5 && abs(aNrm.x) > 0.3 ? 5.0 : 0.0));\n"
	"    float wi = mod(k, 6.0), ri = floor(k / 6.0 + 0.01);\n"
	"    vec3 wall, rf;\n"
	"    if (wi < 0.5) wall = vec3(0.56, 0.30, 0.22);\n"
	"    else if (wi < 1.5) wall = vec3(0.64, 0.57, 0.43);\n"
	"    else if (wi < 2.5) wall = vec3(0.80, 0.77, 0.68);\n"
	"    else if (wi < 3.5) wall = vec3(0.88, 0.86, 0.80);\n"
	"    else if (wi < 4.5) wall = vec3(0.76, 0.72, 0.61);\n"
	"    else wall = vec3(0.42, 0.33, 0.28);\n"
	"    if (ri < 0.5) rf = vec3(0.29, 0.31, 0.35);\n"
	"    else if (ri < 1.5) rf = vec3(0.52, 0.27, 0.19);\n"
	"    else if (ri < 2.5) rf = vec3(0.41, 0.30, 0.24);\n"
	"    else rf = vec3(0.68, 0.38, 0.23);\n"
	"    float tv = 0.88 + 0.24 * t; wall *= tv; rf *= 0.92 + 0.16 * fract(t * 7.0);\n"
	"    col = roof ? rf * (aShade - 2.0) : (aShade > 1.1 ? vec3(0.90, 0.89, 0.85) * (aShade - 0.4) : wall * aShade);\n"
	"    if (mk > 7.5) col = (aNrm.y > 0.5 ? vec3(0.44, 0.46, 0.39) : vec3(0.50, 0.48, 0.44)) * aShade;\n"
	"    vCol = col;\n"
	"  } else {\n"
	"  if (kind < 8.0 || (kind >= 12.0 && kind < 28.0)) { if (aShade < 1.5) vWin = vec4(p.x, p.y, 0.5, p.z); }\n"
	"  if (kind >= 16.0 && kind < 20.0) col = aShade > 1.5 ? vec3(0.28, 0.22, 0.16) : mix(vec3(0.09, 0.16, 0.08), vec3(0.13, 0.21, 0.11), t);\n"
	"  else if (kind >= 20.0 && kind < 24.0) col = aShade > 1.5 ? vec3(0.32, 0.27, 0.20) : mix(vec3(0.24, 0.33, 0.13), vec3(0.31, 0.38, 0.16), t);\n"
	"  else if (kind >= 24.0 && kind < 28.0) col = mix(vec3(0.08, 0.15, 0.07), vec3(0.12, 0.19, 0.10), t);\n"
	"  else if (kind >= 12.0 && kind < 16.0) col = aShade > 1.5 ? vec3(0.30, 0.24, 0.17) : mix(vec3(0.19, 0.27, 0.11), vec3(0.30, 0.35, 0.15), t);\n"
	"  else if (kind < 4.0) col = mix(vec3(0.17, 0.25, 0.10), vec3(0.25, 0.31, 0.13), t);\n"
	"  else if (kind < 8.0) col = mix(vec3(0.20, 0.28, 0.12), vec3(0.28, 0.33, 0.15), t);\n"
	"  else if (kind < 9.0) col = vec3(0.80, 0.12, 0.10);\n"
	"  else if (kind < 10.0) col = vec3(0.47, 0.45, 0.41);\n"
	"  else col = vec3(0.56, 0.53, 0.47);\n"
	"  vCol = col * (aShade > 1.5 ? aShade - 2.0 : aShade);\n"
	"  }\n"
	"  if (aI1.w < 0.0) { float pc = -aI1.w; vCol = vec3(floor(pc / 65536.0), mod(floor(pc / 256.0), 256.0), mod(pc, 256.0)) / 255.0 * aShade; }\n"
	"}\n";
const char* FS =
	"#version 120\n"
	"uniform vec3 uSun, uFogCol, uHaze, uGlow;\n"
	"uniform vec4 uFog;\n"
	"uniform vec4 uCam;\n"
	"uniform vec4 uMisc;\n"
	"varying vec3 vRel; varying vec3 vN; varying vec3 vCol; varying float vW; varying vec4 vWin;\n"
	"void main() {\n"
	"  vec4 W = vWin;\n"
	"  vec3 n = normalize(vN);\n"
	"  float lit = 0.40 + 0.60 * max(dot(n, uSun), 0.0) + 0.08 * n.y;\n"
	"  vec3 base = vCol;\n"
	"  float dist = length(vRel);\n"
	"  if (W.z > 0.2 && W.z < 0.8 && dist < 900.0) {\n"
	"    vec3 q = vec3(W.x, W.y, W.w);\n"
	"    float h1 = fract(sin(dot(floor(q * 1.1), vec3(12.9898, 78.233, 37.719))) * 43758.5453);\n"
	"    float h2 = fract(sin(dot(floor(q * 2.6), vec3(39.346, 11.135, 83.155))) * 24634.6345);\n"
	"    base *= mix(1.0, 0.78 + 0.30 * h1 + 0.12 * h2, clamp(1.4 - dist / 600.0, 0.0, 1.0));\n"
	"  }\n"
	"  if (W.z < -0.5 && dist < 600.0) {\n"
	"    float c = fract(W.y / 0.35);\n"
	"    base *= mix(1.0, 0.90 + 0.10 * step(0.18, c), clamp(1.5 - dist / 400.0, 0.0, 1.0));\n"
	"    if (W.y > -W.z - 1.0 - 0.30) base *= 0.80;\n"
	"    if (W.w > 4.5) {\n"
	"      float H = -W.z - 1.0, ax = fract(W.x / 2.75);\n"
	"      float inD = step(0.36, ax) * step(ax, 0.64) * step(0.885 * H, W.y) * step(W.y, 0.965 * H);\n"
	"      float inG = step(0.40, ax) * step(ax, 0.60) * step(0.895 * H, W.y) * step(W.y, 0.955 * H);\n"
	"      base = mix(base, mix(vec3(0.84, 0.83, 0.78), vec3(0.10, 0.12, 0.15), inG), inD * clamp(1.6 - dist / 1200.0, 0.0, 1.0));\n"
	"    }\n"
	"  }\n"
	"  if (W.z > 1.0 && W.z < 1000.0 || W.z > 1001.0) {\n"
	"    float ez = W.z > 1000.0 ? W.z - 1000.0 : W.z;\n"
	"    base *= (0.80 + 0.20 * smoothstep(0.0, 1.4, W.y)) * (1.0 - 0.22 * step(ez - 0.35, W.y) * step(W.y, ez + 0.3));\n"
	"  }\n"
	"  float shop = 0.0;\n"
	"  if (W.z > 1000.0) { W.z -= 1000.0; shop = 1.0; }\n"
	"  if (W.z > 1.0 && W.y < W.z - 0.4 && dist < 2500.0) {\n"
	"    float sp = 2.3 + 0.8 * W.w;\n"
	"    float fy = fract((W.y - 0.6) / 3.0), fx = fract(W.x / sp + 0.5);\n"
	"    float wx = 0.42 / sp * 2.3, inW = step(0.5 - wx, fx) * step(fx, 0.5 + wx) * step(0.28, fy) * step(fy, 0.80) * step(1.0, W.y);\n"
	"    float fr = step(0.5 - wx * 0.78, fx) * step(fx, 0.5 + wx * 0.78) * step(0.33, fy) * step(fy, 0.75);\n"
	"    vec2 cell = vec2(floor(W.x / sp + 0.5), floor((W.y - 0.6) / 3.0));\n"
	"    float hw = fract(sin(dot(cell, vec2(12.9898, 78.233)) + W.w * 41.3) * 43758.5453);\n"
	"    vec3 glass = hw < 0.55 ? vec3(0.09, 0.11, 0.14) : hw < 0.80 ? vec3(0.26, 0.30, 0.36) : hw < 0.93 ? vec3(0.55, 0.50, 0.40) : vec3(0.42, 0.20, 0.16);\n"
	"    vec3 wcol = mix(vec3(0.86, 0.85, 0.80), glass + 0.04 * W.w, fr);\n"
	"    if (cell.y < 0.5 && hw > 0.62) { inW = step(0.5 - wx * 0.55, fx) * step(fx, 0.5 + wx * 0.55) * step(0.0, fy) * step(fy, 0.72) * step(0.6, W.y);\n"
	"      wcol = hw > 0.85 ? vec3(0.12, 0.22, 0.14) : hw > 0.74 ? vec3(0.08, 0.08, 0.09) : vec3(0.36, 0.10, 0.08); }\n"
	"    if (shop > 0.5 && W.y < 3.9 && fract(W.w * 7.31) < 0.65) {\n"
	"      float hs = fract(W.w * 13.7);\n"
	"      vec3 fascia = hs < 0.3 ? vec3(0.10, 0.22, 0.13) : hs < 0.55 ? vec3(0.06, 0.06, 0.07) : hs < 0.8 ? vec3(0.40, 0.10, 0.08) : vec3(0.12, 0.14, 0.30);\n"
	"      float px = fract(W.x / 4.5);\n"
	"      inW = 1.0; wcol = W.y > 3.2 ? fascia : (px < 0.06 || W.y < 0.75) ? vec3(0.80, 0.78, 0.72) : vec3(0.14, 0.15, 0.17) + 0.05 * hs;\n"
	"    }\n"
	"    float fade = clamp(1.6 - dist / 1500.0, 0.0, 1.0);\n"
	"    base = mix(base, wcol, inW * fade);\n"
	"    if (dist < 350.0) base *= 0.965 + 0.035 * step(0.14, fract(W.y / 0.30));\n"
	"  }\n"
	"  vec3 col = base * lit * uMisc.w;\n"
	"  if (uMisc.y > 0.5) {\n"
	"    float H = 1500.0;\n"
	"    float hc = max(uCam.y, 0.0), hp = max(uCam.y + vRel.y, 0.0), dh = hp - hc;\n"
	"    float od = abs(dh) < 1.0 ? exp(-hc / H) : (exp(-hc / H) - exp(-hp / H)) * H / dh;\n"
	"    float hf = 1.0 - exp(-dist / uMisc.z * od);\n"
	"    vec3 vd = vRel / max(dist, 1.0);\n"
	"    float mie = pow(max(dot(vd, uSun), 0.0), 6.0);\n"
	"    col = mix(col, mix(uHaze, uGlow, 0.6 * mie), hf);\n"
	"  }\n"
	"  if (uFog.z > 0.5) {\n"
	"    float z = vW, f;\n"
	"    if (uFog.w > 2.5) f = clamp((uFog.y - z) / (uFog.y - uFog.x), 0.0, 1.0);\n"
	"    else if (uFog.w > 1.5) f = clamp(exp(-(uMisc.x * z) * (uMisc.x * z)), 0.0, 1.0);\n"
	"    else f = clamp(exp(-uMisc.x * z), 0.0, 1.0);\n"
	"    col = mix(uFogCol, col, f);\n"
	"  }\n"
	"  gl_FragColor = vec4(col, 1.0);\n"
	"}\n";

GLuint shader(GLenum type, const char* src)
{
	GLuint sh = g.CreateShader(type); g.ShaderSource(sh, 1, &src, 0); g.CompileShader(sh);
	GLint ok = 0; g.GetShaderiv(sh, 0x8B81, &ok);
	if (!ok) { char log[2048]; GLsizei n = 0; g.GetShaderInfoLog(sh, sizeof log, &n, log);
		fprintf(stderr, "[scenery] shader compile FAILED -- scenery off:\n%.*s\n", (int)n, log); return 0; }
	return sh;
}
int gl_init(void)
{
	if (s_gl) return s_gl > 0;
	s_gl = -1;
#define SG(f, name) g.f = (decltype(g.f)) SDL_GL_GetProcAddress(name);
	SG(GenBuffers, "glGenBuffers") SG(DeleteBuffers, "glDeleteBuffers") SG(BindBuffer, "glBindBuffer") SG(BufferData, "glBufferData") SG(BufferSubData, "glBufferSubData")
	SG(VertexAttribPointer, "glVertexAttribPointer") SG(EnableVertexAttribArray, "glEnableVertexAttribArray")
	SG(DisableVertexAttribArray, "glDisableVertexAttribArray") SG(VertexAttribDivisor, "glVertexAttribDivisor")
	SG(DrawArraysInstanced, "glDrawArraysInstanced") SG(CreateShader, "glCreateShader") SG(ShaderSource, "glShaderSource")
	SG(CompileShader, "glCompileShader") SG(GetShaderiv, "glGetShaderiv") SG(GetShaderInfoLog, "glGetShaderInfoLog")
	SG(CreateProgram, "glCreateProgram") SG(AttachShader, "glAttachShader") SG(LinkProgram, "glLinkProgram")
	SG(GetProgramiv, "glGetProgramiv") SG(GetProgramInfoLog, "glGetProgramInfoLog") SG(UseProgram, "glUseProgram")
	SG(BindAttribLocation, "glBindAttribLocation") SG(GetUniformLocation, "glGetUniformLocation")
	SG(Uniform4f, "glUniform4f") SG(Uniform3f, "glUniform3f") SG(Uniform1f, "glUniform1f")
	SG(GenQueries, "glGenQueries") SG(BeginQuery, "glBeginQuery") SG(EndQuery, "glEndQuery") SG(GetQueryObjectuiv, "glGetQueryObjectuiv")
	if (!g.VertexAttribDivisor) SG(VertexAttribDivisor, "glVertexAttribDivisorARB")
	if (!g.DrawArraysInstanced) SG(DrawArraysInstanced, "glDrawArraysInstancedARB")
#undef SG
	const char* miss = !g.GenBuffers ? "glGenBuffers" : !g.BindBuffer ? "glBindBuffer" : !g.BufferData ? "glBufferData" :
		!g.BufferSubData ? "glBufferSubData" : !g.VertexAttribPointer ? "glVertexAttribPointer" :
		!g.EnableVertexAttribArray || !g.DisableVertexAttribArray ? "glEnable/DisableVertexAttribArray" :
		!g.VertexAttribDivisor ? "glVertexAttribDivisor" : !g.DrawArraysInstanced ? "glDrawArraysInstanced" :
		!g.CreateShader || !g.ShaderSource || !g.CompileShader || !g.GetShaderiv || !g.GetShaderInfoLog || !g.CreateProgram ||
		!g.AttachShader || !g.LinkProgram || !g.GetProgramiv || !g.GetProgramInfoLog || !g.UseProgram || !g.BindAttribLocation ||
		!g.GetUniformLocation || !g.Uniform4f || !g.Uniform3f || !g.Uniform1f ? "a GLSL entry point" : 0;
	if (miss) { fprintf(stderr, "[scenery] %s UNAVAILABLE -- scenery off\n", miss); return 0; }
	GLuint vs = shader(0x8B31, VS), fs = shader(0x8B30, FS); if (!vs || !fs) return 0;
	GLuint p = g.CreateProgram(); g.AttachShader(p, vs); g.AttachShader(p, fs);
	g.BindAttribLocation(p, 0, "aPos"); g.BindAttribLocation(p, 1, "aNrm"); g.BindAttribLocation(p, 2, "aShade");
	g.BindAttribLocation(p, 3, "aI0"); g.BindAttribLocation(p, 4, "aI1");
	g.LinkProgram(p);
	GLint ok = 0; g.GetProgramiv(p, 0x8B82, &ok);
	if (!ok) { char log[2048]; GLsizei n = 0; g.GetProgramInfoLog(p, sizeof log, &n, log);
		fprintf(stderr, "[scenery] program link FAILED -- scenery off:\n%.*s\n", (int)n, log); return 0; }
#define SU(v, n) v = g.GetUniformLocation(p, n);
	SU(u_C0, "uC0") SU(u_C1, "uC1") SU(u_C2, "uC2") SU(u_Proj, "uProj") SU(u_Clip, "uClip") SU(u_Clip2, "uClip2")
	SU(u_Off, "uOff") SU(u_Sun, "uSun") SU(u_Fog, "uFog") SU(u_FogCol, "uFogCol") SU(u_Haze, "uHaze") SU(u_Glow, "uGlow") SU(u_Cam, "uCam") SU(u_Misc, "uMisc") SU(u_Bld, "uBld") SU(u_BldG, "uBldG")
#undef SU
	make_box(); make_clumps(); make_house_ch(); make_block(); make_tree(); make_variety(); make_flat(); make_slab(); make_house_far();
	GLint prevAB = 0; glGetIntegerv(GL_ARRAY_BUFFER_BINDING, &prevAB);
	g.GenBuffers(1, &s_vbo); g.BindBuffer(GL_ARRAY_BUFFER, s_vbo);
	g.BufferData(GL_ARRAY_BUFFER, (ptrdiff_t)(s_vtx.size() * sizeof(Vtx)), s_vtx.data(), 0x88E4 );
	g.GenBuffers(1, &s_ibo);
	g.BindBuffer(GL_ARRAY_BUFFER, (GLuint)prevAB);
	if (g.GenQueries) g.GenQueries(2, s_q);
	s_prog = p; s_gl = 1;
	fprintf(stderr, "[scenery] GL path ready: %zu mesh vertices (box %d, clumps %d/%d/%d, far %d/%d/%d)\n", s_vtx.size(),
	        s_mesh[0].count, s_mesh[1].count, s_mesh[2].count, s_mesh[3].count, s_mesh[4].count, s_mesh[5].count, s_mesh[6].count);
	return 1;
}

int s_armed = 0; long s_frames = 0;
struct GInst { float a0[4], a1[4]; };
std::vector<GInst> s_draw[M_COUNT];
struct BDraw { Block* b; float off[3]; int n[8]; int chim; int far; };
std::vector<BDraw> s_bdraw;
long s_bInstSum = 0;
double s_cpuMs = 0, s_gpuMs = 0; long s_statN = 0, s_gpuN = 0, s_instSum = 0, s_buildN = 0; double s_buildMs = 0, s_cpuMax = 0, s_gpuMax = 0;
double dz_sum[2], dz_max[2]; long dz_n[2], dz_ok[2];
float s_q33 = 1.f, s_q43 = 0.f, s_zf = 0.f; int s_usew = 1, s_haveProj = 0;

double now_ms(void) { struct timespec t; clock_gettime(CLOCK_MONOTONIC, &t); return t.tv_sec * 1000.0 + t.tv_nsec * 1e-6; }

void push(int mesh, double ru, double ry, double rv, const Inst& q)
{
	GInst gi = { { (float)ru, (float)ry, (float)rv, q.yaw }, { q.sxz, q.sy, q.sz, q.kind } };
	s_draw[mesh].push_back(gi);
}
int visible(const BobScnState& st, double rx, double ry, double rz, double r)
{
	const float* R = st.R;
	const double vx = rx * R[0] + ry * R[3] + rz * R[6], vy = rx * R[1] + ry * R[4] + rz * R[7], vz = rx * R[2] + ry * R[5] + rz * R[8];
	if (vz < -r) return 0;
	const double kx = fabs(st.p11), ky = fabs(st.p22);
	if (fabs(vx) * kx - r * sqrt(1.0 + kx * kx) > vz) return 0;
	if (fabs(vy) * ky - r * sqrt(1.0 + ky * ky) > vz) return 0;
	return 1;
}

void collect(const BobScnState& st)
{
	for (int m = 0; m < M_COUNT; m++) s_draw[m].clear();
	s_bdraw.clear();
	const double ex = st.vx * 0.01, ey = st.vy * 0.01, ez = st.vz * 0.01;
	for (auto& t : s_test) {
		if (!t.ready) { float y; if (ground_m(t.u, t.v, &y, 0)) { t.y = y; t.ready = 1;
			fprintf(stderr, "[scenery] test box at u %.1f v %.1f stands on ground %.1f m (camera at u %.1f v %.1f, %.1f m)\n", t.u, t.v, y, ex, ez, ey); } else continue; }
		Inst q = { 0, 0, t.y, 0.f, (float)t.s, (float)t.h, (float)t.s, 8.0f };
		push(M_BOX, t.u - ex, t.y - ey, t.v - ez, q);
	}
	if ((s_parts & PART_DECKS) && s_fileState > 0) {
		if (s_decks.size() != s_objs.size()) s_decks.assign(s_objs.size(), Deck());
		for (size_t k = 0; k < s_objs.size(); k++) {
			const ObjRec& o = s_objs[k]; if (o.kind != 1) continue;
			const double du = o.u - ex, dv = o.v - ez; if (du * du + dv * dv > 12000.0 * 12000.0) continue;
			if (s_decks[k].ready && s_decks[k].coarse && du * du + dv * dv < 1800.0 * 1800.0 && (s_frames % 16) == 0) {
				float yy; if (ground_m(o.u, o.v, &yy, 0)) s_decks[k].ready = 0; }
			if (!s_decks[k].ready && !build_deck(o, s_decks[k])) continue;
			for (const Inst& q : s_decks[k].parts) push(M_BOX, o.u + q.du - ex, q.y - ey, o.v + q.dv - ez, q);
		}
	}
	if (!(s_parts & (PART_TREES | PART_BUILD)) || s_fileState <= 0) return;
	const int wantB = (s_parts & PART_BUILD) && !s_index2.empty(), wantT = (s_parts & PART_TREES) ? 1 : 0;
	const double far2 = s_dist * s_dist, lod = s_dist * 0.32, lod2 = lod * lod;
	const double reach = fmax(wantT ? s_dist : 0.0, wantB ? s_bdist : 0.0);
	const int bx0 = (int)floor((ex - reach) / BLOCK_M), bx1 = (int)floor((ex + reach) / BLOCK_M);
	const int bz0 = (int)floor((ez - reach) / BLOCK_M), bz1 = (int)floor((ez + reach) / BLOCK_M);
	int built = 0; const double t0 = now_ms();
	for (int zb = bz0; zb <= bz1; zb++) for (int xb = bx0; xb <= bx1; xb++) {
		if (xb < 0 || zb < 0 || xb >= NBLK || zb >= NBLK) continue;
		const size_t e = ((size_t)zb * NBLK + xb) * 2;
		if (!(wantT && s_index[e + 1]) && !(wantB && s_index2[e + 1])) continue;
		const double cu = (xb + 0.5) * BLOCK_M - ex, cv = (zb + 0.5) * BLOCK_M - ez;
		const double near = fmax(0.0, sqrt(cu * cu + cv * cv) - BLOCK_M * 0.71);
		if (near > reach) continue;
		Block& b = s_blocks[zb * NBLK + xb];
		b.lastUsed = s_frames;
		if (b.state == 0) {
			if (built >= 2 || now_ms() - t0 > 3.0) continue;
			const double tb = now_ms();
			if (build_block(xb, zb, b)) { built++; s_buildN++; s_buildMs += now_ms() - tb; } else b.tries++;
		}
		if (b.state == 1 && b.coarse && near < 1800.0 && built < 2 && ((s_frames + xb + zb) % 16) == 0) {
			float yy; if (ground_m((xb + 0.5) * BLOCK_M, (zb + 0.5) * BLOCK_M, &yy, 0)) { b.state = 0; s_rebuilt++;
				const double tb = now_ms(); if (build_block(xb, zb, b)) { built++; s_buildMs += now_ms() - tb; s_buildN++; } } }
		if (b.state != 1) continue;
		const float by = !b.inst.empty() ? b.inst[0].y : b.bld[0].y;
		if (!visible(st, cu, by - ey + 10.0, cv, BLOCK_M * 0.75)) continue;
		const double ou = xb * BLOCK_M - ex, ov = zb * BLOCK_M - ez;
		const double dyb = by - ey, nearS = sqrt(near * near + dyb * dyb);
		if (!b.bld.empty() && nearS < s_bdist) {
			BDraw bd; bd.b = &b; bd.off[0] = (float)ou; bd.off[1] = (float)-ey; bd.off[2] = (float)ov;
			const double th = fmin(1.0, bkeep(nearS) * (1.0 + BGROW));
			for (int gI = 0; gI < 8; gI++) bd.n[gI] = (gI >= 3 && gI <= 5) || gI == 7 ? b.grp[gI] : (int)ceil(b.grp[gI] * th);
			bd.chim = nearS < 1000.0;
			bd.far = nearS > 4500.0 ? 2 : nearS > 3000.0 ? 1 : 0;
			s_bdraw.push_back(bd); s_bInstSum += bd.n[0] + bd.n[1] + bd.n[2];
		}
		if (near > s_dist) continue;
		for (const Inst& q : b.inst) {
			const double ru = ou + q.du, rv = ov + q.dv, d2 = ru * ru + rv * rv;
			if (d2 > far2) continue;
			const int variant = ((int)q.kind) & 3;
			if (q.kind >= 24.f) push(M_CONIFER_CLUMP, ru, q.y - ey, rv, q);
			else if (q.kind >= 20.f) push(M_POPLAR, ru, q.y - ey, rv, q);
			else if (q.kind >= 16.f) push(M_CONIFER, ru, q.y - ey, rv, q);
			else if (q.kind >= 12.f) push(M_TREE, ru, q.y - ey, rv, q);
			else push((d2 < lod2 ? M_CLUMP0 : M_CLUMP_FAR0) + variant, ru, q.y - ey, rv, q);
		}
	}
	if ((s_frames & 63) == 0) {
		for (auto it = s_blocks.begin(); it != s_blocks.end(); ) {
			if (s_frames - it->second.lastUsed > 600) { if (it->second.vbo) s_vboFree.push_back(it->second.vbo); it = s_blocks.erase(it); } else ++it; } }
}

void draw(const BobScnState& st)
{
	size_t total = 0; for (int m = 0; m < M_COUNT; m++) total += s_draw[m].size();
	s_instSum += (long)total + (long)s_bInstSum; s_bInstSum = 0;
	if (!s_vboFree.empty() && g.DeleteBuffers) { g.DeleteBuffers((GLsizei)s_vboFree.size(), s_vboFree.data()); s_vboFree.clear(); }
	const int nlm = bob_landmarks_collect(&st);
	const int naf = bob_afd_collect(&st);
	if (!total && s_bdraw.empty() && !nlm && !naf) return;
	static std::vector<GInst> all; all.clear(); all.reserve(total);
	size_t start[M_COUNT];
	for (int m = 0; m < M_COUNT; m++) { start[m] = all.size(); all.insert(all.end(), s_draw[m].begin(), s_draw[m].end()); }

	GLint prevProg = 0, prevAB = 0; glGetIntegerv(0x8B8D , &prevProg); glGetIntegerv(GL_ARRAY_BUFFER_BINDING, &prevAB);
	const GLboolean cVA = glIsEnabled(GL_VERTEX_ARRAY), cCA = glIsEnabled(GL_COLOR_ARRAY), cTA = glIsEnabled(GL_TEXTURE_COORD_ARRAY),
	                cFA = glIsEnabled(GL_FOG_COORD_ARRAY), cSA = glIsEnabled(GL_SECONDARY_COLOR_ARRAY), cNA = glIsEnabled(GL_NORMAL_ARRAY);
	const GLboolean eDT = glIsEnabled(GL_DEPTH_TEST), eBL = glIsEnabled(GL_BLEND), eAT = glIsEnabled(GL_ALPHA_TEST),
	                eCF = glIsEnabled(GL_CULL_FACE), eFG = glIsEnabled(GL_FOG), eTX = glIsEnabled(GL_TEXTURE_2D);
	GLint dFunc = GL_LEQUAL, cullMode = GL_BACK, frontFace = GL_CCW; GLboolean dMask = GL_TRUE;
	glGetIntegerv(GL_DEPTH_FUNC, &dFunc); glGetBooleanv(GL_DEPTH_WRITEMASK, &dMask);
	glGetIntegerv(GL_CULL_FACE_MODE, &cullMode); glGetIntegerv(GL_FRONT_FACE, &frontFace);

	static long glErrs = 0, glErrFrames = 0;
	if (scn_trace()) { GLenum e0 = glGetError(); if (e0 != GL_NO_ERROR) { glErrs++; if (glErrs <= 3) fprintf(stderr, "[scenery] GL error 0x%x pending BEFORE the pass (the game's)\n", e0); } }
	const int timing = scn_trace() && g.GenQueries && s_q[0];
	const int qi = (int)(s_frames & 1);
	if (timing && !s_qPending[qi]) { g.BeginQuery(0x88BF , s_q[qi]); }

	if (cVA) glDisableClientState(GL_VERTEX_ARRAY); if (cCA) glDisableClientState(GL_COLOR_ARRAY);
	if (cTA) glDisableClientState(GL_TEXTURE_COORD_ARRAY); if (cFA) glDisableClientState(GL_FOG_COORD_ARRAY);
	if (cSA) glDisableClientState(GL_SECONDARY_COLOR_ARRAY); if (cNA) glDisableClientState(GL_NORMAL_ARRAY);
	glEnable(GL_DEPTH_TEST); glDepthFunc(GL_LEQUAL); glDepthMask(GL_TRUE);
	glDisable(GL_BLEND); glDisable(GL_ALPHA_TEST); glDisable(GL_FOG); glDisable(GL_TEXTURE_2D);
	if (s_nocull) glDisable(GL_CULL_FACE); else { glEnable(GL_CULL_FACE); glCullFace(GL_BACK); glFrontFace(GL_CCW); }

	g.UseProgram(s_prog);
	g.Uniform3f(u_Off, 0.f, 0.f, 0.f);
	{	const float* R = st.R; const float W = (float)st.scrW, H = (float)st.scrH;
		g.Uniform3f(u_C0, R[0], R[3], R[6]); g.Uniform3f(u_C1, R[1], R[4], R[7]); g.Uniform3f(u_C2, R[2], R[5], R[8]);
		g.Uniform4f(u_Proj, st.p11 * st.sx * 2.f / W, st.p22 * st.sy * 2.f / H, st.p34, st.p44);
		g.Uniform4f(u_Clip, 2.f * st.cx / W - 1.f, 1.f - 2.f * st.cy / H, s_q33, s_q43);
		g.Uniform4f(u_Clip2, s_zf, s_usew ? 1.f : 0.f, 0.f, 0.f);
		g.Uniform3f(u_Sun, st.sun[0], st.sun[1], st.sun[2]);
		const int fogOk = st.fogOn && (st.fogMode == 3 ? st.fogEnd > st.fogStart : (st.fogMode == 1 || st.fogMode == 2));
		g.Uniform4f(u_Fog, st.fogStart, st.fogEnd, fogOk ? 1.f : 0.f, (float)st.fogMode);
		const float* fc = st.fogColor;
		g.Uniform3f(u_FogCol, fc[0], fc[1], fc[2]);
		g.Uniform3f(u_Haze, fc[0]*0.85f + 0.15f*0.86f, fc[1]*0.85f + 0.15f*0.88f, fc[2]*0.85f + 0.15f*0.90f);
		g.Uniform3f(u_Glow, fc[0]*0.4f + 0.6f*1.00f, fc[1]*0.4f + 0.6f*0.96f, fc[2]*0.4f + 0.6f*0.86f);
		g.Uniform4f(u_Cam, (float)(st.vx * 0.01), (float)(st.vy * 0.01), (float)(st.vz * 0.01), 0.f);
		const float sy = st.sun[1]; float day = 0.25f + 0.75f * fminf(fmaxf((sy + 0.05f) / 0.40f, 0.f), 1.f);
		g.Uniform4f(u_Bld, (float)s_bFull, (float)s_bPow, (float)s_bdist, (float)BGROW);
		if (u_BldG >= 0) g.Uniform1f(u_BldG, (float)s_bGrowFar);
		g.Uniform4f(u_Misc, st.fogDensity, (st.lookParts & 1) ? 1.f : 0.f, st.lookVis > 100.f ? st.lookVis : 40000.f, day);
	}
	g.BindBuffer(GL_ARRAY_BUFFER, s_vbo);
	g.EnableVertexAttribArray(0); g.EnableVertexAttribArray(1); g.EnableVertexAttribArray(2);
	g.VertexAttribPointer(0, 3, GL_FLOAT, GL_FALSE, sizeof(Vtx), (const void*)0);
	g.VertexAttribPointer(1, 3, GL_FLOAT, GL_FALSE, sizeof(Vtx), (const void*)(3 * sizeof(float)));
	g.VertexAttribPointer(2, 1, GL_FLOAT, GL_FALSE, sizeof(Vtx), (const void*)(6 * sizeof(float)));
	g.BindBuffer(GL_ARRAY_BUFFER, s_ibo);
	const size_t bytes = all.size() * sizeof(GInst);
	if (bytes > s_iboCap) { s_iboCap = bytes + bytes / 2; g.BufferData(GL_ARRAY_BUFFER, (ptrdiff_t)s_iboCap, 0, 0x88E0 ); }
	else g.BufferData(GL_ARRAY_BUFFER, (ptrdiff_t)s_iboCap, 0, 0x88E0);
	g.BufferSubData(GL_ARRAY_BUFFER, 0, (ptrdiff_t)bytes, all.data());
	g.EnableVertexAttribArray(3); g.EnableVertexAttribArray(4);
	g.VertexAttribDivisor(3, 1); g.VertexAttribDivisor(4, 1);
	for (int m = 0; m < M_COUNT; m++) {
		const size_t n = s_draw[m].size(); if (!n || !s_mesh[m].count) continue;
		const size_t o = start[m] * sizeof(GInst);
		g.VertexAttribPointer(3, 4, GL_FLOAT, GL_FALSE, sizeof(GInst), (const void*)o);
		g.VertexAttribPointer(4, 4, GL_FLOAT, GL_FALSE, sizeof(GInst), (const void*)(o + 4 * sizeof(float)));
		if (m == M_BOX && !s_nocull) glDisable(GL_CULL_FACE);
		g.DrawArraysInstanced(GL_TRIANGLES, s_mesh[m].first, s_mesh[m].count, (GLsizei)n);
		if (m == M_BOX && !s_nocull) glEnable(GL_CULL_FACE);
	}
	for (const BDraw& bd : s_bdraw) {
		Block& b = *bd.b;
		if (b.vboN != (int)b.bld.size()) {
			static std::vector<GInst> tmp; tmp.resize(b.bld.size());
			for (size_t i = 0; i < b.bld.size(); i++) { const Inst& q = b.bld[i];
				GInst gi = { { q.du, q.y, q.dv, q.yaw }, { q.sxz, q.sy, q.sz, q.kind } }; tmp[i] = gi; }
			if (!b.vbo) g.GenBuffers(1, &b.vbo);
			g.BindBuffer(GL_ARRAY_BUFFER, b.vbo);
			g.BufferData(GL_ARRAY_BUFFER, (ptrdiff_t)(tmp.size() * sizeof(GInst)), tmp.data(), 0x88E4 );
			b.vboN = (int)b.bld.size();
		}
		g.BindBuffer(GL_ARRAY_BUFFER, b.vbo);
		g.Uniform3f(u_Off, bd.off[0], bd.off[1], bd.off[2]);
		size_t base = 0;
		for (int gI = 0; gI < 8; gI++) {
			const int n = bd.n[gI];
			if (n > 0) {
				const int m = (gI <= 1 && bd.far >= 1) || ((gI == 2 || gI == 6) && bd.far == 2) ? M_HOUSE_FAR : gI == 0 ? (bd.chim ? M_HOUSE_CH : M_HOUSE) : gI == 1 ? M_HOUSE : gI == 2 ? (bd.chim ? M_BLOCK_CH : M_BLOCK) : gI == 3 ? M_SPIRE : gI == 4 ? M_OAST : gI == 5 ? M_TOWER : gI == 6 ? (bd.chim ? M_FLAT_CH : M_FLAT) : M_SLAB;
				const size_t o = base * sizeof(GInst);
				g.VertexAttribPointer(3, 4, GL_FLOAT, GL_FALSE, sizeof(GInst), (const void*)o);
				g.VertexAttribPointer(4, 4, GL_FLOAT, GL_FALSE, sizeof(GInst), (const void*)(o + 4 * sizeof(float)));
				g.DrawArraysInstanced(GL_TRIANGLES, s_mesh[m].first, s_mesh[m].count, (GLsizei)n);
			}
			base += (size_t)b.grp[gI];
		}
	}
	g.Uniform3f(u_Off, 0.f, 0.f, 0.f);
	if (nlm) bob_landmarks_draw(s_nocull);
	if (naf) bob_afd_draw(&st, s_usew, s_zf, s_q33, s_q43);
	g.VertexAttribDivisor(3, 0); g.VertexAttribDivisor(4, 0);
	for (int a = 0; a < 5; a++) g.DisableVertexAttribArray((GLuint)a);
	g.BindBuffer(GL_ARRAY_BUFFER, (GLuint)prevAB);
	g.UseProgram((GLuint)prevProg);
	if (cVA) glEnableClientState(GL_VERTEX_ARRAY); else glDisableClientState(GL_VERTEX_ARRAY);
	if (cCA) glEnableClientState(GL_COLOR_ARRAY); if (cTA) glEnableClientState(GL_TEXTURE_COORD_ARRAY);
	if (cFA) glEnableClientState(GL_FOG_COORD_ARRAY); if (cSA) glEnableClientState(GL_SECONDARY_COLOR_ARRAY);
	if (cNA) glEnableClientState(GL_NORMAL_ARRAY);
	if (!eDT) glDisable(GL_DEPTH_TEST); glDepthFunc((GLenum)dFunc); glDepthMask(dMask);
	if (eBL) glEnable(GL_BLEND); if (eAT) glEnable(GL_ALPHA_TEST); if (eFG) glEnable(GL_FOG); if (eTX) glEnable(GL_TEXTURE_2D);
	if (eCF) glEnable(GL_CULL_FACE); else glDisable(GL_CULL_FACE);
	glCullFace((GLenum)cullMode); glFrontFace((GLenum)frontFace);

	if (scn_trace()) { GLenum e1 = glGetError(); if (e1 != GL_NO_ERROR) { glErrFrames++; if (glErrFrames <= 5) fprintf(stderr, "[scenery] GL error 0x%x raised BY the pass (frame %ld)\n", e1, s_frames); }
		else if ((s_frames % 300) == 0) fprintf(stderr, "[scenery] GL state: no error raised by the pass so far (%ld frames with one)\n", glErrFrames); }
	if (timing) {
		if (!s_qPending[qi]) { g.EndQuery(0x88BF); s_qPending[qi] = 1; }
		const int pj = qi ^ 1;
		if (s_qPending[pj]) { GLuint avail = 0; g.GetQueryObjectuiv(s_q[pj], 0x8867, &avail);
			if (avail) { GLuint ns = 0; g.GetQueryObjectuiv(s_q[pj], 0x8866, &ns); const double ms = ns * 1e-6;
				s_gpuMs += ms; if (ms > s_gpuMax) s_gpuMax = ms; s_gpuN++; s_qPending[pj] = 0; } }
	}
}

void parse_test(void)
{
	const char* e = getenv("BOB_SCENERY_TEST"); if (!e) return;
	char buf[1024]; snprintf(buf, sizeof buf, "%s", e);
	for (char* tok = strtok(buf, ";"); tok; tok = strtok(NULL, ";")) {
		TestBox t = { 0, 0, 20, 30, 0, 0.f };
		if (sscanf(tok, "%lf,%lf,%lf,%lf", &t.u, &t.v, &t.s, &t.h) >= 2) { s_test.push_back(t);
			fprintf(stderr, "[scenery] test box at u %.1f m, v %.1f m: side %.1f m, height %.1f m\n", t.u, t.v, t.s, t.h); }
	}
}

}

extern "C" int bob_scenery_trace_on(void) { return scn_trace(); }
extern "C" int bob_scenery_ab_suppress(void);

extern "C" int bob_scenery_hides_woods(void)
{
	if (!scn_on() || !(s_parts & PART_TREES) || s_gl < 0 || bob_scenery_ab_suppress()) return 0;
	return scn_file();
}

extern "C" void bob_scenery_exclude_buildings(double u_m, double v_m, double radius_m)
{
	Excl e = { u_m, v_m, radius_m }; s_excl.push_back(e);
	for (auto& kv : s_blocks) { const int xb = kv.first % NBLK, zb = kv.first / NBLK;
		const double cu = (xb + 0.5) * BLOCK_M - u_m, cv = (zb + 0.5) * BLOCK_M - v_m;
		if (sqrt(cu * cu + cv * cv) < radius_m + BLOCK_M) kv.second.state = 0; }
}

extern "C" int bob_scenery_hides_towns(void)
{
	if (!scn_on() || !(s_parts & PART_BUILD) || s_gl < 0 || bob_scenery_ab_suppress()) return 0;
	return scn_file() && !s_index2.empty();
}

extern "C" void bob_scenery_arm(void)
{
	static int init = 0; if (!init) { init = 1; scn_on(); parse_test(); }
	if (s_on || !s_test.empty()) s_armed = 1;
}

extern "C" void bob_scenery_endscene(int usew, float zfactor, const float* p16)
{
	if (!s_armed) return;
	BobScnState st; memset(&st, 0, sizeof st);
	if (!bob_video_scenery_state(&st) || st.inRT) return;
	s_armed = 0;
	if (st.lookFrame != st.frameNo) return;
	if (!s_on && s_test.empty()) return;
	if (bob_scenery_ab_suppress()) return;
	s_usew = usew; s_zf = zfactor; s_q33 = p16[10]; s_q43 = p16[14]; s_haveProj = 1;
	const double t0 = now_ms();
	if (!gl_init()) return;
	if (s_on) scn_file();
	s_frames++;
	collect(st);
	draw(st);
	const double ms = now_ms() - t0; s_cpuMs += ms; if (ms > s_cpuMax) s_cpuMax = ms; s_statN++;
	if (scn_trace() && (s_frames % 300) == 0) {
		long nb = 0; for (auto& kv : s_blocks) if (kv.second.state == 1) nb++;
		fprintf(stderr, "[scenery] frame %ld: %.0f instances/frame, %ld blocks with trees cached, CPU %.2f ms mean (max %.2f), "
		        "GPU %.2f ms mean (max %.2f, n=%ld), blocks built %ld (%.2f ms each, %ld rebuilt exact), ground reads %ld (%ld misses, %ld coarse); "
		        "depth rule usew=%d zFactor=%.3g _33=%.6f _43=%.3f view P11=%.3f P22=%.3f P34=%.2f P44=%.2f\n",
		        st.frameNo, s_statN ? (double)s_instSum / s_statN : 0.0, nb, s_statN ? s_cpuMs / s_statN : 0.0, s_cpuMax,
		        s_gpuN ? s_gpuMs / s_gpuN : 0.0, s_gpuMax, s_gpuN, s_buildN, s_buildN ? s_buildMs / s_buildN : 0.0, s_rebuilt,
		        s_groundCalls, s_groundMiss, s_coarseReads, s_usew, s_zf, s_q33, s_q43, st.p11, st.p22, st.p34, st.p44);
		if (s_parts & PART_BUILD) {
			float cg = 0; unsigned char ct = 0; const int cok = ground_m(st.vx * 0.01, st.vz * 0.01, &cg, &ct, 0);
			char rj[256] = ""; int o = 0; for (int k = 0; k < 32 && o < 200; k++) if (s_bRejAt[k]) o += snprintf(rj + o, sizeof rj - o, " at%d:%ld", k, s_bRejAt[k]);
			fprintf(stderr, "[scenery] buildings: %ld placed (%ld on slabs), %ld refused by the ground type%s; camera u %.0f v %.0f, %.1f m above the bare ground (%s, type %d), view R %.3f %.3f %.3f / %.3f %.3f %.3f / %.3f %.3f %.3f; street houses %ld\n",
			        s_bPlaced, s_bSlab, s_bTypeRej, rj, st.vx * 0.01, st.vz * 0.01, st.vy * 0.01 - cg, cok ? "cached" : "not cached", ct,
			        st.R[0], st.R[1], st.R[2], st.R[3], st.R[4], st.R[5], st.R[6], st.R[7], st.R[8], s_strHouses);
		}
		for (int k = 0; k < 2; k++) if (dz_n[k])
			fprintf(stderr, "[scenery] depth check (%s): %ld game vertices, %.2f %% within 1e-5, |game z - rule z| mean %.3g max %.3g\n",
			        k ? "ground" : "other 3-D", dz_n[k], 100.0 * dz_ok[k] / dz_n[k], dz_sum[k] / dz_n[k], dz_max[k]);
		s_cpuMs = s_gpuMs = s_cpuMax = s_gpuMax = 0; s_statN = s_gpuN = s_instSum = 0;
		dz_sum[0] = dz_sum[1] = dz_max[0] = dz_max[1] = 0; dz_n[0] = dz_n[1] = 0; dz_ok[0] = dz_ok[1] = 0;
		fflush(stderr);
	}
}

extern "C" void bob_scenery_depth_sample(const float* q, int land)
{
	if (!s_haveProj) return;
	const float rhw = q[3]; if (!(rhw > 1e-30f) || !(rhw < 1e30f)) return;
	const double w = 1.0 / rhw, zc = w * s_q33 + s_q43;
	const double z = s_usew ? zc * s_zf : zc / w;
	if (q[2] <= 0.f || q[2] >= 1.f) return;
	const double d = fabs(z - q[2]); const int k = land ? 1 : 0;
	dz_sum[k] += d; if (d > dz_max[k]) dz_max[k] = d; dz_n[k]++; if (d < 1e-5) dz_ok[k]++;
}

extern "C" int bob_scenery_block_trees(int xb, int zb, const float** rec)
{
	static_assert(sizeof(Inst) == 8 * sizeof(float), "Inst is 8 floats");
	auto it = s_blocks.find(zb * NBLK + xb);
	if (it == s_blocks.end() || it->second.state != 1 || it->second.inst.empty()) return 0;
	*rec = &it->second.inst[0].du; return (int)it->second.inst.size();
}

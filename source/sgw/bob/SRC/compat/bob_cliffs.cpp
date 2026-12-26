// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "bob_cliffs.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <math.h>
#include <string>
#include <vector>
#include <mutex>
#include <unordered_map>
#include <list>
#include <algorithm>

namespace {

struct Run { uint16_t j, i0, n; uint32_t off; };
struct Blk {
	int xb, zb;
	std::vector<uint32_t> row;
	std::vector<Run> runs;
	std::vector<int16_t> h;
	std::vector<uint8_t> f;
	long maxM;
	int anyTop;
	std::vector<uint8_t> face;
	std::vector<uint8_t> faceC;
};
std::vector<Blk> s_blk;
std::vector<int16_t> s_slot;
int s_on = 0;
std::once_flag s_once;

std::string beside(const char* f, const char* name)
{
	std::string p = f; size_t sl = p.rfind('/');
	return (sl == std::string::npos ? std::string() : p.substr(0, sl + 1)) + name;
}
std::string data_path(void)
{
	if (const char* f = getenv("BOB_CLIFFS_SHEER_FILE")) if (*f) return f;
	if (const char* s = getenv("BOB_SCENERY_FILE")) if (*s) return beside(s, "bobclf2.bin");
	if (const char* g = getenv("BOB_PERIOD_GROUND_FILE")) if (*g) return beside(g, "bobclf2.bin");
	return "Landscap/bobclf2.bin";
}

void load(void)
{
	const char* e = getenv("BOB_CLIFFS_SHEER");
	if (e && *e && atoi(e) == 0) { fprintf(stderr, "[cliffs] CLIFFS-1214 OFF (BOB_CLIFFS_SHEER=0): the game's own ground\n"); return; }
	const std::string path = data_path();
	FILE* fp = fopen(path.c_str(), "rb");
	if (!fp) { fprintf(stderr, "[cliffs] CLIFFS-1214 OFF: %s: cannot open\n", path.c_str()); return; }
	std::vector<uint8_t> b; { uint8_t buf[65536]; size_t r; while ((r = fread(buf, 1, sizeof buf, fp)) > 0) b.insert(b.end(), buf, buf + r); }
	fclose(fp);
	auto u16 = [&](size_t p) { return (uint32_t)b[p] | ((uint32_t)b[p + 1] << 8); };
	auto u32 = [&](size_t p) { return u16(p) | (u16(p + 2) << 16); };
	if (b.size() < 16 || memcmp(b.data(), "BOBCLF2\0", 8) != 0 || u32(8) != 1) { fprintf(stderr, "[cliffs] CLIFFS-1214 OFF: %s: not BOBCLF2 v1\n", path.c_str()); return; }
	const uint32_t n = u32(12);
	if (16 + 12ull * n > b.size()) { fprintf(stderr, "[cliffs] CLIFFS-1214 OFF: %s: short index\n", path.c_str()); return; }
	s_slot.assign(512 * 512, -1);
	size_t nv = 0, ntop = 0;
	for (uint32_t k = 0; k < n; k++) {
		const size_t ip = 16 + 12ull * k;
		Blk B; B.xb = (int16_t)u16(ip); B.zb = (int16_t)u16(ip + 2);
		size_t p = u32(ip + 4); const size_t end = p + u32(ip + 8);
		if (B.xb < 0 || B.xb >= 512 || B.zb < 0 || B.zb >= 512 || end > b.size() || p + 4 > end) { fprintf(stderr, "[cliffs] CLIFFS-1214 OFF: %s: bad block %u\n", path.c_str(), k); s_blk.clear(); return; }
		const uint32_t nr = u32(p); p += 4;
		B.maxM = -1; B.anyTop = 0;
		int lastj = -1;
		B.row.assign(258, 0);
		for (uint32_t r = 0; r < nr; r++) {
			if (p + 6 > end) { s_blk.clear(); fprintf(stderr, "[cliffs] CLIFFS-1214 OFF: %s: short block\n", path.c_str()); return; }
			Run R; R.j = (uint16_t)u16(p); R.i0 = (uint16_t)u16(p + 2); R.n = (uint16_t)u16(p + 4); p += 6;
			if (R.j > 256 || R.i0 + R.n > 257 || (int)R.j < lastj || p + 3ull * R.n > end) { s_blk.clear(); fprintf(stderr, "[cliffs] CLIFFS-1214 OFF: %s: bad run\n", path.c_str()); return; }
			lastj = R.j;
			R.off = (uint32_t)B.h.size();
			for (int q = 0; q < R.n; q++) B.h.push_back((int16_t)u16(p + 2 * q));
			p += 2 * R.n;
			for (int q = 0; q < R.n; q++) { const uint8_t fl = b[p + q]; B.f.push_back(fl);
				if (fl & 0x80) { B.anyTop = 1; ntop++; if (B.h[R.off + q] > B.maxM) B.maxM = B.h[R.off + q]; } }
			p += R.n; nv += R.n;
			B.runs.push_back(R);
		}
		size_t r = 0;
		for (int j = 0; j <= 257; j++) { while (r < B.runs.size() && B.runs[r].j < j) r++; B.row[j] = (uint32_t)r; }
		{
			static int F[257 * 257];
			for (int q = 0; q < 257 * 257; q++) F[q] = -1;
			for (const Run& R : B.runs) for (int q = 0; q < R.n; q++) F[R.j * 257 + R.i0 + q] = B.f[R.off + q];
			B.face.assign(256 * 256, 0); B.faceC.assign(64 * 64, 0);
			for (int j = 0; j < 256; j++) for (int i = 0; i < 256; i++) {
				const int c[4] = { F[j * 257 + i], F[j * 257 + i + 1], F[(j + 1) * 257 + i], F[(j + 1) * 257 + i + 1] };
				int top = 0, foot = 0, all = 1;
				for (int k = 0; k < 4; k++) { if (c[k] < 0) all = 0; else { top |= (c[k] & 0x80) != 0; foot |= (c[k] & 0x40) != 0; } }
				if (all && top && foot) { B.face[j * 256 + i] = 1; B.faceC[(j >> 2) * 64 + (i >> 2)] = 1; }
			}
		}
		s_slot[B.xb * 512 + B.zb] = (int16_t)s_blk.size();
		s_blk.push_back(std::move(B));
	}
	s_on = 1;
	fprintf(stderr, "[cliffs] CLIFFS-1214 ON: %s: %u blocks, %zu points (%zu clifftop); BOB_CLIFFS_SHEER=0 turns them off\n", path.c_str(), n, nv, ntop);
}

inline const Blk* blk(int xb, int zb)
{
	if (xb < 0 || xb >= 512 || zb < 0 || zb >= 512) return NULL;
	const int s = s_slot[xb * 512 + zb];
	return s < 0 ? NULL : &s_blk[s];
}
inline int vtx(const Blk& B, int i, int j, int* h, int* f)
{
	uint32_t lo = B.row[j], hi = B.row[j + 1];
	while (lo < hi) {
		const uint32_t mid = (lo + hi) >> 1; const Run& R = B.runs[mid];
		if (i < R.i0) hi = mid;
		else if (i >= R.i0 + R.n) lo = mid + 1;
		else { *h = B.h[R.off + (i - R.i0)]; *f = B.f[R.off + (i - R.i0)]; return 1; }
	}
	return 0;
}
inline long floordiv512(long long n) { return (long)(n >= 0 ? n / 512 : -((-n + 511) / 512)); }

inline int cell_height(const int* h, const int* f, int fx, int fz, long* m)
{
	const int t0 = (f[0] & 0x80) != 0, t1 = (f[1] & 0x80) != 0, t2 = (f[2] & 0x80) != 0, t3 = (f[3] & 0x80) != 0;
	long long N; int any;
	if (t0 == t3) {
		if (fx >= fz) { N = (long long)h[0] * 512 + (long long)(h[1] - h[0]) * fx + (long long)(h[3] - h[1]) * fz; any = t0 | t1 | t3; }
		else          { N = (long long)h[0] * 512 + (long long)(h[3] - h[2]) * fx + (long long)(h[2] - h[0]) * fz; any = t0 | t3 | t2; }
	} else {
		if (fx + fz <= 512) { N = (long long)h[0] * 512 + (long long)(h[1] - h[0]) * fx + (long long)(h[2] - h[0]) * fz; any = t0 | t1 | t2; }
		else { N = (long long)h[3] * 512 + (long long)(h[2] - h[3]) * (512 - fx) + (long long)(h[1] - h[3]) * (512 - fz); any = t3 | t2 | t1; }
	}
	if (!any) return 0;
	*m = floordiv512(N);
	return 1;
}

struct TriCache { std::unordered_map<int, std::vector<float>> map; std::list<int> lru; };
TriCache s_tc;

uint32_t hash2(uint32_t a, uint32_t b)
{
	uint32_t x = a * 374761393u + b * 668265263u + 0x9E3779B9u;
	x = (x ^ (x >> 13)) * 1274126177u; return x ^ (x >> 16);
}

void build_tris(const Blk& B, int lod, std::vector<float>& out)
{
	static int H[257 * 257], F[257 * 257];
	for (int k = 0; k < 257 * 257; k++) F[k] = -1;
	for (const Run& R : B.runs)
		for (int q = 0; q < R.n; q++) { H[R.j * 257 + R.i0 + q] = B.h[R.off + q]; F[R.j * 257 + R.i0 + q] = B.f[R.off + q]; }
	const double bx = B.xb * 131072.0, bz = B.zb * 131072.0;
	auto emit = [&](const int* ci, const int* cj, const int* hh, const int* ff) {
		const int t[3] = { (ff[0] & 0x80) != 0, (ff[1] & 0x80) != 0, (ff[2] & 0x80) != 0 };
		if (!t[0] && !t[1] && !t[2]) return;
		int kind = 0;
		{
			const double ax = (ci[1] - ci[0]) * 512.0, ay = hh[1] - hh[0], az = (cj[1] - cj[0]) * 512.0;
			const double cx = (ci[2] - ci[0]) * 512.0, cy = hh[2] - hh[0], cz = (cj[2] - cj[0]) * 512.0;
			const double nx = ay * cz - az * cy, ny = az * cx - ax * cz, nz = ax * cy - ay * cx;
			const int footAny = ((ff[0] | ff[1] | ff[2]) & 0x40) != 0;
			const int hmax = hh[0] > hh[1] ? (hh[0] > hh[2] ? hh[0] : hh[2]) : (hh[1] > hh[2] ? hh[1] : hh[2]);
			const int hmin = hh[0] < hh[1] ? (hh[0] < hh[2] ? hh[0] : hh[2]) : (hh[1] < hh[2] ? hh[1] : hh[2]);
			kind = (nx * nx + nz * nz) > 0.69 * ny * ny && (footAny || (t[0] && t[1] && t[2]) || hmax - hmin >= 1200);
		}
		out.push_back((float)kind);
		double ox = 0, oz = 0; int nt = 0;
		for (int k = 0; k < 3; k++) if (t[k]) { const double a = (ff[k] & 63) * (2 * M_PI / 64); ox -= sin(a); oz -= cos(a); nt++; }
		double ol = sqrt(ox * ox + oz * oz); if (ol < 1e-6) { ox = 0; oz = -1; ol = 1; } ox /= ol; oz /= ol;
		double gx, gy, gz;
		{	const double ax = (ci[1] - ci[0]) * 512.0, ay = hh[1] - hh[0], az = (cj[1] - cj[0]) * 512.0;
			const double cx = (ci[2] - ci[0]) * 512.0, cy = hh[2] - hh[0], cz = (cj[2] - cj[0]) * 512.0;
			gx = ay * cz - az * cy; gy = az * cx - ax * cz; gz = ax * cy - ay * cx;
			const double l = sqrt(gx * gx + gy * gy + gz * gz); if (l > 0) { gx /= l; gy /= l; gz /= l; } if (gy < 0) { gx = -gx; gy = -gy; gz = -gz; } }
		const double tx = -oz, tz = ox;
		double u[3], umin = 1e30;
		for (int k = 0; k < 3; k++) { u[k] = ((bx + ci[k] * 512.0) * tx + (bz + cj[k] * 512.0) * tz) / 25.0; if (u[k] < umin) umin = u[k]; }
		const double seg = floor(((u[0] + u[1] + u[2]) / 3.0) / 92.0);
		const double uoff = (double)(hash2((uint32_t)(int64_t)seg, 0xC11Fu) & 255);
		for (int k = 0; k < 3; k++) u[k] += uoff;
		umin += uoff;
		const double ubase = floor(umin / 256.0) * 256.0;
		for (int k = 0; k < 3; k++) {
			out.push_back((float)(ci[k] * 512)); out.push_back((float)hh[k]); out.push_back((float)(cj[k] * 512));
			if (kind) {
				const double fl = ((hash2((uint32_t)(B.xb * 256 + ci[k]) ^ (uint32_t)(B.zb * 256 + cj[k]) * 7919u, 77) & 1023) / 1023.0 - 0.5) * 0.9;
				const double c = cos(fl), s = sin(fl);
				double nx = ox * c - oz * s, nz = ox * s + oz * c, ny = 0.30; const double l = sqrt(nx * nx + ny * ny + nz * nz);
				out.push_back((float)(nx / l)); out.push_back((float)(ny / l)); out.push_back((float)(nz / l));
				out.push_back((float)(u[k] - ubase));
				double v = (16000.0 - hh[k]) / 31.25; if (v < 0) v = 0; if (v > 511) v = 511;
				out.push_back((float)v);
			} else {
				out.push_back((float)gx); out.push_back((float)gy); out.push_back((float)gz);
				out.push_back((float)ci[k]); out.push_back((float)(256 - cj[k]));
			}
		}
	};
	static const double TOL[4] = { 6.0, 100.0, 300.0, 600.0 };
	static uint8_t done[256 * 256];
	memset(done, 0, sizeof done);
	const double tol = TOL[lod < 0 ? 0 : lod > 3 ? 3 : lod];
	auto alltop = [&](int k) { return F[k] >= 0 && (F[k] & 0xC0) == 0x80; };
	auto planar = [&](int i0, int j0, int w, int h) {
		const double a = H[j0 * 257 + i0], b = H[j0 * 257 + i0 + w], c = H[(j0 + h) * 257 + i0], d = H[(j0 + h) * 257 + i0 + w];
		for (int jj = j0; jj <= j0 + h; jj++)
			for (int ii = i0; ii <= i0 + w; ii++) {
				const double fx = (ii - i0) / (double)w, fz = (jj - j0) / (double)h;
				const double pl = fx >= fz ? a + (b - a) * fx + (d - b) * fz : a + (d - c) * fx + (c - a) * fz;
				if (fabs(H[jj * 257 + ii] - pl) > tol) return false;
				if (ii < i0 + w && jj < j0 + h) {
					const double cx = (ii + 0.5 - i0) / (double)w, cz = (jj + 0.5 - j0) / (double)h;
					const double pc = cx >= cz ? a + (b - a) * cx + (d - b) * cz : a + (d - c) * cx + (c - a) * cz;
					if (fabs(0.5 * (H[jj * 257 + ii] + H[(jj + 1) * 257 + ii + 1]) - pc) > tol) return false; }
			}
		return true; };
	auto cellok = [&](int ii, int jj) { return !done[jj * 256 + ii] && alltop(jj * 257 + ii) && alltop(jj * 257 + ii + 1) && alltop((jj + 1) * 257 + ii) && alltop((jj + 1) * 257 + ii + 1); };
	static uint8_t nearFace[256 * 256];
	if (lod >= 2) {
		memset(nearFace, 0, sizeof nearFace);
		for (int jj = 0; jj < 256; jj++) for (int ii = 0; ii < 256; ii++) {
			const int k = jj * 257 + ii;
			if (F[k] < 0 || F[k + 1] < 0 || F[k + 257] < 0 || F[k + 258] < 0) continue;
			if (!((F[k] | F[k + 1] | F[k + 257] | F[k + 258]) & 0x40)) continue;
			for (int dj = -2; dj <= 2; dj++) for (int di = -2; di <= 2; di++) {
				const int a = ii + di, c = jj + dj; if (a >= 0 && a < 256 && c >= 0 && c < 256) nearFace[c * 256 + a] = 1; } }
		for (int q = 0; q < 256 * 256; q++) if (!nearFace[q]) done[q] = 1;
	}
	if (lod >= 1) {
		auto isTop = [&](int ii, int jj) { const int k = jj * 257 + ii; return F[k] >= 0 && (F[k] & 0x80) != 0; };
		auto isLow = [&](int ii, int jj) { const int k = jj * 257 + ii; return F[k] >= 0 && (F[k] & 0x80) == 0; };
		for (int dir = 0; dir < 4; dir++)
			for (int a = 0; a < 256; a++)
				for (int b0 = 0; b0 < 256; b0++) {
					auto cellIJ = [&](int bb, int* ii, int* jj) { if (dir < 2) { *ii = bb; *jj = a; } else { *ii = a; *jj = bb; } };
					auto faceCell = [&](int bb) { int ii, jj; cellIJ(bb, &ii, &jj); if (done[jj * 256 + ii]) return false;
						switch (dir) {
						case 0: return isLow(ii, jj) && isLow(ii + 1, jj) && isTop(ii, jj + 1) && isTop(ii + 1, jj + 1);
						case 1: return isTop(ii, jj) && isTop(ii + 1, jj) && isLow(ii, jj + 1) && isLow(ii + 1, jj + 1);
						case 2: return isLow(ii, jj) && isLow(ii, jj + 1) && isTop(ii + 1, jj) && isTop(ii + 1, jj + 1);
						default: return isTop(ii, jj) && isTop(ii, jj + 1) && isLow(ii + 1, jj) && isLow(ii + 1, jj + 1); } };
					if (!faceCell(b0)) continue;
					auto pt = [&](int bb, int side) { int ii, jj; cellIJ(bb, &ii, &jj);
						if (dir < 2) return H[(jj + side) * 257 + ii]; return H[jj * 257 + ii + side]; };
					int n = 1;
					while (b0 + n < 256 && n < 64 && faceCell(b0 + n)) {
						bool ok = true;
						for (int side = 0; side < 2 && ok; side++) {
							const double h0 = pt(b0, side), h1 = pt(b0 + n + 1, side);
							for (int t = 1; t <= n && ok; t++) if (fabs(pt(b0 + t, side) - (h0 + (h1 - h0) * t / (n + 1.0))) > tol) ok = false; }
						if (!ok) break;
						n++;
					}
					if (n < 2) continue;
					int i0, j0; cellIJ(b0, &i0, &j0);
					for (int t = 0; t < n; t++) { int ii, jj; cellIJ(b0 + t, &ii, &jj); done[jj * 256 + ii] = 1; }
					const int iw = dir < 2 ? n : 1, jh = dir < 2 ? 1 : n;
					const int I[4] = { i0, i0 + iw, i0, i0 + iw }, J[4] = { j0, j0, j0 + jh, j0 + jh };
					int hh[4], ff[4];
					for (int c = 0; c < 4; c++) { const int k = J[c] * 257 + I[c]; hh[c] = H[k]; ff[c] = F[k]; }
					const int t0 = (ff[0] & 0x80) != 0, t3 = (ff[3] & 0x80) != 0;
					auto tri = [&](int x, int y, int z) { const int ci[3] = { I[x], I[y], I[z] }, cj[3] = { J[x], J[y], J[z] };
						const int h3[3] = { hh[x], hh[y], hh[z] }, f3[3] = { ff[x], ff[y], ff[z] }; emit(ci, cj, h3, f3); };
					if (t0 == t3) { tri(0, 1, 3); tri(0, 3, 2); } else { tri(2, 0, 1); tri(2, 1, 3); }
				}
	}
	for (int j0 = 0; j0 < 256; j0++)
		for (int i0 = 0; i0 < 256; i0++) {
			if (!cellok(i0, j0)) continue;
			int w = 1;
			while (i0 + w < 256 && w < 128 && cellok(i0 + w, j0) && planar(i0, j0, w + 1, 1)) w++;
			int h = 1;
			for (;;) {
				if (j0 + h >= 256 || h >= 128) break;
				bool rowok = true;
				for (int ii = i0; ii < i0 + w && rowok; ii++) rowok = cellok(ii, j0 + h);
				if (!rowok || !planar(i0, j0, w, h + 1)) break;
				h++;
			}
			if (w == 1 && h == 1) continue;
			for (int jj = j0; jj < j0 + h; jj++) for (int ii = i0; ii < i0 + w; ii++) done[jj * 256 + ii] = 1;
			const int I[4] = { i0, i0 + w, i0, i0 + w }, J[4] = { j0, j0, j0 + h, j0 + h };
			const int kk[4] = { j0 * 257 + i0, j0 * 257 + i0 + w, (j0 + h) * 257 + i0, (j0 + h) * 257 + i0 + w };
			const int hh[4] = { H[kk[0]], H[kk[1]], H[kk[2]], H[kk[3]] }, ff[4] = { F[kk[0]], F[kk[1]], F[kk[2]], F[kk[3]] };
			{ const int ci[3] = { I[0], I[1], I[3] }, cj[3] = { J[0], J[1], J[3] }, h3[3] = { hh[0], hh[1], hh[3] }, f3[3] = { ff[0], ff[1], ff[3] }; emit(ci, cj, h3, f3); }
			{ const int ci[3] = { I[0], I[3], I[2] }, cj[3] = { J[0], J[3], J[2] }, h3[3] = { hh[0], hh[3], hh[2] }, f3[3] = { ff[0], ff[3], ff[2] }; emit(ci, cj, h3, f3); }
		}
	for (int j = 0; j < 256; j++)
		for (int i = 0; i < 256; i++) {
			const int k0 = j * 257 + i, k1 = k0 + 1, k2 = k0 + 257, k3 = k2 + 1;
			if (done[j * 256 + i]) continue;
			if (F[k0] < 0 || F[k1] < 0 || F[k2] < 0 || F[k3] < 0) continue;
			if (!((F[k0] | F[k1] | F[k2] | F[k3]) & 0x80)) continue;
			if (lod >= 1 && !((F[k0] | F[k1] | F[k2] | F[k3]) & 0x40) && (!(F[k0] & 0x80) || !(F[k1] & 0x80) || !(F[k2] & 0x80) || !(F[k3] & 0x80))) {
				const int mx = std::max(std::max(H[k0], H[k1]), std::max(H[k2], H[k3])), mn = std::min(std::min(H[k0], H[k1]), std::min(H[k2], H[k3]));
				if (mx - mn < 1200) continue; }
			const int I[4] = { i, i + 1, i, i + 1 }, J[4] = { j, j, j + 1, j + 1 };
			const int hh[4] = { H[k0], H[k1], H[k2], H[k3] }, ff[4] = { F[k0], F[k1], F[k2], F[k3] };
			const int t0 = (ff[0] & 0x80) != 0, t3 = (ff[3] & 0x80) != 0;
			auto tri = [&](int a, int b, int c) { const int ci[3] = { I[a], I[b], I[c] }, cj[3] = { J[a], J[b], J[c] };
				const int h3[3] = { hh[a], hh[b], hh[c] }, f3[3] = { ff[a], ff[b], ff[c] }; emit(ci, cj, h3, f3); };
			if (t0 == t3) { tri(0, 1, 3); tri(0, 3, 2); }
			else { tri(2, 0, 1); tri(2, 1, 3); }
		}
}

}

extern "C" int bob_cliffs_on(void)
{
	std::call_once(s_once, load);
	return s_on;
}

extern "C" int bob_cliffs_height_cm(long x_cm, long z_cm, long* m_cm)
{
	if (!bob_cliffs_on() || x_cm < 0 || z_cm < 0) return 0;
	const Blk* B = blk((int)(x_cm >> 17), (int)(z_cm >> 17));
	if (!B || !B->anyTop) return 0;
	const int lx = (int)(x_cm & 0x1FFFF), lz = (int)(z_cm & 0x1FFFF);
	const int i = lx >> 9, j = lz >> 9, fx = lx & 511, fz = lz & 511;
	int h[4], f[4];
	if (!vtx(*B, i, j, &h[0], &f[0]) || !vtx(*B, i + 1, j, &h[1], &f[1]) || !vtx(*B, i, j + 1, &h[2], &f[2]) || !vtx(*B, i + 1, j + 1, &h[3], &f[3])) return 0;
	return cell_height(h, f, fx, fz, m_cm);
}

extern "C" long bob_cliffs_block_max_cm(int xb, int zb)
{
	if (!bob_cliffs_on()) return -1;
	const Blk* B = blk(xb, zb);
	return B ? B->maxM : -1;
}

extern "C" long bob_cliffs_ground_cm(long x_cm, long z_cm, long g_cm)
{
	long m;
	if (bob_cliffs_height_cm(x_cm, z_cm, &m) && m > g_cm) return m;
	return g_cm;
}

extern "C" int bob_cliffs_face_near(long x_cm, long z_cm, long r_cm)
{
	if (!bob_cliffs_on()) return 0;
	const int sh = r_cm >= 2048 ? 11 : 9;
	for (long z = ((z_cm - r_cm) >> sh) << sh; z <= z_cm + r_cm; z += 1L << sh)
		for (long x = ((x_cm - r_cm) >> sh) << sh; x <= x_cm + r_cm; x += 1L << sh) {
			if (x < 0 || z < 0) continue;
			const Blk* B = blk((int)(x >> 17), (int)(z >> 17));
			if (!B || !B->anyTop) continue;
			if (sh == 9) { if (B->face[((z & 0x1FFFF) >> 9) * 256 + ((x & 0x1FFFF) >> 9)]) return 1; }
			else if (B->faceC[((z & 0x1FFFF) >> 11) * 64 + ((x & 0x1FFFF) >> 11)]) return 1;
		}
	return 0;
}

extern "C" int bob_cliffs_block_has(int xb, int zb)
{
	if (!bob_cliffs_on()) return 0;
	const Blk* B = blk(xb, zb);
	return B && B->anyTop;
}

extern "C" int bob_cliffs_block_tris(int xb, int zb, int lod, const float** tri)
{
	static int draw = -1; if (draw < 0) { const char* e = getenv("BOB_CLIFFS_SHEER_DRAW"); draw = (e && *e && atoi(e) == 0) ? 0 : 1; }
	if (!draw || !bob_cliffs_on()) return 0;
	const Blk* B = blk(xb, zb);
	if (!B || !B->anyTop) return 0;
	const int key = (xb * 512 + zb) * 4 + (lod & 3);
	auto it = s_tc.map.find(key);
	if (it == s_tc.map.end()) {
		if (s_tc.map.size() >= 256) { s_tc.map.erase(s_tc.lru.back()); s_tc.lru.pop_back(); }
		std::vector<float> v; build_tris(*B, lod & 3, v);
		it = s_tc.map.emplace(key, std::move(v)).first;
		s_tc.lru.push_front(key);
	} else { s_tc.lru.remove(key); s_tc.lru.push_front(key); }
	*tri = it->second.data();
	return (int)(it->second.size() / CLIFF_TRI_FLOATS);
}

extern "C" void bob_cliffs_selftest(int npb, long* nIn, long* nMis, long* worstCm)
{
	*nIn = *nMis = *worstCm = 0;
	if (!bob_cliffs_on()) return;
	uint64_t r = 0x9E3779B97F4A7C15ull;
	long worst[4] = { 0, 0, 0, 0 }, mis[4] = { 0, 0, 0, 0 };
	for (const Blk& B : s_blk) {
		if (!B.anyTop) continue;
		for (int lod = 0; lod < 4; lod++) {
			std::vector<float> v; build_tris(B, lod, v);
			const int n = (int)(v.size() / CLIFF_TRI_FLOATS);
			for (int k = 0; k < npb; k++) {
				r = r * 6364136223846793005ull + 1442695040888963407ull;
				const long lx = (long)((r >> 20) % 131072), lz = (long)((r >> 40) % 131072);
				long m; const int def = bob_cliffs_height_cm(B.xb * 131072L + lx, B.zb * 131072L + lz, &m);
				int got = 0; double best = 0;
				for (int t = 0; t < n && !got; t++) {
					const float* T = &v[(size_t)t * CLIFF_TRI_FLOATS];
					const double x0 = T[1], z0 = T[3], x1 = T[9], z1 = T[11], x2 = T[17], z2 = T[19];
					const double d = (x1 - x0) * (z2 - z0) - (x2 - x0) * (z1 - z0);
					if (fabs(d) < 1e-9) continue;
					const double a = ((x1 - lx) * (z2 - lz) - (x2 - lx) * (z1 - lz)) / d, b = ((x2 - lx) * (z0 - lz) - (x0 - lx) * (z2 - lz)) / d, c = 1 - a - b;
					if (a < -1e-9 || b < -1e-9 || c < -1e-9) continue;
					got = 1; best = a * T[2] + b * T[10] + c * T[18];
				}
				if (lod == 0) { if (def) (*nIn)++; }
				if (got != def) { mis[lod]++; continue; }
				if (def) { const long e = (long)fabs(best - m); if (e > worst[lod]) worst[lod] = e; }
			}
		}
	}
	fprintf(stderr, "[cliffs] selftest: %d points per block, %ld inside the surface; drawn v simulation: lod 0..3 coverage mismatches %ld %ld %ld %ld, worst height difference %ld %ld %ld %ld cm\n",
	        npb, *nIn, mis[0], mis[1], mis[2], mis[3], worst[0], worst[1], worst[2], worst[3]);
	*nMis = mis[0]; *worstCm = worst[0];
}

extern "C" void bob_cliffs_count(int ntri)
{
	static int tr = -1; if (tr < 0) tr = getenv("BOB_TRACE_CLIFFS") ? 1 : 0;
	if (!tr) return;
	static long acc = 0, calls = 0, frames = 0;
	if (ntri < 0) { if (++frames % 300 == 0) { fprintf(stderr, "[cliffs] %ld triangles in %ld tiles per frame (mean of 300)\n", acc / 300, calls / 300); acc = calls = 0; } return; }
	acc += ntri; calls++;
}

extern "C" void bob_cliffs_chalk_image(unsigned char* body, unsigned char* pal)
{
	for (int k = 0; k < 192; k++) {
		const double t = k / 191.0;
		pal[3 * k] = (unsigned char)(104 + t * (252 - 104)); pal[3 * k + 1] = (unsigned char)(104 + t * (251 - 104)); pal[3 * k + 2] = (unsigned char)(96 + t * (243 - 96));
	}
	for (int k = 0; k < 64; k++) {
		const double t = k / 63.0;
		pal[3 * (192 + k)] = (unsigned char)(64 + t * (176 - 64)); pal[3 * (192 + k) + 1] = (unsigned char)(74 + t * (176 - 74)); pal[3 * (192 + k) + 2] = (unsigned char)(54 + t * (160 - 54));
	}
	const double TW = 2 * M_PI / 64.0;
	auto pn = [](double um, int cells, uint32_t seed) {
		const double x = um / 64.0 * cells; const double f = floor(x); const double t = x - f; const double s = t * t * (3 - 2 * t);
		const int a = ((int)f % cells + cells) % cells, b = (a + 1) % cells;
		const double va = (hash2((uint32_t)a, seed) & 65535) / 65535.0, vb = (hash2((uint32_t)b, seed) & 65535) / 65535.0; return va + (vb - va) * s; };
	auto vn = [](double x, uint32_t seed) { const double f = floor(x); const double t = x - f; const double s = t * t * (3 - 2 * t);
		const double a = (hash2((uint32_t)(int64_t)f, seed) & 65535) / 65535.0, b = (hash2((uint32_t)((int64_t)f + 1), seed) & 65535) / 65535.0; return a + (b - a) * s; };
	for (int y = 0; y < CLIFF_IMG_H; y++) {
		const double h = (CLIFF_IMG_H - 1 - y + 0.5) * 0.3125;
		for (int x = 0; x < CLIFF_IMG_W; x++) {
			const double um = x * 0.25;
			const double hw = h + 0.7 * sin(um * TW * 2 + 1.3) + 0.35 * sin(um * TW * 5 + 0.4) + 0.5 * (pn(um, 16, 3) - 0.5);
			const int band = (int)floor(hw / 2.9);
			double L = 0.92 + 0.035 * (vn(hw / 2.9, 11) - 0.5) * 2;
			for (int bb = band - 1; bb <= band + 1; bb++) {
				const uint32_t hb = hash2((uint32_t)bb, 21);
				const double strength = (hb & 3) == 0 ? 0.34 : (hb & 7) == 1 ? 0.18 : 0.0;
				if (strength <= 0) continue;
				const double lineH = bb * 2.9 + 0.4 * (((hb >> 8) & 255) / 255.0);
				const double d = fabs(hw - lineH);
				const double brk = pn(um + bb * 7.0, 64, hb) > 0.25 ? 1.0 : 0.35;
				if (d < 0.30) L *= 1.0 - strength * brk * (1.0 - d / 0.30);
			}
			const double g1 = pn(um, 24, 41), g2 = pn(um, 48, 43), g3 = pn(um, 11, 47);
			double fl = (g1 - 0.5) * 0.10 + (g2 - 0.5) * 0.06 + (g3 - 0.5) * 0.08;
			L *= 1.0 + fl;
			const double stain = pn(um, 6, 51);
			const double fresh = pn(um, 9, 53);
			const double sh = vn(h / 23.0 + stain * 3, 55);
			L *= 1.0 - 0.16 * (stain > 0.5 ? (stain - 0.5) / 0.5 : 0) * sh;
			L *= 1.0 + 0.04 * (fresh > 0.6 ? (fresh - 0.6) / 0.4 : 0);
			L *= 1.0 + 0.035 * (pn(um, 128, 31) - 0.5) * 2;
			{ const double rn = pn(um, 40, 33); if (rn > 0.62) L *= 1.0 - 0.12 * (rn - 0.62) / 0.38 * (0.5 + 0.5 * vn(h / 9.0 + um * 0.1, 35)); }
			{ const uint32_t hp = hash2((uint32_t)x, (uint32_t)y * 31u + 5u); L *= 0.975 + 0.05 * ((hp & 255) / 255.0); if (((hp >> 8) & 63) == 0) L *= 0.86; }
			int idx;
			const double footTop = 3.4 + 0.9 * sin(um * TW * 3 + 0.5) + 0.5 * sin(um * TW * 11) + 0.6 * (pn(um, 32, 61) - 0.5);
			if (h < footTop) {
				double t = h / footTop; t = 0.20 + 0.75 * t * t + 0.12 * (g1 - 0.5);
				idx = 192 + (int)(63.0 * (t < 0 ? 0 : t > 1 ? 1 : t));
			} else {
				double t = (L - 0.50) / (1.0 - 0.50);
				if (h < footTop + 3.0) t *= 0.82 + 0.18 * (h - footTop) / 3.0;
				if (h < footTop + 9.0) t *= 0.93 + 0.07 * (h - footTop) / 9.0;
				idx = (int)(191.0 * (t < 0 ? 0 : t > 1 ? 1 : t));
			}
			body[y * CLIFF_IMG_W + x] = (unsigned char)idx;
		}
	}
}

// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "bob_airfield_dress.h"
#include "bob_scenery.h"
#include <SDL.h>
#include <SDL_opengl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <math.h>
#include <time.h>
#include <vector>
#include <string>

extern "C" int bob_coarse_ground_cm(long x_cm, long z_cm);

namespace {

const int DEFAULT_ON = 1;
int s_on = -1, s_parts = 3, s_trace = 0;
double s_dist = 1500.0, s_odist = 4000.0;
enum { PART_TUFTS = 1, PART_OBJS = 2, PART_LONG = 4, PART_STRIPE = 8 };
double s_sdist2 = 700.0 * 700.0;
int s_aa = 1;
double s_ldist2 = 350.0 * 350.0;
int afd_on(void)
{
	if (s_on < 0) {
		const char* e = getenv("BOB_PERIOD_AIRFIELD");
		s_on = e ? (atoi(e) != 0) : DEFAULT_ON;
		const char* p = getenv("BOB_PERIOD_AIRFIELD_PARTS"); if (!p) p = "togs";
		s_parts = (strchr(p, 't') ? PART_TUFTS : 0) | (strchr(p, 'o') ? PART_OBJS : 0) | (strchr(p, 'g') && strchr(p, 't') ? PART_LONG : 0)
		          | (strchr(p, 's') && strchr(p, 't') ? PART_STRIPE : 0);
		const char* aa = getenv("BOB_PERIOD_AA"); s_aa = aa ? (atoi(aa) != 0) : 1;
		const char* ld = getenv("BOB_PERIOD_AIRFIELD_LDIST"); if (ld && atof(ld) > 10.0) s_ldist2 = atof(ld) * atof(ld);
		const char* d = getenv("BOB_PERIOD_AIRFIELD_DIST"); if (d && atof(d) > 50.0) s_dist = atof(d);
		const char* t = getenv("BOB_TRACE_AIRFIELD"); s_trace = (t && *t && *t != '0') ? 1 : 0;
		fprintf(stderr, "[airfield] AIRFIELD-LOOK-1 %s (tufts=%d objects=%d long grass=%d, tufts to %.0f m)%s\n", s_on ? "ON" : "OFF",
		        (s_parts & PART_TUFTS) ? 1 : 0, (s_parts & PART_OBJS) ? 1 : 0, (s_parts & PART_LONG) ? 1 : 0, s_dist, s_on ? "; BOB_PERIOD_AIRFIELD=0 turns it off" : "");
	}
	return s_on;
}

struct FieldRec { float u0, v0; int w, h; float cu, cv, rad; uint32_t nset; std::vector<unsigned char> mask; };
struct ObjRec { int kind, field; float u, v, heading, length, width, height; uint32_t var; };
struct Inst { float u, v, y, yaw, sx, sy, sz, kind; };
struct Field {
	FieldRec r;
	int state = 0;
	int coarse = 0;
	long lastUsed = 0;
	int buildRow = 0;
	std::vector<float> node;
	int nw = 0, nh = 0;
	std::vector<Inst> tufts, next, objs;
	int rebuilds = 0;
	std::vector<int> objIdx;
};
const int NODE = 4;
std::vector<Field> s_fields;
std::vector<ObjRec> s_objs;
float s_cell = 5.12f;
int s_fileState = 0;
uint32_t rd32(const unsigned char* p) { return p[0] | (p[1] << 8) | (p[2] << 16) | ((uint32_t)p[3] << 24); }
uint16_t rd16(const unsigned char* p) { return (uint16_t)(p[0] | (p[1] << 8)); }
float rdf(const unsigned char* p) { uint32_t x = rd32(p); float f; memcpy(&f, &x, 4); return f; }
int afd_file(void)
{
	if (s_fileState) return s_fileState > 0;
	s_fileState = -1;
	std::string path;
	if (const char* f = getenv("BOB_PERIOD_AIRFIELD_FILE")) path = f;
	else if (const char* g = getenv("BOB_PERIOD_GROUND_FILE")) { path = g; size_t sl = path.rfind('/'); path = (sl == std::string::npos ? std::string() : path.substr(0, sl + 1)) + "bobafd1.bin"; }
	else path = "Landscap/bobafd1.bin";
	FILE* fp = fopen(path.c_str(), "rb");
	if (!fp) { fprintf(stderr, "[airfield] %s: cannot open -- no airfield dressing\n", path.c_str()); return 0; }
	std::vector<unsigned char> b;
	{ unsigned char buf[65536]; size_t n; while ((n = fread(buf, 1, sizeof buf, fp)) > 0) b.insert(b.end(), buf, buf + n); }
	fclose(fp);
	if (b.size() < 64 || memcmp(b.data(), "BOBAFD1\0", 8) != 0 || rd32(&b[8]) != 1) {
		fprintf(stderr, "[airfield] %s: not a BOBAFD1 v1 file -- no airfield dressing\n", path.c_str()); return 0; }
	const uint32_t nf = rd32(&b[12]), foff = rd32(&b[16]), no = rd32(&b[20]), ooff = rd32(&b[24]);
	s_cell = rdf(&b[32]);
	if (nf > 4096 || no > 100000 || (size_t)foff + nf * 40ull > b.size() || (size_t)ooff + no * 36ull > b.size() || !(s_cell > 1.f && s_cell < 50.f)) {
		fprintf(stderr, "[airfield] %s: bad header -- no airfield dressing\n", path.c_str()); return 0; }
	long cells = 0;
	for (uint32_t i = 0; i < nf; i++) {
		const unsigned char* p = &b[foff + 40 * i];
		Field f; FieldRec& r = f.r;
		r.u0 = rdf(p); r.v0 = rdf(p + 4); r.w = rd16(p + 8); r.h = rd16(p + 10);
		const uint32_t mo = rd32(p + 12), ml = rd32(p + 16);
		r.cu = rdf(p + 20); r.cv = rdf(p + 24); r.rad = rdf(p + 28); r.nset = rd32(p + 32);
		if ((size_t)mo + ml > b.size()) { fprintf(stderr, "[airfield] %s: field %u mask out of range\n", path.c_str(), i); return 0; }
		r.mask.assign((size_t)r.w * r.h, 0);
		size_t k = 0; uint32_t set = 0;
		for (uint32_t q = 0; q < ml && k < r.mask.size(); q++) {
			const unsigned char x = b[mo + q]; const int run = (x & 127) + 1, val = x >> 7;
			for (int j = 0; j < run && k < r.mask.size(); j++) { r.mask[k++] = (unsigned char)val; set += val; } }
		if (k != r.mask.size() || set != r.nset) { fprintf(stderr, "[airfield] %s: field %u mask check failed (%zu/%zu cells, %u/%u set)\n",
			path.c_str(), i, k, r.mask.size(), set, r.nset); return 0; }
		cells += set;
		s_fields.push_back(f);
	}
	for (uint32_t i = 0; i < no; i++) {
		const unsigned char* p = &b[ooff + 36 * i];
		ObjRec o; o.kind = rd16(p); o.field = rd16(p + 2); o.u = rdf(p + 4); o.v = rdf(p + 8); o.heading = rdf(p + 12);
		o.length = rdf(p + 16); o.width = rdf(p + 20); o.height = rdf(p + 24); o.var = rd32(p + 28);
		if (o.field < (int)s_fields.size()) { s_fields[o.field].objIdx.push_back((int)s_objs.size()); s_objs.push_back(o); }
	}
	s_fileState = 1;
	fprintf(stderr, "[airfield] %s: %zu airfields, %ld tuft cells, %zu objects\n", path.c_str(), s_fields.size(), cells, s_objs.size());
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

double now_ms(void) { struct timespec t; clock_gettime(CLOCK_MONOTONIC, &t); return t.tv_sec * 1000.0 + t.tv_nsec * 1e-6; }

long s_groundCalls = 0, s_groundMiss = 0;
int ground_m(double u, double v, float* y, int* coarse)
{
	long a = 0; unsigned char t = 0; s_groundCalls++;
	if (bob_scenery_ground_cm((long)floor(u * 100.0), (long)floor(v * 100.0), &a, &t) >= 1) { *y = (float)(a * 0.01); return 1; }
	const int c = bob_coarse_ground_cm((long)floor(u * 100.0), (long)floor(v * 100.0));
	if (c >= 0) { *y = (float)(c * 0.01); *coarse = 1; return 1; }
	s_groundMiss++; return 0;
}
float node_y(Field& f, int ni, int nj)
{
	if (ni < 0) ni = 0; if (nj < 0) nj = 0; if (ni >= f.nw) ni = f.nw - 1; if (nj >= f.nh) nj = f.nh - 1;
	float& y = f.node[(size_t)nj * f.nw + ni];
	if (y < -1e29f) { float g; if (!ground_m(f.r.u0 + ni * NODE * s_cell, f.r.v0 + nj * NODE * s_cell, &g, &f.coarse)) g = 0.f; y = g; }
	return y;
}
float field_ground(Field& f, double du, double dv)
{
	const double x = du / (NODE * s_cell), z = dv / (NODE * s_cell);
	const int i = (int)floor(x), j = (int)floor(z); const float a = (float)(x - i), c = (float)(z - j);
	const float y00 = node_y(f, i, j), y10 = node_y(f, i + 1, j), y01 = node_y(f, i, j + 1), y11 = node_y(f, i + 1, j + 1);
	return (y00 * (1 - a) + y10 * a) * (1 - c) + (y01 * (1 - a) + y11 * a) * c;
}

void build_objects(Field& f)
{
	f.objs.clear();
	static int s_allTrees = -1; if (s_allTrees < 0) { const char* e = getenv("BOB_PERIOD_AIRFIELD_TREELINE"); s_allTrees = (e && *e == '1') ? 1 : 0; }
	for (int k : f.objIdx) {
		const ObjRec& o = s_objs[k];
		if (o.kind == 30 && !s_allTrees && f.r.w > 1) {
			const int ci = (int)floor((o.u - f.r.u0) / s_cell), cj = (int)floor((o.v - f.r.v0) / s_cell), R = (int)ceil(25.0 / s_cell);
			int grass = 0;
			for (int j = cj - R; j <= cj + R && !grass; j++) for (int i = ci - R; i <= ci + R; i++)
				if (i >= 0 && j >= 0 && i < f.r.w && j < f.r.h && f.r.mask[(size_t)j * f.r.w + i]) { grass = 1; break; }
			if (grass) continue;
		}
		const double th = o.heading * 3.141592653589793 / 180.0, fx = sin(th), fz = cos(th), sx = fz, sz = -fx;
		float ymin = 1e9f;
		const double cs[5][2] = { {0, 0}, {-0.5, -0.5}, {0.5, -0.5}, {0.5, 0.5}, {-0.5, 0.5} };
		for (int c = 0; c < 5; c++) {
			const double a = cs[c][0] * o.width, bb = cs[c][1] * o.length;
			float y; if (ground_m(o.u + a * sx + bb * fx, o.v + a * sz + bb * fz, &y, &f.coarse) && y < ymin) ymin = y; }
		if (ymin > 1e8f) ymin = 0.f;
		const float sink = (o.kind == 12) ? 0.05f : 0.4f;
		Inst q; q.u = o.u; q.v = o.v; q.y = ymin - sink; q.yaw = (float)th; q.sx = o.width; q.sy = o.height + sink; q.sz = o.length;
		q.kind = (float)o.kind + (float)((o.var & 0xFF) / 255.0 * 0.9);
		f.objs.push_back(q);
	}
}

int build_tuft_rows(int fi, Field& f, double budgetMs)
{
	const double t0 = now_ms();
	const FieldRec& r = f.r;
	while (f.buildRow < r.h) {
		const int j = f.buildRow++;
		if (s_parts & PART_STRIPE) {
			int i = 0;
			while (i < r.w) {
				if (!r.mask[(size_t)j * r.w + i]) { i++; continue; }
				const int i0 = i; while (i < r.w && r.mask[(size_t)j * r.w + i] && i - i0 < 4) i++;
				const double du0 = i0 * s_cell, du1 = i * s_cell, dv = (j + 0.5) * s_cell;
				const float y0 = field_ground(f, du0, dv), y1 = field_ground(f, du1, dv), ym = field_ground(f, 0.5 * (du0 + du1), dv);
				Inst x; x.u = (float)(r.u0 + 0.5 * (du0 + du1)); x.v = (float)(r.v0 + dv);
				x.y = fmaxf(fmaxf(y0, y1), ym) + 0.18f; x.yaw = 0.f;
				x.sx = (float)(du1 - du0); x.sz = s_cell; x.sy = 1.f;
				x.kind = (float)(70 + ((j >> 2) & 1)) + 0.45f;
				f.next.push_back(x);
			}
		}
		for (int i = 0; i < r.w; i++) {
			if (!r.mask[(size_t)j * r.w + i]) continue;
			const uint64_t h = splitmix64((((uint64_t)fi << 40) | ((uint64_t)j << 20) | (uint64_t)i) ^ 0xAFD7000000000000ull);
			if (s_parts & PART_LONG)
				for (int e = 0; e < 2; e++) {
					const uint64_t g = splitmix64(h ^ (0x6A55ull + (uint64_t)e));
					const double eu = (i + ((g & 0xFFFF) / 65536.0)) * s_cell, ev = (j + (((g >> 16) & 0xFFFF) / 65536.0)) * s_cell;
					Inst x; x.u = (float)(r.u0 + eu); x.v = (float)(r.v0 + ev);
					x.y = field_ground(f, eu, ev) - 0.08f;
					x.yaw = (float)((((g >> 32) & 0xFF) / 256.0) * 6.283185307179586);
					x.sx = x.sz = (float)(0.8 + 0.9 * (((g >> 40) & 0xFF) / 255.0)); x.sy = (float)(0.30 + 0.30 * (((g >> 48) & 0xFF) / 255.0));
					x.kind = (float)(24 + ((g >> 56) & 1)) + (float)((((g >> 8) & 0xFF) / 255.0) * 0.9);
					f.next.push_back(x);
				}
			if ((h & 0xFF) >= 230) continue;
			const double du = (i + 0.5 + ((((h >> 8) & 0xFFFF) / 65536.0) - 0.5) * 0.9) * s_cell;
			const double dv = (j + 0.5 + ((((h >> 24) & 0xFFFF) / 65536.0) - 0.5) * 0.9) * s_cell;
			const double rr = ((h >> 48) & 0xFF) / 255.0, rh = ((h >> 56) & 0xFF) / 255.0;
			Inst q; q.u = (float)(r.u0 + du); q.v = (float)(r.v0 + dv);
			q.y = field_ground(f, du, dv) - 0.12f;
			q.yaw = (float)((((h >> 40) & 0xFF) / 256.0) * 6.283185307179586);
			q.sx = q.sz = (float)(1.4 + 1.8 * rr); q.sy = (float)(0.40 + 0.45 * rh);
			q.kind = (float)(20 + ((h >> 4) & 1) + ((((h >> 12) & 3) == 0) ? 2 : 0)) + (float)(((h >> 32) & 0xFF) / 255.0 * 0.9);
			f.next.push_back(q);
		}
		if (now_ms() - t0 > budgetMs) break;
	}
	return f.buildRow >= r.h;
}

struct Vtx { float x, y, z, nx, ny, nz, r, g, b; };
struct Mesh { int first = 0, count = 0; };
std::vector<Vtx> s_vtx;
enum { M_TUFT0 = 0, M_TUFT1 = 1, M_HANGAR = 2, M_HUT = 3, M_BOWSER = 4, M_TRACTOR = 5, M_CREW = 6, M_TREE = 7, M_PEN_U = 8, M_PEN_E = 9, M_DUMP = 10, M_SOCK = 11, M_GUNPIT = 12, M_SLIGHT = 13, M_AMMO = 14, M_PREDICT = 15, M_STRIPE = 16, M_COUNT = 17 };
Mesh s_mesh[M_COUNT];
float s_col[3] = { 1, 1, 1 };
void colour(float r, float g, float b) { s_col[0] = r; s_col[1] = g; s_col[2] = b; }
void tri(const float* a, const float* b, const float* c, const float* n, const float* outward)
{
	const float e1[3] = { b[0]-a[0], b[1]-a[1], b[2]-a[2] }, e2[3] = { c[0]-a[0], c[1]-a[1], c[2]-a[2] };
	const float m[3] = { e1[1]*e2[2]-e1[2]*e2[1], e1[2]*e2[0]-e1[0]*e2[2], e1[0]*e2[1]-e1[1]*e2[0] };
	const bool flip = m[0]*outward[0] + m[1]*outward[1] + m[2]*outward[2] > 0.f;
	const float* p[3] = { a, flip ? c : b, flip ? b : c };
	for (int k = 0; k < 3; k++) { Vtx v = { p[k][0], p[k][1], p[k][2], n[0], n[1], n[2], s_col[0], s_col[1], s_col[2] }; s_vtx.push_back(v); }
}
void quad(const float* a, const float* b, const float* c, const float* d, const float* n) { tri(a, b, c, n, n); tri(a, c, d, n, n); }
void box(float x0, float x1, float y0, float y1, float z0, float z1, int top = 1)
{
	const float A[3] = {x0,y0,z0}, B[3] = {x1,y0,z0}, C[3] = {x1,y0,z1}, D[3] = {x0,y0,z1};
	const float E[3] = {x0,y1,z0}, F[3] = {x1,y1,z0}, G[3] = {x1,y1,z1}, H[3] = {x0,y1,z1};
	const float px[3] = {1,0,0}, mx[3] = {-1,0,0}, pz[3] = {0,0,1}, mz[3] = {0,0,-1}, py[3] = {0,1,0};
	quad(B, C, G, F, px); quad(D, A, E, H, mx); quad(C, D, H, G, pz); quad(A, B, F, E, mz);
	if (top) quad(E, F, G, H, py);
}
void tank(float cx, float cy, float rx, float ry, float z0, float z1)
{
	for (int k = 0; k < 8; k++) {
		const float a0 = 6.2831853f * k / 8, a1 = 6.2831853f * (k + 1) / 8, am = (a0 + a1) * 0.5f;
		const float A[3] = { cx + rx * cosf(a0), cy + ry * sinf(a0), z0 }, B[3] = { cx + rx * cosf(a1), cy + ry * sinf(a1), z0 };
		const float C[3] = { cx + rx * cosf(a1), cy + ry * sinf(a1), z1 }, D[3] = { cx + rx * cosf(a0), cy + ry * sinf(a0), z1 };
		const float n[3] = { cosf(am), sinf(am), 0 };
		quad(A, B, C, D, n);
		const float P[3] = { cx, cy, z0 }, Q[3] = { cx, cy, z1 }, nz0[3] = {0,0,-1}, nz1[3] = {0,0,1};
		tri(P, A, B, nz0, nz0); tri(Q, D, C, nz1, nz1);
	}
}
void make_tufts(void)
{
	for (int v = 0; v < 2; v++) {
		unsigned seed = 0x7AF7u + 131u * v;
		auto rnd = [&seed]() { seed = seed * 1664525u + 1013904223u; return ((seed >> 8) & 0xFFFF) / 65535.f; };
		s_mesh[M_TUFT0 + v].first = (int)s_vtx.size();
		const int nb = 7 + 2 * v;
		for (int k = 0; k < nb; k++) {
			const float a = 6.2831853f * (k + 0.4f * rnd()) / nb, w = 0.10f + 0.06f * rnd();
			const float r0 = 0.10f + 0.08f * rnd(), r1 = 0.32f + 0.18f * rnd(), ht = 0.65f + 0.35f * rnd();
			const float ca = cosf(a), sa = sinf(a), ta = -sa, tb = ca;
			const float A[3] = { r0 * ca + w * ta, 0.f, r0 * sa + w * tb }, B[3] = { r0 * ca - w * ta, 0.f, r0 * sa - w * tb };
			const float T[3] = { r1 * ca, ht, r1 * sa };
			const float n[3] = { 0.35f * ca, 0.94f, 0.35f * sa };
			const float sh = 0.85f + 0.3f * rnd(); colour(sh, sh, sh);
			tri(A, B, T, n, n);
		}
		const int ns = 6; const float rb = 0.30f, hb = 0.30f;
		for (int k = 0; k < ns; k++) {
			const float a0 = 6.2831853f * k / ns, a1 = 6.2831853f * (k + 1) / ns, am = (a0 + a1) * 0.5f;
			const float A[3] = { rb * cosf(a0), 0.f, rb * sinf(a0) }, B[3] = { rb * cosf(a1), 0.f, rb * sinf(a1) };
			const float C[3] = { 0.55f * rb * cosf(a1), hb, 0.55f * rb * sinf(a1) }, D[3] = { 0.55f * rb * cosf(a0), hb, 0.55f * rb * sinf(a0) };
			const float n[3] = { 0.6f * cosf(am), 0.8f, 0.6f * sinf(am) };
			colour(0.8f, 0.8f, 0.8f); quad(A, B, C, D, n);
			const float P[3] = { 0.f, hb + 0.05f, 0.f }, up[3] = { 0, 1, 0 };
			colour(0.9f, 0.9f, 0.9f); tri(D, C, P, up, up);
		}
		s_mesh[M_TUFT0 + v].count = (int)s_vtx.size() - s_mesh[M_TUFT0 + v].first;
	}
}
void make_timber(int mesh, float eaves, int bigDoor, int nwin)
{
	s_mesh[mesh].first = (int)s_vtx.size();
	const float e = eaves;
	colour(0.36f, 0.27f, 0.19f);
	box(-0.5f, 0.5f, 0.f, e, -0.5f, 0.5f, 0);
	const float Ae[3] = {-.5f,e,-.5f}, Be[3] = {.5f,e,-.5f}, Ce[3] = {.5f,e,.5f}, De[3] = {-.5f,e,.5f};
	const float Rn[3] = {0,1,.5f}, Rs[3] = {0,1,-.5f}, pz[3] = {0,0,1}, mz[3] = {0,0,-1};
	tri(Ce, De, Rn, pz, pz); tri(Ae, Be, Rs, mz, mz);
	colour(0.43f, 0.26f, 0.16f);
	const float o = 0.54f, hl = 1.f - e, ey = e - hl * (o - .5f) / .5f;
	const float L0[3] = {-o, ey, -.53f}, L1[3] = {-o, ey, .53f}, R0[3] = {o, ey, -.53f}, R1[3] = {o, ey, .53f};
	const float N2[3] = {0, 1, .53f}, S2[3] = {0, 1, -.53f}, nl[3] = {-hl, .5f, 0}, nr[3] = {hl, .5f, 0};
	quad(L0, L1, N2, S2, nl); quad(R1, R0, S2, N2, nr);
	colour(0.10f, 0.11f, 0.12f);
	for (int k = 0; k < nwin; k++) {
		const float zc = -0.5f + (k + 0.5f) / nwin, hw = 0.28f / nwin;
		const float y0 = e * 0.42f, y1 = e * 0.78f;
		const float px[3] = {1,0,0}, mx[3] = {-1,0,0};
		const float a[3] = {.506f, y0, zc - hw}, b[3] = {.506f, y0, zc + hw}, c[3] = {.506f, y1, zc + hw}, d[3] = {.506f, y1, zc - hw};
		quad(a, b, c, d, px);
		const float a2[3] = {-.506f, y0, zc + hw}, b2[3] = {-.506f, y0, zc - hw}, c2[3] = {-.506f, y1, zc - hw}, d2[3] = {-.506f, y1, zc + hw};
		quad(a2, b2, c2, d2, mx);
	}
	colour(0.24f, 0.22f, 0.19f);
	{	const float pz2[3] = {0,0,1};
		const float dw = bigDoor ? 0.42f : 0.09f, dh = bigDoor ? e * 0.92f : e * 0.80f;
		const float a[3] = {-dw, 0.f, .506f}, b[3] = {dw, 0.f, .506f}, c[3] = {dw, dh, .506f}, d[3] = {-dw, dh, .506f};
		quad(a, b, c, d, pz2); }
	s_mesh[mesh].count = (int)s_vtx.size() - s_mesh[mesh].first;
}
void make_bowser(void)
{
	s_mesh[M_BOWSER].first = (int)s_vtx.size();
	colour(0.10f, 0.10f, 0.10f);
	box(-0.50f, -0.36f, 0.f, 0.36f, 0.22f, 0.36f); box(0.36f, 0.50f, 0.f, 0.36f, 0.22f, 0.36f);
	box(-0.50f, -0.36f, 0.f, 0.36f, -0.36f, -0.22f); box(0.36f, 0.50f, 0.f, 0.36f, -0.36f, -0.22f);
	colour(0.20f, 0.19f, 0.15f); box(-0.42f, 0.42f, 0.18f, 0.36f, -0.48f, 0.48f);
	colour(0.28f, 0.30f, 0.20f); box(-0.46f, 0.46f, 0.36f, 0.92f, 0.22f, 0.48f);
	colour(0.30f, 0.32f, 0.22f); tank(0.f, 0.64f, 0.46f, 0.30f, -0.50f, 0.18f);
	s_mesh[M_BOWSER].count = (int)s_vtx.size() - s_mesh[M_BOWSER].first;
}
void make_tractor(void)
{
	s_mesh[M_TRACTOR].first = (int)s_vtx.size();
	colour(0.09f, 0.09f, 0.09f);
	box(-0.50f, -0.30f, 0.f, 0.62f, -0.48f, -0.08f); box(0.30f, 0.50f, 0.f, 0.62f, -0.48f, -0.08f);
	box(-0.42f, -0.28f, 0.f, 0.34f, 0.24f, 0.46f); box(0.28f, 0.42f, 0.f, 0.34f, 0.24f, 0.46f);
	colour(0.28f, 0.31f, 0.33f); box(-0.22f, 0.22f, 0.22f, 0.55f, -0.30f, 0.50f);
	colour(0.20f, 0.21f, 0.20f); box(-0.30f, 0.30f, 0.55f, 0.62f, -0.48f, -0.10f);
	colour(0.15f, 0.15f, 0.14f); box(-0.04f, 0.04f, 0.55f, 0.85f, 0.30f, 0.36f);
	s_mesh[M_TRACTOR].count = (int)s_vtx.size() - s_mesh[M_TRACTOR].first;
}
void make_crew(void)
{
	s_mesh[M_CREW].first = (int)s_vtx.size();
	colour(0.20f, 0.22f, 0.27f);
	box(-0.48f, -0.06f, 0.f, 0.47f, -0.30f, 0.30f); box(0.06f, 0.48f, 0.f, 0.47f, -0.30f, 0.30f);
	box(-0.50f, 0.50f, 0.45f, 0.82f, -0.40f, 0.40f);
	box(-0.78f, -0.52f, 0.48f, 0.80f, -0.25f, 0.25f); box(0.52f, 0.78f, 0.48f, 0.80f, -0.25f, 0.25f);
	colour(0.62f, 0.48f, 0.38f); box(-0.24f, 0.24f, 0.83f, 0.96f, -0.30f, 0.30f);
	colour(0.16f, 0.17f, 0.20f); box(-0.27f, 0.27f, 0.95f, 1.0f, -0.34f, 0.34f);
	s_mesh[M_CREW].count = (int)s_vtx.size() - s_mesh[M_CREW].first;
}

void crown(float cx, float cy, float cz, float rx, float ry, float rz, unsigned& seed)
{
	auto rnd = [&seed]() { seed = seed * 1664525u + 1013904223u; return ((seed >> 8) & 0xFFFF) / 65535.f; };
	const int slices = 7, stacks = 4;
	std::vector<float> P((size_t)(stacks + 1) * slices * 3);
	for (int st = 0; st <= stacks; st++) for (int k = 0; k < slices; k++) {
		const float th = 3.14159265f * st / stacks, ph = 6.2831853f * (k + (st & 1) * 0.5f) / slices;
		const float j = (st == 0 || st == stacks) ? 1.f : 0.86f + 0.28f * rnd();
		float* q = &P[((size_t)st * slices + k) * 3];
		q[0] = cx + rx * sinf(th) * cosf(ph) * j; q[1] = cy + ry * cosf(th) * j; q[2] = cz + rz * sinf(th) * sinf(ph) * j;
	}
	for (int st = 0; st < stacks; st++) for (int k = 0; k < slices; k++) {
		const float* a = &P[((size_t)st * slices + k) * 3]; const float* b = &P[((size_t)st * slices + (k + 1) % slices) * 3];
		const float* c = &P[((size_t)(st + 1) * slices + k) * 3]; const float* d = &P[((size_t)(st + 1) * slices + (k + 1) % slices) * 3];
		float m[3] = { (a[0]+b[0]+c[0]+d[0])*0.25f - cx, (a[1]+b[1]+c[1]+d[1])*0.25f - cy, (a[2]+b[2]+c[2]+d[2])*0.25f - cz };
		const float l = sqrtf(m[0]*m[0] + m[1]*m[1] + m[2]*m[2]) + 1e-6f; const float n[3] = { m[0]/l, m[1]/l, m[2]/l };
		const float sh = 0.88f + 0.24f * rnd(); colour(0.20f * sh, 0.29f * sh, 0.11f * sh);
		if (st > 0) tri(a, b, c, n, m);
		if (st < stacks - 1) tri(b, d, c, n, m);
	}
}
void make_tree(void)
{
	s_mesh[M_TREE].first = (int)s_vtx.size();
	colour(0.25f, 0.20f, 0.15f); box(-0.04f, 0.04f, 0.f, 0.40f, -0.04f, 0.04f);
	unsigned seed = 0x7EE1u;
	crown(0.00f, 0.62f, 0.00f, 0.34f, 0.36f, 0.34f, seed);
	crown(-0.18f, 0.52f, 0.10f, 0.26f, 0.26f, 0.26f, seed);
	crown(0.17f, 0.55f, -0.08f, 0.27f, 0.28f, 0.26f, seed);
	crown(0.04f, 0.74f, -0.14f, 0.22f, 0.24f, 0.22f, seed);
	s_mesh[M_TREE].count = (int)s_vtx.size() - s_mesh[M_TREE].first;
}

void bank(float x0, float x1, float z0, float z1, float inset)
{
	const bool alongX = (x1 - x0) >= (z1 - z0);
	const float ix = alongX ? 0.f : inset, iz = alongX ? inset : 0.f;
	const float A[3] = {x0,0,z0}, B[3] = {x1,0,z0}, C[3] = {x1,0,z1}, D[3] = {x0,0,z1};
	const float E[3] = {x0+ix,1,z0+iz}, F[3] = {x1-ix,1,z0+iz}, G[3] = {x1-ix,1,z1-iz}, Hh[3] = {x0+ix,1,z1-iz};
	const float px[3] = {1,0.3f,0}, mx[3] = {-1,0.3f,0}, pz[3] = {0,0.3f,1}, mz[3] = {0,0.3f,-1}, py[3] = {0,1,0};
	colour(0.52f, 0.45f, 0.32f);
	quad(B, C, G, F, px); quad(D, A, E, Hh, mx); quad(C, D, Hh, G, pz); quad(A, B, F, E, mz);
	colour(0.38f, 0.44f, 0.20f); quad(E, F, G, Hh, py);
}
void make_pens(void)
{
	s_mesh[M_PEN_U].first = (int)s_vtx.size();
	bank(-0.5f, 0.5f, -0.5f, -0.28f, 0.08f);
	bank(-0.5f, -0.33f, -0.28f, 0.5f, 0.06f); bank(0.33f, 0.5f, -0.28f, 0.5f, 0.06f);
	s_mesh[M_PEN_U].count = (int)s_vtx.size() - s_mesh[M_PEN_U].first;
	s_mesh[M_PEN_E].first = (int)s_vtx.size();
	bank(-0.5f, 0.5f, -0.5f, -0.28f, 0.08f);
	bank(-0.5f, -0.405f, -0.28f, 0.5f, 0.035f); bank(0.405f, 0.5f, -0.28f, 0.5f, 0.035f); bank(-0.048f, 0.048f, -0.28f, 0.42f, 0.035f);
	s_mesh[M_PEN_E].count = (int)s_vtx.size() - s_mesh[M_PEN_E].first;
}
void make_dump(void)
{
	s_mesh[M_DUMP].first = (int)s_vtx.size();
	bank(-0.5f, 0.5f, 0.30f, 0.5f, 0.07f);
	bank(-0.5f, -0.42f, -0.5f, 0.30f, 0.03f); bank(0.42f, 0.5f, -0.5f, 0.30f, 0.03f);
	for (int k = -1; k <= 1; k++) {
		const float cx = 0.25f * k;
		colour(0.30f, 0.28f, 0.24f); box(cx - 0.05f, cx + 0.05f, 0.f, 0.14f, -0.35f, -0.30f); box(cx - 0.05f, cx + 0.05f, 0.f, 0.14f, 0.05f, 0.10f);
		colour(0.27f, 0.30f, 0.24f); tank(cx, 0.42f, 0.065f, 0.30f, -0.45f, 0.20f);
	}
	s_mesh[M_DUMP].count = (int)s_vtx.size() - s_mesh[M_DUMP].first;
}
void make_sock(void)
{
	s_mesh[M_SOCK].first = (int)s_vtx.size();
	colour(0.80f, 0.80f, 0.78f); box(-0.06f, 0.06f, 0.f, 1.0f, -0.012f, 0.012f);
	const float r0 = 0.32f, r1 = 0.18f, ry0 = 0.045f, ry1 = 0.026f, cy = 0.95f;
	for (int seg = 0; seg < 4; seg++) {
		const float t0 = seg / 4.f, t1 = (seg + 1) / 4.f, z0 = 0.02f + 0.42f * t0, z1 = 0.02f + 0.42f * t1;
		const float a0 = r0 + (r1 - r0) * t0, a1 = r0 + (r1 - r0) * t1, b0 = ry0 + (ry1 - ry0) * t0, b1 = ry0 + (ry1 - ry0) * t1;
		if (seg & 1) colour(0.92f, 0.92f, 0.90f); else colour(0.95f, 0.45f, 0.10f);
		for (int k = 0; k < 8; k++) {
			const float p0 = 6.2831853f * k / 8, p1 = 6.2831853f * (k + 1) / 8, pm = (p0 + p1) * 0.5f;
			const float A[3] = { a0 * cosf(p0), cy - 0.02f * t0 + b0 * sinf(p0), z0 }, B[3] = { a0 * cosf(p1), cy - 0.02f * t0 + b0 * sinf(p1), z0 };
			const float C[3] = { a1 * cosf(p1), cy - 0.02f * t1 + b1 * sinf(p1), z1 }, D[3] = { a1 * cosf(p0), cy - 0.02f * t1 + b1 * sinf(p0), z1 };
			const float n[3] = { cosf(pm), sinf(pm), 0 };
			quad(A, B, C, D, n);
		}
	}
	s_mesh[M_SOCK].count = (int)s_vtx.size() - s_mesh[M_SOCK].first;
}

void make_stripe(void)
{
	s_mesh[M_STRIPE].first = (int)s_vtx.size();
	const float A[3] = {-.5f,0,-.5f}, B[3] = {.5f,0,-.5f}, C[3] = {.5f,0,.5f}, D[3] = {-.5f,0,.5f}, up[3] = {0,1,0};
	colour(1.f, 1.f, 1.f); quad(A, B, C, D, up);
	s_mesh[M_STRIPE].count = (int)s_vtx.size() - s_mesh[M_STRIPE].first;
}

void rod(const float* p0, const float* p1, float r)
{
	float ax[3] = { p1[0]-p0[0], p1[1]-p0[1], p1[2]-p0[2] }; const float L = sqrtf(ax[0]*ax[0]+ax[1]*ax[1]+ax[2]*ax[2]) + 1e-9f;
	ax[0] /= L; ax[1] /= L; ax[2] /= L;
	float u[3] = { 0.f, 1.f, 0.f }; if (fabsf(ax[1]) > 0.9f) { u[0] = 1.f; u[1] = 0.f; }
	float a[3] = { ax[1]*u[2]-ax[2]*u[1], ax[2]*u[0]-ax[0]*u[2], ax[0]*u[1]-ax[1]*u[0] };
	const float la = sqrtf(a[0]*a[0]+a[1]*a[1]+a[2]*a[2]); a[0] /= la; a[1] /= la; a[2] /= la;
	const float b[3] = { ax[1]*a[2]-ax[2]*a[1], ax[2]*a[0]-ax[0]*a[2], ax[0]*a[1]-ax[1]*a[0] };
	for (int k = 0; k < 8; k++) {
		const float t0 = 6.2831853f * k / 8, t1 = 6.2831853f * (k + 1) / 8, tm = (t0 + t1) * 0.5f;
		float n0[3], n1[3], nm[3];
		for (int i = 0; i < 3; i++) { n0[i] = cosf(t0)*a[i] + sinf(t0)*b[i]; n1[i] = cosf(t1)*a[i] + sinf(t1)*b[i]; nm[i] = cosf(tm)*a[i] + sinf(tm)*b[i]; }
		const float A[3] = { p0[0]+r*n0[0], p0[1]+r*n0[1], p0[2]+r*n0[2] }, B[3] = { p0[0]+r*n1[0], p0[1]+r*n1[1], p0[2]+r*n1[2] };
		const float C[3] = { p1[0]+r*n1[0], p1[1]+r*n1[1], p1[2]+r*n1[2] }, D[3] = { p1[0]+r*n0[0], p1[1]+r*n0[1], p1[2]+r*n0[2] };
		quad(A, B, C, D, nm);
		const float ma[3] = { -ax[0], -ax[1], -ax[2] };
		tri(p0, A, B, ma, ma); tri(p1, D, C, ax, ax);
	}
}
void ringwall(float ri, float ro, float h)
{
	for (int k = 0; k < 10; k++) {
		const float t0 = 6.2831853f * k / 10, t1 = 6.2831853f * (k + 1) / 10, tm = (t0 + t1) * 0.5f;
		const float Ao[3] = { ro*cosf(t0), 0, ro*sinf(t0) }, Bo[3] = { ro*cosf(t1), 0, ro*sinf(t1) };
		const float At[3] = { (ro*0.92f)*cosf(t0), h, (ro*0.92f)*sinf(t0) }, Bt[3] = { (ro*0.92f)*cosf(t1), h, (ro*0.92f)*sinf(t1) };
		const float Ai[3] = { ri*cosf(t0), 0, ri*sinf(t0) }, Bi[3] = { ri*cosf(t1), 0, ri*sinf(t1) };
		const float Ait[3] = { (ri*1.05f)*cosf(t0), h, (ri*1.05f)*sinf(t0) }, Bit[3] = { (ri*1.05f)*cosf(t1), h, (ri*1.05f)*sinf(t1) };
		const float no[3] = { cosf(tm), 0.3f, sinf(tm) }, ni[3] = { -cosf(tm), 0.3f, -sinf(tm) }, up[3] = { 0, 1, 0 };
		for (int c = 0; c < 3; c++) {
			const float f0 = c / 3.f, f1 = (c + 1) / 3.f - 0.025f;
			const float h0 = h * f0, h1 = h * f1, s0 = 1.f - 0.08f * f0, s1 = 1.f - 0.08f * f1, s0i = 1.f + 0.05f * f0, s1i = 1.f + 0.05f * f1;
			const float A0[3] = { Ao[0]*s0, h0, Ao[2]*s0 }, B0[3] = { Bo[0]*s0, h0, Bo[2]*s0 }, B1[3] = { Bo[0]*s1, h1, Bo[2]*s1 }, A1[3] = { Ao[0]*s1, h1, Ao[2]*s1 };
			const float I0[3] = { Ai[0]*s0i, h0, Ai[2]*s0i }, J0[3] = { Bi[0]*s0i, h0, Bi[2]*s0i }, J1[3] = { Bi[0]*s1i, h1, Bi[2]*s1i }, I1[3] = { Ai[0]*s1i, h1, Ai[2]*s1i };
			const float sh = (c & 1) ? 0.93f : 1.0f; colour(0.64f * sh, 0.58f * sh, 0.42f * sh);
			quad(A0, B0, B1, A1, no); quad(J0, I0, I1, J1, ni);
			colour(0.40f, 0.36f, 0.27f);
			const float A2[3] = { Ao[0]*(1.f - 0.08f*((c+1)/3.f)), h * (c + 1) / 3.f, Ao[2]*(1.f - 0.08f*((c+1)/3.f)) }, B2[3] = { Bo[0]*(1.f - 0.08f*((c+1)/3.f)), h * (c + 1) / 3.f, Bo[2]*(1.f - 0.08f*((c+1)/3.f)) };
			quad(A1, B1, B2, A2, no);
		}
		colour(0.58f, 0.54f, 0.39f); quad(At, Bt, Bit, Ait, up);
	}
}
void make_aa(void)
{
	s_mesh[M_GUNPIT].first = (int)s_vtx.size();
	ringwall(0.36f, 0.5f, 0.30f);
	colour(0.30f, 0.31f, 0.24f); box(-0.10f, 0.10f, 0.f, 0.22f, -0.10f, 0.10f);
	{ const float p0[3] = { 0.f, 0.20f, -0.02f }, p1[3] = { 0.f, 1.0f, 0.36f }; colour(0.26f, 0.28f, 0.21f); rod(p0, p1, 0.035f); }
	colour(0.33f, 0.34f, 0.27f); box(-0.12f, 0.12f, 0.20f, 0.36f, -0.14f, 0.06f);
	s_mesh[M_GUNPIT].count = (int)s_vtx.size() - s_mesh[M_GUNPIT].first;
	s_mesh[M_SLIGHT].first = (int)s_vtx.size();
	ringwall(0.34f, 0.5f, 0.45f);
	colour(0.30f, 0.31f, 0.27f); box(-0.06f, 0.06f, 0.f, 0.42f, -0.06f, 0.06f);
	{ const float p0[3] = { 0.f, 0.52f, -0.10f }, p1[3] = { 0.f, 0.78f, 0.12f }; colour(0.22f, 0.23f, 0.22f); rod(p0, p1, 0.13f); }
	{ const float p0[3] = { 0.f, 0.785f, 0.125f }, p1[3] = { 0.f, 0.79f, 0.13f }; colour(0.90f, 0.90f, 0.85f); rod(p0, p1, 0.12f); }
	s_mesh[M_SLIGHT].count = (int)s_vtx.size() - s_mesh[M_SLIGHT].first;
}

void make_aa2(void)
{
	s_mesh[M_AMMO].first = (int)s_vtx.size();
	colour(0.33f, 0.35f, 0.24f); box(-0.5f, 0.5f, 0.f, 0.85f, -0.5f, 0.5f);
	colour(0.40f, 0.42f, 0.30f); box(-0.5f, 0.5f, 0.85f, 1.0f, -0.5f, 0.5f);
	s_mesh[M_AMMO].count = (int)s_vtx.size() - s_mesh[M_AMMO].first;
	s_mesh[M_PREDICT].first = (int)s_vtx.size();
	colour(0.30f, 0.31f, 0.25f); box(-0.04f, 0.04f, 0.f, 0.45f, -0.04f, 0.04f);
	colour(0.34f, 0.35f, 0.28f); box(-0.16f, 0.16f, 0.45f, 0.72f, -0.12f, 0.12f);
	{ const float p0[3] = { -0.5f, 0.82f, 0.f }, p1[3] = { 0.5f, 0.82f, 0.f }; colour(0.26f, 0.27f, 0.22f); rod(p0, p1, 0.035f); }
	colour(0.24f, 0.25f, 0.21f); box(-0.04f, 0.04f, 0.72f, 0.82f, -0.04f, 0.04f);
	s_mesh[M_PREDICT].count = (int)s_vtx.size() - s_mesh[M_PREDICT].first;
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
struct {
	PGenBuffers GenBuffers; PBindBuffer BindBuffer; PBufferData BufferData; PBufferSubData BufferSubData;
	PVertexAttribPointer VertexAttribPointer; PEnableVAA EnableVertexAttribArray, DisableVertexAttribArray;
	PVertexAttribDivisor VertexAttribDivisor; PDrawArraysInstanced DrawArraysInstanced;
	PCreateShader CreateShader; PShaderSource ShaderSource; PCompileShader CompileShader; PGetShaderiv GetShaderiv;
	PGetInfoLog GetShaderInfoLog; PCreateProgram CreateProgram; PAttachShader AttachShader; PLinkProgram LinkProgram;
	PGetShaderiv GetProgramiv; PGetInfoLog GetProgramInfoLog; PUseProgram UseProgram; PBindAttribLocation BindAttribLocation;
	PGetUniformLocation GetUniformLocation; PUniform4f Uniform4f; PUniform3f Uniform3f;
} g;
int s_gl = 0;
GLuint s_prog = 0, s_vbo = 0, s_ibo = 0;
GLint u_C0, u_C1, u_C2, u_Proj, u_Clip, u_Clip2, u_Sun, u_Fog, u_FogCol, u_Haze, u_Glow, u_Cam, u_Misc;
size_t s_iboCap = 0;

const char* VS =
	"#version 120\n"
	"attribute vec3 aPos; attribute vec3 aNrm; attribute vec3 aCol; attribute vec4 aI0; attribute vec4 aI1;\n"
	"uniform vec3 uC0, uC1, uC2;\n"
	"uniform vec4 uProj, uClip, uClip2;\n"
	"varying vec3 vRel; varying vec3 vN; varying vec3 vCol; varying float vW; varying float vA;\n"
	"void main() {\n"
	"  float c = cos(aI0.w), s = sin(aI0.w);\n"
	"  vec3 p = aPos * vec3(aI1.x, aI1.y, aI1.z);\n"
	"  vec3 r = vec3(c * p.x + s * p.z, p.y, -s * p.x + c * p.z);\n"
	"  vec3 n = vec3(c * aNrm.x + s * aNrm.z, aNrm.y, -s * aNrm.x + c * aNrm.z);\n"
	"  vec3 rel = (r + aI0.xyz) * 100.0;\n"
	"  vec3 v = vec3(dot(rel, uC0), dot(rel, uC1), dot(rel, uC2));\n"
	"  float w = v.z * uProj.z + uProj.w;\n"
	"  float zc = v.z * uClip.z + uClip.w;\n"
	"  float zz = uClip2.y > 0.5 ? (2.0 * zc * uClip2.x - 1.0) * w : 2.0 * zc - w;\n"
	"  gl_Position = vec4(v.x * uProj.x + uClip.x * w, -(v.y * uProj.y) + uClip.y * w, zz, w);\n"
	"  vRel = rel * 0.01; vN = n; vW = w;\n"
	"  float kind = floor(aI1.w), t = fract(aI1.w) / 0.9;\n"
	"  if (kind >= 19.5 && kind < 25.95) {\n"
	"    vec3 g = mix(vec3(0.25, 0.30, 0.09), vec3(0.50, 0.52, 0.19), t);\n"
	"    if (t > 0.86) g = mix(g, vec3(0.62, 0.56, 0.30), 0.5);\n"
	"    vCol = g * aCol;\n"
	"  } else vCol = aCol * (0.92 + 0.16 * t);\n"
	"  vA = 1.0;\n"
	"  if (kind >= 69.5 && kind < 71.5) { vCol = kind < 70.5 ? vec3(0.70, 0.72, 0.36) : vec3(0.18, 0.26, 0.09); vA = 0.16; }\n"
	"}\n";
const char* FS =
	"#version 120\n"
	"uniform vec3 uSun, uFogCol, uHaze, uGlow;\n"
	"uniform vec4 uFog, uCam, uMisc;\n"
	"varying vec3 vRel; varying vec3 vN; varying vec3 vCol; varying float vW; varying float vA;\n"
	"void main() {\n"
	"  vec3 n = normalize(vN);\n"
	"  float lit = 0.40 + 0.60 * max(dot(n, uSun), 0.0) + 0.08 * n.y;\n"
	"  vec3 col = vCol * lit * uMisc.w;\n"
	"  float dist = length(vRel);\n"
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
	"  gl_FragColor = vec4(col, vA);\n"
	"}\n";

GLuint shader(GLenum type, const char* src)
{
	GLuint sh = g.CreateShader(type); g.ShaderSource(sh, 1, &src, 0); g.CompileShader(sh);
	GLint ok = 0; g.GetShaderiv(sh, 0x8B81, &ok);
	if (!ok) { char log[2048]; GLsizei n = 0; g.GetShaderInfoLog(sh, sizeof log, &n, log);
		fprintf(stderr, "[airfield] shader compile FAILED -- airfield dressing off:\n%.*s\n", (int)n, log); return 0; }
	return sh;
}
int gl_init(void)
{
	if (s_gl) return s_gl > 0;
	s_gl = -1;
#define SG(f, name) g.f = (decltype(g.f)) SDL_GL_GetProcAddress(name);
	SG(GenBuffers, "glGenBuffers") SG(BindBuffer, "glBindBuffer") SG(BufferData, "glBufferData") SG(BufferSubData, "glBufferSubData")
	SG(VertexAttribPointer, "glVertexAttribPointer") SG(EnableVertexAttribArray, "glEnableVertexAttribArray")
	SG(DisableVertexAttribArray, "glDisableVertexAttribArray") SG(VertexAttribDivisor, "glVertexAttribDivisor")
	SG(DrawArraysInstanced, "glDrawArraysInstanced") SG(CreateShader, "glCreateShader") SG(ShaderSource, "glShaderSource")
	SG(CompileShader, "glCompileShader") SG(GetShaderiv, "glGetShaderiv") SG(GetShaderInfoLog, "glGetShaderInfoLog")
	SG(CreateProgram, "glCreateProgram") SG(AttachShader, "glAttachShader") SG(LinkProgram, "glLinkProgram")
	SG(GetProgramiv, "glGetProgramiv") SG(GetProgramInfoLog, "glGetProgramInfoLog") SG(UseProgram, "glUseProgram")
	SG(BindAttribLocation, "glBindAttribLocation") SG(GetUniformLocation, "glGetUniformLocation")
	SG(Uniform4f, "glUniform4f") SG(Uniform3f, "glUniform3f")
	if (!g.VertexAttribDivisor) SG(VertexAttribDivisor, "glVertexAttribDivisorARB")
	if (!g.DrawArraysInstanced) SG(DrawArraysInstanced, "glDrawArraysInstancedARB")
#undef SG
	if (!g.GenBuffers || !g.BindBuffer || !g.BufferData || !g.BufferSubData || !g.VertexAttribPointer || !g.EnableVertexAttribArray ||
	    !g.DisableVertexAttribArray || !g.VertexAttribDivisor || !g.DrawArraysInstanced || !g.CreateShader || !g.ShaderSource ||
	    !g.CompileShader || !g.GetShaderiv || !g.GetShaderInfoLog || !g.CreateProgram || !g.AttachShader || !g.LinkProgram ||
	    !g.GetProgramiv || !g.GetProgramInfoLog || !g.UseProgram || !g.BindAttribLocation || !g.GetUniformLocation ||
	    !g.Uniform4f || !g.Uniform3f) { fprintf(stderr, "[airfield] a GL entry point is UNAVAILABLE -- airfield dressing off\n"); return 0; }
	GLuint vs = shader(0x8B31, VS), fs = shader(0x8B30, FS); if (!vs || !fs) return 0;
	GLuint p = g.CreateProgram(); g.AttachShader(p, vs); g.AttachShader(p, fs);
	g.BindAttribLocation(p, 0, "aPos"); g.BindAttribLocation(p, 1, "aNrm"); g.BindAttribLocation(p, 2, "aCol");
	g.BindAttribLocation(p, 3, "aI0"); g.BindAttribLocation(p, 4, "aI1");
	g.LinkProgram(p);
	GLint ok = 0; g.GetProgramiv(p, 0x8B82, &ok);
	if (!ok) { char log[2048]; GLsizei n = 0; g.GetProgramInfoLog(p, sizeof log, &n, log);
		fprintf(stderr, "[airfield] program link FAILED -- airfield dressing off:\n%.*s\n", (int)n, log); return 0; }
#define SU(v, n) v = g.GetUniformLocation(p, n);
	SU(u_C0, "uC0") SU(u_C1, "uC1") SU(u_C2, "uC2") SU(u_Proj, "uProj") SU(u_Clip, "uClip") SU(u_Clip2, "uClip2")
	SU(u_Sun, "uSun") SU(u_Fog, "uFog") SU(u_FogCol, "uFogCol") SU(u_Haze, "uHaze") SU(u_Glow, "uGlow") SU(u_Cam, "uCam") SU(u_Misc, "uMisc")
#undef SU
	make_tufts(); make_timber(M_HANGAR, 0.58f, 1, 6); make_timber(M_HUT, 0.62f, 0, 5); make_bowser(); make_tractor(); make_crew(); make_tree(); make_pens(); make_dump(); make_sock(); make_stripe(); make_aa(); make_aa2();
	GLint prevAB = 0; glGetIntegerv(GL_ARRAY_BUFFER_BINDING, &prevAB);
	g.GenBuffers(1, &s_vbo); g.BindBuffer(GL_ARRAY_BUFFER, s_vbo);
	g.BufferData(GL_ARRAY_BUFFER, (ptrdiff_t)(s_vtx.size() * sizeof(Vtx)), s_vtx.data(), 0x88E4 );
	g.GenBuffers(1, &s_ibo);
	g.BindBuffer(GL_ARRAY_BUFFER, (GLuint)prevAB);
	s_prog = p; s_gl = 1;
	fprintf(stderr, "[airfield] GL path ready: %zu mesh vertices (tufts %d/%d, hangar %d, hut %d, bowser %d, tractor %d, crew %d, tree %d, pens %d/%d, dump %d, sock %d)\n",
	        s_vtx.size(), s_mesh[0].count, s_mesh[1].count, s_mesh[2].count, s_mesh[3].count, s_mesh[4].count, s_mesh[5].count, s_mesh[6].count, s_mesh[7].count, s_mesh[8].count, s_mesh[9].count, s_mesh[10].count, s_mesh[11].count);
	return 1;
}

struct GInst { float a0[4], a1[4]; };
std::vector<GInst> s_draw[M_COUNT];
long s_frames = 0, s_instSum = 0, s_statN = 0, s_built = 0; double s_cpuMs = 0, s_cpuMax = 0;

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
void push(int m, const Inst& q, double ex, double ey, double ez)
{
	GInst gi = { { (float)(q.u - ex), (float)(q.y - ey), (float)(q.v - ez), q.yaw }, { q.sx, q.sy, q.sz, q.kind } };
	s_draw[m].push_back(gi);
}
void collect(const BobScnState& st)
{
	for (int m = 0; m < M_COUNT; m++) s_draw[m].clear();
	const double ex = st.vx * 0.01, ey = st.vy * 0.01, ez = st.vz * 0.01;
	const double reach = fmax((s_parts & PART_TUFTS) ? s_dist : 0.0, (s_parts & PART_OBJS) ? s_odist : 0.0);
	const double near2 = (s_dist * 0.4) * (s_dist * 0.4), far2 = s_dist * s_dist, o2 = s_odist * s_odist;
	double budget = 2.5;
	for (size_t fi = 0; fi < s_fields.size(); fi++) {
		Field& f = s_fields[fi];
		if (!s_aa && f.r.w == 1 && f.r.h == 1) continue;
		const double du = f.r.cu - ex, dv = f.r.cv - ez, d = sqrt(du * du + dv * dv);
		const double nearEdge = d - f.r.rad;
		if (nearEdge > reach) {
			if (f.state && s_frames - f.lastUsed > 1200) { f.state = 0; f.rebuilds = 0; f.tufts.clear(); f.tufts.shrink_to_fit();
				f.next.clear(); f.next.shrink_to_fit(); f.objs.clear(); f.node.clear(); }
			continue; }
		f.lastUsed = s_frames;
		if (f.state == 2 && f.coarse && f.rebuilds < 3 && nearEdge < 1500.0 && (s_frames % 256) == (long)(fi % 256)) {
			long a = 0; unsigned char t = 0;
			if (bob_scenery_ground_cm((long)(f.r.cu * 100.0), (long)(f.r.cv * 100.0), &a, &t) >= 1) { f.state = 0; f.rebuilds++; } }
		if (f.state == 0) {
			f.nw = f.r.w / NODE + 2; f.nh = f.r.h / NODE + 2;
			f.node.assign((size_t)f.nw * f.nh, -1e30f); f.coarse = 0; f.buildRow = 0; f.next.clear();
			f.state = 1;
			if (s_parts & PART_OBJS) build_objects(f);
		}
		if (f.state == 1 && budget > 0.0) {
			const double t0 = now_ms();
			if (!(s_parts & PART_TUFTS) || build_tuft_rows((int)fi, f, budget)) { f.state = 2; s_built++; f.tufts.swap(f.next); f.next.clear();
				if (s_trace) { fprintf(stderr, "[airfield] field %zu built: %zu tufts, %zu objects (coarse ground %d)", fi, f.tufts.size(), f.objs.size(), f.coarse);
					for (size_t k = 0; k < f.objs.size() && k < 6; k++) fprintf(stderr, "%s kind %d at u %.0f v %.0f y %.1f", k ? ";" : ":",
						(int)f.objs[k].kind, f.objs[k].u, f.objs[k].v, f.objs[k].y);
					fprintf(stderr, "\n"); } }
			budget -= now_ms() - t0;
		}
		if (!visible(st, du, f.objs.empty() ? 0.0 : f.objs[0].y - ey, dv, f.r.rad + 20.0)) continue;
		if (s_parts & PART_OBJS)
			for (const Inst& q : f.objs) {
				const double ru = q.u - ex, rv = q.v - ez; if (ru * ru + rv * rv > o2) continue;
				const int k = (int)q.kind;
				push(k == 1 ? M_HANGAR : k == 2 ? M_HUT : k == 10 ? M_BOWSER : k == 11 ? M_TRACTOR : k == 30 ? M_TREE : k == 40 ? M_PEN_U : k == 41 ? M_PEN_E : k == 50 ? M_DUMP : k == 60 ? M_SOCK : k == 80 ? M_GUNPIT : k == 81 ? M_SLIGHT : k == 82 ? M_AMMO : k == 83 ? M_PREDICT : M_CREW, q, ex, ey, ez);
			}
		if ((s_parts & PART_TUFTS) && nearEdge <= s_dist)
			for (const Inst& q : f.tufts) {
				const double ru = q.u - ex, rv = q.v - ez, d2 = ru * ru + rv * rv;
				if (d2 > far2) continue;
				const int k = (int)q.kind;
				if (k >= 70) { if (d2 <= s_sdist2) push(M_STRIPE, q, ex, ey, ez); continue; }
				if (k >= 24) { if (d2 > s_ldist2) continue; }
				else if (d2 > near2 && k < 22) continue;
				push(M_TUFT0 + (k & 1), q, ex, ey, ez);
			}
	}
}

void draw(const BobScnState& st, int usew, float zf, float q33, float q43)
{
	size_t total = 0; for (int m = 0; m < M_COUNT; m++) total += s_draw[m].size();
	if (!total) return;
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
	GLint bSrc = GL_ONE, bDst = GL_ZERO; glGetIntegerv(GL_BLEND_SRC, &bSrc); glGetIntegerv(GL_BLEND_DST, &bDst);
	glGetIntegerv(GL_CULL_FACE_MODE, &cullMode); glGetIntegerv(GL_FRONT_FACE, &frontFace);

	if (cVA) glDisableClientState(GL_VERTEX_ARRAY); if (cCA) glDisableClientState(GL_COLOR_ARRAY);
	if (cTA) glDisableClientState(GL_TEXTURE_COORD_ARRAY); if (cFA) glDisableClientState(GL_FOG_COORD_ARRAY);
	if (cSA) glDisableClientState(GL_SECONDARY_COLOR_ARRAY); if (cNA) glDisableClientState(GL_NORMAL_ARRAY);
	glEnable(GL_DEPTH_TEST); glDepthFunc(GL_LEQUAL); glDepthMask(GL_TRUE);
	glDisable(GL_BLEND); glDisable(GL_ALPHA_TEST); glDisable(GL_FOG); glDisable(GL_TEXTURE_2D);
	glEnable(GL_CULL_FACE); glCullFace(GL_BACK); glFrontFace(GL_CCW);

	g.UseProgram(s_prog);
	{	const float* R = st.R; const float W = (float)st.scrW, H = (float)st.scrH;
		g.Uniform3f(u_C0, R[0], R[3], R[6]); g.Uniform3f(u_C1, R[1], R[4], R[7]); g.Uniform3f(u_C2, R[2], R[5], R[8]);
		g.Uniform4f(u_Proj, st.p11 * st.sx * 2.f / W, st.p22 * st.sy * 2.f / H, st.p34, st.p44);
		g.Uniform4f(u_Clip, 2.f * st.cx / W - 1.f, 1.f - 2.f * st.cy / H, q33, q43);
		g.Uniform4f(u_Clip2, zf, usew ? 1.f : 0.f, 0.f, 0.f);
		g.Uniform3f(u_Sun, st.sun[0], st.sun[1], st.sun[2]);
		const int fogOk = st.fogOn && (st.fogMode == 3 ? st.fogEnd > st.fogStart : (st.fogMode == 1 || st.fogMode == 2));
		g.Uniform4f(u_Fog, st.fogStart, st.fogEnd, fogOk ? 1.f : 0.f, (float)st.fogMode);
		const float* fc = st.fogColor;
		g.Uniform3f(u_FogCol, fc[0], fc[1], fc[2]);
		g.Uniform3f(u_Haze, fc[0]*0.85f + 0.15f*0.86f, fc[1]*0.85f + 0.15f*0.88f, fc[2]*0.85f + 0.15f*0.90f);
		g.Uniform3f(u_Glow, fc[0]*0.4f + 0.6f*1.00f, fc[1]*0.4f + 0.6f*0.96f, fc[2]*0.4f + 0.6f*0.86f);
		g.Uniform4f(u_Cam, 0.f, (float)(st.vy * 0.01), 0.f, 0.f);
		const float sy = st.sun[1]; float day = 0.25f + 0.75f * fminf(fmaxf((sy + 0.05f) / 0.40f, 0.f), 1.f);
		g.Uniform4f(u_Misc, st.fogDensity, (st.lookParts & 1) ? 1.f : 0.f, st.lookVis > 100.f ? st.lookVis : 40000.f, day);
	}
	g.BindBuffer(GL_ARRAY_BUFFER, s_vbo);
	g.EnableVertexAttribArray(0); g.EnableVertexAttribArray(1); g.EnableVertexAttribArray(2);
	g.VertexAttribPointer(0, 3, GL_FLOAT, GL_FALSE, sizeof(Vtx), (const void*)0);
	g.VertexAttribPointer(1, 3, GL_FLOAT, GL_FALSE, sizeof(Vtx), (const void*)(3 * sizeof(float)));
	g.VertexAttribPointer(2, 3, GL_FLOAT, GL_FALSE, sizeof(Vtx), (const void*)(6 * sizeof(float)));
	g.BindBuffer(GL_ARRAY_BUFFER, s_ibo);
	const size_t bytes = all.size() * sizeof(GInst);
	if (bytes > s_iboCap) s_iboCap = bytes + bytes / 2;
	g.BufferData(GL_ARRAY_BUFFER, (ptrdiff_t)s_iboCap, 0, 0x88E0 );
	g.BufferSubData(GL_ARRAY_BUFFER, 0, (ptrdiff_t)bytes, all.data());
	g.EnableVertexAttribArray(3); g.EnableVertexAttribArray(4);
	g.VertexAttribDivisor(3, 1); g.VertexAttribDivisor(4, 1);
	for (int m = 0; m < M_COUNT; m++) {
		const size_t n = s_draw[m].size(); if (!n || !s_mesh[m].count) continue;
		const size_t o = start[m] * sizeof(GInst);
		g.VertexAttribPointer(3, 4, GL_FLOAT, GL_FALSE, sizeof(GInst), (const void*)o);
		g.VertexAttribPointer(4, 4, GL_FLOAT, GL_FALSE, sizeof(GInst), (const void*)(o + 4 * sizeof(float)));
		const int twoSided = (m == M_TUFT0 || m == M_TUFT1 || m == M_SOCK || m == M_STRIPE);
		if (twoSided) glDisable(GL_CULL_FACE);
		if (m == M_STRIPE) { glEnable(GL_BLEND); glBlendFunc(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA); glDepthMask(GL_FALSE); }
		g.DrawArraysInstanced(GL_TRIANGLES, s_mesh[m].first, s_mesh[m].count, (GLsizei)n);
		if (m == M_STRIPE) { glDisable(GL_BLEND); glDepthMask(GL_TRUE); }
		if (twoSided) glEnable(GL_CULL_FACE);
	}
	g.VertexAttribDivisor(3, 0); g.VertexAttribDivisor(4, 0);
	for (int a = 0; a < 5; a++) g.DisableVertexAttribArray((GLuint)a);
	g.BindBuffer(GL_ARRAY_BUFFER, (GLuint)prevAB);
	g.UseProgram((GLuint)prevProg);
	if (cVA) glEnableClientState(GL_VERTEX_ARRAY); else glDisableClientState(GL_VERTEX_ARRAY);
	if (cCA) glEnableClientState(GL_COLOR_ARRAY); if (cTA) glEnableClientState(GL_TEXTURE_COORD_ARRAY);
	if (cFA) glEnableClientState(GL_FOG_COORD_ARRAY); if (cSA) glEnableClientState(GL_SECONDARY_COLOR_ARRAY);
	if (cNA) glEnableClientState(GL_NORMAL_ARRAY);
	if (!eDT) glDisable(GL_DEPTH_TEST); glDepthFunc((GLenum)dFunc); glDepthMask(dMask);
	glBlendFunc((GLenum)bSrc, (GLenum)bDst);
	if (eBL) glEnable(GL_BLEND); if (eAT) glEnable(GL_ALPHA_TEST); if (eFG) glEnable(GL_FOG); if (eTX) glEnable(GL_TEXTURE_2D);
	if (eCF) glEnable(GL_CULL_FACE); else glDisable(GL_CULL_FACE);
	glCullFace((GLenum)cullMode); glFrontFace((GLenum)frontFace);
}

}

static long s_lastTotal = 0;
extern "C" int bob_afd_collect(const BobScnState* stp)
{
	if (!afd_on() || !stp || !s_parts) return 0;
	const double t0 = now_ms();
	if (!afd_file() || !gl_init()) return 0;
	s_frames++;
	collect(*stp);
	size_t total = 0; for (int m = 0; m < M_COUNT; m++) total += s_draw[m].size();
	s_instSum += (long)total; s_lastTotal = (long)total;
	const double ms = now_ms() - t0; s_cpuMs += ms; if (ms > s_cpuMax) s_cpuMax = ms; s_statN++;
	if (s_trace && (s_frames % 300) == 0) {
		long nb = 0, nt = 0; for (auto& f : s_fields) if (f.state == 2) { nb++; nt += (long)f.tufts.size(); }
		size_t no = 0; for (int m = M_HANGAR; m < M_COUNT; m++) no += s_draw[m].size();
		fprintf(stderr, "[airfield] frame %ld: %.0f instances/frame (this frame: %zu tufts, %zu objects), %ld fields ready (%ld tufts held), "
		        "built %ld, CPU %.2f ms mean (max %.2f) to collect, ground reads %ld (%ld misses), camera u %.0f v %.0f h %.0f m\n",
		        stp->frameNo, s_statN ? (double)s_instSum / s_statN : 0.0, s_draw[M_TUFT0].size() + s_draw[M_TUFT1].size(), no, nb, nt,
		        s_built, s_statN ? s_cpuMs / s_statN : 0.0, s_cpuMax, s_groundCalls, s_groundMiss, stp->vx * 0.01, stp->vz * 0.01, stp->vy * 0.01);
		s_cpuMs = s_cpuMax = 0; s_statN = s_instSum = 0;
		fflush(stderr);
	}
	return (int)total;
}

extern "C" void bob_afd_draw(const BobScnState* stp, int usew, float zfactor, float q33, float q43)
{
	if (!stp || s_gl <= 0 || !s_lastTotal) return;
	draw(*stp, usew, zfactor, q33, q43);
	s_lastTotal = 0;
}

// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "bob_landmarks.h"
#include "bob_scenery.h"
#include <SDL.h>
#include <SDL_opengl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <math.h>
#include <string>
#include <algorithm>
#include <vector>

extern "C" int bob_coarse_ground_cm(long x_cm, long z_cm);
extern "C" void bob_scenery_exclude_buildings(double u_m, double v_m, double radius_m) __attribute__((weak));

namespace {

int s_on = -1, s_trace = 0; double s_dist = 15000.0;
int lm_on(void)
{
	if (s_on < 0) {
		const char* sc = getenv("BOB_SCENERY3D");
		const char* e = getenv("BOB_LANDMARKS");
		s_on = (sc && atoi(sc) == 0) ? 0 : (e ? (atoi(e) != 0) : 1);
		const char* d = getenv("BOB_LANDMARKS_DIST"); if (d && atof(d) > 100.0) s_dist = atof(d);
		const char* t = getenv("BOB_TRACE_LANDMARKS"); s_trace = (t && *t && *t != '0') ? 1 : 0;
		fprintf(stderr, "[landmarks] LANDMARKS-1 %s (dist %.0f m)%s\n", s_on ? "ON" : "OFF", s_dist,
		        s_on ? "; BOB_LANDMARKS=0 turns them off" : (sc && atoi(sc) == 0 ? " (the scenery pass is off)" : ""));
	}
	return s_on;
}

struct Vtx { float x, y, z, nx, ny, nz, shade, pad; };
struct GInst { float a0[4], a1[4]; };
enum { M_BOX, M_ROOF, M_PYR, M_CYL, M_CYL8, M_CONE, M_PYR8, M_DOME, M_COUNT };
const char* MESH_NAME[M_COUNT] = { "box", "roof", "pyr", "cyl", "cyl8", "cone", "pyr8", "dome" };
struct Mesh { int first = 0, count = 0; };
Mesh s_mesh[M_COUNT];
std::vector<Vtx> s_vtx;

void tri(const float* a, const float* b, const float* c, const float* na, const float* nb, const float* nc, const float* out)
{
	const float e1[3] = { b[0]-a[0], b[1]-a[1], b[2]-a[2] }, e2[3] = { c[0]-a[0], c[1]-a[1], c[2]-a[2] };
	const float n[3] = { e1[1]*e2[2]-e1[2]*e2[1], e1[2]*e2[0]-e1[0]*e2[2], e1[0]*e2[1]-e1[1]*e2[0] };
	const bool flip = n[0]*out[0] + n[1]*out[1] + n[2]*out[2] > 0.f;
	const float* p[3] = { a, flip ? c : b, flip ? b : c }; const float* q[3] = { na, flip ? nc : nb, flip ? nb : nc };
	for (int k = 0; k < 3; k++) { Vtx v = { p[k][0], p[k][1], p[k][2], q[k][0], q[k][1], q[k][2], 1.f, 0.f }; s_vtx.push_back(v); }
}
void ftri(const float* a, const float* b, const float* c)
{
	const float e1[3] = { b[0]-a[0], b[1]-a[1], b[2]-a[2] }, e2[3] = { c[0]-a[0], c[1]-a[1], c[2]-a[2] };
	float n[3] = { e1[1]*e2[2]-e1[2]*e2[1], e1[2]*e2[0]-e1[0]*e2[2], e1[0]*e2[1]-e1[1]*e2[0] };
	const float m[3] = { (a[0]+b[0]+c[0]) / 3.f, (a[1]+b[1]+c[1]) / 3.f - 0.5f, (a[2]+b[2]+c[2]) / 3.f };
	if (n[0]*m[0] + n[1]*m[1] + n[2]*m[2] < 0.f) { n[0] = -n[0]; n[1] = -n[1]; n[2] = -n[2]; }
	const float l = sqrtf(n[0]*n[0] + n[1]*n[1] + n[2]*n[2]); if (l > 0.f) { n[0] /= l; n[1] /= l; n[2] /= l; }
	tri(a, b, c, n, n, n, n);
}
void fquad(const float* a, const float* b, const float* c, const float* d) { ftri(a, b, c); ftri(a, c, d); }
void begin(int m) { s_mesh[m].first = (int)s_vtx.size(); }
void end(int m) { s_mesh[m].count = (int)s_vtx.size() - s_mesh[m].first; }
void make_meshes(void)
{
	const float A[3] = {-.5f,0,-.5f}, B[3] = {.5f,0,-.5f}, C[3] = {.5f,0,.5f}, D[3] = {-.5f,0,.5f};
	const float At[3] = {-.5f,1,-.5f}, Bt[3] = {.5f,1,-.5f}, Ct[3] = {.5f,1,.5f}, Dt[3] = {-.5f,1,.5f};
	begin(M_BOX);  fquad(A, B, Bt, At); fquad(B, C, Ct, Bt); fquad(C, D, Dt, Ct); fquad(D, A, At, Dt); fquad(At, Bt, Ct, Dt); end(M_BOX);
	{ const float R0[3] = {0,1,-.5f}, R1[3] = {0,1,.5f};
	  begin(M_ROOF); fquad(A, D, R1, R0); fquad(C, B, R0, R1); ftri(B, A, R0); ftri(D, C, R1); end(M_ROOF); }
	{ const float T[3] = {0,1,0};
	  begin(M_PYR); ftri(A, B, T); ftri(B, C, T); ftri(C, D, T); ftri(D, A, T); end(M_PYR); }
	auto ring = [](int n, int k, float r, float y, float* p) { const float a = 6.2831853f * (k + 0.5f) / n; p[0] = r * sinf(a); p[1] = y; p[2] = r * cosf(a); };
	for (int pass = 0; pass < 2; pass++) {
		const int n = pass ? 8 : 16, mc = pass ? M_CYL8 : M_CYL, mk = pass ? M_PYR8 : M_CONE;
		begin(mc);
		for (int k = 0; k < n; k++) {
			float a0[3], a1[3], b0[3], b1[3]; ring(n, k, .5f, 0, a0); ring(n, k + 1, .5f, 0, a1); ring(n, k, .5f, 1, b0); ring(n, k + 1, .5f, 1, b1);
			const float top[3] = {0,1,0};
			if (pass) fquad(a0, a1, b1, b0);
			else { const float n0[3] = {a0[0]*2, 0, a0[2]*2}, n1[3] = {a1[0]*2, 0, a1[2]*2}, o[3] = {a0[0]+a1[0], 0, a0[2]+a1[2]};
			       tri(a0, a1, b1, n0, n1, n1, o); tri(a0, b1, b0, n0, n1, n0, o); }
			const float up[3] = {0,1,0}; tri(b0, b1, top, up, up, up, up);
		}
		end(mc);
		begin(mk);
		for (int k = 0; k < n; k++) {
			float a0[3], a1[3]; ring(n, k, .5f, 0, a0); ring(n, k + 1, .5f, 0, a1); const float T[3] = {0,1,0};
			if (pass) ftri(a0, a1, T);
			else { const float n0[3] = {a0[0]*2, .5f, a0[2]*2}, n1[3] = {a1[0]*2, .5f, a1[2]*2}, nt[3] = {(a0[0]+a1[0]), .5f, (a0[2]+a1[2])};
			       tri(a0, a1, T, n0, n1, nt, nt); }
		}
		end(mk);
	}
	begin(M_DOME);
	{ const int n = 16, st = 6;
	  for (int s = 0; s < st; s++) for (int k = 0; k < n; k++) {
		const float t0 = 1.5707963f * s / st, t1 = 1.5707963f * (s + 1) / st;
		float p[4][3], q[4][3]; const float ks[4] = { (float)k, (float)k + 1, (float)k + 1, (float)k }, ts[4] = { t0, t0, t1, t1 };
		for (int i = 0; i < 4; i++) { const float a = 6.2831853f * ks[i] / n;
			p[i][0] = .5f * cosf(ts[i]) * sinf(a); p[i][1] = sinf(ts[i]); p[i][2] = .5f * cosf(ts[i]) * cosf(a);
			q[i][0] = cosf(ts[i]) * sinf(a); q[i][1] = sinf(ts[i]) * .5f; q[i][2] = cosf(ts[i]) * cosf(a); }
		const float o[3] = { q[0][0], q[0][1] + .01f, q[0][2] };
		tri(p[0], p[1], p[2], q[0], q[1], q[2], o);
		if (s < st - 1) tri(p[0], p[2], p[3], q[0], q[2], q[3], o);
	  } }
	end(M_DOME);
}

struct Part { int mesh; float x, y, z, sx, sy, sz, yaw; float kind; int own; };
struct Landmark {
	std::string id, name; double u = 0, v = 0, heading = 0, radius = 50, top = 50;
	std::vector<Part> parts;
	std::vector<float> excl;
	int ready = 0, coarse = 0; float y = 0; std::vector<float> py, ph, po;
};
std::vector<Landmark> s_lm;
int s_fileState = 0;

void part_uv(const Landmark& L, const Part& p, double* u, double* v);
int cliffs_on(void)
{
	static int on = -1;
	if (on < 0) { const char* e = getenv("BOB_PERIOD_CLIFFS"); on = (e && *e) ? (atoi(e) != 0) : 0; }
	return on;
}
std::string beside(const char* f, const char* name)
{
	std::string p = f; size_t sl = p.rfind('/');
	return (sl == std::string::npos ? std::string() : p.substr(0, sl + 1)) + name;
}
std::string data_path(const char* env, const char* name)
{
	if (const char* f = getenv(env)) return f;
	if (const char* s = getenv("BOB_SCENERY_FILE")) return beside(s, name);
	if (const char* g = getenv("BOB_PERIOD_GROUND_FILE")) return beside(g, name);
	return std::string("Landscap/") + name;
}
int parse_file(const std::string& path, const char* magicWord, int* npartsOut, size_t* ncolsOut);
int load_file(void)
{
	if (s_fileState) return s_fileState > 0;
	s_fileState = -1;
	const std::string path = data_path("BOB_LANDMARKS_FILE", "bobmrk1.txt");
	int nparts = 0; size_t ncols = 0;
	const int n = parse_file(path, "BOBMRK1", &nparts, &ncols);
	if (n >= 0)
		fprintf(stderr, "[landmarks] %s: %d landmarks, %d parts, %zu colours\n", path.c_str(), n, nparts, ncols);
	if (cliffs_on()) {
		const std::string cp = data_path("BOB_PERIOD_CLIFFS_FILE", "bobclf1.txt");
		int cparts = 0; size_t cc = 0;
		const int m = parse_file(cp, "BOBCLF1", &cparts, &cc);
		if (m >= 0) fprintf(stderr, "[landmarks] TERRAIN-PG-CLIFFS-2 ON: %s: %d cliff stretches, %d chalk faces; BOB_PERIOD_CLIFFS=0 turns them off\n", cp.c_str(), m, cparts);
	} else fprintf(stderr, "[landmarks] TERRAIN-PG-CLIFFS-2 OFF (BOB_PERIOD_CLIFFS=0)\n");
	if (s_lm.empty()) return 0;
	s_fileState = 1;
	for (auto& L : s_lm) {
		if (bob_scenery_exclude_buildings)
			for (size_t k = 0; k + 2 < L.excl.size(); k += 3) {
				Part p; memset(&p, 0, sizeof p); p.x = L.excl[k]; p.z = L.excl[k + 1]; double u, v; part_uv(L, p, &u, &v);
				bob_scenery_exclude_buildings(u, v, L.excl[k + 2]); }
		if (s_trace) fprintf(stderr, "[landmarks]   %-16s u %.1f v %.1f heading %.1f radius %.0f m, %zu parts: %s\n", L.id.c_str(), L.u, L.v, L.heading, L.radius, L.parts.size(), L.name.c_str());
	}
	return 1;
}
int parse_file(const std::string& path, const char* magicWord, int* npartsOut, size_t* ncolsOut)
{
	FILE* fp = fopen(path.c_str(), "r");
	if (!fp) { fprintf(stderr, "[landmarks] %s: cannot open -- none of its models\n", path.c_str()); return -1; }
	const size_t first = s_lm.size();
	char line[1024]; int ln = 0, bad = 0, nparts = 0; bool magic = false;
	struct Col { std::string name; float kind; }; std::vector<Col> cols;
	Landmark* cur = 0;
	while (fgets(line, sizeof line, fp)) {
		ln++;
		char* h = strchr(line, '#'); if (h) *h = 0;
		char w[8][128]; int n = sscanf(line, "%127s %127s %127s %127s %127s %127s %127s %127s", w[0], w[1], w[2], w[3], w[4], w[5], w[6], w[7]);
		if (n <= 0) continue;
		if (!magic) { if (strcmp(w[0], magicWord) != 0) break; magic = true; continue; }
		if (!strcmp(w[0], "colour") && n >= 5) {
			const int r = (int)lround(atof(w[2]) * 255.0), g = (int)lround(atof(w[3]) * 255.0), b = (int)lround(atof(w[4]) * 255.0);
			auto cl = [](int x) { return x < 0 ? 0 : x > 255 ? 255 : x; };
			cols.push_back({ w[1], -(float)(cl(r) * 65536 + cl(g) * 256 + cl(b)) });
		} else if (!strcmp(w[0], "landmark") && n >= 7) {
			s_lm.push_back(Landmark()); cur = &s_lm.back();
			cur->id = w[1]; cur->u = atof(w[2]); cur->v = atof(w[3]); cur->heading = atof(w[4]); cur->radius = atof(w[5]); cur->top = atof(w[6]);
			const char* q = strchr(line, '"'); if (q) { const char* q2 = strchr(q + 1, '"'); cur->name = q2 ? std::string(q + 1, q2) : std::string(q + 1); }
		} else if (!strcmp(w[0], "part") && cur) {
			char m[64], c[64], o[16] = ""; float f[8];
			if (sscanf(line, " part %63s %f %f %f %f %f %f %f %63s %15s", m, &f[0], &f[1], &f[2], &f[3], &f[4], &f[5], &f[6], c, o) < 9) { bad++; continue; }
			Part p; p.mesh = -1; for (int k = 0; k < M_COUNT; k++) if (!strcmp(m, MESH_NAME[k])) p.mesh = k;
			p.kind = 0.f; bool found = false; for (auto& cc : cols) if (cc.name == c) { p.kind = cc.kind; found = true; }
			if (p.mesh < 0 || !found) { bad++; continue; }
			p.x = f[0]; p.y = f[1]; p.z = f[2]; p.sx = f[3]; p.sy = f[4]; p.sz = f[5]; p.yaw = f[6]; p.own = !strcmp(o, "own") ? 1 : !strcmp(o, "cliff") ? 2 : !strcmp(o, "chalkface") ? 3 : 0;
			if (p.own == 2 && !cliffs_on()) continue;
			cur->parts.push_back(p); nparts++;
		} else if (!strcmp(w[0], "exclude") && cur && n >= 4) {
			cur->excl.push_back((float)atof(w[1])); cur->excl.push_back((float)atof(w[2])); cur->excl.push_back((float)atof(w[3]));
		} else if (!strcmp(w[0], "end")) cur = 0;
		else bad++;
	}
	fclose(fp);
	if (!magic) { fprintf(stderr, "[landmarks] %s: not a %s file -- none of its models\n", path.c_str(), magicWord); s_lm.resize(first); return -1; }
	if (bad) fprintf(stderr, "[landmarks] %s: %d lines not understood: skipped\n", path.c_str(), bad);
	*npartsOut = nparts; *ncolsOut = cols.size();
	return (int)(s_lm.size() - first);
}

int s_coarseHit = 0; double s_eu = 0, s_ev = 0;
int ground_m(double u, double v, float* y, int allowCoarse)
{
	long a = 0; unsigned char t = 0;
	const int nearCam = (u - s_eu) * (u - s_eu) + (v - s_ev) * (v - s_ev) < 1500.0 * 1500.0;
	if (nearCam && bob_scenery_ground_cm((long)floor(u * 100.0), (long)floor(v * 100.0), &a, &t) >= 1) { *y = (float)(a * 0.01); return 1; }
	if (allowCoarse) { const int c = bob_coarse_ground_cm((long)floor(u * 100.0), (long)floor(v * 100.0));
		if (c >= 0) { *y = (float)(c * 0.01); s_coarseHit = 1; return 1; } }
	return 0;
}
void part_uv(const Landmark& L, const Part& p, double* u, double* v)
{
	const double th = L.heading * 3.141592653589793 / 180.0, c = cos(th), s = sin(th);
	*u = L.u + c * p.x + s * p.z; *v = L.v - s * p.x + c * p.z;
}
struct CfSample { int ok; int dh; float yf; float g[64]; };
std::vector<CfSample> s_cf;
void chalkface_sample(Landmark& L, size_t k, double u, double v)
{
	if (s_cf.size() < L.parts.size()) s_cf.resize(L.parts.size());
	CfSample& c = s_cf[k]; c.ok = 0; L.ph[k] = 0.f;
	const Part& p = L.parts[k];
	const double th = (L.heading + p.yaw) * 3.141592653589793 / 180.0, jx = cos(th), jz = -sin(th);
	const int nSea = 20, nIn = (int)(p.y / 10.f), nAll = nSea + nIn + 1;
	if (nIn < 1 || nAll > 64) return;
	for (int d = 0; d < nAll; d++) { const double s3 = (d - nSea) * 10.0; if (!ground_m(u + jx * s3, v + jz * s3, &c.g[d], 1)) return; }
	float yf = 1e9f, yt = -1e9f;
	for (int d = 0; d <= nSea; d++) if (c.g[d] < yf) yf = c.g[d];
	for (int d = nSea; d < nAll; d++) if (c.g[d] > yt) yt = c.g[d];
	if (yt - yf < 6.f) return;
	int dh = 0; while (dh < nAll - 1 && c.g[dh] < yf + 0.35f * (yt - yf)) dh++;
	c.ok = 1; c.dh = dh; c.yf = yf;
}
void chalkface_finish(Landmark& L)
{
	const size_t n = L.parts.size();
	std::vector<int> idx; for (size_t k = 0; k < n; k++) if (L.parts[k].own == 3 && k < s_cf.size() && s_cf[k].ok) idx.push_back((int)k);
	const int m = (int)idx.size(), nSea = 20;
	std::vector<float> pos(m), top(m);
	for (int i = 0; i < m; i++) {
		float sum = 0.f; int c = 0;
		for (int j = i - 3; j <= i + 3; j++) if (j >= 0 && j < m) { sum += (float)s_cf[idx[j]].dh; c++; }
		pos[i] = sum / c;
		const CfSample& cs = s_cf[idx[i]]; const int nAll = nSea + (int)(L.parts[idx[i]].y / 10.f) + 1, d0 = (int)lroundf(pos[i]);
		float t = cs.g[d0 < nAll ? d0 : nAll - 1]; for (int d = d0; d < nAll && d <= d0 + 6; d++) if (cs.g[d] > t) t = cs.g[d];
		top[i] = t;
	}
	for (int i = 0; i < m; i++) {
		float sum = 0.f; int c = 0;
		for (int j = i - 2; j <= i + 2; j++) if (j >= 0 && j < m) { sum += top[j]; c++; }
		const int k = idx[i]; const CfSample& cs = s_cf[k]; const float t = sum / c;
		if (t - cs.yf < 6.f) continue;
		L.po[k] = -(pos[i] - nSea) * 10.f;
		L.py[k] = cs.yf - 3.f; L.ph[k] = (t + L.parts[k].sy) - L.py[k];
	}
}
int build(Landmark& L)
{
	s_coarseHit = 0;
	if (!ground_m(L.u, L.v, &L.y, 1)) return 0;
	L.py.assign(L.parts.size(), L.y); L.ph.assign(L.parts.size(), 0.f); L.po.assign(L.parts.size(), 0.f);
	for (size_t k = 0; k < L.parts.size(); k++) {
		const Part& p = L.parts[k];
		L.ph[k] = p.sy;
		if (!p.own) continue;
		double u, v; part_uv(L, p, &u, &v); float y;
		if (p.own == 1) { if (ground_m(u, v, &y, 1)) L.py[k] = y; continue; }
		if (p.own == 3) { chalkface_sample(L, k, u, v); continue; }
		const double th = (L.heading + p.yaw) * 3.141592653589793 / 180.0, ix = cos(th), iz = -sin(th);
		float yt = 0.f, g[21]; int ok = ground_m(u + ix * p.y, v + iz * p.y, &yt, 1);
		float yf = 1e9f;
		for (int d = 0; ok && d <= 20; d++) { if (!ground_m(u - ix * d * 10.0, v - iz * d * 10.0, &g[d], 1)) ok = 0; else if (g[d] < yf) yf = g[d]; }
		if (!ok || yt - yf < 6.f) { L.ph[k] = 0.f; continue; }
		int dm = 0; while (dm < 20 && g[dm] > yf + 0.5f * (yt - yf)) dm++;
		L.po[k] = dm * 10.f - 5.f; if (L.po[k] < 0.f) L.po[k] = 0.f;
		L.py[k] = yf - 3.f; L.ph[k] = (yt + p.sy) - L.py[k];
	}
	chalkface_finish(L);
	L.coarse = s_coarseHit; L.ready = 1;
	if (s_trace) {
		int nc = 0, nf = 0; float hmax = 0.f;
		for (size_t k = 0; k < L.parts.size(); k++) if (L.parts[k].own >= 2) { nc++; if (L.ph[k] > 0.f) { nf++; if (L.ph[k] > hmax) hmax = L.ph[k]; } }
		fprintf(stderr, "[landmarks] %s stands on ground %.1f m (%s)", L.id.c_str(), L.y, L.coarse ? "coarse grid, rebuilt when near" : "landscape blocks");
		if (nc) fprintf(stderr, "; cliff faces %d of %d (rise >= 6 m), highest %.0f m", nf, nc, hmax);
		fprintf(stderr, "\n");
	}
	return 1;
}

std::vector<GInst> s_draw[M_COUNT];
size_t s_total = 0; long s_frames = 0, s_lmDrawn = 0;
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

typedef void (*PGenBuffers)(GLsizei, GLuint*); typedef void (*PBindBuffer)(GLenum, GLuint);
typedef void (*PBufferData)(GLenum, ptrdiff_t, const void*, GLenum); typedef void (*PBufferSubData)(GLenum, ptrdiff_t, ptrdiff_t, const void*);
typedef void (*PVertexAttribPointer)(GLuint, GLint, GLenum, GLboolean, GLsizei, const void*);
typedef void (*PDrawArraysInstanced)(GLenum, GLint, GLsizei, GLsizei);
struct { PGenBuffers GenBuffers; PBindBuffer BindBuffer; PBufferData BufferData; PBufferSubData BufferSubData;
         PVertexAttribPointer VertexAttribPointer; PDrawArraysInstanced DrawArraysInstanced; } g;
int s_gl = 0; GLuint s_vbo = 0, s_ibo = 0; size_t s_iboCap = 0;
int gl_init(void)
{
	if (s_gl) return s_gl > 0;
	s_gl = -1;
	g.GenBuffers = (PGenBuffers)SDL_GL_GetProcAddress("glGenBuffers"); g.BindBuffer = (PBindBuffer)SDL_GL_GetProcAddress("glBindBuffer");
	g.BufferData = (PBufferData)SDL_GL_GetProcAddress("glBufferData"); g.BufferSubData = (PBufferSubData)SDL_GL_GetProcAddress("glBufferSubData");
	g.VertexAttribPointer = (PVertexAttribPointer)SDL_GL_GetProcAddress("glVertexAttribPointer");
	g.DrawArraysInstanced = (PDrawArraysInstanced)SDL_GL_GetProcAddress("glDrawArraysInstanced");
	if (!g.DrawArraysInstanced) g.DrawArraysInstanced = (PDrawArraysInstanced)SDL_GL_GetProcAddress("glDrawArraysInstancedARB");
	if (!g.GenBuffers || !g.BindBuffer || !g.BufferData || !g.BufferSubData || !g.VertexAttribPointer || !g.DrawArraysInstanced) {
		fprintf(stderr, "[landmarks] a GL entry point is missing -- landmarks off\n"); return 0; }
	make_meshes();
	GLint prevAB = 0; glGetIntegerv(GL_ARRAY_BUFFER_BINDING, &prevAB);
	g.GenBuffers(1, &s_vbo); g.BindBuffer(GL_ARRAY_BUFFER, s_vbo);
	g.BufferData(GL_ARRAY_BUFFER, (ptrdiff_t)(s_vtx.size() * sizeof(Vtx)), s_vtx.data(), 0x88E4 );
	g.GenBuffers(1, &s_ibo);
	g.BindBuffer(GL_ARRAY_BUFFER, (GLuint)prevAB);
	s_gl = 1;
	fprintf(stderr, "[landmarks] GL ready: %zu mesh vertices in %d unit shapes\n", s_vtx.size(), (int)M_COUNT);
	return 1;
}

}

extern "C" int bob_landmarks_collect(const BobScnState* stp)
{
	s_total = 0;
	if (!lm_on() || !stp) return 0;
	if (!load_file() || s_lm.empty()) return 0;
	const BobScnState& st = *stp;
	for (int m = 0; m < M_COUNT; m++) s_draw[m].clear();
	s_frames++;
	const double ex = st.vx * 0.01, ey = st.vy * 0.01, ez = st.vz * 0.01, far2 = s_dist * s_dist;
	s_eu = ex; s_ev = ez;
	int drawn = 0;
	for (auto& L : s_lm) {
		const double du = L.u - ex, dv = L.v - ez, d2 = du * du + dv * dv;
		if (d2 > far2) continue;
		if (L.ready && L.coarse && d2 < 1200.0 * 1200.0 && (s_frames % 16) == 0) { float yy; if (ground_m(L.u, L.v, &yy, 0)) L.ready = 0; }
		if (!L.ready && !build(L)) continue;
		if (!visible(st, du, L.y + L.top * 0.5 - ey, dv, L.radius + L.top * 0.5)) continue;
		drawn++;
		const double th = L.heading * 3.141592653589793 / 180.0;
		for (size_t k = 0; k < L.parts.size(); k++) {
			const Part& p = L.parts[k]; if (L.ph[k] <= 0.f) continue;
			double u, v; part_uv(L, p, &u, &v);
			if (L.po[k] != 0.f) { const double t2 = (L.heading + p.yaw) * 3.141592653589793 / 180.0; u -= cos(t2) * L.po[k]; v += sin(t2) * L.po[k]; }
			GInst gi = { { (float)(u - ex), (float)(L.py[k] + (p.own >= 2 ? 0.f : p.y) - ey), (float)(v - ez), (float)(th + p.yaw * 3.141592653589793 / 180.0) },
			             { p.sx, L.ph[k], p.sz, p.kind } };
			s_draw[p.mesh].push_back(gi); s_total++;
		}
	}
	s_lmDrawn += drawn;
	if (s_trace && (s_frames % 300) == 0) {
		const float* R = st.R;
		fprintf(stderr, "[landmarks] frame %ld: %d landmarks, %zu parts drawn this frame (mean %.1f landmarks/frame); camera u %.0f v %.0f "
		        "y %.0f m looking %.0f deg, pitch %.0f deg\n", s_frames, drawn, s_total, (double)s_lmDrawn / 300.0, ex, ez, ey,
		        fmod(atan2(R[2], R[8]) * 57.29577951 + 360.0, 360.0), atan2(R[5], sqrt(R[2] * R[2] + R[8] * R[8])) * 57.29577951);
		s_lmDrawn = 0; }
	if (s_total && !gl_init()) { s_total = 0; return 0; }
	return (int)s_total;
}

extern "C" void bob_landmarks_draw(int nocull)
{
	if (!s_total || s_gl <= 0) return;
	static std::vector<GInst> all; all.clear(); all.reserve(s_total);
	size_t start[M_COUNT];
	for (int m = 0; m < M_COUNT; m++) { start[m] = all.size(); all.insert(all.end(), s_draw[m].begin(), s_draw[m].end()); }
	g.BindBuffer(GL_ARRAY_BUFFER, s_vbo);
	g.VertexAttribPointer(0, 3, GL_FLOAT, GL_FALSE, sizeof(Vtx), (const void*)0);
	g.VertexAttribPointer(1, 3, GL_FLOAT, GL_FALSE, sizeof(Vtx), (const void*)(3 * sizeof(float)));
	g.VertexAttribPointer(2, 1, GL_FLOAT, GL_FALSE, sizeof(Vtx), (const void*)(6 * sizeof(float)));
	g.BindBuffer(GL_ARRAY_BUFFER, s_ibo);
	const size_t bytes = all.size() * sizeof(GInst);
	if (bytes > s_iboCap) s_iboCap = bytes + bytes / 2 + 4096;
	g.BufferData(GL_ARRAY_BUFFER, (ptrdiff_t)s_iboCap, 0, 0x88E0 );
	g.BufferSubData(GL_ARRAY_BUFFER, 0, (ptrdiff_t)bytes, all.data());
	if (!nocull) { glEnable(GL_CULL_FACE); glCullFace(GL_BACK); glFrontFace(GL_CCW); }
	for (int m = 0; m < M_COUNT; m++) {
		const size_t n = s_draw[m].size(); if (!n || !s_mesh[m].count) continue;
		const size_t o = start[m] * sizeof(GInst);
		g.VertexAttribPointer(3, 4, GL_FLOAT, GL_FALSE, sizeof(GInst), (const void*)o);
		g.VertexAttribPointer(4, 4, GL_FLOAT, GL_FALSE, sizeof(GInst), (const void*)(o + 4 * sizeof(float)));
		g.DrawArraysInstanced(GL_TRIANGLES, s_mesh[m].first, s_mesh[m].count, (GLsizei)n);
	}
}

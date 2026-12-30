// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "bob_period_smoke.h"
#include "bob_scenery.h"
#include "bob_period_bombsmoke.h"
#include <SDL.h>
#include <SDL_opengl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <math.h>
#include <thread>
#include <atomic>
#include <vector>
#include <algorithm>
#include <string>
long bob_pg_inflate(const unsigned char* src, unsigned long n, unsigned char* out, unsigned long cap);
extern "C" int bob_coarse_ground_cm(long x_cm, long z_cm);

namespace {

int s_on = -1, s_trace = 0, s_max = 200;
const double BLOCK_M = 1310.72, VIS_M = 12000.0;
struct Site { float u, v, h, s; };
std::vector<Site>* s_sites = 0;
std::atomic<int> s_ready(0);
int s_armed = 0, s_usew = 0; float s_zf = 1.f, s_q33 = 1.f, s_q43 = 0.f;
const int TW = 64, TH = 256;
GLuint s_tex = 0; int s_texState = 0;
unsigned char* s_texPx = 0;
long s_drawn = 0;
int s_docksOn = -1; int s_blitz = 0, s_lastLoggedBlitz = -1, s_dockTraceDue = 0; long s_date = 0, s_lastLoggedDate = -1; long s_dockDrawn = 0;
struct Dock { const char* name; float u, v; };
const Dock k_docks[] = { { "London Docks", 288188.f, 351956.f }, { "Surrey Docks N", 289486.f, 351387.f },
                         { "Surrey Docks S", 289767.f, 350916.f }, { "West India Docks", 290519.f, 352006.f },
                         { "Royal Victoria Dock", 293569.f, 352228.f } };
const int NDOCK = (int)(sizeof(k_docks) / sizeof(k_docks[0]));
const double DOCK_VIS_M = 40000.0;
typedef void (*PfnUseProgram)(GLuint);
typedef void (*PfnActiveTexture)(GLenum);
PfnUseProgram p_UseProgram = 0; PfnActiveTexture p_ActiveTexture = 0;

inline uint32_t hash3(uint32_t x, uint32_t y, uint32_t s)
{
	uint32_t h = x * 0x8da6b343u ^ y * 0xd8163841u ^ s * 0xcb1ab31fu;
	h ^= h >> 13; h *= 0x85ebca6bu; h ^= h >> 16; h *= 0xc2b2ae35u; h ^= h >> 15;
	return h;
}
inline double h01(uint32_t x, uint32_t y, uint32_t s) { return (hash3(x, y, s) & 0xffffff) / 16777216.0; }
inline double smooth(double e0, double e1, double x) { double t = (x - e0) / (e1 - e0); t = t < 0 ? 0 : (t > 1 ? 1 : t); return t * t * (3 - 2 * t); }
inline double lat(int x, int y, int px, int py, uint32_t seed) { x %= px; if (x < 0) x += px; y %= py; if (y < 0) y += py; return h01((uint32_t)x, (uint32_t)y, seed); }
double vnoise(double u, double v, int fx, int fy, uint32_t seed)
{
	const double x = u * fx, y = v * fy; const int ix = (int)floor(x), iy = (int)floor(y);
	double tx = x - ix, ty = y - iy; tx = tx * tx * (3 - 2 * tx); ty = ty * ty * (3 - 2 * ty);
	const double a = lat(ix, iy, fx, fy, seed), b = lat(ix + 1, iy, fx, fy, seed), c = lat(ix, iy + 1, fx, fy, seed), d = lat(ix + 1, iy + 1, fx, fy, seed);
	return (a + (b - a) * tx) + ((c + (d - c) * tx) - (a + (b - a) * tx)) * ty;
}
double fbm(double u, double v, int fx, int fy, int oct, uint32_t seed)
{
	double s = 0, amp = 0.5, n = 0;
	for (int o = 0; o < oct; o++) { s += amp * vnoise(u, v, fx << o, fy << o, seed + 97u * o); n += amp; amp *= 0.5; }
	return s / n;
}

void make_texture(unsigned char* px)
{
	for (int j = 0; j < TH; j++) for (int i = 0; i < TW; i++) {
		const double u = (i + 0.5) / TW, v = (j + 0.5) / TH;
		const double n = fbm(u, v, 3, 8, 4, 5u);
		const double edge = fabs(u - 0.5) * 2.0 + (n - 0.5) * 0.7;
		double a = (1.0 - smooth(0.35, 1.0, edge)) * (0.55 + 0.9 * (fbm(u, v, 4, 12, 3, 17u) - 0.3));
		a = a < 0 ? 0 : (a > 1 ? 1 : a);
		px[j * TW + i] = (unsigned char)(a * 255.0 + 0.5);
	}
}

FILE* s_fp = 0; int s_loadPhase = 0;
uint32_t s_nx = 0, s_nz = 0, s_doff = 0, s_rlo = 128, s_rhi = 256;
std::vector<unsigned char> s_idx;
std::vector<uint32_t> s_todo; size_t s_todoPos = 0; long s_blocks = 0;
std::vector<unsigned char> s_z, s_chunk;

void block_sites(uint32_t xb, uint32_t zb)
{
	const unsigned char* e = &s_idx[((size_t)zb * s_nx + xb) * 8];
	const uint32_t off = e[0] | (e[1] << 8) | (e[2] << 16) | ((uint32_t)e[3] << 24);
	const uint32_t w = e[4] | (e[5] << 8) | (e[6] << 16) | ((uint32_t)e[7] << 24);
	const int kind = (w >> 24) & 15, cls = (w >> 28) & 15; const uint32_t zl = w & 0xffffff;
	int res = 0;
	if (kind == 1) { if (cls < 9 || cls > 11) return; }
	else if (kind == 2 || kind == 3) {
		res = kind == 2 ? (int)s_rlo : (int)s_rhi;
		s_z.resize(zl); s_chunk.resize((size_t)res * res);
		fseek(s_fp, (long)s_doff + (long)off, SEEK_SET);
		if (fread(s_z.data(), 1, zl, s_fp) != zl) return;
		if (bob_pg_inflate(s_z.data(), zl, s_chunk.data(), (unsigned long)res * res) != (long)res * res) return;
	} else return;
	s_blocks++;
	for (int k = 0; k < 8; k++) {
		const double fu = h01(xb, zb, 100u + k), fv = h01(xb, zb, 200u + k), keep = h01(xb, zb, 300u + k);
		int c = cls;
		if (res) { const int i = std::min(res - 1, (int)(fu * res)), jn = std::min(res - 1, (int)((1.0 - fv) * res)); c = s_chunk[(size_t)jn * res + i]; }
		const double p = c == 9 ? 0.2 : c == 10 ? 0.45 : c == 11 ? 0.8 : 0.0;
		if (keep >= p) continue;
		Site st; st.u = (float)((xb + fu) * BLOCK_M); st.v = (float)((zb + fv) * BLOCK_M);
		st.h = (float)(90.0 + 110.0 * h01(xb, zb, 400u + k)); st.s = (float)(0.55 + 0.45 * h01(xb, zb, 500u + k));
		s_sites->push_back(st);
	}
}

void load_step(double eu, double ev, double budgetMs)
{
	if (s_loadPhase == 2 || s_loadPhase < 0) return;
	if (s_loadPhase == 0) {
		s_loadPhase = -1;
		const char* f = getenv("BOB_PERIOD_GROUND_FILE");
		if (!f) { fprintf(stderr, "[psmoke] no BOB_PERIOD_GROUND_FILE: no smoke\n"); return; }
		s_fp = fopen(f, "rb"); if (!s_fp) { fprintf(stderr, "[psmoke] cannot open %s: no smoke\n", f); return; }
		unsigned char hd[64]; if (fread(hd, 1, 64, s_fp) != 64 || memcmp(hd, "BOBLUC1", 7) != 0) return;
		auto rd = [&](int o) { return (uint32_t)hd[o] | ((uint32_t)hd[o + 1] << 8) | ((uint32_t)hd[o + 2] << 16) | ((uint32_t)hd[o + 3] << 24); };
		s_nx = rd(12); s_nz = rd(16); const uint32_t flags = rd(24), ioff = rd(28), izlen = rd(32); s_doff = rd(36); s_rlo = rd(44); s_rhi = rd(48);
		if (s_nx == 0 || s_nz == 0 || s_nx > 4096 || s_nz > 4096 || (flags & 1)) return;
		std::vector<unsigned char> iz(izlen); s_idx.resize((size_t)s_nx * s_nz * 8);
		fseek(s_fp, ioff, SEEK_SET);
		if (fread(iz.data(), 1, izlen, s_fp) != izlen || bob_pg_inflate(iz.data(), izlen, s_idx.data(), s_idx.size()) != (long)s_idx.size()) return;
		for (uint32_t zb = 0; zb < s_nz; zb++) for (uint32_t xb = 0; xb < s_nx; xb++) {
			const unsigned char* e = &s_idx[((size_t)zb * s_nx + xb) * 8];
			const int kind = (e[7] >> 0) & 15, cls = (e[7] >> 4) & 15;
			if ((kind == 1 && cls >= 9 && cls <= 11) || kind == 2 || kind == 3) s_todo.push_back(zb * s_nx + xb);
		}
		const double cu = eu / BLOCK_M, cv = ev / BLOCK_M; const uint32_t nx = s_nx;
		std::sort(s_todo.begin(), s_todo.end(), [&](uint32_t a, uint32_t b) {
			const double ax = a % nx + 0.5 - cu, az = a / nx + 0.5 - cv, bx = b % nx + 0.5 - cu, bz = b / nx + 0.5 - cv;
			const double da = ax * ax + az * az, db = bx * bx + bz * bz; return da != db ? da < db : a < b; });
		s_loadPhase = 1;
	}
	const uint32_t t0 = SDL_GetTicks();
	while (s_todoPos < s_todo.size()) {
		const uint32_t id = s_todo[s_todoPos++];
		block_sites(id % s_nx, id / s_nx);
		if ((s_todoPos & 15) == 0 && (double)(SDL_GetTicks() - t0) >= budgetMs) break;
	}
	if (s_todoPos >= s_todo.size()) {
		s_loadPhase = 2; fclose(s_fp); s_fp = 0; std::vector<unsigned char>().swap(s_idx);
		fprintf(stderr, "[psmoke] %ld built-up blocks scanned, %zu chimney columns\n", s_blocks, s_sites->size());
	}
}

struct EarlyStart {
	EarlyStart() {
		const char* e = getenv("BOB_PERIOD_SMOKE"); s_on = e ? (atoi(e) != 0) : 1;
		if (const char* m = getenv("BOB_PERIOD_SMOKE_MAX")) { int v = atoi(m); if (v > 0 && v < 5000) s_max = v; }
		const char* t = getenv("BOB_TRACE_PERIOD"); s_trace = (t && *t && *t != '0') ? 1 : 0;
		fprintf(stderr, "[psmoke] SMOKE-1 %s (chimney smoke over towns, at most %d columns)%s\n", s_on ? "ON" : "OFF", s_max,
		        s_on ? "; BOB_PERIOD_SMOKE=0 turns it off" : "");
		if (!s_on) return;
		s_sites = new std::vector<Site>(); s_texPx = new unsigned char[TW * TH];
		std::thread([] {
			make_texture(s_texPx);
			s_ready.store(1, std::memory_order_release);
		}).detach();
	}
} s_early;

int gl_ready(void)
{
	if (s_texState) return s_texState > 0;
	s_texState = -1;
	p_UseProgram = (PfnUseProgram)SDL_GL_GetProcAddress("glUseProgram");
	p_ActiveTexture = (PfnActiveTexture)SDL_GL_GetProcAddress("glActiveTexture");
	if (!p_UseProgram || !p_ActiveTexture) return 0;
	glPushAttrib(GL_TEXTURE_BIT);
	p_ActiveTexture(GL_TEXTURE0);
	glGenTextures(1, &s_tex); glBindTexture(GL_TEXTURE_2D, s_tex);
	glPixelStorei(GL_UNPACK_ALIGNMENT, 1);
	glTexParameteri(GL_TEXTURE_2D, GL_GENERATE_MIPMAP, GL_TRUE);
	glTexImage2D(GL_TEXTURE_2D, 0, GL_ALPHA8, TW, TH, 0, GL_ALPHA, GL_UNSIGNED_BYTE, s_texPx);
	glPixelStorei(GL_UNPACK_ALIGNMENT, 4);
	glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_LINEAR_MIPMAP_LINEAR);
	glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_LINEAR);
	glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE);
	glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_REPEAT);
	glPopAttrib();
	if (glGetError() != GL_NO_ERROR) return 0;
	s_texState = 1;
	return 1;
}

struct Pick { float d2; int i; };

void draw(const BobScnState& st)
{
	const std::vector<Site>& S = *s_sites;
	const double ex = st.vx * 0.01, ey = st.vy * 0.01, ez = st.vz * 0.01;
	static std::vector<Pick> pk; pk.clear();
	const float vis2 = (float)(VIS_M * VIS_M);
	for (int i = 0; i < (int)S.size(); i++) {
		const float du = (float)(S[i].u - ex), dv = (float)(S[i].v - ez), d2 = du * du + dv * dv;
		if (d2 < vis2) { Pick p = { d2, i }; pk.push_back(p); }
	}
	const int nbomb = bob_bombsmoke_count();
	const bool docks = s_blitz && s_docksOn > 0;
	if (pk.empty() && !nbomb && !docks) return;
	if ((int)pk.size() > s_max) { std::nth_element(pk.begin(), pk.begin() + s_max, pk.end(), [](const Pick& a, const Pick& b) { return a.d2 < b.d2; }); pk.resize(s_max); }

	const float* R = st.R; const float W = (float)st.scrW, H = (float)st.scrH;
	if (W < 2.f || H < 2.f) return;
	const float kx = st.p11 * st.sx * 2.f / W, ky = st.p22 * st.sy * 2.f / H;
	const float ox = 2.f * st.cx / W - 1.f, oy = 1.f - 2.f * st.cy / H;
	const double day = smooth(-0.05, 0.3, st.sun[1]);
	const float* fc = st.fogColor;
	const double windX = 0.80, windZ = 0.45;
	const double scroll = fmod(SDL_GetTicks() * 0.00004, 1.0);

	glPushAttrib(GL_ALL_ATTRIB_BITS);
	GLint prevProg = 0; glGetIntegerv(0x8B8D, &prevProg);
	GLint prevActive = GL_TEXTURE0; glGetIntegerv(GL_ACTIVE_TEXTURE, &prevActive);
	p_UseProgram(0);
	for (int u = 1; u < 4; u++) { p_ActiveTexture(GL_TEXTURE0 + u); glDisable(GL_TEXTURE_2D); }
	p_ActiveTexture(GL_TEXTURE0);
	glMatrixMode(GL_TEXTURE);    glPushMatrix(); glLoadIdentity();
	glMatrixMode(GL_PROJECTION); glPushMatrix(); glLoadIdentity();
	glMatrixMode(GL_MODELVIEW);  glPushMatrix(); glLoadIdentity();
	glEnable(GL_DEPTH_TEST); glDepthFunc(GL_LEQUAL); glDepthMask(GL_FALSE);
	glDisable(GL_CULL_FACE); glDisable(GL_FOG); glDisable(GL_ALPHA_TEST); glDisable(GL_LIGHTING);
	glDisable(GL_SCISSOR_TEST); glDisable(GL_STENCIL_TEST);
	glColorMask(GL_TRUE, GL_TRUE, GL_TRUE, GL_FALSE);
	glEnable(GL_BLEND); glBlendFunc(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA);
	glEnable(GL_TEXTURE_2D); glBindTexture(GL_TEXTURE_2D, s_tex);
	glTexEnvi(GL_TEXTURE_ENV, GL_TEXTURE_ENV_MODE, GL_MODULATE);
	glShadeModel(GL_SMOOTH);

	auto emit = [&](double wx, double wy, double wz, float tu, float tv) {
		const float rx = (float)((wx - ex) * 100.0), ry = (float)((wy - ey) * 100.0), rz = (float)((wz - ez) * 100.0);
		const float vx = rx * R[0] + ry * R[3] + rz * R[6], vy = rx * R[1] + ry * R[4] + rz * R[7], vz = rx * R[2] + ry * R[5] + rz * R[8];
		const float w = vz * st.p34 + st.p44;
		const float zc = vz * s_q33 + s_q43;
		const float zz = s_usew ? (2.f * zc * s_zf - 1.f) * w : 2.f * zc - w;
		glTexCoord2f(tu, tv);
		glVertex4f(vx * kx + ox * w, -(vy * ky) + oy * w, zz, w);
	};
	const int SEG = 4;
	for (const Pick& p : pk) {
		const Site& s = S[p.i];
		const double d = sqrt((double)p.d2);
		const double fade = 1.0 - smooth(VIS_M * 0.6, VIS_M, d);
		if (fade <= 0.01) continue;
		const int gc = bob_coarse_ground_cm((long)floor(s.u * 100.0), (long)floor(s.v * 100.0));
		const double by = (gc > 0 ? gc * 0.01 : 0.0) + 12.0;
		const double haze = smooth(1500.0, VIS_M, d) * 0.75;
		const double g = (0.50 + 0.12 * s.s) * (0.45 + 0.55 * day);
		glColor4f((float)(g * (1 - haze) + fc[0] * haze), (float)(g * (1 - haze) + fc[1] * haze), (float)((g + 0.02) * (1 - haze) + fc[2] * haze),
		          (float)(0.42 * s.s * fade * (0.5 + 0.5 * day)));
		double sx = -(s.v - ez), sz = (s.u - ex); const double sl = sqrt(sx * sx + sz * sz); if (sl < 1.0) continue; sx /= sl; sz /= sl;
		const double tv0 = scroll + (p.i % 17) * 0.06;
		glBegin(GL_TRIANGLE_STRIP);
		for (int k = 0; k <= SEG; k++) {
			const double f = (double)k / SEG, h = s.h * f;
			const double lean = h * h / s.h * 0.9;
			const double cx = s.u + windX * lean, cz = s.v + windZ * lean, cy = by + h;
			const double hw = 2.5 + 22.0 * pow(f, 1.3);
			const float tv = (float)(tv0 - f * 0.9);
			emit(cx - sx * hw, cy, cz - sz * hw, 0.f, tv);
			emit(cx + sx * hw, cy, cz + sz * hw, 1.f, tv);
		}
		glEnd();
		s_drawn++;
	}
	{
		auto tramp = [](void* c, double x, double y, double z, float u, float v) { (*static_cast<decltype(emit)*>(c))(x, y, z, u, v); };
		bob_bombsmoke_draw(+tramp, &emit, ex, ez, scroll, day, fc, windX, windZ);
	}
	for (int di = 0; docks && di < NDOCK; di++) {
		const Dock& dk = k_docks[di];
		const double d = sqrt((dk.u - ex) * (dk.u - ex) + (dk.v - ez) * (dk.v - ez));
		const double fade = 1.0 - smooth(DOCK_VIS_M * 0.6, DOCK_VIS_M, d);
		if (fade <= 0.01) continue;
		double sx = -(dk.v - ez), sz = (dk.u - ex); const double sl = sqrt(sx * sx + sz * sz); if (sl < 1.0) continue; sx /= sl; sz /= sl;
		const double haze = smooth(4000.0, DOCK_VIS_M, d) * 0.6;
		for (int layer = 0; layer < 2; layer++) {
			const double H = 1500.0 - 450.0 * layer - 120.0 * (di % 3), g = (0.11 + 0.05 * layer) * (0.5 + 0.5 * day);
			const float cr = (float)(g * (1 - haze) + fc[0] * haze), cg = (float)(g * (1 - haze) + fc[1] * haze), cb = (float)(g * (1 - haze) + fc[2] * haze);
			const double a0 = (layer ? 0.55 : 0.75) * fade;
			const double off = layer ? 60.0 : 0.0, tv0 = scroll * 0.6 + di * 0.13 + layer * 0.37;
			glBegin(GL_TRIANGLE_STRIP);
			for (int k = 0; k <= 8; k++) {
				const double f = k / 8.0, h = H * f, lean = h * h / H * 0.7;
				glColor4f(cr, cg, cb, (float)(a0 * (1.0 - smooth(0.55, 1.0, f))));
				const double cx = dk.u + off + windX * lean, cz = dk.v + off * 0.5 + windZ * lean, cy = 5.0 + h;
				const double hw = 30.0 + 260.0 * pow(f, 1.1);
				const float tv = (float)(tv0 - f * 1.6);
				emit(cx - sx * hw, cy, cz - sz * hw, 0.f, tv);
				emit(cx + sx * hw, cy, cz + sz * hw, 1.f, tv);
			}
			glEnd();
		}
		s_dockDrawn++;
		if (s_trace && s_dockTraceDue) {
			auto ndc = [&](double wx, double wy, double wz, char* o) {
				const float rx = (float)((wx - ex) * 100.0), ry = (float)((wy - ey) * 100.0), rz = (float)((wz - ez) * 100.0);
				const float vx = rx * R[0] + ry * R[3] + rz * R[6], vy = rx * R[1] + ry * R[4] + rz * R[7], vz = rx * R[2] + ry * R[5] + rz * R[8];
				const float w = vz * st.p34 + st.p44;
				snprintf(o, 48, "%.2f,%.2f w%.0f", w != 0 ? (vx * kx + ox * w) / w : 0.f, w != 0 ? (-(vy * ky) + oy * w) / w : 0.f, w);
			};
			char b0[48], b1[48]; ndc(dk.u, 5.0, dk.v, b0); ndc(dk.u, 800.0, dk.v, b1);
			fprintf(stderr, "[psmoke] dock %s at %.0f m: base %s, 800 m up %s\n", dk.name, d, b0, b1);
		}
	}
	s_dockTraceDue = 0;
	glMatrixMode(GL_TEXTURE);    glPopMatrix();
	glMatrixMode(GL_PROJECTION); glPopMatrix();
	glMatrixMode(GL_MODELVIEW);  glPopMatrix();
	p_ActiveTexture((GLenum)prevActive);
	p_UseProgram((GLuint)prevProg);
	glPopAttrib();
}

}

extern "C" long bob_campaign_date(void);
extern "C" long bob_campaign_time(void);
extern "C" int  bob_campaign_blitz(void);
extern "C" void bob_smoke_arm(void)
{
	if (s_on <= 0) return;
	const int blitz = bob_campaign_blitz(); const long currdate = bob_campaign_date(), currtime = bob_campaign_time();
	if (s_docksOn < 0) {
		const char* e = getenv("BOB_PERIOD_SMOKE_DOCKS"); s_docksOn = e ? (atoi(e) != 0) : 1;
		fprintf(stderr, "[psmoke] dock fires %s (from 17:00 on 7 September 1940 by the game's date and time)%s\n", s_docksOn ? "ON" : "OFF",
		        s_docksOn ? "; BOB_PERIOD_SMOKE_DOCKS=0 turns them off" : " (BOB_PERIOD_SMOKE_DOCKS=0)");
	}
	s_blitz = blitz; s_date = currdate; s_armed = 1;
	if (currdate != s_lastLoggedDate || blitz != s_lastLoggedBlitz) {
		s_lastLoggedDate = currdate; s_lastLoggedBlitz = blitz;
		fprintf(stderr, "[psmoke] game date %ld (day %ld) time %ld s (%02ld:%02ld); from 17:00 on 7 Sep 1940: %s: dock fires %s\n", currdate,
		        currdate / 86400L, currtime, currtime / 3600, (currtime / 60) % 60, blitz ? "yes" : "no", (blitz && s_docksOn > 0) ? "drawn" : "not drawn");
	}
}

extern "C" void bob_smoke_endscene(int usew, float zfactor, const float* p16)
{
	if (!s_armed) return;
	BobScnState st; memset(&st, 0, sizeof st);
	if (!bob_video_scenery_state(&st) || st.inRT) return;
	s_armed = 0;
	if (st.lookFrame != st.frameNo) return;
	if (s_ready.load(std::memory_order_acquire) != 1) return;
	load_step(st.vx * 0.01, st.vz * 0.01, 2.0);
	if (s_sites->empty() && !bob_bombsmoke_count() && !(s_blitz && s_docksOn > 0)) return;
	s_usew = usew; s_zf = zfactor; s_q33 = p16[10]; s_q43 = p16[14];
	if (!gl_ready()) return;
	const long before = s_drawn, dbefore = s_dockDrawn;
	static long frames = 0;
	s_dockTraceDue = (frames % 600) == 0;
	draw(st);
	if (s_trace && (frames++ % 600) == 0)
		fprintf(stderr, "[psmoke] frame %ld: %ld columns drawn (of %zu), dock fire columns drawn %ld (date %ld), eye at u %.0f v %.0f, %.0f m up\n", st.frameNo,
		        s_drawn - before, s_sites->size(), s_dockDrawn - dbefore, s_date, st.vx * 0.01, st.vz * 0.01, st.vy * 0.01);
}

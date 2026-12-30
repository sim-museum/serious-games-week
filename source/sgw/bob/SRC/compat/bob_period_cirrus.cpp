// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "bob_period_cirrus.h"
#include "bob_scenery.h"
#include <SDL.h>
#include <SDL_opengl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <math.h>
#include <vector>
#include <thread>
#include <atomic>
#include <chrono>

namespace {

int    s_on = -1, s_trace = 0;
double s_altM = 9000.0, s_alpha = 0.30, s_dirDeg = 35.0;
const double TILE_M = 20000.0;
const double RADIUS_M = 150000.0;
const int    TEX = 1024;
GLuint       s_tex = 0;
int          s_texState = 0;
long         s_lastFrame = -1, s_drawn = 0, s_fogSkips = 0;

typedef void (*PfnUseProgram)(GLuint);
typedef void (*PfnActiveTexture)(GLenum);
PfnUseProgram    p_UseProgram = 0;
PfnActiveTexture p_ActiveTexture = 0;

int cir_on(void)
{
	if (s_on < 0) {
		const char* e = getenv("BOB_PERIOD_CIRRUS");
		s_on = e ? (atoi(e) != 0) : 1;
		if (const char* a = getenv("BOB_PERIOD_CIRRUS_ALT"))   { double v = atof(a); if (v > 500.0 && v < 20000.0) s_altM = v; }
		if (const char* a = getenv("BOB_PERIOD_CIRRUS_ALPHA")) { double v = atof(a); if (v >= 0.0 && v <= 1.0) s_alpha = v; }
		if (const char* a = getenv("BOB_PERIOD_CIRRUS_DIR"))   s_dirDeg = atof(a);
		const char* t = getenv("BOB_TRACE_PERIOD"); s_trace = (t && *t && *t != '0') ? 1 : 0;
		fprintf(stderr, "[pcirrus] SKY-CIRRUS-1 %s (height %.0f m, opacity %.2f, direction %.0f deg)%s\n", s_on ? "ON" : "OFF",
		        s_altM, s_alpha, s_dirDeg, s_on ? "; BOB_PERIOD_CIRRUS=0 turns it off" : "");
	}
	return s_on;
}

inline uint32_t hash3(uint32_t x, uint32_t y, uint32_t s)
{
	uint32_t h = x * 0x8da6b343u ^ y * 0xd8163841u ^ s * 0xcb1ab31fu;
	h ^= h >> 13; h *= 0x85ebca6bu; h ^= h >> 16; h *= 0xc2b2ae35u; h ^= h >> 15;
	return h;
}
inline double lat(int x, int y, int px, int py, uint32_t seed)
{
	x %= px; if (x < 0) x += px; y %= py; if (y < 0) y += py;
	return (hash3((uint32_t)x, (uint32_t)y, seed) & 0xffffff) / 16777215.0;
}
inline double fade(double t) { return t * t * t * (t * (t * 6.0 - 15.0) + 10.0); }
double vnoise(double u, double v, int fx, int fy, uint32_t seed)
{
	const double x = u * fx, y = v * fy;
	const int ix = (int)floor(x), iy = (int)floor(y);
	const double tx = fade(x - ix), ty = fade(y - iy);
	const double a = lat(ix, iy, fx, fy, seed), b = lat(ix + 1, iy, fx, fy, seed);
	const double c = lat(ix, iy + 1, fx, fy, seed), d = lat(ix + 1, iy + 1, fx, fy, seed);
	return (a + (b - a) * tx) + ((c + (d - c) * tx) - (a + (b - a) * tx)) * ty;
}
double fbm(double u, double v, int fx, int fy, int oct, uint32_t seed)
{
	double s = 0.0, amp = 0.5, norm = 0.0;
	for (int o = 0; o < oct; o++) { s += amp * vnoise(u, v, fx << o, fy << o, seed + 101u * (uint32_t)o); norm += amp; amp *= 0.5; }
	return s / norm;
}
inline double smooth(double e0, double e1, double x)
{
	double t = (x - e0) / (e1 - e0); t = t < 0.0 ? 0.0 : (t > 1.0 ? 1.0 : t); return t * t * (3.0 - 2.0 * t);
}

void make_texture(unsigned char* px)
{
	for (int j = 0; j < TEX; j++) {
		const double v0 = (j + 0.5) / TEX;
		for (int i = 0; i < TEX; i++) {
			const double u = (i + 0.5) / TEX;
			const double warp = (fbm(u, v0, 3, 3, 2, 7u) - 0.5) * 0.14;
			double v = v0 + warp; v -= floor(v);
			const double streak = fbm(u, v, 10, 70, 5, 11u);
			const double fibre  = fbm(u, v, 14, 220, 3, 23u);
			const double patch  = fbm(u, v0, 4, 4, 3, 31u);
			const double brk    = smooth(0.30, 0.60, fbm(u, v, 8, 16, 3, 41u));
			double a = pow(smooth(0.46, 0.88, streak), 1.4) * (0.60 + 0.40 * fibre) * brk * 1.6;
			a *= smooth(0.46, 0.72, patch);
			a = a > 1.0 ? 1.0 : a;
			px[(size_t)j * TEX + i] = (unsigned char)(a * 255.0 + 0.5);
		}
	}
}

unsigned char*   s_genPx = 0;
std::atomic<int> s_genDone(0);
double           s_genMs = 0.0;
struct EarlyStart {
	EarlyStart() {
		if (!cir_on()) return;
		s_genPx = new unsigned char[(size_t)TEX * TEX];
		std::thread([] {
			const auto t0 = std::chrono::steady_clock::now();
			make_texture(s_genPx);
			s_genMs = std::chrono::duration<double, std::milli>(std::chrono::steady_clock::now() - t0).count();
			s_genDone.store(1, std::memory_order_release);
		}).detach();
	}
} s_earlyStart;

int gl_ready(void)
{
	if (!s_genPx) return 0;
	if (s_texState) return s_texState > 0;
	s_texState = -1;
	p_UseProgram = (PfnUseProgram)SDL_GL_GetProcAddress("glUseProgram");
	p_ActiveTexture = (PfnActiveTexture)SDL_GL_GetProcAddress("glActiveTexture");
	if (!p_UseProgram || !p_ActiveTexture) { fprintf(stderr, "[pcirrus] no glUseProgram/glActiveTexture: cirrus off\n"); return 0; }
	const uint32_t t0 = SDL_GetTicks();
	while (!s_genDone.load(std::memory_order_acquire)) SDL_Delay(1);
	const unsigned char* px = s_genPx;
	long cover = 0; for (size_t q = 0; q < (size_t)TEX * TEX; q++) if (px[q] > 16) cover++;
	glPushAttrib(GL_TEXTURE_BIT);
	p_ActiveTexture(GL_TEXTURE0);
	glGenTextures(1, &s_tex);
	glBindTexture(GL_TEXTURE_2D, s_tex);
	glPixelStorei(GL_UNPACK_ALIGNMENT, 1);
	glTexParameteri(GL_TEXTURE_2D, GL_GENERATE_MIPMAP, GL_TRUE);
	glTexImage2D(GL_TEXTURE_2D, 0, GL_ALPHA8, TEX, TEX, 0, GL_ALPHA, GL_UNSIGNED_BYTE, px);
	glPixelStorei(GL_UNPACK_ALIGNMENT, 4);
	glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_LINEAR_MIPMAP_LINEAR);
	glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_LINEAR);
	glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_REPEAT);
	glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_REPEAT);
	{ GLfloat mx = 0.f; glGetFloatv(0x84FF , &mx);
	  if (mx > 1.f) glTexParameterf(GL_TEXTURE_2D, 0x84FE , mx < 8.f ? mx : 8.f); }
	glPopAttrib();
	const GLenum err = glGetError();
	if (err != GL_NO_ERROR) { fprintf(stderr, "[pcirrus] GL error 0x%x making the texture: cirrus off\n", err); return 0; }
	s_texState = 1;
	if (s_trace) fprintf(stderr, "[pcirrus] streak texture %dx%d made at start-up in %.0f ms (first frame waited %u ms), %.1f %% of it with cloud\n",
	                     TEX, TEX, s_genMs, (unsigned)(SDL_GetTicks() - t0), 100.0 * cover / ((double)TEX * TEX));
	return 1;
}

void draw(const BobScnState& st)
{
	const double eyeM = st.vy * 0.01;
	const double above = s_altM - eyeM;
	const double hFade = smooth(300.0, 1500.0, above);
	const double day = smooth(-0.02, 0.25, st.sun[1]);
	const double aMax = s_alpha * hFade * day;
	if (aMax <= 0.004) return;

	const float* fc = st.fogColor;
	const double lum = 0.55 + 0.45 * smooth(0.0, 0.5, st.sun[1]);
	const float cr = (float)(lum * (0.80 + 0.20 * fc[0])), cg = (float)(lum * (0.81 + 0.19 * fc[1])), cb = (float)(lum * (0.84 + 0.16 * fc[2]));

	const float* R = st.R; const float W = (float)st.scrW, H = (float)st.scrH;
	if (W < 2.f || H < 2.f) return;
	const float kx = st.p11 * st.sx * 2.f / W, ky = st.p22 * st.sy * 2.f / H;
	const float ox = 2.f * st.cx / W - 1.f, oy = 1.f - 2.f * st.cy / H;

	const double dr = s_dirDeg * M_PI / 180.0, ca = cos(dr), sa = sin(dr);
	const double ex = st.vx * 0.01, ez = st.vz * 0.01;
	double eu = (ex * ca + ez * sa) / TILE_M, ev = (-ex * sa + ez * ca) / TILE_M;
	eu -= floor(eu); ev -= floor(ev);

	glPushAttrib(GL_ALL_ATTRIB_BITS);
	GLint prevProg = 0; glGetIntegerv(0x8B8D , &prevProg);
	GLint prevActive = GL_TEXTURE0; glGetIntegerv(GL_ACTIVE_TEXTURE, &prevActive);
	p_UseProgram(0);
	for (int u = 1; u < 4; u++) { p_ActiveTexture(GL_TEXTURE0 + u); glDisable(GL_TEXTURE_2D); }
	p_ActiveTexture(GL_TEXTURE0);
	glMatrixMode(GL_TEXTURE);    glPushMatrix(); glLoadIdentity();
	glMatrixMode(GL_PROJECTION); glPushMatrix(); glLoadIdentity();
	glMatrixMode(GL_MODELVIEW);  glPushMatrix(); glLoadIdentity();
	glDisable(GL_DEPTH_TEST); glDepthMask(GL_FALSE);
	glDisable(GL_CULL_FACE); glDisable(GL_FOG); glDisable(GL_ALPHA_TEST); glDisable(GL_LIGHTING);
	glDisable(GL_SCISSOR_TEST); glDisable(GL_STENCIL_TEST);
	glColorMask(GL_TRUE, GL_TRUE, GL_TRUE, GL_FALSE);
	glEnable(GL_BLEND); glBlendFunc(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA);
	glEnable(GL_TEXTURE_2D); glBindTexture(GL_TEXTURE_2D, s_tex);
	glTexEnvi(GL_TEXTURE_ENV, GL_TEXTURE_ENV_MODE, GL_MODULATE);
	glShadeModel(GL_SMOOTH);

	const int NR = 20, NS = 64;
	double ringR[NR + 1], ringA[NR + 1];
	for (int k = 0; k <= NR; k++) {
		const double f = (double)k / NR;
		ringR[k] = RADIUS_M * pow(f, 1.7);
		const double elev = atan2(above, ringR[k] > 1.0 ? ringR[k] : 1.0);
		ringA[k] = aMax * smooth(0.10, 0.42, elev);
	}
	double cs[NS + 1], sn[NS + 1];
	for (int s = 0; s <= NS; s++) { const double a = 2.0 * M_PI * s / NS; cs[s] = cos(a); sn[s] = sin(a); }
	const double relY = above * 100.0;
	for (int k = 0; k < NR; k++) {
		if (ringA[k] <= 0.002 && ringA[k + 1] <= 0.002) continue;
		glBegin(GL_TRIANGLE_STRIP);
		for (int s = 0; s <= NS; s++) {
			for (int h = 0; h < 2; h++) {
				const int kk = k + h;
				const double dx = ringR[kk] * cs[s], dz = ringR[kk] * sn[s];
				const double tu = eu + (dx * ca + dz * sa) / TILE_M, tv = ev + (-dx * sa + dz * ca) / TILE_M;
				const float rx = (float)(dx * 100.0), ry = (float)relY, rz = (float)(dz * 100.0);
				const float vx = rx * R[0] + ry * R[3] + rz * R[6];
				const float vy = rx * R[1] + ry * R[4] + rz * R[7];
				const float vz = rx * R[2] + ry * R[5] + rz * R[8];
				const float w = vz * st.p34 + st.p44;
				glColor4f(cr, cg, cb, (float)ringA[kk]);
				glTexCoord2f((float)tu, (float)tv);
				glVertex4f(vx * kx + ox * w, -(vy * ky) + oy * w, 0.999f * w, w);
			}
		}
		glEnd();
	}

	glMatrixMode(GL_TEXTURE);    glPopMatrix();
	glMatrixMode(GL_PROJECTION); glPopMatrix();
	glMatrixMode(GL_MODELVIEW);  glPopMatrix();
	p_ActiveTexture((GLenum)prevActive);
	p_UseProgram((GLuint)prevProg);
	glPopAttrib();
	s_drawn++;
	if (s_trace && (s_drawn % 600) == 1)
		fprintf(stderr, "[pcirrus] frame %ld: drawn %ld frames (eye %.0f m, layer %.0f m above, opacity %.2f, day %.2f; %ld fogged flushes passed over)\n",
		        st.frameNo, s_drawn, eyeM, above, aMax, day, s_fogSkips);
}

}

extern "C" void bob_cirrus_after_background(void)
{
	if (!cir_on()) return;
	BobScnState st; memset(&st, 0, sizeof st);
	if (!bob_video_scenery_state(&st) || st.inRT) return;
	if (st.lookFrame != st.frameNo) return;
	if (s_lastFrame == st.frameNo) return;
	if (st.fogOn) { s_fogSkips++; return; }
	s_lastFrame = st.frameNo;
	if (!gl_ready()) return;
	draw(st);
}

// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "bob_period_london.h"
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

extern "C" int bob_coarse_ground_cm(long x_cm, long z_cm);

namespace {

int s_on = -1, s_trace = 0, s_barges = 1;
double s_dist = 16000.0;
int ld_on(void)
{
	if (s_on < 0) {
		const char* e = getenv("BOB_PERIOD_LONDON");
		s_on = e ? (atoi(e) != 0) : 1;
		const char* d = getenv("BOB_PERIOD_LONDON_DIST"); if (d && atof(d) > 1000.0) s_dist = atof(d);
		const char* bg = getenv("BOB_PERIOD_LONDON_BARGES"); if (bg) s_barges = atoi(bg) != 0;
		const char* t = getenv("BOB_TRACE_LONDON"); s_trace = (t && *t && *t != '0') ? 1 : 0;
		fprintf(stderr, "[london] TERRAIN-PG-LONDON-1 barrage balloons %s, Thames craft %s (radius %.0f m)%s\n", s_on ? "ON" : "OFF", (s_on && s_barges) ? "ON" : "OFF", s_dist,
		        s_on ? "; BOB_PERIOD_LONDON=0 turns them off" : "");
	}
	return s_on;
}
double now_ms(void) { struct timespec t; clock_gettime(CLOCK_MONOTONIC, &t); return t.tv_sec * 1000.0 + t.tv_nsec * 1e-6; }
uint64_t mix64(uint64_t x)
{
	x += 0x9E3779B97F4A7C15ull; uint64_t z = x;
	z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9ull; z = (z ^ (z >> 27)) * 0x94D049BB133111EBull; return z ^ (z >> 31);
}
inline double h01(uint64_t h, int sh) { return ((h >> sh) & 0xFFFF) / 65536.0; }

struct Balloon { double u, v; float ground, height, phase; };
std::vector<Balloon> s_bal; int s_balState = 0;
const int NBAL = 52;
void place(void)
{
	if (s_balState) return; s_balState = 1;
	for (int i = 0; i < NBAL; i++) {
		Balloon b = { 0, 0, 0, 0, 0 };
		for (int k = 0; k < 8; k++) {
			const uint64_t h = mix64(0xBA11003940000000ull + (uint64_t)i * 977 + (uint64_t)k);
			const double x = h01(h, 0), y = h01(h, 16);
			if (h01(h, 32) > 0.35 + 0.65 * x) continue;
			b.u = 282000.0 + x * 19000.0; b.v = 345000.0 + y * 10000.0;
			b.height = (float)(600.0 + 900.0 * h01(h, 48)); b.phase = (float)(h01(mix64(h), 0) * 6.2831853); break;
		}
		if (b.u == 0) continue;
		const int c = bob_coarse_ground_cm((long)floor(b.u * 100.0), (long)floor(b.v * 100.0));
		b.ground = c >= 0 ? (float)(c * 0.01) : 0.f;
		s_bal.push_back(b);
	}
	fprintf(stderr, "[london] %zu barrage balloons placed (first at u %.0f v %.0f, %.0f m up)\n", s_bal.size(), s_bal.empty() ? 0.0 : s_bal[0].u,
	        s_bal.empty() ? 0.0 : s_bal[0].v, s_bal.empty() ? 0.0 : s_bal[0].height);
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
typedef void (*PGenQueries)(GLsizei, GLuint*); typedef void (*PBeginQuery)(GLenum, GLuint); typedef void (*PEndQuery)(GLenum);
typedef void (*PGetQueryObjectuiv)(GLuint, GLenum, GLuint*);
struct {
	PGenBuffers GenBuffers; PBindBuffer BindBuffer; PBufferData BufferData; PBufferSubData BufferSubData;
	PVertexAttribPointer VertexAttribPointer; PEnableVAA EnableVertexAttribArray, DisableVertexAttribArray;
	PVertexAttribDivisor VertexAttribDivisor; PDrawArraysInstanced DrawArraysInstanced;
	PCreateShader CreateShader; PShaderSource ShaderSource; PCompileShader CompileShader; PGetShaderiv GetShaderiv;
	PGetInfoLog GetShaderInfoLog; PCreateProgram CreateProgram; PAttachShader AttachShader; PLinkProgram LinkProgram;
	PGetShaderiv GetProgramiv; PGetInfoLog GetProgramInfoLog; PUseProgram UseProgram; PBindAttribLocation BindAttribLocation;
	PGetUniformLocation GetUniformLocation; PUniform4f Uniform4f; PUniform3f Uniform3f;
	PGenQueries GenQueries; PBeginQuery BeginQuery; PEndQuery EndQuery; PGetQueryObjectuiv GetQueryObjectuiv;
} g;

int s_gl = 0;
GLuint s_prog = 0, s_vbo = 0, s_ibo = 0, s_q[2] = { 0, 0 }; int s_qPending[2] = { 0, 0 };
GLint u_C0, u_C1, u_C2, u_Proj, u_Clip, u_Clip2, u_Sun, u_Fog, u_FogCol, u_Haze, u_Cam, u_Misc;
size_t s_iboCap = 0;
int s_boxN = 0, s_sphFirst = 0, s_sphN = 0;

const char* VS =
	"#version 120\n"
	"attribute vec3 aPos; attribute vec3 aNrm; attribute vec4 aI0; attribute vec4 aI1; attribute vec4 aI2;\n"
	"uniform vec3 uC0, uC1, uC2;\n"
	"uniform vec4 uProj;\n"
	"uniform vec4 uClip;\n"
	"uniform vec4 uClip2;\n"
	"varying vec3 vRel; varying vec3 vN; varying vec3 vCol; varying float vW;\n"
	"void main() {\n"
	"  float c = cos(aI0.w), s = sin(aI0.w);\n"
	"  vec3 p = aPos * aI1.xyz;\n"
	"  vec3 r = vec3(c * p.x + s * p.z, p.y, -s * p.x + c * p.z);\n"
	"  vec3 n = vec3(c * aNrm.x + s * aNrm.z, aNrm.y, -s * aNrm.x + c * aNrm.z);\n"
	"  vec3 rel = (r + aI0.xyz) * 100.0;\n"
	"  vec3 v = vec3(dot(rel, uC0), dot(rel, uC1), dot(rel, uC2));\n"
	"  float w = v.z * uProj.z + uProj.w;\n"
	"  float zc = v.z * uClip.z + uClip.w;\n"
	"  float zz = uClip2.y > 0.5 ? (2.0 * zc * uClip2.x - 1.0) * w : 2.0 * zc - w;\n"
	"  gl_Position = vec4(v.x * uProj.x + uClip.x * w, -(v.y * uProj.y) + uClip.y * w, zz, w);\n"
	"  vRel = rel * 0.01; vN = n; vW = w; vCol = aI2.rgb;\n"
	"}\n";
const char* FS =
	"#version 120\n"
	"uniform vec3 uSun, uFogCol, uHaze;\n"
	"uniform vec4 uFog;\n"
	"uniform vec4 uCam;\n"
	"uniform vec4 uMisc;\n"
	"varying vec3 vRel; varying vec3 vN; varying vec3 vCol; varying float vW;\n"
	"void main() {\n"
	"  vec3 n = normalize(vN);\n"
	"  float lit = 0.40 + 0.60 * max(dot(n, uSun), 0.0) + 0.08 * n.y;\n"
	"  vec3 col = vCol * lit * uMisc.w;\n"
	"  float dist = length(vRel);\n"
	"  if (uMisc.y > 0.5) {\n"
	"    float H = 1500.0;\n"
	"    float hc = max(uCam.y, 0.0), hp = max(uCam.y + vRel.y, 0.0), dh = hp - hc;\n"
	"    float od = abs(dh) < 1.0 ? exp(-hc / H) : (exp(-hc / H) - exp(-hp / H)) * H / dh;\n"
	"    col = mix(col, uHaze, 1.0 - exp(-dist / uMisc.z * od));\n"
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
		fprintf(stderr, "[london] shader compile FAILED -- London scenery off:\n%.*s\n", (int)n, log); return 0; }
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
	SG(GenQueries, "glGenQueries") SG(BeginQuery, "glBeginQuery") SG(EndQuery, "glEndQuery") SG(GetQueryObjectuiv, "glGetQueryObjectuiv")
	if (!g.VertexAttribDivisor) SG(VertexAttribDivisor, "glVertexAttribDivisorARB")
	if (!g.DrawArraysInstanced) SG(DrawArraysInstanced, "glDrawArraysInstancedARB")
#undef SG
	if (!g.GenBuffers || !g.BindBuffer || !g.BufferData || !g.BufferSubData || !g.VertexAttribPointer || !g.EnableVertexAttribArray ||
	    !g.DisableVertexAttribArray || !g.VertexAttribDivisor || !g.DrawArraysInstanced || !g.CreateShader || !g.ShaderSource ||
	    !g.CompileShader || !g.GetShaderiv || !g.GetShaderInfoLog || !g.CreateProgram || !g.AttachShader || !g.LinkProgram ||
	    !g.GetProgramiv || !g.GetProgramInfoLog || !g.UseProgram || !g.BindAttribLocation || !g.GetUniformLocation ||
	    !g.Uniform4f || !g.Uniform3f) { fprintf(stderr, "[london] a GL entry point is UNAVAILABLE -- London scenery off\n"); return 0; }
	GLuint vs = shader(0x8B31, VS), fs = shader(0x8B30, FS); if (!vs || !fs) return 0;
	GLuint p = g.CreateProgram(); g.AttachShader(p, vs); g.AttachShader(p, fs);
	g.BindAttribLocation(p, 0, "aPos"); g.BindAttribLocation(p, 1, "aNrm"); g.BindAttribLocation(p, 2, "aI0");
	g.BindAttribLocation(p, 3, "aI1"); g.BindAttribLocation(p, 4, "aI2");
	g.LinkProgram(p);
	GLint ok = 0; g.GetProgramiv(p, 0x8B82, &ok);
	if (!ok) { char log[2048]; GLsizei n = 0; g.GetProgramInfoLog(p, sizeof log, &n, log);
		fprintf(stderr, "[london] program link FAILED -- London scenery off:\n%.*s\n", (int)n, log); return 0; }
#define SU(v, n) v = g.GetUniformLocation(p, n);
	SU(u_C0, "uC0") SU(u_C1, "uC1") SU(u_C2, "uC2") SU(u_Proj, "uProj") SU(u_Clip, "uClip") SU(u_Clip2, "uClip2")
	SU(u_Sun, "uSun") SU(u_Fog, "uFog") SU(u_FogCol, "uFogCol") SU(u_Haze, "uHaze") SU(u_Cam, "uCam") SU(u_Misc, "uMisc")
#undef SU
	std::vector<float> vb;
	auto quad = [&vb](const float* a, const float* b, const float* c, const float* d, float nx, float ny, float nz) {
		const float* q[6] = { a, b, c, a, c, d };
		for (int i = 0; i < 6; i++) { vb.push_back(q[i][0]); vb.push_back(q[i][1]); vb.push_back(q[i][2]); vb.push_back(nx); vb.push_back(ny); vb.push_back(nz); } };
	const float P[8][3] = { { -.5f, 0, -.5f }, { .5f, 0, -.5f }, { .5f, 0, .5f }, { -.5f, 0, .5f }, { -.5f, 1, -.5f }, { .5f, 1, -.5f }, { .5f, 1, .5f }, { -.5f, 1, .5f } };
	quad(P[4], P[7], P[6], P[5], 0, 1, 0);
	quad(P[3], P[2], P[6], P[7], 0, 0, 1);
	quad(P[1], P[0], P[4], P[5], 0, 0, -1);
	quad(P[2], P[1], P[5], P[6], 1, 0, 0);
	quad(P[0], P[3], P[7], P[4], -1, 0, 0);
	quad(P[0], P[1], P[2], P[3], 0, -1, 0);
	s_boxN = (int)(vb.size() / 6);
	s_sphFirst = s_boxN;
	{	const int SL = 14, ST = 8;
		auto pt = [&](int i, int j, float* o) { const float th = 3.14159265f * j / ST, ph = 6.2831853f * i / SL;
			o[3] = sinf(th) * cosf(ph); o[4] = cosf(th); o[5] = sinf(th) * sinf(ph); o[0] = 0.5f * o[3]; o[1] = 0.5f + 0.5f * o[4]; o[2] = 0.5f * o[5]; };
		for (int j = 0; j < ST; j++) for (int i = 0; i < SL; i++) {
			float a[6], b[6], c[6], d[6]; pt(i, j, a); pt(i + 1, j, b); pt(i + 1, j + 1, c); pt(i, j + 1, d);
			const float* q[6] = { a, c, b, a, d, c };
			for (int k = 0; k < 6; k++) for (int m = 0; m < 6; m++) vb.push_back(q[k][m]); }
	}
	s_sphN = (int)(vb.size() / 6) - s_sphFirst;
	GLint prevAB = 0; glGetIntegerv(GL_ARRAY_BUFFER_BINDING, &prevAB);
	g.GenBuffers(1, &s_vbo); g.BindBuffer(GL_ARRAY_BUFFER, s_vbo);
	g.BufferData(GL_ARRAY_BUFFER, (ptrdiff_t)(vb.size() * sizeof(float)), vb.data(), 0x88E4 );
	g.GenBuffers(1, &s_ibo);
	g.BindBuffer(GL_ARRAY_BUFFER, (GLuint)prevAB);
	if (g.GenQueries && g.BeginQuery && g.EndQuery && g.GetQueryObjectuiv) g.GenQueries(2, s_q);
	s_prog = p; s_gl = 1;
	fprintf(stderr, "[london] GL path ready\n");
	return 1;
}

const float BARGES[][3] = {
	{ 301322.2f, 352890.9f, 112.0f },
	{ 312832.0f, 348139.5f, 153.0f },
	{ 302100.5f, 352317.4f, 108.0f },
	{ 317706.2f, 346705.9f, 0.0f },
	{ 301936.6f, 352645.1f, 90.0f },
	{ 312873.0f, 347525.1f, 90.0f },
	{ 314716.2f, 346665.0f, 0.0f },
	{ 303902.7f, 349818.9f, 0.0f },
	{ 320450.6f, 350105.6f, 90.0f },
	{ 289648.6f, 350801.9f, 173.0f },
	{ 320327.7f, 351457.3f, 0.0f },
	{ 319959.0f, 350638.1f, 0.0f },
	{ 293908.5f, 352030.7f, 98.0f },
	{ 306442.2f, 349409.3f, 0.0f },
	{ 316641.3f, 346665.0f, 0.0f },
	{ 297349.1f, 351948.8f, 29.0f },
	{ 299806.7f, 353259.5f, 90.0f },
	{ 320614.4f, 351744.0f, 90.0f },
	{ 311521.3f, 348549.1f, 90.0f },
	{ 320696.3f, 352317.4f, 90.0f },
	{ 308162.6f, 347852.8f, 126.0f },
	{ 305950.7f, 349900.8f, 0.0f },
	{ 306933.8f, 348631.0f, 130.0f },
	{ 297963.5f, 352604.2f, 90.0f },
	{ 315453.4f, 346828.8f, 90.0f },
	{ 307220.5f, 348467.2f, 135.0f },
	{ 318320.6f, 347197.4f, 0.0f },
	{ 299479.0f, 352931.8f, 0.0f },
	{ 320491.5f, 351907.8f, 0.0f },
	{ 313118.7f, 346705.9f, 119.0f },
	{ 319139.8f, 347566.1f, 90.0f },
	{ 320327.7f, 348344.3f, 0.0f },
	{ 300544.0f, 353341.4f, 117.0f },
	{ 319713.3f, 348262.4f, 0.0f },
};
const int NBARGE = (int)(sizeof(BARGES) / sizeof(BARGES[0]));
extern "C" int bob_scenery_ground_cm(long x, long z, long* alt_cm, unsigned char* type);

int s_armed = 0; long s_timeCs = 0; long s_frames = 0;
long s_bg[6] = { 0, 0, 0, 0, 0, 0 };
long s_instSum = 0, s_statN = 0, s_gpuN = 0; double s_cpuMs = 0, s_cpuMax = 0, s_gpuMs = 0, s_gpuMax = 0;
long s_glErrFrames = 0;
struct GI { float a0[4], a1[4], a2[4]; };
std::vector<GI> s_inst, s_sph; int s_nBox = 0;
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

void add(std::vector<GI>& L, double ru, double ry, double rv, float yaw, float sx, float sy, float sz, const float* col)
{
	GI gi = { { (float)ru, (float)ry, (float)rv, yaw }, { sx, sy, sz, 0.f }, { col[0], col[1], col[2], 0.f } };
	L.push_back(gi);
}
void collect(const BobScnState& st)
{
	s_inst.clear(); s_sph.clear();
	const double ex = st.vx * 0.01, ey = st.vy * 0.01, ez = st.vz * 0.01;
	const double t = s_timeCs * 0.01;
	static const float SILVER[3] = { 0.70f, 0.71f, 0.72f }, CABLE[3] = { 0.20f, 0.20f, 0.21f };
	const float wind = (float)(225.0 * 3.14159265 / 180.0);
	for (const Balloon& b : s_bal) {
		const double sw = sin(t * 0.21 + b.phase), sw2 = sin(t * 0.13 + 2.0 * b.phase);
		const double bu = b.u + 6.0 * sw, bv = b.v + 4.0 * sw2, by = b.ground + b.height + 3.0 * sw2;
		const double ru = bu - ex, rv = bv - ez, ry = by - ey;
		if (ru * ru + rv * rv > s_dist * s_dist) continue;
		if (!visible(st, ru, ry - b.height * 0.5, rv, b.height * 0.5 + 20.0)) continue;
		const float yaw = wind + (float)(0.10 * sw);
		const double fu = sin(yaw), fv = cos(yaw), cu = cos(yaw), cv = -sin(yaw);
		add(s_sph, ru, ry - 4.25, rv, yaw, 8.5f, 8.5f, 19.0f, SILVER);
		add(s_sph, ru - fu * 5.5, ry - 3.4, rv - fv * 5.5, yaw, 6.0f, 6.8f, 8.0f, SILVER);
		add(s_inst, ru - fu * 9.0, ry + 0.5, rv - fv * 9.0, yaw, 0.25f, 4.2f, 4.5f, SILVER);
		add(s_inst, ru - fu * 9.0 + cu * 3.2, ry - 2.6, rv - fv * 9.0 + cv * 3.2, yaw, 3.6f, 0.25f, 4.5f, SILVER);
		add(s_inst, ru - fu * 9.0 - cu * 3.2, ry - 2.6, rv - fv * 9.0 - cv * 3.2, yaw, 3.6f, 0.25f, 4.5f, SILVER);
		add(s_inst, ru + fu * 6.0, b.ground - ey, rv + fv * 6.0, yaw, 0.35f, (float)(by - 4.0 - b.ground), 0.35f, CABLE);
	}
	static const float HULL[3] = { 0.16f, 0.12f, 0.09f }, SAIL[3] = { 0.55f, 0.27f, 0.15f }, LIGHTER[3] = { 0.10f, 0.10f, 0.10f },
	                   TUG[3] = { 0.12f, 0.12f, 0.13f }, FUNNEL[3] = { 0.55f, 0.15f, 0.10f }, MAST[3] = { 0.30f, 0.24f, 0.17f };
	for (int i = 0; i < NBARGE && s_barges; i++) {
		const uint64_t h = mix64(0xBA46E00000000000ull + (uint64_t)i);
		const double ph = h01(h, 0) * 6.2831853, dr = 12.0 * sin(t * 0.004 + ph);
		const float yaw = (float)(BARGES[i][2] * 3.14159265 / 180.0 + ((h >> 63) ? 3.14159265 : 0.0) + 0.06 * sin(t * 0.05 + ph));
		const double fu = sin(yaw), fv = cos(yaw);
		const double bu = BARGES[i][0] + fu * dr, bv = BARGES[i][1] + fv * dr;
		const double ru = bu - ex, rv = bv - ez; if (ru * ru + rv * rv > 7000.0 * 7000.0) continue;
		s_bg[0]++;
		long a = 0; unsigned char ty = 0; double gy = 0.0; int src = 2;
		if (bob_scenery_ground_cm((long)floor(bu * 100.0), (long)floor(bv * 100.0), &a, &ty) >= 1) { gy = a * 0.01; s_bg[1]++; src = 1; }
		else s_bg[2]++;
		const double ry = gy - ey;
		if (!visible(st, ru, ry, rv, 30.0)) { s_bg[4]++; continue; }
		s_bg[5]++;
		if (s_trace && (s_frames % 300) == 0) fprintf(stderr, "[london] craft %d at u %.0f v %.0f: water %.2f m (%s, type %d; coarse grid would give %.2f m), %.0f m from the eye\n", i, bu, bv, gy,
		                                              src == 1 ? "block cache" : "river level", (int)ty, bob_coarse_ground_cm((long)floor(bu * 100.0), (long)floor(bv * 100.0)) * 0.01, sqrt(ru * ru + rv * rv));
		const double k = h01(h, 16);
		if (k < 0.6) {
			add(s_inst, ru, ry - 0.4, rv, yaw, 5.2f, 1.6f, 24.0f, HULL);
			add(s_inst, ru + fu * 2.0, ry + 1.2, rv + fv * 2.0, yaw, 0.35f, 16.0f, 0.35f, MAST);
			add(s_inst, ru - fu * 2.5, ry + 2.5, rv - fv * 2.5, yaw, 0.15f, 11.0f, 8.0f, SAIL);
		} else if (k < 0.88) {
			add(s_inst, ru, ry - 0.3, rv, yaw, 5.0f, 1.3f, 15.0f, LIGHTER);
			if (h01(h, 32) < 0.5) add(s_inst, ru + fv * 5.4, ry - 0.3, rv - fu * 5.4, yaw, 5.0f, 1.3f, 15.0f, LIGHTER);
		} else {
			add(s_inst, ru, ry - 0.5, rv, yaw, 5.0f, 2.2f, 20.0f, TUG);
			add(s_inst, ru + fu * 1.0, ry + 1.7, rv + fv * 1.0, yaw, 3.4f, 2.2f, 6.0f, TUG);
			add(s_inst, ru + fu * 1.5, ry + 3.9, rv + fv * 1.5, yaw, 1.3f, 2.8f, 1.3f, FUNNEL);
		}
	}
	s_nBox = (int)s_inst.size();
	s_inst.insert(s_inst.end(), s_sph.begin(), s_sph.end());
}

void draw(const BobScnState& st, int usew, float zf, float q33, float q43)
{
	s_instSum += (long)s_inst.size();
	if (s_inst.empty()) return;
	GLint prevProg = 0, prevAB = 0; glGetIntegerv(0x8B8D , &prevProg); glGetIntegerv(GL_ARRAY_BUFFER_BINDING, &prevAB);
	const GLboolean cVA = glIsEnabled(GL_VERTEX_ARRAY), cCA = glIsEnabled(GL_COLOR_ARRAY), cTA = glIsEnabled(GL_TEXTURE_COORD_ARRAY),
	                cFA = glIsEnabled(GL_FOG_COORD_ARRAY), cSA = glIsEnabled(GL_SECONDARY_COLOR_ARRAY), cNA = glIsEnabled(GL_NORMAL_ARRAY);
	const GLboolean eDT = glIsEnabled(GL_DEPTH_TEST), eBL = glIsEnabled(GL_BLEND), eAT = glIsEnabled(GL_ALPHA_TEST),
	                eCF = glIsEnabled(GL_CULL_FACE), eFG = glIsEnabled(GL_FOG), eTX = glIsEnabled(GL_TEXTURE_2D);
	GLint dFunc = GL_LEQUAL; GLboolean dMask = GL_TRUE;
	glGetIntegerv(GL_DEPTH_FUNC, &dFunc); glGetBooleanv(GL_DEPTH_WRITEMASK, &dMask);
	if (s_trace) glGetError();
	const int timing = s_trace && s_q[0];
	const int qi = (int)(s_frames & 1);
	if (timing && !s_qPending[qi]) g.BeginQuery(0x88BF , s_q[qi]);

	if (cVA) glDisableClientState(GL_VERTEX_ARRAY); if (cCA) glDisableClientState(GL_COLOR_ARRAY);
	if (cTA) glDisableClientState(GL_TEXTURE_COORD_ARRAY); if (cFA) glDisableClientState(GL_FOG_COORD_ARRAY);
	if (cSA) glDisableClientState(GL_SECONDARY_COLOR_ARRAY); if (cNA) glDisableClientState(GL_NORMAL_ARRAY);
	glEnable(GL_DEPTH_TEST); glDepthFunc(GL_LEQUAL); glDepthMask(GL_TRUE);
	glDisable(GL_BLEND); glDisable(GL_ALPHA_TEST); glDisable(GL_FOG); glDisable(GL_TEXTURE_2D); glDisable(GL_CULL_FACE);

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
		g.Uniform4f(u_Cam, 0.f, (float)(st.vy * 0.01), 0.f, 0.f);
		const float sy = st.sun[1]; const float day = 0.25f + 0.75f * fminf(fmaxf((sy + 0.05f) / 0.40f, 0.f), 1.f);
		g.Uniform4f(u_Misc, st.fogDensity, (st.lookParts & 1) ? 1.f : 0.f, st.lookVis > 100.f ? st.lookVis : 40000.f, day);
	}
	g.BindBuffer(GL_ARRAY_BUFFER, s_vbo);
	g.EnableVertexAttribArray(0); g.EnableVertexAttribArray(1);
	g.VertexAttribPointer(0, 3, GL_FLOAT, GL_FALSE, 6 * sizeof(float), (const void*)0);
	g.VertexAttribPointer(1, 3, GL_FLOAT, GL_FALSE, 6 * sizeof(float), (const void*)(3 * sizeof(float)));
	g.BindBuffer(GL_ARRAY_BUFFER, s_ibo);
	const size_t bytes = s_inst.size() * sizeof(GI);
	if (bytes > s_iboCap) s_iboCap = bytes + bytes / 2;
	g.BufferData(GL_ARRAY_BUFFER, (ptrdiff_t)s_iboCap, 0, 0x88E0 );
	g.BufferSubData(GL_ARRAY_BUFFER, 0, (ptrdiff_t)bytes, s_inst.data());
	for (int a = 2; a <= 4; a++) { g.EnableVertexAttribArray((GLuint)a); g.VertexAttribDivisor((GLuint)a, 1); }
	for (int pass = 0; pass < 2; pass++) {
		const size_t first = pass ? (size_t)s_nBox : 0, n = pass ? s_inst.size() - s_nBox : (size_t)s_nBox;
		if (!n) continue;
		for (int a = 2; a <= 4; a++) g.VertexAttribPointer((GLuint)a, 4, GL_FLOAT, GL_FALSE, sizeof(GI), (const void*)(first * sizeof(GI) + (size_t)(a - 2) * 4 * sizeof(float)));
		g.DrawArraysInstanced(GL_TRIANGLES, pass ? s_sphFirst : 0, pass ? s_sphN : s_boxN, (GLsizei)n);
	}

	for (int a = 2; a <= 4; a++) g.VertexAttribDivisor((GLuint)a, 0);
	for (int a = 0; a <= 4; a++) g.DisableVertexAttribArray((GLuint)a);
	g.BindBuffer(GL_ARRAY_BUFFER, (GLuint)prevAB);
	g.UseProgram((GLuint)prevProg);
	if (cVA) glEnableClientState(GL_VERTEX_ARRAY); else glDisableClientState(GL_VERTEX_ARRAY);
	if (cCA) glEnableClientState(GL_COLOR_ARRAY); if (cTA) glEnableClientState(GL_TEXTURE_COORD_ARRAY);
	if (cFA) glEnableClientState(GL_FOG_COORD_ARRAY); if (cSA) glEnableClientState(GL_SECONDARY_COLOR_ARRAY);
	if (cNA) glEnableClientState(GL_NORMAL_ARRAY);
	if (!eDT) glDisable(GL_DEPTH_TEST); glDepthFunc((GLenum)dFunc); glDepthMask(dMask);
	if (eBL) glEnable(GL_BLEND); if (eAT) glEnable(GL_ALPHA_TEST); if (eFG) glEnable(GL_FOG); if (eTX) glEnable(GL_TEXTURE_2D);
	if (eCF) glEnable(GL_CULL_FACE);

	if (s_trace) { const GLenum e = glGetError(); if (e != GL_NO_ERROR && ++s_glErrFrames <= 5) fprintf(stderr, "[london] GL error 0x%x raised BY the pass (frame %ld)\n", e, s_frames); }
	if (timing) {
		if (!s_qPending[qi]) { g.EndQuery(0x88BF); s_qPending[qi] = 1; }
		const int pj = qi ^ 1;
		if (s_qPending[pj]) { GLuint avail = 0; g.GetQueryObjectuiv(s_q[pj], 0x8867, &avail);
			if (avail) { GLuint ns = 0; g.GetQueryObjectuiv(s_q[pj], 0x8866, &ns); const double ms = ns * 1e-6;
				s_gpuMs += ms; if (ms > s_gpuMax) s_gpuMax = ms; s_gpuN++; s_qPending[pj] = 0; } }
	}
}

}

void bob_period_london_arm(long timeOfDayCs)
{
	if (!ld_on()) return;
	s_timeCs = timeOfDayCs; s_armed = 1;
}

extern "C" void bob_period_london_endscene(int usew, float zfactor, float m33, float m43)
{
	if (!s_armed) return;
	BobScnState st; memset(&st, 0, sizeof st);
	if (!bob_video_scenery_state(&st) || st.inRT) return;
	s_armed = 0;
	if (st.lookFrame != st.frameNo) return;
	const double t0 = now_ms();
	if (!gl_init()) return;
	place();
	s_frames++;
	collect(st);
	draw(st, usew, zfactor, m33, m43);
	const double ms = now_ms() - t0; s_cpuMs += ms; if (ms > s_cpuMax) s_cpuMax = ms; s_statN++;
	if (s_trace && (s_frames % 300) == 0) {
		fprintf(stderr, "[london] frame %ld: t=%ld cs, %.0f parts/frame, CPU %.3f ms mean (max %.2f), GPU %.3f ms mean (max %.2f, n=%ld), GL error frames %ld\n",
		        st.frameNo, s_timeCs, s_statN ? (double)s_instSum / s_statN : 0.0, s_statN ? s_cpuMs / s_statN : 0.0, s_cpuMax,
		        s_gpuN ? s_gpuMs / s_gpuN : 0.0, s_gpuMax, s_gpuN, s_glErrFrames);
		fprintf(stderr, "[london] Thames craft over the period: %ld in range (7 km), water line %ld from the block cache + %ld river level, %ld out of view, %ld drawn\n",
		        s_bg[0], s_bg[1], s_bg[2], s_bg[4], s_bg[5]);
		for (long& c : s_bg) c = 0;
		s_cpuMs = s_cpuMax = s_gpuMs = s_gpuMax = 0; s_statN = s_gpuN = s_instSum = 0;
		fflush(stderr);
	}
}

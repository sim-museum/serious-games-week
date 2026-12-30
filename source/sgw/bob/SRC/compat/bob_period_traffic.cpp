// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "bob_period_traffic.h"
#include "bob_scenery.h"
#include "bob_period_ground.h"
#include <SDL.h>
#include <SDL_opengl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdint.h>
#include <math.h>
#include <time.h>
#include <vector>

namespace {

int s_on = -1, s_trace = 0;
double s_dist = 2500.0;
int tr_on(void)
{
	if (s_on < 0) {
		const char* e = getenv("BOB_PERIOD_TRAFFIC");
		s_on = e ? (atoi(e) != 0) : 1;
		const char* d = getenv("BOB_PERIOD_TRAFFIC_DIST"); if (d && atof(d) > 100.0) s_dist = atof(d);
		const char* t = getenv("BOB_TRACE_TRAFFIC"); s_trace = (t && *t && *t != '0') ? 1 : 0;
		fprintf(stderr, "[traffic] TERRAIN-PG-TRAFFIC-1 road traffic %s (map roads, radius %.0f m; needs the Routes option)%s\n",
		        s_on ? "ON" : "OFF", s_dist, s_on ? "; BOB_PERIOD_TRAFFIC=0 turns it off" : "");
	}
	return s_on;
}
double now_ms(void) { struct timespec t; clock_gettime(CLOCK_MONOTONIC, &t); return t.tv_sec * 1000.0 + t.tv_nsec * 1e-6; }

const int NB = 512, IDXSZ = 12;
const double BLOCK_M = 1310.72, PT_M = 5.12 / 16.0;
int s_fileState = 0; uint8_t* s_body = 0; const uint8_t* s_data = 0; uint32_t s_dataLen = 0;
inline uint32_t rd32(const uint8_t* p) { return p[0] | (p[1] << 8) | (p[2] << 16) | ((uint32_t)p[3] << 24); }
inline uint16_t rd16(const uint8_t* p) { return (uint16_t)(p[0] | (p[1] << 8)); }
int tr_file(void)
{
	if (s_fileState) return s_fileState > 0;
	s_fileState = -1;
	char path[1024];
	const char* e = getenv("BOB_PERIOD_ROUTES_FILE");
	if (e && *e) snprintf(path, sizeof(path), "%s", e);
	else {
		const char* r = getenv("BOB_PERIOD_GROUND_FILE");
		if (!r || !*r) r = "Landscap/bobluc1.bin";
		const char* sl = strrchr(r, '/');
		if (sl) snprintf(path, sizeof(path), "%.*s/bobrte1.bin", (int)(sl - r), r); else snprintf(path, sizeof(path), "bobrte1.bin");
	}
	FILE* f = fopen(path, "rb");
	if (!f) { fprintf(stderr, "[traffic] cannot open %s: no road traffic\n", path); return 0; }
	uint8_t h[64]; uint32_t v[11];
	bool ok = fread(h, 1, 64, f) == 64 && memcmp(h, "BOBRTE1\0", 8) == 0;
	if (ok) for (int i = 0; i < 11; i++) v[i] = rd32(h + 8 + 4 * i);
	if (!ok || v[0] != 1 || v[1] != (uint32_t)NB || v[2] != (uint32_t)NB || v[3] != 131072 || v[4] != 16 ||
	    v[10] < (uint32_t)IDXSZ * NB * NB || v[10] > 64u * 1024 * 1024 || v[9] > 64u * 1024 * 1024) {
		fprintf(stderr, "[traffic] %s: not a BOBRTE1 v1 file: no road traffic\n", path); fclose(f); return 0; }
	uint8_t* z = (uint8_t*)malloc(v[9] ? v[9] : 1);
	s_body = (uint8_t*)malloc(v[10]);
	ok = z && s_body && fread(z, 1, v[9], f) == v[9] && bob_pg_inflate(z, v[9], s_body, v[10]) == (long)v[10];
	free(z); fclose(f);
	if (!ok) { fprintf(stderr, "[traffic] %s: body unreadable: no road traffic\n", path); free(s_body); s_body = 0; return 0; }
	s_data = s_body + IDXSZ * NB * NB; s_dataLen = v[10] - IDXSZ * NB * NB;
	fprintf(stderr, "[traffic] %s: %u map road lines\n", path, v[6]);
	s_fileState = 1;
	return 1;
}

uint64_t mix64(uint64_t x)
{
	x += 0x9E3779B97F4A7C15ull; uint64_t z = x;
	z = (z ^ (z >> 30)) * 0xBF58476D1CE4E5B9ull; z = (z ^ (z >> 27)) * 0x94D049BB133111EBull; return z ^ (z >> 31);
}
inline double h01(uint64_t h, int sh) { return ((h >> sh) & 0xFFFF) / 65536.0; }
int in_england(double u, double v) { return (u - 337948.0) * 129703.0 - (v - 235685.0) * 89883.0 <= 0.0; }

struct Kind { float len, wid, hgt, speed; float body[3], cab[3]; float cabLen, cabHgt; };
const int NKIND = 10;
const Kind KINDS[NKIND] = {
	{ 6.4f, 2.3f, 2.9f, 9.0f, { 0.30f, 0.33f, 0.20f }, { 0.26f, 0.29f, 0.17f }, 1.8f, 2.3f },
	{ 6.0f, 2.2f, 2.6f, 8.5f, { 0.42f, 0.30f, 0.20f }, { 0.20f, 0.24f, 0.30f }, 1.8f, 2.2f },
	{ 4.4f, 1.8f, 2.1f, 10.0f, { 0.62f, 0.58f, 0.50f }, { 0.62f, 0.58f, 0.50f }, 0.0f, 0.0f },
	{ 8.6f, 2.4f, 3.2f, 8.0f, { 0.58f, 0.12f, 0.10f }, { 0.58f, 0.12f, 0.10f }, 0.0f, 0.0f },
	{ 4.0f, 1.6f, 1.5f, 12.0f, { 0.10f, 0.10f, 0.11f }, { 0.10f, 0.10f, 0.11f }, 0.0f, 0.0f },
	{ 3.4f, 1.5f, 1.4f, 2.0f, { 0.40f, 0.28f, 0.16f }, { 0.30f, 0.20f, 0.12f }, 1.4f, 1.6f },
	{ 2.1f, 0.8f, 1.2f, 14.0f, { 0.26f, 0.28f, 0.18f }, { 0.26f, 0.28f, 0.18f }, 0.0f, 0.0f },
	{ 6.6f, 2.3f, 2.4f, 8.0f, { 0.55f, 0.14f, 0.10f }, { 0.20f, 0.22f, 0.24f }, 1.9f, 2.3f },
	{ 4.2f, 1.7f, 1.6f, 12.0f, { 0.42f, 0.38f, 0.26f }, { 0.42f, 0.38f, 0.26f }, 0.0f, 0.0f },
	{ 2.9f, 1.7f, 1.9f, 4.0f, { 0.46f, 0.20f, 0.14f }, { 0.30f, 0.30f, 0.30f }, 1.0f, 1.9f },
};
const float TINTS[6][3] = { { 0.09f, 0.09f, 0.10f }, { 0.10f, 0.13f, 0.24f }, { 0.30f, 0.09f, 0.09f }, { 0.12f, 0.20f, 0.12f },
                            { 0.36f, 0.36f, 0.35f }, { 0.62f, 0.58f, 0.50f } };
int pick_kind(uint64_t h, int cls, int england, double town)
{
	const double r = h01(h, 40);
	const double army = england ? 0.18 : 0.26;
	if (r < army) return h01(h, 24) < 0.25 ? 6 : h01(h, 24) < 0.40 ? 8 : 0;
	const double q = (r - army) / (1.0 - army);
	if (town >= 2.0) {
		if (q < 0.12) return 1; if (q < 0.30) return 2; if (q < (cls == 1 ? 0.48 : 0.40)) return 3; if (q < 0.92) return 4; return 5; }
	if (q < 0.20) return 1; if (q < 0.30) return 2; if (q < 0.36) return 7; if (q < (cls == 1 ? 0.40 : 0.37)) return 3;
	if (q < 0.70) return 4; if (q < 0.88) return 5; return 9;
}

struct Veh { double u, v; float yaw; int kind, tint; };
void town_grid(const uint8_t* p, const uint8_t* end, int nl, unsigned char* g)
{
	memset(g, 0, 64);
	for (int li = 0; li < nl && p + 8 <= end; li++) {
		const int np = rd16(p + 4); const uint8_t* pts = p + 8; p += 8 + 4 * np; if (p > end) return;
		for (int k = 0; k < np; k++) { const int x = (short)rd16(pts + 4 * k), y = (short)rd16(pts + 4 * k + 2);
			if (x < 0 || y < 0 || x >= 4096 || y >= 4096) continue; unsigned char& c = g[(y >> 9) * 8 + (x >> 9)]; if (c < 255) c++; }
	}
}
void block_vehicles(int xb, int zb, double t, std::vector<Veh>& out)
{
	const uint8_t* ix = s_body + ((size_t)zb * NB + xb) * IDXSZ;
	const uint32_t off = rd32(ix); const int nl = rd16(ix + 4);
	if (!nl || off >= s_dataLen) return;
	const uint8_t* p = s_data + off;
	const uint8_t* end = s_data + s_dataLen;
	unsigned char tg[64]; town_grid(p, end, nl, tg);
	const double bu = xb * BLOCK_M, bv = zb * BLOCK_M;
	const int england = in_england(bu + 2048 * PT_M, bv + 2048 * PT_M);
	for (int li = 0; li < nl; li++) {
		if (p + 8 > end) return;
		const int cls = p[0], flags = p[2], np = rd16(p + 4);
		const uint8_t* pts = p + 8;
		p += 8 + 4 * np;
		if (p > end || np < 2 || (flags & 1)) continue;
		double S = 0; for (int k = 1; k < np; k++) {
			const double dx = (short)rd16(pts + 4 * k) - (short)rd16(pts + 4 * k - 4), dy = (short)rd16(pts + 4 * k + 2) - (short)rd16(pts + 4 * k - 2);
			S += sqrt(dx * dx + dy * dy); }
		S *= PT_M; if (S < 60.0) continue;
		const int mx = (short)rd16(pts + 4 * (np / 2)), my = (short)rd16(pts + 4 * (np / 2) + 2);
		const double town = 0.4 + ((mx >= 0 && my >= 0 && mx < 4096 && my < 4096) ? fmin(tg[(my >> 9) * 8 + (mx >> 9)] / 2.5, 7.0) : 0.0);
		const uint64_t hl = mix64(((uint64_t)(zb * NB + xb) << 20) ^ (uint64_t)li ^ 0x7A3F1C0000000000ull);
		const double rate = (cls == 1 ? 4.0 : 2.0) * town;
		const int n = (int)floor(S / 1000.0 * rate + h01(hl, 0));
		const int convoy = cls == 1 && S > 300.0 && h01(hl, 16) < 0.18 ? 4 + (int)(h01(hl, 32) * 3.0) : 0;
		for (int k = 0; k < n + convoy; k++) {
			const bool cv = k >= n; const int ck = k - n;
			const uint64_t h = cv ? mix64(hl ^ 0xC0A1000000000000ull) : mix64(hl + 0x100 * (uint64_t)(k + 1));
			const int kind = cv ? (ck == 0 ? 6 : 0) : pick_kind(h, cls, england, town);
			const double sp = cv ? 7.0 : KINDS[kind].speed * (0.8 + 0.4 * h01(h, 16));
			const int dir = (h >> 63) ? 1 : -1;
			double s = fmod(h01(h, 0) * S - dir * (cv ? ck * 24.0 : 0.0) + dir * sp * t, S); if (s < 0) s += S;
			double acc = 0; int seg = 1; double x0 = 0, y0 = 0, x1 = 0, y1 = 0, L = 0;
			for (; seg < np; seg++) {
				x0 = (short)rd16(pts + 4 * seg - 4); y0 = (short)rd16(pts + 4 * seg - 2); x1 = (short)rd16(pts + 4 * seg); y1 = (short)rd16(pts + 4 * seg + 2);
				L = sqrt((x1 - x0) * (x1 - x0) + (y1 - y0) * (y1 - y0)) * PT_M;
				if (acc + L >= s || seg == np - 1) break;
				acc += L;
			}
			if (L <= 0.01) continue;
			const double f = fmin(fmax((s - acc) / L, 0.0), 1.0);
			const double px = x0 + (x1 - x0) * f, py = y0 + (y1 - y0) * f;
			if (px < 0 || py < 0 || px >= 4096 || py >= 4096) continue;
			double du = (x1 - x0) * dir, dv = (y1 - y0) * dir; const double dl = sqrt(du * du + dv * dv); du /= dl; dv /= dl;
			const double side = (england ? -1.0 : 1.0) * (cls == 1 ? 2.0 : 1.5);
			Veh vh; vh.u = bu + px * PT_M + dv * side; vh.v = bv + py * PT_M - du * side;
			vh.yaw = (float)atan2(du, dv); vh.kind = kind;
			vh.tint = kind == 2 ? (h01(h, 48) < 0.5 ? 5 : (int)(h01(h, 52) * 5.0)) : kind == 4 ? (int)(h01(h, 48) * 5.0) : -1;
			out.push_back(vh);
		}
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
int s_boxN = 0;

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
		fprintf(stderr, "[traffic] shader compile FAILED -- traffic off:\n%.*s\n", (int)n, log); return 0; }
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
	    !g.Uniform4f || !g.Uniform3f) { fprintf(stderr, "[traffic] a GL entry point is UNAVAILABLE -- traffic off\n"); return 0; }
	GLuint vs = shader(0x8B31, VS), fs = shader(0x8B30, FS); if (!vs || !fs) return 0;
	GLuint p = g.CreateProgram(); g.AttachShader(p, vs); g.AttachShader(p, fs);
	g.BindAttribLocation(p, 0, "aPos"); g.BindAttribLocation(p, 1, "aNrm"); g.BindAttribLocation(p, 2, "aI0");
	g.BindAttribLocation(p, 3, "aI1"); g.BindAttribLocation(p, 4, "aI2");
	g.LinkProgram(p);
	GLint ok = 0; g.GetProgramiv(p, 0x8B82, &ok);
	if (!ok) { char log[2048]; GLsizei n = 0; g.GetProgramInfoLog(p, sizeof log, &n, log);
		fprintf(stderr, "[traffic] program link FAILED -- traffic off:\n%.*s\n", (int)n, log); return 0; }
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
	s_boxN = (int)(vb.size() / 6);
	GLint prevAB = 0; glGetIntegerv(GL_ARRAY_BUFFER_BINDING, &prevAB);
	g.GenBuffers(1, &s_vbo); g.BindBuffer(GL_ARRAY_BUFFER, s_vbo);
	g.BufferData(GL_ARRAY_BUFFER, (ptrdiff_t)(vb.size() * sizeof(float)), vb.data(), 0x88E4 );
	g.GenBuffers(1, &s_ibo);
	g.BindBuffer(GL_ARRAY_BUFFER, (GLuint)prevAB);
	if (g.GenQueries && g.BeginQuery && g.EndQuery && g.GetQueryObjectuiv) g.GenQueries(2, s_q);
	s_prog = p; s_gl = 1;
	fprintf(stderr, "[traffic] GL path ready\n");
	return 1;
}

int s_armed = 0, s_routes = 0; long s_timeCs = 0; long s_frames = 0;
long s_instSum = 0, s_statN = 0, s_gpuN = 0; double s_cpuMs = 0, s_cpuMax = 0, s_gpuMs = 0, s_gpuMax = 0;
long s_glErrFrames = 0;
struct GI { float a0[4], a1[4], a2[4]; };
std::vector<GI> s_inst;
std::vector<Veh> s_veh;
long s_cand = 0, s_gmiss = 0, s_coarse = 0;
extern "C" int bob_coarse_ground_cm(long x_cm, long z_cm);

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

void part(const Veh& vh, double ex, double ey, double ez, float y, float fwd, float len, float wid, float hgt, float y0, const float* col)
{
	const double fu = sin(vh.yaw), fv = cos(vh.yaw);
	GI gi = { { (float)(vh.u + fu * fwd - ex), (float)(y + y0 - ey), (float)(vh.v + fv * fwd - ez), vh.yaw }, { wid, hgt, len, 0.f }, { col[0], col[1], col[2], 0.f } };
	s_inst.push_back(gi);
}

void collect(const BobScnState& st)
{
	s_inst.clear();
	const double ex = st.vx * 0.01, ey = st.vy * 0.01, ez = st.vz * 0.01;
	const double reach = s_dist + 50.0, far2 = s_dist * s_dist;
	const double t = s_timeCs * 0.01;
	const int bx0 = (int)floor((ex - reach) / BLOCK_M), bx1 = (int)floor((ex + reach) / BLOCK_M);
	const int bz0 = (int)floor((ez - reach) / BLOCK_M), bz1 = (int)floor((ez + reach) / BLOCK_M);
	for (int zb = bz0; zb <= bz1; zb++) for (int xb = bx0; xb <= bx1; xb++) {
		if (xb < 0 || zb < 0 || xb >= NB || zb >= NB) continue;
		const double cu = (xb + 0.5) * BLOCK_M - ex, cv = (zb + 0.5) * BLOCK_M - ez;
		if (sqrt(cu * cu + cv * cv) - BLOCK_M * 0.71 > reach) continue;
		s_veh.clear(); block_vehicles(xb, zb, t, s_veh);
		for (const Veh& vh : s_veh) {
			const double ru = vh.u - ex, rv = vh.v - ez; if (ru * ru + rv * rv > far2) continue;
			long a = 0; unsigned char ty = 0;
			s_cand++;
			if (bob_scenery_ground_cm((long)floor(vh.u * 100.0), (long)floor(vh.v * 100.0), &a, &ty) < 1) {
				const int c = ru * ru + rv * rv > 1200.0 * 1200.0 ? bob_coarse_ground_cm((long)floor(vh.u * 100.0), (long)floor(vh.v * 100.0)) : -1;
				if (c < 0) { s_gmiss++; continue; }
				a = c; s_coarse++;
			}
			const float y = (float)(a * 0.01);
			if (!visible(st, ru, y - ey, rv, 10.0)) continue;
			const Kind& K = KINDS[vh.kind];
			const float* body = vh.tint >= 0 ? TINTS[vh.tint] : K.body;
			if (vh.kind == 6) {
				part(vh, ex, ey, ez, y, 0.f, K.len, K.wid, 0.9f, 0.2f, K.body);
				part(vh, ex, ey, ez, y, -0.1f, 0.5f, 0.5f, 0.8f, 0.9f, K.cab);
			} else if (vh.kind == 9) {
				part(vh, ex, ey, ez, y, 0.4f, 1.8f, 1.1f, 1.1f, 0.4f, K.body);
				part(vh, ex, ey, ez, y, -0.9f, 1.0f, 1.6f, 1.8f, 0.0f, K.cab);
			} else if (vh.kind == 5) {
				part(vh, ex, ey, ez, y, 1.0f, 1.9f, 0.6f, 1.3f, 0.3f, K.cab);
				part(vh, ex, ey, ez, y, -0.8f, 1.9f, 1.5f, 0.9f, 0.4f, K.body);
			} else if (K.cabLen > 0.f) {
				part(vh, ex, ey, ez, y, 0.5f * K.len - 0.5f * K.cabLen, K.cabLen, K.wid * 0.95f, K.cabHgt, 0.f, K.cab);
				part(vh, ex, ey, ez, y, -0.5f * K.cabLen, K.len - K.cabLen, K.wid, K.hgt - 0.3f, 0.3f, K.body);
			} else {
				part(vh, ex, ey, ez, y, 0.f, K.len, K.wid, K.hgt - 0.25f, 0.25f, body);
				if (vh.kind == 4 || vh.kind == 8) part(vh, ex, ey, ez, y, -0.2f, 2.0f, K.wid * 0.85f, 0.5f, K.hgt - 0.05f, body);
			}
		}
	}
}

void ref_hash(void)
{
	static long lastT = -1;
	const long tb = s_timeCs / 500;
	if (tb == lastT) return; lastT = tb;
	const double t = tb * 5.0;
	uint64_t h = 1469598103934665603ull; long n = 0;
	const int cx = (int)(302000.0 / BLOCK_M), cz = (int)(330000.0 / BLOCK_M);
	for (int zb = cz - 1; zb <= cz + 1; zb++) for (int xb = cx - 1; xb <= cx + 1; xb++) {
		s_veh.clear(); block_vehicles(xb, zb, t, s_veh);
		for (const Veh& vh : s_veh) { const long q[3] = { lround(vh.u * 10.0), lround(vh.v * 10.0), vh.kind };
			const unsigned char* b = (const unsigned char*)q; for (size_t i = 0; i < sizeof q; i++) { h ^= b[i]; h *= 1099511628211ull; } n++; }
	}
	fprintf(stderr, "[traffic] t=%ld cs ref vehicles=%ld hash=%016llx (frame time %ld cs)\n", tb * 500, n, (unsigned long long)h, s_timeCs);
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
	for (int a = 2; a <= 4; a++) { g.EnableVertexAttribArray((GLuint)a); g.VertexAttribDivisor((GLuint)a, 1);
		g.VertexAttribPointer((GLuint)a, 4, GL_FLOAT, GL_FALSE, sizeof(GI), (const void*)(size_t)((a - 2) * 4 * sizeof(float))); }
	g.DrawArraysInstanced(GL_TRIANGLES, 0, s_boxN, (GLsizei)s_inst.size());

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

	if (s_trace) { const GLenum e = glGetError(); if (e != GL_NO_ERROR && ++s_glErrFrames <= 5) fprintf(stderr, "[traffic] GL error 0x%x raised BY the pass (frame %ld)\n", e, s_frames); }
	if (timing) {
		if (!s_qPending[qi]) { g.EndQuery(0x88BF); s_qPending[qi] = 1; }
		const int pj = qi ^ 1;
		if (s_qPending[pj]) { GLuint avail = 0; g.GetQueryObjectuiv(s_q[pj], 0x8867, &avail);
			if (avail) { GLuint ns = 0; g.GetQueryObjectuiv(s_q[pj], 0x8866, &ns); const double ms = ns * 1e-6;
				s_gpuMs += ms; if (ms > s_gpuMax) s_gpuMax = ms; s_gpuN++; s_qPending[pj] = 0; } }
	}
}

}

void bob_period_traffic_arm(int routesOption, long timeOfDayCs)
{
	if (!tr_on()) return;
	s_routes = routesOption; s_timeCs = timeOfDayCs;
	if (s_routes) s_armed = 1;
}

extern "C" void bob_period_traffic_endscene(int usew, float zfactor, float m33, float m43)
{
	if (!s_armed) return;
	BobScnState st; memset(&st, 0, sizeof st);
	if (!bob_video_scenery_state(&st) || st.inRT) return;
	s_armed = 0;
	if (st.lookFrame != st.frameNo) return;
	if (!tr_file()) return;
	if (s_trace) ref_hash();
	const double t0 = now_ms();
	if (!gl_init()) return;
	s_frames++;
	collect(st);
	draw(st, usew, zfactor, m33, m43);
	const double ms = now_ms() - t0; s_cpuMs += ms; if (ms > s_cpuMax) s_cpuMax = ms; s_statN++;
	if (s_trace && (s_frames % 300) == 0) {
		fprintf(stderr, "[traffic] frame %ld: t=%ld cs, %.0f boxes/frame, CPU %.3f ms mean (max %.2f), GPU %.3f ms mean (max %.2f, n=%ld), GL error frames %ld; vehicles in range %ld, ground not cached %ld, on the coarse grid %ld\n",
		        st.frameNo, s_timeCs, s_statN ? (double)s_instSum / s_statN : 0.0, s_statN ? s_cpuMs / s_statN : 0.0, s_cpuMax,
		        s_gpuN ? s_gpuMs / s_gpuN : 0.0, s_gpuMax, s_gpuN, s_glErrFrames, s_cand, s_gmiss, s_coarse);
		s_cand = s_gmiss = s_coarse = 0;
		s_cpuMs = s_cpuMax = s_gpuMs = s_gpuMax = 0; s_statN = s_gpuN = s_instSum = 0;
		fflush(stderr);
	}
}

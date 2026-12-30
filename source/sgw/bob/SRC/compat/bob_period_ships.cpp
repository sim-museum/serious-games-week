// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "bob_period_ships.h"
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

namespace {

int s_on = -1, s_trace = 0;
double s_dist = 6000.0;
int sh_on(void)
{
	if (s_on < 0) {
		const char* e = getenv("BOB_PERIOD_SHIPS");
		s_on = e ? (atoi(e) != 0) : 1;
		const char* d = getenv("BOB_PERIOD_SHIPS_DIST"); if (d && atof(d) > 100.0) s_dist = atof(d);
		const char* t = getenv("BOB_TRACE_SHIPS"); s_trace = (t && *t && *t != '0') ? 1 : 0;
		fprintf(stderr, "[ships] TERRAIN-PG-SHIPS-1 harbour shipping %s (radius %.0f m)%s\n",
		        s_on ? "ON" : "OFF", s_dist, s_on ? "; BOB_PERIOD_SHIPS=0 turns it off" : "");
	}
	return s_on;
}
double now_ms(void) { struct timespec t; clock_gettime(CLOCK_MONOTONIC, &t); return t.tv_sec * 1000.0 + t.tv_nsec * 1e-6; }

struct Ship { double u, v; float yaw; int kind; float len; uint32_t h; };
std::vector<Ship> s_ships;
int s_fileState = 0;
int sh_file(void)
{
	if (s_fileState) return s_fileState > 0;
	s_fileState = -1;
	char path[1024];
	const char* e = getenv("BOB_PERIOD_SHIPS_FILE");
	if (e && *e) snprintf(path, sizeof path, "%s", e);
	else {
		const char* r = getenv("BOB_PERIOD_GROUND_FILE");
		if (!r || !*r) r = "Landscap/bobluc1.bin";
		const char* sl = strrchr(r, '/');
		if (sl) snprintf(path, sizeof path, "%.*s/bobshp1.txt", (int)(sl - r), r); else snprintf(path, sizeof path, "bobshp1.txt");
	}
	FILE* f = fopen(path, "r");
	if (!f) { fprintf(stderr, "[ships] cannot open %s: no ships\n", path); return 0; }
	char line[512];
	while (fgets(line, sizeof line, f)) {
		char nm[64]; double u, v; float yaw, len; int kind;
		if (sscanf(line, "ship %63s %lf %lf %f %d %f", nm, &u, &v, &yaw, &kind, &len) == 6 && kind >= 0 && kind <= 4 && len > 1.f) {
			Ship s = { u, v, yaw * 0.0174532925f, kind, len, 0 };
			uint32_t h = 2166136261u; const long q[2] = { lround(u * 10.0), lround(v * 10.0) };
			const unsigned char* b = (const unsigned char*)q; for (size_t i = 0; i < sizeof q; i++) { h ^= b[i]; h *= 16777619u; }
			s.h = h;
			s_ships.push_back(s);
		}
	}
	fclose(f);
	fprintf(stderr, "[ships] %s: %zu ships\n", path, s_ships.size());
	s_fileState = 1;
	return 1;
}

const float C_HULL_BLACK[3] = { 0.10f, 0.10f, 0.11f }, C_HULL_GREY[3] = { 0.42f, 0.45f, 0.48f }, C_HULL_RED[3] = { 0.32f, 0.12f, 0.08f };
const float C_DECK[3] = { 0.45f, 0.38f, 0.28f }, C_WHITE[3] = { 0.80f, 0.78f, 0.72f }, C_BROWN[3] = { 0.36f, 0.27f, 0.18f };
const float C_FUNNEL[3] = { 0.12f, 0.11f, 0.10f }, C_GREY2[3] = { 0.55f, 0.58f, 0.60f };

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
		fprintf(stderr, "[ships] shader compile FAILED -- ships off:\n%.*s\n", (int)n, log); return 0; }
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
	    !g.Uniform4f || !g.Uniform3f) { fprintf(stderr, "[ships] a GL entry point is UNAVAILABLE -- ships off\n"); return 0; }
	GLuint vs = shader(0x8B31, VS), fs = shader(0x8B30, FS); if (!vs || !fs) return 0;
	GLuint p = g.CreateProgram(); g.AttachShader(p, vs); g.AttachShader(p, fs);
	g.BindAttribLocation(p, 0, "aPos"); g.BindAttribLocation(p, 1, "aNrm"); g.BindAttribLocation(p, 2, "aI0");
	g.BindAttribLocation(p, 3, "aI1"); g.BindAttribLocation(p, 4, "aI2");
	g.LinkProgram(p);
	GLint ok = 0; g.GetProgramiv(p, 0x8B82, &ok);
	if (!ok) { char log[2048]; GLsizei n = 0; g.GetProgramInfoLog(p, sizeof log, &n, log);
		fprintf(stderr, "[ships] program link FAILED -- ships off:\n%.*s\n", (int)n, log); return 0; }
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
	fprintf(stderr, "[ships] GL path ready\n");
	return 1;
}

int s_armed = 0; long s_timeCs = 0; long s_frames = 0;
long s_instSum = 0, s_statN = 0, s_gpuN = 0; double s_cpuMs = 0, s_cpuMax = 0, s_gpuMs = 0, s_gpuMax = 0;
long s_glErrFrames = 0;
struct GI { float a0[4], a1[4], a2[4]; };
std::vector<GI> s_inst;
long s_cand = 0;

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

void part(const Ship& sh, double ex, double ey, double ez, float y, float fwd, float len, float wid, float hgt, float y0, const float* col)
{
	const double fu = sin(sh.yaw), fv = cos(sh.yaw);
	GI gi = { { (float)(sh.u + fu * fwd - ex), (float)(y + y0 - ey), (float)(sh.v + fv * fwd - ez), sh.yaw }, { wid, hgt, len, 0.f }, { col[0], col[1], col[2], 0.f } };
	s_inst.push_back(gi);
}

void collect(const BobScnState& st)
{
	s_inst.clear();
	const double ex = st.vx * 0.01, ey = st.vy * 0.01, ez = st.vz * 0.01;
	const double far2 = s_dist * s_dist;
	const double t = s_timeCs * 0.01;
	for (const Ship& sh : s_ships) {
		const double ru = sh.u - ex, rv = sh.v - ez; if (ru * ru + rv * rv > far2) continue;
		s_cand++;
		long a = 0; unsigned char ty = 0;
		float y = 0.f;
		if (bob_scenery_ground_cm((long)floor(sh.u * 100.0), (long)floor(sh.v * 100.0), &a, &ty) >= 1) y = (float)(a * 0.01);
		const double ph = (sh.h & 0xFFFF) * (6.2831853 / 65536.0);
		y += (float)(0.25 * sin(t * (0.55 + 0.1 * ((sh.h >> 16) & 7) / 7.0) + ph));
		if (!visible(st, ru, y - ey, rv, sh.len)) continue;
		const float L = sh.len, k = L / 40.f;
		const float* hull = sh.kind == 3 ? C_HULL_GREY : (sh.h & 0x40000000u) ? C_HULL_RED : C_HULL_BLACK;
		if (sh.kind == 0) {
			part(sh, ex, ey, ez, y, 0.f, L, 7.5f * k, 3.0f * k, -1.2f * k, hull);
			part(sh, ex, ey, ez, y, 0.42f * L, 0.14f * L, 7.0f * k, 1.2f * k, 1.8f * k, hull);
			part(sh, ex, ey, ez, y, -0.32f * L, 0.18f * L, 6.4f * k, 3.0f * k, 1.8f * k, C_WHITE);
			part(sh, ex, ey, ez, y, -0.38f * L, 2.2f * k, 2.2f * k, 4.5f * k, 4.6f * k, C_FUNNEL);
			part(sh, ex, ey, ez, y, 0.22f * L, 0.5f * k, 0.5f * k, 11.f * k, 1.8f * k, C_BROWN);
			part(sh, ex, ey, ez, y, -0.05f * L, 0.5f * k, 0.5f * k, 9.f * k, 1.8f * k, C_BROWN);
		} else if (sh.kind == 1) {
			part(sh, ex, ey, ez, y, 0.f, L, 6.8f * k, 3.2f * k, -1.4f * k, hull);
			part(sh, ex, ey, ez, y, 0.36f * L, 0.18f * L, 6.4f * k, 1.0f * k, 1.8f * k, hull);
			part(sh, ex, ey, ez, y, 0.02f * L, 3.5f * k, 4.0f * k, 2.6f * k, 1.8f * k, C_BROWN);
			part(sh, ex, ey, ez, y, -0.12f * L, 2.0f * k, 2.0f * k, 5.5f * k, 1.8f * k, C_FUNNEL);
			part(sh, ex, ey, ez, y, 0.30f * L, 0.45f * k, 0.45f * k, 10.f * k, 1.8f * k, C_BROWN);
		} else if (sh.kind == 2) {
			part(sh, ex, ey, ez, y, 0.f, L, 6.0f * k, 2.8f * k, -1.2f * k, hull);
			part(sh, ex, ey, ez, y, -0.18f * L, 2.8f * k, 3.4f * k, 2.4f * k, 1.6f * k, C_BROWN);
			part(sh, ex, ey, ez, y, -0.02f * L, 1.4f * k, 1.4f * k, 5.0f * k, 1.6f * k, C_FUNNEL);
			part(sh, ex, ey, ez, y, 0.33f * L, 0.4f * k, 0.4f * k, 9.f * k, 1.6f * k, C_BROWN);
			part(sh, ex, ey, ez, y, -0.42f * L, 0.35f * k, 0.35f * k, 6.f * k, 1.6f * k, C_BROWN);
		} else if (sh.kind == 4) {
			part(sh, ex, ey, ez, y, 0.f, L, 5.0f * k, 1.9f * k, -1.0f * k, C_HULL_BLACK);
			part(sh, ex, ey, ez, y, 0.05f * L, 0.62f * L, 4.2f * k, 0.6f * k, 0.9f * k, C_DECK);
			part(sh, ex, ey, ez, y, -0.40f * L, 0.12f * L, 3.6f * k, 1.6f * k, 0.9f * k, C_BROWN);
		} else {
			part(sh, ex, ey, ez, y, 0.f, L, 4.8f * k, 2.2f * k, -0.9f * k, hull);
			part(sh, ex, ey, ez, y, 0.10f * L, 0.22f * L, 3.4f * k, 1.8f * k, 1.3f * k, C_GREY2);
			part(sh, ex, ey, ez, y, 0.06f * L, 0.3f * k, 0.3f * k, 5.f * k, 3.1f * k, C_GREY2);
			part(sh, ex, ey, ez, y, -0.30f * L, 0.24f * L, 3.6f * k, 0.5f * k, 1.3f * k, C_DECK);
		}
	}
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

	if (s_trace) { const GLenum e = glGetError(); if (e != GL_NO_ERROR && ++s_glErrFrames <= 5) fprintf(stderr, "[ships] GL error 0x%x raised BY the pass (frame %ld)\n", e, s_frames); }
	if (timing) {
		if (!s_qPending[qi]) { g.EndQuery(0x88BF); s_qPending[qi] = 1; }
		const int pj = qi ^ 1;
		if (s_qPending[pj]) { GLuint avail = 0; g.GetQueryObjectuiv(s_q[pj], 0x8867, &avail);
			if (avail) { GLuint ns = 0; g.GetQueryObjectuiv(s_q[pj], 0x8866, &ns); const double ms = ns * 1e-6;
				s_gpuMs += ms; if (ms > s_gpuMax) s_gpuMax = ms; s_gpuN++; s_qPending[pj] = 0; } }
	}
}

}

void bob_period_ships_arm(long timeOfDayCs)
{
	if (!sh_on()) return;
	s_timeCs = timeOfDayCs; s_armed = 1;
}

extern "C" void bob_period_ships_endscene(int usew, float zfactor, float m33, float m43)
{
	if (!s_armed) return;
	BobScnState st; memset(&st, 0, sizeof st);
	if (!bob_video_scenery_state(&st) || st.inRT) return;
	s_armed = 0;
	if (st.lookFrame != st.frameNo) return;
	if (!sh_file() || s_ships.empty()) return;
	const double t0 = now_ms();
	if (!gl_init()) return;
	s_frames++;
	collect(st);
	draw(st, usew, zfactor, m33, m43);
	const double ms = now_ms() - t0; s_cpuMs += ms; if (ms > s_cpuMax) s_cpuMax = ms; s_statN++;
	if (s_trace && (s_frames % 300) == 0) {
		fprintf(stderr, "[ships] frame %ld: t=%ld cs, %.0f boxes/frame, CPU %.3f ms mean (max %.2f), GPU %.3f ms mean (max %.2f, n=%ld), GL error frames %ld; ships in range %ld\n",
		        st.frameNo, s_timeCs, s_statN ? (double)s_instSum / s_statN : 0.0, s_statN ? s_cpuMs / s_statN : 0.0, s_cpuMax,
		        s_gpuN ? s_gpuMs / s_gpuN : 0.0, s_gpuMax, s_gpuN, s_glErrFrames, s_cand);
		s_cand = 0;
		s_cpuMs = s_cpuMax = s_gpuMs = s_gpuMax = 0; s_statN = s_gpuN = s_instSum = 0;
		fflush(stderr);
	}
}

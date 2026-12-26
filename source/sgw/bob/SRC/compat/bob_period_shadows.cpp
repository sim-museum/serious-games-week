// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "bob_period_shadows.h"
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
#include <unordered_map>

extern "C" int bob_scenery_ab_suppress(void);

namespace {

const int NBLK = 512;
const double BLOCK_M = 1310.72, CELL_M = BLOCK_M / 64;
const double MIN_ELEV = 12.0 * 3.14159265358979 / 180.0;
double s_sdu = 0.70710678118654752, s_sdv = 0.70710678118654752;
double s_se = 0.5735764, s_ce = 0.8191520;
int s_sunGen = 0;

int s_on = -1, s_trace = 0;
float s_dbgLen = 1.f;
double s_dist = 3000.0, s_dark = 0.45;
int sh_on(void)
{
	if (s_on < 0) {
		const char* e = getenv("BOB_PERIOD_TREE_SHADOWS");
		s_on = e ? (atoi(e) != 0) : 1;
		const char* d = getenv("BOB_PERIOD_TREE_SHADOWS_DIST"); if (d && atof(d) > 100.0) s_dist = atof(d);
		const char* k = getenv("BOB_PERIOD_TREE_SHADOWS_DARK"); if (k) { const double v = atof(k); if (v >= 0.0 && v <= 1.0) s_dark = v; }
		const char* dl = getenv("BOB_PERIOD_TREE_SHADOWS_DEBUGLEN"); if (dl && atof(dl) > 0.0) s_dbgLen = (float)atof(dl);
		const char* t = getenv("BOB_TRACE_SHADOWS"); s_trace = (t && *t && *t != '0') ? 1 : 0;
		fprintf(stderr, "[shadows] TERRAIN-PG-SHADOW-1 tree shadows %s (away from the game's sun, radius %.0f m, darkening %.2f)%s\n",
		        s_on ? "ON" : "OFF", s_dist, s_dark, s_on ? "; BOB_PERIOD_TREE_SHADOWS=0 turns them off" : "");
	}
	return s_on;
}

double now_ms(void) { struct timespec t; clock_gettime(CLOCK_MONOTONIC, &t); return t.tv_sec * 1000.0 + t.tv_nsec * 1e-6; }

struct Dec { float du, dv, y, slope, a, b, B, k; };
struct SBlock { const float* src = 0; int n = 0; float sig = 0.f; int done = 0; int gen = 0; long lastUsed = 0; std::vector<Dec> d; };
std::unordered_map<int, SBlock> s_blk;
long s_frames = 0, s_reads = 0, s_built = 0;

inline double dec_tc(const Dec& d) { return d.b * s_ce / s_se; }
inline double dec_A(const Dec& d) { return 1.12 * sqrt(d.a * s_se * d.a * s_se + d.b * s_ce * d.b * s_ce) / s_se; }
void make_dec(const float* r, Dec& d)
{
	const double w = r[4], h = r[5];
	const double a = 0.5 * w * 0.92;
	d.du = r[0]; d.dv = r[1]; d.y = r[2]; d.slope = 0.f;
	d.a = (float)a; d.b = (float)(0.5 * h);
	const int hedge = w < 0.7 * CELL_M;
	d.B = (float)(hedge ? fmax(1.12 * a, 0.58 * CELL_M) : 1.12 * a);
	d.k = (float)(hedge ? 0.85 : 1.0);
}

int far_slope(int xb, int zb, Dec& d)
{
	const double t = dec_tc(d) + dec_A(d) * 0.8;
	const double u = xb * BLOCK_M + d.du + s_sdu * t, v = zb * BLOCK_M + d.dv + s_sdv * t;
	long a = 0; unsigned char ty = 0; s_reads++;
	if (bob_scenery_ground_cm((long)floor(u * 100.0), (long)floor(v * 100.0), &a, &ty) < 1) return 0;
	double sl = (a * 0.01 - d.y) / t;
	if (sl > 0.5) sl = 0.5; if (sl < -0.5) sl = -0.5;
	d.slope = (float)sl;
	return 1;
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
GLint u_C0, u_C1, u_C2, u_Proj, u_Clip, u_Clip2, u_Dir, u_Fog, u_FogCol, u_Cam, u_Misc, u_Shade;
size_t s_iboCap = 0;

const char* VS =
	"#version 120\n"
	"attribute vec2 aC; attribute vec4 aI0; attribute vec4 aI1;\n"
	"uniform vec3 uC0, uC1, uC2;\n"
	"uniform vec4 uProj;\n"
	"uniform vec4 uClip;\n"
	"uniform vec4 uClip2;\n"
	"uniform vec4 uDir;\n"
	"varying vec2 vUV; varying vec3 vRel; varying float vW; varying float vK;\n"
	"void main() {\n"
	"  float t = aI1.x + aC.y * aI1.y;\n"
	"  vec2 h = aI0.xz + uDir.xy * t + uDir.zw * (aC.x * aI1.z);\n"
	"  vec3 rel = vec3(h.x, aI0.y + aI0.w * t + 0.15, h.y);\n"
	"  float d = length(rel);\n"
	"  rel *= max(1.0 - (0.6 + 0.004 * d) / max(d, 1.0), 0.5);\n"
	"  vec3 c = rel * 100.0;\n"
	"  vec3 v = vec3(dot(c, uC0), dot(c, uC1), dot(c, uC2));\n"
	"  float w = v.z * uProj.z + uProj.w;\n"
	"  float zc = v.z * uClip.z + uClip.w;\n"
	"  float zz = uClip2.y > 0.5 ? (2.0 * zc * uClip2.x - 1.0) * w : 2.0 * zc - w;\n"
	"  gl_Position = vec4(v.x * uProj.x + uClip.x * w, -(v.y * uProj.y) + uClip.y * w, zz, w);\n"
	"  vUV = aC; vRel = rel; vW = w; vK = aI1.w;\n"
	"}\n";
const char* FS =
	"#version 120\n"
	"uniform vec3 uFogCol; uniform vec4 uFog; uniform vec4 uCam; uniform vec4 uMisc; uniform vec4 uShade;\n"
	"varying vec2 vUV; varying vec3 vRel; varying float vW; varying float vK;\n"
	"void main() {\n"
	"  float r = length(vUV);\n"
	"  float a = (1.0 - smoothstep(0.62, 1.0, r)) * vK * uShade.w;\n"
	"  if (a < 0.004) discard;\n"
	"  float vis = 1.0, dist = length(vRel);\n"
	"  if (uMisc.y > 0.5) {\n"
	"    float H = 1500.0;\n"
	"    float hc = max(uCam.y, 0.0), hp = max(uCam.y + vRel.y, 0.0), dh = hp - hc;\n"
	"    float od = abs(dh) < 1.0 ? exp(-hc / H) : (exp(-hc / H) - exp(-hp / H)) * H / dh;\n"
	"    vis *= exp(-dist / uMisc.z * od);\n"
	"  }\n"
	"  if (uFog.z > 0.5) {\n"
	"    float z = vW, f;\n"
	"    if (uFog.w > 2.5) f = clamp((uFog.y - z) / (uFog.y - uFog.x), 0.0, 1.0);\n"
	"    else if (uFog.w > 1.5) f = clamp(exp(-(uMisc.x * z) * (uMisc.x * z)), 0.0, 1.0);\n"
	"    else f = clamp(exp(-uMisc.x * z), 0.0, 1.0);\n"
	"    vis *= f;\n"
	"  }\n"
	"  gl_FragColor = vec4(mix(vec3(1.0), uShade.rgb, a * vis), 1.0);\n"
	"}\n";

GLuint shader(GLenum type, const char* src)
{
	GLuint sh = g.CreateShader(type); g.ShaderSource(sh, 1, &src, 0); g.CompileShader(sh);
	GLint ok = 0; g.GetShaderiv(sh, 0x8B81, &ok);
	if (!ok) { char log[2048]; GLsizei n = 0; g.GetShaderInfoLog(sh, sizeof log, &n, log);
		fprintf(stderr, "[shadows] shader compile FAILED -- tree shadows off:\n%.*s\n", (int)n, log); return 0; }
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
	    !g.Uniform4f || !g.Uniform3f) { fprintf(stderr, "[shadows] a GL entry point is UNAVAILABLE -- tree shadows off\n"); return 0; }
	GLuint vs = shader(0x8B31, VS), fs = shader(0x8B30, FS); if (!vs || !fs) return 0;
	GLuint p = g.CreateProgram(); g.AttachShader(p, vs); g.AttachShader(p, fs);
	g.BindAttribLocation(p, 0, "aC"); g.BindAttribLocation(p, 1, "aI0"); g.BindAttribLocation(p, 2, "aI1");
	g.LinkProgram(p);
	GLint ok = 0; g.GetProgramiv(p, 0x8B82, &ok);
	if (!ok) { char log[2048]; GLsizei n = 0; g.GetProgramInfoLog(p, sizeof log, &n, log);
		fprintf(stderr, "[shadows] program link FAILED -- tree shadows off:\n%.*s\n", (int)n, log); return 0; }
#define SU(v, n) v = g.GetUniformLocation(p, n);
	SU(u_C0, "uC0") SU(u_C1, "uC1") SU(u_C2, "uC2") SU(u_Proj, "uProj") SU(u_Clip, "uClip") SU(u_Clip2, "uClip2") SU(u_Dir, "uDir")
	SU(u_Fog, "uFog") SU(u_FogCol, "uFogCol") SU(u_Cam, "uCam") SU(u_Misc, "uMisc") SU(u_Shade, "uShade")
#undef SU
	static const float quad[12] = { -1, -1, 1, -1, 1, 1, -1, -1, 1, 1, -1, 1 };
	GLint prevAB = 0; glGetIntegerv(GL_ARRAY_BUFFER_BINDING, &prevAB);
	g.GenBuffers(1, &s_vbo); g.BindBuffer(GL_ARRAY_BUFFER, s_vbo);
	g.BufferData(GL_ARRAY_BUFFER, sizeof quad, quad, 0x88E4 );
	g.GenBuffers(1, &s_ibo);
	g.BindBuffer(GL_ARRAY_BUFFER, (GLuint)prevAB);
	if (g.GenQueries && g.BeginQuery && g.EndQuery && g.GetQueryObjectuiv) g.GenQueries(2, s_q);
	s_prog = p; s_gl = 1;
	fprintf(stderr, "[shadows] GL path ready\n");
	return 1;
}

int s_armed = 0;
long s_instSum = 0, s_statN = 0, s_gpuN = 0; double s_cpuMs = 0, s_cpuMax = 0, s_gpuMs = 0, s_gpuMax = 0;
long s_glErrFrames = 0;
struct GI { float a0[4], a1[4]; };
std::vector<GI> s_inst;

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
	s_inst.clear();
	const double ex = st.vx * 0.01, ey = st.vy * 0.01, ez = st.vz * 0.01;
	const double reach = s_dist + 40.0, far2 = s_dist * s_dist;
	const int bx0 = (int)floor((ex - reach) / BLOCK_M), bx1 = (int)floor((ex + reach) / BLOCK_M);
	const int bz0 = (int)floor((ez - reach) / BLOCK_M), bz1 = (int)floor((ez + reach) / BLOCK_M);
	const double t0 = now_ms();
	for (int zb = bz0; zb <= bz1; zb++) for (int xb = bx0; xb <= bx1; xb++) {
		if (xb < 0 || zb < 0 || xb >= NBLK || zb >= NBLK) continue;
		const double cu = (xb + 0.5) * BLOCK_M - ex, cv = (zb + 0.5) * BLOCK_M - ez;
		if (sqrt(cu * cu + cv * cv) - BLOCK_M * 0.71 > reach) continue;
		const float* rec = 0; const int n = bob_scenery_block_trees(xb, zb, &rec);
		const int key = zb * NBLK + xb;
		if (n <= 0 || !rec) { s_blk.erase(key); continue; }
		SBlock& b = s_blk[key];
		b.lastUsed = s_frames;
		const float sig = rec[2] + rec[(size_t)(n - 1) * 8 + 2] + rec[(size_t)(n / 2) * 8 + 2];
		if (b.src != rec || b.n != n || b.sig != sig) {
			b.src = rec; b.n = n; b.sig = sig; b.done = 0; b.d.clear(); b.d.reserve(n);
			for (int i = 0; i < n; i++) { const float* r = rec + (size_t)i * 8; if (r[7] >= 8.f) continue; Dec d; make_dec(r, d); b.d.push_back(d); }
		}
		if (b.gen != s_sunGen) { b.gen = s_sunGen; b.done = 0; }
		if (b.done < (int)b.d.size() && now_ms() - t0 < 0.6) {
			s_built++;
			while (b.done < (int)b.d.size() && now_ms() - t0 < 0.6) {
				const int lim = b.done + 64 < (int)b.d.size() ? b.done + 64 : (int)b.d.size();
				for (; b.done < lim; b.done++) far_slope(xb, zb, b.d[b.done]);
			}
		}
		const float by = b.d.empty() ? 0.f : b.d[0].y;
		if (!visible(st, cu, by - ey, cv, BLOCK_M * 0.75 + 40.0)) continue;
		const double ou = xb * BLOCK_M - ex, ov = zb * BLOCK_M - ez;
		for (const Dec& d : b.d) {
			const double ru = ou + d.du, rv = ov + d.dv, d2 = ru * ru + rv * rv;
			if (d2 > far2) continue;
			GI gi = { { (float)ru, (float)(d.y - ey), (float)rv, d.slope }, { (float)(dec_tc(d) * s_dbgLen), (float)(dec_A(d) * s_dbgLen), d.B, d.k } };
			s_inst.push_back(gi);
		}
	}
	if ((s_frames & 63) == 0)
		for (auto it = s_blk.begin(); it != s_blk.end(); ) { if (s_frames - it->second.lastUsed > 600) it = s_blk.erase(it); else ++it; }
}

void draw(const BobScnState& st, int usew, float zf, float q33, float q43)
{
	s_instSum += (long)s_inst.size();
	const float sy = st.sun[1]; const float day = fminf(fmaxf((sy - 0.02f) / 0.25f, 0.f), 1.f);
	if (s_inst.empty() || day <= 0.f || s_dark <= 0.0) return;

	GLint prevProg = 0, prevAB = 0; glGetIntegerv(0x8B8D , &prevProg); glGetIntegerv(GL_ARRAY_BUFFER_BINDING, &prevAB);
	const GLboolean cVA = glIsEnabled(GL_VERTEX_ARRAY), cCA = glIsEnabled(GL_COLOR_ARRAY), cTA = glIsEnabled(GL_TEXTURE_COORD_ARRAY),
	                cFA = glIsEnabled(GL_FOG_COORD_ARRAY), cSA = glIsEnabled(GL_SECONDARY_COLOR_ARRAY), cNA = glIsEnabled(GL_NORMAL_ARRAY);
	const GLboolean eDT = glIsEnabled(GL_DEPTH_TEST), eBL = glIsEnabled(GL_BLEND), eAT = glIsEnabled(GL_ALPHA_TEST),
	                eCF = glIsEnabled(GL_CULL_FACE), eFG = glIsEnabled(GL_FOG), eTX = glIsEnabled(GL_TEXTURE_2D);
	GLint dFunc = GL_LEQUAL, bSrc = GL_ONE, bDst = GL_ZERO; GLboolean dMask = GL_TRUE;
	glGetIntegerv(GL_DEPTH_FUNC, &dFunc); glGetBooleanv(GL_DEPTH_WRITEMASK, &dMask);
	glGetIntegerv(GL_BLEND_SRC, &bSrc); glGetIntegerv(GL_BLEND_DST, &bDst);
	if (s_trace) glGetError();
	const int timing = s_trace && s_q[0];
	const int qi = (int)(s_frames & 1);
	if (timing && !s_qPending[qi]) g.BeginQuery(0x88BF , s_q[qi]);

	if (cVA) glDisableClientState(GL_VERTEX_ARRAY); if (cCA) glDisableClientState(GL_COLOR_ARRAY);
	if (cTA) glDisableClientState(GL_TEXTURE_COORD_ARRAY); if (cFA) glDisableClientState(GL_FOG_COORD_ARRAY);
	if (cSA) glDisableClientState(GL_SECONDARY_COLOR_ARRAY); if (cNA) glDisableClientState(GL_NORMAL_ARRAY);
	static int nodepth = -1; if (nodepth < 0) nodepth = getenv("BOB_PERIOD_TREE_SHADOWS_NODEPTH") ? 1 : 0;
	if (nodepth) glDisable(GL_DEPTH_TEST); else glEnable(GL_DEPTH_TEST);
	glDepthFunc(GL_LEQUAL); glDepthMask(GL_FALSE);
	glEnable(GL_BLEND); glBlendFunc(GL_ZERO, GL_SRC_COLOR);
	glDisable(GL_ALPHA_TEST); glDisable(GL_FOG); glDisable(GL_TEXTURE_2D); glDisable(GL_CULL_FACE);

	g.UseProgram(s_prog);
	{	const float* R = st.R; const float W = (float)st.scrW, H = (float)st.scrH;
		g.Uniform3f(u_C0, R[0], R[3], R[6]); g.Uniform3f(u_C1, R[1], R[4], R[7]); g.Uniform3f(u_C2, R[2], R[5], R[8]);
		g.Uniform4f(u_Proj, st.p11 * st.sx * 2.f / W, st.p22 * st.sy * 2.f / H, st.p34, st.p44);
		g.Uniform4f(u_Clip, 2.f * st.cx / W - 1.f, 1.f - 2.f * st.cy / H, q33, q43);
		g.Uniform4f(u_Clip2, zf, usew ? 1.f : 0.f, 0.f, 0.f);
		g.Uniform4f(u_Dir, (float)s_sdu, (float)s_sdv, (float)s_sdv, (float)-s_sdu);
		const int fogOk = st.fogOn && (st.fogMode == 3 ? st.fogEnd > st.fogStart : (st.fogMode == 1 || st.fogMode == 2));
		g.Uniform4f(u_Fog, st.fogStart, st.fogEnd, fogOk ? 1.f : 0.f, (float)st.fogMode);
		g.Uniform3f(u_FogCol, st.fogColor[0], st.fogColor[1], st.fogColor[2]);
		g.Uniform4f(u_Cam, 0.f, (float)(st.vy * 0.01), 0.f, 0.f);
		g.Uniform4f(u_Misc, st.fogDensity, (st.lookParts & 1) ? 1.f : 0.f, st.lookVis > 100.f ? st.lookVis : 40000.f, 0.f);
		g.Uniform4f(u_Shade, 0.50f, 0.54f, 0.64f, (float)(s_dark / 0.45) * day);
	}
	g.BindBuffer(GL_ARRAY_BUFFER, s_vbo);
	g.EnableVertexAttribArray(0);
	g.VertexAttribPointer(0, 2, GL_FLOAT, GL_FALSE, 2 * sizeof(float), (const void*)0);
	g.BindBuffer(GL_ARRAY_BUFFER, s_ibo);
	const size_t bytes = s_inst.size() * sizeof(GI);
	if (bytes > s_iboCap) s_iboCap = bytes + bytes / 2;
	g.BufferData(GL_ARRAY_BUFFER, (ptrdiff_t)s_iboCap, 0, 0x88E0 );
	g.BufferSubData(GL_ARRAY_BUFFER, 0, (ptrdiff_t)bytes, s_inst.data());
	g.EnableVertexAttribArray(1); g.EnableVertexAttribArray(2);
	g.VertexAttribDivisor(1, 1); g.VertexAttribDivisor(2, 1);
	g.VertexAttribPointer(1, 4, GL_FLOAT, GL_FALSE, sizeof(GI), (const void*)0);
	g.VertexAttribPointer(2, 4, GL_FLOAT, GL_FALSE, sizeof(GI), (const void*)(4 * sizeof(float)));
	g.DrawArraysInstanced(GL_TRIANGLES, 0, 6, (GLsizei)s_inst.size());

	g.VertexAttribDivisor(1, 0); g.VertexAttribDivisor(2, 0);
	for (int a = 0; a < 3; a++) g.DisableVertexAttribArray((GLuint)a);
	g.BindBuffer(GL_ARRAY_BUFFER, (GLuint)prevAB);
	g.UseProgram((GLuint)prevProg);
	if (cVA) glEnableClientState(GL_VERTEX_ARRAY); else glDisableClientState(GL_VERTEX_ARRAY);
	if (cCA) glEnableClientState(GL_COLOR_ARRAY); if (cTA) glEnableClientState(GL_TEXTURE_COORD_ARRAY);
	if (cFA) glEnableClientState(GL_FOG_COORD_ARRAY); if (cSA) glEnableClientState(GL_SECONDARY_COLOR_ARRAY);
	if (cNA) glEnableClientState(GL_NORMAL_ARRAY);
	if (!eDT) glDisable(GL_DEPTH_TEST); glDepthFunc((GLenum)dFunc); glDepthMask(dMask);
	glBlendFunc((GLenum)bSrc, (GLenum)bDst); if (!eBL) glDisable(GL_BLEND);
	if (eAT) glEnable(GL_ALPHA_TEST); if (eFG) glEnable(GL_FOG); if (eTX) glEnable(GL_TEXTURE_2D);
	if (eCF) glEnable(GL_CULL_FACE);

	if (s_trace) { const GLenum e = glGetError(); if (e != GL_NO_ERROR && ++s_glErrFrames <= 5) fprintf(stderr, "[shadows] GL error 0x%x raised BY the pass (frame %ld)\n", e, s_frames); }
	if (timing) {
		if (!s_qPending[qi]) { g.EndQuery(0x88BF); s_qPending[qi] = 1; }
		const int pj = qi ^ 1;
		if (s_qPending[pj]) { GLuint avail = 0; g.GetQueryObjectuiv(s_q[pj], 0x8867, &avail);
			if (avail) { GLuint ns = 0; g.GetQueryObjectuiv(s_q[pj], 0x8866, &ns); const double ms = ns * 1e-6;
				s_gpuMs += ms; if (ms > s_gpuMax) s_gpuMax = ms; s_gpuN++; s_qPending[pj] = 0; } }
	}
}

}

extern "C" void bob_period_shadows_arm(void)
{
	if (sh_on()) s_armed = 1;
}

extern "C" void bob_period_shadows_endscene(int usew, float zfactor, const float* p16)
{
	if (!s_armed) return;
	BobScnState st; memset(&st, 0, sizeof st);
	if (!bob_video_scenery_state(&st) || st.inRT) return;
	s_armed = 0;
	if (st.lookFrame != st.frameNo) return;
	if (bob_scenery_ab_suppress()) return;
	static long abK = -1; if (abK < 0) { const char* e = getenv("BOB_PERIOD_TREE_SHADOWS_AB"); abK = e ? atol(e) : 0; }
	static long abN = 0; if (abK > 0 && ((abN++ / abK) & 1)) return;
	const double t0 = now_ms();
	if (!gl_init()) return;
	s_frames++;
	{	const double sx = st.sun[0], sy = st.sun[1], sz = st.sun[2], hz = sqrt(sx * sx + sz * sz);
		if (hz > 1e-3 && sy > 0.0) {
			const double du = -sx / hz, dv = -sz / hz, e = fmax(atan2(sy, hz), MIN_ELEV);
			const double se = sin(e), ce = cos(e);
			if (du * s_sdu + dv * s_sdv < 0.99939 || fabs(se - s_se) > 0.03 || !s_sunGen) {
				s_sunGen++;
				if (s_trace) fprintf(stderr, "[shadows] game sun (%.3f %.3f %.3f): shadows toward %.0f deg (clockwise from north), sun %.1f deg high%s\n",
				                     sx, sy, sz, fmod(atan2(du, dv) * 57.29577951 + 360.0, 360.0), atan2(sy, hz) * 57.29577951,
				                     atan2(sy, hz) < MIN_ELEV ? " (length as at 12 deg)" : "");
			}
			s_sdu = du; s_sdv = dv; s_se = se; s_ce = ce;
		}
	}
	collect(st);
	draw(st, usew, zfactor, p16[10], p16[14]);
	const double ms = now_ms() - t0; s_cpuMs += ms; if (ms > s_cpuMax) s_cpuMax = ms; s_statN++;
	if (s_trace && (s_frames % 300) == 0) {
		fprintf(stderr, "[shadows] frame %ld: %.0f decals/frame, %zu blocks, CPU %.3f ms mean (max %.2f), GPU %.3f ms mean (max %.2f, n=%ld), "
		        "ground reads %ld, block shares %ld, GL error frames %ld; game sun (%.2f %.2f %.2f)\n",
		        st.frameNo, s_statN ? (double)s_instSum / s_statN : 0.0, s_blk.size(), s_statN ? s_cpuMs / s_statN : 0.0, s_cpuMax,
		        s_gpuN ? s_gpuMs / s_gpuN : 0.0, s_gpuMax, s_gpuN, s_reads, s_built, s_glErrFrames, st.sun[0], st.sun[1], st.sun[2]);
		if (!s_inst.empty()) { const GI& q = s_inst[s_inst.size() / 2];
			fprintf(stderr, "[shadows] sample decal: rel (%.1f %.1f %.1f) slope %.3f centre %.1f m, half-length %.1f m, half-width %.1f m, k %.2f\n",
			        q.a0[0], q.a0[1], q.a0[2], q.a0[3], q.a1[0], q.a1[1], q.a1[2], q.a1[3]); }
		s_cpuMs = s_cpuMax = s_gpuMs = s_gpuMax = 0; s_statN = s_gpuN = s_instSum = 0;
		fflush(stderr);
	}
}

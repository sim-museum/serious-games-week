// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "bob_gpuwarn_logic.h"
#include <SDL.h>
#include <SDL_opengl.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <string>
#include <vector>

extern "C" int bob_in_the_3d(void);
extern "C" int bob_3d_paused(void);
extern "C" int bob_font_text_into(unsigned* buf, int w, int h, int x, int y, const char* str, int pixelH, unsigned color, int face);
extern "C" int bob_font_text_width(const char* str, int pixelH, int face);

static const char* const kMsgSoftware = "Graphics warning: the game is drawn by the CPU, not the graphics card (GPU). It will run very slowly.";
static const char* const kMsgLowFps   = "Graphics warning: the frame rate is very low. The game may not be running on the graphics card (GPU).";
static const char* const kMsgHint     = "Check that the graphics driver is installed.";
static const char* const kMsgDismiss  = "Press Ctrl+Shift+F1 to close this message.";

static BobGpuWarnWatch s_watch;
static int    s_on = -1;
static bool   s_software = false;
static double s_forceFps = 0.0;
static int    s_dismissAfter = -1, s_shownFrames = 0;
static Uint64 s_prev = 0;
static GLuint s_tex = 0;
static int    s_texW = 0, s_texH = 0, s_texCause = 0, s_texScrH = 0;
static bool   s_swallowUp = false;

static bool on(void)
{
	if (s_on < 0) { const char* e = getenv("BOB_GPUWARN"); s_on = (e && e[0] == '0' && !e[1]) ? 0 : 1; }
	return s_on != 0;
}

extern "C" void bob_gpuwarn_gl_init(void)
{
	static bool done = false;
	if (done) return;
	done = true;
	const char* v = (const char*)glGetString(GL_VENDOR);
	const char* r = (const char*)glGetString(GL_RENDERER);
	const char* ver = (const char*)glGetString(GL_VERSION);
	const char* force = getenv("BOB_GPUWARN_RENDERER");
	s_software = BobGpuWarnWatch::isSoftwareRenderer(force ? force : r);
	const char* fps = getenv("BOB_GPUWARN_FPS");
	if (fps && atof(fps) > 0.0) s_forceFps = atof(fps);
	const char* da = getenv("BOB_GPUWARN_DISMISS_AFTER");
	if (da) s_dismissAfter = atoi(da);
	fprintf(stderr, "[gpuwarn] GL vendor \"%s\" | renderer \"%s\" | version \"%s\"%s%s%s -> %s%s\n",
	        v ? v : "?", r ? r : "?", ver ? ver : "?",
	        force ? " | test renderer \"" : "", force ? force : "", force ? "\"" : "",
	        s_software ? "SOFTWARE (CPU) renderer" : "graphics card",
	        on() ? "" : " (warning off: BOB_GPUWARN=0)");
	if (s_forceFps > 0.0) fprintf(stderr, "[gpuwarn] test: simulated %.1f fps in a focused window (BOB_GPUWARN_FPS)\n", s_forceFps);
	fflush(stderr);
}

extern "C" int bob_gpuwarn_showing(void) { return s_watch.showing() ? 1 : 0; }

static void dismiss(const char* how)
{
	if (!s_watch.showing()) return;
	s_watch.dismiss();
	fprintf(stderr, "[gpuwarn] warning closed (%s); not shown again this flight\n", how);
	fflush(stderr);
}

extern "C" int bob_gpuwarn_key(int down, int repeat, int sym, int mod)
{
	if (sym != SDLK_F1) return 0;
	const bool combo = (mod & KMOD_CTRL) && (mod & KMOD_SHIFT) && !(mod & KMOD_ALT);
	if (down && combo && s_watch.showing()) { if (!repeat) dismiss("Ctrl+Shift+F1"); s_swallowUp = true; return 1; }
	if (!down && s_swallowUp) { s_swallowUp = false; return 1; }
	return 0;
}

static void wrap(const char* s, int h, int maxW, std::vector<std::string>& out)
{
	std::string line, word;
	const char* p = s;
	for (;;) {
		if (*p == ' ' || !*p) {
			if (!word.empty()) {
				std::string cand = line.empty() ? word : line + " " + word;
				if (!line.empty() && bob_font_text_width(cand.c_str(), h, 1) > maxW) { out.push_back(line); line = word; }
				else line = cand;
				word.clear();
			}
			if (!*p) break;
		} else word += *p;
		p++;
	}
	if (!line.empty()) out.push_back(line);
}

static void build_texture(int cause, int scrW, int scrH)
{
	int h = scrH / 34; if (h < 16) h = 16; if (h > 40) h = 40;
	const int pad = h, gap = h / 3, maxW = scrW * 8 / 10 - 2 * pad;
	std::vector<std::string> title, rest;
	wrap(cause == BobGpuWarnWatch::SOFTWARE ? kMsgSoftware : kMsgLowFps, h, maxW, title);
	wrap(kMsgHint, h, maxW, rest);
	rest.push_back("");
	wrap(kMsgDismiss, h, maxW, rest);
	int w = 0;
	for (size_t i = 0; i < title.size(); i++) { int t = bob_font_text_width(title[i].c_str(), h, 1); if (t > w) w = t; }
	for (size_t i = 0; i < rest.size(); i++) { int t = bob_font_text_width(rest[i].c_str(), h, 1); if (t > w) w = t; }
	const int rows = (int)(title.size() + rest.size());
	const int TW = w + 2 * pad, TH = rows * (h + gap) + 2 * pad;
	std::vector<unsigned> px((size_t)TW * TH, 0xE0181818u);
	const unsigned border = 0xFFE0A020u;
	for (int x = 0; x < TW; x++) for (int b = 0; b < 3; b++) { px[(size_t)b * TW + x] = border; px[(size_t)(TH - 1 - b) * TW + x] = border; }
	for (int y = 0; y < TH; y++) for (int b = 0; b < 3; b++) { px[(size_t)y * TW + b] = border; px[(size_t)y * TW + TW - 1 - b] = border; }
	int y = pad;
	for (size_t i = 0; i < title.size(); i++, y += h + gap) bob_font_text_into(&px[0], TW, TH, pad, y, title[i].c_str(), h, 0xFFC040, 1);
	for (size_t i = 0; i < rest.size(); i++, y += h + gap) if (!rest[i].empty()) bob_font_text_into(&px[0], TW, TH, pad, y, rest[i].c_str(), h, 0xF0F0F0, 1);
	if (!s_tex) glGenTextures(1, &s_tex);
	glBindTexture(GL_TEXTURE_2D, s_tex);
	glPixelStorei(GL_UNPACK_ALIGNMENT, 4);
	glPixelStorei(GL_UNPACK_ROW_LENGTH, 0);
	glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_LINEAR);
	glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_LINEAR);
	glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE);
	glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE);
	glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAX_LEVEL, 0);
	glTexImage2D(GL_TEXTURE_2D, 0, GL_RGBA, TW, TH, 0, GL_BGRA, GL_UNSIGNED_BYTE, &px[0]);
	s_texW = TW; s_texH = TH; s_texCause = cause; s_texScrH = scrH;
}

typedef void (*PfnUseProgram)(GLuint);
typedef void (*PfnActiveTexture)(GLenum);
typedef void (*PfnBindFramebuffer)(GLenum, GLuint);

static void draw(int dw, int dh)
{
	static PfnUseProgram useProgram = (PfnUseProgram)SDL_GL_GetProcAddress("glUseProgram");
	static PfnActiveTexture activeTexture = (PfnActiveTexture)SDL_GL_GetProcAddress("glActiveTexture");
	if (dw <= 0 || dh <= 0) return;
	glPushAttrib(GL_ALL_ATTRIB_BITS);
	glPushClientAttrib(GL_CLIENT_ALL_ATTRIB_BITS);
	GLint prevProg = 0, prevActive = GL_TEXTURE0;
	if (useProgram) { glGetIntegerv(0x8B8D , &prevProg); useProgram(0); }
	if (activeTexture) {
		glGetIntegerv(GL_ACTIVE_TEXTURE, &prevActive);
		for (int u = 1; u < 4; u++) { activeTexture(GL_TEXTURE0 + u); glDisable(GL_TEXTURE_2D); }
		activeTexture(GL_TEXTURE0);
	}
	if (!s_tex || s_texCause != s_watch.cause() || s_texScrH != dh) build_texture(s_watch.cause(), dw, dh);
	glViewport(0, 0, dw, dh);
	glMatrixMode(GL_TEXTURE);    glPushMatrix(); glLoadIdentity();
	glMatrixMode(GL_PROJECTION); glPushMatrix(); glLoadIdentity(); glOrtho(0, dw, dh, 0, -1, 1);
	glMatrixMode(GL_MODELVIEW);  glPushMatrix(); glLoadIdentity();
	glDisable(GL_DEPTH_TEST); glDepthMask(GL_FALSE);
	glDisable(GL_CULL_FACE); glDisable(GL_FOG); glDisable(GL_ALPHA_TEST); glDisable(GL_LIGHTING);
	glDisable(GL_SCISSOR_TEST); glDisable(GL_STENCIL_TEST);
	glColorMask(GL_TRUE, GL_TRUE, GL_TRUE, GL_FALSE);
	glEnable(GL_BLEND); glBlendFunc(GL_SRC_ALPHA, GL_ONE_MINUS_SRC_ALPHA);
	glEnable(GL_TEXTURE_2D); glBindTexture(GL_TEXTURE_2D, s_tex);
	glTexEnvi(GL_TEXTURE_ENV, GL_TEXTURE_ENV_MODE, GL_MODULATE);
	glColor4f(1, 1, 1, 1);
	const float x0 = (float)((dw - s_texW) / 2), y0 = (float)(dh / 8), x1 = x0 + s_texW, y1 = y0 + s_texH;
	glBegin(GL_QUADS);
	glTexCoord2f(0, 0); glVertex2f(x0, y0); glTexCoord2f(1, 0); glVertex2f(x1, y0);
	glTexCoord2f(1, 1); glVertex2f(x1, y1); glTexCoord2f(0, 1); glVertex2f(x0, y1);
	glEnd();
	glMatrixMode(GL_TEXTURE);    glPopMatrix();
	glMatrixMode(GL_PROJECTION); glPopMatrix();
	glMatrixMode(GL_MODELVIEW);  glPopMatrix();
	if (activeTexture) activeTexture((GLenum)prevActive);
	if (useProgram) useProgram((GLuint)prevProg);
	glPopClientAttrib();
	glPopAttrib();
}

extern "C" void bob_gpuwarn_frame(SDL_Window* win, int site, int loading)
{
	if (!on() || !win) return;
	const Uint64 now = SDL_GetPerformanceCounter();
	double dt = s_prev ? (double)(now - s_prev) / (double)SDL_GetPerformanceFrequency() : 0.0;
	s_prev = now;
	BobGpuWarnFrame f;
	f.flying = bob_in_the_3d() != 0;
	f.paused = f.flying && bob_3d_paused() != 0;
	f.loading = loading != 0;
	const Uint32 fl = SDL_GetWindowFlags(win);
	f.focusedVisible = (fl & SDL_WINDOW_INPUT_FOCUS) && !(fl & (SDL_WINDOW_MINIMIZED | SDL_WINDOW_HIDDEN));
	f.software = s_software;
	if (s_forceFps > 0.0 && f.flying) { dt = 1.0 / s_forceFps; f.focusedVisible = true; }
	f.dt = dt;
	const bool wasShowing = s_watch.showing();
	const int fired = s_watch.step(f);
	if (fired == BobGpuWarnWatch::SOFTWARE) {
		char fps[48];
		if (s_watch.runningFps() > 0.0) snprintf(fps, sizeof(fps), "about %.1f", s_watch.runningFps());
		else snprintf(fps, sizeof(fps), "not measured yet (first flight frame)");
		fprintf(stderr, "[gpuwarn] WARNING SHOWN: cause=software renderer, in-flight fps %s | \"%s\"\n", fps, kMsgSoftware);
		fflush(stderr);
	} else if (fired == BobGpuWarnWatch::LOW_FPS) {
		fprintf(stderr, "[gpuwarn] WARNING SHOWN: cause=low frame rate, measured %.1f fps over %.0f s (under %.0f) | \"%s\"\n",
		        s_watch.windowFps(), s_watch.windowSecs, s_watch.lowFps, kMsgLowFps);
		fflush(stderr);
	}
	if (s_watch.showing() && !wasShowing) s_shownFrames = 0;
	if (!s_watch.showing()) return;
	if (s_dismissAfter >= 0 && ++s_shownFrames > s_dismissAfter) { dismiss("BOB_GPUWARN_DISMISS_AFTER test hook"); return; }
	if (site != 1) return;
	int dw = 0, dh = 0; SDL_GL_GetDrawableSize(win, &dw, &dh);
	draw(dw, dh);
}

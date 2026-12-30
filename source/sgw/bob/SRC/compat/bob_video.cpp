// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#ifdef FF_LINUX

#pragma pack(push,8)
#include <SDL2/SDL.h>
#include "bob_period_sky.h"
#include "bob_period_haze.h"
#if defined(__APPLE__)
#include <OpenGL/gl.h>
#include <OpenGL/glext.h>
typedef void   (*PFNGLGENFRAMEBUFFERSPROC)(GLsizei n, GLuint* framebuffers);
typedef void   (*PFNGLBINDFRAMEBUFFERPROC)(GLenum target, GLuint framebuffer);
typedef void   (*PFNGLFRAMEBUFFERTEXTURE2DPROC)(GLenum target, GLenum attachment, GLenum textarget, GLuint texture, GLint level);
typedef GLenum (*PFNGLCHECKFRAMEBUFFERSTATUSPROC)(GLenum target);
typedef void   (*PFNGLFOGCOORDPOINTERPROC)(GLenum type, GLsizei stride, const void* pointer);
#else
#include <GL/gl.h>
#include <GL/glext.h>
#endif
#include <fcntl.h>
#include <unistd.h>
int g_bob_dump_after_key = 0;
#pragma pack(pop)

static PFNGLGENFRAMEBUFFERSPROC      p_glGenFramebuffers;
static PFNGLBINDFRAMEBUFFERPROC      p_glBindFramebuffer;
static PFNGLFRAMEBUFFERTEXTURE2DPROC p_glFramebufferTexture2D;
static PFNGLCHECKFRAMEBUFFERSTATUSPROC p_glCheckFramebufferStatus;
static int g_fboLoaded = 0;
static int load_fbo_funcs(void) {
	if (g_fboLoaded) return g_fboLoaded > 0;
	p_glGenFramebuffers      = (PFNGLGENFRAMEBUFFERSPROC)      SDL_GL_GetProcAddress("glGenFramebuffers");
	p_glBindFramebuffer      = (PFNGLBINDFRAMEBUFFERPROC)      SDL_GL_GetProcAddress("glBindFramebuffer");
	p_glFramebufferTexture2D = (PFNGLFRAMEBUFFERTEXTURE2DPROC) SDL_GL_GetProcAddress("glFramebufferTexture2D");
	p_glCheckFramebufferStatus = (PFNGLCHECKFRAMEBUFFERSTATUSPROC) SDL_GL_GetProcAddress("glCheckFramebufferStatus");
	g_fboLoaded = (p_glGenFramebuffers && p_glBindFramebuffer && p_glFramebufferTexture2D) ? 1 : -1;
	if (getenv("BOB_TRACE_RTT")) fprintf(stderr, "[rtt] FBO funcs %s\n", g_fboLoaded>0 ? "loaded" : "UNAVAILABLE");
	return g_fboLoaded > 0;
}

#include <cstdio>
#include <cctype>
#include <cstdlib>
#include <cstring>
#include <execinfo.h>
#include <set>
#include <string>

#include "compat_types.h"
#include "ddraw.h"
#include "d3d.h"
#include "dinput.h"
extern "C" int bob_change_display_mode(int w, int h, int test);

extern const GUID IID_IDirect3D7;
extern const GUID IID_IDirect3DTnLHalDevice;
extern const GUID IID_IDirect3DHALDevice;

static SDL_Window*  g_win = NULL;
static SDL_GLContext g_ctx = NULL;
extern "C" int bob_video_other_display(int* x, int* y)
{
	if (!g_win) return 0;
	int n = SDL_GetNumVideoDisplays(), mine = SDL_GetWindowDisplayIndex(g_win);
	if (n < 2 || mine < 0) return 0;
	for (int i = 0; i < n; i++) {
		SDL_Rect r;
		if (i != mine && SDL_GetDisplayBounds(i, &r) == 0) { *x = r.x; *y = r.y; return 1; }
	}
	return 0;
}

static int livelab_layout(SDL_Rect* d, int maxd, int* mine, SDL_Rect* game)
{
	*mine = -1; game->x = game->y = game->w = game->h = 0;
	if (const char* f = getenv("BOB_LIVELAB_FAKE_DISPLAYS")) {
		int n = 0;
		for (const char* p = f; *p && n < maxd; ) {
			SDL_Rect r; if (sscanf(p, "%d,%d,%d,%d", &r.x, &r.y, &r.w, &r.h) == 4 && r.w > 0 && r.h > 0) d[n++] = r;
			const char* s = strchr(p, ';'); if (!s) break; p = s + 1;
		}
		if (const char* g = getenv("BOB_LIVELAB_FAKE_GAME")) sscanf(g, "%d,%d,%d,%d,%d", mine, &game->x, &game->y, &game->w, &game->h);
		return n;
	}
	int n = SDL_GetNumVideoDisplays(); if (n < 0) n = 0; if (n > maxd) n = maxd;
	for (int i = 0; i < n; i++) if (SDL_GetDisplayUsableBounds(i, &d[i]) != 0 && SDL_GetDisplayBounds(i, &d[i]) != 0) { d[i].x = d[i].y = 0; d[i].w = 1280; d[i].h = 720; }
	if (g_win) {
		*mine = SDL_GetWindowDisplayIndex(g_win);
		SDL_GetWindowPosition(g_win, &game->x, &game->y); SDL_GetWindowSize(g_win, &game->w, &game->h);
	}
	return n;
}
extern "C" int bob_video_display_count(void) { SDL_Rect d[8], g; int m; return livelab_layout(d, 8, &m, &g); }

extern "C" int bob_video_livelab_place(int* x, int* y, int* w, int* h, char* how, int howlen)
{
	SDL_Rect d[8], g; int mine = -1;
	const int n = livelab_layout(d, 8, &mine, &g);
	if (n <= 0) { snprintf(how, howlen, "no display information"); return 0; }
	const char* pe = getenv("BOB_PANEL_WINDOW");
	const int panel = (pe && *pe) ? atoi(pe) : -1;
	const int home = (mine >= 0 && mine < n) ? mine : 0;
	if (mine < 0 || g.w <= 0 || g.h <= 0) g = d[home];
	const char* av = getenv("BOB_LIVELAB_AVOID");
	auto avoided = [&](int i) { if (!av) return false; for (const char* p = av; *p; ) { char* e2; long v = strtol(p, &e2, 10); if (e2 == p) { p++; continue; } if (v == i) return true; p = e2; } return false; };
	for (int i = 0; i < n; i++) {
		if (i == home || i == panel || avoided(i)) continue;
		*x = d[i].x; *y = d[i].y; *w = d[i].w; *h = d[i].h;
		snprintf(how, howlen, "display %d of %d (game on %d%s%s): full size %dx%d at (%d,%d)", i, n, home, panel >= 0 ? ", panel window set" : "", av ? ", other seats avoided" : "", *w, *h, *x, *y);
		return 1;
	}
	const SDL_Rect D = d[home];
	const int left = g.x - D.x, right = (D.x + D.w) - (g.x + g.w);
	if (left >= 400 || right >= 400) {
		const bool r = right >= left;
		*w = (r ? right : left) - 32; *h = D.h - 32;
		*x = r ? g.x + g.w + 16 : D.x + 16; *y = D.y + 16;
		snprintf(how, howlen, "beside the game window on display %d (%s strip): %dx%d at (%d,%d)", home, r ? "right" : "left", *w, *h, *x, *y);
		return 2;
	}
	*w = g.w / 3; *h = *w * 640 / 1000;
	if (*h > g.h / 3) { *h = g.h / 3; *w = *h * 1000 / 640; }
	*x = g.x + g.w - *w - 16; *y = g.y + 16;
	snprintf(how, howlen, "over the game window's top-right corner on display %d of %d: %dx%d at (%d,%d), on top", home, n, *w, *h, *x, *y);
	return 3;
}

static volatile unsigned long g_glOwner = 0;

static int g_devRendered = 0;
static void gl_bind_thread(void)
{
	if (!g_win || !g_ctx) return;
	unsigned long me = (unsigned long)SDL_ThreadID();
	if (me == g_glOwner) return;
	for (int spins=0; g_glOwner != 0 && spins < 3000; spins++) SDL_Delay(1);
	int rc = SDL_GL_MakeCurrent(g_win, g_ctx);
	if (rc != 0 && getenv("BOB_TRACE_GLBIND")) {
		static int n = 0;
		if (n++ < 8) fprintf(stderr, "[glbind] MakeCurrent FAILED on thread %p (owner %p): %s\n", (void*)me, (void*)g_glOwner, SDL_GetError());
	}
	g_glOwner = me;
}
extern "C" void bob_gl_release_this_thread(void)
{
	if (g_win && g_glOwner == (unsigned long)SDL_ThreadID()) { SDL_GL_MakeCurrent(g_win, NULL); g_glOwner = 0; }
}
static int g_scrW = 1024, g_scrH = 768;
static int g_bootW = 0, g_bootH = 0;
static int g_origScrW = 0, g_origScrH = 0;
static int g_traceVid = 0;

#define VLOG(...) do{ if(g_traceVid) fprintf(stderr,"[vid] " __VA_ARGS__); }while(0)

static int bob_write_ppm(const char* path, const unsigned char* px, int w, int h)
{
    int fd = ::open(path, O_WRONLY | O_CREAT | O_TRUNC, 0644);
    if (fd < 0) return 0;
    char hd[64];
    int n = snprintf(hd, sizeof(hd), "P6\n%d %d\n255\n", w, h);
    if (write(fd, hd, n) < 0) { close(fd); return 0; }
    for (int y = h - 1; y >= 0; y--)
        if (write(fd, px + (size_t)y * w * 3, (size_t)w * 3) < 0) { close(fd); return 0; }
    close(fd);
    return 1;
}
long g_bobZeroSceneFrames = 0;
long g_bobSceneHist[10] = {0,0,0,0,0,0,0,0,0,0};
extern "C" void bob_save_preferences(void);
extern "C" int bob_live_active(void); extern "C" void bob_live_cmd(const char*);
static int g_paneKeys[32]; static int g_paneKeyR = 0, g_paneKeyW = 0;
static void pane_key_push(int sym, int mod)
{
	const int sh = (mod & KMOD_SHIFT) != 0, ct = (mod & KMOD_CTRL) != 0;
	int c = 0;
	switch (sym) {
		case SDLK_n: c = (sh && !ct) ? 'N' : 'n'; break;
		case SDLK_x: c = 'x'; break;          case SDLK_s: c = 's'; break;
		case SDLK_w: c = sh ? 'W' : 'w'; break;
		case SDLK_UP: c = 1001; break;        case SDLK_DOWN: c = 1002; break;
		case SDLK_PAGEUP: c = 1003; break;    case SDLK_PAGEDOWN: c = 1004; break;
		case SDLK_HOME: c = 1005; break;      case SDLK_END: c = 1006; break;
		case SDLK_TAB: c = sh ? 1008 : 1007; break;
		case SDLK_RETURN: case SDLK_KP_ENTER: c = 1009; break;
		default: return;
	}
	if (((g_paneKeyW + 1) & 31) == g_paneKeyR) return;
	g_paneKeys[g_paneKeyW] = c; g_paneKeyW = (g_paneKeyW + 1) & 31;
}
extern "C" int bob_pane_key_pop(void) { if (g_paneKeyR == g_paneKeyW) return 0; int c = g_paneKeys[g_paneKeyR]; g_paneKeyR = (g_paneKeyR + 1) & 31; return c; }
extern "C" void bob_pane_key_clear(void) { g_paneKeyR = g_paneKeyW = 0; }
static void bob_frame_tick(int site);
extern "C" void bob_gpuwarn_frame(SDL_Window* win, int site, int loading);
extern "C" int bob_gpuwarn_key(int down, int repeat, int sym, int mod);
extern "C" void bob_gpuwarn_gl_init(void);
static int g_presentTraceLeft = 0;
static int g_presentGuardLeft = 0;
static Uint32 g_presentGuardUntil = 0;
extern long g_bobLandSincePresent;
extern long g_bobDrawsSincePresent; static long g_bobLastFrameDraws = 0;
static void bob_flash_probe(void);
extern unsigned g_bob_frames;
extern void* g_bobGdiPresentCaller;
static int g_tablefog_suppress = 0;
extern "C" int bob_scenery_ab_suppress(void)
{ static int ab = -1; if (ab < 0) ab = getenv("BOB_SCENERY_AB") ? 1 : 0; return ab && g_tablefog_suppress; }
static void bob_shot3d_maybe(void)
{
    static long want = -2, every = 0, n = 0;
    if (want == -2) {
        const char* e = getenv("BOB_SHOT3D");
        want = e ? atol(e) : -1;
        const char* v = getenv("BOB_SHOT3D_EVERY");
        every = v ? atol(v) : 0;
    }
    if (want < 0 && every <= 0) return;
    long f = ++n;
    static int ab = -1; if (ab < 0) ab = (getenv("BOB_TABLEFOG_AB") || getenv("BOB_STATEBLOCKS_AB") || getenv("BOB_LOOK_AB") || getenv("BOB_SCENERY_AB")) ? 1 : 0;
    int nofogShot = ab && g_tablefog_suppress;
    g_tablefog_suppress = 0;
    if (!nofogShot && !(f == want || (every > 0 && (f % every) == 0))) return;
    if (ab && !nofogShot) g_tablefog_suppress = 1;
    int w = 0, h = 0;
    SDL_GL_GetDrawableSize(g_win, &w, &h);
    if (w <= 0 || h <= 0) return;
    unsigned char* px = (unsigned char*)malloc((size_t)w * h * 3);
    if (!px) return;
    glPixelStorei(GL_PACK_ALIGNMENT, 1);
    glReadPixels(0, 0, w, h, GL_RGB, GL_UNSIGNED_BYTE, px);
    const char* base = getenv("BOB_SHOT3D_PATH");
    char path[512];
    if (every > 0) snprintf(path, sizeof(path), "%s.%04ld%s.ppm", base ? base : "/tmp/bob3d", nofogShot ? f - 1 : f,
                            nofogShot ? ((getenv("BOB_LOOK_AB") || getenv("BOB_SCENERY_AB")) ? "_off" : "_nofog") : "");
    else           snprintf(path, sizeof(path), "%s", base ? base : "/tmp/bob3d.ppm");
    int ok = bob_write_ppm(path, px, w, h);
    fprintf(stderr, "[shot3d] frame %ld -> %s (%dx%d)%s\n", f, path, w, h,
            ok ? "" : "   <-- WRITE FAILED");
    fflush(stderr);
    free(px);
}

extern "C" int bob_in_the_3d(void);
extern "C" void bob_push_sdl_key(int sym, int down)
{
	SDL_Event ev; memset(&ev, 0, sizeof(ev));
	ev.type = down ? SDL_KEYDOWN : SDL_KEYUP; ev.key.state = down ? SDL_PRESSED : SDL_RELEASED;
	ev.key.keysym.sym = (SDL_Keycode)sym; ev.key.keysym.scancode = SDL_GetScancodeFromKey((SDL_Keycode)sym);
	const int rc = SDL_PushEvent(&ev);
	fprintf(stderr, "[cam] pushed SDL_%s sym=%d rc=%d\n", down ? "KEYDOWN" : "KEYUP", sym, rc); fflush(stderr);
}
extern "C" int bob_esc_exit_on(void);
extern "C" int bob_map_escape(void);
extern "C" void* bob_modal_active(void);
static int g_bobModalEsc = 0;
extern "C" int bob_modal_take_esc(void) { int r = g_bobModalEsc; g_bobModalEsc = 0; return r; }
static void bob_shot2d_maybe(void)
{
    static long every = -2, n = 0;
    if (every == -2) { const char* v = getenv("BOB_SHOT2D_EVERY"); every = v ? atol(v) : 0; }
    if (every <= 0 || !g_win) return;
    if (getenv("BOB_SHOT2D_AFTER3D")) { extern int g_bob_flight_active; if (!g_bob_flight_active) return; }
    long f = ++n;
    if ((f % every) != 0) return;
    int w = 0, h = 0;
    SDL_GL_GetDrawableSize(g_win, &w, &h);
    if (w <= 0 || h <= 0) return;
    unsigned char* px = (unsigned char*)malloc((size_t)w * h * 3);
    if (!px) return;
    glPixelStorei(GL_PACK_ALIGNMENT, 1);
    glReadPixels(0, 0, w, h, GL_RGB, GL_UNSIGNED_BYTE, px);
    long nz = 0;
    for (size_t i = 0; i < (size_t)w * h * 3; i += 3)
        if (px[i] | px[i+1] | px[i+2]) nz++;
    const char* base = getenv("BOB_SHOT2D_PATH");
    char path[512];
    snprintf(path, sizeof(path), "%s.%04ld.ppm", base ? base : "/tmp/bob2d", f);
    int ok = bob_write_ppm(path, px, w, h);
    fprintf(stderr, "[shot2d] frontend present %ld -> %s%s (%dx%d) nonblack=%ld/%ld%s\n",
            f, path, ok ? "" : " (WRITE FAILED)", w, h, nz, (long)w * h,
            nz == 0 ? "   <-- GL FRAMEBUFFER IS BLACK (paint/present fault, not capture)" : "");
    fflush(stderr);
    free(px);
}

static volatile int g_pendingW = 0, g_pendingH = 0;
static unsigned long g_mainThread = 0;
#ifndef _WIN32
#include <signal.h>
static struct sigaction g_sdlTermAction;
static volatile int g_bobTermGrace = 5;
static void bob_term_alarm(int)
{
	static const char m[] = "[sig] SIGTERM: the game did not end in time -> exit 143\n";
	ssize_t r = write(2, m, sizeof m - 1); (void)r;
	_exit(143);
}
static void bob_term_handler(int sig)
{
	static const char m[] = "[sig] SIGTERM: ending (the window-close path; a timer ends the process if that does not run)\n";
	ssize_t r = write(2, m, sizeof m - 1); (void)r;
	signal(SIGALRM, bob_term_alarm);
	alarm((unsigned)g_bobTermGrace);
	if (g_sdlTermAction.sa_flags & SA_SIGINFO) { if (g_sdlTermAction.sa_sigaction) g_sdlTermAction.sa_sigaction(sig, NULL, NULL); }
	else if (g_sdlTermAction.sa_handler != SIG_DFL && g_sdlTermAction.sa_handler != SIG_IGN && g_sdlTermAction.sa_handler) g_sdlTermAction.sa_handler(sig);
	else _exit(128 + sig);
}
static void bob_term_install(void)
{
	const char* e = getenv("BOB_SIGTERM_WATCHDOG");
	if (e && *e == '0') return;
	const char* g = getenv("BOB_SIGTERM_GRACE_S");
	if (g && atoi(g) > 0) g_bobTermGrace = atoi(g);
	struct sigaction sa; memset(&sa, 0, sizeof sa);
	if (sigaction(SIGTERM, NULL, &g_sdlTermAction) != 0) return;
	if (g_sdlTermAction.sa_handler == bob_term_handler) return;
	sa.sa_handler = bob_term_handler; sigemptyset(&sa.sa_mask);
	sigaction(SIGTERM, &sa, NULL);
}
#endif
#if defined(__linux__) && !defined(_WIN32)
#include <dlfcn.h>
struct bob_xerr { int type; void* display; unsigned long resourceid; unsigned long serial; unsigned char error_code, request_code, minor_code; };
static int bob_x11_soft_error(void* dpy, bob_xerr* e)
{
	(void)dpy;
	static unsigned long n = 0;
	n++;
	if (n <= 20 || n % 1000 == 0)
		fprintf(stderr, "[x11] X error %u (request %u.%u, resource 0x%lx, serial %lu) refused -- the game goes on (%lu so far)\n",
		        (unsigned)e->error_code, (unsigned)e->request_code, (unsigned)e->minor_code, e->resourceid, e->serial, n);
	return 0;
}
static void bob_x11_soft_errors(void)
{
	const char* f = getenv("BOB_X11_FATAL_ERRORS");
	const int fatal = f && *f && *f != '0';
	void* x = dlopen("libX11.so.6", RTLD_NOW | RTLD_NOLOAD);
	if (!x) return;
	typedef void* (*seteh_t)(int (*)(void*, bob_xerr*));
	seteh_t seteh = (seteh_t)dlsym(x, "XSetErrorHandler");
	if (seteh && !fatal) { seteh(bob_x11_soft_error); fprintf(stderr, "[x11] protocol errors are logged, not fatal (BOB_X11_FATAL_ERRORS=1: Xlib's exit)\n"); }
	if (getenv("BOB_TEST_XERROR")) {
		typedef void* (*open_t)(const char*); typedef int (*unmap_t)(void*, unsigned long); typedef int (*sync_t)(void*, int); typedef int (*close_t)(void*);
		open_t xo = (open_t)dlsym(x, "XOpenDisplay"); unmap_t xu = (unmap_t)dlsym(x, "XUnmapWindow"); sync_t xs = (sync_t)dlsym(x, "XSync"); close_t xc = (close_t)dlsym(x, "XCloseDisplay");
		void* d = xo ? xo(NULL) : NULL;
		if (d && xu && xs) { xu(d, 0x1); xs(d, 0); fprintf(stderr, "[x11] test: the refused request did not end the game\n"); }
		if (d && xc) xc(d);
	}
	dlclose(x);
}
#else
static void bob_x11_soft_errors(void) {}
#endif
static void ensure_window(int w, int h);
static void bob_ui_extent_invalidate(void);
static int bob_fit_rect(int* ox, int* oy, int* fw, int* fh, int* dw, int* dh)
{
	*dw = g_scrW; *dh = g_scrH;
	if (g_win) SDL_GL_GetDrawableSize(g_win, dw, dh);
	*ox = 0; *oy = 0; *fw = g_scrW; *fh = g_scrH;
	if (*dw <= 0 || *dh <= 0 || g_scrW <= 0 || g_scrH <= 0) return 0;
	if ((*dw == g_scrW && *dh == g_scrH) || getenv("BOB_NO_FIT")) return 0;
	double sx = (double)*dw / g_scrW, sy = (double)*dh / g_scrH, sc = sx < sy ? sx : sy;
	*fw = (int)(g_scrW * sc + 0.5); *fh = (int)(g_scrH * sc + 0.5);
	*ox = (*dw - *fw) / 2; *oy = (*dh - *fh) / 2;
	static int said = 0;
	if (!said) { said = 1;
		fprintf(stderr, "[vid] MAPCLIP-1: mode %dx%d presented fitted into drawable %dx%d as %dx%d at (%d,%d)\n",
		        g_scrW, g_scrH, *dw, *dh, *fw, *fh, *ox, *oy); fflush(stderr); }
	return 1;
}
static void bob_window_to_canvas(int wx, int wy, int lw, int lh, int* cx, int* cy)
{
	int ox, oy, fw, fh, dw, dh; bob_fit_rect(&ox, &oy, &fw, &fh, &dw, &dh);
	double dx = lw ? (double)wx * dw / lw : wx, dy = lh ? (double)wy * dh / lh : wy;
	*cx = (int)((dx - ox) * g_scrW / (fw ? fw : 1));
	*cy = (int)((dy - oy) * g_scrH / (fh ? fh : 1));
}
static void bob_canvas_to_window(int cx, int cy, int lw, int lh, int* wx, int* wy)
{
	int ox, oy, fw, fh, dw, dh; bob_fit_rect(&ox, &oy, &fw, &fh, &dw, &dh);
	double dx = ox + (double)cx * fw / (g_scrW ? g_scrW : 1), dy = oy + (double)cy * fh / (g_scrH ? g_scrH : 1);
	*wx = (int)(dw ? dx * lw / dw : dx); *wy = (int)(dh ? dy * lh / dh : dy);
}
extern "C" void bob_apply_pending_resize(void)
{
	int pw = g_pendingW, ph = g_pendingH;
	if (!pw || !ph) return;
	g_pendingW = g_pendingH = 0;
	ensure_window(pw, ph);
}
static int g_forceW = -1, g_forceH = -1;
static void parse_force_res(void)
{
	if (g_forceW >= 0) return;
	g_forceW = g_forceH = 0;
	const char* fr = getenv("BOB_FORCE_RES");
	if (!fr || !*fr) return;
	int w = 0, h = 0;
	if (sscanf(fr, "%dx%d", &w, &h) != 2 || w <= 0 || h <= 0) {
		fprintf(stderr, "[vid] BOB_FORCE_RES=\"%s\" not understood (want WxH) -- ignored\n", fr);
		return;
	}
	g_forceW = w; g_forceH = h;
	fprintf(stderr, "[vid] BOB_FORCE_RES: front-end layout pinned to %dx%d\n", w, h);
	fflush(stderr);
}
static int bob_winpos(int* x, int* y)
{
	const char* p = getenv("BOB_WINPOS");
	if (p && sscanf(p, "%d,%d", x, y) == 2) return 1;
	const char* d = getenv("BOB_WINDOW_DISPLAY");
	if (!d || !*d || !SDL_WasInit(SDL_INIT_VIDEO)) return 0;
	const int n = atoi(d);
	SDL_Rect b;
	if (n < 0 || n >= SDL_GetNumVideoDisplays() || SDL_GetDisplayUsableBounds(n, &b) != 0) return 0;
	*x = b.x + (b.w > g_scrW ? (b.w - g_scrW) / 2 : 0);
	*y = b.y + (b.h > g_scrH ? (b.h - g_scrH) / 2 : 0);
	return 1;
}

static int g_seatWin = -1, g_seatX = 0, g_seatY = 0, g_seatW = 0, g_seatH = 0;
static int bob_seat_rect(int* x, int* y, int* w, int* h)
{
	if (g_seatWin < 0) {
		g_seatWin = 0;
		const char* r = getenv("BOB_WINRECT");
		int a = 0, b = 0, c = 0, d = 0;
		if (r && *r) {
			if (sscanf(r, "%d,%d,%d,%d", &a, &b, &c, &d) == 4 && c >= 320 && d >= 240) { g_seatWin = 1; g_seatX = a; g_seatY = b; g_seatW = c; g_seatH = d; }
			else fprintf(stderr, "[vid] BOB_WINRECT=\"%s\" not understood (want x,y,w,h, at least 320x240) -- ignored\n", r);
		}
		const char* t = getenv("SGW_WINDOW_TILE");
		int n = 0, slot = 0, on = 0;
		if (!g_seatWin && t && sscanf(t, "%d,%d,%d", &n, &slot, &on) == 3 && n >= 2 && on >= 1 && slot >= 0 && slot < on && SDL_WasInit(SDL_INIT_VIDEO)) {
			const char* ds = getenv("BOB_WINDOW_DISPLAY");
			int disp = ds && *ds ? atoi(ds) : 0;
			if (disp < 0 || disp >= SDL_GetNumVideoDisplays()) disp = 0;
			SDL_Rect m;
			if (SDL_GetDisplayUsableBounds(disp, &m) == 0 && m.w > 0 && m.h > 0) {
				const double fw = on <= 2 ? 0.55 : 0.50, fh = on <= 2 ? 0.80 : 0.46;
				int ww = (int)(m.w * fw + 0.5), hh = (int)(m.h * fh + 0.5);
				if (ww < 320) ww = 320;
				if (hh < 240) hh = 240;
				const int fx = m.w > ww ? m.w - ww : 0, fy = m.h > hh ? m.h - hh : 0;
				int px = fx / 2, py = fy / 2;
				if (on == 2) px = slot % 2 == 0 ? 0 : fx;
				else if (on > 2) { px = slot % 2 == 0 ? 0 : fx; py = slot < 2 ? 0 : fy; }
				g_seatWin = 1; g_seatX = m.x + px; g_seatY = m.y + py; g_seatW = ww; g_seatH = hh;
			}
		}
		if (g_seatWin)
			fprintf(stderr, "[vid] BOB-SEATWIN-1: the seat's window %dx%d at (%d,%d), framed and resizable, \"%s\"%s\n", g_seatW, g_seatH, g_seatX, g_seatY,
			        getenv("BOB_WINTITLE") ? getenv("BOB_WINTITLE") : "", r && *r ? "" : " (from SGW_WINDOW_TILE)");
		else if (t && *t && !SDL_WasInit(SDL_INIT_VIDEO)) g_seatWin = -1;
	}
	if (g_seatWin > 0) { if (x) *x = g_seatX; if (y) *y = g_seatY; if (w) *w = g_seatW; if (h) *h = g_seatH; }
	return g_seatWin > 0;
}
static const char* bob_window_title(void)
{
	const char* t = getenv("BOB_WINTITLE");
	return t && *t ? t : "Combat Flight Sim 1940";
}

static int g_bob_map_scale_pref = 0;
static int g_pageHidden = 0;
extern "C" int bob_plain_only(void);
static int g_uiScaledCanvas = 0, g_uiScaledW = 0, g_uiScaledH = 0, g_inChangeDisplay = 0;
extern "C" void bob_set_map_scale_pref(int v) { g_bob_map_scale_pref = v < 0 ? 0 : v > 2 ? 2 : v; }
extern "C" int bob_get_map_scale_pref(void) { return g_bob_map_scale_pref; }
static void ensure_window(int w, int h)
{
	parse_force_res();
	if (w > 0 && w == g_uiScaledW && h == g_uiScaledH) g_uiScaledCanvas = 1; else if (!g_inChangeDisplay) g_uiScaledCanvas = 0;
	if (w > 0 && h > 0) { g_scrW = w; g_scrH = h; }
	if (g_forceW > 0) { g_scrW = g_forceW; g_scrH = g_forceH; }
	if (g_win) {
		if (g_mainThread && (unsigned long)SDL_ThreadID() != g_mainThread
		    && !getenv("BOB_WINDOW_ANYTHREAD")) {
			g_pendingW = g_scrW; g_pendingH = g_scrH;
			if (getenv("BOB_TRACE_VID"))
				fprintf(stderr, "[vid] resize %dx%d requested off-thread -> deferred to main\n",
				        g_scrW, g_scrH);
			return;
		}
		static int lastW = 0, lastH = 0;
		if (g_scrW == lastW && g_scrH == lastH) return;
		lastW = g_scrW; lastH = g_scrH;
		bob_ui_extent_invalidate();
		if (getenv("BOB_TRACE_PRESENT")) g_presentTraceLeft = 120;
		g_presentGuardLeft = 1; g_presentGuardUntil = 0;
		if (bob_seat_rect(0, 0, 0, 0)) {
			int ww = 0, wh = 0, wx = 0, wy = 0; SDL_GetWindowSize(g_win, &ww, &wh); SDL_GetWindowPosition(g_win, &wx, &wy);
			fprintf(stderr, "[vid] mode %dx%d -> the seat's window stays %dx%d at (%d,%d), the picture fitted into it\n", g_scrW, g_scrH, ww, wh, wx, wy);
			fflush(stderr);
			return;
		}
		SDL_SetWindowSize(g_win, g_scrW, g_scrH);
		SDL_DisplayMode dm;
		int fillsDesktop = (SDL_GetDesktopDisplayMode(0, &dm) == 0 && ((g_scrW >= dm.w && g_scrH >= dm.h) || g_uiScaledCanvas));
		{ int px, py; if (bob_winpos(&px, &py)) { SDL_SetWindowFullscreen(g_win, 0); SDL_SetWindowPosition(g_win, px, py); } }
		if (fillsDesktop && !getenv("BOB_NO_FULLSCREEN")) {
			SDL_SetWindowFullscreen(g_win, SDL_WINDOW_FULLSCREEN_DESKTOP);
		} else if (fillsDesktop) {
			SDL_SetWindowFullscreen(g_win, 0);
			SDL_SetWindowBordered(g_win, SDL_FALSE);
			SDL_SetWindowPosition(g_win, 0, 0);
		} else {
			SDL_SetWindowFullscreen(g_win, 0);
			SDL_SetWindowBordered(g_win, SDL_TRUE);
			{ int px, py; if (!bob_winpos(&px, &py)) SDL_SetWindowPosition(g_win, SDL_WINDOWPOS_CENTERED, SDL_WINDOWPOS_CENTERED); }
		}
		{
			const char* ws = getenv("BOB_TEST_WINSIZE"); int tw, th;
			if (ws && sscanf(ws, "%d,%d", &tw, &th) == 2 && tw > 0 && th > 0) {
				SDL_SetWindowFullscreen(g_win, 0); SDL_SetWindowBordered(g_win, SDL_TRUE); SDL_SetWindowSize(g_win, tw, th); } }
		{
			int ww = 0, wh = 0, wx = 0, wy = 0; SDL_GetWindowSize(g_win, &ww, &wh); SDL_GetWindowPosition(g_win, &wx, &wy);
			fprintf(stderr, "[vid] mode %dx%d (desktop %dx%d) -> window %dx%d at (%d,%d) fullscreen=%d\n",
			        g_scrW, g_scrH, dm.w, dm.h, ww, wh, wx, wy,
			        (SDL_GetWindowFlags(g_win) & SDL_WINDOW_FULLSCREEN_DESKTOP) == SDL_WINDOW_FULLSCREEN_DESKTOP ? 1 : 0);
			fflush(stderr);
		}
		return;
	}
	g_traceVid = getenv("BOB_TRACE_VID") ? 1 : 0;
#if defined(__APPLE__)
	SDL_SetHint(SDL_HINT_MAC_OPENGL_ASYNC_DISPATCH, "1");	/* the drawing thread must not wait for the main thread */
#endif
	if (SDL_Init(SDL_INIT_VIDEO) != 0) {
		fprintf(stderr, "[vid] SDL_Init failed: %s\n", SDL_GetError());
		return;
	}
#ifndef _WIN32
	bob_term_install();
#endif
	SDL_GL_SetAttribute(SDL_GL_DOUBLEBUFFER, 1);
	SDL_GL_SetAttribute(SDL_GL_DEPTH_SIZE, 24);
	SDL_GL_SetAttribute(SDL_GL_RED_SIZE, 8);
	SDL_GL_SetAttribute(SDL_GL_GREEN_SIZE, 8);
	SDL_GL_SetAttribute(SDL_GL_BLUE_SIZE, 8);
	int cx = SDL_WINDOWPOS_CENTERED, cy = SDL_WINDOWPOS_CENTERED; bob_winpos(&cx, &cy);
	const int msaa = getenv("BOB_NO_MSAA") ? 0 : 4;
	SDL_GL_SetAttribute(SDL_GL_MULTISAMPLEBUFFERS, msaa ? 1 : 0);
	SDL_GL_SetAttribute(SDL_GL_MULTISAMPLESAMPLES, msaa);
	int cw = g_scrW, ch = g_scrH;
	Uint32 wfl = SDL_WINDOW_OPENGL | SDL_WINDOW_SHOWN;
	if (bob_seat_rect(&cx, &cy, &cw, &ch)) wfl |= SDL_WINDOW_RESIZABLE;
	{ if (bob_plain_only()) { wfl = (wfl & ~SDL_WINDOW_SHOWN) | SDL_WINDOW_HIDDEN; g_pageHidden = 1; } }
	g_win = SDL_CreateWindow(bob_window_title(), cx, cy, cw, ch, wfl);
	if (!g_win && msaa) {
		SDL_GL_SetAttribute(SDL_GL_MULTISAMPLEBUFFERS, 0); SDL_GL_SetAttribute(SDL_GL_MULTISAMPLESAMPLES, 0);
		g_win = SDL_CreateWindow(bob_window_title(), cx, cy, cw, ch, wfl);
	}
	if (g_win && bob_seat_rect(0, 0, 0, 0)) {
		SDL_SetWindowMinimumSize(g_win, 320, 240);
		int ww = 0, wh = 0, wx = 0, wy = 0; SDL_GetWindowSize(g_win, &ww, &wh); SDL_GetWindowPosition(g_win, &wx, &wy);
		fprintf(stderr, "[vid] BOB-SEATWIN-1: window %dx%d at (%d,%d), mode %dx%d fitted into it\n", ww, wh, wx, wy, g_scrW, g_scrH);
	}
	if (!g_win) {
		static int said = 0;
		if (!said) { said = 1;
			fprintf(stderr, "[vid] SDL_CreateWindow failed: %s\n", SDL_GetError());
			fprintf(stderr, "[vid]   (further window-creation failures are silent; "
			                "the GDI framebuffer still works headlessly)\n"); }
		return;
	}
	g_mainThread = (unsigned long)SDL_ThreadID();
	bob_x11_soft_errors();
	g_bootW = g_scrW; g_bootH = g_scrH;
	g_ctx = SDL_GL_CreateContext(g_win);
	if (!g_ctx) { fprintf(stderr, "[vid] SDL_GL_CreateContext failed: %s\n", SDL_GetError()); return; }
	{ int mb = 0, ms = 0; SDL_GL_GetAttribute(SDL_GL_MULTISAMPLEBUFFERS, &mb); SDL_GL_GetAttribute(SDL_GL_MULTISAMPLESAMPLES, &ms);
	  if (mb) glEnable(GL_MULTISAMPLE);
	  fprintf(stderr, "[vid] MSAA %dx (%s)\n", mb ? ms : 0, getenv("BOB_NO_MSAA") ? "BOB_NO_MSAA" : mb ? "on" : "refused"); }
	if (!getenv("BOB_NO_VSYNC")) {
		int want = 1, forced = 0;
		const char* v = getenv("BOB_VSYNC");
		if (v && *v) { want = atoi(v); forced = 1; }
		int si = SDL_GL_SetSwapInterval(want);
		int adaptive = 0;
		if (si != 0 && !forced) { si = SDL_GL_SetSwapInterval(-1); adaptive = (si == 0); }
		int got = SDL_GL_GetSwapInterval();
		fprintf(stderr, "[vid] swap interval -> %d (%s)%s%s\n", got,
		        got == 1       ? "vsync" :
		        got == -1      ? "ADAPTIVE vsync" : "NO SYNC -- tearing likely",
		        si != 0 ? "   [request refused; this is the pre-existing interval]" : "",
		        forced ? "   [forced by BOB_VSYNC]" : "");
		if (got != 1) {
			fprintf(stderr, "[vid]   WARNING: this is not full vsync. Adaptive (-1) stops "
			                "synchronising whenever the frame rate drops below the refresh, so "
			                "the picture TEARS under load (a busy dogfight) while looking clean "
			                "in level flight. Try BOB_VSYNC=1 to force it.\n");
		}
		if (adaptive) fprintf(stderr, "[vid]   (the driver refused interval 1; fell back to adaptive)\n");
		fflush(stderr);
	}
	SDL_GL_MakeCurrent(g_win, g_ctx);
	g_glOwner = (unsigned long)SDL_ThreadID();
	SDL_StartTextInput();
	fprintf(stderr, "[vid] SDL2 window %dx%d + GL context: %s | %s\n",
		g_scrW, g_scrH, (const char*)glGetString(GL_RENDERER), (const char*)glGetString(GL_VERSION));
	bob_gpuwarn_gl_init();
	glViewport(0, 0, g_scrW, g_scrH);
	glClearColor(0.05f, 0.05f, 0.10f, 1.0f);
	glClear(GL_COLOR_BUFFER_BIT | GL_DEPTH_BUFFER_BIT);
	bob_shot3d_maybe(); bob_frame_tick(0); SDL_GL_SwapWindow(g_win);
	{ const char* fm = getenv("BOB_FORCE_MODE");
	  if (fm) { int fw=0, fh=0;
	    if (sscanf(fm, "%dx%d", &fw, &fh)==2 && fw>0 && fh>0) {
	      fprintf(stderr, "[vid] BOB_FORCE_MODE -> %dx%d\n", fw, fh); fflush(stderr);
	      bob_change_display_mode(fw, fh, 0); } } }
}

extern "C" void bob_gdi_ensure_window(void) { ensure_window(g_scrW, g_scrH); }
extern "C" void bob_gdi_set_mode(int w, int h) { ensure_window(w, h); }
extern "C" void bob_gdi_screen_size(int* w, int* h) { if (w) *w = g_scrW; if (h) *h = g_scrH; }

extern "C" int bob_change_display_mode(int w, int h, int test)
{
	if (w <= 0 || h <= 0) {
		w = g_bootW ? g_bootW : 1024;
		h = g_bootH ? g_bootH : 768;
	}
	if (test) {
		if (!SDL_WasInit(SDL_INIT_VIDEO)) return 0;
		int disp = 0;
		if (g_win) { int d = SDL_GetWindowDisplayIndex(g_win); if (d >= 0) disp = d; }
		int n = SDL_GetNumDisplayModes(disp);
		for (int i = 0; i < n; i++) {
			SDL_DisplayMode m;
			if (SDL_GetDisplayMode(disp, i, &m) == 0 && m.w == w && m.h == h) return 1;
		}
		return 0;
	}
	{ static const char* pin = getenv("BOB_PIN_MODE");
	  if (pin) { int pw=0, ph=0;
	    if (sscanf(pin, "%dx%d", &pw, &ph)==2 && pw>0 && ph>0 && (pw!=w || ph!=h)) {
	      fprintf(stderr, "[vid] BOB_PIN_MODE: refusing %dx%d, staying %dx%d\n", w, h, pw, ph);
	      fflush(stderr);
	      if (g_scrW == pw && g_scrH == ph) return 1;
	      w = pw; h = ph; } } }
	{
		SDL_DisplayMode dm; int on = 0;
		if (g_bob_map_scale_pref && !getenv("BOB_NO_MAP_SCALE") && SDL_GetDesktopDisplayMode(0, &dm) == 0 && w == dm.w && h == dm.h && dm.h > 768)
			on = g_bob_map_scale_pref == 1 || (g_bob_map_scale_pref == 2 && dm.h > 1200);
		if (on) {
			int cw = (int)(((long)dm.w * 768 + dm.h / 2) / dm.h); if (cw < 1024) cw = 1024;
			fprintf(stderr, "[vid] BOB-MAPSCALE-1: the %dx%d 2-D mode is a %dx768 canvas shown over the desktop (x%.3f)\n", w, h, cw, dm.h / 768.0);
			w = cw; h = 768; g_uiScaledCanvas = 1; g_uiScaledW = w; g_uiScaledH = h;
		} else { g_uiScaledCanvas = 0; g_uiScaledW = g_uiScaledH = 0; }
	}
	if (w == g_scrW && h == g_scrH) return 1;
	fprintf(stderr, "[vid] ChangeDisplaySettings %dx%d -> %dx%d\n", g_scrW, g_scrH, w, h);
	g_inChangeDisplay = 1;
	ensure_window(w, h);
	g_inChangeDisplay = 0;
	return 1;
}

extern "C" void bob_gdi_restore_mode(void) {
    static const int off = getenv("BOB_NO_RESTORE_MODE") ? 1 : 0;
    if (off || g_origScrW <= 0) return;
    if (g_scrW == g_origScrW && g_scrH == g_origScrH) return;
    fprintf(stderr, "[vid] restore front-end mode: %dx%d -> %dx%d\n", g_scrW, g_scrH, g_origScrW, g_origScrH);
    ensure_window(g_origScrW, g_origScrH);
}

static int sdl_to_dik(int sc) {
	switch (sc) {
	case SDL_SCANCODE_ESCAPE: return 0x01;
	case SDL_SCANCODE_1: return 0x02; case SDL_SCANCODE_2: return 0x03;
	case SDL_SCANCODE_3: return 0x04; case SDL_SCANCODE_4: return 0x05;
	case SDL_SCANCODE_5: return 0x06; case SDL_SCANCODE_6: return 0x07;
	case SDL_SCANCODE_7: return 0x08; case SDL_SCANCODE_8: return 0x09;
	case SDL_SCANCODE_9: return 0x0A; case SDL_SCANCODE_0: return 0x0B;
	case SDL_SCANCODE_MINUS: return 0x0C; case SDL_SCANCODE_EQUALS: return 0x0D;
	case SDL_SCANCODE_BACKSPACE: return 0x0E; case SDL_SCANCODE_TAB: return 0x0F;
	case SDL_SCANCODE_Q: return 0x10; case SDL_SCANCODE_W: return 0x11;
	case SDL_SCANCODE_E: return 0x12; case SDL_SCANCODE_R: return 0x13;
	case SDL_SCANCODE_T: return 0x14; case SDL_SCANCODE_Y: return 0x15;
	case SDL_SCANCODE_U: return 0x16; case SDL_SCANCODE_I: return 0x17;
	case SDL_SCANCODE_O: return 0x18; case SDL_SCANCODE_P: return 0x19;
	case SDL_SCANCODE_LEFTBRACKET: return 0x1A; case SDL_SCANCODE_RIGHTBRACKET: return 0x1B;
	case SDL_SCANCODE_RETURN: return 0x1C; case SDL_SCANCODE_LCTRL: return 0x1D;
	case SDL_SCANCODE_A: return 0x1E; case SDL_SCANCODE_S: return 0x1F;
	case SDL_SCANCODE_D: return 0x20; case SDL_SCANCODE_F: return 0x21;
	case SDL_SCANCODE_G: return 0x22; case SDL_SCANCODE_H: return 0x23;
	case SDL_SCANCODE_J: return 0x24; case SDL_SCANCODE_K: return 0x25;
	case SDL_SCANCODE_L: return 0x26; case SDL_SCANCODE_SEMICOLON: return 0x27;
	case SDL_SCANCODE_APOSTROPHE: return 0x28; case SDL_SCANCODE_GRAVE: return 0x29;
	case SDL_SCANCODE_LSHIFT: return 0x2A; case SDL_SCANCODE_BACKSLASH: return 0x2B;
	case SDL_SCANCODE_Z: return 0x2C; case SDL_SCANCODE_X: return 0x2D;
	case SDL_SCANCODE_C: return 0x2E; case SDL_SCANCODE_V: return 0x2F;
	case SDL_SCANCODE_B: return 0x30; case SDL_SCANCODE_N: return 0x31;
	case SDL_SCANCODE_M: return 0x32; case SDL_SCANCODE_COMMA: return 0x33;
	case SDL_SCANCODE_PERIOD: return 0x34; case SDL_SCANCODE_SLASH: return 0x35;
	case SDL_SCANCODE_RSHIFT: return 0x36; case SDL_SCANCODE_KP_MULTIPLY: return 0x37;
	case SDL_SCANCODE_LALT: return 0x38; case SDL_SCANCODE_SPACE: return 0x39;
	case SDL_SCANCODE_CAPSLOCK: return 0x3A;
	case SDL_SCANCODE_F1: return 0x3B; case SDL_SCANCODE_F2: return 0x3C;
	case SDL_SCANCODE_F3: return 0x3D; case SDL_SCANCODE_F4: return 0x3E;
	case SDL_SCANCODE_F5: return 0x3F; case SDL_SCANCODE_F6: return 0x40;
	case SDL_SCANCODE_F7: return 0x41; case SDL_SCANCODE_F8: return 0x42;
	case SDL_SCANCODE_F9: return 0x43; case SDL_SCANCODE_F10: return 0x44;
	case SDL_SCANCODE_F11: return 0x57; case SDL_SCANCODE_F12: return 0x58;
	case SDL_SCANCODE_NUMLOCKCLEAR: return 0x45; case SDL_SCANCODE_SCROLLLOCK: return 0x46;
	case SDL_SCANCODE_KP_7: return 0x47; case SDL_SCANCODE_KP_8: return 0x48;
	case SDL_SCANCODE_KP_9: return 0x49; case SDL_SCANCODE_KP_MINUS: return 0x4A;
	case SDL_SCANCODE_KP_4: return 0x4B; case SDL_SCANCODE_KP_5: return 0x4C;
	case SDL_SCANCODE_KP_6: return 0x4D; case SDL_SCANCODE_KP_PLUS: return 0x4E;
	case SDL_SCANCODE_KP_1: return 0x4F; case SDL_SCANCODE_KP_2: return 0x50;
	case SDL_SCANCODE_KP_3: return 0x51; case SDL_SCANCODE_KP_0: return 0x52;
	case SDL_SCANCODE_KP_PERIOD: return 0x53;
	case SDL_SCANCODE_RCTRL: return 0x9D; case SDL_SCANCODE_RALT: return 0xB8;
	case SDL_SCANCODE_KP_ENTER: return 0x9C; case SDL_SCANCODE_KP_DIVIDE: return 0xB5;
	case SDL_SCANCODE_UP: return 0xC8; case SDL_SCANCODE_LEFT: return 0xCB;
	case SDL_SCANCODE_RIGHT: return 0xCD; case SDL_SCANCODE_DOWN: return 0xD0;
	case SDL_SCANCODE_HOME: return 0xC7; case SDL_SCANCODE_END: return 0xCF;
	case SDL_SCANCODE_PAGEUP: return 0xC9; case SDL_SCANCODE_PAGEDOWN: return 0xD1;
	case SDL_SCANCODE_INSERT: return 0xD2; case SDL_SCANCODE_DELETE: return 0xD3;
	default: return 0;
	}
}
struct KbEvent { unsigned ofs; unsigned data; };
#define BOB_KBQ 256
static KbEvent g_kbq[BOB_KBQ];
static int g_kbHead=0, g_kbTail=0;
static unsigned g_kbSeq=0;
static void* g_diKbNotify=0;
static int g_diKbAcquired=0;
static void bob_rtt_dump_path(char* out, size_t n, const void* s)
{
	const char* d = getenv("BOB_DUMP_RTT_DIR");
	unsigned long tag = (unsigned long)((size_t)s & 0xffffff);
	if (d && *d) { static int seq = 0; snprintf(out, n, "%s/rtt_%lx_%04d.ppm", d, tag, seq++); }
	else snprintf(out, n, "/tmp/rtt_%lx.ppm", tag);
}

static unsigned char g_kbSynth[256];

static void kb_push(unsigned dik, int down) {
	if (!dik) return;
	if (dik < 256) g_kbSynth[dik] = down ? 0x80 : 0x00;
	int nt=(g_kbTail+1)%BOB_KBQ;
	if (nt==g_kbHead) return;
	g_kbq[g_kbTail].ofs=dik; g_kbq[g_kbTail].data=down?0x80:0x00;
	g_kbTail=nt;
}
extern "C" void bob_kb_push(unsigned dik, int down) { kb_push(dik, down); }
extern "C" int bob_ctl_active(void);
extern "C" int bob_ctl_axes(void);
extern "C" int bob_ctl_axis_di(int slot);
extern "C" void bob_ctl_poll(void);
extern "C" void bob_ctl_keys_tick(void);

static int g_clickX = 0, g_clickY = 0, g_clickPending = 0;
static int g_mouseX = 0, g_mouseY = 0, g_mouseL = 0, g_wheelAccum = 0;
extern "C" { void (*bob_gl_overlay_cb)(int ox, int oy, int fw, int fh) = 0; }
static int g_mapPanX = 0, g_mapPanY = 0, g_mapZoomSteps = 0;
extern "C" int bob_gdi_get_mapnav(int* panx, int* pany, int* zoomsteps) {
	if (!g_mapPanX && !g_mapPanY && !g_mapZoomSteps) return 0;
	if (panx) *panx = g_mapPanX; if (pany) *pany = g_mapPanY; if (zoomsteps) *zoomsteps = g_mapZoomSteps;
	g_mapPanX = g_mapPanY = g_mapZoomSteps = 0; return 1;
}
extern "C" int bob_sdl_push_click(int fbx, int fby) {
	int lw = g_scrW, lh = g_scrH;
	if (g_win) SDL_GetWindowSize(g_win, &lw, &lh);
	SDL_Event ev; memset(&ev, 0, sizeof ev);
	ev.type = SDL_MOUSEBUTTONDOWN;
	ev.button.button = SDL_BUTTON_LEFT;
	ev.button.state  = SDL_PRESSED;
	ev.button.clicks = 1;
	{ int wx_, wy_; bob_canvas_to_window(fbx, fby, lw, lh, &wx_, &wy_); ev.button.x = wx_; ev.button.y = wy_; }
	int rc = SDL_PushEvent(&ev);
	fprintf(stderr, "[sdlclick] queued real SDL_MOUSEBUTTONDOWN fb=(%d,%d) logical=(%d,%d) rc=%d\n",
		fbx, fby, ev.button.x, ev.button.y, rc);
	return rc;
}

extern "C" int bob_gdi_get_click(int* x, int* y) {
	static long calls = -1; calls++;
	const char* cxy = getenv("BOB_CLICKXY");
	if (cxy && !g_clickPending) {
		const char* p = cxy;
		while (p && *p) {
			long T; int px, py;
			if (sscanf(p, "%ld,%d,%d", &T, &px, &py) == 3 && calls == T) {
				g_clickX = px; g_clickY = py; g_clickPending = 1;
				fprintf(stderr, "[click] BOB_CLICKXY injected (%d,%d) at tick %ld\n", px, py, T);
				break;
			}
			p = strchr(p, ';'); if (p) p++;
		}
	}
	if (!g_clickPending) return 0;
	if (x) *x = g_clickX; if (y) *y = g_clickY; g_clickPending = 0;
	if (getenv("BOB_TRACE_CLICKPATH"))
		fprintf(stderr, "[clickpath] 2. bob_gdi_get_click CONSUMED (%d,%d)\n", g_clickX, g_clickY);
	return 1;
}
extern "C" { int bob_pane_modal = 0; int bob_pane_esc = 0; }
static int g_paneSwallowed = 0;
extern "C" void bob_mouse_pos(int* x, int* y, int* lbtn) { if (x) *x = g_mouseX; if (y) *y = g_mouseY; if (lbtn) *lbtn = g_mouseL; }
extern "C" int bob_mouse_abs_canvas(int* cx, int* cy, int* cw, int* ch)
{
	static int off = -1; if (off < 0) off = getenv("BOB_NO_ABS_MENU_MOUSE") ? 1 : 0;
	if (off || !g_win) return 0;
	int wx = 0, wy = 0, lw = g_scrW, lh = g_scrH;
	SDL_GetWindowSize(g_win, &lw, &lh);
	const char* t = getenv("BOB_TEST_MOUSE");
	if (t && *t) { if (sscanf(t, "%d,%d", &wx, &wy) < 2) return 0; }
	else { if (SDL_GetMouseFocus() != g_win) return 0; SDL_GetMouseState(&wx, &wy); }
	int x, y; bob_window_to_canvas(wx, wy, lw, lh, &x, &y);
	if (x < 0) x = 0; if (y < 0) y = 0; if (x >= g_scrW) x = g_scrW - 1; if (y >= g_scrH) y = g_scrH - 1;
	*cx = x; *cy = y; *cw = g_scrW; *ch = g_scrH;
	return 1;
}
static Uint32 bob_test_mouse_buttons(void)
{
	if (const char* tb = getenv("BOB_TEST_BUTTONS")) {
		static Uint32 b0 = 0; if (!bob_in_the_3d()) return 0; if (!b0) b0 = SDL_GetTicks();
		Uint32 el = SDL_GetTicks() - b0, m = 0;
		for (const char* q = tb; q && *q; ) { long a = 0, b = 0; char c = 0;
			if (sscanf(q, "%ld-%ld:%c", &a, &b, &c) == 3 && el >= (Uint32)a && el < (Uint32)b)
				m |= c == 'R' ? SDL_BUTTON(SDL_BUTTON_RIGHT) : c == 'M' ? SDL_BUTTON(SDL_BUTTON_MIDDLE) : SDL_BUTTON(SDL_BUTTON_LEFT);
			q = strchr(q, ','); if (q) q++; }
		return m;
	}
	const char* t = getenv("BOB_TEST_MOUSE"); int x, y, d = -1;
	if (!t || sscanf(t, "%d,%d,%d", &x, &y, &d) < 3 || d < 0) return 0;
	static Uint32 t0 = 0; if (!bob_in_the_3d()) return 0; if (!t0) t0 = SDL_GetTicks();
	Uint32 el = SDL_GetTicks() - t0;
	return (el >= (Uint32)d && el < (Uint32)d + 400) ? SDL_BUTTON(SDL_BUTTON_LEFT) : 0;
}
extern "C" int bob_test_click(void)
{
	if (getenv("BOB_TEST_NOOVLCLICK")) return 0;
	static int prev = 0; int now = bob_test_mouse_buttons() ? 1 : 0; int edge = now && !prev; prev = now; return edge;
}
extern "C" int bob_mouse_wheel(void) { int w = g_wheelAccum; g_wheelAccum = 0; return w; }
int g_bob_flight_active = 0;
int g_bob_shoot_held = 0;
static long g_frameNo = 0;
static int bob_centre_ui(void);
static float g_uiScale = 1.0f;
static int   g_uiScaleOffX = 0, g_uiScaleOffY = 0;
static int g_uiOverflow = 0;
static int bob_autoscale_ui(void) {
    static int on = -1;
    if (on < 0) on = getenv("BOB_AUTOSCALE_UI") ? 1 : 0;
    return on;
}
static int bob_scale_ui(void) {
    static int on = -1;
    if (bob_pane_modal) return 0;
    if (on < 0) on = getenv("BOB_SCALE_UI") ? 1 : 0;
    return on || (bob_autoscale_ui() && g_uiOverflow);
}
extern int g_uiOffX, g_uiOffY;
extern "C" void bob_fake_shoot(int);
extern "C" int  bob_in_the_3d(void);

extern "C" int bob_fp_key(int ch, int isText);
extern "C" int bob_scr_strip_wake(const char* how);
extern "C" int bob_camp_key(const char* key, const char* how);
extern "C" void bob_comms_shutdown(void);
static int bob_panelwin_event(SDL_Event* e);
static void panelwin_idle_check(void);
static void pad_analyse_tick(void);

extern "C" int bob_video_page_hidden(int hide);
static Uint32 g_focusGuardUntil = 0;
extern "C" void bob_video_keep_focus_after_viewer(void)
{
	const char* e = getenv("BOB_LIVE_KEEP_FOCUS");
	if (e && *e == '0') return;
	g_focusGuardUntil = SDL_GetTicks() + 8000;
}
static void focus_guard_tick(void)
{
	if (!g_focusGuardUntil || !g_win) return;
	const Uint32 now = SDL_GetTicks();
	if ((Sint32)(now - g_focusGuardUntil) > 0) { g_focusGuardUntil = 0; return; }
	static Uint32 last = 0;
	if (now - last < 250) return;
	last = now;
	const Uint32 fl = SDL_GetWindowFlags(g_win);
	if ((fl & SDL_WINDOW_INPUT_FOCUS) || (fl & SDL_WINDOW_HIDDEN) || (fl & SDL_WINDOW_MINIMIZED)) return;
	SDL_SetHint(SDL_HINT_FORCE_RAISEWINDOW, "1");
	SDL_RaiseWindow(g_win);
	fprintf(stderr, "[livelab] the game window takes the keyboard back (the Replay Lab window had it)\n");
	fflush(stderr);
}
extern "C" void bob_ffb_frame(void);
static void pump_events(void)
{
	pad_analyse_tick();
	if (bob_ctl_active()) bob_ctl_keys_tick();
	bob_ffb_frame();
	if (!g_win) return;
#if defined(__APPLE__)
	/* Mac: only the main thread may read events or touch the window; the Run loop does it during a flight. */
	if (g_mainThread && (unsigned long)SDL_ThreadID() != g_mainThread) return;
#endif
	focus_guard_tick();
	if (g_pageHidden && g_glOwner && g_glOwner != g_mainThread) bob_video_page_hidden(0);
	{
		static int init = 0, n = 0, next = 0; static Uint32 t0 = 0;
		static struct { Uint32 ms; unsigned dik, mod; } ev[1024];
		if (!init) { init = 1;
			const char* e = getenv("BOB_DIK_MS");
			static char fb[65536];
			if (e && e[0] == '@') { FILE* f = fopen(e + 1, "r"); size_t r = f ? fread(fb, 1, sizeof(fb) - 1, f) : 0; if (f) fclose(f); fb[r] = 0;
				for (size_t q = 0; q < r; q++) if (fb[q] == '\n' || fb[q] == '\r') fb[q] = ';'; e = fb; }
			for (const char* p = e; p && *p && n < 1024; ) {
				unsigned long ms = 0; unsigned dik = 0, mod = 0;
				int k = sscanf(p, "%lu,%i,%i", &ms, &dik, &mod);
				if (k >= 2) { ev[n].ms = (Uint32)ms; ev[n].dik = dik; ev[n].mod = (k >= 3) ? mod : 0; n++; }
				p = strchr(p, ';'); if (p) p++;
			}
			if (n) { fprintf(stderr, "[dikms] parsed %d taps\n", n); fflush(stderr); }
		}
		if (n && g_diKbAcquired) {
			if (!t0) t0 = SDL_GetTicks();
			Uint32 el = SDL_GetTicks() - t0;
			while (next < n && el >= ev[next].ms) {
				if (ev[next].mod) kb_push(ev[next].mod, 1);
				kb_push(ev[next].dik, 1); kb_push(ev[next].dik, 0);
				if (ev[next].mod) kb_push(ev[next].mod, 0);
				fprintf(stderr, "[dikms] tap %d dik=0x%02x mod=0x%02x at %ums\n", next, ev[next].dik, ev[next].mod, el); fflush(stderr);
				next++;
			}
		}
	}
	if (getenv("BOB_AUTOFLY") && g_diKbAcquired) {
		if (!getenv("BOB_NO_INTHE3D") && bob_in_the_3d()) g_bob_flight_active = 1;
		const char* mode=getenv("BOB_AUTOFLY");
		static int cnt=0; cnt++;
		{
			const char* vs = mode ? strstr(mode, "view") : 0;
			if (vs && cnt == 150) {
				int dik = (int)strtol(vs + 4, 0, 16); if (dik <= 0) dik = 0x40;
				fprintf(stderr, "[view] tap DIK 0x%02x (cnt=%d kbAcq=%d)\n", dik, cnt, g_diKbAcquired);
				fflush(stderr); kb_push(dik,1); kb_push(dik,0);
			}
		}
		if (mode && strstr(mode,"shoot")) {
			if (getenv("BOB_TRACE_FIRE")) {
				static int said = 0, lastActive = -1;
				if (g_bob_flight_active != lastActive || said < 3) {
					lastActive = g_bob_flight_active; said++;
					fprintf(stderr, "[fire] autofly shoot branch: g_bob_flight_active=%d cnt=%d\n",
					        g_bob_flight_active, cnt);
					fflush(stderr);
				}
			}
			if (g_bob_flight_active) {
				int ph = cnt % 60;
				if (ph == 0)       { kb_push(0x39,1); bob_fake_shoot(1); g_bob_shoot_held = 1; }
				else if (ph == 20) { kb_push(0x39,0); bob_fake_shoot(0); g_bob_shoot_held = 0; }
				else if (ph < 20)  { bob_fake_shoot(1); g_bob_shoot_held = 1; }
			}
		}
		else if (mode && strstr(mode,"bank")) {
			static int bc = 0, bsent = 0, bat = -1;
			static unsigned blastf = 0; static int bpump = -1;
			if (bpump < 0) bpump = getenv("BOB_AUTOFLY_PUMPTICKS") ? 1 : 0;
			bool badvance = true;
			if (bpump) bc++;
			else if (g_bob_frames != blastf) { blastf = g_bob_frames; bc++; }
			else badvance = false;
			if (badvance) {
			if (bat < 0) { const char* c = strchr(mode, ':'); bat = c ? atoi(c+1) : 120; if (bat < 1) bat = 120; }
			if (bc == 20) { kb_push(0x0B,1); kb_push(0x0B,0); }
			static int belev = -1;
			if (belev < 0) belev = getenv("BOB_AUTOFLY_ELEV") ? 1 : 0;
			if (belev) {
				if (bc == 30) { kb_push(0xD0,1);
					fprintf(stderr,"[autofly] bank: holding ELEVATOR_BACK (DIK 0xD0) from tick 30 (frame %u)\n", g_bob_frames);
					fflush(stderr); }
				if (bc == bat && !bsent) { kb_push(0xCB,1); bsent = 1;
					fprintf(stderr,"[autofly] bank: holding AILERON_LEFT (DIK 0xCB) from tick %d (frame %u)\n", bat, g_bob_frames);
					fflush(stderr); }
			} else {
			if (bc == 30) kb_push(0x1D,1);
			if (bc > 30 && bc < bat-1 && (bc % 3) == 0) { kb_push(0xC7,1); kb_push(0xC7,0); }
			if (bc == bat-1) kb_push(0x1D,0);
			if (bc == bat && !bsent) {
				kb_push(0xCB,1); bsent = 1;
				fprintf(stderr,"[autofly] bank: holding AILERON_LEFT (DIK 0xCB) from tick %d (frame %u)\n", bat, g_bob_frames);
				fflush(stderr); }
			if (bsent) { int ph = bc % 9;
				if (ph == 0) kb_push(0x1D,1);
				else if (ph == 1) { kb_push(0xC7,1); kb_push(0xC7,0); }
				else if (ph == 2) kb_push(0x1D,0); }
			}
			}
		}
		else if (mode && strstr(mode,"dive")) {
			static int dc=0, prevA=0;
			if (g_bob_flight_active && !prevA) dc=0;
			prevA = g_bob_flight_active;
			if (g_bob_flight_active) { dc++;
				if (dc==20) { kb_push(0x0B,1); kb_push(0x0B,0); }
				else if (dc==30) kb_push(0x1D,1);
				else if (dc>30 && (dc%3)==0) { kb_push(0xC7,1); kb_push(0xC7,0); }
			}
		}
		else if (mode && strstr(mode,"padlock")) {
			static int kc=0;
			{ kc++;
				if (kc==20)       { kb_push(0x0B,1); kb_push(0x0B,0); }
				else if (kc==190 && getenv("BOB_AUTOFLY_INSIDE")) { kb_push(0x41,1); kb_push(0x41,0);
					fprintf(stderr,"[autofly] F7 (cockpit) at kc=%d\n",kc); }
				else if (kc==200) { kb_push(0x1C,1); kb_push(0x1C,0);
					if (getenv("BOB_TRACE_VIEWDT")) fprintf(stderr,"[viewdt] PADLOCKTOG tapped at kc=%d\n",kc); }
				{ static int pt = -2; if (pt == -2) { const char* e = getenv("BOB_AUTOFLY_PADTURN"); pt = e ? (atoi(e) > 0 ? atoi(e) : 3) : -1; }
				  if (pt > 0) { if (kc == 220) kb_push(0xD0,1); if (kc == 225) kb_push(0xCB,1);
				    if (kc == 225 + pt) { kb_push(0xCB,0); fprintf(stderr,"[autofly] padturn: elevator held from kc 220, aileron 225..%d (frame %u)\n", 225 + pt, g_bob_frames); fflush(stderr); } } }
			}
		}
		else if (mode && strstr(mode,"plunge")) {
			static int pc=0, prevA=0;
			if (g_bob_flight_active && !prevA) pc=0;
			prevA = g_bob_flight_active;
			if (g_bob_flight_active) { pc++;
				if (pc==20) { kb_push(0x0B,1); kb_push(0x0B,0); }
				else if (pc==30) kb_push(0x1D,1);
				else if (pc>30 && (pc%3)==0) { kb_push(0xCF,1); kb_push(0xCF,0); }
			}
		}
		else if (mode && strcmp(mode,"toext")==0) {
			static int tc=0; tc++;
			if (tc==20) { kb_push(0x0B,1); kb_push(0x0B,0); }
			else if (tc==40) kb_push(0x1D,1);
			else if (tc>40 && tc<400 && (tc%3)==0) { kb_push(0xC7,1); kb_push(0xC7,0); }
			else if (tc==430) { kb_push(0x40,1); kb_push(0x40,0); fprintf(stderr,"[view] F6 (external) at tc=%d\n",tc); }
			else if (tc==470) { kb_push(0x40,1); kb_push(0x40,0); } }
		else if (mode && strncmp(mode,"view",4)==0) {  }
		else if (mode && mode[0]=='s') { static int sweep=1;
			if ((cnt%4)==0) { kb_push(sweep,1); kb_push(sweep,0); if(++sweep>0xD8) sweep=1; } }
		else {
			if (cnt == 60 && !getenv("BOB_NO_BRAKE_TAP")) {
				kb_push(0x33,1); kb_push(0x33,0);
				kb_push(0x34,1); kb_push(0x34,0);
				fprintf(stderr, "[autofly] wheel brakes released at cnt=%d\n", cnt); fflush(stderr);
			}
			if ((cnt%30)==0 && cnt<600) { kb_push(0x0B,1); kb_push(0x0B,0); }
		}
	}
	if (getenv("BOB_TRACE_AQ")) { static long lf=-1000;
		if ((long)g_frameNo-lf>=60) { lf=(long)g_frameNo;
			fprintf(stderr,"[aq] autoquit=%s kbAcq=%d flight_active=%d frame=%ld\n",
				getenv("BOB_AUTOQUIT")?getenv("BOB_AUTOQUIT"):"(unset)", g_diKbAcquired, g_bob_flight_active, (long)g_frameNo);
			fflush(stderr); } }
	if (getenv("BOB_AUTOQUIT") && g_diKbAcquired) {
		const char* aq=getenv("BOB_AUTOQUIT");
		bool toDebrief = strstr(aq,"debrief")!=NULL;
		int after=atoi(aq); if (after<=0) after=6;
		int t0f = after*30;
		static int prevActive=0; static long startFrame=0; static int hold=0;
		if (g_bob_flight_active && !prevActive) { startFrame=g_frameNo; hold=0; }
		prevActive = g_bob_flight_active;
		if (g_bob_flight_active && (g_frameNo - startFrame) >= t0f) {
			hold++;
			if (toDebrief) {
				const unsigned mod = bob_esc_exit_on() ? 0 : 0x38, key = bob_esc_exit_on() ? 0x01 : 0x2D;
				if (hold==1)       { kb_push(mod,1); kb_push(key,1); }
				else if (hold==24) { kb_push(key,0); kb_push(mod,0); }
			} else {
				if (hold==1)       kb_push(0x58,1);
				else if (hold==24) kb_push(0x58,0);
			}
		}
	}
	{
		const char* st = getenv("BOB_SDL_TEXT");
		static long st_calls = -1;
		if (st) {
			st_calls++;
			for (const char* p = st; p && *p; ) {
				long T; int cc;
				if (sscanf(p, "%ld,%d", &T, &cc) == 2 && st_calls == T) {
					SDL_Event ev; memset(&ev, 0, sizeof(ev));
					ev.type = SDL_TEXTINPUT;
					ev.text.text[0] = (char)cc; ev.text.text[1] = 0;
					int pushed = SDL_PushEvent(&ev);
					fprintf(stderr, "[sdltext] pushed SDL_TEXTINPUT '%c' (%d) tick=%ld rc=%d\n",
					        (cc>=32&&cc<127)?cc:'?', cc, T, pushed);
				}
				p = strchr(p, ';'); if (p) p++;
			}
		}
	}
	{
		const char* st = getenv("BOB_SDL_TEXT_MS");
		static Uint32 tt0 = 0; static char tfired[16];
		if (st) {
			if (!tt0) { tt0 = SDL_GetTicks(); memset(tfired, 0, sizeof(tfired)); }
			Uint32 el = SDL_GetTicks() - tt0;
			int idx = 0;
			for (const char* p = st; p && *p && idx < 16; idx++) {
				long T = atol(p); const char* c = strchr(p, ',');
				const char* e = strchr(p, ';');
				if (c && (!e || c < e) && !tfired[idx] && el >= (Uint32)T) {
					tfired[idx] = 1;
					int n = 0;
					for (const char* q = c + 1; *q && q != e; n++) {
						int len = ((unsigned char)*q < 0x80) ? 1 : ((unsigned char)*q & 0xE0) == 0xC0 ? 2
						        : ((unsigned char)*q & 0xF0) == 0xE0 ? 3 : 4;
						SDL_Event ev; memset(&ev, 0, sizeof(ev));
						ev.type = SDL_TEXTINPUT;
						for (int k = 0; k < len && q[k] && q + k != e; k++) ev.text.text[k] = q[k];
						SDL_PushEvent(&ev);
						for (int k = 0; k < len && *q && q != e; k++) q++;
					}
					fprintf(stderr, "[sdltextms] pushed %d SDL_TEXTINPUT chars at %ums (due %ldms)\n", n, (unsigned)el, T);
					fflush(stderr);
				}
				p = e; if (p) p++;
			}
		}
	}
	{
		const char* st = getenv("BOB_SDL_CLICK_MS");
		static Uint32 t0 = 0;
		static char fired[32];
		if (st) {
			if (!t0) { t0 = SDL_GetTicks(); memset(fired, 0, sizeof(fired)); }
			Uint32 el = SDL_GetTicks() - t0;
			int idx = 0;
			for (const char* p = st; p && *p && idx < 32; idx++) {
				long T; int px, py;
				if (sscanf(p, "%ld,%d,%d", &T, &px, &py) == 3 && !fired[idx] && el >= (Uint32)T) {
					fired[idx] = 1;
					int lw = g_scrW, lh = g_scrH;
					if (g_win) SDL_GetWindowSize(g_win, &lw, &lh);
					SDL_Event ev; memset(&ev, 0, sizeof(ev));
					ev.type = SDL_MOUSEBUTTONDOWN; ev.button.button = SDL_BUTTON_LEFT;
					ev.button.state = SDL_PRESSED; ev.button.clicks = 1;
					{ int wx_, wy_; bob_canvas_to_window(px, py, lw, lh, &wx_, &wy_); ev.button.x = wx_; ev.button.y = wy_; }
					int pushed = SDL_PushEvent(&ev);
					{ extern int g_bob_map_active; fprintf(stderr, "[sdlclickms] (map_active=%d) ", g_bob_map_active); }
					fprintf(stderr, "[sdlclickms] pushed SDL_MOUSEBUTTONDOWN (%d,%d) at %ums (due %ldms) rc=%d\n",
					        px, py, (unsigned)el, T, pushed);
					fflush(stderr);
				}
				p = strchr(p, ';'); if (p) p++;
			}
		}
	}
	{
		const char* ks = getenv("BOB_SDL_KEY_MS");
		static Uint32 kt0 = 0;
		static char kfired[32];
		static Uint32 krelease[32];
		static int   kcode[32];
		static int klaunchrel = -1; if (klaunchrel < 0) klaunchrel = getenv("BOB_SDL_KEY_MS_LAUNCHREL") ? 1 : 0;
		if (ks && !kt0 && klaunchrel && !bob_in_the_3d()) ks = NULL;
		if (ks) {
			if (!kt0) { kt0 = SDL_GetTicks(); memset(kfired, 0, sizeof(kfired)); memset(krelease, 0, sizeof(krelease));
				if (klaunchrel) { fprintf(stderr, "[sdlkeyms] clock starts at LAUNCH (BOB_SDL_KEY_MS_LAUNCHREL)\n"); fflush(stderr); } }
			Uint32 el = SDL_GetTicks() - kt0;
			int idx = 0;
			for (const char* p = ks; p && *p && idx < 32; idx++) {
				long T; int code; long hold = 300;
				int n = sscanf(p, "%ld,%d,%ld", &T, &code, &hold);
				if (n < 2 && !kfired[idx]) { kfired[idx] = 3;
					fprintf(stderr, "[sdlkeyms] UNPARSED entry %d '%.24s' -- want ms,SDLK[,hold] with SDLK NUMERIC (F12 = 1073741893)\n", idx, p); fflush(stderr); }
				if (n >= 2 && !kfired[idx] && el >= (Uint32)T) {
					kfired[idx] = 1; kcode[idx] = code;
					krelease[idx] = el + (Uint32)(n >= 3 ? hold : 300);
					SDL_Event ev; memset(&ev, 0, sizeof(ev));
					if (code == -1) { ev.type = SDL_QUIT; krelease[idx] = 0xFFFFFFFFu; }
					else {
					ev.type = SDL_KEYDOWN; ev.key.state = SDL_PRESSED;
					if (code & 0x20000000) { ev.key.keysym.mod = (Uint16)(KMOD_LCTRL | KMOD_LSHIFT); code &= ~0x20000000; kcode[idx] = code; }
					ev.key.keysym.sym = (SDL_Keycode)code;
					ev.key.keysym.scancode = SDL_GetScancodeFromKey((SDL_Keycode)code);
					}
					int pushed = SDL_PushEvent(&ev);
					{ static int armed = 0; const char* dk = getenv("BOB_DUMP_AFTER_KEY");
					  if (dk && !armed) { armed = 1; g_bob_dump_after_key = atoi(dk); if (g_bob_dump_after_key < 1) g_bob_dump_after_key = 1;
						fprintf(stderr, "[sdlkeyms] dump armed %d presents after this push\n", g_bob_dump_after_key); } }
					fprintf(stderr, "[sdlkeyms] pushed SDL_KEYDOWN sym=%d at %ums (due %ldms) hold=%ldms rc=%d\n",
					        code, (unsigned)el, T, (n >= 3 ? hold : 300), pushed);
					fflush(stderr);
				}
				if (kfired[idx] == 1 && krelease[idx] && el >= krelease[idx]) {
					kfired[idx] = 2;
					SDL_Event ev; memset(&ev, 0, sizeof(ev));
					ev.type = SDL_KEYUP; ev.key.state = SDL_RELEASED;
					ev.key.keysym.sym = (SDL_Keycode)kcode[idx];
					ev.key.keysym.scancode = SDL_GetScancodeFromKey((SDL_Keycode)kcode[idx]);
					SDL_PushEvent(&ev);
					fprintf(stderr, "[sdlkeyms] pushed SDL_KEYUP sym=%d at %ums\n", kcode[idx], (unsigned)el);
					fflush(stderr);
				}
				p = strchr(p, ';'); if (p) p++;
			}
		}
	}
	{
		const char* ps = getenv("BOB_SDL_PTR_MS");
		static Uint32 pt0 = 0; static char pfired[64];
		if (ps) {
			static int flightclock = -1; if (flightclock < 0) flightclock = getenv("BOB_SDL_PTR_FLIGHT") ? 1 : 0;
			if (!pt0 && (flightclock ? g_diKbAcquired != 0 : bob_pane_modal != 0)) { pt0 = SDL_GetTicks(); memset(pfired, 0, sizeof pfired); }
			Uint32 el = pt0 ? SDL_GetTicks() - pt0 : 0;
			int idx = 0;
			for (const char* p = ps; pt0 && p && *p && idx < 64; idx++) {
				long T; int px = 0, py = 0, n = 1, km = 0; char k = 0;
				int got = sscanf(p, "%ld,%c,%d,%d,%d,%d", &T, &k, &px, &py, &n, &km);
				if (got >= 4 && !pfired[idx] && el >= (Uint32)T) {
					pfired[idx] = 1;
					int lw = g_scrW, lh = g_scrH;
					if (g_win) SDL_GetWindowSize(g_win, &lw, &lh);
					int cx = px, cy = py;
					if (bob_centre_ui()) { cx += g_uiOffX; cy += g_uiOffY; }
					else if (bob_scale_ui() && g_uiScale > 0.0f) { cx = (int)(px * g_uiScale + g_uiScaleOffX); cy = (int)(py * g_uiScale + g_uiScaleOffY); }
					int wx_, wy_; bob_canvas_to_window(cx, cy, lw, lh, &wx_, &wy_);
					SDL_Event ev; memset(&ev, 0, sizeof ev);
					if (k == 'd' || k == 'u') {
						ev.type = k == 'd' ? SDL_MOUSEBUTTONDOWN : SDL_MOUSEBUTTONUP; ev.button.button = SDL_BUTTON_LEFT;
						ev.button.state = k == 'd' ? SDL_PRESSED : SDL_RELEASED; ev.button.clicks = 1; ev.button.x = wx_; ev.button.y = wy_;
					} else if (k == 'm' || k == 'h') {
						ev.type = SDL_MOUSEMOTION; ev.motion.x = wx_; ev.motion.y = wy_;
						ev.motion.state = k == 'm' ? SDL_BUTTON_LMASK : 0;
					} else if (k == 'k') {
						ev.type = SDL_KEYDOWN; ev.key.state = SDL_PRESSED; ev.key.keysym.sym = n; ev.key.keysym.mod = (Uint16)km;
						ev.key.keysym.scancode = SDL_GetScancodeFromKey((SDL_Keycode)n);
						SDL_PushEvent(&ev);
						if (n >= 32 && n < 127) { SDL_Event te; memset(&te, 0, sizeof te); te.type = SDL_TEXTINPUT; te.text.text[0] = (char)n; SDL_PushEvent(&te); }
						ev.type = SDL_KEYUP; ev.key.state = SDL_RELEASED;
					} else if (k == 'w') { ev.type = SDL_MOUSEWHEEL; ev.wheel.y = n; ev.wheel.direction = SDL_MOUSEWHEEL_NORMAL; }
					int pushed = ev.type ? SDL_PushEvent(&ev) : -9;
					fprintf(stderr, "[sdlptr] %c canvas=(%d,%d) window=(%d,%d) n=%d at %ums rc=%d\n", k, px, py, wx_, wy_, n, (unsigned)el, pushed);
					fflush(stderr);
				}
				if (!pfired[idx]) break;
				p = strchr(p, ';'); if (p) p++;
			}
		}
	}
	{
		const char* sc = getenv("BOB_SDL_CLICK");
		static long sc_calls = -1;
		if (sc) {
			sc_calls++;
			for (const char* p = sc; p && *p; ) {
				long T; int px, py;
				if (sscanf(p, "%ld,%d,%d", &T, &px, &py) == 3 && sc_calls == T) {
					int lw = g_scrW, lh = g_scrH;
					if (g_win) SDL_GetWindowSize(g_win, &lw, &lh);
					SDL_Event ev; memset(&ev, 0, sizeof ev);
					ev.type = SDL_MOUSEBUTTONDOWN;
					ev.button.button = SDL_BUTTON_LEFT;
					ev.button.state  = SDL_PRESSED;
					ev.button.clicks = 1;
					{ int wx_, wy_; bob_canvas_to_window(px, py, lw, lh, &wx_, &wy_); ev.button.x = wx_; ev.button.y = wy_; }
					int pushed = SDL_PushEvent(&ev);
					fprintf(stderr, "[sdlclick] pushed real SDL_MOUSEBUTTONDOWN fb=(%d,%d) "
						"logical=(%d,%d) tick=%ld rc=%d\n", px, py, ev.button.x, ev.button.y, T, pushed);
				}
				p = strchr(p, ';'); if (p) p++;
			}
		}
	}
	if (getenv("BOB_TRACE_CLICKPATH")) {
		static long pumps = 0;
		if (pumps == 0 || pumps == 100 || pumps == 10000)
			fprintf(stderr, "[clickpath] 0. pump_events call #%ld\n", pumps);
		pumps++;
	}
	SDL_Event e;
	while (SDL_PollEvent(&e)) {
		if (bob_panelwin_event(&e)) continue;
		if (e.type == SDL_QUIT) {
#ifndef _WIN32
			{	static int ign = -1; if (ign < 0) ign = getenv("BOB_TEST_IGNORE_QUIT") ? 1 : 0;
				if (ign) { fprintf(stderr, "[vid] SDL_QUIT ignored (BOB_TEST_IGNORE_QUIT)\n"); continue; } }
#endif
			bob_comms_shutdown();
			bob_save_preferences();
			fprintf(stderr,"[vid] window closed -> exit\n"); _exit(0);
		}
		else if (e.type==SDL_MOUSEMOTION || e.type==SDL_MOUSEBUTTONUP) {
			int lw=g_scrW, lh=g_scrH; if (g_win) SDL_GetWindowSize(g_win,&lw,&lh);
			int mx = e.type==SDL_MOUSEMOTION ? e.motion.x : e.button.x, my = e.type==SDL_MOUSEMOTION ? e.motion.y : e.button.y;
			bob_window_to_canvas(mx, my, lw, lh, &g_mouseX, &g_mouseY);
			if (bob_centre_ui()) { g_mouseX -= g_uiOffX; g_mouseY -= g_uiOffY; }
			else if (bob_scale_ui() && g_uiScale > 0.0f) {
				g_mouseX = (int)((g_mouseX - g_uiScaleOffX) / g_uiScale); g_mouseY = (int)((g_mouseY - g_uiScaleOffY) / g_uiScale); }
			if (e.type==SDL_MOUSEBUTTONUP && e.button.button==SDL_BUTTON_LEFT) g_mouseL = 0;
		}
		else if (e.type==SDL_MOUSEBUTTONDOWN && e.button.button==SDL_BUTTON_LEFT) {
				int lw=g_scrW, lh=g_scrH; if (g_win) SDL_GetWindowSize(g_win,&lw,&lh);
				{ int cx_, cy_; bob_window_to_canvas(e.button.x, e.button.y, lw, lh, &cx_, &cy_);
				  g_clickX = cx_; g_clickY = cy_; }
				if (bob_centre_ui()) { g_clickX -= g_uiOffX; g_clickY -= g_uiOffY; }
				else if (bob_scale_ui() && g_uiScale > 0.0f) {
					g_clickX = (int)((g_clickX - g_uiScaleOffX) / g_uiScale);
					g_clickY = (int)((g_clickY - g_uiScaleOffY) / g_uiScale);
				}
				g_clickPending = 1; g_mouseX = g_clickX; g_mouseY = g_clickY; g_mouseL = 1;
				if (getenv("BOB_TRACE_CLICKPATH"))
					fprintf(stderr, "[clickpath] 1. SDL event POLLED logical=(%d,%d) -> fb=(%d,%d)\n",
						e.button.x, e.button.y, g_clickX, g_clickY);
			}
		else if (e.type == SDL_MOUSEWHEEL) {
			g_mapZoomSteps += e.wheel.y; g_wheelAccum += e.wheel.y;
		}
		else if (e.type == SDL_TEXTINPUT && bob_pane_modal) {
			g_paneSwallowed++;
			if (getenv("BOB_TRACE_RLAB")) fprintf(stderr, "[rlab] text '%s' swallowed by the pane (%d)\n", e.text.text, g_paneSwallowed);
		}
		else if (e.type == SDL_TEXTINPUT) {
			static int asciiOnly = -1; if (asciiOnly < 0) asciiOnly = getenv("BOB_ASCII_ONLY_TEXT") ? 1 : 0;
			for (const unsigned char* c = (const unsigned char*)e.text.text; *c; ) {
				unsigned cp; int n;
				if (*c < 0x80) { cp = *c; n = 1; }
				else if ((*c & 0xE0) == 0xC0 && (c[1] & 0xC0) == 0x80) { cp = ((c[0] & 0x1Fu) << 6) | (c[1] & 0x3Fu); n = 2; }
				else if ((*c & 0xF0) == 0xE0) { cp = 0xFFFF; n = (c[1] && c[2]) ? 3 : 1; }
				else if ((*c & 0xF8) == 0xF0) { cp = 0xFFFF; n = (c[1] && c[2] && c[3]) ? 4 : 1; }
				else { cp = 0xFFFF; n = 1; }
				c += n;
				if ((cp >= 32 && cp < 127) || (!asciiOnly && cp >= 0xA0 && cp <= 0xFF)) {
					int took = bob_fp_key((int)cp, 1);
					const char* ck = cp == ' ' || cp == 'p' || cp == 'P' ? "pause" : cp == '1' ? "x1" : cp == '2' ? "x2" : cp == '4' ? "x4"
					               : cp == '8' ? "x8" : cp == 'f' || cp == 'F' ? "fly" : cp == 'm' || cp == 'M' ? "more"
					               : cp == 'o' || cp == 'O' ? "offer" : NULL;
					if (!took && ck && !bob_in_the_3d() && bob_camp_key(ck, "key")) {  }
					else if (!took && (cp == 'm' || cp == 'M') && !bob_in_the_3d()) bob_scr_strip_wake("M on the map");
				}
			}
		}
		else if (e.type == SDL_KEYDOWN || e.type == SDL_KEYUP) {
			if (e.key.keysym.sym >= SDLK_F1 && e.key.keysym.sym <= SDLK_F12) {
				static int tr = -1; if (tr < 0) tr = getenv("BOB_TRACE_PADKEY") ? 1 : 0;
				if (tr) { fprintf(stderr, "[padkey] sdl %s F%d scancode %d repeat %d mod 0x%x at %u ms (event %u ms) acquired %d pane %d\n",
					e.type == SDL_KEYDOWN ? "down" : "up", (int)(e.key.keysym.sym - SDLK_F1) + 1, (int)e.key.keysym.scancode, (int)e.key.repeat,
					(unsigned)e.key.keysym.mod, (unsigned)SDL_GetTicks(), (unsigned)e.key.timestamp, g_diKbAcquired, bob_pane_modal ? 1 : 0); fflush(stderr); }
			}
			if (bob_pane_modal && !(e.type==SDL_KEYDOWN && e.key.keysym.sym==SDLK_ESCAPE && (e.key.keysym.mod & KMOD_CTRL))) {
				if (e.type==SDL_KEYDOWN && !e.key.repeat && e.key.keysym.sym==SDLK_ESCAPE) bob_pane_esc++;
				if (e.type==SDL_KEYDOWN) pane_key_push(e.key.keysym.sym, e.key.keysym.mod);
				g_paneSwallowed++;
				if (getenv("BOB_TRACE_RLAB")) fprintf(stderr, "[rlab] key %d %s swallowed by the pane (%d)\n", (int)e.key.keysym.sym, e.type==SDL_KEYDOWN?"down":"up", g_paneSwallowed);
				continue;
			}
			if (e.type==SDL_KEYDOWN && !e.key.repeat && e.key.keysym.sym==SDLK_ESCAPE && !(e.key.keysym.mod & KMOD_CTRL)
			    && !getenv("BOB_NO_ESC_CLOSE")) {
				if (bob_modal_active()) {
					g_bobModalEsc = 1;
					fprintf(stderr, "[esc] message box: dismissed (its do-nothing answer)\n"); fflush(stderr);
					continue;
				}
				if (!bob_in_the_3d() && bob_map_escape()) continue;
			}
			if (bob_gpuwarn_key(e.type==SDL_KEYDOWN, e.key.repeat, (int)e.key.keysym.sym, (int)e.key.keysym.mod)) continue;
			int dik = sdl_to_dik(e.key.keysym.scancode);
			{
				const char* livecmd = 0;
				if (g_diKbAcquired && (e.key.keysym.mod & KMOD_CTRL) && (e.key.keysym.mod & KMOD_SHIFT) && !(e.key.keysym.mod & KMOD_ALT)) {
					switch (e.key.keysym.sym) {
						case SDLK_SPACE: livecmd = "PLAY"; break;       case SDLK_g: livecmd = "GOLIVE"; break;
						case SDLK_F5: livecmd = "CAMERA"; break;        case SDLK_a: livecmd = "AIRCRAFT"; break;
						case SDLK_t: livecmd = "TARGET"; break;         case SDLK_h: livecmd = "HUD"; break;
						case SDLK_u: livecmd = "UNITS"; break;          case SDLK_F7: livecmd = "RESTART"; break;
						case SDLK_F8: livecmd = "PLOTS"; break;         case SDLK_F9: livecmd = "PLOTSET"; break;
						case SDLK_LEFT: livecmd = "SLOWER"; break;      case SDLK_RIGHT: livecmd = "FASTER"; break;
						case SDLK_UP: livecmd = "ZOOMIN"; break;        case SDLK_DOWN: livecmd = "ZOOMOUT"; break;
						case SDLK_F12: livecmd = "AUTOTARGET"; break;
						case SDLK_PAGEUP: livecmd = "PREVHIT"; break;   case SDLK_PAGEDOWN: livecmd = "NEXTHIT"; break;
						case SDLK_n: livecmd = "ANALYSE"; break;
						default: break;
					}
					if (livecmd && !bob_live_active()) livecmd = 0;
				}
				if (livecmd) { if (e.type==SDL_KEYDOWN && !e.key.repeat) bob_live_cmd(livecmd); continue; }
			}
			if (dik && g_diKbAcquired && !e.key.repeat) kb_push(dik, e.type==SDL_KEYDOWN);
			if (e.type == SDL_KEYDOWN) {
				int vk = 0;
				switch (e.key.keysym.sym) {
				case SDLK_BACKSPACE: vk = 8;  break;
				case SDLK_RETURN: case SDLK_KP_ENTER: vk = 13; break;
				case SDLK_DELETE: vk = 46; break;
				case SDLK_LEFT:   vk = 37; break;
				case SDLK_RIGHT:  vk = 39; break;
				case SDLK_HOME:   vk = 36; break;
				case SDLK_END:    vk = 35; break;
				default: break;
				}
				if (vk && bob_fp_key(vk, 0)) continue;
			}
			if (e.type==SDL_KEYDOWN) {
				const int STEP = 48;
				switch (e.key.keysym.sym) {
				case SDLK_LEFT:  g_mapPanX -= STEP; break;
				case SDLK_RIGHT: g_mapPanX += STEP; break;
				case SDLK_UP:    g_mapPanY -= STEP; break;
				case SDLK_DOWN:  g_mapPanY += STEP; break;
				case SDLK_KP_PLUS:  case SDLK_EQUALS: g_mapZoomSteps += 1; break;
				case SDLK_KP_MINUS: case SDLK_MINUS:  g_mapZoomSteps -= 1; break;
				default: break;
				}
			}
			if (e.type==SDL_KEYDOWN && e.key.keysym.sym==SDLK_ESCAPE && (e.key.keysym.mod & KMOD_CTRL)) {
				bob_save_preferences();
				SDL_Quit(); _exit(0);
			}
		}
	}
}

extern "C" void bob_timers_tick(void);
extern "C" unsigned long bob_msg_wait(unsigned long nCount, void* const* handles, unsigned long dwMilliseconds)
{
	bob_timers_tick();
	bob_apply_pending_resize();
	pump_events();
	if (g_glOwner == (unsigned long)SDL_ThreadID()) {
		SDL_GL_MakeCurrent(g_win, NULL);
		g_glOwner = 0;
	}
	if (g_kbHead != g_kbTail && g_diKbNotify && handles) {
		for (unsigned long i=0;i<nCount;i++)
			if (handles[i] == g_diKbNotify) return i;
	}
	if (dwMilliseconds != 0) SDL_Delay(3);
	return 0x00000102;
}

struct GLSurface7 {
	IDirectDrawSurface7Vtbl* lpVtbl;
	DDSURFACEDESC2 desc;
	int   w, h, bpp;
	void* bits;
	size_t bytes;
	GLSurface7* back;
	GLSurface7* zbuf;
	GLSurface7* mip;
	int   isMip;
	int   isPrimary;
	GLuint glTex;
	GLuint fbo;
	int    isRTT;
	int    glMips;
	int    isLandTex;
	int    texDirty;
	int    ckeyOn;
	DWORD  ckeyLow, ckeyHigh;
	int    ref;
	unsigned magic;
};
#define GLSURF_MAGIC 0xB0B5FACEu
static GLSurface7* g_curRT = NULL;

static SDL_Window* g_panelWin = NULL;
static Uint32 g_panelWinId = 0;
static GLuint g_panelFbo = 0, g_panelTex = 0, g_panelDepth = 0;
static int g_panelFw = 0, g_panelFh = 0;
static int g_panelDisp = -2;
static Uint32 g_panelPeriod = 40, g_panelNext = 0, g_panelLast = 0;
static int g_panelShown = 0, g_panelInPass = 0, g_panelTrace = 0;
static long g_panelFrames = 0;
static double g_panelMsSum = 0.0, g_panelMsMax = 0.0;
static Uint64 g_panelT0 = 0;
static int g_panelPitchA = 0, g_panelFovA = 0;

static inline GLuint panel_main_fbo(void) { return g_panelInPass ? g_panelFbo : 0; }

static void bob_main_viewport(int x, int y, int w, int h)
{
	int ox, oy, fw, fh, dw, dh;
	if (!g_panelInPass && g_scrW > 0 && g_scrH > 0 && bob_fit_rect(&ox, &oy, &fw, &fh, &dw, &dh)) {
		const double sx = (double)fw / g_scrW, sy = (double)fh / g_scrH;
		glViewport(ox + (int)(x * sx + 0.5), oy + (int)(y * sy + 0.5), (int)(w * sx + 0.5), (int)(h * sy + 0.5));
		static int said = 0;
		if (!said) { said = 1; fprintf(stderr, "[vid] BOB-SEATWIN-1: 3-D viewport %dx%d fitted into the drawable %dx%d as %dx%d at (%d,%d)\n", w, h, dw, dh, fw, fh, ox, oy); fflush(stderr); }
	} else glViewport(x, y, w, h);
}
static void bob_clear_fit_bars(void)
{
	int ox, oy, fw, fh, dw, dh;
	if (g_panelInPass || !bob_fit_rect(&ox, &oy, &fw, &fh, &dw, &dh)) return;
	GLint vp[4]; glGetIntegerv(GL_VIEWPORT, vp);
	GLfloat cc[4]; glGetFloatv(GL_COLOR_CLEAR_VALUE, cc);
	const GLboolean sc = glIsEnabled(GL_SCISSOR_TEST);
	glEnable(GL_SCISSOR_TEST); glClearColor(0, 0, 0, 1);
	const int r[4][4] = { {0, 0, dw, oy}, {0, oy + fh, dw, dh - oy - fh}, {0, oy, ox, fh}, {ox + fw, oy, dw - ox - fw, fh} };
	for (int i = 0; i < 4; i++) if (r[i][2] > 0 && r[i][3] > 0) { glScissor(r[i][0], r[i][1], r[i][2], r[i][3]); glClear(GL_COLOR_BUFFER_BIT); }
	if (!sc) glDisable(GL_SCISSOR_TEST);
	glClearColor(cc[0], cc[1], cc[2], cc[3]);
	glViewport(vp[0], vp[1], vp[2], vp[3]);
}

static int panelwin_cfg(void)
{
	if (g_panelDisp != -2) return g_panelDisp >= 0;
	const char* e = getenv("BOB_PANEL_WINDOW");
	g_panelDisp = (e && *e) ? atoi(e) : -1;
	if (g_panelDisp < 0) { g_panelDisp = -1; return 0; }
	const char* hz = getenv("BOB_PANEL_HZ");
	int h = (hz && *hz) ? atoi(hz) : 25; if (h < 1) h = 1; if (h > 240) h = 240;
	g_panelPeriod = (Uint32)(1000 / h);
	const char* pe = getenv("BOB_PANEL_PITCH"); double pd = (pe && *pe) ? atof(pe) : 25.0;
	const char* fe = getenv("BOB_PANEL_FOV");   double fd = (fe && *fe) ? atof(fe) : 50.0;
	if (fd < 10) fd = 10; if (fd > 120) fd = 120;
	g_panelPitchA = (int)(pd * 65536.0 / 360.0);
	g_panelFovA = (int)(fd * 65536.0 / 360.0 + 0.5);
	g_panelTrace = getenv("BOB_TRACE_PANEL") ? 1 : 0;
	fprintf(stderr, "[panelwin] on: display %d, %d Hz, look-down %.1f deg, field of view %.1f deg\n", g_panelDisp, h, pd, fd);
	fflush(stderr);
	return 1;
}
extern "C" int bob_panelwin_enabled(void) { return panelwin_cfg(); }
extern "C" int bob_panelwin_pitch(void) { panelwin_cfg(); return g_panelPitchA; }
extern "C" int bob_panelwin_fov(void) { panelwin_cfg(); return g_panelFovA; }

static int panelwin_create(void)
{
#if defined(__APPLE__)
	if (g_mainThread && (unsigned long)SDL_ThreadID() != g_mainThread) {
		fprintf(stderr, "[panelwin] not available on the Mac yet (a window can only be made on the main thread)\n");
		return 0;
	}
#endif
	const int n = SDL_GetNumVideoDisplays();
	int d = g_panelDisp;
	if (d >= n) { fprintf(stderr, "[panelwin] display %d does not exist (%d display(s)); using display %d\n", d, n, n - 1); d = n - 1; }
	if (d < 0) d = 0;
	SDL_Rect b; if (SDL_GetDisplayUsableBounds(d, &b) != 0) { b.x = 0; b.y = 0; b.w = 1280; b.h = 720; }
	const int mine = SDL_GetWindowDisplayIndex(g_win);
	Uint32 fl = SDL_WINDOW_OPENGL | SDL_WINDOW_RESIZABLE | SDL_WINDOW_SHOWN;
	int x, y, w, h, gw = 0, gh = 0, gx = -1, gy = -1;
	const char* geo = getenv("BOB_PANEL_GEOM");
	const int ng = geo ? sscanf(geo, "%d,%d,%d,%d", &gw, &gh, &gx, &gy) : 0;
	const char* how;
	if (ng >= 2 && gw > 0 && gh > 0) {
		w = gw; h = gh;
		x = ng >= 4 ? b.x + gx : b.x + b.w - w - 16;
		y = ng >= 4 ? b.y + gy : b.y + b.h - h - 16;
		how = "window (BOB_PANEL_GEOM)";
	} else if (d != mine) {
		x = (int)SDL_WINDOWPOS_CENTERED_DISPLAY(d); y = (int)SDL_WINDOWPOS_CENTERED_DISPLAY(d); w = b.w; h = b.h;
		fl |= SDL_WINDOW_FULLSCREEN_DESKTOP;
		how = "full screen";
	} else {
		w = b.w / 3; h = w * g_scrH / (g_scrW > 0 ? g_scrW : 1);
		x = b.x + b.w - w - 16; y = b.y + b.h - h - 16;
		how = "window (same display as the game)";
	}
	g_panelWin = SDL_CreateWindow("Instrument panel", x, y, w, h, fl);
	if (!g_panelWin) { fprintf(stderr, "[panelwin] SDL_CreateWindow failed: %s -- panel window off\n", SDL_GetError()); return 0; }
	g_panelWinId = SDL_GetWindowID(g_panelWin);
	int si = -99;
	if (SDL_GL_MakeCurrent(g_panelWin, g_ctx) != 0) {
		fprintf(stderr, "[panelwin] cannot use the game's GL context on the panel window: %s -- panel window off\n", SDL_GetError());
		SDL_GL_MakeCurrent(g_win, g_ctx); SDL_DestroyWindow(g_panelWin); g_panelWin = NULL; return 0;
	}
	SDL_GL_SetSwapInterval(0);
	si = SDL_GL_GetSwapInterval();
	SDL_GL_MakeCurrent(g_win, g_ctx);
	int ax = 0, ay = 0, aw = 0, ah = 0; SDL_GetWindowPosition(g_panelWin, &ax, &ay); SDL_GetWindowSize(g_panelWin, &aw, &ah);
	fprintf(stderr, "[panelwin] window on display %d (game on %d): %s, %dx%d at (%d,%d), swap interval %d\n",
	        d, mine, how, aw, ah, ax, ay, si);
	fflush(stderr);
	g_panelShown = 1;
	return 1;
}

static int panelwin_fbo(void)
{
	if (!load_fbo_funcs()) return 0;
	if (g_panelFbo && g_panelFw == g_scrW && g_panelFh == g_scrH) return 1;
	g_panelFw = g_scrW; g_panelFh = g_scrH;
	if (!g_panelTex) glGenTextures(1, &g_panelTex);
	if (!g_panelDepth) glGenTextures(1, &g_panelDepth);
	glBindTexture(GL_TEXTURE_2D, g_panelTex);
	glTexImage2D(GL_TEXTURE_2D, 0, GL_RGBA8, g_panelFw, g_panelFh, 0, GL_RGBA, GL_UNSIGNED_BYTE, NULL);
	glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_LINEAR);
	glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_LINEAR);
	glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE);
	glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE);
	glBindTexture(GL_TEXTURE_2D, g_panelDepth);
	glTexImage2D(GL_TEXTURE_2D, 0, GL_DEPTH_COMPONENT24, g_panelFw, g_panelFh, 0, GL_DEPTH_COMPONENT, GL_UNSIGNED_INT, NULL);
	glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_NEAREST);
	glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_NEAREST);
	glBindTexture(GL_TEXTURE_2D, 0);
	if (!g_panelFbo) p_glGenFramebuffers(1, &g_panelFbo);
	p_glBindFramebuffer(GL_FRAMEBUFFER, g_panelFbo);
	p_glFramebufferTexture2D(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, GL_TEXTURE_2D, g_panelTex, 0);
	p_glFramebufferTexture2D(GL_FRAMEBUFFER, GL_DEPTH_ATTACHMENT, GL_TEXTURE_2D, g_panelDepth, 0);
	const GLenum st = p_glCheckFramebufferStatus ? p_glCheckFramebufferStatus(GL_FRAMEBUFFER) : GL_FRAMEBUFFER_COMPLETE;
	p_glBindFramebuffer(GL_FRAMEBUFFER, 0);
	fprintf(stderr, "[panelwin] FBO %dx%d %s\n", g_panelFw, g_panelFh, st == GL_FRAMEBUFFER_COMPLETE ? "complete" : "INCOMPLETE -- panel window off");
	fflush(stderr);
	if (st != GL_FRAMEBUFFER_COMPLETE) { g_panelDisp = -1; return 0; }
	return 1;
}

extern "C" int bob_panelwin_begin(void)
{
	if (!panelwin_cfg() || !g_win || !g_ctx || g_curRT) return 0;
	const Uint32 now = SDL_GetTicks();
	if (g_panelNext && (Sint32)(now - g_panelNext) < 0) return 0;
	g_panelNext = (g_panelNext && (Sint32)(now - g_panelNext) < (Sint32)g_panelPeriod) ? g_panelNext + g_panelPeriod : now + g_panelPeriod;
	gl_bind_thread();
	if (!g_panelWin && !panelwin_create()) { g_panelDisp = -1; return 0; }
	if (!g_panelShown) { SDL_ShowWindow(g_panelWin); g_panelShown = 1; }
	if (!panelwin_fbo()) return 0;
	g_panelLast = now;
	g_panelT0 = SDL_GetPerformanceCounter();
	g_panelInPass = 1;
	p_glBindFramebuffer(GL_FRAMEBUFFER, g_panelFbo);
	glViewport(0, 0, g_panelFw, g_panelFh);
	glClearColor(0.05f, 0.05f, 0.06f, 1.0f);
	glDepthMask(GL_TRUE); glClearDepth(1.0);
	glClear(GL_COLOR_BUFFER_BIT | GL_DEPTH_BUFFER_BIT);
	return 1;
}

static void panelwin_present(void)
{
	if (SDL_GL_MakeCurrent(g_panelWin, g_ctx) != 0) return;
	int dw = 0, dh = 0; SDL_GL_GetDrawableSize(g_panelWin, &dw, &dh);
	if (dw > 0 && dh > 0) {
		glPushAttrib(GL_ALL_ATTRIB_BITS);
		glMatrixMode(GL_TEXTURE);    glPushMatrix(); glLoadIdentity();
		glMatrixMode(GL_PROJECTION); glPushMatrix(); glLoadIdentity(); glOrtho(0, 1, 0, 1, -1, 1);
		glMatrixMode(GL_MODELVIEW);  glPushMatrix(); glLoadIdentity();
		glViewport(0, 0, dw, dh);
		glDisable(GL_DEPTH_TEST); glDisable(GL_BLEND); glDisable(GL_ALPHA_TEST); glDisable(GL_FOG);
		glDisable(GL_LIGHTING); glDisable(GL_CULL_FACE); glDisable(GL_SCISSOR_TEST); glDisable(GL_STENCIL_TEST);
		glColorMask(GL_TRUE, GL_TRUE, GL_TRUE, GL_TRUE);
		glClearColor(0, 0, 0, 1); glClear(GL_COLOR_BUFFER_BIT);
		const double sa = (double)g_panelFw / g_panelFh, da = (double)dw / dh;
		double u0 = 0, u1 = 1, v0 = 0, v1 = 1;
		if (da > sa) { const double k = sa / da; v0 = 0.5 - k / 2; v1 = 0.5 + k / 2; }
		else         { const double k = da / sa; u0 = 0.5 - k / 2; u1 = 0.5 + k / 2; }
		glEnable(GL_TEXTURE_2D); glBindTexture(GL_TEXTURE_2D, g_panelTex);
		glTexEnvi(GL_TEXTURE_ENV, GL_TEXTURE_ENV_MODE, GL_REPLACE);
		glColor4ub(255, 255, 255, 255);
		glBegin(GL_QUADS);
			glTexCoord2d(u0, v0); glVertex2f(0, 0);
			glTexCoord2d(u1, v0); glVertex2f(1, 0);
			glTexCoord2d(u1, v1); glVertex2f(1, 1);
			glTexCoord2d(u0, v1); glVertex2f(0, 1);
		glEnd();
		glBindTexture(GL_TEXTURE_2D, 0);
		{	static long every = -2; static const char* base = NULL;
			if (every == -2) { const char* e = getenv("BOB_PANEL_SHOT_EVERY"); base = getenv("BOB_PANEL_SHOT"); every = (base && e) ? atol(e) : (base ? 100 : 0); }
			if (every > 0 && (g_panelFrames % every) == every - 1) {
				unsigned char* px = (unsigned char*)malloc((size_t)dw * dh * 3);
				if (px) {
					glPixelStorei(GL_PACK_ALIGNMENT, 1);
					glReadPixels(0, 0, dw, dh, GL_RGB, GL_UNSIGNED_BYTE, px);
					char path[512]; snprintf(path, sizeof path, "%s.%05ld.ppm", base, g_panelFrames + 1);
					if (bob_write_ppm(path, px, dw, dh)) fprintf(stderr, "[panelwin] shot %s (%dx%d, panel frame %ld)\n", path, dw, dh, g_panelFrames + 1);
					free(px);
				}
			}
		}
		glMatrixMode(GL_MODELVIEW);  glPopMatrix();
		glMatrixMode(GL_PROJECTION); glPopMatrix();
		glMatrixMode(GL_TEXTURE);    glPopMatrix();
		glMatrixMode(GL_MODELVIEW);
		glPopAttrib();
	}
	SDL_GL_SwapWindow(g_panelWin);
	SDL_GL_MakeCurrent(g_win, g_ctx);
}

extern "C" void bob_panelwin_end(void)
{
	if (!g_panelInPass) return;
	g_panelInPass = 0;
	p_glBindFramebuffer(GL_FRAMEBUFFER, 0);
	bob_main_viewport(0, 0, g_scrW, g_scrH);
	panelwin_present();
	const double ms = 1000.0 * (double)(SDL_GetPerformanceCounter() - g_panelT0) / (double)SDL_GetPerformanceFrequency();
	g_panelFrames++; g_panelMsSum += ms; if (ms > g_panelMsMax) g_panelMsMax = ms;
	if (g_panelTrace && (g_panelFrames % 250) == 0) {
		fprintf(stderr, "[panelwin] %ld panel frames: pass (cockpit draw + present) mean %.2f ms, worst %.2f ms\n",
		        g_panelFrames, g_panelMsSum / g_panelFrames, g_panelMsMax);
		fflush(stderr);
	}
}

static void panelwin_idle_check(void)
{
	if (g_panelWin && g_panelShown && !g_panelInPass && SDL_GetTicks() - g_panelLast > 1000) {
		SDL_HideWindow(g_panelWin); g_panelShown = 0;
	}
}

static int bob_panelwin_event(SDL_Event* e)
{
	if (!g_panelWin) return 0;
	if (e->type == SDL_WINDOWEVENT) {
		if (e->window.windowID == g_panelWinId) {
			if (e->window.event == SDL_WINDOWEVENT_CLOSE) { SDL_HideWindow(g_panelWin); g_panelShown = 0; g_panelDisp = -1;
				fprintf(stderr, "[panelwin] closed by the player -- off for this run\n"); }
			return 1;
		}
		if (e->window.event == SDL_WINDOWEVENT_CLOSE && g_win && e->window.windowID == SDL_GetWindowID(g_win)) e->type = SDL_QUIT;
		return 0;
	}
	if ((e->type == SDL_MOUSEMOTION && e->motion.windowID == g_panelWinId) ||
	    ((e->type == SDL_MOUSEBUTTONDOWN || e->type == SDL_MOUSEBUTTONUP) && e->button.windowID == g_panelWinId) ||
	    (e->type == SDL_MOUSEWHEEL && e->wheel.windowID == g_panelWinId))
		return 1;
	return 0;
}
struct GLClipper  { IDirectDrawClipperVtbl* lpVtbl; HWND hwnd; };
struct GLPalette  { IDirectDrawPaletteVtbl* lpVtbl; PALETTEENTRY ent[256]; };
struct GLVB7      { IDirect3DVertexBuffer7Vtbl* lpVtbl; D3DVERTEXBUFFERDESC d; void* data; };
struct GLDevice7  { IDirect3DDevice7Vtbl* lpVtbl; };
struct GLD3D7     { IDirect3D7Vtbl* lpVtbl; };
struct GLDD7      { IDirectDraw7Vtbl* lpVtbl; HWND hwnd; DWORD coopFlags; int ref; };

static IDirectDrawSurface7Vtbl  g_surfVtbl;
static IDirectDrawClipperVtbl   g_clipVtbl;
static IDirectDrawPaletteVtbl   g_palVtbl;
static IDirect3DVertexBuffer7Vtbl g_vbVtbl;
static IDirect3DDevice7Vtbl     g_devVtbl;
static IDirect3D7Vtbl           g_d3dVtbl;
static IDirectDraw7Vtbl         g_ddVtbl;
static GLDevice7 g_theDevice;
static GLD3D7    g_theD3D;

static ULONG generic_release(void*) { return 0; }
static ULONG generic_addref(void*)  { return 1; }

static GLSurface7* g_allSurf[16384];
static int g_nSurf = 0;
static long g_surfMade=0, g_surfFreed=0, g_glTexMade=0, g_glTexDeleted=0, g_glTexLeakedOnFree=0;
static int g_checkSurf = -1;
static inline int check_surf_on() { if (g_checkSurf<0) g_checkSurf = getenv("BOB_CHECK_SURF")?1:0; return g_checkSurf; }
static void surf_register(GLSurface7* s) {
	if (!check_surf_on()) return;
	for (int i=0;i<g_nSurf;i++) if (!g_allSurf[i]) { g_allSurf[i]=s; return; }
	if (g_nSurf < (int)(sizeof(g_allSurf)/sizeof(g_allSurf[0]))) g_allSurf[g_nSurf++]=s;
}
static void check_surfaces(const char* tag) {
	if (!check_surf_on()) return;
	static int reported = 0; if (reported) return;
	for (int i=0;i<g_nSurf;i++) { GLSurface7* s=g_allSurf[i];
		if (s && s->magic==GLSURF_MAGIC && s->lpVtbl != &g_surfVtbl) {
			reported=1;
			fprintf(stderr,"[checksurf] CORRUPTION first seen at '%s': surf#%d=%p lpVtbl=%p(ours=%p) w=%d h=%d bpp=%d glTex=%u\n",
				tag,i,(void*)s,(void*)s->lpVtbl,(void*)&g_surfVtbl,s->w,s->h,s->bpp,(unsigned)s->glTex);
			void* bt[24]; int nb=backtrace(bt,24); backtrace_symbols_fd(bt,nb,2);
			return;
		}
	}
}

static size_t surf_bytes(int w, int h, int bpp) { return (size_t)w * h * ((bpp+7)/8 ? (bpp+7)/8 : 4); }

static HRESULT SURF_GetSurfaceDesc(IDirectDrawSurface7* This, LPDDSURFACEDESC2 d) {
	GLSurface7* s = (GLSurface7*)This;
	if (d) { *d = s->desc; d->dwWidth = s->w; d->dwHeight = s->h; d->lPitch = s->w * ((s->bpp+7)/8); }
	return DD_OK;
}
static int rtt_readback(GLSurface7* s) {
	if (!s || !s->isRTT || !s->fbo || !s->bits || !load_fbo_funcs()) return 0;
	gl_bind_thread();
	p_glBindFramebuffer(GL_FRAMEBUFFER, s->fbo);
	glReadBuffer(GL_COLOR_ATTACHMENT0);
	glPixelStorei(GL_PACK_ALIGNMENT, 1);
	int bpp=(s->bpp+7)/8, pitch=s->w*bpp;
	unsigned char* tmp=(unsigned char*)malloc((size_t)pitch*s->h);
	if (tmp) {
		if (s->bpp==16) glReadPixels(0,0,s->w,s->h,GL_RGB,GL_UNSIGNED_SHORT_5_6_5,tmp);
		else            glReadPixels(0,0,s->w,s->h,GL_BGRA,GL_UNSIGNED_BYTE,tmp);
		for (int y=0;y<s->h;y++) memcpy((char*)s->bits+(size_t)y*pitch, tmp+(size_t)(s->h-1-y)*pitch, pitch);
		free(tmp);
	}
	p_glBindFramebuffer(GL_FRAMEBUFFER, g_curRT?g_curRT->fbo:panel_main_fbo());
	return 1;
}

static GLSurface7* g_bob_last_rtt = NULL;
extern "C" unsigned char* bob_rtt_read_last(int* pw, int* ph)
{
	GLSurface7* s = g_bob_last_rtt;
	if (!s || !s->fbo || s->w <= 0 || s->h <= 0 || !load_fbo_funcs()) {
		fprintf(stderr, "[pground] dump: no render target (surf=%p fbo=%u)\n", (void*)s, s ? (unsigned)s->fbo : 0u);
		return NULL;
	}
	gl_bind_thread();
	int w = s->w, h = s->h;
	unsigned char* buf = (unsigned char*)malloc((size_t)w * h * 3);
	unsigned char* out = (unsigned char*)malloc((size_t)w * h * 3);
	if (!buf || !out) { free(buf); free(out); return NULL; }
	p_glBindFramebuffer(GL_FRAMEBUFFER, s->fbo);
	glReadBuffer(GL_COLOR_ATTACHMENT0); glPixelStorei(GL_PACK_ALIGNMENT, 1);
	glReadPixels(0, 0, w, h, GL_RGB, GL_UNSIGNED_BYTE, buf);
	p_glBindFramebuffer(GL_FRAMEBUFFER, g_curRT ? g_curRT->fbo : panel_main_fbo());
	for (int y = 0; y < h; y++) memcpy(out + (size_t)y * w * 3, buf + (size_t)(h - 1 - y) * w * 3, (size_t)w * 3);
	free(buf);
	*pw = w; *ph = h;
	return out;
}
static HRESULT SURF_Lock(IDirectDrawSurface7* This, LPRECT, LPDDSURFACEDESC2 d, DWORD, HANDLE) {
	GLSurface7* s = (GLSurface7*)This;
	check_surfaces("Lock-enter");
	if (!s->bits) { s->bytes = surf_bytes(s->w, s->h, s->bpp); s->bits = calloc(1, s->bytes ? s->bytes : 1); }
	if (s->isRTT && s->fbo && s->bits && load_fbo_funcs()) {
		gl_bind_thread();
		p_glBindFramebuffer(GL_FRAMEBUFFER, s->fbo);
		glReadBuffer(GL_COLOR_ATTACHMENT0);
		glPixelStorei(GL_PACK_ALIGNMENT, 1);
		int bpp=(s->bpp+7)/8, pitch=s->w*bpp;
		unsigned char* tmp=(unsigned char*)malloc((size_t)pitch*s->h);
		if (tmp) {
			if (s->bpp==16) glReadPixels(0,0,s->w,s->h,GL_RGB,GL_UNSIGNED_SHORT_5_6_5,tmp);
			else            glReadPixels(0,0,s->w,s->h,GL_BGRA,GL_UNSIGNED_BYTE,tmp);
			for (int y=0;y<s->h;y++) memcpy((char*)s->bits+(size_t)y*pitch, tmp+(size_t)(s->h-1-y)*pitch, pitch);
			free(tmp);
		}
		p_glBindFramebuffer(GL_FRAMEBUFFER, g_curRT?g_curRT->fbo:panel_main_fbo());
		if (getenv("BOB_TRACE_RTT")) { static int n=0; if(n++<20) fprintf(stderr,"[rtt] Lock readback %dx%d surf=%p\n",s->w,s->h,(void*)s); }
		if (getenv("BOB_DUMP_RTT") && s->bits) {
			char path[512]; bob_rtt_dump_path(path,sizeof(path),s);
			int fd=::open(path,O_WRONLY|O_CREAT|O_TRUNC,0644);
			if (fd>=0){ char h[64]; int hn=snprintf(h,sizeof(h),"P6\n%d %d\n255\n",s->w,s->h); if(write(fd,h,hn)<0){}
				const unsigned char* sb=(const unsigned char*)s->bits;
				for (int i=0;i<s->w*s->h;i++){ unsigned char rgb[3];
					if (s->bpp==16){ unsigned v=sb[i*2]|(sb[i*2+1]<<8); rgb[0]=((v>>11)&0x1f)<<3; rgb[1]=((v>>5)&0x3f)<<2; rgb[2]=(v&0x1f)<<3; }
					else { rgb[0]=sb[i*4+2]; rgb[1]=sb[i*4+1]; rgb[2]=sb[i*4]; }
					if(write(fd,rgb,3)<0){} }
				close(fd); }
		}
	}
	if (d) { *d = s->desc; d->dwWidth=s->w; d->dwHeight=s->h; d->lPitch = s->w*((s->bpp+7)/8); d->lpSurface = s->bits; }
	return DD_OK;
}
static HRESULT SURF_Unlock(IDirectDrawSurface7* This, LPRECT) { check_surfaces("Unlock-enter"); ((GLSurface7*)This)->texDirty=1; return DD_OK; }
static HRESULT SURF_GetAttachedSurface(IDirectDrawSurface7* This, LPDDSCAPS2 caps, IDirectDrawSurface7** out) {
	GLSurface7* s = (GLSurface7*)This;
	if (!out) return DDERR_INVALIDPARAMS;
	if (caps && (caps->dwCaps & DDSCAPS_ZBUFFER)) { *out = (IDirectDrawSurface7*)s->zbuf; return s->zbuf?DD_OK:DDERR_NOTFOUND; }
	if (caps && (caps->dwCaps & DDSCAPS_MIPMAP)) {
		if (s->mip) ++s->mip->ref;
		*out = (IDirectDrawSurface7*)s->mip; return s->mip?DD_OK:DDERR_NOTFOUND;
	}
	*out = (IDirectDrawSurface7*)s->back;
	return s->back ? DD_OK : DDERR_NOTFOUND;
}
static HRESULT SURF_AddAttachedSurface(IDirectDrawSurface7* This, IDirectDrawSurface7* a) {
	GLSurface7* s = (GLSurface7*)This; GLSurface7* as = (GLSurface7*)a;
	if (as && (as->desc.ddsCaps.dwCaps & DDSCAPS_ZBUFFER)) s->zbuf = as; else s->back = as;
	return DD_OK;
}
static HRESULT SURF_GetPixelFormat(IDirectDrawSurface7* This, LPDDPIXELFORMAT pf) {
	GLSurface7* s = (GLSurface7*)This; if (pf) *pf = s->desc.ddpfPixelFormat; return DD_OK;
}
static GLuint g_presentTex = 0;
static void present_dbg(const char* path)
{
	{	static const char* at = getenv("BOB_DUMP_AT_MS"); static Uint32 t0 = 0; static int idx = 0;
		if (at && *at) {
			if (!t0 && bob_in_the_3d()) { t0 = SDL_GetTicks(); fprintf(stderr, "[dumpat] clock starts\n"); }
			if (t0) {
				const char* q = at; for (int k = 0; k < idx && q; k++) { q = strchr(q, ','); if (q) q++; }
				if (q && *q && SDL_GetTicks() - t0 >= (Uint32)atol(q)) {
					long ms = atol(q); idx++;
					int w=g_scrW,h=g_scrH; unsigned char* buf=(unsigned char*)malloc((size_t)w*h*3);
					glPixelStorei(GL_PACK_ALIGNMENT, 1); glReadPixels(0,0,w,h,GL_RGB,GL_UNSIGNED_BYTE,buf);
					const char* dpath = getenv("BOB_DUMP_PATH"); if (!dpath||!*dpath) dpath="/tmp/bobframe.ppm";
					char np[1024]; snprintf(np, sizeof(np), "%s.%06ld.ppm", dpath, ms);
					int fd=::open(np,O_WRONLY|O_CREAT|O_TRUNC,0644);
					if (fd>=0){ char hdr[64]; int n=snprintf(hdr,sizeof(hdr),"P6\n%d %d\n255\n",w,h);
						if (write(fd,hdr,n)<0){} for (int y=h-1;y>=0;y--) if(write(fd,buf+(size_t)y*w*3,(size_t)w*3)<0){}
						close(fd); fprintf(stderr,"[dumpat] %ld ms -> %s\n",ms,np); }
					free(buf);
				}
			}
		}
	}
	if (!getenv("BOB_TRACE_PRESENT") && !getenv("BOB_DUMP_FRAME") && !getenv("BOB_DUMP_ON_FIRE") && !getenv("BOB_DUMP_AFTER_KEY")) return;
	static int frames=0; frames++;
	static int seqLeft = 0, seqIdx = 0, seqK = -1;
	if (seqK < 0) { const char* e = getenv("BOB_DUMP_FRAME_COUNT"); seqK = e ? atoi(e) : 0; }
	if (seqLeft > 0) {
		int w=g_scrW,h=g_scrH; unsigned char* buf=(unsigned char*)malloc((size_t)w*h*3);
		glPixelStorei(GL_PACK_ALIGNMENT, 1);
		glReadPixels(0,0,w,h,GL_RGB,GL_UNSIGNED_BYTE,buf);
		const char* dpath = getenv("BOB_DUMP_PATH"); if (!dpath||!*dpath) dpath="/tmp/bobframe.ppm";
		char np[1024]; snprintf(np, sizeof(np), "%s.%03d.ppm", dpath, seqIdx);
		int fd=::open(np,O_WRONLY|O_CREAT|O_TRUNC,0644);
		if (fd>=0){ char hdr[64]; int n=snprintf(hdr,sizeof(hdr),"P6\n%d %d\n255\n",w,h);
			if (write(fd,hdr,n)<0){} for (int y=h-1;y>=0;y--) if(write(fd,buf+(size_t)y*w*3,(size_t)w*3)<0){}
			close(fd); fprintf(stderr,"[present] dumped frame %d (3-D present %ld) to %s\n",frames,g_frameNo,np); }
		free(buf); seqIdx++;
		if (--seqLeft == 0 && getenv("BOB_EXIT_AFTER_DUMP")) { fflush(stderr); _exit(0); }
		return;
	}
	if (getenv("BOB_TRACE_PRESENT") && (frames<=3 || (frames%60)==0)) {
		unsigned char px[3]={0,0,0};
		glReadPixels(g_scrW/2,g_scrH/2,1,1,GL_RGB,GL_UNSIGNED_BYTE,px);
		fprintf(stderr,"[present] frame %d via %s centre rgb=(%d,%d,%d) glErr=%d\n",
			frames,path,px[0],px[1],px[2],(int)glGetError());
	}
	const char* df = getenv("BOB_DUMP_FRAME");
	bool wantDump = (df && frames == atoi(df));
	extern int g_bob_dump_after_key;
	static int s_dumpTag = 0;
	if (g_bob_dump_after_key > 0 && --g_bob_dump_after_key == 0) {
		wantDump = true;
		const char* dk = getenv("BOB_DUMP_AFTER_KEY");
		if (dk && strchr(dk, ',')) {
			int vals[16], nv = 0; const char* q = dk;
			while (q && *q && nv < 16) { vals[nv++] = atoi(q); q = strchr(q, ','); if (q) q++; }
			s_dumpTag++;
			if (s_dumpTag < nv && vals[s_dumpTag] > vals[s_dumpTag-1]) g_bob_dump_after_key = vals[s_dumpTag] - vals[s_dumpTag-1];
		}
	}
	if (getenv("BOB_DUMP_ON_FIRE")) {
		extern int g_bob_shoot_held;
		static int firedump = 0;
		if (g_bob_shoot_held && !firedump && frames > 200) { firedump = 1; wantDump = true;
			fprintf(stderr, "[present] BOB_DUMP_ON_FIRE: trigger held at frame %d\n", frames); }
	}
	if (wantDump && seqK > 0) { seqLeft = seqK; seqIdx = 0; present_dbg(path); return; }
	if (wantDump) {
		int w=g_scrW,h=g_scrH; unsigned char* buf=(unsigned char*)malloc(w*h*3);
		glPixelStorei(GL_PACK_ALIGNMENT, 1);
		glReadPixels(0,0,w,h,GL_RGB,GL_UNSIGNED_BYTE,buf);
		const char* dpath = getenv("BOB_DUMP_PATH"); if (!dpath||!*dpath) dpath="/tmp/bobframe.ppm";
		char tagged[1024];
		if (s_dumpTag > 0) { snprintf(tagged, sizeof(tagged), "%s.%d.ppm", dpath, s_dumpTag); dpath = tagged; }
		int fd=::open(dpath,O_WRONLY|O_CREAT|O_TRUNC,0644);
		if (fd>=0){ char hdr[64]; int n=snprintf(hdr,sizeof(hdr),"P6\n%d %d\n255\n",w,h);
			if (write(fd,hdr,n)<0){} for (int y=h-1;y>=0;y--) if(write(fd,buf+y*w*3,w*3)<0){}
			close(fd); fprintf(stderr,"[present] dumped frame %d to %s (%dx%d) glErr=%d\n",frames,dpath,w,h,(int)glGetError());
			{ extern unsigned long g_texUploadBailed;
			  fprintf(stderr,"[texfail] summary: %lu uploads bailed before creating a texture\n",
			          g_texUploadBailed); } }
		else fprintf(stderr,"[present] dump open failed errno path\n");
		free(buf);
		if (getenv("BOB_EXIT_AFTER_DUMP")) { fflush(stderr); _exit(0); }
	}
}
static void brighten_pass()
{
	const char* b = getenv("BOB_BRIGHT"); if (!b) return;
	int passes = atoi(b); if (passes<=0) return;
	glMatrixMode(GL_PROJECTION); glPushMatrix(); glLoadIdentity(); glOrtho(0,1,0,1,-1,1);
	glMatrixMode(GL_MODELVIEW); glPushMatrix(); glLoadIdentity();
	glDisable(GL_DEPTH_TEST); glDisable(GL_TEXTURE_2D);
	glEnable(GL_BLEND); glBlendFunc(GL_DST_COLOR, GL_ONE);
	glColor3f(1,1,1);
	for (int i=0;i<passes;i++) { glBegin(GL_QUADS);
		glVertex2f(0,0); glVertex2f(1,0); glVertex2f(1,1); glVertex2f(0,1); glEnd(); }
	glDisable(GL_BLEND);
	glMatrixMode(GL_PROJECTION); glPopMatrix(); glMatrixMode(GL_MODELVIEW); glPopMatrix();
}
static void bob_present_pace(void)
{
    static int mode = -1;
    static Uint64 freq = 0, last = 0;
    static double target_ms = 16.667;
    if (mode < 0) {
        mode = 0;
        if (!g_ctx || getenv("BOB_NO_FPSCAP")) return;
        if (SDL_GL_GetSwapInterval() != 1) {
            SDL_DisplayMode dm; double hz = 60.0;
            if (SDL_GetCurrentDisplayMode(0, &dm) == 0 && dm.refresh_rate > 0) hz = (double)dm.refresh_rate;
            target_ms = 1000.0 / hz;
            mode = 1;
            fprintf(stderr, "[vid] no true vsync -> pacing frames in software to %.1f Hz "
                            "(%.2f ms). This limits tearing to one seam per frame; it cannot "
                            "align the swap to scanout the way real vsync does. BOB_NO_FPSCAP=1 disables.\n",
                    hz, target_ms);
            fflush(stderr);
        }
    }
    if (mode != 1) return;
    if (!freq) freq = SDL_GetPerformanceFrequency();
    Uint64 now = SDL_GetPerformanceCounter();
    if (last) {
        double ms = 1000.0 * (double)(now - last) / (double)freq;
        if (ms < target_ms) {
            double left = target_ms - ms;
            if (left > 0.5) SDL_Delay((Uint32)(left));
        }
        now = SDL_GetPerformanceCounter();
    }
    last = now;
}

unsigned g_bob_frames = 0;

static void bob_shot_trigger_maybe(void)
{
    static const char* tp = (const char*)-1;
    if (tp == (const char*)-1) tp = getenv("BOB_SHOT2D_TRIGGER");
    if (!tp || !g_win) return;
    int tfd = ::open(tp, O_RDONLY);
    if (tfd < 0) return;
    char name[128] = "";
    ssize_t nr = ::read(tfd, name, sizeof name - 1);
    name[nr > 0 ? nr : 0] = 0;
    ::close(tfd); ::unlink(tp);
    for (char* c = name; *c; c++) if (*c == '\n' || *c == '/' || *c == ' ') *c = 0;
    if (!name[0]) snprintf(name, sizeof name, "t%u", g_bob_frames);
    int w = 0, h = 0;
    SDL_GL_GetDrawableSize(g_win, &w, &h);
    if (w <= 0 || h <= 0) return;
    unsigned char* px = (unsigned char*)malloc((size_t)w * h * 3);
    if (!px) return;
    glPixelStorei(GL_PACK_ALIGNMENT, 1);
    glReadPixels(0, 0, w, h, GL_RGB, GL_UNSIGNED_BYTE, px);
    const char* base = getenv("BOB_SHOT2D_PATH");
    char path[512];
    snprintf(path, sizeof(path), "%s.%s.ppm", base ? base : "/tmp/bob2d", name);
    int ok = bob_write_ppm(path, px, w, h);
    fprintf(stderr, "[shot2d] trigger -> %s%s (%dx%d)\n", path, ok ? "" : " (WRITE FAILED)", w, h);
    fflush(stderr);
    free(px);
}
static void bob_frame_tick(int site)
{
    if (site != 1) bob_gpuwarn_frame(g_win, site, g_presentGuardLeft > 0);
    bob_shot_trigger_maybe();
	if (g_presentTraceLeft > 0 && g_win) { g_presentTraceLeft--;
		int dw = 0, dh = 0; SDL_GL_GetDrawableSize(g_win, &dw, &dh); GLint vp[4] = {0,0,0,0}; glGetIntegerv(GL_VIEWPORT, vp);
		fprintf(stderr, "[present] site=%d mode=%dx%d drawable=%dx%d viewport=%d,%d %dx%d fullscreen=%d\n", site, g_scrW, g_scrH,
		        dw, dh, vp[0], vp[1], vp[2], vp[3], (SDL_GetWindowFlags(g_win) & SDL_WINDOW_FULLSCREEN_DESKTOP) == SDL_WINDOW_FULLSCREEN_DESKTOP ? 1 : 0); }
    g_bob_frames++;
    bob_present_pace();
    static int on = -1;
    if (on < 0) on = (getenv("BOB_TRACE_FRAMETIME") || getenv("BOB_TRACE_FLICKER")) ? 1 : 0;
    if (!on) return;
    static Uint64 prev = 0, freq = 0;
    static long n = 0, b16 = 0, b33 = 0, b50 = 0, b100 = 0, b200 = 0, bhuge = 0;
    static long persite[8] = {0,0,0,0,0,0,0,0};
    if (site >= 0 && site < 8) persite[site]++;
    { extern long g_bobSceneCount;
      static long prevSc = -1, zeroFrames = 0, sceneHist[10] = {0,0,0,0,0,0,0,0,0,0};
      static int loud = -1;
      if (loud < 0) loud = getenv("BOB_TRACE_FLICKER") ? 1 : 0;
      if (prevSc >= 0) {
          long d = g_bobSceneCount - prevSc; if (d < 0) d = 0;
          sceneHist[d < 9 ? (int)d : 9]++;
          if (d == 0) { zeroFrames++;
              if (loud) { fprintf(stderr, "[flicker] frame %ld presented with ZERO scenes drawn "
                                          "(nothing was rendered into it)  SITE=%d prevSceneCount=%ld caller=%p\n",
                                          n + 1, site, prevSc,
                                          site == 4 ? g_bobGdiPresentCaller : (void*)0); fflush(stderr); } }
      }
      prevSc = g_bobSceneCount;
      g_bobZeroSceneFrames = zeroFrames;
      for (int i = 0; i < 10; i++) g_bobSceneHist[i] = sceneHist[i];
    }
    static double worst[5] = {0,0,0,0,0};
    static double sum = 0.0; static double hist[4096]; static int nh = 0;
    if (!freq) freq = SDL_GetPerformanceFrequency();
    Uint64 now = SDL_GetPerformanceCounter();
    if (prev) {
        double ms = 1000.0 * (double)(now - prev) / (double)freq;
        n++;
        if      (ms < 16.7) b16++;
        else if (ms < 33.4) b33++;
        else if (ms < 50.0) b50++;
        else if (ms < 100.0) b100++;
        else if (ms < 200.0) b200++;
        else bhuge++;
        for (int i = 0; i < 5; i++) if (ms > worst[i]) {
            for (int j = 4; j > i; j--) worst[j] = worst[j-1];
            worst[i] = ms; break;
        }
        sum += ms;
        if (nh < 4096) hist[nh++] = ms;
        if ((n % 600) == 0) {
            fprintf(stderr, "[frametime] n=%ld  <16.7ms=%ld  16-33=%ld  33-50=%ld  50-100=%ld  "
                            "100-200=%ld  >200ms=%ld | worst %.1f %.1f %.1f %.1f %.1f ms\n",
                    n, b16, b33, b50, b100, b200, bhuge,
                    worst[0], worst[1], worst[2], worst[3], worst[4]);
            { double med = 0.0;
              if (nh > 0) {
                  static double tmp[4096]; for (int i = 0; i < nh; i++) tmp[i] = hist[i];
                  for (int i = 1; i < nh; i++) { double k = tmp[i]; int j = i-1;
                      while (j >= 0 && tmp[j] > k) { tmp[j+1] = tmp[j]; j--; } tmp[j+1] = k; }
                  med = tmp[nh/2]; }
              fprintf(stderr, "[frametime] mean=%.2f ms  median=%.2f ms  => %.1f fps\n",
                      sum/(double)n, med, 1000.0/(sum/(double)n)); }
            { extern long g_bobSceneCount; extern long g_bobClearCount; static long prevScene = 0, prevN = 0;
              long ds = g_bobSceneCount - prevScene, dn = n - prevN;
              fprintf(stderr, "[frametime] scenes=%ld presents=%ld  ratio=%.2f scenes/present "
                              "(this interval: %ld scenes / %ld presents)\n",
                      g_bobSceneCount, n, n ? (double)g_bobSceneCount/(double)n : 0.0, ds, dn);
              fprintf(stderr, "[frametime] clears=%ld  ratio=%.2f clears/present  %.2f scenes/clear\n",
                      g_bobClearCount, n ? (double)g_bobClearCount/(double)n : 0.0,
                      g_bobClearCount ? (double)g_bobSceneCount/(double)g_bobClearCount : 0.0);
              prevScene = g_bobSceneCount; prevN = n; }
            fprintf(stderr, "[frametime] scenes-per-frame: 0=%ld 1=%ld 2=%ld 3=%ld 4=%ld 5=%ld "
                            "6=%ld 7=%ld 8=%ld 9+=%ld   (0 = a frame nobody drew -> flash)\n",
                    g_bobSceneHist[0], g_bobSceneHist[1], g_bobSceneHist[2], g_bobSceneHist[3],
                    g_bobSceneHist[4], g_bobSceneHist[5], g_bobSceneHist[6], g_bobSceneHist[7],
                    g_bobSceneHist[8], g_bobSceneHist[9]);
            fprintf(stderr, "[frametime] per-site swaps: 0=%ld 1=%ld 2=%ld 3=%ld 4=%ld 5=%ld\n",
                    persite[0], persite[1], persite[2], persite[3], persite[4], persite[5]);
            fflush(stderr);
        }
    }
    prev = now;
}
static void bob_check_present_rect(const char* where)
{
	if (!g_win) return;
	int _ww = 0, _wh = 0, _dw = 0, _dh = 0;
	SDL_GetWindowSize(g_win, &_ww, &_wh);
	SDL_GL_GetDrawableSize(g_win, &_dw, &_dh);
	if (_ww != g_scrW || _wh != g_scrH || _dw != g_scrW || _dh != g_scrH) {
		if (!getenv("BOB_NO_FIT")) return;
		static int _warned = 0;
		if (_warned < 8) { _warned++;
			fprintf(stderr,"[vid] PRESENT/CLICK RECT MISMATCH in %s: mode=%dx%d window=%dx%d drawable=%dx%d"
			               " -- the canvas is presented into the MODE rect but clicks are mapped"
			               " against the WINDOW rect, so hit-testing is offset (P6/MA-S209b)\n",
			        where, g_scrW,g_scrH,_ww,_wh,_dw,_dh);
			fflush(stderr); }
	}
}

static void bob_persp_frame_end(void);
static void bob_look_frame_end(void);
static void present_surface(GLSurface7* s)
{
	g_frameNo++;
	bob_persp_frame_end();
	bob_look_frame_end();
	check_surfaces("present");
	if (getenv("BOB_TRACE_LIFETIME") && (g_frameNo % 200)==0)
		fprintf(stderr,"[lifetime] frame=%ld surf made=%ld freed=%ld live=%ld | glTex made=%ld del=%ld leaked-on-free=%ld\n",
			g_frameNo,g_surfMade,g_surfFreed,g_surfMade-g_surfFreed,g_glTexMade,g_glTexDeleted,g_glTexLeakedOnFree);
	gl_bind_thread();

	if (g_curRT && load_fbo_funcs()) { p_glBindFramebuffer(GL_FRAMEBUFFER, 0); g_curRT=NULL; bob_main_viewport(0,0,g_scrW,g_scrH); }
	if (g_devRendered) { g_bobLastFrameDraws = g_bobDrawsSincePresent; g_bobDrawsSincePresent = 0; }
	if (g_presentGuardLeft > 0 && g_devRendered && g_presentGuardUntil == 0) g_presentGuardUntil = SDL_GetTicks() + 3000;
	if (g_presentGuardLeft > 0 && g_presentGuardUntil != 0 && SDL_GetTicks() > g_presentGuardUntil) g_presentGuardLeft = 0;
	if (g_devRendered && g_win && g_presentGuardLeft > 0) {
		static int all = -1; if (all < 0) all = getenv("BOB_PRESENT_ALL") ? 1 : 0;
		int dw = 0, dh = 0; SDL_GL_GetDrawableSize(g_win, &dw, &dh); GLint vp[4] = {0,0,0,0}; glGetIntegerv(GL_VIEWPORT, vp);
		unsigned char c[3] = {0,0,0};
		const int noWorld = (g_bobLandSincePresent == 0);
		(void)c;
		(void)noWorld;
		{ int fox, foy, ffw, ffh, fdw, fdh; if (bob_fit_rect(&fox, &foy, &ffw, &ffh, &fdw, &fdh)) { dw = ffw; dh = ffh; } }
		const int bad = (vp[2] != dw || vp[3] != dh) ? 1 : (g_bobLastFrameDraws < 40) ? 3 : 0;
		if (bad && !all) {
			g_devRendered = 0;
			if (getenv("BOB_TRACE_PRESENT")) fprintf(stderr, "[present] held: %s (viewport %dx%d, drawable %dx%d)\n",
				bad == 1 ? "viewport from the previous mode" : "cockpit only (no world drawn)", (int)vp[2], (int)vp[3], dw, dh);
			g_bobLandSincePresent = 0;
			return;
		}
	}
	if (g_devRendered) { g_bobLandSincePresent = 0; }
	if (g_devRendered && g_win && g_pageHidden) bob_video_page_hidden(0);
	if (g_devRendered) { g_devRendered = 0; if (g_win) { bob_clear_fit_bars(); brighten_pass(); bob_gpuwarn_frame(g_win, 1, g_presentGuardLeft > 0); present_dbg("3d-fb"); bob_flash_probe(); bob_shot3d_maybe(); bob_frame_tick(1); SDL_GL_SwapWindow(g_win); } return; }
	if (!g_win || !s || !s->bits || s->w<=0 || s->h<=0) { if (g_win) { present_dbg("3d-fb"); bob_shot3d_maybe(); bob_frame_tick(2); SDL_GL_SwapWindow(g_win); } return; }
	if (!g_presentTex) { glGenTextures(1, &g_presentTex); }
	glBindTexture(GL_TEXTURE_2D, g_presentTex);
	glPixelStorei(GL_UNPACK_ALIGNMENT, 1);
	if (s->bpp == 16)
		glTexImage2D(GL_TEXTURE_2D,0,GL_RGB,s->w,s->h,0,GL_RGB,GL_UNSIGNED_SHORT_5_6_5,s->bits);
	else
		glTexImage2D(GL_TEXTURE_2D,0,GL_RGBA,s->w,s->h,0,GL_BGRA,GL_UNSIGNED_BYTE,s->bits);
	glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_MIN_FILTER,GL_LINEAR);
	glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_MAG_FILTER,GL_LINEAR);

	bob_clear_fit_bars();
	bob_main_viewport(0,0,g_scrW,g_scrH);
	glMatrixMode(GL_PROJECTION); glLoadIdentity(); glOrtho(0,1,0,1,-1,1);
	glMatrixMode(GL_MODELVIEW);  glLoadIdentity();
	glDisable(GL_DEPTH_TEST);
	{
		static int trace = -1, shown = 0;
		if (trace < 0) trace = getenv("BOB_TRACE_PRESENT") ? 1 : 0;
		if (trace && shown < 6) {
			float col[4] = {-1,-1,-1,-1};
			glGetFloatv(GL_CURRENT_COLOR, col);
			GLboolean bl = glIsEnabled(GL_BLEND);
			fprintf(stderr, "[present] before reset: current colour = (%.3f %.3f %.3f %.3f), "
			        "GL_BLEND = %s%s\n", col[0], col[1], col[2], col[3], bl ? "ON" : "off",
			        (col[0]==0.f && col[1]==0.f && col[2]==0.f) ? "   <-- BLACK: this is the bug" : "");
			shown++;
		}
	}
	glColor4ub(255,255,255,255);
	glDisable(GL_BLEND);
	glEnable(GL_TEXTURE_2D);
	glBegin(GL_QUADS);
		glTexCoord2f(0,1); glVertex2f(0,0);
		glTexCoord2f(1,1); glVertex2f(1,0);
		glTexCoord2f(1,0); glVertex2f(1,1);
		glTexCoord2f(0,0); glVertex2f(0,1);
	glEnd();
	glDisable(GL_TEXTURE_2D);
	present_dbg("2d-blit");
	bob_shot3d_maybe(); bob_frame_tick(3); SDL_GL_SwapWindow(g_win);
}

static unsigned* g_gdiFB = NULL; static int g_gdiW = 0, g_gdiH = 0;
int g_uiOffX = 0, g_uiOffY = 0;
static int g_uiExtLastX = 0, g_uiExtLastY = 0;
static int g_uiExtX = 0, g_uiExtY = 0;
static void bob_ui_extent_invalidate(void)
{
    if (getenv("BOB_TRACE_VID") && (g_uiExtLastX || g_uiExtLastY))
        fprintf(stderr, "[centre] mode changed -- dropping stale content extent %dx%d "
                        "(offset was %d,%d)\n", g_uiExtLastX, g_uiExtLastY, g_uiOffX, g_uiOffY);
    g_uiExtLastX = g_uiExtLastY = 0;
    g_uiExtX = g_uiExtY = 0;
    g_uiOffX = g_uiOffY = 0;
}
static int bob_centre_ui(void) {
    static int on = -1;
    if (bob_pane_modal) return 0;
    if (on < 0) on = (getenv("BOB_NO_CENTRE_UI") || getenv("BOB_SCALE_UI")) ? 0 : 1;
    if (bob_autoscale_ui() && g_uiOverflow) return 0;
    return on;
}
extern "C" void bob_ui_centre_offset(int* x, int* y) { if (x) *x = g_uiOffX; if (y) *y = g_uiOffY; }
extern "C" unsigned* bob_gdi_dc_bits(int* w, int* h) {
	ensure_window(g_scrW, g_scrH);
	if (!g_gdiFB || g_gdiW != g_scrW || g_gdiH != g_scrH) {
		free(g_gdiFB); g_gdiW = g_scrW; g_gdiH = g_scrH;
		g_gdiFB = (unsigned*)calloc((size_t)g_gdiW * g_gdiH, 4);
	}
	if (w) *w = g_gdiW; if (h) *h = g_gdiH;
	return g_gdiFB;
}
extern "C" void bob_blit_selftest(void);
extern "C" int bob_gdi_rect_content(int x, int y, int w, int h) {
	if (!g_gdiFB) return -1;
	if (x < 0 || y < 0 || w <= 0 || h <= 0 || x + w > g_gdiW || y + h > g_gdiH) return -2;
	unsigned best = 0; int bestn = 0;
	for (int pass = 0; pass < 2; pass++) {
		int n = 0;
		for (int j = 0; j < h; j++) for (int i = 0; i < w; i++) {
			unsigned px = g_gdiFB[(size_t)(y + j) * g_gdiW + (x + i)] & 0xFFFFFF;
			if (pass == 0) { if (px == (g_gdiFB[(size_t)y * g_gdiW + x] & 0xFFFFFF)) n++; }
			else if (px != best) n++;
		}
		if (pass == 0) { best = g_gdiFB[(size_t)y * g_gdiW + x] & 0xFFFFFF; bestn = n; }
		else return n;
	}
	return bestn;
}
extern "C" int bob_gdi_dump_to(const char* path) {
	if (!g_gdiFB) return -1;
	int nz=0; for (size_t i=0;i<(size_t)g_gdiW*g_gdiH;i++) if (g_gdiFB[i]&0xFFFFFF) nz++;
	int fd=::open(path,O_WRONLY|O_CREAT|O_TRUNC,0644);
	if(fd>=0){ char h[64]; int n=snprintf(h,sizeof(h),"P6\n%d %d\n255\n",g_gdiW,g_gdiH); if(write(fd,h,n)<0){}
		for(size_t i=0;i<(size_t)g_gdiW*g_gdiH;i++){ unsigned p=g_gdiFB[i]; unsigned char rgb[3]={(unsigned char)(p>>16),(unsigned char)(p>>8),(unsigned char)p}; if(write(fd,rgb,3)<0){} }
		close(fd); fprintf(stderr,"[gdi] one-shot framebuffer %dx%d nonblack=%d/%lu -> %s\n",g_gdiW,g_gdiH,nz,(unsigned long)((size_t)g_gdiW*g_gdiH),path); }
	return nz;
}

void* g_bobGdiPresentCaller = 0;

extern "C" { int g_bob_start_hold = 0; long g_bob_start_held_presents = 0; }
extern "C" { int g_bob_mp_hold = 0; }

extern "C" { int g_bob_present_kind = 0; const char* g_bob_present_what = 0; long g_bob_original_blocked = 0, g_bob_original_shown = 0; }
extern "C" const char* bob_fp_page_name(void);
extern "C" int bob_original_seen(const char* what)
{
	static std::set<std::string> said_b, said_s;
	if (!bob_plain_only()) return 0;
	if (!what || !*what) what = "a game page";
	if (!getenv("BOB_PLAIN_GUARD_OFF")) {
		g_bob_original_blocked++;
		if (said_b.insert(what).second) { fprintf(stderr, "[screens] ORIGINAL_SCREEN_BLOCKED %s: not drawn (plain screens only)\n", what); fflush(stderr); }
		return 1;
	}
	g_bob_original_shown++;
	if (said_s.insert(what).second) { fprintf(stderr, "[screens] ORIGINAL_SCREEN_SHOWN %s\n", what); fflush(stderr); }
	return 0;
}
extern "C" void bob_gdi_present(void) {
	if (g_bob_start_hold || g_bob_mp_hold) { g_bob_start_held_presents++; g_bob_present_kind = 0; g_bob_present_what = 0; return; }
	{
		const int kind = g_bob_present_kind; const char* what = g_bob_present_what;
		g_bob_present_kind = 0; g_bob_present_what = 0;
		if (bob_plain_only()) {
			if (kind == 0 && bob_original_seen(what ? what : bob_fp_page_name())) { bob_video_page_hidden(1); return; }
			if (kind == 0 && g_pageHidden) bob_video_page_hidden(0);
			if (kind == 1 && g_pageHidden) bob_video_page_hidden(0);
		}
	}
	panelwin_idle_check();
	g_bobGdiPresentCaller = __builtin_return_address(0);
	bob_check_present_rect("bob_gdi_present");
	if (getenv("BOB_BLIT_TEST")) bob_blit_selftest();
	if (g_gdiFB && getenv("BOB_DUMP_GDI")) {
		int nz=0; for (size_t i=0;i<(size_t)g_gdiW*g_gdiH;i++) if (g_gdiFB[i]&0xFFFFFF) nz++;
		char gpath[512]; { const char* home=getenv("HOME"); snprintf(gpath,sizeof gpath,"%s/bob-gates/gdi/bobgdi.ppm", (home&&*home)?home:"."); }
		char gtmp[540]; snprintf(gtmp,sizeof gtmp,"%s.tmp",gpath);
		int fd=::open(gtmp,O_WRONLY|O_CREAT|O_TRUNC,0644);
		if(fd>=0){ char h[64]; int n=snprintf(h,sizeof(h),"P6\n%d %d\n255\n",g_gdiW,g_gdiH); if(write(fd,h,n)<0){}
			for(size_t i=0;i<(size_t)g_gdiW*g_gdiH;i++){ unsigned p=g_gdiFB[i]; unsigned char rgb[3]={(unsigned char)(p>>16),(unsigned char)(p>>8),(unsigned char)p}; if(write(fd,rgb,3)<0){} }
			close(fd); rename(gtmp,gpath); fprintf(stderr,"[gdi] framebuffer %dx%d nonblack=%d/%lu -> %s\n",g_gdiW,g_gdiH,nz,(unsigned long)((size_t)g_gdiW*g_gdiH),gpath); }
	}
	if (!g_win || !g_gdiFB) return;
	gl_bind_thread();
	if (!g_presentTex) glGenTextures(1, &g_presentTex);
	glBindTexture(GL_TEXTURE_2D, g_presentTex);
	glPixelStorei(GL_UNPACK_ALIGNMENT, 1);
	glTexImage2D(GL_TEXTURE_2D,0,GL_RGBA,g_gdiW,g_gdiH,0,GL_BGRA,GL_UNSIGNED_BYTE,g_gdiFB);
	glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_MIN_FILTER,GL_LINEAR);
	glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_MAG_FILTER,GL_LINEAR);
	{
		int fox, foy, ffw, ffh, fdw, fdh;
		if (bob_fit_rect(&fox, &foy, &ffw, &ffh, &fdw, &fdh)) {
			glViewport(0, 0, fdw, fdh); glDisable(GL_SCISSOR_TEST);
			glClearColor(0, 0, 0, 1); glClear(GL_COLOR_BUFFER_BIT);
			glViewport(fox, foy, ffw, ffh);
		} else glViewport(0,0,g_scrW,g_scrH);
	}
	glMatrixMode(GL_PROJECTION); glPushMatrix(); glLoadIdentity(); glOrtho(0,1,0,1,-1,1);
	glMatrixMode(GL_MODELVIEW);  glPushMatrix(); glLoadIdentity();
	glDisable(GL_DEPTH_TEST); glDisable(GL_BLEND); glEnable(GL_TEXTURE_2D); glColor3f(1,1,1);
	{
		int ex = (g_uiExtX > 0) ? g_uiExtX : g_uiExtLastX;
		int ey = (g_uiExtY > 0) ? g_uiExtY : g_uiExtLastY;
		int over = (ex > 0 && ey > 0 && g_scrW > 0 && g_scrH > 0 &&
		            (ex > g_scrW || ey > g_scrH)) ? 1 : 0;
		if (bob_autoscale_ui()) {
			static int armed = 0;
			if (!armed) {
				armed = 1;
				fprintf(stderr, "[autoscale] ARMED: content %dx%d window %dx%d (overflow=%d)\n",
				        ex, ey, g_scrW, g_scrH, over);
				fflush(stderr);
			}
		}
		if (over != g_uiOverflow && bob_autoscale_ui()) {
			fprintf(stderr, "[autoscale] content %dx%d vs window %dx%d -> %s\n",
			        ex, ey, g_scrW, g_scrH, over ? "SCALE (does not fit)" : "centre (fits)");
			fflush(stderr);
		}
		g_uiOverflow = over;
	}
	if (bob_scale_ui()) {
		int ex = (g_uiExtX > 0) ? g_uiExtX : g_uiExtLastX;
		int ey = (g_uiExtY > 0) ? g_uiExtY : g_uiExtLastY;
		if (ex > 0 && ey > 0 && g_scrW > 0 && g_scrH > 0) {
			float sx = (float)g_scrW / (float)ex, sy = (float)g_scrH / (float)ey;
			float sc = sx < sy ? sx : sy;
			if (sc < 1.0f && !(bob_autoscale_ui() && g_uiOverflow)) sc = 1.0f;
			int dw = (int)(ex * sc + 0.5f), dh = (int)(ey * sc + 0.5f);
			int ox = (g_scrW > dw) ? (g_scrW - dw) / 2 : 0;
			int oy = (g_scrH > dh) ? (g_scrH - dh) / 2 : 0;
			if (sc != g_uiScale || ox != g_uiScaleOffX || oy != g_uiScaleOffY) {
				g_uiScale = sc; g_uiScaleOffX = ox; g_uiScaleOffY = oy;
				fprintf(stderr, "[scale] UI content %dx%d -> %dx%d (x%.3f) at (%d,%d) in %dx%d\n",
				        ex, ey, dw, dh, sc, ox, oy, g_scrW, g_scrH);
				fflush(stderr);
			}
			g_uiExtLastX = ex; g_uiExtLastY = ey;
		}
	}
	if (bob_centre_ui()) {
		int ex = (g_uiExtX > 0) ? g_uiExtX : g_uiExtLastX;
		int ey = (g_uiExtY > 0) ? g_uiExtY : g_uiExtLastY;
		int ox = (ex > 0 && g_scrW > ex) ? (g_scrW - ex) / 2 : 0;
		int oy = (ey > 0 && g_scrH > ey) ? (g_scrH - ey) / 2 : 0;
		if (ox != g_uiOffX || oy != g_uiOffY) {
			g_uiOffX = ox; g_uiOffY = oy;
			fprintf(stderr, "[centre] UI content %dx%d in window %dx%d -> offset (%d,%d)\n",
			        ex, ey, g_scrW, g_scrH, ox, oy);
			fflush(stderr);
		}
		if (ex > 0 && ey > 0) { g_uiExtLastX = ex; g_uiExtLastY = ey; }
	}
	float vx0=0.f, vy0=0.f, vx1=1.f, vy1=1.f, tu1=1.f, tv1=1.f;
	if (bob_scale_ui() && g_uiExtLastX > 0 && g_uiExtLastY > 0 &&
	    g_uiExtLastX <= g_gdiW && g_uiExtLastY <= g_gdiH && g_scrW > 0 && g_scrH > 0) {
		tu1 = (float)g_uiExtLastX / (float)g_gdiW;
		tv1 = (float)g_uiExtLastY / (float)g_gdiH;
		float dw = g_uiExtLastX * g_uiScale, dh = g_uiExtLastY * g_uiScale;
		vx0 = (float)g_uiScaleOffX / (float)g_scrW;
		vy0 = (float)g_uiScaleOffY / (float)g_scrH;
		vx1 = ((float)g_uiScaleOffX + dw) / (float)g_scrW;
		vy1 = ((float)g_uiScaleOffY + dh) / (float)g_scrH;
	} else if (bob_centre_ui() && g_uiOffX >= 0 && g_uiExtLastX > 0 && g_uiExtLastY > 0 &&
	    g_uiExtLastX <= g_gdiW && g_uiExtLastY <= g_gdiH && g_scrW > 0 && g_scrH > 0) {
		tu1 = (float)g_uiExtLastX / (float)g_gdiW;
		tv1 = (float)g_uiExtLastY / (float)g_gdiH;
		vx0 = (float)g_uiOffX / (float)g_scrW;
		vy0 = (float)g_uiOffY / (float)g_scrH;
		vx1 = (float)(g_uiOffX + g_uiExtLastX) / (float)g_scrW;
		vy1 = (float)(g_uiOffY + g_uiExtLastY) / (float)g_scrH;
	}
	glBegin(GL_QUADS);
		glTexCoord2f(0,  tv1); glVertex2f(vx0,vy0); glTexCoord2f(tu1,tv1); glVertex2f(vx1,vy0);
		glTexCoord2f(tu1,0  ); glVertex2f(vx1,vy1); glTexCoord2f(0,  0  ); glVertex2f(vx0,vy1);
	glEnd();
	glDisable(GL_TEXTURE_2D);
	glMatrixMode(GL_PROJECTION); glPopMatrix(); glMatrixMode(GL_MODELVIEW); glPopMatrix();
	if (bob_centre_ui() || bob_scale_ui()) { g_uiExtX = 0; g_uiExtY = 0; }
	if (bob_gl_overlay_cb) { int fox, foy, ffw, ffh, fdw, fdh; bob_fit_rect(&fox, &foy, &ffw, &ffh, &fdw, &fdh); bob_gl_overlay_cb(fox, foy, ffw, ffh); }
	bob_shot2d_maybe();
	bob_shot3d_maybe(); bob_frame_tick(4); SDL_GL_SwapWindow(g_win);
}
static int g_sdibOrgX = 0, g_sdibOrgY = 0;
extern "C" int bob_enum_display_mode(unsigned idx, int* w, int* h, int* bpp, int* hz)
{
	if (!SDL_WasInit(SDL_INIT_VIDEO)) return 0;
	int disp = 0;
	if (g_win) { int d = SDL_GetWindowDisplayIndex(g_win); if (d >= 0) disp = d; }
	int n = SDL_GetNumDisplayModes(disp);
	if (idx == (unsigned)-1 || idx == (unsigned)-2) {
		SDL_DisplayMode cur;
		if (SDL_GetCurrentDisplayMode(disp, &cur) != 0 &&
		    SDL_GetDesktopDisplayMode(disp, &cur) != 0) return 0;
		if (w)   *w = cur.w;
		if (h)   *h = cur.h;
		if (bpp) *bpp = SDL_BITSPERPIXEL(cur.format);
		if (hz)  *hz = cur.refresh_rate;
		return 1;
	}
	if (n <= 0 || (int)idx < 0 || (int)idx >= n) return 0;
	SDL_DisplayMode m;
	if (SDL_GetDisplayMode(disp, n - 1 - (int)idx, &m) != 0) return 0;
	if (w)   *w = m.w;
	if (h)   *h = m.h;
	if (bpp) *bpp = SDL_BITSPERPIXEL(m.format);
	if (hz)  *hz = m.refresh_rate;
	return 1;
}

extern "C" void bob_gdi_setdibits_origin(int x, int y) { g_sdibOrgX = x; g_sdibOrgY = y; }
extern "C" void bob_gdi_get_setdibits_origin(int* x, int* y) { if (x) *x = g_sdibOrgX; if (y) *y = g_sdibOrgY; }
static int g_sdibClipX0 = 0, g_sdibClipY0 = 0, g_sdibClipX1 = 0, g_sdibClipY1 = 0;
extern "C" void bob_gdi_setdibits_clip(int x0, int y0, int x1, int y1) {
	g_sdibClipX0 = x0; g_sdibClipY0 = y0; g_sdibClipX1 = x1; g_sdibClipY1 = y1;
}
extern "C" void bob_gdi_get_setdibits_clip(int* x0, int* y0, int* x1, int* y1) {
	if (x0) *x0 = g_sdibClipX0; if (y0) *y0 = g_sdibClipY0;
	if (x1) *x1 = g_sdibClipX1; if (y1) *y1 = g_sdibClipY1;
}
extern "C" int bob_gdi_setdibits(int xDest, int yDest, int , int , unsigned numScan,
                                 const void* bits, const void* bmi) {
	xDest += g_sdibOrgX; yDest += g_sdibOrgY;
	int fbw, fbh; unsigned* fb = bob_gdi_dc_bits(&fbw, &fbh);
	if (!fb || !bits || !bmi) return 0;
	if (bob_centre_ui() || bob_scale_ui()) {
		int _bw = *(const int*)((const unsigned char*)bmi + 4);
		int _bh = *(const int*)((const unsigned char*)bmi + 8); if (_bh < 0) _bh = -_bh;
		if (xDest + _bw > g_uiExtX) g_uiExtX = xDest + _bw;
		if (yDest + _bh > g_uiExtY) g_uiExtY = yDest + _bh;
	}
	const unsigned char* hdr = (const unsigned char*)bmi;
	unsigned biSize = *(const unsigned*)(hdr);
	int   biWidth   = *(const int*)(hdr+4);
	int   biHeight  = *(const int*)(hdr+8);
	int   biBitCount= *(const short*)(hdr+14);
	int absH = biHeight<0 ? -biHeight : biHeight;
	int topDown = biHeight<0;
	unsigned biComp = biSize>=20 ? *(const unsigned*)(hdr+16) : 0;
	const unsigned char* pal = hdr + biSize;
	const unsigned char* src = (const unsigned char*)bits;
	int srcPitch;
	if      (biBitCount==8)  srcPitch = (biWidth + 3) & ~3;
	else if (biBitCount==24) srcPitch = (biWidth*3 + 3) & ~3;
	else if (biBitCount==32) srcPitch = biWidth*4;
	else return 0;
	int avail = (int)numScan; if (avail>absH) avail=absH;
	if (biComp==1 && biBitCount==8 && biWidth>0 && absH>0) {
		static unsigned char* rle=NULL; static size_t rlecap=0;
		size_t need=(size_t)biWidth*absH;
		if (rlecap<need) { free(rle); rle=(unsigned char*)malloc(need); rlecap=rle?need:0; }
		if (rle) {
			memset(rle, 0, need);
			unsigned sizeImage = biSize>=24 ? *(const unsigned*)(hdr+20) : 0;
			const unsigned char* p = src;
			const unsigned char* pend = src + (sizeImage ? sizeImage : need*2);
			int x=0, row=0;
			while (p+1 < pend && row < absH) {
				unsigned char cnt=*p++;
				if (cnt) {
					unsigned char v=*p++;
					while (cnt-- && x<biWidth) rle[(size_t)row*biWidth + x++]=v;
				} else {
					unsigned char sec=*p++;
					if (sec==0) { x=0; row++; }
					else if (sec==1) break;
					else if (sec==2) { if (p+1<pend) { x+=*p++; row+=*p++; } }
					else {
						for (int i=0;i<sec;i++){ if(p>=pend) break; unsigned char v=*p++;
							if (x<biWidth && row<absH) rle[(size_t)row*biWidth + x++]=v; }
						if (sec & 1) p++;
					}
				}
			}
			src = rle; srcPitch = biWidth; topDown = 0; avail = absH;
		}
	}
	const int clipOn = g_sdibClipX1 > g_sdibClipX0 && g_sdibClipY1 > g_sdibClipY0;
	for (int imgY=0; imgY<absH; imgY++) {
		int srcRow = topDown ? imgY : (absH-1-imgY);
		if (srcRow >= avail) continue;
		int dy = yDest + imgY; if (dy<0 || dy>=fbh) continue;
		if (clipOn && (dy < g_sdibClipY0 || dy >= g_sdibClipY1)) continue;
		const unsigned char* srow = src + (size_t)srcRow*srcPitch;
		unsigned* drow = fb + (size_t)dy*fbw;
		for (int x=0; x<biWidth; x++) {
			int dx = xDest + x; if (dx<0||dx>=fbw) continue;
			if (clipOn && (dx < g_sdibClipX0 || dx >= g_sdibClipX1)) continue;
			unsigned b,g,r;
			if (biBitCount==8)  { const unsigned char* e=pal+(size_t)srow[x]*4; b=e[0]; g=e[1]; r=e[2]; }
			else if (biBitCount==24){ const unsigned char* p=srow+x*3; b=p[0]; g=p[1]; r=p[2]; }
			else                { const unsigned char* p=srow+x*4; b=p[0]; g=p[1]; r=p[2]; }
			drow[dx] = 0xFF000000u | (r<<16) | (g<<8) | b;
		}
	}
	return avail;
}

static void surf_alloc_bits(GLSurface7* s) {
	if (s && !s->bits && s->w>0 && s->h>0) { s->bytes = surf_bytes(s->w, s->h, s->bpp); s->bits = calloc(1, s->bytes?s->bytes:1); }
}
static HRESULT SURF_BltFast(IDirectDrawSurface7* This, DWORD dx, DWORD dy, IDirectDrawSurface7* src, LPRECT srcRect, DWORD) {
	GLSurface7* d=(GLSurface7*)This; GLSurface7* s=(GLSurface7*)src;
	if (!d || !s) return DD_OK;
	check_surfaces("BltFast-enter");
	surf_alloc_bits(s); surf_alloc_bits(d);
	if (!s->bits || !d->bits || d->bpp!=s->bpp) { if(d) d->texDirty=1; return DD_OK; }
	int bpp=(s->bpp+7)/8;
	int sx0=0, sy0=0, sw=s->w, sh=s->h;
	if (srcRect) { sx0=srcRect->left; sy0=srcRect->top; sw=srcRect->right-srcRect->left; sh=srcRect->bottom-srcRect->top; }
	for (int y=0;y<sh;y++) {
		int dyy=(int)dy+y, syy=sy0+y;
		if (dyy<0||dyy>=d->h||syy<0||syy>=s->h) continue;
		int cw=sw, cdx=(int)dx;
		if (cdx+cw>d->w) cw=d->w-cdx;
		if (cdx<0 || cw<=0 || sx0<0 || sx0+cw>s->w) continue;
		memcpy((char*)d->bits+((size_t)dyy*d->w+cdx)*bpp, (char*)s->bits+((size_t)syy*s->w+sx0)*bpp, (size_t)cw*bpp);
	}
	d->texDirty=1;
	return DD_OK;
}
static HRESULT SURF_Blt(IDirectDrawSurface7* This, LPRECT, IDirectDrawSurface7* src, LPRECT, DWORD flags, LPDDBLTFX fx) {
	GLSurface7* d=(GLSurface7*)This;
	if (!d) { pump_events(); return DD_OK; }
	check_surfaces("Blt-enter");
	surf_alloc_bits(d);
	if ((flags & DDBLT_COLORFILL) && d->bits) {
		int bpp=(d->bpp+7)/8; size_t n=(size_t)d->w*d->h;
		if (bpp==2) { unsigned short v=(unsigned short)(fx?fx->dwFillColor:0), *p=(unsigned short*)d->bits; for(size_t i=0;i<n;i++)p[i]=v; }
		else if (bpp==4) { unsigned int v=(fx?fx->dwFillColor:0), *p=(unsigned int*)d->bits; for(size_t i=0;i<n;i++)p[i]=v; }
		else memset(d->bits,0,n*bpp);
		d->texDirty=1; pump_events(); return DD_OK;
	}
	if (src) {
		GLSurface7* s=(GLSurface7*)src; surf_alloc_bits(s);
		if (getenv("BOB_TRACE_BLTSKIP") && !(s->bits && d->bits && d->bpp==s->bpp)) {
			static long nskip = 0;
			if (++nskip % 500 == 1)
				fprintf(stderr, "[bltskip] #%ld dst %dx%d bpp%d  src %dx%d bpp%d  (dstBits=%d srcBits=%d)\n",
					nskip, d->w, d->h, d->bpp, s->w, s->h, s->bpp, d->bits?1:0, s->bits?1:0);
		}
		if (s->bits && d->bits && d->bpp==s->bpp) {
			int bpp=(s->bpp+7)/8;
			if (d->w==s->w && d->h==s->h) memcpy(d->bits,s->bits,(size_t)d->w*d->h*bpp);
			else for (int y=0;y<d->h;y++){ int sy=s->h?y*s->h/d->h:0; for(int x=0;x<d->w;x++){ int sx=s->w?x*s->w/d->w:0;
				memcpy((char*)d->bits+((size_t)y*d->w+x)*bpp,(char*)s->bits+((size_t)sy*s->w+sx)*bpp,bpp);} }
		}
		d->texDirty=1;
	}
	pump_events();
	return DD_OK;
}
static HRESULT SURF_Flip(IDirectDrawSurface7* This, IDirectDrawSurface7*, DWORD) {
	GLSurface7* s = (GLSurface7*)This;
	present_surface(s->back ? s->back : s);
	pump_events();
	return DD_OK;
}

extern "C" int bob_video_smoketest(void)
{
	ensure_window(800, 600);
	if (!g_win) { fprintf(stderr, "[vid] smoketest: no window\n"); return 0; }
	int w=800,h=600;
	static unsigned short px[800*600];
	for (int y=0;y<h;y++) for (int x=0;x<w;x++) {
		int r=(x*31/w), g=(y*63/h), b=((x+y)*31/(w+h));
		px[y*w+x] = (unsigned short)((r<<11)|(g<<5)|b);
	}
	GLSurface7 s; memset(&s,0,sizeof(s)); s.w=w; s.h=h; s.bpp=16; s.bits=px;
	for (int f=0; f<120; f++) { present_surface(&s); pump_events(); SDL_Delay(16); }
	unsigned char mid[3]={0,0,0};
	glReadPixels(w/2,h/2,1,1,GL_RGB,GL_UNSIGNED_BYTE,mid);
	fprintf(stderr,"[vid] smoketest presented; centre pixel rgb=(%d,%d,%d) glErr=%d\n",
		mid[0],mid[1],mid[2],(int)glGetError());
	return 1;
}
static HRESULT SURF_SetPalette(IDirectDrawSurface7*, LPDIRECTDRAWPALETTE) { return DD_OK; }
static HRESULT SURF_SetColorKey(IDirectDrawSurface7* This, DWORD flags, LPDDCOLORKEY ck) {
	GLSurface7* s=(GLSurface7*)This; if(!s) return DD_OK;
	if ((flags & 0x4) && ck) { s->ckeyOn=1; s->ckeyLow=ck->dwColorSpaceLowValue; s->ckeyHigh=ck->dwColorSpaceHighValue;
		s->texDirty=1;
		if (getenv("BOB_TRACE_CKEY")) { static int n=0; if(n++<12)
			fprintf(stderr,"[ckey] surf %dx%d bpp%d key=0x%x..0x%x\n",s->w,s->h,s->bpp,(unsigned)s->ckeyLow,(unsigned)s->ckeyHigh); } }
	return DD_OK;
}
static HRESULT SURF_GetColorKey(IDirectDrawSurface7* This, DWORD, LPDDCOLORKEY ck) {
	GLSurface7* s=(GLSurface7*)This; if(s&&ck){ ck->dwColorSpaceLowValue=s->ckeyLow; ck->dwColorSpaceHighValue=s->ckeyHigh; } return DD_OK;
}
static HRESULT SURF_SetClipper(IDirectDrawSurface7*, LPDIRECTDRAWCLIPPER) { return DD_OK; }
static HRESULT SURF_IsLost(IDirectDrawSurface7*) { return DD_OK; }
static HRESULT SURF_Restore(IDirectDrawSurface7*) { return DD_OK; }
static HRESULT SURF_GetDC(IDirectDrawSurface7*, HDC* p) { if (p) *p = (HDC)0; return DD_OK; }
static HRESULT SURF_ReleaseDC(IDirectDrawSurface7*, HDC) { return DD_OK; }
static HRESULT SURF_PageLock(IDirectDrawSurface7*, DWORD) { return DD_OK; }
static HRESULT SURF_PageUnlock(IDirectDrawSurface7*, DWORD) { return DD_OK; }
static const GUID BOB_IID_GammaControl =
  {0x69C11C3E,0xB46B,0x11D1,{0xAD,0x7A,0,0xC0,0x4F,0xC2,0x9B,0x4E}};
static HRESULT SURF_QueryInterface(IDirectDrawSurface7* This, REFIID riid, void** ppv) {
	if (riid == BOB_IID_GammaControl) { if (ppv) *ppv = NULL; return E_NOINTERFACE; }
	if (ppv) *ppv = This; return DD_OK;
}
static ULONG   SURF_AddRef(IDirectDrawSurface7* This) { GLSurface7* s=(GLSurface7*)This; return (ULONG)++s->ref; }
static void bob_unbind_devtex(GLSurface7* s);
static ULONG   SURF_Release(IDirectDrawSurface7* This) {
	GLSurface7* s=(GLSurface7*)This;
	if (--s->ref > 0) return (ULONG)s->ref;
	bob_unbind_devtex(s);
	bob_psky_surface_gone(s);
	for (int i=0;i<g_nSurf;i++) if (g_allSurf[i]==s) { g_allSurf[i]=NULL; break; }
	g_surfFreed++;
	if (s->glTex) {
		if (g_ctx && (unsigned long)SDL_ThreadID()==g_glOwner) { glDeleteTextures(1,&s->glTex); g_glTexDeleted++; }
		else g_glTexLeakedOnFree++;
	}
	for (GLSurface7* m=s->mip; m; ) {
		GLSurface7* next=m->mip;
		for (int i=0;i<g_nSurf;i++) if (g_allSurf[i]==m) { g_allSurf[i]=NULL; break; }
		if (m->glTex && g_ctx && (unsigned long)SDL_ThreadID()==g_glOwner) { glDeleteTextures(1,&m->glTex); g_glTexDeleted++; }
		if (m->bits) free(m->bits);
		free(m);
		m=next;
	}
	if (s->bits) free(s->bits);
	free(s);
	return 0;
}
static HRESULT SURF_GetCaps(IDirectDrawSurface7* This, LPDDSCAPS2 c) { GLSurface7* s=(GLSurface7*)This; if(c)*c=s->desc.ddsCaps; return DD_OK; }

static GLSurface7* make_surface(const DDSURFACEDESC2* in, int defW, int defH)
{
	GLSurface7* s = (GLSurface7*)calloc(1, sizeof(GLSurface7));
	s->lpVtbl = &g_surfVtbl;
	s->magic = GLSURF_MAGIC;
	s->ref = 1;
	g_surfMade++;
	surf_register(s);
	if (in) s->desc = *in;
	s->desc.dwSize = sizeof(DDSURFACEDESC2);
	s->w = (in && (in->dwFlags & DDSD_WIDTH)  && in->dwWidth)  ? (int)in->dwWidth  : defW;
	s->h = (in && (in->dwFlags & DDSD_HEIGHT) && in->dwHeight) ? (int)in->dwHeight : defH;
	s->bpp = (in && (in->dwFlags & DDSD_PIXELFORMAT) && in->ddpfPixelFormat.dwRGBBitCount)
	          ? (int)in->ddpfPixelFormat.dwRGBBitCount : 16;
	VLOG("CreateSurface %dx%d bpp%d caps=%08x\n", s->w, s->h, s->bpp,
	     in?(unsigned)in->ddsCaps.dwCaps:0);
	if (in && (in->ddsCaps.dwCaps & DDSCAPS_MIPMAP) && (in->ddsCaps.dwCaps & DDSCAPS_COMPLEX)) {
		int levels = (in->dwFlags & DDSD_MIPMAPCOUNT) && in->dwMipMapCount>0 ? (int)in->dwMipMapCount : 0;
		GLSurface7* cur = s; int w=s->w, h=s->h;
		for (int lvl=1; (levels?lvl<levels:(w>1||h>1)) && lvl<16; lvl++) {
			w=(w>1)?w>>1:1; h=(h>1)?h>>1:1;
			DDSURFACEDESC2 md = s->desc;
			md.dwFlags = DDSD_WIDTH|DDSD_HEIGHT|DDSD_PIXELFORMAT|DDSD_CAPS;
			md.dwWidth=w; md.dwHeight=h;
			md.ddsCaps.dwCaps = DDSCAPS_TEXTURE|DDSCAPS_MIPMAP;
			GLSurface7* sub = make_surface(&md, w, h);
			sub->isMip = 1;
			cur->mip = sub; cur = sub;
		}
	}
	return s;
}

static HRESULT DD_CreateSurface(IDirectDraw7*, LPDDSURFACEDESC2 d, IDirectDrawSurface7** out, IUnknown*) {
	if (!out) return DDERR_INVALIDPARAMS;
	check_surfaces("CreateSurface");
	if (d && (d->ddsCaps.dwCaps & DDSCAPS_TEXTURE) && (d->ddsCaps.dwCaps & DDSCAPS_3DDEVICE)) {
		if (getenv("BOB_NO_FBO_RTT")) {
			if (getenv("BOB_TRACE_RTT")) fprintf(stderr,"[rtt] REJECTED render-target texture %lux%lu caps=0x%lx (BOB_NO_FBO_RTT)\n",
				(unsigned long)d->dwWidth,(unsigned long)d->dwHeight,(unsigned long)d->ddsCaps.dwCaps);
			*out = NULL;
			return DDERR_OUTOFVIDEOMEMORY;
		}
		GLSurface7* rs = make_surface(d, 128, 128);
		rs->isRTT = 1;
		if (getenv("BOB_TRACE_RTT")) fprintf(stderr,"[rtt] ACCEPTED render-target texture %dx%d caps=0x%lx surf=%p\n",
			rs->w, rs->h, (unsigned long)d->ddsCaps.dwCaps, (void*)rs);
		*out = (IDirectDrawSurface7*)rs;
		return DD_OK;
	}
	GLSurface7* s = make_surface(d, g_scrW, g_scrH);
	if (d && (d->ddsCaps.dwCaps & DDSCAPS_PRIMARYSURFACE)) {
		s->isPrimary = 1;
		if (d->dwFlags & DDSD_BACKBUFFERCOUNT && d->dwBackBufferCount > 0) {
			DDSURFACEDESC2 bd; memset(&bd,0,sizeof(bd)); bd.dwSize=sizeof(bd);
			bd.dwFlags = DDSD_WIDTH|DDSD_HEIGHT|DDSD_CAPS|DDSD_PIXELFORMAT;
			bd.dwWidth=g_scrW; bd.dwHeight=g_scrH; bd.ddsCaps.dwCaps=DDSCAPS_BACKBUFFER;
			bd.ddpfPixelFormat=d->ddpfPixelFormat;
			s->back = make_surface(&bd, g_scrW, g_scrH);
		}
	}
	*out = (IDirectDrawSurface7*)s;
	return DD_OK;
}
static HRESULT DD_SetCooperativeLevel(IDirectDraw7* This, HWND h, DWORD f) {
	GLDD7* dd=(GLDD7*)This; dd->hwnd=h; dd->coopFlags=f; ensure_window(g_scrW, g_scrH); return DD_OK;
}
static HRESULT DD_SetDisplayMode(IDirectDraw7*, DWORD w, DWORD h, DWORD, DWORD, DWORD) {
	if (!g_origScrW) { g_origScrW = g_scrW; g_origScrH = g_scrH; }
	ensure_window((int)w,(int)h);
	return DD_OK;
}

static HRESULT DD_RestoreDisplayMode(IDirectDraw7*) {
	static const int off = getenv("BOB_NO_RESTORE_MODE") ? 1 : 0;
	if (!off && g_origScrW > 0 && (g_scrW != g_origScrW || g_scrH != g_origScrH)) {
		VLOG("RestoreDisplayMode %dx%d -> %dx%d\n", g_scrW, g_scrH, g_origScrW, g_origScrH);
		fprintf(stderr, "[vid] RestoreDisplayMode: %dx%d -> %dx%d\n", g_scrW, g_scrH, g_origScrW, g_origScrH);
		ensure_window(g_origScrW, g_origScrH);
	}
	return DD_OK;
}
static HRESULT DD_GetCaps(IDirectDraw7*, LPDDCAPS a, LPDDCAPS b) {
	if (a) { memset(a,0,sizeof(DDCAPS)); a->dwSize=sizeof(DDCAPS); a->dwVidMemTotal=256u*1024*1024; a->dwVidMemFree=256u*1024*1024; }
	if (b) { memset(b,0,sizeof(DDCAPS)); b->dwSize=sizeof(DDCAPS); }
	return DD_OK;
}
static HRESULT DD_GetAvailableVidMem(IDirectDraw7*, LPDDSCAPS2, LPDWORD tot, LPDWORD freeM) {
	if (tot) *tot = 256u*1024*1024; if (freeM) *freeM = 256u*1024*1024; return DD_OK;
}
static HRESULT DD_GetDeviceIdentifier(IDirectDraw7*, LPDDDEVICEIDENTIFIER2 id, DWORD) {
	if (id) { memset(id,0,sizeof(*id)); strncpy(id->szDescription,"BoB Linux OpenGL backend",sizeof(id->szDescription)-1); }
	return DD_OK;
}
static HRESULT DD_GetDisplayMode(IDirectDraw7*, LPDDSURFACEDESC2 d) {
	if (d) { memset(d,0,sizeof(*d)); d->dwSize=sizeof(*d); d->dwFlags=DDSD_WIDTH|DDSD_HEIGHT; d->dwWidth=g_scrW; d->dwHeight=g_scrH; }
	return DD_OK;
}
static HRESULT DD_CreateClipper(IDirectDraw7*, DWORD, LPDIRECTDRAWCLIPPER* out, IUnknown*) {
	GLClipper* c=(GLClipper*)calloc(1,sizeof(GLClipper)); c->lpVtbl=&g_clipVtbl; if(out)*out=(IDirectDrawClipper*)c; return DD_OK;
}
static HRESULT DD_CreatePalette(IDirectDraw7*, DWORD, LPPALETTEENTRY src, LPDIRECTDRAWPALETTE* out, IUnknown*) {
	GLPalette* p=(GLPalette*)calloc(1,sizeof(GLPalette)); p->lpVtbl=&g_palVtbl;
	if (src) memcpy(p->ent, src, sizeof(p->ent));
	if (out) *out=(IDirectDrawPalette*)p; return DD_OK;
}
static HRESULT DD_QueryInterface(IDirectDraw7*, REFIID riid, void** ppv) {
	if (!ppv) return DDERR_INVALIDPARAMS;
	if (riid == IID_IDirect3D7) { *ppv = (void*)&g_theD3D; return DD_OK; }
	*ppv = NULL; return E_NOINTERFACE;
}
static ULONG DD_AddRef(IDirectDraw7* This) { GLDD7* dd=(GLDD7*)This; return (ULONG)++dd->ref; }
static ULONG DD_Release(IDirectDraw7* This) { GLDD7* dd=(GLDD7*)This; if (--dd->ref > 0) return (ULONG)dd->ref; free(dd); return 0; }
extern "C" int bob_desktop_size(int* w, int* h)
{
	if (!SDL_WasInit(SDL_INIT_VIDEO) && SDL_InitSubSystem(SDL_INIT_VIDEO) != 0) return 0;
	SDL_DisplayMode dm;
	if (SDL_GetDesktopDisplayMode(0, &dm) != 0 || dm.w <= 0 || dm.h <= 0) return 0;
	*w = dm.w; *h = dm.h;
	return 1;
}
static HRESULT DD_EnumDisplayModes(IDirectDraw7*, DWORD, LPDDSURFACEDESC2, LPVOID ctx, LPDDENUMMODESCALLBACK2 cb) {
	if (!cb) return DD_OK;
	int modes[16][2] = {{1024,768},{1280,1024},{800,600},{1280,720},{1920,1080}};
	unsigned nm = 5;
	{	static const int extra[][2] = {{1366,768},{1600,900},{2560,1440},{3840,2160}};
		int dw = 0, dh = 0;
		if (bob_desktop_size(&dw, &dh)) {
			for (unsigned i=0; i<sizeof(extra)/sizeof(extra[0]); ++i)
				if (extra[i][0] <= dw && extra[i][1] <= dh) { modes[nm][0] = extra[i][0]; modes[nm][1] = extra[i][1]; nm++; }
			int have = 0; for (unsigned i=0; i<nm; ++i) if (modes[i][0] == dw && modes[i][1] == dh) have = 1;
			if (!have && dw >= 512 && dh >= 384) { modes[nm][0] = dw; modes[nm][1] = dh; nm++; }
		}
	}
	static const int bpps[] = {16, 32};
	for (unsigned m=0; m<nm; ++m)
	for (unsigned b=0; b<2; ++b) {
		DDSURFACEDESC2 d; memset(&d,0,sizeof(d)); d.dwSize=sizeof(d);
		d.dwFlags = DDSD_WIDTH|DDSD_HEIGHT|DDSD_PIXELFORMAT|DDSD_PIXELFORMAT;
		d.dwWidth=modes[m][0]; d.dwHeight=modes[m][1];
		d.ddpfPixelFormat.dwSize=sizeof(DDPIXELFORMAT);
		d.ddpfPixelFormat.dwFlags=DDPF_RGB;
		d.ddpfPixelFormat.dwRGBBitCount=bpps[b];
		if (bpps[b]==16){ d.ddpfPixelFormat.dwRBitMask=0xF800; d.ddpfPixelFormat.dwGBitMask=0x07E0; d.ddpfPixelFormat.dwBBitMask=0x001F; }
		else            { d.ddpfPixelFormat.dwRBitMask=0xFF0000; d.ddpfPixelFormat.dwGBitMask=0x00FF00; d.ddpfPixelFormat.dwBBitMask=0x0000FF; }
		if (cb(&d, ctx) == 0 ) return DD_OK;
	}
	return DD_OK;
}

typedef HRESULT (*D3DEnumDevCB)(LPSTR, LPSTR, LPD3DDEVICEDESC7, LPVOID);
typedef HRESULT (*D3DEnumZCB)(LPDDPIXELFORMAT, LPVOID);

static void fill_devdesc(D3DDEVICEDESC7* dd, const GUID* guid) {
	memset(dd, 0, sizeof(*dd));
	dd->deviceGUID = *guid;
	dd->dwDevCaps = 0xFFFFFFFF;
	dd->dwDeviceRenderBitDepth = DDBD_16 | DDBD_32;
	dd->dwDeviceZBufferBitDepth = DDBD_16 | DDBD_24 | DDBD_32;
	dd->dwMinTextureWidth = 1; dd->dwMinTextureHeight = 1;
	dd->dwMaxTextureWidth = 4096; dd->dwMaxTextureHeight = 4096;
	dd->dwMaxTextureRepeat = 4096; dd->dwMaxTextureAspectRatio = 4096;
	dd->dwMaxAnisotropy = 16; dd->dwMaxActiveLights = 8;
	dd->dwTextureOpCaps = 0xFFFFFFFF; dd->dwFVFCaps = 0xFFFFFFFF;
	dd->dwVertexProcessingCaps = 0xFFFFFFFF;
	dd->dpcLineCaps.dwSize = sizeof(dd->dpcLineCaps);
	dd->dpcLineCaps.dwTextureCaps = 0xFFFFFFFF & ~(0x2u | 0x20u | 0x100u);
	dd->dpcLineCaps.dwTextureFilterCaps = 0xFFFFFFFF;
	dd->dpcLineCaps.dwTextureBlendCaps = 0xFFFFFFFF;
	dd->dpcLineCaps.dwTextureAddressCaps = 0xFFFFFFFF;
	dd->dpcLineCaps.dwShadeCaps = 0xFFFFFFFF;
	dd->dpcLineCaps.dwRasterCaps = 0xFFFFFFFF;
	if (!getenv("BOB_NO_FBO_RTT")) dd->dpcLineCaps.dwRasterCaps &= ~0x00008000u;
	dd->dpcLineCaps.dwZCmpCaps = 0xFFFFFFFF;
	dd->dpcLineCaps.dwSrcBlendCaps = 0xFFFFFFFF;
	dd->dpcLineCaps.dwDestBlendCaps = 0xFFFFFFFF;
	dd->dpcLineCaps.dwAlphaCmpCaps = 0xFFFFFFFF;
	dd->dpcTriCaps = dd->dpcLineCaps;
}
static HRESULT D3D_EnumDevices(IDirect3D7*, void* cbv, LPVOID arg) {
	D3DEnumDevCB cb = (D3DEnumDevCB)cbv; if (!cb) return DD_OK;
	D3DDEVICEDESC7 dd;
	fill_devdesc(&dd, &IID_IDirect3DHALDevice);
	if (cb((LPSTR)"HAL", (LPSTR)"OpenGL HAL", &dd, arg) == 0) return DD_OK;
	fill_devdesc(&dd, &IID_IDirect3DTnLHalDevice);
	cb((LPSTR)"TnLHAL", (LPSTR)"OpenGL TnL HAL", &dd, arg);
	return DD_OK;
}
static HRESULT D3D_EnumZBufferFormats(IDirect3D7*, REFCLSID, void* cbv, LPVOID ctx) {
	D3DEnumZCB cb = (D3DEnumZCB)cbv; if (!cb) return DD_OK;
	DDPIXELFORMAT pf;
	memset(&pf,0,sizeof(pf)); pf.dwSize=sizeof(pf); pf.dwFlags=DDPF_ZBUFFER;
	pf.dwZBufferBitDepth=16; pf.dwZBitMask=0x0000FFFF; if (cb(&pf,ctx)==0) return DD_OK;
	memset(&pf,0,sizeof(pf)); pf.dwSize=sizeof(pf); pf.dwFlags=DDPF_ZBUFFER;
	pf.dwZBufferBitDepth=32; pf.dwZBitMask=0xFFFFFFFF; cb(&pf,ctx);
	return DD_OK;
}
static HRESULT D3D_CreateDevice(IDirect3D7*, REFCLSID, LPDIRECTDRAWSURFACE7, LPDIRECT3DDEVICE7* out) {
	if (out) *out = (IDirect3DDevice7*)&g_theDevice; return DD_OK;
}
static HRESULT D3D_CreateVertexBuffer(IDirect3D7*, LPD3DVERTEXBUFFERDESC d, LPDIRECT3DVERTEXBUFFER7* out, DWORD) {
	GLVB7* vb=(GLVB7*)calloc(1,sizeof(GLVB7)); vb->lpVtbl=&g_vbVtbl;
	if (d) { vb->d=*d; size_t n = (size_t)(d->dwNumVertices?d->dwNumVertices:1) * 64; vb->data=calloc(1,n); }
	if (out) *out=(IDirect3DVertexBuffer7*)vb; return DD_OK;
}
static HRESULT D3D_EvictManagedTextures(IDirect3D7*) { return DD_OK; }
static HRESULT D3D_QueryInterface(IDirect3D7* This, REFIID, void** ppv) { if (ppv) *ppv=This; return DD_OK; }

static HRESULT VB_Lock(IDirect3DVertexBuffer7* This, DWORD, LPVOID* pp, LPDWORD ps) {
	GLVB7* vb=(GLVB7*)This; if(pp)*pp=vb->data; if(ps)*ps = vb->d.dwNumVertices*64; return DD_OK;
}
static HRESULT VB_Unlock(IDirect3DVertexBuffer7*) { return DD_OK; }
static HRESULT VB_ProcessVertices(IDirect3DVertexBuffer7*, DWORD, DWORD, DWORD, IDirect3DVertexBuffer7*, DWORD, IDirect3DDevice7*, DWORD) { return DD_OK; }
static ULONG   VB_Release(IDirect3DVertexBuffer7* This) { GLVB7* vb=(GLVB7*)This; if(vb->data)free(vb->data); free(vb); return 0; }

#define BFVF_XYZ      0x002
#define BFVF_XYZRHW   0x004
#define BFVF_NORMAL   0x010
#define BFVF_DIFFUSE  0x040
#define BFVF_SPECULAR 0x080
#define BFVF_TEXMASK  0xf00
#define BFVF_TEXSHIFT 8
struct FvfLayout { int stride, posOff, posComps, colOff, hasCol, specOff, hasSpec, texOff, hasTex; };
static FvfLayout fvf_layout(DWORD fvf) {
	FvfLayout L; memset(&L,0,sizeof(L)); int o=0;
	L.posOff=o;
	if (fvf & BFVF_XYZRHW) { L.posComps=4; o+=16; }
	else if (fvf & BFVF_XYZ) { L.posComps=3; o+=12; }
	if (fvf & BFVF_NORMAL) o+=12;
	if (fvf & BFVF_DIFFUSE) { L.colOff=o; L.hasCol=1; o+=4; }
	if (fvf & BFVF_SPECULAR) { L.specOff=o; L.hasSpec=1; o+=4; }
	int ntex=(fvf & BFVF_TEXMASK)>>BFVF_TEXSHIFT;
	if (ntex>0) { L.texOff=o; L.hasTex=1; o+=8; }
	o += (ntex>1)?(ntex-1)*8:0;
	L.stride=o;
	return L;
}

static GLSurface7* g_devTex[8] = {0};
static void bob_unbind_devtex(GLSurface7* s) {
	if (!s) return;
	for (int i=0;i<8;i++) if (g_devTex[i]==s) g_devTex[i]=NULL;
}
static DWORD g_tssAddrU[8] = {1,1,1,1,1,1,1,1};
static DWORD g_tssAddrV[8] = {1,1,1,1,1,1,1,1};
static int g_devAlphaBlend = 0;
static int g_zEnable = 1, g_zWrite = 1;
static int    g_fogEnable = 0;
static float  g_fogColor[4] = {0.5f,0.55f,0.6f,1.f};
static float  g_fogStart = 0.f, g_fogEnd = 1.f;
static float  g_fogDensity = 1.f;
static int    g_fogTableMode = 0, g_fogVertMode = 0;
static int    g_alphaTest = 0;
static float  g_alphaRef = 0.f;
static GLenum g_alphaFunc = GL_GREATER;
static GLenum gl_blend(DWORD d) {
	switch(d){
		case 1:return GL_ZERO;
		case 2:return GL_ONE;
		case 3:return GL_SRC_COLOR;
		case 4:return GL_ONE_MINUS_SRC_COLOR;
		case 5:return GL_SRC_ALPHA;
		case 6:return GL_ONE_MINUS_SRC_ALPHA;
		case 7:return GL_DST_ALPHA;
		case 8:return GL_ONE_MINUS_DST_ALPHA;
		case 9:return GL_DST_COLOR;
		case 10:return GL_ONE_MINUS_DST_COLOR;
		case 11:return GL_SRC_ALPHA_SATURATE;
		default:return GL_ONE; }
}
static GLenum g_srcBlend=GL_SRC_ALPHA, g_dstBlend=GL_ONE_MINUS_SRC_ALPHA;

unsigned long g_texUploadBailed = 0;

static void upload_texture(GLSurface7* s) {
	static int _ffEvery = -1;
	if (_ffEvery == -1) { const char* e = getenv("BOB_TEXFAIL_EVERY"); _ffEvery = e ? atoi(e) : 0; }
	const bool _forced = (_ffEvery > 0 && s &&
	                      ((((unsigned long)(size_t)s) >> 4) % (unsigned long)_ffEvery) == 0);
	if (_forced || !s || !s->bits || s->w<=0 || s->h<=0) {
		g_texUploadBailed++;
		if (_forced && getenv("BOB_TRACE_TEXFAIL")) { static int n=0; if (n++ < 8)
			fprintf(stderr,"[texfail] FORCED (BOB_TEXFAIL_EVERY=%d) on %dx%d bpp%d\n",
			        _ffEvery, s?s->w:0, s?s->h:0, s?s->bpp:0); }
		if (getenv("BOB_TRACE_TEXFAIL")) { static int n=0; if (n++ < 24)
			fprintf(stderr,"[texfail] no upload: %s%s%s -> glTex stays %u (binds object 0)\n",
			        _forced ? "FORCED" : (!s ? "surface=NULL" : (!s->bits ? "bits=NULL" : "bad dims")),
			        "", "",
			        (unsigned)(s ? s->glTex : 0u)); }
		return;
	}
	if (getenv("BOB_TRACE_TEXPIX")) { static int n=0; if(n++<24) {
		unsigned px0=0,pxc=0; if(s->bpp==16){ unsigned short* p=(unsigned short*)s->bits; px0=p[0]; pxc=p[(s->h/2)*s->w + s->w/2]; }
		else { unsigned* p=(unsigned*)s->bits; px0=p[0]; pxc=p[(s->h/2)*s->w + s->w/2]; }
		fprintf(stderr,"[texpix] %dx%d bpp%d px[0]=0x%x centre=0x%x\n",s->w,s->h,s->bpp,px0,pxc); } }
	if (getenv("BOB_DUMP_TEX") && s->w>=8 && s->h>=8) {
		static int td=0; int cap=atoi(getenv("BOB_DUMP_TEX")); if(cap<=0)cap=6;
		int wantW=0, wantH=0; if (getenv("BOB_DUMP_TEX_DIMS")) sscanf(getenv("BOB_DUMP_TEX_DIMS"),"%dx%d",&wantW,&wantH);
		const bool is4444 = (s->bpp==16 && s->desc.ddpfPixelFormat.dwRGBAlphaBitMask==0xf000);
		if (td<cap && (!wantW || (s->w==wantW && s->h==wantH))) {
			char path[256]; const char* home=getenv("HOME"); if(!home||!*home) home=".";
			snprintf(path,sizeof(path),"%s/bob-gates/tex/bobtex_%d%s.ppm",home,td,is4444?"_a4444":"");
			int fd=::open(path,O_WRONLY|O_CREAT|O_TRUNC,0644);
			if(fd>=0){ char hdr[64]; int n=snprintf(hdr,sizeof(hdr),"P6\n%d %d\n255\n",s->w,s->h); if(write(fd,hdr,n)<0){}
				for(int i=0;i<s->w*s->h;i++){ unsigned char rgb[3];
					if(is4444){ unsigned short p=((unsigned short*)s->bits)[i]; unsigned char a=(unsigned char)(((p>>12)&0xf)*17);
						rgb[0]=rgb[1]=rgb[2]=a; }
					else if(s->bpp==16){ unsigned short p=((unsigned short*)s->bits)[i];
						rgb[0]=((p>>11)&0x1f)<<3; rgb[1]=((p>>5)&0x3f)<<2; rgb[2]=(p&0x1f)<<3; }
					else { unsigned p=((unsigned*)s->bits)[i]; rgb[0]=(p>>16)&0xff; rgb[1]=(p>>8)&0xff; rgb[2]=p&0xff; }
					if(write(fd,rgb,3)<0){} }
				close(fd); fprintf(stderr,"[texdump] wrote %s %dx%d bpp%d\n",path,s->w,s->h,s->bpp); td++; }
		}
	}
	if (!s->glTex) { glGenTextures(1, &s->glTex); g_glTexMade++; }
	glBindTexture(GL_TEXTURE_2D, s->glTex);
	glPixelStorei(GL_UNPACK_ALIGNMENT, 1);
	int wantMip = getenv("BOB_NOMIP") ? 0 : (getenv("BOB_MIP")!=0 || s->mip!=NULL);
	if (!wantMip && s->isLandTex && !getenv("BOB_NOMIP") && !getenv("BOB_NO_LANDMIP")) wantMip = 1;
	if (wantMip) glTexParameteri(GL_TEXTURE_2D, GL_GENERATE_MIPMAP, GL_TRUE);
	const DDPIXELFORMAT& pf = s->desc.ddpfPixelFormat;
	if (getenv("BOB_TRACE_TEXFMT") && s->bpp==16) { static int n=0, cap=-1;
		if (cap<0) { cap=atoi(getenv("BOB_TRACE_TEXFMT")); if (cap<=1) cap=24; }
		if(n++<cap)
		fprintf(stderr,"[texfmt] surf=%p glTex=%u %dx%d bpp16 A=0x%04x R=0x%04x G=0x%04x B=0x%04x flags=0x%x\n",
			(void*)s,(unsigned)s->glTex,s->w,s->h,(unsigned)pf.dwRGBAlphaBitMask,(unsigned)pf.dwRBitMask,(unsigned)pf.dwGBitMask,
			(unsigned)pf.dwBBitMask,(unsigned)pf.dwFlags); }
	int hasAlpha = 0;
	int pskyW = 0, pskyH = 0; const unsigned char* pskyPx = bob_psky_cloud_rgba(s, &pskyW, &pskyH);
	if (pskyPx) {
		glTexParameteri(GL_TEXTURE_2D, GL_GENERATE_MIPMAP, GL_TRUE);
		glTexImage2D(GL_TEXTURE_2D,0,GL_RGBA8,pskyW,pskyH,0,GL_RGBA,GL_UNSIGNED_BYTE,pskyPx);
		hasAlpha=1;
	} else
	if (s->bpp==16) {
		GLenum type=GL_UNSIGNED_SHORT_5_6_5, fmt=GL_RGB;
		if (pf.dwRGBAlphaBitMask==0x8000) { type=GL_UNSIGNED_SHORT_1_5_5_5_REV; fmt=GL_BGRA; hasAlpha=1; }
		else if (pf.dwRGBAlphaBitMask==0xF000) { type=GL_UNSIGNED_SHORT_4_4_4_4_REV; fmt=GL_BGRA; hasAlpha=1; }
		glTexImage2D(GL_TEXTURE_2D,0,GL_RGBA,s->w,s->h,0,fmt,type,s->bits);
	} else {
		glTexImage2D(GL_TEXTURE_2D,0,GL_RGBA,s->w,s->h,0,GL_BGRA,GL_UNSIGNED_BYTE,s->bits);
		hasAlpha=1;
	}
	if (getenv("BOB_DUMP_GLTEX")) { static int g=0; int cap=atoi(getenv("BOB_DUMP_GLTEX")); if(cap<=0)cap=10;
		int onlyAlpha = getenv("BOB_GLTEX_ALPHA")!=0;
		const char* only = getenv("BOB_GLTEX_ONLY");
		int wanted = !only || (unsigned)atoi(only) == (unsigned)s->glTex;
		if (wanted && g<cap && s->w>=8 && s->h>=8 && s->w<2048 && s->h<2048 && (!onlyAlpha || hasAlpha)) {
			int w=s->w,h=s->h; unsigned char* buf=(unsigned char*)malloc((size_t)w*h*4);
			glGetTexImage(GL_TEXTURE_2D,0,GL_RGBA,GL_UNSIGNED_BYTE,buf);
			char path[512]; { const char* hm=getenv("HOME"); snprintf(path,sizeof(path),"%s/bob-gates/gltex/bobgl_%d.ppm",(hm&&*hm)?hm:".",g); }
			int fd=::open(path,O_WRONLY|O_CREAT|O_TRUNC,0644);
			if(fd>=0){ char hdr[64]; int n=snprintf(hdr,sizeof(hdr),"P6\n%d %d\n255\n",w,h); if(write(fd,hdr,n)<0){}
				for(int i=0;i<w*h;i++){ unsigned char rgb[3]={buf[i*4],buf[i*4+1],buf[i*4+2]}; if(write(fd,rgb,3)<0){} }
				close(fd);
				char apath[512]; { const char* hm=getenv("HOME"); snprintf(apath,sizeof(apath),"%s/bob-gates/gltex/bobgl_%d_alpha.ppm",(hm&&*hm)?hm:".",g); }
				int af=::open(apath,O_WRONLY|O_CREAT|O_TRUNC,0644);
				if(af>=0){ char ah[64]; int an=snprintf(ah,sizeof(ah),"P6\n%d %d\n255\n",w,h); if(write(af,ah,an)<0){}
					for(int i=0;i<w*h;i++){ unsigned char a=buf[i*4+3]; unsigned char g3[3]={a,a,a}; if(write(af,g3,3)<0){} }
					close(af); }
				fprintf(stderr,"[gltex] #%d glTex=%u %dx%d alpha=%d Amask=0x%04x -> %s (+%s)\n",
				        g,(unsigned)s->glTex,w,h,hasAlpha,(unsigned)pf.dwRGBAlphaBitMask,path,apath); }
			free(buf); g++;
		}
	}
	bool smoothA = hasAlpha && !s->ckeyOn && (pf.dwRGBAlphaBitMask==0xF000 || s->bpp==32) && !getenv("BOB_ALPHA_NEAREST");
	bool hardA   = hasAlpha && !smoothA && !pskyPx && !getenv("BOB_ALPHA_LINEAR");
	GLenum minF = hardA ? GL_NEAREST : ((wantMip && !hasAlpha)?GL_LINEAR_MIPMAP_LINEAR:GL_LINEAR);
	if (pskyPx) minF = GL_LINEAR_MIPMAP_LINEAR;
	glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_MIN_FILTER, minF);
	s->glMips = (minF == GL_LINEAR_MIPMAP_LINEAR);
	if (hardA) { glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_MAG_FILTER,GL_NEAREST);
		glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_WRAP_S,GL_REPEAT); glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_WRAP_T,GL_REPEAT); s->texDirty=0; return; }
	if (wantMip) {
		#ifndef GL_TEXTURE_MAX_ANISOTROPY_EXT
		#define GL_TEXTURE_MAX_ANISOTROPY_EXT 0x84FE
		#define GL_MAX_TEXTURE_MAX_ANISOTROPY_EXT 0x84FF
		#endif
		GLfloat maxA=1.f; glGetFloatv(GL_MAX_TEXTURE_MAX_ANISOTROPY_EXT,&maxA);
		if (maxA>1.f) glTexParameterf(GL_TEXTURE_2D,GL_TEXTURE_MAX_ANISOTROPY_EXT,maxA);
	}
	glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_MAG_FILTER,GL_LINEAR);
	GLenum wrapMode = getenv("BOB_CLAMP") ? GL_CLAMP_TO_EDGE : GL_REPEAT;
	glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_WRAP_S,wrapMode);
	glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_WRAP_T,wrapMode);
	s->texDirty=0;
}

static HRESULT DEV_ok(IDirect3DDevice7*) { return D3D_OK; }
long g_bobSceneCount = 0;
long g_bobClearCount = 0;
static HRESULT DEV_BeginScene(IDirect3DDevice7*) { g_bobSceneCount++; check_surfaces("BeginScene"); gl_bind_thread(); g_devRendered=1; pump_events();
	if (getenv("BOB_ZDEPTH_CLEAR") && !g_curRT) { glDepthMask(GL_TRUE); glClearDepth(1.0); glClear(GL_DEPTH_BUFFER_BIT); }
	return D3D_OK; }
static HRESULT DEV_EndScene(IDirect3DDevice7*) { return D3D_OK; }
static HRESULT DEV_Clear(IDirect3DDevice7*, DWORD, LPD3DRECT, DWORD flags, D3DCOLOR col, D3DVALUE z, DWORD) { g_bobClearCount++;
	if (!g_win) return D3D_OK;
	gl_bind_thread();
	g_devRendered=1;
	GLbitfield m=0;
	if (flags & 0x1 ) {
		if (getenv("BOB_TRACE_FVF")) { static int c=0; if(c++<4) fprintf(stderr,"[clear] col=0x%08lx flags=%lx\n",(unsigned long)col,(unsigned long)flags); }
		col = (D3DCOLOR)bob_psky_clear_colour((unsigned long)col);
		glClearColor(((col>>16)&0xff)/255.f,((col>>8)&0xff)/255.f,(col&0xff)/255.f,((col>>24)&0xff)/255.f);
		m|=GL_COLOR_BUFFER_BIT;
	}
	if (flags & 0x2 ) { glClearDepth(z); m|=GL_DEPTH_BUFFER_BIT; }
	if (!getenv("BOB_NO_ZDEPTH") && (flags & 0x1) && !(flags & 0x2)) { glClearDepth(1.0); m|=GL_DEPTH_BUFFER_BIT; }
	if (m & GL_DEPTH_BUFFER_BIT) glDepthMask(GL_TRUE);
	if (m) glClear(m);
	return D3D_OK;
}
static HRESULT DEV_SetViewport(IDirect3DDevice7*, LPD3DVIEWPORT7 vp) {
	if (g_win && vp) {
		int th = g_curRT ? g_curRT->h : g_scrH;
		int y = (int)vp->dwY;
		static int noFlip = -1;
		if (noFlip < 0) noFlip = getenv("BOB_NO_VP_FLIP") ? 1 : 0;
		if (!noFlip) y = th - (int)vp->dwY - (int)vp->dwHeight;
		if (y < 0) y = 0;
		if (!g_curRT) bob_main_viewport(vp->dwX, y, vp->dwWidth, vp->dwHeight);
		else glViewport(vp->dwX, y, vp->dwWidth, vp->dwHeight);
	}
	return D3D_OK;
}
static HRESULT DEV_GetViewport(IDirect3DDevice7*, LPD3DVIEWPORT7 v) {
	if (v) { v->dwX=0; v->dwY=0; v->dwWidth=g_scrW; v->dwHeight=g_scrH; v->dvMinZ=0; v->dvMaxZ=1; } return D3D_OK;
}
static void ensure_rtt_fbo(GLSurface7* s) {
	if (!s || !s->isRTT || s->fbo) return;
	if (!load_fbo_funcs()) return;
	int w = s->w>0?s->w:128, h = s->h>0?s->h:128;
	if (!s->glTex) { glGenTextures(1,&s->glTex); g_glTexMade++; }
	glBindTexture(GL_TEXTURE_2D, s->glTex);
	glTexImage2D(GL_TEXTURE_2D,0,GL_RGBA,w,h,0,GL_RGBA,GL_UNSIGNED_BYTE,NULL);
	glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_MIN_FILTER,GL_LINEAR);
	glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_MAG_FILTER,GL_LINEAR);
	glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_WRAP_S,GL_CLAMP_TO_EDGE);
	glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_WRAP_T,GL_CLAMP_TO_EDGE);
	p_glGenFramebuffers(1,&s->fbo);
	p_glBindFramebuffer(GL_FRAMEBUFFER, s->fbo);
	p_glFramebufferTexture2D(GL_FRAMEBUFFER,GL_COLOR_ATTACHMENT0,GL_TEXTURE_2D,s->glTex,0);
	int ok = !p_glCheckFramebufferStatus || p_glCheckFramebufferStatus(GL_FRAMEBUFFER)==GL_FRAMEBUFFER_COMPLETE;
	p_glBindFramebuffer(GL_FRAMEBUFFER, 0);
	if (getenv("BOB_TRACE_RTT")) fprintf(stderr,"[rtt] created FBO=%u tex=%u %dx%d complete=%d surf=%p\n",s->fbo,s->glTex,w,h,ok,(void*)s);

}

extern "C" long bob_imagemap_number_of(const void*);
extern "C" const void* bob_imagemap_ptr_of(long);
static long g_rttDraws = 0;
long g_bobLandFrames = 0;
long g_bobLandSincePresent = 0;
long g_bobDrawsSincePresent = 0;
static long g_rtSwitches = 0;
static int g_rtLastW = 0, g_rtLastH = 0;
static long g_rttDrawsPhase[3] = {0,0,0};
static void bob_flash_probe(void)
{
	static int on = -1; if (on < 0) on = getenv("BOB_TRACE_FLASH") ? 1 : 0;
	if (!on || !g_win) return;
	static float hist[3][3]; static long rtt[3][3]; static long n = 0, lastRtt[3] = {0,0,0};
	int dw = 0, dh = 0; SDL_GL_GetDrawableSize(g_win, &dw, &dh);
	static unsigned char px[64 * 64 * 3];
	glReadPixels(dw / 12, dh * 5 / 8, 64, 64, GL_RGB, GL_UNSIGNED_BYTE, px);
	float m[3] = {0,0,0}; for (int i = 0; i < 64 * 64; i++) for (int c = 0; c < 3; c++) m[c] += px[i * 3 + c];
	for (int c = 0; c < 3; c++) m[c] /= 64.f * 64.f;
	for (int k = 0; k < 2; k++) for (int c = 0; c < 3; c++) { hist[k][c] = hist[k + 1][c]; rtt[k][c] = rtt[k + 1][c]; }
	for (int c = 0; c < 3; c++) { hist[2][c] = m[c]; rtt[2][c] = g_rttDrawsPhase[c] - lastRtt[c]; lastRtt[c] = g_rttDrawsPhase[c]; }
	if (++n < 3) return;
	static long sw[3]; sw[0] = sw[1]; sw[1] = sw[2]; sw[2] = g_rtSwitches; g_rtSwitches = 0;
	static long lf[3]; lf[0] = lf[1]; lf[1] = lf[2]; lf[2] = g_bobLandFrames; g_bobLandFrames = 0;
	static long dr[3]; dr[0] = dr[1]; dr[1] = dr[2]; dr[2] = g_bobLastFrameDraws;
	static GLint vpH[3][4]; for (int k = 0; k < 2; k++) for (int j = 0; j < 4; j++) vpH[k][j] = vpH[k + 1][j];
	glGetIntegerv(GL_VIEWPORT, vpH[2]);
	float d01 = 0, d12 = 0, d02 = 0;
	for (int c = 0; c < 3; c++) { d01 += fabsf(hist[1][c] - hist[0][c]); d12 += fabsf(hist[1][c] - hist[2][c]); d02 += fabsf(hist[0][c] - hist[2][c]); }
	if (d01 > 60 && d12 > 60 && d02 < 0.4f * (d01 < d12 ? d01 : d12))
		fprintf(stderr, "[flash] frame %ld: left-canopy patch (%.0f,%.0f,%.0f) between (%.0f,%.0f,%.0f) and (%.0f,%.0f,%.0f); "
		        "rtt draws this frame other=%ld mirrorLand=%ld mirrorObj=%ld (neighbours %ld/%ld/%ld)\n", n - 1,
		        hist[1][0], hist[1][1], hist[1][2], hist[0][0], hist[0][1], hist[0][2], hist[2][0], hist[2][1], hist[2][2],
		        rtt[1][0], rtt[1][1], rtt[1][2], rtt[0][0], rtt[0][1], rtt[0][2]),
		fprintf(stderr, "[flash]   landscape renders this frame %ld (neighbours %ld/%ld)\n", lf[1], lf[0], lf[2]),
		fprintf(stderr, "[flash]   primitive draws this frame %ld (neighbours %ld/%ld)\n", dr[1], dr[0], dr[2]),
		fprintf(stderr, "[flash]   last render target bound %dx%d\n", g_rtLastW, g_rtLastH),
		fprintf(stderr, "[flash]   render-target switches %ld (neighbours %ld/%ld), viewport at present %d,%d %dx%d (neighbours %dx%d / %dx%d)\n",
		        sw[1], sw[0], sw[2], vpH[1][0], vpH[1][1], vpH[1][2], vpH[1][3], vpH[0][2], vpH[0][3], vpH[2][2], vpH[2][3]);
}
extern int g_bob_mirror_phase;
static void dump_rtt_fbo(GLSurface7* s) {
	if (!s || !s->fbo || !getenv("BOB_DUMP_RTT") || !load_fbo_funcs()) return;
	int w=s->w,h=s->h; unsigned char* buf=(unsigned char*)malloc((size_t)w*h*3);
	if (!buf) return;
	glReadBuffer(GL_COLOR_ATTACHMENT0); glPixelStorei(GL_PACK_ALIGNMENT,1);
	glReadPixels(0,0,w,h,GL_RGB,GL_UNSIGNED_BYTE,buf);
	char path[512]; bob_rtt_dump_path(path,sizeof(path),s);
	int fd=::open(path,O_WRONLY|O_CREAT|O_TRUNC,0644);
	if(fd>=0){ char hd[64]; int hn=snprintf(hd,sizeof(hd),"P6\n%d %d\n255\n",w,h); if(write(fd,hd,hn)<0){}
		for(int y=h-1;y>=0;y--) if(write(fd,buf+(size_t)y*w*3,w*3)<0){} close(fd); }
	free(buf);
}

static HRESULT DEV_SetRenderTarget(IDirect3DDevice7*, LPDIRECTDRAWSURFACE7 target, DWORD) {
	g_rtSwitches++;
	GLSurface7* s = (GLSurface7*)target;
	if (s && s->magic==GLSURF_MAGIC && s->isRTT) {
		gl_bind_thread();
		ensure_rtt_fbo(s);
		if (s->fbo) {
			if (g_curRT && g_curRT != s) {
				dump_rtt_fbo(g_curRT);
				if (getenv("BOB_TRACE_RTT"))
					fprintf(stderr,"[rtt]   ^ %ld primitive draw(s) landed on surf=%p (%dx%d)  [landscape=%ld objects=%ld other=%ld]\n",
					        g_rttDraws, (void*)g_curRT, g_curRT->w, g_curRT->h,
					        g_rttDrawsPhase[1], g_rttDrawsPhase[2], g_rttDrawsPhase[0]);
			}
			g_rttDraws = 0; g_rttDrawsPhase[0]=g_rttDrawsPhase[1]=g_rttDrawsPhase[2]=0;
			p_glBindFramebuffer(GL_FRAMEBUFFER, s->fbo);
			glViewport(0,0,s->w,s->h);
			g_curRT = s;
			g_bob_last_rtt = s;
			g_rtLastW = s->w; g_rtLastH = s->h;
			if (getenv("BOB_DUMP_RTT_BIND")) {
				static const void* seen[8]; static int nseen = 0; int dup = 0;
				for (int k = 0; k < nseen; k++) if (seen[k] == (const void*)s) { dup = 1; break; }
				if (!dup && nseen < 8) {
					seen[nseen++] = (const void*)s;
					int w2=s->w,h2=s->h; unsigned char* bb=(unsigned char*)malloc((size_t)w2*h2*3);
					if (bb) {
						glReadBuffer(GL_COLOR_ATTACHMENT0); glPixelStorei(GL_PACK_ALIGNMENT,1);
						glReadPixels(0,0,w2,h2,GL_RGB,GL_UNSIGNED_BYTE,bb);
						char pth[64]; snprintf(pth,sizeof(pth),"/tmp/rttbind_%lx.ppm",(unsigned long)((size_t)s & 0xffffff));
						int fd2=::open(pth,O_WRONLY|O_CREAT|O_TRUNC,0644);
						if(fd2>=0){ char hd2[64]; int hn2=snprintf(hd2,sizeof(hd2),"P6\n%d %d\n255\n",w2,h2);
							if(write(fd2,hd2,hn2)<0){}
							for(int y=h2-1;y>=0;y--) if(write(fd2,bb+(size_t)y*w2*3,w2*3)<0){}
							close(fd2); }
						free(bb);
					}
				}
			}
			if (getenv("BOB_TRACE_RTT")) { static int n=0; if(n++<40)
				fprintf(stderr,"[rtt] SetRenderTarget -> RTT surf=%p fbo=%u %dx%d\n",(void*)s,s->fbo,s->w,s->h); }
		}
	} else if (g_curRT) {
		gl_bind_thread();
		dump_rtt_fbo(g_curRT);
		if (getenv("BOB_TRACE_RTT"))
			fprintf(stderr,"[rtt]   ^ %ld primitive draw(s) landed on surf=%p (%dx%d)\n",
			        g_rttDraws, (void*)g_curRT, g_curRT->w, g_curRT->h);
		g_rttDraws = 0;
		if (load_fbo_funcs()) p_glBindFramebuffer(GL_FRAMEBUFFER, panel_main_fbo());
		bob_main_viewport(0,0,g_scrW,g_scrH);
		if (getenv("BOB_TRACE_RTT")) { static int n=0; if(n++<40) fprintf(stderr,"[rtt] SetRenderTarget -> MAIN (unbind fbo)\n"); }
		g_curRT = NULL;
	}
	return D3D_OK;
}
static DWORD g_rsShadow[256];
static unsigned long bob_psky_glfog(void) {
	return ((unsigned long)(g_fogColor[0] * 255.f + 0.5f) << 16) | ((unsigned long)(g_fogColor[1] * 255.f + 0.5f) << 8) |
	       (unsigned long)(g_fogColor[2] * 255.f + 0.5f);
}
static int bob_hz_cloud_begin(const void* tex, float save[6]) {
	int w = 0, h = 0; float c[3], st, en;
	if (!tex || !g_fogEnable || !bob_psky_cloud_rgba(tex, &w, &h) || !bob_hz_raw_fog(c, &st, &en)) return 0;
	save[0] = g_fogColor[0]; save[1] = g_fogColor[1]; save[2] = g_fogColor[2]; save[3] = g_fogStart; save[4] = g_fogEnd;
	g_fogColor[0] = c[0]; g_fogColor[1] = c[1]; g_fogColor[2] = c[2]; g_fogStart = st; g_fogEnd = en;
	return 1;
}
static void bob_hz_cloud_end(int on, const float save[6]) {
	if (!on) return;
	g_fogColor[0] = save[0]; g_fogColor[1] = save[1]; g_fogColor[2] = save[2]; g_fogStart = save[3]; g_fogEnd = save[4];
}
static DWORD g_tssShadow[8][32];
static const int k_sbPixelRS[] = { 7, 14, 15, 19, 20, 23, 24, 25, 26, 27, 36, 37, 38, 60 };
#define SB_NRS ((int)(sizeof(k_sbPixelRS)/sizeof(k_sbPixelRS[0])))
struct BobStateBlock { int used; DWORD type; DWORD rs[SB_NRS]; DWORD tss[8][32]; unsigned long applies; };
#define BOB_SB_MAX 4096
static BobStateBlock g_sb[BOB_SB_MAX];
static void bob_shadow_defaults(void) {
	static int done = 0; if (done) return; done = 1;
	g_rsShadow[7] = 1; g_rsShadow[14] = 1; g_rsShadow[19] = 2 ; g_rsShadow[20] = 1 ; g_rsShadow[23] = 4 ;
	g_rsShadow[25] = 8 ; g_rsShadow[37] = 0x3f800000 ; g_rsShadow[38] = 0x3f800000;
	for (int s = 0; s < 8; s++) { g_tssShadow[s][1] = s ? 1 : 4; g_tssShadow[s][4] = s ? 1 : 2;
		g_tssShadow[s][2] = 2 ; g_tssShadow[s][3] = 1 ; g_tssShadow[s][5] = 2; g_tssShadow[s][6] = 1;
		g_tssShadow[s][11] = s; g_tssShadow[s][12] = g_tssShadow[s][13] = g_tssShadow[s][14] = 1; }
	g_tssShadow[0][3] = 0 ; g_tssShadow[0][6] = 0;
}
static HRESULT DEV_SetRenderState(IDirect3DDevice7*, D3DRENDERSTATETYPE st, DWORD v) {
	const DWORD hzv = (DWORD)bob_hz_render_state((int)st, (unsigned long)v);
	bob_shadow_defaults(); if ((unsigned)st < 256) g_rsShadow[(unsigned)st] = v;
	switch ((int)st) {
		case 27: g_devAlphaBlend=(int)v; if(g_win){ if(v) glEnable(GL_BLEND); else glDisable(GL_BLEND);} break;
		case 7:  g_zEnable=(v!=0); break;
		case 14: g_zWrite =(v!=0); break;
		case 19: g_srcBlend=gl_blend(v); break;
		case 20: g_dstBlend=gl_blend(v); break;
		case 28: g_fogEnable=(int)v; break;
		case 34: g_fogColor[2]=(hzv&0xff)/255.f; g_fogColor[1]=((hzv>>8)&0xff)/255.f;
		         g_fogColor[0]=((hzv>>16)&0xff)/255.f; g_fogColor[3]=1.f; break;
		case 35: g_fogTableMode=(int)v; break;
		case 36: g_fogStart=*(float*)&hzv; break;
		case 37: g_fogEnd=*(float*)&hzv; break;
		case 38: g_fogDensity=*(float*)&v; break;
		case 140: g_fogVertMode=(int)v; break;
		case 15: g_alphaTest=(int)v; break;
		case 24: g_alphaRef=(v&0xff)/255.f; break;
		case 25: { static const GLenum cmp[]={GL_NEVER,GL_NEVER,GL_LESS,GL_EQUAL,GL_LEQUAL,GL_GREATER,GL_NOTEQUAL,GL_GEQUAL,GL_ALWAYS};
			g_alphaFunc = (v>=1&&v<=8)?cmp[v]:GL_GREATER; } break;
		default: break;
	}
	if (getenv("BOB_TRACE_CKEY") && ((int)st==15||(int)st==24||(int)st==25)) {
		static int n=0; if(n++<12) fprintf(stderr,"[atest] st=%d v=%u -> enable=%d ref=%.2f\n",(int)st,(unsigned)v,g_alphaTest,g_alphaRef); }
	if (getenv("BOB_TRACE_FOG") && ((int)st==28||(int)st==34||(int)st==35||(int)st==36||(int)st==37||(int)st==140))
		fprintf(stderr,"[fog] st=%d v=0x%08x  enable=%d color=(%.2f,%.2f,%.2f) start=%.3f end=%.3f tbl=%d vtx=%d\n",
			(int)st,(unsigned)v,g_fogEnable,g_fogColor[0],g_fogColor[1],g_fogColor[2],g_fogStart,g_fogEnd,g_fogTableMode,g_fogVertMode);
	return D3D_OK;
}
static HRESULT DEV_GetRenderState(IDirect3DDevice7*, D3DRENDERSTATETYPE, LPDWORD v) { if(v)*v=0; return D3D_OK; }
static HRESULT DEV_SetTextureStageState(IDirect3DDevice7*, DWORD stage, D3DTEXTURESTAGESTATETYPE type, DWORD val) {
	bob_shadow_defaults(); if (stage < 8 && (unsigned)type < 32) g_tssShadow[stage][(unsigned)type] = val;
	if (getenv("BOB_TRACE_TSS")) { static int n=0; if(n++<40)
		fprintf(stderr,"[tss] stage=%lu type=%d val=%lu\n",(unsigned long)stage,(int)type,(unsigned long)val); }
	if (stage < 8) {
		if (type == D3DTSS_ADDRESS)  { g_tssAddrU[stage] = g_tssAddrV[stage] = val;
			if (stage == 0 && val == 3 && g_devTex[0]) g_devTex[0]->isLandTex = 1; }
		else if (type == D3DTSS_ADDRESSU) g_tssAddrU[stage] = val;
		else if (type == D3DTSS_ADDRESSV) g_tssAddrV[stage] = val;
	}
	return D3D_OK;
}
static GLenum d3d_addr_to_gl(DWORD a) {
	switch (a) { case 2: return GL_MIRRORED_REPEAT; case 3: case 4: return GL_CLAMP_TO_EDGE;
	             default: return GL_REPEAT; }
}
static HRESULT DEV_GetTextureStageState(IDirect3DDevice7*, DWORD, D3DTEXTURESTAGESTATETYPE, LPDWORD v) { if(v)*v=0; return D3D_OK; }
static HRESULT DEV_SetTransform(IDirect3DDevice7*, D3DTRANSFORMSTATETYPE, LPD3DMATRIX) { return D3D_OK; }
static HRESULT DEV_SetTexture(IDirect3DDevice7*, DWORD stage, LPDIRECTDRAWSURFACE7 tex) {
	if (stage<8) g_devTex[stage]=(GLSurface7*)tex;
	if (getenv("BOB_TRACE_SETTEX") && stage==0 && tex) {
		GLSurface7* s=(GLSurface7*)tex;
		int bad = (s->w<=0||s->w>4096||s->h<=0||s->h>4096||s->bpp<=0||s->bpp>32);
		static int gn=0; long minFrame=atol(getenv("BOB_TRACE_SETTEX"));
		if (bad && g_frameNo>=minFrame && gn++<4) {
			fprintf(stderr,"[settex-gameplay] frame=%ld GARBAGE surf=%p w=%d h=%d bpp=%d glTex=%u vtbl=%p ours-vtbl=%p magic=0x%x %s\n",
				g_frameNo,(void*)tex,s->w,s->h,s->bpp,(unsigned)s->glTex,(void*)s->lpVtbl,(void*)&g_surfVtbl,
				s->magic, s->magic==GLSURF_MAGIC?"(OUR SURFACE, fields corrupt)":"(NOT our surface / bad ptr)");
			void* bt[24]; int nb=backtrace(bt,24); backtrace_symbols_fd(bt,nb,2);
		}
		static int n=0; if(bad && n++<3) {
			fprintf(stderr,"[settex] GARBAGE surf=%p w=%d h=%d bpp=%d glTex=%u vtbl=%p\n",
				(void*)tex,s->w,s->h,s->bpp,(unsigned)s->glTex,(void*)s->lpVtbl);
			void* bt[24]; int nb=backtrace(bt,24); backtrace_symbols_fd(bt,nb,2); } }
	return D3D_OK;
}
static HRESULT DEV_SetMaterial(IDirect3DDevice7*, LPD3DMATERIAL7) { return D3D_OK; }
static HRESULT DEV_SetLight(IDirect3DDevice7*, DWORD, LPD3DLIGHT7) { return D3D_OK; }
static HRESULT DEV_LightEnable(IDirect3DDevice7*, DWORD, BOOL) { return D3D_OK; }

static unsigned g_tbSrc[8], g_tbDst[8]; static long g_tbN[8]; static int g_tbNum = 0;
static void bob_texblack_note_blend(unsigned sf, unsigned df) {
	for (int i = 0; i < g_tbNum; i++) if (g_tbSrc[i]==sf && g_tbDst[i]==df) { g_tbN[i]++; return; }
	if (g_tbNum < 8) { g_tbSrc[g_tbNum]=sf; g_tbDst[g_tbNum]=df; g_tbN[g_tbNum]=1; g_tbNum++; }
}
static void bob_texblack_dump_blend(void) {
	for (int i = 0; i < g_tbNum; i++)
		fprintf(stderr, "[texblack]   blendFunc src=0x%x dst=0x%x quads=%ld\n", g_tbSrc[i], g_tbDst[i], g_tbN[i]);
}

#include <cmath>
#include <vector>
#include <unordered_map>
static int bob_persp_off(void)
{
	static int base = -1, every = 0;
	if (base < 0) { base = getenv("BOB_NO_PERSP") ? 1 : 0;
		const char* e = getenv("BOB_PERSP_FLIP_EVERY"); every = e ? atoi(e) : 0; }
	if (every > 0 && ((g_frameNo / every) & 1)) return !base;
	return base;
}
static void bob_landmip_apply(GLSurface7* t)
{
	static int every = -1; if (every < 0) { const char* e = getenv("BOB_LANDMIP_FLIP_EVERY"); every = e ? atoi(e) : 0; }
	if (!every || !t || !t->isLandTex || !t->glMips) return;
	glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, ((g_frameNo / every) & 1) ? GL_LINEAR : GL_LINEAR_MIPMAP_LINEAR);
}
static const float* bob_persp_positions(const unsigned char* base, DWORD n, int stride, int posOff, int keepZ)
{
	static float* h = 0; static DWORD cap = 0;
	if (n > cap) { cap = n + 256; h = (float*)realloc(h, (size_t)cap * 4 * sizeof(float)); }
	for (DWORD i = 0; i < n; ++i) {
		const float* s = (const float*)(base + (size_t)i * stride + posOff);
		const float rhw = s[3];
		const float w = (rhw > 1e-30f && rhw < 1e30f) ? 1.0f / rhw : 1.0f;
		h[i*4+0] = s[0] * w; h[i*4+1] = s[1] * w; h[i*4+2] = keepZ ? s[2] * w : 0.0f; h[i*4+3] = w;
	}
	return h;
}
struct BobSwimPt { unsigned long long key; double tx, ty, ex, ey; };
static std::vector<BobSwimPt> g_bswimCur;
static std::unordered_multimap<unsigned long long, BobSwimPt> g_bswimPrev;
static long g_bswimN = 0, g_bswimGE1 = 0; static double g_bswimSum = 0, g_bswimMax = 0;
static long g_bpT[2], g_bpBad; static double g_bpSum[2], g_bpMax[2];
static int bob_persp_trace(void)
{ static int t = -1; if (t < 0) { const char* e = getenv("BOB_TRACE_PERSP"); t = e ? (atoi(e) > 0 ? atoi(e) : 60) : 0; } return t; }
static void bob_persp_frame_end(void)
{
	const int every = bob_persp_trace(); if (!every) return;
	for (size_t i = 0; i < g_bswimCur.size(); ++i) {
		const BobSwimPt& c = g_bswimCur[i];
		auto rg = g_bswimPrev.equal_range(c.key);
		double best = 40.0 * 40.0; const BobSwimPt* bp = 0;
		for (auto it = rg.first; it != rg.second; ++it) {
			const double dd = (it->second.tx - c.tx)*(it->second.tx - c.tx) + (it->second.ty - c.ty)*(it->second.ty - c.ty);
			if (dd < best) { best = dd; bp = &it->second; } }
		if (bp) { const double sd = hypot(c.ex - bp->ex, c.ey - bp->ey);
			g_bswimN++; g_bswimSum += sd; if (sd > g_bswimMax) g_bswimMax = sd; if (sd >= 1.0) g_bswimGE1++; }
	}
	g_bswimPrev.clear();
	for (size_t i = 0; i < g_bswimCur.size(); ++i) g_bswimPrev.insert(std::make_pair(g_bswimCur[i].key, g_bswimCur[i]));
	g_bswimCur.clear();
	if ((g_frameNo % every) == 0 && (g_bpT[0] || g_bpT[1])) {
		fprintf(stderr, "[persp] frame %ld (%s): texel-at-centroid displacement under AFFINE mapping, screen px -- "
			"landscape (IS_LAND textures): %ld tris mean %.2f max %.1f | other: %ld tris mean %.2f max %.1f | bad rhw %ld\n",
			g_frameNo, bob_persp_off() ? "BOB_NO_PERSP: drawn affine" : "drawn perspective-correct",
			g_bpT[1], g_bpT[1] ? g_bpSum[1]/g_bpT[1] : 0.0, g_bpMax[1], g_bpT[0], g_bpT[0] ? g_bpSum[0]/g_bpT[0] : 0.0, g_bpMax[0], g_bpBad);
		fprintf(stderr, "[persp]   SWIM (texture sliding over its geometry, frame to frame, world-fixed texel lattice "
			"points of every textured triangle): %ld matches, mean %.2f px/frame, max %.1f, %.0f%% >= 1 px/frame (%s)\n",
			g_bswimN, g_bswimN ? g_bswimSum / g_bswimN : 0.0, g_bswimMax, g_bswimN ? 100.0 * g_bswimGE1 / g_bswimN : 0.0,
			bob_persp_off() ? "this IS what is drawn" : "what affine WOULD draw; the fix draws 0");
		fflush(stderr);
		g_bpT[0] = g_bpT[1] = g_bpBad = 0; g_bpSum[0] = g_bpSum[1] = g_bpMax[0] = g_bpMax[1] = 0;
		g_bswimN = g_bswimGE1 = 0; g_bswimSum = g_bswimMax = 0;
	}
}
static void bob_persp_tri(const float* p0, const float* p1, const float* p2, const float* t0, const float* t1, const float* t2,
                          int tw, int th, int land, unsigned long long texKey)
{
	const float* p[3] = { p0, p1, p2 }; const float* q[3] = { t0, t1, t2 };
	double r[3], u[3], v[3], sx[3], sy[3], rs = 0;
	for (int k = 0; k < 3; ++k) { sx[k] = p[k][0]; sy[k] = p[k][1]; r[k] = p[k][3]; u[k] = q[k][0] * tw; v[k] = q[k][1] * th;
		if (!(r[k] > 0) || r[k] != r[k] || r[k] > 1e30) { g_bpBad++; return; } rs += r[k]; }
	const double ua = (u[0]+u[1]+u[2])/3, va = (v[0]+v[1]+v[2])/3;
	const double up = (u[0]*r[0]+u[1]*r[1]+u[2]*r[2])/rs, vp = (v[0]*r[0]+v[1]*r[1]+v[2]*r[2])/rs;
	const double ex1 = sx[1]-sx[0], ey1 = sy[1]-sy[0], ex2 = sx[2]-sx[0], ey2 = sy[2]-sy[0];
	const double det = ex1*ey2 - ex2*ey1; if (det > -4.0 && det < 4.0) return;
	const double du1 = u[1]-u[0], du2 = u[2]-u[0], dv1 = v[1]-v[0], dv2 = v[2]-v[0];
	const double Jux = (du1*ey2 - du2*ey1)/det, Juy = (du2*ex1 - du1*ex2)/det;
	const double Jvx = (dv1*ey2 - dv2*ey1)/det, Jvy = (dv2*ex1 - dv1*ex2)/det;
	const double jd = Jux*Jvy - Juy*Jvx; if (jd > -1e-9 && jd < 1e-9) return;
	const double du = up - ua, dv = vp - va;
	const double dx = ( Jvy*du - Juy*dv)/jd, dy = (-Jvx*du + Jux*dv)/jd;
	const double d = sqrt(dx*dx + dy*dy);
	if (!(d < 1e4)) return;
	g_bpT[land]++; g_bpSum[land] += d; if (d > g_bpMax[land]) g_bpMax[land] = d;
	const double uden = (u[1]-u[0])*(v[2]-v[0]) - (u[2]-u[0])*(v[1]-v[0]);
	if (uden > -1e-9 && uden < 1e-9) return;
	double umin = u[0], umax = u[0], vmin = v[0], vmax = v[0];
	for (int k = 1; k < 3; ++k) { if (u[k] < umin) umin = u[k]; if (u[k] > umax) umax = u[k]; if (v[k] < vmin) vmin = v[k]; if (v[k] > vmax) vmax = v[k]; }
	const double step = tw / 8.0; if (step <= 0) return;
	if (!((umax - umin) / step < 32) || !((vmax - vmin) / step < 32)) return;
	int budget = 64;
	for (double qu = ceil(umin/step)*step; qu <= umax && budget > 0; qu += step)
	for (double qv = ceil(vmin/step)*step; qv <= vmax && budget > 0; qv += step) {
		const double l1 = ((qu-u[0])*(v[2]-v[0]) - (u[2]-u[0])*(qv-v[0]))/uden;
		const double l2 = ((u[1]-u[0])*(qv-v[0]) - (qu-u[0])*(v[1]-v[0]))/uden;
		const double l0 = 1 - l1 - l2; if (l0 < 0 || l1 < 0 || l2 < 0) continue;
		budget--;
		const double w0 = l0*r[0], w1 = l1*r[1], w2 = l2*r[2], ws = w0+w1+w2;
		BobSwimPt sp; sp.key = (texKey * 1000003ull) ^ ((unsigned long long)(long long)llround(qu) << 20) ^ (unsigned long long)(long long)llround(qv);
		sp.tx = (w0*sx[0]+w1*sx[1]+w2*sx[2])/ws; sp.ty = (w0*sy[0]+w1*sy[1]+w2*sy[2])/ws;
		sp.ex = l0*sx[0]+l1*sx[1]+l2*sx[2] - sp.tx; sp.ey = l0*sy[0]+l1*sy[1]+l2*sy[2] - sp.ty;
		g_bswimCur.push_back(sp);
	}
}
static int bob_persp_is_land(GLSurface7* t)
{
	const int land = (t && t->isLandTex) ? 1 : 0;
	static int tr = -1; if (tr < 0) tr = getenv("BOB_TRACE_PERSP") ? 1 : 0;
	if (land && tr && t) { static const void* seen[64]; static int ns = 0; int k = 0;
		for (; k < ns; ++k) if (seen[k] == (const void*)t) break;
		if (k == ns && ns < 64) { seen[ns++] = (const void*)t;
			fprintf(stderr, "[persp] land texture %p %dx%d bpp=%d Amask=0x%04x ckey=%d isRTT=%d glMips=%d gameMipChain=%d\n",
				(void*)t, t->w, t->h, t->bpp, (unsigned)t->desc.ddpfPixelFormat.dwRGBAlphaBitMask, t->ckeyOn, t->isRTT,
				t->glMips, t->mip ? 1 : 0); } }
	return land;
}
static void bob_persp_measure(int prim, const unsigned char* base, DWORD nverts, const FvfLayout& L,
                              const unsigned short* idx, DWORD nidx, int tw, int th, int land, unsigned long long texKey)
{
	if (!bob_persp_trace() || !L.hasTex || tw <= 0 || th <= 0) return;
	if (prim != 4 && prim != 5 && prim != 6) return;
	const DWORD n = idx ? nidx : nverts; if (n < 3) return;
	#define BPV(i) ((const float*)(base + (size_t)(idx ? idx[i] : (i)) * L.stride + L.posOff))
	#define BPT(i) ((const float*)(base + (size_t)(idx ? idx[i] : (i)) * L.stride + L.texOff))
	if (prim == 4) { for (DWORD i = 0; i + 2 < n; i += 3) bob_persp_tri(BPV(i),BPV(i+1),BPV(i+2),BPT(i),BPT(i+1),BPT(i+2),tw,th,land,texKey); }
	else if (prim == 5) { for (DWORD i = 0; i + 2 < n; ++i) bob_persp_tri(BPV(i),BPV(i+1),BPV(i+2),BPT(i),BPT(i+1),BPT(i+2),tw,th,land,texKey); }
	else { for (DWORD i = 1; i + 1 < n; ++i) bob_persp_tri(BPV(0),BPV(i),BPV(i+1),BPT(0),BPT(i),BPT(i+1),tw,th,land,texKey); }
	#undef BPV
	#undef BPT
}

static PFNGLFOGCOORDPOINTERPROC p_glFogCoordPointer;
static int bob_tablefog_on = 0;
static int bob_tablefog_begin(const unsigned char* base, DWORD n, int stride, int posOff, int is2D) {
	static int mode = -1; if (mode < 0) {
		mode = getenv("BOB_NO_TABLEFOG") || getenv("BOB_FOG") ? 0 : 1;
		if (mode) { p_glFogCoordPointer = (PFNGLFOGCOORDPOINTERPROC) SDL_GL_GetProcAddress("glFogCoordPointer");
			if (!p_glFogCoordPointer) { mode = 0; fprintf(stderr, "[tablefog] glFogCoordPointer UNAVAILABLE -- no fog\n"); } } }
	bob_tablefog_on = 0;
	static int fogAB = -1; if (fogAB < 0) fogAB = getenv("BOB_TABLEFOG_AB") ? 1 : 0;
	if (!mode || (fogAB && g_tablefog_suppress) || !is2D || !g_fogEnable || !base || !n) return 0;
	if (g_fogTableMode == 3 ? !(g_fogEnd > g_fogStart) : (g_fogTableMode != 1 && g_fogTableMode != 2)) return 0;
	static float* fc = 0; static DWORD cap = 0;
	if (n > cap) { cap = n + 256; fc = (float*)realloc(fc, cap * sizeof(float)); if (!fc) { cap = 0; return 0; } }
	float lo = 1e30f, hi = -1e30f;
	for (DWORD i = 0; i < n; i++) { const float* p = (const float*)(base + (size_t)i * stride + posOff);
		float w = p[3] > 1e-12f ? 1.f / p[3] : 1e12f; fc[i] = w; if (w < lo) lo = w; if (w > hi) hi = w; }
	glEnable(GL_FOG);
	if (g_fogTableMode == 3) { glFogi(GL_FOG_MODE, GL_LINEAR); glFogf(GL_FOG_START, g_fogStart); glFogf(GL_FOG_END, g_fogEnd); }
	else { glFogi(GL_FOG_MODE, g_fogTableMode == 1 ? GL_EXP : GL_EXP2); glFogf(GL_FOG_DENSITY, g_fogDensity); }
	glFogfv(GL_FOG_COLOR, g_fogColor);
	glFogi(GL_FOG_COORD_SRC, GL_FOG_COORD);
	glEnableClientState(GL_FOG_COORD_ARRAY); p_glFogCoordPointer(GL_FLOAT, 0, fc);
	bob_tablefog_on = 1;
	if (getenv("BOB_TRACE_TABLEFOG")) { static int k = 0; if (k++ < 12 || (k % 20000) == 0)
		fprintf(stderr, "[tablefog] draw %d mode=%d start=%.1f end=%.1f colour=(%.0f,%.0f,%.0f) eye depth %.1f..%.1f (n=%lu)\n",
		        k, g_fogTableMode, g_fogStart, g_fogEnd, g_fogColor[0]*255.f, g_fogColor[1]*255.f, g_fogColor[2]*255.f,
		        lo, hi, (unsigned long)n); }
	return 1;
}
static void bob_tablefog_end(void) {
	if (!bob_tablefog_on) return;
	glDisableClientState(GL_FOG_COORD_ARRAY); glFogi(GL_FOG_COORD_SRC, GL_FRAGMENT_DEPTH); glDisable(GL_FOG);
	bob_tablefog_on = 0;
}
typedef GLuint (*BobPfnCreateShader)(GLenum);
typedef void   (*BobPfnShaderSource)(GLuint, GLsizei, const char* const*, const GLint*);
typedef void   (*BobPfnCompileShader)(GLuint);
typedef void   (*BobPfnGetShaderiv)(GLuint, GLenum, GLint*);
typedef void   (*BobPfnGetShaderInfoLog)(GLuint, GLsizei, GLsizei*, char*);
typedef GLuint (*BobPfnCreateProgram)(void);
typedef void   (*BobPfnAttachShader)(GLuint, GLuint);
typedef void   (*BobPfnLinkProgram)(GLuint);
typedef void   (*BobPfnGetProgramiv)(GLuint, GLenum, GLint*);
typedef void   (*BobPfnGetProgramInfoLog)(GLuint, GLsizei, GLsizei*, char*);
typedef void   (*BobPfnUseProgram)(GLuint);
typedef GLint  (*BobPfnGetUniformLocation)(GLuint, const char*);
typedef void   (*BobPfnUniform1f)(GLint, GLfloat);
typedef void   (*BobPfnUniform1i)(GLint, GLint);
typedef void   (*BobPfnUniform3f)(GLint, GLfloat, GLfloat, GLfloat);
typedef void   (*BobPfnUniform4f)(GLint, GLfloat, GLfloat, GLfloat, GLfloat);
typedef void   (*BobPfnActiveTexture)(GLenum);
static struct {
	BobPfnCreateShader CreateShader; BobPfnShaderSource ShaderSource; BobPfnCompileShader CompileShader;
	BobPfnGetShaderiv GetShaderiv; BobPfnGetShaderInfoLog GetShaderInfoLog; BobPfnCreateProgram CreateProgram;
	BobPfnAttachShader AttachShader; BobPfnLinkProgram LinkProgram; BobPfnGetProgramiv GetProgramiv;
	BobPfnGetProgramInfoLog GetProgramInfoLog; BobPfnUseProgram UseProgram; BobPfnGetUniformLocation GetUniformLocation;
	BobPfnUniform1f Uniform1f; BobPfnUniform1i Uniform1i; BobPfnUniform3f Uniform3f; BobPfnUniform4f Uniform4f;
	BobPfnActiveTexture ActiveTexture;
} bl;
static struct {
	long   frame;
	float  R[9];
	float  p11, p22, p34, p44, kw;
	float  sx, sy, cx, cy;
	double vx, vy, vz;
	float  sun[3];
} g_lookView = { -1 };
extern "C" void bob_look_set_view(const float* R9, const float* P16, float sx, float sy, float cx, float cy,
                                  double vx, double vy, double vz, double sunx, double suny, double sunz)
{
	for (int i = 0; i < 9; i++) g_lookView.R[i] = R9[i];
	g_lookView.p11 = P16[0]; g_lookView.p22 = P16[5]; g_lookView.p34 = P16[11]; g_lookView.p44 = P16[15];
	{ static float kw = -1.f; if (kw < 0.f) { const char* e = getenv("BOB_LOOK_KW"); kw = e ? (float)atof(e) : 1.f; } g_lookView.kw = kw; }
	g_lookView.sx = sx; g_lookView.sy = sy; g_lookView.cx = cx; g_lookView.cy = cy;
	g_lookView.vx = vx; g_lookView.vy = vy; g_lookView.vz = vz;
	bob_hz_view_height(vy);
	double n = sqrt(sunx*sunx + suny*suny + sunz*sunz); if (n < 1e-9) n = 1.0;
	g_lookView.sun[0] = (float)(sunx/n); g_lookView.sun[1] = (float)(suny/n); g_lookView.sun[2] = (float)(sunz/n);
	g_lookView.frame = g_frameNo;
	if (getenv("BOB_TRACE_LOOK") && (g_frameNo % 300) == 0)
		fprintf(stderr, "[look] frame %ld view: P11=%.4f P22=%.4f P34=%.4f P44=%.4f (P21..P41 %.3g %.3g %.3g) vp s=(%.1f,%.1f) c=(%.1f,%.1f) "
		        "viewer=(%.0f,%.0f,%.0f) cm sun=(%.3f,%.3f,%.3f) R row2=(%.3f,%.3f,%.3f)\n", g_frameNo, P16[0], P16[5], P16[11], P16[15],
		        P16[4], P16[8], P16[12], sx, sy, cx, cy, vx, vy, vz, g_lookView.sun[0], g_lookView.sun[1], g_lookView.sun[2], R9[6], R9[7], R9[8]);
}
static int bob_look_parts(void)
{
	static int parts = -1;
	if (parts < 0) {
		const char* on = getenv("BOB_LOOK");
		const int DEFAULT_ON = 1;
		if (on ? atoi(on) == 0 : !DEFAULT_ON) parts = 0;
		else { const char* p = getenv("BOB_LOOK_PARTS"); if (!p) p = "hsd";
			parts = (strchr(p,'h')?1:0) | (strchr(p,'s')?2:0) | (strchr(p,'d')?4:0) | (strchr(p,'c')?8:0); }
		fprintf(stderr, "[look] TERRAIN-LOOK-1 %s (haze=%d shade=%d detail=%d cloudshadow=%d); BOB_LOOK=0 restores the old look\n",
		        parts ? "ON" : "OFF", parts & 1, (parts >> 1) & 1, (parts >> 2) & 1, (parts >> 3) & 1);
	}
	return parts;
}
static GLuint g_lookProg = 0, g_lookDetTex = 0; static int g_lookBroken = 0; static GLint g_lookZ = -1;
static GLint ul_Ov0, ul_Ov1, ul_OvT0, ul_OvT1; static GLuint g_lookOvTex[2]; static double g_lookOv[2][3]; static int g_lookOvN = 0;
static GLint ul_M0, ul_M1, ul_M2, ul_P, ul_Tex, ul_Det, ul_Sun, ul_Haze, ul_Glow, ul_Fog, ul_FogDen, ul_Par, ul_Cam, ul_Land, ul_Vis, ul_UseTex;
static const char* bob_look_vs =
	"#version 120\n"
	"uniform vec4 uM0, uM1, uM2;\n"
	"uniform vec4 uP;\n"
	"uniform vec2 uZ;\n"
	"varying vec3 vRel;\n"
	"varying float vEyeW;\n"
	"void main() {\n"
	"  gl_Position = ftransform();\n"
	"  gl_FrontColor = gl_Color;\n"
	"  gl_TexCoord[0] = gl_MultiTexCoord0;\n"
	"  float w = gl_Vertex.w;\n"
	"  vec2 s = gl_Vertex.xy / w;\n"
	"  float hw = w * uZ.x;\n"
	"  float zv = (hw - uZ.y);\n"
	"  vec4 v = vec4((s.x - uP.z) * uP.x * hw, (s.y - uP.w) * uP.y * hw, zv, 1.0);\n"
	"  vRel = vec3(dot(uM0, v), dot(uM1, v), dot(uM2, v));\n"
	"  vEyeW = gl_Vertex.w;\n"
	"}\n";
static const char* bob_look_fs =
	"#version 120\n"
	"uniform sampler2D uTex, uDet;\n"
	"uniform vec3 uSun, uHaze, uGlow;\n"
	"uniform vec4 uFog;\n"
	"uniform float uFogDen;\n"
	"uniform vec4 uPar;\n"
	"uniform vec4 uCam;\n"
	"uniform float uLand, uVis, uUseTex;\n"
	"uniform sampler2D uOvT0, uOvT1;\n"
	"uniform vec4 uOv0, uOv1;\n"
	"varying vec3 vRel;\n"
	"varying float vEyeW;\n"
	"vec4 ovl(sampler2D t, vec4 o, vec2 p) {\n"
	"  vec2 uv = vec2((p.x - o.x) * o.z, 1.0 - (p.y - o.y) * o.z);\n"
	"  if (o.w < 0.5 || uv.x < 0.0 || uv.y < 0.0 || uv.x > 1.0 || uv.y > 1.0) return vec4(0.0);\n"
	"  return texture2D(t, uv);\n"
	"}\n"
	"void main() {\n"
	"  vec4 c = gl_Color;\n"
	"  vec4 tx = uUseTex > 0.5 ? texture2D(uTex, gl_TexCoord[0].st) : vec4(1.0);\n"
	"  vec3 rel = vRel * 0.01;\n"
	"  if (uLand > 0.5 && (uOv0.w > 0.5 || uOv1.w > 0.5)) {\n"
	"    vec4 o = ovl(uOvT0, uOv0, rel.xz); vec4 o1 = ovl(uOvT1, uOv1, rel.xz); if (o1.a > o.a) o = o1;\n"
	"    tx.rgb = mix(tx.rgb, o.rgb, o.a);\n"
	"  }\n"
	"  c *= tx;\n"
	"  vec3 col = c.rgb;\n"
	"  float dist = length(rel);\n"
	"  if (uLand > 0.5) {\n"
	"    if (uPar.y > 0.0) {\n"
	"      vec3 n = cross(dFdx(rel), dFdy(rel));\n"
	"      float nl = length(n);\n"
	"      if (nl > 1e-6) { n /= nl; if (n.y < 0.0) n = -n;\n"
	"        float lit = 0.35 + 0.65 * max(dot(n, uSun), 0.0);\n"
	"        float ref = 0.35 + 0.65 * max(uSun.y, 0.25);\n"
	"        float s = clamp(lit / ref, 0.55, 1.35);\n"
	"        col *= mix(1.0, s, uPar.y); }\n"
	"    }\n"
	"    if (uPar.z > 0.0) {\n"
	"      vec2 wp = uCam.xz + rel.xz;\n"
	"      float d1 = texture2D(uDet, wp * (1.0/4.0)).r - 0.5;\n"
	"      float d2 = texture2D(uDet, wp * (1.0/32.0)).g - 0.5;\n"
	"      float d3 = texture2D(uDet, wp * (1.0/256.0)).b - 0.5;\n"
	"      float f1 = 1.0 - smoothstep(100.0, 900.0, dist);\n"
	"      float f2 = 1.0 - smoothstep(600.0, 5000.0, dist);\n"
	"      float f3 = 1.0 - smoothstep(8000.0, 30000.0, dist);\n"
	"      col *= 1.0 + uPar.z * (0.34 * d1 * f1 + 0.28 * d2 * f2 + 0.30 * d3 * f3);\n"
	"    }\n"
	"    if (uPar.w > 0.0) {\n"
	"      vec2 cp = (uCam.xz + rel.xz) * (1.0/4096.0) + vec2(0.011, 0.004) * uCam.w;\n"
	"      float k = texture2D(uDet, cp).b * 0.6 + texture2D(uDet, cp * 2.7).r * 0.4;\n"
	"      col *= 1.0 - uPar.w * 0.38 * smoothstep(0.52, 0.62, k);\n"
	"    }\n"
	"  }\n"
	"  if (uPar.x > 0.0) {\n"
	"    float H = 1500.0;\n"
	"    float hc = max(uCam.y, 0.0), hp = max(uCam.y + rel.y, 0.0), dh = hp - hc;\n"
	"    float od = abs(dh) < 1.0 ? exp(-hc / H) : (exp(-hc / H) - exp(-hp / H)) * H / dh;\n"
	"    float hf = 1.0 - exp(-dist / uVis * od);\n"
	"    vec3 vd = rel / max(dist, 1.0);\n"
	"    float mie = pow(max(dot(vd, uSun), 0.0), 6.0);\n"
	"    col = mix(col, mix(uHaze, uGlow, 0.6 * mie), hf * uPar.x);\n"
	"  }\n"
	"  if (uFog.z > 0.5) {\n"
	"    float z = vEyeW, f;\n"
	"    if (uFog.w > 2.5) f = clamp((uFog.y - z) / (uFog.y - uFog.x), 0.0, 1.0);\n"
	"    else if (uFog.w > 1.5) f = clamp(exp(-(uFogDen * z) * (uFogDen * z)), 0.0, 1.0);\n"
	"    else f = clamp(exp(-uFogDen * z), 0.0, 1.0);\n"
	"    col = mix(gl_Fog.color.rgb, col, f);\n"
	"  }\n"
	"  gl_FragColor = vec4(col, c.a);\n"
	"}\n";
static GLuint bob_look_shader(GLenum type, const char* src)
{
	GLuint sh = bl.CreateShader(type); bl.ShaderSource(sh, 1, &src, 0); bl.CompileShader(sh);
	GLint ok = 0; bl.GetShaderiv(sh, 0x8B81 , &ok);
	if (!ok) { char log[2048]; GLsizei n = 0; bl.GetShaderInfoLog(sh, sizeof log, &n, log);
		fprintf(stderr, "[look] shader compile FAILED -- the look stays off:\n%.*s\n", (int)n, log); return 0; }
	return sh;
}
static void bob_look_make_detail(void)
{
	const int N = 256; unsigned char* px = (unsigned char*)malloc((size_t)N * N * 4); if (!px) return;
	float* acc = (float*)calloc((size_t)N * N, sizeof(float)); if (!acc) { free(px); return; }
	unsigned seed = 0x5eed1940u;
	auto rnd = [&seed]() { seed = seed * 1664525u + 1013904223u; return (float)((seed >> 8) & 0xFFFF) / 65535.f; };
	for (int ch = 0; ch < 3; ch++) {
		for (int i = 0; i < N * N; i++) acc[i] = 0.f;
		float amp = 1.f, tot = 0.f;
		const int g0 = ch == 0 ? 32 : 8;
		for (int g = g0; g <= 128; g *= 2, amp *= (ch == 0 ? 0.62f : 0.55f)) {
			float* lat = (float*)malloc((size_t)g * g * sizeof(float)); if (!lat) break;
			for (int i = 0; i < g * g; i++) lat[i] = rnd();
			for (int y = 0; y < N; y++) for (int x = 0; x < N; x++) {
				float fx = (float)x * g / N, fy = (float)y * g / N; int ix = (int)fx, iy = (int)fy;
				float tx = fx - ix, ty = fy - iy; tx = tx*tx*(3.f-2.f*tx); ty = ty*ty*(3.f-2.f*ty);
				int x1 = (ix + 1) % g, y1 = (iy + 1) % g;
				float a = lat[iy*g+ix], b = lat[iy*g+x1], c = lat[y1*g+ix], d = lat[y1*g+x1];
				acc[y*N+x] += amp * ((a*(1.f-tx) + b*tx)*(1.f-ty) + (c*(1.f-tx) + d*tx)*ty);
			}
			tot += amp; free(lat);
		}
		float lo = 1e9f, hi = -1e9f; for (int i = 0; i < N * N; i++) { acc[i] /= tot; if (acc[i] < lo) lo = acc[i]; if (acc[i] > hi) hi = acc[i]; }
		double mean = 0; for (int i = 0; i < N * N; i++) { acc[i] = (acc[i] - lo) / (hi - lo > 1e-6f ? hi - lo : 1.f); mean += acc[i]; }
		mean /= N * N;
		for (int i = 0; i < N * N; i++) { float v = 0.5f + (acc[i] - (float)mean) * 1.15f; v = v < 0.f ? 0.f : v > 1.f ? 1.f : v;
			px[i*4+ch] = (unsigned char)(v * 255.f + 0.5f); }
	}
	for (int i = 0; i < N * N; i++) px[i*4+3] = 255;
	glGenTextures(1, &g_lookDetTex); glBindTexture(GL_TEXTURE_2D, g_lookDetTex);
	glTexParameteri(GL_TEXTURE_2D, GL_GENERATE_MIPMAP, GL_TRUE);
	glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_LINEAR_MIPMAP_LINEAR);
	glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_LINEAR);
	glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_REPEAT); glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_REPEAT);
	glTexImage2D(GL_TEXTURE_2D, 0, GL_RGBA8, N, N, 0, GL_RGBA, GL_UNSIGNED_BYTE, px);
	free(acc); free(px);
}
static int bob_look_init(void)
{
	if (g_lookProg) return 1;
	if (g_lookBroken) return 0;
	g_lookBroken = 1;
#define BL_GET(f) bl.f = (decltype(bl.f)) SDL_GL_GetProcAddress("gl" #f); if (!bl.f) { fprintf(stderr, "[look] gl" #f " UNAVAILABLE -- the look stays off\n"); return 0; }
	BL_GET(CreateShader) BL_GET(ShaderSource) BL_GET(CompileShader) BL_GET(GetShaderiv) BL_GET(GetShaderInfoLog)
	BL_GET(CreateProgram) BL_GET(AttachShader) BL_GET(LinkProgram) BL_GET(GetProgramiv) BL_GET(GetProgramInfoLog)
	BL_GET(UseProgram) BL_GET(GetUniformLocation) BL_GET(Uniform1f) BL_GET(Uniform1i) BL_GET(Uniform3f) BL_GET(Uniform4f)
	BL_GET(ActiveTexture)
#undef BL_GET
	GLuint vs = bob_look_shader(0x8B31 , bob_look_vs);
	GLuint fs = bob_look_shader(0x8B30 , bob_look_fs);
	if (!vs || !fs) return 0;
	GLuint p = bl.CreateProgram(); bl.AttachShader(p, vs); bl.AttachShader(p, fs); bl.LinkProgram(p);
	GLint ok = 0; bl.GetProgramiv(p, 0x8B82 , &ok);
	if (!ok) { char log[2048]; GLsizei n = 0; bl.GetProgramInfoLog(p, sizeof log, &n, log);
		fprintf(stderr, "[look] program link FAILED -- the look stays off:\n%.*s\n", (int)n, log); return 0; }
#define BL_U(v, name) v = bl.GetUniformLocation(p, name);
#define BL_U2(v, name) v = bl.GetUniformLocation(p, name);
	BL_U(ul_M0, "uM0") BL_U(ul_M1, "uM1") BL_U(ul_M2, "uM2") BL_U(ul_P, "uP") BL_U(ul_Tex, "uTex") BL_U(ul_Det, "uDet")
	BL_U(ul_Sun, "uSun") BL_U(ul_Haze, "uHaze") BL_U(ul_Glow, "uGlow") BL_U(ul_Fog, "uFog") BL_U(ul_FogDen, "uFogDen")
	BL_U(ul_Par, "uPar") BL_U(ul_Cam, "uCam") BL_U(ul_Land, "uLand") BL_U(ul_Vis, "uVis") BL_U(ul_UseTex, "uUseTex")
	g_lookZ = bl.GetUniformLocation(p, "uZ");
	BL_U2(ul_Ov0, "uOv0") BL_U2(ul_Ov1, "uOv1") BL_U2(ul_OvT0, "uOvT0") BL_U2(ul_OvT1, "uOvT1")
	{ const char* e = getenv("BOB_LOOK_OVERLAY"); char buf[1024]; snprintf(buf, sizeof buf, "%s", e ? e : "");
	  for (char* tok = strtok(buf, ","); tok && g_lookOvN < 2; tok = strtok(NULL, ",")) {
		int fd = ::open(tok, O_RDONLY); if (fd < 0) { fprintf(stderr, "[look] overlay %s: cannot open\n", tok); continue; }
		char hd[128] = {0}; int hn = 0; while (hn < 127 && read(fd, hd + hn, 1) == 1 && hd[hn] != '\n') hn++; hd[hn] = 0;
		int w = 0, h = 0; double u0 = 0, v0 = 0, sz = 0;
		if (sscanf(hd, "BOBOVL1 %d %d %lf %lf %lf", &w, &h, &u0, &v0, &sz) != 5 || w <= 0 || h <= 0 || w > 8192 || h > 8192 || sz <= 0) {
			fprintf(stderr, "[look] overlay %s: bad header\n", tok); ::close(fd); continue; }
		size_t nb = (size_t)w * h * 4; unsigned char* px = (unsigned char*)malloc(nb); size_t got = 0;
		while (px && got < nb) { ssize_t r = read(fd, px + got, nb - got); if (r <= 0) break; got += (size_t)r; }
		::close(fd);
		if (!px || got != nb) { fprintf(stderr, "[look] overlay %s: truncated\n", tok); free(px); continue; }
		glGenTextures(1, &g_lookOvTex[g_lookOvN]); glBindTexture(GL_TEXTURE_2D, g_lookOvTex[g_lookOvN]);
		glTexParameteri(GL_TEXTURE_2D, GL_GENERATE_MIPMAP, GL_TRUE);
		glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MIN_FILTER, GL_LINEAR_MIPMAP_LINEAR); glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_MAG_FILTER, GL_LINEAR);
		glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE); glTexParameteri(GL_TEXTURE_2D, GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE);
		glTexImage2D(GL_TEXTURE_2D, 0, GL_RGBA8, w, h, 0, GL_RGBA, GL_UNSIGNED_BYTE, px); free(px);
		g_lookOv[g_lookOvN][0] = u0; g_lookOv[g_lookOvN][1] = v0; g_lookOv[g_lookOvN][2] = sz;
		fprintf(stderr, "[look] overlay %d: %s %dx%d, world box u %.0f..%.0f m, v %.0f..%.0f m\n", g_lookOvN, tok, w, h, u0, u0 + sz, v0, v0 + sz);
		g_lookOvN++; } }
	GLint prevTex = 0; glGetIntegerv(GL_TEXTURE_BINDING_2D, &prevTex);
	bob_look_make_detail();
	glBindTexture(GL_TEXTURE_2D, (GLuint)prevTex);
	g_lookProg = p; g_lookBroken = 0;
	fprintf(stderr, "[look] program ready (detail texture %u)\n", g_lookDetTex);
	return 1;
}
static double g_lookChkH = 0, g_lookChkHmin = 1e30, g_lookChkHmax = -1e30, g_lookChkN = 0, g_lookChkNy = 0, g_lookChkNn = 0;
static void bob_look_rel(const float* q, float* rel)
{
	const float rhw = q[3]; const float w = (rhw > 1e-30f && rhw < 1e30f) ? 1.f / rhw : 1.f;
	const float hw = w * g_lookView.kw, zv = (hw - g_lookView.p44) / (g_lookView.p34 != 0.f ? g_lookView.p34 : 1.f);
	const float v[3] = { (q[0] - g_lookView.cx) / (g_lookView.sx * g_lookView.p11) * hw,
	                     (q[1] - g_lookView.cy) / (g_lookView.sy * g_lookView.p22) * hw, zv };
	const float* R = g_lookView.R;
	rel[0] = R[0]*v[0] + R[1]*v[1] + R[2]*v[2];
	rel[1] = R[3]*v[0] + R[4]*v[1] + R[5]*v[2];
	rel[2] = R[6]*v[0] + R[7]*v[1] + R[8]*v[2];
}
static int g_lookOn = 0;
static int bob_look_begin(const unsigned char* base, DWORD n, int stride, int posOff, int is2D, GLSurface7* t, int prim)
{
	g_lookOn = 0;
	const int parts = bob_look_parts();
	if (!parts || !is2D || g_curRT || !base || !n || g_lookView.frame != g_frameNo || bob_persp_off()) return 0;
	{ static int ab = -1; if (ab < 0) ab = getenv("BOB_LOOK_AB") ? 1 : 0; if (ab && g_tablefog_suppress) return 0; }
	const int land = (t && t->isLandTex) ? 1 : 0;
	if (!land && !((parts & 1) && bob_tablefog_on)) return 0;
	if (!bob_look_init()) return 0;
	bl.UseProgram(g_lookProg);
	static long lastF = -1; static float lastFog[9]; static int lastLand = -1, lastUseTex = -1; static float ovBox[2][3];
	if (lastF != g_frameNo) {
		lastF = g_frameNo; lastLand = -1; lastUseTex = -1; lastFog[0] = -12345.f;
		const float* R = g_lookView.R; const float pz = g_lookView.p34 != 0.f ? 1.f / g_lookView.p34 : 1.f;
		bl.Uniform4f(ul_M0, R[0], R[1], R[2]*pz, 0.f);
		bl.Uniform4f(ul_M1, R[3], R[4], R[5]*pz, 0.f);
		bl.Uniform4f(ul_M2, R[6], R[7], R[8]*pz, 0.f);
		bl.Uniform4f(ul_P, 1.f / (g_lookView.sx * g_lookView.p11), 1.f / (g_lookView.sy * g_lookView.p22), g_lookView.cx, g_lookView.cy);
		if (g_lookZ >= 0) { typedef void (*U2)(GLint, GLfloat, GLfloat); static U2 u2 = (U2)SDL_GL_GetProcAddress("glUniform2f");
			if (u2) u2(g_lookZ, g_lookView.kw, g_lookView.p44); }
		bl.Uniform1i(ul_Tex, 0); bl.Uniform1i(ul_Det, 1); bl.Uniform1i(ul_OvT0, 2); bl.Uniform1i(ul_OvT1, 3);
		bl.Uniform3f(ul_Sun, g_lookView.sun[0], g_lookView.sun[1], g_lookView.sun[2]);
		bl.Uniform4f(ul_Par, (parts & 1) ? 1.f : 0.f, (parts & 2) ? 1.f : 0.f, (parts & 4) ? 1.f : 0.f, (parts & 8) ? 1.f : 0.f);
		{ const double m = 409600.0;
		  double mx = fmod(g_lookView.vx, m); if (mx < 0) mx += m; double mz = fmod(g_lookView.vz, m); if (mz < 0) mz += m;
		  bl.Uniform4f(ul_Cam, (float)(mx * 0.01), (float)(g_lookView.vy * 0.01), (float)(mz * 0.01), (float)(SDL_GetTicks() % 3600000u) * 0.001f); }
		{ static float vis = -1.f; if (vis < 0.f) { const char* e = getenv("BOB_LOOK_VIS"); vis = e ? (float)atof(e) : 40000.f; if (vis < 100.f) vis = 100.f; }
		  bl.Uniform1f(ul_Vis, vis); }
		bl.ActiveTexture(GL_TEXTURE1); glBindTexture(GL_TEXTURE_2D, g_lookDetTex);
		for (int k = 0; k < 2; k++) if (k < g_lookOvN) {
			bl.ActiveTexture(GL_TEXTURE2 + k); glBindTexture(GL_TEXTURE_2D, g_lookOvTex[k]);
			ovBox[k][0] = (float)(g_lookOv[k][0] - g_lookView.vx * 0.01); ovBox[k][1] = (float)(g_lookOv[k][1] - g_lookView.vz * 0.01);
			ovBox[k][2] = (float)(1.0 / g_lookOv[k][2]); }
		bl.ActiveTexture(GL_TEXTURE0);
	}
	const int useTex = (t && glIsEnabled(GL_TEXTURE_2D)) ? 1 : 0;
	if (useTex != lastUseTex) { lastUseTex = useTex; bl.Uniform1f(ul_UseTex, useTex ? 1.f : 0.f); }
	if (land != lastLand) { lastLand = land; bl.Uniform1f(ul_Land, land ? 1.f : 0.f);
		for (int k = 0; k < 2; k++) { const GLint ul = k ? ul_Ov1 : ul_Ov0;
			if (k < g_lookOvN && land) bl.Uniform4f(ul, ovBox[k][0], ovBox[k][1], ovBox[k][2], 1.f); else bl.Uniform4f(ul, 0.f, 0.f, 0.f, 0.f); } }
	{ const float fk[9] = { g_fogStart, g_fogEnd, bob_tablefog_on ? 1.f : 0.f, (float)g_fogTableMode, g_fogDensity,
	                        g_fogColor[0], g_fogColor[1], g_fogColor[2], 0.f };
	  if (memcmp(fk, lastFog, sizeof fk) != 0) { memcpy(lastFog, fk, sizeof fk);
		bl.Uniform4f(ul_Fog, fk[0], fk[1], fk[2], fk[3]); bl.Uniform1f(ul_FogDen, fk[4]);
		const float* fc = g_fogColor;
		bl.Uniform3f(ul_Haze, fc[0]*0.85f + 0.15f*0.86f, fc[1]*0.85f + 0.15f*0.88f, fc[2]*0.85f + 0.15f*0.90f);
		bl.Uniform3f(ul_Glow, fc[0]*0.4f + 0.6f*1.00f, fc[1]*0.4f + 0.6f*0.96f, fc[2]*0.4f + 0.6f*0.86f); } }
	g_lookOn = 1;
	static int tr = -1; if (tr < 0) tr = getenv("BOB_TRACE_LOOK") ? 1 : 0;
	if (tr && land && n >= 3) {
		float a[3], b[3], c[3];
		bob_look_rel((const float*)(base + posOff), a);
		bob_look_rel((const float*)(base + (size_t)stride + posOff), b);
		bob_look_rel((const float*)(base + (size_t)2*stride + posOff), c);
		for (int k = 0; k < 3; k++) { const float* r = k == 0 ? a : k == 1 ? b : c;
			const double h = (g_lookView.vy + r[1]) * 0.01; g_lookChkH += h; g_lookChkN++;
			if (h < g_lookChkHmin) g_lookChkHmin = h; if (h > g_lookChkHmax) g_lookChkHmax = h; }
		const float e1[3] = { b[0]-a[0], b[1]-a[1], b[2]-a[2] }, e2[3] = { c[0]-a[0], c[1]-a[1], c[2]-a[2] };
		float nx = e1[1]*e2[2]-e1[2]*e2[1], ny = e1[2]*e2[0]-e1[0]*e2[2], nz = e1[0]*e2[1]-e1[1]*e2[0];
		const float nn = sqrtf(nx*nx+ny*ny+nz*nz); (void)prim;
		if (nn > 0) { g_lookChkNy += fabsf(ny) / nn; g_lookChkNn++; }
	}
	return 1;
}
static void bob_look_end(void)
{
	if (!g_lookOn) return;
	bl.UseProgram(0); g_lookOn = 0;
}
static void bob_look_frame_end(void)
{
	static int tr = -1; if (tr < 0) tr = getenv("BOB_TRACE_LOOK") ? 1 : 0;
	if (tr && g_lookChkN > 0 && (g_frameNo % 300) == 0) {
		fprintf(stderr, "[look] frame %ld ground check: %ld vertices, height above sea %.1f m mean (%.1f..%.1f), camera %.1f m, "
		        "mean |normal.y| %.3f over %ld triangles\n", g_frameNo, (long)g_lookChkN, g_lookChkH / g_lookChkN, g_lookChkHmin,
		        g_lookChkHmax, g_lookView.vy * 0.01, g_lookChkNn > 0 ? g_lookChkNy / g_lookChkNn : -1.0, (long)g_lookChkNn);
		fflush(stderr);
	}
	if ((g_frameNo % 300) == 0) { g_lookChkH = 0; g_lookChkN = 0; g_lookChkHmin = 1e30; g_lookChkHmax = -1e30; g_lookChkNy = 0; g_lookChkNn = 0; }
}
#include "bob_scenery.h"
extern "C" int bob_video_scenery_state(BobScnState* s)
{
	s->lookFrame = g_lookView.frame; s->frameNo = g_frameNo;
	for (int i = 0; i < 9; i++) s->R[i] = g_lookView.R[i];
	s->p11 = g_lookView.p11; s->p22 = g_lookView.p22; s->p34 = g_lookView.p34; s->p44 = g_lookView.p44;
	s->sx = g_lookView.sx; s->sy = g_lookView.sy; s->cx = g_lookView.cx; s->cy = g_lookView.cy;
	s->vx = g_lookView.vx; s->vy = g_lookView.vy; s->vz = g_lookView.vz;
	for (int i = 0; i < 3; i++) { s->sun[i] = g_lookView.sun[i]; s->fogColor[i] = g_fogColor[i]; }
	s->scrW = g_scrW; s->scrH = g_scrH; s->inRT = g_curRT ? 1 : 0;
	s->fogStart = g_fogStart; s->fogEnd = g_fogEnd; s->fogDensity = g_fogDensity; s->fogMode = g_fogTableMode;
	{ static int nf = -1; if (nf < 0) nf = (getenv("BOB_NO_TABLEFOG") || getenv("BOB_FOG")) ? 1 : 0; s->fogOn = (!nf && g_fogEnable) ? 1 : 0; }
	s->lookParts = bob_look_parts();
	{ static float vis = -1.f; if (vis < 0.f) { const char* e = getenv("BOB_LOOK_VIS"); vis = e ? (float)atof(e) : 40000.f; if (vis < 100.f) vis = 100.f; }
	  s->lookVis = vis; }
	return 1;
}
static inline void bob_scn_depth_check(const unsigned char* base, DWORD n, int stride, int posOff, int is2D, GLSurface7* t)
{
	if (!is2D || g_curRT || !base || n < 1 || g_lookView.frame != g_frameNo || !bob_scenery_trace_on()) return;
	static unsigned k = 0; if ((++k & 15) != 0) return;
	bob_scenery_depth_sample((const float*)(base + posOff), (t && t->isLandTex) ? 1 : 0);
	if (n > 2) bob_scenery_depth_sample((const float*)(base + (size_t)(n - 1) * stride + posOff), (t && t->isLandTex) ? 1 : 0);
}
static int g_ndReadX = -1, g_ndReadY = 0, g_ndWX = 0, g_ndWY = 0; static long g_ndWatchF = -1, g_ndLast = -1;
#define BOB_ENV_ONCE(name) ([]() -> const char* { static const char* v_ = getenv(name); return v_; }())
static const GLint* g_mdFirst = 0; static const GLsizei* g_mdCount = 0; static int g_mdN = 0;
typedef void (*PFN_bobMultiDrawArrays)(GLenum, const GLint*, const GLsizei*, GLsizei);
static PFN_bobMultiDrawArrays g_glMultiDrawArrays = 0;
static void draw_fvf(D3DPRIMITIVETYPE prim, const unsigned char* base, DWORD count, DWORD fvf) {
	{ extern long g_bobDrawsSincePresent; g_bobDrawsSincePresent++; }
	if (g_curRT) { g_rttDraws++;
		int ph = g_bob_mirror_phase; if (ph < 0 || ph > 2) ph = 0;
		g_rttDrawsPhase[ph]++; }
	if (!g_win || !base || !count) return;
	FvfLayout L = fvf_layout(fvf);
	if (!L.stride) return;
	int is2D = (fvf & BFVF_XYZRHW) != 0;
	if (is2D) { const char* otw=BOB_ENV_ONCE("BOB_ONLY_TEXW");
		if (otw) { int w=atoi(otw); if (!g_devTex[0] || g_devTex[0]->w!=w) return; } }
	if (is2D && count >= 3) {
		extern unsigned short g_lib3d_uniqueTextID; extern unsigned char g_lib3d_isMasked;
		extern unsigned long g_lib3d_isLand; extern const void* g_lib3d_map0;
		static int px = -1, py = -1, pinit = 0;
		if (!pinit) { pinit = 1; const char* e = BOB_ENV_ONCE("BOB_PIXPROBE");
			if (e) { px = atoi(e); const char* c = strchr(e, ','); if (c) py = atoi(c+1); } }
		if (px >= 0 && py >= 0) {
			float x0=1e9f,x1=-1e9f,y0=1e9f,y1=-1e9f;
			for (DWORD i=0;i<count;i++){ const float* q=(const float*)(base+(size_t)i*L.stride+L.posOff);
				if(q[0]<x0)x0=q[0]; if(q[0]>x1)x1=q[0]; if(q[1]<y0)y0=q[1]; if(q[1]>y1)y1=q[1]; }
			if (px>=x0 && px<=x1 && py>=y0 && py<=y1) {
				GLSurface7* pt = g_devTex[0];
				static const void* seen[32]; static int nseen=0; int dup=0;
				for (int k=0;k<nseen;k++) if (seen[k]==(const void*)pt) { dup=1; break; }
				if (!dup && nseen<32) { seen[nseen++]=(const void*)pt;
					fprintf(stderr,"[pixprobe] (%d,%d) covered by prim=%d count=%lu fvf=0x%lx "
						"bbox=(%.0f,%.0f)-(%.0f,%.0f) tex=%p glTex=%u %dx%d bpp=%d isRTT=%d ckey=%d "
						"uniqueTextID=0x%04x (type=%u idx=%u) masked=%u isLand=%lu\n",
						px,py,(int)prim,(unsigned long)count,(unsigned long)fvf,x0,y0,x1,y1,
						(void*)pt, pt?(unsigned)pt->glTex:0u, pt?pt->w:0, pt?pt->h:0, pt?pt->bpp:0,
						pt?pt->isRTT:0, pt?pt->ckeyOn:0,
						(unsigned)g_lib3d_uniqueTextID,
						(unsigned)(g_lib3d_uniqueTextID & 0xC000),
						(unsigned)(g_lib3d_uniqueTextID & 0x07FF),
						(unsigned)g_lib3d_isMasked, (unsigned long)g_lib3d_isLand);
					{ for (DWORD vi = 0; vi < count && vi < 8; vi++) {
						const float* qv = (const float*)(base + (size_t)vi*L.stride + L.posOff);
						fprintf(stderr, "[pixprobe]   v%lu = (%.1f, %.1f, %.4f)\n",
						        (unsigned long)vi, qv[0], qv[1], qv[2]); }
					  { GLint bs=0, bd=0, af=0; GLfloat ar=0; glGetIntegerv(GL_BLEND_SRC, &bs);
					    glGetIntegerv(GL_BLEND_DST, &bd); glGetIntegerv(GL_ALPHA_TEST_FUNC, &af);
					    glGetFloatv(GL_ALPHA_TEST_REF, &ar);
					    fprintf(stderr, "[pixprobe]   alphaMask=0x%08lx blend=%d src=0x%x dst=0x%x alphatest=%d func=0x%x ref=%.3f\n",
					            pt ? (unsigned long)pt->desc.ddpfPixelFormat.dwRGBAlphaBitMask : 0ul,
					            (int)glIsEnabled(GL_BLEND), bs, bd, (int)glIsEnabled(GL_ALPHA_TEST), af, ar); }
					  if (BOB_ENV_ONCE("BOB_PIXPROBE_BT")) {
						  fprintf(stderr, "[pixprobe]   --- caller ---\n"); fflush(stderr);
						  void* bt2[24]; int nb2 = backtrace(bt2, 24); backtrace_symbols_fd(bt2, nb2, 2);
					  }
					  fflush(stderr); }
					{ long imn = bob_imagemap_number_of(g_lib3d_map0);
					  if (imn >= 0) fprintf(stderr,"[pixprobe]   imagemap number = %ld (dir %ld, file %ld)\n",
					                        imn, imn >> 8, imn & 0xFF);
					  else fprintf(stderr,"[pixprobe]   imagemap number = (not in the table)\n");
					  fflush(stderr); }
					fflush(stderr);
					if (pt && pt->bits && pt->w > 0 && pt->h > 0) {
						char tp[96]; snprintf(tp,sizeof tp,"/tmp/pixprobe_%lx_%dx%d.ppm",
							(unsigned long)((size_t)pt & 0xffffff), pt->w, pt->h);
						int fd = ::open(tp, O_WRONLY|O_CREAT|O_TRUNC, 0644);
						if (fd >= 0) {
							char hd[64]; int hn = snprintf(hd,sizeof hd,"P6\n%d %d\n255\n",pt->w,pt->h);
							if (write(fd,hd,hn)<0){}
							const unsigned char* bp = (const unsigned char*)pt->bits;
							for (int yy=0; yy<pt->h; yy++) for (int xx=0; xx<pt->w; xx++) {
								unsigned char rgb[3] = {0,0,0};
								if (pt->bpp == 16) { unsigned short v = ((const unsigned short*)bp)[(size_t)yy*pt->w+xx];
									rgb[0]=(unsigned char)(((v>>10)&0x1f)<<3); rgb[1]=(unsigned char)(((v>>5)&0x1f)<<3); rgb[2]=(unsigned char)((v&0x1f)<<3); }
								else if (pt->bpp == 32) { const unsigned char* q=bp+((size_t)yy*pt->w+xx)*4;
									rgb[0]=q[2]; rgb[1]=q[1]; rgb[2]=q[0]; }
								if (write(fd,rgb,3)<0){}
							}
							close(fd);
							fprintf(stderr,"[pixprobe]   texture written -> %s\n", tp); fflush(stderr);
							if (BOB_ENV_ONCE("BOB_PIXPROBE_BT")) {
								fprintf(stderr,"[pixprobe]   --- caller ---\n"); fflush(stderr);
								void* bt[24]; int nb=backtrace(bt,24); backtrace_symbols_fd(bt,nb,2);
							}
						}
					} }
			}
		}
	}
	if (BOB_ENV_ONCE("BOB_TRACE_CLOUDZ") && is2D && L.hasTex && count>=3) {
		const float* p0=(const float*)(base+L.posOff);
		float zmin=1e9f,zmax=-1e9f,ymin=1e9f,ymax=-1e9f;
		for (DWORD i=0;i<count;i++){ const float* p=(const float*)(base+(size_t)i*L.stride+L.posOff);
			if(p[2]<zmin)zmin=p[2]; if(p[2]>zmax)zmax=p[2]; if(p[1]<ymin)ymin=p[1]; if(p[1]>ymax)ymax=p[1]; }
		static struct { long n; double zlo,zhi; float ylo,yhi; } world={0,1e9,-1e9,1e9f,-1e9f}, cock={0,1e9,-1e9,1e9f,-1e9f};
		GLSurface7* ct=g_devTex[0];
		auto* b = (ct && ct->isRTT) ? &world : &cock;
		b->n++; if(zmin<b->zlo)b->zlo=zmin; if(zmax>b->zhi)b->zhi=zmax; if(ymin<b->ylo)b->ylo=ymin; if(ymax>b->yhi)b->yhi=ymax;
		(void)p0;
		static long calls=0;
		if (++calls % 4000 == 0) fprintf(stderr,
			"[cloudz] WORLD/terrain(isRTT) n=%ld z[%.4f..%.4f] scrY[%.0f..%.0f]  COCKPIT/overlay n=%ld z[%.4f..%.4f] scrY[%.0f..%.0f]\n",
			world.n,world.zlo,world.zhi,world.ylo,world.yhi, cock.n,cock.zlo,cock.zhi,cock.ylo,cock.yhi);
	}
	{
		static long s_ntEvery = -2;
		if (s_ntEvery == -2) { const char* e = BOB_ENV_ONCE("BOB_TRACE_NOTEX"); s_ntEvery = e ? atol(e) : -1; }
		if (s_ntEvery > 0 && count >= 3) {
			static long dTex = 0, dNoTex = 0, nCalls = 0;
			if (L.hasTex && g_devTex[0]) dTex++; else dNoTex++;
			if (++nCalls % s_ntEvery == 0) {
				static long pT = 0, pN = 0;
				const long iT = dTex - pT, iN = dNoTex - pN; pT = dTex; pN = dNoTex;
				fprintf(stderr, "[notex] DRAWS textured=%ld untextured=%ld   | this interval: +%ld textured "
				                "+%ld untextured (%.1f%% untextured)%s\n",
				        dTex, dNoTex, iT, iN,
				        (iT + iN) ? (100.0 * iN / (double)(iT + iN)) : 0.0,
				        (dTex == 0 && dNoTex == 0) ? "   <-- NEVER CALLED" : "");
				fflush(stderr);
			}
		}
	}
	{
		static long s_tbEvery = -2;
		if (s_tbEvery == -2) { const char* e = BOB_ENV_ONCE("BOB_TRACE_TEXBLACK"); s_tbEvery = e ? atol(e) : -1; }
		if (s_tbEvery > 0 && L.hasTex && count >= 3) {
			GLSurface7* t = g_devTex[0];
			static const void* keys[512]; static int vals[512]; static int nkeys = 0;
			int cls = -1;
			if (t && t->bits && t->w > 0 && t->h > 0) {
				for (int i = 0; i < nkeys; i++) if (keys[i] == (const void*)t) { cls = vals[i]; break; }
				if (cls < 0) {
					unsigned long acc = 0; int n = 0;
					const unsigned char* b = (const unsigned char*)t->bits;
					size_t px = (size_t)t->w * t->h, step = px > 4096 ? px / 4096 : 1;
					int bpp = t->bpp ? t->bpp : 16;
					for (size_t i = 0; i < px; i += step) {
						if (bpp >= 32) { const unsigned char* q = b + i*4; acc += q[0]+q[1]+q[2]; }
						else           { unsigned short v = ((const unsigned short*)b)[i];
						                 acc += ((v>>11)&0x1f)*8 + ((v>>5)&0x3f)*4 + (v&0x1f)*8; }
						n++;
					}
					int mean = n ? (int)(acc / (unsigned long)(3*n)) : 0;
					cls = mean < 8 ? 0 : (mean < 32 ? 1 : 2);
					if (nkeys < 512) { keys[nkeys] = (const void*)t; vals[nkeys] = cls; nkeys++; }
				}
			}
			static long cnt[4] = {0,0,0,0}, calls = 0;
			cnt[cls < 0 ? 3 : cls]++;
			static int bw[16], bh[16], bbpp[16]; static unsigned bamask[16];
			static long bn[16], bblend[16], bckey[16], balpha[16], bacount[16]; static unsigned bcaps[16]; static int bmip[16]; static int nbd = 0;
			if (cls == 0 && t) {
				int found = -1;
				for (int i = 0; i < nbd; i++) if (bw[i] == t->w && bh[i] == t->h) { found = i; break; }
				if (found < 0 && nbd < 16) { found = nbd++; bw[found] = t->w; bh[found] = t->h; bn[found] = 0; bblend[found] = 0; bckey[found] = 0; bbpp[found] = 0; bamask[found] = 0; balpha[found] = 0; bacount[found] = 0; bcaps[found] = 0; bmip[found] = 0; }
				if (found >= 0) { bn[found]++; if (g_devAlphaBlend) bblend[found]++;
				                  if (t->ckeyOn) bckey[found]++; bbpp[found] = t->bpp;
				                  bamask[found] = (unsigned)t->desc.ddpfPixelFormat.dwRGBAlphaBitMask;
				                  bcaps[found] = (unsigned)t->desc.ddsCaps.dwCaps;
				                  bmip[found] = t->isMip;
				                  if (L.hasCol) { unsigned dc = *(const unsigned*)(base + L.colOff);
				                                  balpha[found] += (dc >> 24) & 0xff; bacount[found]++; } }
				if (g_devAlphaBlend) bob_texblack_note_blend((unsigned)g_srcBlend, (unsigned)g_dstBlend);
			}
			if (++calls % s_tbEvery == 0) {
				fprintf(stderr, "[texblack] quads: blackTex=%ld darkTex=%ld normalTex=%ld noTex=%ld (surfaces seen=%d)\n",
					cnt[0], cnt[1], cnt[2], cnt[3], nkeys);
				for (int i = 0; i < nbd; i++) {
					fprintf(stderr, "[texblack]   blackTex dims %dx%d bpp=%d alphaMask=0x%x quads=%ld (blended=%ld colourKeyed=%ld) meanVertexAlpha=%ld\n",
						bw[i], bh[i], bbpp[i], bamask[i], bn[i], bblend[i], bckey[i],
						bacount[i] ? balpha[i]/bacount[i] : -1);
					fprintf(stderr, "[texblack]     -> caps=0x%x isMip=%d\n", bcaps[i], bmip[i]);
				}
				bob_texblack_dump_blend();
			}
		}
	}
	if (BOB_ENV_ONCE("BOB_TRACE_COL") && is2D && L.hasCol && count>=3) {
		int tw=g_devTex[0]?g_devTex[0]->w:0;
		unsigned d=*(const unsigned*)(base+L.colOff);
		static struct { int w; long n; long r,g,b; } buk[16]; static int nb=0; static long calls=0;
		int bi=-1; for(int k=0;k<nb;k++) if(buk[k].w==tw){bi=k;break;}
		if(bi<0&&nb<16){bi=nb++; buk[bi].w=tw; buk[bi].n=0; buk[bi].r=buk[bi].g=buk[bi].b=0;}
		if(bi>=0){ buk[bi].n++; buk[bi].r+=(d>>16)&0xff; buk[bi].g+=(d>>8)&0xff; buk[bi].b+=d&0xff; }
		if (++calls == 6000) for(int k=0;k<nb;k++) if(buk[k].n) fprintf(stderr,
			"[col] tex%dw quads=%ld meanDiffuse=(%ld,%ld,%ld)\n",
			buk[k].w,buk[k].n,buk[k].r/buk[k].n,buk[k].g/buk[k].n,buk[k].b/buk[k].n);
	}
	if (BOB_ENV_ONCE("BOB_TRACE_FVF")) {
		static int n2d=0, n3d=0;
		static float gminx=1e9f,gminy=1e9f,gmaxx=-1e9f,gmaxy=-1e9f; static int textured=0, untex=0;
		if (is2D) {
			for (DWORD i=0;i<count;i++){ const float* p=(const float*)(base+(size_t)i*L.stride+L.posOff);
				if(p[0]<gminx)gminx=p[0]; if(p[0]>gmaxx)gmaxx=p[0]; if(p[1]<gminy)gminy=p[1]; if(p[1]>gmaxy)gmaxy=p[1]; }
			if (g_devTex[0]) textured++; else untex++;
		}
		if (!is2D) n3d++; else n2d++;
		static struct { GLuint id; int w,h; long n; float ymin,ymax; } seen[24]; static int nseen=0;
		if (is2D && g_devTex[0] && count>=3 && L.hasTex && g_devTex[0]->glTex) {
			float maxx=-1e9f,minx=1e9f,maxy=-1e9f,miny=1e9f;
			for(DWORD i=0;i<count;i++){const float* p=(const float*)(base+(size_t)i*L.stride+L.posOff);
				if(p[0]<minx)minx=p[0]; if(p[0]>maxx)maxx=p[0]; if(p[1]<miny)miny=p[1]; if(p[1]>maxy)maxy=p[1];}
			GLSurface7* tt=g_devTex[0];
			int idx=-1; for(int k=0;k<nseen;k++) if(seen[k].id==tt->glTex){idx=k;break;}
			if(idx<0 && nseen<24){ idx=nseen++;
				seen[idx].id=tt->glTex; seen[idx].w=tt->w; seen[idx].h=tt->h; seen[idx].n=0; seen[idx].ymin=1e9f; seen[idx].ymax=-1e9f;
				if(tt->bits){ char path[64]; snprintf(path,sizeof(path),"/tmp/bobtex_seen%d.ppm",idx);
					int fd=::open(path,O_WRONLY|O_CREAT|O_TRUNC,0644);
					if(fd>=0){ char hdr[64]; int hn=snprintf(hdr,sizeof(hdr),"P6\n%d %d\n255\n",tt->w,tt->h); if(write(fd,hdr,hn)<0){}
						for(int i=0;i<tt->w*tt->h;i++){ unsigned char rgb[3];
							if(tt->bpp==16){ unsigned short p=((unsigned short*)tt->bits)[i]; rgb[0]=((p>>11)&0x1f)<<3; rgb[1]=((p>>5)&0x3f)<<2; rgb[2]=(p&0x1f)<<3; }
							else { unsigned p=((unsigned*)tt->bits)[i]; rgb[0]=(p>>16)&0xff; rgb[1]=(p>>8)&0xff; rgb[2]=p&0xff; }
							if(write(fd,rgb,3)<0){} }
						close(fd); fprintf(stderr,"[texseen] #%d %dx%d bpp%d -> %s\n",idx,tt->w,tt->h,tt->bpp,path); }
				}
			}
			if(idx>=0){ seen[idx].n++; if(miny<seen[idx].ymin)seen[idx].ymin=miny; if(maxy>seen[idx].ymax)seen[idx].ymax=maxy; }
			static float bestArea=-1; static int bw=0,bh=0; static float bz=0; static unsigned bcol=0; static float bu=0,bv=0; static float bminy=0,bmaxy=0;
			float area=(maxx-minx)*(maxy-miny);
			if(area>bestArea){ bestArea=area; bw=tt->w; bh=tt->h;
				const float* p0=(const float*)(base+L.posOff); bz=p0[2];
				if(L.hasCol){ bcol=*(const unsigned*)(base+L.colOff); }
				float uu0=1e9f,uu1=-1e9f,vv0=1e9f,vv1=-1e9f;
				for(DWORD i=0;i<count;i++){const float* fi=(const float*)(base+(size_t)i*L.stride+L.texOff);
					if(fi[0]<uu0)uu0=fi[0]; if(fi[0]>uu1)uu1=fi[0]; if(fi[1]<vv0)vv0=fi[1]; if(fi[1]>vv1)vv1=fi[1];}
				bu=uu1-uu0; bv=vv1-vv0; bminy=miny; bmaxy=maxy; }
			if (BOB_ENV_ONCE("BOB_DUMP_FRAME") && (n2d+n3d)==atoi(BOB_ENV_ONCE("BOB_DUMP_FRAME"))*38) {
				fprintf(stderr,"[bigquad] area=%.0f tex=%dx%d z=%.4f diffuse=0x%08x uv-SPAN=(%.3f,%.3f) scrY[%.0f..%.0f]\n",bestArea,bw,bh,bz,bcol,bu,bv,bminy,bmaxy);
			}
			static int gd=0;
			if (tt->w==32 && tt->h==32 && gd<12) { gd++;
				int ntex=(fvf & 0xf00)>>8;
				fprintf(stderr,"[gtile] ntex=%d scr[%.0f..%.0f,%.0f..%.0f]\n",ntex,minx,maxx,miny,maxy);
				for (int set=0; set<ntex && set<3; set++){
					fprintf(stderr,"        set%d:",set);
					for (DWORD i=0;i<count && i<4;i++){ const float* f=(const float*)(base+(size_t)i*L.stride+L.texOff+set*8);
						fprintf(stderr," (%.3f,%.3f)",f[0],f[1]); }
					fprintf(stderr,"\n"); }
			}
		}
		static bool texreported=false;
		if (BOB_ENV_ONCE("BOB_DUMP_FRAME") && (n2d+n3d)>=atoi(BOB_ENV_ONCE("BOB_DUMP_FRAME"))*38 && !texreported) {
			texreported=true;
			for(int k=0;k<nseen;k++) fprintf(stderr,"[texuse] #%d %dx%d quads=%ld screenY[%.0f..%.0f]\n",k,seen[k].w,seen[k].h,seen[k].n,seen[k].ymin,seen[k].ymax);
		}
		static int rep=0; if ((n2d+n3d)%1000==0 && rep++<8) {
			fprintf(stderr,"[fvf] 2D=%d 3D=%d  ALL-quad bounds x[%.0f..%.0f] y[%.0f..%.0f] (scr %dx%d) textured=%d untex=%d\n",
				n2d,n3d,gminx,gmaxx,gminy,gmaxy,g_scrW,g_scrH,textured,untex);
		}
	}

	int zdepth = is2D && !BOB_ENV_ONCE("BOB_NO_ZDEPTH");
	int zd_translucent = 0;
	static int zdHonour = -1; if (zdHonour < 0) zdHonour = BOB_ENV_ONCE("BOB_NO_COLOROP_DISABLE") ? 0 : 1;
	if (zdepth && g_devTex[0] && !(zdHonour && g_tssShadow[0][1] == 1 )) { GLSurface7* zt=g_devTex[0];
		DDPIXELFORMAT& zpf=zt->desc.ddpfPixelFormat;
		if (!zt->ckeyOn && (zpf.dwRGBAlphaBitMask==0xF000 || zt->bpp==32)) zd_translucent=1; }
	glMatrixMode(GL_PROJECTION); glPushMatrix(); glLoadIdentity();
	if (zdepth)    glOrtho(0, g_scrW, g_scrH, 0, 0, -1);
	else if (is2D) glOrtho(0, g_scrW, g_scrH, 0, -1, 1);
	glMatrixMode(GL_MODELVIEW); glPushMatrix(); glLoadIdentity();
	if (zdepth) {
		glEnable(GL_DEPTH_TEST); glDepthFunc(GL_LEQUAL);
		glDepthMask(zd_translucent ? GL_FALSE : GL_TRUE);
		if (BOB_ENV_ONCE("BOB_ZDEPTH_PAINTER") && (!zd_translucent || BOB_ENV_ONCE("BOB_ZD_ALLPAINT")))
			glDepthFunc(GL_ALWAYS);
		if (zd_translucent) { const char* nf = BOB_ENV_ONCE("BOB_ZD_NEARFREE");
			if (nf) { float thr = (float)atof(nf);
				const float* q0 = (const float*)(base + L.posOff);
				float zlo = 1e9f;
				for (DWORD i = 0; i < count; i++) {
					const float* q = (const float*)(base + (size_t)i*L.stride + L.posOff);
					if (q[2] < zlo) zlo = q[2];
				}
				(void)q0;
				if (zlo < thr) glDepthFunc(GL_ALWAYS);
			} }
	} else if (BOB_ENV_ONCE("BOB_ZTEST") && g_zEnable) {
		glEnable(GL_DEPTH_TEST); glDepthFunc(GL_LEQUAL); glDepthMask(g_zWrite?GL_TRUE:GL_FALSE);
	} else {
		glDisable(GL_DEPTH_TEST);
	}
	if (BOB_ENV_ONCE("BOB_NOBLEND")) glDisable(GL_BLEND);
	else if (g_devAlphaBlend) { glEnable(GL_BLEND); glBlendFunc(g_srcBlend,g_dstBlend); }

	{
		static int sightInit = 0; static long sightWant = -1; static int sightTrace = 0;
		static int sightForce = 0;
		static const void* sightPtr = 0; static int sightTries = 0;
		if (!sightInit) { sightInit = 1;
			sightTrace = BOB_ENV_ONCE("BOB_TRACE_SIGHT") ? 1 : 0;
			const char* e = BOB_ENV_ONCE("BOB_SIGHT_ADD");
			sightForce = BOB_ENV_ONCE("BOB_SIGHT_NOADD") ? 0 : 1;
			sightWant = e ? atol(e) : 784; }
		if (sightWant >= 0 && is2D && count >= 3) {
			extern const void* g_lib3d_map0;
			const void* m0 = g_lib3d_map0;
			if (m0) {
				if (!sightPtr && g_bob_flight_active) {
					sightTries++;
					sightPtr = bob_imagemap_ptr_of(sightWant);
				}
				if (sightPtr && m0 == sightPtr) {
					if (sightTrace) { static int once = 0; if (!once++) {
						fprintf(stderr, "[sight] imagemap %ld drawn with alphaBlend=%d src=0x%x dst=0x%x "
						                "(GL_ONE=0x%x GL_SRC_ALPHA=0x%x GL_ONE_MINUS_SRC_ALPHA=0x%x)\n",
						        sightWant, g_devAlphaBlend, (unsigned)g_srcBlend, (unsigned)g_dstBlend,
						        (unsigned)GL_ONE, (unsigned)GL_SRC_ALPHA, (unsigned)GL_ONE_MINUS_SRC_ALPHA);
						fflush(stderr); } }
					if (sightForce) { glEnable(GL_BLEND); glBlendFunc(GL_SRC_ALPHA, GL_ONE); }
				}
			}
		}
	}

	static int fogExp = -1; if (fogExp<0) fogExp = BOB_ENV_ONCE("BOB_FOG") ? 1 : 0;
	if (fogExp && g_fogEnable && is2D) {
		glEnable(GL_FOG); glFogi(GL_FOG_MODE,GL_LINEAR); glFogfv(GL_FOG_COLOR,g_fogColor);
		glFogf(GL_FOG_START, BOB_ENV_ONCE("BOB_FOG_START")?atof(BOB_ENV_ONCE("BOB_FOG_START")):0.0f);
		glFogf(GL_FOG_END,   BOB_ENV_ONCE("BOB_FOG_END")?atof(BOB_ENV_ONCE("BOB_FOG_END")):1.0f);
	} else glDisable(GL_FOG);

	GLSurface7* t=g_devTex[0];
	if (BOB_ENV_ONCE("BOB_NOTEX")) t=0;
	{ static int honour = -1; if (honour < 0) honour = BOB_ENV_ONCE("BOB_NO_COLOROP_DISABLE") ? 0 : 1;
	  if (honour && g_tssShadow[0][1] == 1 ) t = 0; }
	bool garbageHi=false;
	bool blobSkip=false;
	if (t && (t->texDirty || !t->glTex)) upload_texture(t);
	if (t && (t->w<=0 || t->w>4096 || t->h<=0 || t->h>4096 || t->bpp<=0 || t->bpp>32)) {
		if (BOB_ENV_ONCE("BOB_TRACE_GARBAGE")) { static int n=0; if(n++<6)
			fprintf(stderr,"[garbage] skipped tex w=%d h=%d bpp=%d glTex=%u\n",t->w,t->h,t->bpp,(unsigned)t->glTex); }
		if (!BOB_ENV_ONCE("BOB_KEEP_GARBAGE")) t=0;
		if (BOB_ENV_ONCE("BOB_GARBAGE_HILITE")) garbageHi=true;
	}
	if (BOB_ENV_ONCE("BOB_TRACE_BLACKGND") && t && t->bits && t->bpp==16 && is2D && L.hasTex && count>=3) {
		unsigned short* p=(unsigned short*)t->bits; int n=t->w*t->h, step=n/64?n/64:1, blk=0, ns=0;
		for(int i=0;i<n;i+=step){ if(p[i]==0)blk++; ns++; }
		float miny=1e9f,maxy=-1e9f,minx=1e9f,maxx=-1e9f;
		for(DWORD i=0;i<count;i++){const float* q=(const float*)(base+(size_t)i*L.stride+L.posOff);
			if(q[1]<miny)miny=q[1]; if(q[1]>maxy)maxy=q[1]; if(q[0]<minx)minx=q[0]; if(q[0]>maxx)maxx=q[0];}
		float area=(maxx-minx)*(maxy-miny);
		if (ns && blk*100/ns>=80 && area>15000 && maxy>g_scrH*0.55f) {
			static int bn=0; if(bn++<5){
				fprintf(stderr,"[blackgnd] tex %dx%d glTex=%u black%%=%d ckey=%d quad scr[%.0f..%.0f,%.0f..%.0f] area=%.0f\n",
					t->w,t->h,(unsigned)t->glTex,blk*100/ns,t->ckeyOn,minx,maxx,miny,maxy,area);
				void* bt[24]; int nb=backtrace(bt,24); backtrace_symbols_fd(bt,nb,2);
			}
		}
	}
	if ((BOB_ENV_ONCE("BOB_TRACE_BLOB") || BOB_ENV_ONCE("BOB_BLOB_HILITE")) && count >= 3) {
		float miny=1e9f,maxy=-1e9f,minx=1e9f,maxx=-1e9f;
		GLfloat _mv[16], _pr[16]; GLint _vp[4];
		const bool _proj = !is2D;
		if (_proj) { glGetFloatv(GL_MODELVIEW_MATRIX,_mv); glGetFloatv(GL_PROJECTION_MATRIX,_pr);
		             glGetIntegerv(GL_VIEWPORT,_vp); }
		for (DWORD i=0;i<count;i++){ const float* q=(const float*)(base+(size_t)i*L.stride+L.posOff);
			float _sx, _sy;
			if (_proj) {
				float e[4], c[4];
				for (int r=0;r<4;r++) e[r] = _mv[r]*q[0]+_mv[4+r]*q[1]+_mv[8+r]*q[2]+_mv[12+r];
				for (int r=0;r<4;r++) c[r] = _pr[r]*e[0]+_pr[4+r]*e[1]+_pr[8+r]*e[2]+_pr[12+r]*e[3];
				if (c[3] <= 0.0f) continue;
				_sx = _vp[0] + _vp[2]*(c[0]/c[3]*0.5f+0.5f);
				_sy = _vp[1] + _vp[3]*(1.0f-(c[1]/c[3]*0.5f+0.5f));
			} else { _sx = q[0]; _sy = q[1]; }
			if(_sy<miny)miny=_sy; if(_sy>maxy)maxy=_sy;
			if(_sx<minx)minx=_sx; if(_sx>maxx)maxx=_sx; }
		float bw=maxx-minx, bh=maxy-miny;
		float sx=(float)g_scrW/800.0f, sy=(float)g_scrH/600.0f;
		if (_proj && BOB_ENV_ONCE("BOB_TRACE_PROJ")) {
			static int _pn=0;
			if (_pn++ < 8)
				fprintf(stderr,"[proj] 3D draw -> scr[%.0f..%.0f, %.0f..%.0f] verts=%lu "
				               "viewport=%dx%d\n",
				        minx,maxx,miny,maxy,(unsigned long)count,(int)g_scrW,(int)g_scrH);
		}
		const float _bx = 68.0f*sx, _by = 62.0f*sy;
		if (minx<1e8f && minx<=_bx && maxx>=_bx && miny<=_by && maxy>=_by &&
		    bw < 0.9f*(float)g_scrW && bh < 0.9f*(float)g_scrH) {
			{
				static unsigned seen[32]; static int nseen=0;
				unsigned gt = t ? (unsigned)t->glTex : 0u;
				bool isnew = true;
				for (int k=0;k<nseen;k++) if (seen[k]==gt) { isnew=false; break; }
				if (isnew && nseen<32) { seen[nseen++]=gt;
					extern unsigned short g_lib3d_uniqueTextID;
					extern unsigned char  g_lib3d_isMasked;
					extern unsigned long  g_lib3d_isLand;
					extern const void*    g_lib3d_map0;
					unsigned tid = g_lib3d_uniqueTextID;
					const char* kind = (tid==0xFFFF) ? "NULL" :
					                   ((tid&0xC000)==0xC000) ? "plain" :
					                   ((tid&0x8000)==0x8000) ? "landscape" : "loaded";
					fprintf(stderr,"[blobtex] NEW texture over the blob: glTex=%u %dx%d bpp=%d "
					               "quad %.0fx%.0f  uniqueTextID=0x%04x (%s idx=%u) masked=%u "
					               "isLand=%lu map0=%p%s\n", gt, t?t->w:0, t?t->h:0, t?t->bpp:0, bw, bh,
					        tid, kind, tid & 0x07FFu, (unsigned)g_lib3d_isMasked,
					        (unsigned long)g_lib3d_isLand, g_lib3d_map0,
					        gt==0u ? "  <-- NEVER UPLOADED" : ""); }
				const char* want = BOB_ENV_ONCE("BOB_BLOB_TEX");
				if (want) {
					for (const char* q = want; *q; ) {
						while (*q==' '||*q==',') q++;
						if (!*q) break;
						if ((unsigned)strtoul(q,0,10) == gt) { garbageHi = true; break; }
						while (*q && *q!=',') q++;
					}
				}
				else if (BOB_ENV_ONCE("BOB_BLOB_HILITE")) garbageHi = true;
				if (const char* bt = BOB_ENV_ONCE("BOB_BLOB_BT")) {
					if (gt == (unsigned)atoi(bt)) { static int _b=0; if (_b++ < 2) {
						fprintf(stderr,"[blobbt] draw of glTex=%u:\n", gt); fflush(stderr);
						void* fr[32]; int nf = backtrace(fr,32); backtrace_symbols_fd(fr,nf,2); } }
				}
				if (const char* skip = BOB_ENV_ONCE("BOB_BLOB_SKIP")) {
					for (const char* q = skip; *q; ) {
						while (*q==' '||*q==',') q++;
						if (!*q) break;
						if ((unsigned)strtoul(q,0,10) == gt) { blobSkip = true; break; }
						while (*q && *q!=',') q++;
					}
				}
			}
			static int bn=0;
			if (bn++ < 4) {
				fprintf(stderr,"[blob] quad scr[%.0f..%.0f,%.0f..%.0f] %.0fx%.0f verts=%lu is2D=%d "
				               "hasTex=%d tex=%p glTex=%u\n",
				        minx,maxx,miny,maxy,bw,bh,(unsigned long)count,(int)is2D,(int)L.hasTex,
				        (void*)t,(unsigned)(t?t->glTex:0));
				void* bt[24]; int nb=backtrace(bt,24); backtrace_symbols_fd(bt,nb,2);
			}
		}
	}
	static int texMode = -2;
	if (texMode==-2) texMode = BOB_ENV_ONCE("BOB_TEX_REPLACE") ? GL_REPLACE : GL_MODULATE;
	if (BOB_ENV_ONCE("BOB_TRACE_GREY") && (!t || !t->glTex)) {
		static unsigned long gseen[128]; static int gn=0; static int gfull=0; int already=0;
		unsigned long key = t ? (unsigned long)(uintptr_t)t
		                      : (0x80000000UL ^ ((unsigned long)fvf<<8) ^ ((unsigned long)prim<<4)
		                         ^ (unsigned long)(count & 0xF));
		for (int k=0;k<gn;k++) if (gseen[k]==key) { already=1; break; }
		if (!already) {
			if (gn<128) { gseen[gn++]=key;
				unsigned c0 = 0; const int hasC = (L.hasCol && base) ? 1 : 0;
				if (hasC) c0 = *(const unsigned*)(base + L.colOff);
				char colbuf[80];
				if (hasC) snprintf(colbuf, sizeof colbuf, "flat colour 0x%08x = R%u G%u B%u",
				                   c0, (c0 >> 16) & 0xff, (c0 >> 8) & 0xff, c0 & 0xff);
				else      snprintf(colbuf, sizeof colbuf, "flat colour: none (uses glColor state)");
				fprintf(stderr,"[grey] draw_fvf %s  surf=%p prim=%d count=%lu fvf=%03lx is2D=%d  %s\n",
					t? "texture 0 (upload produced no GL texture)" : "NO texture (texturing disabled)",
					(void*)t, (int)prim, (unsigned long)count, (unsigned long)fvf, is2D, colbuf);
				{ static int btDone = 0;
				  if (!btDone) { btDone = 1; void* bt[24]; int nbt = backtrace(bt, 24);
					fprintf(stderr, "[grey] --- caller ---\n"); fflush(stderr);
					backtrace_symbols_fd(bt, nbt, 2); } }
			} else if (!gfull) { gfull=1; fprintf(stderr,"[grey] TABLE FULL -- further untextured draws NOT listed\n"); }
		}
	}
	if (t) { if (t->texDirty || !t->glTex) upload_texture(t);
		glEnable(GL_TEXTURE_2D); glBindTexture(GL_TEXTURE_2D,t->glTex); bob_landmip_apply(t);
		glTexEnvi(GL_TEXTURE_ENV,GL_TEXTURE_ENV_MODE,texMode);
		if (!BOB_ENV_ONCE("BOB_NOADDR") && !BOB_ENV_ONCE("BOB_CLAMP")) {
			glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_WRAP_S, d3d_addr_to_gl(g_tssAddrU[0]));
			glTexParameteri(GL_TEXTURE_2D,GL_TEXTURE_WRAP_T, d3d_addr_to_gl(g_tssAddrV[0]));
		} }
	else glDisable(GL_TEXTURE_2D);
	if (BOB_ENV_ONCE("BOB_TRACE_CLOUDA") && t && t->desc.ddpfPixelFormat.dwRGBAlphaBitMask==0xf000) {
		static unsigned keys[64]; static int nk=0; unsigned key=(unsigned)t->glTex*16u+(unsigned)(g_devAlphaBlend?8:0)+(unsigned)(is2D?4:0)+(unsigned)(g_srcBlend==GL_SRC_ALPHA?0:1)+(unsigned)(g_dstBlend==GL_ONE_MINUS_SRC_ALPHA?0:2);
		int seen=0; for(int k=0;k<nk;k++) if(keys[k]==key){seen=1;break;}
		if(!seen && nk<64){ keys[nk++]=key;
			fprintf(stderr,"[clouda] 4444 tex glTex=%u %dx%d blend=%d atest=%d srcB=0x%x dstB=0x%x is2D=%d ckey=%d count=%lu\n",
			(unsigned)t->glTex,t->w,t->h,g_devAlphaBlend,g_alphaTest,(unsigned)g_srcBlend,(unsigned)g_dstBlend,is2D,t->ckeyOn,(unsigned long)count); fflush(stderr); } }
	if (t && t->bits && L.hasTex && base && (g_devAlphaBlend || g_alphaTest) && BOB_ENV_ONCE("BOB_TRACE_SPRITEBOX")) {
		extern unsigned short g_lib3d_uniqueTextID; extern unsigned char g_lib3d_isMasked;
		const DWORD am = t->desc.ddpfPixelFormat.dwRGBAlphaBitMask;
		static unsigned seenK[512], seenN[512]; static int nK = 0, nN = 0, fullSaid = 0;
		float u0=1e9f,u1=-1e9f,v0=1e9f,v1=-1e9f; unsigned va=255;
		for (DWORD i=0;i<count;i++){ const float* q=(const float*)(base+(size_t)i*L.stride+L.texOff);
			if(q[0]<u0)u0=q[0]; if(q[0]>u1)u1=q[0]; if(q[1]<v0)v0=q[1]; if(q[1]>v1)v1=q[1];
			if (L.hasCol) { unsigned a=(*(const unsigned*)(base+(size_t)i*L.stride+L.colOff))>>24; if(a<va)va=a; } }
		int x0=(int)(u0*t->w), x1=(int)(u1*t->w), y0=(int)(v0*t->h), y1=(int)(v1*t->h);
		unsigned key=(unsigned)t->glTex*2654435761u ^ (unsigned)(x0*31+x1)*40503u ^ (unsigned)(y0*37+y1)*9973u;
		if (!am) key=(unsigned)t->glTex;
		unsigned* tab = am ? seenK : seenN; int* nt = am ? &nK : &nN;
		int seen=0; for(int k=0;k<*nt;k++) if(tab[k]==key){seen=1;break;}
		if (!seen && *nt>=512 && !fullSaid) { fullSaid=1; fprintf(stderr,"[spritebox] TABLE FULL (%s) at frame %ld -- later draws NOT checked\n", am?"alpha":"no-alpha", g_frameNo); }
		if (!seen && *nt<512 && t->bpp==16 && x1>x0 && y1>y0) {
			const unsigned short* px=(const unsigned short*)t->bits; int opq=0,n=0,sheetOpq=0,sheetN=0;
			for (int sy=0; sy<16; sy++) for (int sx=0; sx<16; sx++) {
				int x=x0+(x1-x0)*sx/16, y=y0+(y1-y0)*sy/16; x=((x%t->w)+t->w)%t->w; y=((y%t->h)+t->h)%t->h;
				unsigned short p=px[y*t->w+x]; n++;
				if (!am || (am==0x8000 ? (p&0x8000) : ((p>>12)>=14))) opq++; }
			for (int y=0;y<t->h;y+=4) for (int x=0;x<t->w;x+=4) { unsigned short p=px[y*t->w+x]; sheetN++;
				if (!am || (am==0x8000 ? (p&0x8000) : ((p>>12)>=14))) sheetOpq++; }
			int box = (!am) || (opq*100>=95*n && sheetOpq*100<=60*sheetN);
			tab[(*nt)++]=key;
			if (box || BOB_ENV_ONCE("BOB_TRACE_SPRITEBOX")[0]=='2') {
				fprintf(stderr,"[spritebox] %s frame=%ld glTex=%u %dx%d amask=0x%x uv=(%.3f,%.3f)-(%.3f,%.3f) texels=(%d,%d)-(%d,%d) "
					"rect_opaque=%d/%d sheet_opaque=%d%% vtxA=%u blend=%d src=0x%x dst=0x%x atest=%d is2D=%d prim=%d count=%lu "
					"uniqueTextID=0x%04x masked=%u\n", box ? (am ? "BOX" : (va<255 ? "NOALPHA-TRANSLUCENT" : "noalpha")) : "ok", g_frameNo, (unsigned)t->glTex, t->w, t->h, (unsigned)am,
					u0,v0,u1,v1,x0,y0,x1,y1, opq,n, sheetN?sheetOpq*100/sheetN:0, va, g_devAlphaBlend,(unsigned)g_srcBlend,(unsigned)g_dstBlend,
					g_alphaTest, is2D,(int)prim,(unsigned long)count,(unsigned)g_lib3d_uniqueTextID,(unsigned)g_lib3d_isMasked);
				fflush(stderr); } } }
	if (t && !g_devAlphaBlend && !BOB_ENV_ONCE("BOB_NOATEST")) {
		glEnable(GL_ALPHA_TEST);
		glAlphaFunc(g_alphaTest?g_alphaFunc:GL_GREATER, g_alphaTest?g_alphaRef:0.5f);
	} else glDisable(GL_ALPHA_TEST);

	glEnableClientState(GL_VERTEX_ARRAY);
	if (is2D && !fogExp && !bob_persp_off())
		glVertexPointer(4, GL_FLOAT, 0, bob_persp_positions(base, count, L.stride, L.posOff, zdepth));
	else glVertexPointer((is2D&&!fogExp&&!zdepth)?2:3, GL_FLOAT, L.stride, base + L.posOff);
	if (is2D && t) bob_persp_measure((int)prim, base, count, L, 0, 0, t->w, t->h, bob_persp_is_land(t), (unsigned long long)(size_t)t);
	if (garbageHi) { glDisable(GL_TEXTURE_2D); glColor3f(1.f,0.f,1.f); }
	else if (L.hasCol) { glEnableClientState(GL_COLOR_ARRAY);
		const unsigned char* cb = bob_psky_band_colours(base, count, L.stride, L.colOff, g_fogEnable, g_rsShadow[34], bob_psky_glfog());
		glColorPointer(GL_BGRA, GL_UNSIGNED_BYTE, L.stride, cb + L.colOff); }
	if (L.hasTex && t) { glEnableClientState(GL_TEXTURE_COORD_ARRAY);
		glTexCoordPointer(2, GL_FLOAT, L.stride, base + L.texOff); }

	GLenum mode = (prim==1)?GL_POINTS : (prim==2)?GL_LINES : (prim==6)?GL_TRIANGLE_FAN :
	              (prim==5)?GL_TRIANGLE_STRIP : GL_TRIANGLES;
	if (prim == 2 && BOB_ENV_ONCE("BOB_TRACE_LINES")) {
		static unsigned long nl = 0, ntex = 0, n2d = 0, nzt = 0;
		++nl; if (t) ++ntex; if (is2D) ++n2d; if (glIsEnabled(GL_DEPTH_TEST)) ++nzt;
		static int all = -1; if (all < 0) all = BOB_ENV_ONCE("BOB_TRACE_LINES")[0] == '2';
		if ((all && nl > 3000 && nl <= 3400) || nl % 300 == 1) {
			unsigned c0 = L.hasCol ? *(const unsigned*)(base + L.colOff) : 0;
			const float* v0 = (const float*)(base + L.posOff);
			const float* v1 = (const float*)(base + L.stride + L.posOff);
			if (all) fprintf(stderr, "[line1] v0=(%.0f,%.0f) v1=(%.0f,%.0f) z=%.4f col=%08x\n", v0[0], v0[1], v1[0], v1[1], v0[2], c0);
			fprintf(stderr, "[lines] n=%lu textured=%lu is2D=%lu depthtest=%lu | this: tex=%p hasTex=%d hasCol=%d col=%08x "
			        "v0=(%.1f,%.1f,%.4f) count=%lu blend=%d atest=%d\n", nl, ntex, n2d, nzt, (void*)t, (int)L.hasTex,
			        (int)L.hasCol, c0, v0[0], v0[1], v0[2], (unsigned long)count, (int)g_devAlphaBlend,
			        (int)glIsEnabled(GL_ALPHA_TEST)), fflush(stderr);
		}
	}
	int needleProbe = 0;
	int strictFace = 0;
	if (t && BOB_ENV_ONCE("BOB_NEEDLE_PROBE") && BOB_ENV_ONCE("BOB_NEEDLE_PROBE")[0] == '3' && ((const float*)(base + L.posOff))[2] < 0.001f) {
		strictFace = 1; glDepthFunc(GL_LESS); }
	if (!t && prim != 2 && BOB_ENV_ONCE("BOB_NEEDLE_PROBE") && BOB_ENV_ONCE("BOB_NEEDLE_PROBE")[0] == '2') {
		static unsigned long nu = 0; ++nu;
		if (nu > 20000 && nu <= 20060) { const float* v0 = (const float*)(base + L.posOff);
			fprintf(stderr, "[untex] prim=%d count=%lu hasCol=%d col=%08x v0=(%.0f,%.0f,%.4f) is2D=%d\n", (int)prim, (unsigned long)count,
			        (int)L.hasCol, L.hasCol ? *(const unsigned*)(base + L.colOff) : 0u, v0[0], v0[1], v0[2], is2D); }
	}
	if (!t && L.hasCol && prim != 2 && BOB_ENV_ONCE("BOB_NEEDLE_PROBE") && BOB_ENV_ONCE("BOB_NEEDLE_PROBE")[0] == '1') {
		unsigned c = *(const unsigned*)(base + L.colOff);
		const float pz = ((const float*)(base + L.posOff))[2];
		if (pz < 0.001f) {
			needleProbe = 1; glDisableClientState(GL_COLOR_ARRAY); glColor3f(1.f, 0.f, 1.f); glDisable(GL_DEPTH_TEST);
			static unsigned long np = 0; if ((++np % 200) == 1) fprintf(stderr, "[needleprobe] %lu near-white untextured draws, prim=%d count=%lu col=%08x\n", np, (int)prim, (unsigned long)count, c);
		}
	}
	{ static int nd = -1; if (nd < 0) nd = BOB_ENV_ONCE("BOB_NEEDLE_DEPTH") ? 1 : 0;
	  static float hx[32], hy[32], hz[32]; static int nh = 0, hits = 0; static long hframe = -1;
	  if (nd && is2D && prim == 6 && count >= 3) {
		if (hframe != g_frameNo) { nh = 0; hframe = g_frameNo; }
		const float* q0 = (const float*)(base + L.posOff);
		if (g_frameNo % 300 == 0 && q0[2] < 0.01f) {
			if (!t && L.hasCol && count <= 6 && nh < 32) {
				float sx = 0, sy = 0, sz = 0;
				for (DWORD i = 0; i < count; i++) { const float* q = (const float*)(base + (size_t)i*L.stride + L.posOff); sx += q[0]; sy += q[1]; sz += q[2]; }
				hx[nh] = sx/count; hy[nh] = sy/count; hz[nh] = sz/count;
				if (hits < 400) fprintf(stderr, "[ndepth] f=%ld needle %d at (%.1f,%.1f) z=%.6f n=%lu col=%08x spec=%08x depthtest=%d mask=%d blend=%d atest=%d tex2d=%d\n", g_frameNo, nh, hx[nh], hy[nh], hz[nh],
				        (unsigned long)count, *(const unsigned*)(base + L.colOff), L.hasSpec ? *(const unsigned*)(base + L.specOff) : 0u, (int)glIsEnabled(GL_DEPTH_TEST), (int)zdepth, (int)glIsEnabled(GL_BLEND), (int)glIsEnabled(GL_ALPHA_TEST), (int)glIsEnabled(GL_TEXTURE_2D));
				g_ndReadX = (int)hx[nh]; g_ndReadY = (int)hy[nh];
				if (g_ndWatchF != g_frameNo && hy[nh] > 500) { g_ndWatchF = g_frameNo; g_ndWX = (int)hx[nh]; g_ndWY = (int)hy[nh]; g_ndLast = -1; }
				++nh;
			} else if (t) {
				for (DWORD i = 1; i + 1 < count; i++) {
					const float* a = q0; const float* b = (const float*)(base + (size_t)i*L.stride + L.posOff); const float* c = (const float*)(base + (size_t)(i+1)*L.stride + L.posOff);
					float den = (b[1]-c[1])*(a[0]-c[0]) + (c[0]-b[0])*(a[1]-c[1]); if (den == 0) continue;
					for (int k = 0; k < nh; k++) {
						float wa = ((b[1]-c[1])*(hx[k]-c[0]) + (c[0]-b[0])*(hy[k]-c[1])) / den;
						float wb = ((c[1]-a[1])*(hx[k]-c[0]) + (a[0]-c[0])*(hy[k]-c[1])) / den, wc = 1 - wa - wb;
						if (wa < 0 || wb < 0 || wc < 0) continue;
						float fz = wa*a[2] + wb*b[2] + wc*c[2];
						if (hits++ < 400) fprintf(stderr, "[ndepth] f=%ld   covered: needle %d by tex=%p %dx%d faceZ=%.6f needleZ=%.6f %s translucent=%d blend=%d\n", g_frameNo, k, (void*)t, t->w, t->h,
						        fz, hz[k], fz <= hz[k] ? "FACE WINS" : "needle nearer", zd_translucent, (int)g_devAlphaBlend);
					}
				}
			}
		}
	  }
	}
	{ float hzs[6]; const int hzc = bob_hz_cloud_begin(L.hasTex ? t : NULL, hzs);
	if (!fogExp) bob_tablefog_begin(base, count, L.stride, L.posOff, is2D);
	if (!fogExp) bob_look_begin(base, count, L.stride, L.posOff, is2D, (L.hasTex ? t : NULL), (int)prim);
	bob_hz_cloud_end(hzc, hzs); }
	bob_scn_depth_check(base, count, L.stride, L.posOff, is2D, (L.hasTex ? t : NULL));
	if (!blobSkip) { if (g_mdN > 0 && g_glMultiDrawArrays) g_glMultiDrawArrays(mode, g_mdFirst, g_mdCount, g_mdN); else glDrawArrays(mode, 0, count); }
	bob_look_end();
	if (g_ndWatchF == g_frameNo) {
		unsigned char px[4] = {0,0,0,0}; glReadPixels(g_ndWX, g_scrH - 1 - g_ndWY, 1, 1, GL_RGBA, GL_UNSIGNED_BYTE, px);
		long cur = (px[0] << 16) | (px[1] << 8) | px[2];
		if (cur != g_ndLast) { GLint sf = 0, df = 0, dfn = 0; glGetIntegerv(GL_BLEND_SRC, &sf); glGetIntegerv(GL_BLEND_DST, &df); glGetIntegerv(GL_DEPTH_FUNC, &dfn);
			fprintf(stderr, "[nwatch] f=%ld (%d,%d) %06lx -> %06lx by prim=%d n=%lu tex=%p %dx%d v0z=%.6f col=%08x blend=%d src=%x dst=%x depth=%d func=%x is2D=%d\n", g_frameNo, g_ndWX, g_ndWY,
			        g_ndLast, cur, (int)prim, (unsigned long)count, (void*)t, t ? t->w : 0, t ? t->h : 0, ((const float*)(base + L.posOff))[2],
			        L.hasCol ? *(const unsigned*)(base + L.colOff) : 0u, (int)glIsEnabled(GL_BLEND), sf, df, (int)glIsEnabled(GL_DEPTH_TEST), dfn, is2D);
			if (prim == 6) for (DWORD i = 1; i + 1 < count; i++) {
				const float* A = (const float*)(base + L.posOff); const float* B = (const float*)(base + (size_t)i*L.stride + L.posOff); const float* C = (const float*)(base + (size_t)(i+1)*L.stride + L.posOff);
				double den = (B[1]-C[1])*(A[0]-C[0]) + (C[0]-B[0])*(A[1]-C[1]); if (den == 0) continue;
				double px_ = g_ndWX + 0.5, py_ = g_ndWY + 0.5;
				double wa = ((B[1]-C[1])*(px_-C[0]) + (C[0]-B[0])*(py_-C[1])) / den, wb = ((C[1]-A[1])*(px_-C[0]) + (A[0]-C[0])*(py_-C[1])) / den, wc = 1 - wa - wb;
				if (wa < 0 || wb < 0 || wc < 0) continue;
				fprintf(stderr, "[nwatch]     z at pixel = %.9f (x2^24 = %.1f)  1/rhw = %.6f   verts z: %.9f %.9f %.9f\n", wa*A[2] + wb*B[2] + wc*C[2],
				        (wa*A[2] + wb*B[2] + wc*C[2]) * 16777216.0, 1.0 / (wa*A[3] + wb*B[3] + wc*C[3]), A[2], B[2], C[2]);
			}
			g_ndLast = cur; }
	}
	if (g_ndReadX >= 0) {
		unsigned char px[4] = {0,0,0,0}; glReadPixels(g_ndReadX, g_scrH - 1 - g_ndReadY, 1, 1, GL_RGBA, GL_UNSIGNED_BYTE, px);
		fprintf(stderr, "[ndepth]   after needle draw: pixel(%d,%d) = %02x%02x%02x\n", g_ndReadX, g_ndReadY, px[0], px[1], px[2]);
		g_ndReadX = -1;
	}
	if (needleProbe) { glColor3f(1.f, 1.f, 1.f); glEnable(GL_DEPTH_TEST); }
	if (strictFace) glDepthFunc(GL_LEQUAL);
	bob_tablefog_end();
	{ extern unsigned short g_lib3d_uniqueTextID; extern const void* g_lib3d_map0;
	  g_lib3d_uniqueTextID = 0xFFFF; g_lib3d_map0 = 0; }
	if (garbageHi) glColor3f(1.f,1.f,1.f);

	glDisableClientState(GL_VERTEX_ARRAY);
	glDisableClientState(GL_COLOR_ARRAY);
	glDisableClientState(GL_TEXTURE_COORD_ARRAY);
	glMatrixMode(GL_PROJECTION); glPopMatrix();
	glMatrixMode(GL_MODELVIEW); glPopMatrix();
}

static HRESULT DEV_DrawPrimitiveVB(IDirect3DDevice7*, D3DPRIMITIVETYPE prim, LPDIRECT3DVERTEXBUFFER7 vb, DWORD start, DWORD count, DWORD) {
	GLVB7* v=(GLVB7*)vb; if(!v||!v->data) return D3D_OK;
	if (BOB_ENV_ONCE("BOB_TRACE_DPVB")) { static int n=0,zero=0,nz=0; if(count==0)zero++; else nz++;
		if (n++<30) fprintf(stderr,"[dpvb] prim=%d start=%lu count=%lu fvf=%03lx\n",(int)prim,(unsigned long)start,(unsigned long)count,(unsigned long)v->d.dwFVF);
		if ((n%500)==0) fprintf(stderr,"[dpvb] totals: nonzero=%d zerocount=%d\n",nz,zero); }
	FvfLayout L=fvf_layout(v->d.dwFVF);
	draw_fvf(prim, (const unsigned char*)v->data + (size_t)start*L.stride, count, v->d.dwFVF);
	return D3D_OK;
}
extern "C" int bob_multidraw_on(void)
{
	static int on = -1;
	if (on < 0) { const char* e = getenv("BOB_MULTIDRAW"); on = (e && *e == '0') ? 0 : 1;
		if (on && !g_glMultiDrawArrays) g_glMultiDrawArrays = (PFN_bobMultiDrawArrays)SDL_GL_GetProcAddress("glMultiDrawArrays");
		if (!g_glMultiDrawArrays) on = 0; }
	return on;
}
extern "C" void bob_draw_fans_vb(void* vb, const unsigned long* starts, const unsigned long* counts, int n)
{
	GLVB7* v = (GLVB7*)vb; if (!v || !v->data || n <= 0) return;
	static std::vector<GLint> f; static std::vector<GLsizei> c;
	f.resize((size_t)n); c.resize((size_t)n);
	const unsigned long s0 = starts[0];
	for (int k = 0; k < n; k++) { f[(size_t)k] = (GLint)(starts[k] - s0); c[(size_t)k] = (GLsizei)counts[k]; }
	const DWORD total = (DWORD)(starts[n - 1] + counts[n - 1] - s0);
	FvfLayout L = fvf_layout(v->d.dwFVF);
	g_mdFirst = f.data(); g_mdCount = c.data(); g_mdN = n;
	draw_fvf(D3DPT_TRIANGLEFAN, (const unsigned char*)v->data + (size_t)s0 * L.stride, total, v->d.dwFVF);
	g_mdN = 0;
}
static HRESULT DEV_DrawIndexedPrimitiveVB(IDirect3DDevice7*, D3DPRIMITIVETYPE prim, LPDIRECT3DVERTEXBUFFER7 vb, DWORD start, DWORD numv, LPWORD idx, DWORD idxcount, DWORD) {
	{ extern long g_bobDrawsSincePresent; g_bobDrawsSincePresent++; }
	GLVB7* v=(GLVB7*)vb; if(!v||!v->data||!idx) return D3D_OK;
	FvfLayout L=fvf_layout(v->d.dwFVF);
	const unsigned char* base=(const unsigned char*)v->data + (size_t)start*L.stride;
	int is2D=(v->d.dwFVF & BFVF_XYZRHW)!=0;
	if(!g_win||!L.stride) return D3D_OK;
	glMatrixMode(GL_PROJECTION); glPushMatrix(); glLoadIdentity();
	if(is2D) glOrtho(0,g_scrW,g_scrH,0,-1,1);
	glMatrixMode(GL_MODELVIEW); glPushMatrix(); glLoadIdentity(); glDisable(GL_DEPTH_TEST);
	if(g_devAlphaBlend){glEnable(GL_BLEND);glBlendFunc(g_srcBlend,g_dstBlend);}
	GLSurface7* t=g_devTex[0];
	if(t){ if(t->texDirty||!t->glTex) upload_texture(t); glEnable(GL_TEXTURE_2D); glBindTexture(GL_TEXTURE_2D,t->glTex); bob_landmip_apply(t); glTexEnvi(GL_TEXTURE_ENV,GL_TEXTURE_ENV_MODE,GL_MODULATE);} else glDisable(GL_TEXTURE_2D);
	if (getenv("BOB_TRACE_GREY")) {
		static const void* seen[64]; static int nseen=0; static int flooded=0;
		const void* key = (const void*)t;
		if (!t || !t->glTex) {
			int already=0; for(int k=0;k<nseen;k++) if(seen[k]==key){already=1;break;}
			if(!already){
				if(nseen<64){ seen[nseen++]=key;
					fprintf(stderr,"[grey] 3D draw with %s  surf=%p prim=%d verts=%d\n",
						t? "texture 0 (upload produced no GL texture)" : "NO texture bound (texturing disabled)",
						(void*)t, (int)prim, (int)idxcount);
				} else if(!flooded){ flooded=1; fprintf(stderr,"[grey] TABLE FULL -- further untextured draws NOT listed\n"); }
			}
		}
	}
	glEnableClientState(GL_VERTEX_ARRAY);
	if (is2D && !bob_persp_off()) {
		DWORD nv = numv; for (DWORD i = 0; i < idxcount; ++i) if ((DWORD)idx[i] + 1 > nv) nv = (DWORD)idx[i] + 1;
		glVertexPointer(4, GL_FLOAT, 0, bob_persp_positions(base, nv, L.stride, L.posOff, 0));
	} else glVertexPointer(is2D?2:3,GL_FLOAT,L.stride,base+L.posOff);
	if (is2D && t) bob_persp_measure((int)prim, base, numv, L, idx, idxcount, t->w, t->h, bob_persp_is_land(t), (unsigned long long)(size_t)t);
	if(L.hasCol){glEnableClientState(GL_COLOR_ARRAY);
		DWORD cnv = numv; for (DWORD i = 0; i < idxcount; ++i) if ((DWORD)idx[i] + 1 > cnv) cnv = (DWORD)idx[i] + 1;
		const unsigned char* cb = bob_psky_band_colours(base, cnv, L.stride, L.colOff, g_fogEnable, g_rsShadow[34], bob_psky_glfog());
		glColorPointer(GL_BGRA,GL_UNSIGNED_BYTE,L.stride,cb+L.colOff);}
	if(L.hasTex&&t){glEnableClientState(GL_TEXTURE_COORD_ARRAY); glTexCoordPointer(2,GL_FLOAT,L.stride,base+L.texOff);}
	GLenum mode=(prim==1)?GL_POINTS:(prim==2)?GL_LINES:(prim==6)?GL_TRIANGLE_FAN:(prim==5)?GL_TRIANGLE_STRIP:GL_TRIANGLES;
	{ DWORD nv = numv; for (DWORD i = 0; i < idxcount; ++i) if ((DWORD)idx[i] + 1 > nv) nv = (DWORD)idx[i] + 1;
	  float hzs[6]; const int hzc = bob_hz_cloud_begin(L.hasTex ? t : NULL, hzs);
	  bob_tablefog_begin(base, nv, L.stride, L.posOff, is2D);
	  bob_look_begin(base, nv, L.stride, L.posOff, is2D, (L.hasTex ? t : NULL), (int)prim);
	  bob_hz_cloud_end(hzc, hzs);
	  bob_scn_depth_check(base, nv, L.stride, L.posOff, is2D, (L.hasTex ? t : NULL)); }
	glDrawElements(mode, idxcount, GL_UNSIGNED_SHORT, idx);
	bob_look_end();
	bob_tablefog_end();
	glDisableClientState(GL_VERTEX_ARRAY); glDisableClientState(GL_COLOR_ARRAY); glDisableClientState(GL_TEXTURE_COORD_ARRAY);
	glMatrixMode(GL_PROJECTION); glPopMatrix(); glMatrixMode(GL_MODELVIEW); glPopMatrix();
	return D3D_OK;
}
static HRESULT DEV_DrawPrimitive(IDirect3DDevice7*, D3DPRIMITIVETYPE prim, DWORD fvf, LPVOID verts, DWORD count, DWORD) {
	draw_fvf(prim, (const unsigned char*)verts, count, fvf);
	return D3D_OK;
}
static int bob_sb_enabled(void) { static int e = -1; if (e < 0) e = getenv("BOB_NO_STATEBLOCKS") ? 0 : 1; return e; }
static int bob_sb_trace(void) { static int e = -1; if (e < 0) e = getenv("BOB_TRACE_STATEBLOCKS") ? 1 : 0; return e; }
static HRESULT DEV_CreateStateBlock(IDirect3DDevice7*, DWORD type, LPDWORD h) {
	bob_shadow_defaults();
	int i; for (i = 1; i < BOB_SB_MAX && g_sb[i].used; i++) {}
	if (i >= BOB_SB_MAX) { if (h) *h = 0; fprintf(stderr, "[stateblock] OUT OF BLOCKS\n"); return D3D_OK; }
	BobStateBlock& b = g_sb[i]; b.used = 1; b.type = type; b.applies = 0;
	for (int k = 0; k < SB_NRS; k++) b.rs[k] = g_rsShadow[k_sbPixelRS[k]];
	memcpy(b.tss, g_tssShadow, sizeof b.tss);
	if (h) *h = (DWORD)i;
	if (bob_sb_trace())
		fprintf(stderr, "[stateblock] create #%d type=%lu blend=%lu src=%lu dst=%lu zen=%lu zwr=%lu atest=%lu "
		        "st0 col=%lu alp=%lu  st1 col=%lu alp=%lu\n", i, (unsigned long)type, (unsigned long)g_rsShadow[27],
		        (unsigned long)g_rsShadow[19], (unsigned long)g_rsShadow[20], (unsigned long)g_rsShadow[7],
		        (unsigned long)g_rsShadow[14], (unsigned long)g_rsShadow[15], (unsigned long)g_tssShadow[0][1],
		        (unsigned long)g_tssShadow[0][4], (unsigned long)g_tssShadow[1][1], (unsigned long)g_tssShadow[1][4]);
	return D3D_OK;
}
static HRESULT DEV_DeleteStateBlock(IDirect3DDevice7*, DWORD h) { if (h > 0 && h < BOB_SB_MAX) g_sb[h].used = 0; return D3D_OK; }
static HRESULT DEV_ApplyStateBlock(IDirect3DDevice7* dev, DWORD h) {
	if (h == 0 || h >= BOB_SB_MAX || !g_sb[h].used) return D3D_OK;
	BobStateBlock& b = g_sb[h]; b.applies++;
	static unsigned long sbChanged[BOB_SB_MAX], sbDiffRS[BOB_SB_MAX][SB_NRS], sbDiffTSS[BOB_SB_MAX][2][32];
	if (bob_sb_trace()) {
		int any = 0;
		for (int k = 0; k < SB_NRS; k++) if (b.rs[k] != g_rsShadow[k_sbPixelRS[k]]) { sbDiffRS[h][k]++; any = 1; }
		for (int s2 = 0; s2 < 2; s2++) for (int t = 1; t < 32; t++) {
			if (t == 11 || t == 24) continue;
			if (b.tss[s2][t] != g_tssShadow[s2][t]) { sbDiffTSS[h][s2][t]++; any = 1; }
		}
		if (any) sbChanged[h]++;
	}
	if (bob_sb_trace()) { static unsigned long n = 0; if ((++n % 20000) == 0) {
		fprintf(stderr, "[stateblock] after %lu applies:", n);
		for (int i = 1; i < BOB_SB_MAX; i++) if (g_sb[i].used && g_sb[i].applies) fprintf(stderr, " #%d=%lu", i, g_sb[i].applies);
		fprintf(stderr, "%s\n", bob_sb_enabled() ? "" : "  (replay OFF: BOB_NO_STATEBLOCKS set)");
		for (int i = 1; i < BOB_SB_MAX; i++) if (sbChanged[i]) {
			fprintf(stderr, "[sbdiff] #%d changes state on %lu of %lu applies:", i, sbChanged[i], g_sb[i].applies);
			for (int k = 0; k < SB_NRS; k++) if (sbDiffRS[i][k]) fprintf(stderr, " rs%d=%lu", k_sbPixelRS[k], sbDiffRS[i][k]);
			for (int s2 = 0; s2 < 2; s2++) for (int t = 1; t < 32; t++) if (sbDiffTSS[i][s2][t])
				fprintf(stderr, " st%d.%d=%lu", s2, t, sbDiffTSS[i][s2][t]);
			fprintf(stderr, "\n");
		} } }
	static int sbAB = -1; if (sbAB < 0) sbAB = getenv("BOB_STATEBLOCKS_AB") ? 1 : 0;
	if (!bob_sb_enabled() || (sbAB && g_tablefog_suppress)) return D3D_OK;
	for (int k = 0; k < SB_NRS; k++) DEV_SetRenderState(dev, (D3DRENDERSTATETYPE)k_sbPixelRS[k], b.rs[k]);
	for (int s = 0; s < 8; s++) for (int t = 1; t < 32; t++) {
		if (t == 11 || t == 24) continue;
		g_tssShadow[s][t] = b.tss[s][t];
		if (t == 12) g_tssAddrU[s] = g_tssAddrV[s] = b.tss[s][t];
		else if (t == 13) g_tssAddrU[s] = b.tss[s][t];
		else if (t == 14) g_tssAddrV[s] = b.tss[s][t];
	}
	return D3D_OK;
}
static HRESULT DEV_EnumTextureFormats(IDirect3DDevice7*, void* cbv, LPVOID arg) {
	typedef HRESULT (*TFCB)(LPDDPIXELFORMAT, LPVOID); TFCB cb=(TFCB)cbv; if(!cb) return DD_OK;
	DDPIXELFORMAT pf;
	struct { DWORD bits, r,g,b,a; } fmts[] = {
		{16,0xF800,0x07E0,0x001F,0}, {16,0x7C00,0x03E0,0x001F,0x8000}, {16,0x0F00,0x00F0,0x000F,0xF000},
	};
	for (unsigned i=0;i<sizeof(fmts)/sizeof(fmts[0]);++i){
		memset(&pf,0,sizeof(pf)); pf.dwSize=sizeof(pf); pf.dwFlags=DDPF_RGB|(fmts[i].a?DDPF_ALPHAPIXELS:0);
		pf.dwRGBBitCount=fmts[i].bits; pf.dwRBitMask=fmts[i].r; pf.dwGBitMask=fmts[i].g; pf.dwBBitMask=fmts[i].b; pf.dwRGBAlphaBitMask=fmts[i].a;
		if (cb(&pf,arg)==0) return DD_OK;
	}
	return DD_OK;
}
static HRESULT DEV_GetCaps(IDirect3DDevice7*, LPD3DDEVICEDESC7 d) { if(d) fill_devdesc(d,&IID_IDirect3DTnLHalDevice); return D3D_OK; }
static HRESULT DEV_GetDirect3D(IDirect3DDevice7*, LPDIRECT3D7* p) { if(p)*p=(IDirect3D7*)&g_theD3D; return D3D_OK; }
static HRESULT DEV_ValidateDevice(IDirect3DDevice7*, LPDWORD passes) { if(passes)*passes=1; return D3D_OK; }

static HRESULT CLIP_SetHWnd(IDirectDrawClipper* This, DWORD, HWND h) { ((GLClipper*)This)->hwnd=h; return DD_OK; }
static HRESULT PAL_SetEntries(IDirectDrawPalette* This, DWORD, DWORD start, DWORD n, LPPALETTEENTRY e) {
	GLPalette* p=(GLPalette*)This; if(e && start+n<=256) memcpy(&p->ent[start], e, n*sizeof(PALETTEENTRY)); return DD_OK;
}
static HRESULT PAL_GetEntries(IDirectDrawPalette* This, DWORD, DWORD start, DWORD n, LPPALETTEENTRY e) {
	GLPalette* p=(GLPalette*)This; if(e && start+n<=256) memcpy(e, &p->ent[start], n*sizeof(PALETTEENTRY)); return DD_OK;
}

static HRESULT DEV_generic_stub(void*) { return D3D_OK; }
static HRESULT DEV_QueryInterface(IDirect3DDevice7* This, REFIID, void** ppv) { if (ppv) *ppv = This; return D3D_OK; }

static void init_vtbls_once(void)
{
	static int done = 0; if (done) return; done = 1;

	g_surfVtbl.AddRef=SURF_AddRef;
	g_surfVtbl.Release=SURF_Release;
	g_surfVtbl.QueryInterface=SURF_QueryInterface;
	g_surfVtbl.GetSurfaceDesc=SURF_GetSurfaceDesc;
	g_surfVtbl.Lock=SURF_Lock; g_surfVtbl.Unlock=SURF_Unlock;
	g_surfVtbl.GetAttachedSurface=SURF_GetAttachedSurface;
	g_surfVtbl.AddAttachedSurface=SURF_AddAttachedSurface;
	g_surfVtbl.GetPixelFormat=SURF_GetPixelFormat;
	g_surfVtbl.Blt=SURF_Blt; g_surfVtbl.BltFast=SURF_BltFast; g_surfVtbl.Flip=SURF_Flip;
	g_surfVtbl.SetPalette=SURF_SetPalette; g_surfVtbl.SetClipper=SURF_SetClipper;
	g_surfVtbl.SetColorKey=SURF_SetColorKey; g_surfVtbl.GetColorKey=SURF_GetColorKey;
	g_surfVtbl.IsLost=SURF_IsLost; g_surfVtbl.Restore=SURF_Restore;
	g_surfVtbl.GetDC=SURF_GetDC; g_surfVtbl.ReleaseDC=SURF_ReleaseDC;
	g_surfVtbl.PageLock=SURF_PageLock; g_surfVtbl.PageUnlock=SURF_PageUnlock;
	g_surfVtbl.GetCaps=SURF_GetCaps;
	{ typedef HRESULT (*sfn)(void*); sfn* slots=(sfn*)&g_surfVtbl;
	  unsigned n=sizeof(g_surfVtbl)/sizeof(sfn);
	  for (unsigned i=0;i<n;i++) if(!slots[i]) slots[i]=(sfn)DEV_generic_stub; }

	g_clipVtbl.AddRef=(ULONG(*)(IDirectDrawClipper*))generic_addref;
	g_clipVtbl.Release=(ULONG(*)(IDirectDrawClipper*))generic_release;
	g_clipVtbl.SetHWnd=CLIP_SetHWnd;

	g_palVtbl.AddRef=(ULONG(*)(IDirectDrawPalette*))generic_addref;
	g_palVtbl.Release=(ULONG(*)(IDirectDrawPalette*))generic_release;
	g_palVtbl.SetEntries=PAL_SetEntries; g_palVtbl.GetEntries=PAL_GetEntries;

	g_vbVtbl.AddRef=(ULONG(*)(IDirect3DVertexBuffer7*))generic_addref;
	g_vbVtbl.Release=VB_Release;
	g_vbVtbl.Lock=VB_Lock; g_vbVtbl.Unlock=VB_Unlock; g_vbVtbl.ProcessVertices=VB_ProcessVertices;

	g_devVtbl.AddRef=(ULONG(*)(IDirect3DDevice7*))generic_addref;
	g_devVtbl.Release=(ULONG(*)(IDirect3DDevice7*))generic_release;
	g_devVtbl.BeginScene=DEV_BeginScene; g_devVtbl.EndScene=DEV_EndScene; g_devVtbl.Clear=DEV_Clear;
	g_devVtbl.SetViewport=DEV_SetViewport; g_devVtbl.GetViewport=DEV_GetViewport;
	g_devVtbl.SetRenderTarget=DEV_SetRenderTarget;
	g_devVtbl.SetRenderState=DEV_SetRenderState; g_devVtbl.GetRenderState=DEV_GetRenderState;
	g_devVtbl.SetTextureStageState=DEV_SetTextureStageState; g_devVtbl.GetTextureStageState=DEV_GetTextureStageState;
	g_devVtbl.SetTransform=DEV_SetTransform; g_devVtbl.SetTexture=DEV_SetTexture;
	g_devVtbl.SetMaterial=DEV_SetMaterial; g_devVtbl.SetLight=DEV_SetLight; g_devVtbl.LightEnable=DEV_LightEnable;
	g_devVtbl.DrawPrimitiveVB=DEV_DrawPrimitiveVB; g_devVtbl.DrawIndexedPrimitiveVB=DEV_DrawIndexedPrimitiveVB;
	g_devVtbl.DrawPrimitive=DEV_DrawPrimitive;
	g_devVtbl.CreateStateBlock=DEV_CreateStateBlock; g_devVtbl.ApplyStateBlock=DEV_ApplyStateBlock;
	g_devVtbl.DeleteStateBlock=DEV_DeleteStateBlock;
	g_devVtbl.EnumTextureFormats=DEV_EnumTextureFormats; g_devVtbl.GetCaps=DEV_GetCaps;
	g_devVtbl.ValidateDevice=DEV_ValidateDevice;
	g_devVtbl.GetDirect3D=DEV_GetDirect3D;
	g_devVtbl.QueryInterface=DEV_QueryInterface;
	{
		typedef HRESULT (*devfn)(void*);
		devfn* slots = (devfn*)&g_devVtbl;
		unsigned n = sizeof(g_devVtbl)/sizeof(devfn);
		for (unsigned i=0;i<n;i++) if (!slots[i]) slots[i] = (devfn)DEV_generic_stub;
	}
	g_theDevice.lpVtbl=&g_devVtbl;

	g_d3dVtbl.AddRef=(ULONG(*)(IDirect3D7*))generic_addref;
	g_d3dVtbl.Release=(ULONG(*)(IDirect3D7*))generic_release;
	g_d3dVtbl.QueryInterface=D3D_QueryInterface;
	g_d3dVtbl.EnumDevices=D3D_EnumDevices; g_d3dVtbl.CreateDevice=D3D_CreateDevice;
	g_d3dVtbl.CreateVertexBuffer=D3D_CreateVertexBuffer;
	g_d3dVtbl.EnumZBufferFormats=D3D_EnumZBufferFormats;
	g_d3dVtbl.EvictManagedTextures=D3D_EvictManagedTextures;
	g_theD3D.lpVtbl=&g_d3dVtbl;

	g_ddVtbl.AddRef=DD_AddRef;
	g_ddVtbl.Release=DD_Release;
	g_ddVtbl.QueryInterface=DD_QueryInterface;
	g_ddVtbl.CreateSurface=DD_CreateSurface;
	g_ddVtbl.SetCooperativeLevel=DD_SetCooperativeLevel;
	g_ddVtbl.SetDisplayMode=DD_SetDisplayMode; g_ddVtbl.RestoreDisplayMode=DD_RestoreDisplayMode;
	g_ddVtbl.GetCaps=DD_GetCaps; g_ddVtbl.GetAvailableVidMem=DD_GetAvailableVidMem;
	g_ddVtbl.GetDeviceIdentifier=DD_GetDeviceIdentifier; g_ddVtbl.GetDisplayMode=DD_GetDisplayMode;
	g_ddVtbl.EnumDisplayModes=DD_EnumDisplayModes;
	g_ddVtbl.CreateClipper=DD_CreateClipper; g_ddVtbl.CreatePalette=DD_CreatePalette;
}

extern "C" HRESULT DirectDrawCreateEx(GUID*, LPVOID* lplpDD, REFIID, IUnknown*)
{
	init_vtbls_once();
	GLDD7* dd = (GLDD7*)calloc(1, sizeof(GLDD7));
	dd->lpVtbl = &g_ddVtbl;
	dd->ref = 1;
	if (lplpDD) *lplpDD = dd;
	VLOG("DirectDrawCreateEx -> %p\n", (void*)dd);
	return DD_OK;
}

extern "C" HRESULT DirectDrawEnumerateExA(LPDDENUMCALLBACKEXA cb, LPVOID ctx, DWORD)
{
	if (cb) cb(NULL, (LPSTR)"Primary Display Driver", (LPSTR)"display", ctx, NULL);
	return DD_OK;
}

static IDirectInputVtbl       g_diVtbl;
static IDirectInputDeviceVtbl g_didevVtbl;
static IDirectInputDeviceA    g_diKeyboard, g_diJoystick, g_diGeneric;
#define BOB_NMOUSEDEV 16
struct BobMouseDev { IDirectInputDeviceA dev; int axisOfs[3]; int buttonOfs[8]; int lastBtn[8]; int init; int pdx, pdy; int fmtSet; };
static BobMouseDev g_mouseDev[BOB_NMOUSEDEV];
static int g_mouseDevRef[BOB_NMOUSEDEV];
static int g_mouseDevCount = 0;
static BobMouseDev* mouse_dev_of(IDirectInputDeviceA* p) {
	for (int i=0;i<BOB_NMOUSEDEV;i++) if (p==&g_mouseDev[i].dev) return &g_mouseDev[i];
	return NULL;
}

static SDL_Joystick* g_sdlJoy = NULL;
static int g_joyNAxes=0, g_joyNButtons=0, g_joyNHats=0;
static int g_joyAxisOfs[16];
static int g_joyButtonOfs[64];
static int g_padReplayActive = 0;
static int g_padAnalyseBtnPub = -1;
static int g_padReplayBtn[3] = {-1, -1, -1};
#ifdef _WIN32
static int g_joyGuideBtn = -1;
#endif
static int joy_btn(int i)
{
    static int fake = -2;
    if (fake == -2) { const char* v = getenv("BOB_FAKE_BTN"); fake = v ? atoi(v) : -1; }
    if (fake >= 0 && i == fake) return 1;
#ifdef _WIN32
    if (i == g_joyGuideBtn) return 0;
#endif
    if (g_padReplayActive && (i == g_padReplayBtn[0] || i == g_padReplayBtn[1] || i == g_padReplayBtn[2])) return 0;
    if (i == g_padAnalyseBtnPub && bob_live_active()) return 0;
    return g_sdlJoy ? SDL_JoystickGetButton(g_sdlJoy, i) : 0;
}
static int g_joyHatOfs = -1;
static DWORD g_joyLastPov = 0xFFFFFFFF;
static int g_joyTraced = 0;
static int g_joyLastAxis[16];
static int g_joyLastBtn[64];
static int g_joyLastInit = 0;
static int g_joyAxMin[16], g_joyAxMax[16];

static int g_joyPick=-1;
static int g_vjoyIndex=-1; static Uint32 g_vjoyT0=0; static const char* g_vjoyNext=NULL; static SDL_Joystick* g_vjoyJ=NULL;
static void vjoy_tick(void) {
	if (!g_vjoyJ || !g_vjoyNext || !*g_vjoyNext) return;
	if (!g_vjoyT0) { g_vjoyT0=SDL_GetTicks(); if (!g_vjoyT0) g_vjoyT0=1; fprintf(stderr,"[vjoy] first poll: script clock starts\n"); }
	const double t=(SDL_GetTicks()-g_vjoyT0)/1000.0;
	while (g_vjoyNext && *g_vjoyNext) {
		char step[64]; const char* e=strchr(g_vjoyNext,';'); size_t n=e?(size_t)(e-g_vjoyNext):strlen(g_vjoyNext);
		if (n>=sizeof step) n=sizeof step-1; memcpy(step,g_vjoyNext,n); step[n]=0;
		double ts=0; char what[48]=""; if (sscanf(step,"%lf:%47s",&ts,what)!=2) { g_vjoyNext=e?e+1:NULL; continue; }
		if (ts>t) return;
		int i=0,v=0;
		if (!strcmp(what,"detach")) { if (g_vjoyIndex>=0) SDL_JoystickDetachVirtual(g_vjoyIndex); g_vjoyIndex=-1; }
		else if (sscanf(what,"a%d=%d",&i,&v)==2) SDL_JoystickSetVirtualAxis(g_vjoyJ,i,(Sint16)v);
		else if (sscanf(what,"b%d=%d",&i,&v)==2) SDL_JoystickSetVirtualButton(g_vjoyJ,i,(Uint8)v);
		else if (sscanf(what,"tap%d",&i)==1) { SDL_JoystickSetVirtualButton(g_vjoyJ,i,1); SDL_JoystickUpdate(); SDL_JoystickSetVirtualButton(g_vjoyJ,i,0); SDL_JoystickUpdate(); }
		else if (sscanf(what,"h%d=%d",&i,&v)==2) SDL_JoystickSetVirtualHat(g_vjoyJ,i,(Uint8)v);
		fprintf(stderr,"[vjoy] t=%.2f %s\n",t,what);
		g_vjoyNext=e?e+1:NULL; }
}
static int joy_word(const char* lo, const char* const* w) { for (; *w; w++) if (strstr(lo,*w)) return 1; return 0; }
static int joy_rank(int i)
{
	const char* nm=SDL_JoystickNameForIndex(i); char lo[160]; int k=0;
	for (; nm && nm[k] && k<(int)sizeof lo-1; k++) lo[k]=(char)tolower((unsigned char)nm[k]); lo[k]=0;
	static const char* const aux[]={"pedal","rudder","throttle","quadrant",NULL};
	static const char* const mainw[]={"stick","hotas","yoke","wheel","extreme 3d","attack 3","t.16000","x52","x-52",NULL};
	static const char* const padw[]={"gamepad","game pad"," pad","controller","x-box","xbox","playstation","dualshock","dualsense","8bitdo","joy-con",NULL};
	SDL_JoystickType t=SDL_JoystickGetDeviceType(i);
	if (t==SDL_JOYSTICK_TYPE_THROTTLE || (joy_word(lo,aux) && !joy_word(lo,mainw))) return -1;
	if (t==SDL_JOYSTICK_TYPE_FLIGHT_STICK || t==SDL_JOYSTICK_TYPE_WHEEL || t==SDL_JOYSTICK_TYPE_ARCADE_STICK) return 0;
	if (!SDL_WasInit(SDL_INIT_GAMECONTROLLER)) SDL_InitSubSystem(SDL_INIT_GAMECONTROLLER);
	if (SDL_IsGameController(i) || t==SDL_JOYSTICK_TYPE_GAMECONTROLLER) return 2;
	char sp[164]; snprintf(sp,sizeof sp," %s",lo);
	return joy_word(sp,padw)?2:0;
}
static int g_joyIsPad=0;
static void joy_open(void) {
	static int tried=0; if (tried) return; tried=1;
	for (int i=0;i<16;i++) g_joyAxisOfs[i]=-1;
	for (int i=0;i<64;i++) g_joyButtonOfs[i]=-1;
	if (getenv("BOB_NOJOY")) return;
#ifdef _WIN32
	SDL_SetHint(SDL_HINT_JOYSTICK_RAWINPUT, "0");
	SDL_SetHint(SDL_HINT_JOYSTICK_WGI, "0");
#endif
	if (!(SDL_WasInit(SDL_INIT_JOYSTICK))) SDL_InitSubSystem(SDL_INIT_JOYSTICK);
	SDL_SetHint(SDL_HINT_JOYSTICK_ALLOW_BACKGROUND_EVENTS, "1");
	if (getenv("BOB_VJOY")) {
		char nm[64]="BOB virtual stick"; int na=4,nb=12,nh=1; const char* v=getenv("BOB_VJOY"); const char* c=strchr(v,',');
		if (c) { size_t n=(size_t)(c-v); if (n>=sizeof nm) n=sizeof nm-1; memcpy(nm,v,n); nm[n]=0; sscanf(c+1,"%d,%d,%d",&na,&nb,&nh); }
		SDL_VirtualJoystickDesc d; SDL_zero(d); d.version=SDL_VIRTUAL_JOYSTICK_DESC_VERSION; d.type=SDL_JOYSTICK_TYPE_FLIGHT_STICK;
		if (strstr(v,",pad")) d.type=SDL_JOYSTICK_TYPE_GAMECONTROLLER;
		d.naxes=(Uint16)na; d.nbuttons=(Uint16)nb; d.nhats=(Uint16)nh; d.name=nm; d.vendor_id=0x626f; d.product_id=0x100;
		g_vjoyIndex=SDL_JoystickAttachVirtualEx(&d);
		fprintf(stderr,"[vjoy] attached '%s' axes=%d buttons=%d hats=%d index=%d%s\n",nm,na,nb,nh,g_vjoyIndex,g_vjoyIndex<0?SDL_GetError():"");
		g_vjoyNext=getenv("BOB_VJOY_SCRIPT");
	}
	for (int i=0;i<SDL_NumJoysticks();i++) {
		const char* dn=SDL_JoystickNameForIndex(i);
		fprintf(stderr,"[joy] device %d: '%s' virtual=%s\n",i,dn?dn:"Joystick",SDL_JoystickIsVirtual(i)?"yes":"no"); }
	if (SDL_NumJoysticks() > 0) {
		int pick = g_vjoyIndex;
		if (pick<0 && !getenv("BOB_JOY")) {
			int best=99;
			for (int i=0;i<SDL_NumJoysticks();i++) { int r=joy_rank(i);
				if (getenv("BOB_TRACE_JOY")) fprintf(stderr,"[joy] device %d rank %d (0 joystick, 2 gamepad, -1 not flown with)\n",i,r);
				if (r>=0 && r<best) { best=r; pick=i; } }
			fprintf(stderr,"[joy] automatic: %s\n",pick<0?"no joystick or gamepad: the keyboard":best==2?"a gamepad":"a joystick");
		}
		if (const char* bj = getenv("BOB_JOY")) {
			if (!strcmp(bj,"none")) pick = -1;
#if defined(_WIN32) || defined(__APPLE__)
			else if (!strncmp(bj,"sdl:",4)) { pick = atoi(bj+4); if (pick<0 || pick>=SDL_NumJoysticks()) pick = -2; }
			else if (bj[0]!='/' && (bj[0]<'0' || bj[0]>'9')) pick = -2;
#endif
			else if (bj[0]=='/') { pick = -1;
				for (int i=0;i<SDL_NumJoysticks();i++) { const char* pp=SDL_JoystickPathForIndex(i);
					if (pp && !strcmp(pp,bj)) { pick=i; break; }
					if (!strncmp(bj,"/dev/input/js",13) && atoi(bj+13)==i && pick<0) pick=i; } }
			else pick = atoi(bj);
#ifdef _WIN32
			if (pick==-2) {
				int best=99; pick=-1;
				for (int i=0;i<SDL_NumJoysticks();i++) { int r=joy_rank(i); if (r>=0 && r<best) { best=r; pick=i; } }
				fprintf(stderr,"[joy] BOB_JOY=%s is not a device here: automatic\n",bj); }
#endif
			fprintf(stderr,"[joy] BOB_JOY=%s -> SDL index %d\n",bj,pick); }
		g_sdlJoy = pick>=0 ? SDL_JoystickOpen(pick) : NULL;
		g_joyPick = g_sdlJoy ? pick : -1;
		if (g_vjoyIndex>=0) g_vjoyJ=g_sdlJoy;
		if (g_sdlJoy) {
			g_joyNAxes=SDL_JoystickNumAxes(g_sdlJoy);
			g_joyNButtons=SDL_JoystickNumButtons(g_sdlJoy);
			g_joyNHats=SDL_JoystickNumHats(g_sdlJoy);
			g_joyIsPad = joy_rank(pick)==2;
#ifdef _WIN32
			if (g_joyIsPad) {
				if (char* map=SDL_GameControllerMappingForDeviceIndex(pick)) {
					if (const char* p=strstr(map,",guide:b")) g_joyGuideBtn=atoi(p+8);
					SDL_free(map);
				}
				if (g_joyGuideBtn>=0) fprintf(stderr,"[joy] the pad's Guide button (SDL button %d) is not read on Windows\n",g_joyGuideBtn);
			}
#endif
			fprintf(stderr,"[joy] opened '%s': axes=%d buttons=%d hats=%d%s\n",
				SDL_JoystickName(g_sdlJoy), g_joyNAxes, g_joyNButtons, g_joyNHats, g_joyIsPad?" (a gamepad)":"");
		}
	}
}

extern "C" int bob_joystick_present(void) { joy_open(); return g_sdlJoy != NULL || bob_ctl_active(); }
extern "C" int bob_joystick_pad_axes(int* rx, int* ry)
{
	joy_open();
	if (bob_ctl_active()) return 0;
	if (!g_sdlJoy || !g_joyIsPad) return 0;
	*rx=3; *ry=4;
	if (char* map=SDL_GameControllerMappingForDeviceIndex(g_joyPick)) {
		if (const char* p=strstr(map,",rightx:a")) *rx=atoi(p+9);
		if (const char* p=strstr(map,",righty:a")) *ry=atoi(p+9);
		SDL_free(map);
	}
	if (*rx<0 || *rx>=g_joyNAxes || *rx>=8) *rx=-1;
	if (*ry<0 || *ry>=g_joyNAxes || *ry>=8) *ry=-1;
	return 1;
}

static void pad_replay_resolve(void)
{
	static int done=0; if (done) return; done=1;
	int def[3]={7,2,1};
	const char* names[3]={"start","x","b"};
	char* map=NULL;
	if (g_joyPick>=0) {
		if (!SDL_WasInit(SDL_INIT_GAMECONTROLLER)) SDL_InitSubSystem(SDL_INIT_GAMECONTROLLER);
		map=SDL_GameControllerMappingForDeviceIndex(g_joyPick);
	}
	for (int k=0;k<3;k++) {
		g_padReplayBtn[k]=def[k];
		if (map) {
			char key[16]; snprintf(key,sizeof key,",%s:b",names[k]);
			const char* p=strstr(map,key);
			if (p) g_padReplayBtn[k]=atoi(p+strlen(key));
		}
		if (g_padReplayBtn[k]>=g_joyNButtons) g_padReplayBtn[k]=-1;
	}
	if (getenv("BOB_TRACE_PADREPLAY"))
		fprintf(stderr,"[padreplay] buttons: play/pause=%d step=%d leave=%d (%s)\n",g_padReplayBtn[0],g_padReplayBtn[1],
			g_padReplayBtn[2],map?"from the controller mapping":"common pad numbering");
	if (map) SDL_free(map);
}
extern "C" int bob_pad_replay_poll(int playback)
{
	static int noPad=-1; if (noPad<0) noPad=getenv("BOB_NO_PAD_REPLAY")?1:0;
	static int last[3]={0,0,0};
	if (noPad || !playback) { g_padReplayActive=0; return 0; }
	joy_open();
	if (!g_sdlJoy) { g_padReplayActive=0; return 0; }
	pad_replay_resolve();
	vjoy_tick(); SDL_JoystickUpdate();
	int ev=0;
	for (int k=0;k<3;k++) {
		int b=g_padReplayBtn[k];
		int v=(b>=0)?SDL_JoystickGetButton(g_sdlJoy,b):0;
		if (v && !last[k] && g_padReplayActive) ev|=1<<k;
		last[k]=v;
	}
	g_padReplayActive=1;
	if (ev && getenv("BOB_TRACE_PADREPLAY"))
		fprintf(stderr,"[padreplay] pad press:%s%s%s\n",(ev&1)?" play/pause":"",(ev&2)?" step":"",(ev&4)?" leave":"");
	return ev;
}
static int g_padPaneBtn[11], g_padPaneHat[11];
static void pad_pane_resolve(void)
{
	static int done=0; if (done) return; done=1;
	static const char* names[11]={"back","a","b","x","y","leftshoulder","rightshoulder","dpup","dpdown","dpleft","dpright"};
	static const int defb[11]={6,0,1,2,3,4,5,-1,-1,-1,-1};
	static const int defh[11]={0,0,0,0,0,0,0,SDL_HAT_UP,SDL_HAT_DOWN,SDL_HAT_LEFT,SDL_HAT_RIGHT};
	char* map=NULL;
	if (g_joyPick>=0) {
		if (!SDL_WasInit(SDL_INIT_GAMECONTROLLER)) SDL_InitSubSystem(SDL_INIT_GAMECONTROLLER);
		map=SDL_GameControllerMappingForDeviceIndex(g_joyPick);
	}
	for (int k=0;k<11;k++) {
		g_padPaneBtn[k]=defb[k]; g_padPaneHat[k]=defh[k];
		if (map) {
			char key[24]; snprintf(key,sizeof key,",%s:",names[k]);
			const char* p=strstr(map,key);
			if (p) { p+=strlen(key); int hh=0,hb=0;
				if (*p=='b') { g_padPaneBtn[k]=atoi(p+1); g_padPaneHat[k]=0; }
				else if (*p=='h' && sscanf(p+1,"%d.%d",&hh,&hb)==2 && hh==0) { g_padPaneBtn[k]=-1; g_padPaneHat[k]=hb; } }
		}
		if (g_padPaneBtn[k]>=g_joyNButtons) g_padPaneBtn[k]=-1;
		if (g_padPaneBtn[k]<0 && g_joyNHats<1) g_padPaneHat[k]=0;
	}
	if (getenv("BOB_TRACE_PADREPLAY")) {
		fprintf(stderr,"[padpane] (%s)",map?"from the controller mapping":"common pad numbering");
		for (int k=0;k<11;k++) fprintf(stderr," %s=%s%d",names[k],g_padPaneBtn[k]>=0?"b":"hat",g_padPaneBtn[k]>=0?g_padPaneBtn[k]:g_padPaneHat[k]);
		fprintf(stderr,"\n");
	}
	if (map) SDL_free(map);
}
extern "C" int bob_pad_pane_poll(void)
{
	static int noPad=-1; if (noPad<0) noPad=getenv("BOB_NO_PAD_ANALYSE")?1:0;
	static int last=0, primed=0;
	if (noPad) return 0;
	joy_open();
	if (!g_sdlJoy) return 0;
	pad_pane_resolve();
	vjoy_tick(); SDL_JoystickUpdate();
	const int hat=g_joyNHats>0?SDL_JoystickGetHat(g_sdlJoy,0):0;
	int now=0;
	for (int k=0;k<11;k++) {
		int v=g_padPaneBtn[k]>=0?SDL_JoystickGetButton(g_sdlJoy,g_padPaneBtn[k]):(g_padPaneHat[k]?((hat&g_padPaneHat[k])!=0):0);
		if (v) now|=1<<k;
	}
	int ev=primed?(now&~last):0;
	last=now; primed=1;
	if (ev && getenv("BOB_TRACE_PADREPLAY")) fprintf(stderr,"[padpane] press mask 0x%x\n",ev);
	return ev;
}

static int g_padAnalyseBtn = -2;
static void pad_analyse_resolve(void)
{
	g_padAnalyseBtn = -1;
	const char* nm = getenv("BOB_PAD_ANALYSE");
	if (!nm || !*nm || !g_sdlJoy) return;
	if (nm[0] == 'b' && nm[1] >= '0' && nm[1] <= '9') g_padAnalyseBtn = atoi(nm + 1);
	else {
		static const char* names[11] = {"a","b","x","y","leftshoulder","rightshoulder","back","start","guide","leftstick","rightstick"};
		for (int k = 0; k < 11; k++) if (!strcmp(nm, names[k])) g_padAnalyseBtn = k;
		char* map = NULL;
		if (g_joyPick >= 0) {
			if (!SDL_WasInit(SDL_INIT_GAMECONTROLLER)) SDL_InitSubSystem(SDL_INIT_GAMECONTROLLER);
			map = SDL_GameControllerMappingForDeviceIndex(g_joyPick);
		}
		if (map) {
			char key[40]; snprintf(key, sizeof key, ",%s:b", nm);
			const char* p = strstr(map, key);
			if (p) g_padAnalyseBtn = atoi(p + strlen(key));
			SDL_free(map);
		}
	}
	if (g_padAnalyseBtn >= g_joyNButtons) g_padAnalyseBtn = -1;
	g_padAnalyseBtnPub = g_padAnalyseBtn;
	if (getenv("BOB_TRACE_PADREPLAY")) fprintf(stderr, "[padanalyse] BOB_PAD_ANALYSE=%s -> button %d\n", nm, g_padAnalyseBtn);
}
static void pad_analyse_tick(void)
{
	static volatile int last = 0;
	if (g_padAnalyseBtn == -1) return;
	if (!getenv("BOB_PAD_ANALYSE")) { g_padAnalyseBtn = -1; return; }
	if (!g_diKbAcquired) return;
	if (g_padAnalyseBtn == -2) { joy_open(); pad_analyse_resolve(); if (g_padAnalyseBtn < 0) return; }
	vjoy_tick(); SDL_JoystickUpdate();
	const int v = SDL_JoystickGetButton(g_sdlJoy, g_padAnalyseBtn);
	const int prev = __sync_lock_test_and_set(&last, v);
	if (v && !prev && bob_live_active()) {
		if (getenv("BOB_TRACE_PADREPLAY")) fprintf(stderr, "[padanalyse] press -> ANALYSE\n");
		bob_live_cmd("ANALYSE");
	}
}

extern "C" const char* bob_pad_replay_hint(int line)
{
	joy_open();
	const int pad = g_sdlJoy!=NULL && !getenv("BOB_NO_PAD_REPLAY");
	if (line==0) return pad ? "Replay paused.  Play: P or pad Start." : "Replay paused.  Play: P.";
	if (line==1) return pad ? "Step: 5 or pad X (left button).   Leave: Esc or pad B (right button)."
	                        : "Step: 5.   Leave: Esc.";
	return NULL;
}

static int mouse_sdl_button_for_di(int inst) {
	static int sdlorder = -1;
	if (sdlorder < 0) sdlorder = getenv("BOB_MOUSE_SDLORDER") ? 1 : 0;
	if (sdlorder) return inst + 1;
	switch (inst) {
		case 0: return SDL_BUTTON_LEFT;
		case 1: return SDL_BUTTON_RIGHT;
		case 2: return SDL_BUTTON_MIDDLE;
		default: return inst + 1;
	}
}
static int g_mouseTraced= 0;

static void mouse_get_delta(int* dx, int* dy) {
	*dx=0; *dy=0;
	const char* mf = getenv("BOB_MOUSEFLY");
	if (mf && *mf) { int a=0,b=0; if (sscanf(mf,"%d,%d",&a,&b)>=1){*dx=a;*dy=b;} return; }
	SDL_GetRelativeMouseState(dx, dy);
}
static void mouse_take_delta(BobMouseDev* m, int* dx, int* dy) {
	int a=0,b=0; mouse_get_delta(&a,&b);
	if (getenv("BOB_MOUSEFLY")) { *dx=a; *dy=b; return; }
	for (int i=0;i<g_mouseDevCount;i++) { g_mouseDev[i].pdx+=a; g_mouseDev[i].pdy+=b; }
	*dx=m->pdx; *dy=m->pdy; m->pdx=0; m->pdy=0;
}

static HRESULT DIDEV_GetDeviceState(IDirectInputDeviceA* This, DWORD cb, LPVOID buf) {
	if (buf && cb) memset(buf,0,cb);
	if (This==&g_diKeyboard && buf && cb>=256) {
		int n; const Uint8* st=SDL_GetKeyboardState(&n);
		unsigned char* d=(unsigned char*)buf;
		for (int sc=0;sc<n;sc++) if (st[sc]) { int dik=sdl_to_dik(sc); if(dik&&dik<256) d[dik]=0x80; }
		for (int dik=0;dik<256;dik++) if (g_kbSynth[dik]) d[dik]=0x80;
	}
	if (This==&g_diJoystick && buf && bob_ctl_active()) {
		int n=(int)cb;
		bob_ctl_poll();
		for (int i=0;i<bob_ctl_axes() && i<16;i++) { int o=g_joyAxisOfs[i];
			if (o>=0 && o+4<=n) *(int32_t*)((char*)buf+o) = bob_ctl_axis_di(i)-0x8000; }
	}
	else if (This==&g_diJoystick && buf && g_sdlJoy) {
		int n=(int)cb;
		vjoy_tick(); SDL_JoystickUpdate();
		for (int i=0;i<g_joyNAxes && i<16;i++) { int o=g_joyAxisOfs[i];
			if (o>=0 && o+4<=n) *(int32_t*)((char*)buf+o) = SDL_JoystickGetAxis(g_sdlJoy,i); }
		for (int i=0;i<g_joyNButtons && i<64;i++) { int o=g_joyButtonOfs[i];
			if (o>=0 && o<n) ((unsigned char*)buf)[o] = joy_btn(i)?0x80:0; }
		if (g_joyHatOfs>=0 && g_joyHatOfs+4<=n && g_joyNHats>0) {
			Uint8 h=SDL_JoystickGetHat(g_sdlJoy,0); DWORD pov=0xFFFFFFFF;
			if      (h==SDL_HAT_UP)        pov=0;
			else if (h==SDL_HAT_RIGHTUP)   pov=4500;
			else if (h==SDL_HAT_RIGHT)     pov=9000;
			else if (h==SDL_HAT_RIGHTDOWN) pov=13500;
			else if (h==SDL_HAT_DOWN)      pov=18000;
			else if (h==SDL_HAT_LEFTDOWN)  pov=22500;
			else if (h==SDL_HAT_LEFT)      pov=27000;
			else if (h==SDL_HAT_LEFTUP)    pov=31500;
			*(DWORD*)((char*)buf+g_joyHatOfs)=pov;
		}
		if (getenv("BOB_TRACE_JOY") && g_joyTraced++<4)
			fprintf(stderr,"[joy] state ax0=%d ax1=%d buf=%d bytes\n",
				SDL_JoystickGetAxis(g_sdlJoy,0), g_joyNAxes>1?SDL_JoystickGetAxis(g_sdlJoy,1):0, n);
	}
	BobMouseDev* ms = mouse_dev_of(This);
	if (ms && buf) {
		int n=(int)cb;
		Uint32 bmask = SDL_GetMouseState(NULL,NULL) | bob_test_mouse_buttons();
		for (int i=0;i<3;i++) { int o=ms->buttonOfs[i];
			if (o>=0 && o<n) ((unsigned char*)buf)[o] = (bmask & SDL_BUTTON(mouse_sdl_button_for_di(i)))?0x80:0; }
	}
	return 0;
}
static HRESULT DIDEV_GetDeviceData(IDirectInputDeviceA* This, DWORD, LPDIDEVICEOBJECTDATA buf, LPDWORD inout, DWORD flags) {
	if (!inout) return 0;
	if (This==&g_diJoystick && bob_ctl_active()) {
		if (!g_joyLastInit) { for(int i=0;i<16;i++){ g_joyLastAxis[i]=-999999; g_joyAxMin[i]=99999; g_joyAxMax[i]=-99999; } for(int i=0;i<64;i++) g_joyLastBtn[i]=-1; g_joyLastInit=1; }
		bob_ctl_poll();
		DWORD want=*inout, got=0;
		for (int i=0;i<bob_ctl_axes() && i<16 && got<want;i++) if (g_joyAxisOfs[i]>=0) {
			int v=bob_ctl_axis_di(i);
			if (v!=g_joyLastAxis[i]) {
				if (buf){ memset(&buf[got],0,sizeof(buf[got])); buf[got].dwOfs=(DWORD)g_joyAxisOfs[i];
					buf[got].dwData=(DWORD)v; buf[got].dwSequence=++g_kbSeq; }
				if (!(flags & 0x1 )) g_joyLastAxis[i]=v;
				got++;
			}
		}
		*inout=got;
		return 0;
	}
	if (This==&g_diJoystick && g_sdlJoy) {
		if (!g_joyLastInit) { for(int i=0;i<16;i++){ g_joyLastAxis[i]=-999999; g_joyAxMin[i]=99999; g_joyAxMax[i]=-99999; } for(int i=0;i<64;i++) g_joyLastBtn[i]=-1; g_joyLastInit=1; }
		vjoy_tick(); SDL_JoystickUpdate();
		if (getenv("BOB_TRACE_JOY")) {
			for (int i=0;i<g_joyNAxes && i<16;i++) { int r=SDL_JoystickGetAxis(g_sdlJoy,i);
				if(r<g_joyAxMin[i])g_joyAxMin[i]=r; if(r>g_joyAxMax[i])g_joyAxMax[i]=r; }
			static int rc=0; if ((rc++ % 20)==0)
				fprintf(stderr,"[joy] LIVE a0=%6d a1=%6d a2=%6d a3=%6d | ranges a0[%d..%d] a1[%d..%d] a2[%d..%d] a3[%d..%d]\n",
					SDL_JoystickGetAxis(g_sdlJoy,0),SDL_JoystickGetAxis(g_sdlJoy,1),SDL_JoystickGetAxis(g_sdlJoy,2),SDL_JoystickGetAxis(g_sdlJoy,3),
					g_joyAxMin[0],g_joyAxMax[0],g_joyAxMin[1],g_joyAxMax[1],g_joyAxMin[2],g_joyAxMax[2],g_joyAxMin[3],g_joyAxMax[3]);
		}
		DWORD want=*inout, got=0;
		for (int i=0;i<g_joyNAxes && i<16 && got<want;i++) if (g_joyAxisOfs[i]>=0) {
			int v=SDL_JoystickGetAxis(g_sdlJoy,i)+0x8000;
			if (v!=g_joyLastAxis[i]) {
				if (buf){ memset(&buf[got],0,sizeof(buf[got])); buf[got].dwOfs=(DWORD)g_joyAxisOfs[i];
					buf[got].dwData=(DWORD)v; buf[got].dwSequence=++g_kbSeq; }
				if (!(flags & 0x1 )) g_joyLastAxis[i]=v;
				got++;
			}
		}
		for (int i=0;i<g_joyNButtons && i<64 && got<want;i++) if (g_joyButtonOfs[i]>=0) {
			int v=joy_btn(i)?0x80:0;
			if (v!=g_joyLastBtn[i]) {
				if (buf){ memset(&buf[got],0,sizeof(buf[got])); buf[got].dwOfs=(DWORD)g_joyButtonOfs[i];
					buf[got].dwData=(DWORD)v; buf[got].dwSequence=++g_kbSeq; }
				if (!(flags & 0x1)) g_joyLastBtn[i]=v;
				got++;
			}
		}
		static const int noHat = getenv("BOB_NO_JOY_HAT") ? 1 : 0;
		if (!noHat && g_joyHatOfs>=0 && g_joyNHats>0 && got<want) {
			Uint8 h=SDL_JoystickGetHat(g_sdlJoy,0); DWORD pov=0xFFFFFFFF;
			if      (h==SDL_HAT_UP)        pov=0;
			else if (h==SDL_HAT_RIGHTUP)   pov=4500;
			else if (h==SDL_HAT_RIGHT)     pov=9000;
			else if (h==SDL_HAT_RIGHTDOWN) pov=13500;
			else if (h==SDL_HAT_DOWN)      pov=18000;
			else if (h==SDL_HAT_LEFTDOWN)  pov=22500;
			else if (h==SDL_HAT_LEFT)      pov=27000;
			else if (h==SDL_HAT_LEFTUP)    pov=31500;
			if (pov!=g_joyLastPov) {
				if (buf){ memset(&buf[got],0,sizeof(buf[got])); buf[got].dwOfs=(DWORD)g_joyHatOfs;
					buf[got].dwData=pov; buf[got].dwSequence=++g_kbSeq; }
				if (!(flags & 0x1)) g_joyLastPov=pov;
				if (getenv("BOB_TRACE_JOY"))
					fprintf(stderr,"[joy] HAT event: sdl=%d -> pov=%lu at ofs=%d\n",(int)h,(unsigned long)pov,g_joyHatOfs);
				got++;
			}
		}
		if (getenv("BOB_TRACE_JOY") && got && g_joyTraced++<8)
			fprintf(stderr,"[joy] GetDeviceData: %lu change events (ax0=%d)\n",(unsigned long)got,SDL_JoystickGetAxis(g_sdlJoy,0));
		*inout=got;
		return 0;
	}
	if (BobMouseDev* ms = mouse_dev_of(This)) {
		if (!ms->init) { for(int i=0;i<8;i++) ms->lastBtn[i]=-1; ms->init=1; }
		int dx=0,dy=0; mouse_take_delta(ms,&dx,&dy);
		Uint32 bmask = SDL_GetMouseState(NULL,NULL) | bob_test_mouse_buttons();
		DWORD want=*inout, got=0;
		if (ms->axisOfs[0]>=0 && dx && got<want) {
			if (buf){ memset(&buf[got],0,sizeof(buf[got])); buf[got].dwOfs=(DWORD)ms->axisOfs[0];
				buf[got].dwData=(DWORD)(short)dx; buf[got].dwSequence=++g_kbSeq; }
			got++;
		}
		if (ms->axisOfs[1]>=0 && dy && got<want) {
			if (buf){ memset(&buf[got],0,sizeof(buf[got])); buf[got].dwOfs=(DWORD)ms->axisOfs[1];
				buf[got].dwData=(DWORD)(short)dy; buf[got].dwSequence=++g_kbSeq; }
			got++;
		}
		for (int i=0;i<3 && got<want;i++) if (ms->buttonOfs[i]>=0) {
			int v=(bmask & SDL_BUTTON(mouse_sdl_button_for_di(i)))?0x80:0;
			if (v!=ms->lastBtn[i]) {
				if (buf){ memset(&buf[got],0,sizeof(buf[got])); buf[got].dwOfs=(DWORD)ms->buttonOfs[i];
					buf[got].dwData=(DWORD)v; buf[got].dwSequence=++g_kbSeq; }
				if (!(flags & 0x1 )) ms->lastBtn[i]=v;
				if (getenv("BOB_TRACE_DIMOUSE")) fprintf(stderr,"[dimouse] dev#%d button%d %s ofs=%d\n",(int)(ms-g_mouseDev),i,v?"DOWN":"UP",ms->buttonOfs[i]);
				got++;
			}
		}
		if (getenv("BOB_TRACE_MOUSE") && got && g_mouseTraced++<8)
			fprintf(stderr,"[mouse] GetDeviceData: %lu events (dx=%d dy=%d ofsX=%d ofsY=%d)\n",
				(unsigned long)got,dx,dy,ms->axisOfs[0],ms->axisOfs[1]);
		*inout=got;
		return 0;
	}
	if (This!=&g_diKeyboard) { *inout=0; return 0; }
	DWORD want=*inout, got=0;
	while (got<want && g_kbHead!=g_kbTail) {
		if (buf) { memset(&buf[got],0,sizeof(buf[got]));
			buf[got].dwOfs=g_kbq[g_kbHead].ofs; buf[got].dwData=g_kbq[g_kbHead].data;
			buf[got].dwSequence=++g_kbSeq; }
		if (!(flags & 0x1 )) g_kbHead=(g_kbHead+1)%BOB_KBQ;
		got++;
	}
	*inout=got;
	return 0;
}
static HRESULT DIDEV_Acquire(IDirectInputDeviceA* This) { if (This==&g_diKeyboard) g_diKbAcquired=1; return 0; }
static HRESULT DIDEV_SetEventNotify(IDirectInputDeviceA* This, HANDLE h) { if (This==&g_diKeyboard) g_diKbNotify=(void*)h; return 0; }
static HRESULT DIDEV_ok(IDirectInputDeviceA*) { return 0; }
static HRESULT DIDEV_SetProperty(IDirectInputDeviceA*, REFGUID, LPCDIPROPHEADER) { return 0; }
static HRESULT DIDEV_GetProperty(IDirectInputDeviceA*, REFGUID, LPDIPROPHEADER) { return 0; }
static HRESULT DIDEV_SetDataFormat(IDirectInputDeviceA* This, LPCDIDATAFORMAT fmt) {
	if (This==&g_diJoystick && fmt && fmt->rgodf) {
		for (int i=0;i<16;i++) g_joyAxisOfs[i]=-1;
		for (int i=0;i<64;i++) g_joyButtonOfs[i]=-1;
		g_joyHatOfs=-1;
		for (DWORD i=0;i<fmt->dwNumObjs;i++) {
			DWORD t=fmt->rgodf[i].dwType; int inst=(int)DIDFT_GETINSTANCE(t); int type=(int)DIDFT_GETTYPE(t);
			int ofs=(int)fmt->rgodf[i].dwOfs;
			if (type & (DIDFT_ABSAXIS|DIDFT_RELAXIS)) { if (inst>=0 && inst<16) g_joyAxisOfs[inst]=ofs; }
			else if (type & DIDFT_BUTTON)             { if (inst>=0 && inst<64) g_joyButtonOfs[inst]=ofs; }
			else if (type & DIDFT_POV)                { g_joyHatOfs=ofs; }
		}
		if (getenv("BOB_TRACE_JOY")) fprintf(stderr,"[joy] SetDataFormat: %lu objs, ax0ofs=%d btn0ofs=%d povofs=%d\n",
			(unsigned long)fmt->dwNumObjs, g_joyAxisOfs[0], g_joyButtonOfs[0], g_joyHatOfs);
	}
	if (BobMouseDev* ms = mouse_dev_of(This)) if (fmt && fmt->rgodf) {
		ms->fmtSet=1;
		for (int i=0;i<3;i++) ms->axisOfs[i]=-1;
		for (int i=0;i<8;i++) ms->buttonOfs[i]=-1;
		for (DWORD i=0;i<fmt->dwNumObjs;i++) {
			DWORD t=fmt->rgodf[i].dwType; int inst=(int)DIDFT_GETINSTANCE(t); int type=(int)DIDFT_GETTYPE(t);
			int ofs=(int)fmt->rgodf[i].dwOfs;
			if (type & (DIDFT_ABSAXIS|DIDFT_RELAXIS)) { if (inst>=0 && inst<3) ms->axisOfs[inst]=ofs; }
			else if (type & DIDFT_BUTTON)             { if (inst>=0 && inst<8) ms->buttonOfs[inst]=ofs; }
		}
		if (getenv("BOB_TRACE_MOUSE")) fprintf(stderr,"[mouse] SetDataFormat dev#%d: %lu objs, Xofs=%d Yofs=%d btn0ofs=%d\n",
			(int)(ms-g_mouseDev), (unsigned long)fmt->dwNumObjs, ms->axisOfs[0], ms->axisOfs[1], ms->buttonOfs[0]);
	}
	return 0;
}
static HRESULT DIDEV_SetCoop(IDirectInputDeviceA*, HWND, DWORD) { return 0; }
static inline int didft_want(DWORD flags, DWORD typebit) { return flags==DIDFT_ALL || (flags & typebit); }
extern "C" int bob_ffb_available(void);
extern "C" HRESULT bob_ffb_create_effect(REFGUID g, LPCDIEFFECT e, LPDIRECTINPUTEFFECT* out);
extern "C" void bob_ffb_stop_all_effects(void);
extern "C" void bob_ffb_frame(void);
extern "C" void* bob_ffb_sdl_joystick(void) { return (void*)g_sdlJoy; }
static HRESULT DIDEV_CreateEffect(IDirectInputDeviceA* This, REFGUID g, LPCDIEFFECT e, LPDIRECTINPUTEFFECT* out, IUnknown*) {
	if (out) *out=NULL;
	if (This!=&g_diJoystick) return DIERR_UNSUPPORTED;
	return bob_ffb_create_effect(g,e,out);
}
static HRESULT DIDEV_FFState(IDirectInputDeviceA*, LPDWORD out) { if (out) *out=0; return 0; }
static HRESULT DIDEV_FFCommand(IDirectInputDeviceA* This, DWORD) { if (This==&g_diJoystick) bob_ffb_stop_all_effects(); return 0; }
static HRESULT DIDEV_EnumEffects(IDirectInputDeviceA*, LPDIENUMEFFECTSCALLBACKA, LPVOID, DWORD) { return 0; }
static HRESULT DIDEV_EnumObjects(IDirectInputDeviceA* This, LPDIENUMDEVICEOBJECTSCALLBACKA cb, LPVOID ref, DWORD flags) {
	if (mouse_dev_of(This)) {
		if (!cb) return 0;
		const GUID* mAx[2]={&GUID_XAxis,&GUID_YAxis};
		DIDEVICEOBJECTINSTANCEA o;
		if (didft_want(flags,DIDFT_AXIS)) for (int i=0;i<2;i++) {
			memset(&o,0,sizeof(o)); o.dwSize=sizeof(o);
			o.guidType=*mAx[i]; o.dwType=DIDFT_RELAXIS|DIDFT_MAKEINSTANCE(i); o.dwOfs=i*4;
			snprintf(o.tszName,sizeof(o.tszName),"Mouse Axis %d",i);
			if (!cb(&o,ref)) return 0;
		}
		if (didft_want(flags,DIDFT_BUTTON)) for (int i=0;i<3;i++) {
			memset(&o,0,sizeof(o)); o.dwSize=sizeof(o);
			o.guidType=GUID_Button; o.dwType=DIDFT_BUTTON|DIDFT_MAKEINSTANCE(i);
			snprintf(o.tszName,sizeof(o.tszName),"Mouse Button %d",i);
			if (!cb(&o,ref)) return 0;
		}
		return 0;
	}
	if (This!=&g_diJoystick || !cb || (!g_sdlJoy && !bob_ctl_active())) return 0;
	const GUID* axisGuids[4]={&GUID_XAxis,&GUID_YAxis,&GUID_ZAxis,&GUID_RzAxis};
	DIDEVICEOBJECTINSTANCEA o;
	if (bob_ctl_active()) {
		if (didft_want(flags,DIDFT_AXIS)) for (int i=0;i<bob_ctl_axes() && i<16;i++) {
			memset(&o,0,sizeof(o)); o.dwSize=sizeof(o);
			o.guidType=*axisGuids[i<4?i:0]; o.dwType=DIDFT_ABSAXIS|DIDFT_MAKEINSTANCE(i); o.dwOfs=i*4;
			if (i<2 && bob_ffb_available()) { o.dwFlags|=DIDOI_FFACTUATOR; o.dwType|=DIDFT_FFACTUATOR; }
			snprintf(o.tszName,sizeof(o.tszName),"Axis %d",i);
			if (!cb(&o,ref)) return 0;
		}
		return 0;
	}
	if (didft_want(flags,DIDFT_AXIS)) for (int i=0;i<g_joyNAxes && i<16;i++) {
		memset(&o,0,sizeof(o)); o.dwSize=sizeof(o);
		o.guidType=*axisGuids[i<4?i:0]; o.dwType=DIDFT_ABSAXIS|DIDFT_MAKEINSTANCE(i); o.dwOfs=i*4;
		if (i<2 && bob_ffb_available()) { o.dwFlags|=DIDOI_FFACTUATOR; o.dwType|=DIDFT_FFACTUATOR; }
		snprintf(o.tszName,sizeof(o.tszName),"Axis %d",i);
		if (!cb(&o,ref)) return 0;
	}
	if (didft_want(flags,DIDFT_BUTTON)) for (int i=0;i<g_joyNButtons && i<64;i++) {
		memset(&o,0,sizeof(o)); o.dwSize=sizeof(o);
		o.guidType=GUID_Button; o.dwType=DIDFT_BUTTON|DIDFT_MAKEINSTANCE(i);
		snprintf(o.tszName,sizeof(o.tszName),"Button %d",i);
		if (!cb(&o,ref)) return 0;
	}
	if (didft_want(flags,DIDFT_POV)) for (int i=0;i<g_joyNHats && i<4;i++) {
		memset(&o,0,sizeof(o)); o.dwSize=sizeof(o);
		o.guidType=GUID_POV; o.dwType=DIDFT_POV|DIDFT_MAKEINSTANCE(i);
		snprintf(o.tszName,sizeof(o.tszName),"Hat %d",i);
		if (!cb(&o,ref)) return 0;
	}
	return 0;
}
static HRESULT DIDEV_QueryInterface(IDirectInputDeviceA* This, REFIID, void** ppv) { if (ppv) *ppv=This; for (int i=0;i<BOB_NMOUSEDEV;i++) if (This==&g_mouseDev[i].dev) g_mouseDevRef[i]++; return 0; }
static HRESULT DIDEV_GetCaps(IDirectInputDeviceA* This, LPDIDEVCAPS c) {
	if (c) { DWORD sz=c->dwSize; memset(c,0,sz?sz:sizeof(*c)); c->dwSize=sz?sz:sizeof(*c);
		if (This==&g_diJoystick && bob_ctl_active()) {
			c->dwDevType=DIDEVTYPE_JOYSTICK; c->dwAxes=bob_ctl_axes(); c->dwButtons=0; c->dwPOVs=0; }
		else if (This==&g_diJoystick && g_sdlJoy) {
			c->dwDevType=DIDEVTYPE_JOYSTICK; c->dwAxes=g_joyNAxes; c->dwButtons=g_joyNButtons; c->dwPOVs=g_joyNHats; }
		if (This==&g_diJoystick && (g_sdlJoy || bob_ctl_active()) && bob_ffb_available()) c->dwFlags|=DIDC_FORCEFEEDBACK;
		else if (mouse_dev_of(This)) {
			c->dwDevType=DIDEVTYPE_MOUSE; c->dwAxes=2; c->dwButtons=3; c->dwPOVs=0; }
	}
	return 0;
}
static ULONG   DIDEV_addref(IDirectInputDeviceA* This) { for (int i=0;i<BOB_NMOUSEDEV;i++) if (This==&g_mouseDev[i].dev) return ++g_mouseDevRef[i]; return 1; }
static ULONG   DIDEV_release(IDirectInputDeviceA* This) {
	for (int i=0;i<BOB_NMOUSEDEV;i++) if (This==&g_mouseDev[i].dev && g_mouseDevRef[i]>0) {
		if (--g_mouseDevRef[i]==0) { g_mouseDev[i].pdx=g_mouseDev[i].pdy=0; if (getenv("BOB_TRACE_DIMOUSE")) fprintf(stderr,"[dimouse] Release dev#%d (freed)\n",i); }
		return g_mouseDevRef[i]; }
	return 0; }

static HRESULT DI_CreateDevice(IDirectInputA*, REFGUID rguid, LPDIRECTINPUTDEVICE* out, IUnknown*) {
	if (!out) return E_FAIL;
	if      (rguid == GUID_SysKeyboard) *out = &g_diKeyboard;
	else if (rguid == GUID_Joystick)    *out = &g_diJoystick;
	else if (rguid == GUID_SysMouse) {
		int i = -1;
		for (int k=0;k<g_mouseDevCount;k++) if (!g_mouseDevRef[k]) { i=k; break; }
		if (i < 0) i = g_mouseDevCount < BOB_NMOUSEDEV ? g_mouseDevCount++ : BOB_NMOUSEDEV-1;
		g_mouseDevRef[i] = 1; g_mouseDev[i].pdx = g_mouseDev[i].pdy = 0;
		for (int k=0;k<3;k++) g_mouseDev[i].axisOfs[k]=-1;
		for (int k=0;k<8;k++) g_mouseDev[i].buttonOfs[k]=-1;
		g_mouseDev[i].dev.lpVtbl=&g_didevVtbl;
		if (getenv("BOB_TRACE_DIMOUSE")) fprintf(stderr,"[dimouse] CreateDevice(SysMouse) -> dev#%d\n",i);
		*out = &g_mouseDev[i].dev;
	}
	else                                *out = &g_diGeneric;
	return 0;
}
static HRESULT DI_EnumDevices(IDirectInputA*, DWORD devtype, LPDIENUMDEVICESCALLBACKA cb, LPVOID ref, DWORD) {
	if (!cb) return 0;
	joy_open();
	if ((devtype==DIDEVTYPE_JOYSTICK || devtype==0) && (g_sdlJoy || bob_ctl_active())) {
		DIDEVICEINSTANCEA ddi; memset(&ddi,0,sizeof(ddi)); ddi.dwSize=sizeof(ddi);
		ddi.guidInstance=GUID_Joystick; ddi.guidProduct=GUID_Joystick;
		ddi.dwDevType=DIDEVTYPE_JOYSTICK;
		const char* nm=bob_ctl_active() ? "Assigned controls" : SDL_JoystickName(g_sdlJoy); if(!nm) nm="SDL Joystick";
		strncpy(ddi.tszInstanceName,nm,259); strncpy(ddi.tszProductName,nm,259);
		if (getenv("BOB_TRACE_JOY")) fprintf(stderr,"[joy] EnumDevices -> reporting '%s'\n",nm);
		cb(&ddi, ref);
	}
	if ((devtype==DIDEVTYPE_MOUSE || devtype==0) && !getenv("BOB_NOMOUSE")) {
		DIDEVICEINSTANCEA ddi; memset(&ddi,0,sizeof(ddi)); ddi.dwSize=sizeof(ddi);
		ddi.guidInstance=GUID_SysMouse; ddi.guidProduct=GUID_SysMouse;
		ddi.dwDevType=DIDEVTYPE_MOUSE;
		strncpy(ddi.tszInstanceName,"System Mouse",259); strncpy(ddi.tszProductName,"System Mouse",259);
		if (getenv("BOB_TRACE_MOUSE")) fprintf(stderr,"[mouse] EnumDevices -> reporting System Mouse\n");
		cb(&ddi, ref);
	}
	return 0;
}
static ULONG   DI_addref(IDirectInputA*) { return 1; }
static ULONG   DI_release(IDirectInputA*) { return 0; }
static HRESULT DI_GetDeviceStatus(IDirectInputA*, REFGUID) { return DI_OK; }

static IDirectInputA g_theDI;

static void init_dinput_once(void) {
	static int done=0; if (done) return; done=1;
	g_didevVtbl.QueryInterface=DIDEV_QueryInterface;
	g_didevVtbl.AddRef=DIDEV_addref; g_didevVtbl.Release=DIDEV_release;
	g_didevVtbl.GetDeviceState=DIDEV_GetDeviceState; g_didevVtbl.GetDeviceData=DIDEV_GetDeviceData;
	g_didevVtbl.Acquire=DIDEV_Acquire; g_didevVtbl.Unacquire=DIDEV_ok; g_didevVtbl.Poll=DIDEV_ok;
	g_didevVtbl.SetEventNotification=DIDEV_SetEventNotify;
	g_didevVtbl.SetProperty=DIDEV_SetProperty; g_didevVtbl.GetProperty=DIDEV_GetProperty;
	g_didevVtbl.SetDataFormat=DIDEV_SetDataFormat; g_didevVtbl.SetCooperativeLevel=DIDEV_SetCoop;
	g_didevVtbl.EnumObjects=DIDEV_EnumObjects; g_didevVtbl.GetCapabilities=DIDEV_GetCaps;
	g_didevVtbl.CreateEffect=DIDEV_CreateEffect; g_didevVtbl.GetForceFeedbackState=DIDEV_FFState;
	g_didevVtbl.SendForceFeedbackCommand=DIDEV_FFCommand; g_didevVtbl.EnumEffects=DIDEV_EnumEffects;
	g_diKeyboard.lpVtbl=g_diJoystick.lpVtbl=g_diGeneric.lpVtbl=&g_didevVtbl;

	g_diVtbl.AddRef=DI_addref; g_diVtbl.Release=DI_release;
	g_diVtbl.CreateDevice=DI_CreateDevice; g_diVtbl.EnumDevices=DI_EnumDevices;
	g_diVtbl.GetDeviceStatus=DI_GetDeviceStatus;
	g_theDI.lpVtbl=&g_diVtbl;
}

extern "C" HRESULT DirectInputCreateA(HINSTANCE, DWORD, LPDIRECTINPUT* ppDI, IUnknown*)
{
	init_dinput_once();
	if (ppDI) *ppDI = &g_theDI;
	return 0;
}

#ifndef DDSCAPS_TEXTURE
#define DDSCAPS_TEXTURE 0x00001000
#endif
extern "C" int bob_render_smoketest(void)
{
	ensure_window(800,600);
	if (!g_win) { fprintf(stderr,"[vid] render smoketest: no window\n"); return 0; }
	init_vtbls_once();
	IDirectDraw7* dd=NULL; DirectDrawCreateEx(0,(LPVOID*)&dd,IID_IDirectDraw7,0);

	DDSURFACEDESC2 td; memset(&td,0,sizeof(td)); td.dwSize=sizeof(td);
	td.dwFlags=DDSD_WIDTH|DDSD_HEIGHT|DDSD_CAPS|DDSD_PIXELFORMAT;
	td.dwWidth=64; td.dwHeight=64; td.ddsCaps.dwCaps=DDSCAPS_TEXTURE;
	td.ddpfPixelFormat.dwSize=sizeof(DDPIXELFORMAT); td.ddpfPixelFormat.dwFlags=DDPF_RGB;
	td.ddpfPixelFormat.dwRGBBitCount=16; td.ddpfPixelFormat.dwRBitMask=0xF800;
	td.ddpfPixelFormat.dwGBitMask=0x07E0; td.ddpfPixelFormat.dwBBitMask=0x001F;
	IDirectDrawSurface7* tex=NULL; dd->CreateSurface(&td,&tex,0);
	DDSURFACEDESC2 lk; memset(&lk,0,sizeof(lk)); lk.dwSize=sizeof(lk);
	tex->Lock(0,&lk,0,0);
	unsigned short* px=(unsigned short*)lk.lpSurface;
	for (int y=0;y<64;y++) for (int x=0;x<64;x++)
		px[y*64+x] = ((x^y)&8) ? 0xF800  : 0x07E0 ;
	tex->Unlock(0);

	IDirect3D7* d3d=NULL; dd->QueryInterface(IID_IDirect3D7,(void**)&d3d);
	IDirect3DDevice7* dev=NULL; d3d->CreateDevice(IID_IDirect3DHALDevice,(LPDIRECTDRAWSURFACE7)tex,&dev);

	struct TLV { float x,y,z,rhw; unsigned argb; float u,v; };
	D3DVERTEXBUFFERDESC vd; memset(&vd,0,sizeof(vd)); vd.dwSize=sizeof(vd);
	vd.dwFVF=0x004|0x040|0x100; vd.dwNumVertices=4;
	IDirect3DVertexBuffer7* vb=NULL; d3d->CreateVertexBuffer(&vd,&vb,0);
	TLV* v=NULL; DWORD vsz=0; vb->Lock(0,(LPVOID*)&v,&vsz);
	v[0].x=200;v[0].y=150; v[1].x=600;v[1].y=150; v[2].x=600;v[2].y=450; v[3].x=200;v[3].y=450;
	for(int i=0;i<4;i++){ v[i].z=0; v[i].rhw=1; v[i].argb=0xffffffff; }
	v[0].u=0;v[0].v=0; v[1].u=1;v[1].v=0; v[2].u=1;v[2].v=1; v[3].u=0;v[3].v=1;
	vb->Unlock();

	for (int f=0; f<60; f++) {
		dev->BeginScene();
		dev->Clear(0,NULL,0x1,0x00203040,1,0);
		dev->SetRenderState((D3DRENDERSTATETYPE)27,0);
		dev->SetTexture(0,tex);
		dev->DrawPrimitiveVB((D3DPRIMITIVETYPE)6,vb,0,4,0);
		dev->EndScene();
		bob_shot3d_maybe(); bob_frame_tick(5); SDL_GL_SwapWindow(g_win); pump_events(); SDL_Delay(16);
	}
	unsigned char mid[3]={0,0,0};
	glReadPixels(400,300,1,1,GL_RGB,GL_UNSIGNED_BYTE,mid);
	fprintf(stderr,"[vid] render smoketest: centre(400,300) rgb=(%d,%d,%d) [expect red/green checker, not 32,48,64] glErr=%d\n",
		mid[0],mid[1],mid[2],(int)glGetError());
	return 1;
}

extern "C" int bob_input_smoketest(void)
{
	init_dinput_once();
	LPDIRECTINPUT di=NULL; DirectInputCreateA(0,0,&di,0);
	LPDIRECTINPUTDEVICE kb=NULL; di->CreateDevice(GUID_SysKeyboard,&kb,0);
	void* fakeEvent=(void*)0xABCDul;
	kb->SetEventNotification((HANDLE)fakeEvent);
	kb->Acquire();
	kb_push(0x1E,1); kb_push(0x1E,0); kb_push(0xC8,1);

	DIDEVICEOBJECTDATA ev[16]; DWORD n=16;
	kb->GetDeviceData(sizeof(DIDEVICEOBJECTDATA),ev,&n,0);
	fprintf(stderr,"[input] GetDeviceData drained %u events (expect 3): ",(unsigned)n);
	for (DWORD i=0;i<n;i++) fprintf(stderr,"{ofs=%02x data=%02x} ",(unsigned)ev[i].dwOfs,(unsigned)ev[i].dwData);
	fprintf(stderr,"\n");

	kb_push(0x39,1);
	void* handles[3]={(void*)1,fakeEvent,(void*)3};
	unsigned long r=bob_msg_wait(3,handles,0);
	fprintf(stderr,"[input] bob_msg_wait -> %lu (expect 1 = keyboard handle index)\n", r);
	return 1;
}

#endif

static void* g_bobModalDlg = 0;
static int   g_bobModalOx = 0, g_bobModalOy = 0, g_bobModalW = 0, g_bobModalH = 0;

extern "C" int  bob_ole_click(class CWnd* dialog, int x, int y);
extern "C" int  bob_gdi_get_click(int* x, int* y);

extern "C" void bob_modal_set_at(void* dlg, int ox, int oy, int w, int h) {
	g_bobModalDlg = dlg; g_bobModalOx = ox; g_bobModalOy = oy; g_bobModalW = w; g_bobModalH = h;
	fprintf(stderr, "[modal] %s dlg=%p at (%d,%d) size %dx%d\n",
	        dlg ? "begin" : "end", dlg, ox, oy, w, h);
	fflush(stderr);
}
extern "C" void* bob_modal_active(void) { return g_bobModalDlg; }

extern "C" void bob_scr_tick(void);
extern "C" void bob_modal_pump(void) {
	pump_events();
	bob_scr_tick();
	if (g_bobModalDlg) {
		int cx = 0, cy = 0;
		if (bob_gdi_get_click(&cx, &cy)) {
			int hit = bob_ole_click((class CWnd*)g_bobModalDlg, cx, cy);
			if (getenv("BOB_TRACE_CLICK") || getenv("BOB_TRACE_CLICKPATH"))
				fprintf(stderr, "[modal] click (%d,%d) -> %s\n", cx, cy, hit ? "taken" : "outside");
		}
	}
	SDL_Delay(8);
}

static volatile int g_bobQuit = 0;
static int          g_bobQuitCode = 0;
extern "C" void bob_request_quit(int code) {
	if (g_bobQuit) return;
	g_bobQuit = 1; g_bobQuitCode = code;
	fprintf(stderr, "[quit] exit requested (code %d) -- leaving the Run loop\n", code);
	fflush(stderr);
}
extern "C" int bob_quit_requested(void) { return g_bobQuit; }
extern "C" int bob_quit_code(void)      { return g_bobQuitCode; }
extern "C" int bob_video_page_hidden(int hide)
{
	if (!g_win || (g_mainThread && (unsigned long)SDL_ThreadID() != g_mainThread)) return 0;
	g_pageHidden = hide ? 1 : 0;
	const int now = (SDL_GetWindowFlags(g_win) & SDL_WINDOW_HIDDEN) ? 1 : 0;
	if (now == (hide ? 1 : 0)) return 0;
	if (hide) SDL_HideWindow(g_win);
	else { SDL_ShowWindow(g_win); SDL_RaiseWindow(g_win); }
	fprintf(stderr, "[vid] ONE-WINDOW-1: the game's window %s\n", hide ? "hidden while the plain screen holds its page" : "shown again");
	fflush(stderr);
	return 1;
}

// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "dinput.h"
#include <SDL2/SDL.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <math.h>
#include <time.h>
#include <fcntl.h>
#include <unistd.h>
static FILE* ff_fopen_native(const char* path, int write)
{
	int fd = write ? ::open(path, O_WRONLY | O_CREAT | O_TRUNC, 0644) : ::open(path, O_RDONLY);
	if (fd < 0) return NULL;
	FILE* f = fdopen(fd, write ? "w" : "r");
	if (!f) ::close(fd);
	return f;
}

static int g_ffStrength = 2;
extern "C" void bob_set_ff_strength(int v) { g_ffStrength = v < 0 ? 0 : v > 3 ? 3 : v; }
extern "C" int bob_get_ff_strength(void) { return g_ffStrength; }
extern "C" int bob_ffb_game_level(void) { static const int L[4] = {0, 2, 4, 5}; return L[g_ffStrength]; }
static double ff_cap(void) { static const double C[4] = {0.0, 0.45, 0.70, 0.90}; return C[g_ffStrength]; }

static int ff_off_env(void) { static int v = -1; if (v < 0) { const char* e = getenv("BOB_FF"); v = (e && *e && atoi(e) == 0) ? 1 : 0; } return v; }
static int ff_trace(void) { static int v = -1; if (v < 0) v = getenv("BOB_TRACE_FF") ? 1 : 0; return v; }
static const char* ff_mock_path(void) { const char* e = getenv("BOB_FF_MOCK"); return (e && *e) ? e : NULL; }
static double now_s(void) { struct timespec t; clock_gettime(CLOCK_MONOTONIC, &t); return double(t.tv_sec) + double(t.tv_nsec) * 1e-9; }

static SDL_Haptic* g_hap = NULL;
static unsigned g_hapCaps = 0;
static int g_effSpring = -1, g_effDamper = -1, g_effConst = -1, g_effSine = -1;
static FILE* g_mock = NULL;
static double g_nextOpenAt = 0, g_backoff = 1.0;
static int g_haveDevice = -1;

extern "C" void* bob_ffb_sdl_joystick(void);
extern "C" void* bob_ctl_sdl_joystick(void);
extern "C" const char* bob_ctl_stick_name(void);

static void dev_close(const char* why)
{
	if (g_hap) {
		SDL_HapticStopAll(g_hap);
		SDL_HapticClose(g_hap);
		g_hap = NULL;
		fprintf(stderr, "[ff] the stick's forces stopped and the device let go (%s)\n", why);
	}
	g_effSpring = g_effDamper = g_effConst = g_effSine = -1;
}

static bool dev_open(void)
{
	if (g_mock || g_hap) return true;
	if (ff_off_env() || g_ffStrength == 0) return false;
	if (const char* m = ff_mock_path()) {
		g_mock = ff_fopen_native(m, 1);
		if (g_mock) { setvbuf(g_mock, NULL, _IOLBF, 0); fprintf(g_mock, "mock device: spring damper constant sine gain\n"); }
		return g_mock != NULL;
	}
	if (now_s() < g_nextOpenAt) return false;
	if (getenv("BOB_NOJOY")) return false;
	if (!SDL_WasInit(SDL_INIT_HAPTIC) && SDL_InitSubSystem(SDL_INIT_HAPTIC) != 0) { g_nextOpenAt = now_s() + 1e9; return false; }
	SDL_Joystick* j = (SDL_Joystick*)bob_ffb_sdl_joystick();
	if (!j) j = (SDL_Joystick*)bob_ctl_sdl_joystick();
	if (j && SDL_JoystickIsHaptic(j) == 1) g_hap = SDL_HapticOpenFromJoystick(j);
	if (!g_hap) {
		const char* want = bob_ctl_stick_name();
		int n = SDL_NumHaptics(), pick = -1;
		for (int i = 0; i < n; i++) { const char* nm = SDL_HapticName(i); if (want && nm && !strcmp(nm, want)) { pick = i; break; } }
		if (pick < 0 && n == 1) pick = 0;
		if (pick >= 0) g_hap = SDL_HapticOpen(pick);
	}
	if (!g_hap) { g_nextOpenAt = now_s() + g_backoff; g_backoff = g_backoff < 30 ? g_backoff * 2 : 30; return false; }
	g_hapCaps = SDL_HapticQuery(g_hap);
	if (!(g_hapCaps & (SDL_HAPTIC_SPRING | SDL_HAPTIC_CONSTANT | SDL_HAPTIC_SINE))) { dev_close("no usable effect"); g_nextOpenAt = now_s() + 1e9; return false; }
	if (g_hapCaps & SDL_HAPTIC_GAIN) SDL_HapticSetGain(g_hap, 100);
	if (g_hapCaps & SDL_HAPTIC_AUTOCENTER) SDL_HapticSetAutocenter(g_hap, 0);
	g_backoff = 1.0;
	fprintf(stderr, "[ff] stick forces on '%s' (spring %d damper %d constant %d sine %d), strength %d\n", SDL_HapticName(SDL_HapticIndex(g_hap)),
	        !!(g_hapCaps & SDL_HAPTIC_SPRING), !!(g_hapCaps & SDL_HAPTIC_DAMPER), !!(g_hapCaps & SDL_HAPTIC_CONSTANT), !!(g_hapCaps & SDL_HAPTIC_SINE), g_ffStrength);
	return true;
}

extern "C" int bob_ffb_available(void)
{
	if (ff_off_env() || g_ffStrength == 0) return 0;
	if (g_haveDevice < 0) g_haveDevice = dev_open() ? 1 : 0;
	return g_haveDevice;
}

enum { K_SPRING, K_DAMPER, K_FRICTION, K_CONSTANT, K_PERIODIC, K_OTHER };
struct FfbEffect {
	IDirectInputEffect base;
	int ref, kind, axis;
	bool playing;
	LONG offset, coef, magnitude;
	DWORD period;
	FfbEffect* next;
};
static FfbEffect* g_effects = NULL;
static IDirectInputEffectVtbl g_effVtbl;
static bool g_dirty = true;

static int axis_of(LPCDIEFFECT e)
{
	if (!e || !e->cAxes || !e->rgdwAxes) return -1;
	DWORD a = e->rgdwAxes[0];
	if (e->dwFlags & DIEFF_OBJECTOFFSETS) return (int)(a / 4) == 0 ? 0 : 1;
	return DIDFT_GETINSTANCE(a) == 0 ? 0 : 1;
}

static void take_params(FfbEffect* f, LPCDIEFFECT e, DWORD flags)
{
	if (!e) return;
	if ((flags & DIEP_AXES) || f->axis < 0) { int a = axis_of(e); if (a >= 0) f->axis = a; }
	if (!(flags & DIEP_TYPESPECIFICPARAMS) || !e->lpvTypeSpecificParams) return;
	switch (f->kind) {
	case K_SPRING: case K_DAMPER: case K_FRICTION:
		if (e->cbTypeSpecificParams >= sizeof(DICONDITION)) { const DICONDITION* c = (const DICONDITION*)e->lpvTypeSpecificParams; f->offset = c->lOffset; f->coef = c->lPositiveCoefficient; }
		break;
	case K_CONSTANT:
		if (e->cbTypeSpecificParams >= sizeof(DICONSTANTFORCE)) f->magnitude = ((const DICONSTANTFORCE*)e->lpvTypeSpecificParams)->lMagnitude;
		break;
	case K_PERIODIC:
		if (e->cbTypeSpecificParams >= sizeof(DIPERIODIC)) { const DIPERIODIC* p = (const DIPERIODIC*)e->lpvTypeSpecificParams; f->magnitude = (LONG)p->dwMagnitude; f->period = p->dwPeriod; }
		break;
	}
	g_dirty = true;
}

static HRESULT STDMETHODCALLTYPE E_QI(IDirectInputEffect* t, REFIID, void** p) { if (p) *p = t; ((FfbEffect*)t)->ref++; return DI_OK; }
static ULONG STDMETHODCALLTYPE E_AddRef(IDirectInputEffect* t) { return (ULONG)++((FfbEffect*)t)->ref; }
static ULONG STDMETHODCALLTYPE E_Release(IDirectInputEffect* t)
{
	FfbEffect* f = (FfbEffect*)t;
	if (--f->ref > 0) return (ULONG)f->ref;
	for (FfbEffect** pp = &g_effects; *pp; pp = &(*pp)->next) if (*pp == f) { *pp = f->next; break; }
	delete f;
	g_dirty = true;
	return 0;
}
static HRESULT STDMETHODCALLTYPE E_Init(IDirectInputEffect*, void*, DWORD, REFGUID) { return DI_OK; }
static HRESULT STDMETHODCALLTYPE E_Guid(IDirectInputEffect*, GUID* g) { if (g) memset(g, 0, sizeof *g); return DI_OK; }
static HRESULT STDMETHODCALLTYPE E_GetP(IDirectInputEffect*, LPDIEFFECT, DWORD) { return DI_OK; }
static HRESULT STDMETHODCALLTYPE E_SetP(IDirectInputEffect* t, LPCDIEFFECT e, DWORD fl)
{
	take_params((FfbEffect*)t, e, fl);
	if (fl & DIEP_START) ((FfbEffect*)t)->playing = true;
	return DI_OK;
}
static HRESULT STDMETHODCALLTYPE E_Start(IDirectInputEffect* t, DWORD, DWORD) { ((FfbEffect*)t)->playing = true; g_dirty = true; return DI_OK; }
static HRESULT STDMETHODCALLTYPE E_Stop(IDirectInputEffect* t) { ((FfbEffect*)t)->playing = false; g_dirty = true; return DI_OK; }
static HRESULT STDMETHODCALLTYPE E_Status(IDirectInputEffect* t, LPDWORD s) { if (s) *s = ((FfbEffect*)t)->playing ? 1 : 0; return DI_OK; }
static HRESULT STDMETHODCALLTYPE E_ok(IDirectInputEffect*) { return DI_OK; }
static HRESULT STDMETHODCALLTYPE E_Esc(IDirectInputEffect*, void*) { return DIERR_UNSUPPORTED; }

extern "C" HRESULT bob_ffb_create_effect(REFGUID g, LPCDIEFFECT e, LPDIRECTINPUTEFFECT* out)
{
	if (!out) return DIERR_INVALIDPARAM;
	*out = NULL;
	if (!bob_ffb_available()) return DIERR_UNSUPPORTED;
	static bool init = false;
	if (!init) {
		init = true;
		g_effVtbl.QueryInterface = E_QI; g_effVtbl.AddRef = E_AddRef; g_effVtbl.Release = E_Release; g_effVtbl.Initialize = E_Init;
		g_effVtbl.GetEffectGuid = E_Guid; g_effVtbl.GetParameters = E_GetP; g_effVtbl.SetParameters = E_SetP; g_effVtbl.Start = E_Start;
		g_effVtbl.Stop = E_Stop; g_effVtbl.GetEffectStatus = E_Status; g_effVtbl.Download = E_ok; g_effVtbl.Unload = E_ok; g_effVtbl.Escape = E_Esc;
	}
	FfbEffect* f = new FfbEffect();
	f->base.lpVtbl = &g_effVtbl;
	f->ref = 1; f->axis = -1; f->playing = false; f->offset = f->coef = f->magnitude = 0; f->period = 100000;
	auto is = [&](const GUID& x) { return &g == &x; };
	f->kind = is(GUID_Spring) ? K_SPRING : is(GUID_Damper) ? K_DAMPER : is(GUID_Friction) ? K_FRICTION : is(GUID_ConstantForce) ? K_CONSTANT
	        : (is(GUID_Sine) || is(GUID_Square) || is(GUID_Triangle) || is(GUID_SawtoothUp) || is(GUID_SawtoothDown)) ? K_PERIODIC : K_OTHER;
	if (f->kind == K_OTHER && e && e->lpvTypeSpecificParams) {
		if (e->cbTypeSpecificParams == sizeof(DIPERIODIC)) f->kind = K_PERIODIC;
		else if (e->cbTypeSpecificParams == sizeof(DICONDITION)) f->kind = K_SPRING;
		else if (e->cbTypeSpecificParams == sizeof(DICONSTANTFORCE)) f->kind = K_CONSTANT;
	}
	take_params(f, e, DIEP_ALLPARAMS);
	f->next = g_effects; g_effects = f;
	*out = &f->base;
	if (ff_trace()) fprintf(stderr, "[ff] the game made effect %d on axis %d\n", f->kind, f->axis);
	return DI_OK;
}

extern "C" void bob_ffb_stop_all_effects(void) { for (FfbEffect* f = g_effects; f; f = f->next) f->playing = false; g_dirty = true; }

struct FlightState { double ias, trimX, trimY, rpmFrac; int type, onGround, engineOn, damage; };
static FlightState g_fs = {0, 0, 0, 0, -1, 0, 0, 0};
static double g_lastTick = -1e9, g_startAt = -1e9, g_joltUntil = -1e9, g_joltX = 0, g_joltY = 0;
static int g_lastDamage = -1;
bool g_ffOnFlag = false;
#define g_on g_ffOnFlag

extern "C" void bob_ffb_flight(double ias, double trimX, double trimY, int type, int onGround, int engineOn, double rpmFrac, int damage)
{
	g_fs.ias = ias; g_fs.trimX = trimX; g_fs.trimY = trimY; g_fs.type = type; g_fs.onGround = onGround; g_fs.engineOn = engineOn;
	g_fs.rpmFrac = rpmFrac; g_fs.damage = damage;
	const double t = now_s();
	if (g_lastDamage >= 0 && damage > g_lastDamage) {
		const double a = (double)((damage * 2654435761u) & 0xFFFF) / 65536.0 * 2 * M_PI;
		g_joltX = cos(a); g_joltY = sin(a); g_joltUntil = t + 0.15;
	}
	g_lastDamage = damage;
	g_lastTick = t;
}

static void type_profile(int type, double ias, double* kx, double* ky)
{
	const double mph = ias * 2.23694;
	auto over = [&](double from, double span) { double f = (mph - from) / span; return f < 0 ? 0 : f > 1 ? 1 : f; };
	switch (type) {
	case 0: *ky = 0.6; *kx = 1.0 + 0.8 * over(250, 150); break;
	case 1: *ky = 0.8; *kx = 1.0 + 0.4 * over(250, 150); break;
	case 2: *ky = 1.0 + 1.2 * over(250, 150); *kx = 1.0 + 0.6 * over(250, 150); break;
	case 3: case 4: *ky = 1.2; *kx = 1.2; break;
	default: *ky = 1.0; *kx = 1.0; break;
	}
}

struct Out { double springX, springY, centreX, centreY, damper, constX, constY, sineMag, sinePeriodMs; };

static Out mix(double t)
{
	Out o = {0, 0, 0, 0, 0, 0, 0, 0, 100};
	double sx = 0, sy = 0, ox = 0, oy = 0, dmp = 0, cx = 0, cy = 0, pm = 0, pp = 100000;
	for (FfbEffect* f = g_effects; f; f = f->next) {
		if (!f->playing) continue;
		const int a = f->axis < 0 ? 0 : f->axis;
		switch (f->kind) {
		case K_SPRING:   if (a == 0) { sx = f->coef; ox = f->offset; } else { sy = f->coef; oy = f->offset; } break;
		case K_DAMPER: case K_FRICTION: dmp = fmax(dmp, (double)f->coef); break;
		case K_CONSTANT: if (a == 0) cx = f->magnitude; else cy = f->magnitude; break;
		case K_PERIODIC: if (fabs((double)f->magnitude) > pm) { pm = fabs((double)f->magnitude); pp = f->period ? f->period : 100000; } break;
		}
	}
	double kx = 1, ky = 1;
	type_profile(g_fs.type, g_fs.ias, &kx, &ky);
	const double cap = ff_cap();
	auto lim = [&](double v) { return v > cap ? cap : v < -cap ? -cap : v; };
	const double r = fmin(1.0, fmax(0.0, (t - g_startAt) / 0.5));
	o.springX = lim(sx / 10000.0 * kx) * r;
	o.springY = lim(sy / 10000.0 * ky) * r;
	static double trimSign = -2;
	if (trimSign == -2) { const char* e = getenv("BOB_FF_TRIM_SIGN"); trimSign = (e && *e) ? atof(e) : 1.0; }
	o.centreX = fmax(-0.5, fmin(0.5, ox / 10000.0 + 0.5 * g_fs.trimX * trimSign));
	o.centreY = fmax(-0.5, fmin(0.5, oy / 10000.0 + 0.5 * g_fs.trimY * trimSign));
	o.damper = lim(dmp / 10000.0) * r;
	o.constX = cx / 10000.0; o.constY = cy / 10000.0;
	if (t < g_joltUntil) { o.constX += 0.6 * g_joltX; o.constY += 0.6 * g_joltY; }
	o.constX = lim(o.constX) * r; o.constY = lim(o.constY) * r;
	double sm = pm / 10000.0, sp = pp / 1000.0;
	if (g_fs.engineOn && g_fs.rpmFrac < 0.45) {
		const double em = 0.10 + 0.10 * (0.45 - g_fs.rpmFrac) / 0.45;
		if (em > sm) { sm = em; sp = 1000.0 / (12.0 + 30.0 * g_fs.rpmFrac); }
	}
	o.sineMag = lim(sm) * r;
	o.sinePeriodMs = sp < 5 ? 5 : sp > 1000 ? 1000 : sp;
	return o;
}

static bool hap_err(const char* what)
{
	fprintf(stderr, "[ff] %s failed: %s; every force stopped, the device is opened again later\n", what, SDL_GetError());
	dev_close("error");
	g_nextOpenAt = now_s() + g_backoff; g_backoff = g_backoff < 30 ? g_backoff * 2 : 30;
	extern bool g_ffOnFlag; g_ffOnFlag = false;
	return false;
}

static bool hap_play(const Out& o)
{
	if (!g_hap) return false;
	auto s16 = [](double v) { v = v > 1 ? 1 : v < -1 ? -1 : v; return (Sint16)lround(v * 32767.0); };
	auto u16 = [](double v) { v = v > 1 ? 1 : v < 0 ? 0 : v; return (Uint16)lround(v * 65535.0); };
	auto upd = [&](int& id, SDL_HapticEffect& e, const char* nm) {
		if (id < 0) { id = SDL_HapticNewEffect(g_hap, &e); if (id < 0) return hap_err(nm); if (SDL_HapticRunEffect(g_hap, id, 1) != 0) return hap_err(nm); return true; }
		if (SDL_HapticUpdateEffect(g_hap, id, &e) != 0) return hap_err(nm);
		return true;
	};
	if (g_hapCaps & SDL_HAPTIC_SPRING) {
		SDL_HapticEffect e; SDL_zero(e); e.type = SDL_HAPTIC_SPRING; e.condition.length = SDL_HAPTIC_INFINITY;
		e.condition.direction.type = SDL_HAPTIC_CARTESIAN; e.condition.direction.dir[0] = 1;
		e.condition.right_coeff[0] = e.condition.left_coeff[0] = s16(o.springX); e.condition.right_coeff[1] = e.condition.left_coeff[1] = s16(o.springY);
		e.condition.right_sat[0] = e.condition.left_sat[0] = e.condition.right_sat[1] = e.condition.left_sat[1] = u16(ff_cap());
		e.condition.center[0] = s16(o.centreX); e.condition.center[1] = s16(o.centreY);
		if (!upd(g_effSpring, e, "spring")) return false;
	}
	if (g_hapCaps & SDL_HAPTIC_DAMPER) {
		SDL_HapticEffect e; SDL_zero(e); e.type = SDL_HAPTIC_DAMPER; e.condition.length = SDL_HAPTIC_INFINITY;
		e.condition.direction.type = SDL_HAPTIC_CARTESIAN; e.condition.direction.dir[0] = 1;
		for (int a = 0; a < 2; a++) { e.condition.right_coeff[a] = e.condition.left_coeff[a] = s16(o.damper); e.condition.right_sat[a] = e.condition.left_sat[a] = u16(ff_cap()); }
		if (!upd(g_effDamper, e, "damper")) return false;
	}
	if (g_hapCaps & SDL_HAPTIC_CONSTANT) {
		SDL_HapticEffect e; SDL_zero(e); e.type = SDL_HAPTIC_CONSTANT; e.constant.length = SDL_HAPTIC_INFINITY;
		const double m = hypot(o.constX, o.constY);
		e.constant.direction.type = SDL_HAPTIC_CARTESIAN;
		e.constant.direction.dir[0] = m > 1e-6 ? (Sint32)lround(o.constX / m * 10000) : 1; e.constant.direction.dir[1] = m > 1e-6 ? (Sint32)lround(o.constY / m * 10000) : 0;
		e.constant.level = s16(m);
		if (!upd(g_effConst, e, "constant force")) return false;
	}
	if (g_hapCaps & SDL_HAPTIC_SINE) {
		SDL_HapticEffect e; SDL_zero(e); e.type = SDL_HAPTIC_SINE; e.periodic.length = SDL_HAPTIC_INFINITY;
		e.periodic.direction.type = SDL_HAPTIC_CARTESIAN; e.periodic.direction.dir[0] = 1;
		e.periodic.period = (Uint16)o.sinePeriodMs; e.periodic.magnitude = s16(o.sineMag);
		if (!upd(g_effSine, e, "vibration")) return false;
	}
	return true;
}

static void stop_all(const char* why)
{
	if (g_hap) { SDL_HapticStopAll(g_hap); for (int* id : {&g_effSpring, &g_effDamper, &g_effConst, &g_effSine}) { if (*id >= 0) SDL_HapticDestroyEffect(g_hap, *id); *id = -1; } }
	if (g_mock) fprintf(g_mock, "%.2f stop: %s\n", now_s(), why);
	if (ff_trace() || g_hap) fprintf(stderr, "[ff] every force stopped (%s)\n", why);
}

static void at_exit(void) { if (g_on) stop_all("the game ends"); g_on = false; dev_close("the game ends"); if (g_mock) { fclose(g_mock); g_mock = NULL; } }

extern "C" void bob_ffb_frame(void)
{
	if (g_haveDevice != 1) return;
	static bool reg = false; if (!reg) { reg = true; atexit(at_exit); }
	const double t = now_s();
	const bool fresh = t - g_lastTick < 0.3;
	if (!fresh) {
		if (g_on) { stop_all("no flight update for 0.3 s: paused, a menu or the flight ended"); g_on = false; }
		return;
	}
	if (!g_on) {
		if (!g_mock && !g_hap && !dev_open()) return;
		g_on = true; g_startAt = t;
		if (g_mock) fprintf(g_mock, "%.2f start (ramp-in 0.5 s)\n", t);
	}
	static double lastSend = 0, lastLog = 0;
	if (t - lastSend < 1.0 / 60.0 && !g_dirty) return;
	lastSend = t; g_dirty = false;
	const Out o = mix(t);
	if (g_mock) {
		if (t - lastLog >= 0.1) {
			lastLog = t;
			fprintf(g_mock, "%.2f ias %.0f type %d ground %d engine %d rpm %.2f | spring x %.3f y %.3f centre x %.3f y %.3f damper %.3f const x %.3f y %.3f sine %.3f period %.0f ms\n",
			        t, g_fs.ias, g_fs.type, g_fs.onGround, g_fs.engineOn, g_fs.rpmFrac, o.springX, o.springY, o.centreX, o.centreY, o.damper, o.constX, o.constY, o.sineMag, o.sinePeriodMs);
		}
		return;
	}
	hap_play(o);
}

extern "C" int bob_ffb_selftest(const char* mode)
{
	const bool play = mode && !strcmp(mode, "play");
	if (const char* pf = getenv("BOB_PREFS")) {
		if (FILE* f = ff_fopen_native(pf, 0)) { char l[256]; while (fgets(l, sizeof l, f)) if (!strncmp(l, "ff.strength=", 12)) bob_set_ff_strength(atoi(l + 12)); fclose(f); }
	}
	if (const char* s = getenv("BOB_FF_STRENGTH")) bob_set_ff_strength(atoi(s));
	printf("Stick forces test (the flight's own path: SDL haptic), strength %d of 3 (cap %.0f %% of full force)\n", g_ffStrength, ff_cap() * 100);
	if (!ff_mock_path()) {
		SDL_InitSubSystem(SDL_INIT_JOYSTICK | SDL_INIT_HAPTIC);
		const int nj = SDL_NumJoysticks(), nh = SDL_NumHaptics();
		printf("Controllers: %d, with force feedback: %d\n", nj, nh);
		for (int i = 0; i < nh; i++) {
			SDL_Haptic* h = SDL_HapticOpen(i);
			const unsigned c = h ? SDL_HapticQuery(h) : 0;
			printf("  %d \"%s\": spring %s, damper %s, constant force %s, sine %s, gain %s, autocentre %s\n", i, SDL_HapticName(i),
			       c & SDL_HAPTIC_SPRING ? "yes" : "no", c & SDL_HAPTIC_DAMPER ? "yes" : "no", c & SDL_HAPTIC_CONSTANT ? "yes" : "no",
			       c & SDL_HAPTIC_SINE ? "yes" : "no", c & SDL_HAPTIC_GAIN ? "yes" : "no", c & SDL_HAPTIC_AUTOCENTER ? "yes" : "no");
			if (h) SDL_HapticClose(h);
		}
		if (nj > 0) g_hap = NULL;
		for (int i = 0; i < nj && !g_hap; i++) { SDL_Joystick* j = SDL_JoystickOpen(i); if (j && SDL_JoystickIsHaptic(j) == 1) g_hap = SDL_HapticOpenFromJoystick(j); }
		if (!g_hap && nh == 1) g_hap = SDL_HapticOpen(0);
		if (g_hap) { g_hapCaps = SDL_HapticQuery(g_hap); if (g_hapCaps & SDL_HAPTIC_AUTOCENTER) SDL_HapticSetAutocenter(g_hap, 0); }
	} else dev_open();
	if (!g_hap && !g_mock) { printf("Result: no stick with force feedback is plugged in (or the system does not let this program use it).\n"); return 1; }
	printf("Result: the flight drives \"%s\".\n", g_mock ? "the test's stand-in" : SDL_HapticName(SDL_HapticIndex(g_hap)));
	if (!play) { printf("To feel the forces: run the test with play (hold the stick lightly; at most %.0f %% of full force).\n", ff_cap() * 100); dev_close("test done"); return 0; }
	struct Step { const char* say; Out o; };
	const double c = ff_cap();
	const Step steps[] = {
		{"centring spring, light (about 150 mph)",               {0.25 * c, 0.20 * c, 0, 0, 0.10 * c, 0, 0, 0, 100}},
		{"centring spring, heavy (about 350 mph; ailerons stiff)", {0.95 * c, 0.80 * c, 0, 0, 0.30 * c, 0, 0, 0, 100}},
		{"elevator trim nose up: the centre moves back",          {0.50 * c, 0.50 * c, 0, 0.30, 0.10 * c, 0, 0, 0, 100}},
		{"stall buffet (10 a second)",                            {0.30 * c, 0.30 * c, 0, 0, 0, 0, 0, 0.60 * c, 100}},
		{"gun rattle",                                            {0.30 * c, 0.30 * c, 0, 0, 0, 0, 0, 0.50 * c, 40}},
		{"a hit: a short jolt to the left",                       {0.30 * c, 0.30 * c, 0, 0, 0, -0.60 * c, 0, 0, 100}},
		{"engine at idle",                                        {0.10 * c, 0.10 * c, 0, 0, 0, 0, 0, 0.18 * c, 60}},
	};
	for (const Step& s : steps) {
		printf("  now: %s\n", s.say); fflush(stdout);
		const double t0 = now_s();
		while (now_s() - t0 < (strstr(s.say, "jolt") ? 0.2 : 2.0)) {
			if (g_mock) fprintf(g_mock, "%.2f test %s | spring x %.3f y %.3f centre y %.3f damper %.3f const x %.3f sine %.3f period %.0f ms\n", now_s(), s.say, s.o.springX, s.o.springY, s.o.centreY, s.o.damper, s.o.constX, s.o.sineMag, s.o.sinePeriodMs);
			else if (!hap_play(s.o)) { printf("Result: the stick refused an effect: %s\n", SDL_GetError()); return 1; }
			SDL_Delay(50);
		}
		if (strstr(s.say, "jolt")) { Out z = s.o; z.constX = 0; if (!g_mock) hap_play(z); SDL_Delay(1800); }
	}
	stop_all("the test is over");
	dev_close("test done");
	printf("All forces off. Result: done.\n");
	return 0;
}

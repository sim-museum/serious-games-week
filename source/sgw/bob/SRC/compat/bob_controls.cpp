// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include <SDL.h>
#include <linux/input.h>
#include <fcntl.h>
#include <unistd.h>
#include <dirent.h>
#include <errno.h>
#include <pthread.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <math.h>
#include <limits.h>
#include <sys/ioctl.h>
#include <sys/stat.h>
#include <algorithm>
#include <string>
#include <vector>

extern "C" void bob_kb_push(unsigned dik, int down);
extern "C" int bob_in_the_3d(void);

namespace {

enum Kind { K_AXIS, K_PEDAL, K_BUTTON };
struct CmdDef { const char* id; Kind kind; int slot; unsigned char keys[3]; };
const CmdDef kCmds[] = {
	{"roll", K_AXIS, 0, {0}}, {"pitch", K_AXIS, 1, {0}}, {"rudder", K_AXIS, 2, {0}},
	{"throttle", K_PEDAL, 3, {0}}, {"throttle2", K_PEDAL, 4, {0}}, {"prop", K_PEDAL, 5, {0}},
	{"fire", K_BUTTON, -1, {0x39}}, {"bombs", K_BUTTON, -1, {0x30}},
	{"view_cockpit", K_BUTTON, -1, {0x41}}, {"view_outside", K_BUTTON, -1, {0x40}}, {"view_chase", K_BUTTON, -1, {0x43}},
	{"padlock", K_BUTTON, -1, {0x1C}}, {"padlock_grid", K_BUTTON, -1, {0x1F}},
	{"padlock_view", K_BUTTON, -1, {0x1D, 0x40}},
	{"turn_left", K_BUTTON, -1, {0x4B}}, {"turn_right", K_BUTTON, -1, {0x4D}}, {"turn_up", K_BUTTON, -1, {0x48}}, {"turn_down", K_BUTTON, -1, {0x50}},
	{"look_back", K_BUTTON, -1, {0x1D, 0x03}}, {"look_left", K_BUTTON, -1, {0x1D, 0x05}}, {"look_right", K_BUTTON, -1, {0x1D, 0x07}},
	{"look_up", K_BUTTON, -1, {0x1D, 0x06}}, {"look_forward", K_BUTTON, -1, {0x1D, 0x09}},
	{"gear", K_BUTTON, -1, {0x22}}, {"flaps_up", K_BUTTON, -1, {0x21}}, {"flaps_down", K_BUTTON, -1, {0x2F}},
	{"brakes", K_BUTTON, -1, {0x33, 0x34}},
	{"start_engine", K_BUTTON, -1, {0x1D, 0x1F}}, {"engine_mgmt", K_BUTTON, -1, {0x38, 0x32}}, {"help", K_BUTTON, -1, {0x1D, 0x23}},
	{"radio", K_BUTTON, -1, {0x13}}, {"map", K_BUTTON, -1, {0x32}}, {"pause", K_BUTTON, -1, {0x19}},
};
const int kNCmds = (int)(sizeof kCmds / sizeof kCmds[0]);
const int kSlots = 6;
const int kSlotAU[kSlots] = {0 , 1 , 2 , 3 , 20 , 21 };

struct Cal { double mn = -1, centre = 0, mx = 1; bool invert = false; double dead = 0.03; };
struct Axis { int code, mn, mx, value; };
struct Dev {
	std::string id, name;
	int fd = -1; bool fifo = false, real = false;
	std::vector<Axis> axes;
	unsigned char down[KEY_CNT / 8 + 1] = {0};
	int live = -1;
#if defined(_WIN32) || defined(__APPLE__)
	SDL_Joystick* sdl = NULL; SDL_GameController* sdlgc = NULL;
#endif
};
struct Bind { int cmd = -1; int dev = -1; bool button = false; int code = 0; int half = 0;  };
struct FileDev { std::string id, name; std::vector<std::pair<int, Cal>> cal; };

pthread_mutex_t g_mu = PTHREAD_MUTEX_INITIALIZER;
int g_state = -1;
std::vector<FileDev> g_fdev;
std::vector<Bind> g_bind;
std::vector<Dev> g_live;
double g_val[64];
int g_held[64];
int g_dikCount[256];
bool g_trace = false;

double scale(int v, int mn, int mx) { if (mx <= mn) return 0; double x = (double)(v - mn) / (double)(mx - mn) * 2.0 - 1.0; return x < -1 ? -1 : x > 1 ? 1 : x; }

double cal_apply(const Cal& c, double raw) {
	double v;
	if (raw >= c.centre) { double d = c.mx - c.centre; v = fabs(d) < 1e-6 ? 0 : (raw - c.centre) / d; }
	else { double d = c.centre - c.mn; v = fabs(d) < 1e-6 ? 0 : (raw - c.centre) / d; }
	if (v < -1) v = -1; if (v > 1) v = 1;
	return c.invert ? -v : v;
}

const Cal& cal_of(int fdev, int code) {
	static const Cal def;
	for (auto& p : g_fdev[fdev].cal) if (p.first == code) return p.second;
	return def;
}

bool key_down(const Dev& d, int code) { return code >= 0 && code < KEY_CNT && (d.down[code / 8] >> (code % 8) & 1); }
void set_key(Dev& d, int code, bool on) { if (code < 0 || code >= KEY_CNT) return; if (on) d.down[code / 8] |= 1 << (code % 8); else d.down[code / 8] &= ~(1 << (code % 8)); }
Axis* axis_of(Dev& d, int code) { for (auto& a : d.axes) if (a.code == code) return &a; return NULL; }

double value_of(const Bind& b, Kind kind) {
	int li = -1;
	for (size_t i = 0; i < g_live.size(); i++) if (g_live[i].live == b.dev) { li = (int)i; break; }
	if (li < 0) return 0;
	Dev& d = g_live[li];
	if (b.button) return key_down(d, b.code) ? 1 : 0;
	const Cal& c = cal_of(b.dev, b.code);
	Axis* a = axis_of(d, b.code);
	double v = cal_apply(c, a ? scale(a->value, a->mn, a->mx) : c.centre);
	auto dz = [&](double x) { return fabs(x) <= c.dead ? 0.0 : (x > 0 ? 1 : -1) * (fabs(x) - c.dead) / (1.0 - c.dead > 1e-6 ? 1.0 - c.dead : 1e-6); };
	if (b.half == 0) {
		if (kind == K_AXIS) return dz(v);
		double u = (v + 1) / 2;
		u = u <= c.dead ? 0 : (u - c.dead) / (1.0 - c.dead > 1e-6 ? 1.0 - c.dead : 1e-6);
		if (kind == K_BUTTON) return u > 0.5 ? 1 : 0;
		return u < 0 ? 0 : u > 1 ? 1 : u;
	}
	double u = dz(b.half == 1 ? (v > 0 ? v : 0) : (v < 0 ? -v : 0));
	if (kind == K_BUTTON) return u > 0.5 ? 1 : 0;
	return u;
}

int cmd_index(const char* id) { for (int i = 0; i < kNCmds; i++) if (!strcmp(kCmds[i].id, id)) return i; return -1; }

void parse(const char* path) {
	FILE* f = fopen(path, "r");
	if (!f) { fprintf(stderr, "[controls] BOB_CONTROLS=%s: cannot be read: the automatic controls\n", path); return; }
	char line[1024];
	std::vector<std::pair<int, int>> num;
	auto dev_of = [&](int n) { for (auto& p : num) if (p.first == n) return p.second; return -1; };
	while (fgets(line, sizeof line, f)) {
		if (char* h = strchr(line, '#')) *h = 0;
		char* w[16]; int nw = 0;
		char* save = NULL;
		for (char* t = strtok_r(line, " \t\r\n", &save); t && nw < 16; t = strtok_r(NULL, " \t\r\n", &save)) w[nw++] = t;
		if (nw < 1) continue;
		if (!strcmp(w[0], "device") && nw >= 3) {
			FileDev d; d.id = w[2];
			for (int k = 3; k < nw; k++) { if (k > 3) d.name += ' '; d.name += w[k]; }
			num.push_back({atoi(w[1]), (int)g_fdev.size()});
			g_fdev.push_back(d);
		} else if (!strcmp(w[0], "axis") && nw >= 3) {
			int di = dev_of(atoi(w[1])); if (di < 0) continue;
			Cal c; int code = (int)strtol(w[2], NULL, 0);
			for (int k = 3; k + 1 < nw; k += 2) {
				double v = atof(w[k + 1]);
				if (!strcmp(w[k], "min")) c.mn = v; else if (!strcmp(w[k], "centre") || !strcmp(w[k], "center")) c.centre = v;
				else if (!strcmp(w[k], "max")) c.mx = v; else if (!strcmp(w[k], "invert")) c.invert = v != 0;
				else if (!strcmp(w[k], "dead")) c.dead = v < 0 ? 0 : v > 0.5 ? 0.5 : v;
			}
			g_fdev[di].cal.push_back({code, c});
		} else if (!strcmp(w[0], "bind") && nw >= 5) {
			Bind b; b.cmd = cmd_index(w[1]); b.dev = dev_of(atoi(w[2]));
			if (b.cmd < 0) { fprintf(stderr, "[controls] unknown command '%s' left out\n", w[1]); continue; }
			if (b.dev < 0) continue;
			b.button = !strcmp(w[3], "button");
			b.code = (int)strtol(w[4], NULL, 0);
			b.half = (nw >= 6 && !strcmp(w[5], "pos")) ? 1 : (nw >= 6 && !strcmp(w[5], "neg")) ? 2 : 0;
			for (auto& x : g_bind) if (x.cmd == b.cmd) x.cmd = -1;
			g_bind.push_back(b);
		}
	}
	fclose(f);
}

void stand_in_caps(Dev& d, const char* kind) {
	auto ax = [&](int code, int mn, int mx, int v) { d.axes.push_back({code, mn, mx, v}); };
	if (!strcmp(kind, "pad")) { ax(0, -32768, 32767, 0); ax(1, -32768, 32767, 0); ax(2, 0, 255, 0); ax(3, -32768, 32767, 0); ax(4, -32768, 32767, 0); ax(5, 0, 255, 0); ax(16, -1, 1, 0); ax(17, -1, 1, 0); }
	else if (!strcmp(kind, "wheel")) { ax(0, 0, 1023, 512); ax(1, 0, 255, 255); ax(2, 0, 255, 255); ax(5, 0, 255, 255); }
	else if (!strcmp(kind, "pedals")) { ax(9, 0, 255, 0); ax(10, 0, 255, 0); }
	else if (!strcmp(kind, "shifter")) { }
	else if (!strcmp(kind, "throttle")) { ax(6, 0, 1023, 1023); ax(7, 0, 1023, 512); }
	else { ax(0, 0, 1023, 512); ax(1, 0, 1023, 512); }
}

bool open_real(Dev& d, const char* node) {
	int fd = open(node, O_RDONLY | O_NONBLOCK);
	if (fd < 0) return false;
	char nm[256] = {0};
	ioctl(fd, EVIOCGNAME(sizeof nm - 1), nm);
	d.name = nm; d.fd = fd; d.real = true;
	unsigned char absb[ABS_CNT / 8 + 1] = {0};
	ioctl(fd, EVIOCGBIT(EV_ABS, sizeof absb), absb);
	for (int c = 0; c < ABS_CNT; c++) if (absb[c / 8] >> (c % 8) & 1) {
		struct input_absinfo ai; memset(&ai, 0, sizeof ai);
		if (ioctl(fd, EVIOCGABS(c), &ai) >= 0) d.axes.push_back({c, ai.minimum, ai.maximum, ai.value});
	}
	ioctl(fd, EVIOCGKEY(sizeof d.down), d.down);
	return true;
}

std::string name_of_node(const char* node) {
	int fd = open(node, O_RDONLY | O_NONBLOCK);
	if (fd < 0) return "";
	char nm[256] = {0};
	ioctl(fd, EVIOCGNAME(sizeof nm - 1), nm);
	close(fd);
	return nm;
}

#if defined(_WIN32) || defined(__APPLE__)
const int kSdlPadKeys[10][2] = {{0, 0x130}, {1, 0x131}, {2, 0x133}, {3, 0x134}, {9, 0x136}, {10, 0x137}, {4, 0x13a}, {6, 0x13b}, {7, 0x13d}, {8, 0x13e}};
const int kSdlPadAxes[6][2] = {{0, 0}, {1, 1}, {2, 3}, {3, 4}, {4, 2}, {5, 5}};
const int kSdlJoyAxis[22] = {0, 1, 2, 3, 4, 5, 6, 7, 0x18, 0x19, 0x1a, 0x1b, 0x1c, 0x20, 0x28, 0x29, 0x2a, 0x2b, 0x2c, 0x2d, 0x2e, 0x2f};
bool sdl_pad_layout(int i) {
	SDL_JoystickType t = SDL_JoystickGetDeviceType(i);
	return SDL_IsGameController(i) && t != SDL_JOYSTICK_TYPE_WHEEL && t != SDL_JOYSTICK_TYPE_FLIGHT_STICK && t != SDL_JOYSTICK_TYPE_THROTTLE && t != SDL_JOYSTICK_TYPE_ARCADE_STICK;
}
bool open_sdl(Dev& d, int i) {
	if (!SDL_WasInit(SDL_INIT_JOYSTICK)) {
		SDL_SetHint(SDL_HINT_JOYSTICK_RAWINPUT, "0"); SDL_SetHint(SDL_HINT_JOYSTICK_WGI, "0");
		SDL_SetHint(SDL_HINT_JOYSTICK_ALLOW_BACKGROUND_EVENTS, "1");
		SDL_InitSubSystem(SDL_INIT_JOYSTICK);
	}
	if (!SDL_WasInit(SDL_INIT_GAMECONTROLLER)) SDL_InitSubSystem(SDL_INIT_GAMECONTROLLER);
	if (i < 0 || i >= SDL_NumJoysticks()) return false;
	if (sdl_pad_layout(i)) {
		d.sdlgc = SDL_GameControllerOpen(i);
		d.sdl = d.sdlgc ? SDL_GameControllerGetJoystick(d.sdlgc) : NULL;
		if (!d.sdl) return false;
		d.name = SDL_GameControllerName(d.sdlgc) ? SDL_GameControllerName(d.sdlgc) : "Gamepad";
		for (int c : {0, 1, 3, 4}) d.axes.push_back({c, -32768, 32767, 0});
		for (int c : {2, 5}) d.axes.push_back({c, 0, 32767, 0});
		for (int c : {0x10, 0x11}) d.axes.push_back({c, -1, 1, 0});
	} else {
		d.sdl = SDL_JoystickOpen(i);
		if (!d.sdl) return false;
		d.name = SDL_JoystickName(d.sdl) ? SDL_JoystickName(d.sdl) : "Joystick";
		int na = SDL_JoystickNumAxes(d.sdl), nh = SDL_JoystickNumHats(d.sdl);
		for (int a = 0; a < na && a < 22; a++) d.axes.push_back({kSdlJoyAxis[a], -32768, 32767, 0});
		for (int h = 0; h < nh && h < 4; h++) { d.axes.push_back({0x10 + 2 * h, -1, 1, 0}); d.axes.push_back({0x11 + 2 * h, -1, 1, 0}); }
	}
	d.real = true;
	return true;
}
void read_sdl(Dev& d) {
	if (!d.sdl || !SDL_JoystickGetAttached(d.sdl)) return;
	memset(d.down, 0, sizeof d.down);
	if (d.sdlgc) {
		for (auto& k : kSdlPadKeys) set_key(d, k[1], SDL_GameControllerGetButton(d.sdlgc, (SDL_GameControllerButton)k[0]) != 0);
		for (auto& a : kSdlPadAxes) if (Axis* x = axis_of(d, a[1])) x->value = SDL_GameControllerGetAxis(d.sdlgc, (SDL_GameControllerAxis)a[0]);
		auto b = [&](SDL_GameControllerButton c) { return SDL_GameControllerGetButton(d.sdlgc, c) != 0 ? 1 : 0; };
		if (Axis* x = axis_of(d, 0x10)) x->value = b(SDL_CONTROLLER_BUTTON_DPAD_RIGHT) - b(SDL_CONTROLLER_BUTTON_DPAD_LEFT);
		if (Axis* x = axis_of(d, 0x11)) x->value = b(SDL_CONTROLLER_BUTTON_DPAD_DOWN) - b(SDL_CONTROLLER_BUTTON_DPAD_UP);
		return;
	}
	int na = SDL_JoystickNumAxes(d.sdl), nb = SDL_JoystickNumButtons(d.sdl), nh = SDL_JoystickNumHats(d.sdl);
	for (int a = 0; a < na && a < 22; a++) if (Axis* x = axis_of(d, kSdlJoyAxis[a])) x->value = SDL_JoystickGetAxis(d.sdl, a);
	for (int h = 0; h < nh && h < 4; h++) {
		Uint8 v = SDL_JoystickGetHat(d.sdl, h);
		if (Axis* x = axis_of(d, 0x10 + 2 * h)) x->value = ((v & SDL_HAT_RIGHT) ? 1 : 0) - ((v & SDL_HAT_LEFT) ? 1 : 0);
		if (Axis* x = axis_of(d, 0x11 + 2 * h)) x->value = ((v & SDL_HAT_DOWN) ? 1 : 0) - ((v & SDL_HAT_UP) ? 1 : 0);
	}
	for (int k = 0; k < nb && k < 56; k++) set_key(d, k < 16 ? 0x120 + k : 0x2c0 + k - 16, SDL_JoystickGetButton(d.sdl, k) != 0);
}
#endif

void open_devices() {
	std::vector<bool> taken(g_fdev.size(), false);

	if (const char* list = getenv("BOB_TEST_PADS")) {
		FILE* f = fopen(list, "r");
		char line[2048];
		struct SI { std::string id, name, ev, kind; };
		std::vector<SI> sis;
		while (f && fgets(line, sizeof line, f)) {
			line[strcspn(line, "\r\n")] = 0;
			std::vector<std::string> p; std::string cur;
			for (char* c = line; ; c++) { if (*c == '\t' || !*c) { p.push_back(cur); cur.clear(); if (!*c) break; } else cur += *c; }
			if (p.size() >= 3) sis.push_back({p[0], p[1], p[2], p.size() >= 4 ? p[3] : ""});
		}
		if (f) fclose(f);
		std::vector<bool> used(sis.size(), false);
		for (int pass = 0; pass < 2; pass++)
			for (size_t k = 0; k < g_fdev.size(); k++) {
				if (taken[k]) continue;
				for (size_t i = 0; i < sis.size(); i++) {
					if (used[i] || (pass == 0 ? sis[i].id != g_fdev[k].id : sis[i].name != g_fdev[k].name)) continue;
					Dev d; d.id = sis[i].id; d.name = sis[i].name; d.live = (int)k;
					stand_in_caps(d, sis[i].kind.c_str());
					d.fd = open(sis[i].ev.c_str(), O_RDONLY | O_NONBLOCK);
					struct stat st; d.fifo = d.fd >= 0 && fstat(d.fd, &st) == 0 && S_ISFIFO(st.st_mode);
					g_live.push_back(d); used[i] = true; taken[k] = true;
					break;
				}
			}
		return;
	}
#if defined(_WIN32) || defined(__APPLE__)
	for (size_t k = 0; k < g_fdev.size(); k++) {
		const std::string& id = g_fdev[k].id;
		if (id.compare(0, 4, "sdl:") != 0) continue;
		Dev d; d.id = id; d.live = (int)k;
		if (open_sdl(d, atoi(id.c_str() + 4))) { read_sdl(d); g_live.push_back(d); taken[k] = true; }
	}
	for (size_t k = 0; k < g_fdev.size(); k++) {
		if (taken[k]) continue;
		for (int i = 0; i < SDL_NumJoysticks(); i++) {
			char sid[32]; snprintf(sid, sizeof sid, "sdl:%d", i);
			bool open_already = false;
			for (auto& d : g_live) if (d.id == sid) open_already = true;
			const char* nm = SDL_IsGameController(i) ? SDL_GameControllerNameForIndex(i) : SDL_JoystickNameForIndex(i);
			if (open_already || !nm || g_fdev[k].name != nm) continue;
			Dev d; d.id = sid; d.live = (int)k;
			if (open_sdl(d, i)) { read_sdl(d); g_live.push_back(d); taken[k] = true; break; }
		}
	}
	return;
#endif
	for (size_t k = 0; k < g_fdev.size(); k++) {
		const std::string& id = g_fdev[k].id;
		if (id.compare(0, 6, "evdev:") != 0) continue;
		char real[PATH_MAX];
		if (!realpath(id.c_str() + 6, real)) continue;
		Dev d; d.id = id; d.live = (int)k;
		if (open_real(d, real)) { g_live.push_back(d); taken[k] = true; }
	}
	std::vector<int> nodes;
	if (DIR* dir = opendir("/dev/input")) {
		while (struct dirent* e = readdir(dir)) if (!strncmp(e->d_name, "event", 5)) nodes.push_back(atoi(e->d_name + 5));
		closedir(dir);
	}
	std::sort(nodes.begin(), nodes.end());
	for (size_t k = 0; k < g_fdev.size(); k++) {
		if (taken[k]) continue;
		for (int n : nodes) {
			char node[64]; snprintf(node, sizeof node, "/dev/input/event%d", n);
			char real[PATH_MAX]; bool open_already = false;
			for (auto& d : g_live) if (d.real && realpath(node, real)) { char r2[PATH_MAX]; std::string p = d.id.compare(0, 6, "evdev:") == 0 ? d.id.substr(6) : d.id; if (realpath(p.c_str(), r2) && !strcmp(r2, real)) open_already = true; }
			if (open_already || name_of_node(node) != g_fdev[k].name) continue;
			Dev d; d.id = std::string("evdev:") + node; d.live = (int)k;
			if (open_real(d, node)) { g_live.push_back(d); taken[k] = true; break; }
		}
	}
}

void poll_locked() {
#if defined(_WIN32) || defined(__APPLE__)
	SDL_JoystickUpdate();
	for (auto& d : g_live) read_sdl(d);
#endif
	struct input_event ev[64];
	for (auto& d : g_live) {
		if (d.fd < 0) continue;
		for (;;) {
			ssize_t n = read(d.fd, ev, sizeof ev);
			if (n <= 0) { if (n == 0 && !d.fifo) { close(d.fd); d.fd = -1; } break; }
			int cnt = (int)(n / (ssize_t)sizeof ev[0]);
			bool dropped = false, any_drop = false;
			for (int i = 0; i < cnt; i++) {
				if (ev[i].type == EV_SYN && ev[i].code == SYN_DROPPED) dropped = any_drop = true;
				else if (dropped) { if (ev[i].type == EV_SYN && ev[i].code == SYN_REPORT) dropped = false; }
				else if (ev[i].type == EV_ABS) { if (Axis* a = axis_of(d, ev[i].code)) a->value = ev[i].value; }
				else if (ev[i].type == EV_KEY) set_key(d, ev[i].code, ev[i].value != 0);
			}
			if (any_drop && d.real) {
				ioctl(d.fd, EVIOCGKEY(sizeof d.down), d.down);
				for (auto& a : d.axes) { struct input_absinfo ai; if (ioctl(d.fd, EVIOCGABS(a.code), &ai) >= 0) a.value = ai.value; }
			}
			if (n < (ssize_t)sizeof ev) break;
		}
	}
	for (int c = 0; c < kNCmds; c++) g_val[c] = 0;
	for (auto& b : g_bind) if (b.cmd >= 0) g_val[b.cmd] = value_of(b, kCmds[b.cmd].kind);
	if (g_trace) {
		static double last[64]; static bool primed = false;
		for (int c = 0; c < kNCmds; c++) if (kCmds[c].slot >= 0 && (!primed || fabs(g_val[c] - last[c]) >= 0.1)) {
			fprintf(stderr, "[controls] %s %.2f\n", kCmds[c].id, g_val[c]); last[c] = g_val[c]; }
		primed = true;
	}
}

void ensure_loaded() {
	if (g_state >= 0) return;
	g_state = 0;
	g_trace = getenv("BOB_TRACE_CONTROLS") != NULL;
	const char* p = getenv("BOB_CONTROLS");
	if (!p || !*p) return;
	parse(p);
	int bound = 0;
	for (auto& b : g_bind) if (b.cmd >= 0) bound++;
	if (!bound) { fprintf(stderr, "[controls] %s assigns nothing: the automatic controls\n", p); return; }
	open_devices();
	if (g_live.empty()) { fprintf(stderr, "[controls] %s: none of its %d controllers is plugged in: the automatic controls\n", p, (int)g_fdev.size()); return; }
	g_state = 1;
	fprintf(stderr, "[controls] the assigned controls of %s: %d commands, %d of %d controllers plugged in\n", p, bound, (int)g_live.size(), (int)g_fdev.size());
	for (auto& d : g_live) fprintf(stderr, "[controls]   controller %d '%s' (%s): %d axes\n", d.live + 1, d.name.c_str(), d.id.c_str(), (int)d.axes.size());
	for (auto& b : g_bind) if (b.cmd >= 0)
		fprintf(stderr, "[controls]   %s <- controller %d %s 0x%x%s\n", kCmds[b.cmd].id, b.dev + 1, b.button ? "button" : "axis", b.code, b.button ? "" : b.half == 1 ? " pos" : b.half == 2 ? " neg" : " full");
	poll_locked();
}

}

extern "C" int bob_ctl_active(void) {
	pthread_mutex_lock(&g_mu); ensure_loaded(); int a = g_state == 1; pthread_mutex_unlock(&g_mu);
	return a;
}
extern "C" int bob_ctl_axes(void) { return kSlots; }
extern "C" int bob_ctl_axismap(int slot) {
	if (slot < 0 || slot >= kSlots || !bob_ctl_active()) return -1;
	for (int c = 0; c < kNCmds; c++) if (kCmds[c].slot == slot)
		for (auto& b : g_bind) if (b.cmd == c) return kSlotAU[slot];
	return -1;
}
static int ctl_stick_fdev(void) {
	for (const char* id : {"pitch", "roll"})
		for (auto& b : g_bind) if (b.cmd >= 0 && b.cmd < kNCmds && !strcmp(kCmds[b.cmd].id, id) && !b.button) return b.dev;
	return -1;
}
extern "C" const char* bob_ctl_stick_name(void) {
	if (!bob_ctl_active()) return NULL;
	pthread_mutex_lock(&g_mu);
	const int d = ctl_stick_fdev();
	static std::string nm; nm = (d >= 0 && d < (int)g_fdev.size()) ? g_fdev[d].name : std::string();
	pthread_mutex_unlock(&g_mu);
	return nm.empty() ? NULL : nm.c_str();
}
extern "C" void* bob_ctl_sdl_joystick(void) {
#if defined(_WIN32) || defined(__APPLE__)
	if (!bob_ctl_active()) return NULL;
	pthread_mutex_lock(&g_mu);
	void* j = NULL;
	const int d = ctl_stick_fdev();
	if (d >= 0 && d < (int)g_fdev.size()) for (auto& l : g_live) if (l.id == g_fdev[d].id && l.sdl) { j = (void*)l.sdl; break; }
	pthread_mutex_unlock(&g_mu);
	return j;
#else
	return NULL;
#endif
}
extern "C" void bob_ctl_poll(void) {
	pthread_mutex_lock(&g_mu);
	if (g_state == 1) poll_locked();
	pthread_mutex_unlock(&g_mu);
}
extern "C" int bob_ctl_axis_di(int slot) {
	if (slot < 0 || slot >= kSlots) return 0x8000;
	pthread_mutex_lock(&g_mu);
	double v = 0; Kind k = K_AXIS;
	for (int c = 0; c < kNCmds; c++) if (kCmds[c].slot == slot) { v = g_val[c]; k = kCmds[c].kind; }
	pthread_mutex_unlock(&g_mu);
	double x = k == K_AXIS ? (v + 1) / 2 : 1 - v;
	int d = (int)lround(x * 65535.0);
	return d < 0 ? 0 : d > 65535 ? 65535 : d;
}
extern "C" void bob_ctl_keys_tick(void) {
	static volatile int busy = 0;
	if (__sync_lock_test_and_set(&busy, 1)) return;
	pthread_mutex_lock(&g_mu);
	if (g_state == 1) {
		poll_locked();
		const int in3d = bob_in_the_3d();
		for (int c = 0; c < kNCmds; c++) {
			if (kCmds[c].slot >= 0) continue;
			int want = in3d && g_val[c] > 0.5;
			if (want == g_held[c]) continue;
			g_held[c] = want;
			if (g_trace) fprintf(stderr, "[controls] %s %s\n", kCmds[c].id, want ? "pressed" : "released");
			const unsigned char* k = kCmds[c].keys;
			int n = 0; while (n < 3 && k[n]) n++;
			if (want) { for (int i = 0; i < n; i++) if (g_dikCount[k[i]]++ == 0) bob_kb_push(k[i], 1); }
			else { for (int i = n - 1; i >= 0; i--) if (g_dikCount[k[i]] > 0 && --g_dikCount[k[i]] == 0) bob_kb_push(k[i], 0); }
		}
	}
	pthread_mutex_unlock(&g_mu);
	__sync_lock_release(&busy);
}

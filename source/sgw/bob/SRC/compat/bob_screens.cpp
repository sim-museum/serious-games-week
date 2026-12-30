// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "bob_screens.h"
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdarg.h>
#include <unistd.h>
#include <errno.h>
#include <fcntl.h>
#include <time.h>
#include <sys/socket.h>
#include <deque>
#include <mutex>
extern "C" void bob_request_quit(int code);
extern "C" int bob_scr_strip_wake(const char*);
extern "C" int bob_camp_key(const char* key, const char* how);
#include <sys/un.h>

namespace {
const int kVersion = 1;
const size_t kMaxLine = 1u << 20;

int g_state = 0;
int g_fd = -1;
unsigned long long g_t0 = 0;
std::string g_rd;
std::string g_hello;
std::string g_reply;
std::string g_closereason = "fallback";
std::string g_event;
long g_nextid = 1;
bool g_atexit = false;

struct Pending {
	bool active;
	long id;
	std::string name, line, okaction;
	bool sent;
	unsigned long long tsent;
	int timeout_s;
	void (*onok)(const char*);
	int (*alive)(void);
	bool live;
	void (*onevent)(void);
	std::string (*refresh)(void);
	std::string lastdata;
	unsigned long long lastupd;
	bool yields;
	void (*liveclose)(void);
	int busyretries;
};
Pending g_p = { false, 0, "", "", "", false, 0, 0, 0, 0 };

const int kExitNoScreens = 76;
std::deque<Pending> g_queue;
Pending* g_last = NULL;
unsigned long long g_first_try = 0, g_next_try = 0, g_fatal_t = 0;
int g_fatal_code = 0;

unsigned long long now_ms();
int plain_only() {
	static int v = -1;
	if (v < 0) {
		const char* o = getenv("BOB_ORIGINAL_SCREENS");
		const char* r = getenv("BOB_SCREENS_REQUIRED");
		const char* k = getenv("BOB_SCREENS_SOCK");
		v = (o && *o && strcmp(o, "0")) ? 0 : (((r && *r && strcmp(r, "0")) || (k && *k)) ? 1 : 0);
	}
	return v;
}
unsigned long long wait_ms() {
	const char* w = getenv("BOB_SCREENS_WAIT_S");
	long s = (w && *w) ? atol(w) : 30;
	return (unsigned long long)(s < 1 ? 1 : s) * 1000ULL;
}
void plain_fatal(const char* why) {
	if (g_fatal_t) return;
	g_fatal_t = now_ms(); if (!g_fatal_t) g_fatal_t = 1;
	g_fatal_code = kExitNoScreens;
	fprintf(stderr, "[screens] PLAIN_SCREENS_FATAL: %s\n", why);
	fprintf(stderr, "BOB_SCREENS_GONE: Combat Flight Sim 1940 cannot show its screens (%s), so the game ends. Start it again from the launcher.\n", why);
	fflush(stderr);
	bob_request_quit(kExitNoScreens);
}

unsigned long long now_ms() {
	struct timespec ts; clock_gettime(CLOCK_MONOTONIC, &ts);
	return (unsigned long long)ts.tv_sec * 1000ULL + (unsigned long long)ts.tv_nsec / 1000000ULL;
}

void say(const char* fmt, ...) {
	va_list ap; va_start(ap, fmt);
	fputs("[screens] ", stderr); vfprintf(stderr, fmt, ap); fputc('\n', stderr); fflush(stderr);
	va_end(ap);
}

void esc(std::string& out, const char* s) { bob_scr_str(out, s); }

void drop_pending(const char* why) {
	if (g_p.active) say("fallback %s id=%ld: %s (the game's own screen)", g_p.name.c_str(), g_p.id, why);
	g_p.active = false;
}

void give_up(const char* why) {
	if (g_fd >= 0) { close(g_fd); g_fd = -1; }
	if (g_state != -1) say("off: %s", why);
	g_state = -1;
	g_rd.clear();
	if (plain_only()) { plain_fatal(why); return; }
	drop_pending(why);
}
void not_yet(const char* why) {
	if (plain_only() && now_ms() - g_first_try < wait_ms()) {
		static unsigned long long said = 0;
		if (!said || now_ms() - said > 5000) { said = now_ms(); say("not there yet (%s); trying again", why); }
		g_state = 0; g_next_try = now_ms() + 250;
		return;
	}
	give_up(why);
}

bool send_all(const std::string& s) {
	if (g_fd < 0) return false;
	size_t off = 0;
	int spins = 0;
	while (off < s.size()) {
		ssize_t n = send(g_fd, s.data() + off, s.size() - off, MSG_NOSIGNAL | MSG_DONTWAIT);
		if (n > 0) { off += (size_t)n; continue; }
		if (n < 0 && (errno == EAGAIN || errno == EWOULDBLOCK) && spins++ < 200) { usleep(1000); continue; }
		return false;
	}
	return true;
}

void send_line(const std::string& s) {
	if (const char* d = getenv("BOB_SCREENS_DUMP")) if (*d && s.compare(0, 6, "{\"id\":") == 0 && s.find("\"screen\":") != std::string::npos) {
		if (FILE* f = fopen(d, "ab")) { fwrite(s.data(), 1, s.size(), f); fclose(f); }
	}
	if (!send_all(s)) give_up("write failed");
}

void bye() {
	if (g_fd >= 0 && g_state > 0) { std::string b = "{\"bye\":true}\n"; send(g_fd, b.data(), b.size(), MSG_NOSIGNAL | MSG_DONTWAIT); }
}

void connect_now_locked();
void connect_now() {
	static std::mutex m;
	std::lock_guard<std::mutex> lk(m);
	if (g_state != 0) return;
	connect_now_locked();
}
void connect_now_locked() {
	const char* path = getenv("BOB_SCREENS_SOCK");
	if (!path || !*path) {
		if (plain_only()) { g_state = -1; plain_fatal("the game was started without its screens program (BOB_SCREENS_SOCK is not set)"); return; }
		g_state = -1; return;
	}
	if (!g_first_try) g_first_try = now_ms();
	if (g_next_try && now_ms() < g_next_try) return;
#if defined(_WIN32)
	struct sockaddr_in sa; memset(&sa, 0, sizeof sa);
	{
		FILE* f = fopen(path, "r"); char line[64] = ""; unsigned a1, a2, a3, a4, port;
		if (f) { if (!fgets(line, sizeof line, f)) line[0] = 0; fclose(f); }
		if (sscanf(line, "%u.%u.%u.%u:%u", &a1, &a2, &a3, &a4, &port) != 5) { not_yet("BOB_SCREENS_SOCK names no address"); return; }
		sa.sin_family = AF_INET; sa.sin_port = htons((uint16_t)port);
		sa.sin_addr.s_addr = htonl((a1 << 24) | (a2 << 16) | (a3 << 8) | a4);
	}
	int fd = socket(AF_INET, SOCK_STREAM, 0);
#else
	struct sockaddr_un sa; memset(&sa, 0, sizeof sa);
	sa.sun_family = AF_UNIX;
	if (strlen(path) >= sizeof sa.sun_path) { give_up("BOB_SCREENS_SOCK path too long"); return; }
	strcpy(sa.sun_path, path);
	int fd = socket(AF_UNIX, SOCK_STREAM, 0);
#endif
	if (fd < 0) { give_up("socket() failed"); return; }
	if (connect(fd, (struct sockaddr*)&sa, sizeof sa) != 0) {
		char m[200]; snprintf(m, sizeof m, "cannot connect to %s: %s", path, strerror(errno));
		close(fd); not_yet(m); return;
	}
	fcntl(fd, F_SETFL, fcntl(fd, F_GETFL, 0) | O_NONBLOCK);
#if defined(_WIN32)
	{ int one = 1; setsockopt(fd, IPPROTO_TCP, TCP_NODELAY, &one, sizeof one); }
#endif
	g_fd = fd; g_state = 1; g_t0 = now_ms();
	if (!g_atexit) { g_atexit = true; atexit(bye); }
	char h[200];
	const char* sc = getenv("BOB_SCREENS_SCREEN");
	if (sc && *sc) snprintf(h, sizeof h, "{\"hello\":{\"from\":\"bob\",\"version\":%d,\"pid\":%d,\"seat\":0,\"screen\":%d}}\n", kVersion, (int)getpid(), atoi(sc));
	else           snprintf(h, sizeof h, "{\"hello\":{\"from\":\"bob\",\"version\":%d,\"pid\":%d,\"seat\":0}}\n", kVersion, (int)getpid());
	say("connected to %s; hello sent", path);
	send_line(h);
}

const char* find_key(const std::string& l, const char* key) {
	std::string k = std::string("\"") + key + "\":";
	size_t p = l.find(k);
	return p == std::string::npos ? NULL : l.c_str() + p + k.size();
}

std::string str_after(const char* p) {
	std::string r;
	if (!p || *p != '"') return r;
	for (++p; *p && *p != '"'; ++p) { if (*p == '\\' && p[1]) ++p; r += *p; }
	return r;
}

const char* top_value(const std::string& l, const char* key) {
	const char* p = l.c_str();
	size_t kl = strlen(key);
	int depth = 0;
	for (; *p; ++p) {
		if (*p == '{' || *p == '[') ++depth;
		else if (*p == '}' || *p == ']') --depth;
		else if (*p == '"') {
			const char* q = p + 1;
			while (*q && *q != '"') { if (*q == '\\' && q[1]) ++q; ++q; }
			if (depth == 1 && (size_t)(q - p - 1) == kl && !strncmp(p + 1, key, kl) && q[1] == ':') return q + 2;
			p = *q ? q : q - 1;
		}
	}
	return NULL;
}

std::string object_text(const char* p) {
	std::string r;
	if (!p || *p != '{') return r;
	int depth = 0;
	for (; *p; ++p) {
		r += *p;
		if (*p == '"') { for (++p; *p && *p != '"'; ++p) { r += *p; if (*p == '\\' && p[1]) { ++p; r += *p; } } if (*p) r += *p; else break; }
		else if (*p == '{') ++depth;
		else if (*p == '}') { if (--depth == 0) break; }
	}
	return r;
}

void send_update_now() {
	if (!g_p.active || !g_p.live || !g_p.sent || !g_p.refresh || g_state != 2) return;
	std::string d = g_p.refresh();
	g_p.lastupd = now_ms();
	if (d.empty()) return;
	if (d == g_p.lastdata) return;
	g_p.lastdata = d;
	char head[64]; snprintf(head, sizeof head, "{\"id\":%ld,\"update\":", g_p.id);
	send_line(std::string(head) + d + "}\n");
	say("update %s id=%ld (%d bytes)", g_p.name.c_str(), g_p.id, (int)d.size());
}

void ask_again(const char* why) {
	long old = g_p.id; g_p.id = g_nextid++;
	char oh[48], nh[48];
	snprintf(oh, sizeof oh, "{\"id\":%ld,", old); snprintf(nh, sizeof nh, "{\"id\":%ld,", g_p.id);
	if (g_p.line.compare(0, strlen(oh), oh) == 0) g_p.line.replace(0, strlen(oh), nh);
	g_p.sent = false;
	say("%s %s id=%ld: asked again as id=%ld", why, g_p.name.c_str(), old, g_p.id);
}

void handle_line(const std::string& l) {
	if (g_state == 1) {
		const char* v = find_key(l, "version");
		if (find_key(l, "hello") && l.find("\"bob-screens\"") != std::string::npos && v && atoi(v) >= 1) {
			g_hello = l; g_state = 2;
			say("hello ok (version %d)", atoi(v) < kVersion ? atoi(v) : kVersion);
		} else {
			give_up("the first line from the screens is not a valid hello");
		}
		return;
	}
	const char* idp = top_value(l, "id");
	long id = idp ? atol(idp) : 0;
	if (find_key(l, "error") && !idp) { give_up("error from the screens"); return; }
	if (!idp && top_value(l, "menu")) {
		std::string key = str_after(find_key(l, "key"));
		if (!key.empty() && key != "more") { if (!bob_camp_key(key.c_str(), "pad")) say("pad %s ignored (not the simple campaign map)", key.c_str()); return; }
		if (!bob_camp_key("more", "pad")) bob_scr_strip_wake("the pad's Start (the screens)");
		return;
	}
	if (!g_p.active || id != g_p.id) {
		if (find_key(l, "closed")) return;
		say("ignored a line for id=%ld (open: %ld)", id, g_p.active ? g_p.id : 0L);
		return;
	}
	if (top_value(l, "event")) {
		if (!g_p.live || !g_p.onevent) { say("ignored an event for id=%ld (not a live screen)", id); return; }
		g_event = object_text(top_value(l, "event"));
		say("event %s id=%ld %.120s", g_p.name.c_str(), id, g_event.c_str());
		g_p.onevent();
		g_event.clear();
		if (g_p.active) { g_p.lastupd = 0; send_update_now(); }
		return;
	}
	if (find_key(l, "result")) {
		const char* a = find_key(l, "action");
		std::string action = str_after(a);
		bool allowed = ("," + g_p.okaction + ",").find("," + action + ",") != std::string::npos;
		if (!allowed) {
			char e[200];
			snprintf(e, sizeof e, "{\"id\":%ld,\"error\":{\"code\":\"bad_result\",\"message\":\"action %.40s is not allowed for %s\"}}\n", id, action.c_str(), g_p.name.c_str());
			send_line(e);
			if (plain_only() && g_p.active && !g_p.live) { ask_again("bad action in the reply to"); return; }
			drop_pending("bad action in the reply");
			return;
		}
		say("reply %s id=%ld action=%s", g_p.name.c_str(), id, action.c_str());
		void (*cb)(const char*) = g_p.onok;
		g_p.active = false;
		g_reply = l;
		if (cb) cb(action.c_str());
		g_reply.clear();
	} else if (find_key(l, "cancel")) {
		if (!g_p.live && (plain_only() || !getenv("BOB_SCREENS_CANCEL_FALLBACK"))) {
			ask_again("cancel: there is no game window to fall back to;");
			return;
		}
		say("cancel %s id=%ld", g_p.name.c_str(), id);
		drop_pending("the player asked for it");
	} else if (find_key(l, "error")) {
		std::string code = str_after(strstr(l.c_str(), "\"code\":") ? strstr(l.c_str(), "\"code\":") + 7 : NULL);
		say("error %s id=%ld code=%s", g_p.name.c_str(), id, code.c_str());
		if (plain_only()) {
			if (code == "busy" && ++g_p.busyretries <= 40) { g_p.sent = false; g_p.tsent = now_ms() + 250; return; }
			char m[200]; snprintf(m, sizeof m, "the screens could not show %s (%s)", g_p.name.c_str(), code.c_str());
			plain_fatal(m);
			return;
		}
		drop_pending("error from the screens");
	} else {
		say("ignored a line for id=%ld", id);
	}
}

void read_lines() {
	char buf[4096];
	for (;;) {
		if (g_fd < 0) return;
		ssize_t n = recv(g_fd, buf, sizeof buf, MSG_DONTWAIT);
		if (n > 0) { g_rd.append(buf, (size_t)n); if (g_rd.size() > kMaxLine) { give_up("a line over 1 MiB"); return; } continue; }
		if (n == 0) { give_up("the screens closed the socket"); return; }
		if (errno == EAGAIN || errno == EWOULDBLOCK) break;
		if (errno == EINTR) continue;
		give_up("read failed");
		return;
	}
	size_t p;
	while (g_fd >= 0 && (p = g_rd.find('\n')) != std::string::npos) {
		std::string line = g_rd.substr(0, p);
		g_rd.erase(0, p + 1);
		if (!line.empty()) handle_line(line);
	}
}
}

void bob_scr_str(std::string& out, const char* s) {
	out += '"';
	for (const unsigned char* p = (const unsigned char*)(s ? s : ""); *p; ++p) {
		switch (*p) {
		case '"':  out += "\\\""; break;
		case '\\': out += "\\\\"; break;
		case '\n': out += "\\n"; break;
		case '\r': out += "\\r"; break;
		case '\t': out += "\\t"; break;
		default:
			if (*p < 0x20) { char u[8]; snprintf(u, sizeof u, "\\u%04x", *p); out += u; }
			else out += (char)*p;
		}
	}
	out += '"';
}

extern "C" int bob_plain_only(void) { return plain_only(); }
extern "C" int bob_scr_wanted(void) {
	if (plain_only()) {
		const char* e = getenv("BOB_SCREENS_SOCK");
		if (!e || !*e) plain_fatal("the game was started without its screens program (BOB_SCREENS_SOCK is not set)");
		return 1;
	}
	if (g_state == -1) return 0;
	if (g_state == 0) { const char* e = getenv("BOB_SCREENS_SOCK"); if (!e || !*e) { g_state = -1; return 0; } }
	return 1;
}

static int g_in_open_live = 0;
static int bob_scr_stack_current(const char* name);
extern "C" int bob_scr_open(const char* name, const char* data_json, int timeout_s, const char* ok_action,
                            void (*onok)(const char*), int (*alive)(void)) {
	if (!bob_scr_wanted()) return 0;
	if (g_state == 0) connect_now();
	if (g_state < 0 && !plain_only()) return 0;
	if (g_state == 2) {
		std::string q = std::string("\"") + name + "\"";
		if (g_hello.find(q) == std::string::npos) {
			if (plain_only()) {
				char m[160]; snprintf(m, sizeof m, "the screens program is older than the game: it has no %s screen", name);
				plain_fatal(m); return 0;
			}
			say("the screens do not list %s; the game shows its own", name); return 0;
		}
	}
	if (g_p.active && g_p.yields) { say("%s id=%ld gives way to %s", g_p.name.c_str(), g_p.id, name); bob_scr_withdraw(); }
	if (g_p.active && g_p.live && g_p.alive && !g_p.alive()) { say("%s id=%ld: its dialog has closed; it gives way to %s", g_p.name.c_str(), g_p.id, name); bob_scr_withdraw(); }
	if (g_p.active && g_p.live && !g_in_open_live && bob_scr_stack_current(name)) {}
	Pending* np = &g_p;
	if (g_p.active) {
		if (!plain_only()) { say("busy: %s id=%ld is open; the game shows its own %s", g_p.name.c_str(), g_p.id, name); return 0; }
		np = NULL;
		for (size_t i = 0; i < g_queue.size(); i++)
			if (g_queue[i].name == name && g_queue[i].onok == onok && g_queue[i].alive == alive) { np = &g_queue[i]; break; }
		if (!np) { g_queue.push_back(Pending()); np = &g_queue.back(); np->id = g_nextid++; say("busy: %s id=%ld is open; %s id=%ld waits its turn", g_p.name.c_str(), g_p.id, name, np->id); }
	} else g_p.id = g_nextid++;
	np->name = name; np->okaction = ok_action; np->onok = onok; np->alive = alive;
	np->timeout_s = timeout_s; np->sent = false; np->active = true; np->tsent = 0; np->busyretries = 0; np->liveclose = NULL;
	np->live = false; np->onevent = NULL; np->refresh = NULL; np->lastdata.clear(); np->lastupd = 0; np->yields = false;
	char head[160];
	snprintf(head, sizeof head, "{\"id\":%ld,\"screen\":\"%s\",", np->id, name);
	np->line = head;
	if (timeout_s > 0) { char t[40]; snprintf(t, sizeof t, "\"timeout\":%d,", timeout_s); np->line += t; }
	np->line += "\"data\":"; np->line += data_json; np->line += "}\n";
	g_last = np;
	if (np == &g_p) say("open %s id=%ld", name, g_p.id);
	return 1;
}

extern "C" void bob_scr_withdraw(void);
extern "C" int bob_scr_listed(const char* name) {
	if (g_state != 2) return plain_only() ? 1 : 0;
	return g_hello.find(std::string("\"") + name + "\"") != std::string::npos;
}
extern "C" int bob_scr_timeout_env(int dflt) { const char* t = getenv("BOB_SCREENS_TIMEOUT"); (void)dflt; return (t && *t) ? atoi(t) : 0; }

extern "C" void bob_scr_withdraw_named(const char* name) {
	for (size_t i = 0; i < g_queue.size(); ) { if (g_queue[i].name == name) { say("%s id=%ld: withdrawn while it waited its turn", name, g_queue[i].id); g_queue.erase(g_queue.begin() + i); } else i++; }
	if (g_p.active && g_p.name == name) bob_scr_withdraw();
}

extern "C" void bob_scr_withdraw(void) {
	if (!g_p.active) return;
	if (g_p.sent && g_state == 2) {
		if (g_p.live) g_closereason = "dialog";
		char c[120]; snprintf(c, sizeof c, "{\"id\":%ld,\"close\":true,\"reason\":\"%s\"}\n", g_p.id, g_closereason.c_str());
		send_line(c);
	}
	drop_pending("withdrawn by the game");
	g_closereason = "fallback";
}

extern "C" int bob_plain_map(void)
{
	return bob_scr_wanted();
}

extern "C" int bob_scr_busy(void) { return (g_p.active && !g_p.yields) || !g_queue.empty() ? 1 : 0; }
extern "C" int bob_scr_has(const char* name) {
	if (g_p.active && g_p.name == name) return 1;
	for (size_t i = 0; i < g_queue.size(); i++) if (g_queue[i].name == name) return 1;
	return 0;
}
extern "C" const char* bob_scr_open_name(void) { return g_p.active ? g_p.name.c_str() : ""; }
void bob_scr_live_yields(void) { if (g_p.active && g_p.live) g_p.yields = true; }
extern "C" void bob_scr_yields_now(void) { if (g_p.active) g_p.yields = true; }
extern "C" int bob_scr_open_id(void) { return g_p.active ? (int)g_p.id : 0; }

static void stack_pop_tick(void);
static void g_live_onclose_set(void (*f)(void));
extern "C" void bob_scr_tick(void) {
	if (g_fatal_t && now_ms() - g_fatal_t > 5000) { fprintf(stderr, "[screens] the game did not end by itself in 5 s: it ends now\n"); fflush(stderr); _exit(g_fatal_code); }
	if (g_state == -1) return;
	if (g_state == 0) { if (!bob_scr_wanted()) return; connect_now(); }
	if (g_state <= 0) return;
	read_lines();
	if (g_state == 1 && now_ms() - g_t0 > (plain_only() ? wait_ms() : 2000ULL)) give_up(plain_only() ? "no hello from the screens" : "no hello from the screens in 2 s");
	while (g_state == 2 && (!g_p.active || g_p.yields) && !g_queue.empty()) {
		if (g_p.active) bob_scr_withdraw();
		Pending q = g_queue.front(); g_queue.pop_front();
		if (q.alive && !q.alive()) { say("%s id=%ld: the game left it while it waited; not shown", q.name.c_str(), q.id); continue; }
		g_p = q;
		if (g_p.live) g_live_onclose_set(g_p.liveclose);
		say("open %s id=%ld (its turn)", g_p.name.c_str(), g_p.id);
	}
	stack_pop_tick();
	if (!g_p.active || g_state != 2) return;
	if (!g_p.sent) {
		if (g_p.tsent && now_ms() < g_p.tsent) return;
		g_p.sent = true; g_p.tsent = now_ms(); send_line(g_p.line); return;
	}
	if (g_p.alive && !g_p.alive()) {
		if (g_p.live) g_closereason = "dialog";
		char c[120]; snprintf(c, sizeof c, "{\"id\":%ld,\"close\":true,\"reason\":\"%s\"}\n", g_p.id, g_closereason.c_str());
		send_line(c);
		drop_pending(g_closereason == "timeout" ? "the game's own countdown ran out" : "the game left that screen itself");
		g_closereason = "fallback";
		return;
	}
	if (g_p.live && g_p.refresh && now_ms() - g_p.lastupd >= 500) send_update_now();
	if (g_p.timeout_s > 0 && now_ms() - g_p.tsent > (unsigned long long)g_p.timeout_s * 1000ULL) {
		char c[120]; snprintf(c, sizeof c, "{\"id\":%ld,\"close\":true,\"reason\":\"timeout\"}\n", g_p.id);
		send_line(c);
		say("timeout %s id=%ld after %d s", g_p.name.c_str(), g_p.id, g_p.timeout_s);
		drop_pending("timeout");
	}
}

void bob_scr_close_reason(const char* reason) { g_closereason = reason ? reason : "fallback"; }

int bob_scr_reply_settings(std::vector<std::pair<std::string, long> >& out) {
	size_t p = g_reply.find("\"settings\":{");
	if (p == std::string::npos) return 0;
	const char* c = g_reply.c_str() + p + 12;
	while (*c && *c != '}') {
		while (*c == ',' || *c == ' ') ++c;
		if (*c != '"') break;
		std::string key; ++c;
		while (*c && *c != '"') { if (*c == '\\' && c[1]) ++c; key += *c++; }
		if (*c == '"') ++c;
		if (*c != ':') break;
		++c;
		long v;
		if (!strncmp(c, "true", 4)) { v = 1; c += 4; }
		else if (!strncmp(c, "false", 5)) { v = 0; c += 5; }
		else { char* e; v = strtol(c, &e, 10); if (e == c) {  while (*c && *c != ',' && *c != '}') ++c; continue; } c = e; while (*c == '.' || (*c >= '0' && *c <= '9')) ++c; }
		out.push_back(std::make_pair(key, v));
	}
	return (int)out.size();
}

int bob_scr_reply_bool(const char* key, int def) {
	const char* v = find_key(g_reply, key);
	if (!v) return def;
	return !strncmp(v, "true", 4) ? 1 : (!strncmp(v, "false", 5) ? 0 : def);
}

long bob_scr_reply_int(const char* key, long def) {
	const char* v = find_key(g_reply, key);
	if (!v) return def;
	char* e; long x = strtol(v, &e, 10);
	return e == v ? def : x;
}

std::string bob_scr_reply_str(const char* key) { return str_after(find_key(g_reply, key)); }

void BobScrForm::begin(const char* side, bool commander, const char* date, const char* title, const char* intro) {
	s = "{\"side\":\""; s += side; s += "\",\"mode\":\""; s += commander ? "commander" : "pilot";
	s += "\",\"editable\":"; s += commander ? "true" : "false";
	s += ",\"date\":"; bob_scr_str(s, date);
	s += ",\"title\":"; bob_scr_str(s, title);
	s += ",\"intro\":"; bob_scr_str(s, intro);
	s += ",\"sections\":[";
	anysec = false; anyrow = false;
}

void BobScrForm::section(const char* title) {
	if (anysec) s += "]}, ";
	anysec = true; anyrow = false;
	s += "{\"title\":"; bob_scr_str(s, title); s += ",\"rows\":[";
}

static void form_head(BobScrForm& f, const char* key, const char* label, const char* kind) {
	if (f.anyrow) f.s += ',';
	f.anyrow = true;
	f.s += "{";
	if (key && *key) { f.s += "\"key\":"; bob_scr_str(f.s, key); f.s += ','; }
	f.s += "\"label\":"; bob_scr_str(f.s, label);
	f.s += ",\"kind\":\""; f.s += kind; f.s += "\"";
}

static void form_tail(BobScrForm& f, const char* note) {
	if (f.nextro) { f.s += ",\"readonly\":true"; f.nextro = false; }
	if (note && *note) { f.s += ",\"note\":"; bob_scr_str(f.s, note); }
	f.s += "}";
}

void BobScrForm::num(const char* key, const char* label, long value, long mn, long mx, const char* unit, const char* note) {
	if (mx < mn) mx = mn;
	if (value < mn) value = mn;
	if (value > mx) value = mx;
	form_head(*this, key, label, "num");
	s += ",\"value\":" + std::to_string(value) + ",\"min\":" + std::to_string(mn) + ",\"max\":" + std::to_string(mx);
	if (unit && *unit) { s += ",\"unit\":"; bob_scr_str(s, unit); }
	form_tail(*this, note);
}

void BobScrForm::choice(const char* key, const char* label, long value, const char* const* options, int n, const char* note) {
	if (value < 0) value = 0;
	if (value >= n) value = n - 1;
	form_head(*this, key, label, "choice");
	s += ",\"value\":" + std::to_string(value) + ",\"options\":[";
	for (int i = 0; i < n; i++) { if (i) s += ','; bob_scr_str(s, options[i]); }
	s += "]";
	form_tail(*this, note);
}

void BobScrForm::flag(const char* key, const char* label, bool value, const char* note) {
	form_head(*this, key, label, "bool");
	s += value ? ",\"value\":true" : ",\"value\":false";
	form_tail(*this, note);
}

void BobScrForm::text(const char* key, const char* label, const char* value, int max, const char* note) {
	if (max < 1) max = 1;
	if (max > 64) max = 64;
	std::string v = value ? value : "";
	if ((int)v.size() > max) v.resize(max);
	form_head(*this, key, label, "text");
	s += ",\"value\":"; bob_scr_str(s, v.c_str());
	s += ",\"max\":" + std::to_string(max);
	form_tail(*this, note);
}

void BobScrForm::info(const char* label, const char* text) {
	form_head(*this, "", label, "info");
	s += ",\"text\":"; bob_scr_str(s, text);
	form_tail(*this, "");
}

const std::string& BobScrForm::end() {
	if (anysec) s += "]}";
	s += "]}";
	anysec = false;
	return s;
}

static void (*g_live_onclose)(void) = NULL;
static void g_live_onclose_set(void (*f)(void)) { g_live_onclose = f; }
static void live_ok(const char*) { void (*f)(void) = g_live_onclose; g_live_onclose = NULL; if (f) f(); }

struct BobScrParent { std::string name; void (*onclose)(void); void (*onevent)(void); std::string (*refresh)(void); int (*alive)(void); };
static std::vector<BobScrParent> g_stack;
static int g_reveal_id = 0;
extern "C" int bob_scr_stacked(const char* name)
{
	for (size_t i = 0; i < g_stack.size(); i++) if (g_stack[i].name == name) return 1;
	for (size_t i = 0; i < g_queue.size(); i++) if (g_queue[i].name == name) return 1;
	return 0;
}
extern "C" void bob_scr_reveal(void) { if (plain_only()) { say("the game's window is not shown: plain screens only"); return; } if (g_p.active) { g_reveal_id = (int)g_p.id; say("%s id=%ld: the game's window is shown (the player asked)", g_p.name.c_str(), g_p.id); } }
extern "C" int bob_scr_revealed(void) { return g_p.active && g_reveal_id == (int)g_p.id; }
static void stack_pop_tick(void)
{
	if (g_stack.empty() || g_state != 2 || (g_p.active && !g_p.yields)) return;
	BobScrParent b = g_stack.back();
	g_stack.pop_back();
	if (!b.alive || !b.alive()) { say("%s: its dialog closed while it waited; not opened again", b.name.c_str()); return; }
	std::string j = b.refresh ? b.refresh() : std::string();
	if (j.empty()) { say("%s: no data to open again", b.name.c_str()); return; }
	say("%s: the screen above it ended; it opens again", b.name.c_str());
	bob_scr_open_live(b.name.c_str(), j, b.onclose, b.onevent, b.refresh, b.alive);
}

int bob_scr_open_live(const char* name, const std::string& data, void (*onclose)(void), void (*onevent)(void),
                      std::string (*refresh)(void), int (*alive)(void)) {
	bool pushed = false;
	if (g_state == 2 && g_p.active && g_p.live && !g_p.yields && g_p.alive && g_p.alive() && g_p.refresh && g_p.name != name
	    && bob_scr_listed(name) && !getenv("BOB_SCREENS_NO_STACK")) {
		BobScrParent b = { g_p.name, g_live_onclose, g_p.onevent, g_p.refresh, g_p.alive };
		say("%s id=%ld waits beneath %s", g_p.name.c_str(), g_p.id, name);
		g_stack.push_back(b); pushed = true;
		g_live_onclose = NULL;
		bob_scr_withdraw();
	}
	g_in_open_live = 1;
	int took = bob_scr_open(name, data.c_str(), 0, "close", live_ok, alive);
	g_in_open_live = 0;
	if (!took) { if (pushed) say("%s refused; the screen beneath opens again", name); return 0; }
	Pending* np = g_last ? g_last : &g_p;
	if (np == &g_p) g_live_onclose = onclose;
	np->liveclose = onclose;
	np->live = true; np->onevent = onevent; np->refresh = refresh; np->lastdata = data; np->lastupd = now_ms();
	size_t at = np->line.find("\"data\":");
	if (at != std::string::npos && np->line.find("\"live\":true,") == std::string::npos) np->line.insert(at, "\"live\":true,");
	return 1;
}

static int bob_scr_stack_current(const char* name)
{
	if (g_state == 2 && g_p.active && g_p.live && !g_p.yields && g_p.alive && g_p.alive() && g_p.refresh && g_p.name != name
	    && bob_scr_listed(name) && !getenv("BOB_SCREENS_NO_STACK")) {
		BobScrParent b = { g_p.name, g_live_onclose, g_p.onevent, g_p.refresh, g_p.alive };
		say("%s id=%ld waits beneath %s (modal)", g_p.name.c_str(), g_p.id, name);
		g_stack.push_back(b);
		g_live_onclose = NULL;
		bob_scr_withdraw();
		return 1;
	}
	return 0;
}
extern "C" int bob_scr_open_over(const char* name, const char* data_json, int timeout_s, const char* ok_action,
                                 void (*onok)(const char*), int (*alive)(void)) {
	return bob_scr_open(name, data_json, timeout_s, ok_action, onok, alive);
}

std::string bob_scr_event_str(const char* key) { return str_after(find_key(g_event, key)); }
long bob_scr_event_int(const char* key, long def) {
	const char* v = find_key(g_event, key);
	if (!v) return def;
	if (!strncmp(v, "true", 4)) return 1;
	if (!strncmp(v, "false", 5)) return 0;
	char* e; long x = strtol(v, &e, 10);
	return e == v ? def : x;
}

static std::string g_tabnames;
const std::string& BobScrTbl::lastTabs() { return g_tabnames; }
void BobScrTbl::begin(const char* side, const char* title, const char* date, const char* intro, bool open, int tab) {
	s = "{\"side\":\""; s += side; s += "\",\"title\":"; bob_scr_str(s, title);
	s += ",\"date\":"; bob_scr_str(s, date);
	s += ",\"intro\":"; bob_scr_str(s, intro);
	s += open ? ",\"open\":true" : ",\"open\":false";
	s += ",\"tab\":" + std::to_string(tab);
	s += ",\"filters\":[";
	nfilt = 0; ntab = 0; nrow = 0; totalrows = 0; tabopen = false; g_tabnames.clear();
}

void BobScrTbl::filter(const char* key, const char* label, int value, const std::vector<std::string>& options) {
	if (nfilt++) s += ',';
	s += "{\"key\":"; bob_scr_str(s, key); s += ",\"label\":"; bob_scr_str(s, label);
	s += ",\"value\":" + std::to_string(value) + ",\"options\":[";
	for (size_t i = 0; i < options.size(); i++) { if (i) s += ','; bob_scr_str(s, options[i].c_str()); }
	s += "]}";
}

void BobScrTbl::tab(const char* name, const std::vector<std::pair<std::string, std::string> >& cols, const std::vector<bool>& num) {
	if (ntab == 0) s += "],\"tabs\":[";
	else s += "]},";
	ntab++; nrow = 0; tabopen = true;
	if (!g_tabnames.empty()) g_tabnames += ", ";
	g_tabnames += name;
	s += "{\"name\":"; bob_scr_str(s, name); s += ",\"columns\":[";
	for (size_t i = 0; i < cols.size(); i++) {
		if (i) s += ',';
		s += "{\"key\":"; bob_scr_str(s, cols[i].first.c_str()); s += ",\"label\":"; bob_scr_str(s, cols[i].second.c_str());
		s += (i < num.size() && num[i]) ? ",\"num\":true}" : ",\"num\":false}";
	}
	s += "],\"rows\":[";
}

void BobScrTbl::row(long id, const std::vector<std::string>& cells, const std::vector<std::string>& detail) {
	if (nrow++) s += ',';
	totalrows++;
	s += "{\"id\":" + std::to_string(id) + ",\"cells\":[";
	for (size_t i = 0; i < cells.size(); i++) { if (i) s += ','; bob_scr_str(s, cells[i].c_str()); }
	s += "]";
	if (!detail.empty()) {
		s += ",\"detail\":[";
		for (size_t i = 0; i < detail.size() && i < 40; i++) { if (i) s += ','; bob_scr_str(s, detail[i].c_str()); }
		s += "]";
	}
	s += "}";
}

const std::string& BobScrTbl::end() {
	if (ntab == 0) s += "],\"tabs\":[";
	else s += "]}";
	s += "]}";
	return s;
}

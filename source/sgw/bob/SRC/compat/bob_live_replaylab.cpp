// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include <stdio.h>
#include <errno.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#include <fcntl.h>
#include <spawn.h>
#include <signal.h>
#include <limits.h>
#include <sys/types.h>
#include <sys/wait.h>
#include <string>
#include "bob_playerdir.h"
extern "C" int bob_video_display_count(void);
extern "C" int bob_video_livelab_place(int* x, int* y, int* w, int* h, char* how, int howlen);
#include <vector>
#ifdef __APPLE__
#include <mach-o/dyld.h>
#include <libproc.h>
#include <sys/proc_info.h>
#ifndef SZOMB
#define SZOMB 5
#endif
#endif

extern char** environ;

#include <sys/time.h>
extern "C" double bob_live_wall(void) { struct timeval tv; gettimeofday(&tv, 0); return (double)tv.tv_sec + tv.tv_usec * 1e-6; }

namespace {
pid_t g_viewer = 0;
bool g_warned = false;

void warn_once(const char* what, const char* detail) {
	if (g_warned) return;
	g_warned = true;
	fprintf(stderr, "[livelab] %s: %s\n", what, detail);
}

std::string exe_dir() {
	char buf[PATH_MAX];
#ifdef __APPLE__
	uint32_t n = sizeof buf;
	if (_NSGetExecutablePath(buf, &n) != 0) return ".";
	char rp[PATH_MAX];
	if (realpath(buf, rp)) snprintf(buf, sizeof buf, "%s", rp);
#elif defined(_WIN32)
	snprintf(buf, sizeof buf, "%s", port_self_exe());
	if (!buf[0]) return ".";
#else
	ssize_t n = readlink("/proc/self/exe", buf, sizeof buf - 1);
	if (n <= 0) return ".";
	buf[n] = 0;
#endif
	std::string s = buf;
	size_t k = s.find_last_of('/');
	return k == std::string::npos ? "." : s.substr(0, k);
}

std::string g_cmdpath;

bool viewer_running() {
	if (g_viewer <= 0) return false;
	int st = 0;
	pid_t r = waitpid(g_viewer, &st, WNOHANG);
	if (r == 0) return true;
	if (r < 0 && errno == ECHILD && kill(g_viewer, 0) == 0) return true;
	return false;
}

std::string lab_record_path() {
	char pd[1536]; bob_player_dir(pd, sizeof pd);
	unsigned long long h = 14695981039346656037ULL;
	for (const char* q = pd; *q; q++) { h ^= (unsigned char)*q; h *= 1099511628211ULL; }
	const char* rt = getenv("XDG_RUNTIME_DIR");
	char b[PATH_MAX];
#ifdef _WIN32
	if (!(rt && *rt)) rt = getenv("TEMP");
	if (!(rt && *rt)) rt = getenv("TMP");
#endif
	if (rt && *rt) snprintf(b, sizeof b, "%s/sgw-bob-replaylab-%016llx.pid", rt, h);
	else snprintf(b, sizeof b, "/tmp/sgw-bob-replaylab-%u-%016llx.pid", (unsigned)getuid(), h);
	return b;
}
#ifdef _WIN32
extern "C" unsigned long long port_proc_start(int pid);
#endif
unsigned long long proc_start(pid_t p) {
	if (p <= 0) return 0;
#ifdef _WIN32
	return port_proc_start((int)p);
#elif defined(__APPLE__)
	{
		struct proc_bsdinfo bi;
		if (proc_pidinfo((int)p, PROC_PIDTBSDINFO, 0, &bi, sizeof bi) != (int)sizeof bi || bi.pbi_status == SZOMB) return 0;
		return (unsigned long long)bi.pbi_start_tvsec * 1000000ull + (unsigned long long)bi.pbi_start_tvusec;
	}
#endif
	char path[64]; snprintf(path, sizeof path, "/proc/%d/stat", (int)p);
	FILE* f = fopen(path, "r");
	if (!f) return 0;
	char buf[1024]; size_t n = fread(buf, 1, sizeof buf - 1, f); fclose(f); buf[n] = 0;
	const char* s = strrchr(buf, ')');
	if (!s) return 0;
	unsigned long long v = 0;
	for (int field = 2; *s && field < 22; ) {
		while (*s && *s != ' ') s++;
		while (*s == ' ') s++;
		field++;
		if (field == 22) v = strtoull(s, 0, 10);
	}
	return v;
}
void lab_record(pid_t p) {
	const std::string path = lab_record_path();
	FILE* f = fopen(path.c_str(), "w");
	if (!f) return;
	fprintf(f, "%d %llu\n", (int)p, proc_start(p));
	fclose(f);
}
pid_t lab_close_previous(const char* why) {
	const std::string path = lab_record_path();
	FILE* f = fopen(path.c_str(), "r");
	if (!f) return 0;
	int p = 0; unsigned long long st = 0;
	const int got = fscanf(f, "%d %llu", &p, &st);
	fclose(f);
	unlink(path.c_str());
	if (got != 2 || p <= 1 || p == (int)getpid() || st == 0) return 0;
	if (proc_start((pid_t)p) != st) {
		fprintf(stderr, "[livelab] %.3f the last Replay Lab window (pid %d) is already closed\n", bob_live_wall(), p);
		return 0;
	}
	kill((pid_t)p, SIGTERM);
	fprintf(stderr, "[livelab] %.3f ONE-WINDOW-1: the earlier Replay Lab window (pid %d) is closed: %s\n", bob_live_wall(), p, why);
	return (pid_t)p;
}

}

extern "C" int bob_pref_live_replaylab(void);
extern "C" int bob_flight_option(int k, int* from);
int bob_aids_off();
void bob_aids_live_lab();
extern "C" int bob_live_replaylab_enabled(void) {
	if (bob_aids_off()) {
		static int said = 0;
		if (!said) { said = 1; fprintf(stderr, "[livelab] Replay Lab window during flights: off (the host has turned aids off)\n"); }
		return 0;
	}
	int from = 0;
	const int v = bob_flight_option(0, &from);
	static int saidv = -9, saidf = -9;
	if (v != saidv || from != saidf) {
		saidv = v; saidf = from;
		static const char* const src[] = { "the More menu", "BOB_LIVE_REPLAYLAB (the launcher's row)", "recording.cfg (the More menu's last choice)", "the default" };
		fprintf(stderr, "[livelab] Replay Lab window during flights: %s (from %s)\n", v == 2 ? "auto" : v ? "on" : "off", src[from & 3]);
	}
	if (v == 2) {
		const int n = bob_video_display_count();
		static int said = -1;
		if (said != n) { said = n; fprintf(stderr, "[livelab] option auto: %d display(s) -> %s\n", n, n >= 2 ? "on" : "off"); }
		return n >= 2;
	}
	return v;
}

static std::string viewer_bin() { return getenv("BOB_LIVE_REPLAYLAB_BIN") ? getenv("BOB_LIVE_REPLAYLAB_BIN") : exe_dir() + "/replaylab-live" PORT_EXE_SUFFIX; }
extern "C" void bob_video_keep_focus_after_viewer(void);
static bool spawn_ready() { return access(viewer_bin().c_str(), X_OK) == 0; }
static pid_t spawn_viewer(const char* acmi_path, const std::vector<std::string>& extra_args) {
	std::string bin = viewer_bin();
	if (access(bin.c_str(), X_OK) != 0) {
		warn_once("viewer not found", bin.c_str());
		return 0;
	}
	std::vector<std::string> args;
	args.push_back(bin);
	args.push_back(acmi_path);
	for (auto& a : extra_args) args.push_back(a);
	if (const char* extra = getenv("BOB_LIVE_REPLAYLAB_ARGS")) {
		std::string s = extra, w;
		for (size_t i = 0; i <= s.size(); i++) {
			if (i == s.size() || s[i] == ' ') { if (!w.empty()) args.push_back(w); w.clear(); }
			else w += s[i];
		}
	}
	{
		bool haspos = false;
		for (auto& a : args) if (a == "--pos" || a == "--size") haspos = true;
		int px = 0, py = 0, pw = 0, ph = 0; char how[200] = "";
		const int mode = haspos ? -1 : bob_video_livelab_place(&px, &py, &pw, &ph, how, (int)sizeof how);
		if (mode > 0) {
			char b[64];
			snprintf(b, sizeof b, "%d,%d", px, py); args.push_back("--pos"); args.push_back(b);
			snprintf(b, sizeof b, "%dx%d", pw, ph); args.push_back("--size"); args.push_back(b);
			if (mode == 1) args.push_back("--max");
			if (mode == 3) args.push_back("--ontop");
		}
		fprintf(stderr, "[livelab] place: %s\n", haspos ? "as BOB_LIVE_REPLAYLAB_ARGS gives" : how);
	}
	std::vector<char*> argv;
	for (auto& a : args) argv.push_back(const_cast<char*>(a.c_str()));
	argv.push_back(0);

	posix_spawn_file_actions_t fa;
	posix_spawnattr_t at;
	posix_spawn_file_actions_init(&fa);
	posix_spawnattr_init(&at);
	const char* log = getenv("BOB_LIVE_REPLAYLAB_LOG");
	posix_spawn_file_actions_addopen(&fa, 0, "/dev/null", O_RDONLY, 0);
	posix_spawn_file_actions_addopen(&fa, 1, log && *log ? log : "/dev/null", O_WRONLY | O_CREAT | O_TRUNC, 0644);
	posix_spawn_file_actions_adddup2(&fa, 1, 2);
	for (int fd = 3; fd < 1024; fd++)
		if (fcntl(fd, F_GETFD) != -1) posix_spawn_file_actions_addclose(&fa, fd);
	short flags = POSIX_SPAWN_SETSIGMASK | POSIX_SPAWN_SETSIGDEF;
#ifdef POSIX_SPAWN_SETSID
	flags |= POSIX_SPAWN_SETSID;
#endif
	sigset_t none, all;
	sigemptyset(&none);
	sigfillset(&all);
	posix_spawnattr_setsigmask(&at, &none);
	posix_spawnattr_setsigdefault(&at, &all);
	posix_spawnattr_setflags(&at, flags);
	std::vector<std::string> envs;
	const char* vd = getenv("BOB_LIVE_REPLAYLAB_VIDEO");
	for (char** e = environ; e && *e; e++)
		if (!(vd && *vd && strncmp(*e, "SDL_VIDEODRIVER=", 16) == 0)) envs.push_back(*e);
	if (vd && *vd) envs.push_back(std::string("SDL_VIDEODRIVER=") + vd);
	{
		const char* ow = getenv("SGW_LAB_OWNER");
		if (!(ow && *ow)) {
			const unsigned long long st = proc_start(getpid());
			if (st) { char b[64]; snprintf(b, sizeof b, "SGW_LAB_OWNER=%d %llu", (int)getpid(), st); envs.push_back(b); }
		}
	}
	std::vector<char*> envp;
	for (auto& e : envs) envp.push_back(const_cast<char*>(e.c_str()));
	envp.push_back(0);
	pid_t pid = 0;
	int rc = posix_spawn(&pid, bin.c_str(), &fa, &at, argv.data(), envp.data());
	posix_spawn_file_actions_destroy(&fa);
	posix_spawnattr_destroy(&at);
	if (rc != 0) {
		warn_once("cannot start the viewer", strerror(rc));
		return 0;
	}
	return pid;
}

extern "C" void bob_live_replaylab_start(const char* acmi_path) {
	if (!acmi_path || !*acmi_path) return;
	g_cmdpath = std::string(acmi_path) + ".cmd";
	{ int fd = open(g_cmdpath.c_str(), O_WRONLY | O_CREAT | O_TRUNC | O_NONBLOCK, 0644); if (fd >= 0) close(fd); }
	if (g_viewer > 0) {
		int st = 0;
		pid_t r = waitpid(g_viewer, &st, WNOHANG);
		if (r == 0 || (r < 0 && errno == ECHILD && kill(g_viewer, 0) == 0)) {
			fprintf(stderr, "[livelab] %.3f viewer pid %d still open: it follows this flight on %s\n", bob_live_wall(), (int)g_viewer, acmi_path);
			return;
		}
		g_viewer = 0;
	}
	if (!spawn_ready()) return;
	lab_close_previous("a new flight's window starts");
	pid_t pid = spawn_viewer(acmi_path, std::vector<std::string>());
	if (!pid) return;
	g_viewer = pid;
	lab_record(pid);
	fprintf(stderr, "[livelab] %.3f viewer pid %d on %s\n", bob_live_wall(), (int)pid, acmi_path);
	bob_video_keep_focus_after_viewer();
	bob_aids_live_lab();
}

extern "C" int bob_debrief_analyse_enabled(void) {
	const char* e = getenv("BOB_DEBRIEF_ANALYSE");
	return !(e && e[0] == '0');
}

namespace {
pid_t g_anviewer = 0;
std::string g_anpath;
bool pid_running(pid_t p) {
	if (p <= 0) return false;
	int st = 0;
	pid_t r = waitpid(p, &st, WNOHANG);
	if (r == 0) return true;
	if (r < 0 && errno == ECHILD && kill(p, 0) == 0) return true;
	return false;
}
void append_word(const std::string& cmdpath, const char* word) {
	int fd = open(cmdpath.c_str(), O_WRONLY | O_CREAT | O_APPEND | O_NONBLOCK, 0644);
	if (fd < 0) return;
	char line[64];
	int n = snprintf(line, sizeof line, "%s\n", word);
	if (n > 0 && write(fd, line, (size_t)n) < 0) {  }
	close(fd);
}
}

extern "C" int bob_live_replaylab_analyse(const char* acmi_path) {
	if (!acmi_path || !*acmi_path) return 0;
	const std::string path = acmi_path, cmd = path + ".cmd";
	if (g_viewer > 0 && g_cmdpath == cmd && viewer_running()) {
		append_word(cmd, "ANALYSE_SHOW");
		fprintf(stderr, "[livelab] %.3f analyse: the live window on %s is asked (ANALYSE_SHOW)\n", bob_live_wall(), acmi_path);
		return 1;
	}
	if (g_anviewer > 0 && g_anpath == path && pid_running(g_anviewer)) {
		append_word(cmd, "ANALYSE_SHOW");
		fprintf(stderr, "[livelab] %.3f analyse: window pid %d on %s is asked again (ANALYSE_SHOW)\n", bob_live_wall(), (int)g_anviewer, acmi_path);
		return 1;
	}
	std::vector<std::string> extra;
	extra.push_back("--analyse");
	extra.push_back("--title");
	extra.push_back("Replay Lab - fight analysis");
	if (spawn_ready()) {
		const pid_t was = lab_close_previous("the fight analysis window starts");
		if (was && was == g_viewer) g_viewer = 0;
	}
	pid_t pid = spawn_viewer(acmi_path, extra);
	if (!pid) { fprintf(stderr, "[livelab] analyse: no window for %s\n", acmi_path); return 0; }
	g_anviewer = pid; g_anpath = path;
	lab_record(pid);
	fprintf(stderr, "[livelab] %.3f analyse: window pid %d on %s (--analyse)\n", bob_live_wall(), (int)pid, acmi_path);
	return 1;
}

static void* g_padlock = 0;
extern "C" void bob_live_set_padlock(void* item) { g_padlock = item; }
extern "C" void* bob_live_padlock_item(void) { return g_padlock; }

extern "C" int bob_live_active(void) { return !g_cmdpath.empty() && viewer_running(); }

extern "C" void bob_live_cmd(const char* name) {
	if (g_cmdpath.empty() || !name || !*name) return;
	int fd = open(g_cmdpath.c_str(), O_WRONLY | O_CREAT | O_APPEND | O_NONBLOCK, 0644);
	if (fd < 0) return;
	char line[64];
	int n = snprintf(line, sizeof line, "%s\n", name);
	if (n > 0 && write(fd, line, (size_t)n) < 0) {  }
	close(fd);
	fprintf(stderr, "[livelab] %.3f key command %s\n", bob_live_wall(), name);
}


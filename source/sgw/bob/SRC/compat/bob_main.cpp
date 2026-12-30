// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#ifdef FF_LINUX

#ifndef _GNU_SOURCE
#define _GNU_SOURCE
#endif
#include <iostream>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <unistd.h>
#include <execinfo.h>
#include <signal.h>
#if !defined(__APPLE__)
#include <ucontext.h>
#endif
#include <sys/syscall.h>

static std::ios_base::Init __bob_iostream_init __attribute__((init_priority(101)));

extern "C" int bob_init_instance(void);
extern "C" int bob_run(void);
extern "C" int bob_video_smoketest(void);
extern "C" int bob_render_smoketest(void);
extern "C" int bob_input_smoketest(void);
extern "C" void bob_music_selftest(const char* path);

static void bob_crash_handler(int sig, siginfo_t* si, void* ucv)
{
	void* bt[48]; int n = backtrace(bt, 48);
	fprintf(stderr, "\n=== CRASH: signal %d (tid %ld) fault_addr=%p ===\n",
#if defined(__APPLE__)
		sig, (long)gettid(), si ? si->si_addr : (void*)0);
#else
		sig, (long)syscall(SYS_gettid), si ? si->si_addr : (void*)0);
#endif
#if defined(__i386__)
	if (ucv) {
		greg_t* r = ((ucontext_t*)ucv)->uc_mcontext.gregs;
		fprintf(stderr, "  eip=%08x eax=%08x ebx=%08x ecx=%08x edx=%08x esi=%08x edi=%08x ebp=%08x esp=%08x\n",
			(unsigned)r[REG_EIP],(unsigned)r[REG_EAX],(unsigned)r[REG_EBX],(unsigned)r[REG_ECX],
			(unsigned)r[REG_EDX],(unsigned)r[REG_ESI],(unsigned)r[REG_EDI],(unsigned)r[REG_EBP],(unsigned)r[REG_ESP]);
	}
#endif
	backtrace_symbols_fd(bt, n, 2);
	signal(sig, SIG_DFL); raise(sig);
}

static void bob_install_crash_handler(int sig)
{
	struct sigaction sa; memset(&sa, 0, sizeof(sa));
	sa.sa_sigaction = bob_crash_handler;
	sa.sa_flags = SA_SIGINFO | SA_RESTART;
	sigemptyset(&sa.sa_mask);
	sigaction(sig, &sa, 0);
}

static void bob_install_crash_handlers(void)
{
	if (getenv("BOB_NO_CRASH_BT")) return;
	{ void* prime[4]; (void)backtrace(prime, 4); }
	bob_install_crash_handler(SIGSEGV);
	bob_install_crash_handler(SIGABRT);
	bob_install_crash_handler(SIGBUS);
}

#if defined(__LP64__) && defined(__linux__)
#include <malloc.h>
#include <sys/mman.h>
static void bob_highheap_reserve()
{
	static unsigned long lo[512], hi[512];
	int n = 0;
	FILE* f = fopen("/proc/self/maps", "r");
	if (!f) return;
	char line[512];
	while (n < 512 && fgets(line, sizeof line, f))
		if (sscanf(line, "%lx-%lx", &lo[n], &hi[n]) == 2) n++;
	fclose(f);
	const unsigned long top = 0x100000000ul;
	unsigned long at = 0x10000ul, mb = 0; int ranges = 0;
	for (int i = 0; i <= n && at < top; i++) {
		unsigned long end = i < n ? lo[i] : top;
		if (end > top) end = top;
		if (end > at) {
			void* p = mmap((void*)at, end - at, PROT_NONE, MAP_PRIVATE | MAP_ANONYMOUS | MAP_NORESERVE | MAP_FIXED_NOREPLACE, -1, 0);
			if (p == (void*)at) { mb += (end - at) >> 20; ranges++; }
			else if (p != MAP_FAILED) munmap(p, end - at);
		}
		if (i < n && hi[i] > at) at = hi[i];
	}
	if (getenv("BOB_TRACE_LOWHEAP"))
		fprintf(stderr, "[highheap] reserved %lu MB below 4 GB in %d ranges; image at %p\n", mb, ranges, (void*)&bob_highheap_reserve);
}
__attribute__((constructor(101))) static void bob_lowheap_init()
{
	if (getenv("BOB_HIGHHEAP")) { bob_highheap_reserve(); return; }
	if (getenv("BOB_LOWHEAP_OFF")) return;
	mallopt(M_ARENA_MAX, 1);
	mallopt(M_MMAP_MAX, 0);
}
__attribute__((destructor)) static void bob_lowheap_report()
{
	if (getenv("BOB_TRACE_LOWHEAP"))
		fprintf(stderr, "[lowheap] brk top %p (%s 4 GB)\n", sbrk(0), (uintptr_t)sbrk(0) < 0x100000000ull ? "below" : "ABOVE");
}
#endif
#include <pthread.h>
static void* bob_smoke_timer(void*)
{
	usleep(2000000);
	fprintf(stderr, "smoke ok\n");
	fflush(NULL);
	_exit(0);
	return NULL;
}

extern "C" int bob_quit_code(void);
extern "C" int bob_ffb_selftest(const char* mode);
int main(int argc, char** argv)
{
	bob_install_crash_handlers();
	(void)argc; (void)argv;
	if (getenv("SGW_SMOKE")) setenv("SGW_OFF", "1", 0);
	fprintf(stderr,
		"Rowan's Battle of Britain - Linux native port\n"
		"  All %d source modules link.\n", 16);

	if (const char* fft = getenv("BOB_FF_TEST")) {
		const int rc = bob_ffb_selftest(fft);
		fflush(stdout); fflush(stderr);
		_exit(rc);
	}
	if (const char* mst = getenv("BOB_MUSIC_SELFTEST")) {
		bob_music_selftest(mst);
		_exit(0);
	}
	if (const char* bd = getenv("BOB_TRACE_BULLETDRAG")) {
		if (bd[0] == '1') { extern void bob_bulletdrag_selftest(); bob_bulletdrag_selftest(); exit(0); }
	}
	if (getenv("BOB_VID_SMOKETEST")) {
		fprintf(stderr, "  Video smoke test (SDL2 window + GL present)...\n");
		bob_video_smoketest();
		_exit(0);
	}
	if (getenv("BOB_RENDER_SMOKETEST")) {
		fprintf(stderr, "  Render smoke test (D3D7 device -> GL textured quad)...\n");
		bob_render_smoketest();
		_exit(0);
	}
	if (getenv("BOB_INPUT_SMOKETEST")) {
		fprintf(stderr, "  Input smoke test (DirectInput keyboard -> SDL)...\n");
		bob_input_smoketest();
		_exit(0);
	}

	if (!getenv("BOB_DRIVE_C")) {
		static char cwd[4096];
		if (getcwd(cwd, sizeof(cwd))) {
			char* hit = NULL; char* s = cwd;
			while ((s = strstr(s, "/drive_c")) != NULL) { hit = s; s += 8; }
			if (hit && (hit[8] == '/' || hit[8] == '\0')) {
				hit[8] = '\0';
				setenv("BOB_DRIVE_C", cwd, 1);
				fprintf(stderr, "  derived BOB_DRIVE_C=%s (from cwd)\n", cwd);
			}
		}
	}
	bool haveData = getenv("BOB_DRIVE_C") != NULL;
	bool forceRun = getenv("BOB_RUN_INIT") && getenv("BOB_RUN_INIT")[0] == '1';
	bool wantRun  = !getenv("BOB_NO_RUN") && (forceRun || haveData);

	if (wantRun) {
		if (!getenv("BOB_FRONTEND") && !getenv("BOB_BOOT_FRONTEND")) setenv("BOB_FRONTEND", "1", 0);
		{ extern int g_bob_start_hold;
		  const char* st = getenv("BOB_START");
		  if (st && *st && getenv("BOB_FRONTEND") && !getenv("BOB_BOOT_FRONTEND")) {
			g_bob_start_hold = 1;
			const char* old[] = { "BOB_CONFIGSCREEN", "BOB_LOAD_GO" };
			for (const char* o : old) if (getenv(o)) {
				fprintf(stderr, "  [start] BOB_START=%s: ignoring %s=%s\n", st, o, getenv(o));
				unsetenv(o);
			}
		  }
		  extern int g_bob_mp_hold;
		  const char* mr = getenv("BOB_MP_ROLE");
		  if ((!st || !*st) && mr && (!strcmp(mr, "host") || !strcmp(mr, "join")) && getenv("BOB_FRONTEND") && !getenv("BOB_BOOT_FRONTEND")
		      && !(getenv("BOB_AUTOCLICK") && *getenv("BOB_AUTOCLICK")) && !getenv("BOB_MP_SHOW_MENUS")) {
			g_bob_mp_hold = 1;
			fprintf(stderr, "  [mp-auto] role=%s: the title and the multiplayer menus are held off the window until the Ready Room\n", mr);
		  } }
		if (!getenv("BOB_OLE_DRAW")) setenv("BOB_OLE_DRAW", "1", 0);
		fprintf(stderr, "  Driving CMIGApp::InitInstance()...\n");
		int ok = bob_init_instance();
		fprintf(stderr, "  InitInstance() returned %d\n", ok);
		if (ok) {
			if (getenv("SGW_SMOKE")) {
				pthread_t t;
				if (pthread_create(&t, NULL, bob_smoke_timer, NULL) == 0) pthread_detach(t);
			}
			fprintf(stderr, "  Entering CMIGApp::Run()...\n");
			bob_run();
		}
		else if (getenv("SGW_SMOKE")) { fprintf(stderr, "smoke FAILED: InitInstance\n"); fflush(NULL); _exit(1); }
	} else {
		if (getenv("SGW_SMOKE")) { fprintf(stderr, "smoke FAILED: no game data\n"); fflush(NULL); _exit(1); }
		fprintf(stderr,
			"  Runtime bring-up: no game data found (set BOB_DRIVE_C or run from the install"
			" dir; BOB_NO_RUN forces this link-only safe default).\n");
	}

	fflush(NULL);
	_exit(bob_quit_code());
}

#endif

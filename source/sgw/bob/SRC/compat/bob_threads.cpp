// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#ifdef FF_LINUX

#include <pthread.h>
#include <errno.h>
#include <time.h>
#include <unistd.h>
#include <cstdlib>
#include <cstring>
#include <cstdio>
#include <execinfo.h>
#include <sched.h>
extern "C" int bob_replay_keep(const char*);
extern "C" void bob_acmi_end(void);

extern "C" void bob_trace_draw(const char* where)
{
	if (!getenv("BOB_TRACE_DRAW")) return;
	fprintf(stderr, "[draw] %s (tid=%lu)\n", where, (unsigned long)pthread_self());
	void* bt[32];
	int n = backtrace(bt, 32);
	backtrace_symbols_fd(bt, n, 2 );
	fflush(stderr);
}

typedef unsigned int (*bob_threadproc)(void*);

#define BOB_MAXDRAW 16
struct DrawReg { void* arg; pthread_t tid; volatile int active; };
static DrawReg g_draw[BOB_MAXDRAW];
static pthread_mutex_t g_drawlock = PTHREAD_MUTEX_INITIALIZER;

static int dt_register(void* arg, pthread_t tid) {
	pthread_mutex_lock(&g_drawlock);
	int slot = -1;
	for (int i=0;i<BOB_MAXDRAW;i++) if (!g_draw[i].arg || !g_draw[i].active) { slot=i; break; }
	if (slot < 0) slot = 0;
	g_draw[slot].arg=arg; g_draw[slot].tid=tid; g_draw[slot].active=1;
	pthread_mutex_unlock(&g_drawlock);
	return slot;
}
static void dt_done(int slot) {
	if (slot>=0 && slot<BOB_MAXDRAW) g_draw[slot].active=0;
}
extern "C" void bob_wait_drawthread_exit(void* arg) {
	pthread_t self = pthread_self();
	pthread_mutex_lock(&g_drawlock);
	DrawReg* r = NULL;
	for (int i=0;i<BOB_MAXDRAW;i++) if (g_draw[i].arg==arg && g_draw[i].active) { r=&g_draw[i]; break; }
	bool isself = (r && pthread_equal(r->tid, self));
	pthread_mutex_unlock(&g_drawlock);
	if (!r || isself) return;
	for (int guard=0; r->active; ++guard) {
		sched_yield();
		if (guard > 2000000) { fprintf(stderr,"[draw] wait_drawthread_exit: timeout (%p)\n", arg); fflush(stderr); break; }
	}
}

struct ThreadArg { bob_threadproc proc; void* arg; };
static void* thread_trampoline(void* p) {
	ThreadArg a = *(ThreadArg*)p; free(p);
	int dtslot = dt_register(a.arg, pthread_self());
	bob_trace_draw("thread_trampoline: ENTER (draw/worker thread start)");
	if (a.proc) a.proc(a.arg);
	bob_trace_draw("thread_trampoline: EXIT (thread returned -- e.g. drawloop saw D_CLOSE)");
	dt_done(dtslot);
	if (getenv("BOB_BOOT_FRONTEND")) {
		fprintf(stderr, "[draw] flight draw thread ended in boot-to-flight scaffold "
		                "(no menu to return to) -> clean exit\n");
		fflush(stderr);
		if (getenv("BOB_REPLAY_KEEP_DIR")) bob_replay_keep("replay.dat");
		bob_acmi_end();
		_exit(0);
	}
	return NULL;
}
extern "C" void bob_begin_thread(bob_threadproc proc, void* arg)
{
	if (!proc) return;
	ThreadArg* a = (ThreadArg*)malloc(sizeof(ThreadArg));
	a->proc = proc; a->arg = arg;
	pthread_t t;
	if (pthread_create(&t, NULL, thread_trampoline, a) == 0)
		pthread_detach(t);
	else
		free(a);
}

typedef void (*bob_timecb)(unsigned, unsigned, unsigned long, unsigned long, unsigned long);

struct Timer {
	bob_timecb    cb;
	unsigned long user;
	unsigned      delayMs;
	int           periodic;
	volatile int  kill;
	pthread_t     th;
	int           inUse;
};
#define BOB_MAX_TIMERS 32
static Timer g_timers[BOB_MAX_TIMERS];
static pthread_mutex_t g_timerLock = PTHREAD_MUTEX_INITIALIZER;

static void* timer_thread(void* p)
{
	Timer* t = (Timer*)p;
	const int legacy = getenv("BOB_TIMER_SLICES") != NULL;
	const int trace  = getenv("BOB_TRACE_TIMER") != NULL;
	struct timespec next; clock_gettime(CLOCK_MONOTONIC, &next);
	struct timespec t0 = next; long fired = 0;
	const long periodNs = (long)(t->delayMs ? t->delayMs : 1) * 1000000L;
	do {
		if (legacy) {
			unsigned remaining = t->delayMs ? t->delayMs : 1;
			while (remaining && !t->kill) {
				unsigned slice = remaining > 5 ? 5 : remaining;
				usleep(slice * 1000);
				remaining -= slice;
			}
		} else {
			next.tv_nsec += periodNs;
			while (next.tv_nsec >= 1000000000L) { next.tv_nsec -= 1000000000L; next.tv_sec++; }
			struct timespec now; clock_gettime(CLOCK_MONOTONIC, &now);
			long behindNs = (now.tv_sec - next.tv_sec) * 1000000000L + (now.tv_nsec - next.tv_nsec);
			if (behindNs > periodNs) next = now;
			else while (!t->kill &&
			            clock_nanosleep(CLOCK_MONOTONIC, TIMER_ABSTIME, &next, NULL) == EINTR) { }
		}
		if (t->kill) break;
		if (t->cb) t->cb((unsigned)(t - g_timers) + 1, 0, t->user, 0, 0);
		if (trace && ++fired % 250 == 0) {
			struct timespec now; clock_gettime(CLOCK_MONOTONIC, &now);
			double el = (now.tv_sec - t0.tv_sec) + (now.tv_nsec - t0.tv_nsec) / 1e9;
			fprintf(stderr, "[timer] id=%u fired=%ld in %.2fs -> %.3f ms/period (nominal %u) %s\n",
			        (unsigned)(t - g_timers) + 1, fired, el, 1000.0 * el / (double)fired,
			        t->delayMs, legacy ? "[legacy slices]" : "[absolute deadline]");
			fflush(stderr);
		}
	} while (t->periodic && !t->kill);
	pthread_mutex_lock(&g_timerLock);
	t->inUse = 0;
	pthread_mutex_unlock(&g_timerLock);
	return NULL;
}

extern "C" unsigned int bob_time_set_event(unsigned delayMs, unsigned ,
		bob_timecb cb, unsigned long user, unsigned fdwTimer)
{
	if (getenv("BOB_NO_TIMER")) return 1;
	pthread_mutex_lock(&g_timerLock);
	int slot = -1;
	for (int i = 0; i < BOB_MAX_TIMERS; i++) if (!g_timers[i].inUse) { slot = i; break; }
	if (slot < 0) { pthread_mutex_unlock(&g_timerLock); return 0; }
	Timer* t = &g_timers[slot];
	memset(t, 0, sizeof(*t));
	t->cb = cb; t->user = user; t->delayMs = delayMs;
	t->periodic = (fdwTimer & 1) ? 1 : 0;
	t->inUse = 1; t->kill = 0;
	if (pthread_create(&t->th, NULL, timer_thread, t) != 0) { t->inUse = 0; pthread_mutex_unlock(&g_timerLock); return 0; }
	pthread_detach(t->th);
	pthread_mutex_unlock(&g_timerLock);
	return (unsigned)slot + 1;
}

extern "C" unsigned int bob_time_kill_event(unsigned id)
{
	if (id == 0 || id > BOB_MAX_TIMERS) return 0;
	Timer* t = &g_timers[id - 1];
	t->kill = 1;
	return 0;
}

#endif

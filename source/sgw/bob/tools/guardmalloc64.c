// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#define _GNU_SOURCE
#include <dlfcn.h>
#include <errno.h>
#include <execinfo.h>
#include <pthread.h>
#include <signal.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sys/mman.h>
#include <time.h>
#include <unistd.h>
#define PG 4096ul
#define NF 8
#define NREC (1u << 22)
#define PAGEBITS 35
enum { NONE, LIVE, FREED };
typedef struct { uintptr_t user, map; size_t size, len; uint32_t state, next; void *af[NF], *ff[NF]; } Rec;
static Rec *pool; static uint32_t *pidx;
static uint32_t pool_top = 1, free_head = 0;
static void *(*r_malloc)(size_t), (*r_free)(void *), *(*r_calloc)(size_t, size_t), *(*r_realloc)(void *, size_t);
static void *(*r_memalign)(size_t, size_t); static int (*r_posix_memalign)(void **, size_t, size_t);
static int (*r_sigaction)(int, const struct sigaction *, struct sigaction *);
static size_t (*r_usable)(void *);
static struct sigaction user_segv;
static __thread int busy;
static volatile int active, ready;
static int g_max = 2048, g_after = 0, g_q = 30000;
static time_t t0;
static pthread_mutex_t mu = PTHREAD_MUTEX_INITIALIZER;
static uint32_t *ring; static int rhead, rcount;
static unsigned long n_guard, n_fail;
static char boot[1 << 20]; static size_t bootn;
static void frames(void **out) { void *b[NF + 1]; memset(b, 0, sizeof b); busy++; int n = backtrace(b, NF + 1); busy--; for (int i = 0; i < NF; i++) out[i] = i + 1 < n ? b[i + 1] : 0; }
static void init(void) {
  if (ready) return;
  static int in; if (in) return; in = 1; busy++;
  r_malloc = dlsym(RTLD_NEXT, "malloc"); r_free = dlsym(RTLD_NEXT, "free"); r_calloc = dlsym(RTLD_NEXT, "calloc"); r_realloc = dlsym(RTLD_NEXT, "realloc");
  r_memalign = dlsym(RTLD_NEXT, "memalign"); r_posix_memalign = dlsym(RTLD_NEXT, "posix_memalign");
  r_sigaction = dlsym(RTLD_NEXT, "sigaction"); r_usable = dlsym(RTLD_NEXT, "malloc_usable_size");
  const char *e; if ((e = getenv("GUARD_MAX"))) g_max = atoi(e); if ((e = getenv("GUARD_AFTER_S"))) g_after = atoi(e); if ((e = getenv("GUARD_Q"))) g_q = atoi(e);
  pool = mmap(0, sizeof(Rec) * (size_t)NREC, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS | MAP_NORESERVE, -1, 0);
  pidx = mmap(0, sizeof(uint32_t) << PAGEBITS, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS | MAP_NORESERVE, -1, 0);
  ring = mmap(0, (size_t)g_q * 4, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
  if (pool == MAP_FAILED || pidx == MAP_FAILED || ring == MAP_FAILED) { dprintf(2, "[guard] table mmap failed, guard off\n"); pool = 0; pidx = 0; }
  void *b[4]; backtrace(b, 4); t0 = time(0); busy--; ready = 1;
}
static int want(size_t n) {
  if (!ready || !pool || busy || n == 0 || n > (size_t)g_max) return 0;
  if (!active) { if (time(0) - t0 < g_after) return 0; active = 1; dprintf(2, "[guard] active: max=%d quarantine=%d\n", g_max, g_q); }
  return 1;
}
static uint32_t page(uintptr_t a) { return (uint32_t)((a >> 12) & ((1ul << PAGEBITS) - 1)); }
static uint32_t rec_new(void) { uint32_t i; if (free_head) { i = free_head; free_head = pool[i].next; } else if (pool_top < NREC) i = pool_top++; else i = 0; return i; }
static void *galloc(size_t n) {
  size_t body = (n + PG - 1) & ~(PG - 1), len = body + PG;
  char *m = mmap(0, len, PROT_READ | PROT_WRITE, MAP_PRIVATE | MAP_ANONYMOUS, -1, 0);
  if (m == MAP_FAILED) { if (!__sync_fetch_and_add(&n_fail, 1)) dprintf(2, "[guard] mmap failed errno=%d after %lu blocks\n", errno, n_guard); return 0; }
  if (mprotect(m + body, PG, PROT_NONE)) { munmap(m, len); __sync_fetch_and_add(&n_fail, 1); return 0; }
  char *u = m + body - ((n + 15) & ~15ul);
  pthread_mutex_lock(&mu); uint32_t i = rec_new(); pthread_mutex_unlock(&mu);
  if (!i) { munmap(m, len); __sync_fetch_and_add(&n_fail, 1); return 0; }
  Rec *r = &pool[i]; r->user = (uintptr_t)u; r->size = n; r->map = (uintptr_t)m; r->len = len; frames(r->af); memset(r->ff, 0, sizeof r->ff);
  __atomic_store_n(&r->state, LIVE, __ATOMIC_RELEASE);
  __atomic_store_n(&pidx[page((uintptr_t)u)], i, __ATOMIC_RELEASE);
  __sync_fetch_and_add(&n_guard, 1);
  return u;
}
static Rec *rec_of(void *p) { if (!pidx) return 0; uint32_t i = __atomic_load_n(&pidx[page((uintptr_t)p)], __ATOMIC_ACQUIRE); if (!i) return 0; Rec *r = &pool[i]; return r->user == (uintptr_t)p && r->state != NONE ? r : 0; }
static void show(const char *what, void **f) { dprintf(2, "[guard]   %s:", what); for (int i = 0; i < NF && f[i]; i++) dprintf(2, " %p", f[i]); dprintf(2, "\n"); }
void *malloc(size_t n) { if (!ready) { init(); if (!ready) { void *p = boot + bootn; bootn += (n + 15) & ~15ul; return p; } } if (want(n)) { void *p = galloc(n); if (p) return p; } return r_malloc(n); }
void free(void *p) {
  if (!p || ((char *)p >= boot && (char *)p < boot + sizeof boot)) return;
  if (!ready) init();
  Rec *r = rec_of(p);
  if (!r) {
    if (pidx) { uint32_t i = pidx[page((uintptr_t)p)]; if (i && pool[i].state != NONE && (uintptr_t)p >= pool[i].map && (uintptr_t)p < pool[i].map + pool[i].len) {
      void *f[NF]; frames(f); dprintf(2, "[guard] BAD FREE p=%p inside block user=%#lx size=%zu state=%u\n", p, (unsigned long)pool[i].user, pool[i].size, pool[i].state); show("alloc", pool[i].af); show("free", f); abort(); } }
    r_free(p); return;
  }
  if (r->state == FREED) { void *f[NF]; frames(f); dprintf(2, "[guard] DOUBLE FREE user=%p size=%zu\n", p, r->size); show("alloc", r->af); show("free1", r->ff); show("free2", f); abort(); }
  frames(r->ff); mprotect((void *)r->map, r->len, PROT_NONE); r->state = FREED;
  uint32_t me = (uint32_t)(r - pool), evict = 0;
  pthread_mutex_lock(&mu);
  if (rcount == g_q) { evict = ring[rhead]; ring[rhead] = me; rhead = (rhead + 1) % g_q; } else ring[(rhead + rcount++) % g_q] = me;
  if (evict) { Rec *o = &pool[evict]; uintptr_t m = o->map; size_t l = o->len; if (pidx[page(o->user)] == evict) pidx[page(o->user)] = 0; o->state = NONE; o->user = 0; munmap((void *)m, l); o->next = free_head; free_head = evict; }
  pthread_mutex_unlock(&mu);
}
void *calloc(size_t a, size_t b) { size_t n = a * b; if (!ready) { init(); if (!ready) { void *p = boot + bootn; bootn += (n + 15) & ~15ul; memset(p, 0, n); return p; } } if (want(n)) { void *p = galloc(n); if (p) return p; } return r_calloc(a, b); }
void *realloc(void *p, size_t n) {
  if (!p) return malloc(n);
  if (!ready) init();
  if ((char *)p >= boot && (char *)p < boot + sizeof boot) { void *q = malloc(n); if (q) memcpy(q, p, n); return q; }
  Rec *r = rec_of(p);
  if (!r) return r_realloc(p, n);
  if (r->state == FREED) { void *f[NF]; frames(f); dprintf(2, "[guard] REALLOC AFTER FREE user=%p\n", p); show("alloc", r->af); show("free", r->ff); show("realloc", f); abort(); }
  void *q = malloc(n); if (q) { memcpy(q, p, r->size < n ? r->size : n); free(p); } return q;
}
size_t malloc_usable_size(void *p) { if (!ready) init(); Rec *r = p ? rec_of(p) : 0; return r ? r->size : (p ? r_usable(p) : 0); }
static Rec *find(uintptr_t a) {
  if (!pidx) return 0;
  for (uintptr_t k = 0; k < 64; k++) { uint32_t i = pidx[page(a) - k]; if (!i) continue; Rec *r = &pool[i]; if (r->state != NONE && a >= r->map && a < r->map + r->len) return r; }
  return 0;
}
static void h_segv(int s, siginfo_t *si, void *uc) {
  uintptr_t a = (uintptr_t)si->si_addr; Rec *r = find(a);
  if (r) { const char *k = r->state == FREED ? "USE AFTER FREE" : a >= r->user + r->size ? "OVERFLOW" : "UNDERFLOW"; dprintf(2, "[guard] %s addr=%p user=%#lx size=%zu off=%ld tid=%ld\n", k, (void *)a, (unsigned long)r->user, r->size, (long)(a - r->user), (long)gettid()); show("alloc", r->af); if (r->state == FREED) show("free", r->ff);
    void *b[24]; busy++; int n = backtrace(b, 24); busy--; dprintf(2, "[guard]   at:"); for (int i = 0; i < n; i++) dprintf(2, " %p", b[i]); dprintf(2, "\n"); }
  else dprintf(2, "[guard] fault addr=%p not in a guarded block\n", (void *)a);
  if (user_segv.sa_flags & SA_SIGINFO) user_segv.sa_sigaction(s, si, uc); else if (user_segv.sa_handler != SIG_DFL && user_segv.sa_handler != SIG_IGN) user_segv.sa_handler(s);
  signal(s, SIG_DFL); raise(s);
}
int sigaction(int s, const struct sigaction *a, struct sigaction *o) {
  if (!ready) init();
  if (s == SIGSEGV && a && a->sa_handler != SIG_DFL && a->sa_handler != SIG_IGN) { user_segv = *a; struct sigaction n = *a; n.sa_sigaction = h_segv; n.sa_flags |= SA_SIGINFO; return r_sigaction(s, &n, o); }
  return r_sigaction(s, a, o);
}
__attribute__((destructor)) static void bye(void) { dprintf(2, "[guard] end: blocks=%lu failures=%lu\n", n_guard, n_fail); }

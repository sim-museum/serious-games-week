// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#ifndef PORT_SYSHEADERS_H
#define PORT_SYSHEADERS_H
#pragma pack(push)
#pragma pack()
#if defined(_WIN32)
#define PORT_SYSHDR_PHASE 1
#ifndef APIENTRY
#define APIENTRY __stdcall
#endif
#ifndef WINGDIAPI
#define WINGDIAPI __declspec(dllimport)
#endif
#include <ctype.h>
#include <dirent.h>
#include <errno.h>
#include <fcntl.h>
#include <fenv.h>
#include <io.h>
#include <limits.h>
#include <malloc.h>
#include <math.h>
#include <memory.h>
#include <process.h>
#include <pthread.h>
#include <sched.h>
#include <signal.h>
#include <stdarg.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <strings.h>
#include <time.h>
#include <unistd.h>
#include <wchar.h>
#include <direct.h>
#include <sys/types.h>
#include <sys/stat.h>
#include <sys/time.h>
#include "port_win.h"
#include <SDL.h>
static inline const char* port_self_exe(void) { return port_win_self_exe(); }
#else
#include <ctype.h>
#include <dirent.h>
#include <dlfcn.h>
#include <errno.h>
#include <fcntl.h>
#include <fenv.h>
#include <fnmatch.h>
#include <limits.h>
#if defined(__APPLE__)
#include <malloc/malloc.h>
#else
#include <malloc.h>
#endif
#include <math.h>
#include <memory.h>
#include <pthread.h>
#include <sched.h>
#include <signal.h>
#include <stdarg.h>
#include <stddef.h>
#include <stdint.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <strings.h>
#include <time.h>
#include <unistd.h>
#include <wchar.h>
#include <sys/types.h>
#include <sys/stat.h>
#include <sys/time.h>
#include <sys/mman.h>
#include <sys/ioctl.h>
#include <sys/select.h>
#include <sys/socket.h>
#include <sys/syscall.h>
#include <netinet/in.h>
#include <netinet/tcp.h>
#include <arpa/inet.h>
#include <netdb.h>
#include <ifaddrs.h>
#include <net/if.h>
#if defined(__linux__)
#include <execinfo.h>
#include <ucontext.h>
#endif
#if defined(__APPLE__)
#include <execinfo.h>
#include <mach-o/dyld.h>
static inline int port_pthread_create(pthread_t* t, const pthread_attr_t* a, void* (*fn)(void*), void* arg) {
	if (a) return pthread_create(t, a, fn, arg);
	pthread_attr_t at; pthread_attr_init(&at); pthread_attr_setstacksize(&at, (size_t)8 << 20);
	int r = pthread_create(t, &at, fn, arg); pthread_attr_destroy(&at); return r;
}
#define pthread_create port_pthread_create
static inline pid_t port_gettid(void) { uint64_t id = 0; pthread_threadid_np(NULL, &id); return (pid_t)id; }
#define gettid port_gettid
#ifndef TIMER_ABSTIME
#define TIMER_ABSTIME 1
#endif
static inline int port_clock_nanosleep(clockid_t clk, int flags, const struct timespec* t, struct timespec* rem) {
	struct timespec d = *t;
	if (flags & TIMER_ABSTIME) {
		struct timespec now; clock_gettime(clk, &now);
		d.tv_sec = t->tv_sec - now.tv_sec; d.tv_nsec = t->tv_nsec - now.tv_nsec;
		if (d.tv_nsec < 0) { d.tv_sec--; d.tv_nsec += 1000000000L; }
		if (d.tv_sec < 0) return 0;
	}
	return nanosleep(&d, rem) == 0 ? 0 : errno;
}
#define clock_nanosleep port_clock_nanosleep
static inline int port_feenableexcept(int e) { (void)e; return -1; }
#define feenableexcept port_feenableexcept
#endif
static inline const char* port_self_exe(void) {
#if defined(__APPLE__)
	static char p[4096] = "";
	if (!p[0]) { uint32_t n = sizeof p; if (_NSGetExecutablePath(p, &n) != 0) p[0] = 0; }
	return p;
#else
	return "/proc/self/exe";
#endif
}
#endif

#ifdef __cplusplus
#include <algorithm>
#include <array>
#include <atomic>
#include <bitset>
#include <cctype>
#include <chrono>
#include <climits>
#include <cmath>
#include <complex>
#include <cstdarg>
#include <cstddef>
#include <cstdint>
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <cxxabi.h>
#include <deque>
#include <exception>
#include <fstream>
#include <functional>
#include <iomanip>
#include <iostream>
#include <iterator>
#include <limits>
#include <list>
#include <map>
#include <memory>
#include <mutex>
#include <new>
#include <numeric>
#include <queue>
#include <random>
#include <regex>
#include <set>
#include <sstream>
#include <stack>
#include <stdexcept>
#include <string>
#include <thread>
#include <tuple>
#include <typeinfo>
#include <unordered_map>
#include <unordered_set>
#include <utility>
#include <valarray>
#include <vector>
#endif
#if defined(_WIN32)
#include "port_win_macros.h"
#endif
#undef PORT_SYSHDR_PHASE

#pragma pack(pop)

#if UINTPTR_MAX > 0xffffffffu
#ifdef __cplusplus
uint32_t port_ptr2h(const void* p);
void*    port_h2ptr(uint32_t h);
#endif
#define PORT_P2H(p)     port_ptr2h((const void*)(p))
#define PORT_H2P(T, h)  ((T)port_h2ptr((uint32_t)(h)))
#else
#define PORT_P2H(p)     ((uint32_t)(uintptr_t)(p))
#define PORT_H2P(T, h)  ((T)(uintptr_t)(h))
#endif
#if defined(_WIN32)
#define PORT_EXE_SUFFIX ".exe"
#else
#define PORT_EXE_SUFFIX ""
#endif
#endif

// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#ifndef _WIN32_WINNT
#define _WIN32_WINNT 0x0A00
#endif
#define WIN32_LEAN_AND_MEAN
#include <winsock2.h>
#include <ws2tcpip.h>
#include <mstcpip.h>
#ifndef SIO_UDP_CONNRESET
#define SIO_UDP_CONNRESET _WSAIOW(IOC_VENDOR, 12)
#endif
#include <windows.h>
#include <iphlpapi.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <stdarg.h>
#include <errno.h>
#include <ctype.h>
#include <signal.h>
#include <stdint.h>
#include <time.h>
#include <pthread_time.h>
#include <mmsystem.h>

extern "C" {
int  _close(int);
intptr_t _get_osfhandle(int);
int  _open_osfhandle(intptr_t, int);
int  _pipe(int*, unsigned, int);
int  _commit(int);
}

extern "C" int _set_fmode(int);
__attribute__((constructor(101))) static void port_win_binary_files(void) { _set_fmode(0x8000 ); }

__attribute__((constructor(101))) static void port_win_timer_period(void) { timeBeginPeriod(1); }
extern "C" int port_clock_nanosleep(clockid_t clk, int flags, const struct timespec* t, struct timespec* rem) {
	struct timespec d = *t;
	if (flags & TIMER_ABSTIME) {
		struct timespec now; clock_gettime(clk, &now);
		d.tv_sec = t->tv_sec - now.tv_sec; d.tv_nsec = t->tv_nsec - now.tv_nsec;
		if (d.tv_nsec < 0) { d.tv_sec--; d.tv_nsec += 1000000000L; }
		if (d.tv_sec < 0) return 0;
	}
	if (rem) { rem->tv_sec = 0; rem->tv_nsec = 0; }
	const long long ns = (long long)d.tv_sec * 1000000000LL + d.tv_nsec;
	if (ns <= 0) return 0;
	static __thread HANDLE tm = NULL;
	if (!tm) {
		tm = CreateWaitableTimerExW(NULL, NULL, 0x00000002 , TIMER_ALL_ACCESS);
		if (!tm) tm = CreateWaitableTimerExW(NULL, NULL, 0, TIMER_ALL_ACCESS);
	}
	LARGE_INTEGER due; due.QuadPart = -(ns / 100 > 0 ? ns / 100 : 1);
	if (tm && SetWaitableTimer(tm, &due, 0, NULL, NULL, FALSE)) WaitForSingleObject(tm, INFINITE);
	else Sleep((DWORD)((ns + 999999) / 1000000));
	return 0;
}

static CRITICAL_SECTION g_lock;
static bool g_lock_ready = false;
static void lock_init() { static LONG once = 0; if (InterlockedCompareExchange(&once, 1, 0) == 0) { InitializeCriticalSection(&g_lock); g_lock_ready = true; } while (!g_lock_ready) Sleep(0); }

static void wsa_start() {
	static LONG done = 0;
	if (InterlockedCompareExchange(&done, 1, 0) == 0) { WSADATA d; WSAStartup(MAKEWORD(2, 2), &d); }
}
enum { MAXS = 256 };
static SOCKET g_sock[MAXS]; static int g_nb[MAXS]; static int g_ns = 0;
static int reg_find(int fd) { for (int i = 0; i < g_ns; i++) if ((int)g_sock[i] == fd) return i; return -1; }
static void reg_add(SOCKET s) {
	lock_init(); EnterCriticalSection(&g_lock);
	if (reg_find((int)s) < 0 && g_ns < MAXS) { g_sock[g_ns] = s; g_nb[g_ns] = 0; g_ns++; }
	LeaveCriticalSection(&g_lock);
}
static bool reg_del(int fd) {
	lock_init(); EnterCriticalSection(&g_lock);
	int i = reg_find(fd); if (i >= 0) { g_sock[i] = g_sock[g_ns - 1]; g_nb[i] = g_nb[g_ns - 1]; g_ns--; }
	LeaveCriticalSection(&g_lock); return i >= 0;
}
static int reg_nb(int fd) { lock_init(); EnterCriticalSection(&g_lock); int i = reg_find(fd); int r = i >= 0 ? g_nb[i] : 0; LeaveCriticalSection(&g_lock); return r; }
static void reg_setnb(int fd, int nb) { lock_init(); EnterCriticalSection(&g_lock); int i = reg_find(fd); if (i >= 0) g_nb[i] = nb; LeaveCriticalSection(&g_lock); }

static int wsa_errno(int w) {
	switch (w) {
	case WSAEWOULDBLOCK: return EAGAIN;
	case WSAEINPROGRESS: case WSAEALREADY: return EINPROGRESS;
	case WSAEINTR: return EINTR;
	case WSAEBADF: case WSAENOTSOCK: return EBADF;
	case WSAEACCES: return EACCES;
	case WSAEFAULT: return EFAULT;
	case WSAEINVAL: return EINVAL;
	case WSAEMFILE: return EMFILE;
	case WSAEMSGSIZE: return EMSGSIZE;
	case WSAEADDRINUSE: return EADDRINUSE;
	case WSAEADDRNOTAVAIL: return EADDRNOTAVAIL;
	case WSAENETDOWN: return ENETDOWN;
	case WSAENETUNREACH: return ENETUNREACH;
	case WSAECONNABORTED: return ECONNABORTED;
	case WSAECONNRESET: return ECONNRESET;
	case WSAENOBUFS: return ENOBUFS;
	case WSAEISCONN: return EISCONN;
	case WSAENOTCONN: return ENOTCONN;
	case WSAETIMEDOUT: return ETIMEDOUT;
	case WSAECONNREFUSED: return ECONNREFUSED;
	case WSAEHOSTUNREACH: return EHOSTUNREACH;
	case WSAEAFNOSUPPORT: return EAFNOSUPPORT;
	default: return EIO;
	}
}
static int fail_wsa() { errno = wsa_errno(WSAGetLastError()); return -1; }
#define S(fd) ((SOCKET)(uintptr_t)(unsigned)(fd))

extern "C" {

int port_is_socket(int fd) { lock_init(); EnterCriticalSection(&g_lock); int r = reg_find(fd) >= 0; LeaveCriticalSection(&g_lock); return r; }

int close(int fd) {
	if (reg_del(fd)) return closesocket(S(fd)) == 0 ? 0 : fail_wsa();
	return _close(fd);
}

int port_socket(int domain, int type, int protocol) {
	wsa_start();
	const int nb = (type & 0x40000000) != 0; type &= ~(0x40000000 | 0x20000000);
	SOCKET s = WSASocketW(domain, type, protocol, NULL, 0, WSA_FLAG_NO_HANDLE_INHERIT);
	if (s == INVALID_SOCKET) return fail_wsa();
	if ((uint64_t)s > 0x7fffffff) { closesocket(s); errno = EMFILE; return -1; }
	if (type == SOCK_DGRAM) {
		BOOL off = FALSE; DWORD n = 0;
		WSAIoctl(s, SIO_UDP_CONNRESET, &off, sizeof off, NULL, 0, &n, NULL, NULL);
	}
	reg_add(s);
	if (nb) { u_long one = 1; ioctlsocket(s, FIONBIO, &one); reg_setnb((int)s, 1); }
	return (int)s;
}
int port_bind(int fd, const sockaddr* a, int n) { return bind(S(fd), a, n) == 0 ? 0 : fail_wsa(); }
int port_listen(int fd, int b) { return listen(S(fd), b) == 0 ? 0 : fail_wsa(); }
int port_accept(int fd, sockaddr* a, int* n) {
	SOCKET s = accept(S(fd), a, n);
	if (s == INVALID_SOCKET) return fail_wsa();
	reg_add(s);
	u_long zero = 0; ioctlsocket(s, FIONBIO, &zero);
	return (int)s;
}
int port_connect(int fd, const sockaddr* a, int n) {
	if (connect(S(fd), a, n) == 0) return 0;
	int w = WSAGetLastError();
	errno = (w == WSAEWOULDBLOCK) ? EINPROGRESS : wsa_errno(w); return -1;
}
static bool readable_now(int fd) {
	WSAPOLLFD p; p.fd = S(fd); p.events = POLLRDNORM; p.revents = 0;
	return WSAPoll(&p, 1, 0) > 0;
}
ssize_t port_send(int fd, const void* b, size_t n, int flags) {
	int r = send(S(fd), (const char*)b, (int)n, flags & (MSG_OOB));
	return r == SOCKET_ERROR ? fail_wsa() : r;
}
ssize_t port_recv(int fd, void* b, size_t n, int flags) {
	if ((flags & 0x40000000) && !reg_nb(fd) && !readable_now(fd)) { errno = EAGAIN; return -1; }
	int r = recv(S(fd), (char*)b, (int)n, flags & (MSG_OOB | MSG_PEEK | MSG_WAITALL));
	if (r == SOCKET_ERROR) { if (WSAGetLastError() == WSAEMSGSIZE) return (ssize_t)n; return fail_wsa(); }
	return r;
}
ssize_t port_sendto(int fd, const void* b, size_t n, int flags, const sockaddr* a, int an) {
	int r = sendto(S(fd), (const char*)b, (int)n, flags & MSG_OOB, a, an);
	return r == SOCKET_ERROR ? fail_wsa() : r;
}
ssize_t port_recvfrom(int fd, void* b, size_t n, int flags, sockaddr* a, int* an) {
	if ((flags & 0x40000000) && !reg_nb(fd) && !readable_now(fd)) { errno = EAGAIN; return -1; }
	int r = recvfrom(S(fd), (char*)b, (int)n, flags & (MSG_OOB | MSG_PEEK), a, an);
	if (r == SOCKET_ERROR) { if (WSAGetLastError() == WSAEMSGSIZE) return (ssize_t)n; return fail_wsa(); }
	return r;
}
int port_setsockopt(int fd, int level, int name, const void* v, int n) {
	if (level == SOL_SOCKET && (name == SO_RCVTIMEO || name == SO_SNDTIMEO) && n == (int)(2 * sizeof(long))) {
		const long* tv = (const long*)v; DWORD ms = (DWORD)(tv[0] * 1000 + tv[1] / 1000);
		return setsockopt(S(fd), level, name, (const char*)&ms, sizeof ms) == 0 ? 0 : fail_wsa();
	}
	if (level == SOL_SOCKET && name == SO_REUSEADDR && n == sizeof(int) && *(const int*)v == 0) return 0;
	return setsockopt(S(fd), level, name, (const char*)v, n) == 0 ? 0 : fail_wsa();
}
int port_getsockopt(int fd, int level, int name, void* v, int* n) {
	if (getsockopt(S(fd), level, name, (char*)v, n) != 0) return fail_wsa();
	if (level == SOL_SOCKET && name == SO_ERROR && *n >= (int)sizeof(int)) *(int*)v = *(int*)v ? wsa_errno(*(int*)v) : 0;
	return 0;
}
int port_getsockname(int fd, sockaddr* a, int* n) { return getsockname(S(fd), a, n) == 0 ? 0 : fail_wsa(); }
int port_getpeername(int fd, sockaddr* a, int* n) { return getpeername(S(fd), a, n) == 0 ? 0 : fail_wsa(); }
int port_shutdown(int fd, int how) { return shutdown(S(fd), how) == 0 ? 0 : fail_wsa(); }
int port_gethostname(char* name, size_t n) { wsa_start(); return gethostname(name, (int)n) == 0 ? 0 : fail_wsa(); }
int port_getaddrinfo(const char* node, const char* service, const addrinfo* hints, addrinfo** res) {
	wsa_start(); return getaddrinfo(node, service, hints, res);
}
void port_freeaddrinfo(addrinfo* ai) { freeaddrinfo(ai); }
const char* port_gai_strerror(int e) { static char b[64]; snprintf(b, sizeof b, "name lookup error %d", e); return b; }
unsigned long port_inet_addr(const char* s) { in_addr a; return inet_pton(AF_INET, s, &a) == 1 ? a.s_addr : INADDR_NONE; }
char* port_inet_ntoa(in_addr a) {
	static __thread char b[24]; const unsigned char* p = (const unsigned char*)&a.s_addr;
	snprintf(b, sizeof b, "%u.%u.%u.%u", p[0], p[1], p[2], p[3]); return b;
}
int port_inet_pton(int af, const char* s, void* d) { wsa_start(); return inet_pton(af, s, d); }
const char* port_inet_ntop(int af, const void* s, char* d, int n) { wsa_start(); return inet_ntop(af, s, d, (size_t)n); }

struct port_pollfd { int fd; short events; short revents; };
int poll(port_pollfd* fds, unsigned long n, int timeout_ms) {
	const DWORD t0 = GetTickCount();
	for (;;) {
		int ready = 0;
		for (unsigned long i = 0; i < n; i++) {
			fds[i].revents = 0;
			if (fds[i].fd < 0) continue;
			if (port_is_socket(fds[i].fd)) {
				WSAPOLLFD p; p.fd = S(fds[i].fd); p.events = fds[i].events & (POLLRDNORM | POLLRDBAND | POLLWRNORM | POLLPRI); p.revents = 0;
				if (WSAPoll(&p, 1, 0) > 0) fds[i].revents = p.revents;
			} else {
				HANDLE h = (HANDLE)_get_osfhandle(fds[i].fd);
				if (h == INVALID_HANDLE_VALUE) { fds[i].revents = POLLNVAL; }
				else if (GetFileType(h) == FILE_TYPE_PIPE) {
					DWORD avail = 0;
					if (!PeekNamedPipe(h, NULL, 0, NULL, &avail, NULL)) fds[i].revents = POLLHUP;
					else if (avail && (fds[i].events & (POLLRDNORM | POLLRDBAND))) fds[i].revents = POLLRDNORM;
					else if (fds[i].events & POLLWRNORM) fds[i].revents = POLLWRNORM;
				} else fds[i].revents = fds[i].events & (POLLRDNORM | POLLRDBAND | POLLWRNORM);
			}
			if (fds[i].revents) ready++;
		}
		if (ready || timeout_ms == 0) return ready;
		if (timeout_ms > 0 && (int)(GetTickCount() - t0) >= timeout_ms) return 0;
		Sleep(1);
	}
}

struct port_ifaddrs {
	port_ifaddrs* ifa_next; char* ifa_name; unsigned int ifa_flags;
	sockaddr* ifa_addr; sockaddr* ifa_netmask; sockaddr* ifa_broadaddr; void* ifa_data;
};
struct ifa_blk { port_ifaddrs ifa; sockaddr_in addr, mask, bcast; char name[64]; };
int getifaddrs(port_ifaddrs** out) {
	*out = NULL; ULONG len = 16384; IP_ADAPTER_ADDRESSES* aa = NULL;
	for (int tries = 0; tries < 3; tries++) {
		aa = (IP_ADAPTER_ADDRESSES*)malloc(len);
		ULONG r = GetAdaptersAddresses(AF_INET, GAA_FLAG_SKIP_ANYCAST | GAA_FLAG_SKIP_MULTICAST | GAA_FLAG_SKIP_DNS_SERVER, NULL, aa, &len);
		if (r == NO_ERROR) break;
		free(aa); aa = NULL;
		if (r != ERROR_BUFFER_OVERFLOW) { errno = EIO; return -1; }
	}
	if (!aa) { errno = ENOMEM; return -1; }
	port_ifaddrs* head = NULL; port_ifaddrs** tail = &head;
	for (IP_ADAPTER_ADDRESSES* a = aa; a; a = a->Next) {
		if (a->OperStatus != IfOperStatusUp) continue;
		for (IP_ADAPTER_UNICAST_ADDRESS* u = a->FirstUnicastAddress; u; u = u->Next) {
			if (u->Address.lpSockaddr->sa_family != AF_INET) continue;
			ifa_blk* b = (ifa_blk*)calloc(1, sizeof *b);
			b->addr = *(sockaddr_in*)u->Address.lpSockaddr;
			const ULONG bits = u->OnLinkPrefixLength > 32 ? 32 : u->OnLinkPrefixLength;
			const uint32_t m = bits ? htonl(0xffffffffu << (32 - bits)) : 0;
			b->mask.sin_family = AF_INET; b->mask.sin_addr.s_addr = m;
			b->bcast.sin_family = AF_INET; b->bcast.sin_addr.s_addr = (b->addr.sin_addr.s_addr & m) | ~m;
			snprintf(b->name, sizeof b->name, "%s", a->AdapterName);
			b->ifa.ifa_name = b->name; b->ifa.ifa_addr = (sockaddr*)&b->addr; b->ifa.ifa_netmask = (sockaddr*)&b->mask;
			b->ifa.ifa_flags = 0x1 | 0x40 | (a->IfType == IF_TYPE_SOFTWARE_LOOPBACK ? 0x8 : 0x2 | 0x1000);
			if (a->IfType != IF_TYPE_SOFTWARE_LOOPBACK) b->ifa.ifa_broadaddr = (sockaddr*)&b->bcast;
			*tail = &b->ifa; tail = &b->ifa.ifa_next;
		}
	}
	free(aa); *out = head; return 0;
}
void freeifaddrs(port_ifaddrs* p) { while (p) { port_ifaddrs* n = p->ifa_next; free(p); p = n; } }

int fcntl(int fd, int cmd, ...) {
	va_list ap; va_start(ap, cmd); long arg = va_arg(ap, long); va_end(ap);
	const int O_NB = 0x40000;
	if (cmd == 3 ) return port_is_socket(fd) && reg_nb(fd) ? O_NB | 2 : 2;
	if (cmd == 4 ) {
		if (!port_is_socket(fd)) return 0;
		u_long nb = (arg & O_NB) ? 1 : 0;
		if (ioctlsocket(S(fd), FIONBIO, &nb) != 0) return fail_wsa();
		reg_setnb(fd, (int)nb); return 0;
	}
	return 0;
}
static ssize_t rw_at(int fd, void* buf, size_t n, int64_t off, bool wr) {
	HANDLE h = (HANDLE)_get_osfhandle(fd);
	if (h == INVALID_HANDLE_VALUE) { errno = EBADF; return -1; }
	OVERLAPPED o; memset(&o, 0, sizeof o); o.Offset = (DWORD)(uint64_t)off; o.OffsetHigh = (DWORD)((uint64_t)off >> 32);
	DWORD got = 0; BOOL ok = wr ? WriteFile(h, buf, (DWORD)n, &got, &o) : ReadFile(h, buf, (DWORD)n, &got, &o);
	if (!ok) { if (GetLastError() == ERROR_HANDLE_EOF) return 0; errno = EIO; return -1; }
	return (ssize_t)got;
}
ssize_t pread(int fd, void* buf, size_t n, int64_t off) { return rw_at(fd, buf, n, off, false); }
ssize_t pwrite(int fd, const void* buf, size_t n, int64_t off) { return rw_at(fd, (void*)buf, n, off, true); }
int fsync(int fd) { return _commit(fd); }
char* realpath(const char* path, char* resolved) {
	char b[MAX_PATH * 4];
	DWORD n = GetFullPathNameA(path, sizeof b, b, NULL);
	if (!n || n >= sizeof b) { errno = ENAMETOOLONG; return NULL; }
	if (GetFileAttributesA(b) == INVALID_FILE_ATTRIBUTES) { errno = ENOENT; return NULL; }
	for (char* p = b; *p; p++) if (*p == '\\') *p = '/';
	if (!resolved) return _strdup(b);
	strcpy(resolved, b); return resolved;
}
ssize_t readlink(const char*, char*, size_t) { errno = EINVAL; return -1; }
int symlink(const char*, const char*) { errno = EPERM; return -1; }
int setenv(const char* name, const char* value, int overwrite) {
	if (!overwrite && getenv(name)) return 0;
	return _putenv_s(name, value ? value : "") == 0 ? 0 : -1;
}
int unsetenv(const char* name) { return _putenv_s(name, "") == 0 ? 0 : -1; }
struct port_statvfs { unsigned long f_bsize, f_frsize; uint64_t f_blocks, f_bfree, f_bavail; };
int statvfs(const char* path, port_statvfs* st) {
	ULARGE_INTEGER avail, total, freeb;
	if (!GetDiskFreeSpaceExA(path, &avail, &total, &freeb)) { errno = ENOENT; return -1; }
	st->f_bsize = st->f_frsize = 4096;
	st->f_blocks = total.QuadPart / 4096; st->f_bfree = freeb.QuadPart / 4096; st->f_bavail = avail.QuadPart / 4096;
	return 0;
}

void* mmap(void* addr, size_t len, int prot, int flags, int fd, int64_t off) {
	if (flags & 0x20 ) {
		DWORD pr = prot == 0 ? PAGE_NOACCESS : (prot & 2) ? PAGE_READWRITE : PAGE_READONLY;
		void* p = VirtualAlloc((flags & 0x10) || (flags & 0x100000) ? addr : NULL, len, prot == 0 ? MEM_RESERVE : MEM_RESERVE | MEM_COMMIT, pr);
		if (!p) { errno = ENOMEM; return (void*)-1; }
		return p;
	}
	HANDLE h = (HANDLE)_get_osfhandle(fd);
	if (h == INVALID_HANDLE_VALUE) { errno = EBADF; return (void*)-1; }
	const bool wr = (prot & 2) != 0, priv = (flags & 0x02) != 0;
	const uint64_t end = (uint64_t)off + len;
	HANDLE m = CreateFileMappingA(h, NULL, wr ? (priv ? PAGE_WRITECOPY : PAGE_READWRITE) : PAGE_READONLY,
	                              (DWORD)(end >> 32), (DWORD)end, NULL);
	if (!m) { errno = EACCES; return (void*)-1; }
	void* p = MapViewOfFile(m, wr ? (priv ? FILE_MAP_COPY : FILE_MAP_WRITE) : FILE_MAP_READ,
	                        (DWORD)((uint64_t)off >> 32), (DWORD)(uint64_t)off, len);
	CloseHandle(m);
	if (!p) { errno = ENOMEM; return (void*)-1; }
	return p;
}
int munmap(void* addr, size_t) {
	if (UnmapViewOfFile(addr)) return 0;
	return VirtualFree(addr, 0, MEM_RELEASE) ? 0 : -1;
}
int msync(void* addr, size_t len, int) { return FlushViewOfFile(addr, len) ? 0 : -1; }
int mprotect(void* addr, size_t len, int prot) {
	DWORD old; return VirtualProtect(addr, len, prot == 0 ? PAGE_NOACCESS : (prot & 2) ? PAGE_READWRITE : PAGE_READONLY, &old) ? 0 : -1;
}

static char g_dlerr[256];
void* dlopen(const char* file, int) {
	HMODULE h = file ? LoadLibraryA(file) : GetModuleHandleA(NULL);
	if (!h) snprintf(g_dlerr, sizeof g_dlerr, "cannot load %s (error %lu)", file ? file : "(self)", GetLastError());
	return (void*)h;
}
void* dlsym(void* h, const char* name) {
	FARPROC p = NULL;
	if (h == NULL || h == (void*)-1) {
		const char* mods[] = { "msvcrt.dll", "ucrtbase.dll", NULL };
		for (int i = 0; mods[i] && !p; i++) { HMODULE m = GetModuleHandleA(mods[i]); if (m) p = GetProcAddress(m, name); }
		if (!p) p = GetProcAddress(GetModuleHandleA(NULL), name);
	} else p = GetProcAddress((HMODULE)h, name);
	if (!p) snprintf(g_dlerr, sizeof g_dlerr, "symbol %s not found", name);
	return (void*)p;
}
int dlclose(void* h) { return h && h != GetModuleHandleA(NULL) ? (FreeLibrary((HMODULE)h) ? 0 : -1) : 0; }
char* dlerror(void) { if (!g_dlerr[0]) return NULL; static char b[256]; strcpy(b, g_dlerr); g_dlerr[0] = 0; return b; }

const char* port_win_self_exe(void) {
	static char p[MAX_PATH * 4] = "";
	if (!p[0]) {
		DWORD n = GetModuleFileNameA(NULL, p, sizeof p);
		if (!n || n >= sizeof p) p[0] = 0;
		for (char* c = p; *c; c++) if (*c == '\\') *c = '/';
	}
	return p;
}
long port_gettid(void) { return (long)GetCurrentThreadId(); }
long syscall(long n, ...) { return n == 186 ? (long)GetCurrentThreadId() : -1; }
unsigned getuid(void) { return 1000; }
unsigned geteuid(void) { return 1000; }
long sysconf(int name) {
	SYSTEM_INFO si; GetSystemInfo(&si);
	switch (name) {
	case 30: return (long)si.dwPageSize;
	case 83: case 84: return (long)si.dwNumberOfProcessors;
	case 2: return 100;
	default: errno = EINVAL; return -1;
	}
}

struct port_sigaction { void (*sa_handler)(int); void (*sa_sigaction)(int, void*, void*); unsigned long sa_mask; int sa_flags; };
static void (*g_sigact[32])(int, void*, void*);
static void sig_tramp(int sig) { if (sig >= 0 && sig < 32 && g_sigact[sig]) g_sigact[sig](sig, NULL, NULL); }
int sigaction(int sig, const port_sigaction* sa, port_sigaction* old) {
	if (old) memset(old, 0, sizeof *old);
	if (!sa || sig < 0 || sig >= 32) return 0;
	void (*r)(int);
	if (sa->sa_flags & 4 ) { g_sigact[sig] = sa->sa_sigaction; r = signal(sig, sig_tramp); }
	else r = signal(sig, sa->sa_handler);
	if (r == SIG_ERR) { errno = EINVAL; return -1; }
	return 0;
}

int kill(int pid, int sig) {
	HANDLE h = OpenProcess(PROCESS_TERMINATE | PROCESS_QUERY_LIMITED_INFORMATION, FALSE, (DWORD)pid);
	if (!h) { errno = ESRCH; return -1; }
	int r = 0;
	if (sig == 0) { DWORD c = 0; if (!GetExitCodeProcess(h, &c) || c != STILL_ACTIVE) { errno = ESRCH; r = -1; } }
	else if (!TerminateProcess(h, 128 + sig)) { errno = EPERM; r = -1; }
	CloseHandle(h); return r;
}
extern "C" unsigned long long port_proc_start(int pid) {
	HANDLE h = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, FALSE, (DWORD)pid);
	if (!h) return 0;
	FILETIME c, e, k, u; DWORD code = 0; unsigned long long v = 0;
	if (GetProcessTimes(h, &c, &e, &k, &u) && GetExitCodeProcess(h, &code) && code == STILL_ACTIVE)
		v = ((unsigned long long)c.dwHighDateTime << 32) | c.dwLowDateTime;
	CloseHandle(h); return v;
}
int waitpid(int pid, int* status, int options) {
	HANDLE h = OpenProcess(SYNCHRONIZE | PROCESS_QUERY_LIMITED_INFORMATION, FALSE, (DWORD)pid);
	if (!h) { errno = ECHILD; return -1; }
	DWORD w = WaitForSingleObject(h, (options & 1) ? 0 : INFINITE);
	if (w == WAIT_TIMEOUT) { CloseHandle(h); return 0; }
	DWORD c = 0; GetExitCodeProcess(h, &c); CloseHandle(h);
	if (status) *status = (int)(c & 0xff);
	return pid;
}
int pipe(int fds[2]) { return _pipe(fds, 65536, 0x8000 ); }

struct port_fa { int unused; };
struct fa_state { int std_fd[3]; char path[3][1024]; int oflag[3]; };
struct fa_ent { port_fa* k; fa_state s; };
static fa_ent g_fa[16];
static fa_state* fa_of(port_fa* fa) {
	for (auto& e : g_fa) if (e.k == fa) return &e.s;
	for (auto& e : g_fa) if (!e.k) { e.k = fa; for (int i = 0; i < 3; i++) { e.s.std_fd[i] = -1; e.s.path[i][0] = 0; } return &e.s; }
	return NULL;
}
static void fa_free(port_fa* fa) { for (auto& e : g_fa) if (e.k == fa) memset(&e, 0, sizeof e); }
int posix_spawn_file_actions_init(port_fa* fa) { fa_state* s = fa_of(fa); if (s) for (int i = 0; i < 3; i++) { s->std_fd[i] = -1; s->path[i][0] = 0; } return 0; }
int posix_spawn_file_actions_destroy(port_fa* fa) { fa_free(fa); return 0; }
int posix_spawn_file_actions_adddup2(port_fa* fa, int fd, int nfd) { fa_state* s = fa_of(fa); if (s && nfd >= 0 && nfd < 3) s->std_fd[nfd] = fd; return 0; }
int posix_spawn_file_actions_addclose(port_fa*, int) { return 0; }
int posix_spawn_file_actions_addopen(port_fa* fa, int fd, const char* path, int oflag, int) {
	if (!strcmp(path, "/dev/null")) path = "NUL";
	fa_state* s = fa_of(fa); if (s && fd >= 0 && fd < 3) { snprintf(s->path[fd], sizeof s->path[fd], "%s", path); s->oflag[fd] = oflag; s->std_fd[fd] = -2; }
	return 0;
}
int posix_spawnattr_init(void*) { return 0; }
int posix_spawnattr_destroy(void*) { return 0; }
int posix_spawnattr_setflags(void*, short) { return 0; }
int posix_spawnattr_setpgroup(void*, int) { return 0; }
int posix_spawnattr_setsigmask(void*, const void*) { return 0; }
int posix_spawnattr_setsigdefault(void*, const void*) { return 0; }
static void quote_arg(char* out, size_t cap, size_t* len, const char* a) {
	auto put = [&](char c) { if (*len + 1 < cap) out[(*len)++] = c; };
	if (*len) put(' ');
	put('"');
	for (const char* p = a; ; p++) {
		size_t bs = 0; while (*p == '\\') { bs++; p++; }
		if (!*p) { for (size_t i = 0; i < bs * 2; i++) put('\\'); break; }
		if (*p == '"') { for (size_t i = 0; i < bs * 2 + 1; i++) put('\\'); put('"'); }
		else { for (size_t i = 0; i < bs; i++) put('\\'); put(*p); }
	}
	put('"'); out[*len] = 0;
}
static int spawn(int* pid, const char* path, port_fa* fa, char* const argv[], char* const envp[]) {
	static char cmd[32768]; size_t len = 0; cmd[0] = 0;
	for (int i = 0; argv && argv[i]; i++) quote_arg(cmd, sizeof cmd, &len, argv[i]);
	STARTUPINFOA si; memset(&si, 0, sizeof si); si.cb = sizeof si;
	HANDLE hs[3] = { GetStdHandle(STD_INPUT_HANDLE), GetStdHandle(STD_OUTPUT_HANDLE), GetStdHandle(STD_ERROR_HANDLE) };
	HANDLE opened[3] = { NULL, NULL, NULL };
	fa_state* st = fa ? fa_of(fa) : NULL;
	SECURITY_ATTRIBUTES sa = { sizeof sa, NULL, TRUE };
	for (int i = 0; st && i < 3; i++) {
		if (st->std_fd[i] >= 0) {
			HANDLE h = (HANDLE)_get_osfhandle(st->std_fd[i]);
			if (h != INVALID_HANDLE_VALUE && DuplicateHandle(GetCurrentProcess(), h, GetCurrentProcess(), &opened[i], 0, TRUE, DUPLICATE_SAME_ACCESS)) hs[i] = opened[i];
		} else if (st->std_fd[i] == -2) {
			const bool wr = (st->oflag[i] & 3) != 0;
			opened[i] = CreateFileA(st->path[i], wr ? GENERIC_WRITE : GENERIC_READ, FILE_SHARE_READ | FILE_SHARE_WRITE, &sa,
			                        wr ? ((st->oflag[i] & 0x0008 ) ? OPEN_ALWAYS : CREATE_ALWAYS) : OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL, NULL);
			if (opened[i] != INVALID_HANDLE_VALUE) { hs[i] = opened[i]; if (wr && (st->oflag[i] & 0x0008)) SetFilePointer(opened[i], 0, NULL, FILE_END); }
			else opened[i] = NULL;
		}
	}
	for (int i = 0; i < 3; i++) if (hs[i] && hs[i] != INVALID_HANDLE_VALUE && !opened[i]) SetHandleInformation(hs[i], HANDLE_FLAG_INHERIT, HANDLE_FLAG_INHERIT);
	si.dwFlags = STARTF_USESTDHANDLES; si.hStdInput = hs[0]; si.hStdOutput = hs[1]; si.hStdError = hs[2];
	(void)envp;
	PROCESS_INFORMATION pi; memset(&pi, 0, sizeof pi);
	BOOL ok = CreateProcessA(path, cmd, NULL, NULL, TRUE, CREATE_NO_WINDOW, NULL, NULL, &si, &pi);
	for (int i = 0; i < 3; i++) if (opened[i]) CloseHandle(opened[i]);
	if (!ok) return ENOENT;
	CloseHandle(pi.hThread); CloseHandle(pi.hProcess);
	if (pid) *pid = (int)pi.dwProcessId;
	return 0;
}
int posix_spawn(int* pid, const char* path, port_fa* fa, const void*, char* const argv[], char* const envp[]) {
	char exe[1024]; snprintf(exe, sizeof exe, "%s", path);
	if (GetFileAttributesA(exe) == INVALID_FILE_ATTRIBUTES && strlen(exe) + 5 < sizeof exe) strcat(exe, ".exe");
	return spawn(pid, exe, fa, argv, envp);
}
int posix_spawnp(int* pid, const char* file, port_fa* fa, const void* at, char* const argv[], char* const envp[]) {
	if (strchr(file, '/') || strchr(file, '\\')) return posix_spawn(pid, file, fa, at, argv, envp);
	char exe[1024];
	if (!SearchPathA(NULL, file, ".exe", sizeof exe, exe, NULL)) return ENOENT;
	return spawn(pid, exe, fa, argv, envp);
}

int backtrace(void** buf, int n) { return (int)RtlCaptureStackBackTrace(1, (DWORD)(n > 62 ? 62 : n), buf, NULL); }
char** backtrace_symbols(void* const*, int) { return NULL; }
void backtrace_symbols_fd(void* const* buf, int n, int fd) {
	FILE* f = fd == 2 ? stderr : stdout;
	for (int i = 0; i < n; i++) {
		HMODULE m = NULL; char name[MAX_PATH] = "?";
		if (GetModuleHandleExA(GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT, (LPCSTR)buf[i], &m) && m) {
			GetModuleFileNameA(m, name, sizeof name); char* b = strrchr(name, '\\'); if (b) memmove(name, b + 1, strlen(b));
		}
		fprintf(f, "  #%d %s+0x%llx\n", i, name, (unsigned long long)((uintptr_t)buf[i] - (uintptr_t)m));
	}
	fflush(f);
}

static int fold(int c, int cf) { return cf ? tolower((unsigned char)c) : c; }
int fnmatch(const char* p, const char* s, int flags) {
	const int cf = flags & 0x10, noesc = flags & 0x2;
	while (*p) {
		if (*p == '*') {
			while (*p == '*') p++;
			if (!*p) return 0;
			for (; *s; s++) if (fnmatch(p, s, flags) == 0) return 0;
			return 1;
		}
		if (!*s) return 1;
		if (*p == '?') { p++; s++; continue; }
		if (*p == '[') {
			const char* q = p + 1; int neg = 0, hit = 0;
			if (*q == '!' || *q == '^') { neg = 1; q++; }
			do {
				int lo = *q, hi = lo;
				if (q[1] == '-' && q[2] && q[2] != ']') { hi = q[2]; q += 3; } else q++;
				int c = fold(*s, cf); if (c >= fold(lo, cf) && c <= fold(hi, cf)) hit = 1;
			} while (*q && *q != ']');
			if (!*q || hit == neg) return 1;
			p = q + 1; s++; continue;
		}
		if (*p == '\\' && !noesc && p[1]) p++;
		if (fold(*p, cf) != fold(*s, cf)) return 1;
		p++; s++;
	}
	return *s ? 1 : 0;
}

}

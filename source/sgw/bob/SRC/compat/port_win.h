// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#ifndef PORT_WIN_H
#define PORT_WIN_H
#include <stdint.h>
#include <stddef.h>
#include <sys/types.h>
#include <signal.h>

#ifdef __cplusplus
extern "C" {
#endif

const char* port_win_self_exe(void);

typedef int      socklen_t;
typedef uint16_t sa_family_t;
typedef uint32_t in_addr_t;
typedef uint16_t in_port_t;
struct in_addr  { in_addr_t s_addr; };
struct in6_addr { unsigned char s6_addr[16]; };
struct sockaddr { sa_family_t sa_family; char sa_data[14]; };
struct sockaddr_in  { short sin_family; in_port_t sin_port; struct in_addr sin_addr; char sin_zero[8]; };
struct sockaddr_in6 { short sin6_family; in_port_t sin6_port; uint32_t sin6_flowinfo; struct in6_addr sin6_addr; uint32_t sin6_scope_id; };
struct sockaddr_storage { short ss_family; char ss_pad1[6]; long long ss_align; char ss_pad2[112]; };
struct sockaddr_un { sa_family_t sun_family; char sun_path[108]; };
struct addrinfo {
	int ai_flags, ai_family, ai_socktype, ai_protocol;
	size_t ai_addrlen; char* ai_canonname; struct sockaddr* ai_addr; struct addrinfo* ai_next;
};
struct ifaddrs {
	struct ifaddrs* ifa_next; char* ifa_name; unsigned int ifa_flags;
	struct sockaddr* ifa_addr; struct sockaddr* ifa_netmask;
	union { struct sockaddr* ifu_broadaddr; struct sockaddr* ifu_dstaddr; } ifa_ifu;
	void* ifa_data;
};
#define ifa_broadaddr ifa_ifu.ifu_broadaddr
#define ifa_dstaddr   ifa_ifu.ifu_dstaddr
struct pollfd { int fd; short events; short revents; };
typedef unsigned long nfds_t;

#define AF_UNSPEC 0
#define AF_UNIX   1
#define AF_LOCAL  AF_UNIX
#define AF_INET   2
#define AF_INET6  23
#define PF_UNSPEC AF_UNSPEC
#define PF_UNIX   AF_UNIX
#define PF_INET   AF_INET
#define PF_INET6  AF_INET6
#define SOCK_STREAM 1
#define SOCK_DGRAM  2
#define SOCK_RAW    3
#define SOCK_NONBLOCK 0x40000000
#define SOCK_CLOEXEC  0x20000000
#define IPPROTO_IP  0
#define IPPROTO_TCP 6
#define IPPROTO_UDP 17
#define SOL_SOCKET   0xffff
#define SO_DEBUG     0x0001
#define SO_REUSEADDR 0x0004
#define SO_REUSEPORT 0x0004
#define SO_KEEPALIVE 0x0008
#define SO_BROADCAST 0x0020
#define SO_LINGER    0x0080
#define SO_SNDBUF    0x1001
#define SO_RCVBUF    0x1002
#define SO_SNDTIMEO  0x1005
#define SO_RCVTIMEO  0x1006
#define SO_ERROR     0x1007
#define SO_TYPE      0x1008
#define TCP_NODELAY  0x0001
#define IP_TTL       4
#define IP_MULTICAST_TTL  10
#define IP_MULTICAST_LOOP 11
#define MSG_OOB      0x1
#define MSG_PEEK     0x2
#define MSG_DONTWAIT 0x40000000
#define MSG_NOSIGNAL 0
#define MSG_WAITALL  0x8
#define SHUT_RD   0
#define SHUT_WR   1
#define SHUT_RDWR 2
#define INADDR_ANY       ((in_addr_t)0x00000000)
#define INADDR_LOOPBACK  ((in_addr_t)0x7f000001)
#define INADDR_BROADCAST ((in_addr_t)0xffffffff)
#define INADDR_NONE      ((in_addr_t)0xffffffff)
#define INET_ADDRSTRLEN  22
#define INET6_ADDRSTRLEN 65
#define AI_PASSIVE     0x01
#define AI_CANONNAME   0x02
#define AI_NUMERICHOST 0x04
#define AI_NUMERICSERV 0x08
#define AI_ADDRCONFIG  0x400
#define NI_MAXHOST 1025
#define NI_MAXSERV 32
#define EAI_AGAIN  11002
#define EAI_NONAME 11001
#define IFF_UP        0x1
#define IFF_BROADCAST 0x2
#define IFF_LOOPBACK  0x8
#define IFF_RUNNING   0x40
#define IFF_MULTICAST 0x1000
#define POLLIN   0x0300
#define POLLPRI  0x0400
#define POLLOUT  0x0010
#define POLLERR  0x0001
#define POLLHUP  0x0002
#define POLLNVAL 0x0004

static inline uint16_t port_bswap16(uint16_t v) { return (uint16_t)((v << 8) | (v >> 8)); }
static inline uint16_t htons(uint16_t v) { return port_bswap16(v); }
static inline uint16_t ntohs(uint16_t v) { return port_bswap16(v); }
static inline uint32_t htonl(uint32_t v) { return __builtin_bswap32(v); }
static inline uint32_t ntohl(uint32_t v) { return __builtin_bswap32(v); }

int  port_socket(int domain, int type, int protocol);
int  port_bind(int fd, const struct sockaddr* a, socklen_t n);
int  port_listen(int fd, int backlog);
int  port_accept(int fd, struct sockaddr* a, socklen_t* n);
int  port_connect(int fd, const struct sockaddr* a, socklen_t n);
ssize_t port_send(int fd, const void* b, size_t n, int flags);
ssize_t port_recv(int fd, void* b, size_t n, int flags);
ssize_t port_sendto(int fd, const void* b, size_t n, int flags, const struct sockaddr* a, socklen_t an);
ssize_t port_recvfrom(int fd, void* b, size_t n, int flags, struct sockaddr* a, socklen_t* an);
int  port_setsockopt(int fd, int level, int name, const void* v, socklen_t n);
int  port_getsockopt(int fd, int level, int name, void* v, socklen_t* n);
int  port_getsockname(int fd, struct sockaddr* a, socklen_t* n);
int  port_getpeername(int fd, struct sockaddr* a, socklen_t* n);
int  port_shutdown(int fd, int how);
int  port_gethostname(char* name, size_t n);
int  port_getaddrinfo(const char* node, const char* service, const struct addrinfo* hints, struct addrinfo** res);
void port_freeaddrinfo(struct addrinfo* ai);
const char* port_gai_strerror(int e);
in_addr_t   port_inet_addr(const char* s);
char*       port_inet_ntoa(struct in_addr a);
int         port_inet_pton(int af, const char* s, void* dst);
const char* port_inet_ntop(int af, const void* src, char* dst, socklen_t n);
int  poll(struct pollfd* fds, nfds_t n, int timeout_ms);
int  getifaddrs(struct ifaddrs** out);
void freeifaddrs(struct ifaddrs* ifa);
int  port_is_socket(int fd);

#define F_GETFD 1
#define F_SETFD 2
#define F_GETFL 3
#define F_SETFL 4
#define FD_CLOEXEC 1
#ifndef O_NONBLOCK
#define O_NONBLOCK 0x40000
#endif
#ifndef O_CLOEXEC
#define O_CLOEXEC 0
#endif
#ifndef O_NOFOLLOW
#define O_NOFOLLOW 0
#endif
#ifndef O_DIRECTORY
#define O_DIRECTORY 0
#endif
int     fcntl(int fd, int cmd, ...);
ssize_t pread(int fd, void* buf, size_t n, int64_t off);
ssize_t pwrite(int fd, const void* buf, size_t n, int64_t off);
int     fsync(int fd);
char*   realpath(const char* path, char* resolved);
ssize_t readlink(const char* path, char* buf, size_t n);
int     symlink(const char* target, const char* linkpath);
int     setenv(const char* name, const char* value, int overwrite);
int     unsetenv(const char* name);
int     lstat_port(const char* path, struct stat* st);
#define lstat(p, s) stat((p), (s))
#ifndef S_ISLNK
#define S_ISLNK(m) 0
#endif
#ifndef S_IRWXU
#define S_IRWXU 0700
#define S_IRUSR 0400
#define S_IWUSR 0200
#define S_IXUSR 0100
#define S_IRWXG 0070
#define S_IRGRP 0040
#define S_IWGRP 0020
#define S_IXGRP 0010
#define S_IRWXO 0007
#define S_IROTH 0004
#define S_IWOTH 0002
#define S_IXOTH 0001
#endif
struct statvfs { unsigned long f_bsize, f_frsize; uint64_t f_blocks, f_bfree, f_bavail; };
int statvfs(const char* path, struct statvfs* st);

#define PROT_NONE  0
#define PROT_READ  1
#define PROT_WRITE 2
#define PROT_EXEC  4
#define MAP_SHARED    0x01
#define MAP_PRIVATE   0x02
#define MAP_FIXED     0x10
#define MAP_ANONYMOUS 0x20
#define MAP_ANON      MAP_ANONYMOUS
#define MAP_NORESERVE 0x4000
#define MAP_FIXED_NOREPLACE 0x100000
#define MAP_POPULATE  0x8000
#define MAP_FAILED ((void*)-1)
#define MS_SYNC  4
#define MS_ASYNC 1
void* mmap(void* addr, size_t len, int prot, int flags, int fd, int64_t off);
int   munmap(void* addr, size_t len);
int   msync(void* addr, size_t len, int flags);
int   mprotect(void* addr, size_t len, int prot);

#define RTLD_LAZY   1
#define RTLD_NOW    2
#define RTLD_GLOBAL 0x100
#define RTLD_LOCAL  0
#define RTLD_NOLOAD 4
#define RTLD_DEFAULT ((void*)0)
#define RTLD_NEXT ((void*)-1)
void* dlopen(const char* file, int mode);
void* dlsym(void* h, const char* name);
int   dlclose(void* h);
char* dlerror(void);

typedef struct { void* si_addr; int si_signo; int si_code; } siginfo_t;
#ifndef SIGBUS
#define SIGBUS  10
#endif
#ifndef SIGPIPE
#define SIGPIPE 13
#endif
#ifndef SIGKILL
#define SIGKILL 9
#endif
#ifndef SIGHUP
#define SIGHUP 1
#endif
#ifndef SIGQUIT
#define SIGQUIT 3
#endif
#ifndef SIGUSR1
#define SIGUSR1 30
#endif
#ifndef SIGCHLD
#define SIGCHLD 17
#endif
#define SA_SIGINFO 4
#define SA_RESTART 0x10000000
#define SA_NODEFER 0x40000000
#define SA_RESETHAND 0x80000000
struct sigaction {
	void (*sa_handler)(int);
	void (*sa_sigaction)(int, siginfo_t*, void*);
	unsigned long sa_mask;
	int sa_flags;
};
int  sigaction(int sig, const struct sigaction* sa, struct sigaction* old);
#ifndef sigemptyset
#define sigemptyset(s) (*(s) = 0, 0)
#endif
int  kill(pid_t pid, int sig);
pid_t waitpid(pid_t pid, int* status, int options);
#define WNOHANG 1
#define WIFEXITED(s)   1
#define WEXITSTATUS(s) ((s) & 0xff)
#define WIFSIGNALED(s) 0
#define WTERMSIG(s)    0
int  pipe(int fds[2]);
typedef struct { int unused; } posix_spawn_file_actions_t;
typedef struct { int unused; } posix_spawnattr_t;
int posix_spawn(pid_t* pid, const char* path, const posix_spawn_file_actions_t* fa, const posix_spawnattr_t* at,
                char* const argv[], char* const envp[]);
int posix_spawnp(pid_t* pid, const char* file, const posix_spawn_file_actions_t* fa, const posix_spawnattr_t* at,
                 char* const argv[], char* const envp[]);
int posix_spawn_file_actions_init(posix_spawn_file_actions_t* fa);
int posix_spawn_file_actions_destroy(posix_spawn_file_actions_t* fa);
int posix_spawn_file_actions_adddup2(posix_spawn_file_actions_t* fa, int fd, int newfd);
int posix_spawn_file_actions_addclose(posix_spawn_file_actions_t* fa, int fd);
int posix_spawn_file_actions_addopen(posix_spawn_file_actions_t* fa, int fd, const char* path, int oflag, int mode);
int posix_spawnattr_init(posix_spawnattr_t* at);
int posix_spawnattr_destroy(posix_spawnattr_t* at);
int posix_spawnattr_setflags(posix_spawnattr_t* at, short flags);
int posix_spawnattr_setpgroup(posix_spawnattr_t* at, pid_t pg);
#define POSIX_SPAWN_SETPGROUP 2
#define POSIX_SPAWN_SETSIGDEF 4
#define POSIX_SPAWN_SETSIGMASK 8
typedef unsigned long port_sigset_t;
#define sigset_t port_sigset_t
#define sigfillset(s) (*(s) = ~0ul, 0)
#define sigaddset(s, n) (*(s) |= 1ul << (n), 0)
int posix_spawnattr_setsigmask(posix_spawnattr_t* at, const sigset_t* m);
int posix_spawnattr_setsigdefault(posix_spawnattr_t* at, const sigset_t* m);
#define POSIX_SPAWN_SETSID 0x80
extern char** environ;
unsigned getuid(void);
unsigned geteuid(void);
long port_gettid(void);
#define gettid port_gettid
#define SYS_gettid 186
long syscall(long n, ...);
#define _SC_PAGESIZE 30
#define _SC_PAGE_SIZE _SC_PAGESIZE
#define _SC_NPROCESSORS_ONLN 84
#define _SC_NPROCESSORS_CONF 83
#define _SC_CLK_TCK 2
long sysconf(int name);

#ifndef TIMER_ABSTIME
#define TIMER_ABSTIME 1
#endif
int port_clock_nanosleep(int clk, int flags, const struct timespec* t, struct timespec* rem);
#define clock_nanosleep port_clock_nanosleep

int  backtrace(void** buf, int n);
char** backtrace_symbols(void* const* buf, int n);
void backtrace_symbols_fd(void* const* buf, int n, int fd);

#define FNM_NOMATCH  1
#define FNM_NOESCAPE 0x2
#define FNM_PATHNAME 0x1
#define FNM_PERIOD   0x4
#define FNM_CASEFOLD 0x10
int fnmatch(const char* pattern, const char* s, int flags);

#define __LITTLE_ENDIAN 1234
#define __BIG_ENDIAN    4321
#define __BYTE_ORDER    __LITTLE_ENDIAN
#define LITTLE_ENDIAN   __LITTLE_ENDIAN
#define BIG_ENDIAN      __BIG_ENDIAN
#define BYTE_ORDER      __BYTE_ORDER

#include <time.h>
#ifndef localtime_r
static inline struct tm* port_localtime_r(const time_t* t, struct tm* r) { return localtime_s(r, t) == 0 ? r : 0; }
static inline struct tm* port_gmtime_r(const time_t* t, struct tm* r) { return gmtime_s(r, t) == 0 ? r : 0; }
#define localtime_r port_localtime_r
#define gmtime_r port_gmtime_r
#endif

#ifdef __cplusplus
}
static inline struct tm* port_localtime_r(const long* t, struct tm* r) { time_t x = *t; return port_localtime_r(&x, r); }
static inline struct tm* port_gmtime_r(const long* t, struct tm* r) { time_t x = *t; return port_gmtime_r(&x, r); }
static inline int mkdir(const char* p, int mode) { (void)mode; return _mkdir(p); }
#endif

#endif

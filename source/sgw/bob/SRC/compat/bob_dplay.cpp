// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include <time.h>
#include <windows.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <errno.h>
#include <unistd.h>
#include <fcntl.h>
#include <sys/types.h>
#include <sys/socket.h>
#include <netinet/in.h>
#include <arpa/inet.h>
#include <ifaddrs.h>
#include <net/if.h>
#include "../H/DPLAY.H"
#include <mutex>
#include <vector>
#include <map>
#include <deque>
#include <pthread.h>
#include "bob_joinauth.h"

const char* bob_recv_caller = 0;
static int dp_trace(void) { static int t = -1; if (t < 0) t = getenv("BOB_TRACE_DPLAY") ? 1 : 0; return t; }
#define DPT(...) do { if (dp_trace()) { fprintf(stderr, "[dplay] " __VA_ARGS__); } } while (0)
#define UNIMPL(n) do { if (dp_trace()) { static int _once = 0; \
        if (!_once) { _once = 1; fprintf(stderr, "[dplay] %s: not implemented yet\n", (n)); } } } while (0)

extern "C" int  sgw_configured(void);
extern "C" void sgw_announce_start(const char* game, int port, const char* title);
extern "C" void sgw_announce_stop(void);
extern "C" void sgw_lan_beacon_start(const char* game, int port, const char* title);
extern "C" void sgw_lan_beacon_stop(void);
extern "C" int  sgw_hosts(const char* game, struct sockaddr_in* out, int max);
#ifndef SGW_GAME_ID
#define SGW_GAME_ID "bob"
#endif
struct SgwOffer { char name[128]; struct sockaddr_in addr; };
static SgwOffer g_offers[32]; static int g_noffers = 0; static int g_lastoffer = -1;
static void sgw_remember_offer(const char* name, const struct sockaddr_in& a)
{
	for (int i = 0; i < g_noffers; i++) if (!strcmp(g_offers[i].name, name)) { g_offers[i].addr = a; g_lastoffer = i; return; }
	g_lastoffer = g_noffers;
	if (g_noffers < 32) { snprintf(g_offers[g_noffers].name, sizeof g_offers[0].name, "%s", name); g_offers[g_noffers].addr = a; g_noffers++; }
}
static const unsigned long SGW_GUID_TAG = 0x53475700ul;
static void sgw_tag_guid(DPSESSIONDESC2* sd)
{
	if (!sd->lpszSessionNameA) return;
	for (int i = 0; i < g_noffers; i++)
		if (!strcmp(g_offers[i].name, sd->lpszSessionNameA)) { sd->guidInstance.Data1 = SGW_GUID_TAG; sd->guidInstance.Data2 = (unsigned short)i; return; }
}
static const struct sockaddr_in* sgw_offer_for(const DPSESSIONDESC2* d)
{
	if (!d) return 0;
	if (d->guidInstance.Data1 == SGW_GUID_TAG && d->guidInstance.Data2 < g_noffers) return &g_offers[d->guidInstance.Data2].addr;
	return g_lastoffer >= 0 ? &g_offers[g_lastoffer].addr : 0;
}
static int lanOfferSeen = 0;
static int dp_port(void) { const char* e = getenv("BOB_DPLAY_PORT"); int p = e ? atoi(e) : 0; return p > 0 ? p : 47624; }
static const char* dp_host(void) { const char* e = getenv("BOB_DPLAY_HOST"); return (e && *e) ? e : "127.0.0.1"; }

enum { DPMAGIC = 0x424f4250 };
enum { MSG_PROBE = 1, MSG_OFFER = 2, MSG_JOIN = 3, MSG_DATA = 4, MSG_ASSIGN = 5,
       MSG_RDATA = 6, MSG_ACK = 7,
       MSG_REFUSE = 8,
       MSG_KEEP = 9,
       MSG_GONE = 10,
       MSG_BYE = 11,
       MSG_ROUTESOFF = 12,
       MSG_AUTHCH = 13,
       MSG_AUTHAN = 14,
       MSG_PWREFUSE = 15 };
extern void bob_pr_session_token(char* out, int n);
extern int  bob_pr_session_check(const char* peer, const char* who);
extern void bob_pr_session_veto(const char* why);
extern int  bob_pr_applied(void);
extern int  bob_pr_vetoed(void);
static const char* bob_routes_token(void) { static char t[96]; bob_pr_session_token(t, sizeof t); return t; }
static const char* bob_routes_peer_token(const char* p, int n, char* out, int cap) {
    const void* z = memchr(p, 0, (size_t)n); if (!z) return NULL;
    int off = (int)((const char*)z - p) + 1, l = n - off; if (l <= 0) return NULL; if (l > cap - 1) l = cap - 1;
    memcpy(out, p + off, (size_t)l); out[l] = 0; return strncmp(out, "routes1 ", 8) == 0 ? out : NULL; }
static unsigned bob_crc32(unsigned c, const unsigned char* p, size_t n) {
    static unsigned t[256]; static int init = 0;
    if (!init) { for (unsigned i = 0; i < 256; i++) { unsigned v = i; for (int k = 0; k < 8; k++) v = (v & 1) ? 0xEDB88320u ^ (v >> 1) : v >> 1; t[i] = v; } init = 1; }
    c = ~c; while (n--) c = t[(c ^ *p++) & 0xff] ^ (c >> 8); return ~c;
}
static const char* bob_build(void) {
    const char* e = getenv("SGW_BUILD"); if (e && *e) return e;
    static char id[32] = "";
    if (!*id) {
        unsigned c = 0; int f = open("/proc/self/exe", O_RDONLY);
        if (f >= 0) { static unsigned char b[1 << 16]; ssize_t r; while ((r = read(f, b, sizeof b)) > 0) c = bob_crc32(c, b, (size_t)r); close(f); }
        snprintf(id, sizeof id, "dev-%08x", c);
    }
    return id;
}
static void bob_release_words(char* out, size_t n, const char* v) {
    if (!v || !*v) snprintf(out, n, "no release (an older copy that does not say)");
    else if (!strcmp(v, "dev") || !strncmp(v, "dev-", 4)) snprintf(out, n, "a developer build (%s)", v);
    else snprintf(out, n, "release %s", v);
}
enum { BOB_NET_PROTO = 4 };
static const char* bob_wire_id(void) { static char w[80] = ""; if (!*w) snprintf(w, sizeof w, "p%d %s", (int)BOB_NET_PROTO, bob_build()); return w; }
static void bob_split_wire_id(const char* s, int* proto, char* build, size_t bn) {
    int p = 0, k = 0;
    if (s[0] == 'p' && sscanf(s, "p%d %n", &p, &k) == 1 && k > 0) { *proto = p; snprintf(build, bn, "%s", s + k); }
    else { *proto = 1; snprintf(build, bn, "%s", s); }
}
enum { DPMAGIC_C = 0x43424f42 };
static_assert(sizeof(unsigned) == 4, "CRC framing assumes a 32-bit unsigned");
static unsigned long g_netCrcBad = 0, g_netUnframed = 0, g_netFramedOk = 0;
static bool bob_legacy_kind(unsigned k) { return k == 1 || k == 2 || k == 3 || k == 8; }
static size_t bob_frame(const void* p, size_t n, char* out, size_t cap, unsigned seq) {
    if (n + 8 > cap) return 0;
    memcpy(out, p, n); unsigned m = DPMAGIC_C; memcpy(out, &m, 4); memcpy(out + n, &seq, 4);
    unsigned c = bob_crc32(0, (const unsigned char*)out, n + 4); memcpy(out + n + 4, &c, 4); return n + 8;
}
static size_t bob_frame_legacy(const void* p, size_t n, char* out, size_t cap) {
    if (n + 8 > cap) return 0;
    memcpy(out, p, n); memcpy(out + n, "\0CRC", 4);
    unsigned c = bob_crc32(0, (const unsigned char*)out, n + 4); memcpy(out + n + 4, &c, 4); return n + 8;
}
static bool bob_unframe(char* buf, ssize_t* n, unsigned* seqOut = 0) {
    if (seqOut) *seqOut = 0;
    if (*n < 16) return true;
    unsigned m; memcpy(&m, buf, 4);
    if (m == DPMAGIC_C) {
        if (*n < 24) { g_netCrcBad++; return false; }
        unsigned c; memcpy(&c, buf + *n - 4, 4);
        if (bob_crc32(0, (const unsigned char*)buf, (size_t)*n - 4) != c) {
            if (g_netCrcBad++ < 5) fprintf(stderr, "[net] dropped a corrupt packet (%d bytes, CRC mismatch)\n", (int)*n), fflush(stderr);
            return false; }
        if (seqOut) memcpy(seqOut, buf + *n - 8, 4);
        *n -= 8; m = 0x424f4250; memcpy(buf, &m, 4); g_netFramedOk++; return true;
    }
    if (m == 0x424f4250) { unsigned k; memcpy(&k, buf + 4, 4);
        if (!bob_legacy_kind(k)) { g_netUnframed++; return false; }
        if (*n >= 24 && !memcmp(buf + *n - 8, "\0CRC", 4)) {
            unsigned c; memcpy(&c, buf + *n - 4, 4);
            if (bob_crc32(0, (const unsigned char*)buf, (size_t)*n - 4) != c) {
                if (g_netCrcBad++ < 5) fprintf(stderr, "[net] dropped a corrupt handshake packet (kind %u, %d bytes)\n", k, (int)*n), fflush(stderr);
                return false; }
            *n -= 8; g_netFramedOk++;
        }
        return true; }
    return true;
}
struct BobDelayed { long due; int fd; struct sockaddr_in a; std::vector<char> b; };
static std::multimap<long, BobDelayed>* g_dq = 0; static pthread_mutex_t g_dqMu = PTHREAD_MUTEX_INITIALIZER;
static unsigned long g_netDelayed = 0, g_netOutageDropped = 0;
static long bob_mono_ms(void) { struct timespec ts; clock_gettime(CLOCK_MONOTONIC, &ts); return ts.tv_sec * 1000L + ts.tv_nsec / 1000000L; }
static void* bob_dq_main(void*) {
    for (;;) {
        std::vector<BobDelayed> due; const long now = bob_mono_ms();
        pthread_mutex_lock(&g_dqMu);
        while (!g_dq->empty() && g_dq->begin()->first <= now) { due.push_back(g_dq->begin()->second); g_dq->erase(g_dq->begin()); }
        pthread_mutex_unlock(&g_dqMu);
        for (size_t i = 0; i < due.size(); i++) sendto(due[i].fd, &due[i].b[0], due[i].b.size(), 0, (const struct sockaddr*)&due[i].a, sizeof due[i].a);
        usleep(1000);
    }
    return 0;
}
static ssize_t bob_wire_send(int fd, const void* p, size_t n, const struct sockaddr_in& a) {
    static int delay = -1, jitter = 0; static double o0 = -1, olen = 0; static long t0 = 0;
    if (delay < 0) {
        const char* e = getenv("BOB_NET_DELAY_MS"); delay = e ? atoi(e) : 0; if (delay < 0) delay = 0;
        e = getenv("BOB_NET_JITTER_MS"); jitter = e ? atoi(e) : 0; if (jitter < 0) jitter = 0;
        e = getenv("BOB_NET_OUTAGE"); if (e) sscanf(e, "%lf,%lf", &o0, &olen);
        if (delay || jitter || o0 >= 0) fprintf(stderr, "[net] impairment: delay %d ms, jitter +-%d ms, outage %.1f s for %.1f s\n", delay, jitter, o0, olen), fflush(stderr);
    }
    const long now = bob_mono_ms(); if (!t0) t0 = now;
    if (o0 >= 0) { const double t = (now - t0) / 1000.0;
        if (t >= o0 && t < o0 + olen) { if (g_netOutageDropped++ == 0) fprintf(stderr, "[net] outage starts\n"); return (ssize_t)n; } }
    if (!delay && !jitter) return sendto(fd, p, n, 0, (const struct sockaddr*)&a, sizeof a);
    pthread_mutex_lock(&g_dqMu);
    if (!g_dq) { g_dq = new std::multimap<long, BobDelayed>(); pthread_t t; pthread_create(&t, 0, bob_dq_main, 0); pthread_detach(t); }
    BobDelayed d; d.fd = fd; d.a = a; d.b.assign((const char*)p, (const char*)p + n);
    d.due = now + delay + (jitter ? (rand() % (2 * jitter + 1)) - jitter : 0); if (d.due < now) d.due = now;
    g_dq->insert(std::make_pair(d.due, d)); g_netDelayed++;
    pthread_mutex_unlock(&g_dqMu);
    return (ssize_t)n;
}
static int bob_net_timeout_ms(void) { static int t = -1; if (t < 0) { const char* e = getenv("BOB_NET_TIMEOUT_S"); t = (e && atoi(e) > 0) ? atoi(e) * 1000 : 20000; } return t; }
extern "C" void bob_string_override(unsigned id, const char* text);
extern "C" { int bob_join_refused_build = 0; }
extern "C" { char bob_join_refused_host_note[400] = ""; unsigned bob_join_refused_host_seq = 0;
             char bob_join_refused_host_lines[2][100] = {"", ""}; }
extern "C" { int bob_net_host_lost = 0; }
enum { BOB_IDS_NOTSESSION = 911 };
struct WireHdr { unsigned int magic, kind, from, to; };

static const int MAXQ = 1024;
static const int BOB_DP_MAXMSG = 16384;
static const size_t BOB_NET_FRAMEBUF = 16 + 4 + 8 + 16384 + 64;
struct QMsg { unsigned int from, to, len; char data[BOB_DP_MAXMSG]; };

static GUID  g_tcpGuid = { 0x36E95EE0, 0x8577, 0x11cf, { 0x96,0x0c,0x00,0x80,0xc7,0x53,0x4e,0x82 } };
static char  g_tcpName[] = "Internet TCP/IP Connection For DirectPlay";
static DWORD g_tcpBlob[16];

class BobDPlay4 : public IDirectPlay4
{
    std::recursive_mutex mtx;
    struct Lk { std::recursive_mutex* m; Lk(std::recursive_mutex& x) : m(getenv("BOB_MP_NO_SHIM_LOCK") ? 0 : &x) { if (m) m->lock(); } ~Lk() { if (m) m->unlock(); } };
    int  ref;
    int  fd;
    int  isHost;
    DPID nextPid;
    DPID myPid;
    DPID localPids[8]; int nlocal;
    DPID assignedPid;
    int  refused = 0;
    int  authAnswered = 0;
    DPID groups[8]; int gmembers[8]; DPID gplayers[8][32]; int ngroups;
    DPID joined[32]; int njoined;
    struct sockaddr_in peer;
    int  havePeer;
    enum { MAXLPEERS = 32 };
    unsigned remotePids[64]; int nremote = 0;
    void noteRemote(unsigned f) {
        if (!f || isHost || isLocalPlayer(f)) return;
        for (int i = 0; i < nremote; i++) if (remotePids[i] == f) return;
        if (nremote < 64) remotePids[nremote++] = f;
    }
    struct LinkPeer { struct sockaddr_in a; long heard;
        unsigned txSeq, rxExpect; unsigned long txPk, txB, rxPk, rxB, rxLost, rxLate, rxSeq, rttStalls;
        unsigned peerT; long peerTAt; int rttLast; double rttAvg; int rttN; int rttMax;
        unsigned long txB0, rxB0, rxSeq0, rxLost0; long statAt; } lpeers[MAXLPEERS]; int nlpeers = 0;
    pthread_mutex_t kaMu = PTHREAD_MUTEX_INITIALIZER; pthread_t kaThr; volatile int kaRun = 0; int kaFd = -1;
    unsigned long linkStats[3] = {0, 0, 0};
    static long linkNow() { struct timespec ts; clock_gettime(CLOCK_MONOTONIC, &ts); return (long)(ts.tv_sec * 1000L + ts.tv_nsec / 1000000); }
    unsigned linkTx(const struct sockaddr_in& a, size_t n) {
        unsigned q = 0; pthread_mutex_lock(&kaMu);
        for (int i = 0; i < nlpeers; i++) if (sameAddr(lpeers[i].a, a)) { q = ++lpeers[i].txSeq; lpeers[i].txPk++; lpeers[i].txB += n; break; }
        pthread_mutex_unlock(&kaMu); return q;
    }
    void linkRx(const struct sockaddr_in& a, unsigned q, size_t n) {
        pthread_mutex_lock(&kaMu);
        for (int i = 0; i < nlpeers; i++) if (sameAddr(lpeers[i].a, a)) { LinkPeer& L = lpeers[i];
            L.rxPk++; L.rxB += n;
            if (q) { L.rxSeq++; if (!L.rxExpect || q == L.rxExpect) L.rxExpect = q + 1;
                     else if (q > L.rxExpect) { L.rxLost += q - L.rxExpect; L.rxExpect = q + 1; }
                     else { L.rxLate++; if (L.rxLost) L.rxLost--; } }
            break; }
        pthread_mutex_unlock(&kaMu);
    }
    void linkKeep(const struct sockaddr_in& a, const char* p, ssize_t n) {
        if (n < (ssize_t)(sizeof(WireHdr) + 12)) return;
        unsigned t, echo, hold; memcpy(&t, p + 16, 4); memcpy(&echo, p + 20, 4); memcpy(&hold, p + 24, 4);
        const long now = linkNow();
        pthread_mutex_lock(&kaMu);
        for (int i = 0; i < nlpeers; i++) if (sameAddr(lpeers[i].a, a)) { LinkPeer& L = lpeers[i];
            L.peerT = t; L.peerTAt = now;
            if (echo) { int r = (int)((unsigned)now - echo - hold); if (r >= 0 && r < 60000) {
                L.rttLast = r; if (r > L.rttMax) L.rttMax = r;
                if (r > 5000) L.rttStalls++;
                else { L.rttAvg = L.rttN ? 0.8 * L.rttAvg + 0.2 * r : r; L.rttN++; } } }
            break; }
        pthread_mutex_unlock(&kaMu);
    }
    void linkReport() {
        static int on = -1; if (on < 0) on = getenv("BOB_TRACE_NET") ? 1 : 0;
        if (!on) return;
        const long now = linkNow();
        pthread_mutex_lock(&kaMu);
        for (int i = 0; i < nlpeers; i++) { LinkPeer& L = lpeers[i];
            if (!L.statAt) { L.statAt = now; continue; }
            const double dt = (now - L.statAt) / 1000.0; if (dt < 5.0) continue;
            const unsigned long dpk = L.rxSeq - L.rxSeq0, dl = L.rxLost - L.rxLost0;
            fprintf(stderr, "[netstat] %s:%d rtt %d ms (avg %.0f, max %d, n %d, stalls %lu)  loss %.1f%% (%lu of %lu, late %lu)  tx %.0f B/s  rx %.0f B/s\n",
                    inet_ntoa(L.a.sin_addr), (int)ntohs(L.a.sin_port), L.rttLast, L.rttAvg, L.rttMax, L.rttN, L.rttStalls,
                    dpk + dl ? 100.0 * dl / (double)(dpk + dl) : 0.0, dl, dpk + dl, L.rxLate,
                    (L.txB - L.txB0) / dt, (L.rxB - L.rxB0) / dt);
            L.txB0 = L.txB; L.rxB0 = L.rxB; L.rxSeq0 = L.rxSeq; L.rxLost0 = L.rxLost; L.statAt = now; L.rttMax = 0; }
        pthread_mutex_unlock(&kaMu);
        fflush(stderr);
    }
    void watchPeer(const struct sockaddr_in& a) {
        pthread_mutex_lock(&kaMu);
        int i = 0; while (i < nlpeers && !sameAddr(lpeers[i].a, a)) i++;
        if (i == nlpeers && nlpeers < MAXLPEERS) { memset(&lpeers[nlpeers], 0, sizeof lpeers[nlpeers]); lpeers[nlpeers].a = a; nlpeers++; }
        if (i < nlpeers) lpeers[i].heard = linkNow();
        pthread_mutex_unlock(&kaMu);
        startKeepalive();
    }
    void heardFrom(const struct sockaddr_in& a) {
        pthread_mutex_lock(&kaMu);
        for (int i = 0; i < nlpeers; i++) if (sameAddr(lpeers[i].a, a)) { lpeers[i].heard = linkNow(); break; }
        pthread_mutex_unlock(&kaMu);
    }
    void unwatchPeer(const struct sockaddr_in& a) {
        pthread_mutex_lock(&kaMu);
        for (int i = 0; i < nlpeers; i++) if (sameAddr(lpeers[i].a, a)) { lpeers[i] = lpeers[--nlpeers]; break; }
        pthread_mutex_unlock(&kaMu);
    }
    static void* kaMain(void* self) {
        BobDPlay4* me = (BobDPlay4*)self;
        char k0[sizeof(WireHdr) + 12]; WireHdr* kh = (WireHdr*)k0; kh->magic = DPMAGIC; kh->kind = MSG_KEEP; kh->from = 0; kh->to = 0;
        char k[sizeof k0 + 8];
        while (me->kaRun) {
            struct sockaddr_in to[MAXLPEERS]; int n;
            pthread_mutex_lock(&me->kaMu); n = me->nlpeers; for (int i = 0; i < n; i++) to[i] = me->lpeers[i].a; pthread_mutex_unlock(&me->kaMu);
            for (int i = 0; i < n; i++) {
                unsigned t = (unsigned)linkNow(), echo = 0, hold = 0;
                pthread_mutex_lock(&me->kaMu);
                for (int p = 0; p < me->nlpeers; p++) if (sameAddr(me->lpeers[p].a, to[i])) {
                    echo = me->lpeers[p].peerT; hold = echo ? (unsigned)(linkNow() - me->lpeers[p].peerTAt) : 0; me->lpeers[p].txPk++; me->lpeers[p].txB += sizeof k0; break; }
                pthread_mutex_unlock(&me->kaMu);
                memcpy(k0 + 16, &t, 4); memcpy(k0 + 20, &echo, 4); memcpy(k0 + 24, &hold, 4);
                size_t kn = bob_frame(k0, sizeof k0, k, sizeof k, 0);
                bob_wire_send(me->kaFd, k, kn, to[i]); me->linkStats[0]++; }
            for (int s = 0; s < 10 && me->kaRun; s++) usleep(100000);
        }
        return 0;
    }
    void startKeepalive() {
        if (kaRun || fd < 0 || getenv("BOB_NET_NOKEEPALIVE")) return;
        kaFd = fd; kaRun = 1;
        if (pthread_create(&kaThr, 0, kaMain, this) != 0) kaRun = 0;
    }
    void stopKeepalive() { if (kaRun) { kaRun = 0; pthread_join(kaThr, 0); } }
    void injectDestroy(DPID pid) {
        DPMSG_DESTROYPLAYERORGROUP m; memset(&m, 0, sizeof m);
        m.dwType = DPSYS_DESTROYPLAYERORGROUP; m.dwPlayerType = DPPLAYERTYPE_PLAYER; m.dpId = pid;
        qpush(0, 0, (const char*)&m, sizeof m);
    }
    void injectSessionLost() {
        DPMSG_SESSIONLOST m; memset(&m, 0, sizeof m); m.dwType = DPSYS_SESSIONLOST;
        qpush(0, 0, (const char*)&m, sizeof m);
    }
    void peerGone(const struct sockaddr_in a, const char* why) {
        unwatchPeer(a);
        for (size_t i = 0; i < rlinks.size(); i++) if (sameAddr(rlinks[i].a, a)) { rlinks.erase(rlinks.begin() + i); break; }
        if (!isHost) {
            fprintf(stderr, "[net] the host %s:%d %s; leaving the session (%d remote player(s) removed)\n", inet_ntoa(a.sin_addr), (int)ntohs(a.sin_port), why, nremote), fflush(stderr);
            { char msg[300]; snprintf(msg, sizeof msg, "The host stopped answering: nothing was heard from it for %d seconds. "
                  "The session has ended.", bob_net_timeout_ms() / 1000);
              bob_string_override(BOB_IDS_NOTSESSION, msg); bob_net_host_lost = 1; }
            for (int i = 0; i < nremote; i++) injectDestroy((DPID)remotePids[i]);
            nremote = 0;
            injectSessionLost(); return;
        }
        for (int ci = 0; ci < ncpid; ) {
            if (!sameAddr(cpid[ci].addr, a)) { ci++; continue; }
            DPID pid = cpid[ci].pid;
            fprintf(stderr, "[net] player %u at %s:%d %s; removed from the session\n", (unsigned)pid, inet_ntoa(a.sin_addr), (int)ntohs(a.sin_port), why), fflush(stderr);
            injectDestroy(pid);
            WireHdr g; g.magic = DPMAGIC; g.kind = MSG_GONE; g.from = (unsigned)DPID_SERVERPLAYER; g.to = (unsigned)pid;
            pthread_mutex_lock(&kaMu); struct sockaddr_in to[MAXLPEERS]; int n = nlpeers; for (int i = 0; i < n; i++) to[i] = lpeers[i].a; pthread_mutex_unlock(&kaMu);
            for (int r = 0; r < 3; r++) for (int i = 0; i < n; i++) rawsend(&g, sizeof g, to[i]);
            cpid[ci] = cpid[--ncpid];
        }
    }
    void linkCheck() {
        const long now = linkNow(); const int tmo = bob_net_timeout_ms();
        for (;;) {
            struct sockaddr_in dead; int found = 0;
            pthread_mutex_lock(&kaMu);
            for (int i = 0; i < nlpeers; i++) if (now - lpeers[i].heard > tmo) { dead = lpeers[i].a; found = 1; break; }
            pthread_mutex_unlock(&kaMu);
            if (!found) return;
            char why[64]; snprintf(why, sizeof why, "timed out (nothing heard for %d s)", tmo / 1000);
            linkStats[1]++; peerGone(dead, why);
        }
    }
    enum { MAXCLIENTPIDS = 64 };
    int routesChecked = 0;
    void routesAssign(const char* buf, ssize_t n) {
        if (routesChecked) return;
        routesChecked = 1;
        char t[128] = ""; int l = (int)(n - (ssize_t)sizeof(WireHdr)); if (l > 127) l = 127;
        if (l > 0) { memcpy(t, buf + sizeof(WireHdr), (size_t)l); t[l] = 0; }
        bob_pr_session_check(strncmp(t, "routes1 ", 8) == 0 ? t : NULL, "the host");
    }
    struct ClientPid { DPID pid; struct sockaddr_in addr; } cpid[MAXCLIENTPIDS]; int ncpid;
    void learnClient(DPID pid, const struct sockaddr_in& a) {
        if (!pid || getenv("BOB_DPLAY_SINGLEPEER")) return;
        for (int i = 0; i < ncpid; i++) if (cpid[i].pid == pid) { cpid[i].addr = a; return; }
        if (ncpid < MAXCLIENTPIDS) { cpid[ncpid].pid = pid; cpid[ncpid].addr = a; ncpid++;
            DPT("star: client pid %u at %s:%d (%d known)\n", (unsigned)pid, inet_ntoa(a.sin_addr), (int)ntohs(a.sin_port), ncpid); }
    }
    const struct sockaddr_in* clientAddr(DPID pid) const {
        for (int i = 0; i < ncpid; i++) if (cpid[i].pid == pid) return &cpid[i].addr;
        return 0;
    }
    static bool sameAddr(const struct sockaddr_in& a, const struct sockaddr_in& b) {
        return a.sin_addr.s_addr == b.sin_addr.s_addr && a.sin_port == b.sin_port;
    }
    int fanOut(const void* pkt, size_t n, const struct sockaddr_in* skip, bool reliable = false) {
        int sent = 0;
        for (int i = 0; i < ncpid; i++) {
            bool dup = false;
            for (int j = 0; j < i; j++) if (sameAddr(cpid[j].addr, cpid[i].addr)) { dup = true; break; }
            if (dup || (skip && sameAddr(cpid[i].addr, *skip))) continue;
            if (xmit((const char*)pkt, n, cpid[i].addr, reliable) > 0) sent++;
        }
        return sent;
    }
    int  nclients() const {
        int n = 0;
        for (int i = 0; i < ncpid; i++) { bool dup = false; for (int j = 0; j < i; j++) if (sameAddr(cpid[j].addr, cpid[i].addr)) dup = true; if (!dup) n++; }
        return n;
    }
    char sessName[128];
    GUID sessGuid;
    char offers[8][128]; int offerCount = 0;
    QMsg q[MAXQ]; int qh, qt;

    static bool isAnnounce(const char* d, unsigned n) {
        if (n < 4) return false;
        unsigned id; memcpy(&id, d, 4);
        return id == 0x08u;
    }
    void noteAnnounce(const char* stage, unsigned f, unsigned t, const char* d, unsigned n) {
        if (!isAnnounce(d, n) || !getenv("BOB_TRACE_IAMIN")) return;
        fprintf(stderr, "[iamin-wire] %s from=%u to=%u len=%u\n", stage, f, t, n);
        fflush(stderr);
    }

    void qpush(unsigned f, unsigned t, const char* d, unsigned n) { Lk _lk(mtx);
        int nx = (qt + 1) % MAXQ;
        if (nx == qh) {
            DPT("queue full, dropping a packet\n");
            if (getenv("BOB_TRACE_AGG")) {
                static long nd = 0; static time_t last = 0; time_t now = 0; ::time(&now); nd++;
                if (now != last) { last = now;
                    fprintf(stderr, "[agg] shim queue FULL: dropped %ld packets/s (MAXQ=%d)\n", nd, MAXQ);
                    fflush(stderr); nd = 0; }
            }
            return;
        }
        if (n > sizeof(q[qt].data)) fprintf(stderr, "[dplay] queue: %u-byte message TRUNCATED to %u\n", n, (unsigned)sizeof(q[qt].data));
        q[qt].from = f; q[qt].to = t; q[qt].len = n > sizeof(q[qt].data) ? sizeof(q[qt].data) : n;
        memcpy(q[qt].data, d, q[qt].len); qt = nx;
        noteAnnounce("QUEUED", f, t, d, n);
    }
    int qcount() const { return (qt - qh + MAXQ) % MAXQ; }

    struct RelOut  { unsigned seq; unsigned long first, last; int tries; std::vector<char> pkt; };
    struct RelLink { struct sockaddr_in a; unsigned nextSeq, expect; std::deque<RelOut> out;
                     std::map<unsigned, std::vector<char> > held; };
    std::vector<RelLink> rlinks;
    unsigned long relStats[4] = {0,0,0,0};
    static unsigned long relNow() { struct timespec ts; clock_gettime(CLOCK_MONOTONIC, &ts);
                                    return ts.tv_sec * 1000ul + ts.tv_nsec / 1000000; }
    static bool relOff() { static int o = -1; if (o < 0) o = getenv("BOB_NO_RELIABLE") ? 1 : 0; return o != 0; }
    RelLink& rlink(const struct sockaddr_in& a) {
        for (size_t i = 0; i < rlinks.size(); i++) if (sameAddr(rlinks[i].a, a)) return rlinks[i];
        RelLink L; L.a = a; L.nextSeq = 1; L.expect = 1; rlinks.push_back(L); return rlinks.back();
    }
    static void corrupt(char* b, size_t n) {
        static int pc = -1; if (pc < 0) { const char* e = getenv("BOB_NET_CORRUPT"); pc = e ? atoi(e) : 0; }
        if (pc > 0 && (rand() % 100) < pc) { size_t bit = (size_t)rand() % (n * 8); b[bit / 8] ^= (char)(1 << (bit % 8)); }
    }
    ssize_t rawsend(const void* p, size_t n, const struct sockaddr_in& a) {
        static int loss = -1; if (loss < 0) { const char* e = getenv("BOB_NET_LOSS"); loss = e ? atoi(e) : 0; }
        const bool lose = loss > 0 && (rand() % 100) < loss;
        linkReport();
        if (n >= sizeof(WireHdr)) {
            char fb[BOB_NET_FRAMEBUF]; const bool leg = bob_legacy_kind(((const WireHdr*)p)->kind);
            size_t fn = leg ? bob_frame_legacy(p, n, fb, sizeof fb) : bob_frame(p, n, fb, sizeof fb, linkTx(a, n));
            if (lose) return (ssize_t)n;
            if (fn) { corrupt(fb, fn); return bob_wire_send(fd, fb, fn, a) - (ssize_t)(fn - n); }
        }
        if (lose) return (ssize_t)n;
        return bob_wire_send(fd, p, n, a);
    }
    ssize_t xmit(const char* pkt, size_t n, const struct sockaddr_in& a, bool reliable) {
        if (!reliable || relOff() || n < sizeof(WireHdr)) return rawsend(pkt, n, a);
        RelLink& L = rlink(a);
        RelOut o; o.seq = L.nextSeq++; o.first = o.last = relNow(); o.tries = 0;
        o.pkt.resize(n + 4);
        memcpy(&o.pkt[0], pkt, sizeof(WireHdr));
        ((WireHdr*)&o.pkt[0])->kind = MSG_RDATA;
        memcpy(&o.pkt[sizeof(WireHdr)], &o.seq, 4);
        memcpy(&o.pkt[sizeof(WireHdr) + 4], pkt + sizeof(WireHdr), n - sizeof(WireHdr));
        L.out.push_back(o); relStats[0]++;
        rawsend(&L.out.back().pkt[0], L.out.back().pkt.size(), a);
        return (ssize_t)n;
    }
    void relAck(const struct sockaddr_in& a, unsigned seq) {
        for (size_t i = 0; i < rlinks.size(); i++) if (sameAddr(rlinks[i].a, a)) {
            std::deque<RelOut>& q = rlinks[i].out;
            for (size_t k = 0; k < q.size(); k++) if (q[k].seq == seq) { q.erase(q.begin() + k); break; }
            return;
        }
    }
    void relService() {
        static unsigned long lastSvc = 0, lastLog = 0; unsigned long now = relNow();
        if (now - lastSvc < 20) return; lastSvc = now;
        static int giveupMs = -1; if (giveupMs < 0) { const char* e = getenv("BOB_REL_GIVEUP_MS"); giveupMs = e ? atoi(e) : 20000; }
        for (size_t i = 0; i < rlinks.size(); i++) {
            std::deque<RelOut>& q = rlinks[i].out;
            for (size_t k = 0; k < q.size(); ) {
                RelOut& o = q[k];
                unsigned long rto = 150ul << (o.tries < 3 ? o.tries : 3);
                if (now - o.first > (unsigned long)giveupMs) {
                    relStats[3]++;
                    DPT("[rel] GAVE UP seq %u to %s:%d after %d tries\n", o.seq, inet_ntoa(rlinks[i].a.sin_addr), (int)ntohs(rlinks[i].a.sin_port), o.tries);
                    q.erase(q.begin() + k); continue;
                }
                if (now - o.last >= rto) { rawsend(&o.pkt[0], o.pkt.size(), rlinks[i].a); o.last = now; o.tries++; relStats[1]++; }
                k++;
            }
        }
        if (now - lastLog > 10000 && (relStats[0] || relStats[1])) { lastLog = now;
            size_t pend = 0; for (size_t i = 0; i < rlinks.size(); i++) pend += rlinks[i].out.size();
            DPT("[rel] sent=%lu resent=%lu delivered=%lu gaveup=%lu pending=%zu links=%zu\n",
                relStats[0], relStats[1], relStats[2], relStats[3], pend, rlinks.size()); }
    }
    void relRecv(const char* buf, ssize_t n, const struct sockaddr_in& from) {
        if (n < (ssize_t)(sizeof(WireHdr) + 4)) return;
        unsigned seq; memcpy(&seq, buf + sizeof(WireHdr), 4);
        WireHdr ack; ack.magic = DPMAGIC; ack.kind = MSG_ACK; ack.from = 0; ack.to = seq;
        rawsend(&ack, sizeof(ack), from);
        RelLink& L = rlink(from);
        if (seq < L.expect || L.held.count(seq)) return;
        std::vector<char> d((size_t)n - 4);
        memcpy(&d[0], buf, sizeof(WireHdr)); ((WireHdr*)&d[0])->kind = MSG_DATA;
        memcpy(&d[sizeof(WireHdr)], buf + sizeof(WireHdr) + 4, (size_t)n - sizeof(WireHdr) - 4);
        if (seq != L.expect) { if (L.held.size() < 8192) L.held[seq] = d; return; }
        std::vector<std::vector<char> > ready; ready.push_back(d); L.expect++;
        for (;;) { std::map<unsigned, std::vector<char> >::iterator it = L.held.find(L.expect);
                   if (it == L.held.end()) break; ready.push_back(it->second); L.held.erase(it); L.expect++; }
        for (size_t r = 0; r < ready.size(); r++) { relStats[2]++; handleData(&ready[r][0], (ssize_t)ready[r].size(), from, true); }
    }
    void handleData(char* buf, ssize_t n, const struct sockaddr_in& from, bool reliable) {
        WireHdr* h = (WireHdr*)buf;
                if (isHost && !getenv("BOB_DPLAY_SINGLEPEER")) {
                    learnClient((DPID)h->from, from);
                    const struct sockaddr_in* dst = clientAddr((DPID)h->to);
                    if (dst) {
                        if (!sameAddr(*dst, from)) xmit(buf, (size_t)n, *dst, reliable);
                    } else if (!isLocalPlayer((unsigned)h->to)) {
                        int f = fanOut(buf, (size_t)n, &from, reliable);
                        if (f) DPT("star: forwarded %d bytes pid %u -> %u to %d other client(s)\n", (int)(n - sizeof(WireHdr)), h->from, h->to, f);
                    }
                    if (dst && !isLocalPlayer((unsigned)h->to)) return;
                }
                if (!isHost && ngroups == 0 && h->to != 0 && !isLocalPlayer((unsigned)h->to)
                    && !getenv("BOB_MP_PREJOIN_GROUP")) {
                    static long nd = 0; static time_t last = 0; time_t now = 0; ::time(&now); nd++;
                    if (now != last) { last = now; DPT("pre-login: dropped %ld group packet(s)/s (to=%u) -- not a member yet\n", nd, (unsigned)h->to); nd = 0; }
                    return;
                }
                noteRemote(h->from);
                qpush(h->from, h->to, buf + sizeof(WireHdr), (unsigned)(n - sizeof(WireHdr)));
                DPT("received %d data bytes from pid %u\n", (int)(n - sizeof(WireHdr)), h->from);
    }
    void pump() { Lk _lk(mtx);
        if (fd < 0) return;
        relService();
        char buf[BOB_NET_FRAMEBUF];
        { static unsigned long npump = 0, lastms = 0; npump++;
          struct timespec ts; clock_gettime(CLOCK_MONOTONIC, &ts); unsigned long ms = ts.tv_sec * 1000ul + ts.tv_nsec / 1000000;
          if (ms - lastms > 10000) { lastms = ms; DPT("pump alive: %lu call(s), isHost=%d\n", npump, isHost); } }
        for (;;) {
            struct sockaddr_in from; socklen_t fl = sizeof(from);
            ssize_t n = recvfrom(fd, buf, sizeof(buf), 0, (struct sockaddr*)&from, &fl);
            if (n < (ssize_t)sizeof(WireHdr)) { linkCheck(); break; }
            { unsigned q = 0; if (!bob_unframe(buf, &n, &q)) continue;
              linkRx(from, q, (size_t)n); }
            WireHdr* h = (WireHdr*)buf;
            if (h->magic != DPMAGIC) continue;
            heardFrom(from);
            if (h->kind == MSG_KEEP) { linkKeep(from, buf, n); continue; }
            if (h->kind == MSG_BYE && isHost) { linkStats[2]++; peerGone(from, "left the session"); continue; }
            if (h->kind == MSG_GONE && !isHost) {
                fprintf(stderr, "[net] the host reports player %u gone; removed from the session\n", h->to), fflush(stderr);
                injectDestroy((DPID)h->to); continue; }
            if (h->kind == MSG_PROBE && isHost) {
                char out[sizeof(WireHdr) + sizeof(sessName)];
                WireHdr* oh = (WireHdr*)out;
                oh->magic = DPMAGIC; oh->kind = MSG_OFFER; oh->from = 0; oh->to = 0;
                memcpy(out + sizeof(WireHdr), sessName, sizeof(sessName));
                rawsend(out, sizeof(out), from);
                DPT("probe from a client -> offered session \"%s\"\n", sessName);
            } else if (h->kind == MSG_JOIN && isHost) {
                { char jb[65] = ""; int bl = (int)(n - (ssize_t)sizeof(WireHdr));
                  if (bl > 0) { if (bl > 64) bl = 64; memcpy(jb, buf + sizeof(WireHdr), bl); jb[bl] = 0; }
                  if (strcmp(jb, bob_wire_id()) != 0 && !getenv("BOB_NET_ANY_BUILD")) {
                      char out[sizeof(WireHdr) + 64]; WireHdr* oh = (WireHdr*)out;
                      oh->magic = DPMAGIC; oh->kind = MSG_REFUSE; oh->from = 0; oh->to = 0;
                      int ml = (int)strlen(bob_wire_id()); if (ml > 64) ml = 64;
                      memcpy(out + sizeof(WireHdr), bob_wire_id(), ml);
                      rawsend(out, sizeof(WireHdr) + ml, from);
                      fprintf(stderr, "[dplay] refused a join from %s: build %s, ours %s\n", inet_ntoa(from.sin_addr),
                              *jb ? jb : "unknown", bob_wire_id()), fflush(stderr);
                      {
                          static char lastkey[160] = ""; static time_t lastt = 0;
                          char key[160]; snprintf(key, sizeof key, "%s|%s", inet_ntoa(from.sin_addr), jb);
                          time_t now = time(0);
                          if (strcmp(key, lastkey) || now - lastt >= 30) {
                              snprintf(lastkey, sizeof lastkey, "%s", key); lastt = now;
                              int jp = 1; char jbuild[65] = ""; bob_split_wire_id(jb, &jp, jbuild, sizeof jbuild);
                              char mine[96], theirs[96];
                              bob_release_words(mine, sizeof mine, bob_build());
                              bob_release_words(theirs, sizeof theirs, jbuild);
                              if (jp != (int)BOB_NET_PROTO && !strcmp(jbuild, bob_build()))
                                  snprintf(bob_join_refused_host_note, sizeof bob_join_refused_host_note,
                                           "A player at %s could not join: different network versions of the same release (this computer's %d, theirs %d). "
                                           "All players need the same release.", inet_ntoa(from.sin_addr), (int)BOB_NET_PROTO, jp);
                              else
                                  snprintf(bob_join_refused_host_note, sizeof bob_join_refused_host_note,
                                           "A player at %s could not join: different Serious Games Week releases: this computer has %s, the other computer has %s. "
                                           "All players need the same release.", inet_ntoa(from.sin_addr), mine, theirs);
                              snprintf(bob_join_refused_host_lines[0], sizeof bob_join_refused_host_lines[0], "A player at %s could not join.", inet_ntoa(from.sin_addr));
                              if (jp != (int)BOB_NET_PROTO && !strcmp(jbuild, bob_build()))
                                  snprintf(bob_join_refused_host_lines[1], sizeof bob_join_refused_host_lines[1], "Other network version (this computer %d, theirs %d).", (int)BOB_NET_PROTO, jp);
                              else
                                  snprintf(bob_join_refused_host_lines[1], sizeof bob_join_refused_host_lines[1], "Other release: this computer %.30s, theirs %.30s.", mine, theirs);
                              bob_join_refused_host_seq++;
                          }
                      }
                      continue;
                  } }
                if (bob_auth_locked() && !bob_auth_ok(&from)) {
                    char t[220]; int ch = bob_auth_challenge(&from, t, sizeof t);
                    char out[sizeof(WireHdr) + 220]; WireHdr* oh = (WireHdr*)out;
                    oh->magic = DPMAGIC; oh->kind = ch ? MSG_AUTHCH : MSG_PWREFUSE; oh->from = 0; oh->to = 0;
                    int tl = (int)strlen(t); memcpy(out + sizeof(WireHdr), t, tl);
                    rawsend(out, sizeof(WireHdr) + tl, from);
                    DPT("join from %s: %s\n", inet_ntoa(from.sin_addr), ch ? "asked for the password" : t);
                    continue;
                }
                char rtok[128]; const char* ptok = NULL;
                { int bl = (int)(n - (ssize_t)sizeof(WireHdr)); if (bl > 0) ptok = bob_routes_peer_token(buf + sizeof(WireHdr), bl, rtok, sizeof rtok); }
                { bool known = false; for (int ci = 0; ci < ncpid; ci++) if (sameAddr(cpid[ci].addr, from)) known = true;
                  if (!known) {
                      char who[64]; snprintf(who, sizeof who, "the guest at %s:%d", inet_ntoa(from.sin_addr), (int)ntohs(from.sin_port));
                      char mine[128]; snprintf(mine, sizeof mine, "%s", bob_routes_token());
                      int pon = ptok && strstr(ptok, " on=1 ") != NULL, hon = strstr(mine, " on=1 ") != NULL;
                      if (bob_pr_applied() && hon && !(pon && !strcmp(strstr(ptok, " on="), strstr(mine, " on=")))) {
                          char out[sizeof(WireHdr) + 64]; WireHdr* oh = (WireHdr*)out;
                          oh->magic = DPMAGIC; oh->kind = MSG_REFUSE; oh->from = 0; oh->to = 0;
                          int ml = (int)strlen(bob_wire_id()); if (ml > 64) ml = 64;
                          memcpy(out + sizeof(WireHdr), bob_wire_id(), ml);
                          rawsend(out, sizeof(WireHdr) + ml, from);
                          fprintf(stderr, "[routes] refused a join from %s: its convoy-route switch (%s) differs from this running mission's (%s)\n",
                                  who, ptok ? ptok : "none", mine), fflush(stderr);
                          continue;
                      }
                      const int wason = !bob_pr_vetoed();
                      if (!bob_pr_session_check(ptok, who) && wason && hon) {
                          WireHdr ro; ro.magic = DPMAGIC; ro.kind = MSG_ROUTESOFF; ro.from = (unsigned)DPID_SERVERPLAYER; ro.to = 0;
                          for (int r = 0; r < 3; r++) for (int ci = 0; ci < ncpid; ci++) rawsend(&ro, sizeof ro, cpid[ci].addr);
                      }
                  } }
                peer = from; havePeer = 1;
                { bool known = false;
                  for (int ci = 0; ci < ncpid; ci++) if (sameAddr(cpid[ci].addr, from)) {
                      char am[sizeof(WireHdr) + 96]; WireHdr& ah = *(WireHdr*)am; ah.magic = DPMAGIC; ah.kind = MSG_ASSIGN; ah.from = (unsigned)DPID_SERVERPLAYER; ah.to = (unsigned)cpid[ci].pid;
                      { int tl = (int)strlen(bob_routes_token()); if (tl > 95) tl = 95; memcpy(am + sizeof(WireHdr), bob_routes_token(), tl);
                        rawsend(am, sizeof(WireHdr) + tl, from); } known = true; watchPeer(from);
                      DPT("repeat JOIN from %s:%d -> re-sent pid %u\n", inet_ntoa(from.sin_addr), (int)ntohs(from.sin_port), (unsigned)cpid[ci].pid);
                      break; }
                  if (known) continue; }
                DPID given = nextPid++;
                if (njoined < 32) joined[njoined++] = given;
                learnClient(given, from);
                watchPeer(from);
                for (int gi = 0; gi < ngroups; gi++)
                    if (gmembers[gi] < 32)
                    {
                        gplayers[gi][gmembers[gi]++] = given;
                        DPT("auto-added joining pid %u to group %u (%d members)\n",
                            (unsigned)given, (unsigned)groups[gi], gmembers[gi]);
                    }
                char am[sizeof(WireHdr) + 96]; WireHdr& ah = *(WireHdr*)am; ah.magic = DPMAGIC; ah.kind = MSG_ASSIGN;
                ah.from = (unsigned)DPID_SERVERPLAYER; ah.to = (unsigned)given;
                { int tl = (int)strlen(bob_routes_token()); if (tl > 95) tl = 95; memcpy(am + sizeof(WireHdr), bob_routes_token(), tl);
                  rawsend(am, sizeof(WireHdr) + tl, from); }
                DPT("client joined from %s:%d -> assigned pid %u\n",
                    inet_ntoa(from.sin_addr), (int)ntohs(from.sin_port), (unsigned)given);
            } else if (h->kind == MSG_OFFER && !isHost) {
                const char* nm = (const char*)buf + sizeof(WireHdr);
                size_t maxn = (size_t)n - sizeof(WireHdr);
                if (maxn > 0) { char tmpn[128]; size_t cn = strnlen(nm, maxn); if (cn > 127) cn = 127;
                                memcpy(tmpn, nm, cn); tmpn[cn] = 0; sgw_remember_offer(tmpn, from); }
                if (maxn > 0 && offerCount < (int)(sizeof(offers)/sizeof(offers[0]))) {
                    size_t cn = strnlen(nm, maxn);
                    if (cn >= sizeof(offers[0])) cn = sizeof(offers[0]) - 1;
                    memcpy(offers[offerCount], nm, cn); offers[offerCount][cn] = 0;
                    offerCount++;
                    DPT("cached a session offer \"%s\" seen outside EnumSessions\n", offers[offerCount-1]);
                }
            } else if (h->kind == MSG_AUTHAN && isHost) {
                char a[80] = ""; int bl = (int)(n - (ssize_t)sizeof(WireHdr)); if (bl > 79) bl = 79;
                if (bl > 0) { memcpy(a, buf + sizeof(WireHdr), bl); a[bl] = 0; }
                char why[200]; int wrong = 0;
                if (!bob_auth_check(&from, a, why, sizeof why, &wrong)) {
                    char out[sizeof(WireHdr) + 200]; WireHdr* oh = (WireHdr*)out;
                    oh->magic = DPMAGIC; oh->kind = MSG_PWREFUSE; oh->from = 0; oh->to = 0;
                    int tl = (int)strlen(why); memcpy(out + sizeof(WireHdr), why, tl);
                    rawsend(out, sizeof(WireHdr) + tl, from);
                    fprintf(stderr, "[net] refused a join from %s: %s\n", inet_ntoa(from.sin_addr), why), fflush(stderr);
                    if (wrong) {
                        snprintf(bob_join_refused_host_note, sizeof bob_join_refused_host_note, "A player at %s could not join: wrong password.", inet_ntoa(from.sin_addr));
                        snprintf(bob_join_refused_host_lines[0], sizeof bob_join_refused_host_lines[0], "A player at %s could not join.", inet_ntoa(from.sin_addr));
                        snprintf(bob_join_refused_host_lines[1], sizeof bob_join_refused_host_lines[1], "Wrong password.");
                        bob_join_refused_host_seq++;
                    }
                } else fprintf(stderr, "[net] %s gave the session password\n", inet_ntoa(from.sin_addr)), fflush(stderr);
            } else if (h->kind == MSG_AUTHCH && !isHost) {
                char ch[220] = ""; int bl = (int)(n - (ssize_t)sizeof(WireHdr)); if (bl > 219) bl = 219;
                if (bl > 0) { memcpy(ch, buf + sizeof(WireHdr), bl); ch[bl] = 0; }
                static char a[200];
                if (bob_auth_answer(ch, a, sizeof a)) {
                    char out[sizeof(WireHdr) + 80]; WireHdr* oh = (WireHdr*)out;
                    oh->magic = DPMAGIC; oh->kind = MSG_AUTHAN; oh->from = 0; oh->to = 0;
                    int tl = (int)strlen(a); memcpy(out + sizeof(WireHdr), a, tl);
                    rawsend(out, sizeof(WireHdr) + tl, from);
                    authAnswered = 1;
                } else {
                    bob_string_override(BOB_IDS_NOTSESSION, a);
                    refused = 1;
                    fprintf(stderr, "[dplay] %s\n", a), fflush(stderr);
                }
            } else if (h->kind == MSG_PWREFUSE && !isHost) {
                static char why[260]; int bl = (int)(n - (ssize_t)sizeof(WireHdr)); if (bl > 259) bl = 259;
                why[0] = 0; if (bl > 0) { memcpy(why, buf + sizeof(WireHdr), bl); why[bl] = 0; }
                bob_string_override(BOB_IDS_NOTSESSION, why);
                refused = 1;
                fprintf(stderr, "[dplay] %s\n", why), fflush(stderr);
            } else if (isHost && (h->kind == MSG_DATA || h->kind == MSG_RDATA) && bob_auth_locked() && !bob_auth_ok(&from)) {
            } else if (h->kind == MSG_REFUSE && !isHost) {
                char hb[65] = ""; int bl = (int)(n - (ssize_t)sizeof(WireHdr));
                if (bl > 0) { if (bl > 64) bl = 64; memcpy(hb, buf + sizeof(WireHdr), bl); hb[bl] = 0; }
                char why[400]; int hp = 1; char hbuild[65] = ""; bob_split_wire_id(hb, &hp, hbuild, sizeof hbuild);
                char mine[96], theirs[96];
                bob_release_words(mine, sizeof mine, bob_build());
                bob_release_words(theirs, sizeof theirs, hbuild);
                if (hp != (int)BOB_NET_PROTO && !strcmp(hbuild, bob_build()))
                    snprintf(why, sizeof why, "Different network versions of the same release (the host's %d, this computer's %d). "
                             "All players need the same release.", hp, (int)BOB_NET_PROTO);
                else
                    snprintf(why, sizeof why, "Different Serious Games Week releases: this computer has %s, the other computer has %s. "
                             "All players need the same release.", mine, theirs);
                bob_string_override(BOB_IDS_NOTSESSION, why);
                refused = 1; bob_join_refused_build = 1;
                fprintf(stderr, "[dplay] %s\n", why), fflush(stderr);
            } else if (h->kind == MSG_ASSIGN && !isHost) {
                assignedPid = (DPID)h->to;
                DPT("host assigned us pid %u\n", (unsigned)assignedPid);
                routesAssign(buf, n);
            } else if (h->kind == MSG_ROUTESOFF && !isHost) {
                bob_pr_session_veto("the host turned it off (another guest's switch or roads file differs)");
            } else if (h->kind == MSG_DATA) {
                handleData(buf, n, from, false);
            } else if (h->kind == MSG_RDATA) {
                relRecv(buf, n, from);
            } else if (h->kind == MSG_ACK) {
                relAck(from, h->to);
            }
        }
    }
    int mksock(int bindIt) {
        fd = socket(AF_INET, SOCK_DGRAM, 0);
        if (fd < 0) return 0;
        int on = 1;
        setsockopt(fd, SOL_SOCKET, SO_REUSEADDR, &on, sizeof(on));
        setsockopt(fd, SOL_SOCKET, SO_BROADCAST, &on, sizeof(on));
        { int b = 4 * 1024 * 1024; const char* e = getenv("BOB_UDP_BUF"); if (e && atoi(e) > 0) b = atoi(e);
          setsockopt(fd, SOL_SOCKET, SO_RCVBUF, &b, sizeof(b)); setsockopt(fd, SOL_SOCKET, SO_SNDBUF, &b, sizeof(b)); }
        fcntl(fd, F_SETFL, fcntl(fd, F_GETFL, 0) | O_NONBLOCK);
        if (bindIt) {
            struct sockaddr_in a; memset(&a, 0, sizeof(a));
            a.sin_family = AF_INET; a.sin_addr.s_addr = htonl(INADDR_ANY); a.sin_port = htons(dp_port());
            if (bind(fd, (struct sockaddr*)&a, sizeof(a)) != 0) {
                DPT("bind(%d) failed: %s\n", dp_port(), strerror(errno));
                close(fd); fd = -1; return 0;
            }
            DPT("host bound to UDP %d\n", dp_port());
        }
        return 1;
    }
public:
    BobDPlay4() : ref(1), fd(-1), isHost(0), nextPid(DPID_SERVERPLAYER), myPid(0), nlocal(0), assignedPid(0),
                  havePeer(0), ncpid(0), ngroups(0), njoined(0), qh(0), qt(0) {
        memset(&peer, 0, sizeof(peer)); memset(sessName, 0, sizeof(sessName));
        memset(&sessGuid, 0, sizeof(sessGuid));
    }
    ~BobDPlay4() { if (fd >= 0) close(fd); }

    HRESULT STDMETHODCALLTYPE QueryInterface(REFIID riid, LPVOID* ppvObj) override {
        (void)riid; if (!ppvObj) return E_POINTER;
        *ppvObj = (LPVOID)this; ref++; return DP_OK;
    }
    ULONG STDMETHODCALLTYPE AddRef() override { return (ULONG)++ref; }
    ULONG STDMETHODCALLTYPE Release() override {
        int r = --ref; DPT("Release -> ref=%d\n", r);
        if (r <= 0) { delete this; return 0; }
        return (ULONG)r;
    }

    HRESULT STDMETHODCALLTYPE EnumConnections(LPCGUID, LPDPENUMCONNECTIONSCALLBACK cb,
                                              LPVOID ctx, DWORD) override {
        DPT("EnumConnections -> 1 provider\n");
        if (cb) {
            DPNAME nm; memset(&nm, 0, sizeof(nm));
            nm.dwSize = sizeof(nm); nm.lpszShortNameA = g_tcpName; nm.lpszLongNameA = g_tcpName;
            cb(&g_tcpGuid, (LPVOID)g_tcpBlob, sizeof(g_tcpBlob), &nm, 0, ctx);
        }
        return DP_OK;
    }
    HRESULT STDMETHODCALLTYPE InitializeConnection(LPVOID lpConnection, DWORD) override {
        (void)lpConnection;
        DPT("InitializeConnection (TCP/IP provider selected)\n");
        return DP_OK;
    }

    HRESULT STDMETHODCALLTYPE Open(LPDPSESSIONDESC2 d, DWORD flags) override { Lk _lk(mtx);
        if (flags & DPOPEN_CREATE) {
            isHost = 1;
            if (d && d->lpszSessionNameA) { strncpy(sessName, d->lpszSessionNameA, sizeof(sessName)-1); }
            else strncpy(sessName, "Combat Flight Sim 1940", sizeof(sessName)-1);
            if (d) sessGuid = d->guidInstance;
            if (!mksock(1)) return DPERR_CANTCREATEPLAYER;
            DPT("Open(CREATE) session \"%s\"\n", sessName);
            fprintf(stderr, "[net] hosting as %s, peer timeout %d s\n", bob_wire_id(), bob_net_timeout_ms() / 1000), fflush(stderr);
            sgw_announce_start(SGW_GAME_ID, dp_port(), sessName);
            sgw_lan_beacon_start(SGW_GAME_ID, dp_port(), sessName);
            return DP_OK;
        }
        if (flags & DPOPEN_JOIN) {
            isHost = 0;
            if (!mksock(0)) return DPERR_NOCONNECTION;
            memset(&peer, 0, sizeof(peer));
            peer.sin_family = AF_INET; peer.sin_port = htons(dp_port());
            peer.sin_addr.s_addr = inet_addr(dp_host());
            if (const struct sockaddr_in* oa = sgw_offer_for(d)) peer = *oa;
            DPT("Open(JOIN): session desc guid %08lx/%u, %d offer(s) known\n", d ? (unsigned long)d->guidInstance.Data1 : 0ul,
                d ? (unsigned)d->guidInstance.Data2 : 0u, g_noffers);
            havePeer = 1;
            bob_string_override(BOB_IDS_NOTSESSION, NULL); refused = 0;
            routesChecked = 0;
            char jmsg[sizeof(WireHdr) + 64 + 1 + 96]; WireHdr& h = *(WireHdr*)jmsg;
            h.magic = DPMAGIC; h.kind = MSG_JOIN; h.from = 0; h.to = 0;
            int jl = (int)strlen(bob_wire_id()); if (jl > 64) jl = 64;
            memcpy(jmsg + sizeof(WireHdr), bob_wire_id(), jl);
            { const char* rt = bob_routes_token(); int tl = (int)strlen(rt); if (tl > 95) tl = 95;
              jmsg[sizeof(WireHdr) + jl] = 0; memcpy(jmsg + sizeof(WireHdr) + jl + 1, rt, tl); jl += 1 + tl; }
            fprintf(stderr, "[net] joining as %s\n", bob_wire_id()), fflush(stderr);
            rawsend(jmsg, sizeof(WireHdr) + jl, peer);
            DPT("Open(JOIN) -> host %s:%d\n", inet_ntoa(peer.sin_addr), (int)ntohs(peer.sin_port));
            authAnswered = 0;
            for (int i = 0; i < 80 && assignedPid == 0 && !refused; i++) { pump(); usleep(25000);
                if (authAnswered) { authAnswered = 0; rawsend(jmsg, sizeof(WireHdr) + jl, peer); }
                if (i % 8 == 7 && assignedPid == 0 && !refused) rawsend(jmsg, sizeof(WireHdr) + jl, peer);
            }
            if (refused) { DPT("host refused the join: different build or the password\n"); return DPERR_NOCONNECTION; }
            if (assignedPid == 0) DPT("host did not assign a pid (joining anyway)\n");
            watchPeer(peer);
            return DP_OK;
        }
        UNIMPL("Open(other flags)");
        return DPERR_UNSUPPORTED;
    }
    HRESULT STDMETHODCALLTYPE Close() override { Lk _lk(mtx);
        DPT("Close\n");
        if (isHost) { sgw_announce_stop(); sgw_lan_beacon_stop(); }
        if (!isHost && fd >= 0 && havePeer) {
            WireHdr b; b.magic = DPMAGIC; b.kind = MSG_BYE; b.from = (unsigned)assignedPid; b.to = 0;
            for (int r = 0; r < 3; r++) rawsend(&b, sizeof b, peer); }
        stopKeepalive(); nlpeers = 0; nremote = 0;
        fprintf(stderr, "[net] link: keepalives sent %lu, peers timed out %lu, goodbyes %lu; packets checked %lu, corrupt dropped %lu, unframed dropped %lu\n",
                linkStats[0], linkStats[1], linkStats[2], g_netFramedOk, g_netCrcBad, g_netUnframed), fflush(stderr);
        if (fd >= 0) { close(fd); fd = -1; }
        isHost = 0; havePeer = 0; ncpid = 0; qh = qt = 0; rlinks.clear();
        return DP_OK;
    }

    HRESULT STDMETHODCALLTYPE EnumSessions(LPDPSESSIONDESC2 d, DWORD timeout,
                                           LPDPENUMSESSIONSCALLBACK2 cb, LPVOID ctx, DWORD flags) override {
        (void)d;
        if (fd < 0 && !mksock(0)) return DPERR_NOCONNECTION;
        struct sockaddr_in to; memset(&to, 0, sizeof(to));
        to.sin_family = AF_INET; to.sin_port = htons(dp_port()); to.sin_addr.s_addr = inet_addr(dp_host());
        WireHdr h; h.magic = DPMAGIC; h.kind = MSG_PROBE; h.from = 0; h.to = 0;
        rawsend(&h, sizeof(h), to);
        DPT("EnumSessions: probing %s:%d\n", dp_host(), dp_port());
        {
            struct sockaddr_in mh[16]; int nm = sgw_hosts(SGW_GAME_ID, mh, 16);
            for (int i = 0; i < nm; i++) rawsend(&h, sizeof(h), mh[i]);
            if (nm) DPT("EnumSessions: probed %d matchmaker host(s)\n", nm);
        }
        {
            static int scan = -1; if (scan < 0) { const char* e = getenv("BOB_NET_LAN_SCAN"); scan = e ? atoi(e) : 2; }
            const char* hn = getenv("BOB_DPLAY_HOST");
            static unsigned long long lastScan = 0;
            struct timespec ts; clock_gettime(CLOCK_MONOTONIC, &ts);
            const unsigned long long now = (unsigned long long)ts.tv_sec * 1000ull + ts.tv_nsec / 1000000;
            if ((scan == 1 || (scan == 2 && !(hn && *hn))) && (lastScan == 0 || now - lastScan >= 1000)) {
                lastScan = now; int nb = 0; struct ifaddrs* ifs = 0;
                if (getifaddrs(&ifs) == 0) {
                    for (struct ifaddrs* i = ifs; i; i = i->ifa_next)
                        if (i->ifa_addr && i->ifa_addr->sa_family == AF_INET && i->ifa_broadaddr && (i->ifa_flags & IFF_UP)
                            && (i->ifa_flags & IFF_BROADCAST) && !(i->ifa_flags & IFF_LOOPBACK)) {
                            struct sockaddr_in ba = *(struct sockaddr_in*)i->ifa_broadaddr; ba.sin_port = htons(dp_port());
                            rawsend(&h, sizeof(h), ba); nb++; }
                    freeifaddrs(ifs); }
                static int said = 0;
                if (!said++) fprintf(stderr, "[net] searching the LAN for hosts on %d interface(s), UDP %d\n", nb, dp_port()), fflush(stderr);
            }
            static unsigned long long firstScan = 0; static int gaveUp = 0;
            if (scan && !firstScan) firstScan = now;
            const char* we = getenv("BOB_NET_LAN_WAIT_S"); const int waitS = (we && atoi(we) > 0) ? atoi(we) : 10;
            if (firstScan && !gaveUp && !lanOfferSeen && now - firstScan >= (unsigned long long)waitS * 1000) {
                gaveUp = 1;
                fprintf(stderr, "[net] no host found on the LAN after %d s (UDP %d). Check that the host has created a game, runs the same build and port, and that no firewall blocks UDP.\n", waitS, dp_port()), fflush(stderr);
            }
        }

        int found = 0;
        unsigned waitms = timeout ? (timeout > 2000 ? 2000 : timeout) : 400;
        if (flags & DPENUMSESSIONS_ASYNC) {
            static int envw = -2;
            if (envw == -2) { const char* e = getenv("BOB_DPLAY_ENUM_WAIT_MS"); envw = e ? atoi(e) : -1; }
            waitms = envw >= 0 ? (unsigned)envw : 30;
        }
        const bool async = (flags & DPENUMSESSIONS_ASYNC) != 0;
        struct SessSeen { char name[128]; unsigned long long ms; };
        static SessSeen seen[8]; static int nseen = 0;
        auto nowms = []() { struct timespec ts; clock_gettime(CLOCK_MONOTONIC, &ts);
                            return (unsigned long long)ts.tv_sec * 1000ull + ts.tv_nsec / 1000000; };
        auto asyncRemember = [&](const char* nm) {
            for (int k = 0; k < nseen; k++) if (!strcmp(seen[k].name, nm)) { seen[k].ms = nowms(); return; }
            if (nseen < 8) { snprintf(seen[nseen].name, sizeof(seen[nseen].name), "%s", nm); seen[nseen].ms = nowms(); nseen++; }
        };
        for (int i = 0; i < offerCount; i++) {
            DPSESSIONDESC2 sd; memset(&sd, 0, sizeof(sd)); sd.dwSize = sizeof(sd);
            sd.lpszSessionNameA = offers[i]; sgw_tag_guid(&sd); sd.dwMaxPlayers = 16; sd.dwCurrentPlayers = 1;
            DWORD tmo = waitms; found++; lanOfferSeen = 1;
            DPT("EnumSessions: found \"%s\" (from the pump cache)\n", offers[i]);
            if (async) { asyncRemember(offers[i]); continue; }
            if (cb && !cb(&sd, &tmo, 0, ctx)) { offerCount = 0; DPT("EnumSessions -> %d session(s)\n", found); return DP_OK; }
        }
        offerCount = 0;
        for (unsigned t = 0; t < waitms; t += 20) {
            char buf[BOB_NET_FRAMEBUF]; struct sockaddr_in from; socklen_t fl = sizeof(from);
            ssize_t n = recvfrom(fd, buf, sizeof(buf), 0, (struct sockaddr*)&from, &fl);
            if (n > 0 && !bob_unframe(buf, &n)) continue;
            if (n >= (ssize_t)sizeof(WireHdr)) {
                WireHdr* rh = (WireHdr*)buf;
                if (rh->magic == DPMAGIC && rh->kind == MSG_DATA
                    && !(!isHost && ngroups == 0 && rh->to != 0 && !isLocalPlayer((unsigned)rh->to)
                         && !getenv("BOB_MP_PREJOIN_GROUP"))) {
                    qpush(rh->from, rh->to, buf + sizeof(WireHdr), (unsigned)(n - sizeof(WireHdr)));
                    DPT("EnumSessions: rescued %d data bytes from pid %u (would have been dropped)\n",
                        (int)(n - sizeof(WireHdr)), rh->from);
                }
                else if (rh->magic == DPMAGIC && (rh->kind == MSG_RDATA || rh->kind == MSG_ACK)) {
                    Lk _lk(mtx);
                    if (rh->kind == MSG_RDATA) relRecv(buf, n, from); else relAck(from, rh->to);
                }
                else if (rh->magic == DPMAGIC && rh->kind == MSG_ASSIGN && !isHost) {
                    assignedPid = (DPID)rh->to; havePeer = 1; peer = from;
                    DPT("EnumSessions: rescued host pid assignment %u\n", (unsigned)rh->to);
                    routesAssign(buf, n);
                }
                if (rh->magic == DPMAGIC && rh->kind == MSG_OFFER) {
                    sgw_remember_offer(buf + sizeof(WireHdr), from);
                    DPSESSIONDESC2 sd; memset(&sd, 0, sizeof(sd));
                    sd.dwSize = sizeof(sd);
                    sd.lpszSessionNameA = buf + sizeof(WireHdr); sgw_tag_guid(&sd);
                    sd.dwMaxPlayers = 16; sd.dwCurrentPlayers = 1;
                    sd.dwFlags = 0;
                    DWORD tmo = waitms;
                    found++;
                    DPT("EnumSessions: found \"%s\"\n", sd.lpszSessionNameA);
                    lanOfferSeen = 1;
                    { static char said[8][64]; static int ns = 0; char key[64]; snprintf(key, sizeof(key), "%s %s", inet_ntoa(from.sin_addr), sd.lpszSessionNameA);
                      bool dup = false; for (int q = 0; q < ns; q++) if (!strcmp(said[q], key)) dup = true;
                      if (!dup && ns < 8) { snprintf(said[ns++], 64, "%s", key);
                          fprintf(stderr, "[net] host found: \"%s\" at %s:%d (our build %s)\n", sd.lpszSessionNameA, inet_ntoa(from.sin_addr), ntohs(from.sin_port), bob_wire_id()), fflush(stderr); } }
                    if (async) { asyncRemember(sd.lpszSessionNameA); continue; }
                    if (cb && !cb(&sd, &tmo, 0, ctx)) break;
                }
            }
            usleep(20000);
        }
        if (async) {
            int listed = 0; unsigned long long t = nowms();
            for (int k = 0; k < nseen; k++) {
                if (t - seen[k].ms > 2000) continue;
                DPSESSIONDESC2 sd; memset(&sd, 0, sizeof(sd)); sd.dwSize = sizeof(sd);
                sd.lpszSessionNameA = seen[k].name; sgw_tag_guid(&sd); sd.dwMaxPlayers = 16; sd.dwCurrentPlayers = 1;
                DWORD tmo = waitms; listed++;
                if (cb && !cb(&sd, &tmo, 0, ctx)) break;
            }
            DPT("EnumSessions -> %d session(s) (async: %d new reply(ies), %d listed from cache)\n", listed, found, listed);
            return DP_OK;
        }
        DPT("EnumSessions -> %d session(s)\n", found);
        return DP_OK;
    }

    unsigned aggPid = 0;
    HRESULT STDMETHODCALLTYPE CreatePlayer(LPDPID pid, LPDPNAME nm, HANDLE ev, LPVOID, DWORD, DWORD) override { Lk _lk(mtx);
        myPid = (!isHost && assignedPid != 0) ? assignedPid : nextPid++;
        if (ev && isHost && !aggPid) aggPid = (unsigned)myPid;
        if (nlocal < 8) localPids[nlocal++] = myPid;
        if (pid) *pid = myPid;
        DPT("CreatePlayer \"%s\" -> pid %u\n",
            (nm && nm->lpszShortNameA) ? nm->lpszShortNameA : "(unnamed)", (unsigned)myPid);
        return DP_OK;
    }
    HRESULT STDMETHODCALLTYPE DestroyPlayer(DPID id) override { DPT("DestroyPlayer %u\n", (unsigned)id); return DP_OK; }

    HRESULT STDMETHODCALLTYPE Send(DPID from, DPID to, DWORD sendflags, LPVOID data, DWORD len) override { Lk _lk(mtx);
        const bool rel = (sendflags & DPSEND_GUARANTEED) != 0;
        noteAnnounce("SENT", (unsigned)from, (unsigned)to, (const char*)data, (unsigned)len);
        if (!getenv("BOB_NO_LOOPBACK") && (unsigned)to != (unsigned)from &&
            (isLocalPlayer((unsigned)to) || isGroupWithLocalMember((unsigned)to, (unsigned)from)))
        {
            qpush((unsigned)from, (unsigned)to, (const char*)data, (unsigned)len);
            if (getenv("BOB_TRACE_AGG")) {
                static long n = 0; static time_t last = 0; time_t now = time(0); n++;
                if (now != last) { last = now;
                    fprintf(stderr, "[agg] loopback %ld/s  from=%u to=%u (local player or group)\n",
                            n, (unsigned)from, (unsigned)to);
                    fflush(stderr); n = 0; }
            }
        }
        if ((unsigned)to != (unsigned)from && isLocalPlayer((unsigned)to) && !getenv("BOB_MP_WIRE_LOCAL")) {
            if (getenv("BOB_TRACE_AGG")) {
                static long n = 0; static time_t last = 0; time_t now = time(0); n++;
                if (now != last) { last = now;
                    fprintf(stderr, "[agg] local-only send %ld/s  from=%u to=%u len=%u (not transmitted)\n",
                            n, (unsigned)from, (unsigned)to, (unsigned)len);
                    fflush(stderr); n = 0; }
            }
            return DP_OK;
        }
        if (fd < 0) return DPERR_NOCONNECTION;
        if (!havePeer) {
            if (getenv("BOB_STRICT_SEND")) return DPERR_NOCONNECTION;
            DPT("Send %u bytes pid %u -> %u (no peer yet -- DP_OK, nothing transmitted)\n",
                (unsigned)len, (unsigned)from, (unsigned)to);
            return DP_OK;
        }
        static char out[sizeof(WireHdr) + BOB_DP_MAXMSG];
        if (len > sizeof(out) - sizeof(WireHdr)) {
            fprintf(stderr, "[dplay] Send: %u-byte message TRUNCATED to %u (BOB_DP_MAXMSG)\n", (unsigned)len, (unsigned)(sizeof(out) - sizeof(WireHdr)));
            len = sizeof(out) - sizeof(WireHdr); }
        WireHdr* h = (WireHdr*)out;
        h->magic = DPMAGIC; h->kind = MSG_DATA; h->from = (unsigned)from; h->to = (unsigned)to;
        memcpy(out + sizeof(WireHdr), data, len);
        if (isHost && ncpid && !getenv("BOB_DPLAY_SINGLEPEER")) {
            const struct sockaddr_in* dst = clientAddr(to);
            ssize_t s1 = 0; int f = 0;
            if (dst) s1 = xmit(out, sizeof(WireHdr) + len, *dst, rel);
            else f = fanOut(out, sizeof(WireHdr) + len, 0, rel);
            DPT("Send %u bytes pid %u -> %u (star: %s)\n", (unsigned)len, (unsigned)from, (unsigned)to,
                dst ? (s1 > 0 ? "one client" : strerror(errno)) : (f ? "all clients" : "nobody"));
            return (dst ? s1 > 0 : f > 0) ? DP_OK : DPERR_GENERIC;
        }
        ssize_t s = xmit(out, sizeof(WireHdr) + len, peer, rel);
        DPT("Send %u bytes pid %u -> %u (%s)\n", (unsigned)len, (unsigned)from, (unsigned)to,
            s > 0 ? "ok" : strerror(errno));
        return s > 0 ? DP_OK : DPERR_GENERIC;
    }
    bool isLocalPlayer(unsigned pid) const {
        for (int i = 0; i < nlocal; i++) if ((unsigned)localPids[i] == pid) return true;
        return false;
    }
    bool isGroupWithLocalMember(unsigned gid, unsigned exceptPid) const {
        const bool self = getenv("BOB_LOOPBACK_SELF") != 0;
        for (int gi = 0; gi < ngroups; gi++) {
            if ((unsigned)groups[gi] != gid) continue;
            for (int k = 0; k < gmembers[gi]; k++) {
                const unsigned m = (unsigned)gplayers[gi][k];
                if (!isLocalPlayer(m)) continue;
                if (!self && m == exceptPid) continue;
                return true;
            }
        }
        return false;
    }
    bool isKnownGroup(unsigned gid) const {
        for (int gi = 0; gi < ngroups; gi++) if ((unsigned)groups[gi] == gid) return true;
        return false;
    }
    bool isKnownPlayer(unsigned pid) const {
        if (isLocalPlayer(pid)) return true;
        if (pid == (unsigned)myPid) return true;
        for (int i = 0; i < njoined; i++) if ((unsigned)joined[i] == pid) return true;
        return false;
    }
    bool inGroup(unsigned gid, unsigned pid) const {
        for (int gi = 0; gi < ngroups; gi++) {
            if ((unsigned)groups[gi] != gid) continue;
            for (int k = 0; k < gmembers[gi]; k++)
                if ((unsigned)gplayers[gi][k] == pid) return true;
        }
        return false;
    }
    HRESULT STDMETHODCALLTYPE Receive(LPDPID from, LPDPID to, DWORD flags, LPVOID data, LPDWORD size) override { Lk _lk(mtx);
        const unsigned toIn   = to   ? (unsigned)*to   : 0u;
        const unsigned fromIn = from ? (unsigned)*from : 0u;
        pump();
        if (qcount() == 0) return DPERR_NOMESSAGES;
        static int nofilter = -1;
        if (nofilter < 0) nofilter = getenv("BOB_NO_RECV_FILTER") ? 1 : 0;
        int idx = qh;
        if (!nofilter && (flags & DPRECEIVE_FROMPLAYER) && from
            && !getenv("BOB_MP_NOFROMFILTER")) {
            int found = -1;
            for (int i = qh; i != qt; i = (i + 1) % MAXQ)
                if (q[i].from == fromIn) { found = i; break; }
            if (found < 0) return DPERR_NOMESSAGES;
            idx = found;
        }
        else if (!nofilter && (flags & DPRECEIVE_TOPLAYER) && to) {
            unsigned want = (unsigned)*to;
            int found = -1;
            for (int i = qh; i != qt; i = (i + 1) % MAXQ) {
                unsigned dst = q[i].to;
                const bool strict = !getenv("BOB_MP_LOOSEGROUP");
                if (dst == 0 && aggPid && want == aggPid && !getenv("BOB_MP_AGG_TAKES_ALL")) continue;
                const bool ok = (dst == want) || (dst == 0) ||
                                ((strict && isKnownGroup(dst)) ? inGroup(dst, want)
                                                               : (inGroup(dst, want) || !isKnownPlayer(dst)));
                if (ok) { found = i; break; }
            }
            if (found < 0) return DPERR_NOMESSAGES;
            idx = found;
        }
        QMsg& m = q[idx];
        {
            static int a_on = -1;
            if (a_on < 0) a_on = getenv("BOB_TRACE_AGG") ? 1 : 0;
            if (a_on) {
                struct Row { const char* tag; unsigned from, to, len; long n; };
                static Row rows[32]; static int nrows = 0; static time_t last = 0;
                const char* tag = bob_recv_caller ? bob_recv_caller : "(untagged)";
                int r = -1;
                for (int i = 0; i < nrows; i++)
                    if (rows[i].from == m.from && rows[i].to == m.to && rows[i].len == m.len && rows[i].tag == tag) { r = i; break; }
                if (r < 0 && nrows < 32) { r = nrows++; rows[r].tag = tag; rows[r].from = m.from; rows[r].to = m.to; rows[r].len = m.len; rows[r].n = 0; }
                if (r >= 0) rows[r].n++;
                time_t now = 0; ::time(&now);
                if (now != last) { last = now;
                    fprintf(stderr, "[agg] drained/s:");
                    for (int i = 0; i < nrows; i++) if (rows[i].n) { fprintf(stderr, "  %s from=%u to=%u len=%u x%ld", rows[i].tag, rows[i].from, rows[i].to, rows[i].len, rows[i].n); rows[i].n = 0; }
                    fprintf(stderr, "\n"); fflush(stderr); }
            }
        }
        if (size && *size < m.len) { *size = m.len; return DPERR_BUFFERTOOSMALL; }
        if (from) *from = (DPID)m.from;
        if (to)   *to   = (DPID)m.to;
        if (data && size) { memcpy(data, m.data, m.len); *size = m.len; }
        if (isAnnounce(m.data, m.len) && getenv("BOB_TRACE_IAMIN")) {
            fprintf(stderr, "[iamin-wire] DELIVERED from=%u to=%u len=%u flags=0x%lx toarg=%u"
                            " (dst==want:%d dst==0:%d inGroup:%d unknownPlayer:%d)\n",
                    m.from, m.to, m.len, (unsigned long)flags, toIn,
                    (unsigned)m.to == toIn, m.to == 0,
                    inGroup((unsigned)m.to, toIn) ? 1 : 0,
                    isKnownPlayer((unsigned)m.to) ? 0 : 1);
            fflush(stderr);
        }
        for (int i = idx; i != qh; i = (i - 1 + MAXQ) % MAXQ)
            q[i] = q[(i - 1 + MAXQ) % MAXQ];
        qh = (qh + 1) % MAXQ;
        return DP_OK;
    }
    HRESULT STDMETHODCALLTYPE GetMessageCount(DPID, LPDWORD n) override { Lk _lk(mtx);
        pump(); if (n) *n = (DWORD)qcount(); return DP_OK;
    }
    HRESULT STDMETHODCALLTYPE CreateGroup(LPDPID pid, LPDPNAME nm, LPVOID, DWORD, DWORD) override { Lk _lk(mtx);
        DPID g = nextPid++;
        if (pid) *pid = g;
        if (ngroups < 8) {
            groups[ngroups] = g; gmembers[ngroups] = 0;
            for (int j = 0; j < njoined && gmembers[ngroups] < 32; j++)
            {
                gplayers[ngroups][gmembers[ngroups]++] = joined[j];
                DPT("seeded group %u with already-joined pid %u\n", (unsigned)g, (unsigned)joined[j]);
            }
            ngroups++;
        }
        DPT("CreateGroup \"%s\" -> gid %u\n",
            (nm && nm->lpszShortNameA) ? nm->lpszShortNameA : "(unnamed)", (unsigned)g);
        return DP_OK;
    }
    HRESULT STDMETHODCALLTYPE DestroyGroup(DPID g) override { DPT("DestroyGroup %u\n", (unsigned)g); return DP_OK; }
    HRESULT STDMETHODCALLTYPE AddPlayerToGroup(DPID g, DPID p) override { Lk _lk(mtx);
        bool matched = false;
        for (int i = 0; i < ngroups; i++)
            if (groups[i] == g && gmembers[i] < 32) { gplayers[i][gmembers[i]++] = p; matched = true; break; }
        if (!matched && !getenv("BOB_MP_NOADOPT") && ngroups < 8) {
            groups[ngroups] = g; gmembers[ngroups] = 0;
            gplayers[ngroups][gmembers[ngroups]++] = p;
            ngroups++;
            matched = true;
            DPT("adopted group %u from the wire and joined player %u to it\n",
                (unsigned)g, (unsigned)p);
        }
        if (getenv("BOB_TRACE_IAMIN")) {
            fprintf(stderr, "[group] AddPlayerToGroup player %u -> group %u : %s (ngroups=%d)\n",
                    (unsigned)p, (unsigned)g, matched ? "recorded" : "NO SUCH GROUP on this side", ngroups);
            fflush(stderr);
        }
        DPT("AddPlayerToGroup player %u -> group %u\n", (unsigned)p, (unsigned)g);
        return DP_OK;
    }
    HRESULT STDMETHODCALLTYPE DeletePlayerFromGroup(DPID g, DPID p) override {
        DPT("DeletePlayerFromGroup %u from %u\n", (unsigned)p, (unsigned)g); return DP_OK;
    }
    HRESULT STDMETHODCALLTYPE SetGroupData(DPID, LPVOID, DWORD, DWORD) override { return DP_OK; }
    HRESULT STDMETHODCALLTYPE GetGroupData(DPID, LPVOID, LPDWORD sz, DWORD) override {
        if (sz) *sz = 0; return DP_OK;
    }
    HRESULT STDMETHODCALLTYPE SetGroupName(DPID, LPDPNAME, DWORD) override { return DP_OK; }
    HRESULT STDMETHODCALLTYPE GetGroupName(DPID, LPVOID, LPDWORD sz) override {
        if (sz) *sz = 0; return DP_OK;
    }
    HRESULT STDMETHODCALLTYPE EnumGroups(LPGUID, LPDPENUMPLAYERSCALLBACK2 cb, LPVOID ctx, DWORD) override {
        DPT("EnumGroups -> %d\n", ngroups);
        if (cb) for (int i = 0; i < ngroups; i++) {
            DPNAME nm; memset(&nm, 0, sizeof(nm)); nm.dwSize = sizeof(nm);
            if (!cb(groups[i], 0, &nm, 0, ctx)) break;
        }
        return DP_OK;
    }
    HRESULT STDMETHODCALLTYPE EnumGroupPlayers(DPID g, LPGUID, LPDPENUMPLAYERSCALLBACK2 cb,
                                               LPVOID ctx, DWORD) override {
        for (int i = 0; i < ngroups; i++) if (groups[i] == g) {
            DPT("EnumGroupPlayers group %u -> %d\n", (unsigned)g, gmembers[i]);
            if (cb) for (int k = 0; k < gmembers[i]; k++) {
                DPNAME nm; memset(&nm, 0, sizeof(nm)); nm.dwSize = sizeof(nm);
                if (!cb(gplayers[i][k], 0, &nm, 0, ctx)) break;
            }
            break;
        }
        return DP_OK;
    }
    HRESULT STDMETHODCALLTYPE CancelMessage(DWORD, DWORD) override { return DP_OK; }
    HRESULT STDMETHODCALLTYPE GetCaps(LPDPCAPS c, DWORD) override {
        if (c) { DWORD sz = c->dwSize ? c->dwSize : sizeof(DPCAPS); memset(c, 0, sz); c->dwSize = sz;
                 c->dwMaxBufferSize = 1024; c->dwMaxPlayers = 16; }
        return DP_OK;
    }
    HRESULT STDMETHODCALLTYPE SetSessionDesc(LPDPSESSIONDESC2 d, DWORD) override {
        if (d && d->lpszSessionNameA) strncpy(sessName, d->lpszSessionNameA, sizeof(sessName)-1);
        return DP_OK;
    }
    HRESULT STDMETHODCALLTYPE GetSessionDesc(LPVOID data, LPDWORD size) override {
        DWORD need = sizeof(DPSESSIONDESC2);
        if (!size) return E_POINTER;
        if (!data || *size < need) { *size = need; return DPERR_BUFFERTOOSMALL; }
        DPSESSIONDESC2* d = (DPSESSIONDESC2*)data;
        memset(d, 0, need); d->dwSize = need;
        d->lpszSessionNameA = sessName; d->guidInstance = sessGuid;
        d->dwMaxPlayers = 16; d->dwCurrentPlayers = isHost ? 1 + nclients() : (havePeer ? 2 : 1);
        *size = need;
        return DP_OK;
    }

    HRESULT STDMETHODCALLTYPE EnumPlayers(LPGUID a0, LPDPENUMPLAYERSCALLBACK2 a1, LPVOID a2, DWORD a3) override {
        (void)a0;
        (void)a1;
        (void)a2;
        (void)a3;
        UNIMPL("EnumPlayers");
        return DPERR_UNSUPPORTED;
    }
    HRESULT STDMETHODCALLTYPE GetPlayerAddress(DPID a0, LPVOID a1, LPDWORD a2) override {
        (void)a0;
        (void)a1;
        (void)a2;
        UNIMPL("GetPlayerAddress");
        return DPERR_UNSUPPORTED;
    }
    HRESULT STDMETHODCALLTYPE GetPlayerCaps(DPID a0, LPDPCAPS a1, DWORD a2) override {
        (void)a0;
        (void)a1;
        (void)a2;
        UNIMPL("GetPlayerCaps");
        return DPERR_UNSUPPORTED;
    }
    HRESULT STDMETHODCALLTYPE GetPlayerData(DPID a0, LPVOID a1, LPDWORD a2, DWORD a3) override {
        (void)a0;
        (void)a1;
        (void)a2;
        (void)a3;
        UNIMPL("GetPlayerData");
        return DPERR_UNSUPPORTED;
    }
    HRESULT STDMETHODCALLTYPE GetPlayerName(DPID a0, LPVOID a1, LPDWORD a2) override {
        (void)a0;
        (void)a1;
        (void)a2;
        UNIMPL("GetPlayerName");
        return DPERR_UNSUPPORTED;
    }
    HRESULT STDMETHODCALLTYPE Initialize(LPGUID a0) override {
        (void)a0;
        UNIMPL("Initialize");
        return DPERR_UNSUPPORTED;
    }
    HRESULT STDMETHODCALLTYPE SetPlayerData(DPID a0, LPVOID a1, DWORD a2, DWORD a3) override {
        (void)a0;
        (void)a1;
        (void)a2;
        (void)a3;
        UNIMPL("SetPlayerData");
        return DPERR_UNSUPPORTED;
    }
    HRESULT STDMETHODCALLTYPE SetPlayerName(DPID a0, LPDPNAME a1, DWORD a2) override {
        (void)a0;
        (void)a1;
        (void)a2;
        UNIMPL("SetPlayerName");
        return DPERR_UNSUPPORTED;
    }
    HRESULT STDMETHODCALLTYPE AddGroupToGroup(DPID a0, DPID a1) override {
        (void)a0;
        (void)a1;
        UNIMPL("AddGroupToGroup");
        return DPERR_UNSUPPORTED;
    }
    HRESULT STDMETHODCALLTYPE CreateGroupInGroup(DPID a0, LPDPID a1, LPDPNAME a2, LPVOID a3, DWORD a4, DWORD a5) override {
        (void)a0;
        (void)a1;
        (void)a2;
        (void)a3;
        (void)a4;
        (void)a5;
        UNIMPL("CreateGroupInGroup");
        return DPERR_UNSUPPORTED;
    }
    HRESULT STDMETHODCALLTYPE DeleteGroupFromGroup(DPID a0, DPID a1) override {
        (void)a0;
        (void)a1;
        UNIMPL("DeleteGroupFromGroup");
        return DPERR_UNSUPPORTED;
    }
    HRESULT STDMETHODCALLTYPE EnumGroupsInGroup(DPID a0, LPGUID a1, LPDPENUMPLAYERSCALLBACK2 a2, LPVOID a3, DWORD a4) override {
        (void)a0;
        (void)a1;
        (void)a2;
        (void)a3;
        (void)a4;
        UNIMPL("EnumGroupsInGroup");
        return DPERR_UNSUPPORTED;
    }
    HRESULT STDMETHODCALLTYPE GetGroupConnectionSettings(DWORD a0, DPID a1, LPVOID a2, LPDWORD a3) override {
        (void)a0;
        (void)a1;
        (void)a2;
        (void)a3;
        UNIMPL("GetGroupConnectionSettings");
        return DPERR_UNSUPPORTED;
    }
    HRESULT STDMETHODCALLTYPE SecureOpen(LPCDPSESSIONDESC2 a0, DWORD a1, LPCDPSECURITYDESC a2, LPCDPCREDENTIALS a3) override {
        (void)a0;
        (void)a1;
        (void)a2;
        (void)a3;
        UNIMPL("SecureOpen");
        return DPERR_UNSUPPORTED;
    }
    HRESULT STDMETHODCALLTYPE SendChatMessage(DPID a0, DPID a1, DWORD a2, LPDPCHAT a3) override {
        (void)a0;
        (void)a1;
        (void)a2;
        (void)a3;
        UNIMPL("SendChatMessage");
        return DPERR_UNSUPPORTED;
    }
    HRESULT STDMETHODCALLTYPE SetGroupConnectionSettings(DWORD a0, DPID a1, LPDPLCONNECTION a2) override {
        (void)a0;
        (void)a1;
        (void)a2;
        UNIMPL("SetGroupConnectionSettings");
        return DPERR_UNSUPPORTED;
    }
    HRESULT STDMETHODCALLTYPE StartSession(DWORD a0, DPID a1) override {
        (void)a0;
        (void)a1;
        UNIMPL("StartSession");
        return DPERR_UNSUPPORTED;
    }
    HRESULT STDMETHODCALLTYPE GetGroupFlags(DPID a0, LPDWORD a1) override {
        (void)a0;
        (void)a1;
        UNIMPL("GetGroupFlags");
        return DPERR_UNSUPPORTED;
    }
    HRESULT STDMETHODCALLTYPE GetGroupParent(DPID a0, LPDPID a1) override {
        (void)a0;
        (void)a1;
        UNIMPL("GetGroupParent");
        return DPERR_UNSUPPORTED;
    }
    HRESULT STDMETHODCALLTYPE GetPlayerAccount(DPID a0, DWORD a1, LPVOID a2, LPDWORD a3) override {
        (void)a0;
        (void)a1;
        (void)a2;
        (void)a3;
        UNIMPL("GetPlayerAccount");
        return DPERR_UNSUPPORTED;
    }
    HRESULT STDMETHODCALLTYPE GetPlayerFlags(DPID a0, LPDWORD a1) override {
        (void)a0;
        (void)a1;
        UNIMPL("GetPlayerFlags");
        return DPERR_UNSUPPORTED;
    }
    HRESULT STDMETHODCALLTYPE GetGroupOwner(DPID a0, LPDPID a1) override {
        (void)a0;
        (void)a1;
        UNIMPL("GetGroupOwner");
        return DPERR_UNSUPPORTED;
    }
    HRESULT STDMETHODCALLTYPE SetGroupOwner(DPID a0, DPID a1) override {
        (void)a0;
        (void)a1;
        UNIMPL("SetGroupOwner");
        return DPERR_UNSUPPORTED;
    }
    HRESULT STDMETHODCALLTYPE SendEx(DPID from, DPID to, DWORD flags, LPVOID data, DWORD len,
                                     DWORD, DWORD, LPVOID, LPDWORD msgid) override {
        if (msgid) *msgid = 0;
        return Send(from, to, flags, data, len);
    }
    HRESULT STDMETHODCALLTYPE GetMessageQueue(DPID a0, DPID a1, DWORD a2, LPDWORD a3, LPDWORD a4) override {
        (void)a0;
        (void)a1;
        (void)a2;
        (void)a3;
        (void)a4;
        UNIMPL("GetMessageQueue");
        return DPERR_UNSUPPORTED;
    }
    HRESULT STDMETHODCALLTYPE CancelPriority(DWORD a0, DWORD a1, DWORD a2) override {
        (void)a0;
        (void)a1;
        (void)a2;
        UNIMPL("CancelPriority");
        return DPERR_UNSUPPORTED;
    }
};

extern "C" HRESULT bob_dplay_create(void** ppv)
{
    if (!ppv) return E_POINTER;
    BobDPlay4* p = new BobDPlay4();
    *ppv = (void*)static_cast<IDirectPlay4*>(p);
    DPT("CoCreateInstance(CLSID_DirectPlay) -> %p\n", (void*)p);
    return DP_OK;
}

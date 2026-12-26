// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
#include <pthread.h>
#include <arpa/inet.h>
#include <netdb.h>
#include <time.h>
#include <ifaddrs.h>
#include <net/if.h>
#include <sys/socket.h>
#include <netinet/in.h>

static const char* sgw_bin(void)
{
	static char path[512] = "";
	if (path[0]) return path;
	const char* e = getenv("SGW_BIN");
	if (e && *e) snprintf(path, sizeof path, "%s", e);
	else if (getenv("APPDIR") && (snprintf(path, sizeof path, "%s/usr/bin/sgw", getenv("APPDIR")), access(path, X_OK) == 0)) {}
	else if (getenv("HOME") && (snprintf(path, sizeof path, "%s/serious-games-week/sgw.py", getenv("HOME")), access(path, R_OK) == 0)) {}
	else snprintf(path, sizeof path, "sgw");
	return path;
}

extern "C" int sgw_configured(void)
{
	if (getenv("SGW_OFF")) return 0;
	if (getenv("SGW_URL") && *getenv("SGW_URL")) return 1;
	char p[512];
	snprintf(p, sizeof p, "%s/.config/sgw/url", getenv("HOME") ? getenv("HOME") : "");
	FILE* f = fopen(p, "r");
	if (!f) {
		snprintf(p, sizeof p, "%s/.config/sgweek/url", getenv("HOME") ? getenv("HOME") : "");
		f = fopen(p, "r");
	}
	if (!f) return 0;
	int c = fgetc(f); fclose(f);
	return c != EOF && c != '\n';
}

static void shq(char* out, size_t n, const char* s)
{
	size_t k = 0; if (k < n - 1) out[k++] = '\'';
	for (; *s && k < n - 6; s++) { if (*s == '\'') { memcpy(out + k, "'\\''", 4); k += 4; } else out[k++] = *s; }
	if (k < n - 1) out[k++] = '\''; out[k] = 0;
}

static FILE* g_announce = NULL;

extern "C" void sgw_announce_start(const char* game, int port, const char* title)
{
	if (g_announce || !sgw_configured())
	{
		if (getenv("SGW_TRACE")) fprintf(stderr, "[sgw] not announcing: %s\n", g_announce ? "already listed" : "no matchmaker configured");
		return;
	}
	char t[256], b[600], cmd[1200];
	shq(t, sizeof t, title && *title ? title : game);
	shq(b, sizeof b, sgw_bin());
	snprintf(cmd, sizeof cmd, "%s announce --game %s --port %d --title %s 2>&1 | sed 's/^/[sgw] /' >&2", b, game, port, t);
	g_announce = popen(cmd, "w");
	fprintf(stderr, "[sgw] announcing %s session \"%s\" on UDP %d via %s (%s)\n", game, title ? title : "", port, sgw_bin(), g_announce ? "started" : "failed");
}

extern "C" void sgw_announce_stop(void)
{
	if (!g_announce) return;
	pclose(g_announce);
	g_announce = NULL;
	fprintf(stderr, "[sgw] session withdrawn from the matchmaker\n");
}

struct SgwHost { struct sockaddr_in addr; char title[96]; };
static SgwHost g_hosts[32]; static int g_nhosts = 0;
static pthread_mutex_t g_mx = PTHREAD_MUTEX_INITIALIZER;
static char g_game[16] = "";
static int g_thread = 0;

static void* sgw_refresher(void*)
{
	for (;;) {
		char b[600], cmd[800];
		shq(b, sizeof b, sgw_bin());
		snprintf(cmd, sizeof cmd, "%s list --game %s 2>/dev/null", b, g_game);
		FILE* f = popen(cmd, "r");
		SgwHost tmp[32]; int n = 0;
		if (f) {
			char line[256];
			while (n < 32 && fgets(line, sizeof line, f)) {
				char host[128]; int port = 0, players = 0, off = 0;
				if (sscanf(line, "%127s %d %d %n", host, &port, &players, &off) < 3 || port <= 0) continue;
				struct addrinfo hints, *ai = NULL; memset(&hints, 0, sizeof hints); hints.ai_family = AF_INET;
				if (getaddrinfo(host, NULL, &hints, &ai) != 0 || !ai) continue;
				memset(&tmp[n], 0, sizeof tmp[n]);
				tmp[n].addr = *(struct sockaddr_in*)ai->ai_addr; tmp[n].addr.sin_port = htons((unsigned short)port);
				freeaddrinfo(ai);
				snprintf(tmp[n].title, sizeof tmp[n].title, "%s", line + off);
				char* nl = strchr(tmp[n].title, '\n'); if (nl) *nl = 0;
				n++;
			}
			pclose(f);
		}
		pthread_mutex_lock(&g_mx);
		memcpy(g_hosts, tmp, sizeof(SgwHost) * n); g_nhosts = n;
		pthread_mutex_unlock(&g_mx);
		if (getenv("SGW_TRACE")) fprintf(stderr, "[sgw] %d %s session(s) listed by the matchmaker\n", n, g_game);
		sleep(10);
	}
	return NULL;
}

extern "C" int sgw_hosts(const char* game, struct sockaddr_in* out, int max)
{
	if (!sgw_configured()) return 0;
	if (!g_thread) {
		snprintf(g_game, sizeof g_game, "%s", game);
		pthread_t t; if (pthread_create(&t, NULL, sgw_refresher, NULL) == 0) { pthread_detach(t); g_thread = 1; }
	}
	pthread_mutex_lock(&g_mx);
	int n = g_nhosts < max ? g_nhosts : max;
	for (int i = 0; i < n; i++) out[i] = g_hosts[i].addr;
	pthread_mutex_unlock(&g_mx);
	return n;
}

static pthread_t g_beacon_thread; static volatile int g_beacon_run = 0;
static char g_beacon_msg[768];

static void json_str(char* out, size_t n, const char* s)
{
	size_t k = 0;
	for (; s && *s && k + 7 < n; s++) {
		unsigned char c = (unsigned char)*s;
		if (c == '"' || c == '\\') { out[k++] = '\\'; out[k++] = (char)c; }
		else if (c < 0x20) k += (size_t)snprintf(out + k, n - k, "\\u%04x", c);
		else out[k++] = (char)c;
	}
	out[k] = 0;
}

static void* sgw_beacon_loop(void*)
{
	int fd = socket(AF_INET, SOCK_DGRAM, 0);
	if (fd < 0) return NULL;
	int on = 1; setsockopt(fd, SOL_SOCKET, SO_BROADCAST, &on, sizeof on);
	const int trace = getenv("SGW_TRACE") != NULL;
	while (g_beacon_run) {
		struct sockaddr_in d; memset(&d, 0, sizeof d); d.sin_family = AF_INET; d.sin_port = htons(47071);
		const size_t len = strlen(g_beacon_msg);
		int sent = 0;
		d.sin_addr.s_addr = htonl(INADDR_BROADCAST); sent += sendto(fd, g_beacon_msg, len, 0, (struct sockaddr*)&d, sizeof d) > 0;
		d.sin_addr.s_addr = htonl(INADDR_LOOPBACK);  sent += sendto(fd, g_beacon_msg, len, 0, (struct sockaddr*)&d, sizeof d) > 0;
		struct ifaddrs* ifs = NULL;
		if (getifaddrs(&ifs) == 0) {
			for (struct ifaddrs* i = ifs; i; i = i->ifa_next)
				if (i->ifa_addr && i->ifa_addr->sa_family == AF_INET && i->ifa_broadaddr && (i->ifa_flags & IFF_UP)
				    && (i->ifa_flags & IFF_BROADCAST) && !(i->ifa_flags & IFF_LOOPBACK)) {
					d.sin_addr = ((struct sockaddr_in*)i->ifa_broadaddr)->sin_addr;
					sent += sendto(fd, g_beacon_msg, len, 0, (struct sockaddr*)&d, sizeof d) > 0;
				}
			freeifaddrs(ifs);
		}
		if (trace) fprintf(stderr, "[sgw] LAN beacon sent to %d address(es)\n", sent);
		for (int t = 0; t < 100 && g_beacon_run; t++) usleep(10000);
	}
	close(fd);
	return NULL;
}

extern "C" void sgw_lan_beacon_start(const char* game, int port, const char* title)
{
	if (g_beacon_run || getenv("SGW_OFF")) return;
	const char* e = getenv("SGW_LAN_BEACON");
	if (e && !strcmp(e, "0")) return;
	char g[64], t[200], v[96];
	json_str(g, sizeof g, game);
	json_str(t, sizeof t, title && *title ? title : game);
	json_str(v, sizeof v, getenv("SGW_BUILD") ? getenv("SGW_BUILD") : "");
	snprintf(g_beacon_msg, sizeof g_beacon_msg,
	         "{\"game\": \"%s\", \"name\": \"%s\", \"port\": %d, \"joined\": 1, \"sgw\": 1, \"title\": \"%s\", \"seats\": 1, \"free\": 1, \"version\": \"%s\", \"release\": \"%s\", \"locked\": %s}",
	         g, t, port, t, v, v, (getenv("BOB_NET_PASSWORD") && strspn(getenv("BOB_NET_PASSWORD"), " \t") < strlen(getenv("BOB_NET_PASSWORD"))) ? "true" : "false");
	g_beacon_run = 1;
	if (pthread_create(&g_beacon_thread, NULL, sgw_beacon_loop, NULL) != 0) { g_beacon_run = 0; return; }
	fprintf(stderr, "[sgw] LAN beacon: %s session \"%s\" on UDP %d announced to the suite lobby (UDP 47071)\n", game, title ? title : "", port);
}

extern "C" void sgw_lan_beacon_stop(void)
{
	if (!g_beacon_run) return;
	g_beacon_run = 0;
	pthread_join(g_beacon_thread, NULL);
	fprintf(stderr, "[sgw] LAN beacon stopped\n");
}

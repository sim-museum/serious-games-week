// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#ifndef BOB_PLAYERDIR_H
#define BOB_PLAYERDIR_H

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <strings.h>
#include <errno.h>
#include <sys/stat.h>

static inline const char* bob_player_dir(char* buf, size_t n)
{
	const char* e = getenv("BOB_PLAYER_DIR");
	if (e && *e) { snprintf(buf, n, "%s", e); return buf; }
	const char* h = getenv("HOME");
#if defined(_WIN32)
	if (!h || !*h) h = getenv("USERPROFILE");
#endif
	snprintf(buf, n, "%s/sgw/Flight Sim/Battle of Britain", (h && *h) ? h : ".");
	return buf;
}

static inline int bob_mkdir_p(const char* path)
{
	char tmp[2048];
	snprintf(tmp, sizeof tmp, "%s", path);
	for (char* p = tmp + 1; *p; p++)
		if (*p == '/') { *p = 0; mkdir(tmp, 0777); *p = '/'; }
	if (mkdir(tmp, 0777) != 0 && errno != EEXIST) return -1;
	return 0;
}

static inline int bob_player_kind(const char* dirname)
{
	if (!strcasecmp(dirname, "savegame")) return 1;
	if (!strcasecmp(dirname, "videos"))   return 2;
	if (!strcasecmp(dirname, "stills"))   return 3;
	return 0;
}
static inline const char* bob_player_kind_name(int k) { return k == 1 ? "SAVEGAME" : k == 2 ? "VIDEOS" : k == 3 ? "STILLS" : ""; }

static inline int bob_ends_with(const char* s, const char* suf)
{
	size_t a = strlen(s), b = strlen(suf);
	return a >= b && !strcasecmp(s + a - b, suf);
}

static inline int bob_player_file(int kind, const char* file)
{
	if (kind == 1) return bob_ends_with(file, ".bsl") || bob_ends_with(file, ".bsr") || bob_ends_with(file, ".sav");
	if (kind == 2) return bob_ends_with(file, ".cam") || bob_ends_with(file, ".acmi")
	                   || (!strncasecmp(file, "flight-", 7) && bob_ends_with(file, ".dat"));
	if (kind == 3) return bob_ends_with(file, ".bmp");
	return 0;
}

static inline int bob_player_map(const char* path, char* out, size_t n)
{
	char w[2048]; size_t i = 0;
	for (; path[i] && i < sizeof w - 1; i++) w[i] = path[i] == '\\' ? '/' : path[i];
	w[i] = 0;
	char* file = strrchr(w, '/');
	if (!file || !file[1]) return 0;
	*file++ = 0;
	const char* dn = strrchr(w, '/'); dn = dn ? dn + 1 : w;
	int k = bob_player_kind(dn);
	if (!k || !bob_player_file(k, file)) return 0;
	char base[1536];
	bob_player_dir(base, sizeof base);
	snprintf(out, n, "%s/%s/%s", base, bob_player_kind_name(k), file);
	return 1;
}

static inline const char* bob_player_kind_dir(int k, char* out, size_t n)
{
	char base[1536]; bob_player_dir(base, sizeof base);
	snprintf(out, n, "%s/%s", base, bob_player_kind_name(k));
	return out;
}

static inline void bob_player_prepare_write(const char* mapped)
{
	char d[2048]; snprintf(d, sizeof d, "%s", mapped);
	char* s = strrchr(d, '/'); if (s) { *s = 0; bob_mkdir_p(d); }
}

#endif

// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#ifdef FF_LINUX

#define FF_NO_FOPEN_REDIRECT

#pragma pack(push,8)
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <cctype>
#include <unistd.h>
#include <fcntl.h>
#include <dirent.h>
#include <sys/stat.h>
#include <fnmatch.h>
#pragma pack(pop)

#include "compat_types.h"
#include "compat_winbase.h"
#include "io.h"
#include "ddraw.h"
#include "dsound.h"
#include "dinput.h"
#include "bob_playerdir.h"

static int resolve_nocase(const char *filepath, char *resolved, size_t resolvedSize) {
	char work[2048];
	size_t i = 0;
	for (; filepath[i] && i < sizeof(work) - 1; i++)
		work[i] = (filepath[i] == '\\') ? '/' : filepath[i];
	work[i] = '\0';

	const char *drive_c = getenv("BOB_DRIVE_C");
	const char *rem = NULL;
	if (((work[0]>='A'&&work[0]<='Z')||(work[0]>='a'&&work[0]<='z')) && work[1]==':')
		rem = work + 2;
	else if (work[0] == '/')
		rem = work;
#if defined(_WIN32)
	if (drive_c && drive_c[0] && rem && rem != work) {
		char dc[2048]; size_t k = 0;
		for (; drive_c[k] && k < sizeof(dc) - 1; k++) dc[k] = drive_c[k] == '\\' ? '/' : drive_c[k];
		dc[k] = 0;
		int keep = strncasecmp(work, dc, k) == 0 || access(work, F_OK) == 0;
		if (!keep && strncasecmp(rem, "/Program Files/", 15) != 0) {
			char par[2048]; snprintf(par, sizeof par, "%s%s", dc, rem);
			char* sl = strrchr(par, '/'); if (sl) *sl = 0;
			keep = access(par, F_OK) != 0;
		}
		if (keep) rem = NULL;
	}
#endif
	if (drive_c && drive_c[0] && rem && rem[0]=='/') {
		char mapped[2048];
		snprintf(mapped, sizeof(mapped), "%s%s", drive_c, rem);
		strncpy(work, mapped, sizeof(work)-1); work[sizeof(work)-1]='\0';
	}

	if (access(work, F_OK) == 0) {
		strncpy(resolved, work, resolvedSize - 1); resolved[resolvedSize - 1] = '\0'; return 0;
	}
	char out[2048];
	const char *p = work;
	if (*p == '/') { out[0] = '/'; out[1] = '\0'; p++; } else out[0] = '\0';
	char comp[512];
	while (*p) {
		size_t ci = 0;
		while (*p && *p != '/' && ci < sizeof(comp) - 1) comp[ci++] = *p++;
		comp[ci] = '\0';
		while (*p == '/') p++;
		if (ci == 0) continue;
		char candidate[2048];
		snprintf(candidate, sizeof(candidate), "%s%s%s", out, (out[0] && out[strlen(out)-1] != '/') ? "/" : "", comp);
		if (access(candidate, F_OK) == 0) { strncpy(out, candidate, sizeof(out)-1); out[sizeof(out)-1]='\0'; continue; }
		const char *dirPath = out[0] ? out : ".";
		DIR *d = opendir(dirPath);
		if (!d) return -1;
		struct dirent *e; int found = 0;
		while ((e = readdir(d)) != NULL) {
			if (strcasecmp(e->d_name, comp) == 0) {
				snprintf(candidate, sizeof(candidate), "%s%s%s", out, (out[0] && out[strlen(out)-1] != '/') ? "/" : "", e->d_name);
				strncpy(out, candidate, sizeof(out)-1); out[sizeof(out)-1]='\0'; found = 1; break;
			}
		}
		closedir(d);
		if (!found) {
			snprintf(candidate, sizeof(candidate), "%s%s%s", out, (out[0] && out[strlen(out)-1] != '/') ? "/" : "", comp);
			if (*p) { strncat(candidate, "/", sizeof(candidate)-strlen(candidate)-1); strncat(candidate, p, sizeof(candidate)-strlen(candidate)-1); }
			strncpy(resolved, candidate, resolvedSize-1); resolved[resolvedSize-1]='\0'; return -1;
		}
	}
	strncpy(resolved, out, resolvedSize-1); resolved[resolvedSize-1]='\0'; return 0;
}

static int find_in_dir(const char *dir, const char *name, char *out, size_t outsz) {
	snprintf(out, outsz, "%s/%s", dir, name);
	if (access(out, F_OK) == 0) return 1;
	DIR *d = opendir(dir);
	if (!d) return 0;
	struct dirent *e; int found = 0;
	while ((e = readdir(d)) != NULL)
		if (strcasecmp(e->d_name, name) == 0) { snprintf(out, outsz, "%s/%s", dir, e->d_name); found = 1; break; }
	closedir(d);
	return found;
}
static int resolve_player(const char *filepath, char *resolved, size_t resolvedSize, int writing) {
	char m[2048];
	if (bob_player_map(filepath, m, sizeof m)) {
		char *slash = strrchr(m, '/');
		char dir[2048]; snprintf(dir, sizeof dir, "%.*s", (int)(slash - m), m);
		if (writing) bob_player_prepare_write(m);
		if (find_in_dir(dir, slash + 1, resolved, resolvedSize) || writing) {
			if (!resolved[0]) snprintf(resolved, resolvedSize, "%s", m);
			return 0;
		}
	}
	return resolve_nocase(filepath, resolved, resolvedSize);
}

extern "C" int bob_resolve_path(const char *in, char *out, unsigned long outsz) {
	if (!in || !out || outsz == 0) return 0;
	out[0] = '\0';
	int rc = resolve_player(in, out, (size_t)outsz, 0);
	if (getenv("BOB_TRACE_FOPEN"))
		fprintf(stderr, "[resolve] [%s] -> [%s] rc=%d\n", in, out, rc);
	return out[0] ? 1 : 0;
}
extern "C" int bob_resolve_path_w(const char *in, char *out, unsigned long outsz) {
	if (!in || !out || outsz == 0) return 0;
	out[0] = '\0';
	int rc = resolve_player(in, out, (size_t)outsz, 1);
	if (getenv("BOB_TRACE_FOPEN"))
		fprintf(stderr, "[resolve-w] [%s] -> [%s] rc=%d\n", in, out, rc);
	return out[0] ? 1 : 0;
}

extern "C" int bob_delete_file(const char *filepath) {
	if (!filepath) return 0;
	char resolved[2048];
	if (resolve_player(filepath, resolved, sizeof(resolved), 0) == 0) return unlink(resolved) == 0;
	char path[2048]; size_t i = 0;
	for (; filepath[i] && i < sizeof(path) - 1; i++) path[i] = (filepath[i] == '\\') ? '/' : filepath[i];
	path[i] = '\0';
	return unlink(path) == 0;
}

extern "C" FILE *fopen_nocase(const char *filepath, const char *mode) {
	if (!filepath || !mode) return NULL;
	static const int trace = getenv("BOB_TRACE_FOPEN") ? 1 : 0;
	char resolved[2048];
	int wr = (strchr(mode, 'w') || strchr(mode, 'a') || strchr(mode, '+')) ? 1 : 0;
	if (resolve_player(filepath, resolved, sizeof(resolved), wr) == 0) {
		if (trace) fprintf(stderr, "[fopen] OK   [%s] (%s) -> %s\n", filepath, mode, resolved);
		struct stat st;
		if (stat(resolved, &st) == 0 && S_ISDIR(st.st_mode)) return NULL;
		return fopen(resolved, mode);
	}
	if (trace) fprintf(stderr, "[fopen] MISS [%s] (%s)\n", filepath, mode);
	if (strchr(mode, 'w') || strchr(mode, 'a')) return fopen(resolved, mode);
	return NULL;
}
extern "C" int open_nocase(const char *filepath, int flags, int mode) {
	if (!filepath) return -1;
	char resolved[2048];
	int wr = (flags & (O_WRONLY | O_RDWR | O_CREAT)) ? 1 : 0;
	if (resolve_player(filepath, resolved, sizeof(resolved), wr) == 0) return open(resolved, flags, mode);
	if (flags & O_CREAT) return open(resolved, flags, mode);
	return -1;
}

struct BOB_FIND_CTX { DIR *dir; char dirPath[1024]; char pattern[512]; char altPath[1024]; char newPath[1024]; int inAlt; };
static void fill_finddata(BOB_FIND_CTX *ctx, const char *name, struct _finddata_t *out) {
	memset(out, 0, sizeof(*out));
	strncpy(out->name, name, sizeof(out->name) - 1);
	char full[2048]; snprintf(full, sizeof(full), "%s/%s", ctx->dirPath, name);
	struct stat st;
	if (stat(full, &st) == 0) {
		out->attrib = S_ISDIR(st.st_mode) ? _A_SUBDIR : _A_NORMAL;
		out->size = (unsigned long)st.st_size;
		out->time_write = (long)st.st_mtime; out->time_access = (long)st.st_atime; out->time_create = (long)st.st_ctime;
	}
}
static int find_next_entry(BOB_FIND_CTX *ctx, struct _finddata_t *out) {
	for (;;) {
		struct dirent *e;
		while ((e = readdir(ctx->dir)) != NULL) {
			if (!strcmp(e->d_name, ".") || !strcmp(e->d_name, "..")) continue;
			if (fnmatch(ctx->pattern, e->d_name, FNM_CASEFOLD) != 0) continue;
			if (ctx->inAlt && ctx->newPath[0]) { char t[2048]; if (find_in_dir(ctx->newPath, e->d_name, t, sizeof t)) continue; }
			fill_finddata(ctx, e->d_name, out); return 1;
		}
		if (!ctx->altPath[0]) return 0;
		closedir(ctx->dir);
		strcpy(ctx->dirPath, ctx->altPath); ctx->altPath[0] = 0;
		ctx->dir = opendir(ctx->dirPath);
		if (!ctx->dir) return 0;
		ctx->inAlt = 1;
	}
}
#if !defined(_WIN32)
extern "C" intptr_t _findfirst(const char *filespec, struct _finddata_t *fileinfo) {
	if (!filespec) return -1;
	char work[1536]; size_t i = 0;
	for (; filespec[i] && i < sizeof(work)-1; i++) work[i] = (filespec[i]=='\\')?'/':filespec[i];
	work[i] = '\0';
	BOB_FIND_CTX *ctx = new BOB_FIND_CTX;
	memset(ctx, 0, sizeof *ctx);
	char *slash = strrchr(work, '/');
	char oldDir[1024]; oldDir[0] = 0;
	if (slash) {
		*slash = '\0'; char rd[1024];
		if (resolve_nocase(work, rd, sizeof(rd)) == 0) { strncpy(ctx->dirPath, rd, sizeof(ctx->dirPath)-1); strcpy(oldDir, ctx->dirPath); }
		else strncpy(ctx->dirPath, work, sizeof(ctx->dirPath)-1);
		ctx->dirPath[sizeof(ctx->dirPath)-1]='\0'; strncpy(ctx->pattern, slash+1, sizeof(ctx->pattern)-1);
	} else { strcpy(ctx->dirPath, "."); strncpy(ctx->pattern, work, sizeof(ctx->pattern)-1); }
	ctx->pattern[sizeof(ctx->pattern)-1]='\0';
	int kind = 0;
	if (slash) { const char *bn = strrchr(work, '/'); kind = bob_player_kind(bn ? bn + 1 : work); }
	if (kind) {
		bob_player_kind_dir(kind, ctx->newPath, sizeof ctx->newPath);
		strcpy(ctx->altPath, oldDir);
		strcpy(ctx->dirPath, ctx->newPath);
	}
	ctx->dir = opendir(ctx->dirPath);
	if (!ctx->dir && ctx->altPath[0]) {
		strcpy(ctx->dirPath, ctx->altPath); ctx->altPath[0] = 0; ctx->inAlt = 1;
		ctx->dir = opendir(ctx->dirPath);
	}
	if (!ctx->dir) { delete ctx; return -1; }
	if (find_next_entry(ctx, fileinfo)) return (intptr_t)ctx;
	if (ctx->dir) closedir(ctx->dir);
	delete ctx; return -1;
}
extern "C" int _findnext(intptr_t handle, struct _finddata_t *fileinfo) {
	if (handle == -1 || handle == 0) return -1;
	BOB_FIND_CTX *ctx = (BOB_FIND_CTX *)handle;
	return (ctx->dir && find_next_entry(ctx, fileinfo)) ? 0 : -1;
}
extern "C" int _findclose(intptr_t handle) {
	if (handle == -1 || handle == 0) return -1;
	BOB_FIND_CTX *ctx = (BOB_FIND_CTX *)handle; if (ctx->dir) closedir(ctx->dir); delete ctx; return 0;
}
#endif
extern "C" char *_itoa(int value, char *str, int radix) {
	if (radix == 16) sprintf(str, "%x", value);
	else if (radix == 8) sprintf(str, "%o", value);
	else sprintf(str, "%d", value);
	return str;
}

HRESULT DirectSoundEnumerateA(LPDSENUMCALLBACKA, void *) { return 0; }

#define BOBGUID(n) extern const GUID n; extern const GUID n = {0,0,0,{0,0,0,0,0,0,0,0}}
BOBGUID(BOB_GUID);
BOBGUID(CLSID_DirectMusicSegment);
BOBGUID(IID_IDirectMusicObject);
BOBGUID(IID_IDirectMusicSegment);
BOBGUID(GUID_StandardMIDIFile);
BOBGUID(GUID_PerfMasterVolume);
extern const GUID CLSID_DirectPlay;  extern const GUID CLSID_DirectPlay  = {0xd1eb6d20,0x8923,0x11d0,{0x9d,0x97,0x00,0xa0,0xc9,0x0a,0x43,0xcb}};
extern const GUID IID_IDirectPlay4A; extern const GUID IID_IDirectPlay4A = {0x9d460580,0xa822,0x11cf,{0x96,0x0c,0x00,0x80,0xc7,0x53,0x4e,0x82}};
BOBGUID(DPSPGUID_IPX);
BOBGUID(DPSPGUID_TCPIP);
BOBGUID(DPSPGUID_SERIAL);
BOBGUID(DPSPGUID_MODEM);
extern const GUID GUID_SysKeyboard; extern const GUID GUID_SysKeyboard = {0x6F1D2B61,0xD5A0,0x11CF,{0xBF,0xC7,0x44,0x45,0x53,0x54,0x00,0x00}};
extern const GUID GUID_Joystick;    extern const GUID GUID_Joystick    = {0x6F1D2B70,0xD5A0,0x11CF,{0xBF,0xC7,0x44,0x45,0x53,0x54,0x00,0x00}};
extern const GUID GUID_SysMouse;    extern const GUID GUID_SysMouse    = {0x6F1D2B60,0xD5A0,0x11CF,{0xBF,0xC7,0x44,0x45,0x53,0x54,0x00,0x00}};
#define DIOBJGUID(n,d1) extern const GUID n; extern const GUID n = {d1,0xC9F3,0x11CF,{0xBF,0xC7,0x44,0x45,0x53,0x54,0x00,0x00}}
DIOBJGUID(GUID_XAxis,  0xA36D02E0);
DIOBJGUID(GUID_YAxis,  0xA36D02E1);
DIOBJGUID(GUID_ZAxis,  0xA36D02E2);
DIOBJGUID(GUID_RzAxis, 0xA36D02E3);
DIOBJGUID(GUID_Button, 0xA36D02F0);
DIOBJGUID(GUID_POV,    0xA36D02F2);
extern const GUID GUID_Key; extern const GUID GUID_Key = {0x55728220,0xD33C,0x11CF,{0xBF,0xC7,0x44,0x45,0x53,0x54,0x00,0x00}};
BOBGUID(GUID_ConstantForce);
BOBGUID(GUID_RampForce);
BOBGUID(GUID_Square);
BOBGUID(GUID_Sine);
BOBGUID(GUID_Triangle);
BOBGUID(GUID_SawtoothUp);
BOBGUID(GUID_SawtoothDown);
BOBGUID(GUID_Spring);
BOBGUID(GUID_Damper);
BOBGUID(GUID_Inertia);
BOBGUID(GUID_Friction);
BOBGUID(GUID_RandomNoise);
BOBGUID(GUID_Download);
BOBGUID(GUID_Unload);
#undef BOBGUID

#ifndef INVALID_HANDLE_VALUE
#define INVALID_HANDLE_VALUE ((HANDLE)(intptr_t)-1)
#endif
HANDLE FindFirstFileA(LPCSTR, LPWIN32_FIND_DATAA) { return INVALID_HANDLE_VALUE; }
BOOL   FindNextFileA(HANDLE, LPWIN32_FIND_DATAA) { return FALSE; }

extern const DIDATAFORMAT c_dfDIKeyboard;
const DIDATAFORMAT c_dfDIKeyboard = {0};

class CWinApp; class CWnd;
extern CWinApp* g_pBobApp;
CWinApp*   AfxGetApp()            { return g_pBobApp; }
extern CWnd* g_pBobMainWnd;
CWnd*      AfxGetMainWnd()        { return g_pBobMainWnd; }
HINSTANCE  AfxGetInstanceHandle() { return 0; }

extern "C" HWND WINAPI HtmlHelpA(HWND, LPCSTR, UINT, DWORD) { return 0; }
extern "C" HWND WINAPI HtmlHelpW(HWND, LPCWSTR, UINT, DWORD) { return 0; }

int BAD_RV = (int)0x80000000;
char *compiledate = (char *)__DATE__;

#endif

long g_bobLandTexFail[8] = {0,0,0,0,0,0,0,0};

extern "C" void bob_raidnum_refused(int entry, const void* base)
{
    static int on = -1, n = 0;
    if (on < 0) on = getenv("BOB_TRACE_RAIDNUM") ? 1 : 0;
    if (!on) return;
    if (n++ < 20)
        fprintf(stderr, "[raidnum] REFUSED MinSq(entry=%d): raidnumentries=%p\n", entry, base);
}

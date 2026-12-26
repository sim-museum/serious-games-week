// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <math.h>
#include <limits.h>
#include <time.h>
#include <dirent.h>
#include <sys/stat.h>
#include <sys/statvfs.h>
#include "bob_playerdir.h"

extern "C" {
int  bob_live_replaylab_enabled(void);
void bob_live_replaylab_start(const char* acmi_path);

static double g_acmi_agl = -1e300;
void bob_acmi_agl(double agl) { g_acmi_agl = agl; }
static char g_acmi_extra[512];
static int  g_acmi_serial = 0;
int bob_acmi_serial(void) { return g_acmi_serial; }
void bob_acmi_extra(const char* props)
{
    size_t n = props ? strlen(props) : 0;
    if (n >= sizeof g_acmi_extra) n = sizeof g_acmi_extra - 1;
    memcpy(g_acmi_extra, props ? props : "", n);
    g_acmi_extra[n] = 0;
}

static const char* acmi_esc(const char* s)
{
    static char buf[4][256];
    static int k = 0;
    char* o = buf[k = (k + 1) & 3];
    size_t n = 0;
    for (; s && *s && n + 2 < sizeof buf[0]; s++) {
        if (*s == ',' || *s == '\\') o[n++] = '\\';
        if (*s == '\r' || *s == '\n') continue;
        o[n++] = *s;
    }
    o[n] = 0;
    return o;
}


static FILE* g_acmi = 0;
static char  g_acmi_path[512];
static char  g_acmi_kept[4096];
static int   g_acmi_objects = 0;
static double g_acmi_lastT = -1.0;
static unsigned long g_acmi_base = 0;
static long          g_acmi_lastRaw = -1;

static const double ACMI_REF_LON =  0.5;
static const double ACMI_REF_LAT = 51.0;

int bob_acmi_enabled(void)
{
    const char* e = getenv("BOB_ACMI");
    return (e && e[0] == '0') ? 0 : 1;
}

int bob_acmi_begin(const char* title)
{
    if (!bob_acmi_enabled()) return 0;
    if (g_acmi) { fclose(g_acmi); g_acmi = 0; }
    g_acmi_objects = 0; g_acmi_lastT = -1.0;
    g_acmi_base = 0; g_acmi_lastRaw = -1;
    g_acmi_serial++; g_acmi_extra[0] = 0;
    g_acmi_kept[0] = 0;
    snprintf(g_acmi_path, sizeof(g_acmi_path), "%s", "acmi_current.txt");
    g_acmi = fopen(g_acmi_path, "wb");
    if (!g_acmi) return 0;
    fprintf(g_acmi, "FileType=text/acmi/tacview\r\n");
    fprintf(g_acmi, "FileVersion=2.2\r\n");
    fprintf(g_acmi, "0,ReferenceTime=1940-07-10T00:00:00Z\r\n");
    fprintf(g_acmi, "0,ReferenceLongitude=%.6f\r\n", ACMI_REF_LON);
    fprintf(g_acmi, "0,ReferenceLatitude=%.6f\r\n",  ACMI_REF_LAT);
    fprintf(g_acmi, "0,DataSource=Battle of Britain (Rowan\\, 2000) -- Linux port\r\n");
    fprintf(g_acmi, "0,DataRecorder=bob_acmi (EPIC L)\r\n");
    fprintf(g_acmi, "0,Title=%s\r\n", acmi_esc((title && *title) ? title : "Battle of Britain sortie"));
    fflush(g_acmi);
    if (bob_live_replaylab_enabled()) {
        char full[4096];
        const char* p = realpath(g_acmi_path, full) ? full : g_acmi_path;
        bob_live_replaylab_start(p);
    }
    return 1;
}

unsigned long bob_acmi_frame_monotonic(unsigned long raw)
{
    if (g_acmi_lastRaw >= 0 && (long)raw < g_acmi_lastRaw)
        g_acmi_base += (unsigned long)(g_acmi_lastRaw + 1);
    g_acmi_lastRaw = (long)raw;
    return g_acmi_base + raw;
}

int bob_acmi_time(double seconds)
{
    if (!g_acmi) return 0;
    if (seconds <= g_acmi_lastT) return 0;
    fprintf(g_acmi, "#%.2f\r\n", seconds);
    g_acmi_lastT = seconds;
    { static int n = 0; static int live = -1; if (live < 0) live = bob_live_replaylab_enabled();
      if (live || ++n >= 25) { n = 0; fflush(g_acmi); } }
    return 1;
}

void bob_acmi_object_ias(unsigned long id, double u, double v, double alt,
                        double roll, double pitch, double yaw,
                        const char* name, const char* type, const char* color, int isPlayer,
                        double ias);

void bob_acmi_object(unsigned long id, double u, double v, double alt,
                    double roll, double pitch, double yaw,
                    const char* name, const char* type, const char* color, int isPlayer)
{
    bob_acmi_object_ias(id, u, v, alt, roll, pitch, yaw, name, type, color, isPlayer, -1.0);
}

void bob_acmi_object_ias(unsigned long id, double u, double v, double alt,
                        double roll, double pitch, double yaw,
                        const char* name, const char* type, const char* color, int isPlayer,
                        double ias)
{
    if (!g_acmi || !id) return;
    {
    double _refLat = ACMI_REF_LAT, _refLon = ACMI_REF_LON, _oU = 0.0, _oV = 0.0;
    { const char* r = getenv("BOB_ACMI_REF");
      if (r) sscanf(r, "%lf,%lf", &_refLat, &_refLon);
      const char* o = getenv("BOB_ACMI_ORIGIN");
      if (o) sscanf(o, "%lf,%lf", &_oU, &_oV); }
    const double _mPerDegLat = 111132.0;
    const double _mPerDegLon = 111320.0 * cos(_refLat * 3.14159265358979323846 / 180.0);
    double _lat = _refLat + (v - _oV) / _mPerDegLat;
    double _lon = _refLon + (u - _oU) / _mPerDegLon;
    double _yawTv = yaw;
    if (getenv("BOB_ACMI_NEGYAW")) _yawTv = 360.0 - yaw;
    if (_yawTv >= 360.0) _yawTv -= 360.0;
    if (_yawTv < 0.0) _yawTv += 360.0;
    if (!getenv("BOB_ACMI_ABSLONLAT")) { _lon -= ACMI_REF_LON; _lat -= ACMI_REF_LAT; }
    fprintf(g_acmi, "%lx,T=%.7f|%.7f|%.2f|%.2f|%.2f|%.2f|%.2f|%.2f|%.2f",
            id, _lon, _lat, alt, roll, pitch, _yawTv, u, v, yaw);
    }
    if (name  && *name)  fprintf(g_acmi, ",Name=%s", acmi_esc(name));
    if (type  && *type)  fprintf(g_acmi, ",Type=%s", acmi_esc(type));
    if (color && *color) fprintf(g_acmi, ",Color=%s", acmi_esc(color));
    if (isPlayer)        fprintf(g_acmi, ",Pilot=Player");
    if (ias >= 0.0)      fprintf(g_acmi, ",IAS=%.2f", ias);
    if (g_acmi_agl > -1e299) { fprintf(g_acmi, ",AGL=%.2f", g_acmi_agl); g_acmi_agl = -1e300; }
    if (g_acmi_extra[0]) { fputs(g_acmi_extra, g_acmi); g_acmi_extra[0] = 0; }
    fprintf(g_acmi, "\r\n");
    g_acmi_objects++;
}

void bob_acmi_remove(unsigned long id)
{
    if (!g_acmi || !id) return;
    fprintf(g_acmi, "-%lx\r\n", id);
}

static unsigned long g_wr_frame[0x4400];
static unsigned short g_wr_ids[0x4400];
static int g_wr_n = 0, g_wr_serial = -1;
static void wr_reset_if_new(void)
{
    if (g_wr_serial == g_acmi_serial) return;
    g_wr_serial = g_acmi_serial; g_wr_n = 0; memset(g_wr_frame, 0, sizeof g_wr_frame);
}
void bob_acmi_written(unsigned long id, unsigned long frame)
{
    if (!g_acmi || id == 0 || id >= 0x4400) return;
    wr_reset_if_new();
    if (g_wr_frame[id] == 0 && g_wr_n < 0x4400) g_wr_ids[g_wr_n++] = (unsigned short)id;
    g_wr_frame[id] = frame + 1;
}
void bob_acmi_sweep(unsigned long frame)
{
    if (!g_acmi) return;
    wr_reset_if_new();
    int k = 0;
    for (int i = 0; i < g_wr_n; i++) {
        unsigned id = g_wr_ids[i];
        if (g_wr_frame[id] == frame + 1) { g_wr_ids[k++] = (unsigned short)id; continue; }
        bob_acmi_remove(id);
        g_wr_frame[id] = 0;
    }
    g_wr_n = k;
}

void bob_acmi_event(unsigned long id, const char* type, const char* text)
{
    if (!g_acmi || !id) return;
    fprintf(g_acmi, "0,Event=%s|%lx|%s\r\n", type, id, acmi_esc(text ? text : ""));
}

void bob_acmi_projectile(unsigned long id, double u, double v, double alt, int first,
                         unsigned long parent, const char* name, const char* type, const char* color)
{
    if (!g_acmi || !id) return;
    double _refLat = ACMI_REF_LAT, _refLon = ACMI_REF_LON, _oU = 0.0, _oV = 0.0;
    { const char* r = getenv("BOB_ACMI_REF"); if (r) sscanf(r, "%lf,%lf", &_refLat, &_refLon);
      const char* o = getenv("BOB_ACMI_ORIGIN"); if (o) sscanf(o, "%lf,%lf", &_oU, &_oV); }
    const double _mPerDegLat = 111132.0;
    const double _mPerDegLon = 111320.0 * cos(_refLat * 3.14159265358979323846 / 180.0);
    double _lat = _refLat + (v - _oV) / _mPerDegLat, _lon = _refLon + (u - _oU) / _mPerDegLon;
    if (!getenv("BOB_ACMI_ABSLONLAT")) { _lon -= ACMI_REF_LON; _lat -= ACMI_REF_LAT; }
    fprintf(g_acmi, "%lx,T=%.7f|%.7f|%.2f|%.2f|%.2f", id, _lon, _lat, alt, u, v);
    if (first)
    {   if (type && *type)   fprintf(g_acmi, ",Type=%s", acmi_esc(type));
        if (name && *name)   fprintf(g_acmi, ",Name=%s", acmi_esc(name));
        if (parent)          fprintf(g_acmi, ",Parent=%lx", parent);
        if (color && *color) fprintf(g_acmi, ",Color=%s", acmi_esc(color)); }
    fprintf(g_acmi, "\r\n");
}

void bob_acmi_event2(const char* type, unsigned long id1, unsigned long id2, const char* text)
{
    if (!g_acmi) return;
    fprintf(g_acmi, "0,Event=%s|%lx|%lx|%s\r\n", type, id1, id2, acmi_esc(text ? text : ""));
}

static long long keep_size_plain(const char* p) { FILE* f = fopen(p, "rb"); long long n = -1; if (f) { fseek(f, 0, SEEK_END); n = ftell(f); fclose(f); } return n; }
int bob_acmi_active(void)   { return g_acmi ? 1 : 0; }
const char* bob_acmi_kept_path(void)
{
    if (!g_acmi_kept[0]) return "";
    long long n = keep_size_plain(g_acmi_kept);
    return n > 0 ? g_acmi_kept : "";
}
int bob_acmi_count(void)    { return g_acmi_objects; }

void bob_acmi_end(void)
{
    if (!g_acmi) return;
    fclose(g_acmi); g_acmi = 0;
}

static int bob_acmi_save_to(const char* out);
int bob_acmi_save_as(const char* camname)
{
    if (!bob_acmi_enabled() || !camname || !*camname) return 0;
    char stem[512]; snprintf(stem, sizeof(stem), "%s", camname);
    char* dot = strrchr(stem, '.'); if (dot) *dot = 0;
    const char* bs = strrchr(stem, '/'); const char* bs2 = strrchr(stem, '\\'); if (bs2 > bs) bs = bs2;
    char vd[1600]; bob_player_kind_dir(2, vd, sizeof vd);
    char out[1700]; snprintf(out, sizeof(out), "%s/%s.acmi", vd, bs ? bs + 1 : stem);
    bob_player_prepare_write(out);
    return bob_acmi_save_to(out);
}

static int bob_acmi_save_to(const char* out)
{
    if (g_acmi) fflush(g_acmi);
    FILE* in = fopen(g_acmi_path, "rb");
    if (!in) return 0;
    FILE* o = fopen(out, "wb");
    if (!o) { fclose(in); return 0; }
    char buf[8192]; size_t n; long carry = 0;
    while ((n = fread(buf, 1, sizeof(buf), in)) > 0) {
        size_t last = 0, i;
        for (i = 0; i < n; i++) if (buf[i] == '\n') last = i + 1;
        if (last) { fwrite(buf, 1, last, o); carry = 0; }
        if (last < n) {
            memmove(buf, buf + last, n - last);
            carry = (long)(n - last);
            size_t got = fread(buf + carry, 1, sizeof(buf) - carry, in);
            if (got == 0) break;
            n = carry + got;
            size_t l2 = 0; for (i = 0; i < n; i++) if (buf[i] == '\n') l2 = i + 1;
            if (l2) fwrite(buf, 1, l2, o);
            if (l2 >= n) continue;
            memmove(buf, buf + l2, n - l2); carry = (long)(n - l2);
        }
    }
    fclose(o); fclose(in);
    if (getenv("BOB_TRACE_ACMI"))
        fprintf(stderr, "[acmi] wrote %s (%d object samples)\n", out, g_acmi_objects);
    return 1;
}

static int g_opt_session[2] = { -1, -1 };
static const char* const g_opt_key[2] = { "replaylab_window", "record_flights" };
static const char* const g_opt_env[2] = { "BOB_LIVE_REPLAYLAB", "BOB_RECORD_FLIGHTS" };
static void opt_file_path(char* out, size_t n) { char b[1536]; bob_player_dir(b, sizeof b); snprintf(out, n, "%s/recording.cfg", b); }
static int opt_parse(const char* v)
{
    while (v && (*v == ' ' || *v == '\t')) v++;
    if (!v || !*v || *v == '\r' || *v == '\n') return -1;
    if (v[0] == 'a' || v[0] == 'A') return 2;
    if (v[0] == '0' || !strncasecmp(v, "off", 3) || !strncasecmp(v, "no", 2)) return 0;
    return 1;
}
static int opt_file_get(int k)
{
    char p[1700]; opt_file_path(p, sizeof p);
    FILE* f = fopen(p, "r"); if (!f) return -1;
    char line[256]; int v = -1; size_t kl = strlen(g_opt_key[k]);
    while (fgets(line, sizeof line, f))
        if (!strncmp(line, g_opt_key[k], kl) && line[kl] == '=') v = opt_parse(line + kl + 1);
    fclose(f);
    return v;
}
int bob_flight_option(int k, int* from)
{
    if (k < 0 || k > 1) return 0;
    int src = 3, v = 1;
    const char* e = getenv(g_opt_env[k]);
    if (g_opt_session[k] >= 0) { src = 0; v = g_opt_session[k]; }
    else if (e && *e) { src = 1; v = opt_parse(e); }
    else { int fv = opt_file_get(k); if (fv >= 0) { src = 2; v = fv; } }
    if (k == 1 && v == 2) v = 1;
    if (from) *from = src;
    return v;
}
void bob_flight_option_set(int k, int v)
{
    if (k < 0 || k > 1) return;
    g_opt_session[k] = v;
    char p[1700]; opt_file_path(p, sizeof p);
    { char d[1700]; snprintf(d, sizeof d, "%s", p); char* s = strrchr(d, '/'); if (s) { *s = 0; bob_mkdir_p(d); } }
    FILE* f = fopen(p, "w");
    if (!f) { fprintf(stderr, "[recording] cannot write %s\n", p); return; }
    fprintf(f, "# Battle of Britain: written by the campaign's More menu; the launcher's Settings take it over when this file is newer\n");
    for (int i = 0; i < 2; i++) { int x = bob_flight_option(i, 0); fprintf(f, "%s=%s\n", g_opt_key[i], x == 2 ? "auto" : x ? "on" : "off"); }
    fclose(f);
    fprintf(stderr, "[recording] More menu: %s=%s (this session; %s)\n", g_opt_key[k], v == 2 ? "auto" : v ? "on" : "off", p);
}
int bob_record_flights(void)
{
    const char* e = getenv("BOB_REPLAY_KEEP");
    if (e && e[0] == '0') return 0;
    return bob_flight_option(1, 0) != 0;
}
int bob_record_default(void)
{
    return bob_record_flights() || bob_live_replaylab_enabled();
}
static char g_flight_label[96];
void bob_flight_label(const char* s)
{
    size_t n = 0; int sp = 1;
    for (; s && *s && n + 1 < sizeof g_flight_label; s++) {
        char c = *s;
        int ok = (c >= 'A' && c <= 'Z') || (c >= 'a' && c <= 'z') || (c >= '0' && c <= '9') || c == '-' || c == '.';
        if (!ok) { if (!sp) { g_flight_label[n++] = ' '; sp = 1; } continue; }
        g_flight_label[n++] = c; sp = 0;
    }
    while (n && g_flight_label[n - 1] == ' ') n--;
    g_flight_label[n] = 0;
}
static int g_replay_fresh = 0;
void bob_replay_recorded(void) { g_replay_fresh = 1; }

FILE* fopen_nocase(const char* filepath, const char* mode);
static long long keep_size(const char* p) { FILE* f = fopen_nocase(p, "rb"); long long n = -1; if (f) { fseek(f, 0, SEEK_END); n = ftell(f); fclose(f); } return n; }
static int keep_copy(const char* from, const char* to)
{
    FILE* i = fopen_nocase(from, "rb"); if (!i) return 0;
    FILE* o = fopen(to, "wb"); if (!o) { fclose(i); return 0; }
    char buf[65536]; size_t n; int ok = 1;
    while ((n = fread(buf, 1, sizeof buf, i)) > 0) if (fwrite(buf, 1, n, o) != n) { ok = 0; break; }
    if (fclose(o) != 0) ok = 0;
    fclose(i);
    if (!ok) remove(to);
    return ok;
}
static int keep_ours(const char* stem)
{
    if (!strncmp(stem, "flight-", 7)) return 1;
    const char* m = "0000-00-00 0000 ";
    for (int i = 0; m[i]; i++) {
        if (m[i] == '0') { if (stem[i] < '0' || stem[i] > '9') return 0; }
        else if (stem[i] != m[i]) return 0;
    }
    return 1;
}
struct KeepEnt { char stem[128]; double bytes; long mtime; };
static int keep_by_time(const void* a, const void* b)
{
    const KeepEnt* x = (const KeepEnt*)a; const KeepEnt* y = (const KeepEnt*)b;
    return x->mtime != y->mtime ? (x->mtime < y->mtime ? -1 : 1) : strcmp(x->stem, y->stem);
}
static const char* const g_keep_ext[] = { ".cam", ".acmi", ".dat" };
static int keep_list(const char* dir, KeepEnt* v, int maxn, double* total)
{
    int n = 0; *total = 0;
    DIR* d = opendir(dir); if (!d) return 0;
    while (struct dirent* de = readdir(d)) {
        size_t l = strlen(de->d_name); int x = -1;
        for (int k = 0; k < 3; k++) { size_t el = strlen(g_keep_ext[k]); if (l > el && !strcasecmp(de->d_name + l - el, g_keep_ext[k])) { x = (int)el; break; } }
        if (x < 0 || l - x >= sizeof v[0].stem) continue;
        char stem[128]; memcpy(stem, de->d_name, l - x); stem[l - x] = 0;
        if (!keep_ours(stem)) continue;
        if (!strncmp(stem, "flight-", 7) && !strcasecmp(de->d_name + l - x, ".cam")) continue;
        char p[1800]; snprintf(p, sizeof p, "%s/%s", dir, de->d_name);
        struct stat st; if (stat(p, &st) != 0) continue;
        int i = 0; for (; i < n; i++) if (!strcmp(v[i].stem, stem)) break;
        if (i == n) { if (n >= maxn) continue; snprintf(v[n].stem, sizeof v[n].stem, "%s", stem); v[n].bytes = 0; v[n].mtime = 0; n++; }
        v[i].bytes += (double)st.st_size; *total += (double)st.st_size;
        if ((long)st.st_mtime > v[i].mtime) v[i].mtime = (long)st.st_mtime;
    }
    closedir(d);
    qsort(v, n, sizeof v[0], keep_by_time);
    return n;
}
int bob_replay_keep(const char* datpath)
{
    const int fresh = g_replay_fresh; g_replay_fresh = 0;
    if (!bob_record_flights()) {
        bob_acmi_end(); g_flight_label[0] = 0;
        fprintf(stderr, "[replaykeep] recording is off (the More menu, the launcher's Settings or BOB_REPLAY_KEEP=0): nothing kept\n"); fflush(stderr);
        return 0;
    }
    if (!datpath || !*datpath) return 0;
    char src[600]; snprintf(src, sizeof src, "%s", datpath);
    char dir[1600];
    const char* ovr = getenv("BOB_REPLAY_KEEP_DIR");
    if (ovr && *ovr) snprintf(dir, sizeof dir, "%s", ovr);
    else bob_player_kind_dir(2, dir, sizeof dir);
    long long sz = keep_size(src);
    if (!fresh && sz > 0) { fprintf(stderr, "[replaykeep] replay.dat is an earlier flight's (the recorder did not run in this one): not kept\n"); sz = -1; }
    if (sz <= 0 && !g_acmi) { fprintf(stderr, "[replaykeep] no replay and no Replay Lab recording in this flight, nothing to keep\n"); g_flight_label[0] = 0; return 0; }
    if (g_acmi) fflush(g_acmi);
    long long az = g_acmi ? keep_size_plain(g_acmi_path) : 0; if (az < 0) az = 0;
    bob_mkdir_p(dir);
    {
        struct statvfs vf;
        const double reserve = (getenv("BOB_FLIGHT_KEEP_FREE_MB") ? atof(getenv("BOB_FLIGHT_KEEP_FREE_MB")) : 2048.0) * 1048576.0;
        if (statvfs(dir, &vf) == 0) {
            const double freeb = (double)vf.f_bavail * (double)vf.f_frsize;
            if (freeb - (double)(sz > 0 ? sz : 0) - (double)az < reserve) {
                fprintf(stderr, "[replaykeep] the disk has %.0f MB free (keeps %.0f MB spare): this flight is not kept\n", freeb / 1048576.0, reserve / 1048576.0);
                bob_acmi_end(); g_flight_label[0] = 0; fflush(stderr);
                return 0;
            }
        }
    }
    time_t t = time(0); struct tm tmv; localtime_r(&t, &tmv);
    char when[32]; strftime(when, sizeof when, "%Y-%m-%d %H%M", &tmv);
    char stem[160];
    snprintf(stem, sizeof stem, "%s %s", when, g_flight_label[0] ? g_flight_label : "Flight");
    {
        char base[160]; snprintf(base, sizeof base, "%s", stem);
        for (int k = 2; k < 100; k++) {
            char a[1800], b[1800];
            snprintf(a, sizeof a, "%s/%s.cam", dir, stem); snprintf(b, sizeof b, "%s/%s.acmi", dir, stem);
            if (keep_size_plain(a) < 0 && keep_size_plain(b) < 0) break;
            snprintf(stem, sizeof stem, "%s %d", base, k);
        }
    }
    char dst[1800], acm[1800];
    snprintf(dst, sizeof dst, "%s/%s.cam", dir, stem);
    snprintf(acm, sizeof acm, "%s/%s.acmi", dir, stem);
    int ok = sz > 0 ? keep_copy(src, dst) : 0;
    int ra = g_acmi ? bob_acmi_save_to(acm) : 0;
    bob_acmi_end();
    g_flight_label[0] = 0;
    if (ra) { if (!realpath(acm, g_acmi_kept)) snprintf(g_acmi_kept, sizeof g_acmi_kept, "%s", acm); }
    fprintf(stderr, "[replaykeep] kept \"%s\": replay %s (%lld bytes) and Replay Lab %s (%lld bytes) in %s\n",
            stem, ok ? "yes" : "no", sz > 0 ? sz : 0, ra ? "yes" : "no", ra ? keep_size_plain(acm) : 0, dir);
    fflush(stderr);
    {
        const int cap = getenv("BOB_FLIGHT_KEEP") ? atoi(getenv("BOB_FLIGHT_KEEP")) : 0;
        const double budget = (getenv("BOB_FLIGHT_KEEP_MB") ? atof(getenv("BOB_FLIGHT_KEEP_MB")) : 2048.0) * 1048576.0;
        enum { MAXN = 4096 };
        static KeepEnt ents[MAXN]; double total = 0;
        int n = keep_list(dir, ents, MAXN, &total);
        for (int i = 0; i + 1 < n && ((cap > 0 && n - i > cap) || total > budget); i++) {
            for (int k = 0; k < 3; k++) { char p[1800]; snprintf(p, sizeof p, "%s/%s%s", dir, ents[i].stem, g_keep_ext[k]); remove(p); }
            total -= ents[i].bytes;
            fprintf(stderr, "[replaykeep] pruned %s (the kept flights are over %.0f MB)\n", ents[i].stem, budget / 1048576.0);
        }
    }
    return ok || ra;
}
int bob_replay_kept_room(char* dir, int dirlen, double* mb)
{
    char d[1600]; bob_player_kind_dir(2, d, sizeof d);
    if (dir && dirlen > 0) snprintf(dir, dirlen, "%s", d);
    static KeepEnt ents[4096]; double total = 0;
    int n = keep_list(d, ents, 4096, &total);
    if (mb) *mb = total / 1048576.0;
    return n;
}

}

// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include <cstdio>
#include <cstdlib>
#include <cstring>
#include <cctype>
#include <strings.h>

#ifndef BOB_SRC_DIR
#define BOB_SRC_DIR "."
#endif

#define MAX_SYMS   20000
#define MAX_RECTS   6144
#define SYM_LEN       48

enum { K_UNKNOWN = 0, K_RSTATIC, K_RCOMBO, K_RLISTBOX, K_RBUTTON, K_REDIT,
       K_RSPINBUT, K_RRADIO, K_REDTBT, K_RTABS };
static const char* kindName(int k) {
    switch (k) {
        case K_RSTATIC:  return "RStatic";
        case K_RCOMBO:   return "RCombo";
        case K_RLISTBOX: return "RListBox";
        case K_RBUTTON:  return "RButton";
        case K_REDIT:    return "REdit";
        case K_RSPINBUT: return "RSpinBut";
        case K_RRADIO:   return "RRadio";
        case K_REDTBT:   return "REdtBt";
        case K_RTABS:    return "RTabs";
        default:         return "UNKNOWN";
    }
}

struct Sym  { char name[SYM_LEN]; int id; };
struct CR   { int id, dlgId, x, y, w, h; unsigned char pe, kind; };

static Sym  g_syms[MAX_SYMS];   static int g_nsyms  = 0;
static CR   g_rects[MAX_RECTS]; static int g_nrects = 0;
static int  g_loaded = 0;
static int  g_pe     = 0;

static int symLookup(const char* name) {
    for (int i = 0; i < g_nsyms; i++) if (strcmp(g_syms[i].name, name) == 0) return g_syms[i].id;
    return -1;
}

static void parseResourceH(const char* path) {
    FILE* f = fopen(path, "r");
    if (!f) return;
    char line[1024];
    while (fgets(line, sizeof line, f)) {
        char sym[256]; long val;
        if (sscanf(line, " #define %255s %ld", sym, &val) == 2) {
            if (g_nsyms < MAX_SYMS && val >= 0) {
                strncpy(g_syms[g_nsyms].name, sym, SYM_LEN - 1);
                g_syms[g_nsyms].name[SYM_LEN - 1] = 0;
                g_syms[g_nsyms].id = (int)val;
                g_nsyms++;
            }
        }
    }
    fclose(f);
}

static int isBoundary(const char* p) {
    while (*p && isspace((unsigned char)*p)) p++;
    static const char* kw[] = {
        "CONTROL", "LTEXT", "RTEXT", "CTEXT", "EDITTEXT", "COMBOBOX", "LISTBOX",
        "GROUPBOX", "PUSHBUTTON", "DEFPUSHBUTTON", "CHECKBOX", "RADIOBUTTON",
        "ICON", "SCROLLBAR", "STATE3", "AUTOCHECKBOX", "AUTORADIOBUTTON",
        "BEGIN", "END", 0
    };
    for (int i = 0; kw[i]; i++) {
        size_t n = strlen(kw[i]);
        if (strncmp(p, kw[i], n) == 0 && (isspace((unsigned char)p[n]) || p[n] == 0)) return 1;
    }
    if (strstr(p, " DIALOG")) return 1;
    return 0;
}

static int g_curDlgId = -1;
struct DlgSz { int dlgId, w, h; };
static DlgSz g_dlgsz[128]; static int g_ndlgsz = 0;
static void storeDlgSize(int dlgId, int w, int h) {
    if (dlgId <= 0 || w <= 0 || h <= 0) return;
    for (int i = 0; i < g_ndlgsz; i++) if (g_dlgsz[i].dlgId == dlgId) { g_dlgsz[i].w = w; g_dlgsz[i].h = h; return; }
    if (g_ndlgsz < (int)(sizeof g_dlgsz / sizeof *g_dlgsz))
        { g_dlgsz[g_ndlgsz].dlgId = dlgId; g_dlgsz[g_ndlgsz].w = w; g_dlgsz[g_ndlgsz].h = h; g_ndlgsz++; }
}

static void parseControl(const char* s) {
    const char* q1 = strchr(s, '"');
    const char* q2 = q1 ? strchr(q1 + 1, '"') : 0;
    const char* c1 = q2 ? strchr(q2 + 1, ',') : 0;
    if (!c1) return;
    const char* a = c1 + 1; while (*a && isspace((unsigned char)*a)) a++;
    const char* b = strchr(a, ',');
    if (!b) return;
    char idsym[SYM_LEN]; int n = (int)(b - a); if (n >= SYM_LEN) n = SYM_LEN - 1;
    memcpy(idsym, a, n); idsym[n] = 0;
    while (n > 0 && isspace((unsigned char)idsym[n-1])) idsym[--n] = 0;

    int nums[8]; int nn = 0; int inq = 0;
    for (const char* k = s; *k; ) {
        if (*k == '"') { inq = !inq; k++; continue; }
        int prevId = (k > s) && (isalpha((unsigned char)k[-1]) || k[-1] == '_');
        if (!inq && !prevId && (isdigit((unsigned char)*k) || (*k == '-' && isdigit((unsigned char)k[1])))) {
            long v = strtol(k, NULL, 10);
            const char* e = k; if (*e == '-') e++;
            while (isdigit((unsigned char)*e)) e++;
            if (!(isalpha((unsigned char)*e) || *e == '_' || *e == 'x' || *e == 'X')) {
                if (nn < 8) nums[nn++] = (int)v;
                else { for (int j = 0; j < 7; j++) nums[j] = nums[j+1]; nums[7] = (int)v; }
            }
            k = e; continue;
        }
        k++;
    }
    int id = symLookup(idsym);
    if (id >= 0 && nn >= 4 && g_nrects < MAX_RECTS) {
        for (int i = 0; i < g_nrects; i++) if (g_rects[i].id == id && g_rects[i].dlgId == g_curDlgId) {
            if (g_rects[i].pe) return;
            g_rects[i].x = nums[nn-4]; g_rects[i].y = nums[nn-3];
            g_rects[i].w = nums[nn-2]; g_rects[i].h = nums[nn-1]; return;
        }
        g_rects[g_nrects].id = id; g_rects[g_nrects].dlgId = g_curDlgId;
        g_rects[g_nrects].x = nums[nn-4]; g_rects[g_nrects].y = nums[nn-3];
        g_rects[g_nrects].w = nums[nn-2]; g_rects[g_nrects].h = nums[nn-1];
        g_rects[g_nrects].pe = 0; g_rects[g_nrects].kind = K_UNKNOWN;
        g_nrects++;
    }
}

static void parseRc(const char* path) {
    FILE* f = fopen(path, "r");
    if (!f) return;
    char line[1024];
    char stmt[4096]; int slen = 0; int inControl = 0;
    while (fgets(line, sizeof line, f)) {
        if (isBoundary(line)) {
            if (inControl) { parseControl(stmt); }
            slen = 0; stmt[0] = 0;
            const char* p = line; while (*p && isspace((unsigned char)*p)) p++;
            const char* dp = strstr(p, " DIALOG");
            if (dp) { char dsym[SYM_LEN]; if (sscanf(p, " %47[A-Za-z0-9_]", dsym) == 1) g_curDlgId = symLookup(dsym);
                int dx, dy, dcx, dcy;
                const char* np = dp; while (*np && *np != '0' && !isdigit((unsigned char)*np)) np++;
                if (sscanf(np, "%d , %d , %d , %d", &dx, &dy, &dcx, &dcy) == 4)
                    storeDlgSize(g_curDlgId, dcx, dcy); }
            inControl = (strncmp(p, "CONTROL", 7) == 0 &&
                         (isspace((unsigned char)p[7]) || p[7] == 0));
        }
        if (inControl) {
            int n = (int)strlen(line);
            if (slen + n < (int)sizeof(stmt) - 1) { memcpy(stmt + slen, line, n); slen += n; stmt[slen] = 0; }
        }
    }
    if (inControl) parseControl(stmt);
    fclose(f);
}

#define MAX_CAPS 6144
struct Cap { int dlgId, ctrlId; unsigned char pe; char s[64]; char ids[40]; };
static Cap g_caps[MAX_CAPS]; static int g_ncaps = 0;
static int g_loadingPE = 0;

static void storeCaption(int dlgId, int ctrlId, const char* s, const char* idsName) {
    if (!s[0] && !idsName[0]) return;
    for (int j = 0; j < g_ncaps; j++) if (g_caps[j].dlgId == dlgId && g_caps[j].ctrlId == ctrlId) {
        if (g_caps[j].pe && !g_loadingPE) return;
        strncpy(g_caps[j].s, s, 63); g_caps[j].s[63] = 0;
        strncpy(g_caps[j].ids, idsName, 39); g_caps[j].ids[39] = 0; return; }
    if (g_ncaps >= MAX_CAPS) return;
    g_caps[g_ncaps].dlgId = dlgId; g_caps[g_ncaps].ctrlId = ctrlId;
    g_caps[g_ncaps].pe = (unsigned char)g_loadingPE;
    strncpy(g_caps[g_ncaps].s, s, 63); g_caps[g_ncaps].s[63] = 0;
    strncpy(g_caps[g_ncaps].ids, idsName, 39); g_caps[g_ncaps].ids[39] = 0;
    g_ncaps++;
}
static void extractCaption(const unsigned char* b, int n, int dlgId, int ctrlId) {
    char best[64]; best[0] = 0;
    char ids[40];  ids[0]  = 0;
    for (int i = 0; i < n; i++) {
        int len = b[i];
        if (len < 2 || len > 62 || i + 1 + len > n) continue;
        int ok = 1; for (int k = 0; k < len; k++) { unsigned char c = b[i+1+k]; if (c < 32 || c > 126) { ok = 0; break; } }
        if (!ok) continue;
        char t[64]; memcpy(t, b + i + 1, len); t[len] = 0;
        if (strncmp(t, "IDS_", 4) == 0 && len < 40) { strcpy(ids, t); continue; }
        if (strncmp(t, "ID", 2) == 0 || strncmp(t, "Copyright", 9) == 0) continue;
        strcpy(best, t);
    }
    if (best[0] || ids[0]) storeCaption(dlgId, ctrlId, best, ids);
}

struct Art { int dlgId, ctrlId; unsigned char pe; char s[48]; };
static Art g_arts[MAX_CAPS]; static int g_narts = 0;
static void storeArt(int dlgId, int ctrlId, const char* s) {
    for (int j = 0; j < g_narts; j++) if (g_arts[j].dlgId==dlgId && g_arts[j].ctrlId==ctrlId) {
        if (g_arts[j].pe && !g_loadingPE) return;
        strncpy(g_arts[j].s, s, 47); g_arts[j].s[47]=0; return; }
    if (g_narts >= MAX_CAPS) return;
    g_arts[g_narts].dlgId=dlgId; g_arts[g_narts].ctrlId=ctrlId;
    g_arts[g_narts].pe = (unsigned char)g_loadingPE;
    strncpy(g_arts[g_narts].s, s, 47); g_arts[g_narts].s[47]=0; g_narts++;
}
static void extractArtName(const unsigned char* b, int n, int dlgId, int ctrlId) {
    for (int i = 0; i < n; i++) {
        int len = b[i];
        if (len < 5 || len > 46 || i + 1 + len > n) continue;
        if (memcmp(b + i + 1, "FIL_", 4) != 0) continue;
        int ok = 1; for (int k = 0; k < len; k++) { unsigned char c = b[i+1+k]; if (c < 32 || c > 126) { ok = 0; break; } }
        if (!ok) continue;
        char t[48]; memcpy(t, b + i + 1, len); t[len] = 0;
        storeArt(dlgId, ctrlId, t); return;
    }
}
struct Props { int dlgId, ctrlId; unsigned char pe, hasRes, ncols; unsigned resnum; short colw[9]; int cola[9]; };
static Props g_props[MAX_CAPS]; static int g_nprops = 0;
static Props* propSlot(int dlgId, int ctrlId) {
    for (int j = 0; j < g_nprops; j++)
        if (g_props[j].dlgId == dlgId && g_props[j].ctrlId == ctrlId) {
            if (g_props[j].pe && !g_loadingPE) return NULL;
            return &g_props[j];
        }
    if (g_nprops >= MAX_CAPS) return NULL;
    Props* p = &g_props[g_nprops++];
    memset(p, 0, sizeof *p);
    p->dlgId = dlgId; p->ctrlId = ctrlId; p->pe = (unsigned char)g_loadingPE;
    return p;
}
#define BAG_ARENA (512*1024)
struct BagRef { int dlgId, ctrlId, off, len; unsigned char pe; };
static unsigned char g_bagArena[BAG_ARENA]; static int g_bagUsed = 0;
static BagRef g_bags[MAX_CAPS]; static int g_nbags = 0;

static void storeBag(int dlgId, int ctrlId, const unsigned char* b, int n) {
    if (n <= 0) return;
    for (int j = 0; j < g_nbags; j++) if (g_bags[j].dlgId == dlgId && g_bags[j].ctrlId == ctrlId) {
        if (g_bags[j].pe && !g_loadingPE) return;
        if (n <= g_bags[j].len) { memcpy(g_bagArena + g_bags[j].off, b, n); g_bags[j].len = n; return; }
        break;
    }
    if (g_nbags >= MAX_CAPS || g_bagUsed + n > BAG_ARENA) return;
    for (int j = 0; j < g_nbags; j++) if (g_bags[j].dlgId == dlgId && g_bags[j].ctrlId == ctrlId) {
        g_bags[j].off = g_bagUsed; g_bags[j].len = n; g_bags[j].pe = (unsigned char)g_loadingPE;
        memcpy(g_bagArena + g_bagUsed, b, n); g_bagUsed += n; return;
    }
    g_bags[g_nbags].dlgId = dlgId; g_bags[g_nbags].ctrlId = ctrlId;
    g_bags[g_nbags].off = g_bagUsed; g_bags[g_nbags].len = n;
    g_bags[g_nbags].pe = (unsigned char)g_loadingPE; g_nbags++;
    memcpy(g_bagArena + g_bagUsed, b, n); g_bagUsed += n;
}

static int bagKindOf(int dlgId, int ctrlId) {
    for (int i = 0; i < g_nrects; i++)
        if (g_rects[i].id == ctrlId && g_rects[i].dlgId == dlgId) return g_rects[i].kind;
    return K_UNKNOWN;
}

struct BagWalk { const unsigned char* b; int n, p, ok; };
static int bwNeed(BagWalk* w, int k) { if (!w->ok || w->p + k > w->n) { w->ok = 0; return 0; } return 1; }
static unsigned bwU32(BagWalk* w) {
    if (!bwNeed(w, 4)) return 0;
    unsigned v = (unsigned)w->b[w->p] | ((unsigned)w->b[w->p+1] << 8)
               | ((unsigned)w->b[w->p+2] << 16) | ((unsigned)w->b[w->p+3] << 24);
    w->p += 4; return v;
}
static unsigned bwU16(BagWalk* w) {
    if (!bwNeed(w, 2)) return 0;
    unsigned v = (unsigned)w->b[w->p] | ((unsigned)w->b[w->p+1] << 8);
    w->p += 2; return v;
}
static unsigned bwU8(BagWalk* w) { if (!bwNeed(w, 1)) return 0; return w->b[w->p++]; }
static int bwStr(BagWalk* w, char* out, int outsz) {
    unsigned n = bwU8(w);
    if (n == 0xFF) {
        n = bwU16(w);
        if (n == 0xFFFE) { w->ok = 0; return 0; }
        if (n == 0xFFFF) n = bwU32(w);
    }
    if (!bwNeed(w, (int)n)) return 0;
    if (out) {
        int c = (int)n < outsz - 1 ? (int)n : outsz - 1;
        if (c > 0) memcpy(out, w->b + w->p, c);
        if (outsz > 0) out[c < 0 ? 0 : c] = 0;
    }
    w->p += (int)n; return 1;
}
static unsigned bwHeader(BagWalk* w) {
    unsigned lic = bwU32(w);
    if (lic < 8 || lic > 128) { w->ok = 0; return 0; }
    if (!bwNeed(w, 2 * (int)lic)) return 0;
    w->p += 2 * (int)lic;
    unsigned ver = bwU32(w);
    bwU32(w); bwU32(w);
    unsigned mask = bwU32(w);
    if (mask & ~0x4Bu) { w->ok = 0; return 0; }
    if (mask & 0x02) bwStr(w, NULL, 0);
    if (mask & 0x08) bwU32(w);
    if (mask & 0x01) bwU32(w);
    if (mask & 0x40) bwU8(w);
    return w->ok ? ver : 0;
}
static int seqProps(const unsigned char* b, int n, int kind,
                    int* hasRes, unsigned* resnum, int* ncols, short colw[9], int cola[9]) {
    BagWalk w = { b, n, 0, 1 };
    unsigned ver = bwHeader(&w);
    if (!w.ok) return 0;
    switch (kind) {
    case K_RSTATIC:
        bwU32(&w);
        bwStr(&w, NULL, 0);
        *resnum = bwU32(&w); *hasRes = w.ok;
        return w.ok;
    case K_RBUTTON:
        bwU8(&w); bwU32(&w);
        bwU8(&w); bwU8(&w); bwU8(&w);
        bwU32(&w);
        bwStr(&w, NULL, 0);
        *resnum = bwU32(&w); *hasRes = w.ok;
        return w.ok;
    case K_RLISTBOX: {
        for (int i = 0; i < 6; i++) bwU8(&w);
        for (int i = 0; i < 7; i++) bwU32(&w);
        bwU32(&w); bwU32(&w);
        bwU8(&w); bwU8(&w);
        if (ver & 1) { bwU8(&w); bwU32(&w); bwU32(&w); bwU8(&w); }
        if (ver & 2) { bwU32(&w); bwU32(&w); }
        if (!(ver & 4) || !w.ok) return w.ok;
        short cw[9]; int ca[9]; int sane = 1;
        for (int c = 0; c < 9; c++) cw[c] = (short)bwU16(&w);
        for (int c = 0; c < 9; c++) ca[c] = (int)bwU32(&w);
        if (!w.ok) return 0;
        for (int c = 0; c < 9; c++)
            if (cw[c] < 0 || cw[c] > 2000 || ca[c] < 0 || ca[c] > 15) { sane = 0; break; }
        if (sane) {
            int nc = 0; for (int c = 0; c < 9 && cw[c]; c++) nc = c + 1;
            *ncols = nc; memcpy(colw, cw, sizeof cw); memcpy(cola, ca, sizeof ca);
        }
        return 1;
    }
    case K_RCOMBO: case K_REDIT:
    case K_REDTBT:
        return 1;
    }
    return 0;
}

static void extractProps(const unsigned char* b, int n, int dlgId, int ctrlId) {
    if (n < 12) return;
    storeBag(dlgId, ctrlId, b, n);
    {
        int kind = bagKindOf(dlgId, ctrlId);
        {
            const char* dd = getenv("BOB_DUMP_DLG");
            if (dd && (!strcasecmp(dd, "all") || atoi(dd) == dlgId)) {
                int hr = 0, nc = 0; unsigned rn = 0; short cw[9]; int ca[9];
                int covered = (kind != K_UNKNOWN) && seqProps(b, n, kind, &hr, &rn, &nc, cw, ca);
                fprintf(stderr, "[dlgdump] dlg=%d ctrl=%-6d kind=%-9s %-9s res=%s\n",
                        dlgId, ctrlId, kindName(kind),
                        covered ? "EXACT" : "heuristic",
                        hr ? "yes" : "NO");
            }
        }
        if (kind != K_UNKNOWN) {
            int hasRes = 0, ncols = 0; unsigned resnum = 0; short colw[9]; int cola[9];
            if (seqProps(b, n, kind, &hasRes, &resnum, &ncols, colw, cola)) {
                if (hasRes || ncols) {
                    Props* p = propSlot(dlgId, ctrlId);
                    if (p) {
                        p->hasRes = (unsigned char)hasRes; p->resnum = resnum;
                        p->ncols = (unsigned char)ncols;
                        if (ncols) { memcpy(p->colw, colw, sizeof p->colw); memcpy(p->cola, cola, sizeof p->cola); }
                    }
                }
                return;
            }
        }
    }
    unsigned nch = (unsigned)b[0] | ((unsigned)b[1] << 8) | ((unsigned)b[2] << 16) | ((unsigned)b[3] << 24);
    int verOff = 4 + 2 * (int)nch;
    if (nch < 8 || nch > 128 || verOff + 4 > n) return;
    int verMinor = b[verOff] | (b[verOff + 1] << 8);
    unsigned resnum = 0; int hasRes = 0;
    int bestEnd = -1;
    for (int i = 0; i < n; i++) {
        int len = b[i];
        if (len < 2 || len > 62 || i + 1 + len > n) continue;
        int ok = 1; for (int k = 0; k < len; k++) { unsigned char c = b[i+1+k]; if (c < 32 || c > 126) { ok = 0; break; } }
        if (!ok) continue;
        if (b[i+1] == 'I' && b[i+2] == 'D') continue;
        if (len >= 9 && memcmp(b + i + 1, "Copyright", 9) == 0) continue;
        if (len >= 4 && memcmp(b + i + 1, "FIL_", 4) == 0) continue;
        bestEnd = i + 1 + len;
    }
    if (bestEnd > 0 && bestEnd + 4 <= n) {
        resnum = (unsigned)b[bestEnd] | ((unsigned)b[bestEnd+1] << 8)
               | ((unsigned)b[bestEnd+2] << 16) | ((unsigned)b[bestEnd+3] << 24);
        hasRes = 1;
    }
    short colw[9]; int cola[9]; int ncols = 0;
    if ((verMinor & 0x4) && n >= verOff + 4 + 54) {
        const unsigned char* t = b + n - 54;
        int sane = 1;
        for (int c = 0; c < 9; c++) {
            colw[c] = (short)(t[2*c] | (t[2*c+1] << 8));
            const unsigned char* cc = t + 18 + 4*c;
            cola[c] = (int)(cc[0] | (cc[1] << 8) | (cc[2] << 16) | ((unsigned)cc[3] << 24));
            if (colw[c] < 0 || colw[c] > 2000 || cola[c] < 0 || cola[c] > 15) { sane = 0; break; }
        }
        if (sane) for (int c = 0; c < 9 && colw[c]; c++) ncols = c + 1;
    }
    if (!hasRes && !ncols) return;
    Props* p = propSlot(dlgId, ctrlId);
    if (!p) return;
    p->hasRes = (unsigned char)hasRes; p->resnum = resnum;
    p->ncols = (unsigned char)ncols;
    if (ncols) { memcpy(p->colw, colw, sizeof colw); memcpy(p->cola, cola, sizeof cola); }
}
static void load(void);
extern "C" int bob_dlg_resnum(int dlgId, int ctrlId, unsigned* rn) {
    load();
    if (getenv("BOB_NO_DLGINIT_PROPS")) return 0;
    for (int j = 0; j < g_nprops; j++)
        if (g_props[j].dlgId == dlgId && g_props[j].ctrlId == ctrlId && g_props[j].hasRes) {
            if (rn) *rn = g_props[j].resnum; return 1; }
    return 0;
}
extern "C" int bob_dlg_columns(int dlgId, int ctrlId, short w[9], int a[9]) {
    load();
    if (getenv("BOB_NO_DLGINIT_PROPS")) return 0;
    for (int j = 0; j < g_nprops; j++)
        if (g_props[j].dlgId == dlgId && g_props[j].ctrlId == ctrlId && g_props[j].ncols) {
            if (w) memcpy(w, g_props[j].colw, 9 * sizeof(short));
            if (a) memcpy(a, g_props[j].cola, 9 * sizeof(int));
            return g_props[j].ncols;
        }
    return 0;
}
extern "C" int bob_dlg_propbag(int dlgId, int ctrlId, const unsigned char** p, int* n) {
    load();
    if (getenv("BOB_NO_DLGINIT_PROPS") || getenv("BOB_NO_PROP_STREAM")) return 0;
    for (int j = 0; j < g_nbags; j++) if (g_bags[j].dlgId == dlgId && g_bags[j].ctrlId == ctrlId) {
        if (p) *p = g_bagArena + g_bags[j].off;
        if (n) *n = g_bags[j].len;
        return 1;
    }
    return 0;
}
extern "C" int bob_dlg_kind(int dlgId, int ctrlId) {
    load();
    return bagKindOf(dlgId, ctrlId);
}

extern "C" int bob_dlg_artname(int dlgId, int ctrlId, char* out, int outsz) {
    load();
    for (int j = 0; j < g_narts; j++) if (g_arts[j].dlgId==dlgId && g_arts[j].ctrlId==ctrlId) {
        strncpy(out, g_arts[j].s, outsz-1); out[outsz-1]=0; return 1; }
    return 0;
}

static void parseDlgInit(const char* path) {
    FILE* f = fopen(path, "r");
    if (!f) return;
    char line[1024];
    int curDlg = -1, curCtrl = -1;
    unsigned char buf[4096]; int blen = 0;
    while (fgets(line, sizeof line, f)) {
        char* dl = strstr(line, " DLGINIT");
        if (dl) {
            if (curCtrl >= 0) extractCaption(buf, blen, curDlg, curCtrl); extractArtName(buf, blen, curDlg, curCtrl); extractProps(buf, blen, curDlg, curCtrl);
            char sym[256]; curDlg = (sscanf(line, " %255[A-Za-z0-9_]", sym) == 1) ? symLookup(sym) : -1;
            curCtrl = -1; blen = 0;
            continue;
        }
        char cs[256];
        if (curDlg >= 0 && sscanf(line, " %255[A-Za-z0-9_] ,", cs) == 1 && strstr(line, "0x376")) {
            if (curCtrl >= 0) extractCaption(buf, blen, curDlg, curCtrl); extractArtName(buf, blen, curDlg, curCtrl); extractProps(buf, blen, curDlg, curCtrl);
            curCtrl = symLookup(cs); blen = 0;
            continue;
        }
        {
            const char* p = line; while (*p && isspace((unsigned char)*p)) p++;
            if (strncmp(p, "END", 3) == 0 && (p[3] == 0 || isspace((unsigned char)p[3]))) {
                if (curCtrl >= 0) extractCaption(buf, blen, curDlg, curCtrl); extractArtName(buf, blen, curDlg, curCtrl); extractProps(buf, blen, curDlg, curCtrl);
                curDlg = curCtrl = -1; blen = 0; continue;
            }
        }
        if (curCtrl >= 0) {
            const char* p = line;
            while ((p = strstr(p, "0x")) != NULL) {
                long w = strtol(p, NULL, 16);
                if (blen + 2 <= (int)sizeof(buf)) { buf[blen++] = (unsigned char)(w & 0xff); buf[blen++] = (unsigned char)((w >> 8) & 0xff); }
                p += 2;
            }
        }
    }
    if (curCtrl >= 0) extractCaption(buf, blen, curDlg, curCtrl); extractArtName(buf, blen, curDlg, curCtrl); extractProps(buf, blen, curDlg, curCtrl);
    fclose(f);
}

extern "C" int bob_res_enum_dialog_items(
        void (*itemcb)(void* ctx, int dlgId, int ctrlId, int x, int y, int w, int h, const char* cls),
        void* ctx);
extern "C" int bob_res_enum_dlginit(
        void (*initcb)(void* ctx, int dlgId, int ctrlId, const unsigned char* data, int len),
        void* ctx);

static int classifyClass(const char* cls) {
    if (!cls || cls[0] != '{') return K_UNKNOWN;
    if (!strncasecmp(cls+1, "C42BAC3D", 8)) return K_RSTATIC;
    if (!strncasecmp(cls+1, "737CB0C9", 8)) return K_RCOMBO;
    if (!strncasecmp(cls+1, "48814009", 8)) return K_RLISTBOX;
    if (!strncasecmp(cls+1, "78918646", 8)) return K_RBUTTON;
    if (!strncasecmp(cls+1, "499E2BE6", 8)) return K_REDIT;
    if (!strncasecmp(cls+1, "C3270E66", 8)) return K_RSPINBUT;
    if (!strncasecmp(cls+1, "5363BA22", 8)) return K_RRADIO;
    if (!strncasecmp(cls+1, "461A1FE3", 8)) return K_REDTBT;
    if (!strncasecmp(cls+1, "4A1E1986", 8)) return K_RTABS;
    return K_UNKNOWN;
}
static void peItemCb(void*, int dlgId, int ctrlId, int x, int y, int w, int h, const char* cls) {
    if (ctrlId <= 0) return;
    int kind = classifyClass(cls);
    for (int i = 0; i < g_nrects; i++) if (g_rects[i].id == ctrlId && g_rects[i].dlgId == dlgId) {
        g_rects[i].x = x; g_rects[i].y = y; g_rects[i].w = w; g_rects[i].h = h;
        g_rects[i].pe = 1; g_rects[i].kind = (unsigned char)kind; return;
    }
    if (g_nrects >= MAX_RECTS) return;
    g_rects[g_nrects].id = ctrlId; g_rects[g_nrects].dlgId = dlgId;
    g_rects[g_nrects].x = x; g_rects[g_nrects].y = y;
    g_rects[g_nrects].w = w; g_rects[g_nrects].h = h;
    g_rects[g_nrects].pe = 1; g_rects[g_nrects].kind = (unsigned char)kind;
    g_nrects++;
}
static void peInitCb(void*, int dlgId, int ctrlId, const unsigned char* data, int len) {
    extractCaption(data, len, dlgId, ctrlId);
    extractArtName(data, len, dlgId, ctrlId);
    extractProps(data, len, dlgId, ctrlId);
}
static int loadFromPE(void) {
    g_loadingPE = 1;
    int items = bob_res_enum_dialog_items(peItemCb, NULL);
    int inits = bob_res_enum_dlginit(peInitCb, NULL);
    g_loadingPE = 0;
    if (getenv("BOB_TRACE_OLE"))
        fprintf(stderr, "[ole] PE resources (BDG oracle): %d dialog items, %d DLGINIT records\n",
                items, inits);
    return items > 0;
}

static int findRect(int dlgId, int id) {
    for (int i = 0; i < g_nrects; i++) if (g_rects[i].dlgId == dlgId && g_rects[i].id == id) return i;
    return -1;
}
static void injectPortControls(void) {
    const int dlg = 274, lbl = 0xEF16, cbo = 0xEF17;
    int srcLbl = symLookup("IDC_RSTATICCTRL14"), srcCbo = symLookup("IDC_CBO_TEXTINFO");
    if (srcLbl <= 0 || srcCbo <= 0 || g_nrects + 2 > MAX_RECTS || findRect(dlg, lbl) >= 0) return;
    int a = findRect(dlg, srcLbl), b = findRect(dlg, srcCbo);
    if (a < 0 || b < 0) return;
    const int pitch = 31;
    CR rl = g_rects[a]; rl.id = lbl; rl.y += pitch; rl.pe = 1;
    CR rc = g_rects[b]; rc.id = cbo; rc.y += pitch; rc.pe = 1;
    g_rects[g_nrects++] = rl; g_rects[g_nrects++] = rc;
    int saved = g_loadingPE; g_loadingPE = 1;
    storeCaption(dlg, lbl, "Live Replay Lab window", "");
    const unsigned char* p; int n;
    if (bob_dlg_propbag(dlg, srcCbo, &p, &n)) storeBag(dlg, cbo, p, n);
    if (!getenv("BOB_LIVERL_NOLABELBAG") && bob_dlg_propbag(dlg, srcLbl, &p, &n)) storeBag(dlg, lbl, p, n);
    g_loadingPE = saved;
    for (int i = 0; i < g_ndlgsz; i++) if (g_dlgsz[i].dlgId == dlg && g_dlgsz[i].h < rl.y + rl.h + 4) g_dlgsz[i].h = rl.y + rl.h + 4;
}

static void injectViewsRow(void) {
    const int dlg = 273, lbl = 0xEF18, cbo = 0xEF19;
    int srcCbo = symLookup("IDC_CBO_HEADSUPDISPLAY");
    if (srcCbo <= 0 || g_nrects + 2 > MAX_RECTS || findRect(dlg, lbl) >= 0) return;
    int b = findRect(dlg, srcCbo); if (b < 0) return;
    int a = -1;
    for (int i = 0; i < g_nrects; i++)
        if (g_rects[i].dlgId == dlg && g_rects[i].id != srcCbo && g_rects[i].x < g_rects[b].x && abs(g_rects[i].y - g_rects[b].y) <= 8
            && g_rects[i].kind != g_rects[b].kind) { a = i; break; }
    if (a < 0) return;
    const int pitch = 30;
    CR rl = g_rects[a]; rl.id = lbl; rl.y += pitch; rl.pe = 1;
    CR rc = g_rects[b]; rc.id = cbo; rc.y += pitch; rc.pe = 1;
    const int srcLbl = g_rects[a].id;
    g_rects[g_nrects++] = rl; g_rects[g_nrects++] = rc;
    int saved = g_loadingPE; g_loadingPE = 1;
    storeCaption(dlg, lbl, "Padlock lost in cloud", "");
    const unsigned char* p; int n;
    if (bob_dlg_propbag(dlg, srcCbo, &p, &n)) storeBag(dlg, cbo, p, n);
    if (bob_dlg_propbag(dlg, srcLbl, &p, &n)) storeBag(dlg, lbl, p, n);
    g_loadingPE = saved;
    for (int i = 0; i < g_ndlgsz; i++) if (g_dlgsz[i].dlgId == dlg && g_dlgsz[i].h < rl.y + rl.h + 4) g_dlgsz[i].h = rl.y + rl.h + 4;
}

static void load(void) {
    if (g_loaded) return;
    g_loaded = 1;
    const char* base = getenv("BOB_RC_DIR"); if (!base) base = BOB_SRC_DIR;
    char path[1024];
    snprintf(path, sizeof path, "%s/MFC/RESOURCE.H", base); parseResourceH(path);
    if (!getenv("BOB_NO_PE_RSRC")) g_pe = loadFromPE();
    snprintf(path, sizeof path, "%s/ENGLISH/MIG.RC", base); parseRc(path);
    snprintf(path, sizeof path, "%s/ENGLISH/BOB.RC", base); parseRc(path);
    snprintf(path, sizeof path, "%s/ENGLISH/BOB.RC", base); parseDlgInit(path);
    snprintf(path, sizeof path, "%s/ENGLISH/MIG.RC", base); parseDlgInit(path);
    injectPortControls();
    injectViewsRow();
    if (getenv("BOB_TRACE_OLE"))
        fprintf(stderr, "[ole] dialog templates: %d symbols, %d rects, %d captions, %d arts from %s%s\n",
                g_nsyms, g_nrects, g_ncaps, g_narts, base, g_pe ? " (+PE oracle)" : "");
}

extern "C" void bob_dump_template(int dlgId) {
    load();
    if (!g_pe) { fprintf(stderr, "[tmpl] no PE resources loaded -- nothing to compare against\n"); return; }
    int n = 0;
    for (int i = 0; i < g_nrects; i++)
        if (g_rects[i].dlgId == dlgId && g_rects[i].pe) {
            fprintf(stderr, "[tmpl] dlg=%d ctrl=%-6d x=%-5d y=%-5d w=%-5d h=%d\n",
                    dlgId, g_rects[i].id, g_rects[i].x, g_rects[i].y, g_rects[i].w, g_rects[i].h);
            n++;
        }
    fprintf(stderr, "[tmpl] dlg=%d: %d control(s) in the PE template\n", dlgId, n);
    fflush(stderr);
}

extern "C" int bob_dlg_in_template(int dlgId, int ctrlId) {
    load();
    { static int done = 0; const char* dt = getenv("BOB_DUMP_TMPL");
      if (dt && !done) { done = 1;
          if (!strcasecmp(dt, "all")) { for (int i = 0; i < g_nrects; i++) if (g_rects[i].pe) bob_dump_template(g_rects[i].dlgId); }
          else bob_dump_template(atoi(dt)); } }
    if (!g_pe || dlgId <= 0) return -1;
    int seen = 0;
    for (int i = 0; i < g_nrects; i++) if (g_rects[i].dlgId == dlgId && g_rects[i].pe) {
        if (g_rects[i].id == ctrlId) return 1;
        seen = 1;
    }
    return seen ? 0 : -1;
}

extern "C" int bob_dlg_enum_statics(int dlgId, int* ids, int maxn) {
    load();
    int n = 0;
    for (int i = 0; i < g_nrects && n < maxn; i++)
        if (g_rects[i].dlgId == dlgId && g_rects[i].pe && g_rects[i].kind == K_RSTATIC)
            ids[n++] = g_rects[i].id;
    return n;
}

extern "C" int bob_dlg_enum_buttons(int dlgId, int* ids, int maxn) {
    load();
    int n = 0;
    for (int i = 0; i < g_nrects && n < maxn; i++)
        if (g_rects[i].dlgId == dlgId && g_rects[i].pe && g_rects[i].kind == K_RBUTTON)
            ids[n++] = g_rects[i].id;
    return n;
}

extern "C" int bob_dlg_enum_combos(int dlgId, int* ids, int maxn) {
    load();
    int n = 0;
    for (int i = 0; i < g_nrects && n < maxn; i++)
        if (g_rects[i].dlgId == dlgId && g_rects[i].pe && g_rects[i].kind == K_RCOMBO)
            ids[n++] = g_rects[i].id;
    return n;
}

extern "C" int bob_dlg_enum_tabs(int dlgId, int* ids, int maxn) {
    load();
    int n = 0;
    for (int i = 0; i < g_nrects && n < maxn; i++)
        if (g_rects[i].dlgId == dlgId && g_rects[i].pe && g_rects[i].kind == K_RTABS)
            ids[n++] = g_rects[i].id;
    return n;
}

extern "C" int bob_load_string(void* h, unsigned id, char* buf, int maxlen);

extern "C" int bob_dlg_caption(int dlgId, int ctrlId, char* out, int outsz) {
    load();
    for (int i = 0; i < g_ncaps; i++) if (g_caps[i].dlgId == dlgId && g_caps[i].ctrlId == ctrlId) {
        if (out && outsz > 0) {
            out[0] = 0;
            if (g_caps[i].ids[0]) {
                int sid = symLookup(g_caps[i].ids);
                if (sid > 0) bob_load_string(NULL, (unsigned)sid, out, outsz);
            }
            if (!out[0]) { strncpy(out, g_caps[i].s, outsz - 1); out[outsz - 1] = 0; }
        }
        return 1;
    }
    return 0;
}

extern "C" int bob_dlg_dialog_size(int dlgId, int* w, int* h) {
    load();
    for (int i = 0; i < g_ndlgsz; i++) if (g_dlgsz[i].dlgId == dlgId) {
        if (w) *w = g_dlgsz[i].w; if (h) *h = g_dlgsz[i].h;
        return 1;
    }
    return 0;
}
extern "C" int bob_dlg_enum_all(int dlgId, int* ids, int* kinds, int maxn) {
    load();
    int n = 0;
    for (int i = 0; i < g_nrects && n < maxn; i++) {
        if (g_rects[i].dlgId != dlgId) continue;
        if (g_pe && !g_rects[i].pe) continue;
        ids[n] = g_rects[i].id;
        kinds[n] = g_rects[i].kind;
        n++;
    }
    return n;
}
extern "C" const char* bob_dlg_kind_name(int k) { return kindName(k); }
extern "C" int bob_dlg_lookup(int ctrlId, int* x, int* y, int* w, int* h) {
    load();
    for (int i = 0; i < g_nrects; i++) if (g_rects[i].id == ctrlId) {
        if (x) *x = g_rects[i].x; if (y) *y = g_rects[i].y;
        if (w) *w = g_rects[i].w; if (h) *h = g_rects[i].h;
        return 1;
    }
    return 0;
}
extern "C" int bob_dlg_lookup_in(int dlgId, int ctrlId, int* x, int* y, int* w, int* h) {
    load();
    for (int i = 0; i < g_nrects; i++) if (g_rects[i].id == ctrlId && g_rects[i].dlgId == dlgId) {
        if (x) *x = g_rects[i].x; if (y) *y = g_rects[i].y;
        if (w) *w = g_rects[i].w; if (h) *h = g_rects[i].h;
        return 1;
    }
    return bob_dlg_lookup(ctrlId, x, y, w, h);
}

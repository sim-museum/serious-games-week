// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "STDAFX.H"
#include "bob_ole_host.h"
#include <unordered_map>
#include <algorithm>
#include <vector>
#include <set>
#include <cstdarg>
#include <cstdlib>
#include <cstdio>

int g_bobListFontH = 18;
int g_bobDlgIDD = 0;

static int g_traceOle = -1;
bool bob_ole_trace() { if (g_traceOle < 0) g_traceOle = getenv("BOB_TRACE_OLE") ? 1 : 0; return g_traceOle; }

static const CLSID CLSID_RListBox = { 0x48814009, 0x65ae, 0x11d6, { 0xa1,0xf0,0x44,0x45,0x53,0x54,0,0 } };
static const CLSID CLSID_RCombo   = { 0x737cb0c9, 0xb42b, 0x11d6, { 0xa1,0xf0,0x44,0x45,0x53,0x54,0,0 } };
static const CLSID CLSID_RStatic  = { 0xc42bac3d, 0xca3c, 0x11d6, { 0xa1,0xf0,0x44,0x45,0x53,0x54,0,0 } };
static const CLSID CLSID_RButton  = { 0x78918646, 0xa917, 0x11d6, { 0xa1,0xf0,0x44,0x45,0x53,0x54,0,0 } };
static const CLSID CLSID_REdit    = { 0x499e2be6, 0xac32, 0x11d6, { 0xa1,0xf0,0x44,0x45,0x53,0x54,0,0 } };
static const CLSID CLSID_RRadio   = { 0x5363ba22, 0xd90a, 0x11d6, { 0xa1,0xf0,0x00,0x80,0xc8,0x58,0x2d,0xe4 } };
static const CLSID CLSID_REdtBt   = { 0x461a1fe3, 0xb81b, 0x11d6, { 0xa1,0xf0,0x44,0x45,0x53,0x54,0,0 } };
static const CLSID CLSID_RSpinBut = { 0xc3270e66, 0x6d6b, 0x11d6, { 0xa1,0xf0,0x44,0x45,0x53,0x54,0,0 } };

static const CLSID CLSID_RScrlBar = { 0x505aee46, 0x6a66, 0x11d6, { 0xa1,0xf0,0x44,0x45,0x53,0x54,0,0 } };
static const CLSID CLSID_RTabs    = { 0x4a1e1986, 0x8b31, 0x11d6, { 0xa1,0xf0,0x44,0x45,0x53,0x54,0,0 } };

static std::unordered_map<CWnd*, OleHost*>& hosts() {
    static std::unordered_map<CWnd*, OleHost*> m; return m;
}
static OleHost* findHost(CWnd* w) { auto& m = hosts(); auto it = m.find(w); return it == m.end() ? NULL : it->second; }
extern "C" OleHost* bob_ole_host_of(CWnd* wrapper) { return wrapper ? findHost(wrapper) : NULL; }
extern "C" int bob_ole_ctrlid(void* wrapper) {
    OleHost* h = findHost((CWnd*)wrapper);
    return h ? h->ctrlId : -1;
}

extern "C" CWnd* bob_ole_find_wrapper(CWnd* dlg, int id) {
    CWnd* found = NULL;
    int n = 0;
    for (auto& kv : hosts())
        if (kv.second->parentDlg == dlg && kv.second->ctrlId == id) { if (!n) found = kv.first; n++; }
    if (n > 1) {
        static int warned = 0;
        if (warned < 20) {
            warned++;
            fprintf(stderr, "[ole] WARNING dlg=%p id=%d matches %d hosts -- a reopened dialog "
                            "reused a dead one's address; the wrapper returned is hash-order "
                            "luck (see MA117)\n", (void*)dlg, id, n);
        }
    }
    return found;
}

extern "C" BOOL bob_ole_create_control(CWnd* self, const GUID* clsid, CWnd* parent, UINT id) {
    if (!self || !clsid) return FALSE;
    if (findHost(self)) return TRUE;
    OleHost* h = NULL;
    const char* what = NULL;
    if      (memcmp(clsid, &CLSID_RListBox, sizeof(CLSID)) == 0) { h = bob_make_rlistbox(parent); what = "CRListBoxCtrl"; }
    else if (memcmp(clsid, &CLSID_RCombo,   sizeof(CLSID)) == 0) { h = bob_make_rcombo(parent);   what = "CRComboCtrl"; }
    else if (memcmp(clsid, &CLSID_RStatic,  sizeof(CLSID)) == 0) { h = bob_make_rstatic(parent);  what = "CRStaticCtrl"; }
    else if (memcmp(clsid, &CLSID_RButton,  sizeof(CLSID)) == 0) { h = bob_make_rbutton(parent);  what = "CRButtonCtrl"; }
    else if (memcmp(clsid, &CLSID_REdit,    sizeof(CLSID)) == 0) { h = bob_make_redit(parent);    what = "CREditCtrl"; }
    else if (memcmp(clsid, &CLSID_RRadio,   sizeof(CLSID)) == 0) { h = bob_make_rradio(parent);   what = "CRRadioCtrl"; }
    else if (memcmp(clsid, &CLSID_REdtBt,   sizeof(CLSID)) == 0) { h = bob_make_redtbt(parent);   what = "CREdtBtCtrl"; }
    else if (memcmp(clsid, &CLSID_RSpinBut, sizeof(CLSID)) == 0) { h = bob_make_rspinbut(parent); what = "CRSpinButCtrl"; }
    else if (clsid->Data1 == CLSID_RScrlBar.Data1 && !getenv("BOB_NO_LBSCROLL")) { h = bob_make_rscrlbar(parent); what = "CRScrlBarCtrl"; }
    else if (memcmp(clsid, &CLSID_RTabs,    sizeof(CLSID)) == 0 && !getenv("BOB_NO_RTABS")) { h = bob_make_rtabs(parent); what = "CRTabsCtrl"; }
    if (!h) {
        static std::set<unsigned long> seen;
        unsigned long d1 = clsid ? (unsigned long)clsid->Data1 : 0;
        if (seen.insert(d1).second)
            fprintf(stderr, "[ole] UNHOSTED control clsid.Data1=%08lx (id=%u, parent=%p) -- wrapper is a no-op\n",
                    d1, id, (void*)parent);
        return FALSE;
    }
    h->ctrlId = (int)id; h->parentDlg = parent; h->dlgId = g_bobDlgIDD;
    h->hostKind = what;
    h->applyDesignProps();
    hosts()[self] = h;
    if (bob_ole_trace()) fprintf(stderr, "[ole] created %s for wrapper %p id=%u (parent %p)\n", what, (void*)self, id, (void*)parent);
    return TRUE;
}

extern "C" int bob_dlg_enum_statics(int dlgId, int* ids, int maxn);
extern "C" int bob_dlg_enum_buttons(int dlgId, int* ids, int maxn);
extern "C" int bob_dlg_enum_combos(int dlgId, int* ids, int maxn);
extern "C" int bob_dlg_enum_tabs(int dlgId, int* ids, int maxn);
void bob_ole_host_template_statics(CWnd* dlg, int dlgId) {
    if (!dlg || dlgId <= 0) return;
    int ids[96];
    int n = bob_dlg_enum_statics(dlgId, ids, 96);
    for (int i = 0; i < n; i++) {
        if (bob_ole_find_wrapper(dlg, ids[i])) continue;
        CWnd* w = new CWnd;
        if (!bob_ole_create_control(w, (const GUID*)&CLSID_RStatic, dlg, (UINT)ids[i])) { delete w; continue; }
        if (bob_ole_trace()) fprintf(stderr, "[ole] template static id=%d hosted for dlg IDD=%d\n", ids[i], dlgId);
    }
    static int noBtn = -1; if (noBtn < 0) noBtn = getenv("BOB_NO_TEMPLATE_BUTTONS") ? 1 : 0;
    if (noBtn) return;
    n = bob_dlg_enum_buttons(dlgId, ids, 96);
    for (int i = 0; i < n; i++) {
        if (bob_ole_find_wrapper(dlg, ids[i])) continue;
        CWnd* w = new CWnd;
        if (!bob_ole_create_control(w, (const GUID*)&CLSID_RButton, dlg, (UINT)ids[i])) { delete w; continue; }
        if (bob_ole_trace()) fprintf(stderr, "[ole] template button id=%d hosted for dlg IDD=%d\n", ids[i], dlgId);
    }
    static int noCbo = -1; if (noCbo < 0) noCbo = getenv("BOB_NO_TEMPLATE_COMBOS") ? 1 : 0;
    if (!noCbo) {
        n = bob_dlg_enum_combos(dlgId, ids, 96);
        for (int i = 0; i < n; i++) {
            if (bob_ole_find_wrapper(dlg, ids[i])) continue;
            CWnd* w = new CWnd;
            if (!bob_ole_create_control(w, (const GUID*)&CLSID_RCombo, dlg, (UINT)ids[i])) { delete w; continue; }
            if (bob_ole_trace()) fprintf(stderr, "[ole] template combo id=%d hosted for dlg IDD=%d\n", ids[i], dlgId);
        }
    }
    n = bob_dlg_enum_tabs(dlgId, ids, 96);
    for (int i = 0; i < n; i++) {
        if (bob_ole_find_wrapper(dlg, ids[i])) continue;
        CWnd* w = new CWnd;
        if (!bob_ole_create_control(w, (const GUID*)&CLSID_RTabs, dlg, (UINT)ids[i])) { delete w; continue; }
        if (getenv("BOB_TRACE_TABS")) fprintf(stderr, "[rtabs] template tab strip id=%d hosted for dlg IDD=%d (%p)\n", ids[i], dlgId, (void*)dlg);
    }

}

struct DluRect { int id, x, y, w, h; };
static const DluRect SDETAIL_LAYOUT[] = {
    { 1066,   1, 28, 253, 16 },
    { 1069, 164, 56,  90, 16 },
    { 1070, 164, 88,  90, 16 },
    { 1072, 164,184,  90, 16 },
    { 1073, 164,216,  90, 16 },
    { 1975, 164,152,  90, 16 },
    { 1979, 164,120,  90, 16 },
    { 1999, 164,248,  90, 16 },
    { 2002, 164,279,  90, 16 },
};
extern "C" int bob_dlg_lookup(int ctrlId, int* x, int* y, int* w, int* h);
extern "C" int bob_dlg_lookup_in(int dlgId, int ctrlId, int* x, int* y, int* w, int* h);
extern "C" int bob_dlg_in_template(int dlgId, int ctrlId);
static bool lookupDlu(int id, DluRect& out) {
    if (bob_dlg_lookup(id, &out.x, &out.y, &out.w, &out.h)) { out.id = id; return true; }
    for (const DluRect& r : SDETAIL_LAYOUT) if (r.id == id) { out = r; return true; }
    return false;
}
static bool lookupDluIn(int dlgId, int id, DluRect& out) {
    if (dlgId > 0 && bob_dlg_lookup_in(dlgId, id, &out.x, &out.y, &out.w, &out.h)) { out.id = id; return true; }
    return lookupDlu(id, out);
}
static int dluX(int d) { return d * 6 / 4; }
static void bob_skip_name(int dlgId, int ctrlId, const char* why)
{
    if (!getenv("BOB_TRACE_SKIP")) return;
    struct Seen { int d, c; const char* w; };
    static Seen seen[512]; static int nSeen = 0;
    for (int i = 0; i < nSeen; i++)
        if (seen[i].d == dlgId && seen[i].c == ctrlId && seen[i].w == why) return;
    if (nSeen < 512) { seen[nSeen].d = dlgId; seen[nSeen].c = ctrlId; seen[nSeen].w = why; nSeen++; }
    fprintf(stderr, "[skipid] dlgId=%d ctrl=%d %s\n", dlgId, ctrlId, why);
    fflush(stderr);
}
static int dluY(int d) { return d * 13 / 8; }

extern "C" void bob_gdi_setdibits_clip(int, int, int, int);
extern "C" void bob_gdi_get_setdibits_clip(int*, int*, int*, int*);
extern "C" void bob_gdi_text_clip(int, int, int, int);
extern "C" void bob_gdi_get_text_clip(int*, int*, int*, int*);
int g_bobFontHCtrl = 0, g_bobFontHDlg = 0;
extern "C" int bob_dlg_enum_all(int dlgId, int* ids, int* kinds, int maxn);
extern "C" const char* bob_dlg_kind_name(int k);
extern "C" void bob_ole_census(int dlgId)
{
    if (!getenv("BOB_TRACE_CENSUS")) return;
    static int seen[256]; static int nseen = 0;
    for (int i = 0; i < nseen; i++) if (seen[i] == dlgId) return;
    if (nseen < 256) seen[nseen++] = dlgId;

    int ids[256], kinds[256];
    int n = bob_dlg_enum_all(dlgId, ids, kinds, 256);
    if (n <= 0) return;
    int missByKind[16]; for (int k = 0; k < 16; k++) missByKind[k] = 0;
    int hosted = 0, missing = 0;
    for (int i = 0; i < n; i++) {
        bool have = false;
        for (auto& kv : hosts())
            if (kv.second->ctrlId == ids[i] && kv.second->dlgId == dlgId) { have = true; break; }
        if (have) hosted++;
        else { missing++; int k = kinds[i]; if (k < 0 || k > 15) k = 0; missByKind[k]++; }
    }
    fprintf(stderr, "[census] dlg IDD=%d: %d template controls, %d hosted, %d MISSING",
            dlgId, n, hosted, missing);
    if (missing) {
        fprintf(stderr, " {");
        for (int k = 0; k < 16; k++) if (missByKind[k])
            fprintf(stderr, " %s=%d", bob_dlg_kind_name(k), missByKind[k]);
        fprintf(stderr, " }");
    }
    fprintf(stderr, "\n");
}

extern "C" int bob_gdi_rect_content(int,int,int,int);

struct PanelOrigin { CWnd* dlg; int ox, oy; };
static std::vector<PanelOrigin>& panelOrigins() { static std::vector<PanelOrigin> v; return v; }
static void bob_ole_note_origin(CWnd* dialog, int ox, int oy) {
    for (auto& po : panelOrigins()) if (po.dlg == dialog) { po.ox = ox; po.oy = oy; return; }
    if (panelOrigins().size() < 64) panelOrigins().push_back(PanelOrigin{dialog, ox, oy});
}
int g_bob_dump_dlg_armed = -1;
extern "C" { int g_bob_dial_idx = -1; long g_bob_dial_art = -1; }
extern "C" int bob_ole_draw_panel(CWnd* dialog, int ox, int oy) {
    int n = 0;
    bob_ole_note_origin(dialog, ox, oy);
    int skipVis = 0, skipDead = 0, skipTmpl = 0, skipDlu = 0, drawn = 0;
    if (getenv("BOB_TRACE_SYSBOX")) {
        static const void* seenDlg[64]; static int nSeen = 0; int already = 0;
        for (int k = 0; k < nSeen; k++) if (seenDlg[k] == (void*)dialog) { already = 1; break; }
        if (!already && nSeen < 64) {
            seenDlg[nSeen++] = (void*)dialog;
            int match = 0, firstDlgId = -1;
            for (auto& kv : hosts()) if (kv.second->parentDlg == dialog) {
                match++; if (firstDlgId < 0) firstDlgId = kv.second->dlgId; }
            fprintf(stderr, "[panel] dialog=%p dlgId=%d registry=%zu matched=%d\n",
                    (void*)dialog, firstDlgId, hosts().size(), match);
        }
    }
    if (bob_ole_trace()) {
        fprintf(stderr, "[ole] draw_panel dialog=%p off=(%d,%d) hosts=%zu\n", (void*)dialog, ox, oy, hosts().size());
        for (auto& kv : hosts()) fprintf(stderr, "[ole]     host id=%d parentDlg=%p%s\n",
            kv.second->ctrlId, (void*)kv.second->parentDlg, kv.second->parentDlg==dialog?" <==MATCH":"");
    }
    std::vector<OleHost*> drawlist;
    drawlist.reserve(hosts().size());
    for (auto& kv : hosts()) if (kv.second && kv.second->parentDlg == dialog) drawlist.push_back(kv.second);
    if (!getenv("BOB_NO_DRAWORDER"))
        std::sort(drawlist.begin(), drawlist.end(), [](OleHost* a, OleHost* b) {
            if (a->dlgId != b->dlgId) return a->dlgId < b->dlgId;
            return a->ctrlId < b->ctrlId;
        });
    if (const char* da = getenv("BOB_DUMP_AFTER_DLG")) {
        int wantDlg = atoi(da); const char* c = strchr(da, ':');
        int wantN = c ? atoi(c + 1) : 1;
        if (g_bob_dump_dlg_armed < 0)
            for (OleHost* h2 : drawlist)
                if (h2->dlgId == wantDlg) { g_bob_dump_dlg_armed = wantN;
                    fprintf(stderr, "[dumpdlg] armed on dlgId=%d, %d present(s) to go\n", wantDlg, wantN);
                    fflush(stderr); break; }
    }
    for (OleHost* host : drawlist) {
        if (host->parentDlg != dialog) continue;
        if (!host->visible) { host->sw = host->sh = 0; skipVis++; bob_skip_name(host->dlgId, host->ctrlId, "not-visible"); continue; }
        static int noSweepSkip = -1;
        if (noSweepSkip < 0) noSweepSkip = getenv("BOB_NO_SWEEPROW_SKIP") ? 1 : 0;
        if (!noSweepSkip && host->dlgId == 1032) {
            static const int deadSweepRow[] = { 1468, 2227, 2247, 2267, 2277, 2287,
                                                2297, 2307, 2327, 2337, 2377 };
            bool dead = false;
            for (unsigned k = 0; k < sizeof(deadSweepRow)/sizeof(deadSweepRow[0]); k++)
                if (host->ctrlId == deadSweepRow[k]) { dead = true; break; }
            if (dead) { host->sw = host->sh = 0; skipDead++; bob_skip_name(host->dlgId, host->ctrlId, "dead-sweep-row"); continue; }
        }
        if (bob_dlg_in_template(host->dlgId, host->ctrlId) == 0) { host->sw = host->sh = 0; skipTmpl++; bob_skip_name(host->dlgId, host->ctrlId, "not-in-template"); continue; }
        if (getenv("BOB_TRACE_SYSBOX")) {
            static long seen[1024]; static int nseen = 0; static int warned = 0;
            long key = (long)host->dlgId * 100000L + host->ctrlId;
            int already = 0;
            for (int k = 0; k < nseen; k++) if (seen[k] == key) { already = 1; break; }
            if (!already && nseen >= 1024 && !warned) {
                warned = 1; fprintf(stderr, "[sysbox-ctl] TABLE FULL -- further controls NOT listed\n"); }
            if (!already && nseen < 1024) { seen[nseen++] = key;
                DluRect rr;
                int haveR = lookupDluIn(host->dlgId, host->ctrlId, rr);
                fprintf(stderr, "[sysbox-ctl] dlgId=%d ctrlId=%d visible=%d dlu=(%d,%d,%d,%d)%s\n",
                        host->dlgId, host->ctrlId, host->visible ? 1 : 0,
                        haveR ? rr.x : -1, haveR ? rr.y : -1, haveR ? rr.w : -1, haveR ? rr.h : -1,
                        haveR ? "" : " NO-RECT"); }
        }
        DluRect r;
        if (host->mvSet) {
            r.id = host->ctrlId; r.x = host->mvX * 4 / 6; r.y = host->mvY * 8 / 13;
            r.w = host->mvW * 4 / 6; r.h = host->mvH * 8 / 13;
        } else
        if (!lookupDluIn(host->dlgId, host->ctrlId, r)) { skipDlu++; bob_skip_name(host->dlgId, host->ctrlId, "no-DLU-rect"); continue; }
        static int noCover = -1;
        if (noCover < 0) noCover = getenv("BOB_NO_COVER_ERASE") ? 1 : 0;
        if (!noCover && bob_dlg_kind(host->dlgId, host->ctrlId) == 1 ) {
            int covered = 0;
            for (auto& kv2 : hosts()) {
                OleHost* lb = kv2.second;
                if (lb == host || lb->parentDlg != dialog || !lb->visible) continue;
                if (bob_dlg_kind(lb->dlgId, lb->ctrlId) != 3 ) continue;
                DluRect lr;
                if (!lookupDluIn(lb->dlgId, lb->ctrlId, lr)) continue;
                int ix = r.x > lr.x ? r.x : lr.x;
                int iy = r.y > lr.y ? r.y : lr.y;
                int ix2 = (r.x + r.w) < (lr.x + lr.w) ? (r.x + r.w) : (lr.x + lr.w);
                int iy2 = (r.y + r.h) < (lr.y + lr.h) ? (r.y + r.h) : (lr.y + lr.h);
                if (ix2 <= ix || iy2 <= iy) continue;
                long inter = (long)(ix2 - ix) * (iy2 - iy), area = (long)r.w * r.h;
                if (area > 0 && inter * 10 >= area * 9) { covered = 1; break; }
            }
            if (covered) {
                host->sw = host->sh = 0;
                if (bob_ole_trace()) fprintf(stderr,
                    "[ole] static id=%d covered by listbox re-blit -> erased (settled state)\n",
                    host->ctrlId);
                continue;
            }
        }
        int sx = ox + dluX(r.x), sy = oy + dluY(r.y);
        int hpx = dluY(r.h);
        CDC dc; dc.m_hDC = (HDC)1; dc.m_bobScreen = true;
        dc.m_bobVpX = sx; dc.m_bobVpY = sy;
        int oneLineBox = dluY(16);
        int textH = hpx > 4 ? hpx - 4 : hpx;
        if (hpx > oneLineBox * 9 / 5) textH = oneLineBox - 4;
        dc.m_bobTextH = textH;
        g_bobFontHCtrl = host->ctrlId; g_bobFontHDlg = host->dlgId;
        int clipSave[4];
        bob_gdi_get_setdibits_clip(&clipSave[0], &clipSave[1], &clipSave[2], &clipSave[3]);
        bob_gdi_setdibits_clip(sx, sy, sx + dluX(r.w), sy + hpx);
        int txSave[4] = {0,0,0,0};
        const bool clipRows = getenv("BOB_CLIP_ROWS") != NULL || host->clipsRows();
        if (clipRows) {
            bob_gdi_get_text_clip(&txSave[0], &txSave[1], &txSave[2], &txSave[3]);
            bob_gdi_text_clip(sx, sy, sx + dluX(r.w), sy + hpx);
        }
        host->draw(&dc, dluX(r.w), hpx);
        bob_gdi_setdibits_clip(clipSave[0], clipSave[1], clipSave[2], clipSave[3]);
        if (clipRows) bob_gdi_text_clip(txSave[0], txSave[1], txSave[2], txSave[3]);
        host->sx = sx; host->sy = sy; host->sw = dluX(r.w); host->sh = hpx;
        if (getenv("BOB_TRACE_PIX")) {
            int wantDlg = atoi(getenv("BOB_TRACE_PIX"));
            static int pseen[64]; static int npseen = 0;
            int pkey = host->dlgId * 10000 + host->ctrlId, pdup = 0;
            if (wantDlg > 1 && host->dlgId != wantDlg) pdup = 1;
            for (int k = 0; k < npseen; k++) if (pseen[k] == pkey) { pdup = 1; break; }
            if (!pdup && npseen < 64) {
                pseen[npseen++] = pkey;
                int content = bob_gdi_rect_content(sx, sy, dluX(r.w), hpx);
                fprintf(stderr, "[pix] dlg=%d ctrl=%d rect=(%d,%d %dx%d) content-px-just-after-draw=%d\n",
                        host->dlgId, host->ctrlId, sx, sy, dluX(r.w), hpx, content);
                fflush(stderr);
            }
        }
        {
            int ch = host->contentH();
            host->hitH = (ch > hpx && !getenv("BOB_NO_DRAWH")) ? ch : hpx;
            if (ch > 0 && ch > hpx) {
                static int seen[64]; static int nseen = 0;
                int key = host->dlgId * 10000 + host->ctrlId, dup = 0;
                for (int k = 0; k < nseen; k++) if (seen[k] == key) { dup = 1; break; }
                if (!dup && nseen < 64) {
                    seen[nseen++] = key;
                    int lastInRect = -1, lastInContent = -1;
                    for (int t = 0; t < ch; t++) {
                        int rr = host->rowAtY(t);
                        if (rr < 0) continue;
                        if (rr > lastInContent) lastInContent = rr;
                        if (t < hpx && rr > lastInRect) lastInRect = rr;
                    }
                    fprintf(stderr, "[extent] OVERFLOW dlg=%d ctrl=%d rect=(%d,%d %dx%d) "
                                    "contentH=%d (+%dpx) -- rows 0..%d fit the rect, content has "
                                    "0..%d, so row(s) %d..%d were UNCLICKABLE; hit-tested to %d\n",
                            host->dlgId, host->ctrlId, sx, sy, dluX(r.w), hpx, ch, ch - hpx,
                            lastInRect, lastInContent, lastInRect + 1, lastInContent,
                            host->hitH);
                    fflush(stderr);
                }
            }
        }
        if (bob_ole_trace()) fprintf(stderr, "[ole] draw panel ctrl id=%d at (%d,%d) %dx%d\n", host->ctrlId, sx, sy, dluX(r.w), hpx);
        if (getenv("BOB_DUMP_MENU")) {
            static int seenD[256], seenC[256]; static int nS = 0; int already = 0;
            for (int k = 0; k < nS; k++) if (seenD[k]==host->dlgId && seenC[k]==host->ctrlId) { already=1; break; }
            if (!already && nS < 256) {
                seenD[nS]=host->dlgId; seenC[nS]=host->ctrlId; nS++;
                int hh = host->hitH > 0 ? host->hitH : host->sh;
                int nrows = 0, lastRow = -999;
                for (int ty = 0; ty < hh; ty++) { int rw = host->rowAtY(ty);
                    if (rw >= 0 && rw != lastRow) { nrows++; lastRow = rw; } }
                int ncols = 0, lastCol = -999;
                for (int tx = 0; tx < host->sw; tx++) { int cl = host->colAtX(tx);
                    if (cl != lastCol) { ncols++; lastCol = cl; } }
                fprintf(stderr, "[menu] dlgId=%d ctrl=%d rect=(%d,%d %dx%d) hitH=%d contentH=%d "
                                "rows=%d cols=%d curIndex=%d\n",
                        host->dlgId, host->ctrlId, host->sx, host->sy, host->sw, host->sh,
                        host->hitH, host->contentH(), nrows, ncols, host->curIndex());
                fflush(stderr);
            }
        }
        if (getenv("BOB_TRACE_DRAWID")) {
            static const void* seenD[256]; static int nSeenD = 0; int dup = 0;
            for (int k = 0; k < nSeenD; k++) if (seenD[k] == (const void*)host) { dup = 1; break; }
            if (!dup && nSeenD < 256) {
                seenD[nSeenD++] = (const void*)host;
                fprintf(stderr, "[drawid] dlgId=%d ctrl=%d type=%s rect=(%d,%d %dx%d)\n",
                        host->dlgId, host->ctrlId, typeid(*host).name(),
                        host->sx, host->sy, host->sw, host->sh);
                fflush(stderr);
            }
        }
        drawn++;
        n++;
    }
    if (getenv("BOB_TRACE_SKIP")) {
        static const void* seen[64]; static int nSeen = 0; int already = 0;
        for (int k = 0; k < nSeen; k++) if (seen[k] == (void*)dialog) { already = 1; break; }
        if (!already && nSeen < 64) {
            seen[nSeen++] = (void*)dialog;
            int total = drawn + skipVis + skipDead + skipTmpl + skipDlu;
            int firstDlg = -1;
            for (auto& kv2 : hosts()) if (kv2.second->parentDlg == dialog) { firstDlg = kv2.second->dlgId; break; }
            fprintf(stderr, "[skip] dlgId=%d dialog=%p hosted-for-this-dialog=%d DREW=%d | "
                            "not-visible=%d dead-sweep-row=%d not-in-template=%d no-DLU-rect=%d%s\n",
                    firstDlg, (void*)dialog, total, drawn, skipVis, skipDead, skipTmpl, skipDlu,
                    (drawn == 0 && total > 0) ? "   <-- EVERY control was skipped: this screen is blank BY FILTER" : "");
            fflush(stderr);
        }
    }
    {
        static int lim_y = -1, lim_x = -1;
        if (lim_y < 0) { const char* e = getenv("BOB_ORIGIN_DLG_Y"); lim_y = e ? atoi(e) : 64; }
        if (lim_x < 0) { const char* e = getenv("BOB_ORIGIN_DLG_X"); lim_x = e ? atoi(e) : 64; }
        if (ox <= lim_x && oy <= lim_y && drawn == 0)    {
        static const void* warned[32]; static int nwarn = 0; int seenIt = 0;

        for (int k = 0; k < nwarn; k++) if (warned[k] == (const void*)dialog) { seenIt = 1; break; }

        if (!seenIt && nwarn < 32)
        {
            warned[nwarn++] = (const void*)dialog;
            int dlgIdHere = -1;
            for (auto& kv3 : hosts()) if (kv3.second->parentDlg == dialog) { dlgIdHere = kv3.second->dlgId; break; }
            const char *cls = "?";
#ifdef __GNUC__
            if (dialog) cls = typeid(*dialog).name();
#endif
            fprintf(stderr, "[origin-dialog] class=%s dlgId=%d dialog=%p dial-slot=%d screen-art=%ld drawn at (%d,%d) with ZERO controls drawn"
                            " -- this is R21(3)'s stray title bar; name it here rather than from a screenshot\n",
                    cls, dlgIdHere, (void*)dialog, g_bob_dial_idx, g_bob_dial_art, ox, oy);
            fflush(stderr);
        }
        }
    }

    return n;
}

extern "C" int bob_ole_replay_panels(CWnd* skip1, CWnd* skip2, CWnd* skip3) {
    if (!getenv("BOB_PANELREPLAY")) return 0;
    int n = 0;
    for (auto& po : panelOrigins()) {
        if (!po.dlg) continue;
        if (po.dlg == skip1 || po.dlg == skip2 || po.dlg == skip3) continue;
        int drew = bob_ole_draw_panel(po.dlg, po.ox, po.oy);
        if (drew > 0) n++;
    }
    if (getenv("BOB_TRACE_REPLAY"))
        { fprintf(stderr, "[replay] %d panel(s) redrawn after the frontend repaint\n", n); fflush(stderr); }
    return n;
}

extern "C" void bob_gdi_setdibits_origin(int, int);
extern "C" int bob_ole_draw_toolbar_ids(CWnd* dialog, int ox, int oy, int pxPer100, const int* ids, int nids) {
    int n = 0;
    for (auto& kv : hosts()) {
        OleHost* host = kv.second;
        if (host->parentDlg != dialog) continue;
        if (nids > 0) { int hit = 0; for (int k = 0; k < nids; k++) if (ids[k] == host->ctrlId) { hit = 1; break; } if (!hit) continue; }
        DluRect r;
        if (!lookupDluIn(host->dlgId, host->ctrlId, r)) continue;
        int sx = ox + r.x * pxPer100 / 100, sy = oy + r.y * pxPer100 / 100;
        int w = r.w * pxPer100 / 100,       h = r.h * pxPer100 / 100;
        CDC dc; dc.m_hDC = (HDC)1; dc.m_bobScreen = true;
        dc.m_bobVpX = sx; dc.m_bobVpY = sy; dc.m_bobTextH = 12;
        bob_gdi_setdibits_origin(sx, sy);
        int clipSave[4];
        bob_gdi_get_setdibits_clip(&clipSave[0], &clipSave[1], &clipSave[2], &clipSave[3]);
        bob_gdi_setdibits_clip(sx, sy, sx + w, sy + h);
        host->draw(&dc, w, h);
        bob_gdi_setdibits_clip(clipSave[0], clipSave[1], clipSave[2], clipSave[3]);
        bob_gdi_setdibits_origin(0, 0);
        host->sx = sx; host->sy = sy; host->sw = w; host->sh = h;
        { int ch = host->contentH();
          host->hitH = (ch > h && !getenv("BOB_NO_DRAWH")) ? ch : h; }
        n++;
    }
    if (bob_ole_trace()) fprintf(stderr, "[ole] draw_toolbar dialog=%p off=(%d,%d) drew=%d\n", (void*)dialog, ox, oy, n);
    return n;
}
extern "C" int bob_ole_draw_toolbar(CWnd* dialog, int ox, int oy, int pxPer100) {
    return bob_ole_draw_toolbar_ids(dialog, ox, oy, pxPer100, 0, 0);
}

#include <typeinfo>
extern "C" int bob_evt_fire(void* dlg, const void* tinfo, int id, int dispid);
extern "C" { extern long bob_evtA0, bob_evtA1; }
extern "C" int bob_ole_last_click_id = 0;

extern "C" int bob_ole_col_rect(CWnd* ctrl, int col, int* x, int* y, int* w, int* h) {
    bool diag = getenv("BOB_DUMP_HITTARGETS") != 0;
    auto it = hosts().find(ctrl);
    if (it == hosts().end()) {
        if (diag) fprintf(stderr, "[colrect] ctrl=%p col=%d -- NO HOST for this CWnd (hosts=%d)\n",
                          (void*)ctrl, col, (int)hosts().size());
        return 0;
    }
    OleHost* ho = it->second;
    if (!ho || ho->sw <= 0 || ho->sh <= 0) {
        if (diag) fprintf(stderr, "[colrect] ctrl=%p col=%d -- host found but NOT DRAWN rect=(%d,%d %dx%d)\n",
                          (void*)ctrl, col, ho?ho->sx:0, ho?ho->sy:0, ho?ho->sw:0, ho?ho->sh:0);
        return 0;
    }
    int start = -1, end = -1;
    for (int t = 0; t < ho->sw; t++) {
        if (ho->colAtX(t) == col) { if (start < 0) start = t; end = t; }
        else if (start >= 0) break;
    }
    if (start < 0) {
        if (diag) fprintf(stderr, "[colrect] ctrl=%p col=%d -- host drawn (%d,%d %dx%d) but NO SUCH COLUMN "
                          "(colAtX(0)=%d colAtX(w-1)=%d)\n", (void*)ctrl, col,
                          ho->sx, ho->sy, ho->sw, ho->sh, ho->colAtX(0), ho->colAtX(ho->sw-1));
        return 0;
    }
    if (x) *x = ho->sx + start;
    if (y) *y = ho->sy;
    if (w) *w = end - start + 1;
    if (h) *h = ho->sh;
    return 1;
}

extern "C" int bob_ole_drawn_rect(CWnd* dialog, int ctrlId, int* x, int* y, int* w, int* h) {
    for (auto& kv : hosts()) {
        OleHost* ho = kv.second;
        if (ho->parentDlg != dialog || ho->ctrlId != ctrlId) continue;
        if (ho->sw <= 0 || ho->sh <= 0) return 0;
        if (x) *x = ho->sx; if (y) *y = ho->sy; if (w) *w = ho->sw; if (h) *h = ho->sh;
        return 1;
    }
    return 0;
}
extern "C" int bob_ole_drawn_bounds(CWnd* dialog, int* x0, int* y0, int* x1, int* y1) {
    int l = 1 << 30, t = 1 << 30, r = -(1 << 30), b = -(1 << 30), n = 0;
    for (auto& kv : hosts()) {
        OleHost* h = kv.second;
        if (h->parentDlg != dialog) continue;
        if (h->sw <= 0 || h->sh <= 0) continue;
        if (h->sx < l) l = h->sx;
        if (h->sy < t) t = h->sy;
        if (h->sx + h->sw > r) r = h->sx + h->sw;
        if (h->sy + h->sh > b) b = h->sy + h->sh;
        n++;
    }
    if (!n) return 0;
    if (x0) *x0 = l; if (y0) *y0 = t; if (x1) *x1 = r; if (y1) *y1 = b;
    return 1;
}
extern "C" void bob_ole_dump_drawn_rects(CWnd* dialog) {
    int n = 0;
    for (auto& kv : hosts()) {
        OleHost* h = kv.second;
        if (h->parentDlg != dialog) continue;
        fprintf(stderr, "[hittargets]   id=%-5d rect=(%d,%d %dx%d)%s\n",
                h->ctrlId, h->sx, h->sy, h->sw, h->sh,
                (h->sw <= 0 || h->sh <= 0) ? "  <-- NOT HIT-TESTABLE (zero extent)" : "");
        n++;
    }
    fprintf(stderr, "[hittargets]   (%d hosted controls for this dialog)\n", n);
}

static OleHost* g_focusHost = 0;

extern "C" void bob_ole_clear_focus(void) { g_focusHost = 0; }
static void* g_wantFocusDlg = 0;
static int   g_wantFocusId = 0;
extern "C" void bob_ole_want_focus(void* dlg, int id)
{
    if (getenv("BOB_NO_CHAT_FOCUS")) return;
    g_wantFocusDlg = dlg; g_wantFocusId = id;
}

extern "C" int bob_ole_key(int ch, int isText) {
    if (!g_focusHost && g_wantFocusId) {
        for (auto& kv : hosts())
            if (kv.second->parentDlg == g_wantFocusDlg && kv.second->ctrlId == g_wantFocusId && kv.second->wantsKeys()) {
                g_focusHost = kv.second;
                g_focusHost->onFocus();
                if (bob_ole_trace()) fprintf(stderr, "[ole] keyboard focus -> id=%d (the dialog's own request)\n", g_wantFocusId);
                break;
            }
    }
    if (!g_focusHost) return 0;
    int alive = 0;
    for (auto& kv : hosts()) if (kv.second == g_focusHost) { alive = 1; break; }
    if (!alive) { g_focusHost = 0; return 0; }
    if (bob_ole_trace())
        fprintf(stderr, "[ole] key %s %d -> id=%d (delivering)\n",
                isText ? "text" : "vkey", ch, g_focusHost->ctrlId);
    int took = g_focusHost->onKey(ch, isText);
    if (took == 2) {
        CWnd* par = (CWnd*)g_focusHost->parentDlg;
        if (par && g_focusHost->ctrlId) {
            const char* txt = g_focusHost->keyText();
            bob_evtP = (void*)(txt ? txt : "");
            bob_evtA0 = 0; bob_evtA1 = 0;
            bob_evt_fire((void*)par, &typeid(*par), g_focusHost->ctrlId, 1 );
            bob_evtP = 0;
            if (bob_ole_trace())
                fprintf(stderr, "[ole] RETURN on id=%d -> ReturnPressed(\"%s\")\n",
                        g_focusHost->ctrlId, txt ? txt : "");
        }
        return 1;
    }
    if (bob_ole_trace())
        fprintf(stderr, "[ole] key %s %d -> id=%d %s\n",
                isText ? "text" : "vkey", ch, g_focusHost->ctrlId, took ? "consumed" : "ignored");
    if (took == 1 && !getenv("BOB_NO_EDIT_TEXTCHANGED")) {
        CWnd* par = (CWnd*)g_focusHost->parentDlg;
        const char* txt = g_focusHost->keyText();
        if (par && g_focusHost->ctrlId && txt) {
            char buf[512]; snprintf(buf, sizeof buf, "%s", txt);
            bob_evtP = (void*)buf; bob_evtA0 = 0; bob_evtA1 = 0;
            bob_evt_fire((void*)par, &typeid(*par), g_focusHost->ctrlId, 2 );
            bob_evtP = 0;
            if (bob_ole_trace()) fprintf(stderr, "[ole] TextChanged id=%d (\"%s\")\n", g_focusHost->ctrlId, buf);
        }
    }
    return took;
}

extern "C" int bob_ole_click(CWnd* dialog, int x, int y) {
    if (bob_ole_trace()) {
        int match=0; for (auto& kv : hosts()) if (kv.second->parentDlg==dialog) match++;
        fprintf(stderr, "[ole] click test dialog=%p (%d,%d) hostsForDialog=%d\n", (void*)dialog, x, y, match);
    }
    static int clickHidden = -1; if (clickHidden < 0) clickHidden = getenv("BOB_OLE_CLICK_HIDDEN") ? 1 : 0;
    for (auto& kv : hosts()) {
        OleHost* h = kv.second;
        if (h->parentDlg != dialog) continue;
        if (!h->visible && !clickHidden) continue;
        if (bob_ole_trace()) fprintf(stderr, "[ole]   hit? id=%d rect=(%d,%d,%d,%d) click=(%d,%d)\n", h->ctrlId, h->sx, h->sy, h->sw, h->sh, x, y);
        if (h->sw <= 0 || h->sh <= 0) continue;
        int hitH = (h->hitH > 0) ? h->hitH : h->sh;
        if (x >= h->sx && x < h->sx + h->sw && y >= h->sy && y < h->sy + h->sh
            && h->onScrollbarClick(x - h->sx, y - h->sy)) {
            if (bob_ole_trace()) fprintf(stderr, "[ole] click (%d,%d) -> scrollbar of id=%d\n", x, y, h->ctrlId);
            return 1;
        }
        if (x >= h->sx && x < h->sx + h->sw && y >= h->sy && y < h->sy + hitH) {
            bob_ole_last_click_id = h->ctrlId;
            if (h->wantsKeys()) {
                g_focusHost = h;
                if (bob_ole_trace())
                    fprintf(stderr, "[ole] keyboard focus -> id=%d\n", h->ctrlId);
                h->onFocus();
            }
            if (h->onClickXY(x - h->sx, y - h->sy)) {
                CWnd* par = (CWnd*)h->parentDlg;
                if (par && h->ctrlId) {
                    bob_evtA0 = h->curIndex(); bob_evtA1 = 0; bob_evtP = 0;
                    bob_evt_fire((void*)par, &typeid(*par), h->ctrlId, 2 );
                }
                if (bob_ole_trace())
                    fprintf(stderr, "[ole] click (%d,%d) -> ctrl id=%d took it by position\n", x, y, h->ctrlId);
                return 1;
            }
            int bn = h->onButtonClick(x - h->sx);
            if (bn >= 0 && h->ctrlId) {
                bob_evtA0 = bn; bob_evtA1 = 0;
                bob_evt_fire((void*)dialog, &typeid(*dialog), h->ctrlId, 1);
                if (bob_ole_trace()) fprintf(stderr, "[ole] click (%d,%d) -> radio id=%d button=%d (Selected fired)\n", x, y, h->ctrlId, bn);
                return 1;
            }
            if (h->onClick()) {
                static const int noEvtIdx = getenv("BOB_NO_EVT_INDEX") ? 1 : 0;
                if (!noEvtIdx) { bob_evtA0 = h->curIndex(); bob_evtA1 = 0; bob_evtP = 0; }
                bob_evt_fire((void*)dialog, &typeid(*dialog), h->ctrlId, 1);
                if (bob_ole_trace()) fprintf(stderr, "[ole] click (%d,%d) -> ctrl id=%d cycled (evt fired)\n", x, y, h->ctrlId);
                return 1;
            }
            int row = h->rowAtY(y - h->sy);
            if (row >= 0 && h->ctrlId) {
                int col = getenv("BOB_NO_LIST_COL") ? 0 : h->colAtX(x - h->sx);
                bob_evtA0 = row; bob_evtA1 = col;
                if (bob_evt_fire((void*)dialog, &typeid(*dialog), h->ctrlId, 1)) {
                    if (bob_ole_trace()) fprintf(stderr, "[ole] click (%d,%d) -> list id=%d row=%d col=%d selected (evt fired)\n", x, y, h->ctrlId, row, col);
                    return 1;
                }
            }
        }
    }
    return 0;
}

extern "C" int bob_ole_ctrl_point_rc(CWnd* dialog, int id, int col, int row, int* px, int* py);
extern "C" int bob_ole_ctrl_point(CWnd* dialog, int id, int col, int* px, int* py) {
    return bob_ole_ctrl_point_rc(dialog, id, col, -1, px, py);
}
extern "C" int bob_ole_ctrl_point_rc(CWnd* dialog, int id, int col, int row, int* px, int* py) {
    for (auto& kv : hosts()) {
        OleHost* h = kv.second;
        if (h->ctrlId != id) continue;
        if (dialog && h->parentDlg != dialog) continue;
        if (h->sw <= 0 || h->sh <= 0) continue;
        if (!h->visible && !getenv("BOB_OLE_CLICK_HIDDEN")) continue;
        { int ry; if (row >= 0 && h->rowPoint(row, &ry)) {
              *px = h->sx + (h->sw < 40 ? h->sw / 2 : 20); *py = h->sy + ry; return 1; } }
        int lx = h->sw / 2;
        int multi = (col > 0);
        if (!multi)
            for (int t = 0; t < h->sw && !multi; t++)
                if (h->colAtX(t) > 0) multi = 1;
        int nb = h->buttonCount();
        if (nb > 0) {
            if (col >= nb) return 0;
            lx = (int)(((double)col + 0.5) * h->sw / nb);
            multi = 0;
        }
        if (multi) {
            int start = -1, end = -1;
            for (int t = 0; t < h->sw; t++) {
                if (h->colAtX(t) == col) { if (start < 0) start = t; end = t; }
                else if (start >= 0) break;
            }
            if (start < 0) return 0;
            lx = (start + end) / 2;
        }
        int ly = h->sh / 2;
        if (row >= 0) {
            int scanH = (h->hitH > h->sh) ? h->hitH : h->sh;
            int rstart = -1, rend = -1;
            for (int t = 0; t < scanH; t++) {
                if (h->rowAtY(t) == row) { if (rstart < 0) rstart = t; rend = t; }
                else if (rstart >= 0) break;
            }
            if (rstart < 0) {
                if (bob_ole_trace())
                    fprintf(stderr, "[ole] ctrl_point id=%d row=%d not mapped by rowAtY (h=%d scanH=%d) "
                                    "-- refusing rather than clicking the middle row\n", id, row, h->sh, scanH);
                return 0;
            }
            ly = (rstart + rend) / 2;
        }
        if (px) *px = h->sx + lx;
        if (py) *py = h->sy + ly;
        if (bob_ole_trace()) fprintf(stderr, "[ole] ctrl_point id=%d col=%d row=%d -> (%d,%d) rect=(%d,%d,%d,%d)\n",
            id, col, row, h->sx + lx, h->sy + ly, h->sx, h->sy, h->sw, h->sh);
        return 1;
    }
    return 0;
}

extern "C" void bob_ole_dump_template_membership(int dlgId) {
    static int done = 0; if (done) return; done = 1;
    int in = 0, out_ = 0;
    for (auto& kv : hosts()) {
        OleHost* h = kv.second;
        if (h->dlgId != dlgId) continue;
        int m = bob_dlg_in_template(h->dlgId, h->ctrlId);
        if (m == 0) out_++; else in++;
        if (h->sw > 0 && h->sh > 0)
            fprintf(stderr, "[tmpl] dlg=%d id=%d in_template=%d visible=%d rect=(%d,%d,%d,%d)\n",
                h->dlgId, h->ctrlId, m, h->visible, h->sx, h->sy, h->sw, h->sh);
    }
    fprintf(stderr, "[tmpl] dlg=%d summary: %d in template, %d absent\n", dlgId, in, out_);
    fflush(stderr);
}

extern "C" int bob_ole_host_total(void) { return (int)hosts().size(); }
extern "C" int bob_dlg_lookup_in(int dlgId, int ctrlId, int* x, int* y, int* w, int* h);
extern "C" int bob_ole_enum(CWnd* dialog, CWnd** wraps, int* ids, const char** kinds, int* shown, int* rx, int* ry, int* rw, int* rh, int maxn)
{
    int n = 0;
    for (auto& kv : hosts()) {
        OleHost* h = kv.second;
        if (!dialog || h->parentDlg != dialog || n >= maxn) continue;
        int x = 0, y = 0, w = 0, hh = 0;
        bob_dlg_lookup_in(h->dlgId, h->ctrlId, &x, &y, &w, &hh);
        wraps[n] = kv.first; ids[n] = h->ctrlId; kinds[n] = h->hostKind ? h->hostKind : ""; shown[n] = h->visible;
        rx[n] = x; ry[n] = y; rw[n] = w; rh[n] = hh;
        n++;
    }
    return n;
}

extern "C" int bob_ole_count_for_dialog(CWnd* dialog) {
    int n = 0;
    for (auto& kv : hosts()) if (kv.second && kv.second->parentDlg == dialog) n++;
    return n;
}

extern "C" int bob_ole_release_dialog(CWnd* dialog) {
    if (!dialog) return 0;
    auto& m = hosts();
    int n = 0;
    for (auto it = m.begin(); it != m.end(); ) {
        if (it->second && it->second->parentDlg == dialog) {
            delete it->second;
            it = m.erase(it);
            n++;
        } else ++it;
    }
    if (n && bob_ole_trace())
        fprintf(stderr, "[ole] released %d hosted control(s) with dialog %p (%zu remain)\n",
                n, (void*)dialog, m.size());
    return n;
}

extern "C" int bob_ole_state_summary(char* out, int outsz) {
    if (!out || outsz <= 0) return 0;
    out[0] = 0;
    int used = 0, ndlg = 0;
    for (auto& kv : hosts()) {
        int id = kv.second->dlgId;
        bool seen = false;
        for (auto& kv2 : hosts()) { if (kv2.second == kv.second) break;
                                    if (kv2.second->dlgId == id) { seen = true; break; } }
        if (seen) continue;
        int total = 0, drawn = 0;
        for (auto& kv2 : hosts()) if (kv2.second->dlgId == id) {
            total++;
            if (kv2.second->visible && kv2.second->sw > 0 && kv2.second->sh > 0) drawn++;
        }
        int n = snprintf(out + used, outsz - used, "%sdlg=%d:%d/%d", used ? " " : "", id, drawn, total);
        if (n < 0 || n >= outsz - used) break;
        used += n; ndlg++;
    }
    return ndlg;
}

int g_bob_ole_unanswered = 0;
unsigned long g_bob_ole_unanswered_n = 0;

int g_bob_in_timer = 0, g_bob_timer_dirty = 0;
extern "C" int bob_fp_timer_repaint(void);
extern "C" void bob_ole_invoke(CWnd* self, DISPID id, WORD , VARTYPE vtRet, void* pvRet, const BYTE* , va_list ap) {
    OleHost* h = getenv("BOB_OLE_FORCE_NOHOST") ? (OleHost*)0 : findHost(self);
    if (h && g_bob_in_timer) g_bob_timer_dirty = 1;
    if (h) { g_bob_ole_unanswered = 0; h->dispatch(id, vtRet, pvRet, ap); return; }
    g_bob_ole_unanswered = 1; g_bob_ole_unanswered_n++;
    if (pvRet) {
        switch (vtRet) {
            case VT_I2:   *(short*)pvRet = 0; break;
            case VT_I4:
            case VT_BOOL: *(long*)pvRet  = 0; break;
            default: break;
        }
    }
    if (getenv("BOB_TRACE_OLE_UNANSWERED"))
        fprintf(stderr, "[ole] dispid=0x%x NOBODY ANSWERED (vtRet=%d) -> returned 0\n",
                (unsigned)id, (int)vtRet);
}
extern "C" void bob_ole_setprop(CWnd* self, DISPID id, VARTYPE , va_list ap) {
    OleHost* h = findHost(self); if (h && g_bob_in_timer) g_bob_timer_dirty = 1; if (h) h->setprop(id, ap);
}
extern "C" void bob_ole_getprop(CWnd* self, DISPID id, VARTYPE vt, void* pvRet) {
    OleHost* h = findHost(self);
    if (getenv("BOB_TRACE_OLE_UNANSWERED"))
        fprintf(stderr, "[ole] getprop-called dispid=0x%x host=%s\n", (unsigned)id, h ? "yes" : "NO");
    if (h) { g_bob_ole_unanswered = 0; h->getprop(id, pvRet); return; }
    g_bob_ole_unanswered = 1; g_bob_ole_unanswered_n++;
    if (pvRet) {
        switch (vt) {
            case VT_I2:   *(short*)pvRet = 0; break;
            case VT_I4:
            case VT_BOOL: *(long*)pvRet  = 0; break;
            case VT_CY:   memset(pvRet, 0, 8); break;
            default: break;
        }
    }
    if (getenv("BOB_TRACE_OLE_UNANSWERED"))
        fprintf(stderr, "[ole] getprop dispid=0x%x NOBODY ANSWERED (vt=%d) -> returned 0\n",
                (unsigned)id, (int)vt);
}

extern "C" int bob_ole_draw_listbox(CWnd* wrapper, int x, int y, int w, int h, int textH) {
    OleHost* host = findHost(wrapper); if (!host) return 0;
    CDC dc;
    dc.m_hDC = (HDC)1;
    dc.m_bobScreen = true;
    dc.m_bobVpX = x; dc.m_bobVpY = y;
    dc.m_bobTextH = textH > 0 ? textH : 14;
    host->draw(&dc, w, h);
    host->sx = x; host->sy = y; host->sw = w; host->sh = h;
    { int ch = host->contentH();
      host->hitH = (ch > h && !getenv("BOB_NO_DRAWH")) ? ch : h; }
    if (bob_ole_trace()) fprintf(stderr, "[ole] OnDraw %p at (%d,%d) %dx%d h=%d\n", (void*)wrapper, x, y, w, h, textH);
    return 1;
}

static std::unordered_map<CWnd*, int>& wndShown() { static std::unordered_map<CWnd*, int> m; return m; }
extern "C" int bob_wnd_hidden(void* w) {
    auto& m = wndShown(); auto it = m.find((CWnd*)w);
    return (it != m.end() && it->second == 0) ? 1 : 0;
}
extern "C" void bob_wnd_forget(void* w) { wndShown().erase((CWnd*)w); }
extern "C++" void bob_ole_show_window(CWnd* w, int nCmdShow) {
    OleHost* h = findHost(w);
    if (!h) { if (w) wndShown()[w] = (nCmdShow != 0); return; }
    int vis = (nCmdShow != 0);
    if (h->visible != vis && bob_ole_trace())
        fprintf(stderr, "[ole] ShowWindow id=%d -> %s\n", h->ctrlId, vis ? "SHOW" : "HIDE");
    h->visible = vis;
}

#include <time.h>
#include <vector>
namespace {
struct BobTimer { CWnd* w; unsigned id; unsigned ms; unsigned long long due; };
static std::vector<BobTimer>& bobtimers() { static std::vector<BobTimer> v; return v; }
static unsigned long long bob_now_ms() {
    struct timespec ts; clock_gettime(CLOCK_MONOTONIC, &ts);
    return (unsigned long long)ts.tv_sec * 1000ull + (unsigned long long)(ts.tv_nsec / 1000000);
}
}
extern "C" unsigned bob_timer_set(void* wnd, unsigned id, unsigned ms) {
    if (!wnd) return 0;
    std::vector<BobTimer>& v = bobtimers();
    for (size_t i = 0; i < v.size(); i++)
        if (v[i].w == (CWnd*)wnd && v[i].id == id) { v[i].ms = ms; v[i].due = bob_now_ms() + ms; return id; }
    BobTimer t; t.w = (CWnd*)wnd; t.id = id; t.ms = ms; t.due = bob_now_ms() + ms; v.push_back(t);
    if (getenv("BOB_TRACE_TIMER"))
        fprintf(stderr, "[mfctimer] set wnd=%p id=%u every %u ms (now %zu)\n", wnd, id, ms, v.size()), fflush(stderr);
    return id;
}
extern "C" void bob_timer_kill(void* wnd, unsigned id) {
    std::vector<BobTimer>& v = bobtimers();
    for (size_t i = 0; i < v.size(); i++)
        if (v[i].w == (CWnd*)wnd && v[i].id == id) { v.erase(v.begin() + i); return; }
}
extern "C" void bob_timer_kill_all(void* wnd) {
    std::vector<BobTimer>& v = bobtimers();
    for (size_t i = v.size(); i-- > 0; ) if (v[i].w == (CWnd*)wnd) v.erase(v.begin() + i);
}
extern "C" void bob_timers_tick(void) {
    static int off = -1;
    if (off < 0) off = getenv("BOB_NO_TIMERS") ? 1 : 0;
    if (off) return;
    std::vector<BobTimer>& v = bobtimers();
    if (v.empty()) return;
    const unsigned long long now = bob_now_ms();
    std::vector<BobTimer> due;
    for (size_t i = 0; i < v.size(); i++) if (now >= v[i].due) due.push_back(v[i]);
    for (size_t i = 0; i < due.size(); i++) {
        bool alive = false;
        for (size_t j = 0; j < v.size(); j++)
            if (v[j].w == due[i].w && v[j].id == due[i].id) { v[j].due = now + v[j].ms; alive = true; break; }
        if (!alive) continue;
        static long fired = 0;
        if (getenv("BOB_TRACE_TIMER") && (fired == 0 || (fired % 500) == 0))
            fprintf(stderr, "[mfctimer] fire #%ld wnd=%p id=%u\n", fired, (void*)due[i].w, due[i].id), fflush(stderr);
        fired++;
        g_bob_in_timer = 1;
        due[i].w->OnTimer(due[i].id);
        g_bob_in_timer = 0;
    }
    if (g_bob_timer_dirty) {
        g_bob_timer_dirty = 0;
        static int norep = -1; if (norep < 0) norep = getenv("BOB_NO_TIMER_REPAINT") ? 1 : 0;
        static int drop = -1; if (drop < 0) drop = getenv("BOB_REPAINT_DROP_THROTTLED") ? 1 : 0;
        if (!norep && !bob_fp_timer_repaint() && !drop) g_bob_timer_dirty = 1;
    }
}

static bool bob_ole_live(OleHost* h) {
    if (!h) return false;
    if (h->liveGeometry()) return true;
    if (h->dlgId == 1164  && h->ctrlId >= 2200 && h->ctrlId <= 2214 && !getenv("BOB_NO_FRAG_GEOMETRY"))
        return true;
    return h->dlgId == 1084  && h->ctrlId != 21 && !getenv("BOB_NO_TOTE_GEOMETRY");
}
extern "C++" void bob_ole_move_window(CWnd* w, int x, int y, int cw, int ch) {
    OleHost* h = findHost(w);
    if (!bob_ole_live(h)) return;
    h->mvSet = 1; h->mvX = x; h->mvY = y; h->mvW = cw; h->mvH = ch;
    if (getenv("BOB_TRACE_TOTE"))
        fprintf(stderr, "[geom] dlg=%d ctrl=%d MoveWindow(%d,%d %dx%d)\n", h->dlgId, h->ctrlId, x, y, cw, ch);
}
extern "C++" int bob_ole_window_rect(CWnd* w, LPRECT r) {
    OleHost* h = findHost(w);
    if (!r || !bob_ole_live(h)) return 0;
    if (h->mvSet) { r->left = h->mvX; r->top = h->mvY; r->right = h->mvX + h->mvW; r->bottom = h->mvY + h->mvH; return 1; }
    DluRect d;
    if (!lookupDluIn(h->dlgId, h->ctrlId, d)) return 0;
    r->left = dluX(d.x); r->top = dluY(d.y); r->right = dluX(d.x + d.w); r->bottom = dluY(d.y + d.h);
    return 1;
}
extern "C" int bob_ole_tabstrip_layout(CWnd* dialog, int w) {
    for (auto& kv : hosts()) {
        OleHost* h = kv.second;
        if (h->parentDlg != dialog || !h->isTabStrip()) continue;
        int th = h->tabStripHeight(w);
        h->mvSet = 1; h->mvX = 0; h->mvY = 0; h->mvW = w; h->mvH = th;
        return th > 0 ? th : 1;
    }
    return 0;
}
extern "C" void bob_ole_zero_panel(CWnd* dialog) {
    for (auto& kv : hosts()) if (kv.second->parentDlg == dialog) { kv.second->sw = kv.second->sh = 0; }
}
extern "C" int bob_ole_has_tabstrip(CWnd* dialog) {
    for (auto& kv : hosts()) if (kv.second->parentDlg == dialog && kv.second->isTabStrip()) return 1;
    return 0;
}

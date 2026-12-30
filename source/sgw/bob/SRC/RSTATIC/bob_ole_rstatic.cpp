// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "STDAFX.H"
#include "RSTATICC.H"
#include "../RLISTBOX/bob_ole_host.h"
#include <cstdarg>
#include <cstdio>
#include <set>
#include <cstdlib>
#include <cstring>

extern "C" int bob_load_string(void* h, unsigned id, char* buf, int maxlen);

extern int g_bobListFontH;

extern const GUID IID_DRStatic       = { 0xc42bac3e, 0xca3c, 0x11d6, { 0xa1,0xf0,0x44,0x45,0x53,0x54,0,0 } };
extern const GUID IID_DRStaticEvents = { 0xc42bac3f, 0xca3c, 0x11d6, { 0xa1,0xf0,0x44,0x45,0x53,0x54,0,0 } };

struct HostRStatic : public CRStaticCtrl, public OleHost {
    void boot(CWnd* parent) {
        m_pBobParent = parent;
        m_hWnd = (HWND)1;
        OnResetState();
        CPropExchange px; DoPropExchange(&px);
    }
    void applyDesignProps() override {
        const unsigned char* p; int n; int streamed = 0;
        if (bob_dlg_propbag(dlgId, ctrlId, &p, &n)) {
            CPropExchange px;
            if (px.Attach(p, n)) {
                HWND save = m_hWnd; m_hWnd = 0;
                DoPropExchange(&px);
                m_hWnd = save;
                streamed = 1;
                if (bob_ole_trace()) fprintf(stderr,
                    "[ole] RStatic dlg=%d id=%d stream: FontNum=%ld ResNum=%ld fore=%06lx \"%s\"\n",
                    dlgId, ctrlId, (long)GetFontNum(), (long)GetResourceNumber(),
                    (unsigned long)GetForeColor(), (const char*)m_string);
            }
        }
        if (streamed && ctrlId >= 0xEF00) {
            char pc[96];
            if (bob_dlg_caption(dlgId, ctrlId, pc, sizeof pc) && pc[0]) { SetResourceNumber(0); SetString(pc); capDesign = m_string; return; }
        }
        if (streamed && GetResourceNumber()) { capDesign = m_string; return; }
        char cap[64];
        if (bob_dlg_caption(dlgId, ctrlId, cap, sizeof cap) && cap[0]) SetString(cap);
        capDesign = m_string;
    }
    CString capDesign;
    void cappath_report() {
        static std::set<long> seen;
        long key = (long)dlgId * 100000L + (long)ctrlId;
        if (seen.count(key)) return;
        seen.insert(key);
        long rn = (long)GetResourceNumber();
        char table[100]; table[0] = 0;
        int ntab = rn ? bob_load_string(NULL, (unsigned)rn, table, (int)sizeof table) : -1;
        char bag[100]; bag[0] = 0;
        int haveBag = bob_dlg_caption(dlgId, ctrlId, bag, (int)sizeof bag);
        const char* shown = (const char*)m_string;
        if (!shown) shown = "";
        const char* des = (const char*)capDesign; if (!des) des = "";
        const char* path;
        if (ntab > 0 && strcmp(shown, table) == 0)            path = "WM_GETSTRING";
        else if (shown[0] && strcmp(shown, des) == 0)         path = "design/bag";
        else if (!shown[0])                                   path = "(empty)";
        else                                                  path = "runtime";
        const char* verdict = "n/a";
        if (rn && rn != 8  && haveBag && ntab > 0)
            verdict = (strcmp(table, bag) == 0) ? "AGREE" : "DISAGREE";
        char flat[256]; int fo = 0;
        for (const char* q = shown; *q && fo < (int)sizeof flat - 4; q++)
            flat[fo++] = (*q == '\n' || *q == '\r') ? ' ' : *q;
        flat[fo] = 0;
        fprintf(stderr, "[cappath] dlg=%d id=%d resnum=%ld path=%-12s shown=\"%s\" table=%d:\"%s\" bag=%d:\"%s\" %s\n",
                dlgId, ctrlId, rn, path, flat, ntab, table, haveBag, bag, verdict);
    }
    void draw(CDC* pdc, int w, int h) override {
        g_bobListFontH = pdc->m_bobTextH;
        CRect rc(0, 0, w, h);
        OnDraw(pdc, rc, rc);
        if (getenv("BOB_TRACE_CAPPATH")) cappath_report();
    }
    void dispatch(DISPID id, VARTYPE, void*, va_list) override {
        if (bob_ole_trace()) fprintf(stderr, "[ole] RStatic: unhandled method dispid %ld\n", (long)id);
    }
    void setprop(DISPID id, va_list ap) override {
        if (id == 3 || id == DISPID_CAPTION_ || id == DISPID_TEXT_) {
            const char* t = va_arg(ap, const char*);
            if (id == 3) SetString(t ? t : ""); else InternalSetText(t ? t : "");
            return;
        }
        long v = va_arg(ap, long);
        switch (id) {
        case 1:  break;
        case 2: SetFontNum(v); break;
        case 4: SetResourceNumber(v); break;
        case 5: SetPictureFileNum(v); break;
        case 6: SetCentral((BOOL)v); break;
        case 7: SetShadowColor((OLE_COLOR)v); break;
        case DISPID_FORECOLOR_: SetForeColor((OLE_COLOR)v); break;
        default: if (bob_ole_trace()) fprintf(stderr, "[ole] RStatic: unhandled setprop dispid %ld\n", (long)id); break;
        }
    }
    void getprop(DISPID id, void* pvRet) override {
        if (!pvRet) return;
        if (id == 3) { *(CString*)pvRet = m_string; return; }
        if (id == DISPID_CAPTION_ || id == DISPID_TEXT_) { *(CString*)pvRet = InternalGetText(); return; }
        switch (id) {
        case 2: *(long*)pvRet = GetFontNum(); break;
        case 4: *(long*)pvRet = GetResourceNumber(); break;
        case 6: *(BOOL*)pvRet = GetCentral(); break;
        default: if (bob_ole_trace()) fprintf(stderr, "[ole] RStatic: unhandled getprop dispid %ld\n", (long)id); break;
        }
    }
};

OleHost* bob_make_rstatic(CWnd* parent) { HostRStatic* h = new HostRStatic(); h->boot(parent); return h; }

// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "STDAFX.H"
#include "REDTBTC.H"
#include "../RLISTBOX/bob_ole_host.h"
#include <cstdarg>
#include <cstdio>

extern int g_bobListFontH;

struct HostREdtBt : public CREdtBtCtrl, public OleHost {
    void boot(CWnd* parent) {
        m_pBobParent = parent;
        m_hWnd = (HWND)1;
        OnResetState();
        CPropExchange px; DoPropExchange(&px);
    }
    void applyDesignProps() override {
        const unsigned char* bp; int bn;
        if (!bob_dlg_propbag(dlgId, ctrlId, &bp, &bn)) return;
        CPropExchange px;
        if (!px.Attach(bp, bn)) return;
        HWND save = m_hWnd; m_hWnd = 0;
        DoPropExchange(&px);
        m_hWnd = save;
        if (bob_ole_trace()) fprintf(stderr,
            "[ole] REdtBt dlg=%d id=%d stream: FontNum=%ld\n", dlgId, ctrlId, (long)m_FontNum);
    }
    void draw(CDC* pdc, int w, int h) override {
        g_bobListFontH = pdc->m_bobTextH;
        CRect rc(0, 0, w, h);
        m_FirstSweep = TRUE;
        captiontext = InternalGetText();
        if (getenv("BOB_TRACE_DRAWID")) {
            static const void* seenC[256]; static int nSeenC = 0; int dupC = 0;
            for (int k = 0; k < nSeenC; k++) if (seenC[k] == (const void*)this) { dupC = 1; break; }
            if (!dupC && nSeenC < 256) {
                seenC[nSeenC++] = (const void*)this;
                const char* t = captiontext;
                fprintf(stderr, "[caption] dlgId=%d ctrl=%d REdtBt text=\"%s\" (len=%d)\n",
                        dlgId, ctrlId, t ? t : "(null)", t ? (int)strlen(t) : -1);
                fflush(stderr);
            }
        }
        OnDraw(pdc, rc, rc);
    }
    int onClick() override { return getenv("BOB_NO_EDTBT_CLICK") ? 0 : 1; }
    void dispatch(DISPID id, VARTYPE, void*, va_list) override {
        if (bob_ole_trace()) fprintf(stderr, "[ole] REdtBt: unhandled method dispid %ld\n", (long)id);
    }
    void setprop(DISPID id, va_list ap) override {
        if (id == DISPID_CAPTION_ || id == DISPID_TEXT_) {
            const char* t = va_arg(ap, const char*);
            InternalSetText(t ? t : "");
            return;
        }
        long v = va_arg(ap, long);
        switch (id) {
        case 1: SetFontNum(v); break;
        case 3: SetShadow(v); break;
        case DISPID_FORECOLOR_: SetForeColor((OLE_COLOR)v); break;
        case DISPID_BACKCOLOR_: SetBackColor((OLE_COLOR)v); break;
        default: if (bob_ole_trace()) fprintf(stderr, "[ole] REdtBt: unhandled setprop dispid %ld\n", (long)id); break;
        }
    }
    void getprop(DISPID id, void* pvRet) override {
        if (!pvRet) return;
        switch (id) {
        case 1: *(long*)pvRet = GetFontNum(); break;
        case 3: *(long*)pvRet = GetShadow(); break;
        default: if (bob_ole_trace()) fprintf(stderr, "[ole] REdtBt: unhandled getprop dispid %ld\n", (long)id); break;
        }
    }
};

OleHost* bob_make_redtbt(CWnd* parent) { HostREdtBt* h = new HostREdtBt(); h->boot(parent); return h; }

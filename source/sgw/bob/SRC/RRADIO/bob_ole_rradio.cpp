// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "../H/STDAFX.H"
#include "RRADIOC.H"
#include "../RLISTBOX/bob_ole_host.h"
#include <cstdarg>
#include <cstdio>
#include <cstring>

extern int g_bobListFontH;

struct HostRRadio : public CRRadioCtrl, public OleHost {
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
            "[ole] RRadio dlg=%d id=%d stream: FontNum=%ld Cols=%ld ColW=%ld\n",
            dlgId, ctrlId, (long)m_FontNum, (long)m_Cols, (long)m_ColumnWidth);
    }
    void draw(CDC* pdc, int w, int h) override {
        g_bobListFontH = pdc->m_bobTextH;
        CRect rc(0, 0, w, h);
        m_FirstSweep = TRUE;
        OnDraw(pdc, rc, rc);
        TEXTMETRIC tm; memset(&tm, 0, sizeof(tm)); pdc->GetTextMetrics(&tm);
        if (tm.tmHeight > 0 && m_ColumnWidth > 0) m_bobRowPitch = tm.tmHeight * m_ColumnWidth / 10 + 2;
        if (bob_ole_trace()) fprintf(stderr, "[ole] RRadio id=%d rowpitch=%d (tmHeight=%ld ColW=%ld)\n", ctrlId, m_bobRowPitch, (long)tm.tmHeight, (long)m_ColumnWidth);
    }
    int m_bobRowPitch = 0;
    int contentH() override { return (m_Cols <= 1 && m_bobRowPitch > 0) ? (int)m_list.GetCount() * m_bobRowPitch : -1; }
    int buttonCount() override { return (int)m_list.GetCount(); }
    int m_bobLastY = -1;
    int onClickXY(int , int localY) override { m_bobLastY = localY; return 0; }
    int rowPoint(int row, int* localY) override {
        if (m_Cols > 1 || m_bobRowPitch <= 0 || row < 0) return 0;
        *localY = row * m_bobRowPitch + m_bobRowPitch / 2;
        return 1;
    }
    int onButtonClick(int localX) override {
        int n = (int)m_list.GetCount();
        if (n <= 0 || sw <= 0) return -1;
        int idx = localX * n / sw;
        static int novert = -1; if (novert < 0) novert = getenv("BOB_NO_RADIO_VERTICAL") ? 1 : 0;
        if (!novert && m_Cols <= 1 && n > 1 && sh > 0 && m_bobLastY >= 0)
            idx = (m_bobRowPitch > 0) ? m_bobLastY / m_bobRowPitch : m_bobLastY * n / sh;
        if (idx < 0) idx = 0; if (idx >= n) idx = n - 1;
        SetCurrentSelection(idx);
        if (bob_ole_trace()) fprintf(stderr, "[ole]   RRadio button click localX=%d/%d -> idx=%d\n", localX, sw, idx);
        return idx;
    }
    void dispatch(DISPID id, VARTYPE, void* , va_list ap) override {
        switch (id) {
        case 5: { const char* t = va_arg(ap, const char*); AddButton(t ? t : "");
                  if (bob_ole_trace()) fprintf(stderr, "[ole]   RRadio AddButton \"%s\" (n=%d)\n",
                      t ? t : "", (int)m_list.GetCount()); } break;
        case 6: Clear(); break;
        default: if (bob_ole_trace()) fprintf(stderr, "[ole] RRadio: unhandled method dispid %ld\n", (long)id); break;
        }
    }
    void setprop(DISPID id, va_list ap) override {
        long v = va_arg(ap, long);
        switch (id) {
        case 1: SetFontNum(v); break;
        case 2: SetCols(v); break;
        case 3: SetCurrentSelection(v); break;
        case 4: SetColumnWidth(v); break;
        case DISPID_FORECOLOR_: SetForeColor((OLE_COLOR)v); break;
        default: if (bob_ole_trace()) fprintf(stderr, "[ole] RRadio: unhandled setprop dispid %ld\n", (long)id); break;
        }
    }
    void getprop(DISPID id, void* pvRet) override {
        if (!pvRet) return;
        switch (id) {
        case 1: *(long*)pvRet = GetFontNum(); break;
        case 2: *(long*)pvRet = GetCols(); break;
        case 3: *(long*)pvRet = GetCurrentSelection(); break;
        case 4: *(long*)pvRet = GetColumnWidth(); break;
        default: if (bob_ole_trace()) fprintf(stderr, "[ole] RRadio: unhandled getprop dispid %ld\n", (long)id); break;
        }
    }
};

OleHost* bob_make_rradio(CWnd* parent) { HostRRadio* h = new HostRRadio(); h->boot(parent); return h; }

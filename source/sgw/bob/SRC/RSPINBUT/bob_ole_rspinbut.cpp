// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "STDAFX.H"
#include "RSPINBTC.H"
#include "../RLISTBOX/bob_ole_host.h"
#include <cstdarg>
#include <cstdio>

extern int g_bobListFontH;

struct HostRSpinBut : public CRSpinButCtrl, public OleHost {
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
            "[ole] RSpinBut dlg=%d id=%d stream: FontNum=%ld\n", dlgId, ctrlId, (long)m_FontNum);
    }
    void GetClientRect(LPRECT r) const override {
        if (!r) return;
        r->left = r->top = 0;
        r->right  = sw > 0 ? sw : 16;
        r->bottom = sh > 0 ? sh : 16;
    }
    int onClickXY(int localX, int localY) override {
        long bi = m_index, bv = m_CurrentValue;
        OnLButtonDown(0, CPoint(localX, localY));
        if (bob_ole_trace())
            fprintf(stderr, "[ole] RSpinBut id=%d click local=(%d,%d) rect=%dx%d state=%d list=%d index %ld -> %ld (value %ld -> %ld)\n",
                    ctrlId, localX, localY, sw, sh, (int)m_SpinState, (int)m_list.GetCount(),
                    bi, (long)m_index, bv, (long)m_CurrentValue);
        return (m_index != bi) || (m_CurrentValue != bv);
    }
    void draw(CDC* pdc, int w, int h) override {
        g_bobListFontH = pdc->m_bobTextH;
        m_bDrawing = FALSE;
        CRect rc(0, 0, w, h);
        OnDraw(pdc, rc, rc);
        m_bDrawing = FALSE;
    }
    void dispatch(DISPID id, VARTYPE, void* pvRet, va_list ap) override {
        switch (id) {
        case 5: { const char* t = va_arg(ap, const char*); AddString(t ? t : ""); } break;
        case 6: { long i = va_arg(ap, long); DeleteString(i); } break;
        case 7: Clear(); break;
        case 8: { long mn = va_arg(ap, long), mx = va_arg(ap, long), c = va_arg(ap, long);
                  BOOL r = SetPriceOption(mn, mx, c); if (pvRet) *(BOOL*)pvRet = r; } break;
        case 9: { long mn = va_arg(ap, long), mx = va_arg(ap, long), c = va_arg(ap, long);
                  BOOL r = SetValueOption(mn, mx, c); if (pvRet) *(BOOL*)pvRet = r;
                  if (bob_ole_trace()) fprintf(stderr,
                      "[ole]   RSpinBut id=%d SetValueOption(%ld,%ld,%ld)\n", ctrlId, mn, mx, c); } break;
        case 10: { long b = va_arg(ap, long); SetPassWord((BOOL)b); } break;
        case 11: { long mn = va_arg(ap, long), mx = va_arg(ap, long), c = va_arg(ap, long);
                   BOOL r = SetSearchValueOption(mn, mx, c); if (pvRet) *(BOOL*)pvRet = r; } break;
        case 12: { long mn = va_arg(ap, long), mx = va_arg(ap, long), c = va_arg(ap, long);
                   BOOL r = SetPlayerNegPriceOption(mn, mx, c); if (pvRet) *(BOOL*)pvRet = r; } break;
        default: if (bob_ole_trace()) fprintf(stderr, "[ole] RSpinBut: unhandled method dispid %ld\n", (long)id); break;
        }
    }
    void setprop(DISPID id, va_list ap) override {
        long v = va_arg(ap, long);
        switch (id) {
        case 1: SetRepeatDelay(v); break;
        case 2: SetIndex(v); break;
        case 3: SetFontNum(v); break;
        case 4: SetCurrentValue(v); break;
        case DISPID_FORECOLOR_: SetForeColor((OLE_COLOR)v); break;
        case DISPID_BACKCOLOR_: SetBackColor((OLE_COLOR)v); break;
        default: if (bob_ole_trace()) fprintf(stderr, "[ole] RSpinBut: unhandled setprop dispid %ld\n", (long)id); break;
        }
    }
    void getprop(DISPID id, void* pvRet) override {
        if (!pvRet) return;
        switch (id) {
        case 1: *(long*)pvRet = GetRepeatDelay(); break;
        case 2: *(long*)pvRet = GetIndex(); break;
        case 3: *(long*)pvRet = GetFontNum(); break;
        case 4: *(long*)pvRet = GetCurrentValue(); break;
        default: if (bob_ole_trace()) fprintf(stderr, "[ole] RSpinBut: unhandled getprop dispid %ld\n", (long)id); break;
        }
    }
};

OleHost* bob_make_rspinbut(CWnd* parent) { HostRSpinBut* h = new HostRSpinBut(); h->boot(parent); return h; }

extern "C" int bob_spin_items(CWnd* wrapper, char* buf, int n)
{
    HostRSpinBut* h = dynamic_cast<HostRSpinBut*>(bob_ole_host_of(wrapper));
    if (!h) return -1;
    int c = h->m_list.GetCount(), at = 0;
    if (buf && n > 0) buf[0] = 0;
    for (int i = 0; i < c; i++) {
        const char* s = h->m_list.GetAt(h->m_list.FindIndex(i));
        if (!buf) continue;
        int k = snprintf(buf + at, at < n ? n - at : 0, "%s%s", i ? "\n" : "", s ? s : "");
        if (k > 0) at += k;
        if (at >= n) at = n - 1;
    }
    return c;
}

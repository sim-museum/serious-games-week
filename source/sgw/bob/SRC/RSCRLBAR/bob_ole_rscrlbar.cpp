// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "STDAFX.H"
#include "RSCRLBRC.H"
#include "../RLISTBOX/bob_ole_host.h"
#include <cstdarg>
#include <cstdio>
#include <cstdlib>

struct HostRScrlBar : public CRScrlBarCtrl, public OleHost {
    long bx = 0, by = 0, bw = 0, bh = 0;
    void boot(CWnd* ) {
        m_hWnd = (HWND)1;
        OnResetState();
    }
    void GetClientRect(LPRECT r) const override {
        if (!r) return;
        r->left = r->top = 0;
        r->right = bw > 0 ? bw : 16; r->bottom = bh > 0 ? bh : 16;
    }
    void draw(CDC* pdc, int w, int h) override {
        CRect rc(0, 0, w, h);
        OnDraw(pdc, rc, rc);
    }
    int clickAt(int lx, int ly) {
        long before = GetScrollPos();
        OnLButtonDown(0, CPoint(lx, ly));
        OnLButtonUp(0, CPoint(lx, ly));
        if (getenv("BOB_TRACE_SCROLL"))
            fprintf(stderr, "[scroll] click bar id=%d local(%d,%d) pos %ld -> %ld (min %ld max %ld page %ld)\n",
                    ctrlId, lx, ly, before, (long)GetScrollPos(), (long)GetMinValue(),
                    (long)GetMaxValue(), (long)GetPageSize());
        return (int)GetScrollPos();
    }
    void dispatch(DISPID id, VARTYPE, void* , va_list ap) override {
        if (id == 10) {
            long l = va_arg(ap, long), t = va_arg(ap, long), r = va_arg(ap, long), b = va_arg(ap, long);
            bx = l; by = t; bw = r - l; bh = b - t;
            Move(l, t, r, b);
            if (getenv("BOB_TRACE_SCROLL"))
                fprintf(stderr, "[scroll] Move bar id=%d -> (%ld,%ld)-(%ld,%ld)\n", ctrlId, l, t, r, b);
        }
    }
    void setprop(DISPID id, va_list ap) override {
        switch (id) {
        case 1: SetMinValue(va_arg(ap, long)); return;
        case 2: SetMaxValue(va_arg(ap, long)); return;
        case 3: SetStepSize(va_arg(ap, long)); return;
        case 4: SetHorzAlign(va_arg(ap, int)); return;
        case 5: SetParentPointer(va_arg(ap, long)); return;
        case 6: SetPageSize(va_arg(ap, long)); return;
        case 7: SetScrollPos(va_arg(ap, long)); return;
        case 8: SetUseMessagesInsteadOfEvents(va_arg(ap, int)); return;
        case 9: SetFileNumOffset(va_arg(ap, long)); return;
        }
    }
    void getprop(DISPID id, void* pvRet) override {
        if (!pvRet) return;
        switch (id) {
        case 1: *(long*)pvRet = GetMinValue(); return;
        case 2: *(long*)pvRet = GetMaxValue(); return;
        case 3: *(long*)pvRet = GetStepSize(); return;
        case 4: *(BOOL*)pvRet = GetHorzAlign(); return;
        case 5: *(long*)pvRet = GetParentPointer(); return;
        case 6: *(long*)pvRet = GetPageSize(); return;
        case 7: *(long*)pvRet = GetScrollPos(); return;
        case 8: *(BOOL*)pvRet = GetUseMessagesInsteadOfEvents(); return;
        case 9: *(long*)pvRet = GetFileNumOffset(); return;
        }
    }
};

OleHost* bob_make_rscrlbar(CWnd* parent) { HostRScrlBar* h = new HostRScrlBar(); h->boot(parent); return h; }

extern "C" int bob_scrlbar_rect(OleHost* h, int* x, int* y, int* w, int* hh) {
    HostRScrlBar* s = dynamic_cast<HostRScrlBar*>(h);
    if (!s || !s->visible || s->bw <= 0 || s->bh <= 0) return 0;
    *x = (int)s->bx; *y = (int)s->by; *w = (int)s->bw; *hh = (int)s->bh;
    return 1;
}
extern "C" void bob_scrlbar_set_parent(OleHost* h, CWnd* dlg) {
    HostRScrlBar* s = dynamic_cast<HostRScrlBar*>(h);
    if (s) s->m_pBobParent = dlg;
}
extern "C" int bob_scrlbar_click(OleHost* h, int lx, int ly) {
    HostRScrlBar* s = dynamic_cast<HostRScrlBar*>(h);
    return s ? s->clickAt(lx, ly) : 0;
}

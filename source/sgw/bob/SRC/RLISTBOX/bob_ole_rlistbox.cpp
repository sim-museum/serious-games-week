// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "STDAFX.H"
#include "../H/RSCRLBAR.H"
#include "RLISTBXC.H"
#include "bob_ole_host.h"
#include <cstdarg>
#include <cstdio>

extern int g_bobListFontH;

extern const GUID _tlid               = { 0x90b5eda5, 0x666f, 0x11d6, { 0xa1,0xf0,0x44,0x45,0x53,0x54,0,0 } };
extern const WORD _wVerMajor          = 1;
extern const WORD _wVerMinor          = 7;
#if defined(BOB_ONEDEF)
extern const GUID IID_DRListBox;
extern const GUID IID_DRListBoxEvents;
#else
extern const GUID IID_DRListBox       = { 0x90b5eda6, 0x666f, 0x11d6, { 0xa1,0xf0,0x44,0x45,0x53,0x54,0,0 } };
extern const GUID IID_DRListBoxEvents = { 0x90b5eda7, 0x666f, 0x11d6, { 0xa1,0xf0,0x44,0x45,0x53,0x54,0,0 } };
#endif

extern "C" void bob_gdi_setdibits_origin(int, int);
extern "C" void bob_gdi_get_setdibits_origin(int*, int*);
extern "C" void bob_gdi_setdibits_clip(int, int, int, int);
extern "C" void bob_gdi_get_setdibits_clip(int*, int*, int*, int*);
struct HostRListBox : public CRListBoxCtrl, public OleHost {
    int bagCols = 0;
    void boot(CWnd* parent) {
        m_pBobParent = parent;
        m_hWnd = (HWND)1;
        OnResetState();
        CPropExchange px; DoPropExchange(&px);
    }
    void applyDesignProps() override {
        const unsigned char* bp; int bn;
        if (bob_dlg_propbag(dlgId, ctrlId, &bp, &bn)) {
            CPropExchange px;
            if (px.Attach(bp, bn)) {
                HWND save = m_hWnd; m_hWnd = 0;
                Clear();
                DoPropExchange(&px);
                m_hWnd = save;
                bagCols = bob_dlg_columns(dlgId, ctrlId, NULL, NULL);
                if (bob_ole_trace()) fprintf(stderr,
                    "[ole] RListBox dlg=%d id=%d stream: cols=%d fore=%06lx back=%06lx FontNum=%ld\n",
                    dlgId, ctrlId, bagCols, (unsigned long)GetForeColor(),
                    (unsigned long)GetBackColor(), (long)m_FontNum);
                return;
            }
        }
        short w[9]; int a[9];
        int n = bob_dlg_columns(dlgId, ctrlId, w, a);
        if (n <= 0) return;
        Clear();
        for (int c = 0; c < n; c++) {
            HWND save = m_hWnd; m_hWnd = 0;
            if (a[c] >= 8) AddIconColumn(w[c]); else AddColumn(w[c]);
            m_hWnd = save;
            if (a[c] == 1) SetColumnRightAligned(c, TRUE);
        }
        bagCols = n;
        if (bob_ole_trace()) fprintf(stderr, "[ole] RListBox dlg=%d id=%d: %d bag columns (w0=%d)\n",
            dlgId, ctrlId, n, (int)w[0]);
    }
    void draw(CDC* pdc, int w, int h) override {
        g_bobListFontH = pdc->m_bobTextH;
        {
            static int ns = -1; if (ns < 0) ns = getenv("BOB_LISTCOL_NOSHRINK") ? 1 : 0;
            if (ns) { if (!bagCols && m_sizeList.GetCount() == 0) Shrink(); }
            else    { if (!bagCols) Shrink(); }
        }
        if (!getenv("BOB_NO_LBSCROLL") && (w != lbW || h != lbH)) { lbW = w; lbH = h; UpdateScrollBar(); }
        CRect rc(0, 0, w, h);
        OnDraw(pdc, rc, rc);
        if (!getenv("BOB_NO_LBSCROLL")) drawBars(pdc);
    }
    int lbW = -1, lbH = -1;
    void GetClientRect(LPRECT r) const override {
        if (!r) return;
        r->left = r->top = 0;
        r->right = lbW > 0 ? lbW : (sw > 0 ? sw : 100); r->bottom = lbH > 0 ? lbH : (sh > 0 ? sh : 100);
    }
    void drawBars(CDC* pdc) {
        CRScrlBar* bars[2] = { m_pVertScrollBar, m_pHorzScrollBar };
        for (int k = 0; k < 2; k++) {
            OleHost* sb = bob_ole_host_of((CWnd*)bars[k]); int x, y, bw, bh;
            if (!sb || !bob_scrlbar_rect(sb, &x, &y, &bw, &bh)) continue;
            bob_scrlbar_set_parent(sb, this);
            CDC dc = *pdc; dc.m_bobVpX = pdc->m_bobVpX + x; dc.m_bobVpY = pdc->m_bobVpY + y;
            int ox = 0, oy = 0, cl[4];
            bob_gdi_get_setdibits_origin(&ox, &oy);
            bob_gdi_get_setdibits_clip(&cl[0], &cl[1], &cl[2], &cl[3]);
            bob_gdi_setdibits_origin(dc.m_bobVpX, dc.m_bobVpY);
            bob_gdi_setdibits_clip(dc.m_bobVpX, dc.m_bobVpY, dc.m_bobVpX + bw, dc.m_bobVpY + bh);
            sb->draw(&dc, bw, bh);
            bob_gdi_setdibits_origin(ox, oy);
            bob_gdi_setdibits_clip(cl[0], cl[1], cl[2], cl[3]);
        }
    }
    int onScrollbarClick(int lx, int ly) override {
        if (getenv("BOB_NO_LBSCROLL")) return 0;
        CRScrlBar* bars[2] = { m_pVertScrollBar, m_pHorzScrollBar };
        for (int k = 0; k < 2; k++) {
            OleHost* sb = bob_ole_host_of((CWnd*)bars[k]); int x, y, bw, bh;
            if (!sb || !bob_scrlbar_rect(sb, &x, &y, &bw, &bh)) continue;
            if (lx < x || lx >= x + bw || ly < y || ly >= y + bh) continue;
            bob_scrlbar_set_parent(sb, this);
            int pos = bob_scrlbar_click(sb, lx - x, ly - y);
            if (k == 0) OnScrollVert(pos); else OnScrollHorz(pos);
            return 1;
        }
        return 0;
    }
    int clipsRows() override { return !getenv("BOB_NO_LBSCROLL") && m_vert > 0; }
    int rowAtY(int localY) override { return (int)(short)GetRowFromY(localY); }
    int contentH() override { return clipsRows() ? 0 : (int)GetListHeight(); }
    int colAtX(int localX) override { return (int)(short)GetColFromX(localX); }
    void ensureColumns(int col) {
        while ((int)m_list.GetCount() <= col) {
            HWND save = m_hWnd; m_hWnd = 0;
            AddColumn(100);
            m_hWnd = save;
        }
    }
    void dispatch(DISPID id, VARTYPE , void* pvRet, va_list ap) override {
        switch (id) {
        case 55: { short r = GetCount();                       if (pvRet) *(short*)pvRet = r; } break;
        case 56: { const char* t = va_arg(ap, const char*); int i = va_arg(ap, int); ensureColumns(i); AddString(t ? t : "", (short)i);
                   if (bob_ole_trace()) fprintf(stderr, "[ole]   AddString[col %d] \"%s\"  (cols=%d, rows=%d)\n", i, t?t:"", m_list.GetCount(), (int)GetCount()); } break;
        case 57: { int r = va_arg(ap, int); int c = va_arg(ap, int); DeleteString((short)r, (short)c); } break;
        case 58: Clear(); bagCols = 0; break;
        case 59: { long w = va_arg(ap, long); AddColumn(w); } break;
        case 60: { int i = va_arg(ap, int); long w = va_arg(ap, long); SetColumnWidth((short)i, w); } break;
        case 61: { long p = va_arg(ap, long); AddPlayerNum(p); } break;
        case 62: { int r = va_arg(ap, int); long v = DeletePlayerNum((short)r);   if (pvRet) *(long*)pvRet = v; } break;
        case 63: { long p = va_arg(ap, long); int r = va_arg(ap, int); long v = ReplacePlayerNum(p,(short)r); if (pvRet) *(long*)pvRet = v; } break;
        case 64: { const char* t = va_arg(ap, const char*); int r = va_arg(ap, int); int c = va_arg(ap, int); ReplaceString(t ? t : "", (short)r, (short)c); } break;
        case 65: { int r = va_arg(ap, int); int c = va_arg(ap, int); long v = GetString((short)r,(short)c); if (pvRet) *(long*)pvRet = v; } break;
        case 66: { int r = va_arg(ap, int); long v = GetPlayerNum((short)r);       if (pvRet) *(long*)pvRet = v; } break;
        case 67: { long y = va_arg(ap, long); short v = GetRowFromY(y);            if (pvRet) *(short*)pvRet = v; } break;
        case 68: UpdateScrollBar(); break;
        case 69: { long v = GetListHeight();                   if (pvRet) *(long*)pvRet = v; } break;
        case 70: ResizeToFit(); break;
        case 71: { long c = va_arg(ap, long); long v = GetColumnWidth(c);          if (pvRet) *(long*)pvRet = v; } break;
        case 72: { long n = va_arg(ap, long); SetNumberOfRows(n); } break;
        case 73: { long r = va_arg(ap, long); InsertRow(r); } break;
        case 74: { long r = va_arg(ap, long); DeleteRow(r); } break;
        case 75: Shrink(); break;
        case 76: { BOOL v = SelectRecentlyFired();             if (pvRet) *(BOOL*)pvRet = v; } break;
        case 77: { long w = va_arg(ap, long); AddIconColumn(w); } break;
        case 78: { long f = va_arg(ap, long); int i = va_arg(ap, int); AddIcon(f,(short)i); } break;
        case 79: { int c = va_arg(ap, int); SetHorizontalOption((short)c); } break;
        case 80: { long x = va_arg(ap, long); short v = GetColFromX(x);            if (pvRet) *(short*)pvRet = v; } break;
        case 81: { long r = va_arg(ap, long); long c = va_arg(ap, long); long v = GetRowColPlayerNum(r,c); if (pvRet) *(long*)pvRet = v; } break;
        case 82: { long i = va_arg(ap, long); int b = va_arg(ap, int); SetColumnRightAligned(i,(BOOL)b); } break;
        case 83: { long r = va_arg(ap, long); long c = va_arg(ap, long); SetRowColour(r,c); } break;
        case 84: { long f = va_arg(ap, long); int r = va_arg(ap, int); int c = va_arg(ap, int); SetIcon(f,(short)r,(short)c); } break;
        default: if (bob_ole_trace()) fprintf(stderr, "[ole] RListBox: unhandled method dispid %ld\n", (long)id); break;
        }
    }
    void setprop(DISPID id, va_list ap) override {
        long v = va_arg(ap, long);
        switch (id) {
        case 1:  SetIsStripey((BOOL)v); break;
        case 2:  SetStripeColor((OLE_COLOR)v); break;
        case 3:  SetSelectColor((OLE_COLOR)v); break;
        case 4:  SetLines((BOOL)v); break;
        case 5:  SetLineColor((OLE_COLOR)v); break;
        case 6:  SetDarkStripeColor((OLE_COLOR)v); break;
        case 7:  SetDarkBackColor((OLE_COLOR)v); break;
        case 8:  SetLockLeftColumn((BOOL)v); break;
        case 9:  SetLockTopRow((BOOL)v); break;
        case 10: SetLockColor((OLE_COLOR)v); break;
        case 11: SetDragAndDrop((BOOL)v); break;
        case 12: SetFontNum(v); break;
        case 13: SetBlackboard((BOOL)v); break;
        case 14: SetFontNum2(v); break;
        case 15: SetLines2((BOOL)v); break;
        case 16: SetHeaderColor((OLE_COLOR)v); break;
        case 17: SetSelectWholeRows((BOOL)v); break;
        case 18: SetFontPtr(v); break;
        case 19: SetParentPointer(v); break;
        case 20: SetHilightRow(v); break;
        case 21: SetHilightCol(v); break;
        case 22: SetBorder((BOOL)v); break;
        case 23: SetCentred((BOOL)v); break;
        case 24: SetHorzSeperation(v); break;
        case 25: SetVertSeperation(v); break;
        case 26: SetToggleResizableColumns((BOOL)v); break;
        case 27: SetScrlBarOffset((short)v); break;
        case DISPID_FORECOLOR_: SetForeColor((OLE_COLOR)v); break;
        case DISPID_BACKCOLOR_: SetBackColor((OLE_COLOR)v); break;
        default: if (bob_ole_trace()) fprintf(stderr, "[ole] RListBox: unhandled setprop dispid %ld\n", (long)id); break;
        }
    }
    void getprop(DISPID id, void* pvRet) override {
        if (!pvRet) return;
        switch (id) {
        case 1:  *(BOOL*)pvRet = GetIsStripey(); break;
        case 12: *(long*)pvRet = GetFontNum(); break;
        case 14: *(long*)pvRet = GetFontNum2(); break;
        case 18: *(long*)pvRet = GetFontPtr(); break;
        case 19: *(long*)pvRet = GetParentPointer(); break;
        case 20: *(long*)pvRet = GetHilightRow(); break;
        case 21: *(long*)pvRet = GetHilightCol(); break;
        case 22: *(BOOL*)pvRet = GetBorder(); break;
        case DISPID_FORECOLOR_: *(OLE_COLOR*)pvRet = GetForeColor(); break;
        case DISPID_BACKCOLOR_: *(OLE_COLOR*)pvRet = GetBackColor(); break;
        default: if (bob_ole_trace()) fprintf(stderr, "[ole] RListBox: unhandled getprop dispid %ld\n", (long)id); break;
        }
    }
};

OleHost* bob_make_rlistbox(CWnd* parent) { HostRListBox* h = new HostRListBox(); h->boot(parent); return h; }

extern "C" int bob_list_cols(CWnd* wrapper)
{
    HostRListBox* h = dynamic_cast<HostRListBox*>(bob_ole_host_of(wrapper));
    return h ? h->m_list.GetCount() : -1;
}
extern "C" int bob_list_rows(CWnd* wrapper, int col)
{
    HostRListBox* h = dynamic_cast<HostRListBox*>(bob_ole_host_of(wrapper));
    if (!h || col < 0 || col >= h->m_list.GetCount()) return 0;
    CList<char*,char*>* c = h->m_list.GetAt(h->m_list.FindIndex(col));
    return c ? c->GetCount() : 0;
}
extern "C" int bob_list_cell(CWnd* wrapper, int row, int col, char* buf, int n)
{
    if (buf && n > 0) buf[0] = 0;
    HostRListBox* h = dynamic_cast<HostRListBox*>(bob_ole_host_of(wrapper));
    if (!h || !buf || n <= 0 || col < 0 || col >= h->m_list.GetCount()) return 0;
    CList<char*,char*>* c = h->m_list.GetAt(h->m_list.FindIndex(col));
    if (!c || row < 0 || row >= c->GetCount()) return 0;
    const char* s = c->GetAt(c->FindIndex(row));
    snprintf(buf, n, "%s", s ? s : "");
    return 1;
}

// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "STDAFX.H"
#include "RBUTTON.H"
#include "RBUTTONC.H"
#include "../RLISTBOX/bob_ole_host.h"
#include <cstdarg>
#include <cstdio>

extern int g_bobListFontH;
extern "C" int bob_icon_pagenum(const char* name);

extern const GUID IID_DRButton       = { 0x78918644, 0xa917, 0x11d6, { 0xa1,0xf0,0x44,0x45,0x53,0x54,0,0 } };
extern const GUID IID_DRButtonEvents = { 0x78918645, 0xa917, 0x11d6, { 0xa1,0xf0,0x44,0x45,0x53,0x54,0,0 } };

struct HostRButton : public CRButtonCtrl, public OleHost {
    const char* bobText() { return (LPCTSTR)m_string; }
    void boot(CWnd* parent) {
        m_pBobParent = parent;
        m_hWnd = (HWND)1;
        OnResetState();
        CPropExchange px; DoPropExchange(&px);
    }
    void applyDesignProps() override {
        const unsigned char* bp; int bn; int streamed = 0;
        if (bob_dlg_propbag(dlgId, ctrlId, &bp, &bn)) {
            CPropExchange px;
            if (px.Attach(bp, bn)) {
                long saveN = m_NormalFileNum, saveP = m_PressedFileNum;
                HWND save = m_hWnd; m_hWnd = 0;
                DoPropExchange(&px);
                m_hWnd = save;
                long persistedN = m_NormalFileNum;
                m_NormalFileNum = saveN; m_PressedFileNum = saveP;
                if (dlgId == 1084 && persistedN >= 0x10000 && !getenv("BOB_NO_TOTE_ICON"))
                    m_NormalFileNum = persistedN;
                streamed = 1;
                if (bob_ole_trace()) fprintf(stderr,
                    "[ole] RButton dlg=%d id=%d stream: align=%d ResNum=%ld FontNum=%ld\n",
                    dlgId, ctrlId, m_alignment, (long)GetResourceNumber(), (long)GetFontNum());
            }
        }
        static const struct { int dlg; int id; const char* icon; } kBtnIcon[] = {
            {826,1807,"ICON_WEATHER"},{826,1827,"ICON_BASES"},{826,1829,"ICON_SQUADRONS"},{826,1832,"ICON_PILOTS"},
            {826,1835,"ICON_ASSETS"},{826,1837,"ICON_REVIEW"},{826,1841,"ICON_MISSIONS"},{826,1844,"ICON_AIRCRAFT"},
            {826,1848,"ICON_HOSTILES"},{942,1001,"ICON_THUMB"},{942,1003,"ICON_SAVE"},{942,1004,"ICON_ZOOM"},
            {942,1005,"ICON_ZOOM"},{942,1006,"ICON_MAPFILTERS"},{942,1007,"ICON_DIRECTIVES"},{942,1055,"ICON_REPLAY"},
            {960,1836,"ICON_FFCTRL"},{960,1838,"ICON_PAUSE"},{960,1842,"ICON_PLAY"},{960,1845,"ICON_FFORWARD"},
            {823,1003,"ICON_CROSS"},
        };
        int forced = 0;
        if (getenv("BOB_TRACE_BTNART")) {
            static int seen[256][2]; static int nseen = 0; int dup = 0;
            for (int i = 0; i < nseen; i++) if (seen[i][0]==dlgId && seen[i][1]==ctrlId) { dup=1; break; }
            if (!dup && nseen < 256) { seen[nseen][0]=dlgId; seen[nseen][1]=ctrlId; nseen++;
                fprintf(stderr, "[btnall] dlg=%d ctrl=%d\n", dlgId, ctrlId); fflush(stderr); }
        }
        for (unsigned k = 0; k < sizeof kBtnIcon/sizeof kBtnIcon[0]; k++)
            if (kBtnIcon[k].id == ctrlId &&
                (kBtnIcon[k].dlg == dlgId || getenv("BOB_BTNICON_ANYDLG"))) {
                int pv = bob_icon_pagenum(kBtnIcon[k].icon);
                if (getenv("BOB_TRACE_BTNART"))
                    fprintf(stderr, "[btnart] dlg=%d ctrl=%d -> %s = 0x%x%s\n",
                            dlgId, ctrlId, kBtnIcon[k].icon, pv, pv ? "" : "  <-- NOT IN THE SHEET"),
                    fflush(stderr);
                if (pv) { SetNormalFileNum(pv); forced = 1; } break; }
        char art[48]; int got = bob_dlg_artname(dlgId, ctrlId, art, sizeof art);
        if (!forced && got && art[0]) {
            const char* icn = strncmp(art, "FIL_", 4) == 0 ? art + 4 : art;
            int pv = (strncmp(icn, "ICON_", 5) == 0) ? bob_icon_pagenum(icn) : 0;
            if (pv) SetNormalFileNum(pv);
            else    SetNormalFileNumString(art);
        }
        if (bob_ole_trace()) fprintf(stderr, "[ole] RButton dlg=%d id=%d art=%s -> NormalFileNum=0x%lx\n",
            dlgId, ctrlId, got?art:"(none)", (long)GetNormalFileNum());
        unsigned rn;
        if (!streamed && GetNormalFileNum() == 0 && bob_dlg_resnum(dlgId, ctrlId, &rn)
            && (rn >> 24) <= 3 && (rn & 0xffffff) < 0x10000) {
            m_alignment = (int)(rn >> 24);
            if (bob_ole_trace()) fprintf(stderr, "[ole] RButton dlg=%d id=%d bag alignment=%d\n",
                dlgId, ctrlId, m_alignment);
        }
    }
    void draw(CDC* pdc, int w, int h) override {
        g_bobListFontH = pdc->m_bobTextH;
        CRect rc(0, 0, w, h);
        m_FirstSweep = TRUE;
        m_bDrawing = FALSE;
        if (dlgId == 1084 && getenv("BOB_TRACE_TOTE")) {
            static int n = 0;
            if (n++ < 40) fprintf(stderr, "[tote] draw ctrl=%d file=0x%lx at (%d,%d) %dx%d\n",
                ctrlId, (long)m_NormalFileNum, pdc->m_bobVpX, pdc->m_bobVpY, w, h);
        }
        OnDraw(pdc, rc, rc);
    }
    int onClick() override { return 1; }
    void dispatch(DISPID id, VARTYPE, void*, va_list) override {
        if (bob_ole_trace()) fprintf(stderr, "[ole] RButton: unhandled method dispid %ld\n", (long)id);
    }
    void setprop(DISPID id, va_list ap) override {
        switch (id) {
        case 0x8:  { const char* t = va_arg(ap, const char*); SetString(t ? t : ""); return; }
        case 0xc:  { const char* t = va_arg(ap, const char*); SetNormalFileNumString(t ? t : ""); return; }
        case 0xd:  { const char* t = va_arg(ap, const char*); SetPressedFileNumString(t ? t : ""); return; }
        case 0x15: { const char* t = va_arg(ap, const char*); SetHintString(t ? t : ""); return; }
        case DISPID_CAPTION_: { const char* t = va_arg(ap, const char*); InternalSetText(t ? t : ""); return; }
        default: break;
        }
        long v = va_arg(ap, long);
        switch (id) {
        case 0x1:  m_updateCaption = (BOOL)v; break;
        case 0x2:  SetMovesParent((BOOL)v); break;
        case 0x3:  SetFontNum(v); break;
        case 0x4:  SetCloseButton((BOOL)v); break;
        case 0x5:  SetTickButton((BOOL)v); break;
        case 0x6:  SetShowShadow((BOOL)v); break;
        case 0x7:  SetShadowColor((unsigned long)v); break;
        case 0x9:  SetResourceNumber(v); break;
        case 0xa:  SetNormalFileNum(v); break;
        case 0xb:  SetPressedFileNum(v); break;
        case 0xe:  SetPressed((BOOL)v); break;
        case 0xf:  SetDisabled((BOOL)v); break;
        case 0x12: SetTransparency((BOOL)v); break;
        case 0x13: SetTransparentBitMap(v); break;
        case 0x14: SetHelpButton((BOOL)v); break;
        case DISPID_FORECOLOR_: SetForeColor((OLE_COLOR)v); break;
        case DISPID_BACKCOLOR_: SetBackColor((OLE_COLOR)v); break;
        default: if (bob_ole_trace()) fprintf(stderr, "[ole] RButton: unhandled setprop dispid %ld\n", (long)id); break;
        }
    }
    void getprop(DISPID id, void* pvRet) override {
        if (!pvRet) return;
        switch (id) {
        case 0x3:  *(long*)pvRet = GetFontNum(); break;
        case 0x9:  *(long*)pvRet = GetResourceNumber(); break;
        case 0xa:  *(long*)pvRet = GetNormalFileNum(); break;
        case 0xb:  *(long*)pvRet = GetPressedFileNum(); break;
        case 0xe:  *(BOOL*)pvRet = GetPressed(); break;
        case 0xf:  *(BOOL*)pvRet = GetDisabled(); break;
        default: if (bob_ole_trace()) fprintf(stderr, "[ole] RButton: unhandled getprop dispid %ld\n", (long)id); break;
        }
    }
};

extern "C" int bob_button_text(CWnd* wrapper, char* buf, int n)
{
    HostRButton* h = dynamic_cast<HostRButton*>(bob_ole_host_of(wrapper));
    if (!h || !buf || n <= 0) return -1;
    snprintf(buf, n, "%s", h->bobText());
    return 1;
}
OleHost* bob_make_rbutton(CWnd* parent) { HostRButton* h = new HostRButton(); h->boot(parent); return h; }

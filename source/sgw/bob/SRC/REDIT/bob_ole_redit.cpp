// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "STDAFX.H"
#include "REDITCTL.H"
#include "../RLISTBOX/bob_ole_host.h"
#include <cstdarg>
#include <cstdio>
#include <cstdlib>
#include <string>

extern int g_bobListFontH;

extern const GUID IID_DREdit       = { 0x499e2be4, 0xac32, 0x11d6, { 0xa1,0xf0,0x44,0x45,0x53,0x54,0,0 } };
extern const GUID IID_DREditEvents = { 0x499e2be5, 0xac32, 0x11d6, { 0xa1,0xf0,0x44,0x45,0x53,0x54,0,0 } };

struct HostREdit : public CREditCtrl, public OleHost {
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
            "[ole] REdit dlg=%d id=%d stream: FontNum=%ld enabled=%d\n",
            dlgId, ctrlId, (long)m_FontNum, (int)GetEnabled());
    }
    void draw(CDC* pdc, int w, int h) override {
        g_bobListFontH = pdc->m_bobTextH;
        CRect rc(0, 0, w, h);
        m_FirstSweep = TRUE;
        OnDraw(pdc, rc, rc);
    }
    int wantsKeys() override { return 1; }
    void onFocus() override { if (GetEnabled()) OnSetFocus(0); }

    int onKey(int ch, int isText) override {
        if (!GetEnabled()) return 0;
        if (isText) {
            if (ch < 32 || (ch > 126 && ch < 0xA0) || ch > 0xFF) return 0;
            OnKeyDown((UINT)(ch >= 'a' && ch <= 'z' ? ch - 32 : ch), 1, 0);
            if (!currentword) {
                fprintf(stderr, "[ole] REdit id=%d: no currentword after OnKeyDown, key dropped\n", ctrlId);
                return 0;
            }
            OnChar((UINT)ch, 1, 0);
            return 1;
        }
        OnKeyDown((UINT)ch, 1, 0);
        return (ch == 13) ? 2 : 1;
    }
    std::string captionText() {
        std::string t; BSTR b = GetCaption();
        if (b) { for (const wchar_t* p = (const wchar_t*)b; *p; p++) t += (char)*p; free(b); }
        return t;
    }
    const char* keyText() override { m_bobKeyText = captionText(); return m_bobKeyText.c_str(); }
    std::string m_bobKeyText;
    void dispatch(DISPID id, VARTYPE, void*, va_list) override {
        if (bob_ole_trace()) fprintf(stderr, "[ole] REdit: unhandled method dispid %ld\n", (long)id);
    }
    void setprop(DISPID id, va_list ap) override {
        if (id == 3 || id == DISPID_CAPTION_ || id == DISPID_TEXT_) {
            const char* t = va_arg(ap, const char*);
            SetCaption(t ? t : "");
            return;
        }
        long v = va_arg(ap, long);
        switch (id) {
        case 1: SetFontNum(v); break;
        case 2: SetShadow(v); break;
        case DISPID_FORECOLOR_: SetForeColor((OLE_COLOR)v); break;
        case DISPID_BACKCOLOR_: SetBackColor((OLE_COLOR)v); break;
        case DISPID_ENABLED_:   SetEnabled((BOOL)v); break;
        default: if (bob_ole_trace()) fprintf(stderr, "[ole] REdit: unhandled setprop dispid %ld\n", (long)id); break;
        }
    }
    void getprop(DISPID id, void* pvRet) override {
        if (!pvRet) return;
        switch (id) {
        case 1: *(long*)pvRet = GetFontNum(); break;
        case 2: *(long*)pvRet = GetShadow(); break;
        case 3: case DISPID_CAPTION_: case DISPID_TEXT_:
            if (!getenv("BOB_NO_EDIT_GETCAPTION")) *(CString*)pvRet = captionText().c_str();
            break;
        default: if (bob_ole_trace()) fprintf(stderr, "[ole] REdit: unhandled getprop dispid %ld\n", (long)id); break;
        }
    }
};

OleHost* bob_make_redit(CWnd* parent) { HostREdit* h = new HostREdit(); h->boot(parent); return h; }

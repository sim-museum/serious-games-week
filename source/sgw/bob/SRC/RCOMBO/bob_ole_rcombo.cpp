// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#include "STDAFX.H"
#include "../H/RLISTBOX.H"
#include "RCOMBO.H"
#include "UIICONS.H"
#include "RCOMBOC.H"
#include "FILEMAN.H"
#include "../RLISTBOX/bob_ole_host.h"
#include <cstdarg>
#include <cstdio>
#include <fcntl.h>
#include <unistd.h>

extern int g_bobListFontH;

extern const GUID IID_DRCombo       = { 0x737cb0ca, 0xb42b, 0x11d6, { 0xa1,0xf0,0x44,0x45,0x53,0x54,0,0 } };
extern const GUID IID_DRComboEvents = { 0x737cb0cb, 0xb42b, 0x11d6, { 0xa1,0xf0,0x44,0x45,0x53,0x54,0,0 } };

struct HostRCombo : public CRComboCtrl, public OleHost {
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
            "[ole] RCombo dlg=%d id=%d stream: FontNum=%ld ListboxLength=%ld Style=%ld\n",
            dlgId, ctrlId, (long)m_FontNum, (long)m_ListboxLength, (long)m_Style);
    }
    void draw(CDC* pdc, int w, int h) override {
        g_bobListFontH = pdc->m_bobTextH;
        CRect rc(0, 0, w, h);
        m_FirstSweep = TRUE;
        OnDraw(pdc, rc, rc);
    }
    int curIndex() override { return (int)GetIndex(); }

    int onClick() override {
        int n = m_list.GetCount();
        if (n <= 1) return 0;
        long cur = GetIndex();
        long nxt = (cur + 1) % n;
        SetIndex((int)nxt);
        if (bob_ole_trace()) fprintf(stderr, "[ole]   RCombo cycle index %ld -> %ld (of %d)\n", cur, nxt, n);
        return 1;
    }
    void dispatch(DISPID id, VARTYPE , void* pvRet, va_list ap) override {
        switch (id) {
        case 9:  { const char* t = va_arg(ap, const char*); AddString(t ? t : "");
                   if (bob_ole_trace()) fprintf(stderr, "[ole]   Combo AddString \"%s\" (n=%d)\n", t?t:"", m_list.GetCount()); } break;
        case 10: { long v = GetListbox(); if (pvRet) *(long*)pvRet = v; } break;
        case 11: { long r = va_arg(ap, long); int n = m_list.GetCount();
                   if (r < 0 || r >= n) {
                       if (bob_ole_trace()) fprintf(stderr, "[ole]   Combo SetIndex(%ld) OUT OF RANGE (count=%d) -- skipped\n", r, n);
                   } else SetIndex(r); } break;
        case 12: { long v = GetIndex();   if (pvRet) *(long*)pvRet = v; } break;
        case 13: Clear(); break;
        case 14: { long i = va_arg(ap, long); DeleteString(i); } break;
        default: if (bob_ole_trace()) fprintf(stderr, "[ole] RCombo: unhandled method dispid %ld\n", (long)id); break;
        }
    }
    void setprop(DISPID id, va_list ap) override {
        if (id == DISPID_CAPTION_ || id == DISPID_TEXT_) {
            const char* t = va_arg(ap, const char*); InternalSetText(t ? t : ""); return;
        }
        long v = va_arg(ap, long);
        switch (id) {
        case 1: SetFontNum(v); break;
        case 2: SetListboxLength(v); break;
        case 3: SetCircularStyle((BOOL)v); break;
        case 4: SetShadowColor((OLE_COLOR)v); break;
        case 5: SetEndFileNum(v); break;
        case 6: SetFileNumMain(v); break;
        case 7: SetStyle(v); break;
        case 8: SetNewJimVar(v); break;
        case DISPID_FORECOLOR_: SetForeColor((OLE_COLOR)v); break;
        case DISPID_BACKCOLOR_: SetBackColor((OLE_COLOR)v); break;
        case DISPID_ENABLED_:   SetEnabled((BOOL)v); break;
        default: if (bob_ole_trace()) fprintf(stderr, "[ole] RCombo: unhandled setprop dispid %ld\n", (long)id); break;
        }
    }
    void getprop(DISPID id, void* pvRet) override {
        if (!pvRet) return;
        switch (id) {
        case 1: *(long*)pvRet = GetFontNum(); break;
        case 2: *(long*)pvRet = GetListboxLength(); break;
        case 3: *(BOOL*)pvRet = GetCircularStyle(); break;
        case 7: *(long*)pvRet = GetStyle(); break;
        case DISPID_FORECOLOR_: *(OLE_COLOR*)pvRet = GetForeColor(); break;
        default: if (bob_ole_trace()) fprintf(stderr, "[ole] RCombo: unhandled getprop dispid %ld\n", (long)id); break;
        }
    }
};

OleHost* bob_make_rcombo(CWnd* parent) { HostRCombo* h = new HostRCombo(); h->boot(parent); return h; }

extern "C" int bob_combo_items(CWnd* wrapper, char* buf, int n)
{
    HostRCombo* h = dynamic_cast<HostRCombo*>(bob_ole_host_of(wrapper));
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
static fileblock* s_lastfb = NULL;
extern "C" void* bob_dlg_getfile(int filenum) {
    if (filenum >= 0x10000) {
        static IconDescUI s_axicon;
        s_axicon = IconsUI(filenum);
        return (void*)&s_axicon;
    }
    if (filenum > 0x6600 && filenum < 0x7200) {
        delete s_lastfb; s_lastfb = new fileblock((FileNum)filenum);
        void* d = getdata(*s_lastfb);
        static int t=0; if(bob_ole_trace()&&t<40){t++; unsigned char* b=(unsigned char*)d;
            int bm = d && b[0]=='B' && b[1]=='M';
            fprintf(stderr,"[ole] getfile 0x%x -> %p %s%s",filenum,d, bm?"BM":"(notBM)", bm?"":"\n");
            if (bm) fprintf(stderr," %dx%d %dbpp\n", *(int*)(b+18), *(int*)(b+22), *(short*)(b+28));}
        { const char* da = getenv("BOB_DUMP_ART");
          if (da && d && (int)strtol(da,0,0) == filenum) {
              unsigned char* b=(unsigned char*)d;
              unsigned sz = *(unsigned*)(b+2);
              char pth[256]; snprintf(pth,sizeof pth,"/tmp/art_%x.bmp",filenum);
              int fd = open(pth, O_WRONLY|O_CREAT|O_TRUNC, 0644);
              if (fd >= 0) { ssize_t wr = write(fd, b, sz); close(fd);
                  fprintf(stderr,"[ole] dumped art 0x%x (%u of %u bytes) -> %s\n",
                          filenum,(unsigned)wr,sz,pth);} } }
        return d;
    }
    return NULL;
}
extern "C" void bob_dlg_releasefile(void) { delete s_lastfb; s_lastfb = NULL; }

extern CFont* g_AllFonts[14][4];
extern "C" void* bob_dlg_getfont(int fontnum) {
    if (fontnum < 0) fontnum = -fontnum;
    if (fontnum >= 14) fontnum = 0;
    CFont* f = g_AllFonts[fontnum][3];
    int rung = 3;
    if (!f) { f = g_AllFonts[fontnum][0]; rung = 0; }
    if (getenv("BOB_TRACE_FONTSEL")) {
        static int seen[14*2]; int k = fontnum*2 + (rung?1:0);
        if (k >= 0 && k < 28 && !seen[k]) {
            seen[k] = 1;
            fprintf(stderr, "[fontsel] fontnum=%d -> rung [%d]  (have [0]=%d [1]=%d [2]=%d [3]=%d)  h=%d\n",
                    fontnum, rung,
                    g_AllFonts[fontnum][0] ? 1 : 0, g_AllFonts[fontnum][1] ? 1 : 0,
                    g_AllFonts[fontnum][2] ? 1 : 0, g_AllFonts[fontnum][3] ? 1 : 0,
                    f ? f->m_height : -1);
            fflush(stderr);
        }
    }
    return (void*)f;
}

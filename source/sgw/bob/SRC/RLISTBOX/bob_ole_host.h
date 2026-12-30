// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#ifndef BOB_OLE_HOST_H
#define BOB_OLE_HOST_H
#include <cstdarg>

struct OleHost {
    int         ctrlId = 0;
    int         dlgId  = 0;
    class CWnd* parentDlg = NULL;
    int         sx=0, sy=0, sw=0, sh=0;
    int         hitH = 0;
    const char* hostKind = "";
    int         visible = 1;
    int         mvSet = 0, mvX = 0, mvY = 0, mvW = 0, mvH = 0;
    virtual int liveGeometry() { return 0; }
    virtual int isTabStrip() { return 0; }
    virtual int tabStripHeight(int ) { return 0; }
    virtual ~OleHost() {}
    virtual void dispatch(DISPID id, VARTYPE vtRet, void* pvRet, va_list ap) = 0;
    virtual void setprop(DISPID id, va_list ap) = 0;
    virtual void getprop(DISPID id, void* pvRet) = 0;
    virtual void draw(class CDC* pdc, int w, int h) = 0;
    virtual void applyDesignProps() {}
    virtual int  wantsKeys() { return 0; }
    virtual int  onKey(int , int ) { return 0; }
    virtual const char* keyText() { return 0; }
    virtual void onFocus() {}
    virtual int  onClick() { return 0; }
    virtual int  onClickXY(int , int ) { return 0; }
    virtual int  onScrollbarClick(int , int ) { return 0; }
    virtual int  clipsRows() { return 0; }
    virtual int  rowPoint(int , int* ) { return 0; }
    virtual int  curIndex() { return -1; }
    virtual int  rowAtY(int ) { return -1; }
    virtual int  contentH() { return -1; }
    virtual int  colAtX(int ) { return 0; }
    virtual int  buttonCount() { return 0; }
    virtual int  onButtonClick(int ) { return -1; }
};

extern "C" int bob_dlg_caption(int dlgId, int ctrlId, char* out, int outsz);
extern "C" int bob_dlg_artname(int dlgId, int ctrlId, char* out, int outsz);
extern "C" int bob_dlg_resnum(int dlgId, int ctrlId, unsigned* rn);
extern "C" int bob_dlg_columns(int dlgId, int ctrlId, short w[9], int a[9]);
extern "C" int bob_dlg_propbag(int dlgId, int ctrlId, const unsigned char** p, int* n);
extern "C" int bob_dlg_kind(int dlgId, int ctrlId);

OleHost* bob_make_rlistbox(class CWnd* parent);
OleHost* bob_make_rcombo(class CWnd* parent);
OleHost* bob_make_rstatic(class CWnd* parent);
OleHost* bob_make_rbutton(class CWnd* parent);
OleHost* bob_make_redit(class CWnd* parent);
OleHost* bob_make_rradio(class CWnd* parent);
OleHost* bob_make_redtbt(class CWnd* parent);
OleHost* bob_make_rscrlbar(class CWnd* parent);
extern "C" OleHost* bob_ole_host_of(class CWnd* wrapper);
extern "C" int bob_scrlbar_rect(OleHost* h, int* x, int* y, int* w, int* hh);
extern "C" int bob_scrlbar_click(OleHost* h, int lx, int ly);
extern "C" void bob_scrlbar_set_parent(OleHost* h, class CWnd* dlg);
OleHost* bob_make_rspinbut(class CWnd* parent);
OleHost* bob_make_rtabs(class CWnd* parent);

bool bob_ole_trace();

enum { DISPID_FORECOLOR_ = -512, DISPID_BACKCOLOR_ = -501, DISPID_ENABLED_ = -514,
       DISPID_CAPTION_ = -518, DISPID_TEXT_ = -517 };

#endif

// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#pragma pack(push)
#pragma pack()
#ifndef FF_STUB_afxcmn_h
#define FF_STUB_afxcmn_h

#ifndef BOB_AFXCMN_STUBS
#define BOB_AFXCMN_STUBS
class CSpinButtonCtrl : public CWnd {
public:
    int  SetPos(int n) { return n; }
    int  GetPos() const { return 0; }
    DWORD SetRange(short, short) { return 0; }
    DWORD SetRange32(int, int) { return 0; }
    CWnd* SetBuddy(CWnd*) { return NULL; }
};
class CProgressCtrl : public CWnd {
public:
    void SetRange(short, short) {}
    int  SetPos(int n) { return n; }
    int  StepIt() { return 0; }
};
class CSliderCtrl : public CWnd {
public:
    void SetRange(int, int, BOOL = FALSE) {}
    void SetPos(int) {}
    int  GetPos() const { return 0; }
};
class CToolTipCtrl : public CWnd {
public:
    BOOL Create(CWnd*, DWORD = 0) { return TRUE; }
    BOOL AddTool(CWnd*, LPCSTR, LPCRECT = NULL, UINT = 0) { return TRUE; }
    void Activate(BOOL) {}
};
#endif

#endif

#pragma pack(pop)

// SPDX-License-Identifier: MPL-2.0
// This Source Code Form is subject to the terms of the Mozilla Public License, v. 2.0. If a copy of the MPL was not
// distributed with this file, You can obtain one at https://mozilla.org/MPL/2.0/.
#pragma pack(push)
#pragma pack()
#ifndef FF_COMPAT_ATLBASE_H
#define FF_COMPAT_ATLBASE_H
#ifdef FF_LINUX
#include "objbase.h"

struct _ATL_OBJMAP_ENTRY {
    const GUID *pclsid;
};

#define BEGIN_OBJECT_MAP(x) static _ATL_OBJMAP_ENTRY x[] = {
#define END_OBJECT_MAP()    { NULL } };
#define OBJECT_ENTRY(clsid, cls) { &clsid },

class CComModule {
public:
    HRESULT Init(_ATL_OBJMAP_ENTRY *p, HINSTANCE h) { (void)p; (void)h; return S_OK; }
    HRESULT Init(void *p, HINSTANCE h) { (void)p; (void)h; return S_OK; }
    void Term() {}
};

#define ATLASSERT(x) ((void)0)

template <class T>
class CComPtr {
public:
    T *p;
    CComPtr() : p(NULL) {}
    CComPtr(T *lp) : p(lp) { if (p) p->AddRef(); }
    ~CComPtr() { if (p) p->Release(); }
    operator T *() const { return p; }
    T *operator->() const { return p; }
    T **operator&() { return &p; }
    CComPtr &operator=(T *lp) {
        if (lp) lp->AddRef();
        if (p) p->Release();
        p = lp;
        return *this;
    }
    void Release() { if (p) { p->Release(); p = NULL; } }
};
#endif
#endif

#pragma pack(pop)

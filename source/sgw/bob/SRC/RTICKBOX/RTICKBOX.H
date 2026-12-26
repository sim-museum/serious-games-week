#if !defined(AFX_RTICKBOX_H__840ED4AD_CF9B_11D1_A1F0_0080C8582DE4__INCLUDED_)
#define AFX_RTICKBOX_H__840ED4AD_CF9B_11D1_A1F0_0080C8582DE4__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

#if !defined( __AFXCTL_H__ )
	#error include 'afxctl.h' before including this file
#endif

#include "RESOURCE.H"

class CRTickBoxApp : public COleControlModule
{
public:
	BOOL InitInstance();
	int ExitInstance();
};

extern const GUID CDECL _tlid;
extern const WORD _wVerMajor;
extern const WORD _wVerMinor;

#endif

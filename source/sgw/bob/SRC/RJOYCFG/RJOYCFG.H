#if !defined(AFX_RJOYCFG_H__1B499F71_C31E_11D1_A1F0_444553540000__INCLUDED_)
#define AFX_RJOYCFG_H__1B499F71_C31E_11D1_A1F0_444553540000__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

#if !defined( __AFXCTL_H__ )
	#error include 'afxctl.h' before including this file
#endif

#include "RESOURCE.H"

class CRJoyCfgApp : public COleControlModule
{
public:
	BOOL InitInstance();
	int ExitInstance();
};

extern const GUID CDECL _tlid;
extern const WORD _wVerMajor;
extern const WORD _wVerMinor;

#endif

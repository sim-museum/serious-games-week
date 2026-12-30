#if !defined(AFX_RLISTBOX_H__90B5EDAD_666F_11d6_A1F0_444553540000__INCLUDED_)
#define AFX_RLISTBOX_H__90B5EDAD_666F_11d6_A1F0_444553540000__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

#if !defined( __AFXCTL_H__ )
	#error include 'afxctl.h' before including this file
#endif

#include "RESOURCE.H"
#include "../H/RSCRLBAR.H"

class CRListBoxApp : public COleControlModule
{
public:
	CRScrlBar m_rScrlBar;
	BOOL InitInstance();
	int ExitInstance();
};

extern const GUID CDECL _tlid;
extern const WORD _wVerMajor;
extern const WORD _wVerMinor;

#endif

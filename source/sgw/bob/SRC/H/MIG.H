#if !defined(AFX_MIG_H__19CD38C5_A868_11D1_9B68_444553540000__INCLUDED_)
#define AFX_MIG_H__19CD38C5_A868_11D1_9B68_444553540000__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

#ifndef __AFXWIN_H__
	#error include 'stdafx.h' before including this file for PCH
#endif

#include "RESOURCE.H"

class CMIGApp : public CWinApp
{
public:
	CMIGApp();
	~CMIGApp();

	HINSTANCE resourceInst;
	public:
	virtual BOOL InitInstance();
	virtual int Run();
	virtual int ExitInstance();	
	virtual BOOL OnIdle(LONG lCount);

	char helpfilepath[1000];
	const char* oldhelppath;
	afx_msg void OnAppAbout();
	DECLARE_MESSAGE_MAP()
};

#endif

#include "bob_screens.h"
#if !defined(AFX_BASESLFT_H__354A1BA0_8ECF_11D3_8ADB_00A0D21BD395__INCLUDED_)
#define AFX_BASESLFT_H__354A1BA0_8ECF_11D3_8ADB_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class BasesLuftflotte : public RowanDialog
{
public:
	void BobScrOpen();
	static RDialog* Make();

	BasesLuftflotte(CWnd* pParent = NULL);

	enum { IDD = IDD_BASES_LUFTFLOTTE };
	CRButton	m_IDJ_TITLE;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	virtual BOOL OnInitDialog();
	DECLARE_MESSAGE_MAP()
};

#endif

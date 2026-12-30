#include "bob_screens.h"
#if !defined(AFX_LUFTFLOT_H__76D7D541_B151_11D3_8ADC_00A0D21BD395__INCLUDED_)
#define AFX_LUFTFLOT_H__76D7D541_B151_11D3_8ADC_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class LuftFlotte : public RowanDialog
{
public:
	virtual BOOL OnInitDialog();
	void BobScrOpen();
	static RDialog* Make();

	LuftFlotte(CWnd* pParent = NULL);

	enum { IDD = IDD_LUFTFLOTTE };

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	DECLARE_MESSAGE_MAP()
};

#endif

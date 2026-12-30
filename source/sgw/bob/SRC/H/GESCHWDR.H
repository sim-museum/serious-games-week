#include "bob_screens.h"
#if !defined(AFX_GESCHWDR_H__76D7D540_B151_11D3_8ADC_00A0D21BD395__INCLUDED_)
#define AFX_GESCHWDR_H__76D7D540_B151_11D3_8ADC_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class Geschwader : public RowanDialog
{
public:
	void BobScrTab(BobScrTbl& t, const char* name);
	static RDialog* Make();

	Geschwader(int geschwader, CWnd* pParent = NULL);
	int geschwadertype;
	enum { IDD = IDD_GESCHWADER };
	CRListBox	m_IDC_RLISTBOXCTRL1;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
	enum	{ MAX_GESCH = 10};
	void FindGeschwader();
	void RefreshLW();

   	int geschwaderarray[2][4][MAX_GESCH];

	virtual BOOL OnInitDialog();
	afx_msg void OnSelectRlistboxctrl1(long row, long column);
	DECLARE_EVENTSINK_MAP()
	DECLARE_MESSAGE_MAP()
};

#endif

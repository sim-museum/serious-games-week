#include "bob_screens.h"
#if !defined(AFX_PLTLOGBK_H__1E804160_91E0_11D3_8ADB_00A0D21BD395__INCLUDED_)
#define AFX_PLTLOGBK_H__1E804160_91E0_11D3_8ADB_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class PilotLogBook : public RowanDialog
{
public:
	static RDialog* Make();
	~PilotLogBook();
	std::string BobScrJson();
	void BobScrOpen();
	void BobScrEvent();
	void BobScrName(const char* name);

	PilotLogBook(CWnd* pParent = NULL);

	enum { IDD = IDD_PILOTLOGBOOK };
	CRListBox	m_IDC_RLISTBOXCTRL1;
	CREdit	m_IDC_NAME;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
	void RAFRefreshList();
	void LWRefreshList();

	virtual BOOL OnInitDialog();
	afx_msg void OnSelectRlistboxctrl1(long row, long column);
	afx_msg void OnTextChangedName(LPTSTR text);
	DECLARE_EVENTSINK_MAP()
	DECLARE_MESSAGE_MAP()
};

#endif

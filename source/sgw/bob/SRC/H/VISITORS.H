#if !defined(AFX_VISITORS_H__B058C5C3_0CFE_11D2_A5A3_0040052179B6__INCLUDED_)
#define AFX_VISITORS_H__B058C5C3_0CFE_11D2_A5A3_0040052179B6__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

class CVisitorsBook : public RowanDialog
{
public:
	UINT vis_timer;

	CVisitorsBook(CWnd* pParent = NULL);

	enum { IDD = IDDX_VISITORSBOOK };
	CRListBox	m_IDC_RLIST_VISITORS;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	virtual BOOL OnInitDialog();
	afx_msg void OnSelectRlistVisitors(long row, long column);
	afx_msg void OnTimer(UINT nIDEvent);
	afx_msg void OnDestroy();
	DECLARE_EVENTSINK_MAP()
	DECLARE_MESSAGE_MAP()
};

#endif

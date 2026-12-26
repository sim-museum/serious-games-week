#if !defined(AFX_SESSION_H__7F632942_0F49_11D2_A5A3_0040052179B6__INCLUDED_)
#define AFX_SESSION_H__7F632942_0F49_11D2_A5A3_0040052179B6__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

class CSelectSession : public RowanDialog
{
public:
	UINT	m_timer;
	int		currsessrow;
	CSelectSession(CWnd* pParent = NULL);

	enum { IDD = IDDX_SELECTSESSION };
	CRListBox	m_IDC_RLIST_SELECTSESSION;
	CRStatic	m_IDC_RSTATICCTRL24;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	virtual BOOL OnInitDialog();
	afx_msg void OnSelectRlistSelectsession(long row, long column);
	afx_msg void OnTimer(UINT nIDEvent);
	afx_msg void OnDestroy();
	DECLARE_EVENTSINK_MAP()
	DECLARE_MESSAGE_MAP()
};

#endif

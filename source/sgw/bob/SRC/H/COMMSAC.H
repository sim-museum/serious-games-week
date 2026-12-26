#if !defined(AFX_COMMSAC_H__A2162461_5B7F_11D2_9FD5_D0EC00C10000__INCLUDED_)
#define AFX_COMMSAC_H__A2162461_5B7F_11D2_9FD5_D0EC00C10000__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

class CCommsDeathMatchAc : public RowanDialog
{
public:
	CCommsDeathMatchAc(CWnd* pParent = NULL);
	UINT	acselect_timer;

	enum { IDD = IDDX_COMMSAC };
	CRCombo	m_IDC_CURRENTAC;
	CRStatic	m_IDC_CURRENTAIRCRAFT;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	virtual BOOL OnInitDialog();
	afx_msg void OnTextChangedCurrentac(LPCTSTR text, short index);
	afx_msg void OnTimer(UINT nIDEvent);
	DECLARE_EVENTSINK_MAP()
	DECLARE_MESSAGE_MAP()
};

#endif


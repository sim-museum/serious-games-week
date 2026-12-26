#if !defined(AFX_RADIO_H__27646162_0F61_11D2_A5A3_0040052179B6__INCLUDED_)
#define AFX_RADIO_H__27646162_0F61_11D2_A5A3_0040052179B6__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

class CRadio : public RowanDialog
{
public:
	CRadio(CWnd* pParent = NULL);
	UINT	radio_timer;

	enum { IDD = IDDX_RADIO };
	CREdit	m_IDC_PLAYERMESSAGE1;
	CREdit	m_IDC_PLAYERMESSAGE2;
	CREdit	m_IDC_PLAYERMESSAGE3;
	CREdit	m_IDC_PLAYERMESSAGE4;
	CREdit	m_IDC_PLAYERMESSAGE5;
	CREdit	m_IDC_PLAYERMESSAGE6;
	CREdit	m_IDC_PLAYERMESSAGE7;
	CREdit	m_IDC_PLAYERMESSAGE8;
	CREdit	m_IDC_PLAYERMESSAGE9;
	CREdit	m_IDC_PLAYERMESSAGE10;
		CRCombo	 m_IDC_CURRENTAC;
	CRStatic	m_IDC_CURRENTAIRCRAFT;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	afx_msg void OnTimer(UINT nIDEvent);
	virtual BOOL OnInitDialog();
	afx_msg void OnDestroy();
	afx_msg void OnTextChangedPlayermessage1(LPTSTR text);
	afx_msg void OnTextChangedPlayermessage2(LPTSTR text);
	afx_msg void OnTextChangedPlayermessage3(LPTSTR text);
	afx_msg void OnTextChangedPlayermessage4(LPTSTR text);
	afx_msg void OnTextChangedPlayermessage5(LPTSTR text);
	afx_msg void OnTextChangedPlayermessage6(LPTSTR text);
	afx_msg void OnTextChangedPlayermessage7(LPTSTR text);
	afx_msg void OnTextChangedPlayermessage8(LPTSTR text);
	DECLARE_EVENTSINK_MAP()
	DECLARE_MESSAGE_MAP()
	void OnOK();
};

#endif

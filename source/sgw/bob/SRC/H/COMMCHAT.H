#if !defined(AFX_COMMCHAT_H__C9C5C760_ABC7_11D3_8ADC_00A0D21BD395__INCLUDED_)
#define AFX_COMMCHAT_H__C9C5C760_ABC7_11D3_8ADC_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class CommsChat : public RowanDialog
{
public:
	static RDialog* Make();

	CommsChat(CWnd* pParent = NULL);

	enum { IDD = IDD_COMMSCHAT };
	CRListBox	m_IDC_RLIST_INCOMING_CHAT;
	CREdit	m_IDC_PLAYERCHAT;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	virtual BOOL OnInitDialog();
	afx_msg void OnReturnPressedPlayerchat(LPCTSTR text);
	afx_msg void OnDestroy();
	DECLARE_EVENTSINK_MAP()
	DECLARE_MESSAGE_MAP()
};

#endif

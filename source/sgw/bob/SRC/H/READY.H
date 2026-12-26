#if !defined(AFX_READY_H__B058C5C1_0CFE_11D2_A5A3_0040052179B6__INCLUDED_)
#define AFX_READY_H__B058C5C1_0CFE_11D2_A5A3_0040052179B6__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

class CReadyRoom : public RowanDialog
{
public:
	UINT rroom_timer;
	CReadyRoom(CWnd* pParent = NULL);

	enum { IDD = IDDX_READYROOM };
	CRListBox	m_IDC_RLIST_UN_PLAYER;
	CRStatic	m_IDC_RSTATICCTRL3;
	CRListBox	m_IDC_RLIST_INCOMING_CHAT;
	CREdit	m_IDC_PLAYERCHAT;
	CRRadio	m_IDC_RRADIO_DETAILS;
	CRStatic	m_IDC_GAMENAME;
	CRStatic	m_IDC_RSTATICCTRL24;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
	void RedrawRadioButtons();

	virtual BOOL OnInitDialog();
	afx_msg void OnReturnPressedPlayerchat(LPCTSTR text);
	afx_msg void OnTimer(UINT nIDEvent);
	afx_msg void OnClose();
	afx_msg void OnDestroy();
	afx_msg void OnSelectedRradioDetails(long ButtonNum);
	afx_msg void OnSelectRlistUnPlayer(long row, long column);
	afx_msg void OnTextChangedPlayerchat(LPTSTR text);
	DECLARE_EVENTSINK_MAP()
	DECLARE_MESSAGE_MAP()
};

#endif

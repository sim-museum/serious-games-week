#if !defined(AFX_SGAME_H__CB7A5323_FA0F_11D1_A5A3_0040052179B6__INCLUDED_)
#define AFX_SGAME_H__CB7A5323_FA0F_11D1_A5A3_0040052179B6__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

class CSGame : public RowanDialog
{
public:
	CSGame(CWnd* pParent = NULL);
	void PreDestroyPanel();
	UINT GamePref_Timer;

	enum { IDD = IDD_SGAME };
	CRStatic	m_IDC_SDETAIL1;
	CRStatic	m_IDC_RSTATICCTRL2;
	CRStatic	m_IDC_RSTATICCTRL3;
	CRStatic	m_IDC_RSTATICCTRL4;
	CRStatic	m_IDC_RSTATICCTRL5;
	CRStatic	m_IDC_RSTATICCTRL6;
	CRStatic	m_IDC_RSTATICCTRL10;
	CRStatic	m_IDC_RSTATICCTRL12;
	CRStatic	m_IDC_RSTATICCTRL14;
	CRStatic	m_IDC_RSTATICCTRL16;
	CRCombo	m_IDC_CBO_WEAPONS;
	CRCombo	m_IDC_CBO_VULNERABLETOFIRE;
	CRCombo	m_IDC_CBO_GROUNDCOLLISIONS;
	CRCombo	m_IDC_CBO_MIDAIRCOLLISIONS;
	CRCombo	m_IDC_CBO_AIPILOTALLTIME;
	CRCombo	m_IDC_CBO_ACCELOFF;
	CRCombo	m_IDC_CBO_TARGETSIZE;
	CRCombo	m_IDC_CBO_AUTOCANOPY;
	CRCombo	m_IDC_CBO_TEXTINFO;
	CRCombo	m_IDC_CBO_LIVERL;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	virtual BOOL OnInitDialog();
	afx_msg void OnDestroy();
	afx_msg void OnTimer(UINT nIDEvent);
	afx_msg void OnTextChangedCboAutocanopy(LPCTSTR Caption, short index);
	afx_msg void OnTextChangedCboTextinfo(LPCTSTR Caption, short index);
	DECLARE_EVENTSINK_MAP()
	DECLARE_MESSAGE_MAP()
};

#endif

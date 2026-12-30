#if !defined(AFX_SDETAIL_H__21F9B521_F983_11D1_A5A3_0040052179B6__INCLUDED_)
#define AFX_SDETAIL_H__21F9B521_F983_11D1_A5A3_0040052179B6__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

struct SDrvrModes;

class CSDetail : public RowanDialog
{
public:
	CSDetail(CWnd* pParent = NULL);
	void PreDestroyPanel();
	UINT	ThreeDeePref_Timer;
	bool fNoPrimaryDisplay;

	enum { IDD = IDD_3DI };
	CRStatic	m_IDC_SDETAIL1;
	CRStatic	m_IDC_RSTATICCTRL2;
	CRStatic	m_IDC_RSTATICCTRL3;
	CRStatic	m_IDC_RSTATICCTRL4;
	CRStatic	m_IDC_RSTATICCTRL5;
	CRStatic	m_IDC_RSTATICCTRL6;
	CRStatic	m_IDC_RSTATICCTRL7;
	CRStatic	m_IDC_RSTATICCTRL8;
	CRStatic	m_IDC_RSTATICCTRL9;
	CRStatic	m_IDC_RSTATICCTRL10;
	CRStatic	m_IDC_RSTATICCTRL12;
	CRCombo m_IDC_CBO_DISPLAYDRIVERS;
	CRCombo m_IDC_CBO_RESOLUTIONS;
	CRCombo	m_IDC_CBO_AUTOFRAMERATE;
	CRCombo	m_IDC_CBO_LOWESTFRAMERATE;
	CRCombo	m_IDC_CBO_GAMMACORRECTION;
	CRCombo	m_IDC_CBO_GROUNDSHADING;
	CRCombo	m_IDC_CBO_ITEMSHADING;
	CRCombo	m_IDC_CBO_REFLECTIONS;
	CRStatic	m_IDC_RSTATICCTRL48;
	CRCombo	m_IDC_CBO_WEATHER;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	virtual BOOL OnInitDialog();
	afx_msg void OnClose();
	afx_msg void OnDestroy();
	afx_msg void OnTimer(UINT nIDEvent);
	afx_msg void OnTextChangedCboDisplaydrivers(LPCTSTR text, short index);
#if BOB_LINUX
	afx_msg void OnTextChangedCboMapscreen(LPCTSTR text, short index);
#endif
	DECLARE_EVENTSINK_MAP()
	DECLARE_MESSAGE_MAP()

	void CheckForPrimaryDisplay(int,SDrvrModes*);
};

#endif


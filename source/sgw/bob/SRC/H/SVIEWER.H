#if !defined(AFX_SVIEWER_H__CB7A5322_FA0F_11D1_A5A3_0040052179B6__INCLUDED_)
#define AFX_SVIEWER_H__CB7A5322_FA0F_11D1_A5A3_0040052179B6__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

class CSViewer : public RowanDialog
{
public:
	CSViewer(CWnd* pParent = NULL);
		void PreDestroyPanel();
		UINT ViewsPref_Timer;

	enum { IDD = IDD_SVIEWER };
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
	CRStatic	m_IDC_RSTATICCTRL14;
	CRStatic	m_IDC_RSTATICCTRL16;
	CRCombo m_IDC_CBO_MULTIPLAYER_VIEW;
	CRCombo m_IDC_CBO_PERIPHERAL_VISION;
	CRCombo m_IDC_CBO_AUTO_PADLOCK;
	CRCombo m_IDC_CBO_VIEW_MODE_SELECT;
	CRCombo m_IDC_CBO_PADLOCK;
	CRCombo m_IDC_CBO_CAMERACOLOUR;
	CRCombo m_IDC_CBO_UNITS;
	CRCombo m_IDC_CBO_GUNCAMERAONATSTART;
	CRCombo m_IDC_CBO_HEADSUPDISPLAY;
	CRCombo m_IDC_CBO_INFOLINE;
	CRCombo m_IDC_CBO_PADCLOUD;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	afx_msg void OnDestroy();
	afx_msg void OnTimer(UINT nIDEvent);
	virtual BOOL OnInitDialog();
	DECLARE_MESSAGE_MAP()
};

#endif


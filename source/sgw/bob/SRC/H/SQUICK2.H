#if !defined(AFX_SQUICK2_H__CB7A5326_FA0F_11D1_A5A3_0040052179B6__INCLUDED_)
#define AFX_SQUICK2_H__CB7A5326_FA0F_11D1_A5A3_0040052179B6__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

class CSQuick2 : public RowanDialog
{
public:
	CSQuick2(CWnd* pParent = NULL);
	UINT	Debrief_Timer;

	enum { IDD = IDDX_SQUICKMISSIONDEBRIEF };
	CRStatic	m_IDC_SDETAIL1;
	CRStatic	m_IDC_RSTATICCTRL2;
	CRStatic	m_IDC_RSTATICCTRL3;
	CRStatic	m_IDC_RSTATICCTRL4;
	CRStatic	m_IDC_SMISSIONTITLE;
	CRStatic	m_IDC_SOBJECTIVETITLE;
	CRStatic	m_IDC_SOBJECTIVESTATUS;
	CRStatic	m_IDC_SMISSIONRATING;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	virtual BOOL OnInitDialog();
	afx_msg void OnDestroy();
	afx_msg void OnTimer(UINT nIDEvent);
	DECLARE_MESSAGE_MAP()
};

#endif

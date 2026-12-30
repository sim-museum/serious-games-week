#if !defined(AFX_CAMPNAME_H__9D1016E0_599A_11D4_ADE7_0040052179B6__INCLUDED_)
#define AFX_CAMPNAME_H__9D1016E0_599A_11D4_ADE7_0040052179B6__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class CampaignEnterName : public RowanDialog
{
public:
	static RDialog* Make(int );

	CampaignEnterName(int whichcamp,CWnd* pParent = NULL);

	enum { IDD = IDD_CAMPNAME };
	CREdit	m_IDC_NAME;
	CRButton	m_IDC_PERIOD;
	CRButton	m_IDC_PERIOD2;
	CRButton	m_IDC_ROLE;
	CRButton	m_IDC_SIDE;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
	int whichcamp;
	afx_msg void OnClickedRole();
	afx_msg void OnClickedPeriod2();
	afx_msg void OnClickedPeriod();
	afx_msg void OnTextChangedName(LPTSTR text);
	afx_msg void OnClickedSide();
	virtual BOOL OnInitDialog();
	DECLARE_EVENTSINK_MAP()
	DECLARE_MESSAGE_MAP()
};

#endif

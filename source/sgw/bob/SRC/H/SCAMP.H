#if !defined(AFX_SCAMP_H__CB7A5327_FA0F_11D1_A5A3_0040052179B6__INCLUDED_)
#define AFX_SCAMP_H__CB7A5327_FA0F_11D1_A5A3_0040052179B6__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

class CSCampaign : public RowanDialog
{
public:
	static int	SelCamp;
	CSCampaign(CWnd* pParent = NULL);

	enum { IDD = IDD_SCAMPAIGNSELECT };
	CRListBox	m_IDC_RLIST_CAMPAIGNS;
	CRStatic	m_IDC_RSTATICDATE;
	CRButton	m_IDC_RBUTTONDATE;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
	void RefreshDate(int camp);

	virtual BOOL OnInitDialog();
	afx_msg void OnClickedPlayermessage1();
	afx_msg void OnClickedPlayermessage2();
	afx_msg void OnClickedPlayermessage3();
	afx_msg void OnClickedPlayermessage4();
	afx_msg void OnClickedPlayermessage5();
	afx_msg void OnSelectRlistCampaigns(long row, long column);
	DECLARE_EVENTSINK_MAP()
	DECLARE_MESSAGE_MAP()
};

#endif

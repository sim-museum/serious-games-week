#if !defined(AFX_INTOFF_H__37005B81_9D93_11D3_8ADC_00A0D21BD395__INCLUDED_)
#define AFX_INTOFF_H__37005B81_9D93_11D3_8ADC_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class InterceptOffered : public RowanDialog
{
public:
	static RDialog* Make(int pack,int raid);
	UINT	maptimer;
	int		countdown;
	enum	{MAX_REOFFERS=32};
	UWord	ReOffers[MAX_REOFFERS][2];
	int	currreoffer,maxreoffer;
	InterceptOffered(int pack,int raid, CWnd* pParent = NULL);
	int p, rd;
#if defined(BOB_LINUX)
	void BobScrOpen();
	void BobScrReply(const char* action);
	void BobMapTick();
#endif
	enum { IDD = IDD_INTERCEPTOFFERED };
	CRStatic	m_IDC_RSTATICINTERCEPTOFFERED;
	CRButton	m_IDC_DONTSHOW;
	CRButton	m_IDC_OK;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
	void	CloseOrRedo();
	void	InitDialog();
	void RefreshData(int childnum);
	virtual BOOL OnInitDialog();
	afx_msg void OnClickedDontshow();
	afx_msg void OnClickedFly();
	afx_msg void OnOK();
	afx_msg void OnClickedOk();
	afx_msg void OnClickedCancel();
	afx_msg void OnClickedTask();
	afx_msg void OnDestroy();
	afx_msg void OnTimer(UINT nIDEvent);
	DECLARE_EVENTSINK_MAP()
	DECLARE_MESSAGE_MAP()
};

#endif

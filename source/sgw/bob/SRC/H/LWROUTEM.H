#if !defined(AFX_LWROUTEM_H__37005B84_9D93_11D3_8ADC_00A0D21BD395__INCLUDED_)
#define AFX_LWROUTEM_H__37005B84_9D93_11D3_8ADC_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class LWRouteMain : public RowanDialog
{
#if defined(BOB_LINUX)
	friend struct BobMapTools;
#endif
public:
	static RDialog* Make(int tab);

	LWRouteMain(int t, CWnd* pParent = NULL);

	enum WpState {FIRST, FIRSTTAKEOFF, TAKEOFF, INGRESS, TARGETSTRIKE, TARGETESCORT, EGRESS, LANDING, LAST};
	enum	{MAXWPS = 100};
	UniqueID	WpList[MAXWPS];
	int maxentry;
	int tab;	

	enum { IDD = IDD_LWROUTEMAIN };
	CRListBox	m_IDC_RLISTBOXCTRL1;
	CRButton	m_IDC_RBUTTONINSERT;
	CRButton	m_IDC_RBUTTONDELETE;
	CRButton	m_IDC_RBUTTONCENTRE;
	CRButton	m_IDC_RBUTTONNEWDOGLEG;
	CRButton	m_IDC_RBUTTONAPPLYALT;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
	void	RefreshList();
public:
	template<class L> void BobRefreshListT(L* rlistbox);
	void BobFillWpList() { FillWpList(); }
protected:
	void	RefreshButtons();
	void	RefreshWpDialog();
	int	UpdateWpType(info_waypoint* wp, WpState	wpstate);
	void	FillWpList();
	void RefreshData(int childnum);

	virtual BOOL OnInitDialog();
	afx_msg void OnSelectRlistboxctrl1(long row, long column);
	afx_msg void OnClickedRbuttonnewdogleg();
	afx_msg void OnClickedRbuttoninsert();
	afx_msg void OnClickedRbuttondelete();
	afx_msg void OnClickedRbuttoncentre();
	afx_msg void OnClickedRbuttonapplyalt();
	DECLARE_EVENTSINK_MAP()
	afx_msg	void	OnSelectTab();
	MSG2(OnSelectTab)	{OnSelectTab();return 0;}

	DECLARE_MESSAGE_MAP()
};

#endif

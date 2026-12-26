#if !defined(AFX_LWTASKFR_H__F8E7C263_9E65_11D3_8ADC_00A0D21BD395__INCLUDED_)
#define AFX_LWTASKFR_H__F8E7C263_9E65_11D3_8ADC_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class LWTaskFighter : public RowanDialog
{
#if defined(BOB_LINUX)
	friend struct BobTask;
#endif
public:
	static RDialog* Make();

	LWTaskFighter(int acnum,CWnd* pParent = NULL);
	int attackmethod;
	int tab;
	int maxunits;
	bool me110bomber;
	int unitdisplaylevel;
	enum {MAXSQUADS = 100};
	int UnitList[MAXSQUADS];
	bool straf;
	enum { IDD = IDD_LWTASKFIGHTER };
	CRListBox	m_IDC_RLISTBOXCTRL1;
	CRStatic	m_IDC_RSTATICFIGHTERSALLOCATED;
	CRCombo	m_IDC_RCOMBOFORMATION;
	CRCombo	m_IDC_RCOMBOUNITTYPE;
	CRStatic	m_IDC_RSTATICCTRL00;
	CRStatic	m_IDC_RSTATICCTRL01;
	CRStatic	m_IDC_RSTATICCTRL02;
	CRStatic	m_IDC_RSTATICCTRL03;
	CRStatic	m_IDC_RSTATICCTRL04;
	CRStatic	m_IDC_RSTATICCTRL05;
	CRButton	m_IDC_STRAFTARGET;
	CRButton	m_IDC_TICK1;
	CRButton	m_IDC_TICK2;
	CRButton	m_IDC_TICK3;
	CRButton	m_IDC_TICK4;
	CRButton	m_IDC_TICK5;
	CRButton	m_IDC_TICK6;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
	void Refresh();
	void RefreshCombos();
	int FindSquad(long index);
	void	FillList();
	void OnClickedTick(int tick); 

	virtual BOOL OnInitDialog();
	afx_msg void OnSelectRlistboxctrl1(long row, long column);
	afx_msg BOOL OnEraseBkgnd(CDC* pDC);
	afx_msg void OnTextChangedRcomboformation(LPCTSTR Caption, short index);
	afx_msg void OnTextChangedRcombounittype(LPCTSTR Caption, short index);
	afx_msg void OnClickedTick1();
	afx_msg void OnClickedTick2();
	afx_msg void OnClickedTick3();
	afx_msg void OnClickedTick4();
	afx_msg void OnClickedTick5();
	afx_msg void OnClickedTick6();
	afx_msg void OnClickedStraftarget();
	DECLARE_EVENTSINK_MAP()
		afx_msg	void	OnSelectTab();
	MSG2(OnSelectTab)	{OnSelectTab();return 0;}


	DECLARE_MESSAGE_MAP()
};

#endif

#if !defined(AFX_LWTASKAC_H__F8E7C262_9E65_11D3_8ADC_00A0D21BD395__INCLUDED_)
#define AFX_LWTASKAC_H__F8E7C262_9E65_11D3_8ADC_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class LWTaskAircraft : public RowanDialog
{
#if defined(BOB_LINUX)
	friend struct BobTask;
#endif
public:
	static RDialog* Make();

	LWTaskAircraft(int acnum,CWnd* pParent = NULL);
 	int attackmethod;
	int maxunits;
	int unitdisplaylevel;
	enum {DISPLAY_GESCHWADER,DISPLAY_GRUPPE, DISPLAY_STAFFEL};
	bool me110bomber;
	enum {MAXSQUADS = 100};
	int UnitList[MAXSQUADS];
	enum { IDD = IDD_LWTASKAIRCRAFT };
	CRListBox	m_IDC_RLISTBOXCTRL1;
	CRCombo	m_IDC_RCOMBOATTACKMETHOD;
	CRCombo	m_IDC_RCOMBOBOMBERTYPE;
	CRStatic	m_IDC_RSTATICBOMBERSALLOCATED;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
	 int FindSquad(long index);
	 	void Refresh();
	void	FillList();

	virtual BOOL OnInitDialog();
	afx_msg void OnSelectRlistboxctrl1(long row, long column);
	afx_msg void OnTextChangedRcombobombertype(LPCTSTR Caption, short index);
	afx_msg void OnTextChangedRcomboattackmethod(LPCTSTR Caption, short index);
	DECLARE_EVENTSINK_MAP()
		afx_msg	void	OnSelectTab();
	MSG2(OnSelectTab)	{OnSelectTab();return 0;}


	DECLARE_MESSAGE_MAP()
};

#endif

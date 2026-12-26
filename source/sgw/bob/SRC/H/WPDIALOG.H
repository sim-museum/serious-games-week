#if !defined(AFX_WPDIALOG_H__84DA9265_9DB3_11D3_8ADC_00A0D21BD395__INCLUDED_)
#define AFX_WPDIALOG_H__84DA9265_9DB3_11D3_8ADC_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class WayPointDialog : public RowanDialog
{
#if defined(BOB_LINUX)
	friend struct BobMapTools;
#endif
public:
	static RDialog* Make();
	enum	{CURRENTRY=100,TABLELEN=100};
	int timeentries[200];
	int* starttimeentries;

	WayPointDialog(CWnd* pParent = NULL);
	int startperiod;
	int earliesttrgeta,latesttrgeta,earliestgoodeta;
	int	currenteta;
	int currentetaentry;
	int stepsize;
	int steps;
 	static  void ClickedOnInsert();

	static  void ClickedOnDelete();
	static	UniqueID InsertWaypoint(int packnum,UniqueID insertafter,int squadline=-99,int trgline=-99) ;
	static	bool DeleteWayPoint(int packnum,UniqueID u);
	void	MakeTimeEntries(int ETA);

	enum { IDD = IDD_WAYPOINT };
	CRListBox	m_IDC_RLISTBOXCTRL1;
	CRStatic	m_IDC_RSTATICRNGFROM;
	CRStatic	m_IDC_RSTATICRELTOT;
	CRStatic	m_IDC_RSTATICFUEL;
	CRStatic	m_IDC_RSTATICETA;
	CRStatic	m_IDC_RSTATICESCORTFUEL;
	CRStatic	m_IDC_RSTATICBRGFROM;
	CRCombo	m_IDC_RCOMBOALT;
	CRButton	m_IDJ_TITLE;
	CRSpinBut	m_IDC_RSPINETA;
	CRButton	m_IDC_RBUTTONDELETE;
	CRButton	m_IDC_RBUTTONINSERT;
	CRStatic	m_IDC_RSTATICALT;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
	void Refresh(bool remakespin=true);
	void RefreshData(int childnum);

	virtual BOOL OnInitDialog();
	afx_msg void OnClickedRbuttonnext();
	afx_msg void OnClickedRbuttoninsert();
	afx_msg void OnClickedRbuttondelete();
	afx_msg void OnClickedRbuttoncentre();
	afx_msg void OnClickedRbuttonprev();
	afx_msg void OnClickedRbuttonroute();
	afx_msg void OnTextChangedRcomboalt(LPCTSTR Caption, short index);
	afx_msg void OnTextChangedRspineta(LPCTSTR caption, short Index);
	afx_msg void OnSpinCompletedRspineta();
	DECLARE_EVENTSINK_MAP()
	DECLARE_MESSAGE_MAP()
};

#endif

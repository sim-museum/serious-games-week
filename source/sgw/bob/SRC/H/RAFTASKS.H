#if !defined(AFX_RAFTASKS_H__FEDF9602_9EA3_11D3_8ADC_00A0D21BD395__INCLUDED_)
#define AFX_RAFTASKS_H__FEDF9602_9EA3_11D3_8ADC_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class RAFTaskSummary : public RowanDialog
{
#if defined(BOB_LINUX)
	friend struct BobTask;
#endif
public:
	static RDialog* Make();
	UByte	actypeoptions[4];
	int		rafdirectivemisstype;
	RAFTaskSummary(CWnd* pParent = NULL);

	enum{ WINGMAX = 3, MIXWINGMAX=6, SQUADMAX = 4};
	struct	WingInfo
	{
		int		numoutput;
		int		number;
		int		name;
	};

	static WingInfo winginfo[MIXWINGMAX];
	struct	SquadInfo
	{
		int		numoutput;
		int		number;
		int		name;
	};

	static SquadInfo squadinfo[SQUADMAX];

	enum { IDD = IDD_RAFTASKSUMMARY };
	CRSpinBut	m_IDC_RSPINBUT_HURRICANES;
	CRCombo		m_IDC_RSPINBUT_SPITFIRES;
	CRStatic	m_IDC_RSTATICTOTAL;
	CRStatic	m_IDC_TEMPLATE;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
	void Refresh();

	virtual BOOL OnInitDialog();
	afx_msg void OnTextChangedRspinbutHurricanes(LPCTSTR caption, short Index);
	afx_msg void OnTextChangedRspinbutSpitfires(LPCTSTR caption, short Index);
	afx_msg void OnClose();
	DECLARE_EVENTSINK_MAP()
		afx_msg	void	OnSelectTab();
	MSG2(OnSelectTab)	{OnSelectTab();return 0;}

	DECLARE_MESSAGE_MAP()
};

#endif

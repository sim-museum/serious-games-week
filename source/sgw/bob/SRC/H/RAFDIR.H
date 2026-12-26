#if !defined(AFX_RAFDIRECT_H__BD18E220_8F95_11D3_8ADB_00A0D21BD395__INCLUDED_)
#define AFX_RAFDIRECT_H__BD18E220_8F95_11D3_8ADB_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class RAFDirectives : public RowanDialog
{
public:
	static RDialog* Make(RAFDirectivesResults* dires);

	RAFDirectives(RAFDirectivesResults* dires,CWnd* pParent = NULL);
	~RAFDirectives();
	RAFDirectivesResults* dr;
#if defined(BOB_LINUX)
	void BobScrOpen();
	void BobScrReply(const char* action);
#endif

	enum { IDD = IDD_RAFDIRECTIVE };
	CRRadio	m_IDC_RRADIOSIZE;
	CRRadio	m_IDC_RRADIO_CONVOYSUPPORT;
	CRCombo	m_IDC_RCOMBOFRONTLINE;
	CRSpinBut	m_IDC_RSPINBUT_INTERCEPTS;
	CRSpinBut	m_IDC_RSPINBUT_GROUP11AF;
	CRSpinBut	m_IDC_RSPINBUT_ACFACTORIES;
	CRSpinBut	m_IDC_RSPINBUT_SUPPLYFACTORIES; 
	CRSpinBut	m_IDC_RSPINBUT_HOLES; 
	CRSpinBut	m_IDC_RSPINBUT_OVERCONVOYS;
	CRSpinBut	m_IDC_RSPINBUT_COASTAL; 
	CRSpinBut	m_IDC_RSPINBUT_CATBELOW;
	CRSpinBut	m_IDC_RSPINBUT_AVAILAC; 
	CRSpinBut	m_IDC_RSPINBUT_INTERCEPTBEFORE;
	CRButton	m_IDC_RBUTTONPROPOSAL;
	CRStatic	m_IDC_RSTATIC_G1012INT;
	CRStatic	m_IDC_RSTATIC_G11INT;
	CRButton	m_IDC_TICK_SR_0;
	CRButton	m_IDC_TICK_SR_1;
	CRButton	m_IDC_TICK_SR_2;
	CRButton	m_IDC_TICK_SR_3;
	CRButton	m_IDC_TICK_SR_4;
	CRButton	m_IDC_TICK_AUTOSCRAMBLE;
	CRButton	m_IDC_TICK_INTERCEPT;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
	void Refresh();

	virtual BOOL OnInitDialog();
	afx_msg void OnOK();
	afx_msg void OnCancel();
	afx_msg void OnTextChangedRcombofrontline(LPCTSTR Caption, short index);
	afx_msg void OnClickedReconn();
	afx_msg void OnSelectedRradioConvoysupport(long ButtonNum);
	afx_msg void OnSelectedRradiosize(long ButtonNum);
	afx_msg void OnTextChangedRspinbutAcfactories(LPCTSTR caption, short Index);
	afx_msg void OnTextChangedRspinbutAvailac(LPCTSTR caption, short Index);
	afx_msg void OnTextChangedRspinbutCatbelow(LPCTSTR caption, short Index);
	afx_msg void OnTextChangedRspinbutCoastal(LPCTSTR caption, short Index);
	afx_msg void OnTextChangedRspinbutGroup11af(LPCTSTR caption, short Index);
	afx_msg void OnTextChangedRspinbutHoles(LPCTSTR caption, short Index);
	afx_msg void OnTextChangedRspinbutInterceptbefore(LPCTSTR caption, short Index);
	afx_msg void OnTextChangedRspinbutOverconvoys(LPCTSTR caption, short Index);
	afx_msg void OnTextChangedRspinbutSupplyfactories(LPCTSTR caption, short Index);
	afx_msg void OnClickedTickSr(int id);
	afx_msg void OnClickedAutoScramble();
	afx_msg void OnClickedTickIntercept();
	DECLARE_EVENTSINK_MAP()
	DECLARE_MESSAGE_MAP()
};

#endif

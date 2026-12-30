#if !defined(AFX_RAFCOMBT_H__82448F80_91D1_11D3_8ADB_00A0D21BD395__INCLUDED_)
#define AFX_RAFCOMBT_H__82448F80_91D1_11D3_8ADB_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class RAFCombat : public RowanDialog
{
public:
	UINT debrief_timer;
	static RDialog* Make(int index, bool date);

	RAFCombat(int index, bool date, CWnd* pParent = NULL);
	void PreDestroyPanel();
	void SaveText();
#if defined(BOB_LINUX)
	class CREdit* BobReportBox();
#endif
	typedef int	StatsPerType[4];
	bool datereq;
	int entry;
	enum { IDD = IDD_RAFCOMBAT };
	CRStatic	m_IDC_RSTATICCRDATE;
	CRStatic	m_IDC_RSTATICENEMYAC;
	CRStatic	m_IDC_RSTATICENEMYCONC;
	CRStatic	m_IDC_RSTATICFLIGHTSQUAD;
	CRStatic	m_IDC_RSTATICHTENEMY;
	CRStatic	m_IDC_RSTATICOURAC;
	CRStatic	m_IDC_RSTATICOURPERS;
	CRStatic	m_IDC_RSTATICPLACEATTK;
	CRStatic	m_IDC_RSTATICTIMEATTK;
	CRStatic	m_IDC_RSTATICTYPEENEMYAC;
	CREdit	m_IDC_NAME;
	CRStatic	m_IDC_RSTATICUNIT;
	CRButton	m_IDJ_TITLE;
	CRStatic	m_IDC_RSTATICCTRL24;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
	void	LWRefresh();
	void	RAFRefresh();
	CString RAFCombat::EnemyReport(StatsPerType* acarray,int c0,int c1);

	virtual BOOL OnInitDialog();
	afx_msg void OnOK();
	afx_msg void OnTimer(UINT nIDEvent);
	afx_msg void OnDestroy();
	DECLARE_MESSAGE_MAP()
};

#endif

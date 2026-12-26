#if !defined(AFX_SMISSION_H__AB7E6B20_8DF1_11D3_8ADB_00A0D21BD395__INCLUDED_)
#define AFX_SMISSION_H__AB7E6B20_8DF1_11D3_8ADB_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class SMissionConfigure : public RowanDialog
{
public:
	static RDialog* Make();

	SMissionConfigure(CWnd* pParent = NULL);
	void PreDestroyPanel();

	enum { IDD = IDD_SMISSION };
	CRCombo	m_IDC_CBO_LWSKILL;
	CRCombo	m_IDC_CBO_RAFSKILL;
	CRCombo	m_IDC_CBO_AUTOVECTOR;
	CRCombo	m_IDC_CBO_LWTACTICS;
	CRCombo	m_IDC_CBO_MAPPLOTTING;
	CRCombo	m_IDC_CBO_LWINTELL;
	CRCombo	m_IDC_CBO_FLYOPTION;
	CRCombo	m_IDC_CBO_RAFTACTICS;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	virtual BOOL OnInitDialog();
	DECLARE_MESSAGE_MAP()
};

#endif

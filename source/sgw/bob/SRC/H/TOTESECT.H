#if !defined(AFX_TOTESECT_H__90C035A0_9C0D_11D3_8ADC_00A0D21BD395__INCLUDED_)
#define AFX_TOTESECT_H__90C035A0_9C0D_11D3_8ADC_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class ToteSector : public RowanDialog
{
public:
	static RDialog* Make(UniqueID uid);

	ToteSector(UniqueID uid,CWnd* pParent = NULL);

	enum{MAXTOTEOPTIONS = 24};
	static int	readinesslevel[MAXTOTEOPTIONS];
	UniqueID sectoraf;
	enum { IDD = IDD_TOTSECTOR };
	CRButton	m_IDJ_TITLE;
	CRButton	m_IDC_RBUTTON_W0;
	CRButton	m_IDC_RBUTTON_B0;
	CRButton	m_IDC_RBUTTON_W1;
	CRButton	m_IDC_RBUTTON_B1;
	CRButton	m_IDC_RBUTTON_B2;
	CRButton	m_IDC_RBUTTON_B3;
	CRButton	m_IDC_RBUTTON_B4;
	CRButton	m_IDC_RBUTTON_W2;
	CRButton	m_IDC_RBUTTON_W3;
	CRButton	m_IDC_RBUTTON_W4;
	CRStatic	m_IDC_RSTATIC_AC0;
	CRStatic	m_IDC_RSTATIC_PLT0;
	CRStatic	m_IDC_RSTATICSQ0;
	CRStatic	m_IDC_RSTATIC_PLT1;
	CRStatic	m_IDC_RSTATIC_PLT2;
	CRStatic	m_IDC_RSTATIC_PLT3;
	CRStatic	m_IDC_RSTATIC_PLT4;
	CRStatic	m_IDC_RSTATICSQ1;
	CRStatic	m_IDC_RSTATICSQ2;
	CRStatic	m_IDC_RSTATICSQ3;
	CRStatic	m_IDC_RSTATICSQ4;
	CRStatic	m_IDC_RSTATIC_AC1;
	CRStatic	m_IDC_RSTATIC_AC2;
	CRStatic	m_IDC_RSTATIC_AC3;
	CRStatic	m_IDC_RSTATIC_AC4;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
	void RefreshTote();
	void RefreshLights();
	void RefreshData(int childnum);

	virtual BOOL OnInitDialog();
	DECLARE_MESSAGE_MAP()
};

#endif

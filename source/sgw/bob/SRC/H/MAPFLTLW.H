#if !defined(AFX_MAPFLTLW_H__CBA55360_F5E2_11D3_8ADC_00A0D21BD395__INCLUDED_)
#define AFX_MAPFLTLW_H__CBA55360_F5E2_11D3_8ADC_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class MapFiltersRaidsLW : public RowanDialog
{
public:
	static RDialog* Make();
	~MapFiltersRaidsLW();
	void BobSync();

	MapFiltersRaidsLW(CWnd* pParent = NULL);

	enum { IDD = IDD_MAPFILTERS_RAIDS_LW };
	CRRadio	m_IDC_RRADIO_PLOTS;
	CRButton	m_IDC_LWROUTELINES;
	CRButton	m_IDC_FIGHTERSWEEPS;
	CRButton	m_IDC_BOMBERS;
	CRButton	m_IDC_LWTARGETLINES;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
	void 	Refresh();

	virtual BOOL OnInitDialog();
	afx_msg void OnClickedFightersweeps();
	afx_msg void OnClickedLwroutelines();
	afx_msg void OnClickedLwtargetlines();
	afx_msg void OnClickedBombers();
	afx_msg void OnSelectedRradioPlots(long ButtonNum);
	DECLARE_EVENTSINK_MAP()
	DECLARE_MESSAGE_MAP()
};

#endif

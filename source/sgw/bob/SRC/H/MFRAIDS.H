#if !defined(AFX_MFRAIDS_H__929DEE40_9847_11D3_8ADC_00A0D21BD395__INCLUDED_)
#define AFX_MFRAIDS_H__929DEE40_9847_11D3_8ADC_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class MapFiltersRaids : public RowanDialog
{
public:
	static RDialog* Make();
	~MapFiltersRaids();
	void BobSync();

	MapFiltersRaids(CWnd* pParent = NULL);

	enum { IDD = IDD_MAPFILTERS_RAIDS };
	CRButton	m_IDC_LWARROWS;
	CRButton	m_IDC_RAFINTERCEPTS;
	CRButton	m_IDC_RAFPATROLS;
	CRButton	m_IDC_RAFROUTELINES;
	CRRadio	m_IDC_RRADIO_PLOTS;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
	void 	Refresh();

	afx_msg void OnClickedLwarrows();
	afx_msg void OnClickedRafintercepts();
	afx_msg void OnClickedRafpatrols();
	afx_msg void OnClickedRafroutelines();
	afx_msg void OnOK();
	virtual BOOL OnInitDialog();
	afx_msg void OnSelectedRradioPlots(long ButtonNum);
	DECLARE_EVENTSINK_MAP()
	DECLARE_MESSAGE_MAP()
};

#endif

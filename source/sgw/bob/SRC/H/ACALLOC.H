#include "bob_screens.h"
#if !defined(AFX_ACALLOC_H__B5583A80_8645_11D3_8ADB_00A0D21BD395__INCLUDED_)
#define AFX_ACALLOC_H__B5583A80_8645_11D3_8ADB_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class AircraftAllocation : public RowanDialog
{
public:
	static RDialog* Make();
	~AircraftAllocation();
	std::string BobScrJson();
	void BobScrOpen();
	void BobScrEvent();

	AircraftAllocation(CWnd* pParent = NULL);

	enum { IDD = IDD_ACALLOC };
	CRStatic	m_IDC_STATIC_AIRCRAFT0;
	CRStatic	m_IDC_STATIC_AIRCRAFT1;
	CRStatic	m_IDC_STATIC_AIRCRAFT2;
	CRStatic	m_IDC_STATIC_AIRCRAFT3;
	CRStatic	m_IDC_STATIC_AIRCRAFT4;
	CRStatic	m_IDC_STATIC_AIRCRAFT5;
	CRStatic	m_IDC_STATIC_AIRFIELD0;
	CRStatic	m_IDC_STATIC_AIRFIELD1;
	CRStatic	m_IDC_STATIC_AIRFIELD2;
	CRStatic	m_IDC_STATIC_AIRFIELD3;
	CRStatic	m_IDC_STATIC_AIRFIELD4;
	CRStatic	m_IDC_STATIC_AIRFIELD5;
	CRStatic	m_IDC_STATIC_ETA0;
	CRStatic	m_IDC_STATIC_ETA1;
	CRStatic	m_IDC_STATIC_ETA2;
	CRStatic	m_IDC_STATIC_ETA3;
	CRStatic	m_IDC_STATIC_ETA4;
	CRStatic	m_IDC_STATIC_ETA5;
	CRStatic	m_IDC_STATIC_RATE0;
	CRStatic	m_IDC_STATIC_RATE1;
	CRStatic	m_IDC_STATIC_RATE2;
	CRStatic	m_IDC_STATIC_RATE3;
	CRStatic	m_IDC_STATIC_RATE4;
	CRStatic	m_IDC_STATIC_RATE5;
	CRStatic	m_IDC_RSTATICCTRL1;
	CRCombo	m_IDC_COMBO_SQUAD0;
	CRCombo	m_IDC_COMBO_SQUAD1;
	CRCombo	m_IDC_COMBO_SQUAD2;
	CRCombo	m_IDC_COMBO_SQUAD3;
	CRCombo	m_IDC_COMBO_SQUAD4;
	CRCombo	m_IDC_COMBO_SQUAD5;
	CRSpinBut	m_IDC_SPIN_REQUIREMENT0;
	CRSpinBut	m_IDC_SPIN_REQUIREMENT1;
	CRSpinBut	m_IDC_SPIN_REQUIREMENT2;
	CRSpinBut	m_IDC_SPIN_REQUIREMENT3;
	CRSpinBut	m_IDC_SPIN_REQUIREMENT4;
	CRSpinBut	m_IDC_SPIN_REQUIREMENT5;
	CRStatic	m_IDC_STAIC_READY0;
	CRStatic	m_IDC_STAIC_READY1;
	CRStatic	m_IDC_STAIC_READY2;
	CRStatic	m_IDC_STAIC_READY3;
	CRStatic	m_IDC_STAIC_READY4;
	CRStatic	m_IDC_STAIC_READY5;
	CRStatic  m_IDC_STATICPRODUCTIONPAUSED;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
	void	SetSide();
	void FillOneSqCombo(int i);
	void FillSqCombo();
	void RefreshOneLine(int sqd) ;
	void Refresh();



	int actoalloc[6];
	virtual BOOL OnInitDialog();
	afx_msg void OnTextChangedSpinRequirement0(int id, LPCTSTR caption, short Index);
	afx_msg void OnTextChangedComboSquad0(int id, LPCTSTR Caption, short index);
	DECLARE_EVENTSINK_MAP()
	DECLARE_MESSAGE_MAP()
};

#endif

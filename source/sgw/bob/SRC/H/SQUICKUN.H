#if !defined(AFX_SQUICKUN_H__C77A1F61_FB06_11D1_A5A3_0040052179B6__INCLUDED_)
#define AFX_SQUICKUN_H__C77A1F61_FB06_11D1_A5A3_0040052179B6__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

struct	QuickFields;
class CSQuickLine : public RowanDialog
{
public:
	CSQuickLine(int side,int wave,int group,CWnd* pParent = NULL);
	void	SetIconPressed(bool turnon);
	QuickFields*	fields;
	void	RecalcFlightsCombo(int spares);
	void SetVariableBits(bool Icanbeplayer=true);

	int aclines[10];
	enum { IDD = IDD_SQUICKSET };
	CRStatic	m_IDC_GRPDESC;
	CRCombo	m_IDC_FLIGHTS;
	CRCombo	m_IDC_TYPE;
	CRCombo	m_IDC_ALT;
	CRCombo	m_IDC_SKILL;
	CRButton	m_IDC_PILOTEDFLAG;
	CRStatic	m_IDC_RSTATICCTRL41;
	CRStatic	m_IDC_RSTATICCTRL42;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	afx_msg void OnTextChangedType(LPCTSTR text, short index);
	afx_msg void OnTextChangedSkill(LPCTSTR text, short index);
	afx_msg void OnTextChangedFlights(LPCTSTR text, short index);
	afx_msg void OnTextChangedAlt(LPCTSTR text, short index);
	virtual BOOL OnInitDialog();
	afx_msg void OnCancelMode();
	afx_msg void OnClickedPilotedflag();
	afx_msg void OnDestroy();
	DECLARE_EVENTSINK_MAP()
	DECLARE_MESSAGE_MAP()
	BOOL OnInitDialog2();
};

#endif


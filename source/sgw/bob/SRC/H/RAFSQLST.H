#include "bob_screens.h"
#if !defined(AFX_RAFSQLST_H__F3F730E0_9769_11D3_8ADC_00A0D21BD395__INCLUDED_)
#define AFX_RAFSQLST_H__F3F730E0_9769_11D3_8ADC_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class RAFSquadList : public RowanDialog
{
public:
	~RAFSquadList();
	void BobScrOpen();
	void BobScrEvent();
	std::string BobScrJson();
	static RDialog* Make();

	RAFSquadList(CWnd* pParent = NULL);

	enum { IDD = IDD_RAFSQUADLIST };
	CRListBox	m_IDC_RLISTBOXCTRL1;
	CRCombo	m_IDC_RCOMBOAIRCRAFT;
	CRCombo	m_IDC_RCOMBOGROUP;
	CRCombo	m_IDC_RCOMBOREADINESS;
	CRSpinBut	m_IDC_RSPINBUT_MINAC;
	CRSpinBut	m_IDC_RSPINBUT_MINPILOTS;
	CRSpinBut	m_IDC_RSPINBUT_CAT;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
	enum	{MAX_SQUAD = 100};
	void	RefreshOneLine(int i);
	void	RefreshList();
	int		Squadron[MAX_SQUAD];
	int maxsquads;
  	void	FillList();

	virtual BOOL OnInitDialog();
	afx_msg void OnSelectRlistboxctrl1(long row, long column);
	afx_msg void OnTextChangedRcomboaircraft(LPCTSTR Caption, short index);
	afx_msg void OnTextChangedRcombogroup(LPCTSTR Caption, short index);
	afx_msg void OnTextChangedRcomboreadiness(LPCTSTR Caption, short index);
	afx_msg void OnTextChangedRspinbutMinac(LPCTSTR caption, short Index);
	afx_msg void OnTextChangedRspinbutMinpilots(LPCTSTR caption, short Index);
	afx_msg void OnTextChangedRspinbutCat(LPCTSTR caption, short Index);
	DECLARE_EVENTSINK_MAP()
	DECLARE_MESSAGE_MAP()
};

#endif

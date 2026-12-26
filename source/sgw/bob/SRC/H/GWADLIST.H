#include "bob_screens.h"
#if !defined(AFX_GWADLIST_H__D7431D00_B6D7_11D3_8ADC_00A0D21BD395__INCLUDED_)
#define AFX_GWADLIST_H__D7431D00_B6D7_11D3_8ADC_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class GeschwaderList : public RowanDialog
{
public:
	~GeschwaderList();
	void BobScrOpen();
	void BobScrEvent();
	std::string BobScrJson();
	static RDialog* Make();

	GeschwaderList(CWnd* pParent = NULL);

	enum { IDD = IDD_LWGESCHWADERLIST };
	CRCombo	m_IDC_RCOMBOGESCHWADER;
	CRListBox	m_IDC_RLISTBOXCTRL1;
	CRCombo	m_IDC_RCOMBOFLOTTE;
	CRSpinBut	m_IDC_RSPINBUT_MINAC;
	CRSpinBut	m_IDC_RSPINBUT_CAT;
	CRSpinBut	m_IDC_RSPINBUT_MINPILOTS;
	CRCombo	m_IDC_RCOMBOREADINESS;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
	enum	{MAX_SQUAD = 100};
	void	RefreshOneLine(int i);
	void	RefreshList();
	int		Squadron[MAX_SQUAD];
	int maxsquads;
  	void	FillList();

	afx_msg void OnTextChangedRspinbutMinpilots(LPCTSTR caption, short Index);
	afx_msg void OnTextChangedRspinbutMinac(LPCTSTR caption, short Index);
	afx_msg void OnTextChangedRspinbutCat(LPCTSTR caption, short Index);
	afx_msg void OnTextChangedRcomboreadiness(LPCTSTR Caption, short index);
	afx_msg void OnTextChangedRcombogeschwader(LPCTSTR Caption, short index);
	afx_msg void OnTextChangedRcomboflotte(LPCTSTR Caption, short index);
	virtual BOOL OnInitDialog();
	afx_msg void OnSelectRlistboxctrl1(long row, long column);
	DECLARE_EVENTSINK_MAP()
	DECLARE_MESSAGE_MAP()
};

#endif

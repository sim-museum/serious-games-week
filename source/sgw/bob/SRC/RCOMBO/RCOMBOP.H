#if !defined(AFX_RCOMBOP_H__737CB0D8_B42B_11D1_A1F0_444553540000__INCLUDED_)
#define AFX_RCOMBOP_H__737CB0D8_B42B_11D1_A1F0_444553540000__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

class CRComboPropPage : public COlePropertyPage
{
	DECLARE_DYNCREATE(CRComboPropPage)
	DECLARE_OLECREATE_EX(CRComboPropPage)

public:
	CRComboPropPage();

	enum { IDD = IDD_PROPPAGE_RCOMBO };
	CComboBox	m_ComboFont;
	long	m_ListboxLength;
	int		m_Style;
	int		m_FontNum;
	BOOL	m_NewJimVar;

protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
	afx_msg void OnSelchangeStylecombo();
	DECLARE_MESSAGE_MAP()

};

#endif

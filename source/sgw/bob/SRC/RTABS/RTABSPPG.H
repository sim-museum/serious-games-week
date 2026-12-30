#if !defined(AFX_RTABSPPG_H__4A1E1995_8B31_11D1_A1F0_444553540000__INCLUDED_)
#define AFX_RTABSPPG_H__4A1E1995_8B31_11D1_A1F0_444553540000__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

class CRTabsPropPage : public COlePropertyPage
{
	DECLARE_DYNCREATE(CRTabsPropPage)
	DECLARE_OLECREATE_EX(CRTabsPropPage)

public:
	CRTabsPropPage();

	enum { IDD = IDD_PROPPAGE_RTABS };
	CComboBox	m_FontCombo;
	int		m_FontNum;
	BOOL	m_SetShadow;

protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
	DECLARE_MESSAGE_MAP()

};

#endif

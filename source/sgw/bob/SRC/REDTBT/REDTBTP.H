#if !defined(AFX_REDTBTPPG_H__461A1FF2_B81B_11D1_A1F0_444553540000__INCLUDED_)
#define AFX_REDTBTPPG_H__461A1FF2_B81B_11D1_A1F0_444553540000__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

class CREdtBtPropPage : public COlePropertyPage
{
	DECLARE_DYNCREATE(CREdtBtPropPage)
	DECLARE_OLECREATE_EX(CREdtBtPropPage)

public:
	CREdtBtPropPage();

	enum { IDD = IDD_PROPPAGE_REDTBT };
	CComboBox	m_FontCtrl;
	int		m_FontNum;
	BOOL	m_Shadow;

protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
	DECLARE_MESSAGE_MAP()

};

#endif

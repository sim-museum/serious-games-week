#if !defined(AFX_REDITPPG_H__499E2BF5_AC32_11D1_A1F0_444553540000__INCLUDED_)
#define AFX_REDITPPG_H__499E2BF5_AC32_11D1_A1F0_444553540000__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

class CREditPropPage : public COlePropertyPage
{
	DECLARE_DYNCREATE(CREditPropPage)
	DECLARE_OLECREATE_EX(CREditPropPage)

public:
	CREditPropPage();

	enum { IDD = IDD_PROPPAGE_REDIT };
	CComboBox	m_FontCtrl;
	int	m_FontNum;
	BOOL	m_Shadow;

protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
	DECLARE_MESSAGE_MAP()

};

#endif

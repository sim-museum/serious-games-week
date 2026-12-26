#if !defined(AFX_RSTATICP_H__C42BAC4C_CA3C_11D1_A1F0_444553540000__INCLUDED_)
#define AFX_RSTATICP_H__C42BAC4C_CA3C_11D1_A1F0_444553540000__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

class CRStaticPropPage : public COlePropertyPage
{
	DECLARE_DYNCREATE(CRStaticPropPage)
	DECLARE_OLECREATE_EX(CRStaticPropPage)

public:
	CRStaticPropPage();

	enum { IDD = IDD_PROPPAGE_RSTATIC };
	long	m_FontNum;
	BOOL	m_UpdateCaption;

protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
	DECLARE_MESSAGE_MAP()

};

#endif

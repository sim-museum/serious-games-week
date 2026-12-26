#if !defined(AFX_RRADIOP_H__7EBC74F3_0F3C_11D2_A1F0_0080C8582DE4__INCLUDED_)
#define AFX_RRADIOP_H__7EBC74F3_0F3C_11D2_A1F0_0080C8582DE4__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

class CRRadioPropPage : public COlePropertyPage
{
	DECLARE_DYNCREATE(CRRadioPropPage)
	DECLARE_OLECREATE_EX(CRRadioPropPage)

public:
	CRRadioPropPage();

	enum { IDD = IDD_PROPPAGE_RRADIO };
	long	m_cols;
	long	m_FontNum;
	long	m_ColumnWidth;

protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
	DECLARE_MESSAGE_MAP()

};

#endif

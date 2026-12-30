#if !defined(AFX_RTICKBXP_H__840ED4B6_CF9B_11D1_A1F0_0080C8582DE4__INCLUDED_)
#define AFX_RTICKBXP_H__840ED4B6_CF9B_11D1_A1F0_0080C8582DE4__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

class CRTickBoxPropPage : public COlePropertyPage
{
	DECLARE_DYNCREATE(CRTickBoxPropPage)
	DECLARE_OLECREATE_EX(CRTickBoxPropPage)

public:
	CRTickBoxPropPage();

	enum { IDD = IDD_PROPPAGE_RTICKBOX };
	long	m_FontNum;

protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
	DECLARE_MESSAGE_MAP()

};

#endif

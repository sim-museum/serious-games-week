#if !defined(AFX_RJOYCFGP_H__1B499F7A_C31E_11D1_A1F0_444553540000__INCLUDED_)
#define AFX_RJOYCFGP_H__1B499F7A_C31E_11D1_A1F0_444553540000__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

class CRJoyCfgPropPage : public COlePropertyPage
{
	DECLARE_DYNCREATE(CRJoyCfgPropPage)
	DECLARE_OLECREATE_EX(CRJoyCfgPropPage)

public:
	CRJoyCfgPropPage();

	enum { IDD = IDD_PROPPAGE_RJOYCFG };

protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
	DECLARE_MESSAGE_MAP()

};

#endif

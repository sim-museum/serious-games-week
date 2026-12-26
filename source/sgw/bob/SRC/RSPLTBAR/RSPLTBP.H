#if !defined(AFX_RSPLTBARPPG_H__0542BF55_88DF_11D1_A1F0_444553540000__INCLUDED_)
#define AFX_RSPLTBARPPG_H__0542BF55_88DF_11D1_A1F0_444553540000__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

class CRSpltBarPropPage : public COlePropertyPage
{
	DECLARE_DYNCREATE(CRSpltBarPropPage)
	DECLARE_OLECREATE_EX(CRSpltBarPropPage)

public:
	CRSpltBarPropPage();

	enum { IDD = IDD_PROPPAGE_RSPLTBAR };

protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
	DECLARE_MESSAGE_MAP()

};

#endif

#if !defined(AFX_RSCRLBARPPG_H__505AEE55_6A66_11D1_A1F0_444553540000__INCLUDED_)
#define AFX_RSCRLBARPPG_H__505AEE55_6A66_11D1_A1F0_444553540000__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

class CRScrlBarPropPage : public COlePropertyPage
{
	DECLARE_DYNCREATE(CRScrlBarPropPage)
	DECLARE_OLECREATE_EX(CRScrlBarPropPage)

public:
	CRScrlBarPropPage();

	enum { IDD = IDD_PROPPAGE_RSCRLBAR };

protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
	DECLARE_MESSAGE_MAP()

};

#endif

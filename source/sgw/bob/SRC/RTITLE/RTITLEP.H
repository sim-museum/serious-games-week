#if !defined(AFX_RTITLEPPG_H__008F23F8_9243_11D1_A1F0_444553540000__INCLUDED_)
#define AFX_RTITLEPPG_H__008F23F8_9243_11D1_A1F0_444553540000__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

class CRTitlePropPage : public COlePropertyPage
{
	DECLARE_DYNCREATE(CRTitlePropPage)
	DECLARE_OLECREATE_EX(CRTitlePropPage)

public:
	CRTitlePropPage();

	enum { IDD = IDD_PROPPAGE_RTITLE };

protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
	DECLARE_MESSAGE_MAP()

};

#endif

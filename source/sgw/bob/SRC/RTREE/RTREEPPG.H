#if !defined(AFX_RTREEPPG_H__E8CBAEBD_85C1_11D1_A1F0_444553540000__INCLUDED_)
#define AFX_RTREEPPG_H__E8CBAEBD_85C1_11D1_A1F0_444553540000__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

class CRTreePropPage : public COlePropertyPage
{
	DECLARE_DYNCREATE(CRTreePropPage)
	DECLARE_OLECREATE_EX(CRTreePropPage)

public:
	CRTreePropPage();

	enum { IDD = IDD_PROPPAGE_RTREE };
	long	m_lBoxWidth;
	long	m_lBoxHeight;
	long	m_lDepth;
	long	m_lGapWidth;

protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
	DECLARE_MESSAGE_MAP()

};

#endif

#if !defined(AFX_RLISTBOXPPG_H__90B5EDB6_666F_11D1_A1F0_444553540000__INCLUDED_)
#define AFX_RLISTBOXPPG_H__90B5EDB6_666F_11D1_A1F0_444553540000__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

class CRListBoxPropPage : public COlePropertyPage
{
	DECLARE_DYNCREATE(CRListBoxPropPage)
	DECLARE_OLECREATE_EX(CRListBoxPropPage)

public:
	CRListBoxPropPage();

	enum { IDD = IDD_PROPPAGE_RLISTBOX };
	BOOL	m_bIsStripey;
	BOOL	m_lines;
	BOOL	m_bLockLeftColumn;
	BOOL	m_bLockTopRow;
	BOOL	m_bDragAndDrop;
	long	m_FontNum;
	BOOL	m_bBlackboard;
	long	m_FontNum2;
	BOOL	m_bLines2;
	BOOL	m_bSelectWholeRows;
	BOOL	m_border;
	long	m_horzSeperation;
	long	m_vertSeperation;
	BOOL	m_Centred;

protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
	DECLARE_MESSAGE_MAP()

};

#endif

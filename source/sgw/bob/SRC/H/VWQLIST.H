#if !defined(AFX_VWQLIST_H__4CD00AA1_57B7_11D2_9FD5_D0EC00C10000__INCLUDED_)
#define AFX_VWQLIST_H__4CD00AA1_57B7_11D2_9FD5_D0EC00C10000__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

struct	QuickFields;
class CViewQList : public RowanDialog
{
public:
	CViewQList(int side,int wave,int group,CWnd* pParent = NULL);

	QuickFields*	fields;

	enum { IDD = IDD_VIEWQLIST };
	CRStatic	m_IDC_GRPDESC;
	CRStatic	m_IDC_TYPE;
	CRStatic	m_IDC_FLIGHTS;
	CRStatic	m_IDC_ALT;
	CRStatic	m_IDC_SKILL;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	virtual BOOL OnInitDialog();
	DECLARE_MESSAGE_MAP()
};

#endif


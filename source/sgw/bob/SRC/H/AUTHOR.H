#if !defined(AFX_AUTHOR_H__EF9ACC83_C4D6_11D1_A5A3_0040052179B6__INCLUDED_)
#define AFX_AUTHOR_H__EF9ACC83_C4D6_11D1_A5A3_0040052179B6__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

class CAuthorise : public RowanDialog
{
public:
	CAuthorise(CWnd* pParent = NULL);

	enum { IDD = IDD_TRG_ASSET };
	CRButton	m_IDJ_TITLE;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	afx_msg int OnCreate(LPCREATESTRUCT lpCreateStruct);
	virtual BOOL OnInitDialog();
	DECLARE_MESSAGE_MAP()
};

#endif

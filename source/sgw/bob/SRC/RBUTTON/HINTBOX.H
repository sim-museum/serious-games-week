#if !defined(AFX_HINTBOX_H__3F900B41_43D7_11D2_A5A3_0040052179B6__INCLUDED_)
#define AFX_HINTBOX_H__3F900B41_43D7_11D2_A5A3_0040052179B6__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

class CHintBox : public CDialog
{
public:
	CHintBox(CWnd* pParent = NULL);
	CString* m_pString;

	enum { IDD = IDD_HINTBOX };

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	afx_msg BOOL OnEraseBkgnd(CDC* pDC);
	DECLARE_MESSAGE_MAP()
};

#endif

#if !defined(AFX_RDEMPTYD_H__505728C2_2797_11D2_83A5_00004760763D__INCLUDED_)
#define AFX_RDEMPTYD_H__505728C2_2797_11D2_83A5_00004760763D__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

class RDEmptyD : public RowanDialog
{
public:
	RDEmptyD(CWnd* pParent = NULL);

	enum { IDD = IDDS_EMPTYDIAL };

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	afx_msg BOOL OnSetCursor(CWnd* pWnd, UINT nHitTest, UINT message);
	afx_msg void OnMove(int x, int y);
	afx_msg void OnSize(UINT nType, int cx, int cy);
	DECLARE_MESSAGE_MAP()
};

#endif


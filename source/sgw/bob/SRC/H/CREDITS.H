#if !defined(AFX_Credits_H__C6FA28C2_3E98_11D2_A5A3_0040052179B6__INCLUDED_)
#define AFX_Credits_H__C6FA28C2_3E98_11D2_A5A3_0040052179B6__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

class CCredits : public RowanDialog
{
public:
	CCredits(int thestring,CWnd* pParent = NULL);
	UINT m_timerID;
	int strnum;
	enum { IDD = IDD_CREDITS };
	CRStatic	m_IDC_SDETAIL1;
	CRStatic	m_IDC_SDETAIL9;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
	int		creds;
	int		numcr;

	virtual BOOL OnInitDialog();
	afx_msg void OnTimer(UINT nIDEvent);
	afx_msg void OnLButtonDown(UINT nFlags, CPoint point);
	afx_msg void OnLButtonUp(UINT nFlags, CPoint point);
	MSG2_0(OnGetXYOffset);
	DECLARE_MESSAGE_MAP()
};

#endif



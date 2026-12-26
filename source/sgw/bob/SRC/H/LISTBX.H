#if !defined(AFX_LISTBX_H__F27EF061_C95A_11D1_A1F0_444553540000__INCLUDED_)
#define AFX_LISTBX_H__F27EF061_C95A_11D1_A1F0_444553540000__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

class CListBx : public CDialog
{
public:

	CListBx(CWnd* pParent = NULL);
	CWnd* m_pCombo;

	enum { IDD = IDDS_LISTBOX };

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	afx_msg void OnKillFocus(CWnd* pNewWnd);
	afx_msg BOOL OnEraseBkgnd(CDC* pDC);
	afx_msg void OnActivate(UINT nState, CWnd* pWndOther, BOOL bMinimized);
	afx_msg void OnSelectRlistboxctrl1(long row, long column);
	DECLARE_EVENTSINK_MAP()
	afx_msg void OnPlaySound(int filenum);
	afx_msg int  OnGetArtWork();
	DECLARE_MESSAGE_MAP()
	MSG2_1v(OnPlaySound);
	MSG2_0(OnGetArtWork);
};

#endif

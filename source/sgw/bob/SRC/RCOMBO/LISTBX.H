#if !defined(AFX_LISTBX_H__F27EF061_C95A_11D1_A1F0_444553540000__INCLUDED_)
#define AFX_LISTBX_H__F27EF061_C95A_11D1_A1F0_444553540000__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif
class CRComboCtrl;

class CListBx : public CDialog
{
public:
	CListBx(CWnd* pParent = NULL);
	CRComboCtrl* m_pCombo;

	enum { IDD = IDD_LISTBOX };

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	afx_msg void OnKillFocus(CWnd* pNewWnd);
	afx_msg BOOL OnEraseBkgnd(CDC* pDC);
	afx_msg void OnActivate(UINT nState, CWnd* pWndOther, BOOL bMinimized);
	afx_msg void OnSelectRlistboxctrl1(long row, long column);
	DECLARE_EVENTSINK_MAP()
	DECLARE_MESSAGE_MAP()
};

#endif

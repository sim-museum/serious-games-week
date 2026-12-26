#if !defined(AFX_RMDLDLG_H__8ADE6461_6818_11D2_A1F0_0080C8582DE4__INCLUDED_)
#define AFX_RMDLDLG_H__8ADE6461_6818_11D2_A1F0_0080C8582DE4__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

#include "GLOBDEFS.H"
#include "FILES.G"
class fileblock;

class RMdlDlg : public CDialog
{
public:
	enum	{m_scalingfactor=1};
	RMdlDlg(CWnd* pParent = NULL);
	FileNum m_artnum;
#if defined(BOB_LINUX)
	virtual int DoModal();
#endif
	fileblock* m_pfileblock;
	CString m_TitleID;
	CString m_MessageID;
	UINT m_Button0ID;
	UINT m_Button1ID;
	UINT m_Button2ID;
	CPoint m_point;
	BOOL m_lbuttondown;

	enum { IDD = IDDS_MODAL_DIALOG };
	CRButton	m_IDJ_TITLE;
	CRButton	m_IDC_OK;
	CRButton	m_IDC_CANCEL;
	CRButton	m_IDC_RETRY;
	CRStatic	m_IDC_MESSAGE_TEXT;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	afx_msg void OnClickedOk();
	afx_msg void OnClickedRetry();
	afx_msg void OnClickedCancel();
	virtual BOOL OnInitDialog();
	afx_msg void OnPaint();
	afx_msg void OnLButtonDown(UINT nFlags, CPoint point);
	afx_msg void OnMouseMove(UINT nFlags, CPoint point);
	afx_msg void OnLButtonUp(UINT nFlags, CPoint point);
	afx_msg BOOL OnEraseBkgnd(CDC* pDC);
	DECLARE_EVENTSINK_MAP()
	#include  "RDIALMSG.H"

	DECLARE_MESSAGE_MAP()
};

#endif

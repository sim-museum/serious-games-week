#if !defined(AFX_SCALEBAR_H__E28110A1_DAB5_11D1_A1F0_0080C8582DE4__INCLUDED_)
#define AFX_SCALEBAR_H__E28110A1_DAB5_11D1_A1F0_0080C8582DE4__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif
#include "RTOOLBAR.H"

class CScaleBar : public CRToolBar
{
public:
	CScaleBar(CWnd* pParent = NULL);
	CPoint m_oldPoint;
	float m_oldzoom;
	BOOL m_RButtonDown;
	afx_msg FileNum OnGetArt();
	enum { IDD = IDDT_SCALE };

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	afx_msg BOOL OnEraseBkgnd(CDC* pDC);
	afx_msg void OnPaint();
	afx_msg void OnRButtonDown(UINT nFlags, CPoint point);
	afx_msg void OnRButtonUp(UINT nFlags, CPoint point);
	afx_msg void OnMouseMove(UINT nFlags, CPoint point);
	afx_msg void OnSize(UINT nType, int cx, int cy);
	afx_msg void OnLButtonDown(UINT nFlags, CPoint point);
	afx_msg void OnLButtonUp(UINT nFlags, CPoint point);
	DECLARE_MESSAGE_MAP()
};

#endif

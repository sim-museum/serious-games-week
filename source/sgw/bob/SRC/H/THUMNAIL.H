#if !defined(AFX_THUMBNAIL_H__35FD12E1_34C3_11D1_A1F0_444553540000__INCLUDED_)
#define AFX_THUMBNAIL_H__35FD12E1_34C3_11D1_A1F0_444553540000__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif
#include "FILES.G"

class CThumbnail : public RowanDialog
{
#if defined(BOB_LINUX)
	friend struct BobMapTools;
#endif
public:
	void UpdateView();
	void InvalidateMapOnly();
	void DrawScaledBitmap(CDC* pDC, FileNum filenum, int left, int top, int width, int height);
	CSize m_boxSize;
	CPoint m_point;
	BOOL m_LButtonDown;
	FileNum filenum;
	CThumbnail(CWnd* pParent = NULL);

	enum { IDD = IDD_THUMBNAIL };
	CRButton	m_IDJ_TITLE;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	afx_msg void OnClose();
	afx_msg void OnSize(UINT nType, int cx, int cy);
	afx_msg void OnLButtonDown(UINT nFlags, CPoint point);
	afx_msg void OnLButtonUp(UINT nFlags, CPoint point);
	afx_msg void OnMouseMove(UINT nFlags, CPoint point);
	afx_msg BOOL OnEraseBkgnd(CDC* pDC);
	afx_msg void OnPaint();
	DECLARE_MESSAGE_MAP()
};

#endif

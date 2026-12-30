#if !defined(AFX_RSCRLBARCTL_H__505AEE53_6A66_11D1_A1F0_444553540000__INCLUDED_)
#define AFX_RSCRLBARCTL_H__505AEE53_6A66_11D1_A1F0_444553540000__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

#include "DOSDEFS.H"
#include "FILES.G"

class CRScrlBarCtrl : public COleControl
{
	DECLARE_DYNCREATE(CRScrlBarCtrl)

public:
	static BOOL m_bDrawing;
	CRScrlBarCtrl();

	public:
	virtual void OnDraw(CDC* pdc, const CRect& rcBounds, const CRect& rcInvalid);
	virtual void DoPropExchange(CPropExchange* pPX);
	virtual void OnResetState();

protected:
	~CRScrlBarCtrl();

	BEGIN_OLEFACTORY(CRScrlBarCtrl)
		virtual BOOL VerifyUserLicense();
		virtual BOOL GetLicenseKey(DWORD, BSTR FAR*);
	END_OLEFACTORY(CRScrlBarCtrl)

	DECLARE_OLETYPELIB(CRScrlBarCtrl)
	DECLARE_PROPPAGEIDS(CRScrlBarCtrl)
	DECLARE_OLECTLTYPE(CRScrlBarCtrl)

	afx_msg void OnLButtonDown(UINT nFlags, CPoint point);
	afx_msg void OnLButtonDblClk(UINT nFlags, CPoint point);
	afx_msg void OnMouseMove(UINT nFlags, CPoint point);
	afx_msg void OnLButtonUp(UINT nFlags, CPoint point);
	afx_msg BOOL OnSetCursor(CWnd* pWnd, UINT nHitTest, UINT message);
	afx_msg void OnTimer(UINT nIDEvent);
	DECLARE_MESSAGE_MAP()

	afx_msg long GetMinValue();
	afx_msg void SetMinValue(long nNewValue);
	afx_msg long GetMaxValue();
	afx_msg void SetMaxValue(long nNewValue);
	afx_msg long GetStepSize();
	afx_msg void SetStepSize(long nNewValue);
	afx_msg BOOL GetHorzAlign();
	afx_msg void SetHorzAlign(BOOL bNewValue);
	afx_msg long GetParentPointer();
	afx_msg void SetParentPointer(long nNewValue);
	afx_msg long GetPageSize();
	afx_msg void SetPageSize(long nNewValue);
	afx_msg long GetScrollPos();
	afx_msg void SetScrollPos(long nNewValue);
	afx_msg BOOL GetUseMessagesInsteadOfEvents();
	afx_msg void SetUseMessagesInsteadOfEvents(BOOL bNewValue);
	afx_msg long GetFileNumOffset();
	afx_msg void SetFileNumOffset(long nNewValue);
	afx_msg void Move(long left, long top, long right, long bottom);
	DECLARE_DISPATCH_MAP()

	void FireScroll(long nPos)
		{FireEvent(eventidScroll,EVENT_PARAM(VTS_I4), nPos);}
	DECLARE_EVENT_MAP()

public:
	void DoFireScroll();
	int m_button;
	BOOL m_bHorzAlign;
	long m_FileNumOffset;
	long m_lStepSize;
	long m_lMaxValue;
	long m_lMinValue;
	long m_iScrollPos;
	int m_timerID;
	CPoint m_point;
	long m_offset;
	long m_pagesize;
	HWND m_parenthWnd;
	BOOL m_bUseMessagesInsteadOfEvents;
	void DrawBitmap(FileNum filenum,CDC* pdc,int x,int y);
	void DrawTransparentBitmap(int filenum,CDC * pDC,int x, int y);
	void DrawTiledBitmap(FileNum filenum,CDC* pdc,int x,int y,int length);
	void MergeDCs(CDC* sourceDC, CDC* destDC);

	enum {
	dispidMinValue = 1L,
	dispidMaxValue = 2L,
	dispidStepSize = 3L,
	dispidHorzAlign = 4L,
	dispidParentPointer = 5L,
	dispidPageSize = 6L,
	dispidScrollPos = 7L,
	dispidUseMessagesInsteadOfEvents = 8L,
	dispidFileNumOffset = 9L,
	dispidMove = 10L,
	eventidScroll = 1L,
	};
};

#endif

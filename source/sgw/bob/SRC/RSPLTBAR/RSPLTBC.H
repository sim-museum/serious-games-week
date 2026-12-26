#if !defined(AFX_RSPLTBARCTL_H__0542BF53_88DF_11D1_A1F0_444553540000__INCLUDED_)
#define AFX_RSPLTBARCTL_H__0542BF53_88DF_11D1_A1F0_444553540000__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

class CRSpltBarCtrl : public COleControl
{
	DECLARE_DYNCREATE(CRSpltBarCtrl)

public:
	CRSpltBarCtrl();

	public:
	virtual void OnDraw(CDC* pdc, const CRect& rcBounds, const CRect& rcInvalid);
	virtual void DoPropExchange(CPropExchange* pPX);
	virtual void OnResetState();

protected:
	~CRSpltBarCtrl();

	BEGIN_OLEFACTORY(CRSpltBarCtrl)
		virtual BOOL VerifyUserLicense();
		virtual BOOL GetLicenseKey(DWORD, BSTR FAR*);
	END_OLEFACTORY(CRSpltBarCtrl)

	DECLARE_OLETYPELIB(CRSpltBarCtrl)
	DECLARE_PROPPAGEIDS(CRSpltBarCtrl)
	DECLARE_OLECTLTYPE(CRSpltBarCtrl)

	afx_msg void OnLButtonDown(UINT nFlags, CPoint point);
	afx_msg void OnLButtonUp(UINT nFlags, CPoint point);
	afx_msg void OnMouseMove(UINT nFlags, CPoint point);
	DECLARE_MESSAGE_MAP()

	afx_msg long GetTopLeftWindow();
	afx_msg void SetTopLeftWindow(long nNewValue);
	afx_msg long GetBottomRightWindow();
	afx_msg void SetBottomRightWindow(long nNewValue);
	DECLARE_DISPATCH_MAP()

	DECLARE_EVENT_MAP()

public:
	CWnd* m_pTopLeftWindow;
	CWnd* m_pBottomRightWindow;
	BOOL m_LButtonDown;
	CPoint m_point;
	enum {
	dispidTopLeftWindow = 1L,
	dispidBottomRightWindow = 2L,
	};
};

#endif

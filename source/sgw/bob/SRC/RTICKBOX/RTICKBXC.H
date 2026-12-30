#if !defined(AFX_RTICKBXC_H__840ED4B4_CF9B_11D1_A1F0_0080C8582DE4__INCLUDED_)
#define AFX_RTICKBXC_H__840ED4B4_CF9B_11D1_A1F0_0080C8582DE4__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

class CRTickBoxCtrl : public COleControl
{
	DECLARE_DYNCREATE(CRTickBoxCtrl)

public:
	CRTickBoxCtrl();

	public:
	virtual void OnDraw(CDC* pdc, const CRect& rcBounds, const CRect& rcInvalid);
	virtual void DoPropExchange(CPropExchange* pPX);
	virtual void OnResetState();
	virtual void OnTextChanged();

protected:
	static BOOL m_bDrawing;
	int m_curPos;
	long m_FontNum;
	CBitmap m_yes;
	CBitmap m_no;
	BOOL m_state;
	~CRTickBoxCtrl();

	BEGIN_OLEFACTORY(CRTickBoxCtrl)
		virtual BOOL VerifyUserLicense();
		virtual BOOL GetLicenseKey(DWORD, BSTR FAR*);
	END_OLEFACTORY(CRTickBoxCtrl)

	DECLARE_OLETYPELIB(CRTickBoxCtrl)
	DECLARE_PROPPAGEIDS(CRTickBoxCtrl)
	DECLARE_OLECTLTYPE(CRTickBoxCtrl)

	afx_msg void OnLButtonDown(UINT nFlags, CPoint point);
	DECLARE_MESSAGE_MAP()

	afx_msg BOOL GetState();
	afx_msg void SetState(BOOL bNewValue);
	afx_msg long GetFontNum();
	afx_msg void SetFontNum(long nNewValue);
	DECLARE_DISPATCH_MAP()

	DECLARE_EVENT_MAP()

public:
	enum {
	dispidState = 1L,
	dispidFontNum = 2L,
	};
};

#endif

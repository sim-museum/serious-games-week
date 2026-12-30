#if !defined(AFX_RSTATICC_H__C42BAC4A_CA3C_11D1_A1F0_444553540000__INCLUDED_)
#define AFX_RSTATICC_H__C42BAC4A_CA3C_11D1_A1F0_444553540000__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

#include "DOSDEFS.H"
#include "FILES.G"

class CRStaticCtrl : public COleControl
{
	DECLARE_DYNCREATE(CRStaticCtrl)

public:
	CRStaticCtrl();

	public:
	virtual void OnDraw(CDC* pdc, const CRect& rcBounds, const CRect& rcInvalid);
	virtual void DoPropExchange(CPropExchange* pPX);
	virtual void OnResetState();
	virtual void OnTextChanged();

protected:
	static BOOL m_bDrawing;
	long m_FontNum;
	CString m_string;
	long m_ResourceNumber;
	OLE_COLOR m_ShadowColor;
	FileNum m_PictureFileNum;
	void DrawTransparentBitmap(FileNum filenum,CDC * pDC, int x=0, int y=0);
	BOOL m_bCentral;
	Bool m_FirstSweep;
	bool	gotparentwnd;	
	void	GetParentWndInfo();

	~CRStaticCtrl();

	BEGIN_OLEFACTORY(CRStaticCtrl)
		virtual BOOL VerifyUserLicense();
		virtual BOOL GetLicenseKey(DWORD, BSTR FAR*);
	END_OLEFACTORY(CRStaticCtrl)

	DECLARE_OLETYPELIB(CRStaticCtrl)
	DECLARE_PROPPAGEIDS(CRStaticCtrl)
	DECLARE_OLECTLTYPE(CRStaticCtrl)

	afx_msg void OnLButtonDown(UINT nFlags, CPoint point);
	afx_msg void OnLButtonUp(UINT nFlags, CPoint point);
	DECLARE_MESSAGE_MAP()

	BOOL m_updateCaption;
	afx_msg void OnUpdateCaptionChanged();
	afx_msg long GetFontNum();
	afx_msg void SetFontNum(long nNewValue);
	afx_msg BSTR GetString();
	afx_msg void SetString(LPCTSTR lpszNewValue);
	afx_msg long GetResourceNumber();
	afx_msg void SetResourceNumber(long nNewValue);
	afx_msg long GetPictureFileNum();
	afx_msg void SetPictureFileNum(long nNewValue);
	afx_msg BOOL GetCentral();
	afx_msg void SetCentral(BOOL bNewValue);
	afx_msg OLE_COLOR GetShadowColor();
	afx_msg void SetShadowColor(OLE_COLOR nNewValue);
	DECLARE_DISPATCH_MAP()

	DECLARE_EVENT_MAP()

public:
	enum {
	dispidUpdateCaption = 1L,
	dispidFontNum = 2L,
	dispidString = 3L,
	dispidResourceNumber = 4L,
	dispidPictureFileNum = 5L,
	dispidCentral = 6L,
	dispidShadowColor = 7L,
	};
};

#endif

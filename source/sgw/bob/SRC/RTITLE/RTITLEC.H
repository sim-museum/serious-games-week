#if !defined(AFX_RTITLECTL_H__008F23F6_9243_11D1_A1F0_444553540000__INCLUDED_)
#define AFX_RTITLECTL_H__008F23F6_9243_11D1_A1F0_444553540000__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

class CRTitleCtrl : public COleControl
{
	DECLARE_DYNCREATE(CRTitleCtrl)

public:
	CRTitleCtrl();

	public:
	virtual void OnDraw(CDC* pdc, const CRect& rcBounds, const CRect& rcInvalid);
	virtual void DoPropExchange(CPropExchange* pPX);
	virtual void OnResetState();

protected:
	~CRTitleCtrl();

	BEGIN_OLEFACTORY(CRTitleCtrl)
		virtual BOOL VerifyUserLicense();
		virtual BOOL GetLicenseKey(DWORD, BSTR FAR*);
	END_OLEFACTORY(CRTitleCtrl)

	DECLARE_OLETYPELIB(CRTitleCtrl)
	DECLARE_PROPPAGEIDS(CRTitleCtrl)
	DECLARE_OLECTLTYPE(CRTitleCtrl)

	DECLARE_MESSAGE_MAP()

	afx_msg long SelStockFont(long pDC);
	DECLARE_DISPATCH_MAP()

	DECLARE_EVENT_MAP()

public:
	enum {
	dispidSelStockFont = 1L,
	};
};

#endif

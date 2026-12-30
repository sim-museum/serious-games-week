#if !defined(AFX_RTITLE_H__67C77A84_A927_11D1_9B68_444553540000__INCLUDED_)
#define AFX_RTITLE_H__67C77A84_A927_11D1_9B68_444553540000__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

class COleFont;

class CRTitle : public CWnd
{
protected:
	DECLARE_DYNCREATE(CRTitle)
public:
	CLSID const& GetClsid()
	{
		static CLSID const clsid
			= { 0x8f23e9, 0x9243, 0x11d1, { 0xa1, 0xf0, 0x44, 0x45, 0x53, 0x54, 0x0, 0x0 } };
		return clsid;
	}
	virtual BOOL Create(LPCTSTR lpszClassName,
		LPCTSTR lpszWindowName, DWORD dwStyle,
		const RECT& rect,
		CWnd* pParentWnd, UINT nID,
		CCreateContext* pContext = NULL)
	{ return CreateControl(GetClsid(), lpszWindowName, dwStyle, rect, pParentWnd, nID); }

    BOOL Create(LPCTSTR lpszWindowName, DWORD dwStyle,
		const RECT& rect, CWnd* pParentWnd, UINT nID,
		CFile* pPersist = NULL, BOOL bStorage = FALSE,
		BSTR bstrLicKey = NULL)
	{ return CreateControl(GetClsid(), lpszWindowName, dwStyle, rect, pParentWnd, nID,
		pPersist, bStorage, bstrLicKey); }

public:
	COleFont GetFont();
	void SetFont(LPDISPATCH);
	CString GetCaption();
	void SetCaption(LPCTSTR);
	OLE_COLOR GetForeColor();
	void SetForeColor(OLE_COLOR);

public:
	long SelStockFont(long pDC);
};

#endif

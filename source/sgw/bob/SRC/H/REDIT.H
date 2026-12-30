#ifndef REDIT_H_INCLUDED
#define REDIT_H_INCLUDED

class CREdit : public CWnd
{
protected:
	DECLARE_DYNCREATE(CREdit)
public:
	CLSID const& GetClsid()
	{
		static CLSID const clsid
			= { 0x499e2be6, 0xac32, 0x11d6, { 0xa1, 0xf0, 0x44, 0x45, 0x53, 0x54, 0x0, 0x0 } };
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
	OLE_COLOR GetForeColor();
	void SetForeColor(OLE_COLOR);
	long GetFontNum();
	void SetFontNum(long);
	BOOL GetEnabled();
	void SetEnabled(BOOL);
	long GetShadow();
	void SetShadow(long);
	OLE_COLOR GetBackColor();
	void SetBackColor(OLE_COLOR);
	CString GetCaption();
	void SetCaption(LPCTSTR);

public:
};
#endif

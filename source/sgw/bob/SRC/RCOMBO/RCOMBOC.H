#if !defined(AFX_RCOMBOC_H__737CB0D6_B42B_11D1_A1F0_444553540000__INCLUDED_)
#define AFX_RCOMBOC_H__737CB0D6_B42B_11D1_A1F0_444553540000__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

#include "DOSDEFS.H"
#include "LISTBX.H"
class CRListBox;
#include "FILES.G"
#include <afxtempl.h>

struct	ComboStyle;
class CRComboCtrl : public COleControl
{
	DECLARE_DYNCREATE(CRComboCtrl)

public:
	CRComboCtrl();
	HICON m_hIcon;
	HICON m_hDisabledIcon;
	static BOOL m_bDrawing;
	static Bool m_bDrawOffscreen;
	BOOL m_bInit;
	Bool m_FirstSweep;
	long m_ListboxLength;
	long m_FontNum;
	long  m_Style;
	long m_index;
	BOOL m_bCircularStyle;
	OLE_COLOR m_ShadowColor;
	long m_FileNum;
	long m_EndFileNum;
	CList<char*,char*> m_list;
	void DrawBitmap(FileNum filenum,CDC* pdc,int x,int y);
	void DrawBitmap(FileNum filenum,CDC* pdc,int x,int y,int maxx);
	void DrawTransparentBitmap(IconsUI iconnum,CDC * pDC, int x, int y);
	void DrawTransparentBitmap(FileNum filenum,CDC * pDC, int x, int y);
	void DrawTransparentBitmap(FileNum filenum,CDC * pDC, int x, int y,int maxx);
bool	blocktextchanged;
	ComboStyle* S;
	;CDialog*	phintbox;
	public:
	virtual void OnDraw(CDC* pdc, const CRect& rcBounds, const CRect& rcInvalid);
	virtual void DoPropExchange(CPropExchange* pPX);
	virtual void OnResetState();
	virtual void OnTextChanged();
	virtual BOOL DestroyWindow();

protected:
	~CRComboCtrl();

	BEGIN_OLEFACTORY(CRComboCtrl)
		virtual BOOL VerifyUserLicense();
		virtual BOOL GetLicenseKey(DWORD, BSTR FAR*);
	END_OLEFACTORY(CRComboCtrl)

	DECLARE_OLETYPELIB(CRComboCtrl)
	DECLARE_PROPPAGEIDS(CRComboCtrl)
	DECLARE_OLECTLTYPE(CRComboCtrl)

	afx_msg void OnLButtonDown(UINT nFlags, CPoint point);
	afx_msg int OnCreate(LPCREATESTRUCT lpCreateStruct);
	afx_msg void OnLButtonDblClk(UINT nFlags, CPoint point);
	afx_msg void OnEnable(BOOL bEnable);
	afx_msg void OnMouseMove(UINT nFlags, CPoint point);
	DECLARE_MESSAGE_MAP()

	afx_msg long GetFontNum();
	afx_msg void SetFontNum(long nNewValue);
	afx_msg long GetListboxLength();
	afx_msg void SetListboxLength(long nNewValue);
	afx_msg BOOL GetCircularStyle();
	afx_msg void SetCircularStyle(BOOL bNewValue);
	afx_msg OLE_COLOR GetShadowColor();
	afx_msg void SetShadowColor(OLE_COLOR nNewValue);
	afx_msg long GetEndFileNum();
	afx_msg void SetEndFileNum(long nNewValue);
	afx_msg long GetFileNumMain();
	afx_msg void SetFileNumMain(long nNewValue);
	afx_msg long GetStyle();
	afx_msg void SetStyle(long nNewValue);
	afx_msg long GetNewJimVar();
	afx_msg void SetNewJimVar(long nNewValue);
	afx_msg void AddString(LPCTSTR text);
	afx_msg long GetListbox();
	afx_msg void SetIndex(long row);
	afx_msg long GetIndex();
	afx_msg void Clear();
	afx_msg void DeleteString(long index);
	DECLARE_DISPATCH_MAP()

	void FireTextChanged(LPCTSTR caption, short index)
		{FireEvent(eventidTextChanged,EVENT_PARAM(VTS_BSTR  VTS_I2), caption, index);}
	DECLARE_EVENT_MAP()

public:
	enum {
	dispidFontNum = 1L,
	dispidListboxLength = 2L,
	dispidCircularStyle = 3L,
	dispidShadowColor = 4L,
	dispidEndFileNum = 5L,
	dispidFileNumMain = 6L,
	dispidStyle = 7L,
	dispidNewJimVar = 8L,
	dispidAddString = 9L,
	dispidGetListbox = 10L,
	dispidSetIndex = 11L,
	dispidGetIndex = 12L,
	dispidClear = 13L,
	dispidDeleteString = 14L,
	eventidTextChanged = 1L,
	};
};

#endif

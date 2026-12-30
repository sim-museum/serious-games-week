
#if !defined(AFX_RRADIOC_H__7EBC74F1_0F3C_11D2_A1F0_0080C8582DE4__INCLUDED_)
#define AFX_RRADIOC_H__7EBC74F1_0F3C_11D2_A1F0_0080C8582DE4__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

#include <afxtempl.h>
#include "DOSDEFS.H"
#include "FILES.G"

class CRRadioCtrl : public COleControl
{
	DECLARE_DYNCREATE(CRRadioCtrl)

public:
	HICON m_hButtonUp;
	HICON m_hButtonDown;
	Bool m_FirstSweep;
	long m_FontNum;
	long m_Cols;
	CList<char*,char*> m_list;
	static BOOL m_bDrawing;
	long m_CurSel;
	long m_ColumnWidth;
	int m_bitmapheight ;
	CRRadioCtrl();
	void DrawTransparentBitmap(int filenum,CDC * pDC, int x, int y);

	public:
	virtual void OnDraw(CDC* pdc, const CRect& rcBounds, const CRect& rcInvalid);
	virtual void DoPropExchange(CPropExchange* pPX);
	virtual void OnResetState();

protected:
	~CRRadioCtrl();

	BEGIN_OLEFACTORY(CRRadioCtrl)
		virtual BOOL VerifyUserLicense();
		virtual BOOL GetLicenseKey(DWORD, BSTR FAR*);
	END_OLEFACTORY(CRRadioCtrl)

	DECLARE_OLETYPELIB(CRRadioCtrl)
	DECLARE_PROPPAGEIDS(CRRadioCtrl)
	DECLARE_OLECTLTYPE(CRRadioCtrl)

	afx_msg void OnLButtonDown(UINT nFlags, CPoint point);
	afx_msg void OnEnable(BOOL bEnable);
	DECLARE_MESSAGE_MAP()

	afx_msg long GetFontNum();
	afx_msg void SetFontNum(long nNewValue);
	afx_msg long GetCols();
	afx_msg void SetCols(long nNewValue);
	afx_msg long GetCurrentSelection();
	afx_msg void SetCurrentSelection(long nNewValue);
	afx_msg long GetColumnWidth();
	afx_msg void SetColumnWidth(long nNewValue);
	afx_msg void AddButton(LPCTSTR text);
	afx_msg void Clear();
	DECLARE_DISPATCH_MAP()

	void FireSelected(long ButtonNum)
		{FireEvent(eventidSelected,EVENT_PARAM(VTS_I4), ButtonNum);}
	DECLARE_EVENT_MAP()

public:
	enum {
	dispidFontNum = 1L,
	dispidCols = 2L,
	dispidCurrentSelection = 3L,
	dispidColumnWidth = 4L,
	dispidAddButton = 5L,
	dispidClear = 6L,
	eventidSelected = 1L,
	};
};

#endif

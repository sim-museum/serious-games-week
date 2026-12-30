#if !defined(AFX_REDTBTCTL_H__461A1FF0_B81B_11D1_A1F0_444553540000__INCLUDED_)
#define AFX_REDTBTCTL_H__461A1FF0_B81B_11D1_A1F0_444553540000__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

#include "GLOBDEFS.H"
#include "FILES.G"
#if BOB_LINUX
enum IconsUI : unsigned int;
#else
enum IconsUI : int;
#endif
class CREdtBtCtrl : public COleControl
{
	DECLARE_DYNCREATE(CREdtBtCtrl)

public:
	static BOOL m_bDrawing;
	static Bool m_bDrawOffscreen;
	CREdtBtCtrl();
	Bool m_FirstSweep ;
	BOOL m_Init;
	BOOL m_bDrawBitmap;
	long m_FontNum;
	CPoint m_point;
	BOOL m_LButtonDown;
	BOOL m_bDragging;
	long m_DragAndDropID;
	BOOL m_bCanAcceptDrop;
	FileNum m_TransparentPicture ;
	void DrawTransparentBitmap(FileNum filenum,CDC * pDC, int x, int y);
	void DrawTransparentBitmap(IconsUI filenum,CDC * pDC, int x, int y);

	public:
	virtual void OnDraw(CDC* pdc, const CRect& rcBounds, const CRect& rcInvalid);
	virtual void DoPropExchange(CPropExchange* pPX);
	virtual void OnResetState();
	virtual void OnTextChanged();

	CString		captiontext;
protected:
	~CREdtBtCtrl();

	BEGIN_OLEFACTORY(CREdtBtCtrl)
		virtual BOOL VerifyUserLicense();
		virtual BOOL GetLicenseKey(DWORD, BSTR FAR*);
	END_OLEFACTORY(CREdtBtCtrl)

	DECLARE_OLETYPELIB(CREdtBtCtrl)
	DECLARE_PROPPAGEIDS(CREdtBtCtrl)
	DECLARE_OLECTLTYPE(CREdtBtCtrl)

	afx_msg void OnLButtonDown(UINT nFlags, CPoint point);
	afx_msg void OnMouseMove(UINT nFlags, CPoint point);
	afx_msg void OnLButtonUp(UINT nFlags, CPoint point);

	DECLARE_MESSAGE_MAP()
	afx_msg BOOL OnCanAcceptDrop(long dropID);
	afx_msg void OnDroppedOn(long dropID);
	MSG2_1(OnCanAcceptDrop);
	MSG2_1v(OnDroppedOn);

	afx_msg long GetFontNum();
	afx_msg void SetFontNum(long nNewValue);
	afx_msg long GetDragAndDropID();
	afx_msg void SetDragAndDropID(long nNewValue);
	afx_msg long GetShadow();
	afx_msg void SetShadow(long nNewValue);
	afx_msg void SetPictureFileNum(long picture);
	DECLARE_DISPATCH_MAP()

	void FireClicked()
		{FireEvent(eventidClicked,EVENT_PARAM(VTS_NONE));}
	void FireCanAcceptDrop(long sourcedropID, BOOL FAR* pReply)
		{FireEvent(eventidCanAcceptDrop,EVENT_PARAM(VTS_I4  VTS_PBOOL), sourcedropID, pReply);}
	void FireDroppedOn(long sourcedropID)
		{FireEvent(eventidDroppedOn,EVENT_PARAM(VTS_I4), sourcedropID);}
	DECLARE_EVENT_MAP()

public:
	enum {
	dispidFontNum = 1L,
	dispidDragAndDropID = 2L,
	dispidShadow = 3L,
	dispidSetPictureFileNum = 4L,
	eventidClicked = 1L,
	eventidCanAcceptDrop = 2L,
	eventidDroppedOn = 3L,
	};
};

#endif

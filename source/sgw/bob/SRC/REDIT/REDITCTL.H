#if !defined(AFX_REDITCTL_H__499E2BF3_AC32_11D1_A1F0_444553540000__INCLUDED_)
#define AFX_REDITCTL_H__499E2BF3_AC32_11D1_A1F0_444553540000__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

#include "BITFIELD.H"
MAKEFIELD(UByte,0,255);

class	OneWord
{
public:
	enum	{MAX_CA=16,MAX_CU=15};
	char text[MAX_CA];
	enum	Flags {	
						W_HYPHENOPT=0x000000,
							W_SPACE=0x000001,W_TAB=0x000002,
							W_HARDLINE=0x000004,
						W_LASTWORD=0x000010,
						W_SOFTLINE=0x000100,W_PASTLIMIT=0x000200,
						W_EDITING=0x010000,W_REDRAW=0x020000
			};
	int	flags;
	CPoint	startat;
	int		pixlen;
	OneWord()
	{text[0]=0;pixlen=0;startat=CPoint(0,0);flags=W_SPACE+W_REDRAW;}
	OneWord(const char* newtext,Flags f=W_SPACE)
		{strncpy(text,newtext,MAX_CU);text[MAX_CU]=0;pixlen=0;startat=CPoint(0,0);flags=f+W_REDRAW;}
	OneWord(const char* newtext,int l,Flags f=W_SPACE)
		{strncpy(text,newtext,l);text[l]=0;pixlen=0;startat=CPoint(0,0);flags=f+W_REDRAW;}
};

class CREditCtrl : public COleControl
{
	DECLARE_DYNCREATE(CREditCtrl)

public:
	CREditCtrl();
	int m_curPoint;
	int m_curPos;
	int m_scrollPoint;
	long m_FontNum;
	UINT m_timerID;
	BOOL m_bShowCursor;
	Bool m_FirstSweep;

	public:
	virtual void OnDraw(CDC* pdc, const CRect& rcBounds, const CRect& rcInvalid);
	virtual void DoPropExchange(CPropExchange* pPX);
	virtual void OnResetState();
	virtual void OnTextChanged();
	virtual BOOL DestroyWindow();

protected:
	~CREditCtrl();

	BEGIN_OLEFACTORY(CREditCtrl)
		virtual BOOL VerifyUserLicense();
		virtual BOOL GetLicenseKey(DWORD, BSTR FAR*);
	END_OLEFACTORY(CREditCtrl)

	DECLARE_OLETYPELIB(CREditCtrl)
	DECLARE_PROPPAGEIDS(CREditCtrl)
	DECLARE_OLECTLTYPE(CREditCtrl)

	afx_msg void OnTimer(UINT nIDEvent);
	afx_msg void OnKillFocus(CWnd* pNewWnd);
	afx_msg void OnSetFocus(CWnd* pOldWnd);
	afx_msg void OnChar(UINT nChar, UINT nRepCnt, UINT nFlags);
	afx_msg void OnKeyDown(UINT nChar, UINT nRepCnt, UINT nFlags);
	afx_msg UINT OnGetDlgCode();
	afx_msg BOOL OnSetCursor(CWnd* pWnd, UINT nHitTest, UINT message);
	afx_msg int OnCreate(LPCREATESTRUCT lpCreateStruct);
	afx_msg void OnKeyUp(UINT nChar, UINT nRepCnt, UINT nFlags);
	afx_msg void OnLButtonDown(UINT nFlags, CPoint point);
	DECLARE_MESSAGE_MAP()

	afx_msg long GetFontNum();
	afx_msg void SetFontNum(long nNewValue);
	afx_msg long GetShadow();
	afx_msg void SetShadow(long nNewValue);
	afx_msg BSTR GetCaption();
	afx_msg void SetCaption(LPCTSTR lpszNewValue);
	DECLARE_DISPATCH_MAP()

	void FireReturnPressed(LPCTSTR text)
		{FireEvent(eventidReturnPressed,EVENT_PARAM(VTS_BSTR), text);}
	void FireTextChanged(LPCTSTR text)
		{FireEvent(eventidTextChanged,EVENT_PARAM(VTS_I4), text);}
	DECLARE_EVENT_MAP()
	CList <OneWord,OneWord&> wordlist;
	POSITION	currentwordpos;
	OneWord*	currentword;
	int	yshift,linedepth,spacewidth,currentchar,tabstep;
	int	maxcharcount,currentwordcharcount,maxlinecount,currlinecount;
	int	GetCurrentWordCharCount();
	int	MakeWordList(const char* string);
	int	RepositionWordList(POSITION p=NULL);
	int CalcWordLen(OneWord&);
	int	GetString(char* string,int max=0x1000);
	int	CREditCtrl::GetString(CString &string);
	void	SetToWordUnderCursor(CPoint p);
	int	CharNumToPix(OneWord&,int );
	int	PixToCharNum(OneWord&,int );
	void	InvalidateChangedWords();
	void	SetBlockingKeys(const char* keylist);
	enum	{UBA_TAB='\t',UBA_ENTER='\n',UBA_SPACE=' ',UBA_UPDOWN='\v'};
	UByteField	allowed;
public:
	enum {
	dispidFontNum = 1L,
	dispidShadow = 2L,
	dispidCaption = 3L,
	eventidTextChanged = 2L,
	eventidReturnPressed = 1L,
	};
};

#endif

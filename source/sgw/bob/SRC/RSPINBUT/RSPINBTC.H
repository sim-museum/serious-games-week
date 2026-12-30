#if !defined(AFX_RSPINBUTCTL_H__C3270E73_6D6B_11D1_A1F0_444553540000__INCLUDED_)
#define AFX_RSPINBUTCTL_H__C3270E73_6D6B_11D1_A1F0_444553540000__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

#include <afxtempl.h>
#include "DOSDEFS.H"
#include "FILES.G"

class CRSpinButCtrl : public COleControl
{
	DECLARE_DYNCREATE(CRSpinButCtrl)

public:
	CRSpinButCtrl();
	void DrawBitmap(FileNum filenum,CDC* pdc,int x,int y);
	void DrawTransparentBitmap(int filenum,CDC * pDC, int x, int y);
private:
	enum {STATE_NORMAL = 0,
		  STATE_PRICE = 1,
		  STATE_VALUE = 2,
		  STATE_SEARCHVALUE = 3,
		  STATE_PLAYERNEG = 4} ;
	char* GetCurrentText(char*) ;
	void ResetStepSize() ;
	void ValueToMoneyString(long value, char* buffer) ;
	void StringToPassWord(char* String, char*	buffer);
	void FindSearchValue();
	char* StrEnd (char*	st ) ;
	char* StrTrimZeros(char* startbuffer) ;
	Bool	m_password;
	Bool	m_visible;
	public:
	virtual void OnDraw(CDC* pdc, const CRect& rcBounds, const CRect& rcInvalid);
	virtual void DoPropExchange(CPropExchange* pPX);
	virtual void OnResetState();

protected:
	~CRSpinButCtrl();
	BEGIN_OLEFACTORY(CRSpinButCtrl)
		virtual BOOL VerifyUserLicense();
		virtual BOOL GetLicenseKey(DWORD, BSTR FAR*);
	END_OLEFACTORY(CRSpinButCtrl)

	DECLARE_OLETYPELIB(CRSpinButCtrl)
	DECLARE_PROPPAGEIDS(CRSpinButCtrl)
	DECLARE_OLECTLTYPE(CRSpinButCtrl)

public:
	afx_msg void OnTimer(UINT nIDEvent);
protected:
	afx_msg void OnLButtonDown(UINT nFlags, CPoint point);
	afx_msg void OnLButtonDblClk(UINT nFlags, CPoint point);
	afx_msg int OnCreate(LPCREATESTRUCT lpCreateStruct);
	afx_msg void OnLButtonUp(UINT nFlags, CPoint point);
	DECLARE_MESSAGE_MAP()

	afx_msg long GetRepeatDelay();
	afx_msg void SetRepeatDelay(long nNewValue);
	afx_msg long GetIndex();
	afx_msg void SetIndex(long nNewValue);
	afx_msg long GetFontNum();
	afx_msg void SetFontNum(long nNewValue);
	afx_msg long GetCurrentValue();
	afx_msg void SetCurrentValue(long nNewValue);
	afx_msg void AddString(LPCTSTR text);
	afx_msg void DeleteString(long index);
	afx_msg void Clear();
	afx_msg BOOL SetPriceOption(long min, long max, long current);
	afx_msg BOOL SetValueOption(long min, long max, long current);
	afx_msg void SetPassWord(BOOL ispassword);
	afx_msg BOOL SetSearchValueOption(long min, long max, long current);
	afx_msg BOOL SetPlayerNegPriceOption(long min, long max, long current);
	DECLARE_DISPATCH_MAP()

	void FireTextChanged(LPCTSTR caption, short index)
		{FireEvent(eventidTextChanged,EVENT_PARAM(VTS_BSTR  VTS_I2), caption, index);}
	void FireSpinCompleted()
		{FireEvent(eventidSpinCompleted,EVENT_PARAM(VTS_NONE));}
	DECLARE_EVENT_MAP()

public:
	long m_RepeatDelay;
	long m_index;
	UINT m_timerid;
	BOOL m_bGoingDown;
	BOOL m_bLButtonDown;
	BYTE m_SpinState;
	long m_Min ;
	long m_Max ;
	long m_CurrentValue ;
	long m_Delta ;
	static BOOL m_bDrawing;
	CList<char*,char*> m_list;
	long m_FontNum;
	enum {
	dispidRepeatDelay = 1L,
	dispidIndex = 2L,
	dispidFontNum = 3L,
	dispidCurrentValue = 4L,
	dispidAddString = 5L,
	dispidDeleteString = 6L,
	dispidClear = 7L,
	dispidSetPriceOption = 8L,
	dispidSetValueOption = 9L,
	dispidSetPassWord = 10L,
	dispidSetSearchValueOption = 11L,
	dispidSetPlayerNegPriceOption = 12L,
	eventidTextChanged = 1L,
	eventidSpinCompleted = 2L,
	};
};

#endif

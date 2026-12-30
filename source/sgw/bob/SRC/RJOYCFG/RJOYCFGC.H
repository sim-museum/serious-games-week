#if !defined(AFX_RJOYCFGC_H__1B499F78_C31E_11D1_A1F0_444553540000__INCLUDED_)
#define AFX_RJOYCFGC_H__1B499F78_C31E_11D1_A1F0_444553540000__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

class CRJoyCfgCtrl : public COleControl
{
	DECLARE_DYNCREATE(CRJoyCfgCtrl)

public:
	CRJoyCfgCtrl();

	public:
	virtual void OnDraw(CDC* pdc, const CRect& rcBounds, const CRect& rcInvalid);
	virtual void DoPropExchange(CPropExchange* pPX);
	virtual void OnResetState();

protected:
	CPictureHolder    m_pic;
	HICON m_hPlaneIcon;
	long m_x;
	long m_y;
	~CRJoyCfgCtrl();

	BEGIN_OLEFACTORY(CRJoyCfgCtrl)
		virtual BOOL VerifyUserLicense();
		virtual BOOL GetLicenseKey(DWORD, BSTR FAR*);
	END_OLEFACTORY(CRJoyCfgCtrl)

	DECLARE_OLETYPELIB(CRJoyCfgCtrl)
	DECLARE_PROPPAGEIDS(CRJoyCfgCtrl)
	DECLARE_OLECTLTYPE(CRJoyCfgCtrl)

	DECLARE_MESSAGE_MAP()

	afx_msg LPPICTUREDISP GetControlPicture();
	afx_msg void SetControlPicture(LPPICTUREDISP newValue);
	afx_msg long GetX();
	afx_msg void SetX(long nNewValue);
	afx_msg long GetY();
	afx_msg void SetY(long nNewValue);
	DECLARE_DISPATCH_MAP()

	DECLARE_EVENT_MAP()

public:
	enum {
	dispidControlPicture = 1L,
	dispidX = 2L,
	dispidY = 3L,
	};
};

#endif

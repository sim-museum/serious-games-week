#if !defined(AFX_RTREECTL_H__E8CBAEBB_85C1_11D1_A1F0_444553540000__INCLUDED_)
#define AFX_RTREECTL_H__E8CBAEBB_85C1_11D1_A1F0_444553540000__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

class CRTreeCtrl : public COleControl
{
	DECLARE_DYNCREATE(CRTreeCtrl)

public:
	CRTreeCtrl();

	public:
	virtual void OnDraw(CDC* pdc, const CRect& rcBounds, const CRect& rcInvalid);
	virtual void DoPropExchange(CPropExchange* pPX);
	virtual void OnResetState();

protected:
	CPictureHolder    m_pic;
	~CRTreeCtrl();

	BEGIN_OLEFACTORY(CRTreeCtrl)
		virtual BOOL VerifyUserLicense();
		virtual BOOL GetLicenseKey(DWORD, BSTR FAR*);
	END_OLEFACTORY(CRTreeCtrl)

	DECLARE_OLETYPELIB(CRTreeCtrl)
	DECLARE_PROPPAGEIDS(CRTreeCtrl)
	DECLARE_OLECTLTYPE(CRTreeCtrl)

	DECLARE_MESSAGE_MAP()

	afx_msg LPPICTUREDISP GetControlPicture();
	afx_msg void SetControlPicture(LPPICTUREDISP newValue);
	afx_msg long GetDepth();
	afx_msg void SetDepth(long nNewValue);
	afx_msg long GetBoxWidth();
	afx_msg void SetBoxWidth(long nNewValue);
	afx_msg long GetBoxHeight();
	afx_msg void SetBoxHeight(long nNewValue);
	afx_msg long GetGapWidth();
	afx_msg void SetGapWidth(long nNewValue);
	afx_msg long GetText(short index);
	afx_msg void Clear();
	afx_msg void SetText(LPCTSTR text, short index);
	DECLARE_DISPATCH_MAP()

	DECLARE_EVENT_MAP()

public:
	long m_lBoxWidth;
	long m_lBoxHeight;
	long m_lDepth;
	long m_lGapWidth;
	char** m_list;

	enum {
	dispidControlPicture = 1L,
	dispidDepth = 2L,
	dispidBoxWidth = 3L,
	dispidBoxHeight = 4L,
	dispidGapWidth = 5L,
	dispidGetText = 6L,
	dispidClear = 7L,
	dispidSetText = 8L,
	};
};

#endif

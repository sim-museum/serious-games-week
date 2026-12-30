#if !defined(AFX_LWREVCL_H__982C4661_A1B4_11D3_8ADC_00A0D21BD395__INCLUDED_)
#define AFX_LWREVCL_H__982C4661_A1B4_11D3_8ADC_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class LWReviewClaims : public RowanDialog
{
public:
	static RDialog* Make();
	template<class LB> void BobFill(LB* rlistbox);

	LWReviewClaims(CWnd* pParent = NULL);

	enum { IDD = IDD_LWREVIEWCLAIMS };
	CRListBox	m_IDC_RLISTBOXCTRL1;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	virtual BOOL OnInitDialog();
	DECLARE_MESSAGE_MAP()
};

#endif

#if !defined(AFX_RAFREVCL_H__D01BCB60_A1A3_11D3_8ADC_00A0D21BD395__INCLUDED_)
#define AFX_RAFREVCL_H__D01BCB60_A1A3_11D3_8ADC_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class RAFReviewClaims : public RowanDialog
{
public:
	static RDialog* Make();
	template<class LB> void BobFill(LB* rlistbox);

	RAFReviewClaims(CWnd* pParent = NULL);

	enum { IDD = IDD_RAFREVIEWCLAIMS };
	CRListBox	m_IDC_RLISTBOXCTRL1;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	virtual BOOL OnInitDialog();
	DECLARE_MESSAGE_MAP()
};

#endif

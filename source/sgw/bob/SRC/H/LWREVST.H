#if !defined(AFX_LWREVST_H__B7F9E501_A1B0_11D3_8ADC_00A0D21BD395__INCLUDED_)
#define AFX_LWREVST_H__B7F9E501_A1B0_11D3_8ADC_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class LWReviewStrength : public RowanDialog
{
public:
	static RDialog* Make();
	template<class LB> void BobFill(LB* rlistbox);

	LWReviewStrength(CWnd* pParent = NULL);
	enum { IDD = IDD_LWREVIEWSTRENGTH };
	CRListBox	m_IDC_RLISTBOXCTRL1;
	CRStatic	m_IDC_RSTATIC_COMMENT;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
	void FillStrengthInfo();

	virtual BOOL OnInitDialog();
	DECLARE_MESSAGE_MAP()
};

#endif

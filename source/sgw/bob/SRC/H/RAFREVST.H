#if !defined(AFX_RAFREVST_H__1D765321_A191_11D3_8ADC_00A0D21BD395__INCLUDED_)
#define AFX_RAFREVST_H__1D765321_A191_11D3_8ADC_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class RAFReviewStrength : public RowanDialog
{
public:
	static RDialog* Make();
	template<class LB> void BobFill(LB* rlistbox);

	RAFReviewStrength(CWnd* pParent = NULL);

	enum { IDD = IDD_RAFREVIEWSTRENGTH };
	CRListBox	m_IDC_RLISTBOXCTRL1;
	CRStatic	m_IDC_RSTATIC_COMMENT;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
	void FillStrengthInfo();

	afx_msg void OnSelectRlistboxctrl1(long row, long column);
	virtual BOOL OnInitDialog();
	DECLARE_EVENTSINK_MAP()
	DECLARE_MESSAGE_MAP()
};

#endif

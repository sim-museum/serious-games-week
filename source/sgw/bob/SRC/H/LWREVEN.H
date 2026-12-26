#if !defined(AFX_LWREVEN_H__52C336A0_A1C9_11D3_8ADC_00A0D21BD395__INCLUDED_)
#define AFX_LWREVEN_H__52C336A0_A1C9_11D3_8ADC_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class LWReviewEnemy : public RowanDialog
{
public:
	static RDialog* Make();
	template<class LB> void BobFill(LB* rlistbox);

	LWReviewEnemy(CWnd* pParent = NULL);

	enum { IDD = IDD_LWREVIEWENEMY };
	CRListBox	m_IDC_RLISTBOXCTRL1;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	virtual BOOL OnInitDialog();
	DECLARE_MESSAGE_MAP()
};

#endif

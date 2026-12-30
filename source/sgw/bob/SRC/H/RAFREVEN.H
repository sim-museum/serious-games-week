#if !defined(AFX_RAFREVEN_H__43B5A160_A1AC_11D3_8ADC_00A0D21BD395__INCLUDED_)
#define AFX_RAFREVEN_H__43B5A160_A1AC_11D3_8ADC_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class RAFReviewEnemy : public RowanDialog
{
public:
	static RDialog* Make();
	template<class LB> void BobFill(LB* rlistbox);

	RAFReviewEnemy(CWnd* pParent = NULL);

	enum { IDD = IDD_RAFREVIEWENEMY };
	CRListBox	m_IDC_RLISTBOXCTRL1;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	virtual BOOL OnInitDialog();
	DECLARE_MESSAGE_MAP()
};

#endif

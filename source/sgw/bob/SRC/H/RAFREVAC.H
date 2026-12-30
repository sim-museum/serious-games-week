#if !defined(AFX_RAFREVAC_H__CDABD341_A197_11D3_8ADC_00A0D21BD395__INCLUDED_)
#define AFX_RAFREVAC_H__CDABD341_A197_11D3_8ADC_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class RAFReviewAircraft : public RowanDialog
{
public:
	static RDialog* Make();
	template<class LB> void BobFill(LB* rlistbox);

	RAFReviewAircraft(CWnd* pParent = NULL);
	enum {SPITS, HURR, TOTAL,MAXTYPES};

	enum { IDD = IDD_RAFREVIEWAIRCRAFT };
	CRListBox	m_IDC_RLISTBOXCTRL1;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	virtual BOOL OnInitDialog();
	DECLARE_MESSAGE_MAP()
};

#endif

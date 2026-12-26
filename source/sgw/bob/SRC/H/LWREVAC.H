#if !defined(AFX_LWREVAC_H__982C4660_A1B4_11D3_8ADC_00A0D21BD395__INCLUDED_)
#define AFX_LWREVAC_H__982C4660_A1B4_11D3_8ADC_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class LWReviewAircraft : public RowanDialog
{
public:
	static RDialog* Make();
	template<class LB> void BobFill(LB* rlistbox);

	LWReviewAircraft(CWnd* pParent = NULL);
	enum {TOTAL = 6,MAXTYPES = 7};

	enum { IDD = IDD_LWREVIEWAIRCRAFT };
	CRListBox	m_IDC_RLISTBOXCTRL1;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	virtual BOOL OnInitDialog();
	DECLARE_MESSAGE_MAP()
};

#endif

#if !defined(AFX_LWREVTP_H__B7F9E500_A1B0_11D3_8ADC_00A0D21BD395__INCLUDED_)
#define AFX_LWREVTP_H__B7F9E500_A1B0_11D3_8ADC_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class LWReviewTop : public RowanDialog
{
public:
	static RDialog* Make();
	virtual BOOL OnInitDialog();

	LWReviewTop(CWnd* pParent = NULL);

	enum { IDD = IDD_LWREVIEWTOP };

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	DECLARE_MESSAGE_MAP()
};

#endif

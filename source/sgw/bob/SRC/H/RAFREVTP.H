#if !defined(AFX_RAFREVTP_H__1D765320_A191_11D3_8ADC_00A0D21BD395__INCLUDED_)
#define AFX_RAFREVTP_H__1D765320_A191_11D3_8ADC_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class RAFReviewTop : public RowanDialog
{
public:
	static RDialog* Make();
	virtual BOOL OnInitDialog();

	RAFReviewTop(CWnd* pParent = NULL);

	enum { IDD = IDD_RAFREVIEWTOP };

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	DECLARE_MESSAGE_MAP()
};

#endif

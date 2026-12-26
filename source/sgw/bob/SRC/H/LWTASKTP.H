#if !defined(AFX_LWTASKTP_H__F8E7C261_9E65_11D3_8ADC_00A0D21BD395__INCLUDED_)
#define AFX_LWTASKTP_H__F8E7C261_9E65_11D3_8ADC_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class LWTaskTop : public RowanDialog
{
#if defined(BOB_LINUX)
	friend struct BobTask;
#endif
public:
	static RDialog* Make();

	LWTaskTop(CWnd* pParent = NULL);
	void RefreshData(int childnum);
	enum { IDD = IDD_LWTASKTOP };

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	virtual BOOL OnInitDialog();
	afx_msg void OnOK();
	DECLARE_MESSAGE_MAP()
};

#endif

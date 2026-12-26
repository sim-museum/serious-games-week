#if !defined(AFX_TOTETOP_H__37005B80_9D93_11D3_8ADC_00A0D21BD395__INCLUDED_)
#define AFX_TOTETOP_H__37005B80_9D93_11D3_8ADC_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class ToteTop : public RowanDialog
{
public:
	static RDialog* Make();

	ToteTop(CWnd* pParent = NULL);

	enum { IDD = IDD_TOTETOP };

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	virtual BOOL OnInitDialog();
	DECLARE_MESSAGE_MAP()
};

#endif

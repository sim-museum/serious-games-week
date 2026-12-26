#if !defined(AFX_RAFROUTT_H__84DA9261_9DB3_11D3_8ADC_00A0D21BD395__INCLUDED_)
#define AFX_RAFROUTT_H__84DA9261_9DB3_11D3_8ADC_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class RAFRouteTop : public RowanDialog
{
public:
	static RDialog* Make();

	RAFRouteTop(CWnd* pParent = NULL);

	enum { IDD = IDD_RAFROUTETOP };

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	DECLARE_MESSAGE_MAP()
};

#endif

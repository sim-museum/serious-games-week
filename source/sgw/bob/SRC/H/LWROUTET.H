#if !defined(AFX_LWROUTET_H__37005B83_9D93_11D3_8ADC_00A0D21BD395__INCLUDED_)
#define AFX_LWROUTET_H__37005B83_9D93_11D3_8ADC_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class LWRouteTop : public RowanDialog
{
public:
	static RDialog* Make();

	LWRouteTop(CWnd* pParent = NULL);

	enum { IDD = IDD_LWROUTETOP };

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	DECLARE_MESSAGE_MAP()
};

#endif

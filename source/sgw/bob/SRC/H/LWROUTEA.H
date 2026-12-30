#if !defined(AFX_LWROUTEA_H__84DA9260_9DB3_11D3_8ADC_00A0D21BD395__INCLUDED_)
#define AFX_LWROUTEA_H__84DA9260_9DB3_11D3_8ADC_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class LWRouteAirfield : public RowanDialog
{
public:
	static RDialog* Make();

	LWRouteAirfield(CWnd* pParent = NULL);
	enum { IDD = IDD_LWROUTEAIRFIELD };
	CRListBox	m_IDC_RLISTBOXCTRL1;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	virtual BOOL OnInitDialog();
	DECLARE_MESSAGE_MAP()
};

#endif

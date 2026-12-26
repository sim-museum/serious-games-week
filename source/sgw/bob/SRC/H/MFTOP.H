#if !defined(AFX_MFTOP_H__929DEE41_9847_11D3_8ADC_00A0D21BD395__INCLUDED_)
#define AFX_MFTOP_H__929DEE41_9847_11D3_8ADC_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class MapFiltersTop : public RowanDialog
{
public:
	static RDialog* Make();
	virtual BOOL OnInitDialog();

	MapFiltersTop(CWnd* pParent = NULL);

	enum { IDD = IDD_MAPFILTERS_TOP };

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	DECLARE_MESSAGE_MAP()
};

#endif

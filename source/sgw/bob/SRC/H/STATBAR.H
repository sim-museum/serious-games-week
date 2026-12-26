#if !defined(AFX_STATBAR_H__9D3CA0C0_962C_11D3_8ADC_00A0D21BD395__INCLUDED_)
#define AFX_STATBAR_H__9D3CA0C0_962C_11D3_8ADC_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class StatusBar : public CRToolBar
{
public:
	StatusBar(CWnd* pParent = NULL);

	enum { IDD = IDDT_STATUSBAR };

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	DECLARE_MESSAGE_MAP()
};

#endif

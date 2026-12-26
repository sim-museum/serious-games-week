#if !defined(AFX_CNTRLTOP_H__505DEF42_95BC_11D3_8ADC_00A0D21BD395__INCLUDED_)
#define AFX_CNTRLTOP_H__505DEF42_95BC_11D3_8ADC_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class ControlTopLevel : public RowanDialog
{
public:
	static RDialog* Make();

	ControlTopLevel(CWnd* pParent = NULL);

	enum { IDD = IDD_CONTROLTOP };

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	afx_msg void OnOK();
	DECLARE_MESSAGE_MAP()
};

#endif

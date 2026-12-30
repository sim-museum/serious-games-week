#if !defined(AFX_CLOCK_H__FCCEDC20_9B3A_11D3_8ADC_00A0D21BD395__INCLUDED_)
#define AFX_CLOCK_H__FCCEDC20_9B3A_11D3_8ADC_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class Clock : public RowanDialog
{
public:
	static RDialog* Make();

	Clock(CWnd* pParent = NULL);
	CRect	lastrect;
	enum { IDD = IDD_CLOCK };
	CRButton	m_IDJ_TITLE;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	virtual BOOL OnInitDialog();
	afx_msg void OnPaint();
	DECLARE_MESSAGE_MAP() 
	void RefreshData(int childnum);

};

#endif

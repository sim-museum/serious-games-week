#if !defined(AFX_RAFDRRES_H__E9069380_DC90_11D3_8ADC_00A0D21BD395__INCLUDED_)
#define AFX_RAFDRRES_H__E9069380_DC90_11D3_8ADC_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class RAFDirectiveResults : public RowanDialog
{
public:
	static RDialog* Make(RAFDirectivesResults* dires);

	RAFDirectiveResults(RAFDirectivesResults* dires,CWnd* pParent = NULL);
	~RAFDirectiveResults();

	RAFDirectivesResults* dr;

	enum { IDD = IDD_RAFDIRECTIVERESULTS };
	CRListBox	m_IDC_RLISTBOXCTRL1;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
	void	Refresh();

	afx_msg void OnSelectRlistboxctrl1(long row, long column);
	virtual BOOL OnInitDialog();
	afx_msg void OnOK();
	afx_msg void OnCancel();
	DECLARE_EVENTSINK_MAP()
	DECLARE_MESSAGE_MAP()
};

#endif

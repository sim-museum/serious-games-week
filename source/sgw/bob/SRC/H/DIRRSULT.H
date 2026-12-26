#if !defined(AFX_DIRRSULT_H__90C035A1_9C0D_11D3_8ADC_00A0D21BD395__INCLUDED_)
#define AFX_DIRRSULT_H__90C035A1_9C0D_11D3_8ADC_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class DirectiveResults : public RowanDialog
{
public:
	static RDialog* Make(LWDirectivesResults* dires);

	DirectiveResults(LWDirectivesResults* dires,CWnd* pParent = NULL);
	~DirectiveResults();

	LWDirectivesResults* dr;

	enum { IDD = IDD_DIRECTIVERESULTS };
	CRListBox	m_IDC_RLISTBOXCTRL1;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
	void	Refresh();

	virtual BOOL OnInitDialog();
	afx_msg void OnOK();
	afx_msg void OnCancel();
	DECLARE_MESSAGE_MAP()
};

#endif

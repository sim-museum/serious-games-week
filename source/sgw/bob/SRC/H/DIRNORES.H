#if !defined(AFX_DIRNORES_H__789AD080_790B_11D4_ADE7_0040052179B6__INCLUDED_)
#define AFX_DIRNORES_H__789AD080_790B_11D4_ADE7_0040052179B6__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class DirectivesNoResults : public RowanDialog
{
public:
	static RDialog* Make();

	DirectivesNoResults(CWnd* pParent = NULL);
	void	OnOK();
	void	OnCancel();
	enum { IDD = IDD_DIRECTIVENORESULTS };
	CRStatic	m_IDC_RSTATICCTRL1;
	CRStatic	m_IDC_RSTATICCTRL60;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	DECLARE_MESSAGE_MAP()
};

#endif

#if !defined(AFX_TLBRCNTL_H__29B9D060_9680_11D3_8ADC_00A0D21BD395__INCLUDED_)
#define AFX_TLBRCNTL_H__29B9D060_9680_11D3_8ADC_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class ToolBarControl : public RowanDialog
{
public:
	static RDialog* Make();

	ToolBarControl(CWnd* pParent = NULL);

	enum { IDD = IDD_TOOLBARCONTROL };
	CRButton	m_IDC_TB_TITLE;
	CRButton	m_IDC_TB_MAIN;
	CRButton	m_IDC_TB_MAPTOOLS;
	CRButton	m_IDC_TB_MESSAGES;
	CRButton	m_IDC_TB_MAPSCALE;
	CRButton	m_IDC_TB_ALL;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
	ToolBarsField	testall;
	void	Redraw();
	virtual BOOL OnInitDialog();
	afx_msg void OnClickedTbMain();
	afx_msg void OnClickedTbMaptools();
	afx_msg void OnClickedTbMessages();
	afx_msg void OnClickedTbTitle();
	afx_msg void OnClickedTbMapscale();
	afx_msg void OnClickedTbAll();
	DECLARE_EVENTSINK_MAP()
	DECLARE_MESSAGE_MAP()
};

#endif

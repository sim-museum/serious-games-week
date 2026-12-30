#if !defined(AFX_SIDESEL_H__1E804161_91E0_11D3_8ADB_00A0D21BD395__INCLUDED_)
#define AFX_SIDESEL_H__1E804161_91E0_11D3_8ADB_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class SideSelect : public RowanDialog
{
public:
	static RDialog* Make();

	SideSelect(int screen,CWnd* pParent = NULL);

	enum { IDD = IDD_SIDESELECT };
	CRButton	m_IDC_LUFTWAFFE;
	CRButton	m_IDC_RAF;
	CRButton	m_IDC_CANCEL;
	int scrn;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	virtual BOOL OnInitDialog();
	afx_msg void OnClickedLuftwaffe();
	afx_msg void OnClickedRaf();
	afx_msg void OnClickedCancel();
	DECLARE_EVENTSINK_MAP()
	DECLARE_MESSAGE_MAP()
};

#endif

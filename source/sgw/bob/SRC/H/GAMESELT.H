#if !defined(AFX_GAMESELT_H__26F87380_92BC_11D3_8ADB_00A0D21BD395__INCLUDED_)
#define AFX_GAMESELT_H__26F87380_92BC_11D3_8ADB_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class GameSelect : public RowanDialog
{
public:
	static RDialog* Make();

	GameSelect(CWnd* pParent = NULL);

	enum { IDD = IDD_GAMESELECT };
	CRButton	m_IDC_COMMANDER;
	CRButton	m_IDC_PILOT;
	CRButton	m_IDC_CANCEL;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	virtual BOOL OnInitDialog();
	afx_msg void OnClickedCommander();
	afx_msg void OnClickedPilot();
	afx_msg void OnClickedCancel();
	DECLARE_EVENTSINK_MAP()
	DECLARE_MESSAGE_MAP()
};

#endif

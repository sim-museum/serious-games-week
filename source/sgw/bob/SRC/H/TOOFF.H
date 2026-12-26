#if !defined(AFX_TOOFF_H__37005B82_9D93_11D3_8ADC_00A0D21BD395__INCLUDED_)
#define AFX_TOOFF_H__37005B82_9D93_11D3_8ADC_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class TakeOverOffered : public RowanDialog
{
public:
	static RDialog* Make(int packf, int sqf, int latest);
	UINT	maptimer;
	int		countdown;
	TakeOverOffered(int packf, int sqf, int latest, CWnd* pParent = NULL);

	enum { IDD = IDD_TAKEOVEROFFERED };
	CRStatic	m_IDC_RSTATICTAKEOVEROFFERED;
	CRButton	m_IDC_PAUSE;
	CRButton	m_IDC_NORMALTIME;
	CRButton	m_IDC_CANCEL;
	 int packnum;
	 int sqnum;
	 int latestmsg;
	void	ClickPause();
	void	ClickPlay();
	void OnOK();

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);
protected:

	virtual BOOL OnInitDialog();
	afx_msg void OnClickedPause();
	afx_msg void OnClickedNormaltime();
	afx_msg void OnClickedFly();
	afx_msg void OnClickedCancel();
	afx_msg void OnDestroy();
	afx_msg void OnTimer(UINT nIDEvent);
public:
	void BobMapTick();
	bool BobStale(const char* where);
	void BobScrButton(const char* key);

	DECLARE_EVENTSINK_MAP()
	DECLARE_MESSAGE_MAP()
};

#endif

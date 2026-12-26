#if !defined(AFX_TITLEBAR_H__891B54A3_4D5E_11D2_83A5_00004760763D__INCLUDED_)
#define AFX_TITLEBAR_H__891B54A3_4D5E_11D2_83A5_00004760763D__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

enum	SelectTargetMode : int;
class TitleBar : public CRToolBar
{
	friend class	CMIGView;
public:
	TitleBar(CWnd* pParent = NULL);
	void Redraw(bool setaccel = false);
	enum	{CLOCK, TIMECONTROL,TOTE,
				TASK,COMBATREPORT, ACUNIT, SELTRG

		};
		void OpenTote(UniqueID uid);
	void OpenLWTask();
	void OpenRAFTask();	 
	void OpenTimeControl(int tabnum=0);
 	void OpenCombatReport(int index, bool date);
	void OpenAcUnit(int oldunit, int typestolist, int tab, int am, int unitdisplaylevel); 
	void OpenSelTrg(int squad, int tab, int unitdisplaylevel,SelectTargetMode selecttargetmode); 
	void OpenAcUnitRAF(int unit, bool spitfire,  int tab, int attackmethod); 

	void DialoguesVisible( bool vis);
	void UnPressBtns();
	void UnPressControlBtn();
	void  ClickPause();
	void ClickPlay();
#if defined(BOB_LINUX)
	void BobStripButton(const char* key);
#endif

	enum { IDD = IDDT_TITLEBAR };
	CRButton	m_IDC_DATE;
	CRButton	m_IDC_DATETIME;
	CRButton	m_IDC_FASTFORWARD;
	CRButton	m_IDC_CONTROL;
	CRButton	m_IDC_PAUSE;
	CRButton	m_IDC_PLAY;

	void ChildDialClosed(int dialnum,RDialog*,int rv);
	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	afx_msg void OnInitMenuPopup(CMenu* pPopupMenu, UINT nIndex, BOOL bSysMenu);
	afx_msg void OnInitMenu(CMenu* pMenu);
	afx_msg void OnClickedControl();
	afx_msg void OnClickedDatetime();
	afx_msg void OnShowWindow(BOOL bShow, UINT nStatus);
	afx_msg void OnClickedPause();
	afx_msg void OnClickedFastforward();
	afx_msg void OnClickedPlay();

	DECLARE_EVENTSINK_MAP()

	DECLARE_MESSAGE_MAP()
};

#endif

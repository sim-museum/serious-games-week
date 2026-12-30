#if !defined(AFX_FILING_H__11348502_787F_11D2_9FD5_D0EC00C10000__INCLUDED_)
#define AFX_FILING_H__11348502_787F_11D2_9FD5_D0EC00C10000__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

class CFiling : public RowanDialog
{
public:
	CFiling(bool quitonok=false,CWnd* pParent = NULL);
	static CString selectedfile;
	static bool SaveTimedGame();
	static	bool	LoadGame(CString);
	static	bool	SaveGame(CString);
	bool quitonok;
#if defined(BOB_LINUX)
	void BobScrOpen(const char* ext);
	void BobScrEvent();
	void BobScrSaveAs(const char* name);
	~CFiling();
#endif
	enum { IDD = IDD_FILING };

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
	void OnOK(); 

	afx_msg void OnCancelTitle();
	afx_msg void OnOKTitle();
	DECLARE_EVENTSINK_MAP()
	DECLARE_MESSAGE_MAP()
};

#endif

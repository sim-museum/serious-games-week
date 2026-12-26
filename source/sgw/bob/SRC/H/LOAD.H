#if !defined(AFX_LOAD_H__11348503_787F_11D2_9FD5_D0EC00C10000__INCLUDED_)
#define AFX_LOAD_H__11348503_787F_11D2_9FD5_D0EC00C10000__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif

class	LoadSaveDescriminate
{
public:
	enum	{MAXPRIORITY=10,NOLISTNOERROR=0,NOLISTERROR1=-1};
	virtual int	AllowFile(FileNum dirname,char* filename) const
	{return 1;}
};

enum	LSD_State {LSD_LOAD,LSD_SAVE,LDS_DISABLE_SEP=4,LSD_LOAD_DESELECT=4,LSD_SAVE_DESELECT};

class CLoad : public RowanDialog
{
public:
	static LoadSaveDescriminate	loadsaveallowall;
	CLoad(int dialresource,LSD_State initialstate,
		FileNum dirname,CString wildcard,CString& defaultandreturn,
		const LoadSaveDescriminate& loadsavediscriminator=loadsaveallowall,
		CWnd* pParent = NULL);
	FileNum	dirname;
	CString	wildcard;
	CString& filename;
	const	LoadSaveDescriminate& loadsavediscriminator;
	int currrow;
	bool	listempty;
	bool alreadyclickedok;
	enum { IDD = IDD_LOAD };
	CRButton	m_IDC_FILEOK;
	CRListBox	m_IDC_RLISTBOXFILE;
	CRStatic	m_IDC_LOADNAME;
	CREdit		m_IDC_SAVENAME;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:
	void PrintFileName();
	void MakeFileList();

	afx_msg void OnTextChangedSavename(LPTSTR text);
	afx_msg void OnReturnPressedSavename(LPCTSTR text);
	afx_msg void OnSelectRlistboxfile(long row, long column);
	virtual BOOL OnInitDialog();
	afx_msg void OnClickedFileok();
	DECLARE_EVENTSINK_MAP()

	afx_msg	void	OnSelectTab();
	MSG2(OnSelectTab)	{OnSelectTab();return 0;}

	DECLARE_MESSAGE_MAP()
};

#endif

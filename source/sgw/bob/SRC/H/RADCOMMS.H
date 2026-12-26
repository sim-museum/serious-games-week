#if !defined(AFX_RADCOMMS_H__354A1BA2_8ECF_11D3_8ADB_00A0D21BD395__INCLUDED_)
#define AFX_RADCOMMS_H__354A1BA2_8ECF_11D3_8ADB_00A0D21BD395__INCLUDED_

#if _MSC_VER > 1000
#pragma once
#endif

class RadioComms : public RowanDialog
{
public:
	static RDialog* Make(int msg);

	RadioComms(int msg, CWnd* pParent = NULL);
	int currmsg;
	enum { IDD = IDD_CHAT };
	CRListBox	m_IDC_RLISTBOXCTRL1;

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	virtual BOOL OnInitDialog();
	DECLARE_MESSAGE_MAP()
};

#endif

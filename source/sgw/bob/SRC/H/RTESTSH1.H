#if !defined(AFX_RTESTSH1_H__67C77A87_A927_11D1_9B68_444553540000__INCLUDED_)
#define AFX_RTESTSH1_H__67C77A87_A927_11D1_9B68_444553540000__INCLUDED_

#if _MSC_VER >= 1000
#pragma once
#endif
#include "FLYINIT.H"

class	Inst3d;
class	View3d;
class Rtestsh1 : public RowanDialog
{

public:
	static	bool	tempblockkeys;
	static Inst3d*	tmpinst;
	static View3d*	tmpview;
	static int	setup3dstatus;
	static Rtestsh1* THISTHIS;
	enum	Setup3dStatuses {S3D_STOPPED=0,S3D_STARTSETUP=1,S3D_DONESHEET=2,S3D_DONEBACK=4,S3D_NEED=3,S3D_GOING=8};
	bool wasrunning;
	bool	nestedcallsblocker;
	~Rtestsh1();
	Rtestsh1(CWnd* pParent = NULL,bool fIsRunning=false);
	Rtestsh1(UniqueID uid,CWnd* pParent = NULL,bool fIsRunning=false);
	PlaneTypeSelect m_actype;
	UniqueID trg_uid;
	void	Launch3d(bool);
	void	OnOK();
	void	OnCancel();
	static Setup3dStatuses Start3d(Setup3dStatuses);

	enum { IDD = IDDS_testch1 };

	protected:
	virtual void DoDataExchange(CDataExchange* pDX);

protected:

	afx_msg void OnReplayPlayback();
	afx_msg void OnReplayRecord();
	afx_msg void OnComms();
	afx_msg void OnPaint();
	afx_msg void OnGetString();
	MSG2_0v(OnGetString);
	DECLARE_MESSAGE_MAP()
};

#endif

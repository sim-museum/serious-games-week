/*
	 Battle of Britain
	 Copyright (C) 2000, 2001 Empire Interactive (Europe) Ltd,
	 677 High Road, North Finchley, London N12 0DA

	 Please see the document licence.doc for the full licence agreement

2. LICENCE
 2.1 	
 	Subject to the provisions of this Agreement we now grant to you the 
 	following rights in respect of the Source Code:
  2.1.1 
  	the non-exclusive right to Exploit  the Source Code and Executable 
  	Code on any medium; and 
  2.1.2 
  	the non-exclusive right to create and distribute Derivative Works.
 2.2 	
 	Subject to the provisions of this Agreement we now grant you the
	following rights in respect of the Object Code:
  2.2.1 
	the non-exclusive right to Exploit the Object Code on the same
	terms and conditions set out in clause 3, provided that any
	distribution is done so on the terms of this Agreement and is
	accompanied by the Source Code and Executable Code (as
	applicable).

3. GENERAL OBLIGATIONS
 3.1 
 	In consideration of the licence granted in clause 2.1 you now agree:
  3.1.1 
	that when you distribute the Source Code or Executable Code or
	any Derivative Works to Recipients you will also include the
	terms of this Agreement;
  3.1.2 
	that when you make the Source Code, Executable Code or any
	Derivative Works ("Materials") available to download, you will
	ensure that Recipients must accept the terms of this Agreement
	before being allowed to download such Materials;
  3.1.3 
	that by Exploiting the Source Code or Executable Code you may
	not impose any further restrictions on a Recipient's subsequent
	Exploitation of the Source Code or Executable Code other than
	those contained in the terms and conditions of this Agreement;
  3.1.4 
	not (and not to allow any third party) to profit or make any
	charge for the Source Code, or Executable Code, any
	Exploitation of the Source Code or Executable Code, or for any
	Derivative Works;
  3.1.5 
	not to place any restrictions on the operability of the Source 
	Code;
  3.1.6 
	to attach prominent notices to any Derivative Works stating
	that you have changed the Source Code or Executable Code and to
	include the details anddate of such change; and
  3.1.7 
  	not to Exploit the Source Code or Executable Code otherwise than
	as expressly permitted by  this Agreement.

questions about this file may be asked at bob@rowansoftware.com a
better place to ask is http://www.simhq.com/ or even :-
http://www.simhq.com/cgi-bin/boards/cgi-bin/forumdisplay.cgi?action=topics&forum=Battle+of+Britain&number=40&DaysPrune=20&LastLogin=
*/

#include "STDAFX.H"
#include "MIG.H"
#include "RTESTSH1.H"
#include	"STUB3D.H"
#define	F_GRAFIX
#include	"FILES.G"
#include	"MISSMAN2.H"
#include	"REPLAY.H"
#if defined(BOB_LINUX)
extern "C" int bob_replay_keep(const char*);
#endif
#include	"PERSONS2.H"
#include	"GLOBREFS.H"
#include	"IMAGEMAP.G"
#include	"IMAGEMAP.H"
#include	"GAMESET.H"
#include	"MILES.H"

#ifdef _DEBUG
#ifndef THIS_FILE_DEFINED
#undef THIS_FILE
static char THIS_FILE[] = __FILE__;
#endif
#endif

extern	ULong	GR_Pack_Targ_S3_E0;
static bool once;

View3d*	Rtestsh1::tmpview=NULL;
Inst3d*	Rtestsh1::tmpinst=NULL;
bool	Rtestsh1::tempblockkeys=false;

int	Rtestsh1::setup3dstatus=0;
Rtestsh1*	Rtestsh1::THISTHIS=NULL;
Rtestsh1::Rtestsh1(CWnd* pParent ,bool fIsRunning)
	: RowanDialog(IDD, pParent)

{
	THISTHIS=this;
	setup3dstatus=S3D_STARTSETUP;
	nestedcallsblocker=false;
	wasrunning=fIsRunning;
	if (!fIsRunning) 
		tmpinst=NULL;
	once=true;
	trg_uid=UID_Null;
	tempblockkeys=true;

}

Rtestsh1::Rtestsh1(UniqueID uid,CWnd* pParent,bool)	: RowanDialog(IDD,pParent)

{
	THISTHIS=this;
	setup3dstatus=S3D_STARTSETUP;
	nestedcallsblocker=false;
	once=true;
	tmpinst=NULL;
	trg_uid=uid;
	tempblockkeys=true;

}

void Rtestsh1::OnCancel()
{
	if (!nestedcallsblocker)
	{
		nestedcallsblocker=true;

		Image_Map.UnLoadImageMapPtrs();

		if (tmpinst)
			tmpinst->Paused(TRUE);
#if defined(BOB_LINUX)
		{
			char kp[300]; strcpy(kp,"replay.dat"); _Replay.GetReplayFilename(kp);
			bob_replay_keep(kp);
		}
#endif
		if (tmpview)
		{
			delete tmpview;
			tmpview=NULL;
		}
		CDialog::OnCancel();
		AfxGetMainWnd()->ModifyStyle(WS_THICKFRAME,NULL);
		AfxGetMainWnd()->ShowWindow(SW_SHOWMAXIMIZED);
	}

	if (RFullPanelDial::gamestate==RFullPanelDial::HOT || RFullPanelDial::gamestate==RFullPanelDial::QUICK)
		Save_Data.ChangeMode(SaveData::UIR_SCRAMBLE);
	else
			Save_Data.ChangeMode(SaveData::UIR_FRAG);

}
static int debugcounter=0;
void	Rtestsh1::OnOK()
{
	if (!nestedcallsblocker)
	{
		nestedcallsblocker=true;
		if (tmpinst)
			tmpinst->Paused(TRUE);
		delete tmpview;
		tmpview=NULL;
		delete tmpinst;
		tmpinst=NULL;
		CDialog::OnOK();
	}
	if (RFullPanelDial::gamestate==RFullPanelDial::TITLE)
		Save_Data.ChangeMode(SaveData::UIR_SCRAMBLE);
	else
		Save_Data.ChangeMode(SaveData::UIR_FRAG);
	if (RFullPanelDial::gamestate==RFullPanelDial::HOT || RFullPanelDial::gamestate==RFullPanelDial::QUICK)
		Save_Data.ChangeMode(SaveData::UIR_SCRAMBLE);
	else
		if (trg_uid)
		{
			_Miles.GoingToMapScreen();

			Save_Data.ChangeMode(SaveData::UIR_MAP);
		}
		else
			Save_Data.ChangeMode(SaveData::UIR_FRAG);
}
Rtestsh1::~Rtestsh1()
{
	THISTHIS=NULL;
	setup3dstatus=S3D_STOPPED;

}

void Rtestsh1::DoDataExchange(CDataExchange* pDX)
{
	CDialog::DoDataExchange(pDX);
	SetMaxSize(CRect(0,0,1600,1200));
}

void Rtestsh1::OnPaint() 
{
	if (!once)
	{
		CPaintDC dc(this);
		return;
	}
	once=false;
	CDialog::OnPaint();
	CRect rect;
	GetClientRect(rect);
	Start3d(S3D_DONESHEET);
}

Rtestsh1::Setup3dStatuses	Rtestsh1::Start3d(Setup3dStatuses stat)
{
	if (setup3dstatus&S3D_STARTSETUP)
	{
		setup3dstatus|=stat;
		if (setup3dstatus==7)
		{
			setup3dstatus=S3D_GOING;
			THISTHIS->PostMessage( WM_GETSTRING);
			
		}
		return S3D_STARTSETUP;
	}
	return Setup3dStatuses(setup3dstatus);
}

void	Rtestsh1::OnGetString()
{
	Launch3d(wasrunning);
}

void	Rtestsh1::Launch3d(bool flag)
{
	if (gameSettings.m_bFullScreenMode)
	{
		parent->MoveWindow(CRect(-10,-10,1300,1050),FALSE);
		SetCursorPos(0,0);
	}
	if (tmpinst==NULL)
	{
		if (trg_uid==UID_Null)
		{
			Persons4::ShutDownMapWorld();

			GR_GlobalSkillMin = SKILL_NOVICE;
			GR_GlobalSkillMax = SKILL_HERO;

			GR_NAT_ENEMY=NAT_RED;
			GR_NAT_FRIEND= NAT_BLUE;
			tmpinst=new Inst3d;
		}
		else
		{
			Persons4::InitViewFromMap(trg_uid);
			tmpinst=new Inst3d(true);
		}
	}
	if (!tmpview)
	{
		tmpview=new View3d(tmpinst,InDialAncestor()->m_hWnd,this);
		if (trg_uid==UID_Null)	tmpview->MakeInteractive(WinMode::WIN,*(CRect*)NULL,false,flag);
		else					tmpview->MakeInteractive(WinMode::WIN,*(CRect*)NULL,true);
#if BOB_LINUX
		fprintf(stderr,"[rtestsh1] View3d interactive (MakeInteractive) inst=%p view=%p trg_uid=%d\n",
		        (void*)tmpinst,(void*)tmpview,(int)trg_uid);
#endif
	}

#ifdef NDEBUG
	tmpinst->Paused(FALSE);
#endif
	tempblockkeys=false;
}

BEGIN_MESSAGE_MAP(Rtestsh1, CDialog)
	ON_WM_PAINT()
	ON_MESSAGE( WM_GETSTRING, OnGetString)

END_MESSAGE_MAP()

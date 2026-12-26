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

#define F_SOUNDS
#define F_BATTLE
#define F_COMMON
#include "STDAFX.H"
#include "MIG.H"
#include <stdlib.h>
#include "FULLPANE.H"
#include "MESSAGES.H"
#include "MIGVIEW.H"
#include "REPLAY.H"
#include "WINMOVE.H"
#include "AGGRGTOR.H"
#include "CAMPBACK.H"
#include "SAIRCLMS.H"
#include "GLOBREFS.H"
#include "PERSONS2.H"
#include "LOAD.H"
#include	"MILES.H"
#include	"BSTREAM.H"
#include "OVERLAY.H"
#include	"CREDITS.H"
#include "PACKAGE.H"
#include "UIICONS.H"	
#include "STUB3D.H"
#include	"SQDDIARY.H"
#include "RADIO.G"
#include "MONOTXT.H"
extern "C" void bob_scr_debrief_open(void);
extern "C" void bob_scr_campdebrief_open(void);
extern "C" void bob_scr_orders_arm(void);

#ifdef _DEBUG
#ifndef	THIS_FILE_DEFINED
#undef THIS_FILE
static char THIS_FILE[] = __FILE__;
#endif
#endif


bool	RFullPanelDial::incomms=false,RFullPanelDial::in3d=false,RFullPanelDial::specialevent=false;
RFullPanelDial::GameStates	RFullPanelDial::gamestate=RFullPanelDial::TITLE;
RFullPanelDial::GameSide		RFullPanelDial::gameside;

#if BOB_LINUX
extern "C" int bob_pref_live_replaylab(void)
{
	return Save_Data.gamedifficulty[GD_LIVEREPLAYLAB] ? 1 : 0;
}
extern "C" void bob_save_preferences(void)
{
	if (getenv("BOB_NO_EXIT_PREFSAVE")) return;
	if (getenv("BOB_TRACE_PREFS")) { fprintf(stderr, "[prefs] saving settings.cfg on exit (padlock box=%d)\n",
	                                         Save_Data.detail_3d[DETAIL3D_PADLOCKCHEAT] ? 1 : 0); fflush(stderr); }
	Save_Data.SavePreferences();
}
#endif

Bool RFullPanelDial::ConfirmExit(FullScreen*&fs)
{	
	CMainFrame* mainframe = ((CMainFrame*)AfxGetMainWnd());
	Save_Data.SavePreferences();
	Save_Data.ChangeMode(SaveData::UIR_FIRST);
	mainframe->m_doIExist=0;
	mainframe->DestroyWindow();

	return FALSE;
}

Bool RFullPanelDial::IntroSmackInitForCredits()
{
	if (	FILEMAN.existnumberedfile(FIL_VID_INTRO))
		LaunchSmacker(0,FIL_VID_INTRO);
	LaunchDial(new	CCredits(IDS_CT_PROGRAMMINGTEAMTITLE),1);
	return TRUE;
}
Bool RFullPanelDial::IntroSmackInit()
{
	Save_Data.InitPreferences((intptr_t)Master_3d.winst);
	if (	FILEMAN.existnumberedfile(FIL_VID_INTRO))
		Save_Data.ChangeMode(SaveData::UIR_SMACKER);
	UpdateSize();
	_Replay.DeleteTempFiles();
	FILEMAN.namenumberedfile(FIL_VID_INTRO);
	SetCursorPos(10,10);
	LaunchSmacker(0,FIL_VID_INTRO);
	return TRUE;
}
void RFullPanelDial::ResetLoadGameOption()
{
	CRListBox* prlistbox;
	prlistbox=GETDLGITEM(IDC_RLISTBOX);
	prlistbox->ReplaceString("",0,2);
}
void RFullPanelDial::ResetQuitOption()
{
	CRListBox* prlistbox;
	prlistbox=GETDLGITEM(IDC_RLISTBOX);
	prlistbox->ReplaceString("",0,0);
}

Bool RFullPanelDial::QuickMissionDesc()
{
	SetTitleText();
	LaunchDial(new CCampBack(CSQuick1::quickdef.missiondesc, IDD_QUICKTEXT),1);
	return TRUE;
}
Bool RFullPanelDial::QuickMissionParameters()
{
	LaunchDial(new QuickParameters(),1);
	return TRUE;
}

Bool RFullPanelDial::QuickMissionBlue()
{
	int	ilun[8][2]={{0}};
	int initind=0;
	for (int wave=0;wave<8;wave++)
		for (int grp=0;grp<3;grp++)
			if (CSQuick1::quickdef.line[0][wave][grp].flights||CSQuick1::quickdef.line[0][wave][grp].DutyFlags())
			{
				ilun[initind][0]=wave;
				ilun[initind][1]=grp;
				initind++;
			}
	const DialBox&	ND=*(DialBox*)NULL;

	LaunchDial(1,
		&DialList(DialBox(FIL_NULL,new QuickMissionPanel),			
			DialList ( DialBox(FIL_NULL,new EmptyChildWindow, EDGES_NOSCROLLBARS_NODRAGGING),
				(initind>0)?DialBox(FIL_NULL,new CSQuickLine(0,ilun[0][0],ilun[0][1]),EDGES_NOSCROLLBARS_NODRAGGING):ND,
				(initind>1)?DialBox(FIL_NULL,new CSQuickLine(0,ilun[1][0],ilun[1][1]),EDGES_NOSCROLLBARS_NODRAGGING):ND,
				(initind>2)?DialBox(FIL_NULL,new CSQuickLine(0,ilun[2][0],ilun[2][1]),EDGES_NOSCROLLBARS_NODRAGGING):ND,
				(initind>3)?DialBox(FIL_NULL,new CSQuickLine(0,ilun[3][0],ilun[3][1]),EDGES_NOSCROLLBARS_NODRAGGING):ND,
				(initind>4)?DialBox(FIL_NULL,new CSQuickLine(0,ilun[4][0],ilun[4][1]),EDGES_NOSCROLLBARS_NODRAGGING):ND,
				(initind>5)?DialBox(FIL_NULL,new CSQuickLine(0,ilun[5][0],ilun[5][1]),EDGES_NOSCROLLBARS_NODRAGGING):ND,
				(initind>6)?DialBox(FIL_NULL,new CSQuickLine(0,ilun[6][0],ilun[6][1]),EDGES_NOSCROLLBARS_NODRAGGING):ND

			)));
			
	return TRUE;


}
Bool RFullPanelDial::QuickMissionRed()
{

	int	ilch[8][2]={{0}};
	int initindch=0;
	for (int wave=0;wave<8;wave++)
		for (int grp=0;grp<3;grp++)
			if (CSQuick1::quickdef.line[1][wave][grp].flights||CSQuick1::quickdef.line[1][wave][grp].DutyFlags())
			{
				ilch[initindch][0]=wave;
				ilch[initindch][1]=grp;
				initindch++;
			}
	DialBox*	ND=NULL;

	LaunchDial(1,
		&DialList(DialBox(FIL_NULL,new QuickMissionPanel),			
			DialList ( DialBox(FIL_NULL,new EmptyChildWindow, EDGES_NOSCROLLBARS_NODRAGGING),
				(initindch>0)?DialBox(FIL_NULL,new CSQuickLine(1,ilch[0][0],ilch[0][1]),EDGES_NOSCROLLBARS_NODRAGGING):*ND,
				(initindch>1)?DialBox(FIL_NULL,new CSQuickLine(1,ilch[1][0],ilch[1][1]),EDGES_NOSCROLLBARS_NODRAGGING):*ND,
				(initindch>2)?DialBox(FIL_NULL,new CSQuickLine(1,ilch[2][0],ilch[2][1]),EDGES_NOSCROLLBARS_NODRAGGING):*ND,
				(initindch>3)?DialBox(FIL_NULL,new CSQuickLine(1,ilch[3][0],ilch[3][1]),EDGES_NOSCROLLBARS_NODRAGGING):*ND,
				(initindch>4)?DialBox(FIL_NULL,new CSQuickLine(1,ilch[4][0],ilch[4][1]),EDGES_NOSCROLLBARS_NODRAGGING):*ND,
				(initindch>5)?DialBox(FIL_NULL,new CSQuickLine(1,ilch[5][0],ilch[5][1]),EDGES_NOSCROLLBARS_NODRAGGING):*ND,
				(initindch>6)?DialBox(FIL_NULL,new CSQuickLine(1,ilch[6][0],ilch[6][1]),EDGES_NOSCROLLBARS_NODRAGGING):*ND
				)));
			
	return TRUE;
}

Bool RFullPanelDial::QuickMissionInit()
{
	LaunchDial(0,new CSQuick1);

#ifndef	BOB_DEMO_VER
	ChangeFamilyAnim();
#endif

	return QuickMissionDesc();
		
	return TRUE;
}
Bool RFullPanelDial::BoBFragInit()
{
	LaunchDial(new BoBFrag,0);
	if (incomms)
		LaunchDial(new CommsChat,1);


		
	return TRUE;
}

#ifndef	BOB_DEMO_VER

Bool RFullPanelDial::QuickViewInit()
{
	DialBox	Top(FIL_NULL,new CQuickView);
	int	ilun[8][2]={{0}};
	int initind=0;



	for (int wave=0;wave<8;wave++)
		for (int grp=0;grp<3;grp++)
			if (CSQuick1::quickdef.line[1][wave][grp].flights)
			{
				ilun[initind][0]=wave;
				ilun[initind][1]=grp;
				initind++;
			}


	int	ilch[8][2]={{0}};
	int initindch=0;
	for (int wave=0;wave<8;wave++)
		for (int grp=0;grp<3;grp++)
			if (CSQuick1::quickdef.line[0][wave][grp].flights)
			{
				ilch[initindch][0]=wave;
				ilch[initindch][1]=grp;
				initindch++;
			}
	DialBox*	ND=NULL;

	LaunchDial(0,
		&DialList(Top,			
			DialList ( DialBox(FIL_NULL,new EmptyChildWindow, EDGES_NOSCROLLBARS_NODRAGGING),
				(initind>0)?DialBox(FIL_NULL,new CViewQList(1,ilun[0][0],ilun[0][1]),EDGES_NOSCROLLBARS_NODRAGGING):*ND,
				(initind>1)?DialBox(FIL_NULL,new CViewQList(1,ilun[1][0],ilun[1][1]),EDGES_NOSCROLLBARS_NODRAGGING):*ND,
				(initind>2)?DialBox(FIL_NULL,new CViewQList(1,ilun[2][0],ilun[2][1]),EDGES_NOSCROLLBARS_NODRAGGING):*ND,
				(initind>3)?DialBox(FIL_NULL,new CViewQList(1,ilun[3][0],ilun[3][1]),EDGES_NOSCROLLBARS_NODRAGGING):*ND,
				(initind>4)?DialBox(FIL_NULL,new CViewQList(1,ilun[4][0],ilun[4][1]),EDGES_NOSCROLLBARS_NODRAGGING):*ND,
				(initind>5)?DialBox(FIL_NULL,new CViewQList(1,ilun[5][0],ilun[5][1]),EDGES_NOSCROLLBARS_NODRAGGING):*ND,
				(initind>6)?DialBox(FIL_NULL,new CViewQList(1,ilun[6][0],ilun[6][1]),EDGES_NOSCROLLBARS_NODRAGGING):*ND,
				(initind>7)?DialBox(FIL_NULL,new CViewQList(1,ilun[7][0],ilun[7][1]),EDGES_NOSCROLLBARS_NODRAGGING):*ND
				),
			DialList ( DialBox(FIL_NULL,new EmptyChildWindow,EDGES_NOSCROLLBARS_NODRAGGING),
				(initindch>0)?DialBox(FIL_NULL,new CViewQList(0,ilch[0][0],ilch[0][1]),EDGES_NOSCROLLBARS_NODRAGGING):*ND,
				(initindch>1)?DialBox(FIL_NULL,new CViewQList(0,ilch[1][0],ilch[1][1]),EDGES_NOSCROLLBARS_NODRAGGING):*ND,
				(initindch>2)?DialBox(FIL_NULL,new CViewQList(0,ilch[2][0],ilch[2][1]),EDGES_NOSCROLLBARS_NODRAGGING):*ND,
				(initindch>3)?DialBox(FIL_NULL,new CViewQList(0,ilch[3][0],ilch[3][1]),EDGES_NOSCROLLBARS_NODRAGGING):*ND,
				(initindch>4)?DialBox(FIL_NULL,new CViewQList(0,ilch[4][0],ilch[4][1]),EDGES_NOSCROLLBARS_NODRAGGING):*ND,
				(initindch>5)?DialBox(FIL_NULL,new CViewQList(0,ilch[5][0],ilch[5][1]),EDGES_NOSCROLLBARS_NODRAGGING):*ND,
				(initindch>6)?DialBox(FIL_NULL,new CViewQList(0,ilch[6][0],ilch[6][1]),EDGES_NOSCROLLBARS_NODRAGGING):*ND,
				(initindch>7)?DialBox(FIL_NULL,new CViewQList(0,ilch[7][0],ilch[7][1]),EDGES_NOSCROLLBARS_NODRAGGING):*ND
			)));
			
	return TRUE;
}

#endif

static RDialog* flybox;


void	RFullPanelDial::ChildDialClosed(int,RDialog* d,int l)
{
	if (localnote)
		(this->*localnote)(d,l);
	

}
Bool RFullPanelDial::StartFlying()
{
	bool fIsRunning=in3d;
	in3d=true;
#ifndef NDEBUG
#define PLACEMENT	CRect(0,0,1024,768)
#else
#define	PLACEMENT	Place(POSN_CENTRE,POSN_CENTRE, 0, 0)
#endif
	OverLay.loader_art=FIL_LOADING;
	LogChild(0,
		flybox=MakeTopDialog(PLACEMENT,DialBox(OverLay.loader_art,new Rtestsh1(NULL,fIsRunning),EDGES_NOSCROLLBARS)));

#undef PLACEMENT 
	localnote=(&RFullPanelDial::OnFlyingClosed);
	return TRUE;
}

#if defined(BOB_LINUX)
extern "C" int bob_start_replay_active(void);
extern "C" int bob_start_replay_repeat(void);
extern "C" void bob_request_quit(int);
#endif
bool RFullPanelDial::OnFlyingClosed(RDialog*,int rv)
{

	FullScreen* s=NULL;

	if (rv==IDCANCEL)
	{
			LaunchScreen(&options3d);
	}
	else
	{
		if (!_Replay.RestorePosition)
		{
			strcpy(_Replay.pfilename,Save_Data.lastreplayname);
		}

		in3d=false;

#ifndef	BOB_DEMO_VER
		CMainFrame* main=(CMainFrame*)AfxGetMainWnd();
		main->m_titlebar.Redraw();

		if (_Replay.RestorePosition)
		{
			LaunchScreen(&replaysave);
		}
		else if (_Replay.MenuViewPlayback)
		{
#if defined(BOB_LINUX)
			if (bob_start_replay_active()) {
				_Replay.QMPlayback=false;
				if (!bob_start_replay_repeat()) {
					fprintf(stderr, "[start] replay: the playback is over -> the game exits\n"); fflush(stderr);
					bob_request_quit(0);
				}
			}
			else
#endif
			LaunchScreen(&replayload);
			_Replay.QMPlayback=false;
		}
		else
		if (gamestate==HOT || gamestate==QUICK)
		{	
			if (!_Replay.QMPlayback)
			{
				if (_DPlay.PlayerCreated && !_DPlay.Host)
				{
					FullScreen* fs;
					SelectReadyRoom(fs);
					LaunchScreen(fs);
				}
				else
#endif
				{
					LaunchScreen(&quickmissiondebrief);
					bob_scr_debrief_open();
				}
#ifndef	BOB_DEMO_VER
			}
			else
			{
				_Replay.QMPlayback=false;
				LaunchScreen(&replaysave);
			}
		}
		else
		if (gamestate==MATCH)
		{
			_Replay.QMPlayback=false;
			FullScreen* fs;
			SelectReadyRoom(fs);
			LaunchScreen(fs);
		}else
		{
			_Replay.QMPlayback=false;
			if (!_Replay.MapPlayback)
			{
				CMainFrame* main=(CMainFrame*)AfxGetMainWnd();

				if (_DPlay.PlayerCreated)
				{
					if (_DPlay.Host)
					{
						_DPlay.SendStatusChange(DPlay::CPS_MAP);
					}
					else
					{
						_DPlay.SendStatusChange(DPlay::CPS_DEBRIEF);
					}
				}

				main->m_toolbar1.SetFiltersFromSaveGame();
				m_pView->m_mapdlg.Invalidate();

				main->m_titlebar.Redraw();

				MMC.NextMission();
				Persons4::StartUpMapWorld(true);

				{
					LaunchMap(s, true);
					bob_scr_campdebrief_open();
				}
			}
			else
			{
				Persons4::StartUpMapWorld(true,"rbackup.dat");
				_Replay.MapPlayback=false;
				LaunchMap(s, true);
			}
		}								
#endif
	}
	return true;
}

#ifndef	BOB_DEMO_VER

Bool	RFullPanelDial::Pseudo3D(FullScreen*&fs)
{
	FragFly(fs);

	OnFlyingClosed(this,0);
	return FALSE;
}
#if defined(BOB_LINUX)
extern "C" int bob_scr_wanted(void);
extern "C" int bob_mp_old_pages(void);
extern "C" int bob_mp_late_once(void);
#endif
Bool	RFullPanelDial::FragFly(FullScreen*&fs)
{
	if (_DPlay.PlayerCreated)
	{
		if (_DPlay.Host)
		{
			if (!_DPlay.UINetworkSelectFly())
				return FALSE;
		}
		else
		{
			if (!_DPlay.FlyNowFlag)
			{
				if (DPlay::H2H_Player[0].status==DPlay::CPS_3D)
				{
#if defined(BOB_LINUX)
					if (!getenv("BOB_MP_LATEJOIN"))
					{
						const bool again = !bob_mp_late_once();
						if (!again && (!bob_scr_wanted() || bob_mp_old_pages()))
						{
							char who[] = "Game";
							char msg[] = "The flight has already started. Wait here for the host's next flight.";
							_DPlay.DisplayChatDialogue(who, msg);
							_DPlay.AddChatMessageToBuffer(who, msg);
						}
						fprintf(stderr, "[mp] FragFly: the host is flying; no joining mid-flight (BOB_MP_LATEJOIN=1 allows it)%s\n", again ? " (said already)" : "");
						return FALSE;
					}
#endif
					if (!_DPlay.JoinGame())
					{
						_DPlay.SendStatusChange(DPlay::CPS_FRAG);
						return FALSE;			
					}
				}
				else
				{
					return FALSE;
				}
			}
		}
	}
		MMC.msgwithsmacker = 0;
		MMC.smacker = FIL_NULL;

		#if defined(BOB_LINUX)
		if (_DPlay.GameType==DPlay::COMMSCAMPAIGN && DPlay::H2H_Player[_DPlay.mySlot].squadron!=-1)
		{
			MMC.playersquadron=BobH2HSq(DPlay::H2H_Player[_DPlay.mySlot]);
			MMC.playeracnum=DPlay::H2H_Player[_DPlay.mySlot].position;
		}
		else
#endif
		if (Todays_Packages[0].packagestatus!=Profile::PS_SPARE)
		{
			MMC.playersquadron=Todays_Packages[0][0].squadnum;
			MMC.playeracnum=0;
		}
		if (!_DPlay.PlayerCreated && _Replay.IsCampState(gamestate))
		{
			_Replay.SaveTempSaveGame(_Replay.replaysavebackup);
		}

		return(TRUE);

}

#endif

Bool	RFullPanelDial::FragFly2(FullScreen*&fs)
{
	if (MMC.playersquadron==-1)
		return FALSE;
	if (!_DPlay.PlayerCreated && _Replay.IsCampState(gamestate))
	{
		_Replay.SaveTempSaveGame(_Replay.replaysavebackup);
	}

	return TRUE;
}
Bool	RFullPanelDial::FragBackupOptions(FullScreen*&fs)
{
	pdial[0]->RefreshData(-1);
	return TRUE;
}
Bool	RFullPanelDial::ReturnToMap(FullScreen*&fs)
{
	if (gamestate==QUICK)
		return TRUE;
	_DPlay.SendStatusChange(DPlay::CPS_MAP);
#ifndef	BOB_DEMO_VER
	LaunchMap(fs, false);
#endif
	return FALSE;
}

#ifndef	BOB_DEMO_VER

Bool	RFullPanelDial::ExitLastDay(FullScreen*&fs)
{
		CloseVideo();
		Save_Data.ChangeMode(SaveData::UIR_SCRAMBLE);
		return TRUE;

}
Bool	RFullPanelDial::ReturnToMapAfterReview(FullScreen*&fs)
{
	if (Node_Data.review.messages[Node_Data.review.latest].title ==  IDS_PHRASE_TITLE_FIGHTERCOMMANDEXHAUSTED)
	{
		fs=&title;
	}else{
		_DPlay.SendStatusChange(DPlay::CPS_MAP);
		Persons4::StartUpMapWorld();

		LaunchMap(fs, false);
	}
	return FALSE;
}

bool RFullPanelDial::CommsPlayer(int pos, int& i, int squadnum)
{
	if (!RFullPanelDial::incomms)
		return false;
	i = 0;
	while	(		(i < MAXPLAYERS)
			)
	{
		if	(		(DPlay::H2H_Player[i].squadron == squadnum)
			&&		(DPlay::H2H_Player[i].position == pos)
			&&		(DPlay::H2H_Player[i].status!=DPlay::CPS_NONE)

			)
			return (true);
		i++;
	}
	return (false);
}
bool RFullPanelDial::DuplicateCommsPlayer(int pos, int player, int squadnum)
{
	int i = 0;
	while	(		(i < player)
			)
	{
		if	(		(DPlay::H2H_Player[i].squadron == squadnum)
			&&		(DPlay::H2H_Player[i].position == pos)

			)
			return (true);
		i++;
	}
	return (false);
}


#endif

Bool RFullPanelDial::QuitFlying(FullScreen*&fs)
{
	if (_DPlay.PlayerCreated)
		return FALSE;

	flybox->PostMessage(WM_COMMAND,IDOK,NULL);
	return FALSE;
}


Bool RFullPanelDial::QuickMissionDebriefInit()
{
	CRListBox* prlistbox;
	prlistbox=GETDLGITEM(IDC_RLISTBOX);
#ifndef	BOB_DEMO_VER
	if (incomms)
		prlistbox->ReplaceString("",0,3);
	else
		prlistbox->ReplaceString(RESSTRING(REPLAY),0,3);
#endif

	prlistbox->SetHilightCol(1);
	prlistbox->SetHilightRow(0);

	LaunchDial(new 	RAFCombat(0, false),0);

	return TRUE;
}
Bool RFullPanelDial::QuickMissionDebriefGrndInit()
{
	CRListBox* prlistbox;
	prlistbox=GETDLGITEM(IDC_RLISTBOX);
#ifndef	BOB_DEMO_VER
	if (incomms)
		prlistbox->ReplaceString("",0,3);
	else
		prlistbox->ReplaceString(RESSTRING(REPLAY),0,3);
#endif

	prlistbox->SetHilightCol(2);
	prlistbox->SetHilightRow(0);

	currDiaryEntry = 0;

	Diary::Player*	pptr = Squad_Diary.GetFirstPlayer();
 	SquadronBase*	squad;
 	squad =	Squad_Diary.GetSquadron(pptr);


 	if (RFullPanelDial::gameside != RFullPanelDial::SIDE_LW)
	{
		sq = (SquadNum)squad->squadnum;
		sqdetails[0]  = Squad_Diary.FindLast(sq);
		sqdetails[1]  = NULL;
		LaunchDial(new RAFDiaryDetails(&sq, &currDiaryEntry, sqdetails,true),0);
	}else
	{
		sq = (SquadNum)squad->squadnum;
		sqdetails[0]  = Squad_Diary.FindLast(sq);
		sqdetails[1]  = NULL;
		LaunchDial(new LWDiaryDetails(&sq, &currDiaryEntry, sqdetails,true),0);
	}
	return TRUE;
}

Bool RFullPanelDial::ReplayLoadInit()
{
	if (_Replay.IsCampState(gamestate))
	{
		_Replay.BackupSaveGame();
	}

	CString	wildcard="*.cam";
	selectedfile=Save_Data.lastreplayname;
	strcpy(_Replay.pfilename,selectedfile);

	LaunchDial(new	CLoad(IDDX_SREPLAY,LSD_LOAD,	FIL_VIDEOS_START_DIR,wildcard,selectedfile),0);

	return TRUE;
}
Bool RFullPanelDial::ReplaySaveInit()
{
	if (_Replay.IsCampState(gamestate))
	{
		_Replay.BackupSaveGame();
	}


	CRListBox* prlistbox;
	prlistbox=GETDLGITEM(IDC_RLISTBOX);
	if (_Replay.RestorePosition)
		prlistbox->ReplaceString("",0,2);
	else
		prlistbox->ReplaceString(RESSTRING(VIEW),0,2);

	CString	wildcard="*.cam";
	selectedfile=Save_Data.lastreplayname;

	if (!_Replay.RestorePosition)
	{
		strcpy(_Replay.pfilename,"replay.dat");
	}

	LaunchDial(new	CLoad(IDDX_SAVEREPLAY,LSD_SAVE,	FIL_VIDEOS_START_DIR,wildcard,selectedfile),0);

	return TRUE;
}

#ifndef	BOB_DEMO_VER
Bool RFullPanelDial::CampaignSelectInit()
{
	CRListBox* prlistbox;
	prlistbox=GETDLGITEM(IDC_RLISTBOX);
	prlistbox->SetHilightRow(0);
	prlistbox->SetHilightCol(1);

	LaunchDial(new CSCampaign,0);
	ChangeCamp(0);
	return TRUE;
} 
Bool RFullPanelDial::CampaignEnterNameInit()
{
	CRListBox* prlistbox;
	prlistbox=GETDLGITEM(IDC_RLISTBOX);
	prlistbox->SetHilightRow(0);
	prlistbox->SetHilightCol(1);
 	Node_Data.BuildTargetTable();
 	Node_Data.LoadCleanNodeTree();
	MMC.fav.flyon=0;
	MMC.fav.flyonfav=-1;
	if (RFullPanelDial::gamestate==RFullPanelDial::PILOT)
	{
		LaunchDial(new ControlFly,0);
		LaunchDial(new CampaignEnterName(whichcamp),1);
	}
	else
	{
		LaunchDial(new CampaignEnterName(whichcamp),1);
		LaunchSmacker(2,FileNum(FIL_VID_PHASE1BEGINS+whichcamp));
	}

	return TRUE;
}

Bool RFullPanelDial::EndDayReviewInit()
{
	LaunchDial(new EndOfDayReviewList,0);
	ChangeReview(Node_Data.review.latest);
	return TRUE;
}
Bool RFullPanelDial::EndWarInit()
{
	Save_Data.ChangeMode(SaveData::UIR_SMACKER);
	int	titletext = Node_Data.review.MessageTitle(Node_Data.review.latest);
	int offset = titletext - IDS_PHRASE_TITLE_MONUMENTSURVIVES;
 	File_Man.DiscardDirList(FileNum(FIL_VID_MONUMENTSURVIVES+offset));
	File_Man.ExistNumberedFile(FileNum(FIL_VID_MONUMENTSURVIVES+offset));
	LaunchSmacker(0,FileNum(FIL_VID_MONUMENTSURVIVES+offset));
  	return TRUE;

}

Bool RFullPanelDial::CampaignOverInit()
{

	return TRUE;
}

Bool RFullPanelDial::CampaignStartInit()
{
	LaunchSmacker(1,FIL_VID_INTRO);
	return TRUE;
}

Bool RFullPanelDial::LockerRoomInit()
{
	LaunchDial(new CLockerRoom,0);
	return TRUE;
}
Bool RFullPanelDial::LoadCampaign(FullScreen*&fs)
{
			return FALSE;

}
bool RFullPanelDial::LoadCampaignData()
{
	return TRUE;
}

Bool RFullPanelDial::SetUpRafLoadGame(FullScreen*&fs)
{
	CString	wildcard="*.bsr";
	selectedfile=Save_Data.lastsavegame;
	if (pdial[0])
	{
		pdial[0]->PreDestroyPanel();
		pdial[0]->DestroyPanel();
		pdial[0]=NULL;
	}

	LaunchDial(new	CLoad(IDDX_LOADFULL,LSD_LOAD,			FIL_SAVEGAMEDIR,wildcard,selectedfile),0);

	return TRUE;

}
Bool RFullPanelDial::SetUpLoadGame()
{	FullScreen* fs=NULL;
	SetUpRafLoadGame(fs);
	CRListBox* prlistbox;
	prlistbox=GETDLGITEM(IDC_RLISTBOX);
	prlistbox->SetHilightCol(0);
	prlistbox->SetHilightRow(0);

	return TRUE;

}

Bool RFullPanelDial::SetUpLWLoadGame(FullScreen*&fs)
{
	CString	wildcard="*.bsl";
	selectedfile=Save_Data.lastsavegame;
	if (pdial[0])
	{
		pdial[0]->PreDestroyPanel();
		pdial[0]->DestroyPanel();
		pdial[0]=NULL;
	}
	LaunchDial(new	CLoad(IDDX_LOADFULL,LSD_LOAD,			FIL_SAVEGAMEDIR,wildcard,selectedfile),0);

	return TRUE;

}
Bool RFullPanelDial::SelectServiceInit()
{
	LaunchDial(new CSelectService,0);
	return TRUE;
}

Bool RFullPanelDial::SelectSessionInit()
{
	LaunchDial(new CSelectSession,0);
	return TRUE;
}

Bool RFullPanelDial::VisitorsBookInit()
{
	LaunchDial(new CVisitorsBook,0);
	return TRUE;
}

Bool RFullPanelDial::ReadyRoomInit()
{
	LaunchDial(new CReadyRoom,0);
	LaunchDial(new CommsChat,1);

	return TRUE;
}

Bool RFullPanelDial::FragInit()
{
	return TRUE;
}

Bool RFullPanelDial::RadioInit()
{
	LaunchDial(new CRadio,0);
	return TRUE;
}

#endif

Bool RFullPanelDial::VariantsInit()
{
	return TRUE;
}					
void RFullPanelDial::ResetVariantOption()
{
}

#ifndef BOB_DEMO_VER

Bool RFullPanelDial::PaintShopDesc()
{
	if (pdial[0])
	{
		pdial[0]->PreDestroyPanel();
		pdial[0]->DestroyPanel();
		pdial[0]=NULL;
	}
	if (pdial[1])
	{
		pdial[1]->PreDestroyPanel();
		pdial[1]->DestroyPanel();
		pdial[1]=NULL;
	}

	if (DPlay::H2H_Player[_DPlay.mySlot].squadron	< PT_GER_FLYABLE)
	{
		LaunchDial(new CCommsPaint,0);
		LaunchDial(new CCurrEmblem,1);
	}
	return TRUE;
}
	
Bool RFullPanelDial::PaintShopInit()
{
	if	(_DPlay.GameType <= DPlay::TEAMPLAY)
		LaunchDial(new CCommsDeathMatchAc,2);


	return PaintShopDesc();
	
	return TRUE;
}

#endif	#ifndef BOB_DEMO_VER

Bool RFullPanelDial::ReplayLoad(FullScreen*&fs)
{

	CString file =selectedfile;
	Save_Data.lastreplayname=selectedfile;

	char* temp;
	temp=file.GetBuffer(0);

	_Replay.LoadReplayData(temp);

#if defined(BOB_LINUX)
	if (getenv("BOB_TRACE_REPLAY"))
		fprintf(stderr, "[replayload] selectedfile='%s' pfilename='%s' valid=%d\n",
		        temp, &_Replay.pfilename[0], (int)_Replay.ValidReplayFile()), fflush(stderr);
#endif
	if (!_Replay.ValidReplayFile())
	{
		RMessageBox(IDS_BOB,IDS_INVALIDREPLAYFILE,NULL,IDS_OK);
		return FALSE;
	}

	_Replay.Playback=TRUE;
	_Replay.Record=FALSE;

	Miss_Man.currcampaignnum = MissMan::SCRAMBLECAMPAIGN;
	Miss_Man.camp = Miss_Man.campaigntable[MissMan::SCRAMBLECAMPAIGN];
	Node_Data.BuildTargetTable();
	SetTitleText(true);

	return TRUE;
}
Bool RFullPanelDial::ReplaySave(FullScreen*&fs)
{

	CString file =selectedfile;

#if defined(BOB_LINUX)
	{
		const char* b=(const char*)file; const char* dot=strrchr(b,'.');
		size_t n=dot?(size_t)(dot-b):strlen(b); bool blank=true;
		for (size_t i=0;i<n;i++) if (b[i]!=' ' && b[i]!='\t') blank=false;
		if (blank)
		{
			fprintf(stderr,"[replaysave] refused: empty replay name ('%s')\n",b);
			RMessageBox(IDS_BOB,IDS_NOTSAVE,NULL,IDS_OK);
			return FALSE;
		}
	}
#endif
	Save_Data.lastreplayname=selectedfile;

	char* temp;
	temp=file.GetBuffer(0);
	
	_Replay.SaveReplayData(temp);

	return TRUE;
}

Bool RFullPanelDial::ReplayView(FullScreen*&fs)
{
	if (_Replay.RestorePosition)
		return FALSE;

	if (!_Replay.MenuViewPlayback)
	{
		strcpy(_Replay.pfilename,"replay.dat");
		_Replay.QMPlayback=true;
	}

	if (!_Replay.ValidReplayFile())
	{
		RMessageBox(IDS_BOB,IDS_INVALIDREPLAYFILE,NULL,IDS_OK);
		return FALSE;
	}

	_Replay.Playback=TRUE;
	_Replay.Record=FALSE;

	Miss_Man.currcampaignnum = MissMan::SCRAMBLECAMPAIGN;
	Miss_Man.camp = Miss_Man.campaigntable[MissMan::SCRAMBLECAMPAIGN];
	Node_Data.BuildTargetTable();
	SetTitleText(true);

	return TRUE;
}

Bool RFullPanelDial::ExitVariant(FullScreen*&fs)
{
#ifndef	BOB_DEMO_VER
	if (incomms)
	{
		if (gamestate==QUICK)
			fs=&commsquick;
		else
			fs = &paintshop;

	}else
#endif
	{
		fs=&quickmission;
	}
	return TRUE;

}

#ifndef	BOB_DEMO_VER

Bool RFullPanelDial::StartComms(FullScreen*&fs)
{
	_Replay.Record=FALSE;
	_Replay.Playback=FALSE;

	_Replay.BackupPrefs(true);
	_DPlay.BackupHostPrefs();

	CSQuick1::currquickmiss=-1;
	CSQuick1::currquickfamily=-1;
	_DPlay.ClearPackages();

	if (_DPlay.StartCommsSession())
		return TRUE;
	RMessageBox(IDS_BOB,IDS_NOTCONNECTED,NULL,IDS_OK);

	return FALSE;
}

Bool RFullPanelDial::GetSessions(FullScreen*&fs)
{
	{
		_DPlay.UISelectServiceProvider(&_DPlay.ServiceName[0]);
		if (!_DPlay.UIGetSessionListUpdate())
		{

			_DPlay.ExitDirectPlay();

			if (_DPlay.StartCommsSession())
			{
				fs=&selectservice;
			}
			else
			{
				fs=&title;
			}
		}
		if (_DPlay.singlesession)
		{
			if (_DPlay.FindGoodSession())
			{
				if (_DPlay.JoinComms())
				{
					fs=&multiplayer;
					return TRUE;
				}
			}

			_DPlay.CommsMessage(IDS_BADSESSIONS2);
			return FALSE;

		}
	}
	return TRUE;
}

Bool RFullPanelDial::CreateCommsGame(FullScreen*&fs)
{
	_DPlay.UISelectServiceProvider(&_DPlay.ServiceName[0]);
	_DPlay.UIPlayerType = DPlay::PLAYER_HOST;
	return TRUE;
}

Bool RFullPanelDial::JoinCommsGame(FullScreen*&fs)
{

	return (_DPlay.JoinComms());

}

Bool RFullPanelDial::ResetMessages(FullScreen*&fs)
{
	_DPlay.InitMessages();
	fs = &radio;
	return TRUE;

}
Bool RFullPanelDial::SelectReadyRoomFromRadio(FullScreen*&fs)
{
	pdial[0]->OnOK();
	return(SelectReadyRoom(fs));
}
Bool RFullPanelDial::SelectReadyRoom(FullScreen*&fs)
{
	return SelectReadyRoomStatic(fs);
}
Bool RFullPanelDial::SelectReadyRoomStatic(FullScreen*&fs)
{

	switch (_DPlay.GameType)
	{
		case DPlay::TEAMPLAY:
		case DPlay::DEATHMATCH:
		{
			if	(_DPlay.Side)
			{
				if	(_DPlay.UIPlayerType==DPlay::PLAYER_HOST)
					fs=&readyroomhostmatch;
				else
					fs=&readyroomguestmatch;
			}else
			{
				if	(_DPlay.UIPlayerType==DPlay::PLAYER_HOST)
					fs=&readyroomhostmatchred;
				else
					fs=&readyroomguestmatchred;
			}
			break;
		}
		case DPlay::COMMSQUICKMISSION:
		{
			if	(_DPlay.Side)
			{
				if	(_DPlay.UIPlayerType==DPlay::PLAYER_HOST)
					fs=&readyroomhostqmission;
				else
					fs=&readyroomguestqmission;
			}else
			{
				if	(_DPlay.UIPlayerType==DPlay::PLAYER_HOST)
					fs=&readyroomhostqmissionred;
				else
					fs=&readyroomguestqmissionred;

			}
			break;
		}
#if defined(BOB_LINUX)
		case DPlay::COMMSCAMPAIGN:
		{
			if	(_DPlay.Side)
			{
				if	(_DPlay.UIPlayerType==DPlay::PLAYER_HOST)
					fs=&readyroomhostcampaign;
				else
					fs=&readyroomguestcampaign;
			}else
			{
				if	(_DPlay.UIPlayerType==DPlay::PLAYER_HOST)
					fs=&readyroomhostcampaignred;
				else
					fs=&readyroomguestcampaignred;
			}
			break;
		}
#endif
	}
	return TRUE;
}
#if defined(BOB_LINUX)
extern "C" void bob_string_override(unsigned id, const char* text);
#endif
Bool RFullPanelDial::CreatePlayer(FullScreen*&fs)
{
	incomms=true;
	switch (_DPlay.GameType)
	{
		case DPlay::TEAMPLAY:
		{
			gamestate = MATCH;
			break;
		}
		case DPlay::DEATHMATCH:
		{
			gamestate = MATCH;
			break;
		}
		case DPlay::COMMSQUICKMISSION:
		{
			gamestate = QUICK;
			break;
		}
#if defined(BOB_LINUX)
		case DPlay::COMMSCAMPAIGN:
		{
			gamestate = COMMANDER;
			gameside = _DPlay.Side ? SIDE_RAF : SIDE_LW;
			break;
		}
#endif
	}

	pdial[0]->DestroyPanel();
	pdial[0]=NULL;

	ULong res;
#if defined(BOB_LINUX)
	if (getenv("BOB_TRACE_DPLAY"))
	{
		fprintf(stderr,"[mp] CreatePlayer: UIPlayerType=%d (HOST=%d GUEST=%d) -> %s\n",
			(int)_DPlay.UIPlayerType,(int)DPlay::PLAYER_HOST,(int)DPlay::PLAYER_GUEST,
			(_DPlay.UIPlayerType==DPlay::PLAYER_HOST)?"HOST path (no AttemptToJoin)":"join path");
		fflush(stderr);
	}
#endif
	if (_DPlay.UIPlayerType==DPlay::PLAYER_HOST)
	{

		res=DP_OK;

	}
	else
	{

		{

			res=_DPlay.AttemptToJoin();

			if (res==DP_OK)
			{
				res=_DPlay.SetUpPlayerInfo(&_DPlay.PlayerName[0]);

				if (res)
					res=DP_OK;
				else
					res=DPERR_INVALIDPARAM;


				if (res!=DP_OK)
				{
					RMessageBox(IDS_BOB,IDS_NOTCONTACTHOST,NULL,IDS_OK);
				}
			}
			else
			{
#if defined(BOB_LINUX)
				if (res==(ULong)0x88770118)
					RMessageBox(IDS_BOB,IDS_NOTCONTACTHOST,NULL,IDS_OK);
				else if (res==(ULong)0x88770119)
				{
					bob_string_override(IDS_NOTSESSION, "There is no place for you in this game. It is full, or its mission has fewer places: "
					                                    "One on One is for two pilots, Take-off, Landing and Free Flight for four. "
					                                    "Ask the host to choose a mission with more places, then join again.");
					RMessageBox(IDS_BOB,IDS_NOTSESSION,NULL,IDS_OK);
				}
				else
				{
					if (getenv("BOB_TRACE_DPLAY")) { fprintf(stderr,"[mp] join refused: the host's game is locked -> Incorrect password box (res=0x%lx)\n",(unsigned long)res); fflush(stderr); }
#endif
				RMessageBox(IDS_BOB,IDS_INCORRECTPASSWORD,NULL,IDS_OK);
#if defined(BOB_LINUX)
				}
#endif
			}
		}
	}


	if (res==DP_OK)
	{
#if defined(BOB_LINUX)
		if (_DPlay.GameType!=DPlay::COMMSCAMPAIGN || _DPlay.UIPlayerType==DPlay::PLAYER_HOST)
#endif
		{
			Miss_Man.currcampaignnum = MissMan::SCRAMBLECAMPAIGN;
			Miss_Man.camp = Miss_Man.campaigntable[MissMan::SCRAMBLECAMPAIGN];
			MMC.currtime=28000;
			Node_Data.BuildTargetTable();
			Node_Data.LoadCleanNodeTree();

			strcpy(MMC.PlayerName,DPlay::H2H_Player[_DPlay.mySlot].name);
			SetTitleText();
		}
#if defined(BOB_LINUX)
		else
			strcpy(MMC.PlayerName,DPlay::H2H_Player[_DPlay.mySlot].name);
#endif

		MMC.playeracnum=-1;
		MMC.playersquadron=-1;

		if (!_DPlay.Side && _DPlay.GameType==DPlay::COMMSQUICKMISSION)
			CSQuick1::quickdef.plside=1;
		else
			CSQuick1::quickdef.plside=0;

		if	(	(_DPlay.GameType == DPlay::COMMSQUICKMISSION)
			&&	(_DPlay.UIPlayerType==DPlay::PLAYER_HOST)
			)
		{

			DPlay::H2H_Player[_DPlay.mySlot].squadron=-1;
			DPlay::H2H_Player[_DPlay.mySlot].position=-1;

			fs=&commsquick;
#if defined(BOB_LINUX)
		}else if	(	(_DPlay.GameType == DPlay::COMMSCAMPAIGN)
			&&	(_DPlay.UIPlayerType==DPlay::PLAYER_HOST)
			&&	!DPlay::campaignloaded
			)
		{
			if (!_DPlay.PlayerCreated && !getenv("BOB_MP2_LATESESSION"))
			{
				Bool made = _DPlay.Lobbied ? _DPlay.LobbyConnect()
				                           : _DPlay.UINewPlayer(&_DPlay.PlayerName[0],&_DPlay.SessionName[0]);
				if (made && !_DPlay.SetUpPlayerInfo(&_DPlay.PlayerName[0]))
				{
					RMessageBox(IDS_BOB,IDS_COULDNTSETUPPLAYER,NULL,IDS_OK);
					made = FALSE;
				}
				else if (!made)
					RMessageBox(IDS_BOB,IDS_NOTSESSION,NULL,IDS_OK);
				if (!made)
				{
					LaunchDial(new CLockerRoom,0);
					return FALSE;
				}
				fprintf(stderr,"[mpcamp] host session open before the map (PlayerCreated=%d)\n",(int)_DPlay.PlayerCreated);
			}
			whichcamp=_DPlay.GameIndex;
			gamestate = COMMANDER;
			gameside = _DPlay.Side ? SIDE_RAF : SIDE_LW;
			DPlay::campaignloaded=true;
			fprintf(stderr,"[mpcamp] host launches the %s campaign, phase %d\n", _DPlay.Side ? "RAF" : "Luftwaffe", whichcamp);
			LaunchMapFirstTime(fs);
			MMC.playersquadron=-1;
			MMC.playeracnum=-1;
			if (!getenv("BOB_MP2_NOMAPSTATUS"))
				_DPlay.SendStatusChange(DPlay::CPS_MAP);
			return FALSE;
#endif
		}else
		{
			SelectReadyRoom(fs);
		}

		return TRUE;
	}
	else
	{
		LaunchDial(new CLockerRoom,0);
		return FALSE;
	}
}


#if defined(BOB_LINUX)
int	bob_squad_actype(int squadnum)
{
	return (int)Node_Data[(SquadNum)squadnum].AcType();
}
extern "C" void bob_mp_seed_quickdef(int gameIndex, int isHost)
{
#if defined(BOB_LINUX)
	if (_DPlay.GameType==DPlay::COMMSCAMPAIGN) return;
#endif
	if (getenv("BOB_NO_MP_QUICKDEF")) return;
	if (CSQuick1::quickdef.currmissnum != FIL_NULL) return;

	int qi = gameIndex;
	if (qi <= 0) qi = (int)CSQuick1::currquickmiss;
	if (qi > 0)
		CSQuick1::quickdef = CSQuick1::quickmissions[qi];
	if (CSQuick1::quickdef.currmissnum == FIL_NULL)
		for (int i = 0; i < 40; i++)
		{
			QuickDef qd = CSQuick1::quickmissions[i];
			if (qd.currmissnum != FIL_NULL) { qi = i; CSQuick1::quickdef = qd; break; }
		}
	if (CSQuick1::quickdef.currmissnum != FIL_NULL)
		CSQuick1::currquickmiss = qi;

	fprintf(stderr,"[mp] seed_quickdef: scenario %d -> currmissnum=%d altmissnum=%d target=%d (Host=%d)\n",
	        qi,(int)CSQuick1::quickdef.currmissnum,(int)CSQuick1::quickdef.altmissnum,
	        (int)CSQuick1::quickdef.target,isHost);
	fflush(stderr);
}
#endif

Bool RFullPanelDial::CommsSelectFly(FullScreen*&fs)
{

	if (!_DPlay.UINetworkSelectFly())
		return FALSE;

	return TRUE;
}

#endif	BOB_DEMO_VER

Bool RFullPanelDial::InitReplay(FullScreen*&fs)
{
	_Replay.MenuViewPlayback=true;

	strcpy(_Replay.pfilename,"replay.dat");

	return TRUE;
}

#ifndef	BOB_DEMO_VER

Bool RFullPanelDial::AllowExitFromComms(FullScreen*&fs)
{
	if (!_DPlay.PlayerCreated)
	{
		CleanUpComms(fs);
		return TRUE;
	}
	return FALSE;
}

Bool RFullPanelDial::CleanUpComms(FullScreen*&fs)
{
#if defined(BOB_LINUX)
	DPlay::campaignloaded=false;
	{ extern int bob_mpcamp_hostpack, bob_mpcamp_hostsq; bob_mpcamp_hostpack=bob_mpcamp_hostsq=-1; }
#endif
	CSQuick1::currquickmiss=-1;

	CSQuick1::currquickfamily=-1;

	_DPlay.ClearPackages();

	_DPlay.UILeavingMainSheet();
	_DPlay.ExitDirectPlay();

	if (_DPlay.Lobbied)
	{
		_DPlay.Lobbied=FALSE;

		ConfirmExit(fs);
		return FALSE;
	}
	return TRUE;
}

#endif	BOB_DEMO_VER


#ifndef	BOB_DEMO_VER

void	RFullPanelDial::ChangeCamp(int campnum)
{

	if (pdial[1])
	{
		pdial[1]->PreDestroyPanel();
		pdial[1]->DestroyPanel();
		pdial[1]=NULL;
	}
	LaunchDial(new PhaseDescription(campnum),1);

	if (pdial[2])
	{
		pdial[2]->PreDestroyPanel();
		pdial[2]->DestroyPanel();
		pdial[2]=NULL;
	}
	else
		CloseVideo();

		whichcamp=campnum;
#if defined(BOB_LINUX)
		fprintf(stderr,"[campphase] whichcamp=%d (0=Convoys)\n", whichcamp);
		fflush(stderr);
#endif
		File_Man.DiscardDirList(FileNum(FIL_VID_PHASE1BEGINS+whichcamp));
		File_Man.ExistNumberedFile(FileNum(FIL_VID_PHASE1BEGINS+whichcamp));
	LaunchSmacker(2,FileNum(FIL_VID_PHASE1BEGINS+whichcamp));

}										

void	RFullPanelDial::ChangeFamilyAnim()
{
	int index = CSQuick1::currquickfamily;
	if (index > 6)
		index = 6;
	if (pdial[2])
	{
		pdial[2]->PreDestroyPanel();
		pdial[2]->DestroyPanel();
		pdial[2]=NULL;
	}
	else
		CloseVideo();

	File_Man.DiscardDirList(FileNum(FIL_VID_NOVICE+index));
	File_Man.ExistNumberedFile(FileNum(FIL_VID_NOVICE+index));
	LaunchSmacker(2,FileNum(FIL_VID_NOVICE+index));


}

void	RFullPanelDial::ChangeReview(int msgnum)
{

	if (pdial[1])
	{
		pdial[1]->PreDestroyPanel();
		pdial[1]->DestroyPanel();
		pdial[1]=NULL;
	}
	LaunchDial(new EndOfDayReviewText(msgnum),1);

 	if (pdial[2])
	{
		pdial[2]->PreDestroyPanel();
		pdial[2]->DestroyPanel();
		pdial[2]=NULL;
	}
	else
		CloseVideo();

	int	titletext = Node_Data.review.MessageTitle(msgnum);


	if (		(titletext >= IDS_PHRASE_TITLE_MONUMENTSURVIVES)
			&&	(titletext <= IDS_PHRASE_TITLE_SEALIONRAFWIN)
		)
	{
		int offset = titletext - IDS_PHRASE_TITLE_MONUMENTSURVIVES;
	 	File_Man.DiscardDirList(FileNum(FIL_VID_MONUMENTSURVIVES+offset));
		File_Man.ExistNumberedFile(FileNum(FIL_VID_MONUMENTSURVIVES+offset));
		LaunchSmacker(2,FileNum(FIL_VID_MONUMENTSURVIVES+offset));
	}else
	{
		FileNum file = FileNum((titletext - IDS_PHRASE_TITLE_RAFHEADON) + FIL_SNAP_HEADON);

		LaunchDial(new EndofDayReviewBmp(msgnum),2, file);
	}



}										



Bool	RFullPanelDial::StartCampSmacker(FullScreen*&fs)
{
	if (pdial[2])
	{
		pdial[2]->PreDestroyPanel();
		pdial[2]->DestroyPanel();
		pdial[2]=NULL;
	}
	whichcamp=(whichcamp&0x0f);
	File_Man.DiscardDirList(FileNum(FIL_VID_PHASE1BEGINS+whichcamp));
	File_Man.ExistNumberedFile(FileNum(FIL_VID_PHASE1BEGINS+whichcamp));
	return FALSE;
}
Bool	RFullPanelDial::StartCampBackground(FullScreen*&fs)
{
	return FALSE;
}
Bool	RFullPanelDial::StartCampObjectives(FullScreen*&fs)
{
	return FALSE;
}

#endif

Bool	RFullPanelDial::TitleInit()
{
	_Replay.DeleteTempFiles();
	_Replay.MenuViewPlayback=false;
	_Replay.MapPlayback=false;
	incomms=in3d=false;
	gamestate=TITLE;
	SetTitleText(true);


	return	TRUE;
}

Bool	RFullPanelDial::SetUpHotShot(FullScreen*&fs)
{
	int i; for (i=0;CSQuick1::quickmissions[i].titlename!=IDS_CONFIGIGNORED;i++)
	{}
	CSQuick1::currquickmiss=i;
	CSQuick1::quickdef=CSQuick1::quickmissions[i];
	Miss_Man.currcampaignnum = MissMan::SCRAMBLECAMPAIGN;
	Miss_Man.camp = Miss_Man.campaigntable[MissMan::SCRAMBLECAMPAIGN];
	Node_Data.BuildTargetTable();
	Node_Data.LoadCleanNodeTree();
	MMC.playersquadron=CSQuick1::quickdef.line[CSQuick1::quickdef.plside][CSQuick1::quickdef.plwave][CSQuick1::quickdef.plgrp].actype;
	MMC.playeracnum=CSQuick1::quickdef.plac;

	SetTitleText();
	CSQuick1::currquickmiss=-1;

	CSQuick1::currquickfamily=-1;


	gamestate=HOT;
	return TRUE;
}

Bool	RFullPanelDial::SetQuickState(FullScreen*&fs)
{

	Miss_Man.currcampaignnum = MissMan::SCRAMBLECAMPAIGN;
	Miss_Man.camp = Miss_Man.campaigntable[MissMan::SCRAMBLECAMPAIGN];
	Miss_Man.camp.Sky.Conditions = 0;
	Miss_Man.camp.currtime =	HR14;
	gamestate=QUICK;
	SetTitleText();

	return TRUE;
}
extern	CDC g_OffScreenDC;
void	Campaign::InitIcons()
{
		if (RFullPanelDial::gamestate==RFullPanelDial::PILOT)
		{
			if (RFullPanelDial::gameside==RFullPanelDial::SIDE_RAF)
				Todays_Packages.localplayer=NAT_RED;
			else
				Todays_Packages.localplayer=NAT_BLUE;
			Todays_Packages.britishisauto=true;
			Todays_Packages.germanisauto=true;
		}
		else
			if (RFullPanelDial::gameside==RFullPanelDial::SIDE_RAF)
			{
				Todays_Packages.localplayer=NAT_RED;
				Todays_Packages.britishisauto=false;
				Todays_Packages.germanisauto=true;
			}
			else
			{
				Todays_Packages.localplayer=NAT_BLUE;
				Todays_Packages.britishisauto=true;
				Todays_Packages.germanisauto=false;
			}
	{ const char* ba = getenv("BOB_BOTH_AUTO"); if (ba && *ba && *ba != '0') { Todays_Packages.britishisauto=true; Todays_Packages.germanisauto=true; MMC.autoscramble=true; } }
	if (Todays_Packages.localplayer==NAT_RAF)
		IconDescUI::LoadInstances(GetDC(NULL),ICON_SET_1);
	else
		IconDescUI::LoadInstances(GetDC(NULL),ICON_SET_1_LW);
	Node_Data.BuildTargetTable();
	Node_Data.LoadCleanNodeTree();
}

Bool	RFullPanelDial::SetUpPilot(FullScreen*&fs)
{
	gamestate = PILOT;
	return TRUE;
}
Bool	RFullPanelDial::SetUpCommander(FullScreen*&fs)
{
	gamestate = COMMANDER;
	return TRUE;
}

static int bob_side_override(void)
{
	const char* e = getenv("BOB_SIDE");
	if (!e || !*e) return -1;
	if (*e == 'r' || *e == 'R') return 0;
	if (*e == 'l' || *e == 'L') return 1;
	return -1;
}
Bool	RFullPanelDial::SetUpLW(FullScreen*&fs)
{
	gameside = SIDE_LW;
	if (bob_side_override() == 0) {
		gameside = SIDE_RAF;
		fprintf(stderr, "[side] BOB_SIDE=raf: SetUpLW -> SIDE_RAF\n");
	}
	return SetUpCommander(fs);
}
Bool	RFullPanelDial::SetUpRAF(FullScreen*&fs)
{
	gameside = SIDE_RAF;
	if (bob_side_override() == 1) {
		gameside = SIDE_LW;
		fprintf(stderr, "[side] BOB_SIDE=lw: SetUpRAF -> SIDE_LW\n");
	}

	return SetUpCommander(fs);
}

Bool	RFullPanelDial::IfCommsToReadyRoom(FullScreen*&fs)
{
	Miss_Man.camp = Miss_Man.campaigntable[MissMan::SCRAMBLECAMPAIGN];

#ifndef	BOB_DEMO_VER
	if (incomms)
	{

		SelectReadyRoom(fs);
	}
#endif
	if (gamestate==HOT)
		fs=&title;
	return CheckForDemo(fs);
}

#ifndef	BOB_DEMO_VER

Bool	RFullPanelDial::MapSpecialsInit()
{
	return TRUE;
}
Bool	RFullPanelDial::DeadPilotInit()
{
		LaunchSmacker(1, MMC.introsmack);
		LaunchDial(new CCampBack(IDS_PLAYERDIED),2);
	return TRUE;
}
Bool	RFullPanelDial::ContinueAlthoughDead(FullScreen*&fs)
{

		return LaunchMap(fs, true);

}
Bool	RFullPanelDial::ContinueAfterSpecialDebrief(FullScreen*&fs)
{
	MMC.msgwithsmacker = 0;


	return LaunchMap(fs, true);

	return TRUE;
}
Bool	RFullPanelDial::ReloadBecauseDead(FullScreen*&fs)
{
	char buffer[fileman::pathnamesize];
		BIStream bis(File_Man.namenumberedfile(
			File_Man.fakefile(FIL_SAVEGAMEDIR,"Auto Save.sav"),buffer));
		if (bis.is_open())
#if BOB_LINUX
		{
			extern bool bob_savegame_stream_version_ok(BIStream&, const char*);
			if (bob_savegame_stream_version_ok(bis, "Auto Save.sav"))
				bis>>Miss_Man;
		}
#else
			bis>>Miss_Man;
#endif

		return LaunchMap(fs, true);

	return TRUE;
}

Bool	RFullPanelDial::LaunchMapIfAlive(FullScreen*&fs)
{
	if (incomms || true)
	{
		return LaunchMap(fs, true);
	}
	else
		fs=&title;

	return TRUE;
}

Bool	RFullPanelDial::LaunchMapFirstTime(FullScreen*&fs)
{
	CloseVideo(); 

	FileNum f;
	m_pView->m_zoom = 2.0;
	m_pView->m_size.cx=256*4*m_pView->m_zoom-5;
	m_pView->m_size.cy=256*4*m_pView->m_zoom-5;
	m_pView->m_oldzoom=m_pView->m_zoom;
	m_pView->m_scrollpoint=CPoint(500,800);

#ifdef BOB_LINUX
	if (getenv("BOB_MAP_SCROLL"))
	{
		int sx = 500, sy = 800;

		if (sscanf(getenv("BOB_MAP_SCROLL"), "%d,%d", &sx, &sy) == 2)
		{
			m_pView->m_scrollpoint = CPoint(sx, sy);
			fprintf(stderr, "[mapext] BOB_MAP_SCROLL -> scrollpoint=(%d,%d)\n", sx, sy);
			fflush(stderr);
		}
	}
#endif
	
	CampaignZero::Fav	fav=MMC.fav;
	if (whichcamp>=0)
	{
		Miss_Man.currcampaignnum = MissMan::CampaignName(whichcamp&0x0f);
		Miss_Man.camp = Miss_Man.campaigntable[Miss_Man.currcampaignnum];

	}
#if BOB_LINUX
	if (gamestate != PILOT && getenv("BOB_CAMP_AUTOSCRAMBLE") && *getenv("BOB_CAMP_AUTOSCRAMBLE") == '1' && !MMC.autoscramble)
	{
		MMC.autoscramble = true;
		fprintf(stderr, "[start] campaign: scramble automatically (BOB_CAMP_AUTOSCRAMBLE=1)\n"); fflush(stderr);
	}
#endif
	if (gamestate == PILOT)
	{
		MMC.fav=fav;
		MMC.autoscramble=true;
		MMC.accelrates[MMC.ACCEL_NONRAIDSPD]=
			MMC.accelrates[MMC.ACCEL_RECONNSPD]=
				MMC.accelrates[MMC.ACCEL_RAIDSPD]=
					600;
		MMC.accelrates[MMC.ACCEL_DIALOGSPEED]=2;
	}

	SetTitleText();

	Node_Data.BuildTargetTable();
 	Persons4::StartUpMapWorld();
	Node_Data.SkipToDate(MMC.currdate-MMC.startdate);
	
	CMainFrame* main=(CMainFrame*)AfxGetMainWnd();
	main->m_titlebar.Redraw(true);

	{ Bool r = LaunchMap(fs, true); bob_scr_orders_arm(); return r; }
}
Bool	RFullPanelDial::DoLoadCommsGame(FullScreen*&fs)
{
	CFiling::LoadGame(selectedfile);
	if (selectedfile=="" || selectedfile[0]=='.')
		return FALSE;
	Save_Data.lastsavegame = selectedfile;

	if (CreatePlayer(fs))
	{
		LaunchMap(fs, true);
	}

	return FALSE;

}
Bool	RFullPanelDial::DoLoadGame(FullScreen*&fs)
{
#if BOB_LINUX
	if (getenv("BOB_TRACE_LOAD"))
		fprintf(stderr,"[doload] selectedfile='%s'\n", (const char*)(LPCTSTR)selectedfile);
#endif
	if (selectedfile=="" || selectedfile==".sav")
		return FALSE;
	bool ok = CFiling::LoadGame(selectedfile);
#if BOB_LINUX
	if (getenv("BOB_TRACE_LOAD"))
		fprintf(stderr,"[doload] LoadGame -> %d; calling LaunchMap\n", (int)ok);
#endif
	if (!ok)
		return FALSE;
	Save_Data.lastsavegame = selectedfile;
	return LaunchMap(fs, false);
}

#endif


Bool	RFullPanelDial::CheckForDemo(FullScreen*&fs)	
{
	return	TRUE;
}

Bool	RFullPanelDial::CheckForMissingMission(FullScreen*&fs)	
{
	if (CSQuick1::quickdef.plside)
 		gameside = SIDE_LW;
	else
		gameside = SIDE_RAF;


	
	if (CSQuick1::quickdef.currmissnum == FIL_NULL)
		return	FALSE;

	return TRUE;
}

void	DPlay::FillCSQuickStruc()
{
	ULong n;

	for (n=0;n<MAXPLAYERS;n++)
	{
		if (DPlay::H2H_Player[n].squadron==-1)
		{
			DPlay::H2H_Player[n].squadron=0;
		}

		if (DPlay::H2H_Player[n].status!=CPS_NONE)
		{

			CSQuick1::quickdef.line[0][n][0].actype=DPlay::H2H_Player[n].squadron;
			CSQuick1::quickdef.line[0][n][0].flights=1;

		}
		else
		{
			CSQuick1::quickdef.line[0][n][0].actype=0;
			CSQuick1::quickdef.line[0][n][0].flights=1;
		}
	}
}

Bool RFullPanelDial::CheckLobby(FullScreen*&fs)
{
		CloseVideo();
		Save_Data.ChangeMode(SaveData::UIR_SCRAMBLE);
	{
		int	failed=0;
		UpdateSize();
		failed=GetCurrentRes();

		PAINTSTRUCT paintstruct;
		CDC* pDC;
		pDC=BeginPaint(&paintstruct);
		if (GetDeviceCaps(pDC->m_hDC,BITSPIXEL)<15)
			failed=0;
		if (failed==0)
		{
		}
		EndPaint(&paintstruct);
		Invalidate();

		if (failed==0)
		{
			GETDLGITEM(IDC_RLISTBOX)->Clear();
			MessageBox(RESSTRING(RESWARNING), RESSTRING(BOB));
			ConfirmExit(fs);
			return FALSE;
		}
	}
		_Miles.InitSoundFonts();

	
#ifndef	BOB_DEMO_VER
	if (_DPlay.Lobbied)
	{
		fs=&multiplayer;
	}else
#endif
		_DPlay.lpDPL=NULL;;
	return CheckForDemo(fs);
}

#ifndef	BOB_DEMO_VER

Bool RFullPanelDial::CanGuestJoin(FullScreen*&fs)
{
	if (!_DPlay.FlyNowFlag)
	{
		if (DPlay::H2H_Player[0].status==DPlay::CPS_3D)
		{
			if (!_DPlay.JoinGame())
			{
				_DPlay.SendStatusChange(DPlay::CPS_READYROOM);
				return FALSE;
			}

			return TRUE;
		}
	}
	else
		return TRUE;

	return FALSE;
}

#endif

#ifndef BOB_DEMO_VER
static unsigned bobQdCrc(const void* d, unsigned long n)
{
	unsigned c=0xFFFFFFFFu; const unsigned char* p=(const unsigned char*)d;
	while (n--) { c^=*p++; for (int k=0;k<8;k++) c=(c>>1)^(0xEDB88320u&(0u-(c&1u))); }
	return ~c;
}
#endif
void	DPlay::SendCSQuickStrucToPlayers(Bool init)
{
#ifndef	BOB_DEMO_VER
	if (GameType==COMMSQUICKMISSION)
	{
		GameIndex=CSQuick1::currquickmiss;
	}
	if (getenv("BOB_TRACE_NET")) fprintf(stderr,"[netqd] send QuickDef idx=%d size=%lu crc=%08x init=%d\n",(int)CSQuick1::currquickmiss,(unsigned long)sizeof(QuickDef),bobQdCrc(&CSQuick1::quickdef,sizeof(QuickDef)),(int)init);
	SendCS((UByte*)&CSQuick1::quickdef,sizeof(QuickDef),init);
#endif
}

void	DPlay::UpdateCSQuick(UByte* pack,ULong num)
{
#ifndef	BOB_DEMO_VER
	memcpy(&CSQuick1::quickdef,pack,sizeof(QuickDef));
	if (getenv("BOB_TRACE_NET")) fprintf(stderr,"[netqd] recv QuickDef idx=%d size=%lu crc=%08x\n",(int)num,(unsigned long)sizeof(QuickDef),bobQdCrc(&CSQuick1::quickdef,sizeof(QuickDef)));
	CSQuick1::currquickmiss=num;

#endif
}

Bool RFullPanelDial::ReInitCommsInterface(FullScreen*&fs)
{
#ifndef	BOB_DEMO_VER
	_DPlay.lpDP4->Release();

	if (!_DPlay.CreateDPlayInterface())
	{

		fs=&title;
	}

#endif
	return TRUE;
}

Bool	RFullPanelDial::LobbyCheck(FullScreen*&fs)
{
#ifndef	BOB_DEMO_VER
	if (_DPlay.Lobbied)
	{
		_DPlay.ExitDirectPlay();
		_DPlay.Lobbied=FALSE;

		ConfirmExit(fs);
		return FALSE;
	}
	else if (_DPlay.UIPlayerType==DPlay::PLAYER_HOST || _DPlay.singlesession)
	{
		_DPlay.ExitDirectPlay();
		_DPlay.StartCommsSession();
		fs=&selectservice;
	}
	else
	{

		_DPlay.lpDP4->Close();

		if (!_DPlay.UIGetSessionListUpdate())
		{

			_DPlay.CommsMessage(IDS_BADSESSIONS2);
			_DPlay.ExitDirectPlay();
			fs=&title;
		}
	}
		
#endif
	return TRUE;
}

void	DPlay::CommsMessage(UINT mess)
{
	RDialog::RMessageBox(IDS_BOB,mess,NULL,IDS_OK);
}

#ifndef	BOB_DEMO_VER
Bool	DPlay::LoadRadioMessages()
{
	char buffer[fileman::pathnamesize];
	ULong n;

	File_Man.namenumberedfile(File_Man.fakefile(FIL_SAVEGAMEDIR,"radio.txt"),buffer);


	HANDLE messfile;
	bool ok;
	DWORD numread;

	messfile=CreateFile(
		buffer,
		GENERIC_READ|GENERIC_WRITE,
		FILE_SHARE_READ|FILE_SHARE_WRITE,
		NULL,
		OPEN_EXISTING,
		0,
		NULL);

	if (messfile==INVALID_HANDLE_VALUE || !GetFileSize(messfile,NULL))
	{
		InitMessages();
		return FALSE;
	}
	else
	{
		for (n=0;n<NUMRADIOMESSAGES;n++)
		{

					ReadFile(
					messfile,
					Messages[mySlot][n],
					128,
					&numread,
					NULL);
		}
		CloseHandle(messfile);
	}
	return TRUE;
}

void	DPlay::SaveRadioMessages()
{
	char buffer[fileman::pathnamesize];
	ULong n,numwrote;

	File_Man.namenumberedfile(File_Man.fakefile(FIL_SAVEGAMEDIR,"radio.txt"),buffer);

	HANDLE	messfile;

	messfile=CreateFile(
		buffer,
		GENERIC_READ|GENERIC_WRITE,
		FILE_SHARE_READ|FILE_SHARE_WRITE,
		NULL,
		OPEN_ALWAYS,
		0,
		NULL);

	for (n=0;n<NUMRADIOMESSAGES;n++)
	{

		WriteFile(
			messfile,
			Messages[mySlot][n],
			128,
			&numwrote,
			NULL);
	}

	CloseHandle(messfile);
}
#endif

void	Replay::GetReplayFilename(char* buff)
{
	char buffer[fileman::pathnamesize];

	strcpy(buffer,buff);

	File_Man.namenumberedfile(File_Man.fakefile(FIL_VIDEOS_START_DIR,buffer),buff);

}

void	DPlay::GetCommsSavename(char* buff)
{
	char buffer[fileman::pathnamesize];

	strcpy(buffer,buff);

	File_Man.namenumberedfile(File_Man.fakefile(FIL_SAVEGAMEDIR,buffer),buff);
}

void	DPlay::GetLastSaveName(char* buff)
{
	strcpy(buff,Save_Data.lastsavegame);
}

#ifndef	BOB_DEMO_VER
Bool	RFullPanelDial::ReplaySaveBack(FullScreen*&fs)
{
	if (_Replay.RestorePosition)
	{
		_Replay.Playback=TRUE;
		fs=&quickmissionflight;
	}
	else if (_Replay.IsCampState(gamestate))
	{

		LaunchMap(fs, false);
		return FALSE;
	}

	return TRUE;
}
#endif

#if defined(BOB_LINUX)
extern "C" int bob_replaylab_find(const char* campath, char* out, int n);
extern "C" int bob_replaylab_run(const char* acmi, void* parentWnd);
Bool RFullPanelDial::ReplayLab(FullScreen*&fs)
{
	char camp[260]; strcpy(camp,selectedfile); _Replay.GetReplayFilename(camp);
	char acmi[300];
	if (!bob_replaylab_find(camp,acmi,sizeof acmi))
	{
		bob_replaylab_run("",this);
		return FALSE;
	}
	bob_replaylab_run(acmi,this);
	return FALSE;
}
#endif

#if defined(BOB_LINUX)
#include <io.h>
extern "C" void bob_replay_selftest(const char* name)
{
	char rp[300]; strcpy(rp,"replay.dat"); _Replay.GetReplayFilename(rp);
	FILE* f=fopen(rp,"rb");
	if (f) fclose(f);
	else if ((f=fopen(rp,"wb"))) { unsigned long id=0x1234; fwrite(&id,sizeof id,1,f); fclose(f); }
	fprintf(stderr,"[replaysave] replay.dat at %s\n",rp);
	char nm[300]; snprintf(nm,sizeof nm,"%s.cam",name);
	_Replay.RestorePosition=false;
	if (strcmp(name,"-")) _Replay.SaveReplayData(nm);
	char pat[300]; strcpy(pat,"*.cam");
	char buffer[fileman::pathnamesize];
	char* dn=File_Man.namenumberedfile(File_Man.fakefile(FIL_VIDEOS_START_DIR,pat),buffer);
	fprintf(stderr,"[replaysave] list pattern %s\n",dn);
	_finddata_t fd; int n=0;
	long h=_findfirst(dn,&fd);
	if (h!=-1) { do { fprintf(stderr,"[replaysave] listed %s\n",fd.name); n++; } while (!_findnext(h,&fd)); _findclose(h); }
	fprintf(stderr,"[replaysave] %d replay(s) listed\n",n);
}
#endif

Bool	RFullPanelDial::ReplayLoadBack(FullScreen*&fs)
{
#ifndef	BOB_DEMO_VER
	if (_Replay.IsCampState(gamestate))
	{
		LaunchMap(fs, false);
		return FALSE;
	}
#endif
	return CheckForDemo(fs);
}

bool	DPlay::LoadDummySavegame(char* name)
{
	CString	temp=name;

	bool retval;

	retval=CFiling::LoadGame(temp);

	return retval;

}

ULong	Replay::GetState()
{
	return RFullPanelDial::gamestate;
}

void	Replay::SetState(ULong state)
{
	RFullPanelDial::gamestate=(RFullPanelDial::GameStates)state;
}

bool	Replay::IsCampState(ULong state)
{
	if (state==RFullPanelDial::PILOT
	||	state==RFullPanelDial::COMMANDER)
		return true;

	return false;
}

bool	Replay::SaveTempSaveGame(char* name)
{

	CString	temp=name;

	Todays_Packages.SaveBin();

	return (CFiling::SaveGame(temp));
}

Bool	RFullPanelDial::DebriefReplayCheck(FullScreen*&fs)
{
	if (incomms)
		return FALSE;

	if (_Replay.badrecord)
	{

		RMessageBox(IDS_BOB,IDS_BADREPLAY,NULL,IDS_OK);
		return FALSE;
	}

	return TRUE;
}

void	Replay::DeleteTempFiles()
{
	char buffer[fileman::pathnamesize];

	File_Man.namenumberedfile(File_Man.fakefile(FIL_VIDEOS_START_DIR,"replay.dat"),buffer);
	DeleteFile(buffer);

	File_Man.namenumberedfile(File_Man.fakefile(FIL_SAVEGAMEDIR,replaysavebackup),buffer);
	DeleteFile(buffer);

	File_Man.namenumberedfile(File_Man.fakefile(FIL_SAVEGAMEDIR,"dcomms.dat"),buffer);
	DeleteFile(buffer);

	File_Man.namenumberedfile(File_Man.fakefile(FIL_VIDEOS_START_DIR,"tblock.dat"),buffer);
	DeleteFile(buffer);

	File_Man.namenumberedfile(File_Man.fakefile(FIL_SAVEGAMEDIR,"rbackup.dat"),buffer);
	DeleteFile(buffer);
}

void	DPlay::ClearPackages()
{

	if (GameType<COMMSQUICKMISSION)
	{
		for (int s = 0; s < 2; s++)
		{
			for (int w=0;w<8;w++)
			{
				for (int g=0;g<3;g++)
				{
					CSQuick1::quickdef.line[s][w][g].duty=0;
					CSQuick1::quickdef.line[s][w][g].flights=0;
					CSQuick1::quickdef.line[s][w][g].actype=-1;
				}
			}
		}
	}

}

Bool	RFullPanelDial::SelectRRVariants(FullScreen*&fs)
{
	if (_DPlay.Host)
		return TRUE;

	return FALSE;
}

static	PolyOutLine
	SinglePlayerOutlines[]=
	{	{NULL,0,	{{0,0},{1024,0},{0,768}}		},
		{NULL,-1,	{{1024,0},{1024,768},{0,768}}	}
	},
	GameTypeOutlines[]=
	{	{NULL,0,	{{0,0},{1024,0},{0,768}}		},
		{NULL,-1,	{{1024,0},{1024,768},{0,768}}	}
	};

Bool	RFullPanelDial::SinglePlayerInit()
{

	LaunchDial(new	SideSelect(0),0);
	return TRUE;
}
Bool	RFullPanelDial::GameTypeInit()
{
	LaunchDial(new	GameSelect,0);
	return TRUE;
}

Bool	RFullPanelDial::JumpToWebSite(FullScreen*&fs)
{
	_DPlay.JumpToWebSite();

	return TRUE;
}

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

#if defined(BOB_LINUX)
#include	"bob_mfc_pre.h"
#include <unistd.h>
#include <fcntl.h>
extern "C" void bob_test_accel_tick(int,int);
extern "C" void bob_accel_not_available();
extern "C" int bob_accel_fix_on();
#endif
#include	"STDAFX.H"
#include	<afxmt.h>
#include	<dinput.h>
#include	<mmsystem.h>
#include	"DOSDEFS.H"

#include	"STUB3D.H"
#if defined(BOB_LINUX)
extern "C" int bob_replay_keep(const char*);
#endif
#include	"GAMESET.H"
#include	"KEYTEST.H"


#include	"HARDPASM.H"
#include	"WORLDINC.H"
#include	"AAA.H"
#include	"FLYMODEL.H"
#include	"MYTIME.H"
#include	"AI.H"
#include	"PERSONS2.H"
#include	"COLLIDED.H"
#include	"3DCODE.H"
#include	"WORLD.H"
#include	"SHAPES.H"
#include	"3DINSTR.H"
#include	"SAVEGAME.H"
#include	"WINMOVE.H"
#include	"MILES.H"
#undef LPDDCAPS
#include	"WIN3D.H"
#include	"POLYGON.H"
#include	"ANALOGUE.H"
#include	"TRANSITE.H"
#include	"VIEWSEL.H"
#include	"RCHATTER.H"
#include	"REPLAY.H"
#include	"GLOBREFS.H"
#include	"REPLAY.H"
#include	"AGGRGTOR.H"
#include	"OVERLAY.H"
#include	"MESSENGN.H"
#include	"3DCOM.H"
#include	"../LIB3D/LIB3D.H"
#include	"MYTIME.H"
#include "MODEL.H"
#include "AI.H"
#include	"SQDDIARY.H"
#include "GRID.H"
#include "MONOTXT.H"
#include "FASTMATH.H"
#if defined(BOB_LINUX)
#include "bob_mfc_post.h"
extern "C" void bob_trace_draw(const char*);
extern "C" void bob_wait_drawthread_exit(void*);
#endif
enum	{BUFFERED_KEYS=100};


#ifndef	NDEBUG
#endif

static	volatile Bool	insidetimer = FALSE;

extern Replay _Replay;

#if defined(BOB_LINUX)
extern "C" int bob_esc_exit_on(void)
{
	static int on = -1;
	if (on < 0) on = getenv("BOB_NO_ESC_EXIT") ? 0 : 1;
	return on;
}
extern "C" int bob_mouse_shifted(void) { return Key_Tests.mshift ? 1 : 0; }
static void bob_port_keys(KeyMap3d* km)
{
	if (!km) return;
	const int kEsc = DIK_ESCAPE, kX = DIK_X, kNum5 = DIK_NUMPAD5, kNumEnter = DIK_NUMPADENTER;
	int esc = 0, altx = 0, rv = 0, kp = 0;
	if (bob_esc_exit_on()) {
		if (km->mappings[kEsc][KEYSH_BN_norm] == (UWord)RESETVIEW) { km->mappings[kEsc][KEYSH_BN_norm] = (UWord)EXITKEY; esc = 1; }
		if (km->mappings[kX][KEYSH_BN_AltL] == (UWord)EXITKEY)     { km->mappings[kX][KEYSH_BN_AltL] = 0; altx = 1; }
		UWord& s5 = km->mappings[kNum5][KEYSH_BN_ShiftL];
		if (esc && (s5 == 0 || s5 == (UWord)ROTRESET)) { s5 = (UWord)RESETVIEW; rv = 1; }
	}
	if (!getenv("BOB_NO_KPENTER_PANEL")) {
		UWord& e = km->mappings[kNumEnter][KEYSH_BN_norm];
		if (e == 0 || e == (UWord)PADLOCKTOG) { e = (UWord)DETAILPANEL; kp = 1; }
	}
	int sk = 0, mk = 0;
	if (!getenv("BOB_NO_ENGINE_KEYS")) {
		UWord& cs = km->mappings[DIK_S][KEYSH_BN_CtrlL];
		if (cs == 0) { cs = (UWord)RESTARTENGINE; sk = 1; }
		UWord& am = km->mappings[DIK_M][KEYSH_BN_AltL];
		if (am == 0) { am = (UWord)NOPITTOG; mk = 1; }
		UWord& ch = km->mappings[DIK_H][KEYSH_BN_CtrlL];
		if (ch == 0) ch = (UWord)ALOOKUPNE;
	}
	static int saidE = 0;
	if (!saidE) { saidE = 1; fprintf(stderr, "[enginekeys] Ctrl+S->RESTARTENGINE %s, Alt+M->engine management %s\n", sk ? "yes" : "no", mk ? "yes" : "no"); }
	static int said = 0;
	if (!said || getenv("BOB_TRACE_ESC")) { said = 1;
		fprintf(stderr, "[esckeys] Esc->EXITKEY %s, Alt+X retired %s, Shift+Num5->RESETVIEW %s, keypad Enter->DETAILPANEL %s\n",
			esc ? "yes" : "no", altx ? "yes" : "no", rv ? "yes" : "no", kp ? "yes" : "no");
		fflush(stderr); }
}
static void bob_dump_bindings(KeyMap3d* km)
{
	if (!km || !getenv("BOB_DUMP_BINDINGS")) return;
	static int done = 0; if (done) return;
	const char* dp = getenv("BOB_DUMP_BINDINGS");
	int fd = ::open(dp, O_WRONLY | O_CREAT | O_TRUNC, 0644);
	if (fd < 0) { fprintf(stderr, "[keydump] cannot write %s\n", dp); return; }
	char hdr[128];
	int hn = snprintf(hdr, sizeof(hdr),
		"# BoB live 3D key table. scancode,shiftstate,actionvalue  (KeyVal = KeyName index * 2)\n");
	if (write(fd, hdr, hn) < 0) {}
	long n = 0;
	for (int sc = 0; sc < KeyMap3d::MAXKEYS; sc++)
		for (int sh = 0; sh < 8; sh++) {
			UWord v = km->mappings[sc][sh];
			if (!v) continue;
			char ln[64];
			int c = snprintf(ln, sizeof(ln), "0x%02X,%d,%u\n", sc, sh, (unsigned)v);
			if (write(fd, ln, c) < 0) {}
			n++;
		}
	close(fd);
	if (n > 0) done = 1;
	fprintf(stderr, "[keydump] %ld live bindings -> %s%s\n", n, dp,
	        n ? "" : "   (table not populated yet -- will retry at the next site)");
	fflush(stderr);
}
#endif
KeyMap3d*	Inst3d::commonkeymaps=NULL;
extern	KeyMapping	*Debug3dMapTable;

#define DO_TIMER_DIAGS
#ifdef DO_TIMER_DIAGS
#include <fstream.h>
#if defined(BOB_LINUX)
extern "C" int bob_record_default(void);
#define BOB_GUNCAM_ATSTART() (Save_Data.gamedifficulty[GD_GUNCAMERAATSTART] || bob_record_default())
#else
#define BOB_GUNCAM_ATSTART() (Save_Data.gamedifficulty[GD_GUNCAMERAATSTART])
#endif
int timerBufferI = 0;
LARGE_INTEGER* timerBufferIn;
LARGE_INTEGER* timerBufferOut;
#endif

Mast3d	Master_3d;
enum	{REQUIREDTIMEPERIOD=0};
Mast3d::Mast3d()
{
	TIMECAPS tcaps;
	timeGetDevCaps ( &tcaps, sizeof (TIMECAPS));

	UINT delay=Timer_Code.FRAMETIME*10;
	timeBeginPeriod (REQUIREDTIMEPERIOD);

	uTimerID = timeSetEvent (delay, REQUIREDTIMEPERIOD, (LPTIMECALLBACK)Master_3d.StaticTimeProc, (DWORD_PTR)&Master_3d, TIME_PERIODIC);
	
	currinst=NULL;
	ticknum=0;
	g_lpLib3d=Lib3DCreate(IID_ILib3D);
}

void Mast3d::Init(HINSTANCE			Hinst,HWND				Hwind)
{

	winst=Hwind;
	hinst=Hinst;
	MainInit();
	if (FAILED(DirectInputCreate(hinst, DIRECTINPUT_VERSION, &g_lpDI, NULL)))
		_Error.EmitSysErr("Can't access DirectInput!");
			;;;;;

}

void	Mast3d::BigWin()
{
	AfxGetMainWnd()->ModifyStyle(WS_THICKFRAME,NULL);
	AfxGetMainWnd()->ShowWindow(SW_SHOWMAXIMIZED);
}
void	Mast3d::SmallWin()
{
	AfxGetMainWnd()->ModifyStyle(WS_THICKFRAME,NULL);
	AfxGetMainWnd()->ShowWindow(SW_SHOWMAXIMIZED);
}

void	Mast3d::MainInit(void)
{
	FILEMAN.InitFileSystem();

	Image_Map.InitImageMaps();

	_DPlay.Implemented = FALSE;

 	_Miles.Init((uintptr_t)winst);
	_Radio.Init();

	if ( g_lpLib3d->Initialise(winst, fastMath.fastSqrtTable ) != S_OK ) 
	{
		_Error.ReallyEmitSysErr("Unable to find suitable DirectX 7.0 or later 3D Driver");
	}
	g_lpLib3d->GetDefaultDriverAndMode(Save_Data.hDriver,Save_Data.hMode);

	Grid_Base::OpenGridFiles();

}
	
struct	Post3DInfo
{
	Coords3D	position;
	UWord		waypoint;
	UWord		fuelkilos;
	UniqueID	unfriendly;
	UWord		movecode;

	void		Set(AirStrucPtr a);
#ifdef	PACKAGE_INCLUDED
	int			Get(info_airgrp* a,Profile::Squad* sq,UniqueID route);
#endif
	static		Post3DInfo*	New();
	void		Delete();

};
Mast3d::~Mast3d()
{
	Dead_Stream.ClrWorldDead();
	Grid_Base::CloseGridFiles();
	Persons3::post3dinfo->Delete();

	_Miles.ShutDownSound();
	Inst3d*	ilist=currinst;
	while (ilist)
	{
		currinst=ilist->nextinst;
		delete ilist;
		ilist=currinst;
	}
	if (uTimerID)
		timeKillEvent(uTimerID);
	uTimerID=0;
	timeEndPeriod(REQUIREDTIMEPERIOD);
	if (Master_3d.g_lpDI)
	{
		Master_3d.g_lpDI->Release();
		Master_3d.g_lpDI=NULL;
	}
	g_lpLib3d->Release();

}
void	Mast3d::Stop()
{
	if (uTimerID)
		timeKillEvent(uTimerID); 
	uTimerID=0;
}

Inst3d::Inst3d(bool flag)
{
#ifdef DO_TIMER_DIAGS
	timerBufferIn = new LARGE_INTEGER[ gameSettings.m_dwTimerBufferSize ];
	timerBufferOut = new LARGE_INTEGER[ gameSettings.m_dwTimerBufferSize ];

	for ( int i = 0; i<gameSettings.m_dwTimerBufferSize; i++ )
	{
		timerBufferIn[i].QuadPart = timerBufferOut[i].QuadPart = 0i64;
	}
#endif

	_DPlay.SimulateExitKey = FALSE;

	mapview=flag;
 	paused=TRUE;
	accel=FALSE;
	interactive=FALSE;
	commonkeymaps=(KeyMap3d*) Key_Tests.reftable3d.flat;
#if defined(BOB_LINUX)
	bob_dump_bindings(commonkeymaps);
#endif

	world=new WorldStuff;
	(&world)->SetViewpoint(NULL);
	blocktick=blockticks=TRUE;
	viewedwin=NULL;
	nextinst=Master_3d.currinst;
	Master_3d.currinst=this;
	livelist=NULL;
	Manual_Pilot.ControlledAC2=NULL;
	GR_Quit3DNow=0;
	GR_OkToQuit3DNow=0;
	_Replay.DeleteReplayLog();
	_Replay.SuperHeaderStored=false;
	_Miles.ResetSoundFlags();
	Three_Dee.InitialiseCache();
	Land_Scape.Init(Master_3d.g_lpLib3d);
	Three_Dee.current_world=&world;
	Three_Dee.livelist=livelist;
	_Collide.tdalt=TRUE;
	Trans_Obj.View_Point=NULL;
	Key_Tests.Reg3dConv(FIL_3D_KEYBOARD_TABLE);
#if defined(BOB_LINUX)
	bob_port_keys((KeyMap3d*) Key_Tests.reftable3d.flat);
	bob_dump_bindings((KeyMap3d*) Key_Tests.reftable3d.flat);
#endif
	timeofday=11*60*60*100;
	OverLay.SetToMapViewScreen();
	Dead_Stream.GetWorldDead(&world);

	Squad_Diary.New3DSession();
	Trans_Obj.Enter3D();

	_Miles.KillAll();
	_Radio.SetUpRandomVoices();

	if (	FILEMAN.getTotalMem() <= (32*1024*1024)
		||	(	(FILEMAN.getTotalMem() <= (64*1024*1024))
			 &&	(Save_Data.vol.rchat || Save_Data.hardwareconfig[HW_SFXQUALITY])
			)
		)
		fileblocklink::deletelink(-1);
}

#if defined(BOB_LINUX)
static void bdg_replay_seed_at_header(bool record)
{
	extern volatile int bdg_sim_started; extern void bdg_rnd_reset_for_sim();
	static int old = -1; if (old < 0) old = getenv("BOB_REPLAY_RND_OLD") ? 1 : 0;
	if (old) return;
	if (record && !bdg_sim_started) bdg_rnd_reset_for_sim();
	bdg_sim_started = 1;
	if (getenv("BOB_TRACE_REPLAY_OFF")) { fprintf(stderr, "[rpseed] %s stream taken at the first block header rnd=%08x\n", record ? "record" : "playback", (unsigned)Math_Lib.StateHash()); fflush(stderr); }
}
#endif
Inst3d::Inst3d()
{
#ifdef DO_TIMER_DIAGS
	timerBufferIn = new LARGE_INTEGER[ gameSettings.m_dwTimerBufferSize ];
	timerBufferOut = new LARGE_INTEGER[ gameSettings.m_dwTimerBufferSize ];

	{
	for ( int i = 0; i<gameSettings.m_dwTimerBufferSize; i++ )
	{
		timerBufferIn[i].QuadPart = timerBufferOut[i].QuadPart = 0i64;
	}
	}
#endif

	
	_DPlay.SimulateExitKey = FALSE;

	_Miles.KillAll();

	int oldprec=GETPREC();
	SETPREC(3);

	OverLay.MouseSet=false;
	OverLay.MouseRestore=false;
	Squad_Diary.New3DSession();
	Trans_Obj.Enter3D();
#if defined(BOB_LINUX)
	{ extern volatile int bdg_sim_started; if (!getenv("BOB_SIM_RND_STICKY")) bdg_sim_started = 0; }
#endif

	mapview=false;
 	paused=TRUE;
	accel=FALSE;
	interactive=FALSE;
	commonkeymaps=(KeyMap3d*) Key_Tests.reftable3d.flat;
#if defined(BOB_LINUX)
	bob_dump_bindings(commonkeymaps);
#endif
	world=new WorldStuff;
	blocktick=blockticks=0;
	viewedwin=NULL;
	nextinst=Master_3d.currinst;
	Master_3d.currinst=this;
	_Replay.inst=this;
	livelist=NULL;
	Persons3	Persons_2(world,NULL,this);

	Manual_Pilot.ControlledAC2 = NULL;
	GR_Quit3DNow=0;
	GR_OkToQuit3DNow=0;

	_Replay.DeleteFileAndGlobRefList(_Replay.bfgrlist);

	if (!_Replay.Playback)
	{
		_Replay.badrecord=true;
		_Replay.DeleteReplayLog();
	}

#if defined(BOB_LINUX)
	if (const char* _gc = getenv("BOB_GUNCAM"))
		if (_gc[0] == 'p') {
			Save_Data.gamedifficulty |= GD_GUNCAMERAATSTART;
			fprintf(stderr, "[guncam] BOB_GUNCAM=pref: GD_GUNCAMERAATSTART set at 3D entry, "
			                "before the game's own read below\n");
		}
#endif
	if (BOB_GUNCAM_ATSTART() && !_DPlay.Implemented && !_Replay.Playback
		&& !(getenv("BOB_CAMPFLY_CHAIN") && !getenv("BOB_SORTIE_REPLAY")))
	{
		_Replay.Record=TRUE;
	}
	
	_Replay.SuperHeaderStored=false;
	
	Art_Int.CleanUp();

	timeofday = 11*60*60*100;

	_Miles.ResetSoundFlags();
	_Radio.SetUpRandomVoices();
 	_Collide.tdalt = FALSE;
	Three_Dee.InitialiseCache();
	Land_Scape.Init(Master_3d.g_lpLib3d);
	Persons_2.LoadSetPiece(&world);
	Dead_Stream.GetWorldDead(&world);

	Manual_Pilot.SetWorldPtr(&world);
	_Collide.SetWorld(&world);
	MobileItem::SetWorld(&world);
	Three_Dee.current_world=&world;
	Trans_Obj.CleanUpTrailList();

	(*world).SetLaunchers();

	livelist= new LiveList(&world);
	Three_Dee.livelist=livelist;

	Three_Dee.livelist->BackupSleepList();

	SWord	oldsfxvol = Save_Data.vol.sfx;
	SWord	oldsfxmusic = Save_Data.vol.music;
	SWord	oldsfxchat = Save_Data.vol.rchat;
	Save_Data.vol.sfx = 0;
	Save_Data.vol.music = 0;
	Save_Data.vol.rchat = 0;

	_MsgBuffer.SetPlayer(Persons2::PlayerGhostAC,Persons2::PlayerSeenAC);
	_Radio.Enter3D(true);
 
	if(Persons2::PlayerSeenAC->fly.expandedsag)
		Persons2::PlayerSeenAC->PreExpandSags(Persons_2.baseSAGshape + 1);

	for(int i=0; i < Art_Int.ACARRAYSIZE * 2; i++)
 		Art_Int.VisibleCheck();

	for(int i = 0; i < 10 * AaaMainList::SUBLISTSIZE; i++)
		(*Three_Dee.livelist).sleeplist.Event();

	Save_Data.vol.sfx = oldsfxvol;
	Save_Data.vol.music = oldsfxmusic;
	Save_Data.vol.rchat = oldsfxchat;

	if (Persons2::PlayerSeenAC&&Persons2::PlayerSeenAC->classtype->aerobaticfactor==AEROBATIC_LOW)
	{
		_Replay.Record=FALSE;
	}

#if defined(BOB_LINUX)
	if (getenv("BOB_PLAYBACK") && !_Replay.Record) {
		Bool _opened = _Replay.OpenPlaybackLog();
		fprintf(stderr,"[playback] BOB_PLAYBACK=1 -> OpenPlaybackLog()=%d file='%s'\n",
		        (int)_opened, &_Replay.pfilename[0]);
		if (_opened) _Replay.Playback = TRUE;
		else fprintf(stderr,"[playback] open FAILED -- not forcing Playback (a forced flag with no "
		                    "mapped file is what made S264 test the wrong thing)\n");
		fflush(stderr);
	}
#endif
	if (_Replay.Record)
	{
		_Replay.lastRpmLeft = _Replay.lastRpmRight = 65535;
		_Replay.InitPosBuffer();
#if defined(BOB_LINUX)
		bdg_replay_seed_at_header(true);
#endif
		_Replay.StoreFinalRecordData();
	}
	else if (_Replay.Playback)
	{
		_Replay.LoadFinalPlaybackData();
#if defined(BOB_LINUX)
		bdg_replay_seed_at_header(false);
#endif
		if (!_Replay.Playback)
			_Error.EmitSysErr("Error reading playback log");
	}
	else
		_Replay.InitPosBuffer();

	_DPlay.BackupSeen();
	_DPlay.BackupGhost();

	_Collide.tdalt = TRUE;

	Trans_Obj.View_Point=Manual_Pilot.ControlledAC2;

	SendInit2Packet ();

	Key_Tests.Reg3dConv(FIL_3D_KEYBOARD_TABLE);
#if defined(BOB_LINUX)
	bob_port_keys((KeyMap3d*) Key_Tests.reftable3d.flat);
	bob_dump_bindings((KeyMap3d*) Key_Tests.reftable3d.flat);
#endif

	if (_Replay.RestorePosition)
	{
		_Replay.RestorePlaybackPosition();
	}

	if (	FILEMAN.getTotalMem() <= (32*1024*1024)
		||	(	(FILEMAN.getTotalMem() <= (64*1024*1024))
			 &&	(Save_Data.vol.rchat || Save_Data.hardwareconfig[HW_SFXQUALITY])
			)
		)
		fileblocklink::deletelink(-1);

#ifndef NDEBUG
#endif
	SETPREC(oldprec);
}
Inst3d::~Inst3d()
{
	_Miles.KillAll();

	Squad_Diary.UpdatePlayerLog(Manual_Pilot.ControlledAC2);

	Paused(TRUE);
	{
		View3d* sptr=viewedwin;
		while (sptr)
		{
			sptr->SetEndDraw(View3d::D_CLOSE);
			sptr=sptr->nextview;
		}
		sptr=viewedwin;
		Interactive(NULL);
		viewedwin=NULL;
		while (sptr)
		{
			View3d* sp2=sptr;
			sptr=sptr->nextview;
			delete sp2;
		}
	}
	if (Master_3d.currinst)
	{
		Inst3d**	sptr=&Master_3d.currinst;
		while (*sptr!=this)
			sptr=&sptr[0]->nextinst;
		*sptr=nextinst;
	}

	_DPlay.GameRunning=FALSE;

	if (!mapview)
	{
		Persons3 	Persons_3(world,NULL,this);
		if (!_Replay.Playback)
		{
			Dead_Stream.SetWorldDead(world);
		}
		Persons_3.SaveAircraftPositions(this);

		Persons_3.FreeRoutes();
		Persons_3.FreeEvents();

	}
	else 
		Persons4::ShutDownViewFromMap();

	delete	livelist;
	Three_Dee.livelist=NULL;
	SHAPESTUFF.UnLoadRequiredShapes();
	Three_Dee.Done3D();
 	Image_Map.UnLoadImageMaps();
	if (!mapview) (*world).ClearWorld();
	delete Persons2::PlayerGhostAC;
	Persons2::PlayerSeenAC=NULL;
	Persons2::PlayerGhostAC=NULL;

	_Radio.SetUpRandomVoices();

	if (getenv("BOB_TRACE_RECLOG")) fprintf(stderr,"[inst3d-dtor] reached replay tail Playback=%d\n",(int)_Replay.Playback);
	if (_Replay.Playback)
	{

		Dead_Stream.ClrWorldDead();

		if (_Replay.MapPlayback)
			_Replay.RestoreSaveGame();
		_Replay.ClosePlaybackLog();
		_Replay.RestorePrefs(false);
		RFullPanelDial::gamestate=(RFullPanelDial::GameStates)_Replay.PlaybackGameState;
	}
	else
	{
		_Replay.CloseRecordLog();
#if defined(BOB_LINUX)
		{
			char kp[300]; strcpy(kp,"replay.dat"); _Replay.GetReplayFilename(kp);
			bob_replay_keep(kp);
		}
#endif
	}

	if (_DPlay.PlayerCreated)
	{
		Dead_Stream.ClrWorldDead();
	}
	_Replay.inst=NULL;

	_Miles.ResetSoundFlags();
	if (!mapview) Art_Int.CleanUp();
	delete world;
	MobileItem::SetWorld(NULL);

	OverLay.pCurScr=OverLay.pNewScr=NULL;

	_Radio.Enter3D(false);

	if (	FILEMAN.getTotalMem() <= (32*1024*1024)
		||	(	(FILEMAN.getTotalMem() <= (64*1024*1024))
			 &&	(Save_Data.vol.rchat || Save_Data.hardwareconfig[HW_SFXQUALITY])
			)
		)
		fileblocklink::deletelink(-1);

	AfxGetMainWnd()->ModifyStyle(WS_THICKFRAME,NULL);
	AfxGetMainWnd()->ShowWindow(SW_SHOWMAXIMIZED);

#ifdef DO_TIMER_DIAGS
	if ( gameSettings.m_bDoTimerDiags==true )
	{
		class To
		{
		public:
			static char* str( __int64 v )
			{
				const int TEXT_SIZE = 32;
				const int BUFF_SIZE = 8;
				static char buff[TEXT_SIZE*BUFF_SIZE];
				static int curI = 0;
				curI++;
				curI%=BUFF_SIZE;
				_i64toa( v, buff+(TEXT_SIZE*curI), 10 );
				return buff+(TEXT_SIZE*curI);
			}
			static char* str( LARGE_INTEGER v )
			{
				return str( v.QuadPart );
			}
		};
		LARGE_INTEGER frequency;
		QueryPerformanceFrequency( &frequency );
		LARGE_INTEGER freqms;
		freqms.QuadPart = frequency.QuadPart/1000i64;
		fstream timeFile;
		timeFile.open( "AI_Timings.txt", ios::out );
		if ( timeFile.is_open() )
		{	
			timeFile << "Perfromance counter frequency " << To::str(frequency) << " ticks per second\n";
			int last = -1;
			int term = timerBufferI++;
			timerBufferI%=gameSettings.m_dwTimerBufferSize;
			while ( timerBufferI !=term )
			{
				timeFile 
					<< To::str(timerBufferIn[timerBufferI]) << " <-In" 
					<< " \tOut: " << To::str(timerBufferOut[timerBufferI])
					<< " \tDiff: " << To::str(timerBufferOut[timerBufferI].QuadPart - timerBufferIn[timerBufferI].QuadPart )
					<< " ticks - \t"
					<< " In: " << To::str(timerBufferIn[timerBufferI].QuadPart/freqms.QuadPart)
					<< " \tOut: " << To::str(timerBufferOut[timerBufferI].QuadPart/freqms.QuadPart)
					<< " \tDiff: " << To::str((timerBufferOut[timerBufferI].QuadPart - timerBufferIn[timerBufferI].QuadPart)/freqms.QuadPart)
					<< " ms";
				if ( last !=-1 )
				{
					timeFile 
						<< " \tGapTime: " << To::str(timerBufferIn[timerBufferI].QuadPart - timerBufferIn[last].QuadPart)
						<< " ticks - \t"
						<< To::str((timerBufferIn[timerBufferI].QuadPart - timerBufferIn[last].QuadPart)/freqms.QuadPart)
						<< " ms";
				}
				timeFile << "\n";
				last = timerBufferI;
				timerBufferI++;
				timerBufferI%=gameSettings.m_dwTimerBufferSize;
			}
			timeFile.close();
		}
	}
	delete[]timerBufferIn;
	delete[]timerBufferOut;
	timerBufferIn = timerBufferOut = NULL;
#endif


}

bool	Inst3d::InThe3D()
{
	
	for (Inst3d*	t=Master_3d.currinst;t;t=t->nextinst)	
	{	 
		for (View3d*	v=t->viewedwin;v;v=v->nextview)
			if (v->drawing)
				return TRUE;
	}
	return false;
}

void Inst3d::ReleaseDirectX()
{
	for (Inst3d* t=Master_3d.currinst;t;t=t->nextinst)
	{
		t->Paused(TRUE);
		View3d *v=t->viewedwin;
		while (v)
		{
			v->WaitEndDraw(View3d::D_CLOSE);
			v->MakeResize(WinMode::NONE);
			v->CloseWindow(IDCANCEL);
			v=v->nextview;
		}
	}
}

void Inst3d::RestoreDirectX()
{
}

View3d::View3d(Inst3d* ofinst,HWND newwin,CWnd* d):
	coords(0,0,0,0),E(NULL)

{
	mfcwin=d;
	window=newwin;
	inst=ofinst;
	View_Point=NULL;
 	lastrealframetime=5;
	mode=WinMode::NONE;
	drawing=D_NO;
	keymap=NULL; nextview=NULL; doneframe=0; frametime=0; lastframetime=0; timeSinceLastMove=0;
	realframetime=0; lastrealframetime=0;


	if (ofinst->Interactive())
	{
		nextview=ofinst->Interactive()->nextview;
		ofinst->Interactive()->nextview=this;
	}
	else
	{
		nextview=ofinst->viewedwin;
		ofinst->viewedwin=this;
	}
	AfxBeginThread( drawloop, this, THREAD_PRIORITY_NORMAL, 50000);

	SHAPESTUFF.LoadRequiredShapes();

	OverLay.PreLoadImageMaps();
  	Image_Map.LoadImageMapPtrs();
	doneframe=TRUE;

	SHAPE.SwitchToPilot(true);

	if (Persons2::PlayerSeenAC&&Persons2::PlayerSeenAC->classtype->aerobaticfactor==AEROBATIC_LOW)
	{
		_Analogue.noGunner = false;
		SHAPE.SwitchToRearGunner(Persons2::PlayerSeenAC);
	}
	else
		_Analogue.noGunner = true;
}
View3d::~View3d()
{
	SHAPE.SwitchToPilot();

	_Miles.DisableAll();

	Interactive(false);

	if (drawing!=D_NO)
	{
		WaitEndDraw(D_CLOSE);
#if defined(BOB_LINUX)
		bob_wait_drawthread_exit(this);
#endif
	}
	if (mode!=WinMode::NONE)
	{
	}
	View3d**	sptr=&inst->viewedwin;
	while (*sptr!=this)
		sptr=&sptr[0]->nextview;
	*sptr=nextview;

	MakeResize(WinMode::NONE);

	Master_3d.g_lpLib3d->FreeLandscapeTextures();
	Master_3d.g_lpLib3d->RestoreDisplayMode();
	_Miles.InitUI((intptr_t)window);

	Three_Dee.FreeLandscapeTextures();
	Three_Dee.DeleteFor2D();

	Squad_Diary.Enter3D(NULL);
}
void	View3d::CloseWindow(const ULong id)
{
	if (mfcwin)
		mfcwin->PostMessage(WM_COMMAND,id,NULL);
}
int	View3d::MakeInteractive(WinMode	v,const CRect& pos,bool flag,bool flag2)
{

	ASSERT(mode==WinMode::NONE);
	if (!MakePassive(v,pos,flag,flag2))
		return (0);
	Interactive(true);
	return 1;
}
int	View3d::MakePassive(WinMode	v,const CRect& pos,bool flag,bool flag2)
{
	ASSERT(mode==WinMode::NONE);
	Interactive(false);
	if (&pos)
		coords=pos;
	else
	{

	}
	HDC	dcTmp = GetDC(window);
	SetSystemPaletteUse(dcTmp,SYSPAL_NOSTATIC);
	ReleaseDC(window,dcTmp);

	int rv;

	if (gameSettings.m_bFullScreenMode)
		rv=Master_3d.g_lpLib3d->SetDriverAndMode(Save_Data.hDriver,Save_Data.hMode,NULL);
	else
		rv=Master_3d.g_lpLib3d->SetDriverAndMode(Save_Data.hDriver,Save_Data.hMode,window);
	if (rv)
		_Error.ReallyEmitSysErr("Failed to set up Direct 3D");

	LIGHTFLAG lf = LIGHTFLAG( LF_AMBIENT+Save_Data.itemShading );
	Master_3d.g_lpLib3d->SetMasterShading( lf );

	if (getenv("BOB_TEXQ")) Save_Data.textureQuality = atoi(getenv("BOB_TEXQ"));
	fprintf(stderr, "[texq] flight start: textureQuality=%d filtering=%d\n", (int)Save_Data.textureQuality, (int)Save_Data.filtering);
	switch( Save_Data.textureQuality )
	{
		case 0:
			Master_3d.g_lpLib3d->GiveHint( 	HINT_EIGHTH_RES_TEXTURE );
			break;
		case 1:
			Master_3d.g_lpLib3d->GiveHint( 	HINT_QUARTER_RES_TEXTURE );
			break;
		case 2:
			Master_3d.g_lpLib3d->GiveHint( 	HINT_HALF_RES_TEXTURE );
			break;
		case 3:
		case 4:
			Master_3d.g_lpLib3d->GiveHint( 	HINT_FULL_RES_TEXTURE );
			break;
		NODEFAULT;
	}

	switch( Save_Data.filtering )
	{
		case 0:
			Master_3d.g_lpLib3d->GiveHint( 	HINT_NOBLEND );
			break;
		case 1:
			Master_3d.g_lpLib3d->GiveHint( 	HINT_BILINEAR );
			break;
		case 2:
		case 3:
			Master_3d.g_lpLib3d->GiveHint( 	HINT_TRILINEAR );
			break;
		NODEFAULT;
	}
	
	Master_3d.g_lpLib3d->AllocateLandscapeTextures();
	_Miles.SetDirectSoundWindow((uintptr_t)Master_3d.winst);

	Master_3d.g_lpLib3d->SetGammaLevel( Save_Data.gammacorrection );

	View_Point=new ViewPoint(Master_3d.g_lpLib3d,this);

	Squad_Diary.Enter3D(View_Point);

	OverLay.SetScreen(Master_3d.g_lpLib3d);
	OverLay.SetViewpoint(View_Point);
	OverLay.LoaderScreen(0);
	_Miles.Init3D();
	_Miles.SetDirectSoundWindow((uintptr_t)Master_3d.winst);
	OverLay.LoaderScreen(0+32);
	if (!flag)
	{
		_Miles.SetVolumes(TRUE);
		View_Point->SetToPiloted(Manual_Pilot.ControlledAC2);
		View_Point->SetReplayView(_Replay.Playback);
	}
	else View_Point->SetToMapItem(NULL);
	OverLay.LoaderScreen(0+48);
	Trans_Obj.View_Point=View_Point;
	Trans_Obj.View_Object=View_Point;
	Land_Scape.View_Point=View_Point;
	Art_Int.View_Point=View_Point;
	OverLay.LoaderScreen(0+64);
	Three_Dee.Init3D(Master_3d.g_lpLib3d,View_Point);
	if (flag2) 
		Land_Scape.RefreshLandscape();
	Three_Dee.ResetPalette();
	doneframe=TRUE;
	Drawing(true);
	mode=v;
	if (_DPlay.Implemented)
	{
		_DPlay.csync=true;
	}
	WaitEndDraw(D_YES);
	WaitEndDraw(D_YES);
	if (_DPlay.Implemented)
	{
		_DPlay.csync=false;
	}
	_Replay.skipOK=true;
	return 1;
}
int	View3d::MakeResize(WinMode	v,const CRect& pos)
{
	if ((&pos && pos!=coords) || v!=mode)
	{
		if (&pos)
			coords=pos;

		if (v!=mode)
		{
			v=WinMode::NONE;
#if defined(BOB_LINUX)
			bob_trace_draw("MakeResize: drawing=D_CLOSE (mode change)");
#endif
			drawing=D_CLOSE;
			Trans_Obj.View_Point=Manual_Pilot.ControlledAC2;
			delete View_Point;
			View_Point=NULL;
			HDC	dcTmp = GetDC(window);
			SetSystemPaletteUse(dcTmp,SYSPAL_STATIC);
			ReleaseDC(window,dcTmp);
		}

		v=mode;
	}

	return 1;
}	 
bool	Analogue::WhatAliasModes(AllowAliasing& aliassingUI,AllowAliasing& aliassing,ViewPoint* newwin)
{
	aliassing=AA_NONE,aliassingUI=AA_NONE;
	bool aliasinginuse=false;

	if (Manual_Pilot.ControlledAC2)
	{
		if (Manual_Pilot.ControlledAC2->classtype->planetext>PT_JU87)
		{
			aliasinginuse=_Analogue.tune[AU_VIEWH].aliased[AA_GUNNER_JOYVIEW];
			if (newwin->InCockpit())
			{
				aliassing=AA_GUNNER_JOYVIEW;
			}
		}
		else
			if (Manual_Pilot.ControlledAC2->classtype->planetext==PT_ME110)
				aliassing=AA_THROTTLE2_PROP1;
	}
	 
	if (OverLay.pNewScr)
	{
		aliassingUI=AA_UI_PAN;
	}
	else
 	if (Key_Tests.mshift)
	{
		aliassingUI=AA_UI_PAN;
	}
	if (aliassingUI!=currUIaliasingmode)
		return	aliasinginuse ||	_Analogue.tune[AU_VIEWH].aliased[AA_UI_PAN];
	else
	if (aliassing!=curraliasingmode)
		return	aliasinginuse;
	else
		return false;
}

View3d* Inst3d::Interactive(View3d* newwin)
{
	TRACE("Interactive entry\n");
	View3d* rv=interactive?viewedwin:NULL;
	interactive=(newwin!=NULL);
	if (newwin)	
	{
		View3d** vw=&viewedwin;
		while (*vw!=newwin)
			vw=&vw[0]->nextview;
		*vw=newwin->nextview;
		newwin->nextview=viewedwin;
		viewedwin=newwin;
	}
	if (newwin!=rv)
		if (newwin)
		{
			Key_Tests.mshift=false;

			AllowAliasing	aliassingUI,aliassing;
			_Analogue.WhatAliasModes(aliassingUI,aliassing,newwin->View_Point);

			_Analogue.Initialise((intptr_t)Master_3d.winst,(intptr_t)Master_3d.hinst,aliassingUI,aliassing);

			TRACE("Interactive setup success1\n");
			if (Master_3d.g_lpDI)
			if (!Master_3d.g_lpDIDevice)
			{
				if (!FAILED(Master_3d.g_lpDI->CreateDevice(GUID_SysKeyboard, &Master_3d.g_lpDIDevice, NULL)))
				{

					if (!FAILED(Master_3d.g_lpDIDevice->SetDataFormat(&c_dfDIKeyboard)))
						if (!FAILED(Master_3d.g_lpDIDevice->SetCooperativeLevel(Master_3d.winst,DISCL_BACKGROUND | DISCL_NONEXCLUSIVE)))
						{
							DIPROPDWORD	buffsize={{sizeof(DIPROPDWORD),sizeof(DIPROPHEADER),0,DIPH_DEVICE},BUFFERED_KEYS};
							DIDEVCAPS DIDevCaps={sizeof(DIDEVCAPS)};
							Master_3d.g_lpDIDevice->GetCapabilities(&DIDevCaps); 
							Master_3d.g_lpDIDevice->SetProperty(DIPROP_BUFFERSIZE,&buffsize.diph);
							if (!FAILED(Master_3d.g_lpDIDevice->SetEventNotification(Master_3d.htable[Master_3d.EVENT_KEYS])))
							{

								if (!FAILED(Master_3d.g_lpDIDevice->Acquire()))
								{
									TRACE("Interactive setup success\n");
									return	rv;
								}
							}
						}
					Master_3d.g_lpDIDevice->Release();
					Master_3d.g_lpDIDevice=NULL;
				}
				TRACE("Interactive setup fail\n");
				_Error.EmitSysErr("Couldn't access keyboard with directinput?");
			}
		}
		else
		{
			_Analogue.CloseDown();
			if (Master_3d.g_lpDIDevice)
			{

				Master_3d.g_lpDIDevice->Unacquire();
				Master_3d.g_lpDIDevice->SetEventNotification(NULL);
				Master_3d.g_lpDIDevice->Release();
				Master_3d.g_lpDIDevice=NULL;
									
			}
		}	 
	return rv;
}
bool Inst3d::Paused(bool newmode)
{
	bool rv=paused;
#if (defined(__linux__) || defined(__APPLE__) || defined(_WIN32))
	if (getenv("BOB_TRACE_AGG") && newmode != rv)
		fprintf(stderr,"[paused] %d -> %d  caller=%p\n", (int)rv, (int)newmode, __builtin_return_address(0));
#endif
	paused=newmode;
	if (newmode!=rv)
	{
		_Analogue.ZeroForces();
		if (newmode)
		{
			_Miles.StopAll();
			_Miles.SequenceMute(500);
			_Miles.SetEngine();
			accel=false;
		}
		else
		{
		}
	}
	return rv;
}
bool Inst3d::Accel(bool newmode)
{
	bool rv=accel;
	accel=newmode;
	if (newmode!=rv)
		if (newmode)
		{
			if (_Replay.Record)
			{
				if (Save_Data.gamedifficulty[GD_GUNCAMERAONTRIGGER]
				&& !BOB_GUNCAM_ATSTART())
				{
					_Replay.guncameradelay=0;
					_Replay.stopforaccel=false;
				}
				else
				{
					_Replay.stopforaccel=true;
				}
				_Replay.StopRecord(true);
			}

			_Miles.StopAll();
			_Miles.SequenceMute(500);
			_Miles.SetEngine();
			paused=false;
		}
		else
		{
			_Radio.ClearMessages(MSG_TAKEOFFROLLING);
			_Radio.ClearMessages(PRI_LOW);
			mobileitem::ResetACGears();

			if (_Replay.stopforaccel)
			{
				_Replay.stopforaccel=false;
				if (Persons2::PlayerSeenAC->classtype->aerobaticfactor != AEROBATIC_LOW)
				{
					_Replay.StartRecordFlag=TRUE;
				}
				_Replay.DelayedGearUp=true;
			}
		}

	Persons2::PlayerSeenAC->fly.pModel->Blood = 1;
	return rv;
}
View3d* Inst3d::Interactive()
{
	return interactive?viewedwin:NULL;
}
bool Inst3d::Paused()
{
	if (this==NULL)
		return	false;
	return paused;
}
bool Inst3d::Accel()
{
	return accel;
}
bool	View3d::Drawing(bool newval)
{
	bool rv=(drawing==D_YES);
	if (drawing<=D_YES)
	{
		drawing=newval?D_YES:D_NO;
		if (newval)
		{
		}
		else
		{
		}
	}
	return rv;
}
void Inst3d::OnKeyInput()
{
	if (!Master_3d.g_lpDIDevice)
		return;
	DIDEVICEOBJECTDATA	keys[BUFFERED_KEYS];
	DWORD	dwItems=BUFFERED_KEYS;
		IDirectInputDevice_GetDeviceData( 
			Master_3d.g_lpDIDevice,sizeof(DIDEVICEOBJECTDATA), 
			keys,&dwItems,0); 
	for(DIDEVICEOBJECTDATA*	key=keys;dwItems;dwItems--,key++)
	{
		int keynum=key->dwOfs;
		char keyval=key->dwData;
		if (keyval<0)
			OnKeyDown(keynum);
		else
			OnKeyUp(keynum);
	}						   
}
#if BOB_LINUX
extern "C" int bob_in_the_3d(void) { return Inst3d::InThe3D() ? 1 : 0; }
extern "C" int bob_3d_paused(void) { return (Master_3d.currinst && Master_3d.currinst->Paused()) ? 1 : 0; }
#endif
void	Inst3d::OnKeyDown(int keynum)
{
	int	index=commonkeymaps->mappings[keynum][commonkeymaps->currshifts];
#if BOB_LINUX
	if (getenv("BOB_TRACE_KEY"))
		fprintf(stderr,"[key] OnKeyDown dik=0x%02x shift=%d -> index=%d\n",keynum,(int)commonkeymaps->currshifts,index);
#endif
	if (index)
	{
		if (index<16)
		{
			commonkeymaps->currshifts=index>>1;
		}
		else if (index<32)
		{
		}
		else
		{
			if (!BITSET(commonkeymaps->bitflags,index+1))
				BITSET(commonkeymaps->bitflags,index);
		}
	}
}
void	Inst3d::OnKeyUp(int keynum)
{
	UWord*	indtable=commonkeymaps->mappings[keynum];
	for (int ent=8;ent;ent--)
	{
		int index=*indtable++;
		if (index)
		{
			if (index<16)
			{

				if (commonkeymaps->currshifts==(index>>1))
					commonkeymaps->currshifts=0;
			}
			else if (index<32)
			{

			}
			else
			{
				BITRESET(commonkeymaps->bitflags,index);
			}
		}
	}
}
extern "C" void bob_gl_release_this_thread(void);
UINT AFX_CDECL View3d::drawloop(LPVOID THISTHIS)
{
	struct BobGlRelease { ~BobGlRelease() { bob_gl_release_this_thread(); } } bob_gl_release_on_exit;
	View3d* This=(View3d*) THISTHIS;
	forever
	{
#if defined(__linux__) || defined(__APPLE__) || defined(_WIN32)
		struct timespec _c0, _c1, _c2, _c3, _c4, _k1, _k2, _k3, _k4; static double _acc[5] = {0,0,0,0,0}, _kacc[4] = {0,0,0,0}; static long _it = 0; static time_t _last = 0;
		clock_gettime(CLOCK_MONOTONIC, &_c0); _c1 = _c2 = _c3 = _k1 = _k2 = _k3 = _k4 = _c0;
#define BOB_CK_MS(a,b) (((b).tv_sec-(a).tv_sec)*1e3 + ((b).tv_nsec-(a).tv_nsec)/1e6)
#endif
		if (This->drawing==D_YES)
		{

			if (This->mode!=WinMode::NONE)
#pragma warnmsg("**** DRAW TIME MONOTEXT REMOVED **** //CSB")
			{

#ifdef BOB_LINUX
				{
					static int s_on = -1;
					if (s_on < 0) s_on = getenv("BOB_TRACE_RENDERGATE") ? 1 : 0;
					if (s_on)
					{
						static int lastI = -1, lastC = -1; static time_t last = 0;
						const int impl = _DPlay.Implemented ? 1 : 0, cs = _DPlay.csync ? 1 : 0;
						time_t now = time(0);
						if (impl != lastI || cs != lastC || now != last)
						{
							lastI = impl; lastC = cs; last = now;
							fprintf(stderr, "[rendergate] DPlay.Implemented=%d csync=%d -> %s\n",
							        impl, cs, (!impl || cs) ? "RENDER" : "held (waiting/resync)");
							fflush(stderr);
						}
					}
				}
#endif
#if defined(__linux__) || defined(__APPLE__) || defined(_WIN32)
				clock_gettime(CLOCK_MONOTONIC, &_k1);
#endif
				if (!_DPlay.Implemented || _DPlay.csync)
					Three_Dee.render(Master_3d.g_lpLib3d,This->View_Point,This->inst->world);
				else
				{
					if (_DPlay.resyncbar)
					{
						static UByte num=0;
						OverLay.CommsWaitingScreen(num++);
					}
				}

#if defined(__linux__) || defined(__APPLE__) || defined(_WIN32)
				clock_gettime(CLOCK_MONOTONIC, &_k2);
#endif
				OverLay.screenshot.VideoShot(Master_3d.g_lpLib3d);
#if defined(__linux__) || defined(__APPLE__) || defined(_WIN32)
				clock_gettime(CLOCK_MONOTONIC, &_k3);
#endif
				if (Key_Tests.KeyPress3d(SCREENSHOT))
				{
					if (!OverLay.screenshot.framebuffer)
						OverLay.screenshot.SaveScreenShot(Master_3d.g_lpLib3d);
					else
						OverLay.screenshot.SaveVideoStream(Master_3d.g_lpLib3d);
				}
#if defined(__linux__) || defined(__APPLE__) || defined(_WIN32)
				clock_gettime(CLOCK_MONOTONIC, &_k4);
#endif
				if (!_DPlay.Implemented || _DPlay.csync)
				{
					Master_3d.g_lpLib3d->ScreenSwap();
					Three_Dee.RenderMirror();
				}

#if defined(__linux__) || defined(__APPLE__) || defined(_WIN32)
				clock_gettime(CLOCK_MONOTONIC, &_c1);
#endif
				This->BlockTick(TRUE);
#if defined(__linux__) || defined(__APPLE__) || defined(_WIN32)
				clock_gettime(CLOCK_MONOTONIC, &_c2);
#endif
				if (!_DPlay.Implemented || _DPlay.csync)
				{
					SHAPE.GenerateProbeTrails();
					SHAPE.KillVapourStreamDeadList();
					Trans_Obj.RemoveDeadListFromWorld(This->inst->world);

					if (_Replay.Playback && _Replay.processsmokes)
						_Replay.UpdateSmokeInfo();
				}
				else
				{
					if (_DPlay.Implemented && !_DPlay.csync)
					{
#if defined(__linux__) || defined(__APPLE__) || defined(_WIN32)
						{ static long n = 0; static time_t last = 0; time_t now = time(0); n++;
						  if (getenv("BOB_TRACE_AGG") && now != last) { last = now; fprintf(stderr, "[agg] drawloop presync branch %ld/s\n", n); fflush(stderr); n = 0; } }
#endif
						if (_DPlay.CommsGameSync())
							This->Paused(FALSE);
					}
				}

				This->BlockTick(FALSE);
			}
		}
#if defined(__linux__) || defined(__APPLE__) || defined(_WIN32)
		clock_gettime(CLOCK_MONOTONIC, &_c3);
#endif
		if (This->E)
			This->E->SetEvent();
		if (This->drawing==D_CLOSE)
			return 0;
		This->DoneFrame();
#if defined(__linux__) || defined(__APPLE__) || defined(_WIN32)
		clock_gettime(CLOCK_MONOTONIC, &_c4); _it++;
		_kacc[0] += BOB_CK_MS(_c0,_k1); _kacc[1] += BOB_CK_MS(_k1,_k2); _kacc[2] += BOB_CK_MS(_k2,_k3); _kacc[3] += BOB_CK_MS(_k3,_k4); _acc[0] += BOB_CK_MS(_c0,_c1); _acc[1] += BOB_CK_MS(_c1,_c2); _acc[2] += BOB_CK_MS(_c2,_c3); _acc[3] += BOB_CK_MS(_c3,_c4); _acc[4] += BOB_CK_MS(_c0,_c4);
		{ time_t now = time(0); if (getenv("BOB_TRACE_AGG") && now != _last) { _last = now;
			fprintf(stderr, "[agg] drawloop/s: %ld iters  pre-tick %.0f ms  BlockTick(TRUE) %.0f ms  tick->done %.0f ms  DoneFrame %.0f ms  total %.0f ms  (csync=%d)\n",
				_it, _acc[0], _acc[1], _acc[2], _acc[3], _acc[4], _DPlay.csync ? 1 : 0);
			fprintf(stderr, "[agg] drawloop pre-tick split/s: gate-trace %.0f  render/wait %.0f  videoshot %.0f  keycheck %.0f ms\n", _kacc[0], _kacc[1], _kacc[2], _kacc[3]);
			fflush(stderr); _it = 0; for (int k = 0; k < 5; k++) _acc[k] = 0; for (int k = 0; k < 4; k++) _kacc[k] = 0; } }
#endif

#if defined(BOB_LINUX)
		if (Manual_Pilot.ControlledAC2!=NULL && !_Replay.Playback && (!bob_esc_exit_on() || OverLay.pCurScr==NULL)
			&& Key_Tests.KeyPress3d(EXITKEY))
#else
		if (Manual_Pilot.ControlledAC2!=NULL && !_Replay.Playback && Key_Tests.KeyPress3d(EXITKEY))
#endif
			_DPlay.SimulateExitKey=TRUE;


		if ((Manual_Pilot.ControlledAC2==NULL || !Manual_Pilot.ControlledAC2->Status.deadtime)
			&& !This->Accel() && OverLay.pCurScr==NULL && Key_Tests.KeyPress3d(KEY_CONFIGMENU))
		{
			if (!(_DPlay.Implemented || _Replay.Playback))
			{
				_Replay.prefscheck=true;

				This->inst->Paused(TRUE);
				This->MakeResize(WinMode::NONE);
				This->CloseWindow(IDCANCEL);
			}
		}
		else if (_DPlay.SimulateExitKey)
		{
			if (_DPlay.Implemented && _DPlay.hitResurrect)
			{
				if (_DPlay.GameType<DPlay::COMMSQUICKMISSION)
				{
					if (Persons2::PlayerSeenAC->movecode!=AUTO_NOPPILOT
						&& Persons2::PlayerSeenAC->movecode!=AUTO_RESURRECT)
					{
						Persons2::PlayerSeenAC->movecode=AUTO_NOPPILOT;
					}
				}
				This->View_Point->UnQuit3D();
			}
			else
			{
				_DPlay.hitResurrect = false;
				{
					This->inst->Paused(TRUE);
					_DPlay.ExitCommsAndReplay3D();

				}

				This->MakeResize(WinMode::NONE);
				This->CloseWindow();
			}
		}
	}
	return 0;
}

void	View3d::SetEndDraw(DrawState d)
{
#if defined(BOB_LINUX)
	if (d==D_CLOSE) bob_trace_draw("SetEndDraw(D_CLOSE)");
#endif
	if (drawing==D_YES)
		if (!E)
			E=new CEvent();
	drawing=d;
}
int	View3d::WaitEndDraw(DrawState d,int timeoutmilisec)
{
#if defined(BOB_LINUX)
	if (d==D_CLOSE) bob_trace_draw("WaitEndDraw(D_CLOSE)");
#endif
	if (drawing==D_YES)
		if (!E)
			E=new CEvent();
	drawing=d;
	if (E)
		if (!E->Lock(timeoutmilisec))
			return false;
	CEvent* t=E;
	E=NULL;
	delete t;
	return true;
}

static int	howcamehere;
#if defined(__linux__) || defined(__APPLE__) || defined(_WIN32)
static long bob_agg_reached = 0;
#endif
void CALLBACK Mast3d::StaticTimeProc(UINT uID, UINT uMsg, DWORD_PTR dwUser, DWORD dw1, DWORD dw2 )
{
#if defined(__linux__) || defined(__APPLE__) || defined(_WIN32)
	{
		static int a_on = -1;
		if (a_on < 0) a_on = getenv("BOB_TRACE_AGG") ? 1 : 0;
		if (a_on) { static long fired = 0; static time_t last = 0; time_t now = time(0); fired++;
			if (now != last) { last = now;
				fprintf(stderr, "[agg] StaticTimeProc %ld/s  impl=%d host=%d running=%d resync=%d  -> AggregatorGetPackets %ld/s\n",
						fired, _DPlay.Implemented ? 1 : 0, _DPlay.Host ? 1 : 0, _DPlay.GameRunning ? 1 : 0,
						_DPlay.ResyncPhase ? 1 : 0, bob_agg_reached); fflush(stderr); fired = 0; bob_agg_reached = 0; } }
	}
#endif

#ifdef DO_TIMER_DIAGS
	QueryPerformanceCounter(&timerBufferIn[timerBufferI]);
#endif

	if (_DPlay.Implemented)
	{
		if (_DPlay.Host && _DPlay.GameRunning)
		{
			if (!_DPlay.ResyncPhase)
			{
#if defined(__linux__) || defined(__APPLE__) || defined(_WIN32)
				bob_agg_reached++;
#endif
				_Agg.AggregatorGetPackets();
			}
		}

 		if (_DPlay.firsttimein && _DPlay.Host)
 		{
 			_DPlay.ProcessPlayerMessages();
 		}
	}

	insidetimer = TRUE;
	if (!_DPlay.Implemented || (_DPlay.Implemented && _DPlay.csync))
		((Mast3d*)dwUser)->TimeProc(uID,uMsg,dw1,dw2);
	insidetimer = FALSE;

#ifdef DO_TIMER_DIAGS
	QueryPerformanceCounter(&timerBufferOut[timerBufferI++]);
	timerBufferI%=gameSettings.m_dwTimerBufferSize;
#endif

}

void Mast3d::TimeProc(UINT uID, UINT uMsg, DWORD dw1, DWORD dw2 )
{
#ifdef COMMSTIMERDEBUG
	static ULong ltim=0;
	LARGE_INTEGER count;
	ULong freq;

	if(_DPlay.Implemented && _DPlay.csync)
	{
		QueryPerformanceFrequency((LARGE_INTEGER*)(&freq));
		QueryPerformanceCounter(&count);

		ULong smlcount=count.LowPart;
		ULong Rtime=((smlcount-ltim)*1000)/freq;

		FILE* fp=fopen("toptim.txt","at");
		fprintf(fp,"%d %d\n",_DPlay.FrameCount,Rtime);
		fclose(fp);

		ltim=smlcount;
	}
#endif
	ticknum++;
	for (Inst3d* inst=currinst;inst;inst=inst->nextinst)
	{
		if (inst->blocktick)
		{
			if (currinst && currinst->viewedwin && !inst->paused)
				currinst->viewedwin->timeSinceLastMove+=Timer_Code.FRAMETIME;

			int bt=1;
			bt+=LockExchange(&inst->blockticks);
			bt=LockExchange(&inst->blockticks,bt);
			while (bt)
			{
				bt+=LockExchange(&inst->blockticks);
				bt=LockExchange(&inst->blockticks,bt);
			}
		}	
		else
		{
#if BOB_LINUX
			extern volatile int g_bob_decel;
			if (g_bob_decel && (ticknum & 1))
			{
				if (currinst && currinst->viewedwin)
					currinst->viewedwin->timeSinceLastMove += Timer_Code.FRAMETIME / 2;
				continue;
			}
#endif
			if (currinst && currinst->viewedwin)
				currinst->viewedwin->timeSinceLastMove=0;
			howcamehere=0xf00;
			inst->DoMoveCycle();
		}
	}
} 

WINBASEAPI
BOOL
WINAPI
QueryPerformanceCounter(
    LARGE_INTEGER *lpPerformanceCount
    );

WINBASEAPI
BOOL
WINAPI
QueryPerformanceFrequency(
    LARGE_INTEGER *lpFrequency
    );

void	Inst3d::DoMoveCycle()
{
#if BOB_LINUX
	extern thread_local int bdg_in_sim; extern volatile int bdg_sim_started; extern void bdg_rnd_reset_for_sim();
	struct BdgSimScope { int old; BdgSimScope(bool run) : old(bdg_in_sim) { if (run) { bdg_in_sim = 1; if (!bdg_sim_started) { bdg_sim_started = 1; if (getenv("BOB_TRACE_REPLAY_OFF")) { fprintf(stderr,"[rpreset] first-cycle re-seed rec=%d pb=%d blk=%d frame=%lu rnd before=%08x\n",(int)_Replay.Record,(int)_Replay.Playback,(int)_Replay.currblock,(unsigned long)_Replay.replayframecount,(unsigned)Math_Lib.StateHash()); fflush(stderr); } bdg_rnd_reset_for_sim(); } } } ~BdgSimScope() { bdg_in_sim = old; } } bdg_sim_scope(!Paused());
#endif
#if BOB_LINUX
	if (getenv("BOB_TRACE_FLY")) { static int tc=0;
		if ((tc++ % 20)==0 && Manual_Pilot.ControlledAC2)
			fprintf(stderr,"[fly] tick=%d paused=%d ac.World=(%ld,%ld,%ld)\n", tc, (int)paused,
				(long)Manual_Pilot.ControlledAC2->World.X,(long)Manual_Pilot.ControlledAC2->World.Y,
				(long)Manual_Pilot.ControlledAC2->World.Z); }
	if (getenv("BOB_TRACE_PROX") && Manual_Pilot.ControlledAC2) { static int pc=0;
		if ((pc++ % 30)==0) {
			AirStrucPtr pl = Manual_Pilot.ControlledAC2;
			AirStrucPtr nearest=NULL; double nd=1e30; int nAC=0;
			for (AirStrucPtr Me = (AirStrucPtr)mobileitem::GetACList(); Me; Me = (AirStrucPtr)Me->nextmobile) {
				nAC++;
				if (Me==pl || Me==Persons2::PlayerGhostAC) continue;
				double dx=(double)Me->World.X-pl->World.X, dy=(double)Me->World.Y-pl->World.Y, dz=(double)Me->World.Z-pl->World.Z;
				double d=dx*dx+dy*dy+dz*dz;
				if (d<nd){nd=d;nearest=Me;}
			}
			if (nearest)
				fprintf(stderr,"[prox] tick=%d nAC=%d PLAYER uid=%d formpos=%d mc=%d form=0x%x leadfl=%p | nearest uid=%d dist=%.0f pt=%d formpos=%d mc=%d form=0x%x leadfl=%p\n",
					pc,nAC,(int)pl->uniqueID.count,(int)pl->formpos,(int)pl->movecode,(unsigned)pl->formation,(void*)pl->fly.leadflight,
					(int)nearest->uniqueID.count,nd>0?__builtin_sqrt(nd):0.0,
					(int)nearest->classtype->planetext,(int)nearest->formpos,(int)nearest->movecode,(unsigned)nearest->formation,(void*)nearest->fly.leadflight);
		}
	}
#endif
#ifdef	_FRAMESHITE_
	fprintf(Three_Dee.framefp,"-\n");
#endif
	bool	timeout=false;
	OverLay.accelcountdown=1;
	for (View3d* view=viewedwin;view;view=view->nextview)
	{
		_Miles.SetListener(view->View_Point);

		if (view->doneframe)
		{

			if (!Paused())
			{
				if (view->View_Point)
				{
					_Miles.ProcessSpot(view->View_Point);
					_Radio.ProcessMessages(view->View_Point->FrameTime());
				}

				view->lastframetime=view->frametime;
			}
			else
				view->lastframetime=0;
			view->lastrealframetime=view->frametime;
			view->frametime=0;
			view->realframetime=0;
			view->doneframe=FALSE;
			if (Accel())
				if (accelframes>0)
					if (view->lastrealframetime<MAX_ACCEL_FRAME)
					{
						accelframes++;
						if (	accelframes>10 
							&& (OverLay.keyFlags&KF_ACCELFRAMESMASK)!=KF_SLOWACCEL
							&& (OverLay.keyFlags&KF_ACCELFRAMESMASK)<KF_BESTACCEL)
						{
							accelframes=0;
							OverLay.keyFlags++;
						}
					}
					else
						accelframes=0;
				else
					if (view->lastrealframetime>=MAX_ACCEL_FRAME)
					{
						accelframes--;
						if (accelframes<-10 && (OverLay.keyFlags&KF_ACCELFRAMESMASK)>KF_SLOWACCEL+1)
						{
							accelframes=0;
							OverLay.keyFlags--;
						}
					}
					else
						accelframes=1;

			_Miles.Commit();
		}

		UWord framemax=Accel()?MAX_ACCEL_FRAME:MAX_NORMAL_FRAME;

		if (_DPlay.Implemented)
			framemax=5000;

		if (view->frametime<framemax)
		{
			view->frametime+=Timer_Code.FRAMETIME;
#if BOB_LINUX
			bob_test_accel_tick(Accel()?1:0,(int)Timer_Code.FRAMETIME);
#endif

			if (OverLay.pCurScr!=NULL)
			{
				Key_Tests.KeyPress3d(PAUSEKEY);
				Key_Tests.KeyPress3d(ACCELKEY);
			}
			else
			{
				if (!Accel())
				{
				if (!Paused())
				{
					if (Key_Tests.KeyPress3d(PAUSEKEY)
						&& !_DPlay.Implemented)
					{
						Paused(TRUE);
						OverLay.TriggerMessage(COverlay::PAUSEMESS);
						if (_Replay.Playback)
						{
							_Replay.PlaybackPaused=TRUE;
							OverLay.pCurScr=OverLay.pNewScr=&OverLay.replayScr;
						}
					}
				}
				else
				{
					_Analogue.PollPosition();
					if (Key_Tests.KeyPress3d(PAUSEKEY))
					{
						if (!_DPlay.Implemented)
						{
							Paused(FALSE);
							OverLay.TriggerMessage(COverlay::CLEARMESS);
							if (_Replay.Playback)
							{
								_Replay.PlaybackPaused=FALSE;
								OverLay.pCurScr=OverLay.pNewScr=&OverLay.replayPlayingScr;
							}
						}
					}
				}
				}
#if BOB_LINUX
				bool bobTab=(!Paused()) && Key_Tests.KeyPress3d(ACCELKEY);
				if (bobTab && !_DPlay.Implemented && !Accel() && bob_accel_fix_on()
					&& !(Persons2::PlayerSeenAC && Persons2::PlayerSeenAC->movecode == AUTO_FOLLOWWP
					     && Persons2::PlayerSeenAC->fly.fuel_content[0] + Persons2::PlayerSeenAC->fly.fuel_content[1] +
					        Persons2::PlayerSeenAC->fly.fuel_content[2] + Persons2::PlayerSeenAC->fly.fuel_content[3] > 0))
				{
					bob_accel_not_available();
					if (getenv("BOB_TEST_ACCEL")) fprintf(stderr,"[accel] tab: refused: movecode=%d (needs %d, waypoint flight) -> \"%s\"\n",
					        Persons2::PlayerSeenAC?(int)Persons2::PlayerSeenAC->movecode:-1,(int)AUTO_FOLLOWWP,LPCTSTR(*OverLay.otherText));
				}
				if(		bobTab
#else
				if(		(!Paused()) && (Key_Tests.KeyPress3d(ACCELKEY))
#endif
					&&	(Persons2::PlayerSeenAC) && (Persons2::PlayerSeenAC->movecode == AUTO_FOLLOWWP)
					&&	(Persons2::PlayerSeenAC->fly.fuel_content[0] + Persons2::PlayerSeenAC->fly.fuel_content[1] + 
						 Persons2::PlayerSeenAC->fly.fuel_content[2] + Persons2::PlayerSeenAC->fly.fuel_content[3] > 0)	)
				{
					if (!_DPlay.Implemented)
					{
						if (!Accel())		
						{
							Accel(TRUE);
							OverLay.TriggerMessage(COverlay::ACCELMESS);
							Manual_Pilot.AutoToggle(ManualPilot::AUTOACCEL_WAYPT);
							UByte okey=(OverLay.keyFlags&~KF_ACCELFRAMESMASK)+KF_SLOWACCEL;
							OverLay.keyFlags=okey;
						}	
						else
						{
							Accel(FALSE);
							OverLay.TriggerMessage(COverlay::CLEARMESS);
							Manual_Pilot.AutoToggle(ManualPilot::MANUAL);
							OverLay.keyFlags&=~KF_ACCELFRAMESMASK;
						}
					}
				}
			}
#if BOB_LINUX
			if (!getenv("BOB_NO_BDG_DECEL") && Key_Tests.KeyPress3d((KeyVal3D)(330*2)) && !_DPlay.Implemented && !Accel())
			{
				extern volatile int g_bob_decel;
				g_bob_decel = !g_bob_decel;
				if (getenv("BOB_TRACE_DECEL")) fprintf(stderr, "[decel] time deceleration %s\n", g_bob_decel ? "ON (half speed)" : "OFF");
			}
#endif
			if (Key_Tests.KeyPress3d(RECORDTOGGLE))
			{
				_Replay.ToggleRecord();
			}
			if (Key_Tests.KeyPress3d(RESETRECORD))
			{
#ifndef NDBEUG
				if (_DPlay.SpookyGhostMode)
					_DPlay.SpookyGhostMode=false;
				else
					_DPlay.SpookyGhostMode=true;
#endif

				_Replay.ResetRecord();
			}
			if (Key_Tests.KeyPress3d(MOUSEMODETOGGLE))
			{
				if (!SHAPE.UsingRearGunner())
				{
					{
#if BOB_LINUX
						if (getenv("BOB_TRACE_MOUSEMODE")) fprintf(stderr,"[mousemode] right button: %s\n",Key_Tests.mshift?"view pan":"cockpit pointer");
#endif
						if (Key_Tests.mshift)
						{
							Key_Tests.SetMouseShiftMode(NORMAL);
						}
						else
						{
							Key_Tests.SetMouseShiftMode(SHIFTED);
							view->View_Point->FocusCockpit();
						}

					}
				}
			}
			AllowAliasing mainmode,uimode;
			if (	Master_3d.g_lpDIDevice
				&&	_Analogue.WhatAliasModes(uimode,mainmode,view->View_Point) 
				&& !Key_Tests.KeyHeld3d(MOUSEMODETOGGLE)
				&& !Key_Tests.KeyHeld3d(MENUSELECT)
				&& !_DPlay.SimulateExitKey
				&& !_DPlay.Implemented
				)
				_Analogue.Initialise((intptr_t)Master_3d.winst,(intptr_t)Master_3d.hinst,uimode,mainmode);

			if (Key_Tests.KeyPress3d(SUICIDE))
			{

				if (_DPlay.Implemented)
					_DPlay.CommitSuicide();
			}

			if (_Replay.Playback)
			{
				if (_Replay.PlaybackPaused)
				{

					Paused(TRUE);
				}
			}

			UByte okey=OverLay.keyFlags;
			OverLay.keyFlags&=KF_ACCELFRAMESMASK;
			
			if (!_DPlay.Implemented)
			{
				if (okey&KF_PAUSEOFF)		Paused(FALSE);
				else if (okey&KF_PAUSEON)	Paused(TRUE);
			}

			if (okey&KF_ACCELOFF)
			{
				{
					Accel(FALSE);
				}
			}
			else if (okey&KF_ACCELON)	Accel(TRUE);

			if (Accel()) 
			{
				if ( view->View_Point && view->View_Point->drawSpecialFlags )
				{
					OverLay.accelcountdown=(okey&KF_ACCELFRAMESMASK)<<1;
				} else
				{
					OverLay.accelcountdown=(okey&KF_ACCELFRAMESMASK)<<2;

					OverLay.accelcountdown=(okey&KF_ACCELFRAMESMASK)<<3;
				}
			}
		}
		else
		{
			timeout=true;
		}
	}

	for (auto view = viewedwin; view; view = view->nextview)
		if((view) && (view->View_Point))
		{
			if (getenv("BOB_NO_MOVESTAMP"))
				view->View_Point->move_time_ms += Timer_Code.FRAMETIME * 10;
			else
				view->View_Point->move_time_ms = timeGetTime();
#ifdef	_FRAMESHITE_
			fprintf(Three_Dee.framefp,"+\n");
#endif
		}

	if (!timeout)
	{
#ifndef NDEBUG
		static LARGE_INTEGER	pc,pc2;
		QueryPerformanceCounter(&pc);
		int cycles=OverLay.accelcountdown;
#endif

		{ extern int g_sortie_mult; if (g_sortie_mult > 1 && !Paused() && OverLay.accelcountdown < g_sortie_mult) OverLay.accelcountdown = g_sortie_mult; }
		while (OverLay.accelcountdown--)
		{
			MoveCycle(world);
			if (OverLay.accelcountdown)
				if (	Key_Tests.KeyPress3d(RPM_00) 
					||	Key_Tests.KeyPress3d(RESETVIEW)
					||	Key_Tests.KeyPress3d(PADLOCKTOG)
					||	Key_Tests.KeyPress3d(SHOOT)
					||	Key_Tests.KeyPress3d(MENUSELECT)
					)
					OverLay.CancelAccel();
		}

	}
}



void	Inst3d::MoveCycle(WorldStuff* worldref)
{
	ULong num=1;
	_Replay.replayskip=false;

	if (_Replay.Playback)
	{
		if (_Replay.setpaused==1)
		{
			Paused(TRUE);
			_Replay.setpaused=0;
		}
		else if (_Replay.setpaused==-1)
		{
			Paused(FALSE);
			_Replay.setpaused=0;
		}

		switch (_Replay.ReplayFlag)
		{
		case RF_NONE:
			break;

		case RF_SKIPFRAMES:
		case RF_BLOCKREWIND:
		case RF_SKIPTOPREVIOUSMARK:
		case RF_SKIPTONEXTMARK:
			_Replay.CalcCurrPos();
			if (_Replay.skipOK)
			{
				num=_Replay.framestoskip;
 				_Replay.ResetFlags();
				_Replay.replayskip=true;
			}
			break;

		case RF_BLOCKFORWARD:
 			_Replay.ResetFlags();
			break;

		case RF_FRAMEFORWARD:
			if (Paused())
				_Replay.FrameForward();
			else
				_Replay.ResetFlags();
			break;

		case RF_FRAMEREWIND:
			if (!Paused())
			{
				Paused(TRUE);
				_Replay.PlaybackPaused=TRUE;
				OverLay.pCurScr=OverLay.pNewScr=&OverLay.replayScr;
			}
			num=_Replay.FrameRewind();
			_Replay.replayskip=true;
			_DPlay.BackupSeen();
			_DPlay.BackupGhost();
			break;
		}
	}

	if (!Paused()
	|| _Replay.ReplayFlag==RF_FRAMEFORWARD
	|| _Replay.ReplayFlag==RF_FRAMEREWIND
	|| _Replay.replayskip)
	{
		int oldprec=GETPREC();
		SETPREC(3);
#ifndef NDEBUG
#endif
		
#if BOB_LINUX
		extern thread_local int bdg_in_sim; extern volatile int bdg_sim_started; extern void bdg_rnd_reset_for_sim();
		const int bdgWinMoveScopeOld = bdg_in_sim;
		{	static int old = -1; if (old < 0) old = getenv("BOB_REPLAY_RND_OLD") ? 1 : 0;
			if (!old && !bdg_in_sim)
			{	bdg_in_sim = 1;
				if (!bdg_sim_started)
				{	bdg_sim_started = 1;
					if (getenv("BOB_TRACE_REPLAY_OFF")) { fprintf(stderr,"[rpreset] re-seed at the un-pausing cycle's move rec=%d pb=%d blk=%d frame=%lu rnd before=%08x\n",(int)_Replay.Record,(int)_Replay.Playback,(int)_Replay.currblock,(unsigned long)_Replay.replayframecount,(unsigned)Math_Lib.StateHash()); fflush(stderr); }
					bdg_rnd_reset_for_sim();
				}
			}
		}
#endif
		while (num--)
		{
			MobileItem::WinMove(timeofday,worldref);

			if (_Replay.replayskip)
			{	
				if (viewedwin)
				{
					View3d* view=viewedwin;

					view->frametime=Timer_Code.FRAMETIME;
					_Replay.UpdateSmokes();
				}
			}
		}

		if (_DPlay.Implemented)
		{
			if (_DPlay.ResyncPhase)
			{
				Paused(TRUE);
				_DPlay.csync=false;
			}
		}

#pragma warnmsg(__HERE__"GETPREC()!=3  !!!!")
#ifndef NDEBUG
#endif
#if BOB_LINUX
		bdg_in_sim = bdgWinMoveScopeOld;
#endif
		SETPREC(oldprec);

		if (_Replay.Playback)
			_Replay.CalcCurrPos();
	}

	if (_Replay.Playback)
	{
		if (_Replay.ReplayFlag==RF_FRAMEREWIND || _Replay.ReplayFlag==RF_FRAMEFORWARD)
		{
			_Replay.ResetFlags();
		}
	}
}

void	View3d::BlockTick(Bool setit)
{
#if defined(__linux__) || defined(__APPLE__) || defined(_WIN32)
	struct timespec _t0, _t1; clock_gettime(CLOCK_MONOTONIC, &_t0);
	inst->BlockTick(setit);
	clock_gettime(CLOCK_MONOTONIC, &_t1);
	{ static double acc[2] = {0, 0}; static long cnt[2] = {0, 0}; static time_t last = 0; time_t now = time(0);
	  double ms = (_t1.tv_sec - _t0.tv_sec) * 1e3 + (_t1.tv_nsec - _t0.tv_nsec) / 1e6; acc[setit ? 1 : 0] += ms; cnt[setit ? 1 : 0]++;
	  if (getenv("BOB_TRACE_AGG") && now != last) { last = now;
		fprintf(stderr, "[agg] BlockTick/s: set %ld calls %.0f ms, clear %ld calls %.0f ms  (csync=%d)\n", cnt[1], acc[1], cnt[0], acc[0], _DPlay.csync ? 1 : 0);
		fflush(stderr); acc[0] = acc[1] = 0; cnt[0] = cnt[1] = 0; } }
#else
	inst->BlockTick(setit);
#endif
}

void	ViewPoint::BlockTick(Bool q)
{
	view3dwin->BlockTick(q);
}

void	Inst3d::BlockTick(Bool setit)
{
	while (insidetimer == TRUE)
	{Sleep(0);}

	if (!mapview)
	{
	if (setit)
	{		
		int bt=LockExchange(&blocktick,1);
		while (bt==1)
		{
			Sleep(0);
			;;
			bt=LockExchange(&blocktick,1);
		}
	}
	else
	{
		howcamehere=0;
		int bt=LockExchange(&blockticks,0);
		do{
			while (bt--)
			{
				howcamehere+=0x100;
				if (!_DPlay.Implemented || (_DPlay.Implemented && _DPlay.csync))
					DoMoveCycle();
			}
			bt=LockExchange(&blockticks,0);
		} while (bt);
		bt=LockExchange(&blocktick,0);
		if (bt!=1)
			_Error.EmitSysErr("Something wrong in semaphore logic!");
	}
	}
}

int	View3d::PeekFrameTime()
{
	if (doneframe)
		return 0;
	else
		return frametime;
}
int	View3d::LastFrameTime()
{
	return lastframetime;
}
int View3d::TimeSinceLastMove()
{
	return timeSinceLastMove;
}

int	ViewPoint::FrameTime()
{
	return	view3dwin->LastFrameTime();
}

int ViewPoint::TimeSinceLastMove()
{
	return view3dwin->TimeSinceLastMove();
}

int	ViewPoint::RealFrameTime()
{
	return	view3dwin->RealFrameTime();
}

int	ViewPoint::TimeOfDay()
{
	if (!this)
		return 0;
	return	view3dwin->TimeOfDay();
}

void	View3d::DoneFrame()
{
	doneframe=TRUE;
}

void	AggTracer(char* str)
{
}

bool ViewPoint::Accel()
{
	if (!this) return false;
	if (!view3dwin) return false;
	return view3dwin->Accel();
}
int COverlay::GetTime()
{
	return 0;
}

#if BOB_LINUX
volatile int g_bob_decel = 0;
#endif

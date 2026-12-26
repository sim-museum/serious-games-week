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

	#include	"DOSDEFS.H"
#define	F_BATTLE
#include "FILES.G"
	#include	"DISPLAY.H"
	#include	"VERTEX.H"
	#include	"VIEWSEL.H"
	#include	"MATRIX.H"
	#include	"SHAPES.H"
	#include	"MYERROR.H"
	#include	"MYTIME.H"
	#include	"LANDSCAP.H"
	#include	"PERSONS2.H"
	#include	"3DCODE.H"
	#include	"SAVEGAME.H"
	#include	"WORLD.H"
	#include	"LSTREAM.H"
	#include	"3DCOM.H"
	#include	"MISSSUB.H"
	#include	"WINMOVE.H"
	#include	"ANALOGUE.H"
	#include	"RANGES.H"
	#include	"FLYMODEL.H"
	#include	"OVERLAY.H"
	#include	"MILES.H"
	#include	"RCHATTER.H"
	#include	"REPLAY.H"
	#include	"CSTRING.H"
	#include	"MESSENGN.H"
	#include "TRANSITE.H"
	#include "MODEL.H"
	#include "FASTMATH.H"
#if defined(BOB_LINUX)
extern "C" void bob_live_set_padlock(void*);
extern "C" int bob_grid_padlock_on(void);
extern "C" void bob_grid_request(void);
extern "C" int bob_grid_candidates(void*** out);
extern "C" void bob_grid_set_target(void* t);
extern "C" void* bob_grid_target(void);
extern "C" int bob_grid_trace(void);
extern "C" int bob_padlock_diamond_on(void);
extern "C" void bob_message_line(const char* text, int secs);
static bool bob_pad_status_on()
{
	static int on = -1; if (on < 0) { const char* e = getenv("BOB_PADLOCK_STATUS_OLD"); on = (e && *e && *e != '0') ? 0 : 1; }
	return on != 0;
}
static double g_bobPadKeyAt = -1e9;
static double bob_pad_now() { struct timespec t; clock_gettime(CLOCK_MONOTONIC, &t); return double(t.tv_sec) + double(t.tv_nsec) * 1e-9; }
static bool bob_pad_grace()
{
	static int off = -1; if (off < 0) off = getenv("BOB_PADLOCK_NO_GRACE") ? 1 : 0;
	return !off && bob_pad_now() - g_bobPadKeyAt < 2.0;
}
static const char* g_bobPadLast = "";
static double g_bobPadLastAt = -1e9;
static void bob_pad_say(const char* text)
{
	g_bobPadLast = text; g_bobPadLastAt = bob_pad_now();
	bob_message_line(text, 4);
	if (getenv("BOB_TRACE_PADKEY")) { fprintf(stderr, "[padkey] status: \"%s\"\n", text); fflush(stderr); }
}
static bool g_bobPanelView = false;
#include <math.h>
#include <time.h>
#include <stdio.h>
#include <stdlib.h>
#endif
#ifndef	NDEBUG
#endif

	MATHABLE(ViewTarg);
	MATHABLE(ViewMode);
	BITABLE(ViewSpec);
	BITABLE(ZmRtFlags);
	NOTABLE(ZmRtFlags,-1);

	UWord	supercheatuid = 0x0C64;

	Bool	straightback=FALSE;

Bool	bAllowInstantUpdate;
bool fLastWasNormal,fLastWasAlternate;

const SLong SAFECAMERAHEIGHT = 175;

const SLong MaxFlybyZoom	=50000;
const SLong MinFlybyZoom	=4000;
const SLong FlyByDuration	=10*1000;
const SLong FlyByToChaseSwitchTime =2*1000;

const ULong rotate_rate = 16;
const ULong smooth_time = 256;
const FP    f_lockon = 0.1;

const	ULong	QUIT3DNOTSET = 0xFFFFFFFF;

const	SLong	MAX_ZOOM_CONST = 500000;

void ViewPoint::CheckPadlock(ItemBasePtr ip)
{
	if(!ip)	InitFlyingView();
	else
	{
		trackeditem2=(itemptr)ip;
		InitPadlockedItem();
		if (!ModifyView() || DoWeAbortTrack())
			InitFlyingView();
	}
}

inline	bool	ViewPoint::GuyIsAlive(const	ItemPtr	entry)
{
	if (entry != this)
	{
		if (entry->Status.deadtime != 0)
			return false;

		if (entry->Status.size > WayPointSize)
		{
			if (entry->Status.size == AIRSTRUCSIZE)
			{
				if (AirStrucPtr(entry)->movecode == AUTO_SPAREAC)
					return false;

				if (AirStrucPtr(entry)->fly.numinsag)
				{
					if (AirStrucPtr(entry)->movecode != AUTOSAG_DESTROYED)
						return true;

					return false;
				}
			}

			if (entry->Anim != NULL)
			{
				MinAnimData*	mad = (MinAnimData*)entry->Anim;
				if (	(mad->itemstate > DAMMAGED)
					||	(mad->IsInvisible == 1)	)
					return false;
			}
		}
	}

	return true;
}

DES	ViewPoint::~ViewPoint()
{
	if (currworld) currworld->vp=NULL;
	shape::View_Point=NULL;
	Trans_Obj.View_Point=NULL;
	Trans_Obj.View_Object=NULL;
	_Miles.SetVP(NULL);
	Three_Dee.SetVP(NULL);
	_Radio.View_Point = NULL;
	OverLay.pvp=NULL;
}
CON	ViewPoint::ViewPoint(CLib3D* lib3d,View3d* v)
{
	perspective_FoV = 1;

	_DPlay.hitResurrect = false;

	waypoint=NULL;
	quit3dtimer=QUIT3DNOTSET;
	Trans_Obj.View_Point=this;
	Trans_Obj.View_Object=this;
	if (currworld) currworld->vp=this;
	shape::View_Point=this;
	_Miles.SetVP(this);
	Three_Dee.SetVP(this);
	_Radio.View_Point = this;
	OverLay.pvp=this;
	itemTalkedAbout = NULL;

	view3dwin=v;

static ViewPoint::View_Key	VieweeList[] =
	{
		{RESETVIEW,&ViewPoint::InitFlyingView},
		{ENEMYVIEW,&ViewPoint::InitEnemy},
		{FRNDVIEW,&ViewPoint::InitFriendly},
		{GRNDTVIEW,&ViewPoint::InitGroundTarget},
		{WAYPTVIEW,&ViewPoint::InitWayPoint},
		{MSGVIEW,&ViewPoint::InitMessage},

		{PREVENEMYVIEW,&ViewPoint::PInitEnemy},
		{PREVFRNDVIEW,&ViewPoint::PInitFriendly},
		{PREVGRNDTVIEW,&ViewPoint::PInitGroundTarget},
		{PREVWAYPTVIEW,&ViewPoint::PInitWayPoint},

		{RESETENEMYVIEW,&ViewPoint::ResetEnemy},
		{RESETFRNDVIEW,&ViewPoint::ResetFriendly},
		{RESETGRNDTVIEW,&ViewPoint::ResetGroundTarget},
		{RESETWAYPTVIEW,&ViewPoint::RSetWP},
		{PADLOCKTOG,&ViewPoint::ToggleEnemy},
		{AIUNFRIENDLYVIEW,&ViewPoint::InitAIUnfriendly},
		{ESCORTEEVIEW,&ViewPoint::InitEscortee},
		{(KeyVal3D )NULL,(InitRtnP )NULL}
	};

static ViewPoint::View_Key	ViewTypeList[] =
	{
		{INSIDETOG,		&ViewPoint::List1Toggle},
		{OUTSIDETOG,	&ViewPoint::List2Toggle},
		{SATELLITOG,	&ViewPoint::List3Toggle},
		{CHASETOG,		&ViewPoint::List4Toggle},
		{CHEATTOG,		&ViewPoint::List5Toggle},
#if !defined(NDEBUG) || defined(BOB_LINUX)
		{OUTREVLOCKTOG,	&ViewPoint::List6Toggle},
#endif
		{INOUTTOG,		&ViewPoint::List7Toggle},
		{GOTOMAPKEY,	&ViewPoint::List8Toggle},
		{ACCELKEY2,		&ViewPoint::List9Toggle},
		{(KeyVal3D )NULL,(InitRtnP )NULL}
	};

static ViewPoint::View_Key	ViewSpecList[] =
	{
		{IMPACTTOG,&ViewPoint::ImpactToggle},
		{(KeyVal3D )NULL,(InitRtnP )NULL}
	};

	static	Zoom_Key	ViewRotList[] =
	{
		{ROTRESET,		&ViewPoint::ResetZoomRotat2,ZR_NULL},
		{ROTRESET2,		&ViewPoint::ResetZoomRotat2,ZR_NULL},
		{ZOOMIN,		&ViewPoint::HandleZoom,		ZR_ZoomIn},
		{ZOOMOUT,		&ViewPoint::HandleZoom,		ZR_ZoomOut},
		{ROTDOWN,		&ViewPoint::HandleRotate,	ZR_RotDn},
		{ROTUP,			&ViewPoint::HandleRotate,	ZR_RotUp},
		{ROTRIGHT,		&ViewPoint::HandleRotate,	ZR_RotRght},
		{ROTLEFT,		&ViewPoint::HandleRotate,	ZR_RotLft},
		{ROTDNLEFT,		&ViewPoint::HandleRotate,	ZR_RotDn|ZR_RotLft},
		{ROTDNRIGHT,	&ViewPoint::HandleRotate,	ZR_RotDn|ZR_RotRght},
		{ROTUPLEFT,		&ViewPoint::HandleRotate,	ZR_RotUp|ZR_RotLft},
		{ROTUPRIGHT,	&ViewPoint::HandleRotate,	ZR_RotUp|ZR_RotRght},

		{BIGZOOMIN,		&ViewPoint::HandleZoom,		ZR_BIG|ZR_ZoomIn},
		{BIGZOOMOUT,	&ViewPoint::HandleZoom,		ZR_BIG|ZR_ZoomOut},
		{BIGROTDOWN,	&ViewPoint::HandleRotate,	ZR_BIG|ZR_RotDn},
		{BIGROTUP,		&ViewPoint::HandleRotate,	ZR_BIG|ZR_RotUp},
		{BIGROTRIGHT,	&ViewPoint::HandleRotate,	ZR_BIG|ZR_RotRght},
		{BIGROTLEFT,	&ViewPoint::HandleRotate,	ZR_BIG|ZR_RotLft},
		{BIGROTDNLEFT,	&ViewPoint::HandleRotate,	ZR_BIG|ZR_RotDn|ZR_RotLft},
		{BIGROTDNRIGHT,	&ViewPoint::HandleRotate,	ZR_BIG|ZR_RotDn|ZR_RotRght},
		{BIGROTUPLEFT,	&ViewPoint::HandleRotate,	ZR_BIG|ZR_RotUp|ZR_RotLft},
		{BIGROTUPRIGHT,	&ViewPoint::HandleRotate,	ZR_BIG|ZR_RotUp|ZR_RotRght},

		{AROTRESET,		&ViewPoint::ResetZoomRotat2,ZR_NULL},
		{AROTDOWN,		&ViewPoint::HandleRotate,	ZR_RotDn},
		{AROTUP,		&ViewPoint::HandleRotate,	ZR_RotUp},
		{AROTRIGHT,		&ViewPoint::HandleRotate,	ZR_RotRght},
		{AROTLEFT,		&ViewPoint::HandleRotate,	ZR_RotLft},
		{AROTDNLEFT,	&ViewPoint::HandleRotate,	ZR_RotDn|ZR_RotLft},
		{AROTDNRIGHT,	&ViewPoint::HandleRotate,	ZR_RotDn|ZR_RotRght},
		{AROTUPLEFT,	&ViewPoint::HandleRotate,	ZR_RotUp|ZR_RotLft},
		{AROTUPRIGHT,	&ViewPoint::HandleRotate,	ZR_RotUp|ZR_RotRght},

		{(KeyVal3D )NULL,(ZmRtRtnP )NULL,ZR_NULL}
	};

	static	Zoom_Key AlternateViewRotList[] =
	{
		{AROTRESET,		&ViewPoint::ResetZoomRotat2,ZR_NULL},
		{AROTDOWN,		&ViewPoint::HandleRotate,	ZR_RotDn},
		{AROTUP,		&ViewPoint::HandleRotate,	ZR_RotUp},
		{AROTRIGHT,		&ViewPoint::HandleRotate,	ZR_RotRght},
		{AROTLEFT,		&ViewPoint::HandleRotate,	ZR_RotLft},
		{AROTDNLEFT,	&ViewPoint::HandleRotate,	ZR_RotDn|ZR_RotLft},
		{AROTDNRIGHT,	&ViewPoint::HandleRotate,	ZR_RotDn|ZR_RotRght},
		{AROTUPLEFT,	&ViewPoint::HandleRotate,	ZR_RotUp|ZR_RotLft},
		{AROTUPRIGHT,	&ViewPoint::HandleRotate,	ZR_RotUp|ZR_RotRght},

		{(KeyVal3D )NULL,	(ZmRtRtnP )NULL,ZR_NULL}
	};

	static	Zoom_Key	ViewHeadList[]=
	{
		{HEADOUTVIEWL,	&ViewPoint::HandleHead,		ZR_HeadLeft},
		{HEADOUTVIEWR,	&ViewPoint::HandleHead,		ZR_HeadRight},
		{FLOORVIEW,		&ViewPoint::HandleHead,		ZR_HeadDown},

		{(KeyVal3D )NULL,	(ZmRtRtnP )NULL,ZR_NULL}
	};

	static	Quick_View	QuickViewList[]=
	{
		{LOOKNE,	&ViewPoint::HandleQuickView,	QV_NorthEast},
		{LOOKE,		&ViewPoint::HandleQuickView,	QV_East}, 
		{LOOKSE,	&ViewPoint::HandleQuickView,	QV_SouthEast},
		{LOOKS, 	&ViewPoint::HandleQuickView,	QV_South},
		{LOOKSW,	&ViewPoint::HandleQuickView,	QV_SouthWest},
		{LOOKW, 	&ViewPoint::HandleQuickView,	QV_West},
		{LOOKNW,	&ViewPoint::HandleQuickView,	QV_NorthWest},
		{LOOKN,		&ViewPoint::HandleQuickView,	QV_North}, 
		{LOOKUPNE,	&ViewPoint::HandleQuickView,	QV_NorthEastUp},
		{LOOKUPE, 	&ViewPoint::HandleQuickView,	QV_EastUp}, 
		{LOOKUPSE,	&ViewPoint::HandleQuickView,	QV_SouthEastUp},
		{LOOKUPS, 	&ViewPoint::HandleQuickView,	QV_SouthUp},
		{LOOKUPSW,	&ViewPoint::HandleQuickView,	QV_SouthWestUp},
		{LOOKUPW, 	&ViewPoint::HandleQuickView,	QV_WestUp},
		{LOOKUPNW,	&ViewPoint::HandleQuickView,	QV_NorthWestUp},
		{LOOKUPN, 	&ViewPoint::HandleQuickView,	QV_NorthUp}, 
		{(KeyVal3D )NULL,(QVRtnP )NULL,	QV_NULL}
	};

	static Quick_View	FixedViewList[]=
	{
		{ROTRESET,		&ViewPoint::HandleFixedView,	QV_Up},
		{ROTUPRIGHT,	&ViewPoint::HandleFixedView,	QV_NorthEast},
		{ROTRIGHT,		&ViewPoint::HandleFixedView,	QV_East}, 
		{ROTDNRIGHT,	&ViewPoint::HandleFixedView,	QV_SouthEast},
		{ROTDOWN, 		&ViewPoint::HandleFixedView,	QV_South},
		{ROTDNLEFT,		&ViewPoint::HandleFixedView,	QV_SouthWest},
		{ROTLEFT, 		&ViewPoint::HandleFixedView,	QV_West},
		{ROTUPLEFT,		&ViewPoint::HandleFixedView,	QV_NorthWest},
		{ROTUP,			&ViewPoint::HandleFixedView,	QV_North}, 
		{PANLEFT,		&ViewPoint::HandleFixedView,	QV_PanLeft},
		{PANRIGHT,		&ViewPoint::HandleFixedView,	QV_PanRight},

		{ALOOKUP,		&ViewPoint::HandleFixedView,	QV_Up},
		{ALOOKNE,		&ViewPoint::HandleFixedView,	QV_NorthEast},
		{ALOOKE,		&ViewPoint::HandleFixedView,	QV_East}, 
		{ALOOKSE,		&ViewPoint::HandleFixedView,	QV_SouthEast},
		{ALOOKS, 		&ViewPoint::HandleFixedView,	QV_South},
		{ALOOKSW,		&ViewPoint::HandleFixedView,	QV_SouthWest},
		{ALOOKW,	 	&ViewPoint::HandleFixedView,	QV_West},
		{ALOOKNW,		&ViewPoint::HandleFixedView,	QV_NorthWest},
		{ALOOKN,		&ViewPoint::HandleFixedView,	QV_North}, 
		{APANLEFT,		&ViewPoint::HandleFixedView,	QV_PanLeft},
		{APANRIGHT,		&ViewPoint::HandleFixedView,	QV_PanRight},
		{(KeyVal3D )NULL,(QVRtnP )NULL,	QV_NULL}
	};

	static Quick_View	AlternateFixedViewList[]=
	{
		{ALOOKUP,		&ViewPoint::HandleFixedView,	QV_Up},
		{ALOOKNE,		&ViewPoint::HandleFixedView,	QV_NorthEast},
		{ALOOKE,		&ViewPoint::HandleFixedView,	QV_East}, 
		{ALOOKSE,		&ViewPoint::HandleFixedView,	QV_SouthEast},
		{ALOOKS, 		&ViewPoint::HandleFixedView,	QV_South},
		{ALOOKSW,		&ViewPoint::HandleFixedView,	QV_SouthWest},
		{ALOOKW,	 	&ViewPoint::HandleFixedView,	QV_West},
		{ALOOKNW,		&ViewPoint::HandleFixedView,	QV_NorthWest},
		{ALOOKN,		&ViewPoint::HandleFixedView,	QV_North}, 
		{APANLEFT,		&ViewPoint::HandleFixedView,	QV_PanLeft},
		{APANRIGHT,		&ViewPoint::HandleFixedView,	QV_PanRight},
		{(KeyVal3D )NULL,(QVRtnP )NULL,	QV_NULL}
	};

	static	Zoom_Key	ViewRotGunnerList[] =
	{
		{ROTRESET,		&ViewPoint::HandleGunner,	ZR_TopGun},
		{ROTRESET2,		&ViewPoint::ResetZoomRotat2,ZR_NULL},
		{ZOOMIN,		&ViewPoint::HandleZoom,		ZR_ZoomIn},
		{ZOOMOUT,		&ViewPoint::HandleZoom,		ZR_ZoomOut},
		{ROTDOWN,		&ViewPoint::HandleGunner,	ZR_BotGun},
		{ROTUP,			&ViewPoint::HandleGunner,	ZR_FrontGun},
		{ROTRIGHT,		&ViewPoint::HandleGunnerRotate,	ZR_RotRght},
		{ROTLEFT,		&ViewPoint::HandleGunnerRotate,	ZR_RotLft},
		{ROTDNLEFT,		&ViewPoint::HandleGunnerRotate,	ZR_RotDn|ZR_RotLft},
		{ROTDNRIGHT,	&ViewPoint::HandleGunnerRotate,	ZR_RotDn|ZR_RotRght},
		{ROTUPLEFT,		&ViewPoint::HandleGunnerRotate,	ZR_RotUp|ZR_RotLft},
		{ROTUPRIGHT,	&ViewPoint::HandleGunnerRotate,	ZR_RotUp|ZR_RotRght},

		{BIGZOOMIN,		&ViewPoint::HandleZoom,		ZR_BIG|ZR_ZoomIn},
		{BIGZOOMOUT,	&ViewPoint::HandleZoom,		ZR_BIG|ZR_ZoomOut},
		{BIGROTDOWN,	&ViewPoint::HandleGunnerRotate,	ZR_BIG|ZR_RotDn},
		{BIGROTUP,		&ViewPoint::HandleGunnerRotate,	ZR_BIG|ZR_RotUp},
		{BIGROTRIGHT,	&ViewPoint::HandleGunnerRotate,	ZR_BIG|ZR_RotRght},
		{BIGROTLEFT,	&ViewPoint::HandleGunnerRotate,	ZR_BIG|ZR_RotLft},
		{BIGROTDNLEFT,	&ViewPoint::HandleGunnerRotate,	ZR_BIG|ZR_RotDn|ZR_RotLft},
		{BIGROTDNRIGHT,	&ViewPoint::HandleGunnerRotate,	ZR_BIG|ZR_RotDn|ZR_RotRght},
		{BIGROTUPLEFT,	&ViewPoint::HandleGunnerRotate,	ZR_BIG|ZR_RotUp|ZR_RotLft},
		{BIGROTUPRIGHT,	&ViewPoint::HandleGunnerRotate,	ZR_BIG|ZR_RotUp|ZR_RotRght},

		{AROTRESET,		&ViewPoint::ResetZoomRotat2,ZR_NULL},
		{AROTDOWN,		&ViewPoint::HandleGunnerRotate,	ZR_RotDn},
		{AROTUP,		&ViewPoint::HandleGunnerRotate,	ZR_RotUp},
		{AROTRIGHT,		&ViewPoint::HandleGunnerRotate,	ZR_RotRght},
		{AROTLEFT,		&ViewPoint::HandleGunnerRotate,	ZR_RotLft},
		{AROTDNLEFT,	&ViewPoint::HandleGunnerRotate,	ZR_RotDn|ZR_RotLft},
		{AROTDNRIGHT,	&ViewPoint::HandleGunnerRotate,	ZR_RotDn|ZR_RotRght},
		{AROTUPLEFT,	&ViewPoint::HandleGunnerRotate,	ZR_RotUp|ZR_RotLft},
		{AROTUPRIGHT,	&ViewPoint::HandleGunnerRotate,	ZR_RotUp|ZR_RotRght},

		{(KeyVal3D )NULL,(ZmRtRtnP )NULL,ZR_NULL}
	};
	
	static	View_Rec	PaintShopViewRec(0x2800,ANGLES_225Deg,ANGLES_45Deg,ANGLES_0Deg,0x2800,ANGLES_225Deg,ANGLES_45Deg,ANGLES_0Deg);
	static	View_Rec	InPadlockViewRec(0x0100,ANGLES_0Deg,ANGLES_0Deg,ANGLES_0Deg,0x0100,ANGLES_0Deg,ANGLES_0Deg,ANGLES_0Deg);
	static	View_Rec	InsideFwdViewRec(0x0100,ANGLES_0Deg,(Angles)0xE74,ANGLES_0Deg,0x0100,ANGLES_0Deg,(Angles)0xE74,ANGLES_0Deg);
	static	View_Rec	InsideViewRec(0x0100,ANGLES_0Deg,ANGLES_0Deg,ANGLES_0Deg,0x0100,ANGLES_0Deg,ANGLES_0Deg,ANGLES_0Deg);
	static	View_Rec	InsideCheatViewRec(0x0100,ANGLES_0Deg,ANGLES_0Deg,ANGLES_0Deg,0x0100,ANGLES_0Deg,ANGLES_0Deg,ANGLES_0Deg);
	static	View_Rec	InsideDnViewRec(0x0100,ANGLES_0Deg,ANGLES_6Deg,ANGLES_0Deg,0x0100,ANGLES_0Deg,ANGLES_6Deg,ANGLES_0Deg);
	static	View_Rec	OutPadlockViewRec(0x0100,ANGLES_0Deg,ANGLES_10Deg,ANGLES_0Deg,0x0100,ANGLES_0Deg,ANGLES_10Deg,ANGLES_0Deg);
	static	View_Rec	TrackViewRec(0x0100,ANGLES_0Deg,ANGLES_10Deg,ANGLES_0Deg,0x0100,ANGLES_0Deg,ANGLES_10Deg,ANGLES_0Deg);
#if !defined(NDEBUG) || defined(BOB_LINUX)
	static	View_Rec	OutRevPadlockViewRec(0x0100,ANGLES_0Deg,ANGLES_10Deg,ANGLES_0Deg,0x0100,ANGLES_0Deg,ANGLES_10Deg,ANGLES_0Deg);
#endif
	static	View_Rec	SatelliteViewRec(0x01000,ANGLES_0Deg,ANGLES_90Deg,ANGLES_0Deg,0x01000,ANGLES_0Deg,ANGLES_90Deg,ANGLES_0Deg);
	static	View_Rec	NrSatelliteViewRec(0x0100,ANGLES_0Deg,ANGLES_90Deg,ANGLES_0Deg,0x0100,ANGLES_0Deg,ANGLES_90Deg,ANGLES_0Deg);
	static	View_Rec	FlyByViewRec(0x0100,ANGLES_0Deg,ANGLES_10Deg,ANGLES_0Deg,0x0100,ANGLES_0Deg,ANGLES_10Deg,ANGLES_0Deg);
	static	View_Rec	ChaseViewRec(0x0100,ANGLES_0Deg,ANGLES_10Deg,ANGLES_0Deg,0x0100,ANGLES_0Deg,ANGLES_10Deg,ANGLES_0Deg);
	static	View_Rec	GlobalViewRec;
	static	View_Rec	DeathViewGndRec(10000,ANGLES_0Deg,ANGLES_45Deg,ANGLES_0Deg,10000,ANGLES_0Deg,ANGLES_45Deg,ANGLES_0Deg);
	static	View_Rec	DeathViewWatRec(1000,ANGLES_0Deg,ANGLES_90Deg,ANGLES_0Deg,1000,ANGLES_0Deg,ANGLES_90Deg,ANGLES_0Deg);
	static	View_Rec	DeathViewRotRec(2000,ANGLES_0Deg,ANGLES_45Deg,ANGLES_0Deg,2000,ANGLES_0Deg,ANGLES_45Deg,ANGLES_0Deg);
	static	View_Rec	DeathViewAirRec(10000,ANGLES_0Deg,ANGLES_315Deg,ANGLES_0Deg,10000,ANGLES_0Deg,ANGLES_315Deg,ANGLES_0Deg);
	static	View_Rec	MapRec(0,ANGLES_0Deg,ANGLES_90Deg,ANGLES_0Deg,0,ANGLES_0Deg,ANGLES_90Deg,ANGLES_0Deg);
	static	View_Rec	PrefsViewRec(0x0200,ANGLES_0Deg,ANGLES_20Deg,ANGLES_0Deg,0x0200,ANGLES_0Deg,ANGLES_20Deg,ANGLES_0Deg);
	static	View_Rec	ParachuteRec(1500,ANGLES_0Deg,ANGLES_0Deg,ANGLES_0Deg,1500,ANGLES_0Deg,ANGLES_0Deg,ANGLES_0Deg);
	static	View_Rec	DeathViewTumbleRec(10000,ANGLES_0Deg,ANGLES_45Deg,ANGLES_0Deg,10000,ANGLES_0Deg,ANGLES_45Deg,ANGLES_0Deg);

	static	rotitem		FlyBySrc,
						FlyByDelta;
	bfpanrate=bfzoom=bfheading=bfpitch=bfrollrate=bfrotaterate=bfpitchrate=0;



	bftrgtitem=bfcamitem=UID_Null;

	currentvehicle = NULL;
	trackeditem = NULL;
	trackeditem2 = NULL;

	viewee_list 	= VieweeList;
	viewtype_list 	= ViewTypeList;
	viewspec_list 	= ViewSpecList;

	viewhead_list	= ViewHeadList;
	viewrot_list 	= ViewRotList;
	viewrot2_list 	= AlternateViewRotList;

	quickview_list 	= QuickViewList;

	fixedview_list 	= FixedViewList;
	fixedview2_list	= AlternateFixedViewList;

	viewrotgunner_list	= ViewRotGunnerList;

	paintshopviewrec = &PaintShopViewRec;

	inpadlockviewrec = &InPadlockViewRec;
	insidefwdviewrec = &InsideFwdViewRec;
	currentviewrec = insideviewrec = &InsideViewRec;
	insidecheatviewrec = &InsideCheatViewRec;
	insidednviewrec = &InsideDnViewRec;

	outpadlockviewrec = &OutPadlockViewRec;
	trackviewrec = &TrackViewRec;
#if !defined(NDEBUG) || defined(BOB_LINUX)
	outrevpadlockviewrec = &OutRevPadlockViewRec;
#endif

	satelliteviewrec = &SatelliteViewRec;
	nrsatelliteviewrec = &NrSatelliteViewRec;

	flybyviewrec = &FlyByViewRec;
	chaseviewrec = &ChaseViewRec;

	globalviewrec = &GlobalViewRec;

	viewdrawrtn = &ViewPoint::InvalidDraw;
	bupviewdrawrtn = NULL;

	this->hdg =
		this->pitch =
		this->roll = ANGLES_0Deg;

	this->acthdg =
		this->actpitch =
		this->actroll = ANGLES_0Deg;

	flybysrc = &FlyBySrc;
	flybydelta = &FlyByDelta;

	viewnum.viewchanged=VC_SuccessfulChange;
	messagetime=FIVESECS100;
	Status.size=VIEWPOINTSIZE;

	SetVisibleRange(MaxVisibleRange);

	supercheatitem = NULL;

	deathviewgndrec = &DeathViewGndRec;
	deathviewwatrec = &DeathViewWatRec;
	deathviewrotrec = &DeathViewRotRec;
	deathviewairrec = &DeathViewAirRec;
	deathviewtumblerec = &DeathViewTumbleRec;

	maprec = &MapRec;
	prefsrec=&PrefsViewRec;
	drawmap = FALSE;
	drawSpecialFlags = VIEW_SPECIAL_NULL;
	parachuterec=&ParachuteRec;

	deathview = FALSE;

	eyeDeltaX = 0;

	draw_frametime = realdraw_frametime = totaldraw_frametime = draw_frametimeMS = 0;

	avFrameTimeTotMS = 0;
	avFrameTimeMS = 10000;
	avFrameCnt = 0;

	GroundTargItem.shape = EMPTY;
	GroundTargItem.Anim = ANIM_NULL;
	
	DirectorItem.shape = EMPTY;
	DirectorItem.Anim = ANIM_NULL;
}

void ViewPoint::SetToMapItem(itemptr trg)
{
	if (this)
	{
		jhead=jpitch=jroll=ANGLES_0Deg;
		jzoom = 0;

		deathspeed=0;
		flakwobble=0;
		stallwobble=0;
		StopDeadView=FALSE;
		setDeath=DEATH_NULL;
		viewcodeframetime=RealDrawFrameTime();
		if (!getenv("BOB_TRACK_ARG")) trg=(itemptr)WorldStuff::pMapItemHead;
#if BOB_LINUX
		if (!trg)
		{
			AllOutsideAnglesReset();
			trackviewrec->pitch=ANGLES_45Deg;
			InitTrack();
			UpdateGlobalViewRec();
			UpdateGlobalHPR();
			viewnum.viewtarg=VT_Unlocked;
			viewnum.viewmode=VM_Track;
			viewnum.viewspec=VS_Null;
			viewnum.viewchanged=VC_SuccessfulChange;
			viewnum.viewcuttype=Gradual;
			return;
		}
#endif
		trg->World.Y=Land_Scape.GetGroundLevel(trg,NULL,true);
		deathview=FALSE;
		AllOutsideAnglesReset();
		trackviewrec->pitch = getenv("BOB_TOPDOWN") ? (ANGLES)(Angles)atoi(getenv("BOB_TOPDOWN")) : ANGLES_45Deg;
		currentvehicle=trg;
		trackeditem2=NULL;
		previousvehicle=NULL;
		InitTrack();
		CopyPosition(trackeditem,this);
		UpdateGlobalViewRec();
		AddViewRec();
		UpdateGlobalHPR();
		
		AddZoom();

		viewnum.viewtarg=VT_Unlocked;
		viewnum.viewmode=VM_Track;
		viewnum.viewspec=VS_Null;
		viewnum.viewchanged=VC_SuccessfulChange;
		messagetime=FIVESECS100;
		viewnum.viewcuttype=Instant;

		ControlViewDraw();
		viewnum.viewcuttype=Gradual;
		trg->World.Y=0;
	}
}

void ViewPoint::SetToPiloted(itemptr pilotedac,bool replayreset)
{
	if (this)
	{
		deathview = FALSE;

		if (!_Replay.Playback)
		{
			jhead=jpitch=jroll=ANGLES_0Deg;
			deathspeed=0;
			flakwobble=0;
			stallwobble=0;
			StopDeadView=FALSE;
			setDeath=DEATH_NULL;
			viewcodeframetime=RealDrawFrameTime();
			deathview=FALSE;
			AllOutsideAnglesReset();
 			currentvehicle = pilotedac;
			trackeditem2 = NULL;
			previousvehicle = NULL;
			InitInside();
			CopyPositionHPR(trackeditem,this);
			ClipInsideAngles();
			UpdateGlobalViewRec();
			AddViewRecInside();

			viewnum.viewtarg=VT_Unlocked;
			viewnum.viewmode=VM_Inside;
			viewnum.viewspec=VS_Null;
			viewnum.viewchanged=VC_SuccessfulChange;
			messagetime=FIVESECS100;

		}
		else
		{
			jhead=jpitch=jroll=ANGLES_0Deg;
			deathspeed=0;
			flakwobble=0;
			stallwobble=0;
			StopDeadView=FALSE;
			setDeath=DEATH_NULL;
			viewcodeframetime=RealDrawFrameTime();
			deathview=FALSE;
			if (!replayreset)
				AllOutsideAnglesReset();
 			currentvehicle = pilotedac;
			trackeditem2 = NULL;
			trackeditem=currentvehicle;
			previousvehicle = NULL;
			CopyPositionHPR(trackeditem,this);
			ClipInsideAngles();
			UpdateGlobalViewRec();
			AddViewRecInside();

			viewnum.viewtarg=VT_Unlocked;

			if (!replayreset)
				viewnum.viewmode=VM_InsideCheat;

			viewnum.viewspec=VS_Null;
			viewnum.viewchanged=VC_SuccessfulChange;
			messagetime=FIVESECS100;

			trackeditem = currentvehicle;

			if (!replayreset)
				currentviewrec = insidecheatviewrec;

			bupviewdrawrtn = NULL;

			if (!replayreset)
				viewdrawrtn = &ViewPoint::DrawInsideCheat;

			drawpolypit = FALSE;
			drawSpecialFlags -= (drawSpecialFlags & VIEW_SPECIAL_MAP);
			drawmap = FALSE;
			OverLay.SetToReplayScreen();

			flybytimeleft = 0;
		}
	}

#ifdef FIRSTVIEWISOUTPADLOCKFRIENDLY
	InitTrack();
	CopyPosition(trackeditem,this);
	UpdateGlobalViewRec();
	AddViewRec();
	UpdateGlobalHPR();
	AddZoom();
	viewnum.viewtarg=VT_Unlocked;
	viewnum.viewmode=VM_Track;
	viewnum.viewspec=VS_Null;
	viewnum.viewchanged=VC_SuccessfulChange;
	messagetime=FIVESECS100;
	viewnum.viewcuttype=Instant;
	ControlViewDraw();
	viewnum.viewcuttype=Gradual;
	InitFriendly();
	viewnum.viewcuttype=Instant;
	ControlViewDraw();
	viewnum.viewcuttype=Gradual;
#endif

}

Bool ViewPoint::PolyPitEnabled()
{
	if (this)
	{
		return(drawpolypit);
	}
	else
		return FALSE;
}

bool ViewPoint::InCockpit()
{
	if (this)
	{
		return (drawpolypit || (viewnum.viewmode == VM_InsideCheat) || (viewnum.viewmode == VM_Inside));
	}
	else
		return false;
}

Bool ViewPoint::QuickViewing()
{
	if (bupviewdrawrtn!=NULL)
		return(TRUE);

	return(FALSE);
}

void ViewPoint::GetPolyPitAngles(ANGLES& pithdg, ANGLES& pitpitch, ANGLES& pitroll)
{
	pithdg = (ANGLES )((hpitem* )trackeditem)->hdg;
	pitpitch = (ANGLES )((hpitem* )trackeditem)->pitch;
	pitroll = (ANGLES )((rotitem* )trackeditem)->roll;

#ifndef	_NOVIEWTIMEFUDGES_
	FP fract = FP(Three_Dee.View_Dt()) / FP(10 * Timer_Code.FRAMETIME);
	pithdg   += fract * SWord(SWord(pithdg)   - SWord(Three_Dee.viewer_oldhdg));
	pitpitch += fract * SWord(SWord(pitpitch) - SWord(Three_Dee.viewer_oldpitch));
	pitroll  += fract * SWord(SWord(pitroll)  - SWord(Three_Dee.viewer_oldroll));
#endif
#if defined(BOB_LINUX)
	{
		static int on = -1; if (on < 0) { const char* e = getenv("BOB_TRACE_PADLOCK"); on = e ? atoi(e) : 0; }
		if (on) { static long n = 0, ch = 0, zd = 0; static int lh = 0, lp = 0, lr = 0; static time_t last = 0; n++;
			if (int(pithdg) != lh || int(pitpitch) != lp || int(pitroll) != lr) ch++; lh = int(pithdg); lp = int(pitpitch); lr = int(pitroll);
			if (SWord(((hpitem*)trackeditem)->hdg) == SWord(Three_Dee.viewer_oldhdg) && SWord(((rotitem*)trackeditem)->roll) == SWord(Three_Dee.viewer_oldroll)) zd++;
			if (time(0) != last) { last = time(0); fprintf(stderr, "[padlock] pitangles calls/s=%ld changes=%ld zero-delta=%ld fract=%.2f item=%p ctl=%p\n", n, ch, zd, double(fract), (void*)trackeditem, (void*)Manual_Pilot.ControlledAC2); n = ch = zd = 0; }
			if (on >= 2) fprintf(stderr, "[pitang] dt=%ld fract=%.3f hdg=%d old=%d out=%d pitch=%d old=%d out=%d\n", (long)Three_Dee.View_Dt(), double(fract), int(SWord(((hpitem*)trackeditem)->hdg)), int(SWord(Three_Dee.viewer_oldhdg)), int(SWord(pithdg)), int(SWord(((hpitem*)trackeditem)->pitch)), int(SWord(Three_Dee.viewer_oldpitch)), int(SWord(pitpitch))); } }
#endif
}

void ViewPoint::GetViewRecAngles(ANGLES& vrhdg, ANGLES& vrpitch, ANGLES& vrroll)
{
	if (bupviewdrawrtn==NULL && viewdrawrtn!=&ViewPoint::DrawQuick && viewdrawrtn!=&ViewPoint::DrawFixed)
	{
 		vrhdg = -currentviewrec->hdg;
		vrpitch = -currentviewrec->pitch;
	}
	else if (viewdrawrtn==&ViewPoint::DrawQuick)
	{
 		vrhdg = -quickviewrec->hdg;
		vrpitch = -quickviewrec->pitch;
	}
	else
	{
 		vrhdg = -fixedviewrec->hdg;
		vrpitch = -fixedviewrec->pitch;
	}
	vrroll = ANGLES_0Deg;

	vrhdg-=(Angles)jhead;
	vrpitch-=(Angles)jpitch;
	vrroll-=(Angles)jroll;
}

void ViewPoint::AllOutsideAnglesReset()
{

	View_RecP	temp;

	temp = currentviewrec;
	currentviewrec = inpadlockviewrec; 	ResetZoomRotate((ZmRtFlags )NULL);
	currentviewrec = insidefwdviewrec;	ResetZoomRotate((ZmRtFlags )NULL);
	currentviewrec = insideviewrec;		ResetZoomRotate((ZmRtFlags )NULL);
	currentviewrec = insidecheatviewrec;ResetZoomRotate((ZmRtFlags )NULL);
	currentviewrec = insidednviewrec;	ResetZoomRotate((ZmRtFlags )NULL);
	currentviewrec = outpadlockviewrec;	ResetZoomRotate((ZmRtFlags )NULL);
	currentviewrec = trackviewrec;		ResetZoomRotate((ZmRtFlags )NULL);
#if !defined(NDEBUG) || defined(BOB_LINUX)
	currentviewrec = outrevpadlockviewrec;ResetZoomRotate((ZmRtFlags )NULL);
#endif
	currentviewrec = satelliteviewrec;	ResetZoomRotate((ZmRtFlags )NULL);
	currentviewrec = nrsatelliteviewrec;ResetZoomRotate((ZmRtFlags )NULL);
	currentviewrec = flybyviewrec;		ResetZoomRotate((ZmRtFlags )NULL);
	currentviewrec = chaseviewrec;		ResetZoomRotate((ZmRtFlags )NULL);
	currentviewrec = deathviewrotrec;	ResetZoomRotate((ZmRtFlags )NULL);
	currentviewrec = deathviewgndrec;	ResetZoomRotate((ZmRtFlags )NULL);
	currentviewrec = deathviewwatrec;	ResetZoomRotate((ZmRtFlags )NULL);
	currentviewrec = deathviewairrec;	ResetZoomRotate((ZmRtFlags )NULL);
	currentviewrec = deathviewtumblerec;ResetZoomRotate((ZmRtFlags )NULL);
	currentviewrec = temp;

	currentenemyitem =
		currentfriendlyitem =
		currentdirectoritem =
		currentgndtargitem =
		currentmessageitem = (itemptr )NULL;

	currentmessage=0;

	currentenemyrange =
		currentfriendlyrange =
		currentgroundtrgrange = 0;

	currentwaypoint = (WayPointPtr	)NULL;

	xdelta.amplitude =
		xdelta.amplitude =
		zdelta.amplitude = 0;

	xdelta.anglevalue =
		ydelta.anglevalue =
		zdelta.anglevalue = (Angles)(ANGLES_180Deg + 1);

	xdelta.lastdir =
		ydelta.lastdir =
		zdelta.lastdir = 1;

	viewrangemin = ViewRangeMin;

	viewrangemax = 1920000;

	viewnum.viewcuttype = Gradual;

	viewnum.viewpanrate = PR_MediumPan;

	directorcount = 0;

}

void ViewPoint::SelectView()
{
	eyeHeading = 0;
	eyePitch = 0;

#ifndef	__NOAUTOQUIT__
	if (quit3dtimer!=QUIT3DNOTSET)
	{
		ULong newTime=quit3dtimer-RealDrawFrameTime();
		if (newTime>quit3dtimer)
		{
			quit3dtimer=QUIT3DNOTSET;
			_DPlay.SimulateExitKey=TRUE;
			_DPlay.hitResurrect = true;
		}
		else quit3dtimer=newTime;
	}
	else
	{
		if (	Manual_Pilot.ControlledAC2
			&&	Manual_Pilot.ControlledAC2->Status.deadtime
			&&	!Manual_Pilot.ControlledAC2->weap.Ejected	)
		{
			SetToDeathView();
			Quit3D(10*100);
		}
	}
#endif

	if (setDeath == DEATH_NULL)
		AnalogRead();

		if (_DPlay.Implemented &&
			_DPlay.GameRunning &&
			Save_Data.gamedifficulty[GC_MULTIPLAYERVIEWRESTRICTED])
			multiplayerViewsRestricted=true;
		else
			multiplayerViewsRestricted=false;

		ANGLES	lViewAngleStep=VIEWANGLESTEP;

		bAllowInstantUpdate=FALSE;

		SLong dx,dz;

	modViewRangeMin = viewrangemin;

		SetVisibleRange(MaxVisibleRange);

		viewcodeframetime = RealDrawFrameTime();

		ViewAngleStep = (Angles)((lViewAngleStep * viewnum.viewpanrate)/PR_MediumPan);

	if (setDeath == DEATH_NULL)
	{
		if (_Replay.Playback && 
			(drawpolypit==TRUE || viewnum.viewmode==VM_InsideCheat) &&
			Land_Scape.GetGroundLevel(*this)<=SAFECAMERAHEIGHT)
		{
			InitTrack();
			CopyPosition(trackeditem,this);
			UpdateGlobalViewRec();
			AddViewRec();
			UpdateGlobalHPR();
			AddZoom();
			viewnum.viewtarg=VT_Unlocked;
			viewnum.viewmode=VM_Track;
			viewnum.viewspec=VS_Null;
			viewnum.viewchanged=VC_SuccessfulChange;
			messagetime=FIVESECS100;
			viewnum.viewcuttype=Instant;
			ControlViewDraw();
			viewnum.viewcuttype=Gradual;
		}

		if (Manual_Pilot.ControlledAC2!=NULL && OverLay.pCurScr==NULL)
		{
			ControlDirectorView();
			ControlAircraftSelect();
		}
	}

	if (!drawmap && !multiplayerViewsRestricted && Manual_Pilot.ControlledAC2!=NULL)
	{
		ControlViewSelect();
		BFViewSelect();
	}

	ViewFudge();
	ControlViewDraw();
	ClipToWorldLimits();
	ViewUnFudge();
}

#if defined(BOB_LINUX)
static int bob_aids_rule()
{
	extern int bob_aids_off();
	static int s_inReplay = -1; if (s_inReplay < 0) s_inReplay = getenv("BOB_REPLAY_AIDS_RULE") ? 1 : 0;
	return bob_aids_off() && (s_inReplay || !_Replay.Playback);
}
static ViewMode g_bobBogieFrom = VM_InPadlock;
#endif
void ViewPoint::ViewFudge()
{
	SLong dt = Three_Dee.View_Dt();
#if defined(BOB_LINUX)
	{
		extern int bob_aids_off(); extern void bob_aids_frame(int, int, int);
		if (bob_aids_off())
		{
			if (Save_Data.gamedifficulty[GD_AUTOPADLOCKTOG]) Save_Data.gamedifficulty %= GD_AUTOPADLOCKTOG;
			if (!Save_Data.detail_3d[DETAIL3D_PADLOCKCLOUD]) Save_Data.detail_3d |= DETAIL3D_PADLOCKCLOUD;
		}
		const bool padlocked = viewnum.viewtarg == VT_Enemy || currentviewrec == inpadlockviewrec || currentviewrec == outpadlockviewrec;
		extern void bob_aids_padlock_extra(int, int, int);
		if (_Replay.Playback)
		{
			bob_aids_padlock_extra(0, 0, 0);
			bob_aids_frame(0, 0, 0);
		}
		else
		{
		bob_aids_padlock_extra(padlocked && trackeditem2 && bob_padlock_diamond_on(),
		                       padlocked && bob_grid_target() && trackeditem2 == (itemptr)bob_grid_target(),
		                       viewnum.viewmode == VM_OutRevPadlock && trackeditem2 != NULL);
		bob_aids_frame(padlocked, Save_Data.gamedifficulty[GD_AUTOPADLOCKTOG] ? 1 : 0, Save_Data.detail_3d[DETAIL3D_PADLOCKCLOUD] ? 0 : 1);
		}
	}
	{
		static int on = -1; if (on < 0) { const char* e = getenv("BOB_TRACE_PADLOCK"); on = e ? atoi(e) : 0; }
		if (on && trackeditem != NULL && trackeditem->Status.size >= MOBILESIZE)
		{
			MovingItem* mp = (MovingItem*)trackeditem;
			static SLong lwx = 0, lwy = 0, lwz = 0, ldx = 0, ldy = 0, ldz = 0; static long frames = 0, wmoves = 0, dmoves = 0; static double maxstep = 0; static time_t last = 0;
			const SLong wx = trackeditem->World.X, wy = trackeditem->World.Y, wz = trackeditem->World.Z;
			const SLong dx = wx + SLong((mp->vel_x + Three_Dee.wind_x) * dt) / 100000, dy = wy + SLong((mp->vel_y + Three_Dee.wind_y) * dt) / 100000, dz = wz + SLong((mp->vel_z + Three_Dee.wind_z) * dt) / 100000;
			frames++; if (wx != lwx || wy != lwy || wz != lwz) wmoves++;
			{
				static long amoves = 0, lh = 0, lp = 0, lr = 0; AirStrucPtr me = Manual_Pilot.ControlledAC2;
				if (me) { const long h = (long)(UWord)me->hdg, p = (long)(UWord)me->pitch, r = (long)(UWord)me->roll; if (h != lh || p != lp || r != lr) amoves++; lh = h; lp = p; lr = r; }
				if (time(0) != last) { fprintf(stderr, "[padlock] viewer attitude changes/s=%ld\n", amoves); amoves = 0; } }
			if (dx != ldx || dy != ldy || dz != ldz) { dmoves++; double sx = (double)(dx - ldx), sy = (double)(dy - ldy), sz = (double)(dz - ldz); double st = sqrt(sx*sx + sy*sy + sz*sz) / 100.0; if (frames > 1 && st > maxstep) maxstep = st; }
			if (on >= 2) fprintf(stderr, "[padlock] f=%ld dt=%ld world=(%ld,%ld,%ld) drawn=(%ld,%ld,%ld) vel=(%ld,%ld,%ld) mode=%d\n", frames, (long)dt, (long)wx, (long)wy, (long)wz, (long)dx, (long)dy, (long)dz, (long)mp->vel_x, (long)mp->vel_y, (long)mp->vel_z, (int)viewnum.viewmode);
			lwx = wx; lwy = wy; lwz = wz; ldx = dx; ldy = dy; ldz = dz;
			time_t now = time(0);
			if (now != last) { last = now; fprintf(stderr, "[padlock] census/s: frames=%ld world-moves=%ld drawn-moves=%ld max-drawn-step=%.1fm mode=%d dt=%ld\n", frames, wmoves, dmoves, maxstep, (int)viewnum.viewmode, (long)dt); fflush(stderr); frames = wmoves = dmoves = 0; maxstep = 0; }
		}
	}
#endif
	if(trackeditem != NULL)
	{
		trackedItemWorld = trackeditem->World;
		if(trackeditem->Status.size >= MOBILESIZE)
		{
			MovingItem*	mip = (MovingItem*)trackeditem;

			trackeditem->World.X += SLong((mip->vel_x + Three_Dee.wind_x) * dt) / 100000;
			trackeditem->World.Y += SLong((mip->vel_y + Three_Dee.wind_y) * dt) / 100000;	
			trackeditem->World.Z += SLong((mip->vel_z + Three_Dee.wind_z) * dt) / 100000;	
		}
	}

	if(trackeditem2 != NULL)
	{
		trackedItem2World = trackeditem2->World;
		if(trackeditem2->Status.size >= MOBILESIZE)
		{
			MovingItem*	mip = (MovingItem*)trackeditem2;

			trackeditem2->World.X += SLong((mip->vel_x + Three_Dee.wind_x) * dt) / 1e5;
			trackeditem2->World.Y += SLong((mip->vel_y + Three_Dee.wind_y) * dt) / 1e5;	
			trackeditem2->World.Z += SLong((mip->vel_z + Three_Dee.wind_z) * dt) / 1e5;	
		}
	}

}

void ViewPoint::ViewUnFudge()
{
#if defined(BOB_LINUX)
	{
		static int on = -1; if (on < 0) { const char* e = getenv("BOB_TRACE_PADLOCK"); on = e ? atoi(e) : 0; }
		if (on && trackeditem) { static SLong lx = 0, ly = 0, lz = 0; static int lh = 0, lp = 0, lr = 0; static long dw[12], da[12]; static int k = 0; static time_t last = 0;
			const double sx = double(World.X - lx), sy = double(World.Y - ly), sz = double(World.Z - lz);
			dw[k % 12] = long(sqrt(sx * sx + sy * sy + sz * sz)); da[k % 12] = labs(long(SWord(SWord(hdg) - lh))) + labs(long(SWord(SWord(pitch) - lp))) + labs(long(SWord(SWord(roll) - lr))); k++;
			lx = World.X; ly = World.Y; lz = World.Z; lh = SWord(hdg); lp = SWord(pitch); lr = SWord(roll);
			if (time(0) != last && k >= 12) { last = time(0); fprintf(stderr, "[camstep] pos"); for (int i = 0; i < 12; i++) fprintf(stderr, " %ld", dw[(k + i) % 12]);
				fprintf(stderr, " | ang"); for (int i = 0; i < 12; i++) fprintf(stderr, " %ld", da[(k + i) % 12]); fprintf(stderr, " | mode=%d\n", int(viewnum.viewmode)); } } }
#endif
	if (trackeditem  != NULL)
		trackeditem->World  = trackedItemWorld;
	if (trackeditem2 != NULL && trackeditem2!=this)
		trackeditem2->World = trackedItem2World;

}

void ViewPoint::BFViewSelect()
{
	if (!bfcamitem)
		return;

	View_Flags	newviewnum;

	newviewnum.viewtarg = (ViewTarg )bfviewtarg;
	newviewnum.viewmode = (ViewMode )bfviewmode;
	newviewnum.viewspec = (ViewSpec )NULL;

	newviewnum.viewpanrate=(ViewPanRate )bfpanrate;
	newviewnum.viewcuttype=(ViewCutType )bfcuttype;

	SetViewFromNum(newviewnum);

	bfcamitem=NULL;
}

void ViewPoint::SetViewFromNum(ViewFlags vno)
{
	viewnum = vno;

	switch (viewnum.viewtarg)
	{
		case VT_Player:
			break;

		case VT_Enemy:
			InitEnemy();
			break;

		case VT_Friendly:
			InitFriendly();
			break;

		case VT_GroundTarg:
			InitGroundTarget();
			break;

		case VT_WayPoint:
			InitWayPoint();
			break;

		case VT_Message:
			InitMessage();
			break;

		case VT_AIUnfriendly:
			InitAIUnfriendly();
			break;

		case VT_Escortee:
			InitEscortee();
			break;

		default:
			_Error.EmitSysErr(__FILE__":Illegal ViewTarg number");
			break;
	}

	switch (viewnum.viewmode)
	{
		case VM_InPadlock:
			viewsetuprtn = &ViewPoint::InitInPadlock;
			break;

		case VM_Inside:
			viewsetuprtn = &ViewPoint::InitInside;
			break;

		case VM_OutPadlock:
			viewsetuprtn = &ViewPoint::InitOutPadlock;
			break;

		case VM_Track:
			viewsetuprtn = &ViewPoint::InitTrack;
			break;
#if !defined(NDEBUG) || defined(BOB_LINUX)
		case VM_OutRevPadlock:
			viewsetuprtn = &ViewPoint::InitOutRevPadlock;
			break;
#endif
		case VM_Satellite:
			viewsetuprtn = &ViewPoint::InitSatellite;
			break;

		case VM_NrSatellite:
			viewsetuprtn = &ViewPoint::InitNrSatellite;
			break;

		case VM_FlyBy:
			viewsetuprtn = &ViewPoint::InitFlyBy;
			break;

		case VM_Chase:
			viewsetuprtn = &ViewPoint::InitChase;
			break;

		case VM_InsideCheat:
			viewsetuprtn = &ViewPoint::InitInsideCheat;
			break;

		case VM_ZoomedMap:
		case VM_Map:
			viewsetuprtn = &ViewPoint::InitMap;
			break;

		default:
			_Error.EmitSysErr(__FILE__":Illegal ViewMode number");
			break;
	}
	(this->*viewsetuprtn) ();

	SLong	csaverange;
	SLong	gsaverange;

	csaverange = currentviewrec->range;
	gsaverange = globalviewrec->range;

	ResetZoomRotate((ZmRtFlags )NULL);

	currentviewrec->range = csaverange;
	globalviewrec->range = gsaverange;

	if (bfcamitem)
		if ((trackeditem = GetItemPtrFromUID(bfcamitem))==0)
			_Error.EmitSysErr(__FILE__": New tracked item is NULL");

	if (bftrgtitem)
		if ((trackeditem2 = GetItemPtrFromUID(bftrgtitem))==0)
			_Error.EmitSysErr(__FILE__": New tracked target is NULL");

	InitPadlockedItem();

	currentviewrec->hdg += (Angles)bfheading;

	currentviewrec->pitch += (Angles)bfpitch;

	ShapeDescPtr	sdptr =
		SHAPESTUFF.GetShapePtr(trackeditem->shape);

	SLong	min_zoom_shape;

	min_zoom_shape = sdptr->Size<<5;
	
	if (bfzoom<min_zoom_shape)
		bfzoom = min_zoom_shape;

	currentviewrec->range = bfzoom;

}

itemptr ViewPoint::GetItemPtrFromUID(SLong inuid)
{
 	UniqueID	tmpuid = (UniqueID )inuid;

	return	(itemptr )MobileItem::currworld->ConvertPtrUID(tmpuid);

}

void ViewPoint::SetViewRangeMinMax(SLong min, SLong max)
{
 	viewrangemin = min;
	viewrangemax = max;
#ifdef	_FIXZOOMRANGE_
	viewrangemax = 1920000;
#endif
}

void ViewPoint::SetToPaintShop()
{
}

void ViewPoint::SetToDeathView(DeathViewType	dtype, DeathZoom	slowzoom,Bool	haltview)
{
#ifndef	__NODEATHVIEW__
	if (_Replay.Playback)
		return;

	if (this)
	{
		if (!deathview)
		{
			if (setDeath != dtype)
			{
				ViewCutType	temp;
				View_Rec*	deadrec;

				switch (dtype)
				{
				case DEATH_SKID:
				case DEATH_AIRTOGROUND:
					deadrec = deathviewgndrec;
					Quit3D(1000);
					break;
				case DEATH_WATER:
					deadrec = deathviewwatrec;
					Quit3D(1500);
					break;
				case DEATH_AIRTOAIR:
					deadrec = deathviewairrec;
					Quit3D(1500);
					break;
				case DEATH_TUMBLE:
					deadrec = deathviewtumblerec;
					Quit3D(1500);
					break;
				default:
					deadrec = deathviewrotrec;
					Quit3D(1500);
					break;
				}

					slowzoom=DZ_Medium;

				currentviewrec = deadrec;

				StopDeadView = haltview;
				deathview = TRUE;

				temp = viewnum.viewcuttype;									
				if (!deathspeed)
				{
					AllOutsideAnglesReset();
					UIResetView();
					viewnum.viewcuttype = Instant;								
				}
				else
					viewnum.viewcuttype = Gradual;

				viewrangemin = currentviewrec->range;
				viewrangemax = ViewRangeMax;
	#ifdef	_FIXZOOMRANGE_
		viewrangemax = 1920000;
	#endif

				bupviewdrawrtn = NULL;
				viewdrawrtn = &ViewPoint::DrawOutside;
				viewnum.viewmode = VM_Track;
				drawpolypit = FALSE;
				CopyPosition(trackeditem,this);


				if (dtype == DEATH_AIRTOAIR)
				{

					currentviewrec->hdg = (ANGLES)(((mobileitem*)trackeditem)->hdg + ANGLES_45Deg);
				}

				UpdateGlobalViewRec();										
				AddViewRec();
				AddZoom();													
				UpdateGlobalHPR();											

				viewnum.viewcuttype=temp;									

				bfrotaterate=												
					bfpitchrate=											
					bfrollrate=0;

				switch (slowzoom)
				{
					case DZ_Fast:
						deathspeed = 2;
						break;
					case DZ_Medium:
						deathspeed = 4;
						break;
					case DZ_Slow:
						deathspeed = 8;
						break;
				}

				SelectView();

				setDeath = dtype;
			}
		}
	}
#endif
}

void ViewPoint::SetToParachuteView(mobileitem*	pshapetrans)
{
#ifndef	__NODEATHVIEW__
	if (this && !_Replay.Playback)
	{
		bfrotaterate=bfpitchrate=bfrollrate=0;
		if (!pshapetrans)
		{
			viewnum.viewmode=VM_Track;
			InitTrack();
		}
		else
		{
			viewnum.viewmode=VM_OutPadlock;
			InitOutPadlock();
			trackeditem2=trackeditem;
			InitPadlockedItem();

			trackeditem=pshapetrans;
		}
		currentviewrec=parachuterec;
		ResetZoomRotate((ZmRtFlags )NULL);
		ViewCutType	temp;
		temp=viewnum.viewcuttype;
		viewnum.viewcuttype=Instant;
		(this->*viewdrawrtn)();
		viewnum.viewcuttype=temp;
		deathview=TRUE;
	}
#endif
}

void ViewPoint::SetToResurrectView()
{
	_Error.SayAndQuit("settoresurrectvuew");

	ViewCutType	temp;

	deathview = TRUE;
	
	if (drawpolypit || (viewnum.viewmode == VM_InsideCheat))
	{
		AllOutsideAnglesReset();

		temp = viewnum.viewcuttype;									
		viewnum.viewcuttype = Instant;								

		currentviewrec = paintshopviewrec;

		bupviewdrawrtn = NULL;
		viewdrawrtn = &ViewPoint::DrawOutside;
		viewnum.viewmode = VM_Track;
		drawpolypit = FALSE;
		CopyPosition(trackeditem,this);
		UpdateGlobalViewRec();										
		AddViewRec();
		AddZoom();													
		UpdateGlobalHPR();											
		UIResetView();

		viewnum.viewcuttype=temp;									

		bfrotaterate= ANGLES_30Deg;
			bfpitchrate=0;
			bfrollrate=0;

			deathspeed = 0;

		SelectView();
	}

}

void ViewPoint::UISelectView()
{

	bAllowInstantUpdate=FALSE;

	ANGLES lViewAngleStep = VIEWANGLESTEP;
	viewcodeframetime =	RealDrawFrameTime();

	ViewAngleStep = (Angles)((lViewAngleStep * viewnum.viewpanrate)/PR_MediumPan);

	HandleZoom(uiflag);
	HandleRotate(uiflag);
	ControlViewDraw();
}

void ViewPoint::UIResetView()
{
	uiflag = (ZmRtFlags )NULL;
	ResetZoomRotate(uiflag);
}

inline ZmRtFlags operator &= (ZmRtFlags z,int i) {return z=ZmRtFlags(z&i);}
void ViewPoint::ClearUIFlag(ZmRtFlags inp)
{
	uiflag = ZmRtFlags((int)uiflag & ~(int)inp);
}

void ViewPoint::SetUIFlag(ZmRtFlags inp)
{
	uiflag |= inp;
}

void ViewPoint::ControlAircraftSelect()
{

}

#if defined(BOB_LINUX)
extern int bob_ai_los(AirStrucPtr eye, AirStrucPtr trg, float* azo, float* elo);
static bool bob_pad_cockpit_sees(itemptr me, itemptr tgt)
{
	static int s_cone = -1; if (s_cone < 0) s_cone = getenv("BOB_PADLOCK_CONE_ONLY") ? 1 : 0;
	if (s_cone || !me || !tgt || me->Status.size < AIRSTRUCSIZE || tgt->Status.size < AIRSTRUCSIZE) return false;
	if (me->Distance3DSquared(&tgt->World) >= Float(VISIBLERANGE) * Float(VISIBLERANGE)) return false;
	return bob_ai_los((AirStrucPtr)me, (AirStrucPtr)tgt, NULL, NULL) == 0;
}
#endif
void ViewPoint::ControlViewSelect()
{
	bool viewkeysallowed=true;

#ifndef	__NODEATHVIEW__
	if (	Manual_Pilot.ControlledAC2
		&&	!_Replay.Playback	)
	{
		if (Manual_Pilot.ControlledAC2->weap.Ejected)
			viewkeysallowed=false;
		else
		{
			if (Manual_Pilot.ControlledAC2->Status.deadtime)
			{
				if (quit3dtimer==QUIT3DNOTSET)
					Quit3D(700);

				viewkeysallowed=false;
			}
		}
	}
#endif

	viewNotAvailable=false;
	eyeHeading = 0;
	eyePitch = 0;

	if (viewnum.viewmode==VM_Map) return;

	ReadJoystick(jhead,jpitch,jroll,jzoom);

	Bool bViewModeToggled = FALSE;

	if (viewkeysallowed)
	{
		if (!SHAPE.UsingRearGunner())
		{
			if (Key_Tests.KeyPress3d(VIEWMODETOG))
			{
				if (Save_Data.gamedifficulty[GD_VIEWMODESELECT])	Save_Data.gamedifficulty %= GD_VIEWMODESELECT;
				else												Save_Data.gamedifficulty |= GD_VIEWMODESELECT;

				bViewModeToggled=TRUE;
			}
		}

		if (Key_Tests.KeyPress3d(BOXTARGET))
		{
			if (Save_Data.detail_3d[DETAIL3D_PADLOCKCHEAT])	Save_Data.detail_3d %= DETAIL3D_PADLOCKCHEAT;
			else											Save_Data.detail_3d |= DETAIL3D_PADLOCKCHEAT;
		}

		if (Key_Tests.KeyPress3d(KEY_TOGGLE_DESC_TEXT))
		{
			if (Save_Data.gamedifficulty[GD_TEXTINFO])	
			{
				Three_Dee.drawDescText = !Three_Dee.drawDescText;
			} else
			{
				if (Save_Data.detail_3d[DETAIL3D_PADLOCKCHEAT])	Save_Data.detail_3d %= DETAIL3D_PADLOCKCHEAT;
				else											Save_Data.detail_3d |= DETAIL3D_PADLOCKCHEAT;
			}
		}
	}

	if (!SHAPE.UsingRearGunner())
		viewmodeselect = Save_Data.gamedifficulty[GD_VIEWMODESELECT]?1:0;
	else
		viewmodeselect = 0;

	if (bViewModeToggled && viewmodeselect==0 &&
		(viewdrawrtn==&ViewPoint::DrawQuick || viewdrawrtn==&ViewPoint::DrawFixed))
		InitInside();

	enemytoofar = FALSE;
	enemyvisible = TRUE;
	viewnum.vieweestepped = FALSE;
	nextentry = FALSE;

	View_KeyP	ptr;

	Zoom_KeyP	ptr2;

	View_Flags	lastviewnum;

	lastviewnum = viewnum;

	Bool	bPadlockNotPossible=FALSE;

	if (viewnum.viewmode==VM_Satellite ||
		viewnum.viewmode==VM_NrSatellite ||
		viewnum.viewmode==VM_FlyBy ||
		viewnum.viewmode==VM_Chase ||
		viewnum.viewmode==VM_InsideCheat	)
			bPadlockNotPossible=TRUE;

#if BOB_LINUX
	if (Key_Tests.KeyPress3d(DETAILPANEL) && !deathview)
	{
		g_bobPanelView = !g_bobPanelView;
		if (getenv("BOB_TRACE_PANELVIEW")) fprintf(stderr, "[panelview] keypad Enter: %s\n", g_bobPanelView ? "on" : "off");
	}
	if (g_bobPanelView)
	{
		bool leave = deathview || Key_Tests.KeyPeek3d(ROTRESET) || Key_Tests.KeyPeek3d(ROTRESET2);
		for (View_KeyP q = viewee_list; !leave && q->viewcode; q++) if (Key_Tests.KeyPeek3d(q->keynum)) leave = true;
		for (View_KeyP q = viewtype_list; !leave && q->viewcode; q++) if (Key_Tests.KeyPeek3d(q->keynum)) leave = true;
		if (leave)
		{
			g_bobPanelView = false;
			if (getenv("BOB_TRACE_PANELVIEW")) fprintf(stderr, "[panelview] off: another view key\n");
		}
	}
#endif

	if (setDeath == DEATH_NULL && viewkeysallowed)
	{
		bool donereset=false;
#if BOB_LINUX
		extern MobileItemPtr g_bdgOtherAC;
		if (g_bdgOtherAC)
			for (decltype(ptr) q = viewee_list; q->viewcode; q++)
				if (Key_Tests.KeyHeld3d(q->keynum))
				{
					currentvehicle = Persons2::PlayerSeenAC;
					g_bdgOtherAC = NULL;
					if (getenv("BOB_TRACE_OTHERAC")) fprintf(stderr, "[otherac] view key: camera back on the player\n");
					break;
				}
#endif

#if BOB_LINUX
		auto bob_pad_kind = [](InitRtnP code, bool all) -> ViewTarg {
			if (code == &ViewPoint::InitEnemy)				return VT_Enemy;
			if (code == &ViewPoint::InitFriendly)			return VT_Friendly;
			if (code == &ViewPoint::InitGroundTarget)		return VT_GroundTarg;
			if (code == &ViewPoint::InitWayPoint)			return VT_WayPoint;
			if (code == &ViewPoint::InitMessage)			return VT_Message;
			if (code == &ViewPoint::InitAIUnfriendly)		return VT_AIUnfriendly;
			if (code == &ViewPoint::InitEscortee)			return VT_Escortee;
			if (!all)										return VT_Player;
			if (code == &ViewPoint::PInitEnemy || code == &ViewPoint::ResetEnemy || code == &ViewPoint::ToggleEnemy)	return VT_Enemy;
			if (code == &ViewPoint::PInitFriendly || code == &ViewPoint::ResetFriendly)				return VT_Friendly;
			if (code == &ViewPoint::PInitGroundTarget || code == &ViewPoint::ResetGroundTarget)		return VT_GroundTarg;
			if (code == &ViewPoint::PInitWayPoint || code == &ViewPoint::RSetWP)						return VT_WayPoint;
			return VT_Player;
		};
		auto bob_pad_outcome = [&](InitRtnP code) {
			const ViewTarg want = bob_pad_kind(code, true);
			if (want == VT_Player) return;
			static const char* const key[] = {"", "F1", "F2", "F3", "F4", "F5", "Alt+F1", "Alt+F2"};
			static const char* const what[] = {"", "enemy", "friendly", "ground target", "waypoint", "message subject", "AI's enemy", "escorted"};
			static const char* const none[] = {"", "No enemy aircraft in sight to padlock", "No friendly aircraft in sight to padlock",
				"No ground target to padlock", "No waypoint to padlock", "No aircraft in the messages to padlock",
				"No enemy picked by the AI to padlock", "No escorted aircraft to padlock"};
			const int w = int(want) >= 1 && int(want) <= 7 ? int(want) : 0;
			char t[160];
			if (viewnum.viewtarg == want && trackeditem2 != NULL)
			{
				viewNotAvailable = false;
				char type[64] = "";
				extern int bob_overlay_actype_name(const void* item, char* out, int n);
				if (trackeditem2->Status.size == AIRSTRUCSIZE) bob_overlay_actype_name((const void*)trackeditem2, type, sizeof type);
				const char* k = code == &ViewPoint::ToggleEnemy ? "Enter" : key[w];
				if (w == 3 || w == 4) snprintf(t, sizeof t, "Padlock: %s (%s again: off)", what[w], k);
				else snprintf(t, sizeof t, "Padlock: %s %s (%s again: off)", what[w], type[0] ? type : "aircraft", k);
				bob_pad_say(t);
			}
			else if (code == &ViewPoint::ToggleEnemy && !viewNotAvailable)
				bob_pad_say("Padlock off");
			else
			{
				viewNotAvailable = false;
				if (strncmp(g_bobPadLast, "Padlock lost", 12) == 0 && bob_pad_now() - g_bobPadLastAt < 0.05) return;
				bob_pad_say(none[w]);
			}
		};
#endif
		for(ptr = viewee_list;	ptr->viewcode; 	ptr++)
		{
#if BOB_LINUX
			{
				extern int bob_cloud_hides(const Coords3D& a, const Coords3D& b);
				static int s_tog = -1; if (s_tog < 0) { const char* e = getenv("BOB_PADLOCK_KEY_TOGGLE"); s_tog = (e && *e == '0') ? 0 : 1; }
				ViewTarg want = bob_pad_kind(ptr->viewcode, false);
				static int s_liveonly = -1; if (s_liveonly < 0) s_liveonly = getenv("BOB_PADLOCK_CANCEL_LIVE_ONLY") ? 1 : 0;
				if (s_tog && want != VT_Player && viewnum.viewtarg == want && trackeditem2 != NULL && !(s_liveonly && trackeditem2->Status.deadtime)
					&& Key_Tests.KeyPress3d(ptr->keynum))
				{
					InitFlyingView();
					nextentry = FALSE;
					if (getenv("BOB_TRACE_PADKEY")) fprintf(stderr, "[padkey] key %d again: padlock (target kind %d) cancelled, view %d target %d\n",
						int(ptr->keynum), int(want), int(viewnum.viewmode), int(viewnum.viewtarg));
					if (bob_pad_status_on()) bob_pad_say("Padlock off");
					continue;
				}
				if (want == VT_Enemy && getenv("BOB_TRACE_PADKEY") && Key_Tests.KeyPeek3d(ptr->keynum))
				{
					const FormationItemPtr us = (FormationItemPtr)trackeditem;
					const Nationality them = us->nationality == NAT_RED ? NAT_BLUE : NAT_RED;
					int n = 0;
					for (MobileItemPtr e = ACList; e; e = e->nextmobile)
					{
						if (e == (MobileItemPtr)*trackeditem || FormationItemPtr(*e)->nationality != them) continue;
						const double r = sqrt(double(trackeditem->Distance3DSquared(&e->World))) * 0.01;
						extern int bob_ai_los(AirStrucPtr eye, AirStrucPtr trg, float* azo, float* elo);
						float az = -1, el = 0; const int los = bob_ai_los((AirStrucPtr)*trackeditem, (AirStrucPtr)e, &az, &el);
						fprintf(stderr, "[padkey] F1 enemy %d: cockpit az %.0f el %.0f (sight %d), view hdg %d pitch %d, ac hdg %d pitch %d\n",
							int(e->uniqueID.count), az, el, los, int(SWord(hdg)), int(SWord(pitch)), int(SWord(((AirStrucPtr)*trackeditem)->hdg)), int(SWord(((AirStrucPtr)*trackeditem)->pitch)));
						fprintf(stderr, "[padkey] F1 enemy %d: range %.0f m (limit %.0f), alive %d, movecode %d, in the view's cone %d (needed: %d), hidden by cloud %d (rule on: %d)\n",
							int(e->uniqueID.count), r, double(visiblerange) * 0.01, int(GuyIsAlive(e)), int(e->movecode),
							int(VisibleTest((itemptr)e, VF_CheckVisibleArea)), int(Save_Data.gamedifficulty[GD_PADLOCKONLYWHENVIS] ? 1 : 0),
							bob_cloud_hides(trackeditem->World, e->World), int(Save_Data.detail_3d[DETAIL3D_PADLOCKCLOUD] ? 1 : 0));
						if (++n >= 12) break;
					}
					fprintf(stderr, "[padkey] F1: %d enemies listed; view mode %d target %d\n", n, int(viewnum.viewmode), int(viewnum.viewtarg));
				}
			}
			{
				extern int bob_aids_off();
				if (bob_aids_rule() && Key_Tests.KeyPeek3d(ptr->keynum) && (ptr->viewcode == &ViewPoint::InitEnemy || ptr->viewcode == &ViewPoint::PInitEnemy
					|| ptr->viewcode == &ViewPoint::ResetEnemy || ptr->viewcode == &ViewPoint::InitFriendly || ptr->viewcode == &ViewPoint::PInitFriendly
					|| ptr->viewcode == &ViewPoint::ResetFriendly))
				{
					if (Key_Tests.KeyPress3d(ptr->keynum))
					{
						if (bob_pad_status_on()) bob_pad_say("Padlock not allowed: the host has turned the aids off");
						else viewNotAvailable = true;
					}
					continue;
				}
			}
#endif
			if(Key_Tests.KeyPress3d(ptr->keynum))
			{
				nextentry=TRUE;
#if BOB_LINUX
				if (bob_pad_kind(ptr->viewcode, true) != VT_Player) g_bobPadKeyAt = bob_pad_now();
#endif
				if (!donereset)
				{
					donereset=true;
					if (bPadlockNotPossible)
						viewNotAvailable=true;
					else
						(this->*(ptr->viewcode))();
				}
				else if (bPadlockNotPossible)
				{
					viewNotAvailable=true;
				}
				else
				{
					(this->*(ptr->viewcode))();
				}
				nextentry=TRUE;
#if BOB_LINUX
				if (getenv("BOB_TRACE_PADKEY")) fprintf(stderr, "[padkey] key %d: view %d target %d tracked %p not-available %d\n",
					int(ptr->keynum), int(viewnum.viewmode), int(viewnum.viewtarg), (void*)trackeditem2, int(viewNotAvailable));
				if (bob_pad_status_on() && !bPadlockNotPossible)
					bob_pad_outcome(ptr->viewcode);
#endif
			}
		}
#if BOB_LINUX
		static bool s_pcHeld = false;
		bool pcRelease = false, pcPress = false;
		{
			pcPress = Key_Tests.KeyPress3d((KeyVal3D)(272*2)) ? true : false;
			const bool held = Key_Tests.KeyHeld3d((KeyVal3D)(272*2));
			pcRelease = s_pcHeld && !held;
			s_pcHeld = held;
		}
		if (bob_grid_padlock_on())
		{
			extern int bob_aids_off();
			if (pcPress)
			{
				if (bob_grid_trace()) fprintf(stderr, "[gridpad] S pressed: view %d target %d\n", int(viewnum.viewmode), int(viewnum.viewtarg));
				g_bobPadKeyAt = bob_pad_now();
				if (viewnum.viewtarg == VT_Enemy)
				{
					InitFlyingView();
					bob_grid_set_target(NULL);
					bob_pad_say("Padlock off");
				}
				else if (bob_aids_rule())
					bob_pad_say("Padlock not allowed: the host has turned the aids off");
				else if (bPadlockNotPossible)
					bob_pad_say("View Not Available");
				else
					bob_grid_request();
			}
			void** cand = NULL;
			const int nc = bob_grid_candidates(&cand);
			if (nc >= 0)
			{
				FormationItemPtr us = (FormationItemPtr)trackeditem;
				const Nationality their_side = (us->nationality == NAT_RED) ? NAT_BLUE : NAT_RED;
				AirStrucPtr skip = *trackeditem;
				MobileItemPtr best = NULL;
				Float bestRange = 0;
				for (int k = 0; k < nc; k++)
				{
					MobileItemPtr e = (MobileItemPtr)cand[k];
					bool ok = false;
					for (MobileItemPtr x = ACList; x && !ok; x = x->nextmobile) ok = (x == e);
					for (MobileItemPtr x = SAGList; x && !ok; x = x->nextmobile) ok = (x == e);
					if (!ok || e == skip || !GuyIsAlive(e) || e->movecode == AUTO_NOPPILOT) continue;
					if (FormationItemPtr(*e)->nationality != their_side) continue;
					const Float r = RangeCheck(e, 0.0, Float(visiblerange) * visiblerange);
					const bool vis = r != 0 && VisibleConeCheck(e);
					if (bob_grid_trace()) fprintf(stderr, "[gridpad] candidate %p range %.0f m: %s\n", (void*)e, r > 0 ? sqrt(double(r)) / 100.0 : -1.0, vis ? "visible" : "not visible / out of range");
					if (!vis) continue;
					if (!best || r < bestRange) { best = e; bestRange = r; }
				}
				if (best && !bPadlockNotPossible && !bob_aids_rule())
				{
					drawSpecialFlags -= (drawSpecialFlags & VIEW_SPECIAL_MAP);
					drawmap = FALSE;
					viewnum.viewtarg = VT_Enemy;
					currentenemyitem = (itemptr)best;
					trackeditem2 = currentenemyitem;
					InitPadlockedItem();
					if (!ModifyView())
						InitFlyingView();
					nextentry = FALSE;
				}
				if (viewnum.viewtarg == VT_Enemy && best && trackeditem2 == (itemptr)best)
				{
					bob_grid_set_target((void*)best);
					char type[64] = "", t[160];
					extern int bob_overlay_actype_name(const void* item, char* out, int n);
					bob_overlay_actype_name((const void*)best, type, sizeof type);
					snprintf(t, sizeof t, "Padlock: enemy %s (S again: off)", type[0] ? type : "aircraft");
					bob_pad_say(t);
				}
				else
					bob_pad_say("No enemy aircraft in the sight square");
				if (bob_grid_trace()) fprintf(stderr, "[gridpad] %d in the square: %s\n", nc, best ? "padlocked the nearest visible" : "none to padlock");
			}
			if (bob_grid_target() && (viewnum.viewtarg != VT_Enemy || trackeditem2 != (itemptr)bob_grid_target()))
				bob_grid_set_target(NULL);
		}
		if (!bob_grid_padlock_on() && !bPadlockNotPossible && !getenv("BOB_NO_BDG_PCENEMY") && pcRelease)
		{
			extern double rowan_bdg_float(const char*, double);
			static const double pcHdg = rowan_bdg_float("PC_HDG", 10.0), pcPitch = rowan_bdg_float("PC_PITCH", 10.0);
			const bool trace = getenv("BOB_TRACE_PCENEMY") != NULL;
			FormationItemPtr us = (FormationItemPtr)trackeditem;
			Nationality their_side = (us->nationality == NAT_RED) ? NAT_BLUE : NAT_RED;
			AirStrucPtr skip = *trackeditem;
			MobileItemPtr best = NULL;
			double bestScore = 1e30;
			int candidates = 0;
			for (MobileItemPtr e = ACList; e; e = e->nextmobile)
			{
				if (e == skip || !GuyIsAlive(e) || e->movecode == AUTO_NOPPILOT) continue;
				if (FormationItemPtr(*e)->nationality != their_side) continue;
				const double xOff = double(World.X) - e->World.X, zOff = double(e->World.Z) - World.Z;
				const double yOff = double(World.Y) - e->World.Y;
				const double range = sqrt(xOff * xOff + zOff * zOff);
				if (range + fabs(yOff) > double(visiblerange)) continue;
				const SWord dh = SWord(UWord(Math_Lib.HighArcTan(SLong(xOff), SLong(zOff))) - UWord(hdg));
				const SWord dp = SWord(UWord(Math_Lib.HighArcTan(SLong(yOff), SLong(range))) - UWord(pitch));
				const double dhDeg = dh * 360.0 / 65536.0, dpDeg = dp * 360.0 / 65536.0;
				candidates++;
				if (fabs(dhDeg) > pcHdg || fabs(dpDeg) > pcPitch) continue;
				const double score = dhDeg * dhDeg + dpDeg * dpDeg;
				if (score < bestScore) { bestScore = score; best = e; }
			}
			if (trace)
				fprintf(stderr, "[pcenemy] S: %d enemies in range, %s (off-centre %.1f deg)\n", candidates,
				        best ? "padlocked the nearest to the view centre" : "none within PC_HDG/PC_PITCH",
				        best ? sqrt(bestScore) : 0.0);
			if (best)
			{
				drawSpecialFlags -= (drawSpecialFlags & VIEW_SPECIAL_MAP);
				drawmap = FALSE;
				viewnum.viewtarg = VT_Enemy;
				currentenemyitem = (itemptr)best;
				trackeditem2 = currentenemyitem;
				InitPadlockedItem();
				if (!ModifyView())
					InitFlyingView();
				nextentry = FALSE;
			}
		}
		if (!getenv("BOB_NO_BDG_RCAM") && Key_Tests.KeyPress3d((KeyVal3D)(282*2)))
		{
			if (viewdrawrtn == &ViewPoint::DrawRovingCamera)
			{
				currentvehicle = Persons2::PlayerSeenAC;
				InitInside();
				viewnum.viewmode = VM_Inside;
				if (getenv("BOB_TRACE_RCAM")) fprintf(stderr, "[rcam] Alt+V: roving camera off, back in the cockpit\n");
			}
			else
			{
				InitRovingCamera();
				if (getenv("BOB_TRACE_RCAM")) fprintf(stderr, "[rcam] Alt+V: roving camera on\n");
			}
		}
		if (!getenv("BOB_NO_BDG_OTHERAC") && Key_Tests.KeyPress3d((KeyVal3D)(281*2)) && Persons2::PlayerSeenAC)
		{
			MobileItemPtr me = (MobileItemPtr)Persons2::PlayerSeenAC;
			MobileItemPtr pick = NULL, first = NULL;
			bool passed = (g_bdgOtherAC == NULL);
			if (!g_bdgOtherAC && trackeditem2 && trackeditem2 != (itemptr)me
			    && trackeditem2->Status.size >= AIRSTRUCSIZE && GuyIsAlive((MobileItemPtr)trackeditem2))
				pick = (MobileItemPtr)trackeditem2;
			for (MobileItemPtr e = ACList; e && !pick; e = e->nextmobile)
			{
				if (e == me || !GuyIsAlive(e) || e->movecode == AUTO_NOPPILOT) continue;
				const double dx = double(e->World.X) - me->World.X, dz = double(e->World.Z) - me->World.Z;
				const double dy = double(e->World.Y) - me->World.Y;
				if (dx * dx + dy * dy + dz * dz > 1e6 * 1e6) continue;
				if (!first) first = e;
				if (passed) pick = e;
				else if (e == g_bdgOtherAC) passed = true;
			}
			if (!pick) pick = first;
			if (pick)
			{
				g_bdgOtherAC = pick;
				currentvehicle = (itemptr)pick;
				InitTrack();
				viewnum.viewmode = VM_Track;
				viewnum.viewtarg = VT_Unlocked;
				nextentry = FALSE;
			}
			if (getenv("BOB_TRACE_OTHERAC"))
				fprintf(stderr, "[otherac] Ctrl+I: %s (uid %d)\n", pick ? "camera on another aircraft" : "no aircraft within 10 km",
				        pick ? (int)pick->uniqueID.count : -1);
		}
#endif
	}

	viewsetuprtn = NULL;

	if (setDeath == DEATH_NULL && viewkeysallowed)
	{
		for(ptr = viewtype_list; ptr->viewcode; ptr++)
		{
			if(Key_Tests.KeyPress3d(ptr->keynum))
			{
				nextentry=FALSE;
				(this->*(ptr->viewcode))();
			}
		}
	}

	if(viewsetuprtn)
	{
		flybytimeleft = 0;

		(this->*viewsetuprtn) ();
		UpdateGlobalViewRec();
	}

	if (trackeditem2)
		eyeDeltaX = 0;

	if (setDeath == DEATH_NULL && viewkeysallowed)
	{
		for(ptr = viewspec_list; ptr->viewcode; ptr++)
			if(Key_Tests.KeyPress3d(ptr->keynum))
			{
				(this->*(ptr->viewcode))();
			}

		Quick_ViewP	qvp;

		if (!eyeDeltaX)
		{
			if (drawpolypit==TRUE && viewmodeselect==1)	qvp = fixedview_list;
			else										qvp = fixedview2_list;

			for (;qvp->viewcode;qvp++)
			{
				if(Key_Tests.KeyPress3d(qvp->keynum))
				{
					(this->*(qvp->viewcode))(qvp->qv_flags);
					break;
				}
			}
		}
	}

	if (!drawpolypit)
		eyeDeltaX = 0;

	Bool	zooming = FALSE;
	KeySteps=0;

	if ((setDeath != DEATH_NULL) && !Three_Dee.IsPaused())
	{
		if (setDeath != DEATH_TUMBLE)
		{
			if ((setDeath != DEATH_SKID) && (setDeath != DEATH_AIRTOAIR))
			{
				HandleZoom(ZR_ZoomIn);
				zooming = TRUE;
			}

			flybytimeleft = 0;
			_Analogue.usingMouseToPan = false;
			HandleRotate(ZR_RotRght);
		}
	}
 	else if (viewkeysallowed && !eyeDeltaX)
 	{

		if (drawpolypit)
		{
			if (SHAPE.UsingRearGunner())
				ptr2 = viewrotgunner_list;
			else
			{
				if (viewmodeselect==1)
					ptr2 = viewrot2_list;
				else
					ptr2 = viewrot_list;
			}
		}
	 	else
			ptr2 = viewrot_list;

		if (OverLay.screenshot.angledelta)
		{
			currentviewrec->hdg+=Angles(OverLay.screenshot.angledelta);
		}

		if (!flybytimeleft)
		{
			for(;ptr2->viewcode;ptr2++)
				if(Key_Tests.KeyHeld3d(ptr2->keynum))
				{
					(this->*(ptr2->viewcode)) (ptr2->zr_flags);
					zooming = TRUE;
				}
		}
 	}

	if (viewNotAvailable)
	{
#if BOB_LINUX
		if (getenv("BOB_TRACE_PADKEY")) fprintf(stderr, "[padkey] message: View Not Available (view %d target %d tracked %p)\n",
			int(viewnum.viewmode), int(viewnum.viewtarg), (void*)trackeditem2);
#endif
		OverLay.TriggerMessage(COverlay::NOVIEWMESS);
	}

	Bool quickviewselected=FALSE;

	if (!deathview && viewkeysallowed && !_Analogue.usingMouseToPan
#if BOB_LINUX
		&& eyeDeltaX >= -3 && eyeDeltaX <= 3
#else
		&& !eyeDeltaX
#endif
		&& !flybytimeleft	)
	{
		for (Quick_ViewP ptr3=quickview_list;ptr3->viewcode;ptr3++)
		{
			if(Key_Tests.KeyHeld3d(ptr3->keynum))
			{
				(this->*(ptr3->viewcode))(ptr3->qv_flags);
				quickviewselected=TRUE;
				break;
			}
		}
	}
#if BOB_LINUX
	if (g_bobPanelView)
	{
		if (quickviewselected)
		{
			g_bobPanelView = false;
			if (getenv("BOB_TRACE_PANELVIEW")) fprintf(stderr, "[panelview] off: a quick-view key\n");
		}
		else if (!deathview && viewkeysallowed && !flybytimeleft)
		{
			HandleQuickView(QV_North);
			quickviewrec->pitch = (ANGLES)(quickviewrec->reset_pitch - ANGLES_30Deg);
			quickviewselected = TRUE;
			{ static int s_n = 0; if (getenv("BOB_TRACE_PANELVIEW") && !(s_n++ % 100))
				fprintf(stderr, "[panelview] drawing: viewmode=%d pitch=%d\n", (int)viewnum.viewmode, (int)(SWord)quickviewrec->pitch); }
		}
	}
#endif

	if (!deathview && viewkeysallowed && drawpolypit)
	{
		bool	headmoved = false;

#if BOB_LINUX
		static int s_sticky = -1; if (s_sticky < 0) s_sticky = getenv("BOB_NO_BDG_STICKYLEAN") ? 0 : 1;
		if (s_sticky)
		{
			const int L = ZR_HeadLeft, R = ZR_HeadRight, S = 0x45;
			extern int rowan_bdg_int(const char*, int);
			static int s_abg = -1; if (s_abg < 0) s_abg = rowan_bdg_int("ALWAYS_BEHIND_GUNSIGHT", 0);
			const bool is109 = Persons2::PlayerSeenAC && Persons2::PlayerSeenAC->fly.pModel && Persons2::PlayerSeenAC->fly.pModel->Type == AT_BF109;
			static int s_lean = 0;
			static bool s_prevL = false, s_prevR = false;
			bool l = Key_Tests.KeyHeld3d(HEADOUTVIEWL) != 0, r = Key_Tests.KeyHeld3d(HEADOUTVIEWR) != 0;
			static const char* s_keys = getenv("BOB_LEAN_KEYS");
			static int s_kf = 0;
			if (s_keys && *s_keys && ++s_kf % 100 == 0) { if (*s_keys == 'Q') l = true; else if (*s_keys == 'W') r = true; s_keys++; }
			if (l && !s_prevL)
				s_lean = !is109 ? ((s_lean == L || s_lean == R) ? 0 : L) : s_abg ? ((s_lean == L || s_lean == R) ? S : L)
				       : (s_lean == L || s_lean == S) ? 0 : (s_lean == R) ? S : L;
			if (r && !s_prevR)
				s_lean = !is109 ? ((s_lean == L || s_lean == R) ? 0 : R) : s_abg ? ((s_lean == L || s_lean == R) ? S : R)
				       : (s_lean == L) ? 0 : (s_lean == S) ? R : S;
			if ((l && !s_prevL) || (r && !s_prevR))
				if (getenv("BOB_TRACE_LEAN")) fprintf(stderr, "[lean] %s\n", s_lean == L ? "left" : s_lean == R ? "right" : s_lean == S ? "behind-sight" : "centre");
			s_prevL = l; s_prevR = r;
			{ static int s_f = 0; if (getenv("BOB_TRACE_LEAN") && !(s_f++ % 60)) fprintf(stderr, "[lean] state=0x%x eyeDeltaX=%d bf109=%d always_behind=%d\n", s_lean, int(eyeDeltaX), is109 ? 1 : 0, s_abg); }
			if (s_lean)
			{
				HandleHead(ZmRtFlags(s_lean));
				headmoved = true;
			}
			else if (is109 && s_abg)
				HandleHead(ZR_NULL);
			if (Key_Tests.KeyHeld3d(FLOORVIEW))
			{
				HandleHead(ZR_HeadDown);
				headmoved = true;
			}
		}
		else
#endif
		{
		ptr2 = viewhead_list;
		for(;ptr2->viewcode;ptr2++)
			if(Key_Tests.KeyHeld3d(ptr2->keynum))
			{
				(this->*(ptr2->viewcode)) (ptr2->zr_flags);
				headmoved = true;
			}
		}

		if (!headmoved && eyeDeltaX)
			HandleHead(ZR_NULL);
	}

	if (!quickviewselected && bupviewdrawrtn!=NULL)
	{
		viewdrawrtn=bupviewdrawrtn;
		viewnum=bupviewnum;
		viewnum.viewchanged=VC_SuccessfulChange;
		messagetime=FIVESECS100;
		drawpolypit=bupdrawpolypit;
		bupviewdrawrtn=NULL;
		straightback=TRUE;
	}

	if (eyeDeltaX)
	{
		SWord	s_hdg;
		SWord	s_pitch;

		if (_Analogue.usingMouseToPan)
		{
			s_hdg = jhead;
			s_pitch = jpitch;
		}
		else
		{
			s_hdg = SWord(currentviewrec->hdg);
			s_pitch = SWord(currentviewrec->pitch);
		}

		if (s_pitch < ANGLES_0Deg)		
		{
			currentviewrec->pitch = ANGLES_0Deg;
			jpitch = 0;
		}

		currentviewrec->hdg = ANGLES_0Deg;
		jhead = 0;

	}
}

void ViewPoint::ControlViewDraw()
{
	if (Manual_Pilot.ControlledAC2)
	{
		WayPointPtr wpp=Manual_Pilot.ControlledAC2->waypoint;
		if (wpp!=currentwaypoint && wpp)
		{
			if (trackeditem && trackeditem==(itemptr)wpp->prev)
			{
				trackeditem=NULL;
				currentwaypoint=NULL;
			}
			if (trackeditem2 && trackeditem2==(itemptr)wpp->prev)
			{
				trackeditem2=NULL;
				currentwaypoint=NULL;
			}
		}
	}
	OverLay.SetViewVals(0,0,0);	
	if (trackeditem2==this)
		FixVieweePos();
#if defined(BOB_LINUX)
	{
		static const char* s_sp = getenv("BOB_LIVE_TEST_PADLOCK"); static int s_k = 0; static struct timespec s_t0; static int s_have = 0;
		if (s_sp)
		{	struct timespec tn; clock_gettime(CLOCK_MONOTONIC, &tn); if (!s_have) { s_t0 = tn; s_have = 1; }
			const double now = double(tn.tv_sec - s_t0.tv_sec) + double(tn.tv_nsec - s_t0.tv_nsec) * 1e-9; const char* q = s_sp; int k = 0;
			while (*q && k < s_k) { while (*q && *q != ',') q++; if (*q) q++; k++; }
			if (*q && k == s_k && q[1] == '@' && now >= atof(q + 2))
			{	s_k++;
				static const bool s_old = getenv("BOB_PADLOCK_HOOK_OLD") != NULL;
				itemptr prev2 = trackeditem2; const COORDS3D prevW = trackedItem2World;
				extern int bob_aids_off();
				if ((q[0] == 'e' || q[0] == 'f') && bob_aids_rule()) { viewNotAvailable = true; fprintf(stderr, "[aids] test padlock key %c refused: the host has turned aids off\n", q[0]); }
				else if (q[0] == 'e') { nextentry = TRUE; InitEnemy(); }
				else if (q[0] == 'f') { nextentry = TRUE; InitFriendly(); }
				else InitFlyingView();
				if (!s_old && trackeditem2 != prev2)
				{	if (prev2 && prev2 != this) prev2->World = prevW;
					if (trackeditem2) trackedItem2World = trackeditem2->World; }
				fprintf(stderr, "[livelab] test padlock key %c at %.2f s: viewtarg=%d target=%d\n", q[0], now, int(viewnum.viewtarg), trackeditem2 ? int(trackeditem2->uniqueID.count) : -1);
			} }
	}
	{
		bob_live_set_padlock(((viewnum.viewtarg == VT_Enemy || viewnum.viewtarg == VT_Friendly) && trackeditem2) ? (void*)trackeditem2 : (void*)0); }
#endif

	(this->*viewdrawrtn) ();

	if ( (drawSpecialFlags&VIEW_SPECIAL_MAP)!=0 )
	{
		if ( OverLay.pCurScr == &COverlay::waypointMapScr &&
			 OverLay.curr_waypoint != NULL
			)
		{
			COORDS3D* waypt_pos=OverLay.curr_waypoint->FindDesPos();
			World.X = waypt_pos->X;
			World.Z = waypt_pos->Z;
		}
	}

	if ( World.X < 8*LandScape::_blockWidth || World.X > (8*8*8-8)*LandScape::_blockWidth ||
		 World.Z < 8*LandScape::_blockWidth || World.Z > (8*8*8-8)*LandScape::_blockWidth )
	{
#pragma warnmsg ( "*** always make the player aircraft visible now please for example the F8 view" )
		trackeditem2 = NULL;
		currentvehicle = Manual_Pilot.ControlledAC2;
		ForceToOutside();
		(this->*viewdrawrtn) ();

		if ( World.X < 8*LandScape::_blockWidth  )
			World.X = 8*LandScape::_blockWidth;
		if ( World.Z < 8*LandScape::_blockWidth  )
			World.Z = 8*LandScape::_blockWidth;
		if ( World.X > (8*8*8-8)*LandScape::_blockWidth )
			World.X = (8*8*8-8)*LandScape::_blockWidth;
		if ( World.Z > (8*8*8-8)*LandScape::_blockWidth )
			World.Z = (8*8*8-8)*LandScape::_blockWidth;

		if ( (drawSpecialFlags&VIEW_SPECIAL_MAP)==0 )
		{
			int xOff = World.X -currentvehicle->World.X;
			int yOff = World.Y - currentvehicle->World.Y;
			int zOff = currentvehicle->World.Z -  World.Z;
			int range = int(fastMath.FastSqrt( float(xOff)*float(xOff) + float(zOff)*float(zOff) ));

			hdg = Math_Lib.HighArcTan( xOff, zOff );
			pitch = Math_Lib.HighArcTan( yOff, range );
			roll = ANGLES_0Deg;		
		}
	}
}

void ViewPoint::InitAIUnfriendly()
{
	drawSpecialFlags-=(drawSpecialFlags&VIEW_SPECIAL_MAP);
	drawmap = FALSE;
	viewnum.viewtarg=VT_AIUnfriendly;
	currentenemyitem=NULL;

	if (Manual_Pilot.ControlledAC2 && 
		Manual_Pilot.ControlledAC2->ai.unfriendly &&
		!Manual_Pilot.ControlledAC2->ai.unfriendly->Status.deadtime)
		currentenemyitem=Manual_Pilot.ControlledAC2->ai.unfriendly;

	if(!currentenemyitem) InitFlyingView();
	else
	{
		trackeditem2=currentenemyitem;
		InitPadlockedItem();

		if (!ModifyView()) InitFlyingView();
	}
}
void ViewPoint::InitEscortee()
{
	drawSpecialFlags-=(drawSpecialFlags&VIEW_SPECIAL_MAP);
	drawmap = FALSE;
	viewnum.viewtarg=VT_Escortee;
	currentfriendlyitem=NULL;

	if (Manual_Pilot.ControlledAC2 && !Manual_Pilot.ControlledAC2->Status.deadtime)
	{

		AirStrucPtr targ=Manual_Pilot.ControlledAC2->Leader();

		if (targ!=NULL)
		{
			if (!targ->Status.deadtime)	
				currentfriendlyitem=(itemptr)targ;
		}
		else 
		{
			targ=Manual_Pilot.ControlledAC2->fly.leadflight;
			if (targ!=NULL &&
				!targ->Status.deadtime)
				currentfriendlyitem=(itemptr)targ;
		}
	}

	if(!currentfriendlyitem) InitFlyingView();
	else
	{
		trackeditem2=currentfriendlyitem;
		InitPadlockedItem();

		if (!ModifyView()) InitFlyingView();
	}
}

void ViewPoint::InitFlyingView()
{
	drawSpecialFlags -= (drawSpecialFlags & VIEW_SPECIAL_MAP);
	drawmap = FALSE;
	viewnum.viewtarg = VT_Player;
	trackeditem2 = NULL;

	switch (viewnum.viewmode)
	{
		case VM_InPadlock:
		case VM_Inside:
			viewnum.viewmode = VM_Inside;
			break;
#if defined(BOB_LINUX)
		case VM_OutRevPadlock:
			viewnum.viewmode = (g_bobBogieFrom == VM_InPadlock) ? VM_Inside : VM_Track;
			break;
#endif
		case VM_OutPadlock:
		case VM_Track:
#if !defined(NDEBUG) && !defined(BOB_LINUX)
		case VM_OutRevPadlock:
#endif
			viewnum.viewmode = VM_Track;
			break;
		case VM_Satellite:
		case VM_NrSatellite:
		case VM_FlyBy:
		case VM_Chase:
		case VM_InsideCheat:
			break;
	}
	SetViewFromNum(viewnum);
	ResetZoomRotate(ZR_NULL);
}

void ViewPoint::InitPiloted()
{
	viewnum.viewmode = VM_Inside;
	viewnum.viewtarg = VT_Player;
	trackeditem2 = NULL;
	previousvehicle = NULL;
	bupviewdrawrtn = NULL;
	viewdrawrtn = &ViewPoint::DrawInside;
	drawpolypit = TRUE;
	InitInside();
	CopyPositionHPR(trackeditem,this);
	ClipInsideAngles();
	UpdateGlobalViewRec();
	AddViewRecInside();
}

itemptr ViewPoint::GetFirstAC()
{
	return itemptr(ACList);
}

itemptr ViewPoint::GetNextAC(itemptr itemPtr)
{
	if (MobileItemPtr(*itemPtr)->nextmobile==NULL)
	{
		if (AirStrucPtr(*itemPtr)->fly.numinsag==0)
			return SAGList;
		else
			return NULL;
	}
	else
		itemPtr=((MobileItem*)itemPtr)->nextmobile;

	return itemPtr;
}	

void ViewPoint::InitEnemy()
{
	drawSpecialFlags -= (drawSpecialFlags & VIEW_SPECIAL_MAP);
	drawmap = FALSE;

	viewnum.viewtarg = VT_Enemy;

	Nationality	their_side = NAT_BLUE;

	FormationItemPtr us;

	us = (FormationItemPtr )trackeditem;

	switch(us->nationality)
	{
		case NAT_RED:
			their_side = NAT_BLUE;
			break;

		case NAT_BLUE:
			their_side = NAT_RED;
			break;
	}

	if(!currentenemyitem)
	{
		currentenemyrange=0;
		currentenemyitem = GetFirstItem(ACList,SAGList,
										their_side,
										currentenemyrange);
	}
	else
	{
		MobileItemPtr tempitem = (MobileItemPtr )currentenemyitem;

		if (nextentry || currentenemyitem->Status.deadtime)
		{
			currentenemyitem = GetNextItem(	ACList,SAGList,
											tempitem,
											their_side,
											currentenemyrange);
			if (!currentenemyitem)
				currentenemyitem = GetFirstItem(ACList,SAGList,
												their_side,
												currentenemyrange);
			viewnum.vieweestepped=TRUE;
		}
	}
	
	if(!currentenemyitem)
	{
		InitFlyingView();
		viewNotAvailable=true;
	}
	else
	{
		trackeditem2 = currentenemyitem;
		InitPadlockedItem();

		if (!ModifyView())
			InitFlyingView();
	}
	nextentry=FALSE;
}

void ViewPoint::PInitEnemy()
{

	viewnum.viewtarg = VT_Enemy;

	Nationality	their_side;

	FormationItemPtr us;

	us = (FormationItemPtr )trackeditem;

	their_side=us->nationality==NAT_BLUE?NAT_RED:NAT_BLUE;

	if(!currentenemyitem)
	{
		currentenemyrange=0;
		currentenemyitem = GetLastItem(	ACList,SAGList,
										their_side,
										currentenemyrange);
	}
	else
	{
		MobileItemPtr tempitem = (MobileItemPtr )currentenemyitem;

		if (nextentry || currentenemyitem->Status.deadtime)
		{
			currentenemyitem = GetPrevItem(	ACList,SAGList,
											tempitem,
											their_side,
											currentenemyrange);
			if (!currentenemyitem)
				currentenemyitem = GetLastItem(	ACList,SAGList,
												their_side,
												currentenemyrange);
			viewnum.vieweestepped=TRUE;
		}
	}
	
	if(!currentenemyitem)
	{
		InitFlyingView();
	}
	else
	{
		trackeditem2 = currentenemyitem;
		InitPadlockedItem();

		if (!ModifyView())
			InitFlyingView();
	}
	nextentry=FALSE;
}

void ViewPoint::InitFriendly()
{
	drawSpecialFlags -= (drawSpecialFlags & VIEW_SPECIAL_MAP);
	drawmap = FALSE;

	FormationItemPtr us;

	viewnum.viewtarg = VT_Friendly;

	us = (FormationItemPtr )trackeditem;

	if(!currentfriendlyitem)
	{
		currentfriendlyitem = GetFirstItem(	ACList,SAGList,
											us->nationality,
											currentfriendlyrange);
	}
	else
	{
		MobileItemPtr tempitem = (MobileItemPtr )currentfriendlyitem;

		if (nextentry || currentfriendlyitem->Status.deadtime)
		{
			currentfriendlyitem = GetNextItem(	ACList,SAGList,
												tempitem,
												us->nationality,
												currentfriendlyrange);
			if (!currentfriendlyitem)
				currentfriendlyitem = GetFirstItem(	ACList,SAGList,
													us->nationality,
													currentfriendlyrange);

			viewnum.vieweestepped=TRUE;
		}
	}

	if(!currentfriendlyitem)
	{
		InitFlyingView();
		viewNotAvailable=true;
	}
	else
	{
		trackeditem2 = currentfriendlyitem;
		InitPadlockedItem();

		if(!ModifyView())
			InitFlyingView();
	}
	nextentry=FALSE;
}

void ViewPoint::PInitFriendly()
{
	FormationItemPtr us;

	viewnum.viewtarg = VT_Friendly;

	us = (FormationItemPtr )trackeditem;

	if(!currentfriendlyitem)
	{
		currentfriendlyitem = GetLastItem(	ACList,SAGList,
											us->nationality,
											currentfriendlyrange);
	}
	else
	{
		MobileItemPtr tempitem = (MobileItemPtr )currentfriendlyitem;

		if (nextentry || currentfriendlyitem->Status.deadtime)
		{
			currentfriendlyitem = GetPrevItem(	ACList,SAGList,
												tempitem,
												us->nationality,
												currentfriendlyrange);
			if (!currentfriendlyitem)
				currentfriendlyitem = GetLastItem(	ACList,SAGList,
													us->nationality,
													currentfriendlyrange);

			viewnum.vieweestepped=TRUE;
		}
	}

	if(!currentfriendlyitem)
	{
		InitFlyingView();
		viewNotAvailable=true;
	}
	else
	{
		trackeditem2 = currentfriendlyitem;
		InitPadlockedItem();

		if(!ModifyView())
			InitFlyingView();
	}
	nextentry=FALSE;
}

void ViewPoint::InitGroundTarget()
{
	drawSpecialFlags -= (drawSpecialFlags & VIEW_SPECIAL_MAP);
	drawmap = FALSE;

	viewnum.viewtarg = VT_GroundTarg;
 
	if (!currentgndtargitem) ResetGroundTarget();

	if(!currentgndtargitem)
	{
		viewNotAvailable=true;
	}
	else
	{
		if(trackeditem2!=currentgndtargitem)
 			trackeditem2 = currentgndtargitem;
 		else
		{
 			NextGroundTarget();
 			viewnum.vieweestepped=TRUE;
 			trackeditem2 = (itemptr )currentgndtargitem;
		}

		InitPadlockedItem();
		ModifyView();
	}
}

void ViewPoint::PInitGroundTarget()
{

	viewnum.viewtarg = VT_GroundTarg;

	if (!currentgndtargitem)	ResetGroundTarget();

	if(!currentgndtargitem)
	{
	}
	else
	{
		if(trackeditem2!=currentgndtargitem)
			trackeditem2 = currentgndtargitem;
		else
		{

			PrevGroundTarget();

			viewnum.vieweestepped=TRUE;
			trackeditem2 = (itemptr )currentgndtargitem;
		}

		InitPadlockedItem();

		ModifyView();
	}
}

void	ViewPoint::FixVieweePos()
{
	assert (trackeditem2==this);
	AirStrucPtr candidate=Persons2::PlayerGhostAC->FlyEscortTo();
	if (viewnum.viewtarg==VT_WayPoint)
	{
		if (candidate)
			trackedItem2World=World=*Persons2::PlayerGhostAC->PositionWRTLeader(candidate);
		else
			trackedItem2World=World=*Persons2::PlayerGhostAC->FindDesPos();
	}
	else
		trackeditem2=NULL;

}
void ViewPoint::RSetWP()
{
	if (viewnum.viewtarg==VT_WayPoint)
	{
		currentwaypoint=NULL;
		trackeditem2=this;
	}
}

inline WayPointPtr getlast(AirStrucPtr ac)
{
	WayPointPtr rwp=ac->waypoint,nwp=rwp;
	UniqueID uid=ac->uniqueID.count;
	if (ac->fly.expandedsag && ac->fly.numinsag==0)
		uid=ac->fly.expandedsag->uniqueID.count;

	if (nwp==NULL) return nwp;

	while(nwp!=NULL)
	{
		if (uid>=nwp->skipunder && uid<=nwp->skipover)
			rwp=nwp;
		nwp=nwp->next;
	}
	return rwp;
}
inline WayPointPtr getfirst(AirStrucPtr ac)
{
	WayPointPtr rwp=ac->waypoint,nwp=rwp;
	UniqueID uid=ac->uniqueID.count;
	if (ac->fly.expandedsag && ac->fly.numinsag==0)
		uid=ac->fly.expandedsag->uniqueID.count;

	if (nwp==NULL) return nwp;

	while(nwp!=NULL)
	{
		if (uid>=nwp->skipunder && uid<=nwp->skipover)
			rwp=nwp;
		nwp=nwp->prev;
	}
	return rwp;
}

inline WayPointPtr getnext(AirStrucPtr ac,WayPointPtr wp)
{
	UNIQUE_ID uid=ac->uniqueID;
	WayPointPtr nwp=wp;

	if (nwp==NULL) return nwp;
	do{
	nwp=nwp->next;
	}while (nwp!=NULL && (uid.count<nwp->skipunder || uid.count>nwp->skipover));
	if (nwp==NULL)
		nwp=getfirst(ac);
	return nwp;
}

inline WayPointPtr getprev(AirStrucPtr ac,WayPointPtr wp)
{
	UNIQUE_ID uid=ac->uniqueID;
	WayPointPtr nwp=wp;

	if (nwp==NULL) return nwp;
	do{
	nwp=nwp->prev;
	}while (nwp!=NULL && (uid.count<nwp->skipunder || uid.count>nwp->skipover));
	if (nwp==NULL)
		nwp=getlast(ac);
	return nwp;
}


void ViewPoint::InitWayPoint()
{
	drawSpecialFlags -= (drawSpecialFlags & VIEW_SPECIAL_MAP);
	drawmap = FALSE;

	viewnum.viewtarg = VT_WayPoint;

	if (trackeditem2!=this && (currentwaypoint==NULL || (ItemBasePtr)currentwaypoint!=(ItemBasePtr)trackeditem2 ))
	{
		if (currentwaypoint==NULL)
			trackeditem2=this;
		else
			trackeditem2=(ItemPtr)currentwaypoint;

		InitPadlockedItem();

		viewnum.vieweestepped=TRUE;
	}
	else	
	{
		if(currentwaypoint==NULL)
		{
			currentwaypoint=((MobileItemPtr )trackeditem)->waypoint;
			if (((AirStrucPtr )trackeditem)->FindLeadCandidate()==NULL)
				currentwaypoint=getnext((AirStrucPtr)trackeditem,currentwaypoint);
			trackeditem2=(itemptr )currentwaypoint;

			InitPadlockedItem();

			viewnum.vieweestepped=TRUE;
		}
		else
		{
			currentwaypoint=getnext((AirStrucPtr)trackeditem,currentwaypoint);
			trackeditem2 = (itemptr )currentwaypoint;

			InitPadlockedItem();

			viewnum.vieweestepped=TRUE;
		}
	}
	ModifyView();

	nextentry=FALSE;
}

void ViewPoint::PInitWayPoint()
{

	viewnum.viewtarg = VT_WayPoint;


	if (trackeditem2!=this && (currentwaypoint==NULL || (ItemBasePtr)currentwaypoint!=(ItemBasePtr)trackeditem2 ))
	{
		if (currentwaypoint==NULL)
			trackeditem2=this;
		else
			trackeditem2=(ItemPtr)currentwaypoint;

		InitPadlockedItem();

		viewnum.vieweestepped=TRUE;
	}
	else
	{
		if(currentwaypoint==NULL)
		{
			currentwaypoint=((MobileItemPtr )trackeditem)->waypoint;
			if (((AirStrucPtr )trackeditem)->FindLeadCandidate()==NULL)
				currentwaypoint=getprev((AirStrucPtr)trackeditem,currentwaypoint);
			trackeditem2=(itemptr )currentwaypoint;
		
			InitPadlockedItem();

			viewnum.vieweestepped=TRUE;
		}
		else
		{
			currentwaypoint=getprev((AirStrucPtr)trackeditem,currentwaypoint);
			trackeditem2 = (itemptr )currentwaypoint;

			InitPadlockedItem();

			viewnum.vieweestepped=TRUE;
		}
	}
	ModifyView();

	nextentry=FALSE;
}

void ViewPoint::InitMessage()
{
	drawSpecialFlags -= (drawSpecialFlags & VIEW_SPECIAL_MAP);
	drawmap = FALSE;
	viewnum.viewtarg = VT_Message;
	currentmessageitem = GetFirstMessage();
	if (currentmessageitem==NULL) 
	{
		InitFlyingView();
		viewNotAvailable=true;
	}
	else
	{
		viewnum.vieweestepped=TRUE;
		trackeditem2 = currentmessageitem;

		InitPadlockedItem();

		if (!ModifyView())	InitFlyingView();
	}
}

void ViewPoint::ToggleEnemy()
{
#if defined(BOB_LINUX)
	{
		extern int bob_aids_off();
		if (viewnum.viewtarg != VT_Enemy && bob_aids_rule()) return;
	}
#endif
 	if (viewnum.viewtarg==VT_Enemy)
	{
		InitFlyingView();
	}
	else
	{
		nextentry=FALSE;
		InitEnemy();
	}
}

void ViewPoint::ResetEnemy()
{

	Nationality	their_side = NAT_BLUE;

	FormationItemPtr us;

	us = (FormationItemPtr )trackeditem;

	switch(us->nationality)
	{
		case NAT_RED:
			their_side = NAT_BLUE;
			break;

		case NAT_BLUE:
			their_side = NAT_RED;
			break;
	}
	currentenemyitem = GetFirstItem(ACList,SAGList,
									their_side,
									currentenemyrange);

	if(!currentenemyitem)
	{
		InitFlyingView();
		viewNotAvailable=true;
	}
	else
	{
		viewnum.vieweestepped=TRUE;
		trackeditem2 = currentenemyitem;

		InitPadlockedItem();

		if(viewnum.viewtarg!=VT_Enemy)
		{
			viewnum.viewtarg=VT_Enemy;
			if (!ModifyView())
				InitFlyingView();
		}
	}
}

void ViewPoint::ResetFriendly()
{
	FormationItemPtr us;

	us = (FormationItemPtr )trackeditem;

	currentfriendlyitem = GetFirstItem(	ACList,SAGList,
										us->nationality,
										currentfriendlyrange);

	if(!currentfriendlyitem)
	{
		InitFlyingView();
		viewNotAvailable=true;
	}
	else
	{
		viewnum.vieweestepped=TRUE;
		trackeditem2 = currentfriendlyitem;

		InitPadlockedItem();

		if (viewnum.viewtarg!=VT_Friendly)
		{
			viewnum.viewtarg = VT_Friendly;
			if (!ModifyView())
				InitFlyingView();
		}	
	}
}

void ViewPoint::ResetGroundTarget()
{
	ItemBasePtr		SGtarget=NULL;
	if (trackeditem->Status.size==AIRSTRUCSIZE)
	{
		SGtarget=AirStrucPtr(*trackeditem)->ai.unfriendly;

		if (SGtarget)
			if (SGtarget->Status.size==AIRSTRUCSIZE)
				SGtarget=NULL;
			else
				if (SGtarget->Status.size<ITEMSIZE)
					SGtarget=NULL;
	}
	if (!SGtarget && trackeditem->Status.size>=MOBILESIZE)
	{
		WayPointPtr w=MobileItemPtr(*trackeditem)->waypoint;
		if (w)
			if (w->wpname==0 || w->action==wpbombno)
				SGtarget=MobileItemPtr(*trackeditem)->waypoint->target;
	}

	{
		if (!SGtarget)
			enemytoofar=TRUE;
		else
		{
			viewnum.vieweestepped=TRUE;
			currentgndtargitem = *SGtarget;
			GroundTargItem.Next= currentgndtargitem;
			if (currentgndtargitem->Status.size<=MOBILESIZE)
			{
				SLong gdx,gdy,gdz;
				int	livegroupelement=SHAPE.GetLiveElementPos(0,currentgndtargitem,gdx,gdy,gdz);
				if (livegroupelement && (gdx || gdy || gdz))
				{
					GroundTargItem.World=currentgndtargitem->World;
					GroundTargItem.World.X += gdx;
					GroundTargItem.World.Y += gdy;
					GroundTargItem.World.Z += gdz;

					currentgndtargitem = &GroundTargItem;
				}
			}
		}
	}
}
void ViewPoint::NextGroundTarget()
{
	ItemBasePtr		SGtarget=NULL;
	if (trackeditem->Status.size==AIRSTRUCSIZE)
	{
		SGtarget=AirStrucPtr(*trackeditem)->ai.unfriendly;

		if (SGtarget)
			if (SGtarget->Status.size==AIRSTRUCSIZE)
				SGtarget=NULL;
			else
				if (SGtarget->Status.size<ITEMSIZE)
					SGtarget=NULL;
	}
	if (!SGtarget && trackeditem->Status.size>=MOBILESIZE)
	{
		WayPointPtr w=MobileItemPtr(*trackeditem)->waypoint;
		if (w)
			if (w->wpname==0 || w->action==wpbombno)
				SGtarget=MobileItemPtr(*trackeditem)->waypoint->target;
	}

	if (!SGtarget)
	{
		if (currentgndtargitem == &GroundTargItem)
			SGtarget=currentgndtargitem->Next;
		else
			SGtarget=currentgndtargitem;
	}

	if (!SGtarget)
		enemytoofar=TRUE;
	else
	{
		Float skiprangeunder=-1.0;
		Float skiprangeover=Float(METRES50KM)*Float(METRES50KM);

		UniqueID SGT=ItemPtr(*SGtarget)->SGT;
		if (!SGT)
		{
			SGT=SGtarget->uniqueID.count;
		}
		else
		{
			SGtarget=MobileItem::currworld->ConvertPtrUID(SGT);
		}

		{
			ItemBasePtr lasttarg=currentgndtargitem;
			if (currentgndtargitem == &GroundTargItem)
				lasttarg=currentgndtargitem->Next;
			if (lasttarg)
				skiprangeunder=trackeditem->Distance3DSquared(&lasttarg->World);
		}

		forever
		{
			if (SGtarget && !(ItemPtr(*SGtarget)->shape==EMPTY))
			{
				int SGTrange=trackeditem->Distance3DSquared(&SGtarget->World);
				if (SGTrange>skiprangeunder && SGTrange<skiprangeover)
					skiprangeover=SGTrange;
				else
					SGtarget=NULL;
			}
			else
				SGtarget=NULL;

			{
				for (int uid=0;uid<IllegalSepID;uid++)
				{
					ItemBasePtr b=MobileItem::currworld->ConvertPtrUID(UniqueID(uid));
					if (b && b->Status.size>=ITEMSIZE)
					{
						ItemPtr i=*b;
						if (i->SGT==SGT && i->shape!=EMPTY && !i->Status.deadtime)
						{
							Float range=trackeditem->Distance3DSquared(&i->World);
							if (range<skiprangeover && range>skiprangeunder)
							{
								SGtarget=i;
								skiprangeover=range;
							}
						}
					}
				}
			}
		breakif(SGtarget);
		breakif(skiprangeunder<0.0)
			{
				skiprangeover=skiprangeunder+1.0;
				skiprangeunder=-1.0;
				SGtarget=MobileItem::currworld->ConvertPtrUID(SGT);

			}
		}
		if (!SGtarget)
			enemytoofar=TRUE;
		else
		{
			viewnum.vieweestepped=TRUE;
			currentgndtargitem = *SGtarget;
			GroundTargItem.Next= currentgndtargitem;
			if (currentgndtargitem->Status.size<=MOBILESIZE)
			{
				SLong gdx,gdy,gdz;
				int	livegroupelement=SHAPE.GetLiveElementPos(0,currentgndtargitem,gdx,gdy,gdz);
				if (livegroupelement && (gdx || gdy || gdz))
				{
					GroundTargItem.World=currentgndtargitem->World;
					GroundTargItem.World.X += gdx;
					GroundTargItem.World.Y += gdy;
					GroundTargItem.World.Z += gdz;
					currentgndtargitem = &GroundTargItem;
				}
			}
		}
	}
}

void ViewPoint::PrevGroundTarget()
{
	ItemBasePtr		SGtarget=NULL;
	if (trackeditem->Status.size==AIRSTRUCSIZE)
	{
		SGtarget=AirStrucPtr(*trackeditem)->ai.unfriendly;

		if (SGtarget)
			if (SGtarget->Status.size==AIRSTRUCSIZE)
				SGtarget=NULL;
			else
				if (SGtarget->Status.size<ITEMSIZE)
					SGtarget=NULL;
	}
	if (!SGtarget && trackeditem->Status.size>=MOBILESIZE)
	{
		WayPointPtr w=MobileItemPtr(*trackeditem)->waypoint;
		if (w)
			if (w->wpname==0 || w->action==wpbombno)
				SGtarget=MobileItemPtr(*trackeditem)->waypoint->target;
	}

	if (!SGtarget)
	{
		if (currentgndtargitem == &GroundTargItem)
			SGtarget=currentgndtargitem->Next;
		else
			SGtarget=currentgndtargitem;
	}

	if (!SGtarget)
		enemytoofar=TRUE;
	else
	{
		Float skiprangeunder=-1.0;
		Float skiprangeover=Float(METRES50KM)*Float(METRES50KM);

		UniqueID SGT=ItemPtr(*SGtarget)->SGT ;
		if (!SGT)
		{
			SGT=SGtarget->uniqueID.count;
		}
		else
		{
			SGtarget=MobileItem::currworld->ConvertPtrUID(SGT);
		}

		{
			ItemBasePtr lasttarg=currentgndtargitem;
			if (currentgndtargitem == &GroundTargItem)
				lasttarg=currentgndtargitem->Next;
			if (lasttarg)
				skiprangeover=trackeditem->Distance3DSquared(&lasttarg->World);
		}

		forever
		{
			if (SGtarget && !(ItemPtr(*SGtarget)->shape==EMPTY))
			{
				int SGTrange=trackeditem->Distance3DSquared(&SGtarget->World);
				if (SGTrange>skiprangeunder && SGTrange<skiprangeover)
					skiprangeunder=SGTrange;
				else
					SGtarget=NULL;
			}
			else
				SGtarget=NULL;

			{
				for (int uid=0;uid<IllegalSepID;uid++)
				{
					ItemBasePtr b=MobileItem::currworld->ConvertPtrUID(UniqueID(uid));
					if (b && b->Status.size>=ITEMSIZE)
					{
						ItemPtr i=*b;
						if (i->SGT==SGT && i->shape!=EMPTY && !i->Status.deadtime)
						{
							Float range=trackeditem->Distance3DSquared(&i->World);
							if (range<skiprangeover && range>skiprangeunder)
							{
								SGtarget=i;
								skiprangeover=range;
							}
						}
					}
				}
			}
		breakif(SGtarget);
		breakif(skiprangeover>=Float(METRES50KM)*Float(METRES50KM))
			{
				skiprangeunder=skiprangeover+1.0;
				skiprangeover=Float(METRES50KM)*Float(METRES50KM)+1.0;
				SGtarget=MobileItem::currworld->ConvertPtrUID(SGT);
			}
		}
		if (!SGtarget)
			enemytoofar=TRUE;
		else
		{
			viewnum.vieweestepped=TRUE;
			currentgndtargitem = *SGtarget;
			GroundTargItem.Next= currentgndtargitem;
			if (currentgndtargitem->Status.size<=MOBILESIZE)
			{
				SLong gdx,gdy,gdz;
				int	livegroupelement=SHAPE.GetLiveElementPos(0,currentgndtargitem,gdx,gdy,gdz);
				if (livegroupelement && (gdx || gdy || gdz))
				{
					GroundTargItem.World=currentgndtargitem->World;
					GroundTargItem.World.X += gdx;
					GroundTargItem.World.Y += gdy;
					GroundTargItem.World.Z += gdz;
					currentgndtargitem = &GroundTargItem;
				}
			}
		}
	}
}

void ViewPoint::ResetWayPoint()
{
	switch(trackeditem->Status.size)
	{
		default:
		case RotatedSize:
		case MovingSize:
		case HPSize:
		case HdgSize:
		case ItemSize:
			currentwaypoint = (WayPointPtr )NULL;
			break;

		case MobileSize:
		case TransientSize:
		case FormationSize:
		case ShipSize:
		case AirStrucSize:
			currentwaypoint = ((MobileItemPtr )trackeditem)->waypoint;
			break;
	}
}

void ViewPoint::ResetMessage()
{

}

void ViewPoint::DrawInside()
{
	CopyPositionHPR(trackeditem,this);
	UpdatePosWRTEye();
	this->reqhdg = -this->reqhdg;
	this->reqpitch = -this->reqpitch;
	this->reqroll = -this->reqroll;
	ClipInsideAngles();
	UpdateGlobalViewRec();
	AddViewRecInside();

	ViewCutType	oldviewcuttype = viewnum.viewcuttype;
	viewnum.viewcuttype = Instant;

	UpdateGlobalHPR();

	viewnum.viewcuttype = oldviewcuttype;
}

void ViewPoint::DrawQuick()
{
	View_RecP	temp;
	temp = currentviewrec;
	currentviewrec = quickviewrec;

	CopyPositionHPR(trackeditem,this);
	this->reqhdg = -this->reqhdg;
	this->reqpitch = -this->reqpitch;
	this->reqroll = -this->reqroll;
	UpdateGlobalViewRec();
	AddViewRecInside();
	ViewCutType	oldviewcuttype = viewnum.viewcuttype;
	viewnum.viewcuttype = Instant;
	UpdateGlobalHPR();
	viewnum.viewcuttype = oldviewcuttype;

	currentviewrec = temp;
}

void ViewPoint::DrawFixed()
{
	View_RecP	temp;
	temp = currentviewrec;
	currentviewrec = fixedviewrec;

	CopyPositionHPR(trackeditem,this);
	this->reqhdg = -this->reqhdg;
	this->reqpitch = -this->reqpitch;
	this->reqroll = -this->reqroll;
	UpdateGlobalViewRec();
	AddViewRecInside();
	ViewCutType	oldviewcuttype = viewnum.viewcuttype;
	viewnum.viewcuttype = Instant;
	UpdateGlobalHPR();
	viewnum.viewcuttype = oldviewcuttype;

	currentviewrec = temp;
}

void ViewPoint::DrawInsideLostLock()
{
	ViewCutType	oldvctype;

	oldvctype = viewnum.viewcuttype;
	viewnum.viewcuttype = VSlow;

	CopyPositionHPR(trackeditem,this);
	this->reqhdg = -this->reqhdg;
	this->reqpitch = -this->reqpitch;
	this->reqroll = -this->reqroll;
	ClipInsideAngles();
	UpdateGlobalViewRec();
	AddViewRecInside();
	UpdateGlobalHPR();

	viewnum.viewcuttype=oldvctype;
}

void ViewPoint::DrawInsideFwd()
{
	CopyPositionHPR(trackeditem,this);
	this->reqhdg = -this->reqhdg;
	this->reqpitch = -this->reqpitch;
	this->reqroll = -this->reqroll;
	ResetZoomRotate((ZmRtFlags)NULL);
	ClipInsideAngles();
	UpdateGlobalViewRec();
	AddViewRecInside();
	ViewCutType	oldviewcuttype = viewnum.viewcuttype;
	viewnum.viewcuttype = Instant;
	UpdateGlobalHPR();
	viewnum.viewcuttype = oldviewcuttype;
}

void ViewPoint::DrawInsideCheat()
{
	CopyPositionHPR(trackeditem,this);
	this->reqhdg = -this->reqhdg;
	this->reqpitch = -this->reqpitch;
	this->reqroll = -this->reqroll;
	ViewCutType	oldviewcuttype = viewnum.viewcuttype;
	viewnum.viewcuttype = Instant;
	UpdateGlobalHPR();
	viewnum.viewcuttype = oldviewcuttype;
}

ANGLES	lastthdg,lasttpitch,lasttroll;
Bool	viewislocked=FALSE;

bool 	padlockisoutside;
ANGLES	lasthdg=ANGLES_0Deg,lastpitch=ANGLES_0Deg;
ANGLES	currinterceptpitch,currintercepthdg;
ANGLES	targetinterceptpitch,targetintercepthdg;
#if defined(BOB_LINUX)
static bool PadlockExtrap() { static int on = -1; if (on < 0) on = getenv("BOB_NO_PADLOCK_EXTRAP") ? 0 : 1; return on != 0; }
static void PadlockRelIntercept(ViewPoint* vp, itemptr srcp, itemptr trgp, ANGLES& inthdg, ANGLES& intptch)
{
	ANGLES h, p, r;
	vp->GetPolyPitAngles(h, p, r);
	FPMATRIX tmat;
	_matrix.generate(ANGLES_0Deg-h, ANGLES_0Deg-p, ANGLES_0Deg-r, &tmat);
	IFShare dx, dy, dz;
	dx.i = trgp->World.X - srcp->World.X;
	dy.i = trgp->World.Y - srcp->World.Y;
	dz.i = trgp->World.Z - srcp->World.Z;
	_matrix.transform(&tmat, dx, dy, dz);
	dx.i = dx.f; dy.i = dy.f; dz.i = dz.f;
	SLong range;
	Math_Lib.Intercept(dx.i, dy.i, dz.i, range, inthdg, intptch);
}
#endif

void ViewPoint::DrawInPadlock()
{
#if BOB_LINUX
{
	extern bool rowan_headtrack_pose(float*, float*, float*, float*);
	extern int rowan_bdg_int(const char*, int);
	static int overrides = -1;
	if (overrides < 0) overrides = rowan_bdg_int("PADLOCK_OVERRIDES_TRACKIR", 0);
	float hy, hp, hr, hz;
	if (!overrides && rowan_headtrack_pose(&hy, &hp, &hr, &hz))
	{
		static int traced = 0;
		if (!traced++) fprintf(stderr, "[headtrack] padlock: tracker keeps the head (PADLOCK_OVERRIDES_TRACKIR=OFF)\n");
		DrawInside();
		return;
	}
}
#endif
	const ANGLES PITCH_UNDER_AC=ANGLES_330Deg;
	const ANGLES PITCH_BELOW_RIM_CLIP=ANGLES_345Deg;
	const ANGLES PITCH_ZONE_PITCH=(Angles)(UWord(ANGLES_90Deg)-UWord(ANGLES_25Deg));
	const ANGLES HEADING_ZONE_HDG_CLIP_LO=ANGLES_160Deg;
	const ANGLES HEADING_ZONE_HDG_CLIP_HI=(Angles)(int(ANGLES_190Deg)+int(ANGLES_10Deg));

	const bool autopadlockenabled=Save_Data.gamedifficulty[GD_AUTOPADLOCKTOG]?true:false;
	const bool padlockonlyifvisible=Save_Data.gamedifficulty[GD_PADLOCKONLYWHENVIS]?true:false;

	if (autopadlockenabled)
	{
		DrawInPadlockB();
		return;
	}

	drawpolypit=TRUE;

	if (DoWeAbortTrack())
	{
#if BOB_LINUX
		if (getenv("BOB_TRACE_PADKEY")) fprintf(stderr, "[padkey] inside padlock aborted (DoWeAbortTrack)\n");
		if (bob_pad_status_on()) bob_pad_say("Padlock lost");
#endif
		trackeditem2=NULL;
		viewnum.viewmode = VM_Inside;
		InitInside();
		OverLay.SetViewVals(0,0,0);
		DrawInside();
	}
	else
	{
		CopyPosition(trackeditem,this);
		UpdatePosWRTEye();

		SLong deltax,deltay,deltaz;

		if (trackeditem2->Status.size==WAYPOINTSIZE)
		{
			Coords3D* tp=::FindDesPos(*trackeditem2);
			deltax=tp->X;
			deltay=tp->Y;
			deltaz=tp->Z;
		}
		else
		{
			deltax=trackeditem2->World.X;
			deltay=trackeditem2->World.Y;
			deltaz=trackeditem2->World.Z;
		}
		deltax-=World.X;
		deltay-=World.Y;
		deltaz-=World.Z;

		{
		SLong viewitemrange;
		ANGLES temp1,temp2;
		Math_Lib.Intercept(deltax,deltay,deltaz,viewitemrange,temp1,temp2);
		OverLay.SetViewVals(viewitemrange,temp1-MobileItemPtr(trackeditem)->hdg,deltay);
		}

		ANGLES intercepthdg,interceptpitch,interceptroll(ANGLES_0Deg);

#if defined(BOB_LINUX)
		if (PadlockExtrap()) PadlockRelIntercept(this, trackeditem, trackeditem2, intercepthdg, interceptpitch); else
#endif
		RelativeIntercept(trackeditem,trackeditem2,intercepthdg,interceptpitch);

		if (interceptpitch>>ANGLES_90Deg && interceptpitch<<PITCH_UNDER_AC)
		{
			if (autopadlockenabled)
			{
				padlockisoutside=true;
				drawpolypit=FALSE;
				DrawOutPadlock();
				targetintercepthdg=
					targetinterceptpitch=ANGLES_0Deg;
				return;
			}
			else if (padlockonlyifvisible)
			{
#if BOB_LINUX
				if (getenv("BOB_TRACE_PADKEY")) fprintf(stderr, "[padkey] inside padlock dropped: target below the aircraft (rel hdg %d pitch %d)\n", int(UWord(intercepthdg)), int(UWord(interceptpitch)));
				if (bob_pad_status_on()) bob_pad_say("Padlock lost: out of sight below the aircraft");
#endif
				trackeditem2=NULL;
				viewnum.viewmode=VM_Inside;
				InitInside();
				targetintercepthdg=
					targetinterceptpitch=ANGLES_0Deg;
				return;
			}
		}

		if (interceptpitch>>ANGLES_90Deg && interceptpitch<<PITCH_BELOW_RIM_CLIP)
			interceptpitch=PITCH_BELOW_RIM_CLIP;

		bool isincentralarea;
		if (intercepthdg<<ANGLES_270Deg && intercepthdg>>ANGLES_90Deg)
			isincentralarea=(interceptpitch>>PITCH_ZONE_PITCH && interceptpitch<<ANGLES_90Deg)?true:false;
		else 
			isincentralarea=false;

		if (isincentralarea)
		{
			ANGLES newhdg,newpitch;

			newhdg=ANGLES_0Deg;
			SWord sh,ch;
			Math_Lib.high_sin_cos(intercepthdg,sh,ch);
			newpitch=(Angles)(ANGLES_90Deg - ((ANGLES_90Deg - interceptpitch)*ch)/ANGLES_FRACT);

			intercepthdg=newhdg;
			interceptpitch=newpitch;
		}
		else
		{
			if (intercepthdg>>ANGLES_180Deg && intercepthdg<<HEADING_ZONE_HDG_CLIP_HI)
				intercepthdg=HEADING_ZONE_HDG_CLIP_HI;
			else if (!(intercepthdg>>ANGLES_180Deg) && intercepthdg>>HEADING_ZONE_HDG_CLIP_LO)
				intercepthdg=HEADING_ZONE_HDG_CLIP_LO;
		}

		SWord	deltaangle,deltaanglesign;
		ANGLES	targethdg=intercepthdg;
		ANGLES	targetpitch=interceptpitch;

		SLong dhdg = SLong(SWord(targethdg)) - SLong(SWord(targetintercepthdg));

		if(dhdg >= 0)	
			deltaanglesign = 1;
		else
		{
			deltaanglesign = -1;
			dhdg = -dhdg;
		}

		ULong maxdelta = frameTimeMSecs * rotate_rate;

		if(dhdg > ANGLES_90Deg)
			maxdelta *= 2;	

		if(dhdg > maxdelta)
			dhdg = maxdelta;					
												
		targethdg = (Angles)(targetintercepthdg + deltaanglesign * dhdg);

		deltaangle=targetpitch-targetinterceptpitch;
		if (deltaangle>=0)
			deltaanglesign=1;
		else
		{
			deltaanglesign=-1;
			deltaangle=-deltaangle;
		}

		maxdelta = frameTimeMSecs * rotate_rate;

		if(deltaangle > maxdelta)
			deltaangle = maxdelta;					

		targetpitch=(Angles)(targetinterceptpitch+deltaanglesign*deltaangle);

		intercepthdg=targetintercepthdg=targethdg;
		interceptpitch=targetinterceptpitch=targetpitch;

		ANGLES trackeditemhdg, trackeditempitch, trackeditemroll;
		GetPolyPitAngles(trackeditemhdg, trackeditempitch, trackeditemroll);

#if defined(BOB_LINUX)
		if (PadlockExtrap())
			_matrix.TransformAngles(trackeditemhdg, trackeditempitch, trackeditemroll, intercepthdg, interceptpitch, interceptroll);
		else
#endif
		_matrix.TransformAngles(((MobileItemPtr )trackeditem)->hdg,
								((MobileItemPtr )trackeditem)->pitch,
								((MobileItemPtr )trackeditem)->roll,
								intercepthdg,
								interceptpitch,
								interceptroll);

		reqhdg=(ANGLES)-intercepthdg;
		reqpitch=(ANGLES)-interceptpitch;
		reqroll = (ANGLES)-trackeditemroll;

		ViewCutType	oldviewcuttype=viewnum.viewcuttype;
		viewnum.viewcuttype=Instant;
		UpdateGlobalHPR();
		viewnum.viewcuttype=oldviewcuttype;
	}
}
#if defined(BOB_LINUX)
extern int bob_cloud_hides(const Coords3D& a, const Coords3D& b);
#endif
void ViewPoint::DrawInPadlockB()
{
	#define	HICOLORANGLE	ANGLES_15Deg

	SLong	deltax, deltay, deltaz;

	ANGLES	hdgint, pitchint, rollint;

	ANGLES	relhdg, relpitch;

	ANGLES	intercepthdg, interceptpitch, interceptroll;

	ANGLES	usehdg, usepitch, useroll;

	ANGLES	targethdg, targetpitch;

	ANGLES 	temp1,temp2;

	ViewCutType	oldviewcuttype;
	
	Bool	pitchvisible,hdgvisible,special;
	
	Bool	targetisvisible;

	drawpolypit = TRUE;

	if	(!DoWeAbortTrack())
	{
		CopyPosition(trackeditem,this);
		UpdatePosWRTEye();

		if (trackeditem2->Status.size==WAYPOINTSIZE)
		{
			Coords3D*	tp=::FindDesPos(*trackeditem2);
			deltax = tp->X - this->World.X;
			deltay = tp->Y - this->World.Y;
			deltaz = tp->Z - this->World.Z;
		}
		else
		{
			deltax = trackeditem2->World.X - this->World.X;
			deltay = trackeditem2->World.Y - this->World.Y;
			deltaz = trackeditem2->World.Z - this->World.Z;
		}

#if defined(BOB_LINUX)
		if (PadlockExtrap()) PadlockRelIntercept(this, trackeditem, trackeditem2, intercepthdg, interceptpitch); else
#endif
		RelativeIntercept(trackeditem,trackeditem2,intercepthdg,interceptpitch);
		interceptroll = ANGLES_0Deg;

		temp1=intercepthdg;
		temp2=interceptpitch;

		hdgint = ((MobileItemPtr )trackeditem)->hdg;
		pitchint = ((MobileItemPtr )trackeditem)->pitch;
		rollint = ((MobileItemPtr )trackeditem)->roll;
#if defined(BOB_LINUX)
		if (PadlockExtrap()) { ANGLES pr; GetPolyPitAngles(hdgint, pitchint, pr); rollint = pr; }
#endif

		relpitch = interceptpitch;
		relhdg = intercepthdg;

		UWord	rhdg,rpitch;
		UWord	hdg_lo,hdg_hi;
		UWord	pitch_lo,pitch_hi;
		UWord	pitch_hi_clip;
		UWord	hdg_special_lo,hdg_special_hi;

		rhdg = (UWord)relhdg;
		rpitch = (UWord)relpitch;

		hdg_special_lo=UWord(ANGLES_180Deg)-UWord(ANGLES_10Deg);
		hdg_special_hi=UWord(ANGLES_180Deg)+UWord(ANGLES_10Deg);

		if (bPadlockOut==FALSE)
		{
			if (Save_Data.gamedifficulty[GD_AUTOPADLOCKTOG])
			{
				hdg_hi = dhdgstrt;
				hdg_lo = dhdgend;
			}
			else
			{
				hdg_hi = (UWord)ANGLES_170Deg;
				hdg_lo = (UWord)ANGLES_180Deg+(UWord)ANGLES_10Deg;
			}

			pitch_lo = dpitchstrt;
			pitch_hi = dpitchend;
		}
		else
		{
			hdg_hi = (UWord)ANGLES_30Deg;
			hdg_lo = (UWord)ANGLES_330Deg;

			pitch_lo = (UWord)ANGLES_30Deg;
			pitch_hi = (UWord)ANGLES_330Deg;
		}

		pitch_hi_clip = (UWord)ANGLES_350Deg;

		targetisvisible = FALSE;
		pitchvisible = FALSE;
		hdgvisible = FALSE;
		special=FALSE;

		if (rhdg>=hdg_special_lo && rhdg<=hdg_special_hi)
		{
			special=hdgvisible=TRUE;
			rhdg+=ANGLES_180Deg;
			bool checked=false;
			if (rpitch>0x8000)
			{
				checked=true;
				pitchvisible=FALSE;
			}
			rpitch+=ANGLES_90Deg;
			pitch_lo=ANGLES_90Deg;

			if (!checked)
			{
				if (rpitch<=pitch_lo || rpitch>=pitch_hi)	pitchvisible=TRUE;
				if (!(rpitch<=pitch_lo || rpitch>=pitch_hi_clip))
				{
					if (rpitch<UWord(ANGLES_180Deg))	rpitch=pitch_lo;
					else								rpitch=pitch_hi_clip;
				}
			}
		}
		else
		{

			if (rhdg<=hdg_hi || rhdg>=hdg_lo)	hdgvisible=TRUE;
			else if (rhdg<UWord(ANGLES_180Deg))	rhdg=hdg_hi;
			else								rhdg=hdg_lo;

			if (rpitch<=pitch_lo || rpitch>=pitch_hi)	pitchvisible=TRUE;
			if (!(rpitch<=pitch_lo || rpitch>=pitch_hi_clip))
			{
				if (rpitch<UWord(ANGLES_180Deg))	rpitch=pitch_lo;
				else								rpitch=pitch_hi_clip;
			}
		}


		if (bPadlockOut==TRUE)
		{
			if (pitchvisible && hdgvisible)	targetisvisible = TRUE;
		}
		else
		{
			if (!special)
			{
				if (pitchvisible || hdgvisible)	targetisvisible = TRUE;
			}
			else
			{
				if (pitchvisible && hdgvisible)	targetisvisible = TRUE;
			}
		}

		relpitch = (Angles)rpitch;
		relhdg = (Angles)rhdg;

		targetpitch = interceptpitch = relpitch;
		targethdg = intercepthdg = relhdg;

		_matrix.TransformAngles(hdgint,pitchint,rollint,
								intercepthdg,interceptpitch,interceptroll);

#if defined(BOB_LINUX)
		int cloudlayer = 0;
		if (trackeditem2->Status.size!=WAYPOINTSIZE)
			cloudlayer = bob_cloud_hides(trackeditem->World, trackeditem2->World);
		const bool cloudhid = cloudlayer && Save_Data.detail_3d[DETAIL3D_PADLOCKCLOUD] && !getenv("BOB_NO_PADLOCK_CLOUD");
		if (getenv("BOB_TRACE_PADCLOUD"))
		{
			static time_t lastsec = 0; const time_t nowsec = time(0);
			static int lasthid = -1;
			if (nowsec != lastsec || lasthid != (cloudhid ? 1 : 0))
			{	lastsec = nowsec; lasthid = cloudhid ? 1 : 0;
				const double rx = double(trackeditem2->World.X-trackeditem->World.X), ry = double(trackeditem2->World.Y-trackeditem->World.Y), rz = double(trackeditem2->World.Z-trackeditem->World.Z);
				fprintf(stderr,"[padcloud] t=%ld range=%.0fm eyeY=%.0fm tgtY=%.0fm cloud=%s(layer %d) opt=%d cone=%d state=%s\n",(long)nowsec,sqrt(rx*rx+ry*ry+rz*rz)/100.0,
					trackeditem->World.Y/100.0,trackeditem2->World.Y/100.0,cloudlayer?"yes":"no",cloudlayer,Save_Data.detail_3d[DETAIL3D_PADLOCKCLOUD]?1:0,Save_Data.gamedifficulty[GD_PADLOCKONLYWHENVIS]?1:0,cloudhid?"DROPPED":"kept");
				fflush(stderr);
			}
		}
#endif
#if defined(BOB_LINUX)
		const bool bobNotAC = trackeditem2->Status.size != AIRSTRUCSIZE;
		const bool bobPadGrace = bobNotAC && (bob_pad_grace() || (targetisvisible && !getenv("BOB_PADLOCK_NO_GRACE")));
		if ((Save_Data.gamedifficulty[GD_PADLOCKONLYWHENVIS] && WhichWay(trackeditem2)!=0 && !bob_pad_cockpit_sees(trackeditem, trackeditem2) && !bobPadGrace) || cloudhid)
#else
		if (Save_Data.gamedifficulty[GD_PADLOCKONLYWHENVIS] && WhichWay(trackeditem2)!=0)
#endif
		{
#if defined(BOB_LINUX)
			if (getenv("BOB_TRACE_PADKEY")) fprintf(stderr, "[padkey] padlock dropped: %s (cone %d, head reaches %d, rel hdg %d pitch %d, view hdg %d pitch %d, range %.0f m, %.2f s after the key)\n",
				cloudhid ? "hidden in cloud" : "out of sight", int(WhichWay(trackeditem2)), int(targetisvisible ? 1 : 0), int(SWord(relhdg)), int(SWord(relpitch)),
				int(SWord(hdg)), int(SWord(pitch)), sqrt(double(trackeditem->Distance3DSquared(&trackeditem2->World))) * 0.01, bob_pad_now() - g_bobPadKeyAt);
			if (bob_pad_status_on()) bob_pad_say(cloudhid ? "Padlock lost: in cloud" : "Padlock lost: out of sight");
#endif
			trackeditem2=NULL;
			viewnum.viewmode = VM_Inside;
			InitInside();
			lastthdg = lasttpitch = ANGLES_0Deg;
		}
		else
		{
			viewislocked = FALSE;

			if (Save_Data.gamedifficulty[GD_AUTOPADLOCKTOG])
			{
				if (targetisvisible==FALSE)
				{
					bPadlockOut = TRUE;
					drawpolypit = FALSE;
					DrawOutPadlock();
					return;
				}
				else
				{
					if (bPadlockOut==TRUE)	bAllowInstantUpdate=TRUE;

					bPadlockOut = FALSE;
				}
			}

#if defined(BOB_LINUX)
			if (cloudhid) { targethdg = lastthdg; targetpitch = lasttpitch; }
#endif
			if (viewnum.viewcuttype!=Instant && viewislocked==FALSE && bAllowInstantUpdate==FALSE)
			{
				SWord	deltaangle,deltaanglesign;

				deltaangle = targethdg - lastthdg;

				if (deltaangle>=0)
					deltaanglesign=1;
				else
				{
					deltaanglesign=-1; deltaangle=-deltaangle;
				}

				if (deltaangle>viewcodeframetime)
					deltaangle = 2 + ((deltaangle*viewcodeframetime)/250);

				targethdg = (Angles)(lastthdg + deltaanglesign*deltaangle);

				deltaangle = targetpitch - lasttpitch;

				if (deltaangle>=0)
					deltaanglesign=1;
				else
				{
					deltaanglesign=-1; deltaangle=-deltaangle;
				}

				if (deltaangle>viewcodeframetime)
					deltaangle = 2 + ((deltaangle*viewcodeframetime)/250);

				targetpitch = (Angles)(lasttpitch + deltaanglesign*deltaangle);
			}

			lastthdg=targethdg;
			lasttpitch=targetpitch;

			intercepthdg = targethdg;
			interceptpitch = targetpitch;
			interceptroll = ANGLES_0Deg;

			hdgint = ((MobileItemPtr )trackeditem)->hdg;
			pitchint = ((MobileItemPtr )trackeditem)->pitch;
			rollint = ((MobileItemPtr )trackeditem)->roll;
#if defined(BOB_LINUX)
			if (PadlockExtrap()) { ANGLES pr; GetPolyPitAngles(hdgint, pitchint, pr); rollint = pr; }
#endif

			_matrix.TransformAngles(hdgint,pitchint,rollint,
									intercepthdg,interceptpitch,interceptroll);

			usehdg = intercepthdg;
			usepitch = interceptpitch;
			useroll = interceptroll;

			ANGLES trackeditemhdg, trackeditempitch, trackeditemroll;
			GetPolyPitAngles(trackeditemhdg, trackeditempitch, trackeditemroll);

			this->reqhdg = (ANGLES)-usehdg;
			this->reqpitch = (ANGLES)-usepitch;
			this->reqroll = (ANGLES)-trackeditemroll;

			oldviewcuttype=viewnum.viewcuttype;
			viewnum.viewcuttype=Instant;

			UpdateGlobalHPR();

			viewnum.viewcuttype=oldviewcuttype;
		}

		if (trackeditem2!=NULL && trackeditem!=NULL)
		{
			SLong	dx=trackeditem2->World.X-trackeditem->World.X,
					dy=trackeditem2->World.Y-trackeditem->World.Y,
					dz=trackeditem2->World.Z-trackeditem->World.Z;

			if (trackeditem2->Status.size==WAYPOINTSIZE)
			{
				Coords3D*	tp=::FindDesPos(*trackeditem2);
				dx = tp->X - trackeditem->World.X;
				dy = tp->Y - trackeditem->World.Y;
				dz = tp->Z - trackeditem->World.Z;
			}
			Math_Lib.Intercept(dx,dy,dz,viewitemrange,temp1,temp2);
			OverLay.SetViewVals(viewitemrange,temp1-MobileItemPtr(trackeditem)->hdg,dy);
		}
		else
			OverLay.SetViewVals(0,0,0);
	}
	else
	{
		viewnum.viewmode = VM_Inside;
		InitInside();
		DrawInside();
		OverLay.SetViewVals(0,0,0);
	}
}

UByte ViewPoint::WhichWay(itemptr targetitemp)
{
	UByte	retval;

	const SWord	phdg 	= (SWord )ANGLES_35Deg;
	const SWord	nhdg 	= ANGLES_0Deg-(SWord )ANGLES_35Deg;
	const SWord ppitch	= (SWord )ANGLES_30Deg;
	const SWord npitch	= ANGLES_0Deg-(SWord )ANGLES_30Deg;

	MATRIX		tmat;
	MATRIX_PTR	tmatp = &tmat;

	_matrix.generate(this->hdg,this->pitch,this->roll,tmatp);

	SLong	dx,dy,dz;

	dx = trackeditem2->World.X - this->World.X;
	dy = trackeditem2->World.Y - this->World.Y;
	dz = trackeditem2->World.Z - this->World.Z;

	(void )_matrix.transform(tmatp,dx,dy,dz);

	SWord	hdgi,pitchi;

	SLong	range;

	Math_Lib.Intercept(dx,-dy,dz,range,hdgi,pitchi);

	if (hdgi>phdg)
	{
		if (pitchi>ppitch)
			retval=4;
		else
		{
			if (pitchi<npitch)
				retval=2;
			else
				retval=3;
		}
	}
	else
	{
		if (hdgi<nhdg)
		{
			if (pitchi>ppitch)
				retval=6;
			else
			{
				if (pitchi<npitch)
					retval=8;
				else
					retval=7;
			}
		}
		else
		{
			if (pitchi>ppitch)
				retval=5;
			else
			{
				if (pitchi<npitch)
					retval=1;
				else
					retval=0;
			}
		}
	}

	return (retval);
}

void ViewPoint::RelativeIntercept(itemptr srcp,itemptr trgp,
									ANGLES& inthdg,ANGLES& intptch)
{
	MobileItemPtr	msrcp,mtrgp;
	FPMATRIX			tmat;
	FPMATRIX_PTR		tmatp = &tmat;

	msrcp = (MobileItemPtr )srcp;
	mtrgp = (MobileItemPtr )trgp;

	_matrix.generate(ANGLES_0Deg-(msrcp->hdg),ANGLES_0Deg-(msrcp->pitch),ANGLES_0Deg-(msrcp->roll),tmatp);

	IFShare	dx,dy,dz;

	dx.i = (mtrgp->World.X - msrcp->World.X);
	dy.i = (mtrgp->World.Y - msrcp->World.Y);
	dz.i = (mtrgp->World.Z - msrcp->World.Z);

	_matrix.transform(tmatp,dx,dy,dz);

	dx.i=dx.f;
	dy.i=dy.f;
	dz.i=dz.f;

	ANGLES	hdgi,pitchi;

	SLong	range;

	Math_Lib.Intercept(dx.i,dy.i,dz.i,range,hdgi,pitchi);

	inthdg = hdgi;
	intptch = pitchi;
}

void ViewPoint::DrawTrack()
{
#if BOB_LINUX
	if (!trackeditem) return;
#endif
 	CopyPositionHP(trackeditem,this);
	this->reqhdg = -this->reqhdg;
	this->reqpitch = -this->reqpitch;
	this->reqroll = -this->reqroll;
	UpdateGlobalViewRec();
	AddViewRec();
	UpdateGlobalHPR();
	AddZoom();
	AddCameraWobble();
}

void ViewPoint::DrawRovingCamera()
{

	UWord frameT=(21*RealDrawFrameTime())/10;

	if (Key_Tests.KeyPress3d(ROTRESET))
	{
	 	rovingData.rovingH=ANGLES_0Deg;
		rovingData.rovingP=ANGLES_0Deg;
		rovingData.rovingT=0;
	}
	if (Key_Tests.KeyHeld3d(ROTDOWN) ||
		Key_Tests.KeyHeld3d(ROTDNLEFT) ||
		Key_Tests.KeyHeld3d(ROTDNRIGHT))
	 	rovingData.rovingP+=Angles(frameT);

	if (Key_Tests.KeyHeld3d(ROTUP) ||
		Key_Tests.KeyHeld3d(ROTUPLEFT) ||
		Key_Tests.KeyHeld3d(ROTUPRIGHT))
	 	rovingData.rovingP-=Angles(frameT);

	if (Key_Tests.KeyHeld3d(ROTLEFT) ||
		Key_Tests.KeyHeld3d(ROTUPLEFT) ||
		Key_Tests.KeyHeld3d(ROTDNLEFT))
	 	rovingData.rovingH-=Angles(frameT);

	if (Key_Tests.KeyHeld3d(ROTRIGHT) ||
		Key_Tests.KeyHeld3d(ROTUPRIGHT) ||
		Key_Tests.KeyHeld3d(ROTDNRIGHT))
#if BOB_LINUX
		PORT_ENUM_ADD(rovingData.rovingH, getenv("BOB_NO_BDG_RCAM") ? -Angles(frameT) : Angles(frameT));
#else
	 	rovingData.rovingH-=Angles(frameT);
#endif

	if (Key_Tests.KeyPress3d(ZOOMIN))
	{
	 	rovingData.rovingT++;
		if (rovingData.rovingT>8)
			rovingData.rovingT=8;
	}
#if BOB_LINUX
	if (!getenv("BOB_NO_BDG_RCAM"))
	{
		if (Key_Tests.KeyPress3d((KeyVal3D)(283*2)) && rovingData.rovingT < 12) rovingData.rovingT++;
		if (Key_Tests.KeyPress3d((KeyVal3D)(284*2)) && rovingData.rovingT > -8) rovingData.rovingT--;
		if (Key_Tests.KeyPress3d((KeyVal3D)(285*2)))
		{
			rovingData.rovingH = ANGLES_0Deg; rovingData.rovingP = ANGLES_0Deg; rovingData.rovingT = 0;
		}
		if (getenv("BOB_TRACE_RCAM")) { static int n = 0; if ((n++ % 60) == 0)
			fprintf(stderr, "[rcam] hdg=%d pitch=%d speedstep=%d pos=(%d,%d,%d)\n", (int)(UWord)rovingData.rovingH,
			        (int)(SWord)rovingData.rovingP, (int)rovingData.rovingT, (int)rovingData.World.X,
			        (int)rovingData.World.Y, (int)rovingData.World.Z); }
	}
#endif
	if (Key_Tests.KeyPress3d(ZOOMOUT))
	{
	 	rovingData.rovingT--;
		if (rovingData.rovingT<-8)
			rovingData.rovingT=-8;
	}
	SLong delta=((1<<rovingData.rovingT)*1000)/RealDrawFrameTime();
	if (delta)
	{
		SWord sin_h,cos_h;
		SWord sin_p,cos_p;
		Math_Lib.high_sin_cos(rovingData.rovingP,sin_p,cos_p);
		Math_Lib.high_sin_cos(rovingData.rovingH,sin_h,cos_h);
		SLong deltax,deltay,deltaz;
		deltay=(delta*sin_p)/ANGLES_FRACT;
		deltax=(delta*cos_p)/ANGLES_FRACT;
		deltaz=(deltax*cos_h)/ANGLES_FRACT;
		deltax=(deltax*sin_h)/ANGLES_FRACT;
		rovingData.World.X+=deltax;
		rovingData.World.Y+=deltay;
		rovingData.World.Z+=deltaz;
	}
	this->World=rovingData.World;
	this->hdg=rovingData.rovingH;
	this->pitch=rovingData.rovingP;
	this->roll=ANGLES_0Deg;
}

void ViewPoint::DrawOutside()
{
	CopyPosition(trackeditem,this);
	UpdateGlobalViewRec();
	AddViewRec();
	UpdateGlobalHPR();
	AddZoom();
}

void ViewPoint::DrawOutPadlock()
{
	if (deathview && currentviewrec==parachuterec)
		ResetZoomRotate((ZmRtFlags )NULL);

	if (!DoWeAbortTrack())
	{
		ANGLES	deltahdg,deltapitch;
		int	range;

		GetHPIntercept(trackeditem,trackeditem2,deltahdg,deltapitch,range);
		CopyPosition(trackeditem,this);
		if (range<METRES05)
		{
			this->reqhdg	= -MobileItemPtr(*trackeditem)->hdg;
			this->reqpitch	= -MobileItemPtr(*trackeditem)->pitch;
		}
		else
		{
			this->reqhdg	= -deltahdg;
			this->reqpitch	= -deltapitch;
		}

		SWord	old_jhead, old_jpitch, old_jroll;
		SWord	old_eyehdg, old_eyepitch;

		old_jhead = jhead;
		old_jpitch = jpitch;
		old_jroll = jroll;
		old_eyehdg = eyeHeading;
		old_eyepitch = eyePitch;
		if (SHAPE.UsingRearGunner())
		{
			jhead = jpitch = jroll = 0;
			eyeHeading = 0;
			eyePitch = 0;
		}

		UpdateGlobalViewRec();
		AddViewRec();
		UpdateGlobalHPR();
		AddZoom();

		jhead = old_jhead;
		jpitch = old_jpitch;
		jroll = old_jroll;
		eyeHeading = old_eyehdg;
		eyePitch = old_eyepitch;

		if (trackeditem2!=NULL && trackeditem!=NULL)
		{
			ANGLES temp1,temp2;
			SLong	dx=trackeditem2->World.X-trackeditem->World.X,
					dy=trackeditem2->World.Y-trackeditem->World.Y,
					dz=trackeditem2->World.Z-trackeditem->World.Z;

			if (trackeditem2->Status.size==WAYPOINTSIZE)
			{
				Coords3D*	tp=::FindDesPos(*trackeditem2);
				dx = tp->X - trackeditem->World.X;
				dy = tp->Y - trackeditem->World.Y;
				dz = tp->Z - trackeditem->World.Z;
			}
			Math_Lib.Intercept(dx,dy,dz,viewitemrange,temp1,temp2);
			OverLay.SetViewVals(viewitemrange,temp1-MobileItemPtr(trackeditem)->hdg,dy);
		}
		else OverLay.SetViewVals(0,0,0);
	}
	else
	{
		viewnum.viewmode = VM_Track;
		InitTrack();
		OverLay.SetViewVals(0,0,0);
		DrawTrack();
	}
}

#if !defined(NDEBUG) || defined(BOB_LINUX)
void ViewPoint::DrawOutRevPadlock()
{
	if(DoWeAbortTrack())
	{
		viewnum.viewmode = VM_Track;
		InitTrack();
		DrawTrack();
	}
	else
	{
		itemptr	temp;

		temp = trackeditem;
		trackeditem = trackeditem2;
		trackeditem2 = temp;

		ANGLES	deltahdg,deltapitch;
		int	range;

		GetHPIntercept(trackeditem,trackeditem2,deltahdg,deltapitch,range);
		CopyPosition(trackeditem,this);
		if (range<METRES10)
		{
			this->reqhdg	= -MobileItemPtr(*trackeditem)->hdg;
			this->reqpitch	= -MobileItemPtr(*trackeditem)->pitch;
		}
		else
		{
			this->reqhdg	= -deltahdg;
			this->reqpitch	= -deltapitch;
		}
		this->reqhdg = -deltahdg;
		this->reqpitch = -deltapitch;

		temp = trackeditem;
		trackeditem = trackeditem2;
		trackeditem2 = temp;

		UpdateGlobalViewRec();
		AddViewRec();
		UpdateGlobalHPR();
		AddZoom();
	}
}
#endif

void ViewPoint::DrawChase()
{
	if (flybytimeleft!=0)
	{
		SWord ft=RealDrawFrameTime();
		SLong cur=currentviewrec->range;
		SLong toGo=((cur-currentviewrec->reset_range)*ft)/flybytimeleft;
		if (toGo<ft) toGo=ft;
		cur-=toGo;
		if (cur<SLong(currentviewrec->reset_range)) cur=currentviewrec->reset_range;
		currentviewrec->range=cur;

		cur=SLong(SWord(currentviewrec->hdg));
		toGo=((cur-SLong(SWord(currentviewrec->reset_hdg)))*ft)/flybytimeleft;
		if (toGo<0 && toGo>-ft) toGo=-ft;
		if (toGo>0 && toGo<ft) toGo=ft;
		cur-=toGo;
		currentviewrec->hdg=(Angles)UWord(cur);

		cur=SLong(SWord(currentviewrec->pitch));
		toGo=((cur-SLong(SWord(currentviewrec->reset_pitch)))*ft)/flybytimeleft;
		if (toGo<0 && toGo>-ft) toGo=-ft;
		if (toGo>0 && toGo<ft) toGo=ft;
		cur-=toGo;
		currentviewrec->pitch=(Angles)UWord(cur);

		flybytimeleft-=ft;
		if (flybytimeleft<0) flybytimeleft=0;
	}
	CopyPositionHPRVel(trackeditem,this);
	this->reqhdg = -this->reqhdg;
	this->reqpitch = -this->reqpitch;
	this->reqroll = -this->reqroll;
	UpdateGlobalViewRec();
	AddViewRec();
	UpdateGlobalHPR();
	AddZoom();
	AddCameraWobble();
}

void ViewPoint::DrawFlyBy()
{
	ANGLES tester=Math_Lib.HighArcTan(3,4);

	ViewRec bupViewRec=*currentviewrec;
	viewnum.viewcuttype=Instant;
	DrawTrack();
	*currentviewrec=bupViewRec;
	SWord ft=RealDrawFrameTime();
	flybytimeleft-=ft;
	if (flybytimeleft<=0)
	{
		flybytimeleft=0;
		trackeditem2 = (itemptr )NULL;
		viewnum.viewmode = VM_Chase;
		flybytimeleft=FlyByToChaseSwitchTime;
		InitChase();
	}
	else
	{
		SLong distToGo=((MaxFlybyZoom-currentviewrec->reset_range)*ft)/flybytimeleft;
		currentviewrec->reset_range+=distToGo;
		if (currentviewrec->reset_range>MaxFlybyZoom)
			currentviewrec->reset_range=MaxFlybyZoom;

		double dist=double(currentviewrec->reset_range)*double(currentviewrec->reset_range)+
					double(MinFlybyZoom)*double(MinFlybyZoom);
		dist=sqrt(dist);
		currentviewrec->range=SLong(dist);
		currentviewrec->hdg=Math_Lib.HighArcTan(MinFlybyZoom,currentviewrec->reset_range);

		if (	(flybytimeleft<((FlyByDuration*3)>>2))
			&&	(playingflyby == false)					)
		{
			if (trackeditem->Status.size == AIRSTRUCSIZE)
			{
				playingflyby = true;
				AirStrucPtr	ac = (AirStrucPtr) trackeditem;
				FileNum	slowSound;

				if (ac->classtype->aerobaticfactor == AEROBATIC_LOW)
					slowSound = FIL_SFX_FLYBY_SLOW_BOMBER;
				else
				{
					if (ac->nationality == NAT_RAF)
						slowSound = FIL_SFX_FLYBY_SLOW_RAF;
					else
						slowSound = FIL_SFX_FLYBY_SLOW_LUF;
				}

				_Miles.PlayDelayed(slowSound,ac,_Miles.GetEngineVol());
			}
		}
	}
}

void ViewPoint::InvalidDraw()
{
 	_Error.EmitSysErr(__FILE__"Invalid view draw routine");
}

void ViewPoint::ImpactToggle()
{

	if (viewnum.viewspec & VS_Impact)
	{
		OverLay.TriggerMessage(COverlay::IMPACTOFFMESS);
		viewnum.viewspec = VS_Null;
		return;
	}
	else if (Manual_Pilot.ControlledAC2 &&
			!Manual_Pilot.ControlledAC2->Status.deadtime &&
			!Manual_Pilot.ControlledAC2->weap.Ejected)
	{
		OverLay.TriggerMessage(COverlay::IMPACTONMESS);
		viewnum.viewspec |= VS_Impact;
	}
}

void ViewPoint::HandleZoom(ZmRtFlags flags)
{
	SLong	viewrangestep;
#if BOB_LINUX
	if (getenv("BOB_TRACE_ZOOM")) {
		static int n = 0;
		if (n++ < 24) {
			fprintf(stderr, "[zoom] HandleZoom flags=0x%x range=%ld min=%ld max=%ld\n",
			        (unsigned)flags, (long)(currentviewrec ? currentviewrec->range : -1),
			        (long)modViewRangeMin, (long)viewrangemax);
			fflush(stderr);
		}
	}
#endif

	viewrangestep = frameTimeMSecs * 8;
	if(flags&ZR_BIG)	
		viewrangestep *= 4;

	if (deathspeed)
		viewrangestep /= deathspeed;

	if (Three_Dee.shapecheat)
	{
		if(flags & ZR_ZoomIn)
			currentviewrec->range += 1000;

		if(flags & ZR_ZoomOut)
			currentviewrec->range -= 1000;
	}
	else
	{
		if(flags & ZR_ZoomIn)
			currentviewrec->range += viewrangestep;

		if(flags & ZR_ZoomOut)
			currentviewrec->range -= viewrangestep;
	}
	if(currentviewrec->range > viewrangemax)
		currentviewrec->range = viewrangemax;
	else
		if(currentviewrec->range < modViewRangeMin)
			currentviewrec->range = modViewRangeMin;
}

void ViewPoint::StopZoom()
{
 	currentviewrec->range = globalviewrec->range;
}

void ViewPoint::StopRotate()
{
}

void ViewPoint::HandleFixedView(QuickView quickviewflag)
{
	View_RecP nextViewRec;

	static View_Rec VRNorthEast(0x0100,ANGLES_45Deg,ANGLES_0Deg,ANGLES_0Deg,0x0100,ANGLES_45Deg,ANGLES_0Deg,ANGLES_0Deg);
	static View_Rec	VREast(0x0100,ANGLES_90Deg,ANGLES_0Deg,ANGLES_0Deg,0x0100,ANGLES_90Deg,ANGLES_0Deg,ANGLES_0Deg);
	static View_Rec	VRSouthEast(0x0100,ANGLES_135Deg,ANGLES_0Deg,ANGLES_0Deg,0x0100,ANGLES_135Deg,ANGLES_0Deg,ANGLES_0Deg);
	static View_Rec	VRSouth(0x0100,ANGLES_180Deg,ANGLES_0Deg,ANGLES_0Deg,0x0100,ANGLES_180Deg,ANGLES_0Deg,ANGLES_0Deg);
	static View_Rec	VRSouthWest(0x0100,ANGLES_225Deg,ANGLES_0Deg,ANGLES_0Deg,0x0100,ANGLES_225Deg,ANGLES_0Deg,ANGLES_0Deg);
	static View_Rec	VRWest(0x0100,ANGLES_270Deg,ANGLES_0Deg,ANGLES_0Deg,0x0100,ANGLES_270Deg,ANGLES_0Deg,ANGLES_0Deg);
	static View_Rec	VRNorthWest(0x0100,ANGLES_315Deg,ANGLES_0Deg,ANGLES_0Deg,0x0100,ANGLES_315Deg,ANGLES_0Deg,ANGLES_0Deg);
	static View_Rec	VRNorth(0x0100,ANGLES_0Deg,ANGLES_0Deg,ANGLES_0Deg,0x0100,ANGLES_0Deg,ANGLES_0Deg,ANGLES_0Deg);
	static View_Rec	VRUp(0x0100,ANGLES_0Deg,ANGLES_90Deg,ANGLES_0Deg,0x0100,ANGLES_0Deg,ANGLES_90Deg,ANGLES_0Deg);

	if (viewdrawrtn!=&ViewPoint::DrawFixed)	InitPiloted();

	if (quickviewflag==QV_UpDownTog)
	{
		if (fixedviewrec==NULL)	return;

		if (fixedviewrec->pitch==ANGLES_0Deg)
		{
			VRNorthEast.pitch	= VRNorthEast.reset_pitch+ANGLES_45Deg;
			VREast.pitch		= VREast.reset_pitch+ANGLES_45Deg;
			VRSouthEast.pitch	= VRSouthEast.reset_pitch+ANGLES_45Deg;
			VRSouth.pitch		= VRSouth.reset_pitch+ANGLES_45Deg;
			VRSouthWest.pitch	= VRSouthWest.reset_pitch+ANGLES_45Deg;
			VRWest.pitch		= VRWest.reset_pitch+ANGLES_45Deg;
			VRNorthWest.pitch	= VRNorthWest.reset_pitch+ANGLES_45Deg;
			VRNorth.pitch		= VRNorth.reset_pitch+ANGLES_45Deg;
		}
		else
		{
			VRNorthEast.pitch	= VRNorthEast.reset_pitch;
			VREast.pitch		= VREast.reset_pitch;
			VRSouthEast.pitch	= VRSouthEast.reset_pitch;
			VRSouth.pitch		= VRSouth.reset_pitch;
			VRSouthWest.pitch	= VRSouthWest.reset_pitch;
			VRWest.pitch		= VRWest.reset_pitch;
			VRNorthWest.pitch	= VRNorthWest.reset_pitch;
			VRNorth.pitch		= VRNorth.reset_pitch;
		}
		return;
	}
	else if (quickviewflag==QV_PanRight)
	{
		if (fixedviewrec==NULL)
			nextViewRec=&VRNorth;
		else
		{
			if 		(fixedviewrec==&VRNorthEast)	nextViewRec=&VREast;
			else if (fixedviewrec==&VREast)			nextViewRec=&VRSouthEast;
			else if (fixedviewrec==&VRSouthEast)	nextViewRec=&VRSouth;
			else if (fixedviewrec==&VRSouth)		nextViewRec=&VRSouthWest;
			else if (fixedviewrec==&VRSouthWest)	nextViewRec=&VRWest;
			else if (fixedviewrec==&VRWest)			nextViewRec=&VRNorthWest;
			else if (fixedviewrec==&VRNorthWest)	nextViewRec=&VRNorth;
			else if (fixedviewrec==&VRNorth)		nextViewRec=&VRNorthEast;
			else return;

			if (fixedviewrec->pitch!=fixedviewrec->reset_pitch)
				nextViewRec->pitch=nextViewRec->reset_pitch+ANGLES_45Deg;

			fixedviewrec=nextViewRec;

			return;
		}
	}
	else if (quickviewflag==QV_PanLeft)
	{
		if (fixedviewrec==NULL)
			nextViewRec=&VRNorth;
		else
		{
			if 		(fixedviewrec==&VRNorthEast)	nextViewRec=&VRNorth;
			else if (fixedviewrec==&VREast)			nextViewRec=&VRNorthEast;
			else if (fixedviewrec==&VRSouthEast)	nextViewRec=&VREast;
			else if (fixedviewrec==&VRSouth)		nextViewRec=&VRSouthEast;
			else if (fixedviewrec==&VRSouthWest)	nextViewRec=&VRSouth;
			else if (fixedviewrec==&VRWest)			nextViewRec=&VRSouthWest;
			else if (fixedviewrec==&VRNorthWest)	nextViewRec=&VRWest;
			else if (fixedviewrec==&VRNorth)		nextViewRec=&VRNorthWest;
			else return;

			if (fixedviewrec->pitch!=fixedviewrec->reset_pitch)
				nextViewRec->pitch=nextViewRec->reset_pitch+ANGLES_45Deg;

			fixedviewrec=nextViewRec;

			return;
		}
	}

	switch (quickviewflag)
	{
		case QV_NorthEast:	nextViewRec=&VRNorthEast;	break;
		case QV_East:		nextViewRec=&VREast;		break;
		case QV_SouthEast:	nextViewRec=&VRSouthEast;	break;
		case QV_South:		nextViewRec=&VRSouth;		break;
		case QV_SouthWest:	nextViewRec=&VRSouthWest;	break;
		case QV_West:		nextViewRec=&VRWest;		break;
		case QV_NorthWest:	nextViewRec=&VRNorthWest;	break;	
		case QV_North:		nextViewRec=&VRNorth;		break;
		case QV_Up:			nextViewRec=&VRUp;			break;
	}

	if (fixedviewrec!=NULL && Save_Data.gamedifficulty[GD_UPTOGGLESTICKS]
		&& quickviewflag!=QV_Up)
	{
		if (fixedviewrec->pitch!=fixedviewrec->reset_pitch)
			nextViewRec->pitch=nextViewRec->reset_pitch+ANGLES_45Deg;
	}

	fixedviewrec=nextViewRec;

	viewdrawrtn=&ViewPoint::DrawFixed;
	drawpolypit=TRUE;
}

void ViewPoint::HandleQuickView(QuickView quickviewflag)
{
	static View_Rec	VRNorthEast(0x0100,ANGLES_45Deg,ANGLES_0Deg,ANGLES_0Deg,0x0100,ANGLES_45Deg,ANGLES_0Deg,ANGLES_0Deg);
	static View_Rec	VREast(0x0100,ANGLES_90Deg,ANGLES_0Deg,ANGLES_0Deg,0x0100,ANGLES_90Deg,ANGLES_0Deg,ANGLES_0Deg);
	static View_Rec	VRSouthEast(0x0100,ANGLES_135Deg,ANGLES_0Deg,ANGLES_0Deg,0x0100,ANGLES_135Deg,ANGLES_0Deg,ANGLES_0Deg);
	static View_Rec	VRSouth(0x0100,ANGLES_180Deg,ANGLES_0Deg,ANGLES_0Deg,0x0100,ANGLES_180Deg,ANGLES_0Deg,ANGLES_0Deg);
	static View_Rec	VRSouthWest(0x0100,ANGLES_225Deg,ANGLES_0Deg,ANGLES_0Deg,0x0100,ANGLES_225Deg,ANGLES_0Deg,ANGLES_0Deg);
	static View_Rec	VRWest(0x0100,ANGLES_270Deg,ANGLES_0Deg,ANGLES_0Deg,0x0100,ANGLES_270Deg,ANGLES_0Deg,ANGLES_0Deg);
	static View_Rec	VRNorthWest(0x0100,ANGLES_315Deg,ANGLES_0Deg,ANGLES_0Deg,0x0100,ANGLES_315Deg,ANGLES_0Deg,ANGLES_0Deg);
	static View_Rec	VRNorth(0x0100,ANGLES_0Deg,ANGLES_0Deg,ANGLES_0Deg,0x0100,ANGLES_0Deg,ANGLES_0Deg,ANGLES_0Deg);

	Bool	shifted = FALSE;

	if (Key_Tests.KeyHeld3d(LOOKUPTOG))	shifted=TRUE;

	if (bupviewdrawrtn==NULL)
	{
		bupviewnum=viewnum;
		viewnum.viewchanged=VC_SuccessfulChange;
		messagetime=FIVESECS100;
	}

	viewnum.viewmode = VM_Inside;

	if (shifted)
	{
		if (quickviewflag>QV_North)
			quickviewflag=(QuickView)(quickviewflag-QV_North);
		else
			quickviewflag=(QuickView)(quickviewflag+QV_North);
	}

	ANGLES	pitchfiddle = ANGLES_0Deg;

	switch (quickviewflag)
	{
		case QV_NorthEast:
			quickviewrec=&VRNorthEast;
			pitchfiddle=ANGLES_0Deg;
		break;
		case QV_East:
			quickviewrec=&VREast;
			pitchfiddle=ANGLES_0Deg;
		break;
		case QV_SouthEast:
			quickviewrec=&VRSouthEast;
			pitchfiddle=ANGLES_0Deg;
		break;
		case QV_South:
			quickviewrec=&VRSouth;
			pitchfiddle=ANGLES_0Deg;
		break;
		case QV_SouthWest:
			quickviewrec=&VRSouthWest;
			pitchfiddle=ANGLES_0Deg;
		break;
		case QV_West:
			quickviewrec=&VRWest;
			pitchfiddle=ANGLES_0Deg;
		break;
		case QV_NorthWest:
			quickviewrec=&VRNorthWest;
			pitchfiddle=ANGLES_0Deg;
		break;
		case QV_North:
			quickviewrec=&VRNorth;
			pitchfiddle=ANGLES_0Deg;
		break;

		case QV_NorthEastUp:
			quickviewrec=&VRNorthEast;
			pitchfiddle=ANGLES_45Deg;
		break;
		case QV_EastUp:
			quickviewrec=&VREast;
			pitchfiddle=ANGLES_45Deg;
		break;
		case QV_SouthEastUp:
			quickviewrec=&VRSouthEast;
			pitchfiddle=ANGLES_45Deg;
		break;
		case QV_SouthUp:
			quickviewrec=&VRSouth;
			pitchfiddle=ANGLES_45Deg;
		break;
		case QV_SouthWestUp:
			quickviewrec=&VRSouthWest;
			pitchfiddle=ANGLES_45Deg;
		break;
		case QV_WestUp:
			quickviewrec=&VRWest;
			pitchfiddle=ANGLES_45Deg;
		break;
		case QV_NorthWestUp:
			quickviewrec=&VRNorthWest;
			pitchfiddle=ANGLES_45Deg;
		break;
		case QV_NorthUp:
			quickviewrec=&VRNorth;
			pitchfiddle=ANGLES_45Deg;
		break;
	}

	quickviewrec->pitch=(ANGLES)(quickviewrec->reset_pitch+pitchfiddle);

	if (bupviewdrawrtn==NULL)
	{
		bupviewdrawrtn=viewdrawrtn;
		viewdrawrtn=&ViewPoint::DrawQuick;
		bupdrawpolypit=drawpolypit;
		drawpolypit=TRUE;
	}
}

void ViewPoint::ClipInsideAngles()
{
	SWord	temp;

	SWord	angles135,angles225,angles45,angles330;

 	angles135=(SWord)ANGLES_135Deg;
	angles225=(SWord)(UWord(ANGLES_240Deg)-UWord(ANGLES_20Deg)-UWord(ANGLES_20Deg));
	angles45 =(SWord)ANGLES_90Deg;
	angles330=(SWord)ANGLES_315Deg;

	temp = currentviewrec->hdg;

	if (temp > angles135)		temp = angles135;
	else if (temp< angles225)	temp = angles225;

	currentviewrec->hdg = (Angles)temp;

	temp = currentviewrec->pitch;

	if (temp > angles45)		temp = angles45;
	else if (temp< angles330)	temp = angles330;

	currentviewrec->pitch = (Angles)temp;
}

void ViewPoint::HandleRotate(ZmRtFlags flags)
{
	if (	!_Analogue.usingMouseToPan
		||	!drawpolypit
		&&	!flybytimeleft				)
	{
		ANGLES viewanglestep;

		if (frameTimeMSecs > (avFrameTimeMS<<1))
			viewanglestep = Angles((avFrameTimeMS<<1) * rotate_rate);
		else
			viewanglestep = Angles(frameTimeMSecs * rotate_rate);

#if BOB_LINUX
		{
			static double panFactor = -1;
			if (panFactor < 0) { extern double rowan_bdg_float(const char*, double); panFactor = rowan_bdg_float("PAN_SPEED_FACTOR", 1.0);
			                     if (panFactor < 0.1 || panFactor > 10.0) panFactor = 1.0; }
			const int before = (int)viewanglestep;
			viewanglestep = Angles(SLong(double(SWord(viewanglestep)) * panFactor));
			if (getenv("BOB_TRACE_PAN")) { static int n = 0; if ((n++ % 30) == 0)
				fprintf(stderr, "[pan] step %d -> %d (PAN_SPEED_FACTOR %.1f)\n", before, (int)viewanglestep, panFactor); }
		}
#endif
		if (!(int)viewanglestep)
			viewanglestep = ANGLES_FifthDeg;
		KeySteps++;
#ifndef	__TINYROTATE__
		if(flags & ZR_BIG)
		{
			viewanglestep = Angles(int(viewanglestep) * 2);
			KeySteps+=7;
		}
#endif

		if (setDeath == DEATH_AIRTOAIR)
			viewanglestep = (Angles) (viewanglestep / 6);

		switch	(viewnum.viewmode)
		{
			case VM_InPadlock:
			case VM_Inside:
			case VM_InsideCheat:
				break;

			default:
				viewanglestep = -viewanglestep;
		}

#ifdef	__TINYROTATE__
		if(flags & ZR_BIG)
		{
#endif
			if(flags & ZR_RotUp)
				currentviewrec->pitch += viewanglestep;
			if(flags & ZR_RotDn)
				currentviewrec->pitch -= viewanglestep;
			if(flags & ZR_RotLft)
				currentviewrec->hdg -= viewanglestep;
			if(flags & ZR_RotRght)
				currentviewrec->hdg += viewanglestep;
#ifdef	__TINYROTATE__
		}
		else
		{
			if(flags & ZR_RotUp)
				currentviewrec->pitch += 1;
			if(flags & ZR_RotDn)
				currentviewrec->pitch -= 1;
			if(flags & ZR_RotLft)
				currentviewrec->hdg -= 1;
			if(flags & ZR_RotRght)
				currentviewrec->hdg += 1;
		}
#endif
	}

}

void ViewPoint::ResetZoomRotat2(ZmRtFlags flags)
{
	Save_Data.fieldOfView=ANGLES_45Deg;
	ResetZoomRotate(flags);
	_Analogue.ResetF5();
}
void ViewPoint::ResetZoomRotate(ZmRtFlags flags)
{
	currentviewrec->range = currentviewrec->reset_range;
	globalviewrec->range = currentviewrec->range;
	currentviewrec->hdg = currentviewrec->reset_hdg;
	currentviewrec->pitch = currentviewrec->reset_pitch;
	currentviewrec->roll = currentviewrec->reset_roll;
}

void ViewPoint::CopyPosition(itemptr source,itemptr dest)
{
	switch(source->Status.size)
	{
		case RotatedSize:
		case MovingSize:
		case MobileSize:
		case TransientSize:
		case FormationSize:
		case ShipSize:
		case AirStrucSize:
			if (dest==this)
			((ViewPoint* )dest)->reqroll = ANGLES_0Deg;
			else
			((rotitem* )dest)->roll = ANGLES_0Deg;


		case HPSize:
			if (dest==this)
			((ViewPoint* )dest)->reqpitch = ANGLES_0Deg;
			else
			((hpitem* )dest)->pitch = ANGLES_0Deg;


		case HdgSize:
			if (dest==this)
			((ViewPoint* )dest)->reqhdg = ANGLES_0Deg;
			else
			((hdgitem* )dest)->hdg = ANGLES_0Deg;


		default:
		case ItemSize:
			dest->World.X = source->World.X;
			dest->World.Y = source->World.Y;
			dest->World.Z = source->World.Z;
			break;
	}
}

void ViewPoint::CopyPositionHP(itemptr source,itemptr dest)
{
	((ViewPoint* )dest)->reqroll = ANGLES_0Deg;
	((ViewPoint* )dest)->reqpitch = ANGLES_20Deg;
	((ViewPoint* )dest)->reqhdg = ANGLES_0Deg;

	switch(source->Status.size)
	{
		case RotatedSize:
		case MovingSize:
		case MobileSize:
		case TransientSize:
		case FormationSize:
		case ShipSize:
		case AirStrucSize:
			((ViewPoint* )dest)->reqroll = ANGLES_0Deg;

		case HPSize:
			if (!StopDeadView)
	 			((ViewPoint* )dest)->reqpitch = ((hpitem* )source)->pitch;
			else
				((ViewPoint* )dest)->reqpitch = -(ANGLES)ANGLES_20Deg;

		case HdgSize:
			((ViewPoint* )dest)->reqhdg = ((hdgitem* )source)->hdg;

		default:
		case ItemSize:
			dest->World.X = source->World.X;
			dest->World.Y = source->World.Y;
			dest->World.Z = source->World.Z;
			break;
	}

}

void ViewPoint::CopyPositionHPR(itemptr source,itemptr dest)
{
	switch(source->Status.size)
	{
		case RotatedSize:
		case MovingSize:
		case MobileSize:
		case TransientSize:
		case FormationSize:
		case ShipSize:
		case AirStrucSize:
			((ViewPoint* )dest)->reqroll = ((rotitem *)source)->roll;

		case HPSize:
			((ViewPoint* )dest)->reqpitch = ((hpitem *)source)->pitch;

		case HdgSize:
			((ViewPoint* )dest)->reqhdg = ((hdgitem *)source)->hdg;

		default:
		case ItemSize:
			dest->World.X = source->World.X;
			dest->World.Y = source->World.Y;
			dest->World.Z = source->World.Z;
			break;
	}

#ifndef	_NOVIEWTIMEFUDGES_
	if((source == trackeditem) && (trackeditem == Persons2::PlayerSeenAC))
	{
		FP fract = FP(Three_Dee.View_Dt()) / FP(10 * Timer_Code.FRAMETIME);
		((ViewPoint*)dest)->reqhdg   += fract * SWord(SWord(((rotitem*)source)->hdg)   - SWord(Three_Dee.viewer_oldhdg));
		((ViewPoint*)dest)->reqpitch += fract * SWord(SWord(((rotitem*)source)->pitch) - SWord(Three_Dee.viewer_oldpitch));
		((ViewPoint*)dest)->reqroll  += fract * SWord(SWord(((rotitem*)source)->roll)  - SWord(Three_Dee.viewer_oldroll));
	}
#endif
}

void ViewPoint::CopyPositionHPVel(itemptr source,itemptr dest)
{
	ANGLES	vhdg,vptch,vroll;

	MovingItem*	sptr = (MovingItem* )source;

	switch(source->Status.size)
	{
		case MovingSize:
		case MobileSize:
		case TransientSize:
		case FormationSize:
		case ShipSize:
		case AirStrucSize:
			{
 			vhdg = Math_Lib.HighArcTan(sptr->vel_x,sptr->vel_z);

			float	fvx = sptr->vel_x;
			float	fvz = sptr->vel_z;
			SLong	velhori;
				
			fastMath.FloatToInt(&velhori,fastMath.FastSqrt(fvx*fvx+fvz*fvz));

			vptch= Math_Lib.HighArcTan(sptr->vel_y, velhori);
 
 			vroll= ANGLES_0Deg;
 
 			((ViewPoint* )dest)->reqhdg = vhdg;
 			((ViewPoint* )dest)->reqpitch = vptch;
 			((ViewPoint* )dest)->reqroll = vroll;
			break;
			}
		case RotatedSize:
			((ViewPoint* )dest)->reqroll = ANGLES_0Deg;

		case HPSize:
			((ViewPoint* )dest)->reqpitch = ((hpitem* )source)->pitch;

		case HdgSize:
			((ViewPoint* )dest)->reqhdg = ((hdgitem* )source)->hdg;

		default:
		case ItemSize:
			break;
	}
	dest->World.X = source->World.X;
	dest->World.Y = source->World.Y;
	dest->World.Z = source->World.Z;
}

void ViewPoint::CopyPositionHPRVel(itemptr source,itemptr dest)
{
	ANGLES	vhdg,vptch,vroll;

	MovingItem*	sptr = (MovingItem* )source;

	SLong temp =
	Land_Scape.GetGroundLevel(*sptr)+SAFECAMERAHEIGHT;

	Bool bLowDown = sptr->World.Y<=temp?TRUE:FALSE;

	switch(source->Status.size)
	{
		case MovingSize:
		case MobileSize:
		case TransientSize:
		case FormationSize:
		case ShipSize:
		case AirStrucSize:

			if ((sptr->vel_x==0 && sptr->vel_z==0) || bLowDown)
				vhdg = sptr->hdg;
			else
 				vhdg = Math_Lib.HighArcTan(sptr->vel_x,sptr->vel_z);

			if ((sptr->vel_y==0 && sptr->vel_x==0 && sptr->vel_z==0) || bLowDown)
				vptch = sptr->pitch;
			else
			{
				float	fvx = sptr->vel_x;
				float	fvz = sptr->vel_z;
				SLong	velhori;
				
				fastMath.FloatToInt(&velhori,fastMath.FastSqrt(fvx*fvx+fvz*fvz));

				vptch= Math_Lib.HighArcTan(sptr->vel_y, velhori);
			}
 
 			vroll= sptr->roll;
 
 			((ViewPoint* )dest)->reqhdg = vhdg;
 			((ViewPoint* )dest)->reqpitch = vptch;
 			((ViewPoint* )dest)->reqroll = vroll;
 			break;

		case RotatedSize:
			((ViewPoint* )dest)->reqroll = ANGLES_0Deg;

		case HPSize:
			((ViewPoint* )dest)->reqpitch = ((hpitem* )source)->pitch;

		case HdgSize:
			((ViewPoint* )dest)->reqhdg = ((hdgitem* )source)->hdg;

		default:
		case ItemSize:
			break;
	}
	dest->World.X = source->World.X;
	dest->World.Y = source->World.Y;
	dest->World.Z = source->World.Z;
}

void ViewPoint::AddViewRec()
{
 	this->reqhdg += Angles(jhead+eyeHeading);
 	this->reqpitch += Angles(jpitch+eyePitch);
 	this->reqroll += (Angles)jroll;

	this->reqhdg += globalviewrec->hdg;
	this->reqpitch += globalviewrec->pitch;
	this->reqroll += globalviewrec->roll;
}

#if BOB_LINUX
MobileItemPtr g_bdgOtherAC = NULL;
#endif
void ViewPoint::AddViewRecInside()
{
	ANGLES	ac_pitch,ac_hdg,ac_roll;
	ANGLES	vr_pitch,vr_hdg,vr_roll;

	ac_pitch = 	-this->reqpitch;
	ac_hdg = 	-this->reqhdg;
	ac_roll = 	-this->reqroll;

	vr_pitch = globalviewrec->pitch;
	vr_hdg = globalviewrec->hdg;
	vr_roll = globalviewrec->roll;

	SWord	ho,po,ro,zo;

 	vr_hdg += Angles(jhead+eyeHeading);
 	vr_pitch += Angles(jpitch+eyePitch);
 	vr_roll += (Angles)jroll;
#if BOB_LINUX
	{
		extern bool rowan_headtrack_pose(float*, float*, float*, float*);
		float hy, hp, hr, hz;
		if (rowan_headtrack_pose(&hy, &hp, &hr, &hz))
		{
			vr_hdg += (Angles)(SWord)(hy * 65536.f / 360.f);
			vr_pitch += (Angles)(SWord)(hp * 65536.f / 360.f);
			extern int rowan_bdg_int(const char*, int);
			static int sixdof = -1;
			if (sixdof < 0) sixdof = rowan_bdg_int("TRACKIR6DOF", 0);
			if (sixdof)
				vr_roll += (Angles)(SWord)(hr * 65536.f / 360.f);
		}
	}
#endif

	_matrix.TransformAngles(ac_hdg,ac_pitch,ac_roll,
							vr_hdg,vr_pitch,vr_roll);

	this->reqpitch = -vr_pitch;
	this->reqhdg = -vr_hdg;
	this->reqroll = -vr_roll;
}

void ViewPoint::AddZoom()
{
	SLong	min_zoom_shape;
	SLong	max_zoom_shape;

	if (trackeditem->shape!=EMPTY)
	{
		ShapeDescPtr sdptr=SHAPESTUFF.GetShapePtr(trackeditem->shape);
		Float mzs=Float(sdptr->Size<<4)/perspective_FoV;
		min_zoom_shape=SLong(mzs);
		max_zoom_shape=min_zoom_shape*50;
#ifdef	_FIXZOOMRANGE_
	max_zoom_shape = 1920000;
#endif
	}
	else
	{
		min_zoom_shape=5000;
		max_zoom_shape=min_zoom_shape*50;
#ifdef	_FIXZOOMRANGE_
	max_zoom_shape = 1920000;
#endif
	}

	if (max_zoom_shape > MAX_ZOOM_CONST)
		max_zoom_shape = MAX_ZOOM_CONST;

	if (min_zoom_shape>(globalviewrec->range+jzoom)) 
	{
		globalviewrec->range = currentviewrec->range = min_zoom_shape;
	}
	else
	{
		if (max_zoom_shape<(globalviewrec->range+jzoom))
		{
			globalviewrec->range = currentviewrec->range = max_zoom_shape;
			min_zoom_shape += globalviewrec->range;
		}
		else
			min_zoom_shape=globalviewrec->range+jzoom;
	}

	SLong	deltax,deltay,deltaz;

	SLong	temp;

	SWord	sp,cp;

	SWord	sh,ch;

	Math_Lib.high_sin_cos(-pitch,sp,cp);

	Math_Lib.high_sin_cos(-hdg,sh,ch);

	deltay = -MULSHSIN(min_zoom_shape,sp,15);

	temp = -MULSHSIN(min_zoom_shape,cp,15);

	deltax = MULSHSIN(temp,sh,15);

	deltaz = MULSHSIN(temp,ch,15);

	COORDS3D last=World;

	World.X += deltax;
	World.Y += deltay;
	World.Z += deltaz;

	if (OverLay.pCurScr==&OverLay.mapViewScr)
	{
		SLong cloudAlt=Land_Scape.CloudAlt();
		if (World.Y>cloudAlt)
		{
			double frac=Float(cloudAlt-last.Y)/Float(World.Y-last.Y);
			World.Y=cloudAlt;
			World.X=last.X+SLong(frac*Float(World.X-last.X));
			World.Z=last.Z+SLong(frac*Float(World.Z-last.Z));
			last.X-=World.X;
			last.Y-=World.Y;
			last.Z-=World.Z;
			frac=double(last.X)*double(last.X)+
				double(last.Y)*double(last.Y)+
				double(last.Z)*double(last.Z);
			frac=sqrt(frac);
			globalviewrec->range=currentviewrec->range=SLong(frac)-1000;
		}
	}

	temp = Land_Scape.GetGroundLevel(*this)+SAFECAMERAHEIGHT;

	if(World.Y<temp)
		World.Y = temp;
}

void ViewPoint::InitInside()
{
	if (deathview)
		return;
	if (_Replay.Playback)
	{
		InitInsideCheat();
		return;
	}
	Three_Dee.ResetCompass();
	trackeditem = currentvehicle;
	currentviewrec = insideviewrec;
	bupviewdrawrtn = NULL;
	viewdrawrtn = &ViewPoint::DrawInside;
	drawpolypit = TRUE;
	drawSpecialFlags -= (drawSpecialFlags & VIEW_SPECIAL_MAP);
	drawmap = FALSE;
	flybytimeleft = 0;
}

void ViewPoint::InitInsideCheat()
{
	if (deathview)
		return;

	trackeditem = currentvehicle;
	currentviewrec = insidecheatviewrec;
	bupviewdrawrtn = NULL;
	viewdrawrtn = &ViewPoint::DrawInsideCheat;
	drawpolypit = FALSE;
	drawSpecialFlags -= (drawSpecialFlags & VIEW_SPECIAL_MAP);
	drawmap = FALSE;
	flybytimeleft = 0;
}

void ViewPoint::InitInPadlock()
{
	if (deathview)
		return;

	fLastWasNormal=false;
	fLastWasAlternate=false;

	bPadlockOut = FALSE;

	trackeditem = currentvehicle;

	if(!trackeditem2 || DoWeAbortTrack())
	{
		currentviewrec = insideviewrec;
		bupviewdrawrtn = NULL;
		viewdrawrtn = &ViewPoint::DrawInside;
	}
	else
	{
		currentviewrec = inpadlockviewrec;
		bupviewdrawrtn = NULL;
		viewdrawrtn = &ViewPoint::DrawInPadlock;
	}
	drawpolypit = TRUE;
	drawSpecialFlags -= (drawSpecialFlags & VIEW_SPECIAL_MAP);
	drawmap = FALSE;
	flybytimeleft = 0;
}

void ViewPoint::InitTrack()
{
	trackeditem = currentvehicle;
	currentviewrec = trackviewrec;
	UpdateGlobalViewRec();
	bupviewdrawrtn = NULL;
	viewdrawrtn = &ViewPoint::DrawTrack;
	drawpolypit = FALSE;
	drawSpecialFlags -= (drawSpecialFlags & VIEW_SPECIAL_MAP);
	drawmap = FALSE;

	flybytimeleft = 0;
}

void ViewPoint::InitRovingCamera()
{
	rovingData.rovingH=ANGLES_0Deg;
	rovingData.rovingP=ANGLES_0Deg;
	rovingData.World=currentvehicle->World;
	rovingData.rovingT=0;
	bupviewdrawrtn=NULL;
	viewdrawrtn=&ViewPoint::DrawRovingCamera;
	drawpolypit=FALSE;
	drawSpecialFlags-=(drawSpecialFlags&VIEW_SPECIAL_MAP);
	drawmap=FALSE;
}

void ViewPoint::InitOutPadlock()
{

	trackeditem = currentvehicle;
	bupviewdrawrtn = NULL;
	drawpolypit = FALSE;
	drawSpecialFlags -= (drawSpecialFlags & VIEW_SPECIAL_MAP);
	drawmap = FALSE;

	if (trackeditem2 && DoWeAbortTrack())
	{
		viewnum.viewmode = VM_Track;
		viewsetuprtn = &ViewPoint::InitTrack;
		currentviewrec = trackviewrec;
		viewdrawrtn = &ViewPoint::DrawTrack;
	}
	else
	{
		currentviewrec = outpadlockviewrec;
		viewdrawrtn = &ViewPoint::DrawOutPadlock;
	}

	UpdateGlobalViewRec();
}

#if !defined(NDEBUG) || defined(BOB_LINUX)
void ViewPoint::InitOutRevPadlock()
{
	trackeditem = currentvehicle;
	currentviewrec = outrevpadlockviewrec;
	bupviewdrawrtn = NULL;
	viewdrawrtn = &ViewPoint::DrawOutRevPadlock;
	drawpolypit = FALSE;
	drawSpecialFlags -= (drawSpecialFlags & VIEW_SPECIAL_MAP);
	drawmap = FALSE;
}
#endif

void ViewPoint::InitNrSatellite()
{
	trackeditem = currentvehicle;
	currentviewrec = nrsatelliteviewrec;
	bupviewdrawrtn = NULL;
	viewdrawrtn = &ViewPoint::DrawOutside;
	drawpolypit = FALSE;
	drawSpecialFlags -= (drawSpecialFlags & VIEW_SPECIAL_MAP);
	drawmap = FALSE;
}

void ViewPoint::InitSatellite()
{
	trackeditem = currentvehicle;
	currentviewrec = satelliteviewrec;
	bupviewdrawrtn = NULL;
	viewdrawrtn = &ViewPoint::DrawOutside;
	drawpolypit = FALSE;
	drawSpecialFlags -= (drawSpecialFlags & VIEW_SPECIAL_MAP);
	drawmap = FALSE;
}

void ViewPoint::InitChase()
{
	trackeditem = currentvehicle;
	currentviewrec = chaseviewrec;
	bupviewdrawrtn = NULL;
	viewdrawrtn = &ViewPoint::DrawChase;
	drawpolypit = FALSE;
	drawSpecialFlags -= (drawSpecialFlags & VIEW_SPECIAL_MAP);
	drawmap = FALSE;

	Float st,ct;
	SLong vh;

	SLong	req_vel = ((MovingItemPtr )trackeditem)->vel_;

	this->vel_ = req_vel;

	Math_Lib.high_sin_cos(this->pitch,st,ct);

	this->vel_y = (SLong)(req_vel * st);

	vh = (SLong)(req_vel * ct);

	Math_Lib.high_sin_cos(this->hdg,st,ct);

	this->vel_x = (SLong)(vh * st);
	this->vel_z = (SLong)(vh * ct);
}

void ViewPoint::InitFlyBy()
{

	drawSpecialFlags -= (drawSpecialFlags & VIEW_SPECIAL_MAP);
	drawmap = FALSE;
	if (Three_Dee.shapecheat)
	{
		if (deathview)
			deathview = FALSE;
		else
			deathview = TRUE;
	}
	else
	{
		trackeditem=currentvehicle;
		currentviewrec=flybyviewrec;
		bupviewdrawrtn=NULL;
		viewdrawrtn=&ViewPoint::DrawFlyBy;
		drawpolypit=FALSE;
		MobileItemPtr mip=(MobileItemPtr)trackeditem;
		currentviewrec->reset_range=MaxFlybyZoom;
		currentviewrec->pitch=mip->pitch;
		currentviewrec->roll=ANGLES_0Deg;
		currentviewrec->reset_range=-MaxFlybyZoom;
		double dist=double(currentviewrec->reset_range)*double(currentviewrec->reset_range)+
					double(MinFlybyZoom)*double(MinFlybyZoom);
		dist=sqrt(dist);
		currentviewrec->range=SLong(dist);
		currentviewrec->hdg=Math_Lib.HighArcTan(MinFlybyZoom,currentviewrec->reset_range);

		chaseviewrec->range=MaxFlybyZoom;
		chaseviewrec->hdg=ANGLES_0Deg;
		chaseviewrec->pitch=ANGLES_0Deg;
		chaseviewrec->roll=ANGLES_0Deg;
		flybytimeleft=FlyByDuration;

		playingflyby = false;
	}
}

void ViewPoint::List1Toggle()
{
	viewnum.viewmode = VM_Inside;
	if (SHAPE.UsingRearGunner())
	{
		viewnum.viewtarg = VT_Player;
		trackeditem2 = NULL;
	}

	switch (viewnum.viewtarg)
	{
		case VT_Player:
			viewsetuprtn = &ViewPoint::InitInside;
			break;
		case VT_Enemy:
			InitInside();
			CheckPadlock(currentenemyitem);
			break;
		case VT_Friendly:
			InitInside();
			CheckPadlock(currentfriendlyitem);
			break;
		case VT_GroundTarg:
			InitInside();
			CheckPadlock(currentgndtargitem);
			break;
		case VT_WayPoint:
			InitInside();
			CheckPadlock(currentwaypoint);
			break;
		case VT_Message:
			InitInside();
			CheckPadlock(currentmessageitem);
			break;
		case VT_AIUnfriendly:
			InitInside();
			CheckPadlock(currentenemyitem);
			break;
		case VT_Escortee:
			InitInside();
			CheckPadlock(currentfriendlyitem);
			break;
	}
}

void ViewPoint::List2Toggle()
{
	viewnum.viewmode = VM_Track;

	switch (viewnum.viewtarg)
	{
		case VT_Player:
			viewsetuprtn = &ViewPoint::InitTrack;
			break;
		case VT_Enemy:
			InitTrack();
			CheckPadlock(currentenemyitem);
			break;
		case VT_Friendly:
			InitTrack();
			CheckPadlock(currentfriendlyitem);
			break;
		case VT_GroundTarg:
			InitTrack();
			CheckPadlock(currentgndtargitem);
			break;
		case VT_WayPoint:
			InitTrack();
			CheckPadlock(currentwaypoint);
			break;
		case VT_Message:
			InitTrack();
			CheckPadlock(currentmessageitem);
			break;
		case VT_AIUnfriendly:
			InitTrack();
			CheckPadlock(currentenemyitem);
			break;
		case VT_Escortee:
			InitTrack();
			CheckPadlock(currentfriendlyitem);
			break;
	}

}

void ViewPoint::List3Toggle()
{
	if(viewnum.viewmode<VM_Satellite || viewnum.viewmode>VM_NrSatellite)
	{
		viewnum.viewmode = VM_Satellite;
	}
	else
	{
		viewnum.viewmode++;
		if(viewnum.viewmode>VM_NrSatellite)
			viewnum.viewmode = VM_Satellite;
	}

	switch(viewnum.viewmode)
	{
		case VM_Satellite:
			viewsetuprtn = &ViewPoint::InitSatellite;
			break;
		case VM_NrSatellite:
			viewsetuprtn = &ViewPoint::InitNrSatellite;
			break;
	}
}

void ViewPoint::List4Toggle()
{
	if(viewnum.viewmode<VM_FlyBy || viewnum.viewmode>VM_Chase)
	{
		viewnum.viewmode = VM_FlyBy;
	}
	else
	{
		viewnum.viewmode++;
		if(viewnum.viewmode>VM_Chase)
			viewnum.viewmode = VM_FlyBy;
	}

	switch(viewnum.viewmode)
	{
		case VM_Chase:
			viewsetuprtn = &ViewPoint::InitChase;
			break;
		case VM_FlyBy:
			viewsetuprtn = &ViewPoint::InitFlyBy;
			break;
	}
}

void ViewPoint::List5Toggle()
{
	if (viewnum.viewmode != VM_InsideCheat)
	{
		viewnum.viewmode = VM_InsideCheat;
		viewsetuprtn = &ViewPoint::InitInsideCheat;
	}
}

void ViewPoint::List7Toggle()
{
	ViewMode	newmode = VM_Inside;

	if (viewnum.viewmode==VM_Inside)
		newmode = VM_Track;
	if (viewnum.viewmode==VM_InPadlock)
		newmode = VM_OutPadlock;
	if (viewnum.viewmode==VM_Track)
		newmode = VM_Inside;
	if (viewnum.viewmode==VM_OutPadlock)
	{
		if (SHAPE.UsingRearGunner())
			newmode = VM_Inside;
		else
			newmode = VM_InPadlock;
	}

	viewnum.viewmode=newmode;

	switch (newmode)
	{
		case VM_Track:
			viewsetuprtn = &ViewPoint::InitTrack;
			break;
		case VM_OutPadlock:
			viewsetuprtn = &ViewPoint::InitOutPadlock;
			break;
		case VM_Inside:
			viewsetuprtn = &ViewPoint::InitInside;
			break;
		case VM_InPadlock:
			viewsetuprtn = &ViewPoint::InitInPadlock;
			break;
	}
}

#if !defined(NDEBUG) || defined(BOB_LINUX)
void ViewPoint::List6Toggle()
{
#if defined(BOB_LINUX)
	static int s_on = -1; if (s_on < 0) { const char* e = getenv("BOB_BOGIE_VIEW"); s_on = (e && *e == '0') ? 0 : 1; }
	if (!s_on) return;
	const bool trace = getenv("BOB_TRACE_PADKEY") != NULL;
	if (trace) fprintf(stderr, "[bogie] Ctrl+F6: view %d target %d tracked %p replay %d\n", int(viewnum.viewmode), int(viewnum.viewtarg),
		(void*)trackeditem2, int(_Replay.Playback ? 1 : 0));
	g_bobPadKeyAt = bob_pad_now();
	if (viewnum.viewmode == VM_OutRevPadlock)
	{
		const ViewMode back = (g_bobBogieFrom == VM_InPadlock && !SHAPE.UsingRearGunner()) ? VM_InPadlock : VM_OutPadlock;
		viewnum.viewmode = back;
		viewsetuprtn = (back == VM_InPadlock) ? &ViewPoint::InitInPadlock : &ViewPoint::InitOutPadlock;
		bob_pad_say("Bogie view off: back to the padlock");
		return;
	}
	if (bob_aids_rule())
	{
		bob_pad_say("Bogie view not allowed: the host has turned the aids off");
		return;
	}
	const bool padlocked = trackeditem2 != NULL && viewnum.viewtarg != VT_Player
		&& (viewnum.viewmode == VM_InPadlock || viewnum.viewmode == VM_OutPadlock);
	if (!padlocked || trackeditem2->Status.size != AIRSTRUCSIZE || trackeditem2 == (itemptr)Persons2::PlayerSeenAC)
	{
		bob_pad_say(padlocked ? "Bogie view: only for a padlocked aircraft" : "Bogie view: padlock an aircraft first (F1)");
		return;
	}
	g_bobBogieFrom = viewnum.viewmode;
	viewnum.viewmode = VM_OutRevPadlock;
	viewsetuprtn = &ViewPoint::InitOutRevPadlock;
	{
		char type[64] = "", t[160];
		extern int bob_overlay_actype_name(const void* item, char* out, int n);
		bob_overlay_actype_name((const void*)trackeditem2, type, sizeof type);
		snprintf(t, sizeof t, "Bogie view: the %s, looking back at you (Ctrl+F6 again: back)", type[0] ? type : "aircraft");
		bob_pad_say(t);
	}
#else
	if (viewnum.viewmode!=VM_OutRevPadlock)
	{
		viewnum.viewmode = VM_OutRevPadlock;
		viewsetuprtn = InitOutRevPadlock;
	}
#endif
}
#endif

void ViewPoint::GetHPIntercept(itemptr ip1,itemptr ip,ANGLES& out_hdg, ANGLES& out_pitch,int& range)
{
	SLong	deltax,deltay,deltaz;

	SWord	hdg_word,pitch_word;

	deltax = ip->World.X - ip1->World.X;
	deltay = ip->World.Y - ip1->World.Y;
	deltaz = ip->World.Z - ip1->World.Z;
	if (trackeditem2->Status.size==WAYPOINTSIZE)
	{
		Coords3D*	tp=::FindDesPos(*trackeditem2);
		deltax = tp->X - ip1->World.X;
		deltay = tp->Y - ip1->World.Y;
		deltaz = tp->Z - ip1->World.Z;
	}


	Math_Lib.Intercept(deltax,deltay,deltaz,(SLong&)range,hdg_word,pitch_word);
	viewitemrange = range;

	out_hdg = (Angles )hdg_word;
	out_pitch = (Angles )pitch_word;
}

void ViewPoint::AddCameraWobble()
{
	if (Key_Tests.KeyPress3d(TOGGLEWOBBLEVIEW))
		Save_Data.viewwobble^=0xFF;

	if (Save_Data.viewwobble==0x00)	return;

	ANGLES viewanglestep = Angles((ViewAngleStep * frameTimeMSecs) / 200);

	if (!viewanglestep)
		viewanglestep = ANGLES_1Deg;

	if(xdelta.anglevalue < ANGLES_0Deg)	NewCameraDelta(xdelta);

	if(ydelta.anglevalue < ANGLES_0Deg)	NewCameraDelta(ydelta);

	if(zdelta.anglevalue < ANGLES_0Deg)	NewCameraDelta(zdelta);

	this->World.X += GetCameraDisplacement(&xdelta,viewanglestep);
	this->World.Y += GetCameraDisplacement(&ydelta,viewanglestep);
	this->World.Z += GetCameraDisplacement(&zdelta,viewanglestep);

	SLong temp = Land_Scape.GetGroundLevel(*this)+SAFECAMERAHEIGHT;

	if (World.Y<temp)
		World.Y = temp;
}

SLong ViewPoint::GetCameraDisplacement(Viewpoint_DeltaP vdp,ANGLES viewanglestep)
{
	SWord	sin_ang,cos_ang;

	SLong	retval;

	ANGLES	anglevalue = vdp->anglevalue+vdp->anglevalue;

	anglevalue -= ANGLES_90Deg;

	Math_Lib.high_sin_cos(anglevalue,sin_ang,cos_ang);

	if (!Three_Dee.IsPaused())
	{
		SLong	modAngleStep = viewanglestep;
		modAngleStep *= vdp->scalefactor;
		modAngleStep >>= 2;
		ANGLES	newAngleStep = (Angles)((modAngleStep!=0)?modAngleStep:1);
		vdp->anglevalue += newAngleStep;
	}

	retval = sin_ang+32767;

	retval = (retval*vdp->amplitude)>>15;

	return (retval);
}

void ViewPoint::NewCameraDelta(Viewpoint_Delta& viewdelta)
{
	SLong	random1,random2,temp;

	random1 = Math_Lib.rnd();
	temp 	= Math_Lib.rnd();
	random1 ^= temp;
	random2 = Math_Lib.rnd();
	temp 	= Math_Lib.rnd();
	random2 ^= temp;

	viewdelta.amplitude = random1*60/32768;

	viewdelta.scalefactor = 1 + (random2 & 0x03);

	if (viewdelta.lastdir>=0)
	{
		viewdelta.lastdir=-1;
		viewdelta.amplitude=-viewdelta.amplitude;
	}
	else viewdelta.lastdir=1;

	viewdelta.anglevalue = ANGLES_0Deg;

	SLong tmp = Land_Scape.GetGroundLevel(*this)+FT_50;

	if (World.Y<tmp)	viewdelta.amplitude=0;
}

void ViewPoint::GetDeltaAxis(SWord end_vel,SWord start_vel,SLong dist,SLong time_to_dist,
							SLong& req_dist, SWord& req_vel)
{
	SLong	c,b,a;
	SLong	t,t_squared,t_cubed;
	SLong	temp;

	t = time_to_dist;

	t_squared = t * t;

	c = (start_vel/10);

	b = 3*(dist/t);

	b -= ((end_vel + start_vel + start_vel)/10);

	b /= t;

	a = ((end_vel + start_vel)/10) - (20*(dist/t));

	a /= t_squared;

	t = frameTimeMSecs / 10;

	t_squared = t * t;

	t_cubed = t_squared * t;

	req_dist = (a*t_cubed) + (b*t_squared) + (c*t);

	temp = (3*a*t_squared) + (2*b*t) + c;

	req_vel = (SWord )temp*10;
}

itemptr ViewPoint::GetFirstItem(	MobileItemPtr 	entry,MobileItemPtr	SAGlist,
								Nationality 	side,
								SLong&			crange)
{
	Float	range;
	Float	minrange = 0.0,maxrange=Float(visiblerange)*visiblerange;
	itemptr	selected = (itemptr )NULL;

	AirStrucPtr skipitem=*trackeditem;
	for(;entry;entry = entry->nextmobile)
		if(entry!=skipitem)
			if((FormationItemPtr(*entry)->nationality==side || (_DPlay.Implemented && _DPlay.GameType<DPlay::COMMSQUICKMISSION)) && GuyIsAlive(entry))
				if (entry->movecode!=AUTO_NOPPILOT)
					if ((range=RangeCheck(entry,minrange,maxrange))!=0)
						if (VisibleConeCheck(entry))
						{
								maxrange = range;
								selected = (itemptr )entry;
						}
	skipitem=NULL;
	if (trackeditem->Status.size>=AIRSTRUCSIZE)
			skipitem=AirStrucPtr(trackeditem)->fly.expandedsag;
	for(entry=SAGlist;entry;entry = entry->nextmobile)
		if(entry!=skipitem )
			if(FormationItemPtr(*entry)->nationality==side && GuyIsAlive(entry))
				if (AirStrucPtr(*entry)->fly.expandedsag==NULL)
					if ((range=RangeCheck(entry,minrange,maxrange))!=0)
						if (VisibleConeCheck(entry))
						{
								maxrange = range;
								selected = (itemptr )entry;
						}

	enemyvisible = TRUE;

	if (selected!=NULL)
	{
		viewitemrange=sqrt(maxrange);
		crange=viewitemrange;
		enemytoofar=FALSE;
	}
	else
	{
		enemytoofar=TRUE;
		viewitemrange=0;
		crange=0;
	}

	return(selected);
}

inline Float	ViewPoint::RangeCheck(ItemPtr entry,Float minval,Float maxval)
{
	Float rv=trackeditem->Distance3DSquared(&entry->World);
	if (rv<=minval || rv>=maxval)
		return	0;
	else
		return	rv;
}
inline	bool	ViewPoint::VisibleConeCheck(ItemPtr	entry)
{
#if defined(BOB_LINUX)
	if (Save_Data.detail_3d[DETAIL3D_PADLOCKCLOUD] && !getenv("BOB_NO_PADLOCK_CLOUD") && bob_cloud_hides(trackeditem->World,entry->World))
		return false;
#endif
	if (!Save_Data.gamedifficulty[GD_PADLOCKONLYWHENVIS])
		return true;
#if defined(BOB_LINUX)
	if (VisibleTest(entry,VF_CheckVisibleArea)) return true;
	return bob_pad_cockpit_sees(trackeditem, entry);
#else
	return	VisibleTest(entry,VF_CheckVisibleArea)!=FALSE;
#endif
}


itemptr ViewPoint::GetLastItem(	MobileItemPtr 	entry,MobileItemPtr	SAGlist,
								Nationality 	side,
								SLong&			crange)
{
	Float	range;
	Float	minrange = 0.0,maxrange=Float(visiblerange)*visiblerange;
	itemptr	selected = (itemptr )NULL;

	AirStrucPtr skipitem=*trackeditem;
	for(;entry;entry = entry->nextmobile)
		if(entry!=skipitem)
			if((FormationItemPtr(*entry)->nationality==side || (_DPlay.Implemented && _DPlay.GameType<DPlay::COMMSQUICKMISSION)) && GuyIsAlive(entry))
				if (entry->movecode!=AUTO_NOPPILOT)
					if ((range=RangeCheck(entry,minrange,maxrange))!=0)
						if (VisibleConeCheck(entry))
						{
								minrange = range;
								selected = (itemptr )entry;
						}
	skipitem=NULL;
	if (trackeditem->Status.size>=AIRSTRUCSIZE)
			skipitem=AirStrucPtr(trackeditem)->fly.expandedsag;
	for(entry=SAGlist;entry;entry = entry->nextmobile)
		if(entry!=skipitem )
			if(FormationItemPtr(*entry)->nationality==side && GuyIsAlive(entry))
				if (AirStrucPtr(*entry)->fly.expandedsag==NULL)
					if ((range=RangeCheck(entry,minrange,maxrange))!=0)
						if (VisibleConeCheck(entry))
						{
								minrange = range;
								selected = (itemptr )entry;
						}

	enemyvisible = TRUE;

	if (selected!=NULL)
	{
		minrange=sqrt(minrange);
		viewitemrange=minrange;
		crange=minrange;
		enemytoofar=FALSE;
	}
	else
	{
		enemytoofar=TRUE;
		viewitemrange=0;
		crange=0;
	}

	return(selected);
}

itemptr ViewPoint::GetNextItem(	MobileItemPtr 	list,MobileItemPtr	SAGlist,
								MobileItemPtr 	oldentry,
								Nationality 	side,
								SLong&			crange)
{

	Float	range;
	Float	minrange = 0.0,maxrange=Float(visiblerange)*visiblerange;
	minrange=RangeCheck(oldentry,0,maxrange);
	itemptr	selected = (itemptr )NULL;
	MobileItemPtr entry;

	AirStrucPtr skipitem=*trackeditem;
	for(entry=list;entry;entry = entry->nextmobile)
		if(entry!=skipitem && entry!=oldentry && GuyIsAlive(entry))
			if(FormationItemPtr(*entry)->nationality==side || (_DPlay.Implemented && _DPlay.GameType<DPlay::COMMSQUICKMISSION))
				if (entry->movecode!=AUTO_NOPPILOT)
					if ((range=RangeCheck(entry,minrange,maxrange))!=0)
						{
								maxrange = range;
								selected = (itemptr )entry;
						}
	skipitem=NULL;
	if (trackeditem->Status.size>=AIRSTRUCSIZE)
			skipitem=AirStrucPtr(trackeditem)->fly.expandedsag;
	for(entry=SAGlist;entry;entry = entry->nextmobile)
		if(entry!=skipitem )
			if(FormationItemPtr(*entry)->nationality==side && GuyIsAlive(entry))
				if (AirStrucPtr(*entry)->fly.expandedsag==NULL)
					if ((range=RangeCheck(entry,minrange,maxrange))!=0)
						{
								maxrange = range;
								selected = (itemptr )entry;
						}

	crange = selected?sqrt(maxrange):0;

	viewitemrange=crange;

	return(selected);
}

itemptr ViewPoint::GetPrevItem(	MobileItemPtr 	list, MobileItemPtr	SAGlist,
								MobileItemPtr 	oldentry,
								Nationality 	side,
								SLong&			crange)
{

	Float	range;
	Float	minrange = 0.0,maxrange=Float(visiblerange)*visiblerange;
	range=RangeCheck(oldentry,0.0,maxrange);
	if (range!=0)
		maxrange=range;
	itemptr	selected = (itemptr )NULL;
	MobileItemPtr entry;

	AirStrucPtr skipitem=*trackeditem;
	for(entry=list;entry;entry = entry->nextmobile)
		if(entry!=skipitem && entry!=oldentry)
			if((FormationItemPtr(*entry)->nationality==side || (_DPlay.Implemented && _DPlay.GameType<DPlay::COMMSQUICKMISSION)) && GuyIsAlive(entry))
				if (entry->movecode!=AUTO_NOPPILOT)
					if ((range=RangeCheck(entry,minrange,maxrange))!=0)
						{
								minrange = range;
								selected = (itemptr )entry;
						}
	skipitem=NULL;
	if (trackeditem->Status.size>=AIRSTRUCSIZE)
			skipitem=AirStrucPtr(trackeditem)->fly.expandedsag;
	for(entry=SAGlist;entry;entry = entry->nextmobile)
		if(entry!=skipitem )
			if(FormationItemPtr(*entry)->nationality==side && GuyIsAlive(entry))
				if (AirStrucPtr(*entry)->fly.expandedsag==NULL)
					if ((range=RangeCheck(entry,minrange,maxrange))!=0)
						{
								minrange = range;
								selected = (itemptr )entry;
						}

	crange = selected?sqrt(minrange):0;

	viewitemrange=crange;

	return(selected);
}

itemptr	ViewPoint::GetFirstMessage()
{
		if (itemTalkedAbout==Persons2::PlayerGhostAC || itemTalkedAbout==Persons2::PlayerSeenAC)
			return NULL;
		return (itemptr)itemTalkedAbout;
}

void ViewPoint::UISetViewItemShape(ShapeNum shpno)
{
	if (trackeditem)
		trackeditem->shape = shpno;

}

itemptr ViewPoint::UIGetViewedItem()
{
	return	currentvehicle;
}

void ViewPoint::UpdateGlobalViewRec()
{
	currentviewrec->hdg   += Angles((bfrotaterate * frameTimeMSecs) / 100);
	currentviewrec->pitch += Angles((bfpitchrate  * frameTimeMSecs) / 100);
	currentviewrec->roll  += Angles((bfrollrate   * frameTimeMSecs) / 100);

	globalviewrec->range = currentviewrec->range;
	globalviewrec->hdg = currentviewrec->hdg;
	globalviewrec->pitch = currentviewrec->pitch;
	globalviewrec->roll = currentviewrec->roll;
}

void ViewPoint::UpdateGlobalHPR()
{
	ViewCutType	oldvct;

	oldvct = viewnum.viewcuttype;

#ifndef	_NOSMOOTH_
	if (straightback)
	{
		straightback=FALSE;
		viewnum.viewcuttype=Instant;
	}

	switch (viewnum.viewcuttype)
	{
		case Gradual:
		case VSlow:
		{
		
			CalcSmoothAngle(this->actpitch - this->reqpitch,actpitch);
		
			CalcSmoothAngle(this->acthdg - this->reqhdg,acthdg);

			actroll=reqroll;
		}
		break;
		case Instant:
		{
			this->acthdg = this->reqhdg;
			this->actpitch = this->reqpitch;
			this->actroll = this->reqroll;
		}
		break;
	}

	this->pitch = this->actpitch;
	this->hdg = this->acthdg;
	this->roll = this->actroll;
#else
	this->hdg = this->reqhdg;
	this->pitch = this->reqpitch;
	this->roll = this->reqroll;
#endif

	if (flakwobble)
	{
		this->pitch += (Angles)(Math_Lib.rnd(ANGLES_2Deg) - ANGLES_1Deg);
		this->roll += (Angles)(Math_Lib.rnd(ANGLES_2Deg) - ANGLES_1Deg);

		flakwobble--;
	}

	if (stallwobble)
	{
		this->pitch += (Angles)(Math_Lib.rnd(ANGLES_1Deg)-ANGLES_HalfDeg);
		this->roll += (Angles)(Math_Lib.rnd(ANGLES_1Deg)-ANGLES_HalfDeg);

		stallwobble--;
	}

	if (pitch > ANGLES_90Deg || pitch < ANGLES_270Deg)
	{
		pitch = -pitch;
		pitch += ANGLES_180Deg;
		hdg += ANGLES_180Deg;
		roll += ANGLES_180Deg;
	}
	viewnum.viewcuttype=oldvct;
}

Bool ViewPoint::ModifyView()
{
	Bool retval = TRUE;

	ViewCutType	oldvct=viewnum.viewcuttype;
	viewnum.viewcuttype=Instant;

	if (viewnum.viewmode==VM_Inside)
	{
		if (SHAPE.UsingRearGunner())
		{
			viewnum.viewmode=VM_OutPadlock;
			InitOutPadlock();
			DrawOutPadlock();
		}
		else
		{
			viewnum.viewmode=VM_InPadlock;
			InitInPadlock();
			DrawInPadlock();
		}

		if (!trackeditem2)	retval = FALSE;
	}
	else
	{
		if (viewnum.viewmode==VM_Track)
		{
			viewnum.viewmode=VM_OutPadlock;
			InitOutPadlock();
			DrawOutPadlock();

			if (!trackeditem2)	retval = FALSE;
		}
	}
	viewnum.viewcuttype=oldvct;
	return (retval);
}

Bool ViewPoint::VisibleTest(itemptr itmp,VisFlags vf)
{
	if (vf==VF_DontCare) return (TRUE);

	Bool	retval;

	SLong	deltax,deltay,deltaz;

	ANGLES	tihdg,tipitch,tiroll;

	MATRIX	tmat;

	MATRIX_PTR	tmatrix = &tmat;

	_matrix.generate(this->hdg,this->pitch,this->roll,tmatrix);

	deltax = itmp->World.X - this->World.X;
	deltay = itmp->World.Y - this->World.Y;
	deltaz = itmp->World.Z - this->World.Z;

	(void )_matrix.transform(tmatrix,deltax,deltay,deltaz);

	if (deltaz<=0)	return(FALSE);

	deltax=(deltax<0)?-deltax:deltax;
	deltay=(deltay<0)?-deltay:deltay;

	if (deltax>deltaz)	return(FALSE);

	if (deltay>deltaz)	return(FALSE);

	return(TRUE);

}

Bool ViewPoint::ItemInDeadZone(itemptr itmp)
{
	Bool	retval;

	SLong	deltax,deltay,deltaz;

	ANGLES	tihdg,tipitch,tiroll;

	MATRIX	tmat;

	MATRIX_PTR	tmatrix = &tmat;

	tihdg = ((MobileItemPtr )itmp)->hdg;
	tipitch = ((MobileItemPtr )itmp)->pitch;
	tiroll = ((MobileItemPtr )itmp)->roll;

	deltax = itmp->World.X - trackeditem->World.X;
	deltay = itmp->World.Y - trackeditem->World.Y;
	deltaz = itmp->World.Z - trackeditem->World.Z;

	deltax >>= 6; deltay >>= 6; deltaz >>= 6;

	_matrix.generate(	tihdg,
						tipitch,tiroll,
						tmatrix
					);
			
	_matrix.rotate(	tmatrix,
					deltax,deltay,deltaz
					);

	retval = FALSE;

	tihdg = Math_Lib.HighArcTan((SWord )deltax,(SWord )deltaz);

	tipitch=Math_Lib.HighArcTan((SWord )deltay,(SWord )deltax);

	const UWord dpitchstrt = (UWord )ANGLES_90Deg;
	const UWord dpitchend  = (UWord )ANGLES_315Deg;

	const UWord dhdgstrt = (UWord )ANGLES_135Deg;
	const UWord dhdgend  = (UWord )ANGLES_225Deg;

	if (dhdgstrt<(UWord )tihdg && dhdgend>(UWord )tihdg)
		retval = TRUE;

	if (dpitchstrt<(UWord )tipitch && dpitchend>(UWord )tipitch)
		retval = TRUE;

	return (retval);

}

AirStrucPtr	ViewPoint::GetViewedAc()
{
	ItemPtr		itm;

	if (trackeditem2!=NULL)
		itm = trackeditem2;
	else
		itm = trackeditem;

	if (itm==NULL)
		return((AirStrucPtr)NULL);

	if (itm->Status.size!=AirStrucSize)
		return((AirStrucPtr)NULL);

	return ((AirStrucPtr)itm);
}

void ViewPoint::PossDirectorAction(Coords3D&	dirworld)
{
	if (directorcount==0)
	{
		DirectorItem.World=dirworld;
		currentdirectoritem = &DirectorItem;
		DirectorItem.shape=EMPTY;
		directorcount = DIRECTOR_VIEW_DELAY;

		View_RecP	temp;
		temp = currentviewrec;
		currentviewrec=paintshopviewrec;
		ResetZoomRotate((ZmRtFlags )NULL);
		currentviewrec->range=25000;
		currentviewrec=temp;
	}
}

void ViewPoint::ControlDirectorView()
{
	ViewCutType oldvctype;

	oldvctype = viewnum.viewcuttype;

	if (Manual_Pilot.ControlledAC2 &&
		Manual_Pilot.ControlledAC2->Status.deadtime &&
		Manual_Pilot.ControlledAC2->weap.Ejected)
	{
		directorcount=0;
		viewnum.viewspec |= VS_Impact;
	}

	if (viewnum.viewspec & VS_Impact)
	{
		switch (directorcount)
		{
			case 0:

				return;

			case DIRECTOR_VIEW_DELAY:
				dirviewnum = viewnum;
				viewnum.viewmode = VM_Track;
				trackeditem = currentdirectoritem;
				currentviewrec = paintshopviewrec;
				bupviewdrawrtn = NULL;
				viewdrawrtn = &ViewPoint::DrawTrack;
				drawpolypit = FALSE;
				viewnum.viewcuttype=Instant;
				DrawTrack();
				directorcount -= DrawFrameTime();
				break;

			default:
				directorcount -= DrawFrameTime();
				if (directorcount <= 0)
				{
					viewnum = dirviewnum;
					currentdirectoritem = NULL;
					viewnum.viewcuttype=Instant;
					SetViewFromNum(viewnum);
					directorcount = 0;
				}
				break;
		}
	}
	viewnum.viewcuttype=oldvctype;
}

void ViewPoint::GetRoll4HdgAndPitch(ANGLES& rhdg,ANGLES& rpitch,ANGLES& rroll)
{
	ANGLES		hdgint,
				pitchint,
				rollint,
				intercepthdg,
				interceptpitch,
				interceptroll;

	intercepthdg 	= -rhdg;
	interceptpitch	= -rpitch;
	interceptroll 	= ANGLES_0Deg;

	hdgint = ((MobileItemPtr )trackeditem)->hdg;
	pitchint = ((MobileItemPtr )trackeditem)->pitch;
	rollint = ((MobileItemPtr )trackeditem)->roll;

	intercepthdg -= hdgint;
	interceptpitch -= pitchint;

	_matrix.TransformAngles(hdgint,pitchint,rollint,
							intercepthdg,interceptpitch,interceptroll);

	rhdg = intercepthdg;
	rpitch = interceptpitch;
	rroll= interceptroll;
}

SLong ViewPoint::CockpitOrientation(Window* win,PVList* pvlp,SLong)
{

	SLong	howMany = 0;

	return (howMany);
}

void ViewPoint::GetThreatData(SWord& count,COORDS3D* pCoords,UByte* pColour,const SLong MAX_RANGE)
{
	MobileItemPtr ac=(MobileItemPtr)Manual_Pilot.ControlledAC2;

	if (!ac)
	{
		count=-1;
		return;
	}
	FPMATRIX tmat,*tmatp=&tmat;

	Nationality their_side=(ac->nationality==NAT_BLUE)?NAT_RED:NAT_BLUE;

	MobileItemPtr listp=ACList;

	_matrix.GenerateV(-ac->hdg,-ac->pitch,-ac->roll,tmatp);

	SWord max_blobs=count-1;

	count=-1;
#ifdef BOB_LINUX
	if (getenv("BOB_TRACE_THREAT")) {
		static unsigned long lastT = 0;
		unsigned long nowT = (unsigned long)time(0);
		if (nowT - lastT >= 2) {
			lastT = nowT;
			char buf[1600]; int n = 0, near = 0;
			for (MobileItemPtr lb = ACList; lb; lb = (lb == ACList) ? SAGList : NULL)
				for (MobileItemPtr p = lb; p; p = p->nextmobile) {
					double dxm = (p->World.X - ac->World.X) / 100.0, dym = (p->World.Y - ac->World.Y) / 100.0, dzm = (p->World.Z - ac->World.Z) / 100.0;
					if (p != ac && dxm * dxm + dym * dym + dzm * dzm < 4e8) near++;
				}
			n += snprintf(buf + n, sizeof buf - n, "[threat] t=%lu me=%u nat=%d tracked=%u mp=%d slot=%d near20km=%d:", nowT, (unsigned)ac->uniqueID.count,
			              (int)ac->nationality, trackeditem ? (unsigned)trackeditem->uniqueID.count : 0u, (int)_DPlay.Implemented, (int)_DPlay.mySlot, near);
			for (int k = 0; k < MAXPLAYERS && _DPlay.Implemented && n < (int)sizeof buf - 80; k++) {
				if (k == (int)_DPlay.mySlot || !(_DPlay.ActivePlayers & (1 << k)) || !_DPlay.AllocPacket[k]) continue;
				MobileItemPtr p = (MobileItemPtr)Persons2::ConvertPtrUID((UniqueID)_DPlay.AllocPacket[k]);
				if (!p) { n += snprintf(buf + n, sizeof buf - n, " %u/none", (unsigned)_DPlay.AllocPacket[k]); continue; }
				bool inList = false;
				for (MobileItemPtr lb = ACList; lb && !inList; lb = (lb == ACList) ? SAGList : NULL)
					for (MobileItemPtr q = lb; q && !inList; q = q->nextmobile) inList = q == p;
				double dxm = (p->World.X - ac->World.X) / 100.0, dym = (p->World.Y - ac->World.Y) / 100.0, dzm = (p->World.Z - ac->World.Z) / 100.0;
				double r = sqrt(dxm * dxm + dym * dym + dzm * dzm);
				const char* why = !inList ? "unlisted" : (p == (MobileItemPtr)Persons2::PlayerSeenAC || p == (MobileItemPtr)Persons2::PlayerGhostAC) ? "self" : p->Status.deadtime ? "dead" : r * 100 >= MAX_RANGE ? "far" : "listed";
				n += snprintf(buf + n, sizeof buf - n, " %u/ac/n%d/%.0fm/%s", (unsigned)p->uniqueID.count, (int)p->nationality, r, why);
			}
			fprintf(stderr, "%s\n", buf); fflush(stderr);
		}
	}
#endif
	for (MobileItemPtr listbase=ACList;listbase;listbase=(listbase==ACList)?SAGList:NULL)
		for (listp=listbase;listp!=NULL && count<max_blobs;listp=listp->nextmobile)
		{
#ifdef BOB_LINUX
			static int s_threatOld = -1; if (s_threatOld < 0) s_threatOld = getenv("BOB_THREAT_OLD") ? 1 : 0;
			const bool self = s_threatOld ? listp == (MobileItemPtr)trackeditem
			                              : (listp == ac || listp == (MobileItemPtr)Persons2::PlayerSeenAC || listp == (MobileItemPtr)Persons2::PlayerGhostAC);
			if (!self && !listp->Status.deadtime)
#else
			if (listp!=(MobileItemPtr)trackeditem && !listp->Status.deadtime)
#endif
			{

				IFShare dx,dy,dz;

				dx.i=listp->World.X-ac->World.X;
				dy.i=listp->World.Y-ac->World.Y;
				dz.i=listp->World.Z-ac->World.Z;

				_matrix.transform(tmatp,dx,dy,dz);

				SLong	irange;
				SWord	ihdg,ipitch;

				Math_Lib.Intercept(SLong(dx.f),SLong(dy.f),SLong(dz.f),irange,ihdg,ipitch);

				if (irange<MAX_RANGE)
				{
					++count;
					pCoords[count].X=SLong(dx.f);
					pCoords[count].Y=SLong(dy.f);
					pCoords[count].Z=SLong(dz.f);
					if (_DPlay.Implemented && _DPlay.GameType==DPlay::TEAMPLAY)
					{
						switch (AirStrucPtr(listp)->classtype->planetext)
						{
						case PT_SPIT_A:
						case PT_SPIT_B:
						case PT_HURR_A:
						case PT_HURR_B:
							pColour[count]=1;
							break;
						case PT_ME109:
						case PT_ME110:
						case PT_JU87:
							pColour[count]=0;
							break;
						}
					}
					else
					{
						pColour[count]=((FormationItemPtr)listp)->nationality==their_side?1:0;
					}
				}
			}
			
		}

#ifdef BOB_LINUX
	if (_DPlay.Implemented && _DPlay.csync) {
		static time_t s_lastCall = 0; static int s_said[MAXPLAYERS][2];
		time_t nowS = time(0);
		if (!s_lastCall || nowS - s_lastCall > 5) memset(s_said, 0, sizeof s_said);
		s_lastCall = nowS;
		for (int n = 0; n < MAXPLAYERS; n++) {
			if (n == (int)_DPlay.mySlot || !(_DPlay.ActivePlayers & (1 << n)) || !_DPlay.AllocPacket[n]) continue;
			AirStrucPtr p = (AirStrucPtr)Persons2::ConvertPtrUID((UniqueID)_DPlay.AllocPacket[n]);
			if (!p) { if (!s_said[n][1]) { s_said[n][1] = 1; fprintf(stderr, "[mpscope] player %d: no aircraft here for uid 0x%x -- NOT on the scope\n", n, (unsigned)_DPlay.AllocPacket[n]); fflush(stderr); } continue; }
			double dxm = (p->World.X - ac->World.X) / 100.0, dym = (p->World.Y - ac->World.Y) / 100.0, dzm = (p->World.Z - ac->World.Z) / 100.0;
			double r = sqrt(dxm * dxm + dym * dym + dzm * dzm);
			if (r * 100 >= MAX_RANGE) continue;
			bool inList = false;
			for (MobileItemPtr lb = ACList; lb && !inList; lb = (lb == ACList) ? SAGList : NULL)
				for (MobileItemPtr q = lb; q && !inList; q = q->nextmobile) inList = q == (MobileItemPtr)p;
			const bool on = inList && !p->Status.deadtime;
			if (s_said[n][on ? 0 : 1]) continue;
			s_said[n][on ? 0 : 1] = 1;
			if (on) fprintf(stderr, "[mpscope] player %d, aircraft 0x%x at %.0f m: on the enemy position indicator\n", n, (unsigned)p->uniqueID.count, r);
			else fprintf(stderr, "[mpscope] player %d, aircraft 0x%x at %.0f m: NOT on the indicator (in the lists %d, dead %d, destroyed %d, invisible %d)\n", n,
			             (unsigned)p->uniqueID.count, r, (int)inList, (int)p->Status.deadtime, (int)p->Status.deaded, (int)((MinAnimData*)p->Anim)->IsInvisible);
			fflush(stderr);
		}
	}
#endif
}

void ViewPoint::ReadJoystick(	SWord& swHdg,
								SWord& swPitch,
								SWord& swRoll,
								SWord& swZoom)
{
	if (	!flybytimeleft
		&&	Manual_Pilot.ControlledAC2
		&& ((drawSpecialFlags&VIEW_SPECIAL_MAP)==0)
		&&	!Land_Scape.gunnerDead	)
	{
		if (draw_frametime || !SHAPE.UsingRearGunner())
		{
 			swHdg=analview[JOY_HEAD];
			if (swHdg==0x8000)
				swHdg=0;
 			swPitch=analview[JOY_PITCH];
			if (swPitch==0x8000)
				swPitch=0;
 			swRoll=analview[JOY_ROLL];
			if (swRoll==0x8000)
				swRoll=0;
 			swZoom=analview[JOY_ZOOM];
			if (swZoom==0x8000)
				swZoom=0;
		}
	}
	else
		swHdg = swPitch = swRoll = swZoom = 0;
}

Bool ViewPoint::UseIdentityMatrix()
{
	if (viewdrawrtn==&ViewPoint::DrawInside &&
		currentviewrec==insideviewrec &&
		currentviewrec->hdg==ANGLES_0Deg &&
		currentviewrec->pitch==ANGLES_0Deg &&
		currentviewrec->roll==ANGLES_0Deg)
		return TRUE;

	return FALSE;

}

void ViewPoint::InitMap()
{
	trackeditem = currentvehicle;
	currentviewrec = maprec;
	bupviewdrawrtn = NULL;				
	viewdrawrtn = &ViewPoint::DrawMap;										
	drawpolypit = FALSE;
	drawmap = TRUE;

	drawSpecialFlags |= VIEW_SPECIAL_MAP;

	ReadJoystick(jhead,jpitch,jroll,jzoom);
	
	OverLay.SetToMapScreen();
}

void ViewPoint::InitMapAccel()
{
	trackeditem = currentvehicle;
	currentviewrec = maprec;
	bupviewdrawrtn = NULL;				
	viewdrawrtn = &ViewPoint::DrawMap;										
	drawpolypit = FALSE;
	drawmap = TRUE;

	drawSpecialFlags |= VIEW_SPECIAL_MAP;

	ReadJoystick(jhead,jpitch,jroll,jzoom);

	OverLay.SetToMapAccelScreen();
}

void ViewPoint::DrawMap()
{
	ViewCutType	temp = viewnum.viewcuttype;
	viewnum.viewcuttype = Instant;

	CopyPosition(trackeditem,this);

	World.Y = FT_20000;

	UpdateGlobalViewRec();										
	AddViewRec();
	UpdateGlobalHPR();											

	viewnum.viewcuttype = temp;
}

void ViewPoint::InitPrefs()
{
}

void ViewPoint::DrawPrefs()
{
}

void ViewPoint::List8Toggle()
{
	if (viewnum.viewmode!=VM_Map && !Accel() && !_DPlay.Implemented)
	{
		if (OverLay.pCurScr==NULL)
		{
			premapviewnum=viewnum;
			premapviewdrawrtn=viewdrawrtn;
			premapdrawpolypit=drawpolypit;
			premapviewrec=currentviewrec;

			viewnum.viewmode = VM_Map;
			viewsetuprtn = &ViewPoint::InitMap;
		}
	}
}

void ViewPoint::List9Toggle()
{
	if (viewnum.viewmode!=VM_Map && !Accel() && !_DPlay.Implemented)
	{
		if (OverLay.pCurScr==NULL)
		{
			premapviewnum=viewnum;
			premapviewdrawrtn=viewdrawrtn;
			premapdrawpolypit=drawpolypit;
			premapviewrec=currentviewrec;

			viewnum.viewmode = VM_Map;
			viewsetuprtn = &ViewPoint::InitMapAccel;
		}
	}
}

void	ViewPoint::SetReplayView(Bool	active)
{
	if (this)
	{
		drawSpecialFlags = VIEW_SPECIAL_NULL;

		if (active)
			drawSpecialFlags |= VIEW_SPECIAL_REPLAY;

		flybytimeleft = 0;
	}
}

void	ViewPoint::SetCheatItem(ItemPtr	itm)
{
	trackeditem2 = itm;

	trackeditem = itm;
	currentviewrec = outpadlockviewrec;
	bupviewdrawrtn = NULL;						
	viewdrawrtn = &ViewPoint::DrawOutPadlock;
	drawpolypit = FALSE;
	drawSpecialFlags -= (drawSpecialFlags & VIEW_SPECIAL_MAP);
	drawmap = FALSE;
}

void ViewPoint::ReturnFromMap()
{

	viewnum=premapviewnum;
	viewdrawrtn=premapviewdrawrtn;
	drawpolypit=premapdrawpolypit;
	currentviewrec=premapviewrec;
	straightback=TRUE;
	drawmap=FALSE;
	drawSpecialFlags-=(drawSpecialFlags&VIEW_SPECIAL_MAP);
}

void ViewPoint::ExecuteMapViewCommand(UByte k)
{
	viewcodeframetime=RealDrawFrameTime();
	switch (k)
	{
	case SEL_1:
		HandleRotate(ZR_RotRght);
		break;
	case SEL_2:
		HandleRotate(ZR_RotLft);
		break;
	case SEL_3:
		HandleZoom(ZR_ZoomOut);
		break;
	case SEL_4:
		HandleZoom(ZR_ZoomIn);
		break;
	case SEL_5:
		ResetZoomRotate((ZmRtFlags)NULL);
		trackviewrec->pitch = getenv("BOB_TOPDOWN") ? (ANGLES)(Angles)atoi(getenv("BOB_TOPDOWN")) : ANGLES_45Deg;
		break;
	default:
		break;
	}
}

void ViewPoint::UpdatePosWRTEye()
{
	if (trackeditem && trackeditem->Status.size>=MobileSize)
	{
		COORDS3D dummy,eye;
		MobileItemPtr mip=(MobileItemPtr)trackeditem;
		MobileItemPtr ip=new MobileItem;
		ip->Anim = trackeditem->Anim;
		ip->shape=mip->shape;
		ip->World=mip->World;
		ip->hdg=mip->hdg;
		ip->pitch=mip->pitch;
		ip->roll=mip->roll;

		SHAPE.GetEyePointAndHdg(ip,eye);

		ip->Anim=ANIM_NULL;
		delete ip;
		this->World.X=eye.X;
		this->World.Y=eye.Y;
		this->World.Z=eye.Z;
	}
}
void ViewPoint::Quit3D(ULong delay)
{
#ifndef	_NOQUITTIME_
	delay *= 10;

	if (	((quit3dtimer==QUIT3DNOTSET) || (delay < quit3dtimer))
		&& !_Replay.Playback)
		quit3dtimer=delay;
#endif
}

void ViewPoint::UnQuit3D()
{
	quit3dtimer=QUIT3DNOTSET;
	_DPlay.SimulateExitKey = FALSE;
	_DPlay.hitResurrect = false;
}

void ViewPoint::AnalogRead()
{
	int divfactor;

	_Analogue.usingMouseToPan=false;
	
	{
		if (!SHAPE.UsingRearGunner() || !InCockpit()) 
		{
	#ifdef NDEBUG

			analview[JOY_HEAD]=_Analogue.ReadPosition(AU_VIEWH);

			if (!(analview[JOY_HEAD]==-0x8000))
			{
				_Analogue.usingMouseToPan=true;
				if (_Analogue.tune[AU_VIEWH].aliased[AA_TT_REVERSE])
					analview[JOY_HEAD]=-analview[JOY_HEAD];
				if (viewnum.viewtarg!=VT_Unlocked)
					analview[JOY_HEAD]/=4;
			}

			analview[JOY_PITCH]=_Analogue.ReadPosition(AU_VIEWP);
			if (!(analview[JOY_PITCH]==-0x8000))
			{
				if (!_Analogue.tune[AU_VIEWP].aliased[AA_TT_REVERSE])
					analview[JOY_PITCH]=-analview[JOY_PITCH];
				if (viewnum.viewtarg!=VT_Unlocked)
					analview[JOY_PITCH]/=4;
				else
					analview[JOY_PITCH]/=2;
			}
	#else
			analview[JOY_HEAD]=0x8000;
			analview[JOY_PITCH]=0x8000;
	#endif
		}
		else
		{

			{
				analview[JOY_PITCH]=_Analogue.ReadPosition(AU_GUNP);
				if (!(analview[JOY_PITCH]==-0x8000))
				{
					_Analogue.usingMouseToPan=true;
					analview[JOY_PITCH]/=3;
					if (!_Analogue.tune[AU_GUNP].aliased[AA_TT_REVERSE])
						analview[JOY_PITCH]=-analview[JOY_PITCH];
				}
				analview[JOY_HEAD]=_Analogue.ReadPosition(AU_GUNH);
				if (!(analview[JOY_HEAD]==-0x8000))
				{
					analview[JOY_HEAD]/=3;

					if (_Analogue.tune[AU_GUNH].aliased[AA_TT_REVERSE])
						analview[JOY_HEAD]=-analview[JOY_HEAD];
				}

			}
		}
		{
 			analview[JOY_ROLL]=_Analogue.ReadPosition(AU_VIEWR);
			analview[JOY_ZOOM]=_Analogue.ReadPosition(AU_VIEWZ);
		}
	}
	for (int i=JOY_ZOOM;i>=JOY_HEAD;i--)
	{
		if (analview[i]==-0x8000) analview[i]=0;
	}
}

void ViewPoint::ClipToWorldLimits()
{
}

void	ViewPoint::GetControlView(SWord& angHdg, SWord& angPitch)
{
	angHdg = jhead + eyeHeading;
	angPitch = jpitch + eyePitch;
}

void	ViewPoint::GetControlViewNewEye(const SWord& nhdg, const SWord& npitch, SWord& angHdg, SWord& angPitch)
{
	eyeHeading = nhdg;
	eyePitch = npitch;

	GetControlView(angHdg,angPitch);
}

void ViewPoint::HandleHead(ZmRtFlags flags)
{
	if (!trackeditem2)
	{
		switch (flags)
		{
		case ZR_HeadDown:
			if (!eyeDeltaX)
			{
				currentviewrec->hdg = ANGLES_0Deg;
				currentviewrec->pitch = ANGLES_0Deg;

				jhead = jroll = 0;
				jpitch = -ANGLES_60Deg;
			}
		break;
		default:
			Persons2::PlayerSeenAC->fly.pModel->HandleHead(flags,draw_frametime,eyeDeltaX);
		break;
		}
	}
}

void	ViewPoint::SetDrawFrameTime(ULong&	dft)
{
	frameTimeMSecs = dft;
	draw_frametime = draw_frametimeMS = 0;
	realdraw_frametime = dft;
	if (FrameTime())
	{
		draw_frametime = dft / 10;
		if (!draw_frametime)	draw_frametime = 1;
		draw_frametimeMS = dft;
	}

	totaldraw_frametime += draw_frametime;

 	avFrameTimeTotMS += frameTimeMSecs;
	avFrameCnt++;
	if (avFrameCnt == 8)
	{
		avFrameTimeMS = avFrameTimeTotMS >> 3;
		avFrameTimeTotMS = avFrameTimeMS;
		avFrameCnt = 1;

		if (avFrameTimeMS)
			Trans_Obj.realFPS = 1000 / avFrameTimeMS;
	}
}

void ViewPoint::HandleGunner(ZmRtFlags flags)
{
	switch (flags)
	{
	case ZR_FrontGun:
		SHAPE.SwitchToRearGunner(Persons2::PlayerSeenAC,0);
	break;
	case ZR_TopGun:
		SHAPE.SwitchToRearGunner(Persons2::PlayerSeenAC,1);
	break;
	case ZR_BotGun:
		SHAPE.SwitchToRearGunner(Persons2::PlayerSeenAC,2);
	break;
	}
}

bool	ViewPoint::DoWeAbortTrack()
{
	bool	abortTrack = false;
	
	if (trackeditem2)
	{
		if (	(trackeditem2 != Persons2::PlayerSeenAC)
			&&	(trackeditem2 != this)
			&&	(trackeditem2->Status.size > WayPointSize)	)
		{
			bool	timeOut;
			bool	isAC;

			if (trackeditem2->Status.size == AIRSTRUCSIZE)
			{
				if (AirStrucPtr(trackeditem2)->fly.numinsag > 0)
				{
					if (	!trackeditem2->Status.deadtime
						&&	(AirStrucPtr(trackeditem2)->movecode != AUTOSAG_DESTROYED)	)
						return false;

					trackeditem2 = NULL;
					return true;
				}

				if (AirStrucPtr(trackeditem2)->movecode == AUTO_SPAREAC)
				{
					trackeditem2 = NULL;
					return true;
				}

				isAC = true;
				timeOut = (AirStrucPtr(trackeditem2)->fly.pModel->CrashTime >= PADLOCKTIMEOUT);
			}
			else
			{
				isAC = false;
				timeOut = false;
			}

			if (trackeditem2->Status.deadtime && !isAC)
			{
				trackeditem2 = NULL;
				abortTrack = true;
			}
			else
			{
				if (timeOut)
				{
					trackeditem2 = NULL;
					abortTrack = true;
				}
				else
				{
					if (trackeditem2->Anim != NULL)
					{
						MinAnimData*	mad = (MinAnimData*) trackeditem2->Anim;
						if (	(	(mad->itemstate >= DYING) && !isAC)
							||	(mad->IsInvisible == 1)	)
						{
							trackeditem2 = NULL;
							abortTrack = true;
						}
					}
				}
			}
		}

		if (abortTrack)
		{
			switch (viewnum.viewtarg)
			{
			case VT_WayPoint:
			{
				if (trackeditem && (trackeditem->Status.size == AIRSTRUCSIZE))
					currentwaypoint=getnext(AirStrucPtr(trackeditem),currentwaypoint);
				else
					currentwaypoint = NULL;
			}
			break;
			case VT_GroundTarg:
			{
				if (currentgndtargitem)
					NextGroundTarget();
			}
			break;
			}
		}
	}
	else
		abortTrack = true;

	return abortTrack;
}

void ViewPoint::HandleNull(ZmRtFlags flags)
{
}

void	ViewPoint::FocusCockpit()
{
	if (	this 
		&&	drawpolypit
		&&	Manual_Pilot.ControlledAC2
		&&	(Manual_Pilot.ControlledAC2->classtype->aerobaticfactor != AEROBATIC_LOW)	)
	{
		currentviewrec->hdg = ANGLES_0Deg;
		currentviewrec->pitch = Angles(-ANGLES_20Deg);
	}
}

inline	void	ViewPoint::CalcSmoothAngle(const ANGLES	tempangle,ANGLES& actualangle)
{
	UWord	tempangle_pos;
	SWord	tempangle_sign;


	Math_Lib.Pos (SWord(tempangle),tempangle_pos,tempangle_sign);
		
	ULong maxdelta;
 	if (frameTimeMSecs > (avFrameTimeMS<<1))
 		maxdelta = (avFrameTimeMS<<1);
 	else
		maxdelta = frameTimeMSecs;

	maxdelta *= rotate_rate * 2;

	if((!trackeditem2) && (tempangle_pos < rotate_rate * smooth_time))
	{
		Float	maxout = (Float(maxdelta)*Float(tempangle_pos))/Float(rotate_rate * smooth_time);

		maxdelta = fastMath.DoubleToULong(maxout);
	}

	if(tempangle_pos > ANGLES_90Deg)
		maxdelta *= 2;

	if(tempangle_pos > maxdelta)
		tempangle_pos = maxdelta;

	if (tempangle_sign==MathLib::NEGATIVE)
		actualangle += Angles(tempangle_pos);
	else
		actualangle -= Angles(tempangle_pos);

}

void	ViewPoint::InitPadlockedItem()
{
	if (	trackeditem2
		&&	(trackeditem2 != this)
		&&	(trackeditem2->Status.size >= ITEMSIZE)
		&&	(ItemPtr(trackeditem2)->Anim == NULL)	)
	{
		SHAPE.SetAnimData(trackeditem2);
	}
}

void	ViewPoint::AddHeadOffset(const SLong	dx, const SLong	dy)
{
	currentviewrec->hdg += Angles((frameTimeMSecs * dx)>>5);
	currentviewrec->pitch -= Angles((frameTimeMSecs * dy)>>5);
}

void	ViewPoint::ForceToOutside()
{
	ViewCutType	oldvct=viewnum.viewcuttype;
	viewnum.viewcuttype=Instant;

	if (viewnum.viewmode==VM_Inside)
	{				
		viewnum.viewmode=VM_Track;

		InitTrack();
		DrawTrack();
	}

	viewnum.viewcuttype=oldvct;
}

void ViewPoint::HandleGunnerRotate(ZmRtFlags flags)
{
	if (!drawpolypit)
		HandleRotate(flags);
}

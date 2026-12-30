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

#ifndef	NDEBUG
#define _SHOWCURTILENUM
#define _SHOWFRAMETIME
#define _SHOW_FREE_RAM
#define _SHOW_RAM_PERCENT
#endif

#define SCREENSHOT_STILLS 0
#define SCREENSHOT_VIDEO 1
#define SCREENSHOT_PANORAMIC 2

#define SCREENSHOT_MODE SCREENSHOT_STILLS

#define	OFFLEFT	0x00000001
#define	OFFRIGHT 0x00000002
#define OFFTOP 0x00000004
#define OFFBOTTOM 0x00000008

enum	ImageMapNumber : int;
#if defined(BOB_LINUX)
#define F_BATTLE
#include "DOSDEFS.H"
#include "FILES.G"
#include "CSTRING.H"
#endif
#include <afxctl.h>
#include	<afxwin.h>
#include "DOSDEFS.H"
#define	F_BATTLE
#include	"FILES.G"
#include "FILEMAN.H"
#include "POLYGON.H"
#include "IMAGEMAP.G"
#include "VIEWSEL.H"
#include "OVERLAY.H"
#include "KEYTEST.H"
#include	"SAVEGAME.H"
#include <stdio.h>
#include "../MFC/RESOURCE.H"
#include "ANALOGUE.H"
#include "CSTRING.H"
#include "FLYMODEL.H"
#include "LANDSCAP.H"
#include	"RCHATTER.H"
#include	"MESSENGN.H"
#include	"CSTRING.H"
#include "AI.H"
#include "GAMESET.H"
#include "GRID.H"
#include "BSTREAM.H"
#include "STUB3D.H"
#include	<mbstring.h>
#include "3DCODE.H"
#include "3DCOM.H"
#include	"WINMOVE.H"
#include	"PERSONS2.H"
#include	"REPLAY.H"
#include	"FASTMATH.H"
#include	"TRANSITE.H"
#include	"BOBHISTG.H"

const ULong ONE_SECOND_TIME = 1000;
extern	CDC g_OffScreenDC;
extern CFont* (g_AllFonts[][4]);
static ULong vsets[16]=
{
	0x00000000,0x000000ff,0x0000ff00,0x0000ffff,
	0x00ff0000,0x00ff00ff,0x00ffff00,0x00ffffff,
	0xff000000,0xff0000ff,0xff00ff00,0xff00ffff,
	0xffff0000,0xffff00ff,0xffffff00,0xffffffff
};

extern bool fNot16bit;

const ULong NO_BACKGROUND_WIPE=0x00000000;
const ULong WIPE_ALPHA_MASK=0xFF000000;
const ULong GLASS_GREY_COLOUR=0x7F1F1F1F;
const ULong GLASS_COLOUR=GLASS_GREY_COLOUR;
const ULong TEXT_NORMAL=0xFF00FF00;
const ULong TEXT_HI=0xFFFF0000;
const ULong TEXT_GREYED=0xFF1F7F1F;
const ULong TEXT_MAP_BLACK=0xFF000000;
const ULong TEXT_MAP_WHITE=0xFFFFFFFF;
const ULong ICON_BACK_COLOUR=0xFFFFFFFF;

const ULong INFO_BAR_COL=0x404040;
const UByte INFO_BAR_ALPHA=200;

#define SET_WIPE_TEXTURE(p1) ULong((p1)&0xFFFF)
#define GET_WIPE_TEXTURE(p1) SWord((p1)&0xFFFF)

static int doneonce=0;
#if BOB_LINUX
extern "C" int bob_help_copy(char (*out)[96], int maxlines);
#endif
SWord scanX,scanY;


#ifndef	NDEBUG
static	char	shpdebug[256];
#endif

struct OString
{
	char* text;
	ULong resID;
	OString(ULong id=-1L) {text=NULL;resID=id;}
};


inline Colour MAKE_SOFT_COL(ULong inp)
{
	if (inp==TEXT_NORMAL || inp==TEXT_GREYED || inp==TEXT_MAP_WHITE || inp==ICON_BACK_COLOUR)
		return WHITE;
	if (inp==TEXT_HI)
		return RED;
	if (inp==TEXT_MAP_BLACK)
		return BLACK;
	return WHITE;
}

static OString OSpeedText(IDS_INFOPANEL_SPEED);
static OString OAltitudeText(IDS_ALT);
static OString OMachText(IDS_MACH);
#if BOB_LINUX
extern const DistanceFactors& bob_units_dist(int);
extern const AltitudeFactors& bob_units_alt(int);
extern const SpeedFactors& bob_units_speed(int);
static int OvNational()
{
	static int on = -1;
	if (on < 0) { extern int rowan_bdg_int(const char*, int); on = rowan_bdg_int("USE_NATIONAL_UNITS", 0); }
	if (!on || !Persons2::PlayerSeenAC) return -1;
	return (Persons2::PlayerSeenAC->nationality == NAT_LUF) ? 0 : 1;
}
static const DistanceFactors& OvDist()	{ int n = OvNational(); return n < 0 ? Save_Data.dist : bob_units_dist(n); }
static const AltitudeFactors& OvAlt()	{ int n = OvNational(); return n < 0 ? Save_Data.alt : bob_units_alt(n); }
static const SpeedFactors& OvSpeed()	{ int n = OvNational(); return n < 0 ? Save_Data.speed : bob_units_speed(n); }
#define OV_DIST		OvDist()
#define OV_ALT		OvAlt()
#define OV_SPEED	OvSpeed()
#else
#define OV_DIST		Save_Data.dist
#define OV_ALT		Save_Data.alt
#define OV_SPEED	Save_Data.speed
#endif
static OString OAmmoText(IDS_GUNAMMO);		 
static OString OHdgText(IDS_HDG);
static OString OThrustText(IDS_THRUST);
static OString OFrameTimeText(IDS_FRAMES_SEC);
static OString ORangeText(IDS_INFOPANEL_RANGE);
static OString ORelBrgText(IDS_RELBRG);
static OString ORelAltText(IDS_RELALT);
static OString OUnitsMeters(IDS_M_SH);
static OString OUnitsFeet(IDS_FT_ABBR);
static OString OViewee(IDS_VIEWEE);
static OString OViewType(IDS_INFOPANEL_VIEW);
static OString OViewInfo2(IDS_VIEWREQUESTEDNOTAVAILABLE);
static OString OViewResetView(IDS_INFOPANEL_PLAYER);
static OString OViewEnemyView(IDS_ENEMY);
static OString OViewFrndView(IDS_FRIENDLY);
static OString OViewGrndTView(IDS_INFOPANEL_TARGET);
static OString OViewWayptView(IDS_INFOPANEL_WAYPOINT);
static OString OViewMessage(IDS_MESSAGE);
static OString OViewResetEnemyView=OViewEnemyView;
static OString OViewResetFrndView=OViewFrndView;
static OString OViewResetGrndTView=OViewGrndTView;
static OString OViewResetWayptView=OViewWayptView;
static OString OViewResetMessage=OViewMessage;
static OString OViewInsidePadTog(IDS_PADLOCK);
static OString OViewInsideFwdTog(IDS_INSIDELOOKFORWARDS);
static OString OViewInsideTog(IDS_INSIDE);
static OString OViewOutsidePadTog=OViewInsidePadTog;
static OString OViewOutsideTog(IDS_TRACK);
static OString OViewOutsideRevPadTog(IDS_OUTSIDEREVERSEDPADLOCK);
static OString OViewSatelliTog(IDS_SATELLITE);
static OString OViewNrSatelliTog(IDS_NEARSATELLITE);
static OString OViewFlyByTog(IDS_FLYBY);
static OString OViewChaseTog(IDS_CHASE);
static OString OViewCheatTog(IDS_NOCOCKPIT);

inline bool IsWide(SLong pwdth) {return pwdth<640?false:true;}
inline bool IsExtraWide(SLong pwidth) {return pwidth<=800?false:true;}

static OString* OInfoPanelText[]=
{
	&OSpeedText,
	&OAltitudeText,
	&OMachText,
	&OAmmoText,
	&OHdgText,
	&OThrustText,
	&OFrameTimeText,
	&ORangeText,
	&ORelBrgText,
	&ORelAltText,
	&OUnitsMeters,
	&OUnitsFeet,
	&OViewee,
	&OViewType,
	&OViewInfo2,
	&OViewResetView,
	&OViewEnemyView,
	&OViewFrndView,
	&OViewGrndTView,
	&OViewWayptView,
	&OViewMessage,
	&OViewResetEnemyView,
	&OViewResetFrndView,
	&OViewResetGrndTView,
	&OViewResetWayptView,
	&OViewResetMessage,
	&OViewInsidePadTog,
	&OViewInsideFwdTog,
	&OViewInsideTog,
	&OViewOutsidePadTog,
	&OViewOutsideTog,
	&OViewOutsideTog,
	&OViewSatelliTog,
	&OViewNrSatelliTog,
	&OViewFlyByTog,
	&OViewChaseTog,
	&OViewCheatTog
};

const SLong _NumInfoTexts=sizeof(OInfoPanelText)/sizeof(OString*);

OString* listViewee[]=
{
	&OViewResetView,	
	&OViewEnemyView,	
	&OViewFrndView,	
	&OViewGrndTView,	
	&OViewWayptView,	
	&OViewMessage,
	&OViewResetEnemyView,
	&OViewResetFrndView,	
	&OViewResetGrndTView,
	&OViewResetWayptView,
	&OViewResetMessage
};

OString* listViewType[]=
{
	&OViewInsidePadTog,
	&OViewInsideTog,
	&OViewOutsidePadTog,
	&OViewOutsideTog,
	&OViewOutsideTog,
	&OViewSatelliTog,
	&OViewNrSatelliTog,
	&OViewFlyByTog,
	&OViewChaseTog,
	&OViewCheatTog,
	&OViewCheatTog,
	&OViewCheatTog,
	&OViewCheatTog
};

const SWord VIEWEE_LIST_SIZE=sizeof(listViewee)/sizeof(OString*);
const SWord VIEWTYPE_LIST_SIZE=sizeof(listViewType)/sizeof(OString*);

class COverlay OverLay;

struct COORDS2D
{
	SWord x,y;
};

struct RECT2D
{
	SWord x,y,w,h;
};

struct IMAGEDEF
{
  	ImageMapNumber imageNo;
	RECT2D mappingCoords;
};

struct ICON
{
	RECT2D hitBox;
	IMAGEDEF unclicked;
	IMAGEDEF clicked;
};

const SWord HALF_WIDTH_640=320;
const SWord HALF_HEIGHT_640=320;	
const Float FHALF_WIDTH=Float(HALF_WIDTH_640);

const SWord REPLAY_BAR_WIDTH=640;
const SWord REPLAY_BAR_HEIGHT=64;

const Colour REPLAY_BAR_COLOR=Colour(4);

const SWord ICON_WIDTH=32;
const SWord ICON_HEIGHT=32;
const SWord ICON_SPACING=ICON_WIDTH+2;

ICON replayPanel=
{	{ICON_SPACING*11,0,ICON_WIDTH*4,ICON_HEIGHT},
	{RPLYICNSNO,{0,ICON_HEIGHT*3,(4*ICON_WIDTH)-1,ICON_HEIGHT-1}},
	{RPLYICNSNO,{0,ICON_HEIGHT*3,(4*ICON_WIDTH)-1,ICON_HEIGHT-1}}
};

ICON replayIcon[]=
{
	{	{0,0,ICON_WIDTH,ICON_HEIGHT},
		{RPLYICNSNO,{0,0,ICON_WIDTH-1,ICON_HEIGHT-1}},
		{RPLYICNSNO,{0,0,ICON_WIDTH-1,ICON_HEIGHT-1}}
	},
	{	{ICON_SPACING,0,ICON_WIDTH,ICON_HEIGHT},
		{RPLYICNSNO,{ICON_WIDTH,0,ICON_WIDTH-1,ICON_HEIGHT-1}},
		{RPLYICNSNO,{ICON_WIDTH,0,ICON_WIDTH-1,ICON_HEIGHT-1}}
	},
	{	{ICON_SPACING*2,0,ICON_WIDTH,ICON_HEIGHT},
		{RPLYICNSNO,{2*ICON_WIDTH,0,ICON_WIDTH-1,ICON_HEIGHT-1}},
		{RPLYICNSNO,{2*ICON_WIDTH,0,ICON_WIDTH-1,ICON_HEIGHT-1}}
	},
	{	{ICON_SPACING*3,0,ICON_WIDTH,ICON_HEIGHT},
		{RPLYICNSNO,{3*ICON_WIDTH,0,ICON_WIDTH-1,ICON_HEIGHT-1}},
		{RPLYICNSNO,{3*ICON_WIDTH,0,ICON_WIDTH-1,ICON_HEIGHT-1}}
	},
	{	{ICON_SPACING*4,0,ICON_WIDTH,ICON_HEIGHT},
		{RPLYICNSNO,{ICON_WIDTH,ICON_HEIGHT,ICON_WIDTH-1,ICON_HEIGHT-1}},
		{RPLYICNSNO,{ICON_WIDTH,ICON_HEIGHT,ICON_WIDTH-1,ICON_HEIGHT-1}}
	},
	{	{ICON_SPACING*5,0,ICON_WIDTH,ICON_HEIGHT},
		{RPLYICNSNO,{2*ICON_WIDTH,2*ICON_HEIGHT,ICON_WIDTH-1,ICON_HEIGHT-1}},
		{RPLYICNSNO,{2*ICON_WIDTH,2*ICON_HEIGHT,ICON_WIDTH-1,ICON_HEIGHT-1}}
	},
	{	{ICON_SPACING*6,0,ICON_WIDTH,ICON_HEIGHT},
		{RPLYICNSNO,{2*ICON_WIDTH,ICON_HEIGHT,ICON_WIDTH-1,ICON_HEIGHT-1}},
		{RPLYICNSNO,{ICON_WIDTH,2*ICON_HEIGHT,ICON_WIDTH-1,ICON_HEIGHT-1}}
	},
	{	{ICON_SPACING*7,0,ICON_WIDTH,ICON_HEIGHT},
		{RPLYICNSNO,{3*ICON_WIDTH,ICON_HEIGHT,ICON_WIDTH-1,ICON_HEIGHT-1}},
		{RPLYICNSNO,{3*ICON_WIDTH,ICON_HEIGHT,ICON_WIDTH-1,ICON_HEIGHT-1}}
	},
	{	{ICON_SPACING*8,0,ICON_WIDTH,ICON_HEIGHT},
		{RPLYICNSNO,{0,2*ICON_HEIGHT,ICON_WIDTH-1,ICON_HEIGHT-1}},
		{RPLYICNSNO,{0,2*ICON_HEIGHT,ICON_WIDTH-1,ICON_HEIGHT-1}}
	},
	{	{ICON_SPACING*9,0,ICON_WIDTH,ICON_HEIGHT},
		{RPLYICNSNO,{ICON_WIDTH,2*ICON_HEIGHT,ICON_WIDTH-1,ICON_HEIGHT-1}},
		{RPLYICNSNO,{ICON_WIDTH,2*ICON_HEIGHT,ICON_WIDTH-1,ICON_HEIGHT-1}}
	}
};

bool fMouseDisabled;
int active_lines;

const SWord POINTER_WIDTH=32;
const SWord POINTER_HEIGHT=32;

struct TEXTDEF
{
 	COORDS2D pos;
	char* text;
};

SWord TOPLINE_Y=0;
SWord TOPLINE_Y2=0;
SWord TOPLINE_Y3=0;
SWord TOPLINE_YY=0;
const SWord ALTITUDE_X	=  0;	
const SWord HDG_X		= 1;
const SWord SPEED_X		= 2;
const SWord THRUST_X	= 3;
const SWord AMMO_X		= 4;
const SWord MACH_X		= 5;

typedef SWord	LangXOffsets[6];

enum	LangNames {
	LI_ENGLISH	=	0,
	LI_FRENCH,
	LI_GERMAN,
	LI_SPANISH,
	LI_ITALIAN,
	LI_RUSSIAN,
	LI_JAPANESE,
	LI_MAX
};

static	char*	lang_name[] =
{
	"english",
	"french",
	"german",
	"spanish",
	"italian",
	"russian",
	"japanese"
};

int	g_languageIndex = LI_ENGLISH;

static	LangXOffsets	x_offsets[] =
{
	{10,110,190,310,410,0},
	{10,110,190,310,410,0},
	{10,110,190,310,420,0},
	{4,130,214,340,415,0},
	{10,120,210,350,450,0},
	{10,110,190,310,410,0},
	{10,110,190,310,410,0}

};

const SWord CHAR_WH=16;
const SWord CHAR_SPACING=8;

const SWord MESSAGE_X=0;

const SWord VIEWEE_X=0;
const SWord VIEWTYPE_X=212-20;

const SWord VIEWEETXT_X=56;
const SWord VIEWTYPETXT_X=VIEWTYPE_X+40;

const SWord TRGRNGTXT_X=VIEWTYPETXT_X+60;
const SWord TRGBRGTXT_X=TRGRNGTXT_X+100;
const SWord TRGALTTXT_X=TRGBRGTXT_X+100;

void	COverlay::FindLanguage()
{
	char*	resourcelanguagewidths=LdStr(IDS_INFOPANELWIDTHS);
	if (resourcelanguagewidths && resourcelanguagewidths[0])
	{
		g_languageIndex=0;
		int curroffset=0;
		for (int i=0;i<MACH_X;i++)
		{
			curroffset+=(UByte)resourcelanguagewidths[i];
			x_offsets[0][i]=curroffset;	
		}
	}
	else
	{
		char*	theName = File_Man.namenumberedfile(FIL_RCHAT_SCRIPT_TABLE);
		if (theName)
		{
			char	tmpname[256];
			int		stringlen = strlen(theName);

			if (stringlen > 18)
			{
				char*	langname = tmpname;

				strcpy(tmpname,theName);
				
				tmpname[stringlen-18] = 0;

				for (int i=stringlen-19; i > 0; i--)
				{
					if (	(tmpname[i] == '\\')
						||	(tmpname[i] == ':')	)
					{
						langname = &tmpname[i+1];
						break;
					}
				}

				for (int i=0; i < LI_MAX; i++)
				{
					if (stricmp(lang_name[i],langname)==0)
					{
						g_languageIndex = i;
						break;
					}
				}
			}
		}
	}
	delete [] resourcelanguagewidths;
}

void COverlay::DrawWholeScreen()
{

}

void COverlay::GetSurfaceDimensions(SLong& w,SLong& h)
{
	ROWANSURFACEDESC rsd;
	rsd.dwSize=sizeof(rsd);
	g_lpLib3d->GetSurfaceDesc(&rsd);
	w=SLong(rsd.dwWidth);
	h=SLong(rsd.dwHeight);
}

void COverlay::DrawInfoBar()
{
	active_lines=0;

	if (pCurScr==&mapViewScr) 
		return;

	if (Key_Tests.KeyPress3d(HUDTOGGLE))
	{
		if (Save_Data.gamedifficulty[GD_HUDINSTACTIVE])
			Save_Data.gamedifficulty%=GD_HUDINSTACTIVE;
		else
			Save_Data.gamedifficulty|=GD_HUDINSTACTIVE;
	}

	g_lpLib3d->PushMatrix(MATRIX_OBJECT);
	g_lpLib3d->PushMatrix(MATRIX_VIEWER);
	g_lpLib3d->PushMatrix(MATRIX_PROJECTION);

	g_lpLib3d->LoadIdentity(MATRIX_OBJECT);
	g_lpLib3d->LoadIdentity(MATRIX_VIEWER);
	g_lpLib3d->LoadIdentity(MATRIX_PROJECTION);

	g_lpLib3d->GiveHint(HINT_2DRENDER);

	if (Manual_Pilot.ControlledAC2)
	{
		if (Save_Data.gamedifficulty[GD_HUDINSTACTIVE])
		{
			DoThreat();
			DoArtHoriz();
		}
		DoCheatBox();
	}

	CrossHair();

	if (!(Save_Data.infoLineCount==0 && messageTimer==0))
	{
		messageTimer-=pvp->RealFrameTime();
		if (messageTimer<0)
			messageTimer=0;
	
		COORDS2D* pointList;
		Save_Data.infoLineCount%=INFOLINESMAX;
	
		SLong box_height;
		
		GetSurfaceDimensions(physicalWidth,physicalHeight);
	
		if (!fIsWide)	box_height=10;
		else			box_height=18;
	
		longDistUnitStr=LdStr(OV_DIST.longabbr);
		shortDistUnitStr=LdStr(OV_DIST.mediumabbr);
		heightUnitStr=LdStr(OV_ALT.mediumabbr);
		speedUnitStr=LdStr(OV_SPEED.perhrabbr);
	
		PreFormatViewText();
	
		if (TestMessageText())
		{
			SWord local_box_height=0;
	
			if (Save_Data.infoLineCount==1) 
			{
				local_box_height+=box_height;
			}
			else if (Save_Data.infoLineCount==2)
			{
				if (fTwoLines)
					local_box_height+=box_height<<1;
				else
					local_box_height+=box_height;
			}
	
			if (messageTimer && (Save_Data.gamedifficulty[GD_DISPLAYMESSAGES] || !otherText->IsEmpty()))
			{
				local_box_height+=box_height;
				if (otherText->IsEmpty() && !msgText[1].IsEmpty())	local_box_height+=box_height;
			}
			g_lpLib3d->SetGlobal( TOGGLE_GLOBAL2DZDEPTH, 1 );
#if BOB_LINUX
			static int bdgBg = -1; static ULong bdgCol = TEXT_MAP_WHITE;
			if (bdgBg < 0)
			{
				extern int rowan_bdg_int(const char*, int); extern const char* rowan_bdg_text(const char*);
				bdgBg = rowan_bdg_int("SHOW_INFOLINE_BACKGROUND", 1);
				if (const char* c = rowan_bdg_text("INFOLINE_COLOUR")) bdgCol = ULong(strtoul(c, NULL, 16));
				if (getenv("BOB_TRACE_INFOLINE")) fprintf(stderr, "[infoline] colour 0x%08lx background %s\n", (unsigned long)bdgCol, bdgBg ? "on" : "off");
			}
			const bool msgs = messageTimer && (Save_Data.gamedifficulty[GD_DISPLAYMESSAGES] || !otherText->IsEmpty());
			if (bdgBg || msgs)
#endif
			SmokedGlassBox(0,physicalHeight-local_box_height,physicalWidth,local_box_height,INFO_BAR_COL,INFO_BAR_ALPHA);
#if BOB_LINUX
			g_lpLib3d->SetFontColour(msgs ? TEXT_MAP_WHITE : bdgCol);
#else
			g_lpLib3d->SetFontColour(TEXT_MAP_WHITE);
#endif
		}

		g_lpLib3d->SetGlobal( TOGGLE_GLOBAL2DZDEPTH, ULong(0) );

		TOPLINE_Y=physicalHeight-box_height+1;
		TOPLINE_Y2=TOPLINE_Y-box_height;
		TOPLINE_Y3=TOPLINE_Y2-box_height;
	
		if (Save_Data.infoLineCount==2 && fTwoLines)
		{
			TOPLINE_YY=TOPLINE_Y;
			TOPLINE_Y-=box_height;
			TOPLINE_Y2-=box_height;
			TOPLINE_Y3-=box_height;
		}
		active_lines=Save_Data.infoLineCount!=0?1:0;
	
		if (messageTimer && (Save_Data.gamedifficulty[GD_DISPLAYMESSAGES] || !otherText->IsEmpty()))
		{
			if (!active_lines)
			{
				TOPLINE_Y3=TOPLINE_Y2;
				TOPLINE_Y2=TOPLINE_Y;
			}
			DrawMessageText();
			active_lines+=msgText[1].IsEmpty()?1:2;
		}
	
		switch (Save_Data.infoLineCount)
		{
			case 2:
			DrawViewText();
			if (fTwoLines) active_lines++;
			break;
			case 1:			
			DrawTopText();
			break;
		}
		delete[]longDistUnitStr;
		delete[]shortDistUnitStr;
		delete[]heightUnitStr;
		delete[]speedUnitStr;
		active_lines*=box_height;
	}
#if BOB_LINUX
	{
		static char hl[8][96]; int n=bob_help_copy(hl,8);
		if (n>0 && Manual_Pilot.ControlledAC2)
		{
			GetSurfaceDimensions(physicalWidth,physicalHeight);
			const SLong bh=fIsWide?18:10;
			SLong w=0; for (int i=0;i<n;i++) { SLong l=SLong(strlen(hl[i])); if (l>w) w=l; }
			w=w*(fIsWide?9:6)+16;
			const SLong x0=physicalWidth/40, y0=physicalHeight/20;
			g_lpLib3d->SetGlobal( TOGGLE_GLOBAL2DZDEPTH, 1 );
			SmokedGlassBox(x0,y0,w,bh*n+8,INFO_BAR_COL,INFO_BAR_ALPHA);
			g_lpLib3d->SetGlobal( TOGGLE_GLOBAL2DZDEPTH, ULong(0) );
			for (int i=0;i<n;i++)
			{
				g_lpLib3d->SetFontColour(i==0?ULong(0xFFFFE040):TEXT_MAP_WHITE);
				SWord x=SWord(x0+8), y=SWord(y0+4+bh*i);
				PrintAt2(x,y,hl[i]);
			}
			g_lpLib3d->SetFontColour(TEXT_MAP_WHITE);
		}
	}
#endif
	g_lpLib3d->GiveHint(HINT_3DRENDER);
	g_lpLib3d->PopMatrix(MATRIX_OBJECT);
	g_lpLib3d->PopMatrix(MATRIX_VIEWER);
	g_lpLib3d->PopMatrix(MATRIX_PROJECTION);
}

void COverlay::DrawTopText()
{

	SLong speed2,altitude2; float speedey;

	altitude2=(altitude*305)/OV_ALT.mediummm;
	speedey = float(speed) * OV_SPEED.mmpcs2perhr;
	speed2=SLong(speedey);

	char temp[128];
	SWord xpos=0;

#ifndef	NDEBUG
	if (Three_Dee.shapecheat || diagnosticstring[0])
	{
		if (!diagnosticstring[0])
			PrintAt2(xpos,TOPLINE_Y,shpdebug);
		else
			PrintAt2(xpos,TOPLINE_Y,diagnosticstring);
	}
	else
	{
#endif
#ifndef	_XYCHEAT_

	if (getenv("BOB_TRACE_HUD")) {
		static long _nh = 0;
		if ((_nh++ % 120) == 0) {
			fprintf(stderr, "[hud] alt=%ld%s hdg=%d speed=%ld%s thrust=%d\n",
			        (long)altitude2, heightUnitStr, (int)heading, (long)speed2, speedUnitStr,
			        (int)thrust);
			fflush(stderr);
		}
	}
	sprintf(temp, "%s %5d%s", OAltitudeText.text, altitude2, heightUnitStr);
	xpos = x_offsets[g_languageIndex][ALTITUDE_X];
	PrintAt2(xpos, TOPLINE_Y, temp);

	sprintf(temp, "%s %3d", OHdgText.text, heading);
	xpos = x_offsets[g_languageIndex][HDG_X];
	PrintAt2(xpos, TOPLINE_Y, temp);

	sprintf(temp, "%s %3d%s", OSpeedText.text, speed2, speedUnitStr);
	xpos = x_offsets[g_languageIndex][SPEED_X];
	PrintAt2(xpos, TOPLINE_Y, temp);

#if BOB_LINUX
	static int hidePower = -1, hideAmmo = -1;
	if (hidePower < 0) { extern int rowan_bdg_int(const char*, int); hidePower = rowan_bdg_int("HIDE_POWER_INFO", 0);
	                     hideAmmo = rowan_bdg_int("HIDE_AMMO_COUNTER", 0); }
	if (!hidePower)
#endif
	{
	sprintf(temp, "%s %3d", OThrustText.text, thrust);
	xpos = x_offsets[g_languageIndex][THRUST_X];
	PrintAt2(xpos, TOPLINE_Y, temp);
	}

#if BOB_LINUX
	if (!hideAmmo || (Persons2::PlayerSeenAC && Persons2::PlayerSeenAC->classtype->planetext == PT_ME110))
#endif
	{
	sprintf(temp, "%s %4d", OAmmoText.text, ammocount);
	xpos = x_offsets[g_languageIndex][AMMO_X];
	PrintAt2(xpos, TOPLINE_Y, temp);
	}

#else
	PrintAt2(xpos,TOPLINE_Y,hitlinestr);
#endif
#ifndef	NDEBUG
	}
#endif

}

inline bool COverlay::TestMessageText()
{
	if (!otherText->IsEmpty()) return true;
	if (Save_Data.gamedifficulty[GD_DISPLAYMESSAGES])
	{
		if (messageTimer!=0 && !msgText[0].IsEmpty()) return true;
	}
 	if (Save_Data.infoLineCount!=0) return true;
 	return false;
}

void COverlay::DrawMessageText()
{
	SWord xpos=MESSAGE_X;
	if (!otherText->IsEmpty())
	{
		PrintAt2(xpos,TOPLINE_Y2,const_cast<char*>(LPCTSTR(otherText[0])));
	}
	else if (!_MsgBuffer.nothingatall)
	{
		if (!msgText[1].IsEmpty())
		{
			PrintAt2(xpos,TOPLINE_Y3,const_cast<char*>(LPCTSTR(msgText[0])));
			xpos=MESSAGE_X;
			PrintAt2(xpos,TOPLINE_Y2,const_cast<char*>(LPCTSTR(msgText[1])));
		}
		else
			PrintAt2(xpos,TOPLINE_Y2,const_cast<char*>(LPCTSTR(msgText[0])));
	}
	else if (messageTimer!=0) messageTimer=0;
}

void COverlay::PreFormatViewText()
{
	GetSurfaceDimensions(physicalWidth,physicalHeight);

	SLong	vieweeLen=0,
			viewTypeLen=0,
			i,j,
			totalLen;

	fTwoLines=false;

	if (Save_Data.infoLineCount!=2)
		return;

	const	SLong bigSpaceLen=StrPixelWidthPadded("      ")>>1;
	const	SLong smallSpaceLen=bigSpaceLen>>1;
	const	SLong vieweeTextLen=StrPixelWidthPadded(OViewee.text);
	const	SLong viewTypeTextLen=StrPixelWidthPadded(OViewType.text);
	const	SLong rangeTextLen=StrPixelWidthPadded(ORangeText.text);
	const	SLong relBrgTextLen=StrPixelWidthPadded(ORelBrgText.text);
	const	SLong relAltTextLen=StrPixelWidthPadded(ORelAltText.text);
	const	SLong rangeUnitsLen=(i=StrPixelWidthPadded(shortDistUnitStr))>
								(j=StrPixelWidthPadded(longDistUnitStr))?
								i:j;
	const	SLong relBrgUnitsLen=0;
	const	SLong relAltUnitsLen=StrPixelWidthPadded(heightUnitStr);
	const	SLong rangeDigitLen=StrPixelWidthPadded("00000000");
	const	SLong relBrgDigitLen=StrPixelWidthPadded("0000");
	const	SLong relAltDigitLen=StrPixelWidthPadded("00000000");

	for (i=VIEWEE_LIST_SIZE-1;i>=0;i--)
		if ((j=StrPixelWidthPadded(listViewee[i]->text))>vieweeLen)
			vieweeLen=j;
	
	for (i=VIEWTYPE_LIST_SIZE-1;i>=0;i--)
		if ((j=StrPixelWidthPadded(listViewType[i]->text))>viewTypeLen)
			viewTypeLen=j;

	totalLen =	vieweeTextLen+
				smallSpaceLen+
				vieweeLen+
				bigSpaceLen+
				viewTypeTextLen+
				smallSpaceLen+
				viewTypeLen;

	if (pvp->trackeditem2!=NULL && targRange!=0)
	{
		totalLen+=	bigSpaceLen+
					rangeTextLen+
					smallSpaceLen+
					rangeDigitLen+
					rangeUnitsLen+
					bigSpaceLen+
					relAltTextLen+
					smallSpaceLen+
					relAltDigitLen+
					relAltUnitsLen+
					bigSpaceLen+
					relBrgTextLen+
					smallSpaceLen+
					relBrgDigitLen+
					relBrgUnitsLen;

		if (totalLen>physicalWidth)
			fTwoLines=true;			
	}
	viewee_x=0;

	viewtype_x=vieweeTextLen+smallSpaceLen+vieweeLen+bigSpaceLen;

	viewrange_x=fTwoLines?0:viewtype_x+viewTypeTextLen+smallSpaceLen+viewTypeLen+bigSpaceLen;

	viewalt_x=viewrange_x+rangeTextLen+smallSpaceLen+rangeDigitLen+rangeUnitsLen+bigSpaceLen;

	viewbrg_x=viewalt_x+relAltTextLen+smallSpaceLen+relAltDigitLen+relAltUnitsLen+bigSpaceLen;
}

void COverlay::DrawViewText()
{
	char str[256];
	SWord pos_y=TOPLINE_Y;

	sprintf(str,"%s %s",OViewee.text,listViewee[pvp->viewnum.viewtarg]->text);
	PrintAt2(viewee_x,pos_y,str);

	sprintf(str,"%s %s",OViewType.text,listViewType[pvp->viewnum.viewmode]->text);
	PrintAt2(viewtype_x,pos_y,str);

	if (pvp->trackeditem2!=NULL && targRange!=0)
	{
		if (fTwoLines) pos_y=TOPLINE_YY;

		SLong trange,talt,tbrg;
		char *distUnits=longDistUnitStr;

		trange=targRange/OV_DIST.longcm;

		if (trange<2)
		{
			distUnits=shortDistUnitStr;
			trange=(targRange*10)/OV_DIST.mediummm;
			sprintf(str,"%s: %d%s",ORangeText.text,trange,distUnits);
		}
		else if (trange>=100)
		{
			sprintf(str,"%s: %d%s",ORangeText.text,trange,distUnits);
		}
		else
		{
			trange=(targRange*10)/OV_DIST.longcm;
			sprintf(str,"%s: %.1f%s",ORangeText.text,float(trange)/10,distUnits);
		}
		PrintAt2(viewrange_x,pos_y,str);

		talt=(targRelAlt*10)/OV_ALT.mediummm;
		tbrg=((SLong(targRelBrg)&0xFFFF)*360)>>16;

		sprintf(str,"%s: %03d",ORelBrgText.text,tbrg);
		PrintAt2(viewbrg_x,pos_y,str);

		sprintf(str,"%s: %d%s",ORelAltText.text,talt,heightUnitStr);
		PrintAt2(viewalt_x,pos_y,str);
	}
}

void COverlay::PrintAt(SWord& x,SWord& y,const char* str, const ULong& theCol)
{
	if (nameTableCnt < MaxNames)
	{
		NameTable[nameTableCnt].x = x;
		NameTable[nameTableCnt].y = y;
		NameTable[nameTableCnt].colour = theCol;
	
		strcpy(NameTable[nameTableCnt++].text,str);
	}
}

#if defined(BOB_LINUX)
static int bob_txt_scale = 1;
static int bob_menu_scale_for(SLong h)
{
	if (getenv("BOB_NO_MENU_SCALE")) return 1;
	if (const char* e = getenv("BOB_MENU_SCALE")) return atoi(e) > 0 ? atoi(e) : 1;
	const int s = int(h / 540); return s < 1 ? 1 : s;
}
struct BobTxtScale { int old; BobTxtScale(int s) : old(bob_txt_scale) { bob_txt_scale = s; } ~BobTxtScale() { bob_txt_scale = old; } };
extern "C" int bob_mouse_abs_canvas(int* cx, int* cy, int* cw, int* ch);
extern "C" int bob_pad_replay_poll(int playback);
extern "C" const char* bob_pad_replay_hint(int line);
extern "C" int bob_esc_exit_on(void);
static int bobHintOn = 0;
extern "C" int bob_test_click(void);
#endif
void COverlay::PrintAt2(SWord& x,SWord& y,const char* str, bool noWrap)
{
	LIGHTFLAG lf = LF_FONT;
	g_lpLib3d->SetObjectLighting( lf );
	if (str)
	{
		char c;
		if (!noWrap)
		{
			while ((c=*str++)!=0 && x<physicalWidth) PutC(x,y,c);
		}
		else
		{
			while ((c=*str++)!=0 && x<physicalWidth) PutC2(x,y,c);
		}
	}
	if ( lf != LF_FONT )
		g_lpLib3d->SetObjectLighting( lf );
}


static UByte bigWidths[]=
{8,	2,	5,	8,	5,	8,	9,	2,
2,	2,	7,	7,	2,	7,	2,	10,
6,	3,	7,	6,	8,	6,	6,	7,
6,	6,	2,	2,	5,	6,	5,	6,

10,	10,	7,	7,	8,	7,	6,	8,
7,	2,	4,	7,	7,	9,	8,	8,
7,	8,	8,	7,	8,	8,	9,	11,
11,	7,	10,	3,	10,	3,	7,	7,

2,	7,	7,	6,	7,	6,	6,	7,
7,	2,	2,	7,	2,	12,	7,	7,
7,	9,	5,	6,	4,	7,	7,	12,
8,	7,	7,	5,	2,	5,	3,	5,

1,	1,	1,	1,	1,	1,	1,	1,
1,	1,	1,	1,	1,	1,	1,	1,
1,	1,	1,	1,	1,	1,	1,	1,
1,	1,	1,	1,	1,	1,	1,	1,
1,	2,	1,	1,	1,	1,	1,	1,

1,	9,	1,	1,	1,	1,	1,	1,
1,	1,	1,	1,	1,	1,	1,	1,
1,	1,	1,	1,	1,	1,	1,	6,
10,	10,	11,	12,	10,	10,	11,	7,
6,	6,	6,	6,	3,	3,	3,	3,

9,	8,	8,	8,	8,	8,	8,	6,
8,	8,	8,	8,	8,	7,	7,	7,
7,	7,	7,	9,	7,	7,	11,	6,
6,	6,	6,	6,	3,	2,	3,	3,
7,	7,	7,	7,	7,	7,	7,	6,

7,	7,	7,	7,	7,	7,	7,	7,
1,	1,	1,	1,	1,	1,	1,	1,
1,	1,	1,	1,	1,	1,	1,	1,
1,	1,	1,	1,	1,	1,	1,	1,
1,	1,	1,	1,	1,	1,	1,	1};

void COverlay::ChopStr(CString& in,CString& out)
{
	out="";
	GetSurfaceDimensions(physicalWidth,physicalHeight);
	in.TrimRight();
	in.TrimLeft();

	while (StrPixelWidth(const_cast<char*>(LPCTSTR(in)))>=physicalWidth)
	{
		int l=in.GetLength();
		int i=in.ReverseFind(' ');
		if (i>=0)
		{
			out=in.Right(l-i)+out;
			in=in.Left(i);
			in.TrimRight();
		}
		else break;
	}
	if (!out.IsEmpty()) out.TrimLeft();
}

void COverlay::MakeDotDotDot(CString& in)
{
	GetSurfaceDimensions(physicalWidth,physicalHeight);
	in.TrimLeft();
	in.TrimRight();
	if (StrPixelWidth(const_cast<char*>(LPCTSTR(in)))>=physicalWidth)
	{
		CString temp;
		do
		{
			in=in.Left(in.GetLength()-1);
			in.TrimRight();
			temp=in+"...";
		}
		while (StrPixelWidth(const_cast<char*>(LPCTSTR(temp)))>=physicalWidth);
		in=temp;
	}
}

SWord COverlay::CalcTargIndex(CString& in)
{
	GetSurfaceDimensions(physicalWidth,physicalHeight);
	in.TrimLeft();
	in.TrimRight();

	if (StrPixelWidth(const_cast<char*>(LPCTSTR(in)))<physicalWidth)
		return 0;
	SLong i; for (i=0;i<in.GetLength();i++)
	{
		CString temp=in.Right(in.GetLength()-i);
		if (StrPixelWidth(const_cast<char*>(LPCTSTR(temp)))<physicalWidth)
		{
			if (i+3<in.GetLength()) i+=3;
			break;
		}
	}
	return i<in.GetLength()?i:0;
	return 0;
}

void COverlay::PutC(SWord& x,SWord& y,unsigned char c)
{

	UByte tWidth=8;
	SWord this_y;

	if (!fIsWide && c>='a' && c<='z') c=c-'a'+'A';
	else tWidth=bigWidths[c-32]+1 ;

 	c-=32;
 
 	SWord ou,ov;
 	SWord cWidth,pWidth,cHeight,pHeight;
 	ImageMapNumber fontNo;
 
	ImageMapDesc* pmap;

	this_y=y;

	if (!fIsWide)
	{
 		ou=(SWord(c)&0x0F)<<3;
		ou++;
 		ov=(SWord(c)&0xF0)>>1;
 		cWidth=7 ;
 		cHeight=8 ;
 		pWidth=cWidth;
		pHeight=cHeight;
		fontNo=FONTNO;
		bool patchit=Image_Map.GetImageMapPtrDontLoad(fontNo)==NULL;
		pmap=Image_Map.GetImageMapPtr(fontNo);
		if (patchit)	PatchFontTable(pmap);
	}
	else
	{
 		ou=(SWord(c)&0x0F)<<4;
		ou++;
 		ov=(SWord(c)&0xF0);
 		cWidth=tWidth;
 		cHeight=17 ;
 		pWidth=cWidth;
		pHeight=cHeight;
		fontNo=FONTNO;
		fNot16bit=true;
		bool patchit=Image_Map.GetImageMapPtrDontLoad(fontNo)==NULL;
		pmap=Image_Map.GetImageMapPtr(fontNo);
		if (patchit)	PatchFontTable(pmap);
		fNot16bit=false;
	}

#if defined(BOB_LINUX)
	pWidth=SWord(pWidth*bob_txt_scale); pHeight=SWord(pHeight*bob_txt_scale);
#endif
	R3DVALUE sx,sy;
	SWord hx,hy;
	hx=physicalWidth>>1;
	hy=physicalHeight>>1;
	sx=1.f/R3DVALUE(hx);
	sy=-1.f/R3DVALUE(hy);
	
	Lib3DPoint *dp = g_lpLib3d->BeginPoly(HMATERIAL(pmap),4);

	dp[0].setPosition(
		R3DVALUE(x-hx)*sx,
		R3DVALUE(this_y-hy)*sy,
		0.f
	);

	dp[1].setPosition(
		R3DVALUE((x+pWidth-1)-hx)*sx,
		dp[0].getPosY(),
		0.f
	);

	dp[2].setPosition(
		dp[1].getPosX(),
		R3DVALUE((this_y+pHeight-1)-hy)*sy,
		0.f
	);

	dp[3].setPosition(
		dp[0].getPosX(),
		dp[2].getPosY(),
		0.f
	);
	
	dp[0].setIMapCoords(
		ou,
		ov
	);

	dp[1].setIMapCoords(
		ou+cWidth-1,
		ov
	);

	dp[2].setIMapCoords(
		ou+cWidth-1,
		ov+cHeight-1
	);

	dp[3].setIMapCoords(
		ou,
		ov+cHeight-1
	);

	g_lpLib3d->EndPoly();

 	x+=pWidth;
 
 	if (x>=physicalWidth) x=0,y+=pHeight;
 	if (y>=physicalHeight) y=0;

	if (doneonce==0)
	{
		doneonce=1;
	}
}

VOID	COverlay::PatchFontTable(ImageMapDesc* imap)
{

	if (COverlay::languagesetbyresources>2)
	{
		const int wh=imap->w;
		const int	pixperchar=(wh==128)	?8	:16	,
					MAX_PIXWIDE=(wh==128)	?6	:15	,
					MAX_LONGSWIDE=(wh==128)	?2	:4	,
					BASELINE=(wh==128)		?5	:11	,
					MAX_ROWS=(wh==128)		?7	:15	,
					ROW_JUMP=(wh==128)		?30	:60	,
					SCALE_HI=(wh==128)		?0	:0	,
					SCALE_LO=(wh==128)		?18000:36000;
											
					


		CFont* oldfont=g_OffScreenDC.SelectObject(::g_AllFonts[4][0]);
		for (int y=2,sy=1,cr=32;y<16;sy+=pixperchar,y++)
			for (int x=0,sx=1;x<16;x++,sx+=pixperchar,cr++)
			{
				int c=cr;
				if (wh==128 && ((c>='a' && c<='z') || (c>=0xEFBFBD && c<=0xEFBFBD)))
					c-=32;
				GLYPHMETRICS gm={0};
				MAT2		mat2={{SCALE_LO,SCALE_HI},{0,0},{0,0},{SCALE_LO,SCALE_HI}};
				enum	{MAX_BYTES_GLYPH=512};

				assert(GetGlyphOutline(	  g_OffScreenDC,
										  c,
										  GGO_GRAY8_BITMAP,
										  &gm,
										  0,
										  NULL,
										  &mat2
										) < MAX_BYTES_GLYPH);

				char buffer[MAX_BYTES_GLYPH];

				DWORD ggo2= GetGlyphOutline(
				  g_OffScreenDC,
				  c,
				  GGO_GRAY8_BITMAP,
				  &gm,
				  MAX_BYTES_GLYPH,
				  buffer,
				  &mat2
				);

				int longswide=(gm.gmBlackBoxX+3)>>2;
				ULong* src=(ULong*)buffer;
				ULong* trg=(ULong*)(imap->alpha+sx+sy*wh);
				if (cr=='1' && longswide==1)
					trg+=MAX_LONGSWIDE;
				int	srcskip=longswide-4;


				if (gm.gmBlackBoxX>MAX_PIXWIDE)
					longswide=MAX_LONGSWIDE;
				else
					srcskip=0;
				int starty=BASELINE-gm.gmptGlyphOrigin.y;
				if (starty<0)	starty=0;
				if (starty>MAX_ROWS)	starty=MAX_ROWS;
				int gmBlackBoxY=gm.gmBlackBoxY+starty;
				if (gmBlackBoxY>MAX_ROWS)
					gmBlackBoxY=MAX_ROWS;

				bigWidths[cr-32]= gm.gmCellIncX + 1;
				{
					int y;
					for (y=0;y<starty;y++)
					{
						for (int i=0;i<MAX_LONGSWIDE;i++)
							*trg++=0;
						trg+=ROW_JUMP;
					}
					for (;y<gmBlackBoxY;y++)
					{
						for (int x=0;x<longswide;x++)
						{
							ULong v=*src++;
							ULong t=v&0x40404040;
							v-=t;
							ULong u=t>>14;
							t+=u;
							u=t>>7;
							t+=u;
							t&=0x3C0;
							t>>=6;
							v<<=2;
							v|=vsets[t];
							*trg++=v;
						}
						for (;x<MAX_LONGSWIDE;x++)
						{
							*trg++=0;
						}
						trg+=ROW_JUMP;
					}
					for (;y<=MAX_ROWS;y++)
					{
						for (int i=0;i<MAX_LONGSWIDE;i++)
							*trg++=0;
							trg+=ROW_JUMP;
					}
				}
			}
		g_OffScreenDC.SelectObject(oldfont);
	}
	int maxwid=bigWidths['-'-32];
	{for (int c='0'-32;c<='9'-32;c++)
		if (bigWidths[c]>maxwid)
			maxwid=bigWidths[c];
	}
	{for (int c='0'-32;c<='9'-32;c++)
		bigWidths[c]=maxwid;
	}
	bigWidths[' '-32]=maxwid;
	bigWidths['-'-32]=maxwid;
}

void COverlay::PutC2(SWord& x,SWord& y,unsigned char c)
{

	UByte tWidth=8;
	SWord this_y;

	if (!fIsWide && c>='a' && c<='z') 
		c=c-'a'+'A';
	else 
		tWidth=bigWidths[c-32]+1 ;

 	c-=32;
 
 	SWord ou,ov;
 	SWord cWidth,pWidth,cHeight,pHeight;
 	ImageMapNumber fontNo;
 
	ImageMapDesc* pmap;

	this_y=y;

	if (!fIsWide)
	{
 		ou=(SWord(c)&0x0F)<<3;
		ou++;
 		ov=(SWord(c)&0xF0)>>1;
 		cWidth=7. ;
 		cHeight=8 ;
 		pWidth=cWidth;
		pHeight=cHeight;
		fontNo=FONTNO;
		bool patchit=Image_Map.GetImageMapPtrDontLoad(fontNo)==NULL;
		pmap=Image_Map.GetImageMapPtr(fontNo);
		if (patchit)	PatchFontTable(pmap);
	}
	else
	{
 		ou=(SWord(c)&0x0F)<<4;
		ou++;
 		ov=(SWord(c)&0xF0);
 		cWidth=tWidth;
 		cHeight=17 ;
 		pWidth=cWidth;
		pHeight=cHeight;
		fontNo=FONTNO;
		fNot16bit=true;
		bool patchit=Image_Map.GetImageMapPtrDontLoad(fontNo)==NULL;
		pmap=Image_Map.GetImageMapPtr(fontNo);
		if (patchit)	PatchFontTable(pmap);
		fNot16bit=false;
	}

#if defined(BOB_LINUX)
	pWidth=SWord(pWidth*bob_txt_scale); pHeight=SWord(pHeight*bob_txt_scale);
#endif
	if (	(x > 0)
		&&	((x+pWidth) < physicalWidth)
		&&	(y > 0)
		&&	((y+pHeight) < physicalHeight)	)
	{
		R3DVALUE sx,sy;
		SWord hx,hy;
		hx=physicalWidth>>1;
		hy=physicalHeight>>1;
		sx=1.f/R3DVALUE(hx);
		sy=-1.f/R3DVALUE(hy);
		
		Lib3DPoint *dp = g_lpLib3d->BeginPoly(HMATERIAL(pmap),4);

		dp[0].setPosition(
			R3DVALUE(x-hx)*sx,
			R3DVALUE(this_y-hy)*sy,
			0.f
		);

		dp[1].setPosition(
			R3DVALUE((x+pWidth-1)-hx)*sx,
			dp[0].getPosY(),
			0.f
		);

		dp[2].setPosition(
			dp[1].getPosX(),
			R3DVALUE((this_y+pHeight-1)-hy)*sy,
			0.f
		);

		dp[3].setPosition(
			dp[0].getPosX(),
			dp[2].getPosY(),
			0.f
		);
		
		dp[0].setIMapCoords(
			ou,
			ov
		);

		dp[1].setIMapCoords(
			ou+cWidth-1,
			ov
		);

		dp[2].setIMapCoords(
			ou+cWidth-1,
			ov+cHeight-1
		);

		dp[3].setIMapCoords(
			ou,
			ov+cHeight-1
		);

		g_lpLib3d->EndPoly();

		if (!doneonce)
			doneonce=1;
	}

	x+=pWidth;
}

inline R3DVALUE scaledScreenX( const R3DVALUE x )
{
	return (-1.0)+( x*(1.0/320.0) );
}

inline R3DVALUE scaledScreenY( const R3DVALUE y )
{
	return (1.0)-( y*(1.0/200.0) );
}

void COverlay::PrintIcon(SLong sx,SLong sy,SLong sw,SLong sh,UWord iconIndex)
{
 	SWord ou,ov;
 	SWord cWidth,cHeight;
	R3DVALUE scx,scy;
	SLong hx,hy;
	hx=physicalWidth>>1;
	hy=physicalHeight>>1;
	scx=1.f/R3DVALUE(hx);
	scy=-1.f/R3DVALUE(hy);

	ImageMapNumber iconNo=(ImageMapNumber)currIcons[iconIndex].imageMapNo;
 
	ImageMapDesc* pmap;

	ou=currIcons[iconIndex].x;
	ov=currIcons[iconIndex].y;
	cWidth=currIcons[iconIndex].w;
	cHeight=currIcons[iconIndex].h;
	pmap=Image_Map.GetImageMapPtr(iconNo);
	Lib3DPoint *dp = g_lpLib3d->BeginPoly(HMATERIAL(pmap),4);
	dp[0].setPosition(
		R3DVALUE(sx-hx)*scx,
		R3DVALUE(sy-hy)*scy,
		0.f
	);

	dp[1].setPosition(
		R3DVALUE((sx+sw)-hx)*scx,
		dp[0].getPosY(),
		0.f
	);


	dp[2].setPosition(
		dp[1].getPosX(),
		R3DVALUE((sy+sh)-hy)*scy,
		0.f
	);


	dp[3].setPosition(
		dp[0].getPosX(),
		dp[2].getPosY(),
		0.f
	);
	
	dp[0].setIMapCoords(
		ou,
		ov
	);

	dp[1].setIMapCoords(
		ou+cWidth,
		ov
	);

	dp[2].setIMapCoords(
		ou+cWidth,
		ov+cHeight
	);

	dp[3].setIMapCoords(
		ou,
		ov+cHeight
	);

	
	g_lpLib3d->EndPoly();
}

void COverlay::RenderInfoPanel()
{
	if (pvp==NULL) return;

	DrawInfoBar();

#ifndef	NDEBUG
	diagnosticstring[0]=0;
#endif
}

void COverlay::RenderMapPad()
{
	if (pvp==NULL||Save_Data.infoLineCount==0) return;

	DrawMapPad();
}

void COverlay::DrawMapPad()
{
}

COORDS3D last;

void COverlay::DisplayProfileData(bool fDisplay)
{
}

void COverlay::SetViewVals(SLong rng,SLong relB,SLong relA)
{
	targRange=rng;
	targRelBrg=relB;
	targRelAlt=relA;
}
void COverlay::SetInfoLines(SWord l)
{
	Save_Data.infoLineCount=l%INFOLINESMAX;
}

void COverlay::StepInfoBarUp()
{
	Save_Data.infoLineCount=(Save_Data.infoLineCount+1)%INFOLINESMAX;
	if (messageTimer) messageTimer=0;
}

void COverlay::SetInfoLineVals(SLong s,SLong m,SLong a, SLong h,SLong t)
{
	speed=s;
	ammocount=m;
	altitude = a>0?a:0;
	heading=h;
	thrust=t;
}

void COverlay::InitInfoTexts()
{
	for (SLong i=0;i<_NumInfoTexts;i++)
	{
		OString* str=OInfoPanelText[i];
		if ( str->text == NULL )
			str->text=LdStr(str->resID);
		if ( i==29 )
			NOP;
	}
	
	blankMsgText=new CString[2];
	blankMsgText[0]=blankMsgText[1]="";
	blankOtherText=new CString("");
	target_item=NULL;
	msgText=blankMsgText;
	otherText=blankOtherText;
}

void COverlay::ReleaseInfoTexts()
{
	for (SLong i=0;i<_NumInfoTexts;i++)
	{
		OString* str=OInfoPanelText[i];
		if ( str->text != NULL ) 
			delete[]str->text,str->text=NULL;
	}
	delete[]blankMsgText;
	delete blankOtherText;
	blankMsgText=NULL;
	blankOtherText=NULL;
}

void COverlay::SetToContinueQuitScr()
{
	if (_DPlay.Implemented)
		return;

	Kludge();
	if (!Manual_Pilot.ControlledAC2->Status.deadtime &&
		!pCurScr)
	{
		displayTimeLimit=0;
		CancelAccel();
		SetToUIScreen(&continueQuitScr);
	}
}

void COverlay::SetToMapViewScreen()
{
	Kludge();
	currIcons=mapViewIconTable;
 	SetToUIScreen(&mapViewScr);
}
void COverlay::SetToOrdersScreen()
{
	Kludge();
	if (!Manual_Pilot.ControlledAC2->Status.deadtime &&
		!pCurScr)
	{
		displayTimeLimit=0;
		CancelAccel();
		SetToUIScreen(&orders3dScr);
	}
}

void COverlay::SetToMapScreen()
{
	Kludge();
	if (Manual_Pilot.ControlledAC2->Status.deadtime)	
		OverLay.pvp->ReturnFromMap();
	else
	{
		if ( Manual_Pilot.ControlledAC2 && Manual_Pilot.ControlledAC2->classtype->aerobaticfactor == AEROBATIC_LOW )
			SetToUIScreen(&firstMapScrBomber);
		else
			SetToUIScreen(&firstMapScr);
	}
}

void COverlay::SetToRadioScreen()
{
	Kludge();
	if (!Manual_Pilot.ControlledAC2->Status.deadtime)
	{
		if (_DPlay.Implemented)	SetToUIScreen(&userMsgScrCOMMS);
		else
		{

			bool toweronly = false;
			if(		((Persons2::PlayerSeenAC->movecode == AUTO_TRAININGTAKEOFF)	|| (Persons2::PlayerSeenAC->movecode == AUTO_TRAININGLANDING))
				||	(Art_Int.CountFormationSize(Persons2::PlayerGhostAC) == 1)	)
			toweronly = true;

			if(toweronly)
				SetToUIScreen(&userMsgScrTower);
			else
			{
				if(Manual_Pilot.ControlledAC2->formpos == 0)
					if(		(Manual_Pilot.ControlledAC2->classtype->visible == JU87)
						||	(Manual_Pilot.ControlledAC2->classtype->visible == ME110)	)
						SetToUIScreen(&userMsgScrLeadBomb);
					else
						SetToUIScreen(&userMsgScrLead);
				else
					SetToUIScreen(&userMsgScrFoll);
			}
		}
	}
}

void COverlay::SetToCommsChatScr()
{
	Kludge();
	if (!Manual_Pilot.ControlledAC2->Status.deadtime)
	{
		SetToUIScreen(&commsChatDialog);
	}
}

void COverlay::SetToMapAccelScreen()
{
	Kludge();
	if (Manual_Pilot.ControlledAC2->Status.deadtime)
		OverLay.pvp->ReturnFromMap();
	else
		SetToUIScreen(&accelMapScr);
}

void COverlay::SetToReplayScreen()
{
	Kludge();
	currIcons=replayIconTable;
	SetToUIScreen(&replayScr);
}

UWord COverlay::DisplayCommsQuitDialog()
{
	Kludge();
 	SetToUIScreen(&commsDialog);
	return commsDialReturn;
}

bool COverlay::SetToUIScreen(MapScr* pns)
{
	if (pScrollyText)
	{
		delete pScrollyText;
		pScrollyText=NULL;
	}

	if (pCurScr!=NULL)
		return false;
	InitMousePos();
	pNewScr=pns;
	return true;
}

void COverlay::InitMousePos()
{
	mouseX=320;
	mouseY=240;
	lastMouseX=lastMouseY-1;
}

bool COverlay::UpdateMousePos()
{
	_Analogue.PollPosition();
	int newMouseX=(SWord)_Analogue.ReadPosition(AU_UI_X);
	fMouseDisabled=false;

	if (newMouseX==-0x8000) fMouseDisabled=true;

		if (!(newMouseX==-0x8000))
		{
			if (_Analogue.tune[AU_UI_X].aliased[AA_TT_REVERSE])
			{
				newMouseX=-newMouseX;
			}
			newMouseX+=32768;
		}

	mouseX=newMouseX*(physicalWidth-10)/65536;

	int newMouseY=(SWord)_Analogue.ReadPosition(AU_UI_Y);
 	if (newMouseY==-0x8000) fMouseDisabled=true;

	if (
		!(newMouseY==-0x8000))
	{

		if (_Analogue.tune[AU_UI_Y].aliased[AA_TT_REVERSE])
		{
			newMouseY=-newMouseY;
		}
		newMouseY+=32768;
	}

	mouseY=newMouseY*(physicalHeight-10)/65536;
	bool retval;
		
#if defined(BOB_LINUX)
	{
		int ax,ay,aw,ah;
		if (bob_mouse_abs_canvas(&ax,&ay,&aw,&ah) && aw>0 && ah>0)
		{
			mouseX=ax*physicalWidth/aw;
			mouseY=ay*physicalHeight/ah;
			fMouseDisabled=false;
		}
		else if (!fMouseDisabled)
		{
			if (mouseX<0) mouseX=0; if (mouseX>=physicalWidth) mouseX=physicalWidth-1;
			if (mouseY<0) mouseY=0; if (mouseY>=physicalHeight) mouseY=physicalHeight-1;
		}
	}
#endif
#if defined(BOB_LINUX)
	if (getenv("BOB_TRACE_MENU")) { static int n=0; if (pCurScr && (n++%60)==0) fprintf(stderr,"[menu1] pointer %d,%d of %dx%d disabled=%d\n",(int)mouseX,(int)mouseY,(int)physicalWidth,(int)physicalHeight,(int)fMouseDisabled); }
#endif
	SHAPE.LogMousePos(mouseX,mouseY,physicalWidth,physicalHeight,fMouseDisabled);

	if (Key_Tests.KeyPress3d(MENUSELECT))
		retval=true;
	else
		retval=false;
#if defined(BOB_LINUX)
	if (bob_test_click()) retval=true;
#endif
	return retval;
}

void COverlay::LoaderScreen(int stage)
{

	if (pball)
		delete[](UByte*)pball;
	pball=NULL;

	GetSurfaceDimensions(physicalWidth,physicalHeight);

	if ( stage == 0 )
	{
		Three_Dee.InitPalette( g_lpLib3d );
		Land_Scape.InitTextures( g_lpLib3d );
		fIsWide=IsWide(physicalWidth);
	}

	g_lpLib3d->BeginScene(RENDERTARGET_PRIMARY);
	g_lpLib3d->LoadIdentity(MATRIX_VIEWER);
	g_lpLib3d->LoadIdentity(MATRIX_OBJECT);
	g_lpLib3d->LoadIdentity(MATRIX_PROJECTION);

	g_lpLib3d->GiveHint(HINT_2DRENDER);

	int realStage,subStage;
	realStage=stage>>8;
	subStage=stage&0xFF;
	FileNum loaderArt=FIL_LOADING;
	fileblockptr fbp=new fileblock(loaderArt);
	g_lpLib3d->LoadBMP( (UByte*)fbp->getdata() );
	char* str=LdStr(IDS_LOADERSTAGE00+realStage);

	SWord boxWidth=0;
	for (int j=4;j>=0;j--)
	{
		char* stmp=LdStr(IDS_LOADERSTAGE00+j);
		SWord tmp=StrPixelWidthPadded(stmp);
		if (tmp>boxWidth) 
			boxWidth=tmp;
		delete[]stmp;
	}
	boxWidth+=fIsWide?20:16;

	SWord boxHeight=fIsWide?20:16;

	SWord textx=(physicalWidth-boxWidth+2)>>1;
	SWord texty=(physicalHeight-boxHeight+2)>>1;

	SWord boxX=textx-2;
	SWord boxY=texty-2;

	SWord totBoxWidth = boxWidth-2;
	SmokedGlassBox(boxX, boxY, boxWidth, 1, 0x8F8F8F, 255 );
	SmokedGlassBox(boxX, boxY, 1, boxHeight, 0x8F8F8F, 255 );
	SmokedGlassBox(boxX, boxY+boxHeight-1, boxWidth, 1, 0x8F8F8F, 255 );
	SmokedGlassBox(boxX+boxWidth-1, boxY, 1, boxHeight, 0x8F8F8F, 255 );
	boxX+=1;
	boxY+=1;
	boxHeight-=2;
	boxWidth-=2;
	boxWidth=(boxWidth*subStage)>>8;

	SmokedGlassBox(boxX+boxWidth, boxY, totBoxWidth-boxWidth, boxHeight, 0x8F8FFF, 255 );
	SmokedGlassBox(boxX, boxY, boxWidth, boxHeight, 0xFF0000, 255 );
	g_lpLib3d->SetFontColour(0xFF000000);
	ULong curQual = ULong( HINT_FULL_RES_TEXTURE );
	g_lpLib3d->SetGlobal( TOGGLE_TEXTURE_QUALITY, &curQual );
	g_lpLib3d->GiveHint( HINT_BILINEAR );
	PrintAt2(textx,texty,str);
	g_lpLib3d->SetGlobal( TOGGLE_TEXTURE_QUALITY, &curQual );
	g_lpLib3d->GiveHint( HINT_TRILINEAR );
                                                                           
	textx = 10;
	texty = 10;
	char* diagStr;
	g_lpLib3d->GetDiagnosticString( diagStr );
	if ( diagStr != NULL )
		PrintAt2( textx,texty, diagStr );
	diagStr = NULL;

	if (doneonce==1)
	{
		doneonce++;
	}

	delete[]str;
	delete fbp;

	g_lpLib3d->EndScene();
	g_lpLib3d->ScreenSwap();
}

void COverlay::CommsWaitingScreen(int stage)
{
	g_lpLib3d->BeginScene(RENDERTARGET_PRIMARY);
	g_lpLib3d->LoadIdentity(MATRIX_VIEWER);
	g_lpLib3d->LoadIdentity(MATRIX_OBJECT);
	g_lpLib3d->LoadIdentity(MATRIX_PROJECTION);

	g_lpLib3d->GiveHint(HINT_2DRENDER);

	int realStage,subStage;
	realStage=stage>>8;
	subStage=stage&0xFF;
	char* str=LdStr(IDS_LOADERSTAGE03);
	GetSurfaceDimensions(physicalWidth,physicalHeight);

	SWord boxWidth=StrPixelWidthPadded(str);

	boxWidth+=fIsWide?20:16;

	SWord boxHeight=fIsWide?20:16;

	SWord textx=(physicalWidth-boxWidth+2)>>1;
	SWord texty=(physicalHeight-boxHeight+2)>>1;

	SWord boxX=textx-2;
	SWord boxY=texty-2;

	SWord totBoxWidth = boxWidth-2;
	SmokedGlassBox(boxX, boxY, boxWidth, 1, 0x8F8F8F, 255 );
	SmokedGlassBox(boxX, boxY, 1, boxHeight, 0x8F8F8F, 255 );
	SmokedGlassBox(boxX, boxY+boxHeight-1, boxWidth, 1, 0x8F8F8F, 255 );
	SmokedGlassBox(boxX+boxWidth-1, boxY, 1, boxHeight, 0x8F8F8F, 255 );
	boxX+=1;
	boxY+=1;
	boxHeight-=2;
	boxWidth-=2;
	boxWidth=(boxWidth*subStage)>>8;

	SmokedGlassBox(boxX+boxWidth, boxY, totBoxWidth-boxWidth, boxHeight, 0x8F8FFF, 255 );
	SmokedGlassBox(boxX, boxY, boxWidth, boxHeight, 0xFF0000, 255 );
	g_lpLib3d->SetFontColour(0xFF000000);
	PrintAt2(textx,texty,str);
                                                                           
	textx = 10;
	texty = 10;
	char* diagStr;
	g_lpLib3d->GetDiagnosticString( diagStr );
	if ( diagStr != NULL )
		PrintAt2( textx,texty, diagStr );
	diagStr = NULL;

	if (doneonce==1)
	{
		doneonce++;
	}

	delete[]str;

	g_lpLib3d->EndScene();
	g_lpLib3d->ScreenSwap();
}

void COverlay::DisplayMouseCursor()
{
	if (fMouseDisabled)
		return;

 	SWord ou,ov;
 	SWord cw,ch;
	SWord sw,sh;
	SLong sx,sy;

	ImageMapDesc* pmap=Image_Map.GetImageMapPtr(SQUEAKNO);

	sx=mouseX;
	sy=mouseY;
	ou=
	ov=0;
	cw=sw=pmap->w;
	ch=sh=pmap->h;

	g_lpLib3d->SetFontColour(0xFFFFFFFF);

 	Lib3DPoint dp[4];
 
	dp[0].setPosition( sx, sy, 0.f );
	dp[0].setIMapCoords( ou, ov );
	dp[1].setPosition( sx+sw, sy, 0.f );
	dp[1].setIMapCoords( ou+cw, ov );
	dp[2].setPosition( sx+cw, sy+sh, 0.f );
	dp[2].setIMapCoords( ou+cw, ov+cw );
	dp[3].setPosition( sx, sy+sh, 0.f );
	dp[3].setIMapCoords( ou, ov+ch );

	PutC(pmap,dp);

}

void COverlay::SetGridDimensions(MapScr *pscr)
{
	char* prefixTable[]={"1.","2.","3.","4.","5.","6.","7.","8.","9.","0.","  ","  ","  ","  ","  ","  ","  ","  "};
	MapScr::OptionList *popt=pscr->optionList;
	SLong maxChars=0;
	SLong oc; for (oc=0;popt->key!=SEL_EOL;oc++,popt++)
	{
		if (popt->resIDOffset!=0xFF &&
			(popt->resID<IDS_MAPICON00LO || popt->resID>IDS_MAPICON15HI))
		{
			CString cs=prefixTable[popt->key];
			if (popt->resID>=IDS_INDIRECT00 &&
				popt->resID<=IDS_INDIRECT10)
				cs+=_DPlay.Messages[_DPlay.mySlot][popt->resID-IDS_INDIRECT00];
			else
			{
				char *pstr=LdStr(popt->resID+popt->resIDOffset);
				cs+=pstr;
				delete[]pstr;
			}
			SLong thisLen=StrPixelWidthPadded(const_cast<char*>(LPCTSTR(cs)));
			if (thisLen>maxChars)
				maxChars=thisLen;
		}
	}
	pscr->rowHeight=fIsWide?20:10;
#if defined(BOB_LINUX)
	pscr->rowHeight=UWord(pscr->rowHeight*bob_txt_scale);
#endif
	oc=(oc+2)*pscr->rowHeight;
	pscr->windowWidth=pscr->columnWidth=UWord(maxChars+(2*pscr->rowHeight));
	pscr->windowHeight=UWord(oc);
	pscr->gridXOffset=
	pscr->gridYOffset=pscr->rowHeight;
}

void COverlay::ProcessUIScreen()
{

	if ( !Three_Dee.IsPaused() )
		Land_Scape.BadVision();

	GetSurfaceDimensions(physicalWidth,physicalHeight);
#if defined(BOB_LINUX)
	{	static int s_qm=-2; static struct timespec s_t0; static int s_done=0;
		if (s_qm==-2) { const char* e=getenv("BOB_TEST_QUITMENU"); s_qm=(e&&*e)?atoi(e):-1; clock_gettime(CLOCK_MONOTONIC,&s_t0); }
		if (s_qm>0 && !s_done) { struct timespec n; clock_gettime(CLOCK_MONOTONIC,&n);
			long ms=(n.tv_sec-s_t0.tv_sec)*1000+(n.tv_nsec-s_t0.tv_nsec)/1000000;
			if (ms>=s_qm) { s_done=1; fprintf(stderr,"[menu1] test hook: SetToContinueQuitScr at %ld ms\n",ms); SetToContinueQuitScr(); } } }
#endif
#if defined(BOB_LINUX)
	BobTxtScale bob_sc((pCurScr!=NULL && (MapScr::SCALE_DYNAMICSIZE&pCurScr->gridFlags)) ? bob_menu_scale_for(physicalHeight) : bob_txt_scale);
#endif
	bool mouseClicked=UpdateMousePos();
#if defined(BOB_LINUX)
	const int bobPadEv=bob_pad_replay_poll((_Replay.Playback && (pCurScr==&replayScr || pCurScr==&replayPlayingScr))?1:0);
#endif

	char* prefixTable[]={"1.","2.","3.",
						"4.","5.","6.",
						"7.","8.","9.",
						"0.","  ","  ",
						"  ","  ","  ",
						"  ","  ","  "};

	g_lpLib3d->PushMatrix(MATRIX_OBJECT);
	g_lpLib3d->PushMatrix(MATRIX_VIEWER);
	g_lpLib3d->PushMatrix(MATRIX_PROJECTION);

	g_lpLib3d->LoadIdentity(MATRIX_OBJECT);
	g_lpLib3d->LoadIdentity(MATRIX_VIEWER);
	g_lpLib3d->LoadIdentity(MATRIX_PROJECTION);

	g_lpLib3d->GiveHint(HINT_2DRENDER);

#ifdef _SHOWFRAMETIME
	{
		SWord posx = 10, posy = 10;
		char frameTimeStr[15];
		sprintf( frameTimeStr, "%3.2f fps\n", 1000.f/float( pvp->getFrameTimeMSecs() ) );
		static ULong tottime = 0;
		tottime++;
		posx+=tottime%100;
		PrintAt2( posx, posy, frameTimeStr );
	}
#endif
#ifdef _SHOW_FREE_RAM
	{
		SWord posx = 10, posy = 22;
		char tmpStr[15];
		ULong curFree= g_lpLib3d->GetFreeVideoMemory();
		sprintf( tmpStr, "%i Bytes\n", curFree );
		PrintAt2( posx, posy, tmpStr );
#ifdef _SHOW_RAM_PERCENT
		posx = 10;
		posy = 34;
		ULong totFree;
		g_lpLib3d->GetTextureRAM( totFree );
		sprintf( tmpStr, "%3.2fpc Free\n", float( ( float(curFree)/float(totFree) )*100.f ) );
		PrintAt2( posx, posy, tmpStr );
#endif	
	}
#endif
#ifdef _SHOW_RECENT_FRAME_TIMES
	{
		const int NUMLINES = 50;
		const int MAXCHARS = 24;
		static char frameTimeStr[MAXCHARS*NUMLINES];
		static int curLine=-1;
		static	int	ftime = 0;

		if ( curLine == -1 )
		{
			curLine = 0;
			memset( frameTimeStr, 0, MAXCHARS*NUMLINES );
		}
		char* curStr = frameTimeStr+MAXCHARS*curLine++;
		curLine%=NUMLINES;
		ftime = pvp->getFrameTimeMSecs();
		if (ftime > 30)
			sprintf( curStr, "***  %d    %d  ***\n", ftime,Three_Dee.View_Dt());
		else
			sprintf( curStr, "%d    %d\n", ftime,Three_Dee.View_Dt());

		curStr = frameTimeStr;

		SWord posx = 5, posy = 5;
		for ( int i = 0; i< NUMLINES; i++, curStr+=MAXCHARS )
		{
			if (i==curLine)
				g_lpLib3d->SetFontColour(0xFF5050);

			PrintAt2( posx, posy, curStr );
			posx=5;
			posy+=12;

			g_lpLib3d->SetFontColour(0xFFFFFF);
		}

	}
#endif
#ifdef _SHOWDIGITIME
	{
		SWord posx = 10, posy = 25;
		char dayTimeStr[20];
		int tod = pvp->TimeOfDay()/100;
		int hours = tod/(60*60);
		int mins = (tod/60)%60;
		int secs = tod%60;
		sprintf( dayTimeStr, "%i : %i : %i\n", hours, mins, secs );
		PrintAt2( posx, posy, dayTimeStr );
	}
#endif
#ifdef _SHOWCURTILENUM
	{
		g_lpLib3d->SetFontColour( 0xFF0000 );
		ULong x = pvp->World.X >> Grid_Base::WORLDSPACEMOD;
		ULong z = pvp->World.Z >> Grid_Base::WORLDSPACEMOD;
		char blockStr[7];
		blockStr[6] = char(0);
		blockStr[5] = '1'+char(z%8);
		blockStr[3] = '1'+char((z/8)%8);
		blockStr[1] = '1'+char((z/64)%8);
		blockStr[4] = '1'+char(x%8);
		blockStr[2] = '1'+char((x/8)%8);
		blockStr[0] = '1'+char((x/64)%8);
		SWord posx = 10, posy = 40;
		PrintAt2( posx, posy, blockStr );
	}
#endif
	g_lpLib3d->SetGlobal( TOGGLE_GLOBAL2DZDEPTH, 1 );

	if (pNewScr!=pCurScr)
	{
		pCurScr=pNewScr;
		highTimer=0;
#if defined(BOB_LINUX)
		if (pCurScr!=NULL) { Key_Tests.KeyPress3d(AILTRIMUP); Key_Tests.KeyPress3d(AILTRIMDOWN); }
#endif
		if (pCurScr!=NULL && pCurScr->initRtn!=NULL)
		{
			Key k=(pCurScr->*(pCurScr->initRtn))();
			hilight=k;
		}
	}
	else if (pCurScr!=NULL)
	{
		SetUp3DUIMouse();

		if (highTimer>0 && (highTimer-=5)<=0)
		{
			highTimer=0;
			hilight=SEL_NONE;
		}

		MapScr::OptionList* pCurOpt=pCurScr->optionList;

		SLong optionCount=0;

		while (pCurOpt->key!=SEL_EOL) {pCurOpt++;optionCount++;}

		if (MapScr::SCALE_DYNAMICSIZE&pCurScr->gridFlags)
			SetGridDimensions(pCurScr);

		pCurOpt=pCurScr->optionList;

		SLong 	posx,posy,
				width,height,
				scaledMouseX,scaledMouseY,

				gridXOff,gridYOff,

				rowIndex,columnIndex;

			scaledMouseX=SLong(Float(mouseX));
			scaledMouseY=SLong(Float(mouseY));

		if (MapScr::SCALE_GRIDORIGIN&pCurScr->gridFlags)
		{
			posx=SLong(Float(pCurScr->windowLeft)*Float(physicalWidth)/Float(640));
			posy=SLong(Float(pCurScr->windowTop)*Float(physicalHeight)/Float(480));
		}
		else
		{
			posx=pCurScr->windowLeft;
			posy=pCurScr->windowTop;
		}

		if (pCurScr->wipeColour!=NO_BACKGROUND_WIPE)
		{
			ULong	oldZfiddle=3;
			g_lpLib3d->SetGlobal( TOGGLE_GLOBAL2DZDEPTH, &oldZfiddle );
			SLong winWidth,winHeight;

			if (MapScr::SCALE_GRIDWH&pCurScr->gridFlags)
			{
				winWidth=SLong(Float(pCurScr->windowWidth)*Float(physicalWidth)/Float(640));
				winHeight=SLong(Float(pCurScr->windowHeight)*Float(physicalHeight)/Float(480));
			}
			else
			{
				winWidth=pCurScr->windowWidth;
				winHeight=pCurScr->windowHeight;
			}
			if (MapScr::JUSTIFY_CENTRE_SX&pCurScr->gridFlags)
				posx=(physicalWidth>>1)-(winWidth>>1);

			if (MapScr::JUSTIFY_CENTRE_SY&pCurScr->gridFlags)
				posy=(physicalHeight>>1)-(winHeight>>1);

			if ((pCurScr->wipeColour&WIPE_ALPHA_MASK)==0)
			{
				ImageMapNumber imno=(ImageMapNumber)GET_WIPE_TEXTURE(pCurScr->wipeColour);
				ImageMapDesc* pmap=Image_Map.GetImageMapPtr(imno);
			 	Lib3DPoint dp[4];

				dp[0].setPosition( posx, posy, 0.f );
				dp[0].setIMapCoords( 0, 0 );
				dp[1].setPosition( posx+winWidth, posy, 0.f );
				dp[1].setIMapCoords( pmap->w, 0 );
				dp[2].setPosition( posx+winWidth, posy+winHeight, 0.f );
				dp[2].setIMapCoords( pmap->w, pmap->h );
				dp[3].setPosition( posx, posy+winHeight, 0.f );
				dp[3].setIMapCoords( 0, pmap->h );
				PutC(pmap,dp);
			}
			else
			{
				SmokedGlassBox( posx, posy, winWidth, winHeight, pCurScr->wipeColour, 8 );
			}
			g_lpLib3d->SetGlobal( TOGGLE_GLOBAL2DZDEPTH, &oldZfiddle );
		}

		if (MapScr::SCALE_GRIDOFFSETS&pCurScr->gridFlags)
		{
			gridXOff=SLong(Float(pCurScr->gridXOffset)*Float(physicalWidth)/Float(640));
			gridYOff=SLong(Float(pCurScr->gridYOffset)*Float(physicalHeight)/Float(480));
		}
		else
		{
			gridXOff=pCurScr->gridXOffset;
			gridYOff=pCurScr->gridYOffset;
		}

		posx+=gridXOff;
		posy+=gridYOff;

		if (MapScr::SCALE_GRIDELEMENTS&pCurScr->gridFlags)
		{
			width=SLong(Float(pCurScr->columnWidth)*Float(physicalWidth)/Float(640));
			height=SLong(Float(pCurScr->rowHeight)*Float(physicalHeight)/Float(480));
		}
		else
		{
			width=pCurScr->columnWidth;
			height=pCurScr->rowHeight;

			if (MapScr::SCALE_DOUBLEIFGT800&pCurScr->gridFlags)
			{
				if (IsExtraWide(physicalWidth))
				{
					width<<=1;
					height<<=1;
				}
			}
		}

		rowIndex=columnIndex=0;

		for (SLong i=0;i<optionCount;i++)
		{

			SWord curx,cury;
			SWord savex,savey;

			savex=curx=posx+columnIndex*width;
			savey=cury=posy+rowIndex*height;

			if (pCurOpt->resIDOffset!=0xFF)
			{
				ULong	oldZfiddle=2;
				g_lpLib3d->SetGlobal( TOGGLE_GLOBAL2DZDEPTH, &oldZfiddle );

				if (pCurOpt->resID>=IDS_MAPICON00LO &&
					pCurOpt->resID<=IDS_MAPICON15HI)
				{

					g_lpLib3d->SetFontColour(pCurScr->textColour);

					UWord iconIndex=pCurOpt->resID-IDS_MAPICON00LO;

					if (pCurOpt->key==hilight)
						iconIndex+=pCurOpt->resIDOffset;

					PrintIcon(curx,cury,width,height,iconIndex);
				}
				else if (pCurOpt->resID>=IDS_INDIRECT00 &&
						 pCurOpt->resID<=IDS_INDIRECT10)
				{
					SWord index=pCurOpt->resID-IDS_INDIRECT00;
					if (pCurOpt->key==hilight)
						g_lpLib3d->SetFontColour(pCurScr->hilightColour);
					else
						g_lpLib3d->SetFontColour(pCurScr->textColour);
					char* theString;
					theString=prefixTable[pCurOpt->key];
					PrintAt2(curx,cury,theString);
					theString=_DPlay.Messages[_DPlay.mySlot][index];
					PrintAt2(curx,cury,theString);
				}
				else
				{
					if (pCurOpt->key==hilight)
						g_lpLib3d->SetFontColour(pCurScr->hilightColour);
					else
						g_lpLib3d->SetFontColour(pCurScr->textColour);

					char* theString;
					theString=prefixTable[pCurOpt->key];
					PrintAt2(curx,cury,theString);
					theString=LdStr(pCurOpt->resID+pCurOpt->resIDOffset);
					PrintAt2(curx,cury,theString);
					delete[]theString;
				}

				g_lpLib3d->SetGlobal( TOGGLE_GLOBAL2DZDEPTH, oldZfiddle );
			}

			if (pCurOpt->key!=SEL_BLANK)
			{
				KeyVal3D thisKey;
				KeyVal3D keyTable[]={	RPM_10,RPM_20,RPM_30,RPM_40,
										RPM_50,RPM_60,RPM_70,RPM_80,
										RPM_90,RPM_00,RPM_UP,RPM_DOWN,PADLOCKTOG,
										RESETVIEW,ROTUP,ROTDOWN,ROTLEFT,ROTRIGHT,
										PAUSEKEY,EXITKEY};

				thisKey=keyTable[pCurOpt->key];
#if defined(BOB_LINUX)
				if (pCurOpt->key==SEL_ESC && bob_esc_exit_on()) thisKey=EXITKEY;
#endif
#if defined(BOB_LINUX)
				if (getenv("BOB_TRACE_MENU") && Key_Tests.KeyPeek3d(thisKey)) fprintf(stderr,"[menu1] option key=%d: hit bit set at poll, selRtn=%d\n",(int)pCurOpt->key,(int)(pCurOpt->selRtn!=NULL));
#endif
#if defined(BOB_LINUX)
				bool bobKeyHit=Key_Tests.KeyPress3d(thisKey);
				if (pCurOpt->key==SEL_1) bobKeyHit=Key_Tests.KeyPress3d(AILTRIMUP) || bobKeyHit;
				if (pCurOpt->key==SEL_2) bobKeyHit=Key_Tests.KeyPress3d(AILTRIMDOWN) || bobKeyHit;
				if (bobKeyHit &&
					pCurOpt->selRtn!=NULL)
#else
				if (Key_Tests.KeyPress3d(thisKey) &&
					pCurOpt->selRtn!=NULL)
#endif
				{
					highTimer=pCurScr->highTimer;
#if defined(BOB_LINUX)
						if (getenv("BOB_TRACE_MENU")) fprintf(stderr,"[menu1] option key=%d selected BY KEY (mouse %d,%d box %d,%d %dx%d)\n",(int)pCurOpt->key,(int)scaledMouseX,(int)scaledMouseY,(int)savex,(int)savey,(int)width,(int)height);
#endif
					pNewScr=(pCurScr->*(pCurOpt->selRtn))(pCurOpt->resIDOffset,(Key)pCurOpt->key);
					Kludge();
				}
		

				else if (	scaledMouseX>=savex && scaledMouseX<(savex+width) &&
							scaledMouseY>=savey && scaledMouseY<(savey+height)	)
				{
					if (mouseClicked && pCurOpt->selRtn!=NULL)
					{
						highTimer=pCurScr->highTimer;
#if defined(BOB_LINUX)
							if (getenv("BOB_TRACE_MENU")) fprintf(stderr,"[menu1] option key=%d selected BY MOUSE (mouse %d,%d box %d,%d %dx%d)\n",(int)pCurOpt->key,(int)scaledMouseX,(int)scaledMouseY,(int)savex,(int)savey,(int)width,(int)height);
#endif
						pNewScr=(pCurScr->*(pCurOpt->selRtn))(pCurOpt->resIDOffset,(Key)pCurOpt->key);
						Kludge();
					}
					else if (MapScr::FLAG_MOUSEOVERHI&pCurScr->gridFlags)
					{
						hilight=(Key)pCurOpt->key;
					}
				}
			}

			if (++columnIndex>=pCurScr->numColumns)
			{
				columnIndex=0;
				if (++rowIndex>pCurScr->numRows) INT3;
			}
			pCurOpt++;
		}

		g_lpLib3d->SetGlobal( TOGGLE_GLOBAL2DZDEPTH, ULong(0) );

		if (pCurScr!=NULL && pCurScr->extraRtn!=NULL)
			(pCurScr->*(pCurScr->extraRtn))();

#if defined(BOB_LINUX)
		if (pCurScr==&replayScr || pCurScr==&replayPlayingScr)
		{
			const Key padKey=(bobPadEv&4)?SEL_0:(bobPadEv&1)?SEL_4:(bobPadEv&2)?SEL_5:SEL_NONE;
			if (padKey!=SEL_NONE && pNewScr==pCurScr)
			{
				const bool wasPaused=_Replay.PlaybackPaused?true:false;
				UByte ro=0;
				highTimer=pCurScr->highTimer;
				pNewScr=pCurScr->SelectFromReplayScreen(ro,padKey);
				Kludge();
				if (getenv("BOB_TRACE_PADREPLAY"))
					fprintf(stderr,"[padreplay] bar %s: paused %d -> %d, flag=%d, leave=%d\n",
						padKey==SEL_0?"eject (leave)":padKey==SEL_4?"play/pause":"forward a frame",
						wasPaused?1:0,_Replay.PlaybackPaused?1:0,(int)_Replay.ReplayFlag,_DPlay.SimulateExitKey?1:0);
			}
			if (pCurScr==&replayScr && pNewScr==pCurScr && !_DPlay.SimulateExitKey)
			{
				BobTxtScale bobHintScale(bob_menu_scale_for(physicalHeight));
				const int sc=bob_txt_scale;
				const char* l0=bob_pad_replay_hint(0);
				const char* l1=bob_pad_replay_hint(1);
				const SLong w0=StrPixelWidth(l0), w1=StrPixelWidth(l1);
				const SLong w=(w0>w1?w0:w1)+16*sc, lineH=16*sc;
				const SLong top=SLong(Float(72)*Float(physicalHeight)/Float(480));
				ULong z=3;
				g_lpLib3d->SetGlobal( TOGGLE_GLOBAL2DZDEPTH, &z );
				SmokedGlassBox((physicalWidth-w)/2,top-4*sc,w,2*lineH+6*sc,INFO_BAR_COL,INFO_BAR_ALPHA);
				g_lpLib3d->SetGlobal( TOGGLE_GLOBAL2DZDEPTH, &z );
				g_lpLib3d->SetFontColour(TEXT_MAP_WHITE);
				SWord x=SWord((physicalWidth-w0)/2), y=SWord(top);
				PrintAt2(x,y,l0);
				x=SWord((physicalWidth-w1)/2); y=SWord(top+lineH);
				PrintAt2(x,y,l1);
				if (getenv("BOB_TRACE_PADREPLAY") && !bobHintOn)
					fprintf(stderr,"[padreplay] hint drawn at y=%d (screen %dx%d): \"%s\" / \"%s\"\n",(int)top,(int)physicalWidth,(int)physicalHeight,l0,l1);
				bobHintOn=1;
			}
			else
			{
				if (getenv("BOB_TRACE_PADREPLAY") && bobHintOn) fprintf(stderr,"[padreplay] hint hidden (playing or leaving)\n");
				bobHintOn=0;
			}
		}
#endif

		g_lpLib3d->SetGlobal( TOGGLE_GLOBAL2DZDEPTH, 1 );

		DisplayMouseCursor();

		if (_DPlay.SimulateExitKey)
			pNewScr=pCurScr=NULL;
	}
	else if (pNewScr==NULL && _MsgBuffer.thereIsANewMessage)
	{
		_MsgBuffer.thereIsANewMessage=false;
		_MsgBuffer.InitMessageWindow();
		msgText[0]=_MsgBuffer.Callsign(1)+*_MsgBuffer.lateststring;
		otherText[0]="";
		ChopStr(msgText[0],msgText[1]);
		messageTimer=5*ONE_SECOND_TIME;
	}

	if (doInteractiveCockpit)
		DisplayMouseCursor();

	if (pCurScr==NULL)
	{
		RestoreMouse();
	}

	SWord	tmpX,tmpY;
	for (int namecnt=0;namecnt < nameTableCnt;namecnt++)
	{
		g_lpLib3d->SetFontColour(NameTable[namecnt].colour);

		tmpX = NameTable[namecnt].x;
		tmpY = NameTable[namecnt].y;
		PrintAt2(tmpX,tmpY,NameTable[namecnt].text,true);
	}

	nameTableCnt = 0;

	DrawPeripheralBlobs();

	g_lpLib3d->GiveHint(HINT_3DRENDER);
	g_lpLib3d->SetGlobal( TOGGLE_GLOBAL2DZDEPTH, ULong(0) );
	g_lpLib3d->PopMatrix(MATRIX_OBJECT);
	g_lpLib3d->PopMatrix(MATRIX_VIEWER);
	g_lpLib3d->PopMatrix(MATRIX_PROJECTION);
}

const UWord MapScreenX=370;
const UWord MapScreenY=34;
const UWord MapScreenWidth=241;
const UWord MapScreenHeight=272;
const UWord MapGridXOffset=10;
const UWord MapGridYOffset=10;
const UWord MapColumnWidth=MapScreenWidth;
const UWord MapRowHeight=10;
const UWord MapGridNumCols=1;
const UWord MapGridNumRows=10;

const UWord RadioScreenWidth=160;
const UWord RadioScreenHeight=200;

const UWord CommsChatWidth=480;
const UWord CommsChatHeight=160;

inline void MakeTimeString(char* str,int time)
{
	time/=6000;
	int mins=time%60;
	time=time/60;
	time%=24;
	sprintf(str,"%2d:%02d",time,mins);
}

inline WayPointPtr FindNextWP(UNIQUE_ID uid,WayPointPtr wp)
{
	WayPointPtr nwp=wp;
	if (nwp==NULL)
		return nwp;
	nwp=nwp->next;
	while (nwp!=NULL && (uid.count<nwp->skipunder || uid.count>nwp->skipover))
		nwp=nwp->next;
	return nwp;
}

inline WayPointPtr FindPrevWP(UNIQUE_ID uid,WayPointPtr wp)
{
	WayPointPtr nwp=wp;
	if (nwp==NULL)
		return nwp;
	nwp=nwp->prev;
	while (nwp!=NULL && (uid.count<nwp->skipunder || uid.count>nwp->skipover))
		nwp=nwp->prev;
	return nwp;
}

void MapScr::UpdateWaypointDisplay()
{
}

void MapScr::UpdateMessageDisplay()
{
	SWord messageX=SWord(Float(1)*Float(OverLay.physicalWidth)/Float(640));
	SWord messageY=SWord(Float(438)*Float(OverLay.physicalHeight)/Float(480));
	SWord messageH=SWord(Float(14)*Float(OverLay.physicalHeight)/Float(480));

	if (Manual_Pilot.ControlledAC2 &&
		Manual_Pilot.ControlledAC2->waypoint)
		OverLay.curr_waypoint=Manual_Pilot.ControlledAC2->waypoint;

	ULong messageColours[3]={TEXT_MAP_WHITE,TEXT_HI,TEXT_MAP_WHITE};

	for (SLong i=2;i>=0;i--)
	{
		SWord localX,localY;
		localX=messageX;
		localY=messageY;
		messageY+=messageH;
		CString cs=_MsgBuffer.Callsign(i)+_MsgBuffer.MessageBody(i);
		OverLay.g_lpLib3d->SetFontColour(messageColours[i]);
		if (i==1)
		{
			if (!OverLay.pScrollyText)
			{
				SWord targetIndex=OverLay.CalcTargIndex(cs);
				OverLay.pScrollyText=new COverlay::ScrollyText(targetIndex);
			}
			cs=OverLay.pScrollyText->Scroll(cs,OverLay.pvp->RealFrameTime());
		}
		OverLay.MakeDotDotDot(cs);
		OverLay.PrintAt2(localX,localY,const_cast<char*>(LPCTSTR(cs)));
	} 
	HandleUpDnLftRgtToggleKeys();
	_MsgBuffer.MessageParticipants(1,OverLay.message_caller,OverLay.message_callee,OverLay.message_target);
	if (!OverLay.fZoomedMap) ShowItemIcons(false);
	else					 ShowItemIconsZoomed(false);

	messageX=16+SWord(Float(8)*Float(OverLay.physicalWidth)/Float(640));
	messageY=SWord(Float(3)*Float(OverLay.physicalHeight)/Float(480));
	if (Save_Data.gamedifficulty[GD_VISIBLEMIGSCHEAT])
	{
		SLong viewer_x=Manual_Pilot.ControlledAC2->World.X;
		SLong viewer_z=Manual_Pilot.ControlledAC2->World.Z;
		char block[128];
		sprintf(block,"WX: %d WZ: %d",viewer_x,viewer_z);
		OverLay.PrintAt2(messageX,messageY,block);
		messageX=16+SWord(Float(8)*Float(OverLay.physicalWidth)/Float(640));
		messageY=SWord(Float(3)*Float(OverLay.physicalHeight)/Float(480))+16;
		block[4]=char(0);
		SLong xof=(viewer_x&0x1FFFFF)>>10;
		SLong val=viewer_x>>(17+3);
		block[2]=char(val&0x7)+'1';
		val>>=3;
		block[0]=char(val)+'1';
		SLong zof=2047-((viewer_z&0x1FFFFF)>>10);
		val=viewer_z>>(17+3);
		block[3]=char(val&0x7)+'1';
		val>>=3;
		block[1]=char(val)+'1';
		OverLay.PrintAt2(messageX,messageY,block);
		sprintf(block," xoff %d ",xof);
		OverLay.PrintAt2(messageX,messageY,block);
		sprintf(block,"zoff %d ",zof);
		OverLay.PrintAt2(messageX,messageY,block);
		{
			ULong x = Manual_Pilot.ControlledAC2->World.X >> Grid_Base::WORLDSPACEMOD;
			ULong z = Manual_Pilot.ControlledAC2->World.Z >> Grid_Base::WORLDSPACEMOD;
			char blockStr[7];
			blockStr[6] = char(0);
			blockStr[5] = '1'+char(z%8);
			blockStr[3] = '1'+char((z/8)%8);
			blockStr[1] = '1'+char((z/64)%8);
			blockStr[4] = '1'+char(x%8);
			blockStr[2] = '1'+char((x/8)%8);
			blockStr[0] = '1'+char((x/64)%8);
			SWord posx = 10, posy = 40;
			OverLay.PrintAt2( posx, posy, blockStr );
		}
	}
	else
	{
		CString placeName=_MsgBuffer.GetPlaceName(Manual_Pilot.ControlledAC2->World);
		int time=OverLay.pvp->TimeOfDay();
		char timeStr[]="hh:mm\0";
		MakeTimeString(timeStr,time);
		CString csTime=timeStr;
		csTime+="        "+placeName;
		OverLay.PrintAt2(messageX,messageY,const_cast<char*>(LPCTSTR(csTime)));
	}
	if (Key_Tests.KeyPress3d(ZOOMIN))		
	{
		_MsgBuffer.DecMessageWindow();
		delete OverLay.pScrollyText;
		OverLay.pScrollyText=NULL;
	}
	else if (Key_Tests.KeyPress3d(ZOOMOUT))	
	{
		_MsgBuffer.IncMessageWindow();
		delete OverLay.pScrollyText;
		OverLay.pScrollyText=NULL;
	}
}

#define MAP_SCREEN_ORIGIN_X_640	0
#define MAP_SCREEN_ORIGIN_Y_640 0
#define MAP_SCREEN_WIDTH_640	640
#define MAP_SCREEN_HEIGHT_640	480

#define MAP_SCALE				1
#define MAP_TEXTURE_WIDTH		(256<<MAP_SCALE)
#define MAP_TEXTURE_HEIGHT		(512<<MAP_SCALE)

inline SWord WorldXToTu(SLong wx)
{
	const SLong grid_scale=8;
 	const SLong grid_size=1<<(21-grid_scale);
	const SLong grid_start=11*grid_size;
	const SLong grid_width=37*grid_size;
	wx>>=grid_scale;
	wx-=grid_start;
	wx<<=(8+MAP_SCALE);
	wx/=grid_width;
	return SWord(wx+(8<<MAP_SCALE));
}

inline SWord WorldZToTv(SLong wz)
{
	const SLong grid_scale=8;
 	const SLong grid_size=1<<(21-grid_scale);
	const SLong grid_start=0;
	const SLong grid_width=64*grid_size;
	wz>>=grid_scale;
	wz-=grid_start;
	wz<<=(9+MAP_SCALE);
	wz/=grid_width;
	wz=(512<<MAP_SCALE)-wz;
	return SWord(wz);
}

const float XSCALEFUDGE=1.15;

inline SWord WorldXToSx640(SLong wx,SWord *x)
{
	SWord texel_u=WorldXToTu(wx);
	Float frac_u=Float(texel_u-x[0])/Float(x[1]-x[0]);
	SWord screen_x=MAP_SCREEN_ORIGIN_X_640+SWord(XSCALEFUDGE*frac_u*Float(MAP_SCREEN_WIDTH_640));
	return screen_x;
}

inline SWord WorldZToSy640(SLong wz,SWord *y)
{
	SWord texel_v=WorldZToTv(wz);
	Float frac_v=Float(texel_v-y[0])/Float(y[1]-y[0]);
	SWord screen_y=MAP_SCREEN_ORIGIN_Y_640+SWord(frac_v*Float(MAP_SCREEN_HEIGHT_640));
	return screen_y;
}

inline	void	WorldToSxy(Coords3D& pos,SWord& screenx, SWord& screeny)
{
	float	rhw = 1./float(Three_Dee.ViewerY());
	
	screenx = (float(pos.X - Three_Dee.ViewerX())*rhw*320.)+320.;
	screeny = (float(pos.Z - Three_Dee.ViewerZ())*-rhw*240.)+240.;
}

inline SWord WorldXToSx640Zoomed(SLong wx,SLong *x)
{
	Float frac_u=Float(wx-x[0])/Float(x[1]-x[0]);
	SWord screen_x=SWord(frac_u*Float(640));
	return screen_x;
}

inline SWord WorldZToSy640Zoomed(SLong wz,SLong *y)
{
	Float frac_v=Float(wz-y[0])/Float(y[1]-y[0]);
	SWord screen_y=SWord(frac_v*Float(480));
	return screen_y;
}

inline UWord MapClipFlags(SWord ix,SWord iy,SWord *x,SWord *y)
{
	UWord clipResult=0;
	if (ix<x[0])		clipResult|=OFFLEFT;
	else if (ix>x[1])	clipResult|=OFFRIGHT;
	if (iy<y[0])		clipResult|=OFFTOP;
	else if (iy>y[1])	clipResult|=OFFBOTTOM;
	return clipResult;
}

inline UWord MapClipFlagsZoomed(SLong ix,SLong iy,SLong *x,SLong *y)
{
	UWord clipResult=0;
	if (ix<x[0])		clipResult|=OFFLEFT;
	else if (ix>x[1])	clipResult|=OFFRIGHT;
	if (iy<y[0])		clipResult|=OFFTOP;
	else if (iy>y[1])	clipResult|=OFFBOTTOM;
	return clipResult;
}

inline bool ClipPoint(SWord& x,SWord& y,UWord f,SWord *xc,SWord *yc)
{
	D3DVALUE frac;
	SWord temp;
	UWord temp2;

	if (f&OFFTOP)
	{
		y = yc[0];

		f=MapClipFlags(x,y,xc,yc);
	}

	if (f&OFFBOTTOM)
	{
		y = yc[1];

		f=MapClipFlags(x,y,xc,yc);
	}

	if (f&OFFLEFT)
	{
		x = xc[0];

		f=MapClipFlags(x,y,xc,yc);
	}

	if (f&OFFRIGHT)
	{
		x=xc[1];
		f=MapClipFlags(x,y,xc,yc);
	}
	return f==0?true:false;
}

inline bool ClipLine(SWord *x,SWord *y,UWord *f,SWord *xc,SWord *yc)
{
	Float frac;
	SWord temp;
	UWord temp2;

	if ((f[0]|f[1])&OFFTOP)
	{
		if (f[0]&OFFTOP)
		{
			temp=x[0]; x[0]=x[1]; x[1]=temp;
			temp=y[0]; y[0]=y[1]; y[1]=temp;
			temp2=f[0]; f[0]=f[1]; f[1]=temp2;
		}
		frac=Float(yc[0]-y[0])/Float(y[1]-y[0]);
		y[1]=yc[0];
		x[1]=x[0]+SWord(frac*Float(x[1]-x[0]));
		f[1]=MapClipFlags(x[1],y[1],xc,yc);
	}

	if ((f[0]|f[1])&OFFBOTTOM)
	{
		if (f[0]&OFFBOTTOM)
		{
			temp=x[0]; x[0]=x[1]; x[1]=temp;
			temp=y[0]; y[0]=y[1]; y[1]=temp;
			temp2=f[0]; f[0]=f[1]; f[1]=temp2;
		}
		frac=Float(yc[1]-y[0])/Float(y[1]-y[0]);
		y[1]=yc[1];
		x[1]=x[0]+SWord(frac*Float(x[1]-x[0]));
		f[1]=MapClipFlags(x[1],y[1],xc,yc);
	}

	if ((f[0]|f[1])&OFFLEFT)
	{
		if (f[0]&OFFLEFT)
		{
			temp=x[0]; x[0]=x[1]; x[1]=temp;
			temp=y[0]; y[0]=y[1]; y[1]=temp;
			temp2=f[0]; f[0]=f[1]; f[1]=temp2;
		}
		frac=Float(xc[0]-x[0])/Float(x[1]-x[0]);
		x[1]=xc[0];
		y[1]=y[0]+SWord(frac*Float(y[1]-y[0]));
		f[1]=MapClipFlags(x[1],y[1],xc,yc);
	}

	if ((f[0]|f[1])&OFFRIGHT)
	{
		if (f[0]&OFFRIGHT)
		{
			temp=x[0]; x[0]=x[1]; x[1]=temp;
			temp=y[0]; y[0]=y[1]; y[1]=temp;
			temp2=f[0]; f[0]=f[1]; f[1]=temp2;
		}
		frac=Float(xc[1]-x[0])/Float(x[1]-x[0]);
		x[1]=xc[1];
		y[1]=y[0]+SWord(frac*Float(y[1]-y[0]));
		f[1]=MapClipFlags(x[1],y[1],xc,yc);
	}
	return (f[0]|f[1])==0?true:false;
	return true;
}

inline bool ClipLineZoomed(SLong *x,SLong *y,UWord *f,SLong *xc,SLong *yc)
{
	Float frac;
	SLong temp;
	UWord temp2;

	if ((f[0]|f[1])&OFFTOP)
	{
		if (f[0]&OFFTOP)
		{
			temp=x[0]; x[0]=x[1]; x[1]=temp;
			temp=y[0]; y[0]=y[1]; y[1]=temp;
			temp2=f[0]; f[0]=f[1]; f[1]=temp2;
		}
		frac=Float(yc[0]-y[0])/Float(y[1]-y[0]);
		y[1]=yc[0];
		x[1]=x[0]+SLong(frac*Float(x[1]-x[0]));
		f[1]=MapClipFlagsZoomed(x[1],y[1],xc,yc);
	}

	if ((f[0]|f[1])&OFFBOTTOM)
	{
		if (f[0]&OFFBOTTOM)
		{
			temp=x[0]; x[0]=x[1]; x[1]=temp;
			temp=y[0]; y[0]=y[1]; y[1]=temp;
			temp2=f[0]; f[0]=f[1]; f[1]=temp2;
		}
		frac=Float(yc[1]-y[0])/Float(y[1]-y[0]);
		y[1]=yc[1];
		x[1]=x[0]+SLong(frac*Float(x[1]-x[0]));
		f[1]=MapClipFlagsZoomed(x[1],y[1],xc,yc);
	}

	if ((f[0]|f[1])&OFFLEFT)
	{
		if (f[0]&OFFLEFT)
		{
			temp=x[0]; x[0]=x[1]; x[1]=temp;
			temp=y[0]; y[0]=y[1]; y[1]=temp;
			temp2=f[0]; f[0]=f[1]; f[1]=temp2;
		}
		frac=Float(xc[0]-x[0])/Float(x[1]-x[0]);
		x[1]=xc[0];
		y[1]=y[0]+SLong(frac*Float(y[1]-y[0]));
		f[1]=MapClipFlagsZoomed(x[1],y[1],xc,yc);
	}

	if ((f[0]|f[1])&OFFRIGHT)
	{
		if (f[0]&OFFRIGHT)
		{
			temp=x[0]; x[0]=x[1]; x[1]=temp;
			temp=y[0]; y[0]=y[1]; y[1]=temp;
			temp2=f[0]; f[0]=f[1]; f[1]=temp2;
		}
		frac=Float(xc[1]-x[0])/Float(x[1]-x[0]);
		x[1]=xc[1];
		y[1]=y[0]+SLong(frac*Float(y[1]-y[0]));
		f[1]=MapClipFlagsZoomed(x[1],y[1],xc,yc);
	}
	return (f[0]|f[1])==0?true:false;
	return true;
}

void WorldToScreenXY( double& sx, double& sy, COORDS3D& pos )
{
	double	rhw = 1.f/double(Three_Dee.ViewerY());
	const double	sxScale = double(OverLay.physicalWidth)*.5f;
	const double	syScale = double(OverLay.physicalHeight)*.5f;
	
	sx = (double(pos.X - Three_Dee.ViewerX())*rhw*sxScale)+sxScale;
	sy = (double(pos.Z - Three_Dee.ViewerZ())*-rhw*syScale)+syScale;
}

inline bool ClipLineToScreen( double& sx, double& sy, double& ex, double& ey )
{
	bool retVal = false;

	const double sw = OverLay.physicalWidth;
	const double sh = OverLay.physicalHeight;
	
	const ULong CLIP_LEFT = 1;
	const ULong CLIP_RIGHT = 2;
	const ULong CLIP_TOP = 4;
	const ULong CLIP_BOTTOM = 8;

	ULong ccs = 0;
	ULong cce = 0;
	if ( sx < 0.f )
	{
		ccs+=CLIP_LEFT;
	}
	if ( ex < 0.f )
	{
		cce+=CLIP_LEFT;
	}
	if ( sx > sw )
	{
		ccs+=CLIP_RIGHT;
	}
	if ( ex > sw )
	{
		cce+=CLIP_RIGHT;
	}
	if ( sy < 0.f )
	{
		ccs+=CLIP_TOP;
	}
	if ( ey < 0.f )
	{
		cce+=CLIP_TOP;
	}
	if ( sy > sh )
	{
		ccs+=CLIP_BOTTOM;
	}
	if ( ey > sh )
	{
		cce+=CLIP_BOTTOM;
	}

	if ( (cce&ccs) == 0 )
	{
		retVal = true;
		if ( (cce|ccs) != 0 )
		{
			const double m	= (ey-sy)/(ex-sx);
			const double rm	= 1.f/m;
			const double c	= sy - sx*m;

			if ( ccs&CLIP_LEFT )
			{
				sx = 0.f;
				sy = m*0.f+c;
			}
			if ( cce&CLIP_LEFT )
			{
				ex = 0.f;
				ey = m*0.f+c;
			}
			if ( ccs&CLIP_RIGHT )
			{
				sx = sw;
				sy = m*sw+c;
			}
			if ( cce&CLIP_RIGHT )
			{
				ex = sw;
				ey = m*sw+c;
			}
			if ( ccs&CLIP_TOP )
			{
				sy = 0.f;
				sx = (-c)*rm;
			}
			if ( cce&CLIP_TOP )
			{
				ey = 0.f;
				ex = (-c)*rm;
			}
			if ( ccs&CLIP_BOTTOM )
			{
				sy = sh;
				sx = (sh-c)*rm;
			}
			if ( cce&CLIP_BOTTOM )
			{
				ey = sh;
				ex = (sh-c)*rm;
			}
		}
	}
	return retVal;
}

void MapScr::ShowItemIcons(bool flag)
{

	if (Key_Tests.KeyPress3d(SEEMIGS))
	{
			Save_Data.gamedifficulty^=GD_VISIBLEMIGSCHEAT;
	}

}

void MapScr::ShowItemIconsZoomed(bool flag)
{
}

MESSAGE_STRUC* localMsg;
DecisionAI* localDec;

void MapScr::ShowPositionIndicators()
{

	SWord _TopY=40;
	SWord _LeftX=8;
	SWord _Width=368;
	SWord _Height=16;
	SWord _Height_2=_Height>>1;
	SWord _Height_3_2=_Height_2+(_Height_2>>1);

	OverLay.startMarker=_Replay.BeginMarkPos;
	OverLay.endMarker=_Replay.EndMarkPos;
	OverLay.curPos=_Replay.CurrPos;

	SLong startBlockX=OverLay.startMarker;
	SLong endBlockX=OverLay.endMarker;
	SLong currentPosX=OverLay.curPos;

	startBlockX=((startBlockX*_Width)>>8)+_LeftX;
	endBlockX=((endBlockX*_Width)>>8)+_LeftX;
	currentPosX=((currentPosX*_Width)>>8)+_LeftX;

	float scx = float(OverLay.physicalWidth)/640.0;
	float scy = float(OverLay.physicalHeight)/480.0;
#define SCALE_ME_X( arg ) arg=float(float(arg)*scx)
#define SCALE_ME_Y( arg ) arg=float(float(arg)*scy)

	SCALE_ME_Y( _TopY );
	SCALE_ME_Y( _Height );
	SCALE_ME_Y( _Height_2 );
	SCALE_ME_X( startBlockX );
	SCALE_ME_X( currentPosX );
	SCALE_ME_X( endBlockX );

	OverLay.DrawLine(startBlockX,_TopY+_Height-_Height_3_2,startBlockX,_TopY+_Height,Colour(21));
	OverLay.DrawLine(endBlockX,_TopY+_Height-_Height_3_2,endBlockX,_TopY+_Height,Colour(21));
	OverLay.DrawLine(currentPosX,_TopY+_Height-_Height_2,currentPosX,_TopY+_Height,Colour(31));

}

void MapScr::HandleUpDnLftRgtToggleKeys()
{

	bool abort=false;

	OptionList* pCurOpt=optionList;

	while (pCurOpt->key!=SEL_EOL && pCurOpt->key!=OverLay.hilight) pCurOpt++;

	if (pCurOpt->key==SEL_EOL || OverLay.hilight==SEL_NONE)
	{
		pCurOpt=optionList;
		while (pCurOpt->key!=SEL_EOL && pCurOpt->key!=SEL_BLANK) pCurOpt++;
		if (pCurOpt->key==SEL_EOL)
			return;
	}

	if (Key_Tests.KeyPress3d(ROTUP) ||
		Key_Tests.KeyPress3d(ROTLEFT))
	{

		if (uintptr_t(--pCurOpt)<uintptr_t(optionList))
		{
			pCurOpt=optionList;
			while (pCurOpt[1].key!=SEL_EOL) pCurOpt++;
		}
		abort=false;
		while (pCurOpt->key==SEL_BLANK)
		{
			if (uintptr_t(--pCurOpt)<uintptr_t(optionList))
			{
				if (abort) return;
				pCurOpt=optionList;
				while (pCurOpt[1].key!=SEL_EOL) pCurOpt++;
				abort=true;
			}
		}
		OverLay.hilight=(Key)pCurOpt->key;
	}
	else if (Key_Tests.KeyPress3d(ROTDOWN) ||
			 Key_Tests.KeyPress3d(ROTRIGHT))
	{

		pCurOpt++;
		if (pCurOpt->key==SEL_EOL || pCurOpt->key==SEL_BLANK)
		{
			if (pCurOpt->key==SEL_EOL)	pCurOpt=optionList;

			while (pCurOpt->key!=SEL_BLANK)
			{
				pCurOpt++;
				if (pCurOpt->key==SEL_EOL)
				{
					if (abort) return;
					abort=true;
					pCurOpt=optionList;
				}
			}
		}
		OverLay.hilight=(Key)pCurOpt->key;
	}
	else if (Key_Tests.KeyPress3d(SHOOT))
	{
		if (pCurOpt->selRtn!=NULL)
			OverLay.pNewScr=(this->*(pCurOpt->selRtn))(pCurOpt->resIDOffset,(Key)pCurOpt->key);
	}
}

Key MapScr::FirstMapInit()
{
	OverLay.fZoomedMap=false;
	if (Manual_Pilot.ControlledAC2 && 
		Manual_Pilot.ControlledAC2->waypoint)	
		OverLay.curr_waypoint=Manual_Pilot.ControlledAC2->waypoint;
	else			
		OverLay.curr_waypoint=NULL;
	_MsgBuffer.InitMessageWindow();
	if (!_DPlay.Implemented)
		OverLay.keyFlags=KF_PAUSEON;
	return SEL_0;
}

MapScr* MapScr::SelectFromFirstMap(UByte&,Key k)
{
	MapScr* retval=this;

	switch (k)
	{
	case SEL_1:
		retval=&COverlay::accelMapScr;
		OverLay.fZoomedMap=false;
		break;
	case SEL_2:
		OverLay.SetPossibleLandscapeResfresh();
		retval=&COverlay::waypointMapScr;
		break;
	case SEL_3:
		if ( Manual_Pilot.ControlledAC2 && Manual_Pilot.ControlledAC2->classtype->aerobaticfactor != AEROBATIC_LOW )
			retval=&COverlay::radioMapScr;
		break;
	case SEL_4:
		OverLay.DoPossibleLandscapeRefresh();
		OverLay.fZoomedMap=OverLay.fZoomedMap?false:true;
		break;
	case SEL_0:
	case SEL_ESC:
		OverLay.SetPossibleLandscapeResfresh();
		OverLay.keyFlags=KF_PAUSEOFF|KF_ACCELOFF;
		OverLay.pvp->ReturnFromMap();
		retval=NULL;
		break;
	default:
		break;
	}
	return retval;
}

MapScr COverlay::firstMapScr=
{
	MapScr::SCALE_GRIDORIGIN+
	MapScr::SCALE_DYNAMICSIZE+
	MapScr::FLAG_MOUSEOVERHI,
	MapScreenX,MapScreenY,
	MapScreenWidth,MapScreenHeight,
	MapGridXOffset,MapGridYOffset,
	SET_WIPE_TEXTURE(RADIONO),
	TEXT_MAP_BLACK,
	TEXT_HI,
	MapColumnWidth,MapRowHeight,
	MapGridNumCols,MapGridNumRows,
	0x0000,
	&MapScr::FirstMapInit,
	&MapScr::UpdateMessageDisplay,
	{
		{IDS_MAP_ACCEL,0,SEL_1,&MapScr::SelectFromFirstMap},
		{IDS_MAP_WAYPOINTS,0,SEL_2,&MapScr::SelectFromFirstMap},
		{IDS_MAP_RADIO,0,SEL_3,&MapScr::SelectFromFirstMap},
		{IDS_MAP_ZOOM,0,SEL_4,&MapScr::SelectFromFirstMap},
		MSBlankLine,
		MSEscapeLine(&MapScr::SelectFromFirstMap),
		{IDS_MAP_EXIT,0,SEL_0,&MapScr::SelectFromFirstMap},
		MSListEnd
	}
};


MapScr COverlay::firstMapScrBomber=
{
	MapScr::SCALE_GRIDORIGIN+
	MapScr::SCALE_DYNAMICSIZE+
	MapScr::FLAG_MOUSEOVERHI,
	MapScreenX,MapScreenY,
	MapScreenWidth,MapScreenHeight,
	MapGridXOffset,MapGridYOffset,
	SET_WIPE_TEXTURE(RADIONO),
	TEXT_MAP_BLACK,
	TEXT_HI,
	MapColumnWidth,MapRowHeight,
	MapGridNumCols,MapGridNumRows,
	0x0000,
	&MapScr::FirstMapInit,
	&MapScr::UpdateMessageDisplay,
	{
		{IDS_MAP_ACCEL,0,SEL_1,&MapScr::SelectFromFirstMap},
		{IDS_MAP_WAYPOINTS,0,SEL_2,&MapScr::SelectFromFirstMap},
		MSBlankLine,
		{IDS_MAP_ZOOM,0,SEL_4,&MapScr::SelectFromFirstMap},
		MSBlankLine,
		MSEscapeLine(&MapScr::SelectFromFirstMap),
		{IDS_MAP_EXIT,0,SEL_0,&MapScr::SelectFromFirstMap},
		MSListEnd
	}
};

void COverlay::SendMessageAndCall(MESSAGE_STRUC* msg,DecisionAI* dec)
{
	if (msg->callee==Persons2::PlayerSeenAC)
		msg->callee=Persons2::PlayerGhostAC;
	if (msg->caller==Persons2::PlayerSeenAC)
		msg->caller=Persons2::PlayerGhostAC;
	if (msg->target==Persons2::PlayerSeenAC)
		msg->target=Persons2::PlayerGhostAC;

	if (dec)
		dec->UserMsgDecision((AirStruc*)msg->callee,msg->target,(AirStruc*)msg->callee,&Art_Int,msg);
	msg->SetPriority(PRI_MAX);
	_Radio.TriggerMsg(*msg);
}

void COverlay::MsgOptionSelected(MESSAGE_STRUC* msg,SLong op)
{
	DecisionAI* dec=msg->decisionhandler;

	DecisionMessage(dec,op,msg->callee,msg->target,msg->callee);

}

void COverlay::ActionMessage(MESSAGE_STRUC* msg)
{

	MapScr::OptionList termOpt=MSListEnd;
	MapScr::OptionList escOpt=MSEscapeLine(&MapScr::SelectFrom3DOrders);
	MapScr::OptionList blankOpt=MSBlankLine;
	MapScr::OptionList miscOpt={IDS_INDIRECT00,0,SEL_1,&MapScr::SelectFrom3DOrders};

	Kludge();
	if (!Manual_Pilot.ControlledAC2->Status.deadtime &&
		!pCurScr)
	{
		localMsg=msg;

		if (msg->decisionhandler)
		{
			DecisionAI* dec=msg->decisionhandler;
			DecisionAI::OptionRef* opt=dec->GetMsgOptions();
			MapScr* map=&orders3dScr;
			MapScr::OptionList* ol=map->optionList;
			SLong oc=0;
			while (opt->optionmsg!=PHRASE_NULL && oc<9)
			{
				miscOpt.resID=_Radio.PanelPhraseToResource(opt->optionmsg);
				*ol++=miscOpt;
				miscOpt.key++;
				opt++;
				oc++;
			}
			while (oc++<9)	*ol++=blankOpt;
			*ol++=escOpt;
			*ol=termOpt;

			SetToOrdersScreen();
		}
	}
}

EXTERNAI(GroupInfoMsg,		 AirStrucPtr);
EXTERNAI(GroupInfoMsgFolRaf, AirStrucPtr);
EXTERNAI(GroupInfoMsgFolLuf, AirStrucPtr);
EXTERNAI(PreCombatMsg,		 AirStrucPtr);
EXTERNAI(PreCombatMsgLuf,	 AirStrucPtr);
EXTERNAI(CombatMsg,			 AirStrucPtr);
EXTERNAI(CombatMsgFolRaf,	 AirStrucPtr);
EXTERNAI(CombatMsgFolLuf,	 AirStrucPtr);
EXTERNAI(PostCombatMsg,		 AirStrucPtr);
EXTERNAI(TowerMsg,			 AirStrucPtr);
EXTERNAI(Strike,			 AirStrucPtr);
EXTERNAI(QuitContinue,		 AirStrucPtr);

Key MapScr::UserMsgInit()
{
	return SEL_0;
}

MapScr* MapScr::SelectFromUserMsg(UByte&,Key k)
{
	MapScr* retval=NULL;
	localDec=NULL;

	AirStrucPtr player = Persons2::PlayerGhostAC;

	bool toweronly = false;
		if(		((Persons2::PlayerSeenAC->movecode == AUTO_TRAININGTAKEOFF)	|| (Persons2::PlayerSeenAC->movecode == AUTO_TRAININGLANDING))
			||	(Art_Int.CountFormationSize(Persons2::PlayerGhostAC) == 1)	)
		toweronly = true;

	switch (k)
	{
		case SEL_1:		
			localDec = NULL;
			if(!toweronly)
			{
				if(player->formpos == 0)				localDec = GroupInfoMsg;
				else 
					if(player->nationality == NAT_RAF)	localDec = GroupInfoMsgFolRaf;
					else								localDec = GroupInfoMsgFolLuf;
			}
			break;

		case SEL_2:
			localDec = NULL;
			if(!toweronly)
			{
				if(player->formpos == 0)
					if(player->nationality == NAT_RAF)	localDec = PreCombatMsg;
					else								localDec = PreCombatMsgLuf;
			}
			break;

		case SEL_3:
			localDec = NULL;
			if(!toweronly)
			{
				if(player->formpos == 0)				localDec = CombatMsg;
				else
					if(player->nationality == NAT_RAF)	localDec = CombatMsgFolRaf;
					else								localDec = CombatMsgFolLuf;
			}
			break;

		case SEL_4:
			localDec = NULL;
			if(!toweronly)
				if(player->formpos == 0)				localDec = PostCombatMsg;
			break;

		case SEL_5:
			localDec = TowerMsg;
		break;

		case SEL_6:
			localDec = NULL;
			if(!toweronly)
				if((player->formpos == 0) && ((player->classtype->visible == JU87) || (player->classtype->visible == ME110)))
					localDec = Strike;
		break;
		
		case SEL_7:

			if (_DPlay.Implemented)
				retval=&COverlay::commsRecipientOrdersScr;
			localDec = NULL;
			break;

		case SEL_8:
			localDec=NULL;
			if (_DPlay.Implemented)
				retval = &COverlay::commsMsgOrdersScr;
			break;
	
		default:
			break;
	}

	if (localDec!=NULL)
	{
		retval=&COverlay::userOptionsScr;
	}
	return retval;
}

MapScr COverlay::commsChatDialog=
{
	MapScr::JUSTIFY_CENTRE_SX+MapScr::SCALE_GRIDWH,
	MapScreenX,MapScreenY,
	CommsChatWidth,CommsChatHeight,
	MapGridXOffset,MapGridYOffset,
	SET_WIPE_TEXTURE(RADIONO),
	TEXT_MAP_WHITE,
	TEXT_HI,
	MapColumnWidth,MapRowHeight,
	2,5,
	0x0000,
	&MapScr::CommsTextInit,
	&MapScr::CommsTextUpdateDisplay,
	{
		MSEscapeLine(&MapScr::SelectCommsChat),
		MSEscapeLine(&MapScr::SelectCommsChat),
		MSEscapeLine(&MapScr::SelectCommsChat),
		MSEscapeLine(&MapScr::SelectCommsChat),
		MSEscapeLine(&MapScr::SelectCommsChat),
		MSEscapeLine(&MapScr::SelectCommsChat),
		MSEscapeLine(&MapScr::SelectCommsChat),
		MSEscapeLine(&MapScr::SelectCommsChat),
		{IDS_COMMSDIALOK,		0,	SEL_ENTER,	&MapScr::SelectCommsChat},
		{IDS_COMMSDIALCANCEL,	0,	SEL_0,		&MapScr::SelectCommsChat},
		MSListEnd
	}
};

MapScr COverlay::userMsgScrLead=
{
	MapScr::JUSTIFY_CENTRE_SX+
	MapScr::SCALE_DYNAMICSIZE,
	MapScreenX,MapScreenY,
	RadioScreenWidth,RadioScreenHeight,
	MapGridXOffset,MapGridYOffset,
	SET_WIPE_TEXTURE(RADIONO),
	TEXT_MAP_WHITE,
	TEXT_HI,
	MapColumnWidth,MapRowHeight,
	MapGridNumCols,MapGridNumRows,
	0x0000,
	&MapScr::Orders3DInit,
	&MapScr::TimeLimitedDisplay,
	{
		{IDS_UM_GROUPINFO,	0,	SEL_1,	&MapScr::SelectFromUserMsg},
		{IDS_UM_PRECOMBAT,	0,	SEL_2,	&MapScr::SelectFromUserMsg},
		{IDS_UM_COMBAT,		0,	SEL_3,	&MapScr::SelectFromUserMsg},
		{IDS_UM_POSTCOMBAT,	0,	SEL_4,	&MapScr::SelectFromUserMsg},
		{IDS_UM_TOWER,		0,	SEL_5,	&MapScr::SelectFromUserMsg},
		MSEscapeLine(&MapScr::SelectFromUserMsg),
		MSEscapeLine(&MapScr::SelectFromUserMsg),
		{IDS_MAP_EXIT,		0,	SEL_0,	&MapScr::SelectFromUserMsg},
		MSListEnd
	}
};

MapScr COverlay::userMsgScrLeadBomb=
{
	MapScr::JUSTIFY_CENTRE_SX+
	MapScr::SCALE_DYNAMICSIZE,
	MapScreenX,MapScreenY,
	RadioScreenWidth,RadioScreenHeight,
	MapGridXOffset,MapGridYOffset,
	SET_WIPE_TEXTURE(RADIONO),
	TEXT_MAP_WHITE,
	TEXT_HI,
	MapColumnWidth,MapRowHeight,
	MapGridNumCols,MapGridNumRows,
	0x0000,
	&MapScr::Orders3DInit,
	&MapScr::TimeLimitedDisplay,
	{
		{IDS_UM_GROUPINFO,	0,	SEL_1,	&MapScr::SelectFromUserMsg},
		{IDS_UM_PRECOMBAT,	0,	SEL_2,	&MapScr::SelectFromUserMsg},
		{IDS_UM_COMBAT,		0,	SEL_3,	&MapScr::SelectFromUserMsg},
		{IDS_UM_POSTCOMBAT,	0,	SEL_4,	&MapScr::SelectFromUserMsg},
		{IDS_UM_TOWER,		0,	SEL_5,	&MapScr::SelectFromUserMsg},
		{IDS_UM_FAC,		0,	SEL_6,	&MapScr::SelectFromUserMsg},
		MSEscapeLine(&MapScr::SelectFromUserMsg),
		{IDS_MAP_EXIT,		0,	SEL_0,	&MapScr::SelectFromUserMsg},
		MSListEnd
	}
};

MapScr COverlay::userMsgScrFoll=
{
	MapScr::JUSTIFY_CENTRE_SX+
	MapScr::SCALE_DYNAMICSIZE,
	MapScreenX,MapScreenY,
	RadioScreenWidth,RadioScreenHeight,
	MapGridXOffset,MapGridYOffset,
	SET_WIPE_TEXTURE(RADIONO),
	TEXT_MAP_WHITE,
	TEXT_HI,
	MapColumnWidth,MapRowHeight,
	MapGridNumCols,MapGridNumRows,
	0x0000,
	&MapScr::Orders3DInit,
	&MapScr::TimeLimitedDisplay,
	{
		{IDS_UM_GROUPINFO,	0,	SEL_1,	&MapScr::SelectFromUserMsg},
		MSEscapeLine(&MapScr::SelectFromUserMsg),
		{IDS_UM_COMBAT,		0,	SEL_3,	&MapScr::SelectFromUserMsg},
		MSEscapeLine(&MapScr::SelectFromUserMsg),
		{IDS_UM_TOWER,		0,	SEL_5,	&MapScr::SelectFromUserMsg},
		MSEscapeLine(&MapScr::SelectFromUserMsg),
		MSEscapeLine(&MapScr::SelectFromUserMsg),
		{IDS_MAP_EXIT,		0,	SEL_0,	&MapScr::SelectFromUserMsg},
		MSListEnd
	}
};

MapScr COverlay::userMsgScrTower=
{
	MapScr::JUSTIFY_CENTRE_SX+
	MapScr::SCALE_DYNAMICSIZE,
	MapScreenX,MapScreenY,
	RadioScreenWidth,RadioScreenHeight,
	MapGridXOffset,MapGridYOffset,
	SET_WIPE_TEXTURE(RADIONO),
	TEXT_MAP_WHITE,
	TEXT_HI,
	MapColumnWidth,MapRowHeight,
	MapGridNumCols,MapGridNumRows,
	0x0000,
	&MapScr::Orders3DInit,
	&MapScr::TimeLimitedDisplay,
	{
		MSEscapeLine(&MapScr::SelectFromUserMsg),
		MSEscapeLine(&MapScr::SelectFromUserMsg),
		MSEscapeLine(&MapScr::SelectFromUserMsg),
		MSEscapeLine(&MapScr::SelectFromUserMsg),
		{IDS_UM_TOWER,		0,	SEL_5,	&MapScr::SelectFromUserMsg},
		MSEscapeLine(&MapScr::SelectFromUserMsg),
		MSEscapeLine(&MapScr::SelectFromUserMsg),
		{IDS_MAP_EXIT,		0,	SEL_0,	&MapScr::SelectFromUserMsg},
		MSListEnd
	}
};

MapScr COverlay::userMsgScrCOMMS=
{
	MapScr::JUSTIFY_CENTRE_SX+
	MapScr::SCALE_DYNAMICSIZE,
	MapScreenX,MapScreenY,
	RadioScreenWidth,RadioScreenHeight,
	MapGridXOffset,MapGridYOffset,
	SET_WIPE_TEXTURE(RADIONO),
	TEXT_MAP_WHITE,
	TEXT_HI,
	MapColumnWidth,MapRowHeight,
	MapGridNumCols,MapGridNumRows,
	0x0000,
	&MapScr::Orders3DInit,
	&MapScr::TimeLimitedDisplay,
	{
		{IDS_UM_GROUPINFO,0,SEL_1,&MapScr::SelectFromUserMsg},
		{IDS_UM_PRECOMBAT,0,SEL_2,&MapScr::SelectFromUserMsg},
		{IDS_UM_COMBAT,0,SEL_3,&MapScr::SelectFromUserMsg},
		{IDS_UM_POSTCOMBAT,0,SEL_4,&MapScr::SelectFromUserMsg},
		{IDS_UM_TOWER,0,SEL_5,&MapScr::SelectFromUserMsg},
		{IDS_UM_FAC,0,SEL_6,&MapScr::SelectFromUserMsg},
		{IDS_UM_COMMSPLAYER,0,SEL_7,&MapScr::SelectFromUserMsg},
		{IDS_UM_COMMSMSG,0,SEL_8,&MapScr::SelectFromUserMsg},
		MSEscapeLine(&MapScr::SelectFromUserMsg),
		{IDS_MAP_EXIT,0,SEL_0,&MapScr::SelectFromUserMsg},
		MSListEnd
	}
};

Key MapScr::UserOptionsInit()
{
	MapScr::OptionList termOpt=MSListEnd;
	MapScr::OptionList escOpt=MSEscapeLine(&MapScr::SelectFromUserOptions);
	MapScr::OptionList blankOpt=MSBlankLine;
	MapScr::OptionList quitOpt={IDS_MAP_EXIT,0,SEL_0,&MapScr::SelectFromUserOptions};
	MapScr::OptionList miscOpt={IDS_INDIRECT00,0,SEL_1,&MapScr::SelectFromUserOptions};

	DecisionAI* dec=localDec;
	DecisionAI::OptionRef* opt=dec->GetMsgOptions();
	MapScr* map=this;
	MapScr::OptionList* ol=map->optionList;

	SLong oc=0;
	while (opt->optionmsg!=PHRASE_NULL && oc<9)
	{
		miscOpt.resID=_Radio.PanelPhraseToResource(opt->optionmsg);
		*ol++=miscOpt;
		miscOpt.key++;
		opt++;
		oc++;
	}
	while (oc++<9)	*ol++=blankOpt;
	*ol++=escOpt;
	*ol++=quitOpt;
	*ol=termOpt;
	
	return SEL_0;

}

Key MapScr::UserOptsMapInit()
{
	MapScr::OptionList termOpt=MSListEnd;
	MapScr::OptionList escOpt=MSEscapeLine(&MapScr::SelectFromUserOptsMap);
	MapScr::OptionList quitOpt={IDS_MAP_EXIT,0,SEL_0,&MapScr::SelectFromUserOptsMap};
	MapScr::OptionList miscOpt={IDS_INDIRECT00,0,SEL_1,&MapScr::SelectFromUserOptsMap};

	DecisionAI* dec=localDec;
	DecisionAI::OptionRef* opt=dec->GetMsgOptions();
	MapScr* map=this;
	MapScr::OptionList* ol=map->optionList;

	SLong oc=0;
	while (opt->optionmsg!=PHRASE_NULL && oc<9)
	{
		miscOpt.resID=_Radio.PanelPhraseToResource(opt->optionmsg);
		*ol++=miscOpt;
		miscOpt.key++;
		opt++;
		oc++;
	}
	*ol++=escOpt;
	*ol++=quitOpt;
	*ol=termOpt;

		return SEL_0;

}

MapScr* MapScr::SelectFromUserOptsMap(UByte& a,Key k)
{
	SelectFromUserOptions(a,k);

	if ( Manual_Pilot.ControlledAC2 && Manual_Pilot.ControlledAC2->classtype->aerobaticfactor == AEROBATIC_LOW )
		return &COverlay::firstMapScrBomber;
	else
		return &COverlay::firstMapScr;	

}

MapScr COverlay::userOptsMapScr=
{
	MapScr::SCALE_GRIDORIGIN+
	MapScr::SCALE_DYNAMICSIZE+
	MapScr::FLAG_MOUSEOVERHI,
	MapScreenX,MapScreenY,
	MapScreenWidth,MapScreenHeight,
	MapGridXOffset,MapGridYOffset,
	SET_WIPE_TEXTURE(RADIONO),
	TEXT_MAP_BLACK,
	TEXT_HI,
	MapColumnWidth,MapRowHeight,
	MapGridNumCols,MapGridNumRows+2,
	0x0000,
	&MapScr::UserOptsMapInit,
	&MapScr::UpdateMessageDisplay,
	{
		{IDS_INDIRECT00,0,SEL_1,&MapScr::SelectFromUserOptsMap},
		{IDS_INDIRECT01,0,SEL_1,&MapScr::SelectFromUserOptsMap},
		{IDS_INDIRECT02,0,SEL_1,&MapScr::SelectFromUserOptsMap},
		{IDS_INDIRECT03,0,SEL_1,&MapScr::SelectFromUserOptsMap},
		{IDS_INDIRECT04,0,SEL_1,&MapScr::SelectFromUserOptsMap},
		{IDS_INDIRECT05,0,SEL_1,&MapScr::SelectFromUserOptsMap},
		{IDS_INDIRECT06,0,SEL_1,&MapScr::SelectFromUserOptsMap},
		{IDS_INDIRECT07,0,SEL_1,&MapScr::SelectFromUserOptsMap},
		{IDS_INDIRECT08,0,SEL_1,&MapScr::SelectFromUserOptsMap},
		MSEscapeLine(&MapScr::SelectFromUserOptsMap),
		{IDS_DEFAULT,0,SEL_0,&MapScr::SelectFromUserOptsMap},
		MSListEnd
	}
};

MapScr* MapScr::SelectFromUserOptions(UByte&,Key k)
{
	MapScr* retval=NULL;
	DecisionAI* dec=NULL;

	if (localMsg && localMsg->decisionhandler)	dec=localMsg->decisionhandler;
	else if (localDec)							dec=localDec;
		
	localMsg=NULL;
	localDec=NULL;
		
	if (dec)
	{

		if (k>=SEL_1 && k<=SEL_9)
		{
				OverLay.DecisionMessage(dec,
								(SWord)(k-SEL_1),
								Persons2::PlayerGhostAC,
								Persons2::PlayerGhostAC->ai.unfriendly,
								Persons2::PlayerGhostAC);

			retval=NULL;
		}
	}
	return retval;
}

MapScr COverlay::userOptionsScr=
{
	MapScr::JUSTIFY_CENTRE_SX+
	MapScr::SCALE_DYNAMICSIZE,
	MapScreenX,MapScreenY,
	RadioScreenWidth,RadioScreenHeight,
	MapGridXOffset,MapGridYOffset,
	SET_WIPE_TEXTURE(RADIONO),
	TEXT_MAP_WHITE,
	TEXT_HI,
	MapColumnWidth,MapRowHeight,
	1,15,
	0x0000,
	&MapScr::UserOptionsInit,
	NULL,
	{
		{IDS_INDIRECT00,0,SEL_1,&MapScr::SelectFromUserOptions},
		{IDS_INDIRECT01,0,SEL_1,&MapScr::SelectFromUserOptions},
		{IDS_INDIRECT02,0,SEL_1,&MapScr::SelectFromUserOptions},
		{IDS_INDIRECT03,0,SEL_1,&MapScr::SelectFromUserOptions},
		{IDS_INDIRECT04,0,SEL_1,&MapScr::SelectFromUserOptions},
		{IDS_INDIRECT05,0,SEL_1,&MapScr::SelectFromUserOptions},
		{IDS_INDIRECT06,0,SEL_1,&MapScr::SelectFromUserOptions},
		{IDS_INDIRECT07,0,SEL_1,&MapScr::SelectFromUserOptions},
		{IDS_INDIRECT08,0,SEL_1,&MapScr::SelectFromUserOptions},
		MSEscapeLine(&MapScr::SelectFromUserOptions),
		{IDS_DEFAULT,0,SEL_0,&MapScr::SelectFromUserOptions},
		MSListEnd
	}
};

Key MapScr::Orders3DInit()
{
	OverLay.displayTimeLimit=8*ONE_SECOND_TIME;
 	return SEL_0;
}

Key MapScr::CommsTextInit()
{
	return SEL_0;
}

void MapScr::CommsTextUpdateDisplay()
{

}
void MapScr::TimeLimitedDisplay()
{

 	OverLay.displayTimeLimit-=OverLay.pvp->getFrameTimeMSecs();

	if (OverLay.displayTimeLimit<=0)
	{
		OptionList* pCurOpt=optionList;

		while (pCurOpt->key!=SEL_0 && pCurOpt->key!=SEL_ESC && pCurOpt->key!=SEL_EOL)
			pCurOpt++;

		if (pCurOpt->key==SEL_ESC && pCurOpt->selRtn!=NULL)
			OverLay.pNewScr=(this->*(pCurOpt->selRtn))(pCurOpt->resIDOffset,SEL_ESC);
		else if (pCurOpt->key==SEL_0 && pCurOpt->selRtn!=NULL)
			OverLay.pNewScr=(this->*(pCurOpt->selRtn))(pCurOpt->resIDOffset,SEL_0);
		else if (pCurOpt->key==SEL_ESC && pCurOpt->selRtn!=NULL)
			OverLay.pNewScr=(this->*(pCurOpt->selRtn))(pCurOpt->resIDOffset,SEL_ESC);

		OverLay.displayTimeLimit=0;
	}
}

MapScr* MapScr::SelectFrom3DOrders(UByte&,Key k)
{
	MapScr* retval=this;
	DecisionAI* dec=NULL;
	
	MESSAGE_STRUC* theMsg=localMsg;
	localMsg=NULL;

	if (theMsg && theMsg->decisionhandler)
		dec=theMsg->decisionhandler;

	if (dec)
	{

		if (k>=SEL_1 && k<=SEL_9)
		{
			OverLay.MsgOptionSelected(theMsg,SLong(k-SEL_1));
			retval=NULL;
		}
		else
		{
			DecisionAI* dec=theMsg->decisionhandler;
			DecisionAI::OptionRef* opt=dec->GetMsgOptions();
			PhraseTables defPh=dec->GetDefaultPhrase(theMsg->callee,theMsg->target);
			SLong sel=0;
			while (opt->optionmsg!=PHRASE_NULL &&
					opt->optionmsg!=defPh && sel<9)
			{
				opt++;
				sel++;
			}

			if (sel<9 && opt->optionmsg!=PHRASE_NULL)
			{
				OverLay.MsgOptionSelected(theMsg,sel);
				retval=NULL;
			}
		}
	}
	else retval=NULL;
	return retval;
}

MapScr COverlay::orders3dScr=
{
	MapScr::JUSTIFY_CENTRE_SX+
	MapScr::SCALE_DYNAMICSIZE,
	MapScreenX,MapScreenY,
	RadioScreenWidth,RadioScreenHeight,
	MapGridXOffset,MapGridYOffset,
	SET_WIPE_TEXTURE(RADIONO),
	TEXT_MAP_WHITE,
	TEXT_HI,
	MapColumnWidth,MapRowHeight,
	MapGridNumCols,MapGridNumRows,
	0x0000,
	&MapScr::Orders3DInit,
	&MapScr::TimeLimitedDisplay,
	{
		{IDS_INDIRECT00,0,SEL_1,&MapScr::SelectFrom3DOrders},
		{IDS_INDIRECT01,0,SEL_1,&MapScr::SelectFrom3DOrders},
		{IDS_INDIRECT02,0,SEL_1,&MapScr::SelectFrom3DOrders},
		{IDS_INDIRECT03,0,SEL_1,&MapScr::SelectFrom3DOrders},
		{IDS_INDIRECT04,0,SEL_1,&MapScr::SelectFrom3DOrders},
		{IDS_INDIRECT05,0,SEL_1,&MapScr::SelectFrom3DOrders},
		{IDS_INDIRECT06,0,SEL_1,&MapScr::SelectFrom3DOrders},
		{IDS_INDIRECT07,0,SEL_1,&MapScr::SelectFrom3DOrders},
		{IDS_INDIRECT08,0,SEL_1,&MapScr::SelectFrom3DOrders},
		MSEscapeLine(&MapScr::SelectFrom3DOrders),
		{IDS_DEFAULT,0,SEL_0,&MapScr::SelectFrom3DOrders},
		MSListEnd
	}
};

MapScr COverlay::continueQuitScr=
{
	MapScr::JUSTIFY_CENTRE_SX+
	MapScr::SCALE_DYNAMICSIZE,
	MapScreenX,MapScreenY,
	RadioScreenWidth,RadioScreenHeight,
	MapGridXOffset,MapGridYOffset,
	SET_WIPE_TEXTURE(RADIONO),
	TEXT_MAP_WHITE,
	TEXT_HI,
	MapColumnWidth,MapRowHeight,
	MapGridNumCols,MapGridNumRows,
	0x0000,
	&MapScr::ContinueQuitInit,
	&MapScr::TimeLimitedDisplay,
	{
		{IDS_CONTINUE,0,SEL_1,&MapScr::SelectFromContinueQuit},
		{IDS_L_CPS_QUIT,0,SEL_2,&MapScr::SelectFromContinueQuit},
		MSEscapeLine(&MapScr::SelectFromContinueQuit),
		MSListEnd
	}
};

Key MapScr::ContinueQuitInit()
{
	OverLay.displayTimeLimit=10*ONE_SECOND_TIME;
	return SEL_1;
}

MapScr* MapScr::SelectFromContinueQuit(UByte&,Key k)
{
	MapScr* retVal;
	switch ( k )
	{
		case SEL_2:
			_DPlay.SimulateExitKey = TRUE;
		case SEL_1:case SEL_ESC:
			retVal = NULL;
			break;
		default:
			retVal = this;
	}
	return retVal;
}

void COverlay::CancelAccel()
{
	if (!pvp || !pvp->Accel	  ())
		return;
	DoPossibleLandscapeRefresh();
	accelcountdown=0;
	UByte dummy;
	if (pCurScr) pCurScr=pNewScr=accelMapScr.SelectFromAccelMap(dummy,SEL_0);
	else
	{
		OverLay.keyFlags|=KF_ACCELOFF;
		Manual_Pilot.AutoToggle(ManualPilot::MANUAL);
	}
	if (otherText[0]!="")
	{
		otherText[0]="";
		messageTimer=0;
	}
}

#if BOB_LINUX
static bool bob_accel_fix();
static bool bob_accel_far_from_home(AirStrucPtr);
#endif
Key MapScr::AccelMapInit()
{
	MapScr::OptionList termOpt=MSListEnd;
	MapScr::OptionList escOpt=MSEscapeLine(&MapScr::SelectFromAccelMap);
	MapScr::OptionList blankOpt=MSBlankLine;
	MapScr::OptionList quitOpt={IDS_MAP_EXIT,0,SEL_0,&MapScr::SelectFromAccelMap};
	MapScr::OptionList fwdOpt={IDS_MAP_FORWARD,0,SEL_1,&MapScr::SelectFromAccelMap};
	MapScr::OptionList wayptOpt={IDS_MAP_NEXTWAYPOINT,0,SEL_2,&MapScr::SelectFromAccelMap};
	MapScr::OptionList msubjOpt={IDS_MAP_MESSAGESUBJECT,0,SEL_3,&MapScr::SelectFromAccelMap};
	MapScr::OptionList missipOpt={IDS_MAP_MISSIONIP,0,SEL_4,&MapScr::SelectFromAccelMap};
	MapScr::OptionList homeOpt={IDS_MAP_HOME,0,SEL_5,&MapScr::SelectFromAccelMap};

	bool allowall=true;
	bool allowip=true;

	if (Persons2::PlayerGhostAC && Persons2::PlayerGhostAC->movecode!=AUTO_FOLLOWWP) 
			allowall=false;
	else
	if (Manual_Pilot.ControlledAC2 && Manual_Pilot.ControlledAC2->waypoint==NULL)
			allowall=false;
	else
	if (Manual_Pilot.ControlledAC2 && Manual_Pilot.ControlledAC2->waypoint &&
			Manual_Pilot.ControlledAC2->waypoint->wpname>WPNAME_IP)
			allowip=false;
	if (_DPlay.Implemented) allowall=false;

	OptionList* ol=this->optionList;
	*ol++=fwdOpt;
	*ol++=(allowall)?wayptOpt:blankOpt;
	*ol++=(allowall)?msubjOpt:blankOpt;
	*ol++=(allowall && allowip)?missipOpt:blankOpt;
#if BOB_LINUX
	bool allowhome=allowall;
	if (!allowhome && bob_accel_fix() && !_DPlay.Implemented && Persons2::PlayerGhostAC
		&& Persons2::PlayerGhostAC->movecode==AUTO_LANDING && bob_accel_far_from_home(Persons2::PlayerGhostAC))
		allowhome=true;
	*ol++=(allowhome)?homeOpt:blankOpt;
#else
	*ol++=(allowall)?homeOpt:blankOpt;
#endif
	*ol++=blankOpt;
	*ol++=blankOpt;
	*ol++=blankOpt;
	*ol++=escOpt;
	*ol++=quitOpt;
	*ol++=termOpt;

	if (_DPlay.Implemented)
		OverLay.SetPossibleLandscapeResfresh();
	OverLay.fZoomedMap=false;
	return SEL_0;
}

MapScr* MapScr::SelectFromAccelMap(UByte&,Key k)
{
	MapScr* retval=this;

	Manual_Pilot.acceltochanged=NULL;
	switch (k)
	{
	case SEL_0:
	case SEL_ESC:
		UByte dummy;
		if (!_DPlay.Implemented)
			OverLay.keyFlags=KF_PAUSEON+KF_SLOWACCEL;

		OverLay.keyFlags|=KF_ACCELOFF;
		Manual_Pilot.AutoToggle(ManualPilot::MANUAL);
		retval=SelectFromFirstMap(dummy,k);
		break;
	case SEL_2:
		OverLay.AccelSelection(k,DPlay::ACCEL_NEXTWP);
		break;
	case SEL_1:
		OverLay.AccelSelection(k,DPlay::ACCEL_FORWARD);
		break;
	case SEL_3:
		OverLay.AccelSelection(k,DPlay::ACCEL_MESSAGESUBJECT);
		break;
	case SEL_4:
		OverLay.AccelSelection(k,DPlay::ACCEL_MISSIONIP);
		break;
	case SEL_5:
		OverLay.AccelSelection(k,DPlay::ACCEL_HOME);
		break;
	default:
		break;
	}
	return retval;
}

MapScr COverlay::accelMapScr=
{
	MapScr::SCALE_GRIDORIGIN+
	MapScr::SCALE_DYNAMICSIZE+
	MapScr::FLAG_MOUSEOVERHI,
	MapScreenX,MapScreenY,
	MapScreenWidth,MapScreenHeight,
	MapGridXOffset,MapGridYOffset,
	SET_WIPE_TEXTURE(RADIONO),
	TEXT_MAP_BLACK,
	TEXT_HI,
	MapColumnWidth,MapRowHeight,
	MapGridNumCols,MapGridNumRows,
	0x0000,
	&MapScr::AccelMapInit,
	&MapScr::UpdateMessageDisplay,
	{
		{IDS_MAP_FORWARD,0,SEL_1,&MapScr::SelectFromAccelMap},
		{IDS_MAP_NEXTWAYPOINT,0,SEL_2,&MapScr::SelectFromAccelMap},
		{IDS_MAP_MESSAGESUBJECT,0,SEL_3,&MapScr::SelectFromAccelMap},
		{IDS_MAP_MISSIONIP,0,SEL_4,&MapScr::SelectFromAccelMap},
		{IDS_MAP_HOME,0,SEL_5,&MapScr::SelectFromAccelMap},
		MSBlankLine,
		MSBlankLine,
		MSBlankLine,
		MSEscapeLine(&MapScr::SelectFromAccelMap),
		{IDS_MAP_EXIT,0,SEL_0,&MapScr::SelectFromAccelMap},
		MSListEnd
	}
};

Key MapScr::WaypointMapInit()
{

	return SEL_0;
}

MapScr* MapScr::SelectFromWaypointMap(UByte&,Key k)
{
	MapScr* retval=this;

	switch (k)
	{
	case SEL_1:
		OverLay.hilight=k;
		if (Manual_Pilot.ControlledAC2)
		{
 			if (_DPlay.Implemented || _Replay.Record)
			{
				UniqueID wp=OverLay.curr_waypoint->uniqueID.count;

				_DPlay.NewWPMessage(wp);
			}
			else
			{
				Manual_Pilot.ControlledAC2->waypoint=OverLay.curr_waypoint;
				Persons2::PlayerGhostAC->waypoint=OverLay.curr_waypoint;
			}
		}
		break;
	case SEL_2:

	OverLay.AccelSelection(k,DPlay::ACCEL_WP_NEXTWP);


		break;
	case SEL_3:
	{
		WayPointPtr newWP;
		UNIQUE_ID tmp = Manual_Pilot.ControlledAC2->uniqueID;
		if ( Manual_Pilot.ControlledAC2->fly.expandedsag )
			tmp = Manual_Pilot.ControlledAC2->fly.expandedsag->uniqueID;
		if ( (newWP=FindNextWP(tmp,OverLay.curr_waypoint))!=NULL)
			OverLay.curr_waypoint=newWP;

		OverLay.SetPossibleLandscapeResfresh();
		break;
	}
	case SEL_4:
	{
		WayPointPtr newWP;
		UNIQUE_ID tmp = Manual_Pilot.ControlledAC2->uniqueID;
		if ( Manual_Pilot.ControlledAC2->fly.expandedsag )
			tmp = Manual_Pilot.ControlledAC2->fly.expandedsag->uniqueID;
		if ( (newWP=FindPrevWP(tmp,OverLay.curr_waypoint))!=NULL)
			OverLay.curr_waypoint=newWP;

		OverLay.SetPossibleLandscapeResfresh();
		break;
	}
	case SEL_5:
		OverLay.fZoomedMap=OverLay.fZoomedMap?false:true;
		OverLay.DoPossibleLandscapeRefresh();
		break;
	case SEL_0:
	case SEL_ESC:
		UByte dummy;
		OverLay.SetPossibleLandscapeResfresh();
		if (OverLay.pvp && OverLay.pvp->Accel())
		{
			OverLay.keyFlags|=KF_ACCELOFF;
			Manual_Pilot.AutoToggle(ManualPilot::MANUAL);
			retval=SelectFromFirstMap(dummy,k);
		} else 
		{
			if ( Manual_Pilot.ControlledAC2 && Manual_Pilot.ControlledAC2->classtype->aerobaticfactor == AEROBATIC_LOW )
				retval=&COverlay::firstMapScrBomber;
			else
				retval=&COverlay::firstMapScr;	
		}
		break;
	default:
		break;
	}
	return retval;
}

MapScr COverlay::waypointMapScr=
{
	MapScr::SCALE_GRIDORIGIN+
	MapScr::SCALE_DYNAMICSIZE+
	MapScr::FLAG_MOUSEOVERHI,	
	MapScreenX,MapScreenY,
	MapScreenWidth,MapScreenHeight,
	MapGridXOffset,MapGridYOffset,
	SET_WIPE_TEXTURE(RADIONO),
	TEXT_MAP_BLACK,
	TEXT_HI,
	MapColumnWidth,MapRowHeight,
	MapGridNumCols,MapGridNumRows,
	0x0000,
	&MapScr::WaypointMapInit,
	&MapScr::UpdateWaypointDisplay,
	{
		{IDS_MAP_SETNEXTWP,0,SEL_1,&MapScr::SelectFromWaypointMap},
		{IDS_MAP_ACCELTONEXTWP,0,SEL_2,&MapScr::SelectFromWaypointMap},
		{IDS_NEXT,0,SEL_3,&MapScr::SelectFromWaypointMap},
		{IDS_PREV,0,SEL_4,&MapScr::SelectFromWaypointMap},
		{IDS_MAP_ZOOM,0,SEL_5,&MapScr::SelectFromWaypointMap},
		MSEscapeLine(&MapScr::SelectFromWaypointMap),
		{IDS_MAP_EXIT,0,SEL_0,&MapScr::SelectFromWaypointMap},
		MSListEnd
	}
};

Key MapScr::RadioMapInit()
{
	return SEL_0;
}

MapScr* MapScr::SelectFromRadioMap(UByte&,Key k)
{
	localDec=NULL;
	MapScr* retval;

	AirStrucPtr player = Persons2::PlayerGhostAC;

	bool toweronly = false;
		if(		((Persons2::PlayerSeenAC->movecode == AUTO_TRAININGTAKEOFF)	|| (Persons2::PlayerSeenAC->movecode == AUTO_TRAININGLANDING))
			||	(Art_Int.CountFormationSize(Persons2::PlayerGhostAC) == 1)	)
		toweronly = true;

	switch (k)
	{
		case SEL_1:		
			localDec = NULL;
			if(!toweronly)
			{
				if(player->formpos == 0)				localDec = GroupInfoMsg;
				else 
					if(player->nationality == NAT_RAF)	localDec = GroupInfoMsgFolRaf;
					else								localDec = GroupInfoMsgFolLuf;
			}
			break;

		case SEL_2:
			localDec = NULL;
			if(!toweronly)
			{
				if(player->formpos == 0)
					if(player->nationality == NAT_RAF)	localDec = PreCombatMsg;
					else								localDec = PreCombatMsgLuf;
			}
			break;

		case SEL_3:
			localDec = NULL;
			if(!toweronly)
			{
				if(player->formpos == 0)				localDec = CombatMsg;
				else
					if(player->nationality == NAT_RAF)	localDec = CombatMsgFolRaf;
					else								localDec = CombatMsgFolLuf;
			}
			break;

		case SEL_4:
			localDec = NULL;
			if(!toweronly)
				if(player->formpos == 0)				localDec = PostCombatMsg;
			break;

		case SEL_5:
			localDec = TowerMsg;
		break;

		case SEL_6:
			localDec = NULL;
			if(!toweronly)
				if((player->formpos == 0) && ((player->classtype->visible == JU87) || (player->classtype->visible == ME110)))
					localDec = Strike;
		break;
	
		default:
			break;
	}

	if (localDec!=NULL)
	{
		retval=&COverlay::userOptsMapScr;
	}
	else retval=&COverlay::firstMapScr;

	return retval;
}

MapScr COverlay::radioMapScr=
{
	MapScr::SCALE_GRIDORIGIN+
	MapScr::SCALE_DYNAMICSIZE+
	MapScr::FLAG_MOUSEOVERHI,
	MapScreenX,MapScreenY,
	MapScreenWidth,MapScreenHeight,
	MapGridXOffset,MapGridYOffset,
	SET_WIPE_TEXTURE(RADIONO),
	TEXT_MAP_BLACK,
	TEXT_HI,
	MapColumnWidth,MapRowHeight,
	1,11,
	0x0000,
	&MapScr::RadioMapInit,
	&MapScr::UpdateMessageDisplay,
	{
		{IDS_UM_GROUPINFO,0,SEL_1,&MapScr::SelectFromRadioMap},
		{IDS_UM_PRECOMBAT,0,SEL_2,&MapScr::SelectFromRadioMap},
		{IDS_UM_COMBAT,0,SEL_3,&MapScr::SelectFromRadioMap},
		{IDS_UM_POSTCOMBAT,0,SEL_4,&MapScr::SelectFromRadioMap},
		{IDS_UM_TOWER,0,SEL_5,&MapScr::SelectFromRadioMap},
		{IDS_UM_FAC,0,SEL_6,&MapScr::SelectFromRadioMap},
		MSBlankLine,
		MSEscapeLine(&MapScr::SelectFromRadioMap),
		{IDS_MAP_EXIT,0,SEL_0,&MapScr::SelectFromRadioMap},
		MSListEnd
	}
};

Key MapScr::CommsMsgMapInit()
{
	return SEL_0;
}

Key MapScr::CommsMsgOrdersInit()
{
	return SEL_0;
}

MapScr* MapScr::SelectFromCommsMsgOrders(UByte&,Key k)
{
	MapScr* retval=NULL;

	switch (k)
	{
	case SEL_1:
	case SEL_2:
	case SEL_3:
	case SEL_4:
	case SEL_5:
	case SEL_6:
	case SEL_7:
	case SEL_8:
		_DPlay.NewPlayerMessage(k);
		break;
	case SEL_0:
	case SEL_ESC:
		break;
	default:
		break;
	}
	return retval;
}

MapScr COverlay::commsMsgOrdersScr=
{
	MapScr::JUSTIFY_CENTRE_SX+
	MapScr::SCALE_DYNAMICSIZE,
	MapScreenX,MapScreenY,
	RadioScreenWidth,RadioScreenHeight,
	MapGridXOffset,MapGridYOffset,
	SET_WIPE_TEXTURE(RADIONO),
	TEXT_MAP_WHITE,
	TEXT_HI,
	MapColumnWidth,MapRowHeight,
	MapGridNumCols,MapGridNumRows,
	0x0000,
	&MapScr::CommsMsgOrdersInit,
	&MapScr::TimeLimitedDisplay,
	{
		{IDS_INDIRECT00,0,SEL_1,&MapScr::SelectFromCommsMsgOrders},
		{IDS_INDIRECT01,0,SEL_2,&MapScr::SelectFromCommsMsgOrders},
		{IDS_INDIRECT02,0,SEL_3,&MapScr::SelectFromCommsMsgOrders},
		{IDS_INDIRECT03,0,SEL_4,&MapScr::SelectFromCommsMsgOrders},
		{IDS_INDIRECT04,0,SEL_5,&MapScr::SelectFromCommsMsgOrders},
		{IDS_INDIRECT05,0,SEL_6,&MapScr::SelectFromCommsMsgOrders},
		{IDS_INDIRECT06,0,SEL_7,&MapScr::SelectFromCommsMsgOrders},
		{IDS_INDIRECT07,0,SEL_8,&MapScr::SelectFromCommsMsgOrders},
		MSEscapeLine(&MapScr::SelectFromCommsMsgOrders),
		{IDS_MAP_EXIT,0,SEL_0,&MapScr::SelectFromCommsMsgOrders},
		MSListEnd
	}
};

Key MapScr::CommsRecipientMapInit()
{
	return SEL_0;
}

Key MapScr::CommsRecipientOrdersInit()
{
	return SEL_0;
}

MapScr* MapScr::SelectFromCommsRecipientOrders(UByte&,Key k)
{
	MapScr* retval=NULL;

	switch (k)
	{
	case SEL_1:
		_DPlay.MsgRecipientAll=true;
		break;
	case SEL_2:
		_DPlay.MsgRecipientAll=false;
		break;
	case SEL_0:
	case SEL_ESC:
		break;
	default:
		break;
	}
	return retval;
}

MapScr COverlay::commsRecipientOrdersScr=
{
	MapScr::JUSTIFY_CENTRE_SX+
	MapScr::SCALE_DYNAMICSIZE,
	MapScreenX,MapScreenY,
	RadioScreenWidth,RadioScreenHeight,
	MapGridXOffset,MapGridYOffset,
	SET_WIPE_TEXTURE(RADIONO),
	TEXT_MAP_WHITE,
	TEXT_HI,
	MapColumnWidth,MapRowHeight,
	MapGridNumCols,MapGridNumRows,
	0x0000,
	&MapScr::CommsRecipientOrdersInit,
	&MapScr::TimeLimitedDisplay,
	{ 
		{IDS_EVERYBODY,0,SEL_1,&MapScr::SelectFromCommsRecipientOrders},
		{IDS_MYSIDEONLY,0,SEL_2,&MapScr::SelectFromCommsRecipientOrders},
		MSBlankLine,
		MSBlankLine,
		MSBlankLine,
		MSBlankLine,
		MSBlankLine,
		MSBlankLine,
		MSEscapeLine(&MapScr::SelectFromCommsRecipientOrders),
		{IDS_MAP_EXIT,0,SEL_0,&MapScr::SelectFromCommsRecipientOrders},
		MSListEnd
	}
};

struct IconEntry COverlay::replayIconTable[]=
{
{RPLYICNSNO,0,0,32,32},
{RPLYICN2NO,0,0,32,32},
{RPLYICNSNO,32,0,32,32},
{RPLYICN2NO,32,0,32,32},
{RPLYICNSNO,64,0,32,32},
{RPLYICN2NO,64,0,32,32},
{RPLYICNSNO,96,0,32,32},
{RPLYICN2NO,96,0,32,32},

{RPLYICNSNO,0,32,32,32},
{RPLYICN2NO,0,32,32,32},
{RPLYICNSNO,32,32,32,32},
{RPLYICN2NO,32,32,32,32},
{RPLYICNSNO,64,32,32,32},
{RPLYICN2NO,64,32,32,32},
{RPLYICNSNO,96,32,32,32},
{RPLYICN2NO,96,32,32,32},

{RPLYICNSNO,0,64,32,32},
{RPLYICN2NO,0,64,32,32},
{RPLYICNSNO,32,64,32,32},
{RPLYICN2NO,32,64,32,32},
{RPLYICNSNO,64,64,32,32},
{RPLYICN2NO,64,64,32,32},
{RPLYICNSNO,96,64,32,32},
{RPLYICN2NO,96,64,32,32},

{RPLYICNSNO,0,96,32,32},
{RPLYICN2NO,0,96,32,32},
{RPLYICNSNO,32,96,32,32},
{RPLYICN2NO,32,96,32,32},
{RPLYICNSNO,64,96,32,32},
{RPLYICN2NO,64,96,32,32},
{RPLYICNSNO,96,96,32,32},
{RPLYICN2NO,96,96,32,32}
};

Key MapScr::ReplayScreenInit()
{
	return SEL_NONE;
}

MapScr* MapScr::SelectFromReplayScreen(UByte&,Key k)
{
	MapScr* retval=this;

	if (_Replay.ReplayFlag==RF_NONE)
	{

		switch (k)
		{
		case SEL_1:
#ifdef NDEBUG
			OverLay.hilight=k;

			_Replay.ReplayFlag=RF_SKIPTOPREVIOUSMARK;
			_Replay.SkipToPreviousMark();

			if (!_Replay.framestoskip)
				_Replay.CalcCurrPos();

			_Replay.SetPreviousPos();
#endif
			break;
		case SEL_2:
			OverLay.hilight=k;

			if (false)
			{
				_Replay.Rewind30secs();
			}
			else
			{
				_Replay.BlockRewind();
			}

			if (!_Replay.framestoskip)
				_Replay.CalcCurrPos();

			_Replay.SetPreviousPos();

			break;
		case SEL_3:
			OverLay.hilight=k;
			if (false)
			{
				_Replay.Rewind1sec();
				if (!_Replay.framestoskip)
					_Replay.CalcCurrPos();
			}
			else
			{
				_Replay.ReplayFlag=RF_FRAMEREWIND;
			}

			_Replay.SetPreviousPos();
			break;
		case SEL_PAUSE:
		case SEL_4:
			if (uintptr_t(this)==uintptr_t(&OverLay.replayPlayingScr))
			{
				OverLay.pCurScr=OverLay.pNewScr=retval=&OverLay.replayScr;
				_Replay.PlaybackPaused=TRUE;
				_Replay.setpaused=1;
			}
			else
			{
				if (_Replay.AtEnd())
				{
					_Replay.SkipToBeginning();
				}
				OverLay.pCurScr=OverLay.pNewScr=retval=&OverLay.replayPlayingScr;
				_Replay.PlaybackPaused=FALSE;
				_Replay.setpaused=-1;
			}
			OverLay.hilight=k;
			break;
		case SEL_5:
			OverLay.hilight=k;
			if (false)
			{
				_Replay.Forward1sec();
				if (!_Replay.framestoskip)
					_Replay.CalcCurrPos();
			}
			else
			{
				_Replay.ReplayFlag=RF_FRAMEFORWARD;
			}

			_Replay.SetPreviousPos();
			break;
		case SEL_6:
			OverLay.hilight=k;
			if (false)
			{
				_Replay.Forward30secs();
			}
			else
			{
				_Replay.BlockForward();
			}

			if (!_Replay.framestoskip)
				_Replay.CalcCurrPos();

			_Replay.SetPreviousPos();

			break;
		case SEL_7:
			OverLay.hilight=k;

			_Replay.ReplayFlag=RF_SKIPTONEXTMARK;
			_Replay.SkipToNextMark();
			_Replay.SetPreviousPos();

			break;
		case SEL_8:
			OverLay.hilight=k;
			if (_Replay.SaveBlock())
			{
				_Replay.BackupPlaybackPosition();
				_DPlay.SimulateExitKey=TRUE;
			}
			break;
		case SEL_9:
			OverLay.hilight=k;
			_Replay.RemoveMarks();
			break;
		case SEL_QUIT:
		case SEL_0:
			OverLay.hilight=k;
			retval=NULL;
			_DPlay.SimulateExitKey=TRUE;
			break;
		case SEL_MINUS:
			OverLay.hilight=k;
			_Replay.MarkBlockBeginning();
			break;
		case SEL_PLUS:
			OverLay.hilight=k;
			_Replay.MarkBlockEnd();
			break;
		default:
			break;
		}

		_DPlay.BackupGhost();
		_DPlay.BackupSeen();
	}

	return retval;
}

MapScr COverlay::replayPlayingScr=
{
	MapScr::SCALE_GRIDELEMENTS,
	0,0,
	320,32,
	0,0,
	NO_BACKGROUND_WIPE,
	ICON_BACK_COLOUR,
	ICON_BACK_COLOUR,
	32,32,
	12,2,
	0x00C8,
	&MapScr::ReplayScreenInit,
	&MapScr::ShowPositionIndicators,
	{
		{IDS_MAPICON01LO,1,SEL_1,&MapScr::SelectFromReplayScreen},
		{IDS_MAPICON02LO,1,SEL_2,&MapScr::SelectFromReplayScreen},
		{IDS_MAPICON12LO,1,SEL_3,&MapScr::SelectFromReplayScreen},
		{IDS_MAPICON04LO,1,SEL_4,&MapScr::SelectFromReplayScreen},
		{IDS_MAPICON11LO,1,SEL_5,&MapScr::SelectFromReplayScreen},
		{IDS_MAPICON05LO,1,SEL_6,&MapScr::SelectFromReplayScreen},
		{IDS_MAPICON10LO,1,SEL_7,&MapScr::SelectFromReplayScreen},
		{IDS_MAPICON07LO,1,SEL_8,&MapScr::SelectFromReplayScreen},
		{IDS_MAPICON06LO,1,SEL_9,&MapScr::SelectFromReplayScreen},
		{IDS_MAPICON00LO,1,SEL_0,&MapScr::SelectFromReplayScreen},
		{IDS_MAPICON08LO,1,SEL_MINUS,&MapScr::SelectFromReplayScreen},
		{IDS_MAPICON09LO,1,SEL_PLUS,&MapScr::SelectFromReplayScreen},
		{IDS_MAPICON13LO,0,SEL_BLANK,NULL},
		{IDS_MAPICON14LO,0,SEL_BLANK,NULL},
		{IDS_MAPICON14LO,0,SEL_BLANK,NULL},
		{IDS_MAPICON14LO,0,SEL_BLANK,NULL},
		{IDS_MAPICON14LO,0,SEL_BLANK,NULL},
		{IDS_MAPICON14LO,0,SEL_BLANK,NULL},
		{IDS_MAPICON14LO,0,SEL_BLANK,NULL},
		{IDS_MAPICON14LO,0,SEL_BLANK,NULL},
		{IDS_MAPICON14LO,0,SEL_BLANK,NULL},
		{IDS_MAPICON14LO,0,SEL_BLANK,NULL},
		{IDS_MAPICON14LO,0,SEL_BLANK,NULL},
		{IDS_MAPICON15LO,0,SEL_BLANK,NULL},
		MSAltXLine(&MapScr::SelectFromReplayScreen),
		MSPauseLine(&MapScr::SelectFromReplayScreen),
		MSEscapeLine(&MapScr::SelectFromReplayScreen),
		MSListEnd
	}
};

MapScr COverlay::replayScr=
{
	MapScr::SCALE_GRIDELEMENTS,
	0,0,
	320,32,
	0,0,
	NO_BACKGROUND_WIPE,
	ICON_BACK_COLOUR,
	ICON_BACK_COLOUR,
	32,32,
	12,2,
	0x0014,
	&MapScr::ReplayScreenInit,
	&MapScr::ShowPositionIndicators,
	{
		{IDS_MAPICON01LO,1,SEL_1,&MapScr::SelectFromReplayScreen},
		{IDS_MAPICON02LO,1,SEL_2,&MapScr::SelectFromReplayScreen},
		{IDS_MAPICON12LO,1,SEL_3,&MapScr::SelectFromReplayScreen},
		{IDS_MAPICON03LO,1,SEL_4,&MapScr::SelectFromReplayScreen},
		{IDS_MAPICON11LO,1,SEL_5,&MapScr::SelectFromReplayScreen},
		{IDS_MAPICON05LO,1,SEL_6,&MapScr::SelectFromReplayScreen},
		{IDS_MAPICON10LO,1,SEL_7,&MapScr::SelectFromReplayScreen},
		{IDS_MAPICON07LO,1,SEL_8,&MapScr::SelectFromReplayScreen},
		{IDS_MAPICON06LO,1,SEL_9,&MapScr::SelectFromReplayScreen},
		{IDS_MAPICON00LO,1,SEL_0,&MapScr::SelectFromReplayScreen},
		{IDS_MAPICON08LO,1,SEL_MINUS,&MapScr::SelectFromReplayScreen},
		{IDS_MAPICON09LO,1,SEL_PLUS,&MapScr::SelectFromReplayScreen},
		{IDS_MAPICON13LO,0,SEL_BLANK,NULL},
		{IDS_MAPICON14LO,0,SEL_BLANK,NULL},
		{IDS_MAPICON14LO,0,SEL_BLANK,NULL},
		{IDS_MAPICON14LO,0,SEL_BLANK,NULL},
		{IDS_MAPICON14LO,0,SEL_BLANK,NULL},
		{IDS_MAPICON14LO,0,SEL_BLANK,NULL},
		{IDS_MAPICON14LO,0,SEL_BLANK,NULL},
		{IDS_MAPICON14LO,0,SEL_BLANK,NULL},
		{IDS_MAPICON14LO,0,SEL_BLANK,NULL},
		{IDS_MAPICON14LO,0,SEL_BLANK,NULL},
		{IDS_MAPICON14LO,0,SEL_BLANK,NULL},
		{IDS_MAPICON15LO,0,SEL_BLANK,NULL},
		MSAltXLine(&MapScr::SelectFromReplayScreen),
		MSPauseLine(&MapScr::SelectFromReplayScreen),
		MSEscapeLine(&MapScr::SelectFromReplayScreen),
		MSListEnd
	}
};

Key MapScr::CommsDialogInit()
{
	OverLay.commsDialReturn=0;
	return SEL_ENTER;
}

MapScr* MapScr::SelectCommsChat(UByte&,Key k)
{
	MapScr* retval=NULL;
	switch (k)
	{
	case SEL_0:
	case SEL_ESC:
		break;
	case SEL_ENTER:
		break;
	default:
		break;
	}
	return retval;
}

MapScr* MapScr::SelectFromCommsDialog(UByte&,Key k)
{
	MapScr* retval=this;

	switch (k)
	{
	case SEL_ESC:
		OverLay.commsDialReturn=0xFFFF;
		break;
	case SEL_ENTER:
		OverLay.commsDialReturn=1;
		break;
	default:
		break;
	}
	return retval;
}

MapScr COverlay::commsDialog=
{
	MapScr::JUSTIFY_CENTRE_SX+MapScr::JUSTIFY_CENTRE_SY,
	0,0,
	320,32,
	0,0,
	SET_WIPE_TEXTURE(RADIONO),
	TEXT_MAP_BLACK,
	TEXT_MAP_BLACK,
	32,32,
	10,1,
	0x0000,
	&MapScr::CommsDialogInit,
	NULL,
	{
		{IDS_COMMSDIALMSG,0,SEL_NONE,NULL},
		MSBlankLine,
		{IDS_COMMSDIALOK,0,SEL_ENTER,&MapScr::SelectFromCommsDialog},
		{IDS_COMMSDIALCANCEL,0,SEL_ESC,&MapScr::SelectFromCommsDialog},
		MSListEnd
	}
};

struct IconEntry COverlay::mapViewIconTable[]=
{
{MAPICNSNO,0,0,32,32},
{MAPICN2NO,0,0,32,32},
{MAPICNSNO,32,0,32,32},
{MAPICN2NO,32,0,32,32},
{MAPICNSNO,64,0,32,32},
{MAPICN2NO,64,0,32,32},
{MAPICNSNO,96,0,32,32},
{MAPICN2NO,96,0,32,32},

{MAPICNSNO,0,32,32,32},
{MAPICN2NO,0,32,32,32},
{MAPICNSNO,32,32,32,32},
{MAPICN2NO,32,32,32,32},
{MAPICNSNO,64,32,32,32},
{MAPICN2NO,64,32,32,32},
{MAPICNSNO,96,32,32,32},
{MAPICN2NO,96,32,32,32},

{MAPICNSNO,0,64,32,32},
{MAPICN2NO,0,64,32,32},
{MAPICNSNO,32,64,32,32},
{MAPICN2NO,32,64,32,32},
{MAPICNSNO,64,64,32,32},
{MAPICN2NO,64,64,32,32},
{MAPICNSNO,96,64,32,32},
{MAPICN2NO,96,64,32,32},

{MAPICNSNO,0,96,32,32},
{MAPICN2NO,0,96,32,32},
{MAPICNSNO,32,96,32,32},
{MAPICN2NO,32,96,32,32},
{MAPICNSNO,64,96,32,32},
{MAPICN2NO,64,96,32,32},
{MAPICNSNO,96,96,32,32},
{MAPICN2NO,96,96,32,32}
};

Key MapScr::MapViewScreenInit()
{
	return SEL_ENTER;
}

MapScr* MapScr::SelectFromMapViewScreen(UByte&,Key k)
{
	MapScr* retval=this;

	switch (k)
	{
	case SEL_1:
		if (k!=OverLay.hilight)	OverLay.hilight=k;
		else					OverLay.hilight=SEL_NONE;
		break;
	case SEL_2:
		if (k!=OverLay.hilight)	OverLay.hilight=k;
		else					OverLay.hilight=SEL_NONE;
		break;
	case SEL_3:
		if (k!=OverLay.hilight)	OverLay.hilight=k;
		else					OverLay.hilight=SEL_NONE;
		break;
	case SEL_4:
		if (k!=OverLay.hilight)	OverLay.hilight=k;
		else					OverLay.hilight=SEL_NONE;
		break;
	case SEL_5:
		OverLay.highTimer=100;
		OverLay.hilight=k;
		break;
	case SEL_0:
	case SEL_ESC:
		_DPlay.SimulateExitKey=TRUE;
		delete OverLay.targName;
		OverLay.targName=NULL;
		retval=NULL;
		break;
	default:
		break;
	}
	return retval;
}

MapScr COverlay::mapViewScr=
{
	MapScr::SCALE_DOUBLEIFGT800,
	0,0,
	320,32,
	0,0,
	NO_BACKGROUND_WIPE,
	ICON_BACK_COLOUR,
	ICON_BACK_COLOUR,
	32,32,
	6,1,
	0x0000,
	&MapScr::MapViewScreenInit,
	&MapScr::DisplayTargName,
	{
		{IDS_MAPICON00LO,1,SEL_1,&MapScr::SelectFromMapViewScreen},
		{IDS_MAPICON01LO,1,SEL_2,&MapScr::SelectFromMapViewScreen},
		{IDS_MAPICON02LO,1,SEL_3,&MapScr::SelectFromMapViewScreen},
		{IDS_MAPICON03LO,1,SEL_4,&MapScr::SelectFromMapViewScreen},
		{IDS_MAPICON04LO,1,SEL_5,&MapScr::SelectFromMapViewScreen},
		{IDS_MAPICON05LO,1,SEL_0,&MapScr::SelectFromMapViewScreen},
		MSEscapeLine(&MapScr::SelectFromMapViewScreen),
		MSListEnd
	}
};

void COverlay::SetTargName(char* tn)
{
	targName=new CString(LPCTSTR(tn));
}

void MapScr::DisplayTargName() {OverLay.DisplayTargName();}
void COverlay::DisplayTargName()
{

	pvp->ExecuteMapViewCommand(Key(hilight));

	if (targName)
	{
		LPCTSTR ps=LPCTSTR(*targName);

		GetSurfaceDimensions(physicalWidth,physicalHeight);
		SWord text_width=StrPixelWidth((char*)ps);

		SWord text_x=(physicalWidth-text_width)>>1;
		if (text_x<0) text_x=0;
		SWord text_y=physicalHeight-(fIsWide?32:16);
		PrintAt2(text_x,text_y,(char*)ps);
	}
}

R3DVALUE AbsRoot(R3DVALUE f)
{
	ULong sign=(*(ULong*)&f)&0x80000000;
	*(ULong*)&f-=sign;
	f=fastMath.FastSqrt(f);
	*(ULong*)&f|=sign;
	return f;
}

inline R3DVALUE Sx640ToFrac(int sx)
{
	return (R3DVALUE(sx)/320.f);
}
inline R3DVALUE Sy480ToFrac(int sx)
{
	return (R3DVALUE(sx)/240.f);
}
void COverlay::DoThreat()
{
	const SWord MAX_THREATS=320;

	GetSurfaceDimensions(physicalWidth,physicalHeight);

	enum
	{
		TOP_LEFT_X = 10,
		TOP_LEFT_Y = 10,
		RADIUS = 50,
		Y_RADIUS = 10
	};

	const D3DVALUE SCX = D3DVALUE(physicalWidth)/640.;
	const D3DVALUE SCY = D3DVALUE(physicalHeight)/640.;
	const D3DVALUE sTOP_LEFT_X = D3DVALUE(TOP_LEFT_X)*SCX;
	const D3DVALUE sTOP_LEFT_Y = D3DVALUE(TOP_LEFT_Y)*SCY;
	const D3DVALUE sRADIUS = D3DVALUE(RADIUS)*SCX;
	const D3DVALUE sY_RADIUS = D3DVALUE(Y_RADIUS)*SCY;

	const SLong THREAT_RANGE= 8*100*1000;
	const SLong THREAT_ALT= 8*100*1000;

	ImageMapDesc* pmap=Image_Map.GetImageMapPtr(THREAT01NO);

#ifdef BOB_LINUX
	if (getenv("BOB_TRACE_THREAT")) {
		static int said = 0;
		if (said < 3) {
			said++;
			fprintf(stderr, "[dothreat] surface=%dx%d SCX=%.3f SCY=%.3f quad=(%.1f,%.1f)-(%.1f,%.1f) pmap=%p\n",
			        (int)physicalWidth, (int)physicalHeight, (double)SCX, (double)SCY,
			        (double)sTOP_LEFT_X, (double)sTOP_LEFT_Y,
			        (double)(sRADIUS*2+sTOP_LEFT_X), (double)(sRADIUS*2+sTOP_LEFT_Y), (void*)pmap);
			fflush(stderr);
		}
	}
#endif
 
	Lib3DPoint dp[4];
	dp[0].setPosition( sTOP_LEFT_X, sTOP_LEFT_Y, 0.f );
	dp[0].setIMapCoords( 0, 0 );
	
	dp[1].setPosition( sRADIUS*2+sTOP_LEFT_X, sTOP_LEFT_Y, 0.f );
	dp[1].setIMapCoords( 128, 0 );

	dp[2].setPosition( sRADIUS*2+sTOP_LEFT_X, sRADIUS*2+sTOP_LEFT_Y, 0.f );
	dp[2].setIMapCoords( 128, 128 );

	dp[3].setPosition( sTOP_LEFT_X, sRADIUS*2+sTOP_LEFT_Y, 0.f );
	dp[3].setIMapCoords( 0, 128 );

	PutC( pmap, dp );

	COORDS3D* crd=new COORDS3D[MAX_THREATS];
	UByte* col=new UByte[MAX_THREATS];

	SWord cnt=MAX_THREATS;

	pvp->GetThreatData(cnt,crd,col,THREAT_RANGE);

#ifdef BOB_LINUX
	if (getenv("BOB_TRACE_THREAT")) {
		static int said = 0;
		if (said < 3) { said++;
			fprintf(stderr, "[dothreat] blips=%d (GetThreatData last index %d; 0 blips = background sprite only)\n",
			        (int)cnt + 1, (int)cnt);
			fflush(stderr);
		}
	}
#endif

	if (++cnt>0)
	{
		for (int i=0;i<cnt;i++)
		{

			{

				SWord baseStickX, baseStickY, stickHeight;
				
				baseStickX = ((crd[i].X*sRADIUS)/THREAT_RANGE) + sRADIUS+sTOP_LEFT_X;
				baseStickY = -((crd[i].Z*sY_RADIUS)/THREAT_RANGE) + sRADIUS+sTOP_LEFT_Y;
				stickHeight = -(crd[i].Y*sRADIUS)/THREAT_ALT;
#ifdef BOB_LINUX
				if (getenv("BOB_TRACE_THREAT")) {
					static unsigned long last[MAX_THREATS];
					const float bx0 = sTOP_LEFT_X, bx1 = sTOP_LEFT_X + 2*sRADIUS, by0 = sTOP_LEFT_Y, by1 = sTOP_LEFT_Y + 2*sRADIUS;
					const float fx = (float)crd[i].X*sRADIUS/THREAT_RANGE + sRADIUS + sTOP_LEFT_X;
					const float fy = -(float)crd[i].Z*sY_RADIUS/THREAT_RANGE + sRADIUS + sTOP_LEFT_Y;
					const float fh = -(float)crd[i].Y*sRADIUS/THREAT_ALT;
					const bool out = fx < bx0 || fx > bx1 || fy < by0 || fy > by1 || fy + fh < by0 || fy + fh > by1;
					unsigned long now = timeGetTime();
					if (out && now - last[i] > 2000) {
						last[i] = now;
						fprintf(stderr, "[dothreat] blip %d OUTSIDE scope: crd=(%ld,%ld,%ld) col=%d -> base=(%d,%d) h=%d "
						        "[float base=(%.0f,%.0f) h=%.0f] box=(%.0f,%.0f)-(%.0f,%.0f)\n", i, (long)crd[i].X, (long)crd[i].Y,
						        (long)crd[i].Z, (int)col[i], (int)baseStickX, (int)baseStickY, (int)stickHeight, fx, fy, fh,
						        bx0, by0, bx1, by1);
						fflush(stderr);
					}
				}
#endif

				if (col[i])
				{
					DrawLine(baseStickX,baseStickY,baseStickX,baseStickY+stickHeight,0xFF0000);
					DrawLine(baseStickX,baseStickY+stickHeight,baseStickX+3,baseStickY+stickHeight,0xFF0000);
					DrawLine(baseStickX,baseStickY,sRADIUS+sTOP_LEFT_X,sRADIUS+sTOP_LEFT_Y,0xFF0000);
				}
				else
				{
					DrawLine( baseStickX,baseStickY,baseStickX,baseStickY+stickHeight,0xFF );
					DrawLine( baseStickX,baseStickY+stickHeight,baseStickX+3,baseStickY+stickHeight,0xFF);
					DrawLine(baseStickX,baseStickY,sRADIUS+sTOP_LEFT_X,sRADIUS+sTOP_LEFT_Y,0xFF);
				}
			}
		}

	}
	delete[]col;
	delete[]crd;
}

extern "C" int bob_padlock_diamond_on(void);
extern "C" int bob_grid_pending(void);
extern "C" void bob_grid_add(void*);
extern "C" void bob_grid_taken(void);
extern "C" int bob_grid_trace(void);
extern "C" double bob_grid_square_alpha(void);
extern "C" int bob_grid_padlock_on(void);
#if BOB_LINUX
static int bdg_cheatbox_vm = -1;
#endif
void COverlay::SetupCheatBox()
{
	cheatBoxX = -1.f;
#if BOB_LINUX
	{
		static int on = -1; if (on < 0) on = getenv("BOB_TRACE_CHEATBOX") ? 1 : 0;
		if (on)
		{
			static int last = -12345;
			int flag = Save_Data.detail_3d[DETAIL3D_PADLOCKCHEAT] ? 1 : 0;
			int vm = pvp ? (int)pvp->viewnum.viewmode : -1;
			bdg_cheatbox_vm = vm;
			int tr = (pvp && pvp->trackeditem2) ? 1 : 0;
			int key = flag * 10000 + (vm + 1) * 10 + tr;
			if (key != last) { last = key;
				fprintf(stderr, "[cheatbox] flag=%d viewmode=%d (OutPadlock=%d InPadlock=%d InsideCheat=%d) trackeditem2=%d\n",
				        flag, vm, (int)VM_OutPadlock, (int)VM_InPadlock, (int)VM_InsideCheat, tr); fflush(stderr); }
		}
	}
	{
		if (pvp && bob_grid_pending() == 1)
		{
			GetSurfaceDimensions(physicalWidth, physicalHeight);
			const float x0 = float(physicalWidth) / 3.f, x1 = 2.f * float(physicalWidth) / 3.f;
			const float y0 = float(physicalHeight) / 3.f, y1 = 2.f * float(physicalHeight) / 3.f;
			int n = 0, inside = 0;
			for (int list = 0; list < 2; list++)
			for (MobileItemPtr e = list ? MobileItem::GetSAGList() : MobileItem::GetACList(); e; e = e->nextmobile)
			{
				if (e == (MobileItemPtr)Persons2::PlayerSeenAC || e == (MobileItemPtr)Persons2::PlayerGhostAC) continue;
				if (list && AirStrucPtr(e)->fly.expandedsag != NULL) continue;
				R3DVERTEX pos;
				pos.x = e->World.X - pvp->World.X;
				pos.y = e->World.Y - pvp->World.Y;
				pos.z = e->World.Z - pvp->World.Z;
				pos.x += float(e->vel_x + Three_Dee.wind_x) * Three_Dee.fView_dt_frac;
				pos.y += float(e->vel_y + Three_Dee.wind_y) * Three_Dee.fView_dt_frac;
				pos.z += float(e->vel_z + Three_Dee.wind_z) * Three_Dee.fView_dt_frac;
				float sx = -1.f, sy = -1.f, sz = 0.f, sc = 0.f;
				g_lpLib3d->PushMatrix(MATRIX_OBJECT);
				g_lpLib3d->LoadIdentity(MATRIX_OBJECT);
				g_lpLib3d->BodyToScreen(pos, sx, sy, sz, &sc);
				g_lpLib3d->PopMatrix(MATRIX_OBJECT);
				n++;
				const bool in = sz > 1.f && sx >= x0 && sx <= x1 && sy >= y0 && sy <= y1;
				if (bob_grid_trace())
					fprintf(stderr, "[gridpad] aircraft %p at screen %.0f,%.0f depth %.1f: %s the centre square %.0f-%.0f x %.0f-%.0f\n",
					        (void*)e, sx, sy, sz, in ? "inside" : "outside", x0, x1, y0, y1);
				if (in) { bob_grid_add((void*)e); inside++; }
			}
			bob_grid_taken();
		}
	}
#endif
	if ((Save_Data.detail_3d[DETAIL3D_PADLOCKCHEAT] || bob_padlock_diamond_on())	&& pvp)
	{
		if(	((pvp->viewnum.viewmode == VM_OutPadlock) || (pvp->viewnum.viewmode == VM_InPadlock) || (pvp->viewnum.viewmode == VM_InsideCheat))
			&& pvp && pvp->trackeditem2	)
		{
			if (	pvp->trackeditem2
				&&	pvp->trackeditem2!=pvp
				&&	pvp->trackeditem2->Status.size >= ITEMSIZE
				&&	pvp->trackeditem2->Anim != NULL	)
			{
				MinAnimData*	mad = (MinAnimData*)pvp->trackeditem2->Anim;
				if (	(mad->itemstate == DEAD)
					||	(mad->IsInvisible == 1)	)
					return;
			}


			R3DVERTEX pos;
			if (pvp->trackeditem2==pvp)
			{
				pos.x=pvp->trackedItem2World.X-pvp->World.X;
				pos.y=pvp->trackedItem2World.Y-pvp->World.Y;
				pos.z=pvp->trackedItem2World.Z-pvp->World.Z;

			} else
			{
				pos.x = pvp->trackeditem2->World.X-pvp->World.X;
				pos.y = pvp->trackeditem2->World.Y-pvp->World.Y;
				pos.z = pvp->trackeditem2->World.Z-pvp->World.Z;

				if(pvp->trackeditem2->Status.size >= MOBILESIZE)
				{
					MovingItem*	mip = (MovingItem*)pvp->trackeditem2;
					
					pos.x += float(mip->vel_x + Three_Dee.wind_x)*Three_Dee.fView_dt_frac;
					pos.y += float(mip->vel_y + Three_Dee.wind_y)*Three_Dee.fView_dt_frac;
					pos.z += float(mip->vel_z + Three_Dee.wind_z)*Three_Dee.fView_dt_frac;
				}
				else
				if (pvp->trackeditem2->Status.size==WAYPOINTSIZE && WayPointPtr(pvp->trackeditem2)->target)
				{
					pos.x+=WayPointPtr(pvp->trackeditem2)->target->World.X;
					pos.y+=WayPointPtr(pvp->trackeditem2)->target->World.Y;
					pos.z+=WayPointPtr(pvp->trackeditem2)->target->World.Z;

				}
			}

			g_lpLib3d->PushMatrix(MATRIX_OBJECT);
			g_lpLib3d->LoadIdentity(MATRIX_OBJECT);
			g_lpLib3d->BodyToScreen( pos, cheatBoxX, cheatBoxY, cheatBoxZ, &cheatBoxScale );
			g_lpLib3d->PopMatrix(MATRIX_OBJECT);

#ifndef NDEBUG
			if(pvp->trackeditem2->Status.size == AIRSTRUCSIZE)
			{
				pos.x = pvp->trackeditem2->World.X - pvp->World.X;
				pos.y = pvp->trackeditem2->World.Y - pvp->World.Y;
				pos.z = pvp->trackeditem2->World.Z - pvp->World.Z;
				MovingItem*	mip = (MovingItem*)pvp->trackeditem2;
				SLong dt = Three_Dee.View_Dt();
				float range = Persons2::PlayerGhostAC->Distance3D(&pvp->trackeditem2->World);
				if(range < 100000)
				{
					dt += range * 1e5 / float(bob_ai_muzzle(Persons2::PlayerGhostAC));
					pos.x += SLong((mip->vel_x + Three_Dee.wind_x) * dt) / 1e5;
					pos.y += SLong((mip->vel_y + Three_Dee.wind_y) * dt) / 1e5;
					pos.z += SLong((mip->vel_z + Three_Dee.wind_z) * dt) / 1e5;
					g_lpLib3d->PushMatrix(MATRIX_OBJECT);
					g_lpLib3d->LoadIdentity(MATRIX_OBJECT);
					g_lpLib3d->BodyToScreen( pos, cheatBox2X, cheatBox2Y, cheatBox2Z, &cheatBoxScale);
					g_lpLib3d->PopMatrix(MATRIX_OBJECT);
				}
				else
					cheatBox2X = cheatBox2Y = cheatBox2Z = 0;
			}
			else
				cheatBox2X = cheatBox2Y = cheatBox2Z = 0;
#endif
		}
	}
}

void COverlay::DoCheatBox()
{
	const float CHEATBOXSIZEMINSIZE = 10.f;
#if BOB_LINUX
	{
		static int boxOn = -1;
		static double pcH = 10, pcP = 10;
		if (boxOn < 0)
		{
			extern int rowan_bdg_int(const char*, int); extern double rowan_bdg_float(const char*, double);
			boxOn = rowan_bdg_int("DRAW_PADLOCK_CENTER_BOX", 0);
			pcH = rowan_bdg_float("PC_HDG", 10.0); pcP = rowan_bdg_float("PC_PITCH", 10.0);
		}
		if (boxOn && !bob_grid_padlock_on() && Key_Tests.KeyHeld3d((KeyVal3D)(272*2)))
		{
			GetSurfaceDimensions(physicalWidth,physicalHeight);
			double fov = double(UWord(Save_Data.fieldOfView)) * 360.0 / 65536.0;
			if (fov < 5.0) fov = 60.0;
			const double pxPerDeg = double(physicalWidth) / fov;
			const float hw = float(pcH * pxPerDeg), hh = float(pcP * pxPerDeg);
			const float cx = float(physicalWidth) / 2.f, cy = float(physicalHeight) / 2.f;
			const SLong x0 = SLong(cx-hw), y0 = SLong(cy-hh), w = SLong(2*hw), h = SLong(2*hh);
			g_lpLib3d->SetGlobal( TOGGLE_GLOBAL2DZDEPTH, 1 );
			SmokedGlassBox(x0, y0, w, 2, 0xFFFFFF, 220);
			SmokedGlassBox(x0, y0+h-2, w, 2, 0xFFFFFF, 220);
			SmokedGlassBox(x0, y0, 2, h, 0xFFFFFF, 220);
			SmokedGlassBox(x0+w-2, y0, 2, h, 0xFFFFFF, 220);
			g_lpLib3d->SetGlobal( TOGGLE_GLOBAL2DZDEPTH, ULong(0) );
			if (getenv("BOB_TRACE_PCBOX")) { static int n = 0; if ((n++ % 30) == 0)
				fprintf(stderr, "[pcbox] S held: box +-%.0f x +-%.0f px (FOV %.0f deg, PC %.0f x %.0f deg)\n", hw, hh, fov, pcH, pcP); }
		}
	}
	{
		const double a = bob_grid_square_alpha();
		if (a > 0.0)
		{
			GetSurfaceDimensions(physicalWidth,physicalHeight);
			const SLong x0 = physicalWidth / 3, y0 = physicalHeight / 3, w = physicalWidth / 3, h = physicalHeight / 3;
			ULong al = ULong(255.0 * a);
			g_lpLib3d->SetGlobal( TOGGLE_GLOBALALPHA, &al );
			const SWord X0 = SWord(x0), Y0 = SWord(y0), X1 = SWord(x0 + w), Y1 = SWord(y0 + h);
			for (int k = 0; k < 2; k++)
			{
				DrawLine( X0, SWord(Y0+k), X1, SWord(Y0+k), Colour(120) );
				DrawLine( X0, SWord(Y1-k), X1, SWord(Y1-k), Colour(120) );
				DrawLine( SWord(X0+k), Y0, SWord(X0+k), Y1, Colour(120) );
				DrawLine( SWord(X1-k), Y0, SWord(X1-k), Y1, Colour(120) );
			}
			g_lpLib3d->SetGlobal( TOGGLE_GLOBALALPHA, al );
		}
	}
#endif

#if BOB_LINUX
	{ static int on = -1; if (on < 0) on = getenv("BOB_TRACE_CHEATBOX") ? 1 : 0;
	  static int last = -1; static unsigned n = 0, nd = 0;
	  if (on && Save_Data.detail_3d[DETAIL3D_PADLOCKCHEAT])
	  { int draw = (cheatBoxX > -0.5f && cheatBoxZ > 1.f) ? 1 : 0; n++; nd += draw;
	    int vm = bdg_cheatbox_vm; int key = vm * 2 + draw;
	    if (key != last) { last = key;
	      fprintf(stderr, "[cheatbox] DoCheatBox viewmode=%d x=%.1f y=%.1f z=%.2f -> %s (calls=%u drawn=%u)\n", vm, cheatBoxX, cheatBoxY, cheatBoxZ,
	              draw ? "DRAW" : "skip", n, nd); fflush(stderr); } } }
#endif
	{
		if (	( cheatBoxX > -0.5f )
			&&	( cheatBoxZ > 1.f)	)								
		{
			float boxRadius = 30.f * 100.f * cheatBoxScale;
			
			if( boxRadius < CHEATBOXSIZEMINSIZE )
				boxRadius = CHEATBOXSIZEMINSIZE;
			
			DrawLine( cheatBoxX - boxRadius, cheatBoxY, cheatBoxX, cheatBoxY-boxRadius, Colour(120) );
			DrawLine( cheatBoxX - boxRadius, cheatBoxY, cheatBoxX, cheatBoxY+boxRadius, Colour(120) );
			DrawLine( cheatBoxX + boxRadius, cheatBoxY, cheatBoxX, cheatBoxY-boxRadius, Colour(120) );
			DrawLine( cheatBoxX + boxRadius, cheatBoxY, cheatBoxX, cheatBoxY+boxRadius, Colour(120) );

	#ifndef NDEBUG
			if(cheatBox2X)
			{
				boxRadius /= 4;
				DrawLine(cheatBoxX, cheatBoxY, cheatBox2X, cheatBox2Y, Colour(120));
				DrawLine(cheatBox2X - boxRadius, cheatBox2Y - boxRadius, cheatBox2X + boxRadius, cheatBox2Y + boxRadius, Colour(120));
				DrawLine(cheatBox2X + boxRadius, cheatBox2Y - boxRadius, cheatBox2X - boxRadius, cheatBox2Y + boxRadius, Colour(120));
			}

#define DRAWDAMAGE
#ifdef  DRAWDAMAGE
			if(pvp->trackeditem2->Status.size == AIRSTRUCSIZE)
			{
				AirStrucPtr ac = AirStrucPtr(pvp->trackeditem2);
				if(!ac->fly.numinsag)
				{
					GetSurfaceDimensions(physicalWidth, physicalHeight);
					float sx = physicalWidth;
					float sy = physicalHeight;

					AircraftAnimData* adptr = (AircraftAnimData*)ac->Anim;

					Colour col;
					if(adptr->LEFTWINGOUT == 255)	col = Colour(120);	else col = Colour(192 + adptr->LEFTWINGOUT / 16);
					DrawLine(0.750 * sx, 0.050 * sy, 0.775 * sx, 0.050 * sy, col);
					DrawLine(0.750 * sx, 0.050*sy+1, 0.775 * sx, 0.050*sy+1, col);
					if(adptr->LEFTWINGIN == 255)	col = Colour(120);	else col = Colour(192 + adptr->LEFTWINGIN / 16);
					DrawLine(0.775 * sx, 0.050 * sy, 0.800 * sx, 0.050 * sy, col);
					DrawLine(0.775 * sx, 0.050*sy+1, 0.800 * sx, 0.050*sy+1, col);
					if(adptr->RIGHTWINGIN == 255)	col = Colour(120);	else col = Colour(192 + adptr->RIGHTWINGIN / 16);
					DrawLine(0.800 * sx, 0.050 * sy, 0.825 * sx, 0.050 * sy, col);
					DrawLine(0.800 * sx, 0.050*sy+1, 0.825 * sx, 0.050*sy+1, col);
					if(adptr->RIGHTWINGOUT == 255)	col = Colour(120);	else col = Colour(192 + adptr->RIGHTWINGOUT / 16);
					DrawLine(0.825 * sx, 0.050 * sy, 0.850 * sx, 0.050 * sy, col);
					DrawLine(0.825 * sx, 0.050*sy+1, 0.850 * sx, 0.050*sy+1, col);
					if(adptr->TAIL == 255)			col = Colour(120);	else col = Colour(192 + adptr->TAIL / 16);
					DrawLine(0.785 * sx, 0.110 * sy, 0.815 * sx, 0.110 * sy, col);
					DrawLine(0.785 * sx, 0.110*sy+1, 0.815 * sx, 0.110*sy+1, col);

					switch(ac->classtype->visible)
					{
						case SPIT:
						case HURR:
						case ME109:
						case JU87:
						case DEF:
						{
							if(adptr->ENGINELEFT == 255)	col = Colour(120);	else col = Colour(192 + adptr->ENGINELEFT / 16);
							DrawLine(0.800 * sx, 0.020 * sy, 0.800 * sx, 0.040 * sy, col);
							DrawLine(0.800*sx+1, 0.020 * sy, 0.800*sx+1, 0.040 * sy, col);
							if(adptr->CANOPY == 255)		col = Colour(120);	else col = Colour(192 + adptr->CANOPY / 16);
							DrawLine(0.800 * sx, 0.040 * sy, 0.800 * sx, 0.060 * sy, col);
							DrawLine(0.800*sx+1, 0.040 * sy, 0.800*sx+1, 0.060 * sy, col);
							if(adptr->OTHER == 255)			col = Colour(120);	else col = Colour(192 + adptr->OTHER / 16);
							DrawLine(0.800 * sx, 0.060 * sy, 0.800 * sx, 0.100 * sy, col);
							DrawLine(0.800*sx+1, 0.060 * sy, 0.800*sx+1, 0.100 * sy, col);
							if(adptr->FINLEFT == 255)		col = Colour(120);	else col = Colour(192 + adptr->FINLEFT / 16);
							DrawLine(0.800 * sx, 0.100 * sy, 0.800 * sx, 0.120 * sy, col);
							DrawLine(0.800*sx+1, 0.100 * sy, 0.800*sx+1, 0.120 * sy, col);
							break;
						}
						case ME110:
						case JU88:
						case HE11:
						case DO17:
						case BRISTO:
						{
							if(adptr->ENGINELEFT == 255)	col = Colour(120);	else col = Colour(192 + adptr->ENGINELEFT / 16);
							DrawLine(0.775 * sx, 0.035 * sy, 0.775 * sx, 0.055 * sy, col);
							DrawLine(0.775*sx+1, 0.035 * sy, 0.775*sx+1, 0.055 * sy, col);
							if(adptr->ENGINERIGHT == 255)	col = Colour(120);	else col = Colour(192 + adptr->ENGINERIGHT / 16);
							DrawLine(0.825 * sx, 0.035 * sy, 0.825 * sx, 0.055 * sy, col);
							DrawLine(0.825*sx+1, 0.035 * sy, 0.825*sx+1, 0.055 * sy, col);

							if(adptr->CANOPY == 255)		col = Colour(120);	else col = Colour(192 + adptr->CANOPY / 16);
							DrawLine(0.800 * sx, 0.020 * sy, 0.800 * sx, 0.035 * sy, col);
							DrawLine(0.800*sx+1, 0.020 * sy, 0.800*sx+1, 0.035 * sy, col);
							if(adptr->OTHER == 255)			col = Colour(120);	else col = Colour(192 + adptr->OTHER / 16);
							DrawLine(0.800 * sx, 0.035 * sy, 0.800 * sx, 0.110 * sy, col);
							DrawLine(0.800*sx+1, 0.035 * sy, 0.800*sx+1, 0.110 * sy, col);

							if(adptr->FINLEFT == 255)		col = Colour(120);	else col = Colour(192 + adptr->FINLEFT / 16);
							DrawLine(0.785 * sx, 0.105 * sy, 0.785 * sx, 0.120 * sy, col);
							DrawLine(0.785*sx+1, 0.105 * sy, 0.785*sx+1, 0.120 * sy, col);
							if(adptr->FINRIGHT == 255)		col = Colour(120);	else col = Colour(192 + adptr->FINRIGHT / 16);
							DrawLine(0.815 * sx, 0.105 * sy, 0.815 * sx, 0.120 * sy, col);
							DrawLine(0.815*sx+1, 0.105 * sy, 0.815*sx+1, 0.120 * sy, col);
							break;
						}
					}

					WeapAnimData*	weapon;
					SLong			xpos, ypos, zpos;							
					ULong			mvel;										
					UWord			index, mdelay, mburst;								
					int	totalammo = 0;
					for(index = 0; index < 6; index++)	
					{
						weapon = SHAPE.GetWeaponLauncher(ac, index, xpos, ypos, zpos, mvel, mdelay, mburst, LT_BULLET);
						if((weapon)	&& (weapon->LoadedStores > 0))
							totalammo += weapon->LoadedStores;						
					}
					DrawLine(0.86 * sx, (0.12 - 3.6e-5 * totalammo) * sy, 0.86 * sx, 0.12 * sy, Colour(120));
				}
			}

			GetSurfaceDimensions(physicalWidth, physicalHeight);
			float sx = physicalWidth;
			float sy = physicalHeight;

			AirStrucPtr attacker = NULL;
			float y = 0.02;
			for(AirStrucPtr ld = Persons2::PlayerGhostAC->FindFormpos0(); ld; ld = ld->fly.nextflight)
			{
				float x = 0.65;
				for(AirStrucPtr ac = ld; ac; ac = ac->Follower())
				{
					if(ac == Persons2::PlayerGhostAC)
						ac = Persons2::PlayerSeenAC;
					Colour accol = Colour(0);	if(ac->AircraftDamaged())	accol = Colour(120);
					DrawLine((x - 0.006) * sx, y * sy, (x + 0.006) * sx, y * sy, accol);
					DrawLine(x * sx, (y - 0.004) * sy, x * sx, (y + 0.008) * sy, accol);
					DrawLine((x-0.003)*sx,(y+0.008)*sy,(x+0.003)*sx,(y+0.008)*sy, accol);
					if(ItemPtr(ac) == Trans_Obj.View_Object->trackeditem2)
					{
						DrawLine(x * sx, (y - 0.01) * sy, (x - 0.01) * sx, y * sy, accol);
						DrawLine(x * sx, (y - 0.01) * sy, (x + 0.01) * sx, y * sy, accol);
						DrawLine(x * sx, (y + 0.01) * sy, (x - 0.01) * sx, y * sy, accol);
						DrawLine(x * sx, (y + 0.01) * sy, (x + 0.01) * sx, y * sy, accol);
					}

					if(ac->ai.attacker)
						attacker = ac->ai.attacker;
					x += 0.02;
				}
				y += 0.02;
			}

			y += 0.02;
			if(attacker)
				for(AirStrucPtr ld = attacker->FindFormpos0(); ld; ld = ld->fly.nextflight)
				{
					float x = 0.65;
					for(AirStrucPtr ac = ld; ac; ac = ac->Follower())
					{
						Colour accol = Colour(0);	if(ac->ShouldGoHome())	accol = Colour(120);
						DrawLine((x - 0.006) * sx, y * sy, (x + 0.006) * sx, y * sy, accol);
						DrawLine(x * sx, (y - 0.004) * sy, x * sx, (y + 0.008) * sy, accol);
						DrawLine((x-0.003)*sx,(y+0.008)*sy,(x+0.003)*sx,(y+0.008)*sy, accol);
						if(ItemPtr(ac) == Trans_Obj.View_Object->trackeditem2)
						{
							DrawLine(x * sx, (y - 0.01) * sy, (x - 0.01) * sx, y * sy, accol);
							DrawLine(x * sx, (y - 0.01) * sy, (x + 0.01) * sx, y * sy, accol);
							DrawLine(x * sx, (y + 0.01) * sy, (x - 0.01) * sx, y * sy, accol);
							DrawLine(x * sx, (y + 0.01) * sy, (x + 0.01) * sx, y * sy, accol);
						}
						x += 0.02;
					}
					y += 0.02;
				}

#endif

	#endif
		}
	}

}

void COverlay::DoClippedLine(SWord x1,SWord y1,SWord x2,SWord y2,Colour col,
							SWord left,SWord top,SWord right,SWord bottom)
{
	UWord cf1=NULL,cf2=NULL;
	if (x1<left)		cf1|=OFFLEFT;
	else if (x1>right)	cf1|=OFFRIGHT;
	if (y1<top)			cf1|=OFFTOP;
	else if (y1>bottom)	cf1|=OFFBOTTOM;
	if (x2<left)		cf2|=OFFLEFT;
	else if (x2>right)	cf2|=OFFRIGHT;
	if (y2<top)			cf2|=OFFTOP;
	else if (y2>bottom)	cf2|=OFFBOTTOM;
	if ((cf1&cf2)==0)
	{
		if ((cf1|cf2)!=0)
		{
			if ((cf1|cf2)&OFFTOP)
			{
				if (cf1&OFFTOP) {SWord q=x1;x1=x2;x2=q;q=y1;y1=y2;y2=q;}
				Float frac=Float(top-y1)/Float(y2-y1);
				x2=x1+SWord(frac*Float(x2-x1));
				y2=top;
				if (x2<left)		cf2=OFFLEFT;
				else if (x2>right)	cf2=OFFRIGHT;
				else				cf2=NULL;
			}
			if ((cf1|cf2)&OFFBOTTOM)
			{
				if (cf1&OFFBOTTOM) {SWord q=x1;x1=x2;x2=q;q=y1;y1=y2;y2=q;}
				Float frac=Float(bottom-y1)/Float(y2-y1);
				x2=x1+SWord(frac*(x2-x1));
				y2=bottom;
				if (x2<left)		cf2=OFFLEFT;
				else if (x2>right)	cf2=OFFRIGHT;
				else				cf2=NULL;
			}
			if ((cf1|cf2)&OFFLEFT)
			{
				if (cf1&OFFLEFT) {SWord q=x1;x1=x2;x2=q;q=y1;y1=y2;y2=q;}
				Float frac=Float(left-x1)/Float(x2-x1);
				y2=y1+SWord(frac*Float(y2-y1));
				x2=left;
				cf2=NULL;
			}
			if ((cf1|cf2)&OFFRIGHT)
			{
				if (cf1&OFFRIGHT) {SWord q=x1;x1=x2;x2=q;q=y1;y1=y2;y2=q;}
				Float frac=Float(right-x1)/Float(x2-x1);
				y2=y1+SWord(frac*Float(y2-y1));
				x2=right;
				cf2=NULL;
			}
		}
		if ((cf1|cf2)==0)
			DrawLine(x1,y1,x2,y2,col);
	}
}

void COverlay::DoArtHoriz()
{
#if BOB_LINUX
	static SWord adiSize = 0;
	if (!adiSize) { extern double rowan_bdg_float(const char*, double); const double v = rowan_bdg_float("ART_HORIZON_SIZE", 64.0);
	                adiSize = SWord((v >= 16.0 && v <= 200.0) ? v : 64.0); }
	const SWord THREAT_X=640-adiSize-10;
	const SWord THREAT_Y=10;
	const SWord THREAT_W=adiSize;
	const SWord THREAT_H=adiSize;
#else
	const SWord THREAT_X=640-64-10;
	const SWord THREAT_Y=10;
	const SWord THREAT_W=64;
	const SWord THREAT_H=64;
#endif

	GetSurfaceDimensions(physicalWidth,physicalHeight);
	const Float scx=Float(physicalWidth)/640.;
	const Float scy=Float(physicalHeight)/480.;
	const Float scaled_x=scx*Float(THREAT_X);
	const Float scaled_w=scx*Float(THREAT_W);
	const Float scaled_y=scy*Float(THREAT_Y);
	const Float scaled_h=scy*Float(THREAT_H);

	ImageMapDesc* pOuterImage=Image_Map.GetImageMapPtr(BALL03NO);
	ImageMapDesc* pMaskImage=Image_Map.GetImageMapPtr(BALL02NO);
	ImageMapDesc* pCentralImage=Image_Map.GetImageMapPtr(BALL01NO);

	if (pball==NULL)
	{
		lastArtHorizOffset=0x7fffffff;
		pball=(ImageMapDesc*)(new UByte[sizeof(ImageMapDesc)+pMaskImage->w*pMaskImage->h*2]);
		pball->w=pMaskImage->w;
		pball->h=pMaskImage->h;
		pball->body=((UByte*)pball)+sizeof(ImageMapDesc);
		pball->alpha=pball->body+pball->w*pball->h;
		pball->palette=pMaskImage->palette;
		pball->paletteindex=pMaskImage->paletteindex;
		pball->isMasked=pMaskImage->isMasked;
		pball->hTextureMap=0UL;
		UByte* pBallAlpha=pball->alpha;
		UByte* pMaskAlpha=pMaskImage->body;
		for (int w=0;w<pball->w*pball->h;w++)
			*pBallAlpha++=(*pMaskAlpha++==UByte(ARTWORKMASK))?0:0x7F;
	}

	UByte *pDst,*pSrc,*pMsk,*pSrcEnd;

	pSrc=pCentralImage->body;
	pSrcEnd=pSrc+pCentralImage->w*pCentralImage->h;
	pDst=pball->body;
	pMsk=pMaskImage->body;

	pSrc+=pCentralImage->w>>2;

	int offset=(int(SWord(-Manual_Pilot.ControlledAC2->pitch))<<6)/int(ANGLES_90Deg)+64;

	if (offset!=lastArtHorizOffset)
	{
		pSrc+=offset*pCentralImage->w;

		for (int y=0;y<pball->w;y++)
		{
			UByte* pDst2=pDst;
			UByte* pMsk2=pMsk;
			UByte* pSrc2=pSrc;
			for (int x=0;x<pball->h;x++)
			{
				if (*pMsk2==UByte(ARTWORKMASK))	*pDst2=UByte(ARTWORKMASK);
				else							*pDst2=*pSrc2;
				pMsk2++;
				pDst2++;
				pSrc2++;
			}
			pDst+=pball->w;
			pMsk+=pball->w;
			pSrc+=pCentralImage->w;
			if (uintptr_t(pSrc)>=uintptr_t(pSrcEnd))
				pSrc-=pCentralImage->w*pCentralImage->h;
		}

	}

	SWord sinAng,cosAng;

	Math_Lib.high_sin_cos(Manual_Pilot.ControlledAC2->roll,sinAng,cosAng);

	Float m[4];

	m[0]=m[3]=Float(cosAng)/Float(ANGLES_FRACT);
	m[1]=Float(sinAng)/Float(ANGLES_FRACT);
	m[2]=-Float(sinAng)/Float(ANGLES_FRACT);

 	Lib3DPoint dp[4];
	dp[0].setPosition( scaled_x, scaled_y, 0.f );
	dp[0].setIMapCoords( 0, 0 );
	
	dp[1].setPosition( scaled_x+scaled_w, scaled_y, 0.f );
	dp[1].setIMapCoords( 128, 0 );

	dp[2].setPosition( scaled_x+scaled_w, scaled_y+scaled_h, 0.f );
	dp[2].setIMapCoords( 128, 128 );

	dp[3].setPosition( scaled_x, scaled_y+scaled_h, 0.f );
	dp[3].setIMapCoords( 0, 128 );

	PutC(pOuterImage,dp);

	Float ori_x=0,ori_y=0;
	for (int i=0;i<4;i++)
	{
		ori_x+=dp[i].getPosX();
		ori_y+=dp[i].getPosY();
	}
	ori_x/=4;
	ori_y/=4;

	for (int i=0;i<4;i++)
	{
		Float tx=dp[i].getPosX()-ori_x;
		Float tz=dp[i].getPosY()-ori_y;
		dp[i].setPosition(
			m[0]*tx+m[1]*tz+ori_x,
			m[2]*tx+m[3]*tz+ori_y,
			0.f
		);
	}

	PutC(pball,dp,offset!=lastArtHorizOffset?true:false);

	lastArtHorizOffset=offset;
}

void COverlay::CrossHair()
{
	if((pvp) && (pvp->viewnum.viewmode == VM_InsideCheat))
	{
		GetSurfaceDimensions(physicalWidth, physicalHeight);
		Colour colour = Colour(127);
		FP halfwidth  = physicalWidth / 2;
		FP halfheight = physicalHeight / 2;

		DrawLine((1.0 - 0.15) * halfwidth, halfheight, (1.0 - 0.05) * halfwidth, halfheight, colour);
		DrawLine((1.0 + 0.15) * halfwidth, halfheight, (1.0 + 0.05) * halfwidth, halfheight, colour);
		DrawLine(halfwidth, (1.0 - 0.2) * halfheight, halfwidth, (1.0 - 0.07) * halfheight, colour);
		DrawLine(halfwidth, (1.0 + 0.2) * halfheight, halfwidth, (1.0 + 0.07) * halfheight, colour);

		FP radx = 0.1;
		FP rady = 0.13;
		FP x1, x2, y1, y2;
		x1 = halfwidth;
		y1 = halfheight * (1.0 + rady);
		const FP nolines = 8;
		FP pi = 3.14159;
		for(int i = 1; i <= nolines; i++)
		{
			x2 = (1.0 + radx * FSin(i * pi * (0.5 / nolines))) * halfwidth;
			y2 = (1.0 + rady * FCos(i * pi * (0.5 / nolines))) * halfheight;

			DrawLine(x1, y1, x2, y2, colour);
			DrawLine(physicalWidth - x1, y1, physicalWidth - x2, y2, colour);
			DrawLine(x1, physicalHeight - y1, x2, physicalHeight - y2, colour);
			DrawLine(physicalWidth - x1, physicalHeight - y1, physicalWidth - x2, physicalHeight - y2, colour);
			x1 = x2;
			y1 = y2;
		}
		DrawLine(halfwidth - 1, halfheight, halfwidth + 2, halfheight, colour);
		DrawLine(halfwidth, halfheight - 1, halfwidth, halfheight + 2, colour);
	}

}

void COverlay::DrawLine(SWord sx,SWord sy,SWord ex,SWord ey,Colour c)
{
	DoPointStruc start,finish;
	start.setPosition( sx, sy, 0.f );
	start.setRHW( 1.f );
	finish.setPosition( ex, ey, 0.f );
	finish.setRHW( 1.f );
	g_lpLib3d->DrawTransformedLine(HMATERIAL(c),start,finish);
}


void COverlay::DrawLine(SWord sx,SWord sy,SWord ex,SWord ey,ULong c)
{

	DoPointStruc start,finish;
	start.setPosition( sx, sy, 0.f );
	start.setRHW( 1.f );
	finish.setPosition( ex, ey, 0.f );
	finish.setRHW( 1.f );
	g_lpLib3d->SetFontColour( c );
	g_lpLib3d->DrawTransformedLine(FONTCOL_MATERIAL,start,finish);
}

void COverlay::TriggerMessage(COverlay::MessageType mt,UWord val)
{
	char* theString;
	char localText[64];
	switch (mt)
	{
	case NOVIEWMESS:
		theString=LdStr(IDS_VIEWNOTAVAILABLE);
		sprintf(localText,"%s",theString);
		delete[]theString;
		*otherText=CString(localText);
		messageTimer=5*ONE_SECOND_TIME;
		break;
	case IMPACTONMESS:
		theString=LdStr(IDUS_IMPACTTOGGLEON);
		sprintf(localText,"%s",theString);
		delete[]theString;
		*otherText=CString(localText);
		messageTimer=5*ONE_SECOND_TIME;
		break;
	case IMPACTOFFMESS:
		theString=LdStr(IDUS_IMPACTTOGGLEOFF);
		sprintf(localText,"%s",theString);
		delete[]theString;
		*otherText=CString(localText);
		messageTimer=5*ONE_SECOND_TIME;
		break;
	case SENSMESS:
		theString=LdStr(IDS_KEY0);
		sprintf(localText,"%s %d",theString,val);
		delete[]theString;
		*otherText=CString(localText);
		messageTimer=5*ONE_SECOND_TIME;
		break;
	case PAUSEMESS:
		*otherText=CString("");
		messageTimer=5*ONE_SECOND_TIME;
		break;
	case ACCELMESS:
		theString=LdStr(IDS_MAP_ACCEL);
		sprintf(localText,"%s X4",theString);
		delete[]theString;
		*otherText=CString(localText);
		messageTimer=0x7FFF;
		break;
	case CLEARMESS:
		if (!otherText->IsEmpty())
		{
			*otherText=CString("");
			messageTimer=0;
		}
		break;
	}
}

void COverlay::HotKeyTriggerMenu(SWord sel)
{
	if (pCurScr==NULL)
	{
		Key k=(Key)sel;
		localDec=NULL;

		AirStrucPtr player = Persons2::PlayerGhostAC;
		
		bool toweronly = false;
		if(		((Persons2::PlayerSeenAC->movecode == AUTO_TRAININGTAKEOFF)	|| (Persons2::PlayerSeenAC->movecode == AUTO_TRAININGLANDING))
			||	(Art_Int.CountFormationSize(Persons2::PlayerGhostAC) == 1)	)
			toweronly = true;

		switch (k)
		{
			case SEL_1:		
				localDec = NULL;
				if(!toweronly)
				{
					if(player->formpos == 0)				localDec = GroupInfoMsg;
					else 
						if(player->nationality == NAT_RAF)	localDec = GroupInfoMsgFolRaf;
						else								localDec = GroupInfoMsgFolLuf;
				}
				break;

			case SEL_2:
				localDec = NULL;
				if(!toweronly)
				{
					if(player->formpos == 0)
						if(player->nationality == NAT_RAF)	localDec = PreCombatMsg;
						else								localDec = PreCombatMsgLuf;
				}
				break;

			case SEL_3:
				localDec = NULL;
				if(!toweronly)
				{
					if(player->formpos == 0)				localDec = CombatMsg;
					else
						if(player->nationality == NAT_RAF)	localDec = CombatMsgFolRaf;
						else								localDec = CombatMsgFolLuf;
				}
				break;

			case SEL_4:
				localDec = NULL;
				if(!toweronly)
					if(player->formpos == 0)				localDec = PostCombatMsg;
				break;

			case SEL_5:
				localDec = TowerMsg;
			break;

			case SEL_6:
				localDec = NULL;
				if(!toweronly)
					if((player->formpos == 0) && ((player->classtype->visible == JU87) || (player->classtype->visible == ME110)))
						localDec = Strike;
			break;
		
			default:
				break;
		}
		if (localDec!=NULL)	SetToUIScreen(&userOptionsScr);
	}
}

void COverlay::HotKeyTriggerMessage(SWord sel1,SWord sel2)
{
	if (pCurScr==NULL)
	{
		DecisionAI* dec=NULL;
		Key k=(Key)sel1;
		localDec=NULL;

		AirStrucPtr player = Persons2::PlayerGhostAC;

		bool toweronly = false;
		if(		((Persons2::PlayerSeenAC->movecode == AUTO_TRAININGTAKEOFF)	|| (Persons2::PlayerSeenAC->movecode == AUTO_TRAININGLANDING))
			||	(Art_Int.CountFormationSize(Persons2::PlayerGhostAC) == 1)	)
			toweronly = true;

		switch (k)
		{
			case SEL_1:		
				dec = NULL;
				if(!toweronly)
				{
					if(player->formpos == 0)				dec = GroupInfoMsg;
					else 
						if(player->nationality == NAT_RAF)	dec = GroupInfoMsgFolRaf;
						else								dec = GroupInfoMsgFolLuf;
				}
				break;

			case SEL_2:
				dec = NULL;
				if(!toweronly)
				{
					if(player->formpos == 0)
						if(player->nationality == NAT_RAF)	dec = PreCombatMsg;
						else								dec = PreCombatMsgLuf;
				}
				break;

			case SEL_3:
				dec = NULL;
				if(!toweronly)
				{
					if(player->formpos == 0)				dec = CombatMsg;
					else
						if(player->nationality == NAT_RAF)	dec = CombatMsgFolRaf;
						else								dec = CombatMsgFolLuf;
				}
				break;

			case SEL_4:
				dec = NULL;
				if(!toweronly)
					if(player->formpos == 0)				dec = PostCombatMsg;
				break;

			case SEL_5:
				dec = TowerMsg;
			break;

			case SEL_6:
				dec = NULL;
				if(!toweronly)
					if((player->formpos == 0) && ((player->classtype->visible == JU87) || (player->classtype->visible == ME110)))
						dec = Strike;
			break;
			
			default:
				break;
		}
		if (dec!=NULL)
		{
			k=(Key)sel2;
			if (k>=SEL_1 && k<=SEL_9)
			{
				DecisionMessage(dec,
								(SWord)(k-SEL_1),
								Persons2::PlayerGhostAC,
								Persons2::PlayerGhostAC,
								Persons2::PlayerGhostAC);
			}
		}
	}
}

void COverlay::Kludge()
{
	KeyVal3D keyTable[]=
	{	
	RPM_10,
	RPM_20,
	RPM_30,
	RPM_40,
	RPM_50,
	RPM_60,
	RPM_70,
	RPM_80,
	RPM_90,
	RPM_00,
	PADLOCKTOG,
	RESETVIEW,
	ROTUP,
	ROTDOWN,
	ROTLEFT,
	ROTRIGHT,
	PAUSEKEY,
	EXITKEY
	};
	const SLong keyCount=sizeof(keyTable)/sizeof(KeyVal3D);
	for (SLong i=keyCount-1;i>=0;i--) Key_Tests.KeyPress3d(keyTable[i]);
}

CString COverlay::ScrollyText::Scroll(CString& in,SWord ft)
{
	const SWord scrollDivision = 10;
	timer-=ft;
	if (timer<=0)
	{
		switch (state)
		{
		case WaitingToScroll:		state=ScrollingToEnd;		timer=ScrollToEndTime;		break;
		case ScrollingToEnd:		state=WaitingToScrollBack;	timer=WaitToScrollBackTime;	break;
		case WaitingToScrollBack:	state=ScrollingToFront;		timer=ScrollToFrontTime;	break;
		case ScrollingToFront:		state=WaitingToScroll;		timer=WaitToScrollTime;		break;
		}
	}
	switch (state)
	{
	case WaitingToScrollBack:
	case WaitingToScroll:
	break;
	case ScrollingToEnd:
	{
		static SWord timeCount = 0;
		timeCount+=ft;
		SWord timeMs = timeCount/scrollDivision;
		if ( timeMs >= 1 )
		{
			timeCount = 0;
			index+=CharsToShuffle(timeMs);
			if (index>targetIndex)
			{
				index=targetIndex;
				state=WaitingToScrollBack;
				timer=WaitToScrollBackTime;
			}
		}
	}
	break;
	case ScrollingToFront:
	{
		static SWord timeCount = 0;
		timeCount+=ft;
		SWord timeMs = timeCount/scrollDivision;
		if ( timeMs >= 1 )
		{
			timeCount = 0;
			index-=CharsToShuffle(timeMs);
			if (index<0)
			{
				index=0;
				state=WaitingToScroll;
				timer=WaitToScrollTime;
			}
		}
	}
	break;
	}
	return in.Right(in.GetLength()-index);
}

void COverlay::DecisionMessage(DecisionAI* dec,SWord option,AirStrucPtr callee,ItemBasePtr target,AirStrucPtr caller,Bool sayvox)
{
	if (_DPlay.Implemented || _Replay.Record)
	{
		UByte decision=dec->optionnumber;						
		UniqueID trg;

		if (target)
			trg=target->uniqueID.count;
		else
			trg=UID_Null;

		_DPlay.NewWingmanCommand(decision,option,trg);	
	}
	else
	{
	 	DecisionAI::OptionRef* opt=dec->GetMsgOptions();
	 	opt+=option;

		MESSAGE_STRUC newMsg(opt->saidmsg,
							MSG_HIPRIORITY,
							callee,
							target,
							caller);
		SendMessageAndCall(&newMsg,opt->airesult[0]);
	}
}

#if BOB_LINUX
static bool bob_accel_fix()
{
	static int on=-1;
	if (on<0) on=getenv("BOB_NO_ACCEL_FIX")?0:1;
	return on!=0;
}
extern "C" void bob_accel_not_available()
{
	char* a=OverLay.LdStr(IDS_MAP_ACCEL);
	char* n=OverLay.LdStr(IDS_NOTAVAILABLE);
	char t[128];
	snprintf(t,sizeof t,"%s %s",a?a:"",n?n:"");
	delete[]a; delete[]n;
	*OverLay.otherText=CString(t);
	OverLay.messageTimer=5*ONE_SECOND_TIME;
}
extern "C" int bob_accel_fix_on() { return bob_accel_fix()?1:0; }
extern "C" void bob_prop_auto_message()
{
	*OverLay.otherText=CString("Prop pitch is automatic. Alt+M: engine management (manual pitch, you start the engine: Ctrl+S)");
	OverLay.messageTimer=5*ONE_SECOND_TIME;
}
int bob_overlay_actype_name(const void* item, char* out, int n)
{
	if (!out || n <= 0) return 0;
	out[0] = 0;
	itemptr ip = (itemptr)item;
	if (!ip || ip->Status.size != AIRSTRUCSIZE) return 0;
	AirStrucPtr ac = AirStrucPtr(ip);
	if (!ac->classtype) return 0;
	char* str = OverLay.LdStr(IDS_L_SPIT_A + ac->classtype->planetext);
	if (!str) return 0;
	snprintf(out, n, "%s", str);
	delete[] str;
	return out[0] != 0;
}
extern "C" void bob_message_line(const char* text, int secs)
{
	*OverLay.otherText=CString(text?text:"");
	OverLay.messageTimer=secs*ONE_SECOND_TIME;
}
extern "C" const char* bob_overlay_message_text()
{
	return (OverLay.messageTimer>0 && OverLay.otherText)?LPCTSTR(*OverLay.otherText):"";
}
static bool bob_accel_far_from_home(AirStrucPtr ac)
{
	if (!ac || !ac->ai.homebase) return false;
	double dx=double(ac->World.X-ac->ai.homebase->World.X),dz=double(ac->World.Z-ac->ai.homebase->World.Z);
	return dx*dx+dz*dz > 300000.0*300000.0;
}
extern "C" int bob_accel_home_far(void* ac) { return (bob_accel_fix() && bob_accel_far_from_home((AirStrucPtr)ac))?1:0; }
#endif
void	COverlay::AccelSelection(UByte hilight,ULong acceltype)
{
	_DPlay.AccelComms=(DPlay::AccelTypeComms)acceltype;

	if (_DPlay.Implemented)
		return;

 	OverLay.hilight=(Key)hilight;
	OverLay.keyFlags=KF_ACCELON+KF_FASTACCEL;
	OverLay.SetPossibleLandscapeResfresh();

	switch (_DPlay.AccelComms)
	{
	case DPlay::ACCEL_FORWARD:
		Manual_Pilot.AutoToggle(ManualPilot::AUTOACCEL_FWD);
		break;

	case DPlay::ACCEL_NEXTWP:
		Manual_Pilot.AutoToggle(ManualPilot::AUTOACCEL_WAYPT);
		Manual_Pilot.acceltochanged=Manual_Pilot.ControlledAC2->waypoint;
		break;

	case DPlay::ACCEL_MESSAGESUBJECT:
#if BOB_LINUX
		if (!OverLay.message_target && bob_accel_fix())
		{
			if (!OverLay.pvp || !OverLay.pvp->Accel())
				OverLay.keyFlags=KF_ACCELOFF;
			bob_accel_not_available();
			if (getenv("BOB_TEST_ACCEL")) fprintf(stderr,"[accel] msg: refused: no message subject -> \"%s\"\n",LPCTSTR(*OverLay.otherText));
			break;
		}
#endif
		Manual_Pilot.AutoToggle(ManualPilot::AUTOACCEL_MSG);
		break;

	case DPlay::ACCEL_MISSIONIP:
		Manual_Pilot.AutoToggle(ManualPilot::AUTOACCEL_MISS);
		Manual_Pilot.acceltochanged=Manual_Pilot.ControlledAC2->waypoint->FindWP(WPNAME_Target);
		break;

	case DPlay::ACCEL_HOME:
#if BOB_LINUX
		if (bob_accel_fix())
		{
			Manual_Pilot.AutoToggle(ManualPilot::AUTOACCEL_HOME);
			Manual_Pilot.acceltochanged=NULL;
			break;
		}
#endif
		Manual_Pilot.AutoToggle(ManualPilot::AUTOACCEL_MISS);
		Manual_Pilot.acceltochanged=Manual_Pilot.ControlledAC2->waypoint->FindWP(WPNAME_EscDisperse);
		break;

	case DPlay::ACCEL_WP_NEXTWP:
		OverLay.fZoomedMap=false;
		Manual_Pilot.AutoToggle(ManualPilot::AUTOACCEL_WAYPT);
		Manual_Pilot.acceltochanged=Manual_Pilot.ControlledAC2->waypoint;
		OverLay.curr_waypoint=Manual_Pilot.ControlledAC2->waypoint;
		break;

	case DPlay::ACCEL_WP_HIGHLIGHTED_WP:
		OverLay.fZoomedMap=false;
		Manual_Pilot.AutoToggle(ManualPilot::AUTOACCEL_WAYPT);
		Manual_Pilot.acceltochanged=OverLay.curr_waypoint;
		break;
	}
}

#if BOB_LINUX
static const char* bob_accel_wpn(WayPointPtr w)
{
	static char b[4][56]; static int i=0; i=(i+1)&3;
	if (!w) return "none";
	snprintf(b[i],sizeof b[i],"n%d/a%d/t%d@%dkm,%dkm",(int)w->wpname,(int)w->action,w->target?(int)w->target->uniqueID.count:0,int(w->World.X/100000),int(w->World.Z/100000));
	return b[i];
}
static void bob_accel_state(const char* tag,const char* cmd)
{
	AirStrucPtr ac=Manual_Pilot.ControlledAC2;
	if (!ac) { fprintf(stderr,"[accel] %s %s: no player aircraft\n",cmd,tag); return; }
	char home[64]="none";
	if (ac->ai.homebase)
	{
		double dx=double(ac->World.X-ac->ai.homebase->World.X),dz=double(ac->World.Z-ac->ai.homebase->World.Z);
		snprintf(home,sizeof home,"uid=%d dist=%.1fkm",(int)ac->ai.homebase->uniqueID.count,sqrt(dx*dx+dz*dz)/100000.0);
	}
	char route[160]="";int n=0;
	for (WayPointPtr w=ac->waypoint;w && n<10;w=w->next,n++)
		snprintf(route+strlen(route),sizeof route-strlen(route),"%sn%d/a%d",n?"-":"",(int)w->wpname,(int)w->action);
	fprintf(stderr,"[accel] %s %s: pos=%dkm,%dkm alt=%dm hdg=%d roll=%d vel=%d/min%d gnd=%d seen=ghost:%d movecode=%d controlmode=%d accel=%d wp=%s route=%s home %s\n",
	        cmd,tag,int(ac->World.X/100000),int(ac->World.Z/100000),int(ac->World.Y/100),int(UWord(ac->hdg))*360/65536,int(SWord(ac->roll))*360/65536,(int)ac->vel_,(int)ac->classtype->minvel,
	        int(Land_Scape.GetGroundLevel(ac->World)/100),(Persons2::PlayerSeenAC==Persons2::PlayerGhostAC)?1:0,(int)ac->movecode,
	        (int)Manual_Pilot.controlmode,(OverLay.pvp && OverLay.pvp->Accel())?1:0,bob_accel_wpn(ac->waypoint),route,home);
	fflush(stderr);
}
extern "C" void bob_test_accel_tick(int accelOn,int frametime)
{
	static int init=0,nev=0,cur=0,tick=0,step=-1,stepAt=0,lastAccel=0,accelStart=0;
	static struct { int t; char cmd[24]; } ev[16];
	static char seq[8]; static const char* curcmd="";
	if (!init)
	{
		init=1;
		const char* e=getenv("BOB_TEST_ACCEL");
		for (const char* p=e;p && *p && nev<16;)
		{
			int s=0;char c[24]={0};
			if (sscanf(p,"%d:%23[^,]",&s,c)==2) { ev[nev].t=s;strcpy(ev[nev].cmd,c);nev++; }
			p=strchr(p,',');if (p) p++;
		}
		if (nev) fprintf(stderr,"[accel] BOB_TEST_ACCEL: %d command(s), FRAMETIME=%d cs\n",nev,frametime);
	}
	if (!nev) return;
	tick++;
	int tps=100/(frametime>0?frametime:4);
	if (accelOn!=lastAccel)
	{
		if (accelOn) { accelStart=tick;bob_accel_state("ACCEL ON",curcmd); }
		else { char t[48];snprintf(t,sizeof t,"ACCEL OFF after %.1fs",double(tick-accelStart)/tps);bob_accel_state(t,curcmd); }
		lastAccel=accelOn;
	}
	else if (accelOn && (tick-accelStart)%(5*tps)==0)
		bob_accel_state("accelerating",curcmd);
	if (step<0)
	{
		if (cur>=nev || tick<ev[cur].t*tps) return;
		curcmd=ev[cur].cmd;
		const char* c=curcmd; const char* pre="M1";
		if (!strncmp(c,"stab-",5)) { pre="S";c+=5; }
		if		(!strcmp(curcmd,"tab"))		strcpy(seq,"T");
		else if (!strcmp(curcmd,"wpnext"))	strcpy(seq,"M22");
		else if (!strcmp(c,"fwd"))			snprintf(seq,sizeof seq,"%s1",pre);
		else if (!strcmp(c,"nextwp"))		snprintf(seq,sizeof seq,"%s2",pre);
		else if (!strcmp(c,"msg"))			snprintf(seq,sizeof seq,"%s3",pre);
		else if (!strcmp(c,"ip"))			snprintf(seq,sizeof seq,"%s4",pre);
		else if (!strcmp(c,"home"))			snprintf(seq,sizeof seq,"%s5",pre);
		else { fprintf(stderr,"[accel] %s: unknown command\n",curcmd);cur++;return; }
		bob_accel_state("command",curcmd);
		step=0;stepAt=tick;
	}
	if (tick<stepAt) return;
	char s=seq[step];
	if (!s)
	{
		bob_accel_state("selected",curcmd);
		step=-1;cur++;return;
	}
	static const KeyVal3D selKey[]={RPM_10,RPM_20,RPM_30,RPM_40,RPM_50,RPM_60,RPM_70,RPM_80,RPM_90,RPM_00};
	if (s=='M')			Key_Tests.KeyFake3d(GOTOMAPKEY,FALSE,TRUE);
	else if (s=='S')	Key_Tests.KeyFake3d(ACCELKEY2,FALSE,TRUE);
	else if (s=='T')	Key_Tests.KeyFake3d(ACCELKEY,FALSE,TRUE);
	else
	{
		Key k=(Key)(s-'1');
		MapScr* scr=OverLay.pCurScr;
		bool offered=false;
		if (scr)
			for (MapScr::OptionList* o=scr->optionList;o->key!=SEL_EOL;o++)
				if (o->key==k && o->selRtn) offered=true;
		if (!offered)
		{
			fprintf(stderr,"[accel] %s: refused: %s\n",curcmd,scr?"the menu does not offer this line (the original blanks it)":"no menu on screen");
			bob_accel_state("refused",curcmd);
			if (scr) Key_Tests.KeyFake3d(RPM_00,FALSE,TRUE);
			step=-1;cur++;return;
		}
		Key_Tests.KeyFake3d(selKey[k],FALSE,TRUE);
	}
	step++;stepAt=tick+tps;
}
#endif

void	COverlay::HitLine(Float mx,Float my,Float hx1,Float hx2,Float hy1,Float hy2)
{
#ifdef	_XYCHEAT_
	sprintf(hitlinestr,"%d , %d   --> %d , %d -> %d , %d",int(mx),int(my),int(hx1),int(hy1),int(hx2),int(hy2));
#endif
}
void COverlay::PutC(ImageMapDesc *pmap,const Lib3DPoint* dp,bool forceReload)
{

	Lib3DPoint *pRVerts;
	if (forceReload)
		g_lpLib3d->UnloadTexture(pmap);

	R3DVALUE hx=R3DVALUE(physicalWidth>>1);
	R3DVALUE hy=R3DVALUE(physicalHeight>>1);
	R3DVALUE sx=1.f/hx;
	R3DVALUE sy=-1.f/hy;

	pRVerts = g_lpLib3d->BeginPoly(HMATERIAL(pmap),4);
	*pRVerts=dp[0];
	pRVerts->setPosition( (pRVerts->getPosX()-hx)*sx, (pRVerts->getPosY()-hy)*sy, 0.f );
	*(++pRVerts)=dp[1];
	pRVerts->setPosition( (pRVerts->getPosX()-hx)*sx, (pRVerts->getPosY()-hy)*sy, 0.f );
	*(++pRVerts)=dp[2];
	pRVerts->setPosition( (pRVerts->getPosX()-hx)*sx, (pRVerts->getPosY()-hy)*sy, 0.f );
	*(++pRVerts)=dp[3];
	pRVerts->setPosition( (pRVerts->getPosX()-hx)*sx, (pRVerts->getPosY()-hy)*sy, 0.f );
	g_lpLib3d->EndPoly();
	
}

void COverlay::SmokedGlassBox(SLong x,SLong y,SLong width,SLong height)
{

	Lib3DPoint *dp;
	SLong hx=physicalWidth>>1;
	SLong hy=physicalHeight>>1;
	R3DVALUE sx=1.f/R3DVALUE(hx);
	R3DVALUE sy=-1.f/R3DVALUE(hy);
	dp = g_lpLib3d->BeginPoly(HMATERIAL(Image_Map.GetImageMapPtr(RADIONO)),4);
	dp[0].setPosition(
		R3DVALUE(x-hx)*sx,
 		R3DVALUE(y-hy)*sy,
		0.f
	);
	dp[0].setIMapCoords( 8, 8 );

	dp[1].setPosition(
		R3DVALUE(x+width-hx)*sx,
 		R3DVALUE(y-hy)*sy,
		0.f
	);
	dp[1].setIMapCoords( 16, 8 );

	dp[2].setPosition(
		R3DVALUE(x+width-hx)*sx,
		R3DVALUE(y+height-hy)*sy,
		0.f
	);
	dp[2].setIMapCoords( 16, 16 );
	
	dp[3].setPosition(
		R3DVALUE(x-hx)*sx,
		R3DVALUE(y+height-hy)*sy,
		0.f
	);
	dp[3].setIMapCoords( 8, 16 );
	
	g_lpLib3d->EndPoly();
	
}


inline void COverlay::SmokedGlassBox(const SLong x,const SLong y,const SLong width,const SLong height,const ULong col, ULong alpha)
{
	g_lpLib3d->SetGlobal( TOGGLE_GLOBALALPHA, &alpha );
	g_lpLib3d->SetFontColour(col);
	LIGHTFLAG lf = LF_FONT;
	g_lpLib3d->SetObjectLighting( lf );

	Lib3DPoint *dp;
	SLong hx=physicalWidth>>1;
	SLong hy=physicalHeight>>1;
	R3DVALUE sx=1.f/R3DVALUE(hx);
	R3DVALUE sy=-1.f/R3DVALUE(hy);
	dp = g_lpLib3d->BeginPoly(UByte(0),4);
	dp[0].setPosition(
		R3DVALUE(x-hx)*sx,
 		R3DVALUE(y-hy)*sy,
		0.f
	);

	dp[1].setPosition(
		R3DVALUE(x+width-hx)*sx,
 		R3DVALUE(y-hy)*sy, 
		0.f
	);

	dp[2].setPosition(
		R3DVALUE(x+width-hx)*sx,
		R3DVALUE(y+height-hy)*sy,
		0.f
	);
	
	dp[3].setPosition(
		R3DVALUE(x-hx)*sx,
		R3DVALUE(y+height-hy)*sy,
		0.f
	);
	
	g_lpLib3d->EndPoly();

	g_lpLib3d->SetObjectLighting( lf );
	g_lpLib3d->SetGlobal( TOGGLE_GLOBALALPHA, alpha );

}

void	COverlay::ShapeCheat(char*	shpdebugline)
{
#ifndef NDEBUG
	strcpy(shpdebug,shpdebugline);
#endif
}
inline SLong COverlay::CharPixelWidth( const char theChar )
{
	return (!fIsWide)?7 :bigWidths[theChar-32]+1 ;
}

inline SLong		COverlay::StrPixelWidthPadded(const char*	theString)
{
	SLong pixelwidth;

	if ( !fIsWide )
	{
		pixelwidth = SLong(strlen( theString )*(8 ));
	} else 
	{
		const unsigned char*	str =(const unsigned char*)theString;
		unsigned char	c;
		pixelwidth=0;

		while ((c=*str++)!=0)
		{
 			pixelwidth+=bigWidths[c-32]+1 +1;
		}
	}

#if defined(BOB_LINUX)
	pixelwidth*=bob_txt_scale;
#endif
	return pixelwidth;
}

inline SLong		COverlay::StrPixelWidth(const char*	theString)
{
	SLong pixelwidth;

	if ( !fIsWide )
	{
		pixelwidth = SLong(strlen( theString )*(7 ));
	} else 
	{
		const char*	str = theString;
		char	c;
		pixelwidth=0;

		while ((c=*str++)!=0)
		{
 			pixelwidth+=bigWidths[c-32]+1 ;
		}
	}

#if defined(BOB_LINUX)
	pixelwidth*=bob_txt_scale;
#endif
	return pixelwidth;
}

void	COverlay::PrintCentered(float&	sx, float& sy, const char* theString, const ULong& theCol)
{
	PrintCentered(SWord(sx),SWord(sy),theString,theCol);
}

void	COverlay::PrintCentered(SWord	sx, SWord sy, const char* theString, const ULong& theCol)
{
	if (nameTableCnt < MaxNames)
	{
		int	stringwidth = StrPixelWidth(theString);

		NameTable[nameTableCnt].x = sx - (stringwidth>>1);
		NameTable[nameTableCnt].y = sy;
		NameTable[nameTableCnt].colour = theCol;
		strcpy(NameTable[nameTableCnt++].text,theString);
	}
}

void	COverlay::PrintAt(Coords3D&	pos, CString&	theString, const ULong& theCol)
{

	R3DVERTEX	avertex;
	D3DVALUE	sx,sy,sz,zscale;

	avertex.x = pos.X - pvp->World.X;
	avertex.y = pos.Y - pvp->World.Y;
	avertex.z = pos.Z - pvp->World.Z;

	g_lpLib3d->BodyToScreen(avertex,sx,sy,sz,&zscale);
	if (	(sx < R3DVALUE(physicalWidth))
		&&	(sx > 0.0)
		&&	(sy < R3DVALUE(physicalHeight))
		&&	(sy > 0.0)
		&&	(sz > 1.)						)
	{
		const char*		theText = (const char*)theString;
		
		PrintCentered(sx,sy,theText,theCol);
	}
}

void	COverlay::PrintAt(ItemPtr	theItem, CString&	theString, const ULong& theCol)
{
	Coords3D	pos;

	pos = theItem->World;

	if(theItem->Status.size >= MOBILESIZE)
	{
		MobileItemPtr 	mobitem = MobileItemPtr(theItem);
		SLong			dx,dy,dz;

		fastMath.FloatToInt(&dx,float(Float(mobitem->vel_x + Three_Dee.wind_x)*Three_Dee.fView_dt_frac));
		fastMath.FloatToInt(&dy,float(Float(mobitem->vel_y + Three_Dee.wind_y)*Three_Dee.fView_dt_frac));
		fastMath.FloatToInt(&dz,float(Float(mobitem->vel_z + Three_Dee.wind_z)*Three_Dee.fView_dt_frac));

		pos.X += dx;
		pos.Y += dy;
		pos.Z += dz;
	}

	PrintAt(pos,theString,theCol);
}

void	COverlay::PrintID(ItemPtr	theItem)
{
#ifndef	_NOTFORDEMO_
	if (
		(theItem != Persons2::PlayerSeenAC)			)
	{
		if (	!theItem->Status.deadtime
			&&	(theItem->Anim != NULL)		)
		{
			MinAnimData*	mad = (MinAnimData*)theItem->Anim;
			if (!mad->IsInvisible)
			{
				AirStrucPtr		ac = AirStrucPtr(theItem);
				CString			acID = "";
				PhraseBuffer	phrasebuff;
				PhraseTables	thePhrase;
				ULong			theCol;

				if (ac->uniqueID.commsmove && _DPlay.Implemented)
				{
					_Radio.ExpandMessage(phrasebuff,MESSAGE_STRUC(PHRASE_COMMSTARGET,MSG_HIPRIORITY,VOICE_PLAYER,ac,ac));

					switch (_DPlay.GameType)
					{
					case DPlay::DEATHMATCH:
						theCol = 0x0000FF00;
						break;

					case DPlay::TEAMPLAY:
					case DPlay::COMMSQUICKMISSION:
						switch (ac->classtype->planetext)
						{
						case PT_SPIT_A:
						case PT_SPIT_B:
						case PT_HURR_A:
						case PT_HURR_B:
							theCol = 0x0000FF00;
							break;

						case PT_ME109:
						case PT_ME110:
						case PT_JU87:
							theCol = 0x00FFFF;
							break;
						}
						break;
					}
					_MsgBuffer.PhraseToString(acID,phrasebuff);
				}
				else
				{
					if (ac->nationality == Persons2::PlayerSeenAC->nationality)
					{
						_Radio.ExpandCallsign(phrasebuff,ac,VOICE_PLAYER);
						_MsgBuffer.PhraseToString(acID,phrasebuff);
						theCol = 0x00FFFFFF;
					}
					else
					{
						char* str=LdStr(IDS_L_SPIT_A+ac->classtype->planetext);
						acID=str;
						delete []str;
						theCol = 0x00FF0000;
					}
				}


				PrintAt(ac,acID,theCol);
			}
		}
	}
#endif
}

bool	ScreenShot::SaveScreenShot(CLib3D* g_lpLib3d)
{
	struct BitMapWithMasks
	{
		BITMAPINFOHEADER header;
		ULong	extraspace[30];
	};

	BitMapWithMasks	bmi=
	{sizeof(BITMAPINFOHEADER),0,0,1,0,BI_RGB,0,100000,100000,0,0};
	int	headersize=g_lpLib3d->ScreenShot(&bmi.header,NULL);
	char* buffer=new char [((bmi.header.biWidth*bmi.header.biBitCount/8+3)&-4)*bmi.header.biHeight];
	if (buffer==NULL)
		return false;
	int	datasize=g_lpLib3d->ScreenShot(&bmi.header,buffer);
	bmi.header.biSizeImage=datasize;
	BITMAPFILEHEADER fileheader	={'MB',sizeof(BITMAPFILEHEADER)+headersize+datasize,0,0,sizeof(BITMAPFILEHEADER)+headersize};
	char dirname[80];
	char filename[]={'s','h','o','t','_','0'+(Save_Data.screenshotframe/100)%10,'0'+(Save_Data.screenshotframe/10)%10,'0'+(Save_Data.screenshotframe/1)%10,'.','b','m','p',0};
	Save_Data.screenshotframe++;
	BOStream bos(File_Man.NameNumberedFile(File_Man.fakefile(FIL_STILLS_START_DIR,filename),dirname));
	bos.write(UByteP(&fileheader),sizeof(fileheader));
	bos.write(UByteP(&bmi),headersize);
	bos.write(buffer,datasize);
	delete [] buffer;
	return true;
}

bool	ScreenShot::SaveVideoStream(CLib3D* g_lpLib3d)
{
	if (screenformat)
	{
		int datasize=((screenformat->biWidth*screenformat->biBitCount/8+3)&-4)*screenformat->biHeight;
		screenformat->biSizeImage=datasize;
	 	BITMAPFILEHEADER fileheader	={'MB',sizeof(BITMAPFILEHEADER)+headersize+datasize,0,0,sizeof(BITMAPFILEHEADER)+headersize};
		int i=currframe+1;
		do
		{
			if (framebuffer[i])
			{
 				char dirname[80];
				char filename[]={'s','h','o','t','_','0'+(Save_Data.screenshotframe/100)%10,'0'+(Save_Data.screenshotframe/10)%10,'0'+(Save_Data.screenshotframe/1)%10,'.','b','m','p','\0'};
				Save_Data.screenshotframe++;
				BOStream bos(File_Man.NameNumberedFile(File_Man.fakefile(FIL_STILLS_START_DIR,filename),dirname));
				bos.write(UByteP(&fileheader),sizeof(fileheader));
				bos.write(UByteP(screenformat),headersize);
				bos.write(framebuffer[i],datasize);
			}
			if (++i==maxframe)	i=0;
		}while (i!=currframe+1);
		return true;
	}
	else
		return SaveScreenShot(g_lpLib3d);
}

#if SCREENSHOT_MODE == SCREENSHOT_STILLS
CON	ScreenShot::ScreenShot()
{
		angledelta=pixeldelta=currpixeloffset=0;
	framebuffer=NULL;currframe=maxframe=0;screenformat=NULL;minframetime=maxfametime=0;
}
#endif

#if SCREENSHOT_MODE == SCREENSHOT_VIDEO
CON	ScreenShot::ScreenShot()
{
	angledelta=pixeldelta=currpixeloffset=0;
	framebuffer=NULL;maxframe=50;currframe=0;screenformat=NULL;minframetime=maxfametime=80;
}
#endif

#if SCREENSHOT_MODE == SCREENSHOT_PANORAMIC
CON	ScreenShot::ScreenShot()
{
	angledelta=-10;
	pixeldelta=1;
	currpixeloffset=0;
	framebuffer=NULL;maxframe=50;currframe=0;screenformat=NULL;
	minframetime=maxfametime=0;
}
#endif

bool	ScreenShot::VideoShot(CLib3D* g_lpLib3d)
{
	if (maxframe)
	{
		if (!framebuffer)
		{
			framebuffer=new UByte*[maxframe];
			for (int i=0;i<maxframe;i++)
				framebuffer[i]=0;
		}
		if (screenformat==NULL)
		{
			struct BitMapWithMasks
			{
				BITMAPINFOHEADER header;
				ULong	extraspace[30];
			};

			static BitMapWithMasks	bmi=
			{sizeof(BITMAPINFOHEADER),0,0,1,0,BI_RGB,0,100000,100000,0,0};
			screenformat=&bmi.header;
			headersize=g_lpLib3d->ScreenShot(screenformat,NULL);
		}
		if (framebuffer[currframe]==NULL)
			framebuffer[currframe]=new UByte[((screenformat->biWidth*screenformat->biBitCount/8+3)&-4)*screenformat->biHeight];


	int	oldwid=screenformat->biWidth;
	if (pixeldelta)
	{
		screenformat->biWidth=pixeldelta;
	}
	g_lpLib3d->ScreenShot(screenformat,framebuffer[currframe]+currpixeloffset*screenformat->biBitCount/8);
		
	currpixeloffset+=pixeldelta;
	if (pixeldelta==0 || currpixeloffset>=oldwid)
	{
		currframe++;
		currpixeloffset=0;
	}

	screenformat->biWidth=oldwid;



		if (currframe==maxframe)
			currframe=0;
		return true;
	}
	else
		return false;

}

void	COverlay::SetUp3DUIMouse()
{
	if (!MouseSet)
	{
		MouseSet=true;
		MouseRestore=true;
	}
}

void	COverlay::RestoreMouse()
{
	if (MouseRestore)
	{
	}
}

void	COverlay::AddPeripheralBlob(const float	sx, const float sy, bool	nat)
{
	if (pBlobCnt < 32)
	{
		pBlob[pBlobCnt].sx = sx;
		if (!pBlob[pBlobCnt].sx)	pBlob[pBlobCnt].sx = 1;

		pBlob[pBlobCnt].sy = sy;
		if (!pBlob[pBlobCnt].sy)	pBlob[pBlobCnt].sy = 1;

		pBlob[pBlobCnt++].nat = nat;
	}
}

void	COverlay::DrawPeripheralBlobs()
{
	SWord xc[2],yc[2];
	SWord	blob_x, blob_y;
	UWord cf;
	SWord	halfWidth = OverLay.physicalWidth>>1;
	SWord	halfHeight = OverLay.physicalHeight>>1;

	xc[0]=1;
	xc[1]=OverLay.physicalWidth-1;
	yc[0]=1;
	yc[1]=OverLay.physicalHeight-1;

	for (int index = 0; index < pBlobCnt; index++)
	{
		cf=MapClipFlags(pBlob[index].sx,pBlob[index].sy,xc,yc);
		ClipPoint(pBlob[index].sx,pBlob[index].sy,cf,xc,yc);

		blob_x = pBlob[index].sx;
		blob_y = pBlob[index].sy;

		if (blob_x > halfWidth)	blob_x -= 20;
		if (blob_y > halfHeight)	blob_y -= 20;

		if (pBlob[index].nat)
			DrawPoly(MAPCHAPNO,blob_x,blob_y,20,20,16,33,15,14);
		else
			DrawPoly(MAPCHAPNO,blob_x,blob_y,20,20,16,1,15,14);
	}

	pBlobCnt = 0;
}

#ifndef	NDEBUG
void	COverlay::Diagnostic(char*	dstr)
{
	strcpy(diagnosticstring,dstr);
}
#endif

void	COverlay::SetInteractiveMode()
{
	disableInteractiveMouse = false;

	if (pCurScr!=pNewScr)
	{
		if (pNewScr)
			disableInteractiveMouse = true;
	}
	else if (pCurScr)
	{
		disableInteractiveMouse = true;
	}
}

void	COverlay::DrawPoly(const int theMap, const SWord& xpos, const SWord& ypos,
							const SWord& width, const SWord& height,
							const SWord& ix0, const SWord& iy0,
							const SWord& iwidth, const SWord& iheight	)
{
	ImageMapDesc* pmap=Image_Map.GetImageMapPtr(ImageMapNumber(theMap));

	g_lpLib3d->SetFontColour(0xFFFFFFFF);

 	Lib3DPoint dp[4];
 
	dp[0].setPosition( xpos, ypos, 0.f );
	dp[0].setIMapCoords( ix0, iy0 );
	dp[1].setPosition( xpos+width, ypos, 0.f );
	dp[1].setIMapCoords( ix0+iwidth, iy0 );
	dp[2].setPosition( xpos+width, ypos+height, 0.f );
	dp[2].setIMapCoords( ix0+iwidth, iy0+iheight );
	dp[3].setPosition( xpos, ypos+height, 0.f );
	dp[3].setIMapCoords( ix0, iy0+iheight );

	PutC(pmap,dp);
}

void	COverlay::PreLoadImageMaps()
{
	Image_Map.AddImageMapToGlbList(UWord(SPLUME1NO));
	Image_Map.AddImageMapToGlbList(UWord(SPLUME2NO));
	Image_Map.AddImageMapToGlbList(UWord(SPLUME3NO));
	Image_Map.AddImageMapToGlbList(UWord(SPLUME4NO));
	Image_Map.AddImageMapToGlbList(UWord(PLUME2NO));
	Image_Map.AddImageMapToGlbList(UWord(PLUME3NO));
}

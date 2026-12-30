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

#pragma link "TPaintWl"
  
#include <dos.h>
#include <direct.h>
#define F_SOUNDS
#include	"DOSDEFS.H"
#include "direct.h"
#include	"stdio.h"
#include "BSTREAM.H"
#include	"sysdefs.h"
#include	<INTABLE.H>
#include "MISSCOND.H"
#include	"UNIQUEID.H"
#include "WAYPOINT.H"
#include "MISSTEXT.H"
#include "STATIC.H"
#include <vcl/vcl.h>
#include	<vcl/clipbrd.hpp>
#include	"LOADSAVE.H"
#pragma hdrstop
#include "FILES.G"
#include "BFFORM.H"
#include "SGROUPS.H"
#include	"NAMELIST.H"

#include	"SHAPENUM.G"

#include "ABOUT.H"

#include "ACITEM.H"
#include "GRNDGRP.H"

#include "STRINGS.H"
#include "GLOBALS.H"
#include "PLAYER.H"
#include "AFSELECT.H"
#include "SELTARG.H"
#include "MISSOBJ.H"

#include	"FILEMAN.H"
#include	"MYMATH.H"
 #include "BFENUM.H"
#include "READENUM.H"

#pragma resource "*.dfm"

#include	"MYANGLES.H"
#include	"MAKEBF.H"
#include	"BFNUMBER.H"
#include	"PERSONS2.H"

#include "MEMAIN.H"

#include	"MYTIME.H"

#include	"READENUM.H"
#include "CURRSHP.H"
#include "INFO.H"
#include "FLYINIT.H"
#include "SQINFO.H"
#include "ITEMCNT.H"

FormPosnInfo	formposninfo [] =
{
	{POSN_OPPOSITE,0,0},
	{POSN_OPPOSITE,0,0},
	{POSN_OPPOSITE,0,0},
	{POSN_CENTER,0,0},
	{POSN_CENTER,0,0},
};

   StaticBand   staticbands []=
   {
		{false, PilotedAcBAND		,	WayPointBAND				},
		{false, WayPointBAND		,	MissileBAND			},
		{false, MissileBAND			,	LandscapeBAND		},
		{false, LandscapeBAND		,	SagBAND			},
		{false, SagBAND				,	RealAcBAND			},
		{false, RealAcBAND			,	BritAAASiteBAND		},
		{false, BritAAASiteBAND		,	GermAAASiteBAND		},
		{false, GermAAASiteBAND		,	BritAAALargeBAND	},
		{false, BritAAALargeBAND	,	CivilianBAND		},
		{false, CivilianBAND		,	BritBridgeBAND		},
		{false, BritBridgeBAND		,	BritHistoricBAND	},
		{false, BritHistoricBAND	,	GermMobileBAND		},
		{false,	GermMobileBAND		,	BritMobileBAND		},
		{false, BritMobileBAND		,  	NeutMiscBAND		},
		{false, NeutMiscBAND		,	BritBoatBAND		},
		{false, BritBoatBAND		,  	GermBoatBAND		},
		{false, GermBoatBAND		,	PowerStationBAND	},
        {false,	PowerStationBAND	,	OilRefineryBAND		},
		{false, OilRefineryBAND		,	IndustryBAND		},
		{false, IndustryBAND		,	AircraftFactoryBAND},
		{false, AircraftFactoryBAND	,	DocksBAND				},
		{false, DocksBAND			,	PortBAND			},
		{false, PortBAND			,	NavalBaseBAND		},
		{false, NavalBaseBAND		,	CityBAND 			},
		{false, CityBAND 			,	TownBAND			},
		{false, TownBAND			,	VillageBAND			},
		{false, VillageBAND			,	RAF_FighterAFBAND	},
		{false, RAF_FighterAFBAND	,	RAF_BomberAFBAND	},
		{false, RAF_BomberAFBAND	,	RAF_CoastalAFBAND	},
		{false, RAF_CoastalAFBAND	,	CLRadarBAND			},
		{false, CLRadarBAND			,	CHRadarBAND			},
		{false, CHRadarBAND			,	LUF_FighterLF2BAND	},
		{false, LUF_FighterLF2BAND	,	LUF_FighterLF3BAND	},
		{false, LUF_FighterLF3BAND	,	LUF_BomberLF2BAND	},
		{false, LUF_BomberLF2BAND	,	LUF_BomberLF3BAND	},
		{false, LUF_BomberLF3BAND	,	TaxiBAND			},
		{false, TaxiBAND			,	SectorOpsBAND		},
		{false, SectorOpsBAND		,	AfHangarBAND		},
		{false, AfHangarBAND		,	AfStaffBAND			},
		{false, AfStaffBAND			,	AfStoresBAND		},
		{false, AfStoresBAND		,	AfFieldBAND			},
		{false, AfFieldBAND			,	AfNoScoreBAND		},
		{false, AfNoScoreBAND		,	EventBAND			},
		{false, EventBAND			,	RunwaySBAND			},
		{false, RunwaySBAND			,	RunwayEBAND			},
		{false, RunwayEBAND			,	NextBAND			},
		{false, NextBAND			,	LastBAND			},
		{false, LastBAND			,	IllegalBAND		}
   };

extern	const int	MaxBANDNum;
const int MaxBANDNum=sizeof(staticbands)/sizeof(StaticBand);
TMissionEditor *MissionEditor;
TPaintBox* PaintGrid[16][16];
static const int 	STAFF=998,TRAIN3=997,TRAIN4=996,
                    TROOPS=995,WOOD=994,FARMYRD=993,VILLAGE=992,DEADTOWN=991,
                    FLAKBRIT=978,FLAKGERM=989,BTHBRIT=977,BTHGERM=987,
                    BBALL=986,GBALL=985,BTANK=984,GTANK=983,DHOUS1=982,
                    TRAIN1=981,TRAIN2=980,WINCH=979

                    ;
static const int	SOMMEREGION=0;
static const int	MAY1st1917=0;

bool __fastcall TMissionEditor::PaletteChanged(bool Foreground)
{
		return TForm::PaletteChanged(Foreground);
}

__fastcall TMissionEditor::TMissionEditor(TComponent* Owner)
	: TForm(Owner),
		BARCON(VS,ScrollBox),BARCON(HS,ScrollBox)
{
	Application->OnActivate=FormActivate;
	Application->OnDeactivate=FormDeactivate;
	Application->OnIdle=IdleTime;
	Font->Color = clWindow;
	Font->Color = clWindowText;
	canmodifymainworld=FALSE;


	MapImageList = new TCustomImageList( 18,18);
	MapImageList->FileLoad(rtBitmap,FILEMAN.namenumberedfile(FIL_BUTTONSET),(TColor)0xff00ff);
	FILEMAN.fakefile(FIL_USERMISSION1,"");

	IEnumStuff.readenums();
}
void __fastcall TMissionEditor::FormCreate(TObject *)
{
	InitPaintGrid();

	char buff[50];

Application->OnHint = &OnHint;
currmission = 0;

zoom = 200;
oldzoom = 200;
currtransient = T_AIRCRAFT;
CurrNationality = ALLIES;
WorldFile = FIL_NULL;

ZoomLabel2->Caption=
 ZoomLabel->Caption =  "100%";

 Configure_Units = METRIC;
 findingstatic = NULL;

	currobj=UID_Null;
	currwp=UID_Null;
	playerobj=UID_Null;

InitCampaign();

for (UWord i = 0; i < MAXLOADEDBFIELDS;i++)
{
	strcpy(MissionEditor->loadedbfs[i].fname,"");
	strcpy(	MissionEditor->loadedbfs[i].name,"");
	strcpy(	MissionEditor->loadedbfs[i].newstext,"");
	MissionEditor->loadedbfs[i].family = 0;
	MissionEditor->loadedbfs[i].fnum = 0;
	MissionEditor->loadedbfs[i].viewable = false;
	MissionEditor->loadedbfs[i].movable = false;
	MissionEditor->loadedbfs[i].deletable = false;
	MissionEditor->loadedbfs[i].newlynamed = false;
	MissionEditor->loadedbfs[i].changed = false;
}
for (UWord i = 0; i < MAXLOADEDSUPERGROUPS;i++)
{
	MissionEditor->loadedsupergroup[i].uid = AbsolutingSepID;
	MissionEditor->loadedsupergroup[i].viewable = true;
	MissionEditor->loadedsupergroup[i].movable = false;
	MissionEditor->loadedsupergroup[i].deletable = false;
	MissionEditor->loadedsupergroup[i].newlynamed = false;
	MissionEditor->loadedsupergroup[i].changed = false;
}

Persons2::InitTables();
InitMission();
bfieldbeingfilled = 0;
supergroupbeingfilled = 0;
loadedsupergroup[supergroupbeingfilled].uid = UID_Null;
loadedsupergroup[supergroupbeingfilled].viewable = true;
MissionEditor->loadedbfs[0].fnum=FIL_1_MAINWLD;
	MissionEditor->loadedbfs[0].changed=false;
	MissionEditor->loadedbfs[0].viewable=
		MissionEditor->loadedbfs[0].movable=
			MissionEditor->loadedbfs[0].deletable=true;
	strcpy(MissionEditor->loadedbfs[0].fname,"mainwld");
	strcpy(MissionEditor->loadedbfs[0].name,"Main World");
	BfieldForm->LoadBf(0,MissionEditor->loadedbfs[0].fnum,MissionEditor->loadedbfs[0].fname);


StatusBar->Panels->Items[3]->Text = MissionEditor->loadedbfs[bfieldbeingfilled].name;

LoadString(HInstance,TEXT_MISSION,buff,sizeof(buff));
MissionEditor->SetCaption("",buff);


		staticbands [SagBANDNum].visible = true;
		staticbands [RealAcBANDNum].visible = true;
		staticbands [WayPointBANDNum].visible = true;

ShowWPvel = true;
ScaleX = 100;
ScaleY = 100;
Initialising = false;
SwapGroup = 0;
WithGroup = 0;

InMenu = false;
Editting = NOTEDITTING;
displayworldtemplateitems = true;

SetSpeedButtonTags();

zoomiconsize=ZoomWorldIconSize();



}
__fastcall	TMissionEditor::~TMissionEditor()
{
	ExitPaintGrid();

}
void __fastcall TMissionEditor::About3Click(TObject *)
{
	AboutBox->ShowModal();	
}
void __fastcall TMissionEditor::MissionTextClick(TObject *)
{
		MissionTextDlg->OpenForm();
}

void	__fastcall TMissionEditor::DrawWpIcon(UniqueID	wpUID,SWord currwpnum)
{
	int x,z;                 info_waypoint* W=*Persons2::ConvertPtrUID(wpUID);
	x=W->World.X;
	z=W->World.Z;
	ScreenPosition(x,z);
	int act=W->wpact.Evaluate();
	if ((int)currwp==(int)wpUID)
		if (W->events)
			CurrCanvas->Draw(MapImageList,x-ICONW/2, z-ICONW/2, Eventbmp);
		else if (act==(IDS_TEXT_FLYWPBALLOONBUSTNO-IDS_TEXT_FLYWPACNOACTIONNO))
			CurrCanvas->Draw(MapImageList,x-ICONW/2, z-ICONW/2, aattackbmp);
		else if (	(act==(IDS_TEXT_FLYWPBOMBNO - IDS_TEXT_FLYWPACNOACTIONNO))
				  ||	(act==(IDS_TEXT_FLYWPDIVEBOMBSTRAFFENO - IDS_TEXT_FLYWPACNOACTIONNO))
				  ||	(act==(IDS_TEXT_FLYWPSTRAFFENO - IDS_TEXT_FLYWPACNOACTIONNO))
				)  
			CurrCanvas->Draw(MapImageList,x-ICONW/2, z-ICONW/2, gattackbmp);
		else
			CurrCanvas->Draw(MapImageList,x-ICONW/2, z-ICONW/2, hi_wpbmp);
	else
		if (W->events)
			CurrCanvas->Draw(MapImageList,x-ICONW/2, z-ICONW/2, hi_Eventbmp);
		else if (act==(IDS_TEXT_FLYWPBALLOONBUSTNO-IDS_TEXT_FLYWPACNOACTIONNO))
			CurrCanvas->Draw(MapImageList,x-ICONW/2, z-ICONW/2, hi_aatckbmp);
		else if (	(act==(IDS_TEXT_FLYWPBOMBNO - IDS_TEXT_FLYWPACNOACTIONNO))
				  ||	(act==(IDS_TEXT_FLYWPDIVEBOMBSTRAFFENO - IDS_TEXT_FLYWPACNOACTIONNO))
				  ||	(act==(IDS_TEXT_FLYWPSTRAFFENO - IDS_TEXT_FLYWPACNOACTIONNO))
				 )	

		
			CurrCanvas->Draw(MapImageList,x-ICONW/2, z-ICONW/2, hi_gatckbmp);
		else
			CurrCanvas->Draw(MapImageList,x-ICONW/2, z-ICONW/2, wpbmp);

	int X = x-ICONW/4;
	int Z = z-ICONW/2 + 1;
	CurrCanvas->CopyMode(cmSrcCopy);
	CurrCanvas->TextOut(X,Z,IntToStr(currwpnum));
}
void	__fastcall TMissionEditor::DrawLoBorder(int X,int Y)
{
   CurrCanvas->Pen(psSolid,(Graphics::TColor)0xeeeeee,1);
   CurrCanvas->MoveTo(X,Y+ICONW);
   CurrCanvas->LineTo(X,Y);
   CurrCanvas->LineTo(X+ICONW,Y);
   CurrCanvas->Pen(psSolid,(Graphics::TColor)0x444444,1);
   CurrCanvas->LineTo(X+ICONW,Y+ICONW);
   CurrCanvas->LineTo(X,Y+ICONW);
   CurrCanvas->Pen(psSolid,(Graphics::TColor)0x444444,2);
}
void	__fastcall TMissionEditor::DrawHiBorder(int X,int Y)
{
   CurrCanvas->Pen(psSolid,(Graphics::TColor)0xdddddd,1);
   CurrCanvas->MoveTo(X,Y+ICONW);
   CurrCanvas->LineTo(X,Y);
   CurrCanvas->LineTo(X+ICONW,Y);
   CurrCanvas->Pen(psSolid,(Graphics::TColor)0x444444,1);
   CurrCanvas->LineTo(X+ICONW,Y+ICONW);
   CurrCanvas->LineTo(X,Y+ICONW);
   CurrCanvas->Pen(psSolid,(Graphics::TColor)0x444444,2);
}

void __fastcall TMissionEditor::DrawMobileIcon(UniqueID uid,SLong x, SLong z,ShapeNum	shape)
{
	info_grndgrp*	G=*Persons2::ConvertPtrUID(uid);
	UniqueID	uw=G->wpref;
	CurrCanvas->MoveTo(x,z);
	if (uw)
	if ((int)uid==(int)currobj || staticbands[WayPointBANDNum].visible)
	{
		int	x,z;
		while  ((int)uw!=(int)UID_Null)
		{
			info_waypoint*	W=*Persons2::ConvertPtrUID(uw);
			x=W->World.X;
			z=W->World.Z;
			ScreenPosition(x,z);
		if ((int)uid == (int)currobj)
			CurrCanvas->Pen((Graphics::TColor)0xffffff);
        else
			CurrCanvas->Pen((Graphics::TColor)0x444444);

			CurrCanvas->LineTo(x, z);
			uw = W->nextwp;
		}
		uw=G->wpref;
		int currwpnum=1;
		while  ((int)uw!=(int)UID_Null)
		{
			DrawWpIcon(uw,currwpnum);
			info_waypoint*	W=*Persons2::ConvertPtrUID(uw);
			uw = W->nextwp;
			currwpnum++;
		}

	}
}
#define ZOOMMAXMAP 700
#define ZOOMMAXABS 40000

INTABLE(ITEM_SIZE);

void __fastcall TMissionEditor::DrawStatics()
{
	info_itemS*		curritem;
	int			mapx,mapy;
	UniqueID       currUID;

	CurrCanvas->Font(clWhite);
	bool drawncurr=false;

	for(SWord i = 0; i < (int)MaxBANDNum;i++)
	{
		if (i!=WayPointBANDNum)
		{
			for(currUID = UniqueID(staticbands [i].startband);
				(((int)currUID) < ((int)staticbands [i].endband));
				currUID=(UniqueID)((int)currUID+1)
				)
			{
				curritem=*Persons2::ConvertPtrUID(currUID);
				if 	(curritem!=NULL)
				{
					if ((int)currUID==(int)currobj)
						drawncurr=true;
					mapx=curritem->World.X;
					mapy=curritem->World.Z;
					ScreenPosition(mapx,mapy);

					info_base* J=*Persons2::ConvertPtrUID(currUID);
					if (		(MissionEditor->loadedbfs[J->bfieldindex].viewable)
							&&  (SuperGroupViewable(currUID))
						)

					{
						if (	(	((int)staticbands [i].startband == (int)CityBAND)
								||	((int)staticbands [i].startband == (int)TownBAND)
                                ||	((int)staticbands [i].startband == (int)VillageBAND)
                        		)
							&& (	staticbands [i].visible ||	(int)currUID==(int)currobj	)
						   )
							DrawSettlement(currUID,mapx + ICONW/2, mapy - ICONW/2);
						if (curritem->Status.size>=MOBILESIZE)
						{
							DrawMobileIcon(currUID,mapx, mapy,(ShapeNum)curritem->shape.Evaluate(2));
							if (	(staticbands [i].visible && i!=WayPointBANDNum)
								||	(int)currUID==(int)currobj
								)
								DrawStaticIcon(currUID,mapx - ICONW/2,mapy - ICONW/2,(ShapeNum)curritem->shape.Evaluate(2));

						}
						else
							if (	(staticbands [i].visible && i!=WayPointBANDNum)
								||	(int)currUID==(int)currobj
								)
							DrawStaticIcon(currUID,mapx - ICONW/2, mapy - ICONW/2,(ShapeNum)curritem->shape.Evaluate(2));
					}
				}

			}
		}
	}
	for(SWord i = 0; i < (int)MaxBANDNum;i++)
	{
		if (staticbands [i].visible && i!=WayPointBANDNum)
		{
			for(currUID = UniqueID(staticbands [i].startband);
				(((int)currUID) < ((int)staticbands [i].endband));
				currUID=(UniqueID)((int)currUID+1)
				)
			{
				curritem=*Persons2::ConvertPtrUID(currUID);
				if 	(curritem!=NULL)
				{
					if ((int)currUID==(int)currobj)
						drawncurr=true;
					mapx=curritem->World.X;
					mapy=curritem->World.Z;
					ScreenPosition(mapx,mapy);

					info_base* J=*Persons2::ConvertPtrUID(currUID);

					if (	(MissionEditor->loadedbfs[J->bfieldindex].viewable)
						&&  (SuperGroupViewable(currUID))
						)

					{
						if	(TodaysTarget(currUID))
							DrawTarget(currUID,mapx, mapy);
					}
				}

			}
		}
	}
	




	
	
	if (!drawncurr && currobj)
	{
		currUID=currobj;
		curritem=*Persons2::ConvertPtrUID(currUID);
		mapx=curritem->World.X;
		mapy=curritem->World.Z;
		ScreenPosition(mapx,mapy);
		if (curritem->Status.size>=MOBILESIZE)
		{
			DrawMobileIcon(currUID,mapx, mapy,(ShapeNum)curritem->shape.Evaluate(2));
			DrawStaticIcon(currUID,mapx - ICONW/2,mapy - ICONW/2,(ShapeNum)curritem->shape.Evaluate(2));
		}	
		else
			DrawStaticIcon(currUID,mapx - ICONW/2, mapy - ICONW/2,(ShapeNum)curritem->shape.Evaluate(2));
	}
}
void __fastcall TMissionEditor::SetScrollBars()
{

}
void __fastcall TMissionEditor::CentreSetScrollBars(int X,int Y)
{

}

void __fastcall TMissionEditor::DrawScale()
{

   int x = ScaleX;
   int y = ScaleY;


   CurrCanvas->Pen(psSolid,(TColor) 0x00ffff,2);
	CurrCanvas->MoveTo(x,y);
	CurrCanvas->LineTo(x + 98 * zoom/ZOOMINITIAL , y );
	CurrCanvas->MoveTo(x,y + 6);
	CurrCanvas->LineTo(x , y - 6);

	CurrCanvas->MoveTo(x + 98 * zoom/ZOOMINITIAL,y + 6);
	CurrCanvas->LineTo(x + 98 * zoom/ZOOMINITIAL , y - 6);

	if (zoom >= 600)
	{
		CurrCanvas->MoveTo(x + 12 * zoom/ZOOMINITIAL,y + 6);
		CurrCanvas->LineTo(x + 12 * zoom/ZOOMINITIAL , y - 6);
		CurrCanvas->MoveTo(x + 24 * zoom/ZOOMINITIAL,y + 6);
		CurrCanvas->LineTo(x + 24 * zoom/ZOOMINITIAL , y - 6);
		CurrCanvas->MoveTo(x + 37 * zoom/ZOOMINITIAL,y + 6);
		CurrCanvas->LineTo(x + 37 * zoom/ZOOMINITIAL , y - 6);
		CurrCanvas->MoveTo(x + 49 * zoom/ZOOMINITIAL,y + 6);
		CurrCanvas->LineTo(x + 49 * zoom/ZOOMINITIAL , y - 6);
		CurrCanvas->MoveTo(x + 61 * zoom/ZOOMINITIAL,y + 6);
		CurrCanvas->LineTo(x + 61 * zoom/ZOOMINITIAL , y - 6);
		CurrCanvas->MoveTo(x + 73 * zoom/ZOOMINITIAL,y + 6);
		CurrCanvas->LineTo(x + 73 * zoom/ZOOMINITIAL , y - 6);
		CurrCanvas->MoveTo(x + 86 * zoom/ZOOMINITIAL,y + 6);
		CurrCanvas->LineTo(x + 86 * zoom/ZOOMINITIAL , y - 6);
	}

	CurrCanvas->Font((TColor)0x00ffff);
	char			buff[50];
	LoadString(HInstance,TEXT_SCALE,buff,sizeof(buff));
	CurrCanvas->TextOut(x+ 49 * zoom/ZOOMINITIAL -38,y -16,buff);
	CurrCanvas->Font((TColor)0x0);
}

void __fastcall TMissionEditor::CampaignParametersClick(TObject *)
{
}
void __fastcall TMissionEditor::CampaignEditClick(TObject *)
{
}
void __fastcall TMissionEditor::DeleteWorld()
{
	for (int uid=0;uid<(int)IllegalBAND;uid++)
	{
		delete &Persons2::ConvertPtrUID(UniqueID(uid));
		Persons2::delUID(uid);
	}
	currwp=
		currobj=UID_Null;
}
 void __fastcall TMissionEditor::NewLoadedBf(AnsiString name)
{
 UWord	i= 0;
 while ( 	( i < MAXLOADEDBFIELDS)
		&&	(MissionEditor->loadedbfs[i].fnum != 0)
		)
		i++;
 bfieldbeingfilled = i;
 MissionEditor->loadedbfs[bfieldbeingfilled].fnum = -1;
 MissionEditor->loadedbfs[bfieldbeingfilled].viewable = true;
 strcpy(MissionEditor->loadedbfs[bfieldbeingfilled].name,name.c_str());
StatusBar->Panels->Items[3]->Text = MissionEditor->loadedbfs[bfieldbeingfilled].name;
}
 void __fastcall TMissionEditor::SuperGroupStatusBar(UniqueID uid)
{
	char buff[100];
	if ((int)uid == (int)UID_Null)
		strcpy(buff,"None");
	else
		strcpy(buff,GetList(ENUM_UIDtitle).Translate(uid));
	StatusBar->Panels->Items[4]->Text = buff;
}
void __fastcall TMissionEditor::NewSuperGroup(UniqueID uid)
{
UWord	i= 0;
while ( 	( i < MAXLOADEDSUPERGROUPS)
		&&	(MissionEditor->loadedsupergroup[i].uid != AbsolutingSepID)
		)
		i++;
 supergroupbeingfilled = i;
 MissionEditor->loadedsupergroup[supergroupbeingfilled].uid = uid;
 SuperGroupStatusBar(uid);
 MissionEditor->loadedsupergroup[supergroupbeingfilled].viewable = true;

}

 void __fastcall TMissionEditor::InitMission()
 {

	SetMaxMobCnt();
 }

 void __fastcall TMissionEditor::SetSpeedButtonTags()
 {
   SB_A_AAA->Tag = HUT;
   SB_CP_AAA->Tag = HUT;
   SB_A_Battery->Tag =HUT;
   SB_CP_Battery->Tag =HUT;
   SB_A_Balloon->Tag =HUT;
   SB_CP_Balloon->Tag =HUT;
   SB_A_Troops->Tag =HUT;
   SB_CP_Troops->Tag =HUT;
   SB_A_Tank->Tag = HUT;
   SB_CP_Tank->Tag = HUT;
   SB_A_Train->Tag =HUT;
   SB_CP_Train->Tag =HUT;
   SB_A_Truck->Tag =HUT;
   SB_CP_Truck->Tag =HUT;
   SB_Group->Tag = HUT;
   SB_Single->Tag = HUT;
 }

 void __fastcall TMissionEditor::OnHint(TObject* Sender)
 {
	StatusBar->Panels->Items[2]->Text = Application->Hint;
 }

void __fastcall TMissionEditor::FindWorldTemplateFiles(int Region)
{

}

bool	__fastcall TMissionEditor::SuperGroupViewable(UniqueID currUID)
{
	info_base* i=*Persons2::ConvertPtrUID(currUID);
	bool	viewable = false;
	char*	tmp =  GetList(ENUM_UIDtitle).Translate(currUID);

	if (SB_SuperGroupFilter->Down == true)
	{
		if (	((int)i->SGT == (int)UID_Null)
			&&	(tmp != NULL)
			)
			viewable = true;

	}else
	{
		viewable = true;
	}
	if ((viewable) && (loadedsupergroup[0].viewable == false))
	{
		viewable = false;
		UWord j = 1;
	   while ( 	( j < MAXLOADEDSUPERGROUPS)
			)
	   {
			if (MissionEditor->loadedsupergroup[j].uid != AbsolutingSepID)
			{
				if (loadedsupergroup[j].viewable)
				{
					if (	((int)MissionEditor->loadedsupergroup[j].uid == (int)currUID)
						||	((int)i->SGT == (int)MissionEditor->loadedsupergroup[j].uid)
						)
							viewable = true;
				 }

			}
		   j++;
	   }
	}




	return (viewable);
}
void	__fastcall TMissionEditor::ShowItemDialog(int X, int Y)
{
		info_base* i=*Persons2::ConvertPtrUID(currobj);
		WayPointForm->Close();

		if (	(MissionEditor->loadedbfs[i->bfieldindex].viewable)
			)

		{
			switch(i->Status.size)
			{
			case	AIRSTRUCSIZE:
				AcItemForm->OpenAcItem(X,Y);
			break;
			case	MOBILESIZE:
				GroundGroupForm->OpenGroundGroupMobile(X,Y);
			break;
			case    ITEMSIZE:
			{
				UniqueIDBand	uidband;
				uidband = Persons2::getbandfromUID(currobj);
				if	(	((int)uidband == (int)BritBoatBAND)
					||  ((int)uidband == (int)GermBoatBAND)
					||  ((int)uidband == (int)BritMobileBAND)
					||  ((int)uidband == (int)GermMobileBAND)
					)
				{
					GroundGroupForm->OpenGroundGroupMobile(X,Y);
				}else
				{
				info_itemS* j=*i;
						GroundGroupForm->OpenGroundGroupStatic(X,Y);
				}
				break;
			}
			}
		}

}


UniqueID __fastcall TMissionEditor::MakeDefaultAirRoute(int X,int Z)
{
	info_waypoint*	W=new info_waypoint;
	W->bfieldindex=bfieldbeingfilled;
	W->SGT = loadedsupergroup[supergroupbeingfilled].uid;
	MissionEditor->currwp=UID_Null;

	W->position.MakeAbsWorldPos();


	if (W->position[0].Evaluate()!=ENABLE_COMPLEX_VAL)
		W->position[0]=ENABLE_COMPLEX_VAL;
	W->position[0][0]=0;
	W->position[0][1]=100000;
	W->position[0][2]=0;
	W->position.EvalW(W->World);
	if (currhomebase)
	{
		W->target = currhomebase;
		Coords3D& c=Persons2::ConvertPtrUID(W->target)->World;
		W->World.X+=c.X+zoomiconsize;
		W->World.Z+=c.Z-zoomiconsize;
	}
	W->wpact = IDS_TEXT_FLYWPALANDINGNO - IDS_TEXT_FLYWPACNOACTIONNO;
	W->range = 200000;
	UniqueID u;
	W->uniqueID.count=
		u=Persons2::assignuid(WayPointBAND);
	IncWayPointandCheck();
	Persons2::tabulateUID(W);
	return (u);
}



UniqueID __fastcall TMissionEditor::MakeDefaultRoute(int X,int Z)
{
	X+=50;Z+=50;
	info_waypoint*	I=new info_waypoint;
	I->bfieldindex=bfieldbeingfilled;
	I->SGT = loadedsupergroup[supergroupbeingfilled].uid;
	MissionEditor->currwp=UID_Null;

	I->position.MakeAbsWorldPos();

					X = MulScaleFactor(X);
					X = X + MapOriginX;

					Z = MulScaleFactor(Z);
					Z = MapOriginY - Z;


	I->position[0][0]=X;
	I->position[0][2]=Z;

	I->position.EvalW(I->World);

	UniqueID u;
	I->uniqueID.count=
		u=Persons2::assignuid(WayPointBAND);
	I->wpact = GetList(ENUM_Action).Translate("wpstopno");
	IncWayPointandCheck();

	Persons2::tabulateUID(I);
	return (u);
}

void __fastcall TMissionEditor::SetTransItem(UniqueID	transitem)
{
		currobj = transitem;
}
UniqueID	__fastcall TMissionEditor::TopInitStatic(int X,int Y,int Z,UniqueIDBand au,UniqueIDBand cu,ShapeNum as,ShapeNum cs)
{
	if ((int)CurrNationality == (int) ALLIES)
	{
		cu = au;
		cs = as;
	}
	UniqueID uid = Persons2::findavailuid(cu);
	if ((int)uid == (int)UID_Null)
	{
		MessageBeep(MB_ICONEXCLAMATION);	
		DisableWPUsageifnecessary();
	   return UID_Null;
	}
	else
	{
		currobj=InitStatic(X,Y,Z,cu,cs,uid);
		DisableWPUsageifnecessary();
  		return	currobj;
	}
}

UniqueID __fastcall TMissionEditor::InitStatic(int X, int Y, int Z,UniqueIDBand u,ShapeNum s,UniqueID uid)
{
		info_itemS*	I=new info_itemS;
		I->bfieldindex=bfieldbeingfilled;
		I->SGT = loadedsupergroup[supergroupbeingfilled].uid;

		I->position.MakeAbsWorldPos();

		WorldPosition(X,Z);
		I->position[0][0]=X;
		if (Y !=0)
			I->position[0][1]=Y;
		I->position[0][2]=Z;
		I->shape=s;
		I->band=u;

		IncMobileCounters(u,1);

		I->position.EvalW(I->World);
		I->uniqueID.count= uid;
		I->bfieldindex=bfieldbeingfilled;
		I->SGT = loadedsupergroup[supergroupbeingfilled].uid;

		Persons2::tabulateUID(I);
		return	uid;
}
UniqueID __fastcall TMissionEditor::TopInitMobile(int X, int Z,UniqueIDBand au,UniqueIDBand cu,ShapeNum as,ShapeNum cs)
{

	if ((int)CurrNationality == (int) ALLIES)
	{
		cu = au;
		cs = as;
	}
	UniqueID uid = Persons2::findavailuid(cu);
	if ((int)uid == (int)UID_Null)
	{
		MessageBeep(MB_ICONEXCLAMATION);	
		DisableWPUsageifnecessary();
	   return UID_Null;
	}
	else
	{
		UniqueID r=MakeDefaultRoute(X,Z);
		currobj=InitMobile(X,Z,cu,cs,r,uid);
		DisableWPUsageifnecessary();
		return currobj;
	}
}

UniqueID __fastcall TMissionEditor::InitMobile(int X, int Z,UniqueIDBand u,ShapeNum s,UniqueID route,UniqueID uid)
{
	info_grndgrp*	I=new info_grndgrp;
	I->bfieldindex=bfieldbeingfilled;
	I->SGT = loadedsupergroup[supergroupbeingfilled].uid;

	I->position.MakeAbsWorldPos();

	WorldPosition(X,Z);


	I->position[0][0]=X;
	I->position[0][2]=Z;
	if ((int)s==(int)TRAIN3 || (int)s==(int)TRAIN4)
	{
		ListFormExpr* L=new ListFormExpr;
		L->maxentries=3;
		L->entries[0]=TRAIN1;
		L->entries[1]=TRAIN2;
		L->entries[2]=s;
		I->shape=L;
	}
	else
		I->shape=s;
	I->band=u;

	{
	   I->form = IDS_TEXT_SINGLEFILE_FORM-IDS_TEXT_STACKED;
	   I->type = PT_ATruck;
	}
	I->inform = IncMobileCounters(u,3);

	I->position.EvalW(I->World);
	I->uniqueID.count=uid;
	I->bfieldindex=bfieldbeingfilled;
	I->SGT = loadedsupergroup[supergroupbeingfilled].uid;

	I->wpref=route;
	if ((int)CurrNationality == (int) ALLIES)
		I->nat=NAT_BLUE;
	else
		I->nat=NAT_RED;
	info_waypoint* W=*Persons2::ConvertPtrUID(route);
	W->owner=I->uniqueID.count;
	Persons2::tabulateUID(I);
	return	uid;
}

UniqueID __fastcall TMissionEditor::TopInitAc(int X, int Y, int Z,UniqueIDBand au,UniqueIDBand cu,ShapeNum as,ShapeNum cs)
{
	if ((int)CurrNationality == (int) ALLIES)
	{
		cu = au;
		cs = as;
	}
	UniqueID uid = Persons2::findavailuid(cu);
	if ((int)uid == (int)UID_Null)
	{
		MessageBeep(MB_ICONEXCLAMATION);	
		DisableWPUsageifnecessary();
		return UID_Null;
	}
	else
	{
		UniqueID r=MakeDefaultAirRoute(X,Z);
		currobj=InitAircraft(X,Y,Z,cu,cs,r,uid);
		DisableWPUsageifnecessary();
		return currobj;
	}
  
}
void __fastcall TMissionEditor::AcSpdButtonState()
{
	if (RedAcCnt >= RedAcMax)
   {
	if (SB_CP_Aircraft->Down)
	  {
			ResetSpeedButtons();
		 SB_Arrow->Down = true;
			currtransient = T_NONE;
			currtransientshape = NULL;
	  }
		SB_CP_Aircraft->Enabled = false;
		SB_CP_Aircraft_T->Enabled = false;
   }   
  else
  {
	SB_CP_Aircraft->Enabled = true;
	SB_CP_Aircraft_T->Enabled = true;
  }
  if (BlueAcCnt >= BlueAcMax)
  {
	   if (SB_A_Aircraft->Down)
	  {
			ResetSpeedButtons();
		 SB_Arrow->Down = true;
			currtransient = T_NONE;
			currtransientshape = NULL;
	  }
		SB_A_Aircraft->Enabled = false;
		SB_A_Aircraft_T->Enabled = false;
  }
  else
  {
	SB_A_Aircraft->Enabled = true;
	SB_A_Aircraft_T->Enabled = true;
  }
}                                 


void __fastcall TMissionEditor::MobileSpdButtonState()
{
	if (RedGroundMobilesCnt >= RedGroundMobilesMax)
   {
	if (	(SB_CP_Train->Down)
			||	(SB_CP_Truck->Down)
		 || (SB_CP_Troops->Down)
		 )

	  {
			ResetSpeedButtons();
		 SB_Arrow->Down = true;
			currtransient = T_NONE;
			currtransientshape = NULL;
	  }
	  SB_CP_Train->Enabled = false;
	  SB_CP_Truck->Enabled = false;
	  SB_CP_Troops->Enabled = false;
	  SB_CP_Train_T->Enabled = false;
	  SB_CP_Truck_T->Enabled = false;
	  SB_CP_Troops_T->Enabled = false;
   }
  else
  {
	  SB_CP_Train->Enabled = true;
	  SB_CP_Truck->Enabled = true;
	  SB_CP_Troops->Enabled = true;
	  SB_CP_Train_T->Enabled = true;
	  SB_CP_Truck_T->Enabled = true;
	  SB_CP_Troops_T->Enabled = true;
  }                 
	if (BlueGroundMobilesCnt >= BlueGroundMobilesMax)
   {
	if (	(SB_A_Train->Down)
			||	(SB_A_Truck->Down)
		 || (SB_A_Troops->Down)	
		 )
	  
	  {
			ResetSpeedButtons();
		 SB_Arrow->Down = true;
			currtransient = T_NONE;
			currtransientshape = NULL;
	  }
	  SB_A_Train->Enabled = false;
	  SB_A_Truck->Enabled = false;
	  SB_A_Troops->Enabled = false;
	  SB_A_Train_T->Enabled = false;
	  SB_A_Truck_T->Enabled = false;
	  SB_A_Troops_T->Enabled = false;
   }
  else
  {
	  SB_A_Train->Enabled = true;
	  SB_A_Truck->Enabled = true;
	  SB_A_Troops->Enabled = true;
	  SB_A_Train_T->Enabled = true;
	  SB_A_Truck_T->Enabled = true;
	  SB_A_Troops_T->Enabled = true;
  }                

	if (RedTanksCnt >= RedTanksMax)
   {
	if (	(SB_CP_Tank->Down)
		 )
	  
	  {
			ResetSpeedButtons();
		 SB_Arrow->Down = true;
			currtransient = T_NONE;
			currtransientshape = NULL;
	  }
	  SB_CP_Tank->Enabled = false;
	  SB_CP_Tank_T->Enabled = false;
   }   
  else
  {
	  SB_CP_Tank->Enabled = true;
	  SB_CP_Tank_T->Enabled = true;
  }	  
	if (BlueTanksCnt >= BlueTanksMax)
   {
	if (	(SB_A_Tank->Down)
		 )
	  
	  {
			ResetSpeedButtons();
		 SB_Arrow->Down = true;
			currtransient = T_NONE;
			currtransientshape = NULL;
	  }
	  SB_A_Tank->Enabled = false;
	  SB_A_Tank_T->Enabled = false;
   }   
  else
  {
	  SB_A_Tank->Enabled = true;
	  SB_A_Tank_T->Enabled = true;
   }	
}                                 



UniqueID __fastcall TMissionEditor::InitAircraft(int X, int Y,int Z,UniqueIDBand u,ShapeNum s,UniqueID route, UniqueID uid)
{
	info_airgrp*	I=new info_airgrp;
	I->bfieldindex=bfieldbeingfilled;
	I->SGT = loadedsupergroup[supergroupbeingfilled].uid;

	I->nat = CurrNationality; 

	I->position.MakeAbsWorldPos();

		I->homebase = currhomebase;

	WorldPosition(X,Z);

	I->position[0][0]=X;
	I->position[0][1]=Y;
	I->position[0][2]=Z;
	I->band=u;


	I->skill = SKILL_VETERAN;
	I->morale = MORALE_GOOD;
	I->character = CHAR_MRAVERAGE;

	I->inform=3;
	I->inwing=3;
	if ((int)I->nat == (int)NAT_RED)
   {
	   I->type = PT_ME109;
	if (((int)I->inform+RedAcCnt) > RedAcMax)
		I->inform = RedAcMax - RedAcCnt;
	   RedAcCnt += (int)I->inform;

   }else
   {
	   I->type = PT_SPIT_A;
	if (((int)I->inform+BlueAcCnt) > BlueAcMax)
      	I->inform = BlueAcMax - BlueAcCnt;
   	BlueAcCnt += (int)I->inform;
   }

	I->position.EvalW(I->World);
	I->uniqueID.count= uid;
	I->bfieldindex=bfieldbeingfilled;
	I->SGT = loadedsupergroup[supergroupbeingfilled].uid;

	I->wpref=route;
	info_waypoint* W=*Persons2::ConvertPtrUID(route);

	W->owner=I->uniqueID.count;
	Persons2::tabulateUID(I);
	return	uid;
}

void __fastcall TMissionEditor::MakeTransient(int X, int Y)
{
	MissionEditor->loadedbfs[bfieldbeingfilled].changed=true;

	WayPointForm->Close();

	ShapeNum cts=(ShapeNum)currtransientshape;

	if ((int)currtransient != (int)T_NONE)
	{

		switch (currtransient)
		{
			case	T_AIRCRAFT:
			{
				if (TopInitAc(X, -100000, Y,SagBAND,RealAcBAND,PT_SPIT_A,PT_ME109))
				break;
			}
			case	T_BALLOON:
			{
				break;
			}
			case	T_BATTERY:
			{
				TopInitStatic(X,0,Y,AircraftFactoryBAND,AircraftFactoryBAND,cts,cts);
				break;
			}
			case	T_AAA:
			{
				TopInitStatic(X,0,Y,GermAAASiteBAND,BritAAASiteBAND,cts,cts);
				break;
			}
			case	T_EVENT:
			{

				if (TopInitStatic(X,0,Y,LandscapeBAND,LandscapeBAND,EMPTY,EMPTY))
				{
					info_itemS* I=*Persons2::ConvertPtrUID(currobj);
					I->events=new info_event;
				}
				break;
			}
			case	T_TRUCK:
			{
				if (Mobile->Checked)
					TopInitMobile(X,Y,GermMobileBAND,BritMobileBAND,cts,cts);
				else
					TopInitStatic(X,0,Y,GermMobileBAND,BritMobileBAND,cts,cts);
				break;
			}
			case	T_TRAIN:
			{
					TopInitMobile(X,Y,GermMobileBAND,BritMobileBAND,cts,cts);
				break;

			}
			case	T_TANK:
			{
				if (Mobile->Checked)
				{
					TopInitMobile(X,Y,GermMobileBAND,BritMobileBAND,cts,cts);
				}else
				{
					TopInitStatic(X,0,Y,GermMobileBAND,BritMobileBAND,cts,cts);
				}
				break;

			}
			case	T_TROOP:
			{
				if (Mobile->Checked)
				{
					TopInitMobile(X,Y,GermMobileBAND,BritMobileBAND,cts,cts);
				}else
				{
					TopInitStatic(X,0,Y,GermMobileBAND,BritMobileBAND,cts,cts);
				}
				break;

			}

			case	T_SINGLEPOPULATE:
			{
						TopInitStatic(X,0,Y,LandscapeBAND,LandscapeBAND,cts,cts);
						break;

			}
			case	T_GROUPPOPULATE:
			{
						TopInitStatic(X,0,Y,MissileBAND,MissileBAND,cts,cts);
						break;

			}
			default:
			{
						TopInitStatic(X,0,Y,LandscapeBAND,LandscapeBAND,cts,cts);
			}
		 }

	}
}

int __fastcall TMissionEditor::GetBandorShapeText(UniqueID currUID)
{

	UniqueIDBand	uidband;

	uidband = Persons2::getbandfromUID(currUID);
	for(SWord i = 0; i < (int)MaxBANDNum;i++)
	{
		if ((int)staticbands[i].startband == (int)uidband)
		{
			ItemBasePtr k=Persons2::ConvertPtrUID(currUID);
			info_itemS* j=*k;
			if (	(j) && (j->events))
				return (TEXT_EVENT);
			else
				return (T_PilotedAcBANDNum+i);
		}

	}
	return (0);
 }

void	TMissionEditor::MouseUpFindStatic(int X,int Y)
{
	int fs=findingstatic;
	findingstatic = NULL;
	SelectAirfield->Close();
	SelectTarget->Close();
	PaintRefresh();
	UniqueID currUID;
			if (OverStatic(X,Y,currUID))
			{

				switch (fs)
				{
					case	SETSUPERGROUP:
					{
						if (currUID)
						{
							NewSuperGroup(currUID);
							info_itemS*	I= *Persons2::ConvertPtrUID(MissionEditor->currobj);
							I->SGT = loadedsupergroup[supergroupbeingfilled].uid;
							ShowItemDialog(0,0);
						}
						break;
					}

					case	SETSQUADHOMEBASE:
					{
						info_airgrp*	ac=*Persons2::ConvertPtrUID(MissionEditor->currobj);
						ac->homebase = currUID;
						AcItemForm->ProcessForm(0,0);
					}
					break;
					case	SETAIRFIELD:
					{
						info_waypoint* W=*Persons2::ConvertPtrUID(currwp);
						if (currUID)
						{
							*UIDLocation=currUID;
                            currhomebase=currUID;
						}
						else
							currUID=*UIDLocation;
						W->target = currUID;
						if (W->position[0].Evaluate()!=ENABLE_COMPLEX_VAL)
								W->position[0]=ENABLE_COMPLEX_VAL;
						W->position[0][0]=0;
						W->position[0][1]=-W->position[0][1];
						W->position[0][2]=0;
						W->position.EvalW(W->World);
						Coords3D& c=Persons2::ConvertPtrUID(currUID)->World;
						W->World.X+=c.X+zoomiconsize;
						W->World.Z+=c.Z-zoomiconsize;
						WayPointForm->ShowWpDialog( 0,0);
					}
					break;

					case	SETTAKEOFFPOINT:
					{
						ItemBasePtr I=Persons2::ConvertPtrUID(currobj);
						if ((int)I->Status.size==(int)AIRSTRUCSIZE)
						{
							info_airgrp* A=*I;
							currUID=UID_Null;
							if (	A->nat.Evaluate()==(int)NAT_BLUE
								&&	staticbands[LUF_FighterLF2BANDNum].visible
								)
								currUID=FindNeighbour(currobj,LUF_FighterLF2BANDNum,zoomiconsize*3);
							else
							if (	A->nat.Evaluate()==(int)NAT_RED
								&&	staticbands[RAF_FighterAFBANDNum].visible
								)
								currUID=FindNeighbour(currobj,RAF_FighterAFBANDNum,zoomiconsize*3);
							if  (currUID)
							{
								A->position.MakeRelWorldPos(currUID);
								A->position.EvalW(A->World);
								A->World.X+=zoomiconsize;
								A->World.Z+=zoomiconsize;
								A->position[1][1]=-1;
								AcItemForm->WorldY = A->World.Y;
							}
						}

						AcItemForm->ProcessForm(0,0);
						break;
					}
				}
			}else
			{
				switch (fs)
				{

					case	SETSUPERGROUP:
					{
					 	ShowItemDialog(0,0);
						break;
					}


					case	SETMAINOBJECTIVE:
  					case	SETSUBOBJECTIVE:
					case	SETWP1:
	  				case	SETWP2:
					case	SETWP3:
		  			{
				  			MissionObjectivesForm->ProcessForm();
						break;
					}
					case	SETWAYPOINT:
					{
						break;
					}
					case	SETTAKEOFFPOINT:
					{
					ItemBasePtr I=Persons2::ConvertPtrUID(currobj);
					if ((int)I->Status.size==(int)AIRSTRUCSIZE)
					{
						info_airgrp* A=*I;
						currUID=UID_Null;
						if (	A->nat.Evaluate()==(int)NAT_BLUE
							&&	staticbands[LUF_FighterLF2BANDNum].visible
							)
							currUID=FindNeighbour(currobj,LUF_FighterLF2BANDNum,zoomiconsize*3);
						else
						if (	A->nat.Evaluate()==(int)NAT_RED
							&&	staticbands[RAF_FighterAFBANDNum].visible
							)
							currUID=FindNeighbour(currobj,RAF_FighterAFBANDNum,zoomiconsize*3);
						if  (currUID)
						{
							A->position.MakeRelWorldPos(currUID);
							A->position.EvalW(A->World);
							A->World.X+=zoomiconsize;
							A->World.Z+=zoomiconsize;
							A->position[1][1]=-1;
						}
					}
						AcItemForm->ProcessForm(0,0);
						break;
					}
					case	SETSQUADHOMEBASE:
					{
						AcItemForm->ProcessForm(0,0);
					}
					break;
					case	SETAIRFIELD:
					{
						currUID=*UIDLocation;
						info_waypoint* W=*Persons2::ConvertPtrUID(currwp);
						W->target = currUID;
						if (W->position[0].Evaluate()!=ENABLE_COMPLEX_VAL)
								W->position[0]=ENABLE_COMPLEX_VAL;
						W->position[0][0]=0;
						W->position[0][1]=-W->position[0][1];
						W->position[0][2]=0;
						W->position.EvalW(W->World);
						Coords3D& c=Persons2::ConvertPtrUID(currUID)->World;
						W->World.X+=c.X+zoomiconsize;
						W->World.Z+=c.Z-zoomiconsize;
						WayPointForm->ShowWpDialog( 0,0);
					}
					break;
				}

			}

}

UniqueID TMissionEditor::FindNeighbour(UniqueID existing,UidBandNum band,int bestrange)
{
	ItemBasePtr S=Persons2::ConvertPtrUID(existing);
	UniqueID bestuid=UID_Null;
	if (S)
	{
		for(	UniqueID currUID = UniqueID(staticbands [band].startband);
				(((int)currUID) < ((int)staticbands [band].endband));
				currUID=(UniqueID)((int)currUID+1)
			)
		{
			ItemBasePtr T=Persons2::ConvertPtrUID(currUID);
			if (T)
			{
				int range=	Math_Lib.AbsSign(T->World.X-S->World.X)
						+   Math_Lib.AbsSign(T->World.Z-S->World.Z);
				if (range<bestrange)
				{
					bestrange=range;
					bestuid=T->uniqueID.count;
				}
			}
		}
	}
	return bestuid;
}
void __fastcall TMissionEditor::ImageMouseUp(TObject *Sender,
	TMouseButton Button, TShiftState Shift, int X, int Y)
{
	MapTimer->Enabled=false;
	UniqueID currUID;
	if  ((int)Button == 0)
	{
		if (findingstatic != NULL)
		{
			dragging=false;
			MouseUpFindStatic(X,Y);
		}
		else
		if (dragging)
		{
        	EndDrag();
			loadedbfs[bfieldbeingfilled].changed=true;
			if (FastClick)
			{
				if (!currwp)
				{
					ShowItemDialog(X,Y);
				}else
				{
					WayPointForm->ShowWpDialog(X,Y);
				}
			}else
			{
               	int wx=X,wy=Y;
				WorldPosition(wx,wy);
				if (currwp)
				{
	                MoveWp(wx,wy);

					info_waypoint*	W=*Persons2::ConvertPtrUID(currwp);
					if (!W->events)
					{
						if  (	(OverStatic(X,Y,currUID))
							 &&	(currUID != W->owner)
							 )
						{
							int targ=W->target.Evaluate();
							int alt;
							bool altcalc = false;
							if (targ == ENABLE_COMPLEX_VAL)
							{
								info_itemS* t=*Persons2::ConvertPtrUID(currUID);
								if 	(		(t->World.Y <= 0)
										&&	(W->World.Y <= 0)
									)
								{
									altcalc = true;
									alt = -W->World.Y + t->World.Y;
								}
							}

							W->target = currUID;
							if (W->position[0].Evaluate()!=ENABLE_COMPLEX_VAL)
								W->position[0]=ENABLE_COMPLEX_VAL;
							W->position[0][0]=0;
							if (altcalc)
								W->position[0][1]=alt;
							W->position[0][2]=0;
							W->position.EvalW(W->World);
							Coords3D& c=Persons2::ConvertPtrUID(currUID)->World;
							W->World.X+=c.X+zoomiconsize;
							W->World.Z+=c.Z-zoomiconsize;
						}
						else
						{
							int targ=W->target.Evaluate();
							bool altcalc = false;
							int alt;
							ItemBasePtr I=Persons2::ConvertPtrUID(currobj);
							if (targ != ENABLE_COMPLEX_VAL)
							{
								altcalc = true;
								if ((int)I->Status.size==(int)AIRSTRUCSIZE)
									alt = -100000;
								else
									alt = 0;
								info_itemS* t=*Persons2::ConvertPtrUID(targ);
								if 	(t->World.Y <= 0)
										alt = -W->World.Y + t->World.Y;
							}
							W->target = ENABLE_COMPLEX_VAL;
							if (altcalc)
								W->position[0][1]=alt;
							W->position.EvalW(W->World);

							if ((int)I->Status.size==(int)AIRSTRUCSIZE)
								WayPointForm->ResetTargetAction();
						}
					}
					WayPointForm->PositionEvents();
					formposninfo[WayPointFormId].type = POSN_OPPOSITE;
					WayPointForm->ShowWpDialog( X, Y);
				}else
				{
	                MoveTransient(wx,wy);
					ItemBasePtr I=Persons2::ConvertPtrUID(currobj);
					if ((int)I->Status.size==(int)AIRSTRUCSIZE)
					{
						info_airgrp* A=*I;
						currUID=UID_Null;
						if (	A->nat.Evaluate()==(int)NAT_BLUE
							&&	staticbands[LUF_FighterLF2BANDNum].visible
							)
							currUID=FindNeighbour(currobj,LUF_FighterLF2BANDNum,zoomiconsize*3);
						else
						if (	A->nat.Evaluate()==(int)NAT_RED
							&&	staticbands[RAF_FighterAFBANDNum].visible
							)
							currUID=FindNeighbour(currobj,RAF_FighterAFBANDNum,zoomiconsize*3);
						if  (currUID)
						{
							A->position.MakeRelWorldPos(currUID);
							A->position.EvalW(A->World);
							A->World.X+=zoomiconsize;
							A->World.Z+=zoomiconsize;
							A->position[1][1]=-1;
						}
					}
					ResetTargetWayPoints();
					PaintRefresh();
				}

			}
		}
		CurrCanvas->Pen(pmCopy,TColor(0),1);
		if (zoom == 200)
			PaintRefresh();
		else
		{
			RefreshTimer->Enabled=false;
			RefreshTimer->Enabled=true;
		}

		dragging = NOTDRAGGING;
	}
    else
    	if (!FastClick && currobj && dragging)
	    {
           	int wx=X,wy=Y;
			WorldPosition(wx,wy);
			MoveTransient(wx,wy);
        	EndDrag();
 			POINT p={X,Y};
			p=((TControl*)Sender)->ClientToScreen(p);
			MapPopupMenu->Popup(p.x,p.y);
    	}
}
void __fastcall TMissionEditor::MoveWp(int X, int Y)
{
	info_waypoint* W=*Persons2::ConvertPtrUID(currwp);
	if (!W->events)
	{
				int targ=W->target.Evaluate();
				bool altcalc = false;
				int alt;
				ItemBasePtr I=Persons2::ConvertPtrUID(currobj);
				if (targ != ENABLE_COMPLEX_VAL)
				{
					altcalc = true;
					if ((int)I->Status.size==(int)AIRSTRUCSIZE)
						alt = -100000;
					else
						alt = 0;
					info_itemS* t=*Persons2::ConvertPtrUID(targ);
					if 	(t && t->World.Y <= 0)
							alt = -W->World.Y + t->World.Y;
				}
				W->target = ENABLE_COMPLEX_VAL;
				if (altcalc)
					W->position[0][1]=alt;

		W->position[0][0]=X;
		W->position[0][2]=Y;
		W->position.EvalW(W->World);

	}else
	{
		WayPointForm->NewEventWpPos(X,Y);
	}
}
void __fastcall TMissionEditor::MoveTransient(int X, int Y)
{
		info_itemS* I=*Persons2::ConvertPtrUID(currobj);
		info_waypoint* W=NULL;
		int 	x,y;
		int 	wx,wy;
		if (I->Status.size>=MOBILESIZE)
		{
			info_grndgrp* t=*I;
			W=*Persons2::ConvertPtrUID(t->wpref);
			wx=W->World.X;
			wy=W->World.Z;
		}
		if (I->position[0].Evaluate()!=ENABLE_COMPLEX_VAL)
		{
			I->position[0]=ENABLE_COMPLEX_VAL;
			I->position[0][1]=-100000;
			AcItemForm->WorldY=-100000;
			info_grndgrp* t=*I;
			t->vel = ENABLE_COMPLEX_VAL;
		}
		I->position[0][0]=X;
		I->position[0][2]=Y;
		I->position.EvalW(I->World);
}
void __fastcall TMissionEditor::ImageMouseMove(TObject *Sender,
	TShiftState Shift, int X, int Y)
	{
		MouseMove(X,Y);
	}


void TMissionEditor::MouseMove(int X, int Y)
{


	UniqueID currUID;
	char			buff[50];

	if (InMenu)
	{
		InMenu = false;
		PaintRefresh();
	}
	if (OverStatic(X,Y,currUID))
	{
		char*	tmp =  GetList(ENUM_UIDtitle).Translate(currUID);
		if (tmp == NULL)
		{
			int text = MissionEditor->GetBandorShapeText(currUID);
			LoadString(HInstance,text,buff,sizeof(buff));
			StatusBar->Panels->Items[1]->Text = buff;

		}else
			StatusBar->Panels->Items[1]->Text = tmp;

	}else
	{
        int wx=X,wy=Y;
   		WorldPosition(wx,wy);
        wx/=256*512;
        wy/=256*512;
        wx=100000*(wx/64) + 1000*((wx/8)%8) + 10*(wx%8);
        wy= 10000*(wy/64) +  100*((wy/8)%8) +  1*(wy%8);
        char outbuff[7];
        sprintf(outbuff,"%6i",wx+wy+111111);
		StatusBar->Panels->Items[1]->Text = outbuff;
	}

	if (!FastClick)
	{
		if (dragging == DRAGGINGLEFT || dragging == DRAGGINGRIGHT)
		{
        	MoveDragPix(X,Y);
		}else
		{
			rightX = X;
			rightY = Y;
		}
	}
	else
	{
		WorldPosition(X,Y);
		FC_x=X;
		FC_y=Y;
	}
  TVarRec tempvar[2] = {X*ZOOMINITIAL/zoom, Y*ZOOMINITIAL/zoom};

}
void __fastcall TMissionEditor::ImageMouseDown(TObject *Sender,
	TMouseButton Button, TShiftState Shift, int X, int Y)
{

	FC_x=X;
	FC_y=Y;
    WorldPosition(FC_x,FC_y);

	if (Editting == EDITMOVETO)
	{
		MainMenuMoveToEdit(X,Y);
		InMenu = false;
		return;
	}
	if (Editting == EDITCOPY)
	{
		MainMenuCopyEdit(X,Y);
		InMenu = false;
		return;
	}
	if (InMenu)
	{
		PaintRefresh();
		dragging = NOTDRAGGING;
		InMenu = false;
		return;
	}

	if (dragging)
		return;

	int	tlx=X-ICONW/2,
		tly=Y-ICONW/2,
		brx=X+ICONW/2,
		bry=Y+ICONW/2;

		WorldPosition(brx,bry);
		WorldPosition(tlx,tly);

		dragging = NOTDRAGGING;
   FastClick = true;

	if(	(findingstatic == NULL)	)
	{
		int	uid=currobj;
		info_base* i=*Persons2::ConvertPtrUID(UniqueID(uid));
		if (!i
			||	brx<i->World.X || bry>i->World.Z
			||	tlx>i->World.X || tly<i->World.Z)
		for(SWord b = 0; b < (int)MaxBANDNum;b++)
		{
			i=NULL;
			if (staticbands [b].visible)
			{
				for(uid = staticbands [b].startband;
					uid < (int)staticbands [b].endband;
					uid ++)
				{
					i=*Persons2::ConvertPtrUID(UniqueID(uid));
					if (i
						&&	brx>i->World.X && bry<i->World.Z
						&&	tlx<i->World.X && tly>i->World.Z)
					{
						if ((MissionEditor->loadedbfs[i->bfieldindex].viewable)
							&&  (SuperGroupViewable(uid))
							)

							{
								b=MaxBANDNum;
								break;
							}
					}
					i=NULL;
				}
			}
		}
		if (!i && currobj && !staticbands[WayPointBANDNum].visible)
		{
			if (Persons2::ConvertPtrUID(currobj)->Status.size>=MOBILESIZE)
			{

				if (currwp)
				{
					uid=currwp;
					i=*Persons2::ConvertPtrUID(currwp);
				}
				if (!i
				||	brx<i->World.X || bry>i->World.Z
				||	tlx>i->World.X || tly<i->World.Z)
				{
					info_grndgrp* t=*Persons2::ConvertPtrUID(currobj);
					uid=t->wpref;
					while (uid)
					{
						i=*Persons2::ConvertPtrUID(UniqueID(uid));
						if (i
							&&	brx>i->World.X && bry<i->World.Z
							&&	tlx<i->World.X && tly>i->World.Z)
							break;
						info_waypoint* w=*i;
						i=NULL;
						uid=w->nextwp;
					}
				}
			}
		}
		if 	 (	(int)Button == 0)
		{
			if (i)
			{
				MapTimer->Enabled = true;
				if (uid>=(int)WayPointBAND && uid<(int)WayPointBANDEND)
				{
					currwp=UniqueID(uid);
					currobj=((info_waypoint*)*i)->owner;
					dragging = DRAGGINGLEFT;
				}
				else
				{
					WayPointForm->Close();
					currwp=UID_Null;
					currtemplateitem=UID_Null;
					currobj=UniqueID(uid);
					dragging = DRAGGINGLEFT;
				}
				PaintRefresh();
			}
			else
			{
				if ((int)currtransient != (int)T_WAYPOINT)
					MakeTransient(X,Y);
				else
				{

					if (!currwp)
					{
						if (currobj &&	Persons2::ConvertPtrUID(currobj)->Status.size>=MOBILESIZE)
						{
							info_grndgrp*	g=*Persons2::ConvertPtrUID(currobj);
							if (g->wpref)
							{
								WayPointForm->InsertWPBefore(g->wpref);
								info_waypoint* W=*Persons2::ConvertPtrUID(currwp);
								WorldPosition(X,Y);
								W->position[0][0]=X;

								W->position[0][2]=Y;
								W->position.EvalW(W->World);
								WayPointForm->PositionEvents();
								WayPointForm->ShowWpDialog( X, Y);
							}
						}
					}
					else
					{
						UniqueID next;
						info_waypoint* W=*Persons2::ConvertPtrUID(MissionEditor->currwp);
						if (currwp)
							next =	W->nextwp;
						else
							next = UID_Null;
						if (next)
						{
							WayPointForm->InsertWPAfter(currwp);
							info_waypoint* W=*Persons2::ConvertPtrUID(currwp);
							WorldPosition(X,Y);
							W->position[0][0]=X;
							W->position[0][2]=Y;
							W->position.EvalW(W->World);
							WayPointForm->PositionEvents();
							WayPointForm->ShowWpDialog( X, Y);
						}else
						{
							WayPointForm->InsertWPBefore(currwp);
							info_waypoint* W=*Persons2::ConvertPtrUID(currwp);
							WorldPosition(X,Y);
							W->position[0][0]=X;
							W->position[0][2]=Y;
							W->position.EvalW(W->World);
							WayPointForm->PositionEvents();
							WayPointForm->ShowWpDialog( X, Y);
						}

					}
				}
			}
		}else
		{
			rightX = X;
			rightY = Y;

			AcTarget=UID_Null;
			if (i)
			{
				MapTimer->Enabled = true;
				if (uid>=(int)WayPointBAND && uid<(int)WayPointBANDEND)
				{
					clickedonitem = true;
					currwp=UniqueID(uid);
					currobj=((info_waypoint*)*i)->owner;
				}
				else
				{
					clickedonitem = true;
					{
						dragging = DRAGGINGRIGHT;
						currtemplateitem=UID_Null;
						currobj=UniqueID(uid);
					}
					currwp=UID_Null;
				}
			PaintRefresh();
			}else
            {
				clickedonitem = false;
                POINT p={X,Y};
                p=((TControl*)Sender)->ClientToScreen(p);
                MapPopupMenu->Popup(p.x,p.y);
            }


		}
	}

}
void __fastcall TMissionEditor::ViewZoomInClick(TObject *)
{
	if (zoom < ZOOMMAXABS)
   {
		oldzoom = zoom;
		if (zoom <= ZOOMMAXMAP)
			zoom += 100;
		else
			zoom += 200;
		if (zoom > ZOOMMAXABS)
			zoom = ZOOMMAXABS;
					
		SetZoomLabel();
		SetScrollBars();
		zoomiconsize=ZoomWorldIconSize();
		ResetTargetWayPoints();
		MissionEditor->Invalidate();
   }
}
void __fastcall TMissionEditor::ViewZoomOutClick(TObject *)
{
	if (zoom > 100)
   {
		oldzoom = zoom;
		zoom -= 100;
		SetZoomLabel();
		SetScrollBars();
		zoomiconsize=ZoomWorldIconSize();
		ResetTargetWayPoints();
		MissionEditor->Invalidate();
	}               
}
void __fastcall TMissionEditor::SMCenterClick(TObject *)
{
		CentreSetScrollBars(rightX,rightY);
		MissionEditor->Invalidate();
	
}
void __fastcall TMissionEditor::SMZoomOutClick(TObject *)
{

	if (zoom > 100)
   {	
		oldzoom = zoom;
		zoom -= 100;

		SetZoomLabel();                 
		CentreSetScrollBars(rightX,rightY);
		zoomiconsize=ZoomWorldIconSize();
		ResetTargetWayPoints();
		MissionEditor->Invalidate();                  
	}               
	
}
void __fastcall TMissionEditor::SMZoomInClick(TObject *)
{
	if (zoom < ZOOMMAXABS)
   {
		oldzoom = zoom;
		if (zoom <= ZOOMMAXMAP)
			zoom += 100;
		else
			zoom += 200;
		if (zoom > ZOOMMAXABS)
			zoom = ZOOMMAXABS;
						 
		
		SetZoomLabel();                 
		CentreSetScrollBars(rightX,rightY);
		zoomiconsize=ZoomWorldIconSize();
		ResetTargetWayPoints();
		PaintRefresh();
   }
				
}
void __fastcall TMissionEditor::ResetSpeedButtons()
{
}                                         

void __fastcall TMissionEditor::SB_A_AircraftClick(TObject *)
{
	ResetSpeedButtons();
	SB_A_Aircraft->Down = true;
	CurrNationality = ALLIES;
	currtransient = T_AIRCRAFT;
	currtransientshape = NULL;

	SB_Ac_Filter->Down = true;
	staticbands [SagBANDNum].visible = true;
	staticbands [RealAcBANDNum].visible = true;

}
void __fastcall TMissionEditor::SB_A_TankClick(TObject *)
{
	ResetSpeedButtons();
	SB_A_Tank->Down = true;
	currtransient = T_TANK;
	currtransientshape = SB_A_Tank->Tag;
	CurrNationality = ALLIES;

	SB_Tank_Filter->Down = true;
	staticbands [BritMobileBANDNum].visible = true;
	staticbands [GermMobileBANDNum].visible = true;
	PaintRefresh();
}
void __fastcall TMissionEditor::SB_A_BalloonClick(TObject *)
{
	ResetSpeedButtons();
	SB_A_Balloon->Down = true;
	currtransient = T_BALLOON;
	currtransientshape = SB_A_Balloon->Tag;
	CurrNationality = ALLIES;

	SB_Bl_Filter->Down = true;
	staticbands [PowerStationBANDNum].visible = true;
	staticbands [OilRefineryBANDNum].visible = true;
	PaintRefresh();
}
void __fastcall TMissionEditor::SB_CP_AircraftClick(TObject *)
{
	ResetSpeedButtons();
	SB_CP_Aircraft->Down = true;
	currtransient = T_AIRCRAFT;
	currtransientshape = NULL;
	CurrNationality = CENTRALPOWERS;            

}
void __fastcall TMissionEditor::SB_CP_BalloonClick(TObject *)
{
	ResetSpeedButtons();
	SB_CP_Balloon->Down = true;
	currtransient = T_BALLOON;
	currtransientshape = SB_CP_Balloon->Tag;
	CurrNationality = CENTRALPOWERS;

	SB_Bl_Filter->Down = true;
	staticbands [IndustryBANDNum].visible = true;
	staticbands [AircraftFactoryBANDNum].visible = true;
	PaintRefresh();
}

void __fastcall TMissionEditor::SB_CP_TankClick(TObject *)
{
	ResetSpeedButtons();
	SB_CP_Tank->Down = true;
	currtransient = T_TANK;
	currtransientshape = SB_CP_Tank->Tag;
	CurrNationality = CENTRALPOWERS;


	SB_Tank_Filter->Down = true;
	staticbands [GermMobileBANDNum].visible = true;
	staticbands [BritMobileBANDNum].visible = true;
	PaintRefresh();
}
void __fastcall TMissionEditor::CampaignClick(TObject *)
{

}
void __fastcall TMissionEditor::MissionBaseClick(TObject *)
{

}
void __fastcall TMissionEditor::MissionConditionsClick(TObject *)
{

}
void __fastcall TMissionEditor::CampaignPilotsClick(TObject *)
{

}

void __fastcall TMissionEditor::MapTimerTimer(TObject *)
{
	FastClick = false;
	MapTimer->Enabled = false;
    StartDragItem();
    MoveDrag(FC_x,FC_y);
}

void __fastcall TMissionEditor::ViewToolBarClick(TObject *)
{

	if (ViewToolBar->Checked == true)
	{
		ViewToolBar->Checked = false;
		SpeedBar->Visible = false;
		TransPanelSwap->Visible=true;
		Panel3->Visible=true;
		if (ToolBarFilter->Checked==false)
			FilterSpeedBar->Visible = false;
	}else
	{
		FilterSpeedBar->Visible = true;
		SpeedBar->Visible = true;
		ViewToolBar->Checked = true;
		TransPanelSwap->Visible=false;
		Panel3->Visible=false;

	}
}
void __fastcall TMissionEditor::ToolBarFilterClick(TObject *)
{
	static int panelx=0;
	if (panelx==0)panelx=Panel1->Left;
	if (ToolBarFilter->Checked == true)
	{
		ToolBarFilter->Checked = false;
		if (ViewToolBar->Checked)
			FilterSpeedBar->Visible = true;
		else
			FilterSpeedBar->Visible = false;
		Panel1->Left=0;
	}else
	{
		ToolBarFilter->Checked = true;
		FilterSpeedBar->Visible = true;
		Panel1->Top=panelx;
	}

	if ((int)FilterSpeedBar->Align==(int)alTop)
		FilterSpeedBar->Align=alLeft;
	else
		FilterSpeedBar->Align=alTop;
	for (int i=ComponentCount-1;i>=0;i--)
		if (Components[i]->Tag==-1)
		{
		   TControl* T=(TControl*)	Components[i];
		   int tmp=T->Width;
		   T->Width=T->Height;
		   T->Height=tmp;
		   tmp=T->Top;
		   T->Top=T->Left;
		   T->Left=tmp;
		}
}

void __fastcall TMissionEditor::MoveClick(TObject *)
{
		Editting = EDITMOVETO;
}
void __fastcall TMissionEditor::SB_ArrowClick(TObject *)
{
	ResetSpeedButtons();
	currtransient = T_NONE;
	currtransientshape = NULL;


}
void __fastcall TMissionEditor::SB_RouteClick(TObject *)
{
	ResetSpeedButtons();
	currtransient = T_WAYPOINT;
	currtransientshape = NULL;

	SB_Route_Filter->Down = true;
	staticbands [WayPointBANDNum].visible = true;
	PaintRefresh();
}

void __fastcall TMissionEditor::SB_Route_FilterClick(TObject *)
{
	if (SB_Route_Filter->Down == true)
	{
		staticbands [WayPointBANDNum].visible = true;
	}else
	{
		staticbands [WayPointBANDNum].visible = false;
	}
	PaintRefresh();
}

void __fastcall TMissionEditor::SB_Settlement_FilterClick(TObject *)
{

	if (SB_Settlement_Filter->Down == true)
	{
		staticbands [CityBANDNum].visible = true;
		staticbands [TownBANDNum].visible = true;
		staticbands [VillageBANDNum].visible = true;
	}else
	{
		staticbands [CityBANDNum].visible = false;
		staticbands [TownBANDNum].visible = false;
		staticbands [VillageBANDNum].visible = false;
	}
	PaintRefresh();


}
void __fastcall  TMissionEditor::SB_SupplyFilterClick(TObject *)
{
	if (SB_SupplyFilter->Down == true)
	{
		staticbands [PortBANDNum].visible = true;
		staticbands [DocksBANDNum].visible = true;
	}else
	{
		staticbands [PortBANDNum].visible = false;
		staticbands [DocksBANDNum].visible = false;
	}
	PaintRefresh();

}
void __fastcall TMissionEditor::SB_Af_FilterClick(TObject *)
{

	if (SB_Af_Filter->Down == true)
	{
		staticbands [RAF_FighterAFBANDNum].visible = true;
		staticbands [RAF_BomberAFBANDNum].visible = true;
		staticbands [RAF_CoastalAFBANDNum].visible = true;
		staticbands [LUF_FighterLF2BANDNum].visible = true;
		staticbands [LUF_FighterLF3BANDNum].visible = true;
		staticbands [LUF_BomberLF2BANDNum].visible = true;
		staticbands [LUF_BomberLF3BANDNum].visible = true;
	}else
	{
		staticbands [RAF_FighterAFBANDNum].visible = false;
		staticbands [RAF_BomberAFBANDNum].visible = false;
		staticbands [RAF_CoastalAFBANDNum].visible = false;
		staticbands [LUF_FighterLF2BANDNum].visible = false;
		staticbands [LUF_FighterLF3BANDNum].visible = false;
		staticbands [LUF_BomberLF2BANDNum].visible = false;
		staticbands [LUF_BomberLF3BANDNum].visible = false;
	}

	PaintRefresh();

}
void __fastcall TMissionEditor::SetZoomLabel()
{
	ZoomLabel->Caption = IntToStr(zoom/2) + "%";
	ZoomLabel2->Caption=ZoomLabel->Caption;

}

void __fastcall TMissionEditor::MapPopupMenuPopup(TObject *)
{

		WayPointForm->Close();
		InMenu = true;                    

		if (clickedonitem)
		{
			if (		(dragging)
					&&(!FastClick)
			   )
			{
				SMMoveTo->Visible = true;
				SMCopy->Visible = true;
				SMZoomIn->Visible = false;
				SMZoomOut->Visible = false;
				SMZoomReset->Visible = false;
				SMZoomInMax->Visible = false;
				SMZoomInMapMax->Visible = false;
				SMCenter->Visible = false;
				Spacer->Visible = false;
				SMOpen->Visible = false;
				SMDelete->Visible = false;
				SMScale->Visible = false;
				CurrCanvas->Pen(pmCopy,(TColor)0,1);
			}else                         
			{
				SMMoveTo->Visible = false;
				SMCopy->Visible = false;
				SMOpen->Visible = true;
				SMDelete->Visible = true;
				SMZoomIn->Visible = true;
				SMZoomOut->Visible = true;
				SMZoomInMax->Visible = true;
				SMZoomInMapMax->Visible = true;
				SMZoomReset->Visible = true;
				SMCenter->Visible = true;
				Spacer->Visible = true;
				SMScale->Visible = true;
			}
		}else
		{
		 	SMMoveTo->Visible = false;
		 	SMCopy->Visible = false;
			SMOpen->Visible = false;
			SMDelete->Visible = false;
			SMZoomIn->Visible = true;
			SMZoomOut->Visible = true;
			SMZoomReset->Visible = true;
			SMZoomInMax->Visible = true;
			SMZoomInMapMax->Visible = true;
			SMCenter->Visible = true;
			SMScale->Visible = true;
			Spacer->Visible = true;
		}
			dragging = NOTDRAGGING;

}

 void __fastcall TMissionEditor::SB_Hospital_FilterClick(TObject *)
 {
	if (SB_Hospital_Filter->Down == true)
	{
		staticbands [BritHistoricBANDNum].visible = true;
	}else
	{
		staticbands [BritHistoricBANDNum].visible = false;
	}
	PaintRefresh();

 }

void __fastcall TMissionEditor::SB_HQ_FilterClick(TObject *)

 {
	if (SB_HQ_Filter->Down == true)
	{
		staticbands [SectorOpsBANDNum].visible = true;
		staticbands [NavalBaseBANDNum].visible = true;
	}else
	{
		staticbands [SectorOpsBANDNum].visible = false;
		staticbands [NavalBaseBANDNum].visible = false;
    }
	PaintRefresh();

 }

void __fastcall TMissionEditor::SB_BridgeFilterClick(TObject *)
{
	if (SB_BridgeFilter->Down == true)
	{
		staticbands [BritBridgeBANDNum].visible = true;
    }else
	{
		staticbands [BritBridgeBANDNum].visible = false;
	}
	PaintRefresh();	
  
	                 
}
void __fastcall TMissionEditor::SB_AAA_FilterClick(TObject *)
{
	if (SB_AAA_Filter->Down == true)
	{
		staticbands [BritAAASiteBANDNum].visible = true;
		staticbands [BritAAALargeBANDNum].visible = true;
		staticbands [GermAAASiteBANDNum].visible = true;
    }else
    {
		staticbands [BritAAASiteBANDNum].visible = false;
		staticbands [BritAAALargeBANDNum].visible = false;
		staticbands [GermAAASiteBANDNum].visible = false;
    }
	PaintRefresh();	


}
void __fastcall TMissionEditor::SB_Art_FilterClick(TObject *)
{
	if (SB_Art_Filter->Down == true)
	{
		staticbands [AfHangarBANDNum].visible = true;
		staticbands [AfStaffBANDNum].visible = true;
    }else
	{
		staticbands [AfHangarBANDNum].visible = false;
		staticbands [AfStaffBANDNum].visible = false;
    }
	PaintRefresh();


}
	void __fastcall TMissionEditor::SB_Event_FilterClick(TObject *)
{
	if (SB_Event_Filter->Down == true)
	{
		staticbands [LandscapeBANDNum].visible = true;
		LandscapeVisible |= EVENTVISIBLE;
	}else
	{
		LandscapeVisible = LandscapeVisible & ~(EVENTVISIBLE);
	}
	PaintRefresh();

}
void __fastcall TMissionEditor::SB_Group_FilterClick(TObject *)
{
	if (SB_Group_Filter->Down == true)
	{
		staticbands [MissileBANDNum].visible = true;
	}else
	{
		staticbands [MissileBANDNum].visible = false;
	}
	PaintRefresh();

}

void __fastcall TMissionEditor::SB_Single_FilterClick(TObject *)
{
	if (SB_Single_Filter->Down == true)
	{
		staticbands [LandscapeBANDNum].visible = true;
		LandscapeVisible |= SINGLEVISIBLE;
	}else
	{
		LandscapeVisible = LandscapeVisible & ~(SINGLEVISIBLE);
	}
	PaintRefresh();

}

void __fastcall  TMissionEditor::SB_Bl_FilterClick(TObject *)
 {
	if (SB_Bl_Filter->Down == true)
	{
		staticbands [AfStoresBANDNum].visible = true;
		staticbands [AfFieldBANDNum].visible = true;
	}else
	{
		staticbands [AfStoresBANDNum].visible = false;
		staticbands [AfFieldBANDNum].visible = false;
	}
	PaintRefresh();

 }
void __fastcall  TMissionEditor::SB_Ac_FilterClick(TObject *)
 {
	if (SB_Ac_Filter->Down == true)
	{
		staticbands [SagBANDNum].visible = true;
		staticbands [RealAcBANDNum].visible = true;
    }else
    {
		staticbands [SagBANDNum].visible = false;
		staticbands [RealAcBANDNum].visible = false;
    }
	PaintRefresh();


 }
void __fastcall  TMissionEditor::FormCoords(int X,int Y,FormId form,int& formX,int& formY,int formW,int formH)
{
	if ((int)formposninfo[form].type == (int)POSN_OPPOSITE)
    {
		if (X < (ScrollBox->HorzScrollBar->Position + Screen->Width/2))
			X = Screen->Width/2;
		else
			X = 0;
    	if (Y < (ScrollBox->VertScrollBar->Position+Screen->Height/2))
			Y = Screen->Height/2;
        else
        	Y = 0;

		formX = X + (Screen->Width/2-formW)/2;
    	formY = Y + (Screen->Height/2-formH)/2;
        
    }else if ((int)formposninfo[form].type == (int)POSN_CENTER)
    {
    	formX = (Screen->Width-formW)/2;
    	formY = (Screen->Height-formH)/2;

    }
    formposninfo[form].x = formX;
    formposninfo[form].y = formY;
    formposninfo[form].type = POSN_USER;
}
void __fastcall TMissionEditor::SB_A_AAAClick(TObject *)
{
	ResetSpeedButtons();
	SB_A_AAA->Down = true;
	currtransient = T_AAA;
	currtransientshape = SB_A_AAA->Tag;
	CurrNationality = ALLIES;


	SB_AAA_Filter->Down = true;
	staticbands [BritAAASiteBANDNum].visible = true;
	staticbands [GermAAASiteBANDNum].visible = true;
	PaintRefresh();
}
void __fastcall TMissionEditor::SB_CP_AAAClick(TObject *)
{
	ResetSpeedButtons();
	SB_CP_AAA->Down = true;
	currtransient = T_AAA;
	currtransientshape = SB_CP_AAA->Tag;
	CurrNationality = CENTRALPOWERS;

	SB_AAA_Filter->Down = true;
	staticbands [BritAAASiteBANDNum].visible = true;
	staticbands [GermAAASiteBANDNum].visible = true;
	PaintRefresh();

}
void __fastcall TMissionEditor::SB_A_BatteryClick(TObject *)
{
	ResetSpeedButtons();
	SB_A_Battery->Down = true;
	currtransient = T_BATTERY;
	currtransientshape = SB_A_Battery->Tag;
	CurrNationality = ALLIES;

	PaintRefresh();
}
void __fastcall TMissionEditor::SB_A_TruckClick(TObject *)
{
	ResetSpeedButtons();
	SB_A_Truck->Down = true;
	currtransient = T_TRUCK;
	currtransientshape = SB_A_Truck->Tag;
	CurrNationality = ALLIES;

	SB_Truck_Filter->Down = true;
	staticbands [BritMobileBANDNum].visible = true;
	staticbands [GermMobileBANDNum].visible = true;
	MobilesVisible |=TRUCKSVISIBLE;
	PaintRefresh();
}
void __fastcall TMissionEditor::SB_CP_BatteryClick(TObject *)
{
	ResetSpeedButtons();
	SB_CP_Battery->Down = true;
	currtransient = T_BATTERY;
	currtransientshape = SB_CP_Battery->Tag;
	CurrNationality = CENTRALPOWERS;

	PaintRefresh();
}
void __fastcall TMissionEditor::SB_CP_TruckClick(TObject *)
{
	ResetSpeedButtons();
	SB_CP_Truck->Down = true;
	currtransient = T_TRUCK;
	currtransientshape = SB_CP_Truck->Tag;
	CurrNationality = CENTRALPOWERS;

	SB_Truck_Filter->Down = true;
	staticbands [BritMobileBANDNum].visible = true;
	staticbands [GermMobileBANDNum].visible = true;
	MobilesVisible |=TRUCKSVISIBLE;
	PaintRefresh();
}
void __fastcall TMissionEditor::SB_A_TrainClick(TObject *)
{
	ResetSpeedButtons();
	SB_A_Train->Down = true;
	currtransient = T_TRAIN;
	currtransientshape = SB_A_Train->Tag;
	CurrNationality = ALLIES;

	MobilesVisible |=TRAINSVISIBLE;
	PaintRefresh();
}
void __fastcall TMissionEditor::SB_CP_TrainClick(TObject *)
{
	ResetSpeedButtons();
	SB_CP_Train->Down = true;
	currtransient = T_TRAIN;
	currtransientshape = SB_CP_Train->Tag;
	CurrNationality = CENTRALPOWERS;

	MobilesVisible |=TRAINSVISIBLE;
	PaintRefresh();
}
void __fastcall TMissionEditor::SB_A_TroopsClick(TObject *)
{
	ResetSpeedButtons();
	SB_A_Troops->Down = true;
	currtransient = T_TROOP;
	currtransientshape = SB_A_Troops->Tag;
	CurrNationality = ALLIES;

	MobilesVisible |=TROOPSVISIBLE;

	PaintRefresh();


}
void __fastcall TMissionEditor::SB_CP_TroopsClick(TObject *)
{
	ResetSpeedButtons();
	SB_CP_Troops->Down = true;
	currtransient = T_TROOP;
	currtransientshape = SB_CP_Troops->Tag;
	CurrNationality = CENTRALPOWERS;

	MobilesVisible |=TROOPSVISIBLE;
	PaintRefresh();

}
void __fastcall TMissionEditor::SB_EventClick(TObject *)
{
	ResetSpeedButtons();
	SB_Event->Down = true;
	currtransient = T_EVENT;
	currtransientshape = NULL;

	SB_Event_Filter->Down = true;
	LandscapeVisible |= EVENTVISIBLE;
	staticbands [LandscapeBANDNum].visible = true;
	PaintRefresh();
}
void __fastcall TMissionEditor::SB_SingleClick(TObject *)
{
	ResetSpeedButtons();
	SB_Single->Down = true;
	currtransient = T_SINGLEPOPULATE;
	LandscapeVisible |= SINGLEVISIBLE;
	staticbands [LandscapeBANDNum].visible = true;
	currtransientshape = SB_Single->Tag;
	SB_Single_Filter->Down = true;
	PaintRefresh();

}
void __fastcall TMissionEditor::SB_GroupClick(TObject *)
{
	ResetSpeedButtons();
	SB_Group->Down = true;
	currtransient = T_GROUPPOPULATE;
	staticbands [MissileBANDNum].visible = true;
	currtransientshape = SB_Group->Tag;
	SB_Group_Filter->Down = true;
	PaintRefresh();

}
void __fastcall TMissionEditor::CampaignPlayerClick(TObject *)
{

}
void __fastcall TMissionEditor::FillComboBox(int min, int max, TComboBox* combobox, int index)
{
	char buff[50];
	SWord j = 0;

	combobox->Items->Clear();

	while ((min+j) <= max)
	{
		LoadString(HInstance,min+j,buff,sizeof(buff));
		combobox->Items->Add(buff);
		j++;
	}

	combobox->ItemIndex =   index;

}
void __fastcall TMissionEditor::PartFillComboBox(EnumListNames list, int max, TComboBox* combobox, int index, int* ctrlarray)
{
	combobox->Items->Clear();
	for (int k=-1,j=0;j<max;j++)
		if	(ctrlarray==NULL || ctrlarray[j] != -1)
		{
			combobox->Items->Add(GetList(list).Translate(j));
			k++;
			if  (j == index)
				combobox->ItemIndex =   k;
		}
	if (combobox->ItemIndex == -1)
		combobox->ItemIndex =   0;
}

void __fastcall TMissionEditor::PartFillComboBox(int min, int max, TComboBox* combobox, int index, int* ctrlarray)
{
	char buff[50];
	SWord j = 0,k=-1;

	combobox->Items->Clear();

	while ((min+j) <= max)
	{
		if	(ctrlarray[j] != -1)
		{
			LoadString(HInstance,min+j,buff,sizeof(buff));
			combobox->Items->Add(buff);
			k++;
			if  (j == index)
				combobox->ItemIndex =   k;
		}
		j++;
	}
 if (combobox->ItemIndex == -1)
	combobox->ItemIndex =   0;


}

int __fastcall TMissionEditor::FindOrginalIndex(int min, int max,int index,int* ctrlarray)
{
	SWord j = 0;
    if (ctrlarray)
		while ((min+j) <= max)
		{
			if (ctrlarray[j] == index)
				return (j);
			j++;

		}
    else
    	return	index+min;
	return (0);
}

void __fastcall TMissionEditor::SetFindingStaticMode(int method)
{
	findingstatic = method;
	switch (method)
	{
		case	SETTARGETEVENTVAR:
		{
			SelectTarget->Show();
			break;
		}
		case	SETSQUADHOMEBASE:
		case	SETAIRFIELD:
		case	SETTAKEOFFPOINT:
		case	SETENEMYHOMEBASE:
		case	SETHOMEBASE:
		case	SETHOMEBASEEVENTVAR:
		{
		staticbands [RAF_FighterAFBANDNum].visible = true;
		staticbands [RAF_BomberAFBANDNum].visible = true;
		staticbands [RAF_CoastalAFBANDNum].visible = true;
		staticbands [LUF_FighterLF2BANDNum].visible = true;
		staticbands [LUF_FighterLF3BANDNum].visible = true;
		staticbands [LUF_BomberLF2BANDNum].visible = true;
		staticbands [LUF_BomberLF3BANDNum].visible = true;
		SB_Af_Filter->Down = true;
			SelectAirfield->Show();
			PaintRefresh();
		}
		break;
		case	SETSUPERGROUP:
		{
			SB_SuperGroupFilter->Down = true;
			SB_AllDown();

			PaintRefresh();
			break;
		}

		case	SETMAINOBJECTIVE:
		case	SETSUBOBJECTIVE:
		case	SETWP1:
		case	SETWP2:
		case	SETWP3:
		case	SETWAYPOINT:
		{
			SelectTarget->Show();
			break;
		}

	}
}
void __fastcall TMissionEditor::MissionObjectivesClick(TObject *)
{
	  MissionObjectivesForm->OpenForm();
}
void __fastcall TMissionEditor::SB_AllDown()
{
		SB_Settlement_Filter->Down = true;
		SB_Af_Filter->Down = true;
		SB_BridgeFilter->Down = true;
		SB_HQ_Filter->Down = true;
		SB_SupplyFilter->Down = true;
		SB_Hospital_Filter->Down = true;
		SB_Single_Filter->Down = true;
		SB_Event_Filter->Down = true;
		SB_Group_Filter->Down = true;
		SB_Ac_Filter->Down = true;
		SB_Bl_Filter->Down = true;
		SB_Art_Filter->Down = true;
		SB_Truck_Filter->Down = true;
		SB_Train_Filter->Down = true;
		SB_Tank_Filter->Down = true;
		SB_AAA_Filter->Down = true;
		SB_Troops_Filter->Down = true;
		SB_Route_Filter->Down = true;
		MobilesVisible = ALLVISIBLE;
		LandscapeVisible = ALLVISIBLE;

		for(SWord i = 0; i < (int)MaxBANDNum;i++)
			staticbands [i].visible = true;
}
void __fastcall TMissionEditor::SB_AllClick(TObject *)
{
	if (SB_All->Down == true)
	{
		SB_AllDown();
	}else
	{
		SB_Settlement_Filter->Down = false;
		SB_Af_Filter->Down = false;
		SB_BridgeFilter->Down = false;
		SB_HQ_Filter->Down = false;
		SB_SupplyFilter->Down = false;
		SB_Hospital_Filter->Down = false;
		SB_Single_Filter->Down = false;
		SB_Event_Filter->Down = false;
		SB_Group_Filter->Down = false;
		SB_Ac_Filter->Down = false;
		SB_Bl_Filter->Down = false;
		SB_Art_Filter->Down = false;
		SB_Truck_Filter->Down = false;
		SB_Train_Filter->Down = false;
		SB_Tank_Filter->Down = false;
		SB_AAA_Filter->Down = false;
		SB_Troops_Filter->Down = false;
		SB_Route_Filter->Down = false;
		MobilesVisible = 0;
	  	LandscapeVisible = 0;
		for(SWord i = 0; i < (int)MaxBANDNum;i++)
			staticbands [i].visible = false;
	}
	PaintRefresh();

}
void __fastcall TMissionEditor::FileSavePilotsClick(TObject *)
{

}
void __fastcall TMissionEditor::FileLoadPilotsClick(TObject *)
{

}
void __fastcall TMissionEditor::SB_Truck_FilterClick(TObject *)
{
	if (SB_Truck_Filter->Down == true)
	{
		MobilesVisible = MobilesVisible | (TRUCKSVISIBLE);
		staticbands [BritMobileBANDNum].visible = true;
		staticbands [GermMobileBANDNum].visible = true;
	}else
	{
		MobilesVisible = MobilesVisible & ~(TRUCKSVISIBLE);
	}
	PaintRefresh();


}
void __fastcall TMissionEditor::SB_Train_FilterClick(TObject *)
{
	if (SB_Train_Filter->Down == true)
	{
		MobilesVisible = MobilesVisible | TRAINSVISIBLE;
		staticbands [GermBoatBANDNum].visible = true;
		staticbands [BritBoatBANDNum].visible = true;
	}else
	{
		MobilesVisible = MobilesVisible & ~(TRAINSVISIBLE);
		staticbands [GermBoatBANDNum].visible = true;
		staticbands [BritBoatBANDNum].visible = true;
	}
	PaintRefresh();


}
void __fastcall TMissionEditor::SB_Tank_FilterClick(TObject *)
{
	if (SB_Tank_Filter->Down == true)
	{
		staticbands [CLRadarBANDNum].visible = true;
		staticbands [CHRadarBANDNum].visible = true;
	}else
	{
		staticbands [CLRadarBANDNum].visible = false;
		staticbands [CHRadarBANDNum].visible = false;
	}
	PaintRefresh();
}

void __fastcall TMissionEditor::ReservePoolClick(TObject *)
{
}

void __fastcall TMissionEditor::SetCaption(char* campaignname, char* missionname)
{
	char buff[200];

		LoadString(HInstance,TEXT_MISSIONEDITTING,buff,sizeof(buff));
		strcat(buff,missionname);
		MissionEditor->Caption =  buff;

}
void __fastcall TMissionEditor::SetMissionMode(bool missionmode)
{
	char buff[50];
	char campname[50];

	{
		CampaignMenu->Visible = false;
		MissionInit->Visible = true;
		LoadString(HInstance,TEXT_MISSION,buff,sizeof(buff));
		MissionEditor->SetCaption("",buff);

		LoadString(HInstance,TEXT_NEWSINGLEMISSION,buff,sizeof(buff));
		NewMissionMenu->Caption = buff;
		LoadString(HInstance,TEXT_OPENSINGLEMISSION,buff,sizeof(buff));
		FileOpenMission->Caption = buff;
		LoadString(HInstance,TEXT_SAVESINGLEMISSION,buff,sizeof(buff));
		FileSaveMission->Caption = buff;

	}

 }
void __fastcall TMissionEditor::CampaignInitClick(TObject *)
{

}
void __fastcall TMissionEditor::MissionInitClick(TObject *)
{
}

void __fastcall TMissionEditor::FileOpenMissionClick(TObject *Sender)
{
	BfieldForm->LoadNewClick(true);
}

void __fastcall TMissionEditor::NewMissionMenuClick(TObject *Sender)
{
	BfieldForm->LoadNewClick(false);
}

void __fastcall TMissionEditor::FileSaveMissionClick(TObject *)
{
	BfieldForm->SaveMission(bfieldbeingfilled);
}

void __fastcall TMissionEditor::metricClick(TObject *)
{

	char buff[200];

		Configure_Units = METRIC;
		imperial->Checked = false;
		metric->Checked = true;
	    mixed->Checked = false;
		LoadString(HInstance,TEXT_UNITSMETRIC,buff,sizeof(buff));
		ConfigureUnits->Caption = buff;


}
void __fastcall TMissionEditor::imperialClick(TObject *)
{
	char buff[200];
		LoadString(HInstance,TEXT_UNITSIMPERIAL,buff,sizeof(buff));
		Configure_Units = IMPERIAL;
		imperial->Checked = true;
		metric->Checked = false;
        mixed->Checked = false;
		ConfigureUnits->Caption = buff;

}
void __fastcall TMissionEditor::SetMobile(bool option)
{
	char buff[200];
	if (option)
	{
		Stationary->Checked = false;
		Mobile->Checked = true;
		LoadString(HInstance,TEXT_VEHICLEMOBILE,buff,sizeof(buff));
	}else
	{
		Stationary->Checked = true;
		Mobile->Checked = false;
		LoadString(HInstance,TEXT_VEHICLESTATIC,buff,sizeof(buff));
	}
	ConfigureVehicles->Caption = buff;
}
void __fastcall TMissionEditor::MobileClick(TObject *)
{
	SetMobile (true);
}
void __fastcall TMissionEditor::StationaryClick(TObject *)
{
	SetMobile (false);

}
UniqueID __fastcall TMissionEditor::FindDefaultAirfield(SWord nationality)
{
	ItemBasePtr i;
	UidBandNum start;
	UniqueID currUID;


	if ((int)nationality == (int)NAT_BLUE)
		start = LUF_FighterLF2BANDNum;
	else
		start = RAF_FighterAFBANDNum;


	for(currUID = UniqueID(staticbands [start].startband);
			(((int)currUID) < ((int)staticbands [start].endband));
				currUID=(UniqueID)((int)currUID+1)
				)
   {
		i=Persons2::ConvertPtrUID(UniqueID(currUID));
		if  (i)
			return ( (UniqueID) currUID);
   }
		i=Persons2::ConvertPtrUID(UniqueID(currUID));
		if  (i)
			return ( (UniqueID) currUID);

	return ( (UniqueID) staticbands [start].startband);
}

UniqueID __fastcall TMissionEditor::FindAirfield(SWord nationality,int region)
{
	ItemBasePtr i;
	UniqueID preferredbase;

	return(FindDefaultAirfield(nationality));

}
void __fastcall TMissionEditor::CheckHomeBase()
{
	CheckHomeBase(
                	0,currhomebase,currhomebase,0

					);
}

void __fastcall TMissionEditor::CheckHomeBase(int fnat,UniqueID& fhome,UniqueID& ehome,int region)
{
	ItemBasePtr i;
	char buff[50];
	UniqueIDBand	homeband;
	UniqueID homeaf;

	if (!Persons2::ConvertPtrUID(fhome))
    	fhome=FindAirfield(0,0);

}

void __fastcall TMissionEditor::ddmmyyClick(TObject *)
{
	char buff[200];

		mmddyy->Checked = false;
		ddmmyy->Checked = true;
		LoadString(HInstance,TEXT_DDMMYY,buff,sizeof(buff));
		Date->Caption = buff;

}
void __fastcall TMissionEditor::mmddyyClick(TObject *)
{
	char buff[200];

		mmddyy->Checked = true;
		ddmmyy->Checked = false;
		LoadString(HInstance,TEXT_MMDDYY,buff,sizeof(buff));
		Date->Caption = buff;

}
void __fastcall TMissionEditor::SMOpenClick(TObject *)
{
				if (!currwp)
				{
					if (currtemplateitem)
							StaticForm->OpenForm();
					else
						ShowItemDialog(rightX,rightY);
				}else
				{
					WayPointForm->ShowWpDialog(rightX,rightY);
				}

}
void __fastcall TMissionEditor::SMDeleteClick(TObject *)
{
	if (!currwp)
	{
		if (currtemplateitem)
			MessageBeep(MB_ICONEXCLAMATION);	
		else
			AcItemForm->DeleteCurrTransItem();
	}else
	{
		WayPointForm->WpDelete();
	}
	MissionEditor->PaintRefresh();

}
void __fastcall TMissionEditor::SMScaleClick(TObject *)
{
	ScaleX = rightX;
	ScaleY = rightY;
	MissionEditor->PaintRefresh();
}

void __fastcall TMissionEditor::SMMoveToClick(TObject *)
{

	MoveToEdit(rightX,rightY);


}

void __fastcall TMissionEditor::MoveToEdit(int X, int Y)
{


	info_itemS* I=*Persons2::ConvertPtrUID(currobj);
	info_waypoint* W=NULL;
	int 	x,y;
	if (I->Status.size>=MOBILESIZE)
	{
			x=I->World.X;
			y=I->World.Z;
			ScreenPosition(x,y);
			int deltax = x - X;
			int deltay = y - Y;


					deltax = MulScaleFactor(deltax);
					deltay = MulScaleFactor(deltay);

			UniqueID thiswp;
			info_grndgrp* t=*I;
			thiswp = t->wpref;
			do{
					W=*Persons2::ConvertPtrUID(thiswp);
					info_waypoint* P;
					if (	(W->target.Evaluate() ==ENABLE_COMPLEX_VAL)
						&&	(!W->events)
						)

					{
						W->World.X += deltax;
						W->World.Z -= deltay;

						W->position[0][0] = W->World.X;
						W->position[0][2] = W->World.Z;
						W->position.EvalW(W->World);
						if (W->prevwp)
						{
							P=*Persons2::ConvertPtrUID(W->prevwp);
							if (P->events)
							{
								WayPointForm->ReposEventWp(W->prevwp);
							}
						}
					}
					thiswp=W->nextwp;
			}while(thiswp);

	}
	MissionEditor->PaintRefresh();
	Editting = NOTEDITTING;

}
bool __fastcall TMissionEditor::CopyEdit(int X, int Y)
{
	int			mapx,mapy,mapz;

	Editting = NOTEDITTING;
	info_itemS* i=*Persons2::ConvertPtrUID(currobj);
	info_airgrp*	ac;
	UniqueIDBand	uidband;      
	uidband = Persons2::getbandfromUID(currobj);
	mapx=i->World.X;
	mapy=i->World.Y;
	mapz=i->World.Z;
	ScreenPosition(mapx,mapz);
	ShapeNum s = i->shape.Evaluate(2);
			GetDragLine(D_A,X,Y);
			if (AcTarget)
			{
				i->position.MakeRelWorldPos(AcTarget);
				i->position[1][0]=0;
				i->position[1][1]=0;
				i->position[1][2]=0;
				i->position.EvalW(i->World);
				i->World.X+=zoomiconsize;		
				i->World.Z-=zoomiconsize;		
			}                             
			else
			{
				i->position[0][0]=X;
				i->position[0][2]=Y;
				i->position.EvalW(i->World);
			}
			AcTarget=UID_Null;

	UniqueID  srcobj=currobj;
	int	avail_item = 0;
	int	reqd_item = 0;

	{

		switch(i->Status.size)
		{
			case	AIRSTRUCSIZE:
				if (TopInitAc(mapx,mapy,mapz,uidband,uidband,s,s))
				{
						info_airgrp*	ac2=*Persons2::ConvertPtrUID(MissionEditor->currobj);

						{
							if ((int)ac->nat == (int)NAT_RED)
								RedAcCnt -= (int)ac2->inform.Evaluate();
							else
								BlueAcCnt -= (int)ac2->inform.Evaluate();
						}
						ac2->skill = ac->skill.Clone();
						ac2->morale = ac->morale.Clone();
						ac2->character = ac->character.Clone();
						ac2->inwing = ac->inwing.Clone();
							ac2->inform = ac->inform.Clone();
						ac2->form = ac->form.Clone();
						ac2->type = ac->type.Clone();
						ac2->nat = ac->nat.Clone();
						ac2->vel = ac->vel.Clone();
						ac2->homebase  = ac->homebase.Clone();
						ac2->bombs     = ac->bombs.Clone();
						if ((int)ac->nat == (int)NAT_RED)
						   RedAcCnt += (int)ac2->inform.Evaluate();
					   else
							BlueAcCnt += (int)ac2->inform.Evaluate();
					CopyWayPoints(currobj,srcobj);
				}
			break;
			case	MOBILESIZE:
				if (TopInitMobile(mapx,mapz,uidband,uidband,s,s))
				{
					info_grndgrp*	mob2=*Persons2::ConvertPtrUID(MissionEditor->currobj);
					info_grndgrp*	mob=*i;
					mob2->inform = mob->inform.Clone();
					mob2->form = mob->form.Clone();
					mob2->type = mob->type.Clone();
					mob2->nat = mob->nat.Clone();
					mob2->vel = mob->vel.Clone();
					CopyWayPoints(currobj,srcobj);
				}
			break;
			case    ITEMSIZE:
				if (!i->events)
					TopInitStatic(mapx,0,mapz,uidband,uidband,s,s);
				else
				{
					if (TopInitStatic(mapx,0,mapz,LandscapeBAND,LandscapeBAND,EMPTY,EMPTY))
					{
						info_itemS* E=*Persons2::ConvertPtrUID(currobj);
						E->events=new info_event;
					}
				}
			break;
		}
   }

}

void __fastcall TMissionEditor::FileMenuClick(TObject *)
{
	InMenu = true;
	WayPointForm->Close();
		NewMissionMenu->Enabled=true;

	if (currobj)
	{
		Move->Enabled = true;
		Copy->Enabled = true;
	}else
	{
		Move->Enabled = false;
		Copy->Enabled = false;
	}

	if 	(currtransientshape == NULL)
		currshape->Enabled = false;
	else
		currshape->Enabled = true;
}
void __fastcall TMissionEditor::SMCopyClick(TObject *)
{
	if (CopyEdit(rightX,rightY))
		MoveToEdit(rightX,rightY);

}
void __fastcall TMissionEditor::CopyClick(TObject *)
{
		Editting = EDITCOPY;

}

void __fastcall TMissionEditor::MainMenuCopyEdit(int X,int Y)
{
	int srcx,srcy;
	if (currobj)
	{
		info_itemS* I=*Persons2::ConvertPtrUID(currobj);
				srcx=I->World.X;
				srcy=I->World.Z;
				ScreenPosition(srcx,srcy);
	
				WorldPosition(X,Y);
		if (I->position[0].Evaluate() != ENABLE_COMPLEX_VAL)
		{
			AcTarget = I->position[0].Evaluate();
			I->position[0]= ENABLE_COMPLEX_VAL;		
		}		
		else
			AcTarget=UID_Null;
					
				I->position[0][0]=X;
				I->position[0][2]=Y;
				I->position.EvalW(I->World);
				if (CopyEdit(srcx,srcy))
					MoveToEdit(srcx,srcy);
	}	
}

void __fastcall TMissionEditor::MainMenuMoveToEdit(int X,int Y)
{
	int srcx,srcy;
	if (currobj)
	{
		info_itemS* I=*Persons2::ConvertPtrUID(currobj);
		if (I->Status.size>=MOBILESIZE)
		{
				srcx=I->World.X;
				srcy=I->World.Z;
				ScreenPosition(srcx,srcy);
	
				WorldPosition(X,Y);
		if (I->position[0].Evaluate() != ENABLE_COMPLEX_VAL)
		{
			AcTarget = I->position[0].Evaluate();
			I->position[0]= ENABLE_COMPLEX_VAL;		
		}		
		else
			AcTarget=UID_Null;
				
				
				I->position[0][0]=X;
				I->position[0][2]=Y;
				I->position.EvalW(I->World);
				MoveToEdit(srcx,srcy);
		}
	}
}

void __fastcall TMissionEditor::SB_Troops_FilterClick(TObject *)
{
	if (SB_Troops_Filter->Down == true)
	{
		MobilesVisible = MobilesVisible | (TROOPSVISIBLE);
	}else
	{
		MobilesVisible = MobilesVisible & ~(TROOPSVISIBLE);
	}
	PaintRefresh();


}
int __fastcall TMissionEditor::ValidEdit(TEdit *editbox)
{
	int value = 0;
   char	chknumber[50];

	if (!(editbox->Text.IsEmpty()))
   {
		editbox->GetTextBuf(chknumber,sizeof(chknumber));
	int i =0;
	bool isnum = true;
	while (chknumber[i] != 0)
	{
		if ((i == 0)
			&& ((chknumber[i] == '-')
				|| (chknumber[i] != '+')
			   )
			)   	
		{
			i++;
		}else
		{	
			if ((chknumber[i] <'0') || (chknumber[i] > '9')
				)
				isnum = false;
			i++;
		}	
	}
	if (isnum)
		value = StrToInt(editbox->Text);

   }
   editbox->Text = IntToStr(value);
   return(value);
}

void __fastcall TMissionEditor::CopyWayPoints(UniqueID destobj,UniqueID srcobj)
{
	info_waypoint*	destwp;
	info_waypoint*	srcwp;
	info_grndgrp* src=*Persons2::ConvertPtrUID(srcobj);
	info_grndgrp* dest=*Persons2::ConvertPtrUID(destobj);

	if ( WPsusedbycurrobj() > (WayPointMax - WayPointCnt))
	{
		MessageBeep(MB_ICONEXCLAMATION);	
	}else
	{
		if (dest->wpref)
		{
			destwp=*Persons2::ConvertPtrUID(dest->wpref);
			delete destwp;
			Persons2::delUID(dest->wpref);
		}
	
		UniqueID*	destur=(UniqueID*)&(UWord&)dest->wpref;
		UniqueID	srcu=src->wpref;
		UniqueID	lastwp=UID_Null;
	
	   while(srcu)
	   {
			destwp=new info_waypoint;
			destwp->bfieldindex=bfieldbeingfilled;
			destwp->SGT = loadedsupergroup[supergroupbeingfilled].uid;

			destwp->prevwp=lastwp;
			lastwp =
				*destur=
					destwp->uniqueID.count=Persons2::assignuid(WayPointBAND);
			IncWayPointandCheck();	
			Persons2::tabulateUID(destwp);
			destwp->owner=destobj;
			destur=(UniqueID*)&(UWord&)destwp->nextwp;
	
			srcwp=*Persons2::ConvertPtrUID(srcu);
			destwp->uid   =srcwp->uid.Clone();
			destwp->etah  =srcwp->etah		.Clone();
			destwp->etam  =srcwp->etam      .Clone();
			destwp->etas  =srcwp->etas      .Clone();
			destwp->position=srcwp->position.Clone();
			destwp->vel   =srcwp->vel       .Clone();
			destwp->target=srcwp->target    .Clone();
			destwp->wpact =srcwp->wpact     .Clone();
			destwp->range =srcwp->range     .Clone();
			destwp->rangeispercent=srcwp->rangeispercent;
			destwp->World=srcwp->World;
			srcu=srcwp->nextwp;
	
	   }
	   *destur=UID_Null;
		MissionEditor->currwp = UID_Null;
	}
}

void __fastcall TMissionEditor::ChangeTag(int index, int shapeL)
{
	SWord	shape=shapeL;

	switch(index)
	{
		case	AFLAKSHAPEGROUP:
		{
			if (currtransientshape ==  SB_A_AAA->Tag)		
				currtransientshape = shape;
			SB_A_AAA->Tag = shape;
			break;
		}
		case	CPFLAKSHAPEGROUP:
		{
			if (currtransientshape ==  SB_CP_AAA->Tag)		
				currtransientshape = shape;
			SB_CP_AAA->Tag = shape;  
			break;
		}
		case	ABATTSHAPEGROUP:
		{
			if (currtransientshape ==  SB_A_Battery->Tag)		
				currtransientshape = shape;
			SB_A_Battery->Tag = shape;      
			break;
		}
		case	CPBATTSHAPEGROUP:
		{
			if (currtransientshape ==  SB_CP_Battery->Tag)		
				currtransientshape = shape;
			SB_CP_Battery->Tag = shape;            
			break;
		}
		case	TRUCKSHAPEGROUP:
		{
			if (currtransientshape ==  SB_A_Truck->Tag)		
				currtransientshape = shape;
			if (currtransientshape ==  SB_CP_Truck->Tag)		
				currtransientshape = shape;
			SB_A_Truck->Tag = shape;             
			SB_CP_Truck->Tag = shape;
			break;
		}
		case	TROOPSHAPEGROUP:
		{
			if (currtransientshape ==  SB_A_Troops->Tag)		
				currtransientshape = shape;
			if (currtransientshape ==  SB_CP_Troops->Tag)		
				currtransientshape = shape;
			SB_A_Troops->Tag = shape;             
			SB_CP_Troops->Tag = shape;
			break;
		}
		case	TRAINSHAPEGROUP:
		{
			if (currtransientshape ==  SB_A_Train->Tag)		
				currtransientshape = shape;      
			if (currtransientshape ==  SB_CP_Train->Tag)		
				currtransientshape = shape;      
			SB_A_Train->Tag = shape;        
			SB_CP_Train->Tag = shape;
			break;
		}
		case	GROUPSHAPEGROUP:
		{
			if (currtransientshape ==  SB_Group->Tag)		
				currtransientshape = shape;      
			SB_Group->Tag = shape;          
			break;
		}
		case	SINGLESHAPEGROUP:
		{
			if (currtransientshape ==  SB_Single->Tag)		
				currtransientshape = shape;      
			SB_Single->Tag = shape;            
			break;
		}
		case		BTANKGROUP:
		{
			break;
		}
		case		GTANKGROUP:
		{
			break;
		}
		case		ABALLGROUP:
		{
			break;
		}
		case		GBALLGROUP:
		{
			break;
		}
	};
}

void __fastcall TMissionEditor::currshapeClick(TObject *)
{
		CurrShape->OpenForm();
}

void __fastcall TMissionEditor::SB_WorldTemplateClick(TObject *)
{

}
void __fastcall TMissionEditor::HelpTopicsClick(TObject *)
{
	Application->HelpCommand(HELP_FINDER,0);

}
void __fastcall TMissionEditor::MakePlayerAc(bool option)
{
}
bool __fastcall TMissionEditor::PlayerAcPresent()
{
		return(true);
}

inline	int	operator	| (int i,ios::open_mode j)	{return int(i)|int(j);}
inline	int	operator	| (ios::open_mode i,ios::open_mode j)	{return int(i)|int(j);}
inline	int	operator	+ (ios::open_mode i,ios::open_mode j)	{return int(i)|int(j);}
inline	int	operator	+ (int i,ios::open_mode j)	{return int(i)|int(j);}
inline operator <=	(char i,TFileAttr j)	{return int(i)<=int(j);}
inline operator >=	(char i,TFileAttr j)	{return int(i)>=int(j);}
inline operator <=	(TFileAttr i,char j)	{return int(i)<=int(j);}
inline operator >=	(TFileAttr i,char j)	{return int(i)>=int(j);}
inline operator /	(TFileAttr i,char j)	{return int(i)/int(j);}
inline operator %	(TFileAttr i,char j)	{return int(i)%int(j);}

void __fastcall TMissionEditor::EditMissionSrc1Click(TObject *)
{
	EditMissionSrc1->Checked=!EditMissionSrc1->Checked;
}

void __fastcall TMissionEditor::mixedClick(TObject *)
{
	char buff[200];

		Configure_Units = MIXED;
		imperial->Checked = false;
		metric->Checked = false;
	  mixed->Checked = true;
		LoadString(HInstance,TEXT_UNITSMIXED,buff,sizeof(buff));
		ConfigureUnits->Caption = buff;
}

void __fastcall TMissionEditor::ResetTargetWayPoints()
{
	int	currwpback = currwp;
	for(int wpUID = (int)WayPointBAND;wpUID < (int)WayPointBANDEND;wpUID++)
	{
		info_waypoint* W=*Persons2::ConvertPtrUID((UniqueID)wpUID);
		if ((W)
			&&(W->target.Evaluate()!=ENABLE_COMPLEX_VAL)
			)
		{
			W->position.EvalW(W->World);
	  
			Coords3D& c=Persons2::ConvertPtrUID(UniqueID(W->target.Evaluate()))->World;
			W->World.X+=c.X+zoomiconsize;
			W->World.Z+=c.Z-zoomiconsize;
			currwp = wpUID;
			WayPointForm->PositionEvents();
			
		}
	}
	currwp = currwpback;
}                           

bool  __fastcall TMissionEditor::TodaysTarget(UniqueID currUID)
{
	bool	retval;
			retval =  false;
	return (retval);		
}       
void __fastcall TMissionEditor::DrawTarget(UniqueID currUID,int X, int Y)
{
   int XL = X - ICONW/2;
   int YT = Y - ICONW/2;

   CurrCanvas->Pen(psSolid,(Graphics::TColor)0x00ffff,2);
   CurrCanvas->MoveTo(X,YT+ICONW);
   CurrCanvas->LineTo(X,YT);
   CurrCanvas->MoveTo(XL,Y);
   CurrCanvas->LineTo(XL+ICONW,Y);

}

void __fastcall TMissionEditor::AboutClick(TObject *)
{
	AboutBox->ShowModal();
	
}
int  __fastcall TMissionEditor::WPsusedbycurrobj()
{
	ItemBasePtr b=Persons2::ConvertPtrUID(currobj);
	if (b->Status.size<MOBILESIZE)
		return 0;
	info_grndgrp* 	G=*b;
	info_waypoint* 	W;
	UniqueID		wp=	G->wpref;
	int				i=0;	
	   while(wp)
	   {
			W=*Persons2::ConvertPtrUID(wp);
			i++;
			wp=W->nextwp;
	
	   }
	return (i);		
}
void  __fastcall TMissionEditor::IncWayPointandCheck()
{	
	MissionEditor->WayPointCnt++;	
	DisableWPUsageifnecessary();
	
}																			 

void __fastcall TMissionEditor::FileExitClick(TObject *)
{
	Close();
}

void error_sayandquit( char	*error)	
{	
	Application->MessageBox(error,"Error",MB_OK+MB_ICONQUESTION);
	exit(1);
}
 
Error	&	Error::SayAndQuit(const char	*error, ... )
{
	va_list argptr;
	int cnt;
	char	buffer[1000];
	va_start(argptr, error);
	cnt = vsprintf(buffer, error, argptr);
	va_end(argptr);
	error_sayandquit(buffer);
	return(*this);
}

void __fastcall TMissionEditor::FormActivate(TObject *)
{
	MissionEditor->InMenu=true;
}
void __fastcall TMissionEditor::FormDeactivate(TObject *)
{
	if (WindowState != wsMaximized)
	{
		MissionEditor->InMenu=true;
	}
}
void __fastcall TMissionEditor::ItemCountClick(TObject *)
{
   	CountForm->OpenForm();
}
void __fastcall TMissionEditor::SecretCancelClick(TObject *)
{
}
void __fastcall TMissionEditor::FormClose(TObject *Sender, TCloseAction &Action)
{
	
	if (!BfieldForm->QuerySaveChanges())
			Action=caNone;
}
void __fastcall TMissionEditor::SMZoomInMapMaxClick(TObject *)
{
		oldzoom = zoom;
		zoom = ZOOMMAXMAP;

		SetZoomLabel();
		zoomiconsize=ZoomWorldIconSize();
		ResetTargetWayPoints();
		CentreSetScrollBars(rightX,rightY);
		PaintRefresh();
	
}
void __fastcall TMissionEditor::SMZoomInMaxClick(TObject *)
{
		oldzoom = zoom;
		zoom = ZOOMMAXABS;

		SetZoomLabel();
		zoomiconsize=ZoomWorldIconSize();
		ResetTargetWayPoints();
		CentreSetScrollBars(rightX,rightY);
		PaintRefresh();
	   
}
void __fastcall TMissionEditor::ViewZoomResetClick(TObject *)
{
		oldzoom = zoom;
		zoom = 200;

		SetZoomLabel();
		SetScrollBars();
		zoomiconsize=ZoomWorldIconSize();
		ResetTargetWayPoints();
		PaintRefresh();
	
}

void __fastcall TMissionEditor::N7Click(TObject *)
{
	
}
void __fastcall TMissionEditor::ZoomInMaxClick(TObject *)
{
		oldzoom = zoom;
		zoom = ZOOMMAXABS;

		SetZoomLabel();
		SetScrollBars();
		zoomiconsize=ZoomWorldIconSize();
		ResetTargetWayPoints();
		PaintRefresh();
	
}
void __fastcall TMissionEditor::ZoomInMapMaxClick(TObject *)
{
		oldzoom = zoom;
		zoom = ZOOMMAXMAP;

		SetZoomLabel();
		SetScrollBars();
		zoomiconsize=ZoomWorldIconSize();
		ResetTargetWayPoints();
		PaintRefresh();
	
}
void __fastcall TMissionEditor::Zoom2Click(TObject *Sender)
{
		oldzoom = zoom;
		zoom = ((TComponent*)Sender)->Tag;

		SetZoomLabel();
		if (rightX>=0)
			CentreSetScrollBars(rightX,rightY);
		else	
			SetScrollBars();
		SetScrollBars();
		zoomiconsize=ZoomWorldIconSize();
		ResetTargetWayPoints();
		PaintRefresh();
	
}
int	TMissionEditor::ZoomWorldIconSize()
{
	int	tlx=0,
		tly=0,
		brx=ICONW/2,
		bry=ICONW/2;

		WorldPosition(brx,bry);
		WorldPosition(tlx,tly);
		return	brx-tlx;
}
void __fastcall TMissionEditor::UnLockTargetWayPoint(UniqueID uid)
{

	for(int wpUID = (int)WayPointBAND;wpUID < (int)WayPointBANDEND;wpUID++)
	{
		info_waypoint* W=*Persons2::ConvertPtrUID((UniqueID)wpUID);
		if ((W)
			&&(W->target.Evaluate()!=ENABLE_COMPLEX_VAL)
			)
		{
			if ((int)W->target.Evaluate() == (int)uid)
			{			
				Coords3D& c=Persons2::ConvertPtrUID(UniqueID(W->target.Evaluate()))->World;
				W->position[0][0]=c.X;
				W->position[0][2]=c.Z;
				W->position.EvalW(W->World);
				W->target = ENABLE_COMPLEX_VAL;
				W->wpact =  IDS_TEXT_FLYWPACNOACTIONNO - IDS_TEXT_FLYWPACNOACTIONNO;
			}	
		}
	}
}


void __fastcall TMissionEditor::FilterSpeedBarMouseMove(TObject *Sender,
	TShiftState Shift, int X, int Y)
{
		rightX = -1;
		rightY = -1;
}
								
void __fastcall TMissionEditor::SideGClick(TObject *Sender)
{
	int movedown=((TSpeedButton*)Sender)->Tag;
	int moveup=3-movedown;
	int propery=((TSpeedButton*)Sender)->Top;
	for (int i=topgrp->ControlCount-1;i>=0;i--)
		if (topgrp->Controls[i]->Tag==movedown)
			((TSpeedButton*)topgrp->Controls[i])->Top=100;
		else
		if (topgrp->Controls[i]->Tag==moveup)
			((TSpeedButton*)topgrp->Controls[i])->Top=propery;
											   
		
}
void __fastcall TMissionEditor::InfoPanel1Click(TObject *)
{
	if (InfoPanel1->Checked)
		StatusBar->Visible=InfoPanel1->Checked=false;
	else
		StatusBar->Visible=InfoPanel1->Checked=true;
}
void __fastcall TMissionEditor::RefreshTimerTimer(TObject *Sender)
{
	RefreshTimer->Enabled=false;
	PaintRefresh();
}
void __fastcall TMissionEditor::ScrollBy(int DeltaX, int DeltaY)
{
	TForm::ScrollBy(DeltaX,DeltaY);
}

void __fastcall TMissionEditor::Button1Click(TObject *Sender)
{
	char	buff[50];
    TButton* b=(TButton*)Sender;
    sprintf(buff,"%i,%i",b->Left,b->Top);
    b->Caption=buff;

}

void __fastcall TMissionEditor::SpeedButton1Click(TObject *Sender)
{

}
void __fastcall TMissionEditor::SB_BfieldsClick(TObject *Sender)
{
		BfieldForm->OpenForm();
		PaintRefresh();
	if (MissionEditor->loadedbfs[bfieldbeingfilled].name[0])
	   StatusBar->Panels->Items[3]->Text = MissionEditor->loadedbfs[bfieldbeingfilled].name;
    else
	   StatusBar->Panels->Items[3]->Text = MissionEditor->loadedbfs[bfieldbeingfilled].fname;

}
void __fastcall TMissionEditor::SB_SuperGroupsClick(TObject *Sender)
{
		SuperGroups->OpenForm();
		PaintRefresh();
		SuperGroupStatusBar(loadedsupergroup[supergroupbeingfilled].uid);


}
void __fastcall TMissionEditor::SB_SaveallClick(TObject *Sender)
{

}
void __fastcall TMissionEditor::SB_SuperGroupFilterClick(TObject *Sender)
{
	PaintRefresh();

}
void __fastcall TMissionEditor::WipeBf(int index)
{
	UniqueID	currobj = MissionEditor->currobj;
	UniqueID       currUID;

	for(SWord i = 0; i < (int)MaxBANDNum;i++)
	{
		if (i!=WayPointBANDNum)
		{
			for(currUID = UniqueID(staticbands [i].startband);
				(((int)currUID) < ((int)staticbands [i].endband));
				currUID=(UniqueID)((int)currUID+1)
				)
			{
				info_base* J=*Persons2::ConvertPtrUID(currUID);
				if 	(J != NULL)
				{
					if (J->bfieldindex == index)
					{
						MissionEditor->currobj = currUID;
						if ((int)currUID == (int)currobj)
							currobj = UID_Null;
						AcItemForm->DeleteCurrTransItem();
					}
				}

			}
		}
	}
	MissionEditor->currobj = currobj;
}

void	__fastcall TMissionEditor::GenIdleTimerTimer(TObject*)
{
}

void __fastcall TMissionEditor::FindClick(TObject *Sender)
{
	NameListSel->ShowModal();
}

void __fastcall TMissionEditor::WheelMsg(TMessage* Message)
{
int i;
    {
    i=i;
    i=i;
    }
}
void __fastcall TMissionEditor::PBMouseWheel(TObject *Sender)
{
int i;
    {
    i=i;
    i=i;
    }

}

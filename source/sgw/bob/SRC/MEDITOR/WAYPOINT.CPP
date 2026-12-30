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

#include <vcl/vcl.h>
#pragma hdrstop
#include <vcl/Classes.hpp>
#include <vcl/Controls.hpp>
#include <vcl/StdCtrls.hpp>
#include <vcl/Forms.hpp>
#include <vcl/Buttons.hpp>
#include <DOSDEFS.H>
#include <vcl/ExtCtrls.hpp>
#include <vcl/Mask.hpp>
#include <vcl/ComCtrls.hpp>
#include "sampreg.h"
#include "spin.h"

#include "UNIQUEID.H"
  #include "BFENUM.H"
#include "MEMAIN.H"

#include "STRINGS.H"
#include	"MYANGLES.H"
#include	"BFNUMBER.H"
#include	"PERSONS2.H"
#include	"MYMATH.H"
  #include "BFENUM.H"
#include "READENUM.H"
#include "WAYPOINT.H"

#pragma link "sampreg"
#pragma resource "*.dfm"
TWayPointForm *WayPointForm;

TypeData	typedata[]=
{
		{165,	2000,	3000,	ANGLES_13Deg},
		{165,	2000,	3000,	ANGLES_13Deg},
		{165,	2000,	3000,	ANGLES_13Deg},
		{165,	2000,	3000,	ANGLES_13Deg},
		{125,	1500,	2000,	ANGLES_13Deg},
		{125,	1500,	2000,	ANGLES_13Deg},
		{125,	1500,	2000,	ANGLES_13Deg},
		{125,	1500,	2000,	ANGLES_13Deg},
		{125,	1500,	2000,	ANGLES_13Deg},
		{145,	2500,	3000,	ANGLES_13Deg},
	{145,	2500,	3000,	ANGLES_13Deg},
	{125,	2000,	2500,	ANGLES_13Deg},
	{145,	2500,	3000,	ANGLES_13Deg},
	{145,	2500,	3000,	ANGLES_13Deg},
	{145,	2500,	3000,	ANGLES_13Deg},
	{145,	2500,	3000,	ANGLES_13Deg},
	{145,	2500,	3000,	ANGLES_13Deg},
	{145,	2500,	3000,	ANGLES_13Deg},
	{145,	2500,	3000,	ANGLES_13Deg},
	{145,	2500,	3000,	ANGLES_13Deg},
	{1,		600,	700,	ANGLES_0Deg},
	{1,		300,	400,	ANGLES_0Deg}
};
UWord altitudeeffectdata[] =
			{
				100,
				75,
				50,
				35,
				25,
				10,
				0,
				0,
				0,
				0,
				0,
				0,
				0,
				0,
				0,
				0,
				0,
				0,
				0,
				0,
				0,
				0,
				0,
			0
			};

SLong const 	MAXALTITUDE_CM 	=	2200000;
SLong const 	WORD_FRACT   	=	65536;

static int
AirCraftActionsNoTargetAllowed[]=
{	wpacnoactionno,wpstartloopno,wpstoploopchkno,wpreccyno,wpartspotno,wpbreakloop,-1	},
AirCraftActionsTargetAllowed[]=
{	wpacnoactionno,wpstartloopno,wpstoploopchkno,wpreccyno,wpartspotno,
	wpballoonbustno,wpbombno,wpdivebombstraffeno,wpsecondaryno,wpbreakloop,-1	},
AirCraftLastWPAllowed[]=
{   wpalandingno,-1	},
MobileActionsAllowed[] =
{   wpacnoactionno,wpstartloopno,wpstoploopchkno,wpwaituntildeadno,wpdmbtrknoactno,
	wpdmbtrkstopno,wpteleportnext,wpcheckfordamage,-1	},
AirCraftActionsNoTarget[64],
AirCraftActionsTarget[64],
AirCraftLastWP[64],
MobileActions[64];


void	fixlist(int* indexes,int* table,int len)
{
	for (int t2=0;t2<len;t2++)
    	table[t2]=-1;
    for(int count=0;indexes[count]!=-1;count++)
    {
    	if (indexes[count]>=len)
        	MessageBox(NULL,"Error","Table overflowed in waypoints",0);
    	table[indexes[count]]=count;
    }
}

__fastcall TWayPointForm::TWayPointForm(TComponent* Owner)
	: TForm(Owner)
{
	Font->Color = clWindow;
	Font->Color = clWindowText;
	fixlist(AirCraftActionsNoTargetAllowed,AirCraftActionsNoTarget,64);
	fixlist(AirCraftActionsTargetAllowed,AirCraftActionsTarget,64);
	fixlist(AirCraftLastWPAllowed,AirCraftLastWP,64);
	fixlist(MobileActionsAllowed,MobileActions,64);

}
void __fastcall TWayPointForm::NewEventWpPos(int X, int Z)
{

	SLong mx, mz,offset;
	SLong	wx,wz;
	bool xcontrol;
	info_waypoint* W=*Persons2::ConvertPtrUID(MissionEditor->currwp);
	UniqueID	u1=W->prevwp,
				u2=W->nextwp;
	if (!u1)	u1=MissionEditor->currobj;
	ItemBasePtr I1=Persons2::ConvertPtrUID(u1),
				I2=Persons2::ConvertPtrUID(u2);

	wx = I2->World.X - I1->World.X;
	wz = I2->World.Z - I1->World.Z;

	mx = X-I1->World.X;
	mz = Z-I1->World.Z;

	if (Math_Lib.AbsSign(wz)>Math_Lib.AbsSign(wx))
	{
		wx=wz;
		mx=mz;
	}

	offset = mx*100/wx;

	if (offset<1)
		offset=1;

	if (offset>99)
		offset=99;

	if (	W->position->Arguments()==2
		&&	W->position[1]->type==Expr::EXPR_ROT
		&&	W->position[1]->Arguments()==4

	   )
		if (W->position[1][1].complex)
		{
			W->position[1][1][0]=offset;
			if (W->position[1][1][2].Evaluate()>=100-offset)
				W->position[1][1][2]=100-offset;
		}
		else
			W->position[1][1]=offset;

	FindNewWPPos(MissionEditor->currwp);


}
void __fastcall TWayPointForm::FindNewWPPos(UniqueID u)
{
	info_waypoint* W=*Persons2::ConvertPtrUID(MissionEditor->currwp);
	W->position.EvalW(W->World);
}

void __fastcall TWayPointForm::InsertWPAfter(UniqueID	prevu)
{
	if (prevu)
	{
		info_waypoint*	newwp=new info_waypoint;
		newwp->bfieldindex=MissionEditor->bfieldbeingfilled;
		newwp->position.MakeAbsWorldPos();
		MissionEditor->currwp =
			newwp->uniqueID.count=Persons2::assignuid(WayPointBAND);
		MissionEditor->IncWayPointandCheck();
		info_grndgrp*  owner = *Persons2::ConvertPtrUID(MissionEditor->currobj);
		if ((int)owner->Status.size>(int)MOBILESIZE)
			newwp->wpact = wpacnoactionno;
		else
			newwp->wpact = wpdmbtrknoactno;
		info_waypoint*	prevwp=*Persons2::ConvertPtrUID(prevu);
		UniqueID	nextu=prevwp->nextwp;
		ItemBasePtr nextwp;
		if (nextu)
		{
			info_waypoint* tmp=*Persons2::ConvertPtrUID(nextu);
			tmp->prevwp=newwp->uniqueID.count;
			nextwp=tmp;
		}
		else
			nextwp=*Persons2::ConvertPtrUID(MissionEditor->currobj);

		newwp->nextwp=nextu;
		newwp->prevwp=prevu;
		prevwp->nextwp=newwp->uniqueID.count;

		newwp->vel = prevwp->vel;

		newwp->position[0][0]=(prevwp->World.X+nextwp->World.X)/2;
		if 	(	(prevwp->World.Y != 0)
			 &&  (prevwp->target.Evaluate() == ENABLE_COMPLEX_VAL)
			 )
			newwp->position[0][1]=prevwp->World.Y;
		else
		{
			if ((int)owner->Status.size>(int)MOBILESIZE)
			newwp->position[0][1]= -100000;
			else
			newwp->position[0][1]= 0;
		}
		newwp->position[0][2]=(prevwp->World.Z+nextwp->World.Z)/2;
		newwp->position.EvalW(newwp->World);
		newwp->owner=prevwp->owner;
		Persons2::tabulateUID(newwp);
		FillRouteList();
	}

}
void __fastcall TWayPointForm::InsertWPBefore(UniqueID	nextu)
{

	if (nextu)
	{
		info_waypoint*	newwp=new info_waypoint;
		newwp->bfieldindex=MissionEditor->bfieldbeingfilled;
		newwp->position.MakeAbsWorldPos();
		MissionEditor->currwp =
			newwp->uniqueID.count=Persons2::assignuid(WayPointBAND);
		MissionEditor->IncWayPointandCheck();
		info_grndgrp*  owner = *Persons2::ConvertPtrUID(MissionEditor->currobj);
		if ((int)owner->Status.size>(int)MOBILESIZE)
			newwp->wpact = wpacnoactionno;
		else
			newwp->wpact = wpdmbtrknoactno;
		info_waypoint*	nextwp=*Persons2::ConvertPtrUID(nextu);
		UniqueID	prevu=nextwp->prevwp;
		ItemBasePtr prevwp;
		if (prevu)
		{
			info_waypoint* tmp=*Persons2::ConvertPtrUID(prevu);
			tmp->nextwp=newwp->uniqueID.count;
			prevwp=tmp;
		}
		else
		{
			info_grndgrp*	tmp=*Persons2::ConvertPtrUID(MissionEditor->currobj);
			tmp->wpref=newwp->uniqueID.count;
			prevwp=tmp;
		}
		newwp->prevwp=nextwp->prevwp;
		newwp->nextwp=nextu;
		nextwp->prevwp=newwp->uniqueID.count;

		newwp->vel = nextwp->vel;

		newwp->position[0][0]=(prevwp->World.X+nextwp->World.X)/2;
		if (	(nextwp->World.Y != 0)
			 &&  (nextwp->target.Evaluate() == ENABLE_COMPLEX_VAL)
			)
			newwp->position[0][1]=nextwp->World.Y;
		else
		{
			if ((int)owner->Status.size>(int)MOBILESIZE)
			newwp->position[0][1]= -100000;
			else
			newwp->position[0][1]= 0;
		}
		newwp->position[0][2]=(prevwp->World.Z+nextwp->World.Z)/2;
		newwp->position.EvalW(newwp->World);
		newwp->owner=nextwp->owner;
		Persons2::tabulateUID(newwp);
		FillRouteList();
	}

}

void __fastcall TWayPointForm::WpDelClick(TObject *Sender)
{
	WpDelete();
}
void __fastcall TWayPointForm::WpDelete()
{
	if (MissionEditor->currwp)
	{
		info_waypoint* W=*Persons2::ConvertPtrUID(MissionEditor->currwp);
		if (W->nextwp)
		{
			info_waypoint* prevwp=NULL;
			if (W->prevwp)
				prevwp=*Persons2::ConvertPtrUID(W->prevwp);
			info_waypoint* nextwp=NULL;
				nextwp=*Persons2::ConvertPtrUID(W->nextwp);
			if (prevwp && prevwp->events && (!nextwp || nextwp->events))
				MessageBeep(MB_ICONEXCLAMATION);
			else
			if (nextwp && nextwp->events && (!prevwp || prevwp->events))
				MessageBeep(MB_ICONEXCLAMATION);
			else
			{
				WPDelete(MissionEditor->currwp);
				FillRouteList();
				WayPointFormEdits = false;
				RefreshWayPointForm();
			}
		}
		else
			MessageBeep(MB_ICONEXCLAMATION);
	}
}

void __fastcall TWayPointForm::WPDelete(UniqueID curru)
{

	if (curru)
	{
		info_waypoint* W=*Persons2::ConvertPtrUID(MissionEditor->currwp);
		info_waypoint* prevwp=NULL;
		if (W->prevwp)
			prevwp=*Persons2::ConvertPtrUID(W->prevwp);
		info_waypoint* nextwp=NULL;
			nextwp=*Persons2::ConvertPtrUID(W->nextwp);
		if (prevwp)
		{
			prevwp->nextwp=W->nextwp;
			if (prevwp->events)
			{
				prevwp->position[1][0][1]=W->nextwp;
				ReposEventWp(prevwp->uniqueID.count);
			}
			if ((int)MissionEditor->currwp==(int)curru)
				MissionEditor->currwp=W->prevwp;
		}
		else
		{
			info_grndgrp*	tmp=*Persons2::ConvertPtrUID(MissionEditor->currobj);
			tmp->wpref=W->nextwp;
			if ((int)MissionEditor->currwp==(int)curru)
				MissionEditor->currwp=W->nextwp;
		}
		if (nextwp)
		{
			nextwp->prevwp=W->prevwp;
			if (nextwp->events)
			{
				nextwp->position[0]=W->prevwp;
				nextwp->position[1][0][0]=W->prevwp;
				ReposEventWp(nextwp->uniqueID.count);
			}
		}
		Persons2::delUID(W->uniqueID.count);
		MissionEditor->WayPointCnt--;
		if (MissionEditor->WayPointCnt < 0)
			MissionEditor->WayPointCnt = 0;
		MissionEditor->DisableWPUsageifnecessary();
		delete	W;
	}
}

void __fastcall TWayPointForm::AddEventButtons()
{
	info_waypoint* W=*Persons2::ConvertPtrUID(MissionEditor->currwp);
	{
		HelpContext = 41;
		EventData->Visible = false;
		EventMore->Visible = false;

		if (WayPointFormEdits)
		{
			WpAccept->Enabled = true;
			WpUndo->Enabled = true;
		}else
		{
			WpAccept->Enabled = false;
			WpUndo->Enabled = false;
		}

		WpData->Visible = true;
		{
			EventAfter->Enabled = false;
        }
			EventBefore->Enabled = false;

   }
	if (WayPointFormEdits)
	{
		EventAfter->Enabled = false;
		EventBefore->Enabled = false;
	}
		if ( MissionEditor->WayPointCnt >= MissionEditor->WayPointMax)
		{
			EventAfter->Enabled = false;
			EventBefore->Enabled = false;
		}

}

void __fastcall TWayPointForm::CalcEta(info_waypoint* W)
{

}

void __fastcall TWayPointForm::CalcVel(info_waypoint* W)
{

}

int  __fastcall TWayPointForm::FindVel( int& vel,info_waypoint* W)
{
	info_grndgrp*	tmp=*Persons2::ConvertPtrUID(MissionEditor->currobj);


	int retval = 3;
	int delta = 1;
	if (vel == ENABLE_COMPLEX_VAL)
   {
		vel = 0;
	  retval =1;
   }
   if (		((vel - typedata[tmp->type].cruisevel + delta ) <= (2*delta))
				&&  ((vel - typedata[tmp->type].cruisevel + delta ) >= 0)
		  )
	{
		vel = vel = typedata[tmp->type].cruisevel;
	  retval =1;
	}
	else if (		((vel - typedata[tmp->type].climbvel + delta ) <= (2*delta))
				&&  ((vel - typedata[tmp->type].climbvel + delta ) >= 0)
			)
	{
	  vel = vel = typedata[tmp->type].climbvel;
	  retval =0;
	}
	else 
	{
		int d;
		d = vel - typedata[tmp->type].maxvel;	
		d = d + delta; 
		if (		(d <= (2*delta))
					&&  (d >= 0)
				)
		{
		  vel = vel = typedata[tmp->type].maxvel;
		  retval =2;
		}
		else
		  retval =3;
	}	
	return (retval);
}

void __fastcall TWayPointForm::RefreshWayPointForm()
{
	char buff[50];
	FillRouteList();
	FillWpActionList();
	FillEventRangeList();
   int SpdComboBoxIndex;

   SpeedEdit->OnChange = NULL;
   WPAltEdit->OnChange =  NULL;
   RangeEdit->OnChange =  NULL;
   FixedOffsetEdit->OnChange =  NULL;
   RandomOffsetEdit->OnChange =  NULL;
							   
	info_waypoint* W=*Persons2::ConvertPtrUID(MissionEditor->currwp);
	if (W->events)
	{
		FixedOffsetEdit->Text = IntToStr(W->position[1][1][0]);
		RandomOffsetEdit->Text = IntToStr(W->position[1][1][2]);
		FixedOffsetEdit->Enabled = true;
		RandomOffsetEdit->Enabled = true;
	}else
	{
		FixedOffsetEdit->Enabled = false;
		RandomOffsetEdit->Enabled = false;
	}

	SpdComboBoxIndex = FindVel(wpvel,W);

	if (MissionEditor->ShowWPvel)
	{

		SpeedEdit->Visible = true;
		TimeEdit->Visible = false;
	}else
	{
		EtaUpdate();
		SpeedEdit->Visible = false;
		TimeEdit->Visible = true;

	   char buff[50];
	   char hrbuff[50];
	   char minbuff[50];   
		int	etam = ((int)etas +30 )/60;
		int	etah = etam/60;
	   etam = etam - etah *60;
	  
	  strcpy(buff,"");
	  if (etah < 10)
		strcat(buff,"0");
					   
	   itoa(etah,hrbuff,10);
	   strcat(buff,hrbuff);
	  
	   strcat(buff,":");
	  if (etam < 10)
		strcat(buff,"0");
	  
	   itoa(etam,minbuff,10);
	   strcat(buff,minbuff);
	   TimeEdit->Text = buff;				   
	}


	int targ=W->target.Evaluate();
	if (targ!=ENABLE_COMPLEX_VAL)
	{
		char*	tmp =  GetList(ENUM_UIDtitle).Translate(targ);
		if (tmp == NULL)
		{
			int text = MissionEditor->GetBandorShapeText(UniqueID(targ));
			LoadString(HInstance,text,buff,sizeof(buff));
			 PositionEdit->Text = buff;
		}else
			 PositionEdit->Text = tmp;
	}else
	{
		PositionEdit->Text = "";
	}

	 if (wprange == ENABLE_COMPLEX_VAL)
	 {
		info_grndgrp* G=*Persons2::ConvertPtrUID(MissionEditor->currobj);
		if ((int)G->Status.size > (int)MOBILESIZE)
			wprange = 0;
		else
			wprange = 0;
	 }
	 char	wp_range[50];
	char	altitude[50];
	
	 LoadString(HInstance,TEXT_SPD,buff,sizeof(buff));
	 LoadString(HInstance,TEXT_WPRANGE,wp_range,sizeof(wp_range));
	if (targ!=ENABLE_COMPLEX_VAL)
	{
		 LoadString(HInstance,TEXT_RELATIVEALT,altitude,sizeof(altitude));
	}else
	{
		 LoadString(HInstance,TEXT_ALT,altitude,sizeof(altitude));
	}
	  if (MissionEditor->Configure_Units == METRIC)
	  {

		if (MissionEditor->ShowWPvel)
		{
			strcat(buff,"kmh"); 
			SpeedEdit->Text = IntToStr((int)(wpvel*36+18)/100);
		}else
		{
			 LoadString(HInstance,TEXT_ETAAT,buff,sizeof(buff));
		
		}   
		WpSpeedBtn->Caption = buff;
		strcat(wp_range,"m"); 
		WpRangeLabel->Caption = wp_range;
		strcat(altitude,"m"); 
		WpAltitudeLabel->Caption = altitude;

		if (targ!=ENABLE_COMPLEX_VAL)
			WPAltEdit->Text = IntToStr(W->World.Y/100);
		else
			WPAltEdit->Text = IntToStr(-W->World.Y/100);
		RangeEdit->Text = IntToStr(wprange/100);

	  }else if (MissionEditor->Configure_Units == IMPERIAL)
	  {
		if (MissionEditor->ShowWPvel)
		{
			SpeedEdit->Text = IntToStr((int)(wpvel*224+112)/1000);
			strcat(buff,"mph");                           
		}else
		{
			 LoadString(HInstance,TEXT_ETAAT,buff,sizeof(buff));
		}   
	WpSpeedBtn->Caption = buff;
		strcat(wp_range,"ft"); 
	WpRangeLabel->Caption = wp_range;
		strcat(altitude,"ft"); 
	  WpAltitudeLabel->Caption = altitude;
	  
		if (targ!=ENABLE_COMPLEX_VAL)
			WPAltEdit->Text = IntToStr((W->World.Y*100-50)/3048);
		else
			WPAltEdit->Text = IntToStr(-(W->World.Y*100-50)/3048);
		RangeEdit->Text = IntToStr((wprange*100+50)/3048);
	  }else
	  {
		if (MissionEditor->ShowWPvel)
		{
			strcat(buff,"kmh"); 
			SpeedEdit->Text = IntToStr((int)(wpvel*36+18)/100);
		}else
		{
			 LoadString(HInstance,TEXT_ETAAT,buff,sizeof(buff));
		}   
	WpSpeedBtn->Caption = buff;
		strcat(wp_range,"m"); 
	WpRangeLabel->Caption = wp_range;
		strcat(altitude,"ft"); 
	  WpAltitudeLabel->Caption = altitude;
	  
		if (targ!=ENABLE_COMPLEX_VAL)
			WPAltEdit->Text = IntToStr((W->World.Y*100-50)/3048);
		else
			WPAltEdit->Text = IntToStr(-(W->World.Y*100-50)/3048);
		RangeEdit->Text = IntToStr(wprange/100);
	  }




	if (Persons2::ConvertPtrUID(MissionEditor->currobj)->Status.size==AIRSTRUCSIZE)
	{
		WpAltitudeLabel->Enabled = true;
		WPAltEdit->Enabled = true;
	}else
	{
		WpAltitudeLabel->Enabled = false;
		WPAltEdit->Enabled = false;
	}
	SetMoveOnButtons();

	MissionEditor->FillComboBox(TEXT_MINVEL,
								TEXT_CUSTOM,
											SpdComboBox,
											SpdComboBoxIndex);
   SpeedEdit->OnChange = SpeedEditChange;
   WPAltEdit->OnChange =  WPAltEditChange; 
   RangeEdit->OnChange =  RangeEditChange; 
   FixedOffsetEdit->OnChange =  FixedOffsetEditChange;
   RandomOffsetEdit->OnChange =  RandomOffsetEditChange;

}
void __fastcall TWayPointForm::SetMoveOnButtons()
{

	info_waypoint* W=*Persons2::ConvertPtrUID(MissionEditor->currwp);

	if (WayPointFormEdits)
	{
		RouteListBox->Enabled = false;
		WpNext->Enabled = false;
		WpPrev->Enabled = false;
		EventAfter->Enabled = false;
		EventBefore->Enabled = false;
		WPBefore->Enabled = false;
		WPAfter->Enabled = false;
	}else
	{
		RouteListBox->Enabled = true;
		WpNext->Enabled = true;
		WpPrev->Enabled = true;
		if ( MissionEditor->WayPointCnt >= MissionEditor->WayPointMax)
		{
			WPBefore->Enabled = false;
			WPAfter->Enabled = false;
		}else
		{
			WPBefore->Enabled = true;
			WPAfter->Enabled = true;
		}	
	}

	if 	(!W->nextwp)
	{
		WpNext->Enabled = false;
		WPAfter->Enabled = false;
	}

	if 	(!W->prevwp)
		WpPrev->Enabled = false;


	AddEventButtons();

}

void __fastcall TWayPointForm::WPBeforeClick(TObject *Sender)
{
	InsertWPBefore(MissionEditor->currwp);
	PositionEvents();
	WayPointFormEdits = false;
	RefreshWayPointForm();

}
void __fastcall TWayPointForm::WPAfterClick(TObject *Sender)
{
	InsertWPAfter(MissionEditor->currwp);
	PositionEvents();
	WayPointFormEdits = false;
	RefreshWayPointForm();
}

void __fastcall TWayPointForm::EventAfterClick(TObject *Sender)
{
}
void __fastcall TWayPointForm::EventBeforeClick(TObject *Sender)
{

}
void __fastcall TWayPointForm::RouteListBoxChange(TObject *Sender)
{

	SWord	tempindex = RouteListBox->ItemIndex;
	RodsWayPoint*	currwp;


	if (tempindex)
	{
		info_grndgrp* G=*Persons2::ConvertPtrUID(MissionEditor->currobj);
		UniqueID	u=G->wpref;
		MissionEditor->currwp = u;

		while	(--tempindex)
		{
			info_waypoint* W=*Persons2::ConvertPtrUID(MissionEditor->currwp);
			u=W->nextwp;
			MissionEditor->currwp = u;
		}
		WayPointFormEdits = false;
		RefreshWayPointForm();

	}
	else
	{
		RouteListBox->ItemIndex = 1;
		Close();
		MissionEditor->currwp = UID_Null;
		MissionEditor->ShowItemDialog(Left,Top);
	}

}
void	__fastcall TWayPointForm::ShowWpDialog(int X, int Y)
{

	info_waypoint* W=*Persons2::ConvertPtrUID(MissionEditor->currwp);

	int left = WayPointForm->Left;
	int top = WayPointForm->Top;

	MissionEditor->FormCoords(X,Y,WayPointFormId,left,top,
							WayPointForm->Width,WayPointForm->Height);

	WayPointForm->Left = left;
	WayPointForm->Top = top;

	WayPointFormEdits = false;
	SetMoveOnButtons();
	wpvel = W->vel;                      
	wprange = W->range.Evaluate();
   

	RefreshWayPointForm();
	Show();
}

void	__fastcall TWayPointForm::FillWpActionList()
{

	info_grndgrp* G=*Persons2::ConvertPtrUID(MissionEditor->currobj);


	if (!MissionEditor->currwp)
	{
		MissionEditor->currwp = G->wpref;
	}
	info_waypoint* W=*Persons2::ConvertPtrUID(MissionEditor->currwp);
	int act=W->wpact.Evaluate();
	if (act==ENABLE_COMPLEX_VAL)
		act=0;
	if ((int)G->Status.size > (int)MOBILESIZE)
	{
		{
			int targ=W->target.Evaluate();
			if (!W->nextwp)
			{
				MissionEditor->PartFillComboBox(ENUM_Action,64,
											WPActionComboBox,
											act,
											AirCraftLastWP);
			}else if (targ!=ENABLE_COMPLEX_VAL)
			{
				MissionEditor->PartFillComboBox(ENUM_Action,64,
											WPActionComboBox,
											act,
											AirCraftActionsTarget);
			}else
			{
				MissionEditor->PartFillComboBox(ENUM_Action,64,
											WPActionComboBox,
											act,
											AirCraftActionsNoTarget);
			}
		}


	}else
	{
			MissionEditor->PartFillComboBox(ENUM_Action,64,
										WPActionComboBox,
										act,
										MobileActions);

	}

		if 	(!W->nextwp)
			WPActionComboBox->Enabled = false;
		else
			WPActionComboBox->Enabled = true;

}
void	__fastcall TWayPointForm::FillEventRangeList()
{

	if (!MissionEditor->currwp)
	{
		info_grndgrp* G=*Persons2::ConvertPtrUID(MissionEditor->currobj);
		MissionEditor->currwp = G->wpref;
	}
	info_waypoint* W=*Persons2::ConvertPtrUID(MissionEditor->currwp);
	int rng=W->range.Evaluate();
	if (rng==ENABLE_COMPLEX_VAL)
		rng=0;
	rng = (rng - 200000)	/100000;

	MissionEditor->FillComboBox(IDS_TEXT_ENCOUNTERRANGE2000,
									IDS_TEXT_ENCOUNTERRANGE7000,
											EventRangeComboBox,
											rng);

}

void	__fastcall TWayPointForm::FillRouteList()
 {
	char buff[50];
	SWord tempindex = 1,currindex = 1;

	RouteListBox->Items->Clear();
	LoadString(HInstance,TEXT_STARTWP,buff,sizeof(buff));
	RouteListBox->Items->Add(buff);

	info_grndgrp* G=*Persons2::ConvertPtrUID(MissionEditor->currobj);
	UniqueID	u=G->wpref;
	while (u)
	{
		info_waypoint* W=*Persons2::ConvertPtrUID(u);
		if (W->nextwp)
		{
			if (W->events)
			{
				LoadString(HInstance,TEXT_EVENTINLIST,buff,sizeof(buff));
				RouteListBox->Items->Add(IntToStr((int) tempindex) + buff );
			}
			else
			{
				LoadString(HInstance,TEXT_WAYPOINTINLIST,buff,sizeof(buff));
				RouteListBox->Items->Add(IntToStr((int) tempindex) + buff );

			}
		}
		else
		{
			LoadString(HInstance,TEXT_FINALWP,buff,sizeof(buff));
			RouteListBox->Items->Add(buff);
		}

		if ((int)MissionEditor->currwp == (int)u)
			RouteListBox->ItemIndex = tempindex;
		u = W->nextwp;
		tempindex++;
#include "STRINGS.H"
	};

 }

void __fastcall TWayPointForm::WPActionComboBoxChange(TObject *Sender)
{
	WayPointFormEdits = true;
	SetMoveOnButtons();

}
void __fastcall TWayPointForm::WpNextClick(TObject *Sender)
{

	info_waypoint* W=*Persons2::ConvertPtrUID(MissionEditor->currwp);
	if (W->nextwp)
		MissionEditor->currwp  = W->nextwp;

	W=*Persons2::ConvertPtrUID(MissionEditor->currwp);
	wpvel = W->vel;
	wprange = W->range.Evaluate();

	AcMovetoClick(Sender);
	WayPointFormEdits = false;
	RefreshWayPointForm();

}
void __fastcall TWayPointForm::WpPrevClick(TObject *Sender)
{
	info_waypoint* W=*Persons2::ConvertPtrUID(MissionEditor->currwp);
	if (W->prevwp)
		MissionEditor->currwp  = W->prevwp;

	W=*Persons2::ConvertPtrUID(MissionEditor->currwp);
	wpvel = W->vel;
	wprange = W->range.Evaluate();

	AcMovetoClick(Sender);
	WayPointFormEdits = false;
	RefreshWayPointForm();

}
void __fastcall TWayPointForm::AcMovetoClick(TObject *Sender)
{
		Coords3D C=Persons2::ConvertPtrUID(MissionEditor->currwp)->World;
		MissionEditor->ScreenPosition((int&)C.X,(int&)C.Z);
		MissionEditor->CentreSetScrollBars(C.X,C.Z);
}
void __fastcall TWayPointForm::EventMoreClick(TObject *Sender)
{
	info_waypoint* W=*Persons2::ConvertPtrUID(MissionEditor->currwp);

}
void __fastcall TWayPointForm::FixedOffsetEditChange(TObject *Sender)
{

	FixedOffsetEditMade();
}
void __fastcall TWayPointForm::FixedOffsetEditMade()
{

	info_waypoint* W=*Persons2::ConvertPtrUID(MissionEditor->currwp);
	if (W->events)
	{
		int base = MissionEditor->ValidEdit(FixedOffsetEdit);
	   if (base)
	   {
			int delta=MissionEditor->ValidEdit(RandomOffsetEdit);
			if (base>=100)
				base=99;
			if (base<=0)
				base=1;
			if (delta<=0)
				delta=0;
			if (base+delta>=100)
				delta=100-base;
			W->position[1][1][0]=base;
			W->position[1][1][2]=delta;
			ReposEventWp(MissionEditor->currwp);
			RefreshWayPointForm();
		 }
	}
}

void __fastcall TWayPointForm::RandomOffsetEditChange(TObject *Sender)
{
	RandomOffsetEditMade();

}

void __fastcall TWayPointForm::RandomOffsetEditMade()
{
	info_waypoint* W=*Persons2::ConvertPtrUID(MissionEditor->currwp);
	if (W->events)
	{
		if (!(RandomOffsetEdit->Text.IsEmpty()))
		{
			int base=MissionEditor->ValidEdit(FixedOffsetEdit);
			int delta=MissionEditor->ValidEdit(RandomOffsetEdit);
			if (delta>=100)
				delta=99;
			if (base<=0)
				base=1;
			if (delta<=0)
				delta=0;
			if (base+delta>=100)
				base=100-delta;
			W->position[1][1][0]=base;
			W->position[1][1][2]=delta;
			ReposEventWp(MissionEditor->currwp);
			RefreshWayPointForm();
		}
	}

}

void __fastcall TWayPointForm::PositionEvents()
{
	if (MissionEditor->currwp)
	{
		info_waypoint* W=*Persons2::ConvertPtrUID(MissionEditor->currwp);
		if (W->prevwp)
		{
			info_waypoint* P=*Persons2::ConvertPtrUID(W->prevwp);
			if (P->events)
			{
				P->position[1][0][1]=MissionEditor->currwp;
				ReposEventWp(W->prevwp);
			}
		}

		if (W->nextwp)
		{
			info_waypoint* P=*Persons2::ConvertPtrUID(W->nextwp);
			if (P->events)
			{
				P->position[0]=MissionEditor->currwp;
				P->position[1][0][0]=MissionEditor->currwp;
				ReposEventWp(W->nextwp);
			}
		}
	}

}
void __fastcall TWayPointForm::ReposEventWp(UniqueID u)
{
	info_waypoint* W=*Persons2::ConvertPtrUID(u);
	W->position.EvalW(W->World);
}

void __fastcall TWayPointForm::WpAcceptClick(TObject *Sender)
{
	info_waypoint* W=*Persons2::ConvertPtrUID(MissionEditor->currwp);
	info_grndgrp* G=*Persons2::ConvertPtrUID(MissionEditor->currobj);
	MissionEditor->loadedbfs[G->bfieldindex].changed=true;
	int targ=W->target.Evaluate();

	{
		if (WPActionComboBox->ItemIndex!=0 || W->wpact.Evaluate()!=ENABLE_COMPLEX_VAL)
		{
			if ((int)G->Status.size > (int)MOBILESIZE)
			{

					if (!W->nextwp)
					{
						W->wpact = MissionEditor->FindOrginalIndex(0,64,
												WPActionComboBox->ItemIndex,
												AirCraftLastWP);
					}else if (targ!=ENABLE_COMPLEX_VAL)
					{
						W->wpact = MissionEditor->FindOrginalIndex(0,64,
												WPActionComboBox->ItemIndex,
												AirCraftActionsTarget);
					}else
					{
						W->wpact = MissionEditor->FindOrginalIndex(0,64,
												WPActionComboBox->ItemIndex,
												AirCraftActionsNoTarget);
					}
				if 	(!W->nextwp)
					WPActionComboBox->Enabled = false;
				else
					WPActionComboBox->Enabled = true;

			}else
			{
						W->wpact = MissionEditor->FindOrginalIndex(0,64,
												WPActionComboBox->ItemIndex,
													MobileActions);
			}
		}

			int alt = MissionEditor->ValidEdit(WPAltEdit);
		  if (MissionEditor->Configure_Units == METRIC)
		  {
			W->range = 100 * MissionEditor->ValidEdit(RangeEdit);

			if (W->position[0].complex && W->position[0]->type==Expr::EXPR_XYZ)
			{
				if (targ!=ENABLE_COMPLEX_VAL)
					W->position[0][1] = alt * 100;
				else
					W->position[0][1] = -alt * 100;
			}else
			{
				if (W->position[1].complex && W->position[1]->type==Expr::EXPR_XYZ)
				{
					if (targ!=ENABLE_COMPLEX_VAL)
						W->position[1][1] = alt * 100;
					else
						W->position[1][1] = -alt * 100;
				}
			}

		  }else if (MissionEditor->Configure_Units == IMPERIAL)
		  {
			W->range = 3048 * MissionEditor->ValidEdit(RangeEdit)/100;
			if ((int)W->range == (int)0)
				W->range = 305;

			if (W->position[0].complex && W->position[0]->type==Expr::EXPR_XYZ)
			{
				if (targ!=ENABLE_COMPLEX_VAL)
					W->position[0][1] = alt * 3048/100;
				else
					W->position[0][1] = -alt * 3048/100;
			}else
			{	if (W->position[1].complex && W->position[1]->type==Expr::EXPR_XYZ)
				{
					if (targ!=ENABLE_COMPLEX_VAL)
						W->position[1][1] = alt * 3048/100;
					else
						W->position[1][1] = -alt * 3048/100;
				}
			}
		  }else
		  {
			W->range = 100 * MissionEditor->ValidEdit(RangeEdit);

			if (W->position[0].complex && W->position[0]->type==Expr::EXPR_XYZ)
			{
				if (targ!=ENABLE_COMPLEX_VAL)
					W->position[0][1] = alt * 3048/100;
				else
					W->position[0][1] = -alt * 3048/100;
			}else
			{
				if (W->position[1].complex && W->position[1]->type==Expr::EXPR_XYZ)
				{
					if (targ!=ENABLE_COMPLEX_VAL)
						W->position[1][1] = alt * 3048/100;
					else
						W->position[1][1] = -alt * 3048/100;
				}
			}
		  }

		W->position.EvalW(W->World);
		if (W->target.Evaluate()!=ENABLE_COMPLEX_VAL)
		{
			Coords3D& c=Persons2::ConvertPtrUID(UniqueID(W->target.Evaluate()))->World;
			W->World.X+=c.X+MissionEditor->zoomiconsize;
			W->World.Z+=c.Z-MissionEditor->zoomiconsize;
		}
	}
	wpvel = W->vel;
	WayPointFormEdits = false;
	SetMoveOnButtons();


}
void __fastcall TWayPointForm::WPAltEditChange(TObject *Sender)
{

	WayPointFormEdits = true;
	SetMoveOnButtons();

}
void __fastcall TWayPointForm::WpUndoClick(TObject *Sender)
{

	info_waypoint* W=*Persons2::ConvertPtrUID(MissionEditor->currwp);
	W->position.EvalW(W->World);
	if (W->target.Evaluate()!=ENABLE_COMPLEX_VAL)
	{
		Coords3D& c=Persons2::ConvertPtrUID(UniqueID(W->target.Evaluate()))->World;
		W->World.X+=c.X+MissionEditor->zoomiconsize;
		W->World.Z+=c.Z-MissionEditor->zoomiconsize;
	}

	WayPointFormEdits = false;
	ShowWpDialog(0,0);

}
void __fastcall TWayPointForm::PositionButtonClick(TObject *Sender)
{

	MissionEditor->draggingdelay=DRAGGINGLEFT;
	Close();
	MissionEditor->FastClick=false;
}

void __fastcall TWayPointForm::FixedOffsetEditKeyPress(TObject *Sender,
	char &Key)
{
	if (Key == Char(VK_RETURN))
		FixedOffsetEditMade();

}
void __fastcall TWayPointForm::RandomOffsetEditKeyPress(TObject *Sender,
	char &Key)
{
	if (Key == Char(VK_RETURN))
		RandomOffsetEditMade();

}
void __fastcall TWayPointForm::FixedOffsetEditKeyDown(TObject *Sender,
	WORD &Key, TShiftState Shift)
{
	if (Key == Char(VK_RETURN))


		FixedOffsetEditMade();


}
void __fastcall TWayPointForm::FixedOffsetEditKeyUp(TObject *Sender, WORD &Key,
	TShiftState Shift)
{
	if (Key == Char(VK_RETURN))


		FixedOffsetEditMade();

}
void __fastcall TWayPointForm::RandomOffsetEditKeyUp(TObject *Sender, WORD &Key,
	TShiftState Shift)
{
	if (Key == Char(VK_RETURN))
		RandomOffsetEditMade();

}

void __fastcall TWayPointForm::EtaUpdate()
{
	int starttime,legtime;
	int vel;

	info_waypoint* W=*Persons2::ConvertPtrUID(MissionEditor->currwp);
		starttime = LegStartTime(W);
		vel = wpvel;
		FindVel(vel,W);
		legtime = LegTime(vel,W);
		etas = starttime + legtime;
}
void __fastcall TWayPointForm::EtaSpeedBitBtnClick(TObject *Sender)

{
	MissionEditor->ShowWPvel ^=	true;
	RefreshWayPointForm();
   WpSpeedBtn->Default = false;

}
void __fastcall TWayPointForm::RangeEditChange(TObject *Sender)
{
	WayPointFormEdits = true;
	SetMoveOnButtons();

}
void __fastcall TWayPointForm::SpeedEditChange(TObject *Sender)
{
	info_waypoint* W=*Persons2::ConvertPtrUID(MissionEditor->currwp);
	info_grndgrp*	tmp=*Persons2::ConvertPtrUID(MissionEditor->currobj);


	if (MissionEditor->Configure_Units == METRIC)
		wpvel =  (50+100 * (int)StrToInt(SpeedEdit->Text)) /36;
	else if (MissionEditor->Configure_Units == IMPERIAL)
		wpvel =  (500+1000 * (int)StrToInt(SpeedEdit->Text)) /224;
	else
		wpvel =  (50+100 * (int)StrToInt(SpeedEdit->Text)) /36;
                                            

	  
	if ((int)wpvel > (int)typedata[tmp->type].maxvel)
		wpvel = typedata[tmp->type].maxvel; 
	if ((int)wpvel < (int)typedata[tmp->type].climbvel)
		wpvel = typedata[tmp->type].climbvel; 
											
	if ((int)wpvel == (int)typedata[tmp->type].cruisevel)
	wpvel = ENABLE_COMPLEX_VAL;
	  
	WayPointFormEdits = true;
	SetMoveOnButtons();
	RefreshWayPointForm();
   
}
int __fastcall TWayPointForm::LegStartTime(info_waypoint* W)
{
	int		legtime;
	int		starttime = 1000;
	int 	vel;
   	
	info_grndgrp*  owner = *Persons2::ConvertPtrUID(MissionEditor->currobj);


	info_waypoint*	targetwp;
	if (W->prevwp)
	{
		targetwp =  *Persons2::ConvertPtrUID(W->prevwp);
		if (targetwp->events)
			targetwp =  *Persons2::ConvertPtrUID(targetwp->prevwp);
	}else
	{
	   	targetwp = (info_waypoint*) owner;
	}
	info_waypoint*	startleg;

	startleg = (info_waypoint*) owner;
	info_waypoint* endleg = *Persons2::ConvertPtrUID(owner->wpref);


	while (startleg != targetwp)
	{


		vel = endleg->vel;
		FindVel(vel,endleg);
		legtime = LegTime(vel, endleg);

		starttime += legtime;

		startleg = endleg;
		endleg=*Persons2::ConvertPtrUID(startleg->nextwp);
		if (endleg->events)
			endleg =  *Persons2::ConvertPtrUID(endleg->nextwp);

	}

	return (starttime);
}
void __fastcall TWayPointForm::OnEtaChange()
{
	info_grndgrp*	tmp=*Persons2::ConvertPtrUID(MissionEditor->currobj);
	info_waypoint* W=*Persons2::ConvertPtrUID(MissionEditor->currwp);
	int starttime,legtime;
	
	starttime = LegStartTime(W);

	int requiredlegtime  = (int) etas - starttime;

	int maxlegtime = LegTime(typedata[tmp->type].climbvel,W);
	int minlegtime = LegTime(typedata[tmp->type].maxvel,W);

	if (requiredlegtime  >maxlegtime)
			requiredlegtime  = maxlegtime;

	if (requiredlegtime <minlegtime)
			requiredlegtime  = minlegtime;

   wpvel =  LegVel(requiredlegtime, W);
   EtaUpdate();
	RefreshWayPointForm();

}
int __fastcall TWayPointForm::LegTime (int levelvel,info_waypoint* W)
{

	info_grndgrp*  owner = *Persons2::ConvertPtrUID(MissionEditor->currobj);


	int descenttime=0,climbtime=0,flattime=0,totaltime=0;
	double	climbdist,descentdist;

	short sinpitch,cospitch;
	short sinbestclimbpitch,cosbestclimbpitch;

	info_waypoint*	prev;
	if (W->prevwp)
	{
		prev =  *Persons2::ConvertPtrUID(W->prevwp);
		if (prev->events)
			prev =  *Persons2::ConvertPtrUID(prev->prevwp);
	}else
	{
		prev = (info_waypoint*) owner;
	}
	SLong dx =   W->World.X -  prev->World.X;
	SLong dy =   -(W->World.Y	-  prev->World.Y);
	SLong dz =   W->World.Z	-  prev->World.Z;

	if (dx==0 && dz==0)
		return 0;
		
	Math_Lib.Intercept (dx,dy,dz,Range,HdgIntercept,PitchIntercept);
	Math_Lib.high_sin_cos(PitchIntercept,sinpitch,cospitch); 	

	int	range = Range;

	SWord bestclimbpitch = (SWord)BestClimbwrtAlt(W);
	Math_Lib.high_sin_cos(bestclimbpitch,sinbestclimbpitch,cosbestclimbpitch);

	if ((SWord) PitchIntercept > 0)
	{
		climbdist = ANGLES_SHIFT * dy / sinbestclimbpitch;
		climbtime = climbdist/(10*typedata[owner->type].climbvel);
		range = range - climbdist;
	}
	if ((SWord) PitchIntercept < 0)
	{

		descentdist = ANGLES_SHIFT * dy / sinpitch;
		descenttime = descentdist/(typedata[owner->type].maxvel*50/4);
		range = range - descentdist;
	}
	flattime = range/(10*levelvel);

	totaltime = climbtime  + descenttime + flattime;
	return(totaltime);


}

int __fastcall TWayPointForm::LegVel (int requiredtime,info_waypoint* W)
{
   int levelvel;
	info_grndgrp*  owner = *Persons2::ConvertPtrUID(MissionEditor->currobj);


	int descenttime=0,climbtime=0,flattime=0,totaltime=0;
	double	climbdist,descentdist;
                                                        
	short sinpitch,cospitch;
	short sinbestclimbpitch,cosbestclimbpitch;

	info_waypoint*	prev;
	if (W->prevwp)
	{
		prev =  *Persons2::ConvertPtrUID(W->prevwp);
		if (prev->events)
			prev =  *Persons2::ConvertPtrUID(prev->prevwp);
	}else
	{
	   	prev = (info_waypoint*) owner;
	}
	SLong dx =   W->World.X -  prev->World.X;
	SLong dy =   -(W->World.Y	-  prev->World.Y);
	SLong dz =   W->World.Z	-  prev->World.Z;

	Math_Lib.Intercept (dx,dy,dz,Range,HdgIntercept,PitchIntercept);
	Math_Lib.high_sin_cos(PitchIntercept,sinpitch,cospitch); 	

	int	range = Range;

	SWord bestclimbpitch = (SWord)BestClimbwrtAlt(W);
	Math_Lib.high_sin_cos(bestclimbpitch,sinbestclimbpitch,cosbestclimbpitch);

	if ((SWord) PitchIntercept > 0)
	{
		climbdist = ANGLES_SHIFT * dy / sinbestclimbpitch;
		climbtime = climbdist/(10*typedata[owner->type].climbvel);
	}
	if ((SWord) PitchIntercept < 0)
	{

		descentdist = ANGLES_SHIFT * dy / sinpitch;
		descenttime = descentdist/(typedata[owner->type].maxvel*50/4);
	}

	flattime = requiredtime - climbtime  - descenttime;

	levelvel = range/(10*flattime);

	return(levelvel);


}

ANGLES __fastcall TWayPointForm::BestClimbwrtAlt(info_waypoint* W)
{
	SWord bestclimbpitch;
	UWord		d1,d2,altitude_1000m,altitudeeffect;
	SLong		altitude_cm;
	info_grndgrp*  owner = *Persons2::ConvertPtrUID(MissionEditor->currobj);
                                       
	info_waypoint*	prev;
	if (W->prevwp)
	{
		prev =  *Persons2::ConvertPtrUID(W->prevwp);
		if (prev->events)
			prev =  *Persons2::ConvertPtrUID(prev->prevwp);
	}else
	{
	   	prev = (info_waypoint*) owner;
	}
	altitude_cm =  -(W->World.Y	+  prev->World.Y) / 2;

	if (altitude_cm < 0)
		altitude_cm = 0;
	if (altitude_cm >MAXALTITUDE_CM)
		altitude_cm = MAXALTITUDE_CM;

	altitude_1000m =	(UWord) (altitude_cm/100000);

	d1 =	altitudeeffectdata[altitude_1000m];
	d2 =	altitudeeffectdata[altitude_1000m+1];
	altitudeeffect  = (SWord) (d1+ (d2-d1) * (altitude_cm - altitude_1000m*100000)/100000);
	bestclimbpitch = typedata[owner->type].bestclimbpitch * altitudeeffect  / 100;
	return ((ANGLES)bestclimbpitch);
}

void __fastcall TWayPointForm::Panel1Click(TObject *Sender)
{
   MaskEdit1->SetFocus();
}
void __fastcall TWayPointForm::WpSpeedBtnClick(TObject *Sender)
{
	MissionEditor->ShowWPvel ^=	true;
	RefreshWayPointForm();
}
void __fastcall TWayPointForm::SpdComboBoxChange(TObject *Sender)
{

	info_waypoint* W=*Persons2::ConvertPtrUID(MissionEditor->currwp);
	info_grndgrp*	tmp=*Persons2::ConvertPtrUID(MissionEditor->currobj);

	switch	(SpdComboBox->ItemIndex)
	{
		case	0:
		{
			wpvel = typedata[tmp->type].climbvel;
			break;
		}
		case	1:
		{
			wpvel = typedata[tmp->type].cruisevel;
			break;
		}
		case	2:
		{
			wpvel = typedata[tmp->type].maxvel;
			break;
		}
		case	3:
		{
			break;
		}
	}
	RefreshWayPointForm();
	WayPointFormEdits = true;
	SetMoveOnButtons();
}
void __fastcall TWayPointForm::SpinButton1DownClick(TObject *Sender)
{
		  if (MissionEditor->Configure_Units == METRIC)
			wprange = 100 * MissionEditor->ValidEdit(RangeEdit);
		  else if (MissionEditor->Configure_Units == IMPERIAL)
			wprange = 3048 * MissionEditor->ValidEdit(RangeEdit)/100;
		  else 
			wprange = 100 * MissionEditor->ValidEdit(RangeEdit);
	if (wprange > 800000)
		wprange = 800000;		

	WPAltEditExit(Sender);
	if (MissionEditor->ShowWPvel)
	{
		SpeedEdit->Text = IntToStr(StrToInt(SpeedEdit->Text) - 1);
   }else
   {
		etas = etas - 60;
		OnEtaChange();
   }
	WayPointFormEdits = true;
	SetMoveOnButtons();
}
void __fastcall TWayPointForm::SpinButton1UpClick(TObject *Sender)
{
		  if (MissionEditor->Configure_Units == METRIC)
			wprange = 100 * MissionEditor->ValidEdit(RangeEdit);
		  else if (MissionEditor->Configure_Units == IMPERIAL)
			wprange = 3048 * MissionEditor->ValidEdit(RangeEdit)/100;
		  else 
			wprange = 100 * MissionEditor->ValidEdit(RangeEdit);
	if (wprange > 800000)
		wprange = 800000;		

	WPAltEditExit(Sender);
	if (MissionEditor->ShowWPvel)      
	{
		SpeedEdit->Text = IntToStr(StrToInt(SpeedEdit->Text) + 1);
   }else
   {
		etas = etas + 60;
		OnEtaChange();
   }
	WayPointFormEdits = true;
	SetMoveOnButtons();

}
void __fastcall TWayPointForm::EventRangeComboBoxChange(TObject *Sender)
{
	info_waypoint* W=*Persons2::ConvertPtrUID(MissionEditor->currwp);
	W->range = (EventRangeComboBox->ItemIndex * 100000) + 200000;

}
void __fastcall TWayPointForm::WPAltEditExit(TObject *Sender)
{
	info_waypoint* W=*Persons2::ConvertPtrUID(MissionEditor->currwp);

		  if (MissionEditor->Configure_Units == METRIC)
				W->World.Y = -MissionEditor->ValidEdit(WPAltEdit) * 100;
		  else if (MissionEditor->Configure_Units == IMPERIAL)
				W->World.Y = -MissionEditor->ValidEdit(WPAltEdit) * 3048/100;
		  else
				W->World.Y = -MissionEditor->ValidEdit(WPAltEdit) * 3048/100;
	if (W->target.Evaluate() != ENABLE_COMPLEX_VAL)
		W->World.Y=-W->World.Y;
	if (W->World.Y > 500000)
		W->World.Y = 500000;
	if (W->World.Y < -500000)
		W->World.Y = -500000;

	RefreshWayPointForm();

}
void __fastcall TWayPointForm::RangeEditExit(TObject *Sender)
{
		  if (MissionEditor->Configure_Units == METRIC)
			wprange = 100 * MissionEditor->ValidEdit(RangeEdit);
		  else if (MissionEditor->Configure_Units == IMPERIAL)
			wprange = 3048 * MissionEditor->ValidEdit(RangeEdit)/100;
		  else
			wprange = 100 * MissionEditor->ValidEdit(RangeEdit);
	if (wprange > 800000)
		wprange = 800000;
	RefreshWayPointForm();

}
void __fastcall TWayPointForm::ResetTargetAction()
{
	info_waypoint*	W=*Persons2::ConvertPtrUID(MissionEditor->currwp);
	SWord j = 0,newact = 0;
	int act=W->wpact.Evaluate();


	while ((IDS_TEXT_FLYWPACNOACTIONNO+j) <= IDS_TEXT_FLYWPTELEPORTNEXT)
	{
		if	(AirCraftActionsNoTarget[j] != -1)
			if	(j == act)
			newact = j;
		j++;
	}
 if (!newact)
	W->wpact = newact;

	
}

void __fastcall TWayPointForm::WpAcceptMouseUp(TObject *Sender,
	TMouseButton Button, TShiftState Shift, int X, int Y)
{
	WpAcceptClick(Sender);	
}
void __fastcall TWayPointForm::WaypointCloseClick(TObject *Sender)
{
	Close();	
}

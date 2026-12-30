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
#include <dos.h>
#include <direct.h>
#include "direct.h"

#include	"sysdefs.h"
#include	<INTABLE.H>
#include	"PRECOMP.H"
#include "GRNDGRP.H"
#include	"BFFORM.H"
#include	"UNIQUEID.H"
#include "WAYPOINT.H"

#include <vcl/vcl.h>
#include	<vcl/clipbrd.hpp>
#include	"LOADSAVE.H"
#pragma hdrstop
#include	"SHAPENUM.G"

#include "ACITEM.H"

#include "STRINGS.H"
#include "GLOBALS.H"
#include "PLAYER.H"
#include "CONFIRM.H"
#include	"FILEMAN.H"
#include	"MYMATH.H"
#include	"MONOTXT2.H"

MonoText	Mono_Text;
 int bfieldbeingfilled=1;

#include	"MYANGLES.H"
#include	"MAKEBF.H"
#include	"BFNUMBER.H"
#include	"PERSONS2.H"
#include 	"MEMAIN.H"
#include	"MAPLOAD.H"

#include "INTABLE.H"
INTABLE(TMissionEditor::GridConsts);
LevelDrop Level_Drop[4];

static STARTUPINFO sui=
{
	sizeof(STARTUPINFO),
	NULL,NULL,
	"Texture loading... please ignore",
	0,0,
	400,200,
	40,20,
	0,
	STARTF_USECOUNTCHARS+STARTF_USEPOSITION+STARTF_USESIZE+STARTF_USESHOWWINDOW,
	SW_SHOWMINIMIZED,
	0,
	NULL,
	0,0,0
};
static PROCESS_INFORMATION	pi;

extern	GlobalsInfo	GR_MainObjective,GR_SubObjective,GR_WP1,GR_WP2,GR_WP3;
void	TMissionEditor::AccumulateLoadedCount()
{
	SetMaxMobCnt();

	for (UniqueID i=UID_Null;(int)i<(int)IllegalSepID;i=UniqueID((int)i+1))
	{
		ItemBasePtr B=*Persons2::ConvertPtrUID(i);
		info_event* E=NULL;
		if (B)
			switch (B->Status.size)
			{
			case WAYPOINTSIZE:
			{
				E=((info_waypoint*)*B)->events;
				MissionEditor->WayPointCnt++;
			}
			break;
			case ITEMSIZE:
				E=((info_itemS*)*B)->events;
				switch (Persons2::getbandfromUID(i))
				{
				case	SagBAND:				MissionEditor->RedAcCnt++;				break;
				case	RealAcBAND:				MissionEditor->BlueAcCnt++;				break;
				case	BritBoatBAND:				MissionEditor->RedTanksCnt++;			break;
				case	GermBoatBAND:			MissionEditor->BlueTanksCnt++;			break;
				}
			break;
			case AIRSTRUCSIZE:
			case MOBILESIZE:
			{
				info_grndgrp* G=*B;
				int count=G->inform.Evaluate();
				Persons2::FixupRouteOwner(G->uniqueID.count,G->wpref);
				Persons2::FixupRouteOwner(G->uniqueID.count,G->wpref);
				if (count==ENABLE_COMPLEX_VAL)
					count=0;
				switch (Persons2::getbandfromUID(i))
				{
				case	SagBAND:
				{
								MissionEditor->RedAcCnt+=count;
							break;
				}
				case	RealAcBAND:
				{
								MissionEditor->BlueAcCnt+=count;
							break;
				}
				case	BritBoatBAND:				MissionEditor->RedTanksCnt+=count;			break;
				case	GermBoatBAND:			MissionEditor->BlueTanksCnt+=count;			break;
				}
				E=G->events;
			}
			break;
			}
	}
		DisableWPUsageifnecessary();
}
bool	TMissionEditor::CheckObjectives()
{
	bool rv=true;
	return	rv;
}
void  __fastcall TMissionEditor::DisableWPUsageifnecessary()
{

	if ( WayPointCnt >= WayPointMax)
	{
		ResetSpeedButtons();
		if (	(SB_CP_Aircraft->Down == true)
				||	(SB_A_Aircraft->Down== true)
				||	(SB_CP_Train->Down== true)
				||	(SB_A_Train->Down== true)
				||	(SB_CP_Truck->Down== true)
				||	(SB_A_Truck->Down== true)
				||	(SB_A_Troops->Down== true)
				||	(SB_CP_Troops->Down== true)
				||	(SB_CP_Tank->Down== true)
				||	(SB_A_Tank->Down== true)
				||	(SB_Route->Down== true)
			)
			{
				SB_Arrow->Down = true;
				currtransient = T_NONE;
				currtransientshape = NULL;
			}
		SB_Route->Enabled = false;
		SB_CP_Aircraft->Enabled = false;
		SB_A_Aircraft->Enabled = false;
		SB_CP_Train->Enabled = false;
		SB_CP_Truck->Enabled = false;
		SB_CP_Troops->Enabled = false;
		SB_A_Train->Enabled = false;
		SB_A_Truck->Enabled = false;
		SB_A_Troops->Enabled = false;
		SB_CP_Tank->Enabled = false;
		SB_A_Tank->Enabled = false;
		if (WayPointForm)
		{
			WayPointForm->WPBefore->Enabled = false;
			WayPointForm->WPAfter->Enabled = false;
		}
	}
	else
	{
		SB_Route->Enabled = true;
	   AcSpdButtonState();
		if (WayPointForm)
		{
			WayPointForm->WPBefore->Enabled = true;
			WayPointForm->WPAfter->Enabled = true;
		}
		MobileSpdButtonState();
	}

	UniqueID uid;
	
	uid = Persons2::findavailuid(BritAAASiteBAND);
	if ((int)UID_Null == (int)uid)
	{
		SB_CP_AAA->Enabled = false;
		SB_CP_AAA_T->Enabled = false;
	}else
	{
		SB_CP_AAA->Enabled = true;
		SB_CP_AAA_T->Enabled = true;
	}
	 uid = Persons2::findavailuid(GermAAASiteBAND);
	if ((int)UID_Null == (int)uid)
	{
		SB_A_AAA->Enabled = false;
		SB_A_AAA_T->Enabled = false;
	}else
	{
		SB_A_AAA->Enabled = true;
		SB_A_AAA_T->Enabled = true;
	}

	uid = Persons2::findavailuid(MissileBAND);
	if ((int)UID_Null == (int)uid)
	{
		SB_Group->Enabled = false;
		SB_Group_T->Enabled = false;
	}
	else
	{
		SB_Group->Enabled = true;
		SB_Group_T->Enabled = true;
	}



	Invalidate();
}
int  __fastcall TMissionEditor::IncMobileCounters(UniqueIDBand  uidband,int cnt)
{
	if	((int)uidband == (int)GermBoatBAND)
	{
		if (((int)cnt+BlueGroundMobilesCnt) > BlueGroundMobilesMax)
			cnt = BlueGroundMobilesMax - BlueGroundMobilesCnt;
		BlueGroundMobilesCnt += cnt;
	}else if ((int)uidband == (int)BritBoatBAND)
	{
		if (((int)cnt+RedGroundMobilesCnt) > RedGroundMobilesMax)
			cnt = RedGroundMobilesMax - RedGroundMobilesCnt;
		RedGroundMobilesCnt += (int)cnt;
	}
	return (cnt);
}

 void __fastcall TMissionEditor::InitCampaign()
 {
	currmission = 0;

 }

 void __fastcall TMissionEditor:: SetMaxMobCnt()
 {

	RedAcMax  = (int)Persons2::uidbandmax[SagBANDNum] - (int)Persons2::uidbandbase[SagBANDNum]-1;
	BlueAcMax = (int)Persons2::uidbandmax[RealAcBANDNum] - (int)Persons2::uidbandbase[RealAcBANDNum]-1;
		RedAcMax -=	MAXACINPLAYERSQUAD;
   BlueAcCnt = 0;
   RedAcCnt = 0;
   RedGroundMobilesCnt = 0;
   BlueGroundMobilesCnt = 0;
   RedTanksCnt = 0;
   BlueTanksCnt = 0;
   WayPointCnt = 0;
   RedGroundMobilesMax  = 32;
   BlueGroundMobilesMax = 32;
   WayPointMax = (int)Persons2::uidbandmax[WayPointBANDNum] - (int)Persons2::uidbandbase[WayPointBANDNum]-1;
   RedTanksMax  =  100;
   BlueTanksMax =  100;
   DisableWPUsageifnecessary();
 }

void	TMissionEditor::QuickDisassemble(char* line)
{
}
void __fastcall TMissionEditor::RunMissionClick(TObject *)
{
	if (!BfieldForm->SaveMission(bfieldbeingfilled))
		return;
	TClipboard*	MyBoard=Clipboard();
	AnsiString tmp=(AnsiString)"MED: not working...";
	MyBoard->AsText=tmp;
	sleep(3);
	AnsiString tmp2=MyBoard->AsText;
	if (tmp==tmp2)
	{
		char	path[300];
		strcpy (path,GetCommandLine ());
		int i=1;
		while (path[i]>=' ' && path[i]!='"')
			i++;
		while (i>0 && path[i]!=':' && path[i]!='\\')
			i--;
		i--;
		while (i>0 && path[i]!=':' && path[i]!='\\')
			i--;
		if (i==2 && path[1]==':')
			i++;
		path[i]=0;
		char cmd[300];
		char line[300];
		strcpy(cmd,path);
		strcpy(line,path);
		if (i==3 && cmd[1]==':')
		{
			cmd[2]=0;
			line[2]=0;
		}
		strcat(cmd,"\\winfly.exe");
		strcat(line,"\\winfly.exe\"");

		CreateProcess(	cmd+1,line,
						NULL,NULL,
						FALSE,CREATE_DEFAULT_ERROR_MODE | NORMAL_PRIORITY_CLASS,
						NULL,path+1,
						&sui,&pi
						);
	}
}
void __fastcall TMissionEditor::ScrollMouseDown(TObject *Sender,
	TMouseButton Button, TShiftState Shift, int X, int Y)
{
	TComponent* s=(TComponent*)Sender;
    if ((int)Button==(int)mbRight)
    {
		POINT p={X,Y};
		p=((TControl*)Sender)->ClientToScreen(p);
		PopupScale->Popup(p.x,p.y);

    }
    else
		if (s->Tag&1)
			HS_Scroll.OnPress(Sender,X);
		else
			VS_Scroll.OnPress(Sender,Y);
}

void __fastcall TMissionEditor::ScrollMouseDown2(TObject *Sender,
	TMouseButton Button, TShiftState Shift, int X, int Y)
{
	TLabel* l=(TLabel*)Sender;
	ScrollMouseDown(l->FocusControl,Button,Shift,X,Y);
}
void __fastcall TMissionEditor::ScrollMouseUp(TObject *Sender,
	TMouseButton Button, TShiftState Shift, int X, int Y)
{
	if (VS_Scroll.downpos)
		VS_Scroll.OnRelease(Sender);
	else if (HS_Scroll.downpos)
		HS_Scroll.OnRelease(Sender);
}
void __fastcall TMissionEditor::ScrollMouseMove(TObject *Sender,
	TShiftState Shift, int X, int Y)
{
	if (VS_Scroll.downpos)
		VS_Scroll.OnMove(Y);
	else if (HS_Scroll.downpos)
		HS_Scroll.OnMove(X);

}

Bool	DidRepos=FALSE;
void __fastcall TMissionEditor::ScrollResize(TObject *Sender)
{

	int newh=0,neww=0;
	if (ScrollBox->Width>1280)
    {
    	neww=1280-((TControl*)Sender)->Width;

    }
	if (ScrollBox->Height>1280)
    {
    	newh=1280-((TControl*)Sender)->Height;
    }
    if (neww||newh)
    {

    	int t=Top;
        int l=Left;
    	newh+=Height;
        neww+=Width;
        WindowState=wsNormal;
        Width=neww;
        Height=newh;
        Left=l;
        Top=t;
        DidRepos=TRUE;
    }

		VS_Scroll.OnResize();
		HS_Scroll.OnResize();


}
#include	<dos.h>
void __fastcall TMissionEditor::IdleTime(TObject* Sender, bool &Done)
{
	if (DidRepos)
    {
    	Realign();
        BACKPANEL->Realign();
		DidRepos=FALSE;
    }

    PushDragIdle();
	ScrollIdle();
    MapIdle();
   	Done=true;
}

bool __fastcall TMissionEditor::ScrollIdle()
{
	if (VS_Scroll.downpos<0)
		VS_Scroll.OnMove(1);
	else if (HS_Scroll.downpos<0)
		HS_Scroll.OnMove(1);
	else
		return false;
    return true;
}

RScrollBar::RScrollBar(
		TPanelPtr	spuck,TPanelPtr sback,TControl* svback,
		TPanelPtr spgless,TPanelPtr sstepless,TPanelPtr szoomless,TPanelPtr ssetmin,
		TPanelPtr spgmore,TPanelPtr sstepmore,TPanelPtr szoommore,TPanelPtr ssetmax,
		TLabelPtr stxtless,TLabelPtr stxtmore,DHH_BarMoved smoved,TForm* sparent)
{

	parent=sparent;
	parentmoved=smoved;
	txtless=stxtless;
	txtmore=stxtmore;
	puck=spuck;
	back=sback;
	vback=svback;
	pgless=spgless,
	stepless=sstepless,
	zoomless=szoomless,
	setmin=ssetmin,
	pgmore=spgmore,
	stepmore=sstepmore,
	zoommore=szoommore,
	setmax=ssetmax;
	if (setmax->Width>3)
	{
		puck->Tag=0;
		pgless->Tag=0;
		stepless->Tag=0;
		zoomless->Tag=0;
		setmin->Tag=0;
		pgmore->Tag=0;
		stepmore->Tag=0;
		zoommore->Tag=0;
		setmax->Tag=0;
		cornertext=&vtext;
		GetExt=&GetH;
		SetExt=&SetH;
	}
	else
	{
		puck->Tag=1;
		pgless->Tag=1;
		stepless->Tag=1;
		zoomless->Tag=1;
		setmin->Tag=1;
		pgmore->Tag=1;
		stepmore->Tag=1;
		zoommore->Tag=1;
		setmax->Tag=1;
		cornertext=&htext;
		GetExt=&GetW;
		SetExt=&SetW;
	}
	downpos=0;
	max=0;min=0;
	pix2scale=0;
}
const float ROOT_2=1.25992105;

int		zoombase[]={2,8,32,128,512,2048,8192,32768,128*1024,2*1024*1024,8*1024*1024,32*1024*1024,128*1024*1024};
float	zoomopt[]={1.0,1.280014,1.600007,2.0,2.666687,3.20002,4.0};

void	RScrollBar::ScaleClose(int tag)
{
    int pow4=tag/10;
    int	subscale=tag%10;
    pix2scale=zoombase[pow4]*zoomopt[subscale];
	OnResize();
	SetZoomCaption();
	parentmoved(parent,pix2scale,curr);
}
void __fastcall TMissionEditor::ScaleClose(TObject *Sender)
{
	VS_Scroll.ScaleClose(((TComponent*)Sender)->Tag);



}
void	RScrollBar::OnPress(TObject* b,int startval)
{
if (min!=max)
	if (b==puck)
	{
		downpos=startval;
	}
	else
	if (b==pgless)
	{
		curr=curr-page;
		if (curr<min)
			curr=min;
		if (int((curr-min)/bar2scale)!=GetExt(pgless))
			SetExt(pgless,(curr-min)/bar2scale);
		txtless->Caption=cornertext(curr);
		txtmore->Caption=cornertext(curr+page);
		parentmoved(parent,0.0,curr);
        downpos=-4;
	}
	else
	if (b==pgmore)
	{
		curr=curr+page;
		if (curr>max-page)
			curr=max-page;
		if (int((curr-min)/bar2scale)!=GetExt(pgless))
			SetExt(pgless,(curr-min)/bar2scale);
		pgless->Left=0;
		pgless->Top=0;
		txtless->Caption=cornertext(curr);
		txtmore->Caption=cornertext(curr+page);
		parentmoved(parent,0.0,curr);
        downpos=-3;
	}
	else
	if (b==stepless)
	{
		downpos=-2;
		OnMove(0);
		parentmoved(parent,0.0,curr);
	}
	else
	if (b==stepmore)
	{
		downpos=-1;
		OnMove(0);
		pgless->Left=0;
		pgless->Top=0;
		parentmoved(parent,0.0,curr);
	}
	else
	if (b==zoomless)
	{

        int zoomb=0,zooms=0;
		while (pix2scale>zoombase[zoomb+1])
        	zoomb++;
    	zoomb=zoombase[zoomb];
        pix2scale/=zoomb;
        while (pix2scale>zoomopt[zooms+1])
        	zooms++;
        pix2scale=zoomb*zoomopt[zooms];
		OnResize();
        SetZoomCaption();
		parentmoved(parent,pix2scale,curr);
	}
	else
	if (b==zoommore)
	{
		int zoomb=0,zooms=0;
		while (pix2scale>=zoombase[zoomb+1])
        	zoomb++;
    	zoomb=zoombase[zoomb];
        pix2scale/=zoomb;
        while (pix2scale>=zoomopt[zooms+1])
        	zooms++;
        pix2scale=zoomb*zoomopt[zooms+1];
  		curr+=page;
		OnResize();
 		OnPress(pgless,0);
        SetZoomCaption();
		parentmoved(parent,pix2scale,curr);
	}
	else
	if (b==setmin)
	{
		SetExt(pgless,0);
		curr=min;
		txtless->Caption=cornertext(curr);
		txtmore->Caption=cornertext(curr+page);
		parentmoved(parent,0.0,curr);
	}
	else
	if (b==setmax)
	{
		SetExt(pgless,GetExt(back)-GetExt(puck));
		pgless->Left=0;
		pgless->Top=0;
		SetExt(pgmore,0);
		curr=max-page;
		txtless->Caption=cornertext(curr);
		txtmore->Caption=cornertext(curr+page);
		parentmoved(parent,0.0,curr);
	}
}
void	RScrollBar::OnRelease(TObject* b)
{
	downpos=0;
}
void	RScrollBar::OnMove(int pos)
{
	if (downpos>=0)
	{

		pos-=downpos;
		curr+=pos*bar2scale;
		if (curr<min)
		{
			curr=min;
			SetExt(pgless,0);
		}
		else
		if (curr>max-page)
		{
			curr=max-page;
			SetExt(pgless,GetExt(back)-GetExt(puck));
			SetExt(pgmore,0);
		}
		else
		{
			SetExt(pgless,GetExt(pgless)+pos);
			pgless->Left=0;
			pgless->Top=0;
		}

		txtless->Caption=cornertext(curr);
		txtmore->Caption=cornertext(curr+page);
		parentmoved(parent,0.0,curr);

	}
	else
    {
	    switch (downpos)
	    {
    	case -1:
		{
			curr=curr+pix2scale*4;
			if (curr>max-page)
				curr=max-page;
			if (int((curr-min)/bar2scale)!=GetExt(pgless))
				SetExt(pgless,(curr-min)/bar2scale);
			txtless->Caption=cornertext(curr);
			txtmore->Caption=cornertext(curr+page);
			parentmoved(parent,0.0,curr);
		}
    	break;
	    case -2:
		{
			curr=curr-pix2scale*4;
			if (curr<min)
				curr=min;
			if (int((curr-min)/bar2scale)!=GetExt(pgless))
				SetExt(pgless,(curr-min)/bar2scale);
			txtless->Caption=cornertext(curr);
			txtmore->Caption=cornertext(curr+page);
            parentmoved(parent,0.0,curr);
		}
    	break;
	    case -3:
		{
			curr=curr+pix2scale*64;
			if (curr>max-page)
				curr=max-page;
			if (int((curr-min)/bar2scale)!=GetExt(pgless))
				SetExt(pgless,(curr-min)/bar2scale);
			txtless->Caption=cornertext(curr);
			txtmore->Caption=cornertext(curr+page);
			parentmoved(parent,0.0,curr);
		}
	    break;
    	case -4:
		{
			curr=curr-pix2scale*64;
			if (curr<min)
				curr=min;
			if (int((curr-min)/bar2scale)!=GetExt(pgless))
				SetExt(pgless,(curr-min)/bar2scale);
			txtless->Caption=cornertext(curr);
			txtmore->Caption=cornertext(curr+page);
			parentmoved(parent,0.0,curr);
		}
    	}
    }
}
void	RScrollBar::OnResize()
{
	if (max!=min)
	{
		bar2scale=double(max-min)/GetExt(back);
		if ((curr-min)>=0)
			SetExt(pgless,int((curr-min)/bar2scale));
		else
            SetExt(pgless,0);
		page=int(GetExt(vback)*pix2scale);
		if (page>max-min)
			page=max-min;
		SetExt(puck,int(page/bar2scale));
		txtless->Caption=cornertext(curr);
		txtmore->Caption=cornertext(curr+page);
		parentmoved(parent,0.0,curr);
	}
}
AnsiString	RScrollBar::vtext(int i)
{

	char buff[20];
    i=60*60*3080*40-i;
    int s=i/3080;
    i=i%3080;

	sprintf(buff,"%02d� %02d\" %02d' %02dm ",
	s/(60*60),(s%(60*60))/60,s%60,i/100);
	return((AnsiString)buff);
}
AnsiString	RScrollBar::htext(int i)
{
	char buff[20];
    int s=i/2500;
    s+=120*60*60;
    i=i%2500;
	sprintf(buff,"%02d� %02d\" %02d' %02dm ",
	s/(60*60),(s%(60*60))/60,s%60,i/100);
	return((AnsiString)buff);
}
RScrollBar::SetScroll(int scurr,double spix2scale,int smax,int smin)
{
	curr=scurr;
	if (spix2scale!=0.0)
	{
		if (spix2scale==pix2scale)
			spix2scale=0.0;
		else
			pix2scale=spix2scale;
	}

	if (smax!=-1)
	{
		max=smax;
		min=smin;
	}
	OnResize();
	if (spix2scale)
    {
        SetZoomCaption();
    }
	parentmoved(parent,spix2scale,curr);
	return 0;
}

void	RScrollBar::SetZoomCaption()
{
	    AnsiString C1=" ",C2="",C3="";
		if (puck->Width>30)
			C2=C1+int(pix2scale+0.0001)+C1;
		else
        if (pgless->Width>100)
        	C1=C1+int(pix2scale+0.0001)+C1;
        else
        if (pgmore->Width>100)
        	C3=C1+int(pix2scale+0.0001)+C1;
        pgmore->Caption=C3;
        puck->Caption=C2;
        pgless->Caption=C1;
}
void	TMissionEditor::BARMOVED(VS)
{
	int currx=HS_Scroll.GetPos();
	if (scale)
	{
		HS_Scroll.SetScroll(currx,scale);
	}
    BarMoved(currx,VS_pos,scale);

}
void	TMissionEditor::BARMOVED(HS)
{
	int curry=VS_Scroll.GetPos();
	if (scale)
	{
		VS_Scroll.SetScroll(curry,scale);
	}
    BarMoved(HS_pos,curry,scale);

}


UINT	cfreq;UINT cfsrc;
HANDLE  gmem;
BITMAPINFO	bmi={{sizeof(BITMAPINFOHEADER),2048,2048,1,8,BI_RGB,2048*2048,1,1,0,0}};

struct Bmi2:public BITMAPINFO
{
	char palspace[1020];
}	BMI2,BMI3;

void	TMissionEditor::InitPaintGrid()
{
	loadrequested=FALSE;
    leveldrop=Level_Drop;
    new MapLoad();
	FILE* f=fopen("blank256.bmp","rb");
    fread(&BMI2,14,1,f);
    fread(&BMI2,sizeof(Bmi2),1,f);
    fclose(f);
    BMI2.bmiHeader.biHeight=2048;
    BMI2.bmiHeader.biWidth=2048;
    BMI2.bmiHeader.biClrUsed=256;
    BMI2.bmiHeader.biClrImportant=256;
    BMI3=BMI2;
    for (int i=0;i<256;i++)
	    UWordP(BMI3.bmiColors)[i]=i;

	#define	box1(x,y) RealPoints[x][y].box=PB##x##y;
    #define boxrow(y)  \
   	box1(0,y) box1(1,y) box1(2,y) box1(3,y) box1(3,y) box1(4,y) box1(5,y)
    boxrow(0)
    boxrow(1)
    boxrow(2)
    boxrow(3)
    boxrow(4)
    boxrow(5)

    CurrCanvas=&PaintGrid[0][0];
	cfreq=RegisterClipboardFormat("RowanTT2Req");
	cfsrc=RegisterClipboardFormat("RowanTT2Sup");
	CreateProcess(
     					"\\utilsrc\\tt2\\wtt2.exe","\\utilsrc\\tt2\\wtt2.exe -dk -d9rcdwc",
        					NULL,NULL,
							FALSE,IDLE_PRIORITY_CLASS,
							NULL,"\\bob\\src\\meditor",
							&sui,&pi
							);

    leveldrop[0].minscale=32768;leveldrop[0].blblk=641111;
    leveldrop[1].minscale= 8192;leveldrop[1].blblk=161111;
    leveldrop[2].minscale= 2048;leveldrop[2].blblk= 41111;
    leveldrop[3].minscale=  512;leveldrop[3].blblk=  1111;

    paintpos=&PaintGrid[0];
    cmpixscale=20480.0;
    int cmpertile=256*cmpixscale;
    Color=clNone;
    Brush->Style=bsClear;
    Panel5->Color=clNone;
    Panel5->Brush->Style=bsClear;
    Panel4->Color=clNone;
    Panel4->Brush->Style=bsClear;
    ScrollBox->Color=clNone;
    ScrollBox->Brush->Style=bsClear;
    mtbackdrop=new Graphics::TBitmap;
    mtbackdrop->LoadFromFile("blank256.bmp");
   	for (int x=0;x<REALMAXPAINT;x++)
		for (int y=0;y<REALMAXPAINT;y++)
        {
        	PaintGrid[x]+y=&RealPoints[x][y];
        	PaintGrid[x][y]->Width=256;
        	PaintGrid[x][y]->Height=256;
            PaintGrid[x][y].WX=16*1024*1024+cmpertile*x;
            PaintGrid[x][y].WZ=cmpertile*y;
        	PaintGrid[x][y]->Top=y*256;
            PaintGrid[x][y]->Left=x*256;
            PaintGrid[x][y]->Tag=x+y*65536;
            PaintGrid[x][y].gridxblk=x;
            PaintGrid[x][y].dirty=true;
            PaintGrid[x][y].gridyblk=y;
            PaintGrid[x][y]->Color = (TColor)0;
			PaintGrid[x][y]->Canvas->Brush->Style = bsClear;
            PaintGrid[x][y].backdrop=new Graphics::TBitmap;
            PaintGrid[x][y].backdrop->LoadFromFile("blank256.bmp");
        }
    for (int dx=0;dx<=GRIDMAXPAINT;dx+=REALMAXPAINT)
    	for (int dy=0;dy<GRIDMAXPAINT;dy+=REALMAXPAINT)
        	for (int x=0;x<REALMAXPAINT;x++)
            	for (int y=0;y<REALMAXPAINT;y++)
                	PaintGrid[x+dx]+(y+dy)=PaintGrid[x]+y;

    StartBlockLoad(0,0,0,true);

	VS_Scroll.SetScroll(0,cmpixscale,64*1024*1024);
	HS_Scroll.SetScroll(0,cmpixscale,16*4*1024*1024);

}
LevelDrop::LevelDrop(int scale):
        	dirty(0xf)
        {
        	minscale=scale;
        	px=py=0x0000000;
        }

void	TMissionEditor::ExitPaintGrid()
{
   	for (int x=0;x<REALMAXPAINT;x++)
		for (int y=0;y<REALMAXPAINT;y++)
			if (&PaintGrid[x][y])
				delete	PaintGrid[x][y].backdrop;
    delete		mtbackdrop;
    while (!OpenClipboard(NULL))
    	Sleep(0);
	gmem=GlobalAlloc(GMEM_MOVEABLE+GMEM_DDESHARE,8);
    UWord* str=(UWord*)GlobalLock(gmem);
    *str='Q';
    EmptyClipboard();
    SetClipboardData(cfreq,gmem);
	CloseClipboard();
    GlobalUnlock(gmem);
}

void	TMissionEditor::BarMoved(int newx,int newy,double newscale)
{
	int dwx=newx-paintpos[0][0].WX;
    int	dwy=newy-paintpos[0][0].WZ;
    int dpx=dwx/cmpixscale;
    int	dpy=dwy/cmpixscale;
    bool	changed=false;
    int sx=paintpos[0][0].gridxblk;
    int sy=paintpos[0][0].gridyblk;
	if ((newscale && newscale!=cmpixscale) || dpx<-1024 || dpx>1024+256 || dpy<-1024 || dpy>1024+256)
    {
        if (newscale)
        	cmpixscale=newscale;
        int blocksize=cmpixscale*256;
        dpx=newx%blocksize;
        dwx=newx-dpx;
        dpy=newy%blocksize;
        dwy=newy-dpy;
        dpx/=cmpixscale;
        dpy/=cmpixscale;
        paintpos=PaintGrid;
        newscale=cmpixscale;
       	for (int x=0;x<int(REALMAXPAINT);x++)
        {
        	for (int y=0;y<int(REALMAXPAINT);y++)
			{
            	setdrawpos(paintpos[x][y],dwx+x*blocksize,dwy+y*blocksize);
            }
        }


    }
    else
    {
        ScrollBox->ScrollBy(-(dpx+paintpos[0][0]->Left),-(dpy+paintpos[0][0]->Top));
        ScrollBox->VertScrollBar->Visible=FALSE;
        ScrollBox->HorzScrollBar->Visible=FALSE;
        if ((ULong)dpx>=256)
        {
			if (dpx>=256)
            {
            	do{
                    double paintdelta=cmpixscale*256;
                    double paintx=paintpos[0][0].WX+int(REALMAXPAINT)*paintdelta;
                    double painty=paintpos[0][0].WZ;
                    for (int y=0;y<int(REALMAXPAINT);y++)
                    {
                        setdrawpos(paintpos[0][y],paintx,painty);
                        painty+=paintdelta;
                    }
                	sx+=1;
                    if (sx>=REALMAXPAINT)
                    	sx-=REALMAXPAINT;
		            paintpos=PaintGrid[sx](sy);
                    dpx-=256;
                }while(dpx>=256);
            }
            else
            {
            	do{
                    double paintdelta=cmpixscale*256;
                    double paintx=paintpos[0][0].WX-paintdelta;
                    double painty=paintpos[0][0].WZ;
                	sx-=1;
                    if (sx<0)
                    	sx+=REALMAXPAINT;
		            paintpos=PaintGrid[sx](sy);
                    for (int y=0;y<int(REALMAXPAINT);y++)
                    {
                        setdrawpos(paintpos[0][y],paintx,painty);
                        painty+=paintdelta;
                    }
                    dpx+=256;
                }while(dpx<0);
            }
        	changed=true;
		}
        if ((ULong)dpy>=256)
		{
			if (dpy>=256)
    		{
            	do{
                    double paintdelta=cmpixscale*256;
                    double paintx=paintpos[0][0].WX;
                    double painty=paintpos[0][0].WZ+int(REALMAXPAINT)*paintdelta;
                    for (int x=0;x<int(REALMAXPAINT);x++)
                    {
                        setdrawpos(paintpos[x][0],paintx,painty);
                        paintx+=paintdelta;
                    }
                	sy+=1;
                    if (sy>=REALMAXPAINT)
                    	sy-=REALMAXPAINT;
		            paintpos=PaintGrid[sx](sy);
                    dpy-=256;
                }while(dpy>=256);
            }
            else
            {
            	do{
                    double paintdelta=cmpixscale*256;
                    double paintx=paintpos[0][0].WX;
                    double painty=paintpos[0][0].WZ-paintdelta;
                	sy-=1;
                    if (sy<0)
                    	sy+=REALMAXPAINT;
		            paintpos=PaintGrid[sx](sy);
                    for (int x=0;x<int(REALMAXPAINT);x++)
                    {
                        setdrawpos(paintpos[x][0],paintx,painty);
                        paintx+=paintdelta;
                    }
                    dpy+=256;
                }while(dpy<0);
            }
        	changed=true;
        }
        if (changed)
        {
        	dpx=dpx;
        }
        {
        	dpy=-dpy;
            dpx=-dpx;
        	for (int x=0;x<int(REALMAXPAINT);x++)
            {
            	for (int y=0;y<int(REALMAXPAINT);y++)
                {
   					int xx=dpx+256*x,yy=dpy+256*y;
					if (paintpos[x][y]->Left!=xx)
  	                    paintpos[x][y].box->Left=xx;
                    if (paintpos[x][y]->Top!=yy)
	                    paintpos[x][y].box->Top=yy;
                }
            }
        }

    }
}


void	TMissionEditor::setdrawpos(MapBlock& paintpos,int paintx,int painty)
{
	paintpos.box->Invalidate();
	paintpos.WX=paintx;
    paintpos.WZ=painty;
    paintpos.scaled=false;
    paintpos.dirty=true;
}
bool TMissionEditor::MapIdle()
{

    if (leveldrop[0].maps[0].c==NULL)
    {

	    for (int l=1;l<4;l++)
    		for (int b=0;b<4;b++)
        		if (leveldrop[l].maps[b].c==NULL)
                {
                    leveldrop[l].maps[b].h=
                    	CreateDIBSection(NULL,&bmi,DIB_RGB_COLORS,
                        					(void**)(&leveldrop[l].maps[b].c),
                                            NULL,NULL);
                    return false;
                }
		leveldrop[0].maps[0].h=
   			CreateDIBSection(NULL,&bmi,DIB_RGB_COLORS,
  	    					(void**)(&leveldrop[0].maps[0].c),
							NULL,NULL);

		return false;
    }
	static MonoText Mono_text(0xb0000+160*18+80);
	    for (int l=1;l<4;l++)
    		for (int b=0;b<4;b++)
				if (!leveldrop[l].dirty[b])
                	Mono_text.PrintF(20+b*5,l,"C    ");
                else
                	for (int s=0;s<4;s++)
                    	if (leveldrop[l].maps[b].scaled[s])
                        	Mono_text.PrintF(20+b*5+s,l,"s");
                        else
                        	Mono_text.PrintF(20+b*5+s,l,"d");

	for (int x=0;x<REALMAXPAINT;x++)
    	for (int y=0;y<REALMAXPAINT;y++)
			if (!paintpos[x][y]->Visible)
            {
		    	if (loadrequested)	return false;

				paintpos[x][y]->Visible=true;
                paintpos[x][y]->Invalidate();
                return false;
            }

	for (int x=0;x<REALMAXPAINT;x++)
    	for (int y=0;y<REALMAXPAINT;y++)
        {
        	if (!paintpos[x][y].dirty)
	            Mono_text.PrintF(x,y,"c");
            else
        	if (paintpos[x][y].scaled)
	            Mono_text.PrintF(x,y,"s");
            else
	            Mono_text.PrintF(x,y,"d");

        	if (CouldDoBetter(paintpos[x][y]))
            {
	        	if (!paintpos[x][y].dirty)
		            Mono_text.PrintF(x,y,"C");
        	    else
        		if (paintpos[x][y].scaled)
	            	Mono_text.PrintF(x,y,"S");
	            else
		            Mono_text.PrintF(x,y,"D");
                RescaleArt(paintpos[x][y]);
                paintpos[x][y]->Invalidate();
            	return false;
            }
        }
    int order=  0x00010203;
	if (cmpixscale>=leveldrop[1].minscale)
        order=0x00030201;
    else if (cmpixscale>=leveldrop[2].minscale)
    	order=0x00010302;

    for (int l=order&0x0f;order;order>>=8,l=order&0x0f)
    	for (int b=0;b<4;b++)
        	if (leveldrop[l].dirty[b])
            {
            	int x=(leveldrop[l].px+(b&1))*leveldrop[l].minscale*2048,
                	y=(leveldrop[l].py+(b>>1))*leveldrop[l].minscale*2048;
				if (x<0)	x+=2*leveldrop[l].minscale*2048;
				if (y<0)	y+=2*leveldrop[l].minscale*2048;
				if (x>=512*256*8*8*8)	x-=2*leveldrop[l].minscale*2048;
				if (y>=512*256*8*8*8)	y-=2*leveldrop[l].minscale*2048;

                StartBlockLoad(l,x,y,false);
                return false;
            }
	return false;
}

bool	TMissionEditor::CouldDoBetter(MapBlock& map)
{
	if (!map.dirty)
    	return FALSE;
    else
    if (!map.scaled)
    	return TRUE;
    else
    {
		int level=3;

        if (cmpixscale>leveldrop[1].minscale)
        	level=0;
        else
	        while	(leveldrop[level].minscale<cmpixscale)
    	    	level--;
		LevelDrop& ld=leveldrop[level];
		int dx=map.WX/(ld.minscale*2048)-ld.px;
		int dy=map.WZ/(ld.minscale*2048)-ld.py;
		if ((dx&-2)==0 && (dy&-2)==0)
        	if (!ld.dirty[dx+dy*2])
	        	return TRUE;
            else
            	return FALSE;
        else
	    	return TRUE;
    }
}

void __fastcall TMissionEditor::RescaleArt(MapBlock& block)
{
    	int	paintx=block.WX;
    	int	painty=block.WZ;
        int newscale=cmpixscale;

		int level=3;
        if (newscale>leveldrop[1].minscale)
        	level=0;
        else
	        while	(leveldrop[level].minscale<newscale)
    	    	level--;
        LevelDrop& ld=leveldrop[level];
        int	blky,blkx=0;

        if (paintx<blkx || painty<0 || paintx>=4*64*256*1024|| painty>=4*64*256*1024)
        {
		    TRect scaletrg=Rect(0,0,256,256);
            block.backdrop->Canvas->Brush->Color=(TColor)0xffffff;
            block.backdrop->Canvas->FillRect(scaletrg);
            block.dirty=false;
            return;

        }
       	block.scaled=false;

        if (GetBlock( level,paintx,painty,&blkx,&blky))
	    	block.dirty=false;
        else
        	block.scaled=true;

        block.backdrop->Canvas->CopyMode=cmSrcCopy;

        if (blkx<0||blkx>=2||blky<0||blky>=2)
        	blkx=blkx;
	    HBITMAP h=block.backdrop->Canvas->Handle;
        SetStretchBltMode(h,COLORONCOLOR);
        int dx=paintx/ld.minscale-(ld.px+blkx)*2048;
        int dy=painty/ld.minscale-(ld.py+blky)*2048;
        int srcpix=256*newscale/ld.minscale;
        Mono_Text.PrintF("D%i",level);
        if (dx>2048-srcpix || dy>2048-srcpix)
        {
        	TRect wipetrg=Rect(0,0,256,256);
            block.backdrop->Canvas->Brush->Color = (TColor)0x00ff00;
			block.backdrop->Canvas->FillRect(wipetrg);
        }
        StretchDIBits(h,0,255,256,-256,
        			dx,dy,srcpix,srcpix,
        			ld.maps[blkx+blky+blky].c,&BMI2,
			        DIB_RGB_COLORS,SRCCOPY);
       	Mono_Text.PrintF("y");
}

UByte* src;
bool	TMissionEditor::GetBlock(int level,int xreq,int yreq,int* blkx,int* blky)
{
	bool rv=true;
	LevelDrop& ld=leveldrop[level];
    int blcm=(ld.minscale*2048);
    if (blcm==0)
    {
    	blcm=blcm;
    	blcm=blcm;
    }
	int dx=xreq/blcm-ld.px;
	int dy=yreq/blcm-ld.py;
	if (!((dx&-2)==0 && (dy&-2)==0 && !ld.dirty[dx+dy*2]))
    {
 		StartBlockLoad(level,xreq,yreq,false);
        blcm>>=1;
		int qx=xreq/blcm-ld.px*2,
	        qy=yreq/blcm-ld.py*2;
		dx=qx/2;qx=qx%2;
        dy=qy/2;qy=qy%2;
        if (!ld.maps[dx+dy*2].scaled[qx+qy*2])
        {
        	int px,py;
            Mono_Text.PrintF("Stretch %i:\t",level);
            GetBlock(level-1,xreq,yreq,&px,&py);
            LevelDrop& lz=leveldrop[level-1];

            if (dy!=0)
            	dy=dy;
            int offset=((ld.px+dx)&3)*512+((ld.py+dy)&3)*512*2048+qx*226+qy*226*2048;
           src=(UByte*)(lz.maps[px+py*2].c+offset);
            ULong* trg=(ULong*)(ld.maps[dx+dy*2].c+qx*904+qy*904*2048);
            Mono_Text.PrintF("Stretching  %i[%i] to %i[%i]",level-1,px+py*2,level,dx+dy*2);
            for (int y=0;y<256+30;y++,trg+=256*7-30,src+=256*7-30)
            	for (int x=0;x<256+30;x++,trg++,src++)
                {
                	int s=*src *0x1010101;
                    s=s;
					trg[0]=trg[512]=trg[1024]=trg[1536]=s;
                }
            if (int(trg)>int(lz.maps[px+py*2].c+2048*2048+256*7-33))
            	dx=dx;
            Mono_Text.PrintF("Done\n");
        	ld.maps[dx+dy*2].scaled[qx+qy*2]=true;
        }
        rv=false;
    }
	*blkx=dx;
	*blky=dy;

    return rv;
}

void	TMissionEditor::StartBlockLoad(int level,int x,int y,bool fast)
{
	LevelDrop::SubDrop tmpdrop;
	int levelcms=leveldrop[level].minscale*2048;
	int xreq=x&-levelcms;
    int yreq=y&-levelcms;
    static bool blocker=true;
	if (!loadrequested && blocker)
    {
		xloadreq=x;
	    yloadreq=y;
    	levelreq=level;
	    loadquick=fast;
		x=xreq;
        y=yreq;
		x/=512*256*8;
        y+=levelcms;
		y/=512*256*8;
    	y=64-y;
	    int	x1=x%8;	x/=8;
    	int	y1=y%8;	y/=8;
	    bloadreq=leveldrop[level].blblk+x*1000+y*100+x1*10+y1;

		while (!OpenClipboard(NULL))
        	Sleep(0);
		gmem=GlobalAlloc(GMEM_MOVEABLE+GMEM_DDESHARE,10);
    	char* str=(char*)GlobalLock(gmem);
    	sprintf(str,"R%06i",bloadreq);
        if (str[3]<'1' || str[3]>'8' || str[4]<'1' || str[4]>'8')
        {
        	str=str;
        	str=str;
        }

	    EmptyClipboard();
    	SetClipboardData(cfreq,gmem);
	    GlobalUnlock(gmem);
		CloseClipboard();
	    loadrequested=TRUE;
    }
	LevelDrop& ld=leveldrop[level];
	int dx=xreq/(ld.minscale*2048)-ld.px;
	int dy=yreq/(ld.minscale*2048)-ld.py;
    if (dx>=3||dx<=-2||dy>=3||dy<=-2)
    {
    	Mono_Text.PrintF("Origin\t");
    	ld.px+=dx;
		ld.py+=dy;
		ld.dirty[0]=true;
        ld.dirty[1]=true;
        ld.dirty[2]=true;
        ld.dirty[3]=true;
		ld.maps[0].scaled=0;
		ld.maps[1].scaled=0;
		ld.maps[2].scaled=0;
		ld.maps[3].scaled=0;
	}
    else
	if ((dx<0||dx>1)&&(dy<0||dy>1))
	{
    	tmpdrop=ld.maps[0];
        ld.maps[0]=ld.maps[3];
        ld.maps[3]=tmpdrop;
    	tmpdrop=ld.maps[1];
        ld.maps[1]=ld.maps[2];
        ld.maps[2]=tmpdrop;
        if (dx<0)
        	ld.px-=1;
        else
           	ld.px+=1;
        if (dy<0)
        	ld.py-=1;
        else
           	ld.py+=1;
        dx=((dx+1)&1);
        dy=((dy+1)&1);
    	Mono_Text.PrintF("Diag %i,%i\t",dx,dy);
       	ld.dirty[dx+dy*2]=true;
        ld.dirty[dx+2-dy*2]=true;
        ld.dirty[dy*2+1-dx]=true;
       	ld.maps[dx+dy*2].scaled=0;
       	ld.maps[dx+2-dy*2].scaled=0;
       	ld.maps[dy*2+1-dx].scaled=0;
    }
    else
    if (dx<0||dx>1)
    {
    	tmpdrop=ld.maps[0];
        ld.maps[0]=ld.maps[1];
        ld.maps[1]=tmpdrop;
    	tmpdrop=ld.maps[2];
        ld.maps[2]=ld.maps[3];
        ld.maps[3]=tmpdrop;
        dx=((dx+1)&1);
        if (dx)
	        ld.px+=1;
        else
    	    ld.px-=1;
    	Mono_Text.PrintF("Col %i\t",dx);
		ld.dirty[dx]=true;
		ld.dirty[dx+2]=true;
       	ld.maps[dx].scaled=0;
       	ld.maps[dx+2].scaled=0;

    }
    else
    if (dy<0||dy>1)
    {
    	tmpdrop=ld.maps[0];
        ld.maps[0]=ld.maps[2];
        ld.maps[2]=tmpdrop;
    	tmpdrop=ld.maps[1];
        ld.maps[1]=ld.maps[3];
        ld.maps[3]=tmpdrop;
        dy=((dy+1)&1);
        if (dy)
           	ld.py+=1;
        else
        	ld.py-=1;
    	Mono_Text.PrintF("Row %i\t",dy);
		ld.dirty[2*dy]=true;
		ld.dirty[2*dy+1]=true;
       	ld.maps[dy*2].scaled=0;
       	ld.maps[dy*2+1].scaled=0;
	}
    tmpdrop.c=NULL;
    tmpdrop.h=NULL;

}

bool	TMissionEditor::DoneLoadBlockReq()
{
    	return true;
}



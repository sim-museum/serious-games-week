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

#include "ACITEM.H"
#include "MEMAIN.H"
#include "SQINFO.H"

#include "STRINGS.H"
			  
#include "WAYPOINT.H"
#include	"WORLDINC.H"
#include	"BFNUMBER.H"
#include	"PERSONS2.H"
#include "GRNDGRP.H"
 #include "BFENUM.H"
#include "READENUM.H"


extern TypeData	typedata[];
extern int AlliedAircraftAvailableToFly[];
extern int CPAircraftAvailableToFly[];
extern int AlliedAircraftAvailable[];
extern int CPAircraftAvailable[];

#pragma link "sampreg"
#pragma resource "*.dfm"
TAcItemForm *AcItemForm;
__fastcall TAcItemForm::TAcItemForm(TComponent* Owner)
	: TForm(Owner)
{
	Font->Color = clWindow;
	Font->Color = clWindowText;
}

void __fastcall TAcItemForm::DeleteCurrTransItem()
{
	ItemBasePtr	I=Persons2::ConvertPtrUID(MissionEditor->currobj);


	if ((int)I->Status.size>(int)MOBILESIZE)
	{
		info_airgrp*	tmp=*Persons2::ConvertPtrUID(MissionEditor->currobj);
			if ((int)tmp->nat == (int)NAT_RED)
			MissionEditor->RedAcCnt -=  tmp->inform.Evaluate();
			else
			MissionEditor->BlueAcCnt -=  tmp->inform.Evaluate();
	}else if ((int)I->Status.size == (int)MOBILESIZE)
   {
		info_grndgrp*	G=*Persons2::ConvertPtrUID(MissionEditor->currobj);
		UniqueIDBand	uidband = Persons2::getbandfromUID(MissionEditor->currobj);

		{
  			if ((int)uidband == (int)BritMobileBAND)
   			MissionEditor->RedGroundMobilesCnt -=  G->inform.Evaluate();
  			else
   			MissionEditor->BlueGroundMobilesCnt -=  G->inform.Evaluate();
		}
   }else
   {
		UniqueIDBand	uidband = Persons2::getbandfromUID(MissionEditor->currobj);

		switch (uidband)
		{
		case	BritBoatBAND:				MissionEditor->RedTanksCnt--;			break;
		case	GermBoatBAND:			MissionEditor->BlueTanksCnt--;			break;
		case	CLRadarBAND:
        case    CHRadarBAND:
		break;
		}
   }

	if ((int)I->Status.size>=(int)MOBILESIZE)
	{
		info_grndgrp*	M=*I;
		UniqueID u=M->wpref;
		while (u)
		{
			info_waypoint* W=*Persons2::ConvertPtrUID(u);
			Persons2::delUID(u);
			MissionEditor->WayPointCnt--;
			if (MissionEditor->WayPointCnt < 0)
				MissionEditor->WayPointCnt = 0;
			u=W->nextwp;   
			MissionEditor->DisableWPUsageifnecessary();
			delete W;
		}
		MissionEditor->currwp=UID_Null;
	}
	MissionEditor->CheckObjectives();

	MissionEditor->UnLockTargetWayPoint(MissionEditor->currobj);


	Persons2::delUID(MissionEditor->currobj);
	MissionEditor->currobj=UID_Null;
	delete I;
}
void __fastcall TAcItemForm::AcceptChanges()
{
	info_airgrp*	tmp=*Persons2::ConvertPtrUID(MissionEditor->currobj);
	MissionEditor->loadedbfs[tmp->bfieldindex].changed=true;

	tmp->squadname = Squadron;

	{
		tmp->form = FormComboBox->ItemIndex;
		tmp->inwing = FormSizeSpinEdit->Value;
		if ((int)tmp->nat == (int)NAT_RED)
		{
			MissionEditor->RedAcCnt -=  tmp->inform.Evaluate();
			tmp->inform = WingSizeSpinEdit->Value;
			MissionEditor->RedAcCnt +=  (int)tmp->inform;
		}else
		{
			MissionEditor->BlueAcCnt -=  tmp->inform.Evaluate();
            tmp->inform = WingSizeSpinEdit->Value;
			MissionEditor->BlueAcCnt +=  (int)tmp->inform;
		}
	}

	if (MissionEditor->Configure_Units == METRIC)
	{
				tmp->vel = (MissionEditor->ValidEdit(SpeedEdit) * 100+50)/36;
				if (tmp->position[0].Evaluate()==ENABLE_COMPLEX_VAL)
					tmp->position[0][1]=
						tmp->World.Y = 100 *  - MissionEditor->ValidEdit(AltEdit);

			}elseif (MissionEditor->Configure_Units == IMPERIAL)
			{
				tmp->vel = (MissionEditor->ValidEdit(SpeedEdit) * 1000+500)/224;
				if (tmp->position[0].Evaluate()==ENABLE_COMPLEX_VAL)
					tmp->position[0][1]=
						tmp->World.Y = 3048 *  - MissionEditor->ValidEdit(AltEdit) / 100;
			}else
			{
				tmp->vel = (MissionEditor->ValidEdit(SpeedEdit) * 100+50)/36;
				if (tmp->position[0].Evaluate()==ENABLE_COMPLEX_VAL)
					tmp->position[0][1]=
						tmp->World.Y = 3048 *  - MissionEditor->ValidEdit(AltEdit) / 100;
			}

	if (Bombs->Checked)
		tmp->bombs = 4;
	else
		tmp->bombs = ENABLE_COMPLEX_VAL;

}
void __fastcall TAcItemForm::InitForm(int X, int Y)
{
	int left = AcItemForm->Left;
	int top = AcItemForm->Top;
	info_airgrp*	ac=*Persons2::ConvertPtrUID(MissionEditor->currobj);

	if (X != 0)
		MissionEditor->FormCoords(X,Y,AcItemFormId,left,top,
							AcItemForm->Width,AcItemForm->Height);

	acvel = ac->vel.Evaluate();
	WorldY = ac->World.Y;

	AcItemForm->Left = left;
	AcItemForm->Top = top;

	Squadron = ac->squadname;
	tmphomebase = ac->homebase;

	tmpplayeracuid =   0;
	{
		PlayerCheckBox->Checked = false;
	}

	if (ac->bombs.Evaluate() == ENABLE_COMPLEX_VAL)
		  Bombs->Checked = false;
	else
		  Bombs->Checked = true;

	SetMaxAc();
}
void __fastcall TAcItemForm::SetMaxAc()
{
	info_airgrp*	ac=*Persons2::ConvertPtrUID(MissionEditor->currobj);

   int maxac,currac;
	if ((int)MissionEditor->currobj == (int)tmpplayeracuid)
   {
	maxac = 12;
	}else
   {
	currac = ac->inform.Evaluate();
	  maxac = 18;
		if ((int)ac->nat == (int)NAT_RED)
	   {
		if ((maxac+MissionEditor->RedAcCnt-currac) > MissionEditor->RedAcMax)
			maxac = MissionEditor->RedAcMax - MissionEditor->RedAcCnt+currac;
	   }else
	   {
		if ((maxac+MissionEditor->BlueAcCnt-currac) > MissionEditor->BlueAcMax)
			maxac = MissionEditor->BlueAcMax - MissionEditor->BlueAcCnt+currac;
	   }
   }

   WingSizeSpinEdit->MaxValue = maxac;
	#define		TEXT_STACKED						4680
	#define		TEXT_SHEPHERD           			4687
	{
		MissionEditor->FillComboBox(TEXT_STACKED, TEXT_SHEPHERD, FormComboBox, ac->form);
		if (ac->inform!=ENABLE_COMPLEX_VAL)
			WingSizeSpinEdit->Value = ac->inform.Evaluate();
		else
			WingSizeSpinEdit->Value = 1;
		if (ac->inwing!=ENABLE_COMPLEX_VAL)
			FormSizeSpinEdit->Value = ac->inwing;
		else
			FormSizeSpinEdit->Value = 1;
	}
}

void __fastcall TAcItemForm::ProcessForm(int X, int Y)
{
	RefreshForm();
	int result = ShowModal();
	switch (result)
	{
		case	mrRoute:
		{
			AcceptChanges();
			info_grndgrp*	g=*Persons2::ConvertPtrUID(MissionEditor->currobj);
			MissionEditor->currwp = g->wpref;

			WayPointForm->ShowWpDialog( X,Y);
		}
		case	mrOk:
		{
			AcceptChanges();
			break;
		}
		case	mr_Cancel:
		{
			info_airgrp*	ac=*Persons2::ConvertPtrUID(MissionEditor->currobj);
			ac->homebase = tmphomebase;

			break;
		}
		case	mrDelete:
		{
			DeleteCurrTransItem();
			break;
		}
	}

	MissionEditor->DisableWPUsageifnecessary();


}
void __fastcall TAcItemForm::RefreshForm()
{
	char	buffer[50];
	char	data[50];

	info_airgrp*	tmp=*Persons2::ConvertPtrUID(MissionEditor->currobj);
	int actype;

		actype = tmp->type;

	if ((int)MissionEditor->currobj == (int)tmpplayeracuid)
	{
		PlayerCheckBox->Enabled = true;
		SquadronLabel->Visible = false;
		SquadButton->Visible = false;
		AircraftComboBox->Visible = true;
		AircraftLabel->Visible = true;

	}
	else
	{
			PlayerCheckBox->Enabled = false;
		AircraftComboBox->Visible = false;
		AircraftLabel->Visible = false;
		SquadronLabel->Visible = true;
		SquadButton->Visible = true;
	}

	if (Squadron == 0)
		LoadString(HInstance,IDS_SQUADRONINFO,buffer,sizeof(buffer));
	else
	{

		strcpy(buffer,SquadronName);
		strcat(buffer," (");
		LoadString(HInstance,(int)IDS_PLANE_TYPE_CAMEL+(int)tmp->type,data,sizeof(data));
		strcat(buffer,data);
		strcat(buffer,")");
	}
	SquadronLabel->Caption = buffer;

	if ( acvel == ENABLE_COMPLEX_VAL)
		   acvel = typedata[actype].cruisevel;

	char	altitude[50];
	char	spdbuff[50];

	 LoadString(HInstance,TEXT_SPD,spdbuff,sizeof(spdbuff));
	 LoadString(HInstance,TEXT_ALT,altitude,sizeof(altitude));

	SpeedEdit->OnChange = NULL;
	AltEdit->OnChange = NULL;
	if (MissionEditor->Configure_Units == METRIC)
	{
		strcat(spdbuff,"kmh");
		strcat(altitude,"m");

	  SpeedEdit->Text = IntToStr((int)(acvel*36+18)/100);
	  AltEdit->Text = IntToStr(-WorldY/100);
	}else if (MissionEditor->Configure_Units == IMPERIAL)
	{
		strcat(spdbuff,"mph");
	  SpeedEdit->Text = IntToStr((int)(acvel*224+112)/1000);
	  AltEdit->Text = IntToStr(-(WorldY*100-50)/3048);
		strcat(altitude,"ft");
	}else
	{
		strcat(spdbuff,"kmh");
	  SpeedEdit->Text = IntToStr((int)(acvel*36+18)/100);
	  AltEdit->Text = IntToStr(-(WorldY*100-50)/3048);
		strcat(altitude,"ft");
	}


   SpeedLabel->Caption = spdbuff;
   AltLabel->Caption = altitude;

	CheckSpeedField();
	SpeedEdit->OnChange = SpeedEditChange;
	AltEdit->OnChange = AltEditChange;


   if (tmp->position[0].Evaluate()!=ENABLE_COMPLEX_VAL)
   {
		AltEdit->Enabled = false;
		char	buff[50];
		int uid = tmp->position[0].Evaluate();
		char*	tmp =  GetList(ENUM_UIDtitle).Translate(uid);
		if (tmp == NULL)
		{
			int text = MissionEditor->GetBandorShapeText(uid);
			LoadString(HInstance,text,buff,sizeof(buff));
			Position->Text = buff;
		}else
			Position->Text = tmp;
	}else
	{
		AltEdit->Enabled = true;
		Position->Text = "";
	}
}

void __fastcall TAcItemForm::OpenAcItem(int X, int Y)
{
	InitForm(X,Y);
	ProcessForm(X,Y);
}

void __fastcall TAcItemForm::SquadButtonClick(TObject *Sender)
{
	RefreshForm();
}

void __fastcall TAcItemForm::PositionButtonClick(TObject *Sender)
{

	MissionEditor->SetFindingStaticMode(SETTAKEOFFPOINT);
	Close();
	MissionEditor->draggingdelay=DRAGGINGLEFT;

}
void __fastcall TAcItemForm::AltEditExit(TObject *Sender)
{
	if (MissionEditor->Configure_Units == METRIC)
		WorldY = 100 *  - MissionEditor->ValidEdit(AltEdit);
	else if (MissionEditor->Configure_Units == IMPERIAL)
		WorldY = 3048 *  - MissionEditor->ValidEdit(AltEdit) / 100;
	else
	  WorldY = 3048 *  - MissionEditor->ValidEdit(AltEdit) / 100;
	if (WorldY > 500000)
		WorldY = 500000;		
	if (WorldY < -500000)
		WorldY = -500000;		
			 
	RefreshForm();			 
}

void __fastcall TAcItemForm::CheckSpeedField()
{
   int SpdComboBoxIndex;

	if (MissionEditor->ValidEdit(AltEdit) == 0)
	{
		SpdComboBox->Enabled = false;
		SpeedSpin->Enabled = false;
	  SpeedEdit->Text = IntToStr(0);
	  SpeedEdit->Enabled = false;
	  SpeedLabel->Enabled = false;

	}else
	{
		SpdComboBox->Enabled = true;
		SpeedSpin->Enabled = true;
	  SpeedEdit->Enabled = true;
	  SpeedLabel->Enabled = true;

	}

	SpdComboBoxIndex = FindVel(acvel);
	MissionEditor->FillComboBox(TEXT_MINVEL,
								TEXT_CUSTOM,
											SpdComboBox,
											SpdComboBoxIndex);
   
}

void __fastcall TAcItemForm::PlayerCheckBoxMouseDown(TObject *Sender,
	TMouseButton Button, TShiftState Shift, int X, int Y)
{
	if (tmpplayeracuid)
		tmpplayeracuid = UID_Null;
	else
		tmpplayeracuid = MissionEditor->currobj;

  SetMaxAc();
  if (WingSizeSpinEdit->MaxValue <= 0)
  {
		PlayerCheckBoxMouseDown(Sender, Button, Shift, X, Y);
  }else
  {   
  		InitForm(0,0);
		RefreshForm();
  }	
}

void __fastcall TAcItemForm::SpeedEditChange(TObject *Sender)
{
	info_grndgrp*	tmp=*Persons2::ConvertPtrUID(MissionEditor->currobj);
	int actype;

		actype = tmp->type;
			 
	if (MissionEditor->Configure_Units == METRIC)
		acvel =  (100 * MissionEditor->ValidEdit(SpeedEdit)+50) /36;
	else	if (MissionEditor->Configure_Units == IMPERIAL)
		acvel =  (1000 * MissionEditor->ValidEdit(SpeedEdit)+500) /224;
	else
		acvel =  (100 * MissionEditor->ValidEdit(SpeedEdit)+50) /36;

	if ((int)acvel > (int)typedata[actype].maxvel)
		acvel = typedata[actype].maxvel; 
	if ((int)acvel < (int)typedata[actype].climbvel)
		acvel = typedata[actype].climbvel; 
	 
	if ((int)acvel == (int)typedata[actype].cruisevel)
	acvel = ENABLE_COMPLEX_VAL;
	RefreshForm();
	  

		   
}
void __fastcall TAcItemForm::SpdComboBoxChange(TObject *Sender)
{
	info_grndgrp*	tmp=*Persons2::ConvertPtrUID(MissionEditor->currobj);
	int actype;

		actype = tmp->type;

	switch	(SpdComboBox->ItemIndex)
	{
		case	0:
		{
			acvel = typedata[actype].climbvel;
			break;
		}
		case	1:
		{
			acvel = typedata[actype].cruisevel;
			break;
		}
		case	2:
		{
			acvel = typedata[actype].maxvel;
			break;
		}
		case	3:
		{
			break;
		}
	}
	RefreshForm();

}

int  __fastcall TAcItemForm::FindVel( int& vel)
{
	info_grndgrp*	tmp=*Persons2::ConvertPtrUID(MissionEditor->currobj);
	int actype;

		actype = tmp->type;

	int retval;
	int delta = 1;
	if (vel == ENABLE_COMPLEX_VAL)
	{
		vel = typedata[tmp->type].cruisevel;
	}
	if (		((vel - typedata[actype].cruisevel + delta ) <= (2*delta))
				&&  ((vel - typedata[actype].cruisevel + delta ) >= 0)
		  )
	{
		vel = typedata[actype].cruisevel;
	  retval =1;
	}
	else if (		((vel - typedata[actype].climbvel + delta ) <= (2*delta))
				&&  ((vel - typedata[actype].climbvel + delta ) >= 0)
			)
	{
	  vel = typedata[actype].climbvel;
	  retval =0;
	}
	else if (		((vel - typedata[actype].maxvel + delta ) <= (2*delta))
				&&  ((vel - typedata[actype].maxvel + delta ) >= 0)
			)
	{
	  vel = typedata[actype].maxvel;
	  retval =2;
	}
	else
	  retval =3;
	return (retval);
}


void __fastcall TAcItemForm::FormSizeSpinEditMouseDown(TObject *Sender,
	TMouseButton Button, TShiftState Shift, int X, int Y)
{
	GroundGroupForm->ValidSpinEdit(FormSizeSpinEdit);



}
void __fastcall TAcItemForm::WingSizeSpinEditMouseDown(TObject *Sender,
	TMouseButton Button, TShiftState Shift, int X, int Y)
{
	GroundGroupForm->ValidSpinEdit(WingSizeSpinEdit);

	GroundGroupForm->ValidSpinEdit(WingSizeSpinEdit);


}

void __fastcall TAcItemForm::FormSizeSpinEditChange(TObject *Sender)
{
	if (FormSizeSpinEdit->Value > WingSizeSpinEdit->Value)
		WingSizeSpinEdit->Value = FormSizeSpinEdit->Value;
	if (FormSizeSpinEdit->Value > 6)
		FormSizeSpinEdit->Value  = 6;
	if (FormSizeSpinEdit->Value < 1)
		FormSizeSpinEdit->Value  = 1;
}
void __fastcall TAcItemForm::WingSizeSpinEditChange(TObject *Sender)
{

	FormSizeSpinEdit->MinValue = 1;
	if (FormSizeSpinEdit->MaxValue > 6)
		FormSizeSpinEdit->MaxValue = 6;
	if ((WingSizeSpinEdit->Value/3) > FormSizeSpinEdit->Value)
	{
		FormSizeSpinEdit->MinValue = WingSizeSpinEdit->Value/3;
		FormSizeSpinEdit->Value = WingSizeSpinEdit->Value/3;
	}
	if (WingSizeSpinEdit->Value < FormSizeSpinEdit->Value)
	{
		FormSizeSpinEdit->Value = WingSizeSpinEdit->Value;
	}

	if (FormSizeSpinEdit->Value > WingSizeSpinEdit->Value)
		WingSizeSpinEdit->Value = FormSizeSpinEdit->MaxValue;

	if (FormSizeSpinEdit->Value < 1)
		FormSizeSpinEdit->Value = 1;
	if (WingSizeSpinEdit->Value < 1)
		WingSizeSpinEdit->Value = 1;

}
void __fastcall TAcItemForm::SpeedSpinDownClick(TObject *Sender)
{
		int i;
		i = StrToInt(SpeedEdit->Text);
		i = i - 1;
		SpeedEdit->Text = IntToStr(i);
	AltEditExit(Sender);

}
void __fastcall TAcItemForm::SpeedSpinUpClick(TObject *Sender)
{
		SpeedEdit->Text = IntToStr(StrToInt(SpeedEdit->Text) + 1);
	AltEditExit(Sender);

}
void __fastcall TAcItemForm::AltEditChange(TObject *Sender)
{

}

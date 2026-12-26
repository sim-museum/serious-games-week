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
#include "WAYPOINT.H"
#include "STRINGS.H"
#include "CURRSHP.H"

#include	"SHAPENUM.G"
#include 	"BFENUM.H"
#include 	"MEMAIN.H"
#include	"WORLDINC.H"
#include	"BFNUMBER.H"
#include	"PERSONS2.H"
#include "RANGES.H"

#include "BFENUM.H"
#include "READENUM.H"
#include "GRNDGRP.H"
#include	"GLOBALS.H"

#pragma link "sampreg"
#pragma resource "*.dfm"


extern TypeData	typedata[];

TGroundGroupForm *GroundGroupForm;

int GroundFormCtrl[] = {-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,-1,1};

int	AvailableShapes[4][256]={{0}};

int	UIDBandList[100]={0};
__fastcall TGroundGroupForm::TGroundGroupForm(TComponent* Owner)
	: TForm(Owner)
{
	Font->Color = clWindow;
	Font->Color = clWindowText;
    dialheight[0][0]=0;
}
void  TGroundGroupForm::FillUIDBandList(int value)
{
	if (!UIDBandList[0])
    {
    	int j=0;
        UIDBandList[j++]=ENABLE_COMPLEX_VAL;
		for (int i=1;i<(int)IllegalSepID;i++)
        	if (GetList(ENUM_UIDBand).Translate(i))
            	UIDBandList[j++]=i;
		UIDBandList[j++]=0;
    }
    UIDGroupCombo->Clear();
    int index=0;
    for (int i=0,b;(b=UIDBandList[i])!=0;i++)
    {
    	if (b==value)
        	index=i;
		char* tmp =  GetList(ENUM_UIDBand).Translate(b);
        if (!tmp)
        	tmp="Default";
		UIDGroupCombo->Items->Add(tmp);
    }
	UIDGroupCombo->ItemIndex=index;
}
void __fastcall TGroundGroupForm::GG_StatusComboBoxChange(TObject *Sender)
{
	info_itemS*		curritem;
	int			mapx,mapy;


	ItemBasePtr	I=Persons2::ConvertPtrUID(MissionEditor->currobj);


	if (  	(		((int)I->Status.size>=(int)MOBILESIZE)
				&&	(GG_StatusComboBox->ItemIndex != 0)
			)
		   ||	(		((int)I->Status.size<(int)MOBILESIZE)
					&&  (GG_StatusComboBox->ItemIndex == 0)
				)
		)

	{
		GGCancel->Enabled = false;
		curritem=*Persons2::ConvertPtrUID(MissionEditor->currobj);
		mapx=curritem->World.X;
		mapy=curritem->World.Z;
		MissionEditor->ScreenPosition(mapx,mapy);
		ShapeNum s = curritem->shape.Evaluate(2);

		UniqueIDBand	uidband;
		uidband = Persons2::getbandfromUID(MissionEditor->currobj);

		AcItemForm->DeleteCurrTransItem();

		SWord	currnatbak = MissionEditor->CurrNationality;
		if (	(uidband == BritAAASiteBAND)
			||	(uidband == BritMobileBAND)
			||	(uidband == BritBoatBAND)
			)
			MissionEditor->CurrNationality = ALLIES;
		else
			MissionEditor->CurrNationality = CENTRALPOWERS;


		 if (GG_StatusComboBox->ItemIndex == 0)
		 {
			MissionEditor->SetMobile (true);
				MissionEditor->TopInitMobile(mapx,mapy,GermBoatBAND,BritBoatBAND,s,s);

				GGRoute->Visible = true;
				GGSpeedLabel->Enabled = true;
				GGSpeedData->Enabled = true;
				SpdComboBox->Enabled = true;
				GGFormationSizeLabel->Enabled = true;
				GGFormationTypeLabel->Enabled = true;
				GGFormationSpinEdit->Value = 1;
				GGFormationSpinEdit->Enabled = true;
				GGFormTypeBox->Enabled = true;
				ClassTypeComboBox->Enabled = true;
		 }else
		 {
			MissionEditor->SetMobile (false);
				MissionEditor->TopInitStatic(mapx,0,mapy,GermBoatBAND,BritBoatBAND,s,s);
				GGRoute->Visible = false;
				GGSpeedLabel->Enabled = false;
				SpdComboBox->Enabled = false;
				GGSpeedData->Enabled = false;
				GGFormationSizeLabel->Enabled = false;
				GGFormationTypeLabel->Enabled = false;
				GGFormationSpinEdit->Enabled = false;
				GGFormationSpinEdit->Value = 1;
				GGFormTypeBox->Enabled = false;
				ClassTypeComboBox->Enabled = false;
		 }
		 MissionEditor->CurrNationality = currnatbak;
		MissionEditor->Invalidate();
	}

}
int __fastcall TGroundGroupForm::FindShapes(int currshape,int& groupindex,int shapepage)
{
	int i = 0;
	int firstnull = -1;
	int secondnull = -1;
	int	shapeindex;

    if (!AvailableShapes[0][0])
    {
		int trg=0;
    	for (int src=0;src<256;src++)
        	if (	GetList(ENUM_ShapeTitle).Translate(src)	||	GetList(ENUM_Shape).Translate(src)	)
				AvailableShapes[0][trg++]=src;
    	AvailableShapes[0][trg++]=0;
        trg=0;
    	for (int src=256;src<512;src++)
        	if (	GetList(ENUM_ShapeTitle).Translate(src)	||	GetList(ENUM_Shape).Translate(src)	)
				AvailableShapes[1][trg++]=src;
        AvailableShapes[1][trg++]=0;
        trg=0;
    	for (int src=512;src<768;src++)
        	if (	GetList(ENUM_ShapeTitle).Translate(src)	||	GetList(ENUM_Shape).Translate(src)	)
				AvailableShapes[2][trg++]=src;
        AvailableShapes[2][trg++]=0;
        trg=0;
        GlobalsInfo* g;

    	for (int src=0;(g=(GlobalsInfo*)BFieldGlobalTable[src].reference)!=NULL;src++)
        	if (g->processor==&ShapeProcess)
				AvailableShapes[3][trg++]=src;
        AvailableShapes[3][trg++]=0;
    }

    if (shapepage==-1)
    	shapepage=currshape/256;

	SWord j = 1;
	char*	tmp;

	ShapeComboBox->Items->Clear();
	CurrShape->ShapeComboBox->Items->Clear();

    shapeindex=-1;
    if (shapepage==3)
    {
    	for (int src=0;AvailableShapes[shapepage][src];src++)
        {
            if (AvailableShapes[shapepage][src]==currshape)
            	shapeindex=src;
            char* tmp=((GlobalsInfo*)BFieldGlobalTable[AvailableShapes[shapepage][src]].reference)->identifier;
			ShapeComboBox->Items->Add(tmp);
        }
    }
    else
    {
    	for (int src=0;AvailableShapes[shapepage][src];src++)
        {
        	if (AvailableShapes[shapepage][src]==currshape)
            	shapeindex=src;
        	char* tmp=GetList(ENUM_ShapeTitle).Translate(AvailableShapes[shapepage][src]);
	        if (!tmp)
    	    	tmp=GetList(ENUM_Shape).Translate(AvailableShapes[shapepage][src]);
			ShapeComboBox->Items->Add(tmp);
        }
    }
	ShapeComboBox->ItemIndex =   shapeindex;
	CurrShape->ShapeComboBox->ItemIndex =   shapeindex;
    ShapeCat->ItemIndex=shapepage;
    currshapecat=shapepage;
   return(firstnull+1);
}
void __fastcall TGroundGroupForm::OpenGroundGroupStatic(int X,int Y)
{
	char buff[50];
	if (!dialheight[0][0])
    {
    	dialheight[0][0]=Height;
        dialheight[0][1]=Panel1->Top;
        dialheight[0][2]=ButtonPanel->Top;
        int delta=GGPanel->Height;
		dialheight[1][0]=dialheight[0][0]-delta;
		dialheight[1][1]=dialheight[0][1]-delta;
		dialheight[1][2]=dialheight[0][2]-delta;
    }

    Height=dialheight[1][0];
    Panel1->Top=dialheight[1][1];
    ButtonPanel->Top=dialheight[1][2];

		GGAltLabel->Visible = false;
		GGEditAlt->Visible = false;

	UniqueIDBand	uidband;

	uidband = Persons2::getbandfromUID(MissionEditor->currobj);
	ItemBasePtr i=Persons2::ConvertPtrUID(MissionEditor->currobj);

	info_itemS*	I= *Persons2::ConvertPtrUID(MissionEditor->currobj);
	int groupindex = -1;

	if (I->shape==ENABLE_COMPLEX_VAL)
    	if (I->shape->type==Expr::EXPR_GLOB)
            FindShapes(I->shape->UsesGlobRef(),groupindex,3);
        else
        	if (I->shape[2]->type==Expr::EXPR_GLOB)
	            FindShapes(I->shape[2]->UsesGlobRef(),groupindex,3);
            else
            	FindShapes(I->shape.Evaluate(2),groupindex,-1);
    else
        FindShapes(I->shape.Evaluate(2),groupindex,-1);

	FillUIDBandList(I->band.Evaluate());

		GGPanel->Visible = false;

		GGSpeedLabel->Visible = false;
		GGSpeedData->Visible = false;
		AltSpinButton->Visible = false;
		SpdComboBox->Visible = false;


	RefreshText();
    if (MissionEditor->loadedbfs[I->bfieldindex].name[0])
		BfieldLabel->Caption = MissionEditor->loadedbfs[I->bfieldindex].name;
    else
		BfieldLabel->Caption = MissionEditor->loadedbfs[I->bfieldindex].fname;


	switch (uidband)
	{
		case MissileBAND:
		{
			break;
		}
	 }
	 int text = MissionEditor->GetBandorShapeText(MissionEditor->currobj);
	 LoadString(HInstance,text,buff,sizeof(buff));
	 Caption = buff;


		GG_StatusLabel->Visible = true;
		GG_StatusComboBox->Visible = true;
		GGEventMore->Visible = false;
		GGRoute->Visible = false;
		GG_StatusComboBox->ItemIndex = 1;
		GG_StatusComboBox->Enabled = false;
		GGRoute->Visible = false;
		GGFormationSizeLabel->Visible = false;
		GGFormationTypeLabel->Visible = false;
		GGFormationSpinEdit->Visible = false;
		GGFormTypeBox->Visible = false;
		ClassTypeComboBox->Visible = false;
		int result = ShowModal();
	   switch (result)
	   {
		   case	mrOk:
		   {
				info_itemS* I=*i;
                MissionEditor->loadedbfs[I->bfieldindex].changed=true;
				if (GGEditAlt->Visible)
				{


					if (MissionEditor->Configure_Units == METRIC)
						I->position[0][1] = -MissionEditor->ValidEdit(GGEditAlt) * 100;
					else	if (MissionEditor->Configure_Units == IMPERIAL)
						I->position[0][1] = -MissionEditor->ValidEdit(GGEditAlt) * 3048/100;
					else
						I->position[0][1] = -MissionEditor->ValidEdit(GGEditAlt) * 3048/100;
					I->position.EvalW(I->World);
				 }

                int shape=ShapeComboBox->ItemIndex;
                if (shape>=0)
                {
                	int shapepage=ShapeCat->ItemIndex;
                	if (shapepage==3)
                    {
                    	GlobRefExpr* gr=new GlobRefExpr(AvailableShapes[3][shape]);
						if (I->shape.complex && I->shape.complex->type==Expr::EXPR_FORM)
							I->shape[2]=gr;
						else
							I->shape = gr;
                    }
                    else
                    {
                    	shape=AvailableShapes[shapepage][shape];
						if (I->shape.complex && I->shape.complex->type==Expr::EXPR_FORM)
							I->shape[2]=shape;
						else
							I->shape = shape;
                    }
                }
                I->band= UIDBandList[UIDGroupCombo->ItemIndex];

				MissionEditor->ChangeTag(groupindex,shape);

				EditText();

				break;
		   }
			case	mrDelete:
			{
				AcItemForm->DeleteCurrTransItem();
				break;
			}

		}
	MissionEditor->DisableWPUsageifnecessary();


}
void __fastcall TGroundGroupForm::OpenGroundGroupEvent(int X,int Y)
{

	if (!dialheight[0][0])
    {
    	dialheight[0][0]=Height;
        dialheight[0][1]=Panel1->Top;
        dialheight[0][2]=ButtonPanel->Top;
        int delta=GGPanel->Height;
		dialheight[1][0]=dialheight[0][0]-delta;
		dialheight[1][1]=dialheight[0][1]-delta;
		dialheight[1][2]=dialheight[0][2]-delta;
    }

    Height=dialheight[1][0];
    Panel1->Top=dialheight[1][1];
    ButtonPanel->Top=dialheight[1][2];
		GGPanel->Visible = false;

		ShapeComboBox->Enabled = false;


		GGSpeedLabel->Visible = false;
		GGSpeedData->Visible = false;
		GGEventMore->Visible = true;
		Caption = " Event";
		GG_StatusLabel->Visible = false;
		GG_StatusComboBox->Visible = false;
		GGFormationSizeLabel->Visible = false;
		GGFormationTypeLabel->Visible = false;
		GGFormationSpinEdit->Visible = false;
		GGFormTypeBox->Visible = false;
		ClassTypeComboBox->Enabled = false;
		GGRoute->Visible = false;
		int result = ShowModal();
	   switch (result)
	   {
		   case	mrOk:
		   {
				break;
		   }
		   case	mrRoute:
		   {
				break;
		   }
			case	mrDelete:
			{
				AcItemForm->DeleteCurrTransItem();
				break;
			}
		}
		ShapeComboBox->Enabled = true;

}
void __fastcall TGroundGroupForm::RefreshSpeedInfo()
{
		char	spdbuff[50];
		info_grndgrp*	G=*Persons2::ConvertPtrUID(MissionEditor->currobj);

	   int	vel = G->vel.Evaluate();
	   if ( grndvel == ENABLE_COMPLEX_VAL)
			grndvel = 0;

		 LoadString(HInstance,TEXT_SPD2,spdbuff,sizeof(spdbuff));

		if (MissionEditor->Configure_Units == METRIC)
		{
			strcat(spdbuff,"kmh");
		  GGSpeedData->Text = IntToStr((grndvel)/+VEL_1KMH);

		}else if (MissionEditor->Configure_Units == IMPERIAL)
		{
			strcat(spdbuff,"mph");
		  GGSpeedData->Text = IntToStr((grndvel)/+VEL_1KT);
		}else
		{
			strcat(spdbuff,"kmh");
		  GGSpeedData->Text = IntToStr((grndvel)/+VEL_1KMH);
		}

		GGSpeedLabel->Caption = spdbuff;
		CheckSpeedField();

}
void __fastcall TGroundGroupForm::OpenGroundGroupMobile(int X,int Y)
{

	char buff[50];

	if (!dialheight[0][0])
    {
    	dialheight[0][0]=Height;
        dialheight[0][1]=Panel1->Top;
        dialheight[0][2]=ButtonPanel->Top;
        int delta=GGPanel->Height;
		dialheight[1][0]=dialheight[0][0]-delta;
		dialheight[1][1]=dialheight[0][1]-delta;
		dialheight[1][2]=dialheight[0][2]-delta;
    }

    Height=dialheight[0][0];
    Panel1->Top=dialheight[0][1];
    ButtonPanel->Top=dialheight[0][2];
	info_grndgrp*	G=*Persons2::ConvertPtrUID(MissionEditor->currobj);

	UniqueID	uidwp;

		GGAltLabel->Visible = false;
		GGEditAlt->Visible = false;

	int groupindex = -1;
	if (G->shape==ENABLE_COMPLEX_VAL)
    	if (G->shape->type==Expr::EXPR_GLOB)
            FindShapes(G->shape->UsesGlobRef(),groupindex,3);
        else
        	if (G->shape[2]->type==Expr::EXPR_GLOB)
	            FindShapes(G->shape[2]->UsesGlobRef(),groupindex,3);
            else
            	FindShapes(G->shape.Evaluate(2),groupindex,-1);
    else
        FindShapes(G->shape.Evaluate(2),groupindex,-1);
	FillUIDBandList(G->band.Evaluate());
	RefreshText();
    if (MissionEditor->loadedbfs[G->bfieldindex].name[0])
		BfieldLabel->Caption = MissionEditor->loadedbfs[G->bfieldindex].name;
    else
		BfieldLabel->Caption = MissionEditor->loadedbfs[G->bfieldindex].fname;


	UniqueIDBand	uidband;

	if ((int)G->Status.size > (int)ITEMSIZE)
	{
		grndvel = G->vel.Evaluate();
		uidwp=G->wpref;
	}else
	{
		uidwp = UID_Null;
	}

	uidband = Persons2::getbandfromUID(MissionEditor->currobj);

	 int text = MissionEditor->GetBandorShapeText(MissionEditor->currobj);
	 LoadString(HInstance,text,buff,sizeof(buff));
	 Caption = buff;

		GGPanel->Visible = true;

		GGSpeedLabel->Visible = true;
		GGSpeedData->Visible = true;
		AltSpinButton->Visible = true;
		SpdComboBox->Visible = true;
		GGFormationSizeLabel->Visible = true;
		GGFormationTypeLabel->Visible = true;
		GGFormationSpinEdit->Visible = true;
		GGFormTypeBox->Visible = true;
		ClassTypeComboBox->Visible = true;
		GG_StatusLabel->Visible = true;
		GG_StatusComboBox->Visible = true;
			GG_StatusComboBox->Enabled = true;

		GGEventMore->Visible = false;

	if ((int)G->Status.size > (int)ITEMSIZE)
	{

		GGRoute->Visible = true;
		GGRoute->Enabled = true;

		SpdComboBox->OnChange = NULL;
		RefreshSpeedInfo();
		SpdComboBox->OnChange = SpdComboBoxChange;


	   int	inform = G->inform.Evaluate();
	   if ( inform == ENABLE_COMPLEX_VAL)
			inform = 1;


	int maxmobiles = 6;
	  {
				if ((int)uidband == (int)GermBoatBAND)
			   {
				if ((maxmobiles+MissionEditor->RedGroundMobilesCnt-inform) > MissionEditor->RedGroundMobilesMax)
					maxmobiles = MissionEditor->RedGroundMobilesMax - MissionEditor->RedGroundMobilesCnt+inform;
			   }else
			   {
				if ((maxmobiles+MissionEditor->BlueGroundMobilesCnt-inform) > MissionEditor->BlueGroundMobilesMax)
					maxmobiles = MissionEditor->BlueGroundMobilesMax - MissionEditor->BlueGroundMobilesCnt+inform;
			   }
	  }
		GGFormationSpinEdit->MaxValue = 15;
		GGFormationSpinEdit->Text = IntToStr(inform);

	   int	form = G->form.Evaluate();
	   if ( form == ENABLE_COMPLEX_VAL)
			form = FTT_LONGLINE;

       int	type = G->type.Evaluate();
       if (	type == ENABLE_COMPLEX_VAL)
       		type= 0;
		MissionEditor->PartFillComboBox(ENUM_Formation,+FTW_MAL,
											GGFormTypeBox,
											form,NULL);
		MissionEditor->PartFillComboBox(ENUM_Type,PT_BADMAX,ClassTypeComboBox,type,NULL);

			GGSpeedLabel->Enabled = true;
			SpdComboBox->Enabled = true;  
			GGSpeedData->Enabled = true;
			
		GGFormationSizeLabel->Enabled = true;
		GGFormationTypeLabel->Enabled = true;
		GGFormationSpinEdit->Enabled = true;

			GGFormTypeBox->Enabled = true;
            ClassTypeComboBox->Enabled = true;
			GG_StatusComboBox->ItemIndex = 0;
	}else
	{
		GGRoute->Visible = false;
		GGRoute->Enabled = false;
		SpdComboBox->Enabled = false;
		GGSpeedLabel->Enabled = false;
		GGSpeedData->Enabled = false;
		GGFormationSizeLabel->Enabled = false;
		GGFormationTypeLabel->Enabled = false;
		GGFormationSpinEdit->Value = 1;
		GGFormationSpinEdit->Enabled = false;
		GGFormTypeBox->Enabled = false;
		ClassTypeComboBox->Enabled = false;
		GG_StatusComboBox->ItemIndex = 1;
	}
	MissionEditor->currwp = uidwp;
	int result = GroundGroupForm->ShowModal();
	switch (result)
	{
		case	mrOk:
		{

				info_itemS*		curritem =*Persons2::ConvertPtrUID(MissionEditor->currobj);
			MissionEditor->loadedbfs[curritem->bfieldindex].changed=true;

               int shape=ShapeComboBox->ItemIndex;
                if (shape>=0)
                {
                	int shapepage=ShapeCat->ItemIndex;
                	if (shapepage==3)
                    {
                    	GlobRefExpr* gr=new GlobRefExpr(AvailableShapes[3][shape]);
						if (G->shape.complex && G->shape.complex->type==Expr::EXPR_FORM)
							G->shape[2]=gr;
						else
							G->shape = gr;
                    }
                    else
                    {
                    	shape=AvailableShapes[shapepage][shape];
						if (G->shape.complex && G->shape.complex->type==Expr::EXPR_FORM)
							G->shape[2]=shape;
						else
							G->shape = shape;
                    }
                }
 				if (curritem->shape.complex && curritem->shape.complex->type==Expr::EXPR_FORM)
					curritem->shape[2]=shape;
				else
					curritem->shape = shape;
				MissionEditor->ChangeTag(groupindex,shape);

				if ((int)curritem->Status.size > (int)ITEMSIZE)
				{
					info_grndgrp*	G=*Persons2::ConvertPtrUID(MissionEditor->currobj);

			   {
							if ((int)uidband == (int)GermBoatBAND)
						   {
							MissionEditor->RedGroundMobilesCnt -=  G->inform.Evaluate();
						G->inform =GGFormationSpinEdit->Value;
							MissionEditor->RedGroundMobilesCnt +=  (int)G->inform.Evaluate();
							}else
						 {
							MissionEditor->BlueGroundMobilesCnt -=  G->inform.Evaluate();
						G->inform =GGFormationSpinEdit->Value;
							MissionEditor->BlueGroundMobilesCnt +=  (int)G->inform.Evaluate();
						 }
			   }
					G->form = MissionEditor->FindOrginalIndex(0,FTW_MAL,
									GGFormTypeBox->ItemIndex,NULL);
               		G->type=MissionEditor->FindOrginalIndex(0,PT_BADMAX,
									ClassTypeComboBox->ItemIndex,NULL);
	                G->band= UIDBandList[UIDGroupCombo->ItemIndex];

					if (GGSpeedData->Visible)
					{

						if (MissionEditor->Configure_Units == METRIC)
							G->vel = (MissionEditor->ValidEdit(GGSpeedData) *+VEL_1KMH)+100;
						else if (MissionEditor->Configure_Units == IMPERIAL)
							G->vel = (MissionEditor->ValidEdit(GGSpeedData) * +VEL_1KT)+100;
						else
							G->vel = (MissionEditor->ValidEdit(GGSpeedData) * +VEL_1KMH)+100;
					 }
				}
				EditText();

				break;
		}
		case	mrRoute:
		{

			WayPointForm->ShowWpDialog( 0,0);
			break;
		}
			case	mrDelete:
			{
				AcItemForm->DeleteCurrTransItem();
				break;
			}
	}
	GGCancel->Enabled = true;
	MissionEditor->DisableWPUsageifnecessary();

}
void	__fastcall TGroundGroupForm::CheckandSetRoute()
 {

 }


void __fastcall TGroundGroupForm::EventMoreClick(TObject *Sender)
{

}

void __fastcall TGroundGroupForm::GGFormationSpinEditChange(TObject *Sender)
{
	ValidSpinEdit(GGFormationSpinEdit);
}
void __fastcall TGroundGroupForm::ValidSpinEdit(TSpinEdit *editbox)
{
	int value = 0;
   char	chknumber[50];

	if (!(editbox->Text.IsEmpty()))
   {
		editbox->GetTextBuf(chknumber,sizeof(chknumber));
		int i =0;
		bool isnum = true;
        if (chknumber[i]=='-')
           i++;
		while (chknumber[i] != 0)
		{
			if ((chknumber[i] <'0') || (chknumber[i] > '9'))
				isnum = false;
			i++;
		}
		if (isnum)
			value = StrToInt(editbox->Text);
   }
	if(value > editbox->MaxValue)
		value = editbox->MaxValue;
   if (value < editbox->MinValue)
	   value = editbox->MinValue;

   editbox->Text = IntToStr(value);
}

void __fastcall TGroundGroupForm::CheckSpeedField()
{
   int SpdComboBoxIndex;
		   
	SpdComboBoxIndex = AcItemForm->FindVel(grndvel);
	MissionEditor->FillComboBox(TEXT_MINVEL,
								TEXT_CUSTOM,
											SpdComboBox,
											SpdComboBoxIndex);
   
}

void __fastcall TGroundGroupForm::SpdComboBoxChange(TObject *Sender)
{
	info_grndgrp*	tmp=*Persons2::ConvertPtrUID(MissionEditor->currobj);

	switch	(SpdComboBox->ItemIndex)
	{
		case	0:
		{
			grndvel = typedata[tmp->type].climbvel;
			break;
		}
		case	1:
		{
			grndvel = typedata[tmp->type].cruisevel;
			break;
		}
		case	2:
		{
			grndvel = typedata[tmp->type].maxvel;
			break;
		}
		case	3:
		{
			break;
		}
	}
	RefreshSpeedInfo();
	
}
void __fastcall TGroundGroupForm::GGSpeedDataChange(TObject *Sender)
{
	info_grndgrp*	tmp=*Persons2::ConvertPtrUID(MissionEditor->currobj);


	if (MissionEditor->Configure_Units == METRIC)
		grndvel =  (MissionEditor->ValidEdit(GGSpeedData)*+VEL_1KMH);
	else	if (MissionEditor->Configure_Units == IMPERIAL)
		grndvel =  (MissionEditor->ValidEdit(GGSpeedData)*+VEL_1KMH);
	else
	   grndvel =  (MissionEditor->ValidEdit(GGSpeedData)*+VEL_1KMH);



	if ((int)grndvel == 0)
		grndvel = ENABLE_COMPLEX_VAL;
	RefreshSpeedInfo();

}
void __fastcall TGroundGroupForm::AltSpinButtonDownClick(TObject *Sender)
{
		GGSpeedData->Text = IntToStr(StrToInt(GGSpeedData->Text) - 1);
			  
}
void __fastcall TGroundGroupForm::AltSpinButtonUpClick(TObject *Sender)
{
		GGSpeedData->Text = IntToStr(StrToInt(GGSpeedData->Text) + 1);

}

void __fastcall TGroundGroupForm::EditText()
{
	char buff[TITLE_LENGTH];
	char buffuid[UID_LENGTH];
	char buffdesc[DESCRIPTION_LENGTH];

	char*	tmp =  GetList(ENUM_UIDtitle).Translate(MissionEditor->currobj);
	if (tmp == NULL)
	{
		if (Edit_Title->Text!="None")
			GetList(ENUM_UIDtitle).Add(MissionEditor->currobj,Edit_Title->Text.c_str());
		if (Edit_UID->Text!="UID_")
			GetList(ENUM_UniqueID).Add(MissionEditor->currobj,Edit_UID->Text.c_str());
		if (Memo_Description->Lines->Text!="None")
			GetList(ENUM_UIDdesc).Add(MissionEditor->currobj,Memo_Description->Lines->Text.c_str());
	}
 }

void __fastcall TGroundGroupForm::RefreshText()
{
	char buff[TITLE_LENGTH];
	char buffuid[UID_LENGTH];
	char buffdesc[DESCRIPTION_LENGTH];

	char*	tmp =  GetList(ENUM_UIDtitle).Translate(MissionEditor->currobj);

	if (tmp == NULL)
		Edit_Title->SetTextBuf("None");
	else
		Edit_Title->SetTextBuf(tmp);

	tmp = GetList(ENUM_UniqueID).Translate(MissionEditor->currobj);
	if (tmp  != NULL)
		Edit_UID->SetTextBuf(tmp);
	else
		Edit_UID->SetTextBuf("UID_");
	tmp = GetList(ENUM_UIDdesc).Translate(MissionEditor->currobj);
	if (tmp  != NULL)
		Memo_Description->SetTextBuf(tmp);
	else
		Memo_Description->SetTextBuf("None");

   info_itemS*	I= *Persons2::ConvertPtrUID(MissionEditor->currobj);
   SWord i = 0;

	bool	itemissupergroup = false;
	while ( i < MAXLOADEDSUPERGROUPS)
	{
		if	(MissionEditor->loadedsupergroup[i].uid  == MissionEditor->currobj)
			itemissupergroup = true;
		i++;
	}
	if (itemissupergroup)
	{
		SuperGroupCombo->Enabled = false;
		SuperGroupButton->Enabled = false;
		SuperGroupCombo->Items->Clear();

	}else
	{
		SuperGroupButton->Enabled = true;
    	RefreshSGTList(SuperGroupCombo,I->SGT);
    }
}

void     	TGroundGroupForm::RefreshSGTList(TComboBox* SuperGroupCombo,int SGT)
{

	SuperGroupCombo->Enabled = true;
	SWord selection=-1;
	while (selection==-1)
	{
		SuperGroupCombo->Items->Clear();
		SuperGroupCombo->Items->Add("(none)");
		if (!SGT)
			selection=0;
		int i;
        int line=1;
        for (i=0; MissionEditor->loadedbfs[MissionEditor->bfieldbeingfilled].SGTS[i];i++)
        {
           	if (MissionEditor->loadedbfs[MissionEditor->bfieldbeingfilled].SGTS[i]==SGT)
               	selection=line;
            char* buff=GetList(ENUM_UIDtitle).Translate(MissionEditor->loadedbfs[MissionEditor->bfieldbeingfilled].SGTS[i]);
			SuperGroupCombo->Items->Add(buff);
            line++;
        }
        i=0;
		while ( 	( ++i < MAXLOADEDSUPERGROUPS)	)
			if (MissionEditor->loadedsupergroup[i].uid != AbsolutingSepID)
			{
				char* buff=GetList(ENUM_UIDtitle).Translate(MissionEditor->loadedsupergroup[i].uid);
				SuperGroupCombo->Items->Add(AnsiString("[")+buff+"]");
                if (selection==-1)
					if ( SGT == MissionEditor->loadedsupergroup[i].uid)
						selection=line;
                   line++;
			}
		if (selection==-1)
		{
			i=1;
			while (MissionEditor->loadedsupergroup[i].uid != AbsolutingSepID)
				i++;
			MissionEditor->loadedsupergroup[i].uid=SGT;
            RefreshSGTList(SuperGroupCombo,SGT);
   	        return;
			}
	}
	SuperGroupCombo->ItemIndex = selection;
}
void __fastcall TGroundGroupForm::SuperGroupButtonClick(TObject *Sender)
{
	MissionEditor->SetFindingStaticMode(SETSUPERGROUP);
	Close();

}
void __fastcall TGroundGroupForm::SuperGroupComboChange(TObject *Sender)
{
	info_itemS*	I= *Persons2::ConvertPtrUID(MissionEditor->currobj);
    I->SGT=UniqueID(GetSGListEntry(SuperGroupCombo->ItemIndex));
	RefreshText();
	MissionEditor->Invalidate();
}
int	TGroundGroupForm::GetSGListEntry(int index)
{
	int x;
	for (x=0;MissionEditor->loadedbfs[MissionEditor->bfieldbeingfilled].SGTS[x];x++)
    {}
	UniqueID rv=UID_NULL;
    if (index!=0)
		if (index<=x)
			rv =MissionEditor->loadedbfs[MissionEditor->bfieldbeingfilled].SGTS[index-1];
	    else
			rv = MissionEditor->loadedsupergroup[index-x].uid;
	MissionEditor->NewSuperGroup(rv);
    return rv;

}
void __fastcall TGroundGroupForm::Edit_TitleClick(TObject *Sender)
{
		Edit_Title->SelectAll();
}

void __fastcall TGroundGroupForm::Edit_UIDExit(TObject *Sender)
{
	if (Edit_UID->Text=="")
		Edit_UID->Text="UID_";
}
void __fastcall TGroundGroupForm::Edit_TitleEnter(TObject *Sender)
{
	if (Edit_Title->Text=="None")
		Edit_Title->Text="";

}
void __fastcall TGroundGroupForm::Edit_TitleExit(TObject *Sender)
{
	if (Edit_Title->Text=="")
		Edit_Title->Text="None";

}
void __fastcall TGroundGroupForm::Memo_DescriptionEnter(TObject *Sender)
{
	if (Memo_Description->Lines->Text=="None")
		Memo_Description->Lines->Text="";

}
void __fastcall TGroundGroupForm::Memo_DescriptionExit(TObject *Sender)
{
	if (Memo_Description->Lines->Text=="")
		Memo_Description->Lines->Text="None";

}

void __fastcall TGroundGroupForm::ShapeCatChange(TObject *Sender)
{
	int currshape=ShapeComboBox->ItemIndex;
    if (currshape>=0)
    	currshape=AvailableShapes[currshapecat][currshape];
	currshapecat=ShapeCat->ItemIndex;
    FindShapes(currshape,currshape,currshapecat);
}

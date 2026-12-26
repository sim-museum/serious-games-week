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
#include "BOB.H"
#include "RAFREVST.H"

#ifdef _DEBUG
#ifndef THIS_FILE_DEFINED
#undef THIS_FILE
static char THIS_FILE[] = __FILE__;
#endif
#endif

RDialog*	RAFReviewStrength::Make()
{
	return
		MakeTopDialog(::Place(POSN_CENTRE,POSN_CENTRE),
			DialBox(FIL_NULL,new RAFReviewStrength())
			);
}


RAFReviewStrength::RAFReviewStrength(CWnd* pParent )
	: RowanDialog(RAFReviewStrength::IDD, pParent)
{
}


void RAFReviewStrength::DoDataExchange(CDataExchange* pDX)
{
	CDialog::DoDataExchange(pDX);
	DDX_Control(pDX, IDC_RLISTBOXCTRL1, m_IDC_RLISTBOXCTRL1);
	DDX_Control(pDX, IDC_RSTATIC_COMMENT, m_IDC_RSTATIC_COMMENT);
	GETDLGITEM(IDC_RLISTBOXCTRL1)->AddString("",0);
}


BEGIN_MESSAGE_MAP(RAFReviewStrength, CDialog)
END_MESSAGE_MAP()

BEGIN_EVENTSINK_MAP(RAFReviewStrength, CDialog)
	ON_EVENT(RAFReviewStrength, IDC_RLISTBOXCTRL1, 1 , OnSelectRlistboxctrl1, VTS_I4 VTS_I4)
END_EVENTSINK_MAP()

void RAFReviewStrength::OnSelectRlistboxctrl1(long row, long column) 
{
	
}

BOOL RAFReviewStrength::OnInitDialog() 
{
	CDialog::OnInitDialog();
	
	CRListBox* rlistbox;
	rlistbox=GETDLGITEM(IDC_RLISTBOXCTRL1);
	BobFill(rlistbox);
	return TRUE;
}
template<class LB> void RAFReviewStrength::BobFill(LB* rlistbox)
{
	rlistbox->Clear();
	rlistbox->AddString("",0);
	rlistbox->AddString(RESSTRING(L_SPIT_A),1);
	rlistbox->AddString(RESSTRING(HURR_A),2);
	rlistbox->AddString(RESSTRING(TOTAL),3);

	
	rlistbox->AddString(RESSTRING(SQUADRONS),0);
	rlistbox->AddString("   "+ RESSTRING(L_CATA),0);
	rlistbox->AddString("   "+ RESSTRING(CATB),0);
	rlistbox->AddString("   "+ RESSTRING(CATC),0);
	rlistbox->AddString(RESSTRING(AIRCRAFT),0);
	rlistbox->AddString("   "+ RESSTRING(COMBATREADY),0);
	rlistbox->AddString("   "+ RESSTRING(FULLCOMPLEMENT),0);

	Node_Data.FillRAFStrengthInfo(true);

	for (int i = 0; i <Node_Data.RAFMAXTYPES; i++)
	{
		rlistbox->AddString("",1+i);

		rlistbox->AddString(CSprintf("%i",Node_Data.RAFstrengthinfo[i].catA),1+i);
		rlistbox->AddString(CSprintf("%i",Node_Data.RAFstrengthinfo[i].catB),1+i);
		rlistbox->AddString(CSprintf("%i",Node_Data.RAFstrengthinfo[i].catC),1+i);

		rlistbox->AddString("",1+i);

		rlistbox->AddString(CSprintf("%i",Node_Data.RAFstrengthinfo[i].acready),1+i);
		rlistbox->AddString(CSprintf("%i",Node_Data.RAFstrengthinfo[i].actotal),1+i);
	}

	return;
}

#if defined(BOB_LINUX)
#include "BOBSCRMAP.H"
template void RAFReviewStrength::BobFill<BobLBRec>(BobLBRec*);
#endif

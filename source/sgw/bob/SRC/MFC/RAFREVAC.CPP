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
#include "RAFREVAC.H"

#ifdef _DEBUG
#ifndef THIS_FILE_DEFINED
#undef THIS_FILE
static char THIS_FILE[] = __FILE__;
#endif
#endif

RDialog*	RAFReviewAircraft::Make()
{
	return
		MakeTopDialog(::Place(POSN_CENTRE,POSN_CENTRE),
			DialBox(FIL_NULL,new RAFReviewAircraft())
			);
}


RAFReviewAircraft::RAFReviewAircraft(CWnd* pParent )
	: RowanDialog(RAFReviewAircraft::IDD, pParent)
{
}


void RAFReviewAircraft::DoDataExchange(CDataExchange* pDX)
{
	CDialog::DoDataExchange(pDX);
	DDX_Control(pDX, IDC_RLISTBOXCTRL1, m_IDC_RLISTBOXCTRL1);
	CRListBox* rlistbox;
	rlistbox=GETDLGITEM(IDC_RLISTBOXCTRL1);
	rlistbox->AddString("",0);
}


BEGIN_MESSAGE_MAP(RAFReviewAircraft, CDialog)
END_MESSAGE_MAP()

BOOL RAFReviewAircraft::OnInitDialog() 
{
	CDialog::OnInitDialog();
	
	CRListBox* rlistbox;
	rlistbox=GETDLGITEM(IDC_RLISTBOXCTRL1);
	BobFill(rlistbox);
	return TRUE;
}
template<class LB> void RAFReviewAircraft::BobFill(LB* rlistbox)
{
	rlistbox->Clear();
	rlistbox->AddString("",0);
	rlistbox->AddString(RESSTRING(L_SPIT_A),1);
	rlistbox->AddString(RESSTRING(HURR_A),2);
	rlistbox->AddString(RESSTRING(TOTAL),3);

	
	rlistbox->AddString(RESSTRING(AIRCRAFT),0);
	rlistbox->AddString("   "+ RESSTRING(BFCOMBATREADY),0);
	rlistbox->AddString("   "+ RESSTRING(DAMAGED),0);
	rlistbox->AddString("   "+ RESSTRING(REPAIRED),0);
	rlistbox->AddString("   "+ RESSTRING(DESTROYED),0);
	rlistbox->AddString("   "+ RESSTRING(NEW),0);
	rlistbox->AddString("   "+ RESSTRING(CFCOMBATREADY),0);
	rlistbox->AddString(RESSTRING(FACTORIES),0);
	rlistbox->AddString("   "+ RESSTRING(MAXPRODUCTION),0);
	rlistbox->AddString("   "+ RESSTRING(ACTUALPRODUCTION),0);
 	if (RFullPanelDial::gameside != RFullPanelDial::SIDE_LW)
	{
	 	rlistbox->AddString(RESSTRING(REPAIRS)+" / "+RESSTRING(HOUR),0);
		rlistbox->AddString("   "+ RESSTRING(AIRCRAFTINSYSTEM),0);
		rlistbox->AddString("   "+ RESSTRING(MAXREPAIRRATE),0);
		rlistbox->AddString("   "+ RESSTRING(ACTUALREPAIRRATE),0);
	}

	int totalavailablestart = 0;
	int totaldamaged = 0;
	int totalrepaired = 0;
	int totaldestroyed = 0;
	int totalcreated = 0;
	int totalcombatready = 0;
	int	totalmaxfact=0;
	int	totalfact=0;
	float	totalmaxrep=0;
	float	totalrep=0;
	int	totalinsys=0;


	for (int i = 0; i <2; i++)
	{
		rlistbox->AddString("",1+i);
		rlistbox->AddString(CSprintf("%i",MMC.thisweekreview.raf[i].availablestart),1+i);
		rlistbox->AddString(CSprintf("%i",MMC.thisweekreview.raf[i].damaged),1+i);
		rlistbox->AddString(CSprintf("%i",MMC.thisweekreview.raf[i].repaired),1+i);
		rlistbox->AddString(CSprintf("%i",MMC.thisweekreview.raf[i].destroyed),1+i);
		rlistbox->AddString(CSprintf("%i",MMC.thisweekreview.raf[i].created),1+i);
		int combatready = MMC.thisweekreview.raf[i].availablestart -
							MMC.thisweekreview.raf[i].damaged + 
							MMC.thisweekreview.raf[i].repaired - 
							MMC.thisweekreview.raf[i].destroyed +
							MMC.thisweekreview.raf[i].created;
		rlistbox->AddString(CSprintf("%i",combatready),1+i);

		rlistbox->AddString("",1+i);
		rlistbox->AddString(CSprintf("%i",Node_Data.production[PT_SPIT_A+i+i].maxacperweek),1+i);
		rlistbox->AddString(CSprintf("%i",Node_Data.production[PT_SPIT_A+i+i].acperweek),1+i);
 		if (RFullPanelDial::gameside != RFullPanelDial::SIDE_LW)
		{
			rlistbox->AddString("",1+i);
			rlistbox->AddString(CSprintf("%i",MMC.thisweekreview.raf[i].repairsinsystem),1+i);
			rlistbox->AddString(CSprintf("%4.1f",(MMC.thisweekreview.raf[i].potentialrepairs/4.5)),1+i);
			rlistbox->AddString(CSprintf("%4.1f",(MMC.thisweekreview.raf[i].newrepairs/4.5)),1+i);
		}
		totalavailablestart += MMC.thisweekreview.raf[i].availablestart;
		totaldamaged += MMC.thisweekreview.raf[i].damaged;
		totalrepaired += MMC.thisweekreview.raf[i].repaired;
		totaldestroyed += MMC.thisweekreview.raf[i].destroyed;
		totalcreated += MMC.thisweekreview.raf[i].created;
		totalcombatready += combatready;
		totalmaxfact+=Node_Data.production[PT_SPIT_A+i+i].maxacperweek;
		totalfact+=Node_Data.production[PT_SPIT_A+i+i].acperweek;
		totalmaxrep+=MMC.thisweekreview.raf[i].potentialrepairs/4.5;
		totalrep+=MMC.thisweekreview.raf[i].newrepairs/4.5;
		totalinsys+=MMC.thisweekreview.raf[i].repairsinsystem;

	}
	rlistbox->AddString("",3);
	rlistbox->AddString(CSprintf("%i",totalavailablestart),3);
	rlistbox->AddString(CSprintf("%i",totaldamaged),3);
	rlistbox->AddString(CSprintf("%i",totalrepaired),3);
	rlistbox->AddString(CSprintf("%i",totaldestroyed),3);
	rlistbox->AddString(CSprintf("%i",totalcreated),3);
	rlistbox->AddString(CSprintf("%i",totalcombatready),3);
	rlistbox->AddString("",3);
	rlistbox->AddString(CSprintf("%i",totalmaxfact),3);
	rlistbox->AddString(CSprintf("%i",totalfact),3);
 	if (RFullPanelDial::gameside != RFullPanelDial::SIDE_LW)
	{
		rlistbox->AddString("",3);
		rlistbox->AddString(CSprintf("%i",totalinsys),3);
		rlistbox->AddString(CSprintf("%4.1f",totalmaxrep),3);
		rlistbox->AddString(CSprintf("%4.1f",totalrep),3);
	}

	return;
}

#if defined(BOB_LINUX)
#include "BOBSCRMAP.H"
template void RAFReviewAircraft::BobFill<BobLBRec>(BobLBRec*);
#endif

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
#include "PACKAGE.H"
#include "DIRNORES.H"
#if defined(BOB_LINUX)
#include "bob_screens.h"
extern "C" int bob_scr_results_open(const char*);
#endif

#ifdef _DEBUG
#ifndef THIS_FILE_DEFINED
#undef THIS_FILE
static char THIS_FILE[] = __FILE__;
#endif
#endif

#if defined(BOB_LINUX)
static void bobScrNoResults(void);
#endif
RDialog*	DirectivesNoResults::Make()
{
	return
		MakeTopDialog(::Place(POSN_CENTRE,POSN_CENTRE),
			DialBox(FIL_D_BLANK,new DirectivesNoResults())
			);
}


DirectivesNoResults::DirectivesNoResults(CWnd* pParent )
	: RowanDialog(DirectivesNoResults::IDD, pParent)
{
}


void DirectivesNoResults::DoDataExchange(CDataExchange* pDX)
{
	CDialog::DoDataExchange(pDX);
	DDX_Control(pDX, IDC_RSTATICCTRL1, m_IDC_RSTATICCTRL1);
	if (m_pView->m_currentpage==0)
		if (Todays_Packages.localplayer!=NAT_RAF)
			m_IDC_RSTATICCTRL1.SetString(RESSTRING(PHRASE_REMIND0));
		else
			m_IDC_RSTATICCTRL1.SetString(RESSTRING(PHRASE_RAFCONTROLLERREMINDER0)+"\n"+RESSTRING(CONTINUE)+"?");
#if defined(BOB_LINUX)
	bobScrNoResults();
#endif

}


#if defined(BOB_LINUX)
static void bobScrNoResults(void)
{
	if (!bob_scr_wanted() || RDialog::m_pView->m_currentpage != 0) return;
	bool raf = Todays_Packages.localplayer == NAT_RAF;
	std::string note = raf ? std::string((const char*)(LPCTSTR)RESSTRING(PHRASE_RAFCONTROLLERREMINDER0)) : std::string((const char*)(LPCTSTR)RESSTRING(PHRASE_REMIND0));
	std::string j = std::string("{\"side\":\"") + (raf ? "raf" : "lw") + "\",\"date\":";
	bob_scr_str(j, (const char*)(LPCTSTR)GetDateName((int)MMC.currdate, DATE_LONG));
	j += raf ? ",\"title\":\"RAF patrols planned\"" : ",\"title\":\"Luftwaffe raids planned\"";
	j += ",\"intro\":\"The planner made nothing from your directives. OK carries on; Back returns to the directives.\",\"columns\":[\"Size\",\"Target\"],\"rows\":[],\"note\":";
	bob_scr_str(j, note.c_str());
	j += "}";
	if (bob_scr_results_open(j.c_str())) { fprintf(stderr, "[screens] planresults: nothing planned\n"); fflush(stderr); }
}
#endif

BEGIN_MESSAGE_MAP(DirectivesNoResults, CDialog)
END_MESSAGE_MAP()


void DirectivesNoResults::OnCancel() 
{

#ifndef	BOB_DEMO_VER
	if (m_pView->m_currentpage==0)
		if (Todays_Packages.localplayer==NAT_RAF)
			MiscToolBar().OpenRAFDirectivetoggle(NULL);
		else
			MiscToolBar().OpenDirectivetoggle(NULL);

#endif

	CDialog::OnCancel();
}
void DirectivesNoResults::OnOK() 
{
	if (Save_Data.minsbetweensavegame)
		CFiling::SaveTimedGame();
	CDialog::OnOK();
	Node_Data.intel.AddMessage(IntelMsg::MED_MANAGEMENT_MAN,AS_NOTSWITCH,SCRIPT_MORESQUADRON );
	Node_Data.intel.AddMessage(IntelMsg::MED_MANAGEMENT_LW,AS_NOTSWITCH,SCRIPT_REMIND  );

}

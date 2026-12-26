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
#include "RAFREVTP.H"

#ifdef _DEBUG
#ifndef THIS_FILE_DEFINED
#undef THIS_FILE
static char THIS_FILE[] = __FILE__;
#endif
#endif

RDialog*	RAFReviewTop::Make()
{
	CString	tabtitle[6];

	tabtitle[0] = RESSTRING(STRENGTH); 
	tabtitle[1] = RESSTRING(AIRCRAFT); 
	tabtitle[2] = RESSTRING(ASSETS); 
	tabtitle[3] = RESSTRING(CLAIMS);
	tabtitle[4] = RESSTRING(ENEMY);
		return
			MakeTopDialog(::Place(POSN_CENTRE,POSN_CENTRE),
					DialList(DialBox(FIL_NULL,new RAFReviewTop,Edges(EDGE::ALIGN_MIN,EDGE::ALIGN_MIN,EDGE::ALIGN_MAX + EDGE::OCCLUDE_INSIDE,EDGE::ALIGN_MAX + EDGE::OCCLUDE_INSIDE)),
						HTabBox(FIL_NULL,IdList(tabtitle[0],tabtitle[1],tabtitle[2],tabtitle[3],tabtitle[4]),Edges(EDGE::ALIGN_MIN,EDGE::ALIGN_MIN,EDGE::ALIGN_MAX,EDGE::ALIGN_MAX), 
							DialBox(FIL_D_REVIEWRAFFORCE,new RAFReviewStrength()),
							DialBox(FIL_D_REVIEWRAFFORCE,new RAFReviewAircraft()),
							DialBox(FIL_D_REVIEWTARGETDAMAGE,new RAFReviewAsset()),
							DialBox(FIL_D_REVIEWLWFORCE,new RAFReviewClaims()),
							DialBox(FIL_D_REVIEWLWFORCE,new LWReviewAircraft())
										)	)	);

}


RAFReviewTop::RAFReviewTop(CWnd* pParent )
	: RowanDialog(RAFReviewTop::IDD, pParent)
{
}


void RAFReviewTop::DoDataExchange(CDataExchange* pDX)
{
	CDialog::DoDataExchange(pDX);
}


BEGIN_MESSAGE_MAP(RAFReviewTop, CDialog)
END_MESSAGE_MAP()

#if defined(BOB_LINUX)
void BobScrReviewOpenRAF(void);
#endif
BOOL RAFReviewTop::OnInitDialog()
{
	CDialog::OnInitDialog();
#if defined(BOB_LINUX)
	BobScrReviewOpenRAF();
#endif
	return TRUE;
}
#if defined(BOB_LINUX)
#include "BOBSCRMAP.H"
static int g_bobRevRAF = 0;
static std::string bobRevRAFJson(void)
{
	BobScrTbl t;
	t.begin("raf", "Review", bsS(GetDateName((int)MMC.currdate, DATE_LONG)).c_str(), "This week's review, as the game's own Review shows it. Left and Right change the page.", false);
	bsReviewTab<RAFReviewStrength>(t, bsS(RESSTRING(STRENGTH)));
	bsReviewTab<RAFReviewAircraft>(t, bsS(RESSTRING(AIRCRAFT)));
	bsReviewTab<RAFReviewAsset>(t, bsS(RESSTRING(ASSETS)));
	bsReviewTab<RAFReviewClaims>(t, bsS(RESSTRING(CLAIMS)));
	bsReviewTab<LWReviewAircraft>(t, bsS(RESSTRING(ENEMY)));
	return t.end();
}
static std::string bobRevRAFRefresh(void)
{
	static std::string last; static time_t at = 0;
	if (last.empty() || time(0) - at >= 5) { last = bobRevRAFJson(); at = time(0); }
	return last;
}
static int bobRevRAFAlive(void) { return g_bobRevRAF && MainToolBar().LoggedChild(CMainToolbar::REVIEW) != NULL; }
static void bobRevRAFEvent(void) { std::string k = bob_scr_event_str("kind"); if (k != "tab") bsLog("review: event ignored (the screen is read only)", k); }
static void bobRevRAFClose(void)
{
	bsLog("review: closed by the player -> the toolbar's own close", "");
	g_bobRevRAF = 0;
	if (MainToolBar().LoggedChild(CMainToolbar::REVIEW)) MainToolBar().CloseLoggedChild(CMainToolbar::REVIEW);
}
void BobScrReviewOpenRAF(void)
{
	if (!bob_scr_wanted() || RDialog::m_pView->m_currentpage != 0 || !bob_scr_listed("review")) return;
	std::string j = bobRevRAFJson();
	g_bobRevRAF = 1;
	if (bob_scr_open_live("review", j, bobRevRAFClose, bobRevRAFEvent, bobRevRAFRefresh, bobRevRAFAlive))
		bsLog("review: sent", std::string("raf, ") + bsI((long)j.size()) + " bytes, " + BobScrTbl::lastTabs());
	else
		g_bobRevRAF = 0;
}
#endif

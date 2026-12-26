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
#include "BASESLFT.H"

#ifdef _DEBUG
#ifndef THIS_FILE_DEFINED
#undef THIS_FILE
static char THIS_FILE[] = __FILE__;
#endif
#endif

RDialog*	BasesLuftflotte::Make()
{
	CString	tabtitle[4];

	{
		tabtitle[0] = RESSTRING(GROUP10); 
		tabtitle[1] = RESSTRING(GROUP11); 
		tabtitle[2] = RESSTRING(GROUP12);
		tabtitle[3] = RESSTRING(GROUP13);
		return
		MakeTopDialog(::Place(POSN_MIN,POSN_MIN),
				DialList(DialBox(FIL_NULL,new BasesLuftflotte,Edges(EDGE::ALIGN_MIN,EDGE::ALIGN_MIN,EDGE::ALIGN_MAX + EDGE::OCCLUDE_INSIDE,EDGE::ALIGN_MAX + EDGE::OCCLUDE_INSIDE)),
					HTabBox(FIL_NULL,IdList(tabtitle[0],tabtitle[1],tabtitle[2],tabtitle[3]),Edges(EDGE::ALIGN_MIN,EDGE::ALIGN_MIN,EDGE::ALIGN_MAX,EDGE::ALIGN_MAX), 
						DialBox(FIL_D_GROUPS,new GroupGeschwader(IDS_GROUP_10)),
						DialBox(FIL_D_GROUPS,new GroupGeschwader(IDS_GROUP_11)),
						DialBox(FIL_D_GROUPS,new GroupGeschwader(IDS_GROUP_12)),
						DialBox(FIL_D_GROUPS,new GroupGeschwader(IDS_GROUP_13))

									)	)	);
	}
	


}


BasesLuftflotte::BasesLuftflotte(CWnd* pParent )
	: RowanDialog(BasesLuftflotte::IDD, pParent)
{
}


void BasesLuftflotte::DoDataExchange(CDataExchange* pDX)
{
	CDialog::DoDataExchange(pDX);
		DDX_Control(pDX,IDJ_TITLE,m_IDJ_TITLE);

}


BEGIN_MESSAGE_MAP(BasesLuftflotte, CDialog)
END_MESSAGE_MAP()

BOOL BasesLuftflotte::OnInitDialog() 
{
	CDialog::OnInitDialog();
	
	CRButton* title;
	title = GETDLGITEM(IDJ_TITLE);

	if (RFullPanelDial::gameside == RFullPanelDial::SIDE_LW)
		title->SetString(RESSTRING(LUFTWAFFERESOURCES));
	else
		title->SetString(RESSTRING(RAFRESOURCES));




	
	BobScrOpen();
	return TRUE;
}

#include "BOBSCRMAP.H"
static int g_bobBasesOpen = 0;
static std::string g_bobScrLastTabs;
static int bobBasesAlive(void) { return g_bobBasesOpen && MainToolBar().LoggedChild(CMainToolbar::BASES) != NULL; }
static std::string bobBasesJson(void)
{
	BobScrTbl t;
	t.begin("raf", "RAF resources: bases", bsS(GetDateName((int)MMC.currdate, DATE_LONG)).c_str(), "Left and Right choose the group. Up and Down choose an airfield. A shows its dossier.", false, 1);
	int grp[4] = { IDS_GROUP_10, IDS_GROUP_11, IDS_GROUP_12, IDS_GROUP_13 };
	std::string gn[4] = { bsS(RESSTRING(GROUP10)), bsS(RESSTRING(GROUP11)), bsS(RESSTRING(GROUP12)), bsS(RESSTRING(GROUP13)) };
	for (int i = 0; i < 4; i++) {
		GroupGeschwader* g = new GroupGeschwader(grp[i]);
		g->BobScrTab(t, gn[i].c_str());
		delete g;
	}
	g_bobScrLastTabs = bsI(t.ntab) + " tabs (" + BobScrTbl::lastTabs() + "), " + bsI(t.totalrows) + " rows";
	std::string j = t.end();
	std::vector<std::pair<std::string, std::string> > a;
	a.push_back(std::make_pair("tote", "Tote board")); a.push_back(std::make_pair("afdossier", "Airfield dossier"));
	bsActions(j, a);
	return j;
}
static void bobBasesClose(void) { g_bobBasesOpen = 0; MainToolBar().CloseLoggedChild(CMainToolbar::BASES); bsLog("bases: closed by the player -> the toolbar's own close", ""); }
static void bobBasesEvent(void)
{
	std::string kind = bob_scr_event_str("kind");
	if (kind != "action") { bsLog("bases: event", kind); return; }
	std::string key = bob_scr_event_str("key");
	long id = bob_scr_event_int("id", -1);
	if (key != "tote" && key != "afdossier") { bsLog("bases: unknown action ignored", key); return; }
	int grp[4] = { IDS_GROUP_10, IDS_GROUP_11, IDS_GROUP_12, IDS_GROUP_13 };
	for (int i = 0; i < 4; i++) {
		GroupGeschwader* g = new GroupGeschwader(grp[i]);
		bool done = g->BobScrRowAction(id, key.c_str());
		delete g;
		if (done) { bsLog("bases: action -> the group list's own click", key + " airfield=" + bsI(id) + " group=" + bsI(i)); return; }
	}
	bsLog("bases: an airfield that is not listed ignored", bsI(id));
}
void BasesLuftflotte::BobScrOpen()
{
	if (!bob_scr_wanted() || m_pView->m_currentpage != 0 || !bob_scr_listed("bases")) return;
	std::string j = bobBasesJson();
	g_bobBasesOpen = 1;
	if (bob_scr_open_live("bases", j, bobBasesClose, bobBasesEvent, bobBasesJson, bobBasesAlive)) bsLog("bases: sent (RAF)", bsI((long)j.size()) + " bytes, " + g_bobScrLastTabs);
	else g_bobBasesOpen = 0;
}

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
#include "LWTASKTP.H"

#ifdef _DEBUG
#ifndef THIS_FILE_DEFINED
#undef THIS_FILE
static char THIS_FILE[] = __FILE__;
#endif
#endif
typedef	Profile::AttackMethod	AttackMethod;

RDialog*	LWTaskTop::Make()
{

	CString	tabtitle[6];
	Todays_Packages.taskdata.mixedescortset = false;
	Todays_Packages.taskdata.mixedstrikeset = false;
	Todays_Packages.SetTaskData();
	tabtitle[0] = RESSTRING(SUMMARY); 
	tabtitle[1] = RESSTRING(BOMBERS); 
	tabtitle[2] = RESSTRING(ESCORT);
	tabtitle[3] = RESSTRING(FREE);
	tabtitle[4] = RESSTRING(RETURN);
		return
			MakeTopDialog(::Place(POSN_CENTRE,POSN_MIN),
					DialList(DialBox(FIL_NULL,new LWTaskTop,Edges(EDGE::ALIGN_MIN,EDGE::ALIGN_MIN,EDGE::ALIGN_MAX + EDGE::OCCLUDE_INSIDE,EDGE::ALIGN_MAX + EDGE::OCCLUDE_INSIDE)),
						HTabBox(FIL_NULL,IdList(tabtitle[0],tabtitle[1],tabtitle[2],tabtitle[3],tabtitle[4]),Edges(EDGE::ALIGN_MIN,EDGE::ALIGN_MIN,EDGE::ALIGN_MAX,EDGE::ALIGN_MAX), 
							DialBox(FIL_D_LWTASK_SUMMARY,new LWTaskSummary()),
							DialBox(FIL_D_LWTASK_BOMBER,new LWTaskAircraft(Profile::AM_LWPACKS)),
							DialBox(FIL_D_LWTASK_ATTACHEDESCORT,new LWTaskFighter(Profile::AM_ATTACHED)),
							DialBox(FIL_D_LWTASK_FREEESCORT,new LWTaskFighter(Profile::AM_DETACHED)),
							DialBox(FIL_D_LWTASK_RETURNESCORT,new LWTaskFighter(Profile::AM_RETURNESCORT))
										)	)	);


}


LWTaskTop::LWTaskTop(CWnd* pParent )
	: RowanDialog(LWTaskTop::IDD, pParent)
{
#if defined(BOB_LINUX)
	{ extern LWTaskTop* g_bobLTTop; g_bobLTTop = this; }
#endif
	packnum=Todays_Packages.hipack;
}


void LWTaskTop::DoDataExchange(CDataExchange* pDX)
{
	CDialog::DoDataExchange(pDX);
}


BEGIN_MESSAGE_MAP(LWTaskTop, CDialog)
END_MESSAGE_MAP()

void LWTaskTop::RefreshData(int childnum)
{
	if (childnum == -2)
	{
		if (Todays_Packages.pack[packnum].packagestatus==Profile::PS_SPARE)
			OnCancel();
		else
		if (Todays_Packages.pack[packnum].packagestatus > Profile::PS_ACTIVE_MIN)
			CDialog::OnOK();
		else
		if (Todays_Packages.hipack!=packnum)
			OnOK();
	}
}

BOOL LWTaskTop::OnInitDialog() 
{
	CDialog::OnInitDialog();
	
	return TRUE;
}
void LWTaskTop::OnOK() 
{
	AttackMethodField	am;
	am =0;

	int i=0;
	while ( i <  PackageList::MAX_METHODS)
	{
		if (Todays_Packages.taskdata.returned.attackmethods[i])
			am |= AttackMethod(Profile::AM_RETURNESCORT+i);
		if (Todays_Packages.taskdata.attached.attackmethods[i])
			 am |= AttackMethod(Profile::AM_ATTACHED+i);
		if (Todays_Packages.taskdata.detached.attackmethods[i])
			 am |= AttackMethod(Profile::AM_DETACHED+i);
		i++;
	}

	am =Todays_Packages.pack[Todays_Packages.hipack].ReorderPackage(am);

	Directives::LW::MissTypes misstype = LWDirectivesResults::LWMissType();
	MMC.directives.lw.userprofiles[misstype].escortmethods = *(Directives::LW::AttackMethodField*)&am;

	Profile& pk = Todays_Packages.pack[Todays_Packages.hipack];
	MMC.directives.lw.userprofiles[misstype].acselectionrules 
		= pk.FindBetterRule();

	MMC.directives.lw.userprofiles[misstype].formations[1] 
		=  Todays_Packages.taskdata.attached.formtype;
	MMC.directives.lw.userprofiles[misstype].formations[2] 
		=  Todays_Packages.taskdata.detached.formtype;
	MMC.directives.lw.userprofiles[misstype].formations[3] 
		=  Todays_Packages.taskdata.returned.formtype;



	MMC.directives.lw.userprofiles[misstype].bomberattackmethod = (AttackMethod)Todays_Packages.taskdata.attackmethod;

	int bombers;
	bombers = Todays_Packages.taskdata.strike.acnum;
	if (bombers <= 0)
		bombers = -Todays_Packages.taskdata.strike.squadnum;
	MMC.directives.lw.userprofiles[misstype].bombers = bombers;

		int detached;
	detached = Todays_Packages.taskdata.detached.acnum;
	if (detached <= 0)
		detached = -Todays_Packages.taskdata.detached.squadnum;
	MMC.directives.lw.userprofiles[misstype].detfighters = detached;

		int attached;
	attached = Todays_Packages.taskdata.attached.acnum;
	if (attached <= 0)
		attached = -Todays_Packages.taskdata.attached.squadnum;
	MMC.directives.lw.userprofiles[misstype].attfighters = attached;

		int returned;
	returned = Todays_Packages.taskdata.returned.acnum;
	if (returned <= 0)
		returned = -Todays_Packages.taskdata.returned.squadnum;
	MMC.directives.lw.userprofiles[misstype].retfighters = returned;

	
	MMC.directives.lw.userprofiles[misstype].NumTargets = Todays_Packages.taskdata.targetnum;

	Campaign::GlobalRefreshData();
	CDialog::OnOK();
}


#if defined(BOB_LINUX)
#include "BOBSCRMAP.H"
#include "LWTASKSM.H"
#include "LWTASKAC.H"
#include "LWTASKFR.H"
#include "MAINFRM.H"
#include "TITLEBAR.H"
LWTaskTop* g_bobLTTop = NULL;
LWTaskSummary* g_bobLTSum = NULL;
LWTaskAircraft* g_bobLTBomb = NULL;
LWTaskFighter* g_bobLTF[3] = { NULL, NULL, NULL };
extern "C" int bob_close_logged_dialog(void* dlgp);
static int bobLTAlive(void) { return g_bobLTTop && TitleBarPtr().LoggedChild(TitleBar::TASK) != NULL && Todays_Packages.hipack >= 0; }
static void bobLTRefreshAll(void)
{
	if (g_bobLTSum) g_bobLTSum->OnSelectTab();
	if (g_bobLTBomb) g_bobLTBomb->OnSelectTab();
	for (int k = 0; k < 3; k++) if (g_bobLTF[k]) g_bobLTF[k]->OnSelectTab();
}
static std::string bobLTPage(int k) { return k == 0 ? bsS(RESSTRING(ESCORT)) : k == 1 ? bsS(RESSTRING(FREE)) : bsS(RESSTRING(RETURN)); }
static void bobLTUnits(BobScrForm& f, CWnd* l)
{
	for (int r = 1, n = bsListRows(l); r < n; r++) {
		std::string t = bsListCell(l, r, 1), st = bsListCell(l, r, 2);
		f.info(bsListCell(l, r, 0).c_str(), (t + (t.empty() || st.empty() ? "" : ", ") + st).c_str());
	}
}
std::string BobTask::lwJson()
{
	if (!bobLTAlive()) return std::string();
	BobScrForm f;
	f.begin("lw", true, bsS(GetDateName((int)MMC.currdate, DATE_LONG)).c_str(), "Task",
	        "The raid's numbers, escort and tactics, as the game's Task window has them; changes count at once. Units lists the Gruppen; "
	        "Pick on a unit row chooses another unit from a list.");
	if (LWTaskSummary* s = g_bobLTSum) {
		f.section(bsS(RESSTRING(SUMMARY)).c_str());
		bsChoiceCtl(f, "btype", "Bomber type", &s->m_IDC_RCOMBOBOMBERTYPE, false, s->m_IDC_RCOMBOBOMBERTYPE.GetIndex());
		bsChoiceCtl(f, "bombers", "Bombers", &s->m_IDC_RSPINBUT_BOMBERS, true, s->m_IDC_RSPINBUT_BOMBERS.GetIndex());
		bsChoiceCtl(f, "ftype", "Fighter type", &s->m_IDC_RCOMBOFIGHTERTYPE, false, s->m_IDC_RCOMBOFIGHTERTYPE.GetIndex());
		bsChoiceCtl(f, "fighters", "Fighters", &s->m_IDC_RSPINBUT_FIGHTERS, true, s->m_IDC_RSPINBUT_FIGHTERS.GetIndex());
		bsChoiceCtl(f, "attached", "Attached escort %", &s->m_IDC_SPC_ATTACHED, true, s->m_IDC_SPC_ATTACHED.GetIndex());
		bsChoiceCtl(f, "detached", "Detached escort %", &s->m_IDC_SPC_DETACHED, true, s->m_IDC_SPC_DETACHED.GetIndex());
		std::vector<std::string> ret = bsCtlItems(&s->m_IDC_SPC_RETURNING, true);
		long ri = s->m_IDC_SPC_RETURNING.GetIndex();
		if (ri >= 0 && ri < (long)ret.size()) f.info("Return escort %", ret[ri].c_str());
		std::string pc = bsS(s->m_IDC_PC_FIGHTERS.GetString()), tg = bsS(s->m_IDC_TARGETS.GetString());
		if (!pc.empty()) f.info("Fighters", pc.c_str());
		if (!tg.empty()) f.info("Targets", tg.c_str());
	}
	if (LWTaskAircraft* b = g_bobLTBomb) {
		f.section(bsS(RESSTRING(BOMBERS)).c_str());
		f.info("Allocated", bsS(b->m_IDC_RSTATICBOMBERSALLOCATED.GetString()).c_str());
		bsChoiceCtl(f, "bomb_unit", "Unit level", &b->m_IDC_RCOMBOBOMBERTYPE, false, b->m_IDC_RCOMBOBOMBERTYPE.GetIndex());
		bsChoiceCtl(f, "bomb_method", "Attack method", &b->m_IDC_RCOMBOATTACKMETHOD, false, b->m_IDC_RCOMBOATTACKMETHOD.GetIndex());
		bobLTUnits(f, &b->m_IDC_RLISTBOXCTRL1);
	}
	for (int k = 0; k < 3; k++) if (LWTaskFighter* p = g_bobLTF[k]) {
		f.section(bobLTPage(k).c_str());
		std::string key = "esc" + bsI(k) + "_";
		f.info("Allocated", bsS(p->m_IDC_RSTATICFIGHTERSALLOCATED.GetString()).c_str());
		bsChoiceCtl(f, (key + "formation").c_str(), "Formation", &p->m_IDC_RCOMBOFORMATION, false, p->m_IDC_RCOMBOFORMATION.GetIndex());
		bsChoiceCtl(f, (key + "unit").c_str(), "Unit level", &p->m_IDC_RCOMBOUNITTYPE, false, p->m_IDC_RCOMBOUNITTYPE.GetIndex());
		CRStatic* lab[6] = { &p->m_IDC_RSTATICCTRL00, &p->m_IDC_RSTATICCTRL01, &p->m_IDC_RSTATICCTRL02, &p->m_IDC_RSTATICCTRL03, &p->m_IDC_RSTATICCTRL04, &p->m_IDC_RSTATICCTRL05 };
		CRButton* tick[6] = { &p->m_IDC_TICK1, &p->m_IDC_TICK2, &p->m_IDC_TICK3, &p->m_IDC_TICK4, &p->m_IDC_TICK5, &p->m_IDC_TICK6 };
		for (int i = 0; i < 6; i++) {
			std::string l = bsS(lab[i]->GetString());
			f.flag((key + "tick" + bsI(i + 1)).c_str(), ("Position: " + (l.empty() ? bsI(i + 1) : l)).c_str(), tick[i]->GetPressed() != 0);
		}
		f.flag((key + "strafe").c_str(), "Strafe the target", p->m_IDC_STRAFTARGET.GetPressed() != 0);
		bobLTUnits(f, &p->m_IDC_RLISTBOXCTRL1);
	}
	std::string j = f.end();
	if (!j.empty() && j[j.size() - 1] == '}') j.insert(j.size() - 1, ",\"buttons\":[{\"key\":\"units\"}]");
	return j;
}
std::string BobTask::lwUnitsJson()
{
	if (!bobLTAlive()) return std::string();
	BobScrTbl t;
	t.begin("lw", "Task: units", bsS(GetDateName((int)MMC.currdate, DATE_LONG)).c_str(),
	        "Pick on a row lists the units that can take its place (or the target to choose); the choice counts at once.", false);
	int n = 0;
	if (g_bobLTBomb) {
		CWnd* w = &g_bobLTBomb->m_IDC_RLISTBOXCTRL1;
		int nc = bob_list_cols(w), nr = bsListRows(w);
		std::vector<std::pair<std::string, std::string> > c; std::vector<bool> num;
		for (int q = 0; q < nc && q < 12; q++) { c.push_back(std::make_pair("c" + std::to_string(q), bsListCell(w, 0, q))); num.push_back(false); }
		if (c.empty()) { c.push_back(std::make_pair("c0", "")); num.push_back(false); }
		t.tab(bsS(RESSTRING(BOMBERS)).c_str(), c, num);
		for (int r = 1; r < nr && r <= 400; r++) {
			std::vector<std::string> cells;
			for (size_t q = 0; q < c.size(); q++) cells.push_back(bsListCell(w, r, (int)q));
			t.row(r, cells);
			std::vector<std::string> acts; acts.push_back("pick");
			if (r <= g_bobLTBomb->maxunits && g_bobLTBomb->maxunits) acts.push_back("picktarget");
			bsRowActs(t, acts);
		}
		n++;
	}
	for (int k = 0; k < 3; k++) if (g_bobLTF[k]) { bsListTab(t, bobLTPage(k).c_str(), &g_bobLTF[k]->m_IDC_RLISTBOXCTRL1, (k + 1) * 1000 + 1); n++; }
	if (!n) return std::string();
	std::string j = t.end();
	std::vector<std::pair<std::string, std::string> > a; a.push_back(std::make_pair("pick", "Pick")); a.push_back(std::make_pair("picktarget", "Choose the target"));
	bsActions(j, a);
	return j;
}
static void bobLTUnitsClose(void) { bsLog("taskunits: closed by the player", ""); }
static void bobLTUnitsEvent(void) { if (bobLTAlive()) BobTask::lwUnitsEvent(); }
static std::string bobLTUnitsRefresh(void) { return BobTask::lwUnitsJson(); }
void BobTask::lwUnitsEvent()
{
	std::string kind = bob_scr_event_str("kind"), key = bob_scr_event_str("key");
	long id = bob_scr_event_int("id", -1);
	if (kind == "action" && key == "pick" && id >= 1) {
		int k = (int)((id - 1) / 1000), row = (int)((id - 1) % 1000) + 1;
		if (k == 0 && g_bobLTBomb) g_bobLTBomb->OnSelectRlistboxctrl1(row, 0);
		else if (k >= 1 && k <= 3 && g_bobLTF[k - 1]) g_bobLTF[k - 1]->OnSelectRlistboxctrl1(row, 0);
		else { bsLog("taskunits: pick of a row that is not listed ignored", bsI(id)); return; }
		bsLog("taskunits: pick -> the page's own row click (OnSelectRlistboxctrl1)", "page " + bsI(k) + " row=" + bsI(row)
		      + (TitleBarPtr().LoggedChild(TitleBar::ACUNIT) ? ", the plain unit pick is open" : ""));
		bobLTRefreshAll();
	} else if (kind == "action" && key == "picktarget" && id >= 1 && id < 1000 && g_bobLTBomb) {
		g_bobLTBomb->OnSelectRlistboxctrl1(id, 1);
		bsLog("taskunits: picktarget -> the page's own target column click (OnSelectRlistboxctrl1 column 1)", "row=" + bsI(id)
		      + (TitleBarPtr().LoggedChild(TitleBar::SELTRG) ? ", the plain target pick is open" : ""));
		bobLTRefreshAll();
	} else if (kind != "tab") bsLog("taskunits: event ignored", kind);
}
void BobTask::lwEvent()
{
	std::string kind = bob_scr_event_str("kind"), key = bob_scr_event_str("key");
	long v = bob_scr_event_int("value", -1);
	if (kind == "button" && key == "units") {
		std::string j = lwUnitsJson();
		if (!j.empty() && bob_scr_open_live("taskunits", j, bobLTUnitsClose, bobLTUnitsEvent, bobLTUnitsRefresh, bobLTAlive)) bsLog("taskunits: sent", bsI((long)j.size()) + " bytes");
		return;
	}
	if (kind != "set" || v < 0) { bsLog("task: event ignored", kind + " " + key); return; }
	LWTaskSummary* s = g_bobLTSum;
	LWTaskAircraft* b = g_bobLTBomb;
	bool done = true;
	if (s && key == "btype") s->OnTextChangedRcombobombertype("", (short)v);
	else if (s && key == "ftype") s->OnTextChangedRcombofightertype("", (short)v);
	else if (s && key == "bombers") s->OnTextChangedRspinbutBombers("", (short)v);
	else if (s && key == "fighters") s->OnTextChangedRspinbutFighters("", (short)v);
	else if (s && key == "attached") s->OnTextChangedRspinbutSpcAttached("", (short)v);
	else if (s && key == "detached") s->OnTextChangedRspinbutSpcDetached("", (short)v);
	else if (b && key == "bomb_unit") b->OnTextChangedRcombobombertype("", (short)v);
	else if (b && key == "bomb_method") b->OnTextChangedRcomboattackmethod("", (short)v);
	else if (key.size() > 5 && key.compare(0, 3, "esc") == 0 && key[3] >= '0' && key[3] <= '2' && key[4] == '_' && g_bobLTF[key[3] - '0']) {
		LWTaskFighter* p = g_bobLTF[key[3] - '0'];
		std::string w = key.substr(5);
		CRButton* tick[6] = { &p->m_IDC_TICK1, &p->m_IDC_TICK2, &p->m_IDC_TICK3, &p->m_IDC_TICK4, &p->m_IDC_TICK5, &p->m_IDC_TICK6 };
		if (w == "formation") p->OnTextChangedRcomboformation("", (short)v);
		else if (w == "unit") p->OnTextChangedRcombounittype("", (short)v);
		else if (w == "strafe") { if ((p->m_IDC_STRAFTARGET.GetPressed() != 0) != (v != 0)) p->OnClickedStraftarget(); }
		else if (w.size() == 5 && w.compare(0, 4, "tick") == 0 && w[4] >= '1' && w[4] <= '6') {
			int i = w[4] - '1';
			if ((tick[i]->GetPressed() != 0) != (v != 0)) p->OnClickedTick(i);
		} else done = false;
	} else done = false;
	if (!done) { bsLog("task: unknown key ignored", key); return; }
	bobLTRefreshAll();
	bsLog("task: " + key + " -> " + bsI(v) + " (the control's own handler)", "");
}
void BobTask::lwClose()
{
	bsLog("task: Close -> the window's tick (LWTaskTop::OnOK), then it closes", "");
	if (!bobLTAlive()) return;
	LWTaskTop* t = g_bobLTTop;
	t->OnOK();
	if (TitleBarPtr().LoggedChild(TitleBar::TASK)) bob_close_logged_dialog((void*)t);
	g_bobLTTop = NULL;
}
static void bobLTClose(void) { BobTask::lwClose(); }
static void bobLTEvent(void) { if (bobLTAlive()) BobTask::lwEvent(); }
static std::string bobLTRefresh(void) { return BobTask::lwJson(); }
extern "C" void bob_scr_lwtask_reset(void) { g_bobLTTop = NULL; g_bobLTSum = NULL; g_bobLTBomb = NULL; g_bobLTF[0] = g_bobLTF[1] = g_bobLTF[2] = NULL; }
extern "C" void bob_scr_lwtask_open(void)
{
	if (!bob_scr_wanted() || !bobLTAlive() || !bob_scr_listed("task")) return;
	bobLTRefreshAll();
	std::string j = BobTask::lwJson();
	if (j.empty()) return;
	if (bob_scr_open_live("task", j, bobLTClose, bobLTEvent, bobLTRefresh, bobLTAlive))
		bsLog("task: sent (LW)", std::string("summary ") + (g_bobLTSum ? "yes" : "no") + ", bombers " + (g_bobLTBomb ? "yes" : "no") + ", escort pages "
		      + bsI((g_bobLTF[0] != NULL) + (g_bobLTF[1] != NULL) + (g_bobLTF[2] != NULL)) + ", " + bsI((long)j.size()) + " bytes");
}
#endif

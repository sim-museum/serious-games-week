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
#include "../H/RAFTASKT.H"
#include "PACKAGE.H"

#ifdef _DEBUG
#ifndef THIS_FILE_DEFINED
#undef THIS_FILE
static char THIS_FILE[] = __FILE__;
#endif
#endif
typedef	Profile::AttackMethod	AttackMethod;
MAKEFIELD (AttackMethod, Profile::AM_FIELD_MIN,Profile::AM_FIELD_MAX);

RDialog*	RAFTaskTop::Make()
{

	CString	tabtitle[6];
		Todays_Packages.SetRAFTaskData();

	tabtitle[0] = RESSTRING(SUMMARY); 
	tabtitle[1] = RESSTRING(HURRICANES); 
	tabtitle[2] = RESSTRING(SPITFIRES);
		return
			MakeTopDialog(::Place(POSN_CENTRE,POSN_MIN),
					DialList(DialBox(FIL_NULL,new RAFTaskTop,Edges(EDGE::ALIGN_MIN,EDGE::ALIGN_MIN,EDGE::ALIGN_MAX + EDGE::OCCLUDE_INSIDE,EDGE::ALIGN_MAX + EDGE::OCCLUDE_INSIDE)),
						HTabBox(FIL_NULL,IdList(tabtitle[0],tabtitle[1],tabtitle[2],tabtitle[3],tabtitle[4]),Edges(EDGE::ALIGN_MIN,EDGE::ALIGN_MIN,EDGE::ALIGN_MAX,EDGE::ALIGN_MAX), 
							DialBox(FIL_D_RAFTASK_SUMMARY,new RAFTaskSummary()),
							DialBox(FIL_D_RAFTASK_HURRICANE,new RAFTaskFighter(Profile::AM_ATTACHED)),
							DialBox(FIL_D_RAFTASK_SPITFIRE,new RAFTaskFighter(Profile::AM_DETACHED))
										)	)	);

}


RAFTaskTop::RAFTaskTop(CWnd* pParent )
	: RowanDialog(RAFTaskTop::IDD, pParent)
{
#if defined(BOB_LINUX)
	{ extern RAFTaskTop* g_bobRTTop; g_bobRTTop = this; }
#endif
	packnum=Todays_Packages.hipack;
}


void RAFTaskTop::DoDataExchange(CDataExchange* pDX)
{
	CDialog::DoDataExchange(pDX);
}


BEGIN_MESSAGE_MAP(RAFTaskTop, CDialog)
END_MESSAGE_MAP()

void RAFTaskTop::RefreshData(int childnum)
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

void RAFTaskTop::OnOK() 
{
 	Profile& pk = Todays_Packages.pack[Todays_Packages.hipack];

	pk.ReorderPackage(AttackMethodField::Make());

	Directives::RAF::MissTypes misstype = RAFDirectivesResults::RAFMissType(Todays_Packages.hipack);

	MMC.directives.raf.userprofiles[misstype].acselectionrules = pk.RAFFindBetterRule();
	MMC.directives.raf.userprofiles[misstype].packageattackmethod = pk.attackmethod;
	
	int detached;
	detached = Todays_Packages.taskdata.detached.acnum;
	if (detached <= 0)
		detached = -Todays_Packages.taskdata.detached.squadnum;
	MMC.directives.raf.userprofiles[misstype].spit.numac = detached;
	int pt = pk.FindPreferredTarget(PT_SPIT_A);
	int am = pk.FindAttackMethod(PT_SPIT_A);
	Profile::SubMethod sm;
 	sm = Profile::SubMethod(pt + Profile::SM_DIVEANDZOOM + (Profile::SM_DIVEANDZOOM * am));
 	MMC.directives.raf.userprofiles[misstype].spit.what =sm;



	int attached;
	attached = Todays_Packages.taskdata.attached.acnum;
	if (attached <= 0)
		attached = -Todays_Packages.taskdata.attached.squadnum;
	MMC.directives.raf.userprofiles[misstype].hurr.numac = attached;
	pt = pk.FindPreferredTarget(PT_HURR_A);
	am =  pk.FindAttackMethod(PT_HURR_A);
 	sm = Profile::SubMethod(pt + Profile::SM_DIVEANDZOOM + (Profile::SM_DIVEANDZOOM * am));
	MMC.directives.raf.userprofiles[misstype].hurr.what = sm;

	Campaign::GlobalRefreshData();

	CDialog::OnOK();
}

#if defined(BOB_LINUX)
#include "BOBSCRMAP.H"
#include "RAFTASKS.H"
#include "RAFTASKF.H"
#include "MAINFRM.H"
#include "TITLEBAR.H"
RAFTaskTop* g_bobRTTop = NULL;
RAFTaskSummary* g_bobRTSum = NULL;
RAFTaskFighter* g_bobRTF[2] = { NULL, NULL };
extern "C" int bob_close_logged_dialog(void* dlgp);
static int bobRTAlive(void) { return g_bobRTTop && TitleBarPtr().LoggedChild(TitleBar::TASK) != NULL && Todays_Packages.hipack >= 0; }
static const char* const g_bobRTKey[2] = { "hurr", "spit" };
static void bobRTRefreshAll(void)
{
	if (g_bobRTSum) g_bobRTSum->OnSelectTab();
	for (int k = 0; k < 2; k++) if (g_bobRTF[k]) g_bobRTF[k]->OnSelectTab();
}
std::string BobTask::rafJson()
{
	if (!bobRTAlive()) return std::string();
	BobScrForm f;
	f.begin("raf", true, bsS(GetDateName((int)MMC.currdate, DATE_LONG)).c_str(), "Task",
	        "The flight's numbers and tactics, as the game's Task window has them; changes count at once. Units lists the squadrons; "
	        "Pick on a unit row chooses another unit from a list.");
	if (RAFTaskSummary* s = g_bobRTSum) {
		f.section(bsS(RESSTRING(SUMMARY)).c_str());
		f.info("Mission", bsS(s->m_IDC_TEMPLATE.GetString()).c_str());
		bsChoiceCtl(f, "type", "Aircraft", &s->m_IDC_RSPINBUT_SPITFIRES, false, s->m_IDC_RSPINBUT_SPITFIRES.GetIndex());
		bsChoiceCtl(f, "size", "Size", &s->m_IDC_RSPINBUT_HURRICANES, true, s->m_IDC_RSPINBUT_HURRICANES.GetIndex());
		f.info("Total", bsS(s->m_IDC_RSTATICTOTAL.GetString()).c_str());
	}
	for (int k = 0; k < 2; k++) if (RAFTaskFighter* p = g_bobRTF[k]) {
		f.section(bsS(k == 0 ? RESSTRING(HURRICANES) : RESSTRING(SPITFIRES)).c_str());
		std::string key = g_bobRTKey[k];
		f.info("Allocated", bsS(p->m_IDC_RSTATICFIGHTERSALLOCATED.GetString()).c_str());
		bsChoiceCtl(f, (key + "_target").c_str(), "Preferred target", &p->m_IDC_RCOMBOPREFERREDTARGET, false, p->m_IDC_RCOMBOPREFERREDTARGET.GetIndex());
		bsChoiceCtl(f, (key + "_method").c_str(), "Attack method", &p->m_IDC_RCOMBOATTACKMETHOD, false, p->m_IDC_RCOMBOATTACKMETHOD.GetIndex());
		CWnd* l = &p->m_IDC_RLISTBOXCTRL1;
		for (int r = 1, n = bsListRows(l); r < n; r++) {
			std::string t = bsListCell(l, r, 1), st = bsListCell(l, r, 2);
			f.info(bsListCell(l, r, 0).c_str(), (t + (t.empty() || st.empty() ? "" : ", ") + st).c_str());
		}
	}
	std::string j = f.end();
	if (!j.empty() && j[j.size() - 1] == '}') j.insert(j.size() - 1, ",\"buttons\":[{\"key\":\"units\"}]");
	return j;
}
std::string BobTask::rafUnitsJson()
{
	if (!bobRTAlive()) return std::string();
	BobScrTbl t;
	t.begin("raf", "Task: units", bsS(GetDateName((int)MMC.currdate, DATE_LONG)).c_str(),
	        "Pick on a row lists the squadrons that can take its place; Next available adds one.", false);
	int n = 0;
	for (int k = 0; k < 2; k++) if (g_bobRTF[k]) { bsListTab(t, bsS(k == 0 ? RESSTRING(HURRICANES) : RESSTRING(SPITFIRES)).c_str(), &g_bobRTF[k]->m_IDC_RLISTBOXCTRL1, k * 1000 + 1); n++; }
	if (!n) return std::string();
	std::string j = t.end();
	std::vector<std::pair<std::string, std::string> > a; a.push_back(std::make_pair("pick", "Pick"));
	bsActions(j, a);
	return j;
}
static void bobRTUnitsClose(void) { bsLog("taskunits: closed by the player", ""); }
static void bobRTUnitsEvent(void) { if (bobRTAlive()) BobTask::rafUnitsEvent(); }
static std::string bobRTUnitsRefresh(void) { return BobTask::rafUnitsJson(); }
void BobTask::rafUnitsEvent()
{
	std::string kind = bob_scr_event_str("kind"), key = bob_scr_event_str("key");
	long id = bob_scr_event_int("id", -1);
	if (kind == "action" && key == "pick" && id >= 1) {
		int k = (int)((id - 1) / 1000), row = (int)((id - 1) % 1000) + 1;
		if (k < 0 || k > 1 || !g_bobRTF[k]) { bsLog("taskunits: pick of a row that is not listed ignored", bsI(id)); return; }
		g_bobRTF[k]->OnSelectRlistboxctrl1(row, 0);
		bsLog("taskunits: pick -> the page's own row click (OnSelectRlistboxctrl1)", std::string(g_bobRTKey[k]) + " row=" + bsI(row)
		      + (TitleBarPtr().LoggedChild(TitleBar::ACUNIT) ? ", the plain unit pick is open" : ""));
		bobRTRefreshAll();
	} else if (kind != "tab") bsLog("taskunits: event ignored", kind);
}
void BobTask::rafEvent()
{
	std::string kind = bob_scr_event_str("kind"), key = bob_scr_event_str("key");
	long v = bob_scr_event_int("value", -1);
	if (kind == "button" && key == "units") {
		std::string j = rafUnitsJson();
		if (!j.empty() && bob_scr_open_live("taskunits", j, bobRTUnitsClose, bobRTUnitsEvent, bobRTUnitsRefresh, bobRTAlive)) bsLog("taskunits: sent", bsI((long)j.size()) + " bytes");
		return;
	}
	if (kind != "set" || v < 0) { bsLog("task: event ignored", kind + " " + key); return; }
	if (key == "type" && g_bobRTSum) g_bobRTSum->OnTextChangedRspinbutSpitfires("", (short)v);
	else if (key == "size" && g_bobRTSum) g_bobRTSum->OnTextChangedRspinbutHurricanes("", (short)v);
	else {
		int k = key.compare(0, 5, "hurr_") == 0 ? 0 : key.compare(0, 5, "spit_") == 0 ? 1 : -1;
		if (k < 0 || !g_bobRTF[k]) { bsLog("task: unknown key ignored", key); return; }
		if (key.substr(5) == "target") g_bobRTF[k]->OnTextChangedRcombopreferredtarget("", (short)v);
		else if (key.substr(5) == "method") g_bobRTF[k]->OnTextChangedRcomboattackmethod("", (short)v);
		else { bsLog("task: unknown key ignored", key); return; }
	}
	bobRTRefreshAll();
	bsLog("task: " + key + " -> " + bsI(v) + " (the control's own handler)", "");
}
void BobTask::rafClose()
{
	bsLog("task: Close -> the window's tick (RAFTaskTop::OnOK), then it closes", "");
	if (!bobRTAlive()) return;
	RAFTaskTop* t = g_bobRTTop;
	t->OnOK();
	if (TitleBarPtr().LoggedChild(TitleBar::TASK)) bob_close_logged_dialog((void*)t);
	g_bobRTTop = NULL;
}
static void bobRTClose(void) { BobTask::rafClose(); }
static void bobRTEvent(void) { if (bobRTAlive()) BobTask::rafEvent(); }
static std::string bobRTRefresh(void) { return BobTask::rafJson(); }
extern "C" void bob_scr_raftask_reset(void) { g_bobRTTop = NULL; g_bobRTSum = NULL; g_bobRTF[0] = g_bobRTF[1] = NULL; }
extern "C" void bob_scr_raftask_open(void)
{
	if (!bob_scr_wanted() || !bobRTAlive() || !bob_scr_listed("task")) return;
	bobRTRefreshAll();
	std::string j = BobTask::rafJson();
	if (j.empty()) return;
	if (bob_scr_open_live("task", j, bobRTClose, bobRTEvent, bobRTRefresh, bobRTAlive))
		bsLog("task: sent (RAF)", std::string("summary ") + (g_bobRTSum ? "yes" : "no") + ", Hurricanes " + (g_bobRTF[0] ? "yes" : "no") + ", Spitfires "
		      + (g_bobRTF[1] ? "yes" : "no") + ", " + bsI((long)j.size()) + " bytes");
}
#endif

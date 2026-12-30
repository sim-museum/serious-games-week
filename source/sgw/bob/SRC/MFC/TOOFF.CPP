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
#include "../H/TOOFF.H"

#ifdef _DEBUG
#ifndef THIS_FILE_DEFINED
#undef THIS_FILE
static char THIS_FILE[] = __FILE__;
#endif
#endif

RDialog*	TakeOverOffered::Make(int packf, int sqf, int latest)
{
	return
		MakeTopDialog(::Place(POSN_CENTRE,POSN_CENTRE),
			DialBox(FIL_D_BLANK,new TakeOverOffered(packf,sqf, latest))
			);
}
TakeOverOffered::TakeOverOffered(int packf, int sqf, int latest,CWnd* pParent )
	: RowanDialog(TakeOverOffered::IDD, pParent)
{
	 packnum = packf;
	 sqnum = sqf;
	latestmsg = latest;
}


extern TakeOverOffered* g_bobTakeOver;
void TakeOverOffered::DoDataExchange(CDataExchange* pDX)
{
	CDialog::DoDataExchange(pDX);
	DDX_Control(pDX, IDC_RSTATICTAKEOVEROFFERED, m_IDC_RSTATICTAKEOVEROFFERED);
	DDX_Control(pDX, IDC_PAUSE, m_IDC_PAUSE);
	DDX_Control(pDX, IDC_NORMALTIME, m_IDC_NORMALTIME);
	DDX_Control(pDX, IDC_CANCEL, m_IDC_CANCEL);
}


BEGIN_MESSAGE_MAP(TakeOverOffered, CDialog)
	ON_WM_DESTROY()
	ON_WM_TIMER()

END_MESSAGE_MAP()

#if defined(BOB_LINUX)
static void bob_takeover_trace(const char* when, int packnum, int sqnum)
{
	fprintf(stderr, "[takeover] %s: offer pack=%d sq=%d | hipack=%d hisquad=%d localplayer=%d currtime=%d\n", when, packnum, sqnum,
		(int)Todays_Packages.hipack, (int)Todays_Packages.hisquad, (int)Todays_Packages.localplayer, (int)MMC.currtime);
	int ps[2] = { packnum, (int)Todays_Packages.hipack };
	for (int k = 0; k < 2; k++) {
		int p = ps[k];
		if (p < 0 || p >= Profile::MAX_PACKS || (k == 1 && p == packnum)) continue;
		Profile& pk = Todays_Packages.pack[p];
		fprintf(stderr, "[takeover]   pack %d: method=%d packstatus=%d squads=%d\n", p, (int)pk.attackmethod, (int)pk.packagestatus, (int)(ULong)pk.squadlist);
		for (int q = 0, m = pk.squadlist; q < m && q < 12; q++)
			fprintf(stderr, "[takeover]     sq %d: squadnum=%d status=%d numacleft=%d takeoff=%d\n", q, (int)pk[q].squadnum, (int)pk[q].status, (int)pk[q].numacleft, (int)pk[q].takeofftime);
	}
	fflush(stderr);
}
static bool bobTakeStaleOld() { static int s = -1; if (s < 0) s = getenv("BOB_TAKEOVER_STALE_OLD") ? 1 : 0; return s != 0; }
static int bob_takeover_flyable(int p)
{
	if (p < 0 || p >= Profile::MAX_PACKS) return 0;
	Profile& pk = Todays_Packages.pack[p];
	if (pk.packagestatus == Profile::PS_SPARE) return 0;
	int n = 0;
	for (int q = 0, m = pk.squadlist; q < m; q++)
		if (pk[q].status > Profile::PS_ACTIVE_MIN && pk[q].status < Profile::PS_REFUELLING)
			n++;
	return n;
}
bool TakeOverOffered::BobStale(const char* where)
{
	if (bobTakeStaleOld()) return false;
	if (MainToolBar().LoggedChild(CMainToolbar::TAKEOVEROFFERED) != InDialAncestor())
	{
		KillTimer(maptimer);
		if (g_bobTakeOver == this) g_bobTakeOver = NULL;
		if (getenv("BOB_TRACE_TAKEOVER")) { fprintf(stderr, "[takeover] %s: offer pack=%d sq=%d was closed -> timer stopped\n", where, packnum, sqnum); fflush(stderr); }
		return true;
	}
	if (!bob_takeover_flyable(packnum))
	{
		fprintf(stderr, "[takeover] %s: offer pack=%d sq=%d has nothing left to fly (no squadron of the package is between take-off and landing; packstatus=%d currtime=%d) -> offer closed\n",
			where, packnum, sqnum, packnum >= 0 && packnum < Profile::MAX_PACKS ? (int)Todays_Packages.pack[packnum].packagestatus : -1, (int)MMC.currtime);
		fflush(stderr);
		KillTimer(maptimer);
		if (g_bobTakeOver == this) g_bobTakeOver = NULL;
		OnCancel();
		return true;
	}
	return false;
}
#endif
BOOL TakeOverOffered::OnInitDialog() 
{
	CDialog::OnInitDialog();
	
	
	CRStatic*   s;

 	maptimer=SetTimer(DPlay::TIMER_MAP,1000,NULL);
	countdown=60;
	g_bobTakeOver=this;
	s=GETDLGITEM(IDC_RSTATICTAKEOVEROFFERED);
	s->SetString(Node_Data.intel.MessageBodyToText(latestmsg));
#if defined(BOB_LINUX)
	if (getenv("BOB_TRACE_TAKEOVER")) bob_takeover_trace("offered", packnum, sqnum);
#endif
	
	return TRUE;
}

BEGIN_EVENTSINK_MAP(TakeOverOffered, CDialog)
	ON_EVENT(TakeOverOffered, IDC_PAUSE, 1 , OnClickedPause, VTS_NONE)
	ON_EVENT(TakeOverOffered, IDC_NORMALTIME, 1 , OnClickedNormaltime, VTS_NONE)
	ON_EVENT(TakeOverOffered, IDC_FLY, 1 , OnClickedFly, VTS_NONE)
	ON_EVENT(TakeOverOffered, IDC_CANCEL, 1 , OnClickedCancel, VTS_NONE)
END_EVENTSINK_MAP()

void TakeOverOffered::OnClickedPause() 
{
#ifndef	BOB_DEMO_VER

	TitleBarPtr().ClickPause();	
	CRButton* b;

	b = GETDLGITEM(IDC_PAUSE);
	b->SetPressed(FALSE);

#endif
}

void TakeOverOffered::OnClickedNormaltime() 
{
#ifndef	BOB_DEMO_VER

	TitleBarPtr().ClickPlay();

	CRButton* b;

	b = GETDLGITEM(IDC_NORMALTIME);
	b->SetPressed(FALSE);
#endif	
}



void TakeOverOffered::OnClickedFly() 
{
	OnOK();
}
void TakeOverOffered::OnOK() 
{
#ifndef	BOB_DEMO_VER

#if defined(BOB_LINUX)
	if (getenv("BOB_TRACE_TAKEOVER")) bob_takeover_trace("accept (before Frag)", packnum, sqnum);
	if (BobStale("accept")) return;
#endif
	RDialog::m_pView->SetHiLightInfo(packnum,sqnum, UID_Null);
	MainToolBar().OnClickedFrag2();
#if defined(BOB_LINUX)
	if (getenv("BOB_TRACE_TAKEOVER")) bob_takeover_trace("accept (after Frag)", packnum, sqnum);
#endif
#endif
}

void TakeOverOffered::OnClickedCancel() 
{
	OnCancel();	
}

TakeOverOffered* g_bobTakeOver = NULL;
static bool bobTakeScaffold() { static int s = -1; if (s < 0) s = getenv("BOB_MAP_TIMER") && !getenv("BOB_MAPTICK_WALL") ? 1 : 0; return s != 0; }
extern "C" void bob_takeover_map_tick(void) { if (g_bobTakeOver && bobTakeScaffold()) g_bobTakeOver->BobMapTick(); }
void TakeOverOffered::BobMapTick()
{
	if (BobStale("map tick")) return;
	if (getenv("BOB_TEST_TAKEOVER_HOLD")) {
		const char* tafter = getenv("BOB_TEST_TAKEOVER_AFTER");
		if (tafter && (int)MMC.currtime < atoi(tafter)) return;
	}
	if (const char* ta = getenv("BOB_TEST_TAKEOVER_ACCEPT")) {
		static int ticks = 0;
		const char* tafter = getenv("BOB_TEST_TAKEOVER_AFTER");
		if (!tafter || (int)MMC.currtime >= atoi(tafter))
		if (++ticks >= atoi(ta)) { ticks = 0; fprintf(stderr, "[takeover] test: accepting the offer (pack=%d sq=%d)\n", packnum, sqnum); fflush(stderr); OnClickedFly(); return; }
	}
	if (MMC.accelrates[MMC.ACCEL_DIALOGSPEED]<MMC.curraccelrate)
		countdown-=MMC.accelrates[MMC.ACCEL_DIALOGSPEED];
	else
		countdown-=MMC.curraccelrate;
	if (countdown<=0)
	{
		if (getenv("BOB_TRACE_TAKEOVER")) { static int n = 0; if (n++ < 6) { fprintf(stderr, "[takeover] countdown ran out (pack=%d sq=%d) -> OnCancel; logged=%p this=%p top=%p\n", packnum, sqnum,
			(void*)MainToolBar().LoggedChild(CMainToolbar::TAKEOVEROFFERED), (void*)this, (void*)InDialAncestor()); fflush(stderr); } }
		OnCancel();
		if (getenv("BOB_TRACE_TAKEOVER")) { static int n = 0; if (n++ < 6) { fprintf(stderr, "[takeover]   after OnCancel: logged=%p\n", (void*)MainToolBar().LoggedChild(CMainToolbar::TAKEOVEROFFERED)); fflush(stderr); } }
	}
	else
		GETDLGITEM(IDC_CANCEL)->SetString(CSprintf("%s: %i",(LPCTSTR)RESSTRING(CANCEL),countdown));
}

void TakeOverOffered::OnTimer(UINT nIDEvent)
{
	CDialog::OnTimer(nIDEvent);
#if defined(BOB_LINUX)
	if (BobStale("timer")) return;
	if (bobTakeScaffold())
		return;
	if (RDialog::m_pView && RDialog::m_pView->m_currentpage != 0 && !getenv("BOB_MP2_OFFERRUNS"))
		return;
#endif
	if (MMC.accelrates[MMC.ACCEL_DIALOGSPEED]<MMC.curraccelrate)
		countdown-=MMC.accelrates[MMC.ACCEL_DIALOGSPEED];
	else
		countdown-=MMC.curraccelrate;
	if (countdown<=0)
		OnCancel();
	else
		GETDLGITEM(IDC_CANCEL)->SetString(CSprintf("%s: %i",(LPCTSTR)RESSTRING(CANCEL),countdown));

}

void TakeOverOffered::OnDestroy() 
{
	if (g_bobTakeOver==this) g_bobTakeOver=NULL;
	KillTimer(maptimer);
	CDialog::OnDestroy();
	
}

#if defined(BOB_LINUX)
#include "BOBSCRMAP.H"
static int bobToAlive(void) { return g_bobTakeOver != NULL && MainToolBar().LoggedChild(CMainToolbar::TAKEOVEROFFERED) != NULL; }
static std::string bobToJson(void)
{
	if (!bobToAlive()) return std::string();
	TakeOverOffered* t = g_bobTakeOver;
	bool lw = RFullPanelDial::gameside == RFullPanelDial::SIDE_LW;
	BobScrForm f;
	f.begin(lw ? "lw" : "raf", true, bsS(GetDateName((int)MMC.currdate, DATE_LONG)).c_str(), "Take over?",
	        "Fly takes the flight over (the frag, then the briefing). Close declines; so does the offer itself when the time runs out.");
	f.section("Offer");
	f.info("Message", bsS(Node_Data.intel.MessageBodyToText(t->latestmsg)).c_str());
	f.info("Time left", bsI(t->countdown > 0 ? t->countdown : 0).c_str());
	std::string j = f.end();
	if (!j.empty() && j[j.size() - 1] == '}') j.insert(j.size() - 1, ",\"buttons\":[{\"key\":\"pause\"},{\"key\":\"play\"},{\"key\":\"flyit\"}]");
	return j;
}
void TakeOverOffered::BobScrButton(const char* key)
{
	std::string k = key;
	if (k == "pause") OnClickedPause();
	else if (k == "play") OnClickedNormaltime();
	else if (k == "flyit") OnClickedFly();
	else if (k == "decline") OnClickedCancel();
	else { bsLog("takeover: unknown button ignored", k); return; }
	bsLog("takeover: button " + k + " -> the dialog's own handler", "pack=" + bsI(packnum) + " sq=" + bsI(sqnum));
}
static void bobToEvent(void)
{
	if (!bobToAlive()) return;
	if (bob_scr_event_str("kind") != "button") { bsLog("takeover: unknown event ignored", bob_scr_event_str("kind")); return; }
	g_bobTakeOver->BobScrButton(bob_scr_event_str("key").c_str());
}
static void bobToClose(void)
{
	bsLog("takeover: closed by the player -> the dialog's Cancel (declined)", "");
	if (bobToAlive()) g_bobTakeOver->BobScrButton("decline");
}
extern "C" int bob_camp_simple(void);
static int g_bobToAsked = 0;
void bob_scr_takeover_open(void);
extern "C" int bob_takeover_pending(char* text, int n)
{
	if (!bobToAlive()) return 0;
	if (text && n > 0) {
		std::string m = bsS(Node_Data.intel.MessageBodyToText(g_bobTakeOver->latestmsg));
		for (size_t i = 0; i < m.size(); i++) if (m[i] == '\n' || m[i] == '\r') m[i] = ' ';
		snprintf(text, n, "%s %d s left.", m.c_str(), g_bobTakeOver->countdown > 0 ? (int)g_bobTakeOver->countdown : 0);
	}
	return 1;
}
extern "C" int bob_takeover_fly(void)
{
	if (!bobToAlive()) return 0;
	g_bobTakeOver->BobScrButton("flyit");
	return 1;
}
extern "C" int bob_takeover_panel(void)
{
	if (!bobToAlive()) return 0;
	if (!strcmp(bob_scr_open_name(), "takeover")) return 1;
	g_bobToAsked = 1;
	bob_scr_withdraw_named("strip");
	bob_scr_takeover_open();
	return 1;
}
void bob_scr_takeover_open(void)
{
	if (!bob_scr_wanted() || !RDialog::m_pView || RDialog::m_pView->m_currentpage != 0 || !bob_scr_listed("takeover")) return;
	if (bob_camp_simple() && !g_bobToAsked) {
		static int said = 0;
		if (said++ < 3) bsLog("takeover: the simple view shows the offer on the map's bar (O opens its window)", "");
		if (MMC.curracceltype == MMC.ACCEL_NORMAL && MMC.curraccelrate > 1 && !getenv("BOB_CAMP_OFFER_KEEPSPEED")) {
			fprintf(stderr, "[campui] offer: a flight is offered; the clock goes from %dx to 1x so it can be flown\n", (int)MMC.curraccelrate);
			fflush(stderr);
			TitleBarPtr().BobStripButton("x1");
		}
		return;
	}
	g_bobToAsked = 0;
	std::string j = bobToJson();
	if (j.empty()) return;
	if (bob_scr_open_live("takeover", j, bobToClose, bobToEvent, bobToJson, bobToAlive)) bsLog("takeover: sent", bsI((long)j.size()) + " bytes");
}

static int g_bobFlUid = 0;
static int g_bobFlGone = 0;
static bool bob_fl_entry(int uid, int& pack, int& sq)
{
	if (uid < SagBAND || uid >= SagBANDEND || !Persons2::ConvertPtrUID(UniqueID(uid))) return false;
	pack = -1; sq = -1;
	if (!Todays_Packages.GetACSquadEntry((UniqueID)uid, pack, sq)) return false;
	return pack >= 0 && pack < Profile::MAX_PACKS && sq >= 0 && sq < (int)Todays_Packages.pack[pack].squadlist;
}
static bool bob_fl_lw(int pack) { return Todays_Packages.pack[pack].attackmethod >= Profile::AM_LWPACKS; }
static bool bob_fl_mine(int pack) { return (Todays_Packages.localplayer == NAT_RAF) != bob_fl_lw(pack); }
static std::string bob_fl_why_not(int pack, int sq)
{
	Profile& pk = Todays_Packages.pack[pack];
	const bool rafplayer = Todays_Packages.localplayer == NAT_RAF;
	if (!bob_fl_mine(pack))
		return rafplayer ? "This is a Luftwaffe raid.\nYou fly RAF flights only.\nClick an RAF flight instead."
		                 : "This is an RAF flight.\nYou fly Luftwaffe raids only.\nClick one of your raids instead.";
	if (!RDialog::m_pView || RDialog::m_pView->m_currentpage != 0) return "Flights are chosen on the map.";
	const int ps = (int)pk.packagestatus, st = (int)pk[sq].status;
	if (ps <= Profile::PS_ACTIVE_MIN || st <= Profile::PS_ACTIVE_MIN)
		return "It has not taken off yet.\nYou can fly it from take-off\nuntil it lands.";
	if (ps > Profile::PS_LANDING || st >= Profile::PS_REFUELLING)
		return "It has landed.\nYou can fly a flight from take-off\nuntil it lands.";
	return std::string();
}
static std::string bob_fl_one_line(std::string s) { for (size_t i = 0; i < s.size(); i++) if (s[i] == '\n') s[i] = ' '; return s; }
static const char* bob_fl_list(int pack)
{
	if (Todays_Packages.localplayer == NAT_RAF) return bob_fl_lw(pack) ? "hostlist" : "msnfolder";
	return bob_fl_lw(pack) ? "msnfolder" : "";
}
static int bobFlAlive(void)
{
	int p, s;
	return !g_bobFlGone && RDialog::m_pView && RDialog::m_pView->m_currentpage == 0 && bob_fl_entry(g_bobFlUid, p, s);
}
static std::string bobFlJson(void)
{
	int pack, sq;
	if (!bob_fl_entry(g_bobFlUid, pack, sq)) return std::string();
	Profile& pk = Todays_Packages.pack[pack];
	const bool lw = bob_fl_lw(pack), mine = bob_fl_mine(pack);
	info_airgrpPtr ag = Persons2::ConvertPtrUID(UniqueID(g_bobFlUid));
	const int rl = pk.GetRaidIndFromSquadEntry(sq);
	std::string raid = (rl >= 0) ? bsS(CSprintf(Todays_Packages.RaidFormatString(pack, rl), pk.raidnumentries[rl].raidnum)) : std::string();
	Squadron* unit = Node_Data[(SquadNum)pk[sq].squadnum];
	const std::string why = bob_fl_why_not(pack, sq);
	BobScrForm f;
	f.begin(Todays_Packages.localplayer == NAT_RAF ? "raf" : "lw", true, bsS(GetDateName((int)MMC.currdate, DATE_LONG)).c_str(),
	        (std::string(lw ? "Raid " : "Flight ") + raid).c_str(),
	        why.empty() ? "Fly in this flight takes it over; the briefing follows." : "You cannot fly in this one: see why below.");
	f.section(lw ? "Raid" : "Flight");
	f.info("Side", lw ? "Luftwaffe" : "RAF");
	if (mine && unit) f.info("Unit", bsS(unit->FullName()).c_str());
	if (unit) f.info("Aircraft", bsS(RESLIST(MK_SPIT_A, unit->AcType())).c_str());
	f.info("Number", (bsI((long)pk[sq].numacleft) + " of " + bsI((long)pk[sq].numacoriginal)).c_str());
	if (rl >= 0) {
		int tot = 0;
		for (int i = pk.raidnumentries[rl].squadliststart, e = pk.RaidNumEntriesMaxSq(rl); i <= e && i < (int)pk.squadlist; i++) tot += pk[i].numacleft;
		if (tot != (int)pk[sq].numacleft) f.info(lw ? "Raid size" : "Flight size", bsI(tot).c_str());
	}
	if (ag) {
		int alt = mine ? (int)ag->World.Y : (int)ag->knownposition.Y;
		if (alt < 0) alt = 0;
		alt = alt * 10 / Save_Data.alt.mediummm;
		alt = 100 * ((alt + 50) / 100);
		f.info("Height", bsS(CSprintf("%i %s", alt, (LPCTSTR)LoadResString(Save_Data.alt.mediumabbr))).c_str());
		int h = (mine && ag->attitude.complex) ? (int)ag->attitude[1].Evaluate() : (int)ag->knownhdg;
		int deg = (int)((((unsigned)h & 0xFFFFu) * 360u + 32768u) / 65536u) % 360;
		f.info("Heading", (bsI(deg) + " degrees").c_str());
	}
	f.info("Task", bsS(LoadResString(IDS_L_AM_PATROL + pk[sq].method)).c_str());
	{
		UniqueID t = pk.packagetarget[0].currentid;
		UniqueID t1 = pk.packagetarget[1];
		if (!lw && Persons2::getbandfromUID(t1) == SagBAND) t = t1;
		f.info("Target", t ? bsS(GetTargName(t)).c_str() : "None");
	}
	f.info("Status", bsS(RESLIST(PS_SPARE, pk[sq].status)).c_str());
	f.section("Can you fly in it?");
	f.info("Fly in it", why.empty() ? "Yes" : "No");
	if (why.empty()) f.info("Fly in this flight takes it over.", "");
	for (size_t a = 0; a < why.size(); ) {
		size_t e = why.find('\n', a); if (e == std::string::npos) e = why.size();
		f.info(why.substr(a, e - a).c_str(), "");
		a = e + 1;
	}
	std::string j = f.end();
	std::string b;
	if (why.empty()) b += "{\"key\":\"flyflight\"}";
	if (*bob_fl_list(pack)) b += std::string(b.empty() ? "" : ",") + "{\"key\":\"" + bob_fl_list(pack) + "\"}";
	if (!b.empty() && !j.empty() && j[j.size() - 1] == '}') j.insert(j.size() - 1, ",\"buttons\":[" + b + "]");
	return j;
}
static void bobFlEvent(void)
{
	if (bob_scr_event_str("kind") != "button") { bsLog("flight: unknown event ignored", bob_scr_event_str("kind")); return; }
	const std::string k = bob_scr_event_str("key");
	int pack, sq;
	if (!bob_fl_entry(g_bobFlUid, pack, sq)) { bsLog("flight: the flight is gone; " + k + " ignored", ""); return; }
	if (k == "flyflight") {
		const std::string why = bob_fl_why_not(pack, sq);
		if (!why.empty()) { bsLog("flight: Fly in this flight refused:", bob_fl_one_line(why)); return; }
		bsLog("flight: Fly in this flight -> SetHiLightInfo + OnClickedFrag2 (TakeOverOffered::OnOK's calls)",
		      "uid=" + bsI(g_bobFlUid) + " pack=" + bsI(pack) + " sq=" + bsI(sq) + " squadnum=" + bsI((long)Todays_Packages.pack[pack][sq].squadnum));
		g_bobFlGone = 1;
		RDialog::m_pView->SetHiLightInfo(pack, sq, UID_Null);
		MainToolBar().OnClickedFrag2();
	} else if (k == "msnfolder" || k == "hostlist") {
		if (k != bob_fl_list(pack)) { bsLog("flight: " + k + " is not this marker's list; ignored", ""); return; }
		g_bobFlGone = 1;
		RDialog::m_pView->SetHiLightInfo(pack, sq, UID_Null);
		const int slot = k == "msnfolder" ? CMainToolbar::MISSIONFOLDER : CMainToolbar::HOSTILESLIST;
		if (MainToolBar().LoggedChild(slot)) bsLog("flight: " + k + " is open already (its screen comes back when this one ends)", "");
		else if (k == "msnfolder") MainToolBar().OnClickedMissionfolder();
		else MainToolBar().OnClickedHostileslist();
		bsLog("flight: button " + k + " -> the toolbar's own handler", "pack=" + bsI(pack));
	} else bsLog("flight: unknown button ignored", k);
}
static void bobFlClose(void) { bsLog("flight: closed by the player", "uid=" + bsI(g_bobFlUid)); g_bobFlUid = 0; }
extern "C" int bob_flight_panel(int uid)
{
	if (!bob_scr_wanted() || !bob_scr_listed("flight") || !RDialog::m_pView || RDialog::m_pView->m_currentpage != 0) return 0;
	int pack, sq;
	if (!bob_fl_entry(uid, pack, sq)) return 0;
	const std::string why = bob_fl_why_not(pack, sq);
	if (!strcmp(bob_scr_open_name(), "flight") && bobFlAlive()) {
		g_bobFlUid = uid;
		bsLog("flight: the open panel shows uid " + bsI(uid), why.empty() ? "(may fly)" : "(may not fly: " + bob_fl_one_line(why) + ")");
		return 1;
	}
	const int olduid = g_bobFlUid, oldgone = g_bobFlGone;
	g_bobFlUid = uid; g_bobFlGone = 0;
	std::string j = bobFlJson();
	if (j.empty() || !bob_scr_open_live("flight", j, bobFlClose, bobFlEvent, bobFlJson, bobFlAlive)) {
		g_bobFlUid = olduid; g_bobFlGone = oldgone;
		bsLog("flight: not shown (the screens are busy); the game's own click", "uid=" + bsI(uid));
		return 0;
	}
	bsLog("flight: sent", "uid=" + bsI(uid) + " pack=" + bsI(pack) + " sq=" + bsI(sq) + " " + bsI((long)j.size()) + " bytes "
	      + (why.empty() ? "(may fly)" : "(may not fly: " + bob_fl_one_line(why) + ")"));
	return 1;
}
#endif

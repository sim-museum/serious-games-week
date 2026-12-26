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
#include "MFTOP.H"

#ifdef _DEBUG
#ifndef THIS_FILE_DEFINED
#undef THIS_FILE
static char THIS_FILE[] = __FILE__;
#endif
#endif

RDialog*	MapFiltersTop::Make()
{
	CString	tabtitle[3];
#ifndef	NDEBUG

	tabtitle[0] = RESSTRING(TARGETS); 
	tabtitle[1] = "Debug LW"; 
	tabtitle[2] = "Debug RAF"; 
	return
		MakeTopDialog(::Place(POSN_CENTRE,POSN_CENTRE),
				DialList(DialBox(FIL_NULL,new MapFiltersTop,Edges(EDGE::ALIGN_MIN,EDGE::ALIGN_MIN,EDGE::ALIGN_MAX + EDGE::OCCLUDE_INSIDE,EDGE::ALIGN_MAX + EDGE::OCCLUDE_INSIDE)),
					HTabBox(FIL_NULL,IdList(tabtitle[0],tabtitle[1],tabtitle[2]),Edges(EDGE::ALIGN_MIN,EDGE::ALIGN_MIN,EDGE::ALIGN_MAX,EDGE::ALIGN_MAX), 
						DialBox(FIL_D_BLANKNOHEADER,new MapFiltersTarget),
						DialBox(FIL_D_BLANKNOHEADER,new MapFiltersRaidsLW),
							DialBox(FIL_D_BLANKNOHEADER,new MapFiltersRaids)

										)	)	);


#else
	if (RFullPanelDial::gameside == RFullPanelDial::SIDE_LW)
	{

		tabtitle[0] = RESSTRING(TARGETS); 
		tabtitle[1] = RESSTRING(AIRCRAFT); 
		return
			MakeTopDialog(::Place(POSN_CENTRE,POSN_CENTRE),
					DialList(DialBox(FIL_NULL,new MapFiltersTop,Edges(EDGE::ALIGN_MIN,EDGE::ALIGN_MIN,EDGE::ALIGN_MAX + EDGE::OCCLUDE_INSIDE,EDGE::ALIGN_MAX + EDGE::OCCLUDE_INSIDE)),
						HTabBox(FIL_NULL,IdList(tabtitle[0],tabtitle[1]),Edges(EDGE::ALIGN_MIN,EDGE::ALIGN_MIN,EDGE::ALIGN_MAX,EDGE::ALIGN_MAX), 
							DialBox(FIL_D_BLANKNOHEADER,new MapFiltersTarget),
							DialBox(FIL_D_BLANKNOHEADER,new MapFiltersRaidsLW)

										)	)	);

	}else
	{
		tabtitle[0] = RESSTRING(ASSETS); 
		tabtitle[1] = RESSTRING(AIRCRAFT); 
		return
			MakeTopDialog(::Place(POSN_CENTRE,POSN_CENTRE),
					DialList(DialBox(FIL_NULL,new MapFiltersTop,Edges(EDGE::ALIGN_MIN,EDGE::ALIGN_MIN,EDGE::ALIGN_MAX + EDGE::OCCLUDE_INSIDE,EDGE::ALIGN_MAX + EDGE::OCCLUDE_INSIDE)),
						HTabBox(FIL_NULL,IdList(tabtitle[0],tabtitle[1]),Edges(EDGE::ALIGN_MIN,EDGE::ALIGN_MIN,EDGE::ALIGN_MAX,EDGE::ALIGN_MAX), 
							DialBox(FIL_D_BLANKNOHEADER,new MapFiltersTarget),
							DialBox(FIL_D_BLANKNOHEADER,new MapFiltersRaids)

										)	)	);


	}
#endif

}


MapFiltersTop::MapFiltersTop(CWnd* pParent )
	: RowanDialog(MapFiltersTop::IDD, pParent)
{
}


void MapFiltersTop::DoDataExchange(CDataExchange* pDX)
{
	CDialog::DoDataExchange(pDX);
}


BEGIN_MESSAGE_MAP(MapFiltersTop, CDialog)
END_MESSAGE_MAP()

#if defined(BOB_LINUX)
void BobScrMapFilterOpen(void);
#endif
BOOL MapFiltersTop::OnInitDialog()
{
	CDialog::OnInitDialog();
#if defined(BOB_LINUX)
	BobScrMapFilterOpen();
#endif
	return TRUE;
}
#if defined(BOB_LINUX)
#include "BOBSCRMAP.H"
extern MapFiltersTarget* g_bobMapFiltersTarget;
extern MapFiltersRaids* g_bobMapFiltersRaids;
extern MapFiltersRaidsLW* g_bobMapFiltersRaidsLW;
struct BobMF { const char* key; const char* label; int side;  int kind;  MapFilters bits[5]; int n; };
#define MF1(k, l, s, b) { k, l, s, 0, { b }, 1 }
static const BobMF kBobMF[] = {
	{ "operational", "Operational items", 0, 2, { FILT_OPERATIONALITEMS }, 1 },
	{ "damaged", "Damaged items", 0, 2, { FILT_DAMAGEDITEMS }, 1 },
	{ "destroyed", "Destroyed items", 0, 2, { FILT_DESTROYEDITEMS }, 1 },
	{ "convoys", "Convoys", 0, 0, { FILT_CONVOYS }, 1 },
	{ "airfields", "Airfields (all)", 0, 1, { FILT_AF_FIGHTER, FILT_AF_BOMBER, FILT_AF_COASTAL }, 3 },
	MF1("af_fighter", "Fighter Command", 0, FILT_AF_FIGHTER), MF1("af_bomber", "Bomber Command", 0, FILT_AF_BOMBER),
	MF1("af_coastal", "Coastal Command", 0, FILT_AF_COASTAL),
	{ "defences", "Defences (all)", 0, 1, { FILT_FLAKZONES, FILT_BALLOONZONES }, 2 },
	MF1("flak", "Flak zones", 0, FILT_FLAKZONES), MF1("balloons", "Balloon zones", 0, FILT_BALLOONZONES),
	{ "rdf", "RDF sites (all)", 0, 1, { FILT_CH, FILT_CHL }, 2 },
	MF1("ch", "Chain Home (CH)", 0, FILT_CH), MF1("chl", "Chain Home Low (CHL)", 0, FILT_CHL),
	{ "docks", "Docks (all)", 0, 1, { FILT_DOCK_NAVAL, FILT_DOCK_CIV }, 2 },
	MF1("dock_civ", "Civilian docks", 0, FILT_DOCK_CIV), MF1("dock_naval", "Naval bases", 0, FILT_DOCK_NAVAL),
	{ "factories", "Factories (all)", 0, 1, { FILT_FACTORYFIGHTER, FILT_FACTORYBOMBER, FILT_FACTORYOTHER, FILT_OIL, FILT_POWER }, 5 },
	MF1("f_fighter", "Fighter factories", 0, FILT_FACTORYFIGHTER), MF1("f_bomber", "Bomber factories", 0, FILT_FACTORYBOMBER),
	MF1("f_other", "Other support factories", 0, FILT_FACTORYOTHER), MF1("oil", "Oil refineries", 0, FILT_OIL), MF1("power", "Power stations", 0, FILT_POWER),
	{ "navpoints", "Navigation points (all)", 0, 1, { FILT_CITY, FILT_TOWN, FILT_VILLAGES, FILT_LIGHTHOUSES }, 4 },
	MF1("city", "Cities", 0, FILT_CITY), MF1("town", "Towns", 0, FILT_TOWN), MF1("villages", "Villages", 0, FILT_VILLAGES),
	MF1("lighthouses", "Others (lighthouses)", 0, FILT_LIGHTHOUSES),
	{ "raf_routes", "Route lines (all)", 1, 1, { FILT_RAFINTERCEPTS, FILT_RAFPATROLS, FILT_LWARROWS }, 3 },
	MF1("lwarrows", "Luftwaffe raids", 1, FILT_LWARROWS), MF1("rafintercepts", "RAF interceptions", 1, FILT_RAFINTERCEPTS),
	MF1("rafpatrols", "RAF patrols", 1, FILT_RAFPATROLS),
	{ "lw_routes", "Route lines (all)", 2, 1, { FILT_RECONN, FILT_BOMBERS, FILT_LWTARGETLINES }, 3 },
	MF1("sweeps", "Fighter sweeps", 2, FILT_RECONN), MF1("bombers", "Bombers", 2, FILT_BOMBERS), MF1("targetlines", "Target lines", 2, FILT_LWTARGETLINES),
};
static const int kBobMFn = sizeof(kBobMF) / sizeof(kBobMF[0]);
static int g_bobMFOpen = 0;
static bool bobMFOn(const BobMF& m) { for (int i = 0; i < m.n; i++) if (!Save_Data.mapfilters[m.bits[i]]) return false; return true; }
static std::string bobMFJson(void)
{
	bool lw = RFullPanelDial::gameside == RFullPanelDial::SIDE_LW;
	BobScrForm f;
	f.begin(lw ? "lw" : "raf", true, bsS(GetDateName((int)MMC.currdate, DATE_LONG)).c_str(), "Map Filter",
	        "Only display what is ticked. Each change shows on the map at once.");
	const char* sec[6] = { "Only display", "Airfields and defences", "RDF, docks and factories", "Navigation points", "Aircraft", NULL };
	int at[6] = { 0, 4, 11, 23, 28, kBobMFn };
	for (int s = 0; s < 5; s++) {
		if (s == 0) f.section(bsS(lw ? RESSTRING(TARGETS) : RESSTRING(ASSETS)).c_str());
		else if (s == 4) f.section(bsS(RESSTRING(AIRCRAFT)).c_str());
		else f.section(sec[s]);
		for (int i = at[s]; i < at[s + 1]; i++) {
			if (kBobMF[i].side == 1 && lw) continue;
			if (kBobMF[i].side == 2 && !lw) continue;
			f.flag(kBobMF[i].key, kBobMF[i].label, bobMFOn(kBobMF[i]));
		}
		if (s == 4) {
			std::string o[5] = { bsS(RESSTRING(AUTHENTICPLOTS)), bsS(RESSTRING(ICONSREP)), bsS(RESSTRING(ONEPLOTPERGESCHWADER)), bsS(RESSTRING(ONEPLOTPERGRUPPE)), bsS(RESSTRING(ONEPLOTPERSTAFFEL)) };
			const char* p[5] = { o[0].c_str(), o[1].c_str(), o[2].c_str(), o[3].c_str(), o[4].c_str() };
			f.choice("plots", "Raid plots", (int)Save_Data.lwplots, p, 5);
		}
	}
	return f.end();
}
static int bobMFAlive(void) { return g_bobMFOpen && MiscToolBar().LoggedChild(CMiscToolbar::MAPFILTERS) != NULL; }
static void bobMFClose(void)
{
	bsLog("mapfilter: closed by the player -> the toolbar's own close", "");
	g_bobMFOpen = 0;
	if (MiscToolBar().LoggedChild(CMiscToolbar::MAPFILTERS)) MiscToolBar().CloseLoggedChild(CMiscToolbar::MAPFILTERS);
}
static void bobMFEvent(void)
{
	std::string kind = bob_scr_event_str("kind");
	if (kind != "set") { bsLog("mapfilter: unknown event ignored", kind); return; }
	std::string key = bob_scr_event_str("key");
	long v = bob_scr_event_int("value", -1);
	if (key == "plots") {
		if (v < 0 || v > 4) return;
		Save_Data.lwplots = (PlotLevels)v;
	} else {
		int i = 0; while (i < kBobMFn && key != kBobMF[i].key) i++;
		if (i == kBobMFn) { bsLog("mapfilter: unknown row ignored", key); return; }
		const BobMF& m = kBobMF[i];
		bool on = bobMFOn(m);
		if ((v != 0) == on) { bsLog("mapfilter: already so", key); return; }
		if (m.kind == 2 && on) {
			int others = 0;
			for (int k = 0; k < 3; k++) if (k != i && Save_Data.mapfilters[kBobMF[k].bits[0]]) others++;
			if (!others) { bsLog("mapfilter: the last of operational, damaged, destroyed stays ticked (as the game's button)", key); return; }
		}
		for (int k = 0; k < m.n; k++) { if (on) Save_Data.mapfilters %= m.bits[k]; else Save_Data.mapfilters |= m.bits[k]; }
	}
	RDialog::m_pView->m_mapdlg.Invalidate();
	if (g_bobMapFiltersTarget) g_bobMapFiltersTarget->BobSync();
	if (g_bobMapFiltersRaids) g_bobMapFiltersRaids->BobSync();
	if (g_bobMapFiltersRaidsLW) g_bobMapFiltersRaidsLW->BobSync();
	bsLog("mapfilter: set -> Save_Data.mapfilters, map redrawn", key + "=" + bsI(v));
}
void BobScrMapFilterOpen(void)
{
	if (!bob_scr_wanted() || RDialog::m_pView->m_currentpage != 0 || !bob_scr_listed("mapfilter")) return;
	std::string j = bobMFJson();
	g_bobMFOpen = 1;
	if (bob_scr_open_live("mapfilter", j, bobMFClose, bobMFEvent, bobMFJson, bobMFAlive))
		bsLog("mapfilter: sent", bsI((long)j.size()) + " bytes");
	else
		g_bobMFOpen = 0;
}
#endif

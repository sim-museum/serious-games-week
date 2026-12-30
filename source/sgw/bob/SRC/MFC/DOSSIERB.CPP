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
#include "DOSSIERB.H"
#include "OVERLAY.H"


#ifdef _DEBUG
#ifndef THIS_FILE_DEFINED
#undef THIS_FILE
static char THIS_FILE[] = __FILE__;
#endif
#endif

RDialog*	Dossier::Make(UniqueID item)
{

	FileNum filenum;
	int uidband;

	uidband=Persons2::getbandfromUID(item);

	switch (uidband)
	{
		case	NavalBaseBAND:
		case	DocksBAND:
		case		PortBAND:
		{
			filenum = FIL_D_DOSSIER_DOCKS;
			break;
		}
		case		PowerStationBAND:
		case		OilRefineryBAND:
		case		IndustryBAND:
		case		AircraftFactoryBAND:
		{
			filenum = FIL_D_DOSSIER_FACTORIES;
			break;
		}
		case		CityBAND:
		{
			filenum = FIL_D_DOSSIER_LONDON;
			break;
		}
		case		TownBAND:
		case		NavigationBAND:
		case		VillageBAND:
		{
			filenum = FIL_D_BLANKNOHEADER;
			break;
		}
		case		RAF_FighterAFBAND:
		case		RAF_BomberAFBAND:
		case		RAF_CoastalAFBAND:
		case		LUF_FighterLF2BAND:
		case		LUF_FighterLF3BAND:
		case		LUF_BomberLF2BAND:
		{
			filenum = FIL_D_DOSSIER_AIRFIELD;
			break;
		}
		case		CLRadarBAND:
		case		CHRadarBAND:
		{
			filenum = FIL_D_DOSSIER_RADAR;
			break;
		}
		case		BritBoatBAND:
		case		GermBoatBAND:
		{
			filenum = FIL_D_DOSSIER_CONVOYS;
			break;
		}
		default:
		{
			filenum = FIL_D_BLANKNOHEADER;
			break;
		}


	}
	
	
	
	UniqueID SGT=item;
	info_itemS* i=Persons2::ConvertPtrUID(item);
	if (i->SGT)
		SGT=i->SGT;
	TargetNoDetail* trg = Node_Data[SGT];
	if (		(RFullPanelDial::gameside == RFullPanelDial::SIDE_LW)
			&&	(!Save_Data.gamedifficulty[GD_LWINTELL])
			&&	(trg) && trg->ReconAdvised()
		)
		return
			MakeTopDialog(::Place(POSN_MAX,POSN_MIN),
					DialList(DialBox(FIL_D_BLANKNOHEADER,new Dossier(SGT),Edges(EDGE::ALIGN_MIN,EDGE::ALIGN_MIN,EDGE::ALIGN_MAX + EDGE::OCCLUDE_INSIDE,EDGE::ALIGN_MAX + EDGE::OCCLUDE_INSIDE)),
							HTabBox(FIL_NULL,IdList(IDS_GENERAL, IDS_DAMAGE),Edges(EDGE::ALIGN_MIN,EDGE::ALIGN_MIN,EDGE::ALIGN_MAX,EDGE::ALIGN_MAX), 
								DialBox(filenum,new DossierDetails(SGT))
						)	)	);
	else
		return
			MakeTopDialog(::Place(POSN_MAX,POSN_MIN),
					DialList(DialBox(FIL_D_BLANKNOHEADER,new Dossier(SGT),Edges(EDGE::ALIGN_MIN,EDGE::ALIGN_MIN,EDGE::ALIGN_MAX + EDGE::OCCLUDE_INSIDE,EDGE::ALIGN_MAX + EDGE::OCCLUDE_INSIDE)),
							HTabBox(FIL_NULL,IdList(IDS_GENERAL, IDS_DAMAGE),Edges(EDGE::ALIGN_MIN,EDGE::ALIGN_MIN,EDGE::ALIGN_MAX,EDGE::ALIGN_MAX), 
								DialBox(filenum,new DossierDetails(SGT)),
								DialBox(FIL_D_DAMAGE,new CDamage(SGT,item))
						)	)	);
}

Dossier::Dossier(UniqueID item, CWnd* pParent )
	: RowanDialog(Dossier::IDD, pParent)
{
	uid = item;
}
bool Dossier::ReconnRequired()
{
	bool reconn = false;
	TargetNoDetail* trg = Node_Data[uid];
	if (trg)
	{
		if (		(RFullPanelDial::gameside == RFullPanelDial::SIDE_LW) 
				&&	(!Save_Data.gamedifficulty[GD_LWINTELL])
				&&	(trg->ReconAdvised())
			)
			reconn = true;
	}
	return (reconn);
}

void Dossier::DoDataExchange(CDataExchange* pDX)
{
	CDialog::DoDataExchange(pDX);
	DDX_Control(pDX, IDJ_TITLE, m_IDJ_TITLE);
	DDX_Control(pDX, IDC_AUTHORISE, m_IDC_AUTHORISE);
	DDX_Control(pDX, IDC_PHOTO, m_IDC_PHOTO);
}


BEGIN_MESSAGE_MAP(Dossier, CDialog)
END_MESSAGE_MAP()

BOOL Dossier::OnInitDialog() 
{
	CDialog::OnInitDialog();
	
	CRButton* title;
	title = GETDLGITEM(IDJ_TITLE);
	title->SetString(GetTargName(uid));

	CRButton*	authbut = GETDLGITEM(IDC_AUTHORISE);
	if (Node_Data.GotBadWeatherPeriod())
		authbut->ShowWindow(SW_HIDE);
	else
	  	if (RFullPanelDial::gameside == RFullPanelDial::SIDE_LW)
			authbut->SetString(RESSTRING(AUTHORISE));
		else
		{
			authbut->SetString(RESSTRING(PATROL));
			authbut->SetHintString(RESSTRING(HIDC_PATROL));
		}


	authbut = GETDLGITEM(IDC_PHOTO);
	if (Node_Data.GotBadWeatherPeriod())
		authbut->ShowWindow(SW_HIDE);
	else
		if (Node_Data[uid]==Target::TSS_TargetConvoy || Node_Data[uid]==NULL || Node_Data[uid].truetargtype==Target::TT_GERMAN)
			authbut->ShowWindow(SW_HIDE);
		else
		  	if (ReconnRequired())
			{
				authbut->SetString(RESSTRING(RECONN));
				authbut->SetHintString(RESSTRING(HIDC_RECONN));
			}
			else
				authbut->SetString(RESSTRING(PHOTO));
	if (LUF_FighterLF2BAND==Persons2::GetBandFromUID(uid))
	{
	 	authbut = GETDLGITEM(IDC_AUTHORISE);
		authbut->ShowWindow(SW_HIDE);

		if (RFullPanelDial::gameside == RFullPanelDial::SIDE_LW)
		{

			int i=0;
			SLong fighters=-1;
			SLong bombers=-1;

			while (Node_Data.gruppe[i].squadron != SQ_ZERO)
			{
				if (Node_Data.gruppe[i].homeairfield == uid)
				{
					if (Node_Data.gruppe[i].AcType()<PT_LW_BOMBERS)
						fighters=i;
					else
						bombers=i;
				}
				i++;
			}

			if (fighters!=-1)
			{
		 		authbut = GETDLGITEM(IDC_PHOTO);
				authbut->SetString(RESSTRING(FIGHTERS));
				authbut->SetHintString(Node_Data.gruppe[fighters].ShortName());
				authbut->ShowWindow(SW_SHOW);
			}

			if (bombers!=-1)
			{
		 		authbut = GETDLGITEM(IDC_AUTHORISE);
				authbut->SetString(RESSTRING(BOMBERS));
				authbut->SetHintString(Node_Data.gruppe[bombers].ShortName());
				authbut->ShowWindow(SW_SHOW);
			}
		}
	}
	
	return TRUE;
}

BEGIN_EVENTSINK_MAP(Dossier, CDialog)
	ON_EVENT(Dossier, IDC_CENTRE, 1 , OnClickedCentre, VTS_NONE)
	ON_EVENT(Dossier, IDC_AUTHORISE, 1 , OnClickedAuthorise, VTS_NONE)
	ON_EVENT(Dossier, IDC_PHOTO, 1 , OnClickedPhoto, VTS_NONE)
	ON_EVENT(Dossier, IDC_ZOOMIN, 1 , OnClickedZoomin, VTS_NONE)
END_EVENTSINK_MAP()

void Dossier::OnClickedCentre() 
{
	m_pView->ZoomToUID(UniqueID(uid),m_pView->m_zoom);

	
}

void Dossier::OnClickedAuthorise() 
{
#ifndef	BOB_DEMO_VER

  	if (RFullPanelDial::gameside == RFullPanelDial::SIDE_LW)
	{
		if (LUF_FighterLF2BAND==Persons2::GetBandFromUID(uid))
		{

			int i=0;
			while (Node_Data.gruppe[i].squadron != SQ_ZERO)
			{
				if (Node_Data.gruppe[i].homeairfield == uid)
				{
					if (Node_Data.gruppe[i].AcType()>=PT_LW_BOMBERS)
					{
						MainToolBar().OpenACDossier(Node_Data.gruppe[i].wadernum,
							Node_Data.gruppe[i].gruppennum);

						break;
					}
				}
				i++;
			}
		}
		else
		{
			int packnum=Todays_Packages_NewPackage(uid,MMC.directives.lw.userprofiles[Directives::LW::ATTACK]);
			if (packnum < 0)
				RDialog::RMessageBox(IDS_WARNING, IDS_NOAIRCRAFTAVAIL,NULL,NULL,IDS_CONTINUE);
			else
			{
				MainToolBar().OnClickedMissionfolder();
				Todays_Packages.InvalidateRoute(&Todays_Packages[packnum],true,true);
			}
		}
	}else
	{
			
		int	packnum=Todays_Packages_NewPackage(uid,
							MMC.directives.raf.userprofiles[Directives::RAF::PATROL]);					
		if (packnum < 0)
			RDialog::RMessageBox(IDS_WARNING, IDS_NOAIRCRAFTAVAIL,NULL,NULL,IDS_CONTINUE);
		else
		{
			Todays_Packages[packnum].CalcRoutePositionsAndTime();
			MainToolBar().OnClickedMissionfolder();
			Todays_Packages.InvalidateRoute(&Todays_Packages[packnum],true,true);
		}

	}
#endif
}

void Dossier::OnClickedPhoto() 
{
#ifndef	BOB_DEMO_VER

	if (LUF_FighterLF2BAND==Persons2::GetBandFromUID(uid) && RFullPanelDial::gameside == RFullPanelDial::SIDE_LW)
	{

		int i=0;
		while (Node_Data.gruppe[i].squadron != SQ_ZERO)
		{
			if (Node_Data.gruppe[i].homeairfield == uid)
			{
				if (Node_Data.gruppe[i].AcType()<PT_LW_BOMBERS)
				{
					MainToolBar().OpenACDossier(Node_Data.gruppe[i].wadernum,
						Node_Data.gruppe[i].gruppennum);

					break;
				}
			}
			i++;
		}
	}
	else	
	{
 		if (ReconnRequired())
		{
			int packnum=Todays_Packages_NewPackage(uid,MMC.directives.lw.userprofiles[Directives::LW::RECON]);
			if (packnum < 0)
				RDialog::RMessageBox(IDS_WARNING, IDS_NOAIRCRAFTAVAIL,NULL,NULL,IDS_CONTINUE);
			else
			{
				Todays_Packages[packnum].CalcRoutePositionsAndTime();
				MainToolBar().OnClickedMissionfolder();
				Todays_Packages.InvalidateRoute(&Todays_Packages[packnum],true,true);

			}
		}else
		{
	#ifndef NDEBUG
	#define PLACEMENT	CRect(0,0,512,384)
	#else
	#define	PLACEMENT	Place(POSN_CENTRE,POSN_CENTRE, 0, 0)
	#endif
			UniqueID targID=UniqueID(uid);
			CString tname=GetTargName(targID);
			OverLay.SetTargName((char*)LPCTSTR(tname));
			OverLay.loader_art=FIL_LOADING;
			LogChild(0,MakeTopDialog(PLACEMENT,DialBox(OverLay.loader_art,new Rtestsh1(UniqueID(uid)),EDGES_NOSCROLLBARS)));
			Rtestsh1::Start3d(Rtestsh1::S3D_DONEBACK);
		}
	}
#endif
}

void Dossier::OnClickedZoomin() 
{
	m_pView->ZoomToUID(UniqueID(uid),m_pView->m_zoom*2);
	
}

#if defined(BOB_LINUX)
#include "BOBSCRMAP.H"
#include <typeinfo>
extern "C" int bob_evt_fire(void*, const void*, int, int);
bool bob_scr_details_open(int sqnum, int returnto);
struct BobDoss { int kind; UniqueID uid, item; CDamage* dmg; std::vector<int> squads; };
static BobDoss g_bd = { -1, UID_NULL, UID_NULL, NULL, std::vector<int>() };
static int bobDossSlot(void) { return g_bd.kind == 1 ? CMainToolbar::ACDOSSIER : CMainToolbar::DOSSIER; }
static int bobDossAlive(void) { return g_bd.kind >= 0 && MainToolBar().LoggedChild(bobDossSlot()) != NULL; }
static bool bobDossLW(void) { return RFullPanelDial::gameside == RFullPanelDial::SIDE_LW; }
static bool bobDossReconn(UniqueID uid)
{
	TargetNoDetail* trg = Node_Data[uid];
	return trg && bobDossLW() && !Save_Data.gamedifficulty[GD_LWINTELL] && trg->ReconAdvised();
}
static std::vector<std::string> bobDossMissions(UniqueID trguid, int lines)
{
	std::vector<std::string> v;
	for (int pack = Profile::MAX_PACKS - 1; lines > 0 && pack >= 0; pack--) {
		if (Todays_Packages.pack[pack].packagestatus == Profile::PS_SPARE) continue;
		Profile* pk = &Todays_Packages.pack[pack];
		if (!pk->raidnumentries[0].raidnum) continue;
		for (int targetnum = 0; pk->packagetarget[targetnum].currentid; targetnum++) {
			bool packfound = false;
			if (pk->packagetarget[targetnum].currentid == trguid) packfound = true;
			else if (pk->packagetarget[targetnum].currentid <= SagBANDEND) {
				int tp, ts;
				if (Todays_Packages.GetACSquadEntry(pk->packagetarget[targetnum].currentid, tp, ts))
					if (Todays_Packages[tp].SquadTarget(ts) == trguid) packfound = true;
			}
			if (packfound) {
				v.insert(v.begin(), bsS(RESLIST(AM_PATROL, pk->attackmethod)) + ": " + bsS(RESLIST(PS_SPARE, pk->packagestatus)));
				lines--;
			}
		}
	}
	return v;
}
static void bobDossGeneral(BobScrForm& f, UniqueID trguid)
{
	bool lw = bobDossLW();
	const TargetNoDetail* trg = Node_Data[trguid];
	f.info("Name", bsS(GetTargName(trguid)).c_str());
	int trgtype = 0;
	if (trg) {
		trgtype = (lw && !Save_Data.gamedifficulty[GD_LWINTELL]) ? trg->falsetargtype : trg->truetargtype;
		f.info("Type", bsS(RESLIST(TT_AS_KNOWN, trgtype)).c_str());
		int def = (trg->truedefenses & Target::MASK_AAA) / 16; if (def > 5) def = 5;
		f.info("AAA", bsS(RESLIST(NONE_ACTIVITY, def)).c_str());
		def = trg->truedefenses & Target::MASK_BALL; if (def > 5) def = 5;
		f.info("Balloon", bsS(RESLIST(NONE_ACTIVITY, def)).c_str());
	} else { f.info("Type", ""); f.info("AAA", ""); f.info("Balloon", ""); }
	int uidband = Persons2::getbandfromUID(trguid);
	if (uidband == AircraftFactoryBAND && ((lw && (trgtype == Target::TT_SPITASSEMBLY || trgtype == Target::TT_HURRASSEMBLY || trgtype == Target::TT_UNKNOWNAIRCRAFT)) || !lw)) {
		TargetFakeFactory* fact = Node_Data[trguid];
		int capacity = fact->currperweek;
		if (lw) capacity = 20 * ((capacity + 10) / 20);
		f.info("Production", bsS(CSprintf("%i %s", capacity, (LPCTSTR)RESSTRING(PERWEEK))).c_str());
	}
	std::string status;
	if (trg) {
		int j;
		if (lw) j = trg->PlayerStatus();
		else {
			j = trg->truestatus;
			if (j > Target::TS_NEARLYDESTROYED && (trgtype == Target::TT_CHAINHOME || trgtype == Target::TT_CHAINLOW) && TargetRadarPtr(Node_Data[trguid])->mobileunit)
				j = Target::TS_FLAG4;
		}
		if (j == Target::TS_FLAG_UNKNOWN) status = bsS(RESSTRING(TT_UNKNOWN));
		else if (j == Target::TS_FLAG4) status = bsS(RESSTRING(SHP_RADTRK));
		else {
			if (j >= Target::TS_NEARLYDESTROYED) j = 3; else if (j > Target::TS_BADDAMAGE) j = 2; else if (j > Target::TS_LIGHTDAMAGE) j = 1; else j = 0;
			status = bsS(RESLIST(UNDAMAGED, j));
		}
	}
	f.info("Status", status.c_str());
	std::vector<std::string> m = bobDossMissions(trguid, 4);
	if (!m.empty()) for (size_t i = 0; i < m.size(); i++) f.info(i ? "" : bsS(RESSTRING(MISSIONS)).c_str(), m[i].c_str());
	else if (bobDossReconn(trguid)) f.info("Notes", bsS(LoadResString(IDS_RECONNREQUIRED)).c_str());
}
static std::string bobAfDamageLevel(int v) { v /= 25; if (v > 3) v = 3; return bsS(RESLIST(UNDAMAGED, v)); }
static void bobAfGeneral(BobScrForm& f, UniqueID afuid)
{
	TargetFighterField* af = Node_Data[afuid];
	TargetSectorField* sectorfield = af->getsectoraf();
	UniqueID uid = sectorfield->primarycontrolcentre;
	TargetGroup* sector = Node_Data[uid];
	if (sector && sector->truestatus >= Target::TS_DESTROYED) uid = sectorfield->secondarycontrolcentre;
	f.info("Sector Ops", bsS(GetTargName(uid)).c_str());
	f.info("Repair Facilities", bobAfDamageLevel(af->subdamagelevels[TargetFighterField::SDL_REPAIR]).c_str());
	f.info("Refuelling", bobAfDamageLevel(af->subdamagelevels[TargetFighterField::SDL_FUEL]).c_str());
	f.info("Field", bobAfDamageLevel(af->subdamagelevels[TargetFighterField::SDL_RUNWAY]).c_str());
	f.info("Staff Buildings", bobAfDamageLevel(af->subdamagelevels[TargetFighterField::SDL_STAFF]).c_str());
	f.info("Maximum Squadrons", bsI(af->maxsquads).c_str());
	int spitsq = 0, hurrsq = 0;
	for (int k = 0; Node_Data.squadron[k].squadron != SQ_ZERO; k++)
		if (Node_Data.squadron[k].homeairfield == afuid) {
			BritSquadron* bs = Node_Data.squadron[k];
			PlaneTypeSelect type = bs->AcType();
			if (type == PT_SPIT_A || type == PT_SPIT_B) spitsq++; else hurrsq++;
		}
	f.info("Spitfire Squadrons", bsI(spitsq).c_str());
	f.info("Hurricane Squadrons", bsI(hurrsq).c_str());
	std::vector<std::string> m = bobDossMissions(afuid, 3);
	for (size_t i = 0; i < m.size(); i++) f.info(i ? "" : bsS(RESSTRING(MISSIONS)).c_str(), m[i].c_str());
}
static std::vector<std::string> bobDossButtons(void)
{
	std::vector<std::string> b;
	if (g_bd.kind == 1) { b.push_back("centre"); b.push_back("photo"); b.push_back("patrolhere"); return b; }
	UniqueID uid = g_bd.uid;
	bool lw = bobDossLW(), bad = Node_Data.GotBadWeatherPeriod();
	b.push_back("centre"); b.push_back("zoom");
	if (LUF_FighterLF2BAND == Persons2::GetBandFromUID(uid)) {
		if (lw) {
			bool fighters = false, bombers = false;
			for (int i = 0; Node_Data.gruppe[i].squadron != SQ_ZERO; i++)
				if (Node_Data.gruppe[i].homeairfield == uid) { if (Node_Data.gruppe[i].AcType() < PT_LW_BOMBERS) fighters = true; else bombers = true; }
			if (fighters) b.push_back("fighters");
			if (bombers) b.push_back("bombers");
		} else if (!bad && !(Node_Data[uid] == Target::TSS_TargetConvoy || Node_Data[uid] == NULL || Node_Data[uid].truetargtype == Target::TT_GERMAN))
			b.push_back(bobDossReconn(uid) ? "reconn" : "photo");
		return b;
	}
	if (!bad && !(Node_Data[uid] == Target::TSS_TargetConvoy || Node_Data[uid] == NULL || Node_Data[uid].truetargtype == Target::TT_GERMAN))
		b.push_back(bobDossReconn(uid) ? "reconn" : "photo");
	if (!bad) b.push_back(lw ? "raid" : "patrolhere");
	return b;
}
static std::string bobDossJson(void)
{
	if (!bobDossAlive()) return std::string();
	bool lw = bobDossLW();
	BobScrForm f;
	std::string title = bsS(GetTargName(g_bd.uid));
	f.begin(lw ? "lw" : "raf", true, bsS(GetDateName((int)MMC.currdate, DATE_LONG)).c_str(), title.c_str(),
	        g_bd.kind == 1 ? "The airfield's dossier. A squadron opens its details. The buttons are the dossier's own (Photo: the 3D view)."
	                       : "The place's dossier. The buttons are the dossier's own (Photo: the 3D view of the place).");
	f.section(bsS(RESSTRING(GENERAL)).c_str());
	if (g_bd.kind == 1) bobAfGeneral(f, g_bd.uid); else bobDossGeneral(f, g_bd.uid);
	if (g_bd.dmg) {
		f.section(bsS(RESSTRING(DAMAGE)).c_str());
		BobComboRec c;
		int sel = g_bd.dmg->BobFillCombo(&c);
		for (int k = 0; k < g_bd.dmg->internalUIDmax; k++) if (g_bd.dmg->internalUIDList[k] == (UniqueID)g_bd.dmg->BobGroup()) sel = k;
		if (sel < 0) sel = 0;
		if (c.items.size() >= 2 && c.items.size() <= 64) {
			std::vector<const char*> p; for (size_t k = 0; k < c.items.size(); k++) p.push_back(c.items[k].c_str());
			f.choice("element", "Element", sel, &p[0], (int)p.size());
		} else f.info("Element", c.items.empty() ? "" : c.items[0].c_str());
		BobLBRec l;
		g_bd.dmg->BobFillList(&l);
		int n = l.nrows();
		for (int r = 0; r < n && r < 60; r++) f.info(l.cell(r, 0).c_str(), l.cell(r, 1).c_str());
		if (n > 60) f.info("", ("and " + bsI(n - 60) + " more (the game's Damage page lists them)").c_str());
	}
	if (g_bd.kind == 1 && !g_bd.squads.empty()) {
		f.section("Squadrons");
		std::vector<std::string> o; o.push_back("Choose a squadron");
		for (size_t k = 0; k < g_bd.squads.size(); k++) {
			Squadron* sq = &Node_Data[(SquadNum)g_bd.squads[k]];
			std::string name = bsS(sq->SubName()) + " " + bsS(RESSTRING(SQUADRON));
			f.info(name.c_str(), (bsS(RESLIST(SPIT_A, sq->AcType())) + ", " + bsI(sq->acavail) + " ready, " + bsS(RESLIST(PS_SPARE, sq->totestatus))).c_str());
			o.push_back(name);
		}
		std::vector<const char*> p; for (size_t k = 0; k < o.size(); k++) p.push_back(o[k].c_str());
		f.choice("squadron", "Squadron details", 0, &p[0], (int)p.size());
	}
	std::string j = f.end();
	std::vector<std::string> b = bobDossButtons();
	if (!j.empty() && j[j.size() - 1] == '}') {
		std::string x = ",\"buttons\":[";
		for (size_t k = 0; k < b.size(); k++) { if (k) x += ','; x += "{\"key\":\"" + b[k] + "\"}"; }
		j.insert(j.size() - 1, x + "]");
	}
	return j;
}
static void bobDossGone(void) { if (g_bd.dmg) { delete g_bd.dmg; g_bd.dmg = NULL; } }
static void bobDossClose(void)
{
	int slot = bobDossSlot(), a = bobDossAlive();
	bsLog("dossier: closed by the player -> the toolbar's own close", "");
	bobDossGone();
	g_bd.kind = -1;
	if (a) MainToolBar().CloseLoggedChild(slot);
}
static int bobDossFireTree(RDialog* d, int ctrl, int depth)
{
	int n = 0;
	for (RDialog* c = d ? d->fchild : 0; c && depth < 4 && !n; c = c->sibling) {
		n = bob_evt_fire((void*)c, &typeid(*c), ctrl, 1);
		if (n) bsLog("dossier: button pressed on", typeid(*c).name());
		else n = bobDossFireTree(c, ctrl, depth + 1);
	}
	return n;
}
static void bobDossEvent(void)
{
	if (!bobDossAlive()) return;
	std::string kind = bob_scr_event_str("kind"), key = bob_scr_event_str("key");
	if (kind == "button") {
		std::vector<std::string> b = bobDossButtons();
		bool offered = false; for (size_t k = 0; k < b.size(); k++) if (b[k] == key) offered = true;
		if (!offered) { bsLog("dossier: a button the dossier does not show now ignored", key); return; }
		int ctrl = key == "centre" ? (g_bd.kind == 1 ? IDC_RBUTTONCENTRE : IDC_CENTRE) : key == "zoom" ? IDC_ZOOMIN
		         : (key == "photo" || key == "reconn" || key == "fighters") ? IDC_PHOTO : IDC_AUTHORISE;
		int slot = bobDossSlot();
		int n = bobDossFireTree(MainToolBar().LoggedChild(slot), ctrl, 0);
		bsLog("dossier: button " + key + " -> the dossier's own Clicked event", "ctrl=" + bsI(ctrl) + (n ? "" : " (no handler ran)"));
	} else if (kind == "set" && key == "element" && g_bd.dmg) {
		long v = bob_scr_event_int("value", -1);
		BobComboRec c; g_bd.dmg->BobFillCombo(&c);
		if (v < 0 || v >= g_bd.dmg->internalUIDmax) { bsLog("dossier: an element outside the list ignored", bsI(v)); return; }
		g_bd.dmg->BobSetGroup(g_bd.dmg->internalUIDList[v]);
		RDialog::m_pView->m_mapdlg.ResetIcon(UniqueID(g_bd.dmg->BobGroup()));
		bsLog("dossier: element -> OnTextChangedComboElements (groupnum, ResetIcon)", bsI(v) + " " + c.items[v]);
	} else if (kind == "set" && key == "squadron" && g_bd.kind == 1) {
		long v = bob_scr_event_int("value", 0);
		if (v < 1 || v > (long)g_bd.squads.size()) return;
		int sq = g_bd.squads[v - 1];
		CRTabs* tab = (CRTabs*)MainToolBar().LoggedChild(CMainToolbar::ACDOSSIER)->fchild->fchild->GetDlgItem(IDJ_TABCTRL);
		if (tab) tab->SelectTab((int)v + 1);
		bsLog("dossier: squadron -> its page and the plain details", bsI(sq));
		bob_scr_details_open(sq, 3);
	} else bsLog("dossier: unknown event ignored", kind + " " + key);
}
void bob_scr_dossier_open(int item, int kind)
{
	if (!bob_scr_wanted() || !RDialog::m_pView || RDialog::m_pView->m_currentpage != 0 || !bob_scr_listed("dossier")) return;
	const char* cur = bob_scr_open_name();
	if (cur && (!strcmp(cur, "squadlist") || !strcmp(cur, "geschwaderlist"))) return;
	bob_scr_withdraw_named("dossier");
	bobDossGone();
	UniqueID sgt = (UniqueID)item;
	ItemPtr p = Persons2::ConvertPtrUID((UniqueID)item);
	if (p && p->SGT) sgt = p->SGT;
	g_bd.kind = kind; g_bd.item = (UniqueID)item; g_bd.uid = sgt; g_bd.squads.clear();
	if (!bobDossAlive()) { g_bd.kind = -1; return; }
	if (kind == 1) {
		g_bd.dmg = new CDamage(sgt, item);
		for (int i = 0; g_bd.squads.size() < 4 && Node_Data.squadron[i].squadron != SQ_ZERO; i++)
			if (Node_Data.squadron[i].homeairfield == sgt) g_bd.squads.push_back((int)Node_Data.squadron[i].squadron);
	} else {
		TargetNoDetail* trg = Node_Data[sgt];
		if (!(bobDossLW() && !Save_Data.gamedifficulty[GD_LWINTELL] && trg && trg->ReconAdvised()))
			g_bd.dmg = new CDamage(sgt, item);
	}
	std::string j = bobDossJson();
	if (bob_scr_open_live("dossier", j, bobDossClose, bobDossEvent, bobDossJson, bobDossAlive))
		bsLog("dossier: sent", std::string(kind ? "airfield " : "target ") + bsI((long)sgt) + " " + bsI((long)j.size()) + " bytes");
	else { bobDossGone(); g_bd.kind = -1; }
}
void bob_scr_acdossier_open(int item, int gruppe)
{
	if (item >= Squadron::WN_LAST) { bob_scr_dossier_open(item, 1); return; }
	if (!bob_scr_wanted() || !RDialog::m_pView || RDialog::m_pView->m_currentpage != 0) return;
	const char* cur = bob_scr_open_name();
	if (cur && (!strcmp(cur, "squadlist") || !strcmp(cur, "geschwaderlist"))) return;
	int n = 0;
	for (int i = 0; Node_Data.gruppe[i].squadron != SQ_ZERO; i++)
		if (Node_Data.gruppe[i].wadernum == item) {
			if (n++ == gruppe) {
				bool ok = bob_scr_details_open((int)Node_Data.gruppe[i].squadron, 0);
				bsLog("dossier: the Geschwader's dossier -> the plain details of its Gruppe", bsI((long)Node_Data.gruppe[i].squadron) + (ok ? "" : " (not taken)"));
				return;
			}
		}
}
#endif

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
#include "MIG.H"
#include "SUPPLY.H"
#include "RCOMBO.H"
#include "RLISTBOX.H"

#ifdef _DEBUG
#ifndef THIS_FILE_DEFINED
#undef THIS_FILE
static char THIS_FILE[] = __FILE__;
#endif
#endif

CSupply::CSupply(int index, CWnd* pParent )
	: RowanDialog(CSupply::IDD, pParent)
{

	sortindex = 0;
	currrow = -1;	
	panel = index;
	dr = new LWDirectivesResults;

}
CSupply::~CSupply()
{
	if (dr)
		delete dr;

}

void CSupply::DoDataExchange(CDataExchange* pDX)
{
	CDialog::DoDataExchange(pDX);
	DDX_Control(pDX,IDC_RSTATICCTRL2,m_IDC_RSTATICCTRL2);
	DDX_Control(pDX,IDC_SORTCOMBO,m_IDC_SORTCOMBO);
	DDX_Control(pDX,IDC_RLISTBOXCTRL1,m_IDC_RLISTBOXCTRL1);
	DDX_Control(pDX, IDC_RBUTTONAUTHORISE, m_IDC_RBUTTONAUTHORISE);
	DDX_Control(pDX, IDC_RBUTTONDETAILS, m_IDC_RBUTTONDETAILS);
	GETDLGITEM(IDC_RLISTBOXCTRL1)->AddString("",0);
}


BEGIN_MESSAGE_MAP(CSupply, CDialog)
	ON_WM_CLOSE()
END_MESSAGE_MAP()

void	CSupply::ReDrawButtons()
{

	CRButton*	dosbut = GETDLGITEM(IDC_RBUTTONDETAILS);
	CRButton*	authbut = GETDLGITEM(IDC_RBUTTONAUTHORISE);
	if (currrow != -1)
	{
		dosbut->SetForeColor(RGB(255,255,0));
		dosbut->SetDisabled(false);
		if (Node_Data.GotBadWeatherPeriod())
			authbut->ShowWindow(SW_HIDE);
	  		if (RFullPanelDial::gameside == RFullPanelDial::SIDE_LW)
			{
				authbut->ShowWindow(true);
				authbut->SetForeColor(RGB(255,255,0));
				authbut->SetDisabled(false);
			}else
			{
				authbut->ShowWindow(false);
			}

	}
	else
	{
		dosbut->SetForeColor(RGB(160,160,80));
		dosbut->SetBackColor(RGB(160,160,80));
		dosbut->SetDisabled(true);
		if (Node_Data.GotBadWeatherPeriod())
			authbut->ShowWindow(SW_HIDE);
	  		if (RFullPanelDial::gameside == RFullPanelDial::SIDE_LW)
			{
				authbut->ShowWindow(true);
				authbut->SetForeColor(RGB(160,160,80));
				authbut->SetBackColor(RGB(160,160,80));
				authbut->SetDisabled(true);
			}else
			{
				authbut->ShowWindow(false);
			}
	}

}

static void bobTargetBands(int panel, int& uidbandstart, int& uidbandend)
{
	switch (panel)
	{
	default:
	case	Target::TT_FIGHTERAF:		uidbandstart = RAF_FighterAFBAND;	uidbandend = CLRadarBAND;		break;
	case	Target::TT_DOCKS:			uidbandstart = DocksBAND;			uidbandend = CityBAND;			break;
	case	Target::TT_CHAINHOME:		uidbandstart = CLRadarBAND;			uidbandend = LUF_FighterLF2BAND;	break;
	case	Target::TT_CONVOY:			uidbandstart = BritBoatBAND;		uidbandend = GermBoatBAND;		break;
	case	Target::TT_LONDON:			uidbandstart = PowerStationBAND;	uidbandend = PortBAND;			break;
	case	Target::TT_SPITASSEMBLY:	uidbandstart = PowerStationBAND;	uidbandend = DocksBAND;			break;
	}
}
int	CSupply::FillPanel( int panel)
{
	int uidbandstart, uidbandend;
	switch (panel)
	{
	default_neverreferenced;
	case	Target::TT_FIGHTERAF:
		{
			uidbandstart = 	RAF_FighterAFBAND;
			uidbandend =  CLRadarBAND;
			break;
		}
	case	Target::TT_DOCKS:
		{
			uidbandstart = 	DocksBAND;
			uidbandend =  CityBAND;
			break;
		}
	case	Target::TT_CHAINHOME:
		{
			uidbandstart = 	CLRadarBAND;
			uidbandend =  LUF_FighterLF2BAND;
			break;
		}
	case	Target::TT_CONVOY:
		{
			uidbandstart = 	BritBoatBAND;
			uidbandend =  GermBoatBAND;
			break;
		}
	case	Target::TT_LONDON:
		{
			uidbandstart = 	PowerStationBAND;
			uidbandend =  PortBAND;
			break;
		}
	case	Target::TT_SPITASSEMBLY:
		{
			uidbandstart = 	PowerStationBAND;
			uidbandend =  DocksBAND;
			break;
		}
   
	}
	int currtrg;
	currtrg = LWDirectivesResults::FillTargetList(dr->target,uidbandstart, uidbandend, panel);
	return (currtrg);

}
int	LWDirectivesResults::FillTargetList(TargetList* target,int uidbandstart, int uidbandend, int trgtype)
{


	int i = 0, uid= uidbandstart, currtrg = 0;
	while 	(i < LWDirectivesResults::MAX_TARGETS)
	{
		target[i].priority = 30000;
		target[i++].target = (UniqueID)IllegalBAND;

	}


	while (		(uid < uidbandend)
		&&	(currtrg < LWDirectivesResults::MAX_TARGETS)
		   )
	{
		TargetGroup* trg;
		trg = Node_Data[(UniqueID)uid];
		ItemBasePtr p;
		p=Persons2::ConvertPtrUID((UniqueID)uid);

		if (		(trg) && (p) && uid!=UID_AF_NEWCASTLE
				&&	(		(trg->London() == (trgtype == Target::TT_LONDON))
					)
			)
		{
			currtrg = InsertTarget(target,(UniqueID)uid, currtrg,uidbandstart);
		}
		uid++;
	}



	return (currtrg);
}
int LWDirectivesResults::TargetX(int i)
{
	ItemBasePtr p;
  	p=Persons2::ConvertPtrUID((UniqueID)i);
	return(p->World.X);
}
int	LWDirectivesResults::InsertTarget(TargetList* target, UniqueID uid, int currtrg, int uidbandstart)
{
	int i = 0, trgpriority;
	TargetGroup*	tg = Node_Data[uid];

		trgpriority = tg->falsepriority;

	if (		(tg->knownstatus >= Target::TS_NEARLYDESTROYED)
			&&	(tg->knownstatus < Target::TS_MAXIMUM)
	   )
		trgpriority = trgpriority + Target::TP_MAX;

	ItemBasePtr p;
 	p=Persons2::ConvertPtrUID((UniqueID)uid);
	

	while  (		(i < currtrg)
				&&	(		(target[i].priority  < 	trgpriority)
						||	(			(target[i].priority  ==	trgpriority)
								&&	(TargetX(target[i].target) > p->World.X)
								&&	(uidbandstart == BritBoatBAND)
							)
					)
			)
		i++;

	for (int j = LWDirectivesResults::MAX_TARGETS-1; j > i;j--)
		target[j] = target[j-1];

	
	target[i].target = uid;
	target[i].priority = trgpriority;

	currtrg++;
	return(currtrg);
}

static CString bobTargetStatus(UniqueID uid)
{
	int j;
		TargetNoDetail* trg = Node_Data[uid];
		int trgtype;
		if (trg)
		{
			if (		(RFullPanelDial::gameside == RFullPanelDial::SIDE_LW)
				)
			{
				j = trg->PlayerStatus();
				trgtype = trg->PlayerType();
			}else
			{
				j = trg->truestatus;
				trgtype = trg->truetargtype;
				if (	j>Target::TS_NEARLYDESTROYED
				&& (trgtype==Target::TT_CHAINHOME || trgtype==Target::TT_CHAINLOW)
				&& 	TargetRadarPtr(Node_Data[uid])->mobileunit
				)
				j=Target::TS_FLAG4;
			}
			if	(j == Target::TS_FLAG_UNKNOWN)
				return RESSTRING(TT_UNKNOWN);
			else if (j == Target::TS_FLAG4)
				return RESSTRING(SHP_RADTRK);
			else
			{
				if		(j >= Target::TS_NEARLYDESTROYED)		j = 3;
				elseif	(j>Target::TS_BADDAMAGE)				j=2;
				elseif	(j>Target::TS_LIGHTDAMAGE)				j=1;
				else											j=0;
				return RESLIST(UNDAMAGED, j);
			}
		}else
				return "";
	return "";
}
void	CSupply::ReDraw(int	numoftargets)
{
	CRListBox* rlistbox;
	rlistbox=GETDLGITEM(IDC_RLISTBOXCTRL1);
	rlistbox->Clear();

   if (RFullPanelDial::gameside == RFullPanelDial::SIDE_LW)
   {
		rlistbox->AddString(RESSTRING(TARGETS),0);
   }else
   {
		rlistbox->AddString(RESSTRING(ASSETS),0);
   }

 	rlistbox->AddString(RESSTRING(TYPE),1);
  	rlistbox->AddString(RESSTRING(STATUS),2);



	for (int i = 0; i < numoftargets; i++)
	{
		rlistbox->AddString(GetTargName((UniqueID)dr->target[i].target),0);

		int j;
		j= Node_Data[(UniqueID)dr->target[i].target].PlayerType();
 		rlistbox->AddString(RESLIST(TT_AS_KNOWN, j),1);

		rlistbox->AddString(bobTargetStatus((UniqueID)dr->target[i].target),2);
	}

	   
}

BOOL CSupply::OnInitDialog() 
{
	CDialog::OnInitDialog();
	
	int	numoftargets = FillPanel( panel);
	ReDraw(numoftargets);

	ReDrawButtons();
	
	return TRUE;
}

BEGIN_EVENTSINK_MAP(CSupply, CDialog)
	ON_EVENT(CSupply, IDC_SORTCOMBO, 1 , OnTextChangedSortcombo, VTS_BSTR VTS_I2)
	ON_EVENT(CSupply, IDC_RLISTBOXCTRL1, 1 , OnSelectRlistboxctrl1, VTS_I4 VTS_I4)
	ON_EVENT(CSupply, IDC_AUTHORISE, 1 , OnClickedAuthorise, VTS_NONE)
	ON_EVENT(CSupply, IDC_RBUTTONDETAILS, 1 , OnClickedRbuttondetails, VTS_NONE)
	ON_EVENT(CSupply, IDC_RBUTTONAUTHORISE, 1 , OnClickedRbuttonauthorise, VTS_NONE)
END_EVENTSINK_MAP()

void CSupply::OnClickedDossier() 
{
}

void CSupply::OnTextChangedSortcombo(LPCTSTR text, short index) 
{

}

void CSupply::OnSelectRlistboxctrl1(long row, long column) 
{
	if (row!=0)
		currrow=row-1;	
	ReDrawButtons();
}

void CSupply::OnClickedAuthorise() 
{

		OnOK();
	
}

void CSupply::OnClose() 
{
	
	CDialog::OnClose();
}

void CSupply::OnClickedRbuttondetails() 
{
#ifndef	BOB_DEMO_VER

	if  (		(currrow != -1)
			&&	(dr->target[currrow].target != UID_NULL)
		)
	{
		m_pView->ZoomToUID(dr->target[currrow].target,m_pView->m_zoom);
		m_pView->m_mapdlg.ResetIcon(dr->target[currrow].target);
		MainToolBar().OpenDossier(dr->target[currrow].target);
		OnOK();

	}
#endif
	
}

void CSupply::OnClickedRbuttonauthorise() 
{
#ifndef	BOB_DEMO_VER
 	if (		(RFullPanelDial::gameside == RFullPanelDial::SIDE_LW)
			&&	(currrow != -1)
		)
	{
		
		int packnum=Todays_Packages_NewPackage(dr->target[currrow].target,MMC.directives.lw.userprofiles[Directives::LW::ATTACK]);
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

#if defined(BOB_LINUX)
#include "BOBSCRMAP.H"
static int g_bobTrgOpen = 0;
static const int kTrgPanels[6] = { Target::TT_FIGHTERAF, Target::TT_DOCKS, Target::TT_CHAINHOME, Target::TT_CONVOY, Target::TT_LONDON, Target::TT_SPITASSEMBLY };
static int bobTrgAlive(void) { return g_bobTrgOpen && MainToolBar().LoggedChild(CMainToolbar::ASSETLIST) != NULL; }
static void bobTrgClose(void)
{
	bsLog("targetlist: closed by the player -> the toolbar's own close", "");
	g_bobTrgOpen = 0;
	if (MainToolBar().LoggedChild(CMainToolbar::ASSETLIST)) MainToolBar().CloseLoggedChild(CMainToolbar::ASSETLIST);
}
static bool bobTrgCanAuthorise(void) { return RFullPanelDial::gameside == RFullPanelDial::SIDE_LW && !Node_Data.GotBadWeatherPeriod(); }
static std::string bobTrgJson(void)
{
	bool lw = RFullPanelDial::gameside == RFullPanelDial::SIDE_LW;
	BobScrTbl t;
	std::string intro = lw ? "A shows the target on the map with its details (the list closes)." : "A shows the asset on the map with its details (the list closes).";
	if (lw && !bobTrgCanAuthorise()) intro += " No raids can be authorized in this weather.";
	t.begin(lw ? "lw" : "raf", lw ? bsS(RESSTRING(TARGETLIST)).c_str() : bsS(RESSTRING(ASSETLIST)).c_str(), bsS(GetDateName((int)MMC.currdate, DATE_LONG)).c_str(), intro.c_str(), true);
	const int ids[6] = { IDS_AIRFIELDS, IDS_DOCKS, IDS_RADARSTATIONS, IDS_CONVOYS, IDS_LONDON, IDS_FACTORIES };
	static LWDirectivesResults::TargetList tl[LWDirectivesResults::MAX_TARGETS];
	int total = 0;
	for (int p = 0; p < 6; p++) {
		std::vector<std::pair<std::string, std::string> > c;
		c.push_back(std::make_pair("target", bsS(lw ? RESSTRING(TARGETS) : RESSTRING(ASSETS))));
		c.push_back(std::make_pair("type", bsS(RESSTRING(TYPE))));
		c.push_back(std::make_pair("status", bsS(RESSTRING(STATUS))));
		t.tab(bsS(LoadResString(ids[p])).c_str(), c, std::vector<bool>(3, false));
		int s0, s1;
		bobTargetBands(kTrgPanels[p], s0, s1);
		int n = LWDirectivesResults::FillTargetList(tl, s0, s1, kTrgPanels[p]);
		for (int i = 0; i < n && i < 400; i++) {
			UniqueID uid = (UniqueID)tl[i].target;
			std::vector<std::string> cells;
			cells.push_back(bsS(GetTargName(uid)));
			cells.push_back(bsS(RESLIST(TT_AS_KNOWN, Node_Data[uid].PlayerType())));
			cells.push_back(bsS(bobTargetStatus(uid)));
			t.row((long)uid, cells);
			total++;
		}
	}
	std::string j = t.end();
	if (lw && bobTrgCanAuthorise() && !j.empty() && j[j.size() - 1] == '}')
		j.insert(j.size() - 1, ",\"actions\":[{\"key\":\"authorize\",\"label\":\"Authorize\"}]");
	return j;
}
static void bobTrgEvent(void)
{
	std::string kind = bob_scr_event_str("kind");
	long id = bob_scr_event_int("id", -1);
	if (kind == "open" && id > 0) {
		UniqueID uid = (UniqueID)id;
		g_bobTrgOpen = 0;
		bob_scr_withdraw();
		if (MainToolBar().LoggedChild(CMainToolbar::ASSETLIST)) MainToolBar().CloseLoggedChild(CMainToolbar::ASSETLIST);
		RDialog::m_pView->ZoomToUID(uid, RDialog::m_pView->m_zoom);
		RDialog::m_pView->m_mapdlg.ResetIcon(uid);
		MainToolBar().OpenDossier(uid);
		bsLog("targetlist: open -> Details (ZoomToUID, OpenDossier)", "uid=" + bsI(id) + " " + bsS(GetTargName(uid)));
	} else if (kind == "action" && bob_scr_event_str("key") == "authorize" && id > 0) {
		if (!bobTrgCanAuthorise()) { bsLog("targetlist: authorize refused (not the Luftwaffe, or bad weather: the page hides the button)", bsI(id)); return; }
		int packnum = Todays_Packages_NewPackage((UniqueID)id, MMC.directives.lw.userprofiles[Directives::LW::ATTACK]);
		bsLog("targetlist: authorize -> Todays_Packages_NewPackage", "uid=" + bsI(id) + " pack=" + bsI(packnum));
		if (packnum < 0)
			RDialog::RMessageBox(IDS_WARNING, IDS_NOAIRCRAFTAVAIL, NULL, NULL, IDS_CONTINUE);
		else {
			Todays_Packages[packnum].CalcRoutePositionsAndTime();
			g_bobTrgOpen = 0;
			bob_scr_withdraw();
			MainToolBar().OnClickedMissionfolder();
			Todays_Packages.InvalidateRoute(&Todays_Packages[packnum], true, true);
		}
	} else if (kind != "tab") bsLog("targetlist: unknown event ignored", kind);
}
void bob_scr_targetlist_open(void)
{
	if (!bob_scr_wanted() || RDialog::m_pView->m_currentpage != 0 || !bob_scr_listed("targetlist")) return;
	std::string j = bobTrgJson();
	g_bobTrgOpen = 1;
	if (bob_scr_open_live("targetlist", j, bobTrgClose, bobTrgEvent, bobTrgJson, bobTrgAlive))
		bsLog("targetlist: sent", bsI((long)j.size()) + " bytes, " + BobScrTbl::lastTabs());
	else
		g_bobTrgOpen = 0;
}
#endif

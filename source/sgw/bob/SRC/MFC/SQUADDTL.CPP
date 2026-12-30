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
#include "../H/SQUADDTL.H"

#ifdef _DEBUG
#ifndef THIS_FILE_DEFINED
#undef THIS_FILE
static char THIS_FILE[] = __FILE__;
#endif
#endif

RDialog*	SquadronDetails::Make()
{
	return
		MakeTopDialog(::Place(POSN_CENTRE,POSN_CENTRE),
			DialBox(FIL_D_SQUADDETAILS,new SquadronDetails((SquadNum)0))
			);
		
}


SquadronDetails::SquadronDetails(SquadNum squadnum, CWnd* pParent )
	: RowanDialog(SquadronDetails::IDD, pParent)
{
	sqnum = squadnum;
}


void SquadronDetails::DoDataExchange(CDataExchange* pDX)
{
	CDialog::DoDataExchange(pDX);
	DDX_Control(pDX, IDC_RSTATICLDR, m_IDC_RSTATICLDR);
	DDX_Control(pDX, IDC_RSTATICLDRMORALE, m_IDC_RSTATICLDRMORALE);
	DDX_Control(pDX, IDC_RSTATICACTYPE, m_IDC_RSTATICACTYPE);
	DDX_Control(pDX, IDC_RSTATICACAVAIL, m_IDC_RSTATICACAVAIL);
	DDX_Control(pDX, IDC_RSTATICACTIVITY, m_IDC_RSTATICACTIVITY);
	DDX_Control(pDX, IDC_RSTATICAIRFIELD, m_IDC_RSTATICAIRFIELD);
	DDX_Control(pDX, IDC_RSTATICATKPATT, m_IDC_RSTATICATKPATT);
	DDX_Control(pDX, IDC_RSTATICCR, m_IDC_RSTATICCR);
	DDX_Control(pDX, IDC_RSTATICFORMATION, m_IDC_RSTATICFORMATION);
	DDX_Control(pDX, IDC_RSTATICNOPILOTS, m_IDC_RSTATICNOPILOTS);
	DDX_Control(pDX, IDC_RSTATICSQUADMORALE, m_IDC_RSTATICSQUADMORALE);
	DDX_Control(pDX, IDC_RSTATICSQUADSTATUS, m_IDC_RSTATICSQUADSTATUS);
	DDX_Control(pDX, IDC_RBUTTONSQUADRON, m_IDC_RBUTTONSQUADRON);
	DDX_Control(pDX, IDC_RSTATICCTRL53, m_IDC_RSTATICCTRL53);
	DDX_Control(pDX, IDC_RSTATICCTRL54, m_IDC_RSTATICCTRL54);
	DDX_Control(pDX, IDC_RSTATICCTRL70, m_IDC_RSTATICCTRL70);
	DDX_Control(pDX, IDC_RSTATICCTRL71, m_IDC_RSTATICCTRL71);
	DDX_Control(pDX, IDC_RCOMBOREQUIRED, m_IDC_RCOMBOREQUIRED);
	DDX_Control(pDX, IDC_RCOMBOAIRFIELD, m_IDC_RCOMBOAIRFIELD);
	DDX_Control(pDX, IDC_RCOMBOGROUP, m_IDC_RCOMBOGROUP);
	DDX_Control(pDX, IDC_RSTATICMOVETO, m_IDC_RSTATICMOVETO);
	DDX_Control(pDX, IDC_RBUTTONAIRFIELD, m_IDC_RBUTTONAIRFIELD);
}


BEGIN_MESSAGE_MAP(SquadronDetails, CDialog)
		ON_MESSAGE( WM_SELECTTAB, OnSelectTab)

END_MESSAGE_MAP()

void	SquadronDetails::OnSelectTab()
{
	Refresh();
}

BOOL SquadronDetails::OnInitDialog() 
{
	CDialog::OnInitDialog();

	

	CRButton*	but;
	CRStatic*   s;



	Squadron* sq = &Node_Data[sqnum];


	if (sqnum>=SQ_LW_START)
	{
		CRCombo* combo;
 		combo=GETDLGITEM(IDC_RCOMBOGROUP);
		combo->ShowWindow(false);
 		combo=GETDLGITEM(IDC_RCOMBOAIRFIELD);
		combo->ShowWindow(false);
		combo=GETDLGITEM(IDC_RCOMBOREQUIRED);
		combo->ShowWindow(false);
		 s=GETDLGITEM(IDC_RSTATICMOVETO);
		 s->ShowWindow(SW_HIDE);
		 s=GETDLGITEM(IDC_RSTATICCTRL53);
		 s->ShowWindow(SW_HIDE);
		 s=GETDLGITEM(IDC_RSTATICCTRL54);
		 s->ShowWindow(SW_HIDE);
		 s=GETDLGITEM(IDC_RSTATICCTRL70);
		 s->ShowWindow(SW_HIDE);
		 s=GETDLGITEM(IDC_RSTATICCTRL71);
		 s->ShowWindow(SW_HIDE);
		 s=GETDLGITEM(IDC_RSTATICCR);
		 s->ShowWindow(SW_HIDE);
		 s=GETDLGITEM(IDC_RSTATICATKPATT);
		 s->ShowWindow(SW_HIDE);
		 s=GETDLGITEM(IDC_RSTATICFORMATION);
		 s->ShowWindow(SW_HIDE);
		 but=GETDLGITEM(IDC_RBUTTONAIRFIELD);
		 but->ShowWindow(SW_SHOW);
	}else
	{
		TargetFighterField* af = Node_Data[Node_Data[sqnum].homeairfield];

	 	TargetSectorField* sectorfield = af->getsectoraf();


		CRCombo* combo;
		if (sectorfield->groupname == IDS_GROUP_13)
		{
			combo=GETDLGITEM(IDC_RCOMBOREQUIRED);
			combo->ShowWindow(false);
			s=GETDLGITEM(IDC_RSTATICCTRL53);
			s->ShowWindow(SW_HIDE);
			s=GETDLGITEM(IDC_RSTATICCTRL54);
			s->ShowWindow(SW_HIDE);
			s=GETDLGITEM(IDC_RSTATICCR);
			s->ShowWindow(SW_HIDE);
		}else
		{
			combo=GETDLGITEM(IDC_RCOMBOREQUIRED);
			combo->ShowWindow(true);
			s=GETDLGITEM(IDC_RSTATICCTRL53);
			s->ShowWindow(SW_SHOW);
			s=GETDLGITEM(IDC_RSTATICCTRL54);
			s->ShowWindow(SW_SHOW);
			s=GETDLGITEM(IDC_RSTATICCR);
			s->ShowWindow(SW_SHOW);
		}
 		combo=GETDLGITEM(IDC_RCOMBOGROUP);
		combo->ShowWindow(true);
 		combo=GETDLGITEM(IDC_RCOMBOAIRFIELD);
		combo->ShowWindow(true);
		s=GETDLGITEM(IDC_RSTATICMOVETO);
		s->ShowWindow(SW_SHOW);
		s=GETDLGITEM(IDC_RSTATICCTRL70);
		s->ShowWindow(SW_HIDE);
		s=GETDLGITEM(IDC_RSTATICCTRL71);
		s->ShowWindow(SW_HIDE);
		s=GETDLGITEM(IDC_RSTATICATKPATT);
		s->ShowWindow(SW_HIDE);
		s=GETDLGITEM(IDC_RSTATICFORMATION);
		s->ShowWindow(SW_HIDE);
		but=GETDLGITEM(IDC_RBUTTONAIRFIELD);
		but->ShowWindow(SW_HIDE);
		if (((BritSquadron*)sq)->moveto)
		{
			movedalready = true;
			group = FindAirfieldGroup(((BritSquadron*)sq)->moveto);

		}
		else
		{
			movedalready = false;
			group = FindAirfieldGroup(Node_Data[sqnum].homeairfield);
		}
	}

	
	but=GETDLGITEM(IDC_RBUTTONSQUADRON);
	SquadronBase*	sqentry;
	sqentry = Squad_Diary.FindLast(sqnum);
	if (sqentry)
	{
		but->SetForeColor(RGB(255,255,0));
		but->SetDisabled(false);
		but->SetBackColor(RGB(255,255,0));
	}else
	{
		but->SetForeColor(RGB(160,160,0));
		but->SetBackColor(RGB(160,160,0));
		but->SetDisabled(true);
	}



	s=GETDLGITEM(IDC_RSTATICLDR);
	s->SetString(LoadResString(sq->leadername));

	UByte morale = sq->leadermorale/MORALE_STAGE;
	s=GETDLGITEM(IDC_RSTATICLDRMORALE);
	s->SetString(RESLIST(MORALE_ROCKBOTTOM, morale));

	s=GETDLGITEM(IDC_RSTATICACTYPE);
	int actype= sq->AcType();
	s->SetString(RESLIST(SPIT_A, actype));

	s=GETDLGITEM(IDC_RSTATICACAVAIL);
	s->SetString(CSprintf("%i (%i)", sq->acavail, sq->acavail + sq->acquickrepairable + sq->acslowrepairable));

	s=GETDLGITEM(IDC_RSTATICACTIVITY);
	s->SetString(RESSTRING(L_READY));

	s=GETDLGITEM(IDC_RSTATICAIRFIELD);
	s->SetString(GetTargName(sq->homeairfield));

	s=GETDLGITEM(IDC_RSTATICATKPATT);
	s->SetString(RESSTRING(LINEABREAST));

	s=GETDLGITEM(IDC_RSTATICCR);
	s->SetString(RESLIST(PS_SPARE,sq->totestatus));

	CRCombo* combo;
	combo=GETDLGITEM(IDC_RCOMBOREQUIRED);


	if (sq->totestatus == Profile::PS_AIRFIELDOUT)
		combo->Clear()->RESCOMBO(NOORDER,2)->
					SetIndex(0);
	else
	if (sq->totestatus >= Profile::PS_PLANNING)
		combo->Clear()->RESCOMBO(INAIR,1)->
					SetIndex(0);
	else
		combo->Clear()->RESCOMBO(NOORDER,5)->
					SetIndex(0);

	
	s=GETDLGITEM(IDC_RSTATICFORMATION);
	s->SetString(RESSTRING(VIC));

	s=GETDLGITEM(IDC_RSTATICNOPILOTS);
	s->SetString(CSprintf("%i", sq->pilotsavail));


	morale = sq->averagemorale/MORALE_STAGE;

	s=GETDLGITEM(IDC_RSTATICSQUADMORALE);
	s->SetString(RESLIST(MORALE_ROCKBOTTOM, morale));

	s=GETDLGITEM(IDC_RSTATICSQUADSTATUS);

	s->SetString(RESLIST(CATEGORYA, sq->Category()));


	afindex =0;
	Refresh();


	return TRUE;
}



bool SquadronDetails::CheckSatellites(int sectorindex, UniqueID afuid)
{
	TargetFighterField* af = &Node_Data.sectorlist[sectorindex];
	bool affound = false;

	while ((af = af->nextsatelite())!= NULL)
	{
	   if (af->uid== afuid)
	   {
		  affound = true;
		  break;
	   }
	 }

	return (affound);
}
int SquadronDetails::FindAirfieldGroup(UniqueID afuid)
{
	int i = 0;
	int group = 11;
	while (Node_Data.sectorlist[i].uid != UID_NULL)
	{
		if (Node_Data.sectorlist[i].uid == 	afuid)
		{
			group = Node_Data.sectorlist[i].groupname;
			break;
		}
		if (CheckSatellites(i, afuid))
		{
			group = Node_Data.sectorlist[i].groupname;
			break;
		}

		i++;
		
	}
	return(group);
}
int SquadronDetails::FillAirfieldList()
{
	int index = -1;
	int i = 0;
	int j;
	while (i < MAX_AF)
	{
		Airfields[i] = UID_NULL;
		i++;
	}

	j = 0;
	i = 0;
	TargetFighterField* af;
	af = Node_Data[Node_Data[sqnum].homeairfield];
 	TargetSectorField* homesectorfield = af->getsectoraf();
	TargetFighterField* trgaf;
 	TargetSectorField* trgsectraf;


	bool movementoutofsectorallowed = true;
	if (Node_Data.SquadsInSector(homesectorfield) <= homesectorfield->minsquadsinsector)
		movementoutofsectorallowed = false;

	while ((i < (MAX_AF-1)) && (Node_Data.sectorlist[i].uid != UID_NULL) )
	{
		if (Node_Data.sectorlist[i].groupname == group)
		{
			af = &Node_Data.sectorlist[i];
			int squadsinsector = Node_Data.SquadsInSector(af);

		   	Squadron* sq = &Node_Data[sqnum];

			if (((BritSquadron*)sq)->moveto != NULL)
			{

				trgaf = Node_Data[((BritSquadron*)sq)->moveto];
				trgsectraf = trgaf->getsectoraf();

				if (af == trgsectraf)
					  squadsinsector--;
			}
			
			if  (		(	(		(squadsinsector	< ((TargetSectorField*)af)->maxsquadsinsector)
								&&	(movementoutofsectorallowed)
									
							)
							||
							(((BritSquadron*)sq)->moveto != UID_NULL)
						)
					||	(homesectorfield == af)
				)
			{
				int squadatfield = Node_Data.SquadsAtField(af->uid);
				if (af->uid == ((BritSquadron*)sq)->moveto)
					 squadatfield--;
				if (		(squadatfield < af->maxsquads)
						||	(af->uid  == Node_Data[sqnum].homeairfield)
					)
				{
			 		Airfields[j] = af->uid;
					if (Airfields[j]  == ((BritSquadron*)sq)->moveto)
						index = j;
					j++;
				}
				while ((af = af->nextsatelite())!= NULL)
				{
					squadatfield = Node_Data.SquadsAtField(af->uid);
 				if (af->uid == ((BritSquadron*)sq)->moveto)
					 squadatfield--;

					if (		(squadatfield < af->maxsquads)
							||	(af->uid  == Node_Data[sqnum].homeairfield)
						)
					{
						Airfields[j]= af->uid;
						if (Airfields[j]  == ((BritSquadron*)sq)->moveto)
							index = j;
						j++;
					}
				}
			}
		}
		i++;
	}
	Airfields[j] = UID_NULL;
	return (index);
}


void SquadronDetails::Refresh()
{
	CRStatic*   s;

	if (sqnum<SQ_LW_START)
	{
		CRCombo* combo;
 		combo=GETDLGITEM(IDC_RCOMBOGROUP);
		combo->ShowWindow(true);
		combo->Clear()->RESCOMBO(10,4);
		 s=GETDLGITEM(IDC_RSTATICMOVETO);
		 s->ShowWindow(SW_SHOW);
		
		int i = group - IDS_GROUP_10;
		combo->SetIndex(i);

		int index = FillAirfieldList();
		if (movedalready)
			afindex = index;

 		combo=GETDLGITEM(IDC_RCOMBOAIRFIELD);
		combo->ShowWindow(true);
		combo->Clear();
		if (Airfields[0] == UID_NULL)
		{
			combo->AddString(RESSTRING(NONEAVAIL));
			combo->SetIndex(0);
		}else
		{
			int af =0 ;
			combo->AddString(RESSTRING(SELECTAIRFIELD));
			while (Airfields[af] != UID_NULL)
			{
				TargetSectorField* afield;
	 			CString afstring = GetTargName(Airfields[af++]);
				combo->AddString(afstring);
			}
			Squadron* sq = &Node_Data[sqnum];

			if (((BritSquadron*)sq)->moveto != NULL) 
				combo->SetIndex(afindex+1);
			else
				combo->SetIndex(0);
		}
		 s=GETDLGITEM(IDC_RSTATICMOVETO);
		 s->ShowWindow(SW_SHOW);
 	}

}

BEGIN_EVENTSINK_MAP(SquadronDetails, CDialog)
	ON_EVENT(SquadronDetails, IDC_RBUTTONSQUADRON, 1 , OnClickedRbuttonsquadron, VTS_NONE)
	ON_EVENT(SquadronDetails, IDC_RBUTTONAIRFIELD, 1 , OnClickedRbuttonairfield, VTS_NONE)
	ON_EVENT(SquadronDetails, IDC_RCOMBOREQUIRED, 1 , OnTextChangedRcomborequired, VTS_BSTR VTS_I2)
	ON_EVENT(SquadronDetails, IDC_RCOMBOGROUP, 1 , OnTextChangedRcombogroup, VTS_BSTR VTS_I2)
	ON_EVENT(SquadronDetails, IDC_RCOMBOAIRFIELD, 1 , OnTextChangedRcomboairfield, VTS_BSTR VTS_I2)
END_EVENTSINK_MAP()

void SquadronDetails::OnClickedRbuttonsquadron() 
{
#ifndef	BOB_DEMO_VER

	MainToolBar().OpenDiary(sqnum);
#endif	
}

void SquadronDetails::OnClickedRbuttonairfield() 
{
#ifndef	BOB_DEMO_VER

	Squadron* sq = &Node_Data[sqnum];

	m_pView->ZoomToUID(UniqueID(sq->homeairfield),m_pView->m_zoom);
 	if (RFullPanelDial::gameside == RFullPanelDial::SIDE_LW)
	   		MainToolBar().OpenDossier(UniqueID(sq->homeairfield));
#endif
}
void SquadronDetails::OnTextChangedRcomborequired(LPCTSTR Caption, short index) 
{
#ifndef	BOB_DEMO_VER

		Squadron* sq = &Node_Data[sqnum];
	UByte status = -1;
	int time = 3;
	switch (index)
	{
		case	0:
		{
			break;
		}
		case	1:
		{
			status = Profile::PS_OFFBASE;
			break;
		}
		case	2:
		{
			status = Profile::PS_ORDER_30;
			if (sq->totestatus == Profile::PS_SPARE)
				time = 0;
			break;
		}
		case	3:
		{
			status = Profile::PS_ORDER_5;
			if (sq->totestatus == Profile::PS_SPARE)
				time = 720;
			else if (sq->totestatus < Profile::PS_ORDER_5)
				time = 75;
			break;
		}
		case	4:
		{
			status = Profile::PS_ORDER_2;
			if (sq->totestatus < Profile::PS_ORDER_30)
				time = 720;
			else if (sq->totestatus < Profile::PS_ORDER_5)
				time = 75;
			else if (sq->totestatus < Profile::PS_ORDER_2)
				time = 9;
			break;
		}
	}
	if (status != -1)
	{
		switch (status)
		{
		case  Profile::PS_SPARE:
			Node_Data.intel.AddMessage(IntelMsg::MED_MANAGEMENT_MAN,AS_NOTSWITCH,SCRIPT_ORDERSRELEASED,sq->homeairfield,UID_NULL,TargetIndexes(sq->squadron,sq->ACTotal()));
		break;
		case  Profile::PS_ORDER_30:
			Node_Data.intel.AddMessage(IntelMsg::MED_MANAGEMENT_MAN,AS_NOTSWITCH,SCRIPT_ORDERS30MINS,sq->homeairfield,UID_NULL,TargetIndexes(sq->squadron,sq->ACTotal()));
		break;
		case  Profile::PS_ORDER_5:
			Node_Data.intel.AddMessage(IntelMsg::MED_MANAGEMENT_MAN,AS_NOTSWITCH,SCRIPT_ORDERSREADINESS,sq->homeairfield,UID_NULL,TargetIndexes(sq->squadron,sq->ACTotal()));
		break;
		case  Profile::PS_ORDER_2:
			Node_Data.intel.AddMessage(IntelMsg::MED_MANAGEMENT_MAN,AS_NOTSWITCH,SCRIPT_ORDERSSTANDBY,sq->homeairfield,UID_NULL,TargetIndexes(sq->squadron,sq->ACTotal()));
		break;
		}
		BritSquadronPtr(sq)->totetimer = time;
		sq->totestatus = status;
	}
#endif
}

void SquadronDetails::OnTextChangedRcombogroup(LPCTSTR Caption, short index) 
{
	group = IDS_GROUP_10 + index;
	afindex = 0;
	Refresh();

}

void SquadronDetails::OnTextChangedRcomboairfield(LPCTSTR Caption, short index) 
{
		Squadron* sq = &Node_Data[sqnum];
		if (index > 0)
		{
			((BritSquadron*)sq)->moveto = Airfields[index-1];
		 	afindex = FillAirfieldList();
			Refresh();

		}
	
}
bool HistSquadNotYetOperational(int sq);
void NodeData::SetRAFReadiness()
{
	FillRAFStrengthInfo(true);
	int i = 0;
	while (		(Node_Data.squadron[i].squadron != SQ_ZERO)
		  )
	{
		if (HistSquadNotYetOperational((int)Node_Data.squadron[i].squadron))
		{
			Node_Data.squadron[i].totestatus = Profile::PS_OFFBASE;
			i++;
			continue;
		}

		int minac, minpilot, mincat;
		if (Todays_Packages.britishisauto)
		{
			minac = 6;
			minpilot = 6;
			mincat = 2;
		}else
		{
			minac = MMC.directives.raf.current.restifavailbelow;
			minpilot = MMC.directives.raf.current.restifavailbelow;
			mincat = MMC.directives.raf.current.restifcatbelow;
		}


		if (	(		(Node_Data.squadron[i].pilotsavail < minpilot)
					||	(Node_Data.squadron[i].acavail < minac)
					||	(Node_Data.squadron[i].Category() >= mincat)
				)
				&&
				(		(RAFstrengthinfo[RAFTOTAL].acready > 100)
				)
		   )
		{
			Node_Data.squadron[i].totestatus = Profile::PS_OFFBASE;
		}
		else 
			if (	Node_Data.squadron[i].homeairfield!=UID_AF_NEWCASTLE
				&&	Node_Data[Node_Data.squadron[i].homeairfield].truestatus<Target::TS_NEARLYDESTROYED
				&&  TargetFighterFieldPtr(Node_Data[Node_Data.squadron[i].homeairfield])->subdamagelevels[TargetFighterField::SDL_RUNWAY]<Target::TS_NEARLYDESTROYED
				) 
			{
				Node_Data.squadron[i].totestatus = Profile::PS_ORDER_5;
				Node_Data.squadron[i].totetimer = 60;
			}
		i++;
	 }
	FillRAFStrengthInfo(true);

}
void NodeData::SetRAFReadiness(Profile::PackageStatus ps)
{
	{
		int i = 0;
		while (		(Node_Data.squadron[i].squadron != SQ_ZERO)
			  )
		{
			if (!HistSquadNotYetOperational((int)Node_Data.squadron[i].squadron))
				Node_Data.squadron[i].totestatus = ps;
			i++;
		}
							  
	}


}

#include "BOBSCRMAP.H"
void bob_scr_raflist_reopen(void);
void bob_scr_lwlist_reopen(void);
static SquadronDetails* g_bobSqd = NULL;
static int g_bobSqdReturn = 0;
static int bobSqdAlive(void) { return g_bobSqd != NULL && MainToolBar().LoggedChild(CMainToolbar::ACDOSSIER) != NULL; }
static std::string bobSqdRefresh(void) { return g_bobSqd ? g_bobSqd->BobScrJson() : std::string(); }
static void bobSqdGone(void)
{
	SquadronDetails* d = g_bobSqd; g_bobSqd = NULL;
	if (d) delete d;
}
static void bobSqdEvent(void)
{
	if (!g_bobSqd) return;
	if (bob_scr_event_str("kind") == "button") { g_bobSqd->BobScrButton(bob_scr_event_str("key").c_str()); return; }
	if (bob_scr_event_str("kind") != "set") { bsLog("squadrondetails: unknown event ignored", bob_scr_event_str("kind")); return; }
	g_bobSqd->BobScrSet(bob_scr_event_str("key").c_str(), bob_scr_event_int("value", 0));
}
static void bobSqdClose(void)
{
	int back = g_bobSqdReturn;
	bsLog("squadrondetails: closed by the player", back == 1 ? "-> the RAF list" : back == 2 ? "-> the Luftwaffe list" : "");
	bobSqdGone();
	if (back != 3) MainToolBar().CloseLoggedChild(CMainToolbar::ACDOSSIER);
	if (back == 1) bob_scr_raflist_reopen(); else if (back == 2) bob_scr_lwlist_reopen();
}

void SquadronDetails::BobScrInit()
{
	if (sqnum < SQ_LW_START) {
		Squadron* sq = &Node_Data[sqnum];
		if (((BritSquadron*)sq)->moveto) { movedalready = true; group = FindAirfieldGroup(((BritSquadron*)sq)->moveto); }
		else { movedalready = false; group = FindAirfieldGroup(Node_Data[sqnum].homeairfield); }
	} else { movedalready = false; group = IDS_GROUP_10; }
	afindex = 0;
}

std::string SquadronDetails::BobScrJson()
{
	Squadron* sq = &Node_Data[sqnum];
	bool lw = sqnum >= SQ_LW_START;
	bool editable = !lw;
	BobScrForm f;
	std::string title = bsS(sq->SubName()) + " " + bsS(RESSTRING(SQUADRON));
	f.begin(lw ? "lw" : "raf", editable, bsS(GetDateName((int)MMC.currdate, DATE_LONG)).c_str(), title.c_str(),
		editable ? "Left and Right change the orders. Close goes back to the list." : "Read only. Close goes back to the list.");
	f.section("Squadron");
	UByte lm = sq->leadermorale / MORALE_STAGE, am = sq->averagemorale / MORALE_STAGE;
	f.info("Leader", (bsS(LoadResString(sq->leadername)) + ", morale " + bsS(RESLIST(MORALE_ROCKBOTTOM, lm))).c_str());
	f.info("Squadron morale", bsS(RESLIST(MORALE_ROCKBOTTOM, am)).c_str());
	f.info("Aircraft", (bsS(RESLIST(SPIT_A, sq->AcType())) + ", " + bsI(sq->acavail) + " ready (" + bsI(sq->acavail + sq->acquickrepairable + sq->acslowrepairable) + " with repairs)").c_str());
	f.info("Base", bsS(GetTargName(sq->homeairfield)).c_str());
	f.info("Pilots", (bsI(sq->pilotsavail) + " pilots, category " + std::string(1, (char)(sq->Category() + 'A'))).c_str());
	if (editable) {
		f.section("Orders");
		TargetFighterField* af = Node_Data[Node_Data[sqnum].homeairfield];
		TargetSectorField* sector = af->getsectoraf();
		f.info("Current readiness", bsS(RESLIST(PS_SPARE, sq->totestatus)).c_str());
		if (sector->groupname == IDS_GROUP_13) {
			f.info("Readiness orders", "Not given to 13 Group squadrons.");
		} else {
			int n, first;
			if (sq->totestatus == Profile::PS_AIRFIELDOUT) { n = 2; first = 0; }
			else if (sq->totestatus >= Profile::PS_PLANNING) { n = 1; first = 0; }
			else { n = 5; first = 0; }
			std::vector<std::string> opt;
			for (int i = 0; i < n; i++) opt.push_back(bsS(first == 0 && n == 1 ? RESLIST(INAIR, i) : RESLIST(NOORDER, i)));
			if (n == 1) f.info("Readiness orders", opt[0].c_str());
			else {
				std::vector<const char*> p; for (size_t i = 0; i < opt.size(); i++) p.push_back(opt[i].c_str());
				f.choice("readiness", "Readiness orders", 0, &p[0], n);
			}
		}
		std::vector<std::string> g;
		for (int i = 0; i < 4; i++) g.push_back(bsS(RESLIST(10, i)));
		const char* gp[4] = { g[0].c_str(), g[1].c_str(), g[2].c_str(), g[3].c_str() };
		int gi = group - IDS_GROUP_10; if (gi < 0) gi = 0; if (gi > 3) gi = 3;
		f.choice("group", "Move to group", gi, gp, 4);
		int idx = FillAirfieldList();
		if (Airfields[0] == UID_NULL) f.info("Move to airfield", bsS(RESSTRING(NONEAVAIL)).c_str());
		else {
			std::vector<std::string> a; a.push_back(bsS(RESSTRING(SELECTAIRFIELD)));
			for (int k = 0; Airfields[k] != UID_NULL; k++) a.push_back(bsS(GetTargName(Airfields[k])));
			std::vector<const char*> p; for (size_t i = 0; i < a.size(); i++) p.push_back(a[i].c_str());
			int cur = ((BritSquadron*)sq)->moveto ? (idx >= 0 ? idx + 1 : 0) : 0;
			f.choice("move", "Move to airfield", cur, &p[0], (int)a.size());
		}
	}
	std::string j = f.end();
	if (!j.empty() && j[j.size() - 1] == '}') j.insert(j.size() - 1, ",\"buttons\":[{\"key\":\"sqdiary\"},{\"key\":\"airfield\"}]");
	return j;
}

void SquadronDetails::BobScrButton(const char* key)
{
	std::string k = key;
	if (k == "sqdiary") { OnClickedRbuttonsquadron(); bsLog("squadrondetails: button -> OnClickedRbuttonsquadron (the diary)", "squadron=" + bsI((long)sqnum)); }
	else if (k == "airfield") { OnClickedRbuttonairfield(); bsLog("squadrondetails: button -> OnClickedRbuttonairfield", "airfield=" + bsI((long)Node_Data[sqnum].homeairfield)); }
	else bsLog("squadrondetails: unknown button ignored", k);
}

void SquadronDetails::BobScrSet(const char* key, long v)
{
	std::string k = key;
	Squadron* sq = &Node_Data[sqnum];
	if (sqnum >= SQ_LW_START) { bsLog("squadrondetails: a Luftwaffe squadron is read only; event ignored", k); return; }
	if (k == "readiness") {
		OnTextChangedRcomborequired("", (short)v);
		bsLog("squadrondetails: readiness -> OnTextChangedRcomborequired", "index=" + bsI(v) + " totestatus=" + bsI(sq->totestatus) + " totetimer=" + bsI(BritSquadronPtr(sq)->totetimer));
	} else if (k == "group") {
		if (v < 0 || v > 3) return;
		group = IDS_GROUP_10 + (int)v; afindex = 0;
		FillAirfieldList();
		bsLog("squadrondetails: group -> OnTextChangedRcombogroup", "group=" + bsI(v));
	} else if (k == "move") {
		FillAirfieldList();
		if (v > 0 && v <= MAX_AF - 1 && Airfields[v - 1] != UID_NULL) {
			((BritSquadron*)sq)->moveto = Airfields[v - 1];
			afindex = FillAirfieldList();
			bsLog("squadrondetails: move -> OnTextChangedRcomboairfield", "index=" + bsI(v) + " moveto=" + bsI((long)((BritSquadron*)sq)->moveto));
		} else bsLog("squadrondetails: move: index 0 or no such airfield, nothing done", bsI(v));
	} else bsLog("squadrondetails: unknown row ignored", k);
}

bool bob_scr_details_open(int sqn, int returnto)
{
	if (!bob_scr_wanted() || !bob_scr_listed("squadrondetails")) return false;
	bobSqdGone();
	g_bobSqd = new SquadronDetails((SquadNum)sqn);
	g_bobSqd->BobScrInit();
	g_bobSqdReturn = returnto;
	std::string j = g_bobSqd->BobScrJson();
	if (bob_scr_open_live("squadrondetails", j, bobSqdClose, bobSqdEvent, bobSqdRefresh, bobSqdAlive)) {
		bsLog("squadrondetails: sent", "squadron=" + bsI(sqn) + " " + bsI((long)j.size()) + " bytes");
		return true;
	}
	bobSqdGone();
	return false;
}

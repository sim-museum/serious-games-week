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
#include "RAFDRRES.H"
#include "MYMATH.H"
#include "MYTIME.H"
#include "RCHATTER.H"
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

RDialog*	RAFDirectiveResults::Make(RAFDirectivesResults* dirres)
{
	return
		MakeTopDialog(::Place(POSN_CENTRE,POSN_CENTRE),
			DialBox(FIL_D_RAFDIRECTIVES,new RAFDirectiveResults(dirres))
			);
	return(NULL);
}
RAFDirectiveResults::RAFDirectiveResults(RAFDirectivesResults* dirres,  CWnd* pParent )
	: RowanDialog(RAFDirectiveResults::IDD, pParent)
{
		dr = dirres;

}

RAFDirectiveResults::~RAFDirectiveResults()
{
	if (dr)
		delete dr;
}

void RAFDirectiveResults::DoDataExchange(CDataExchange* pDX)
{
	CDialog::DoDataExchange(pDX);
	DDX_Control(pDX, IDC_RLISTBOXCTRL1, m_IDC_RLISTBOXCTRL1);
}


BEGIN_MESSAGE_MAP(RAFDirectiveResults, CDialog)
END_MESSAGE_MAP()

BEGIN_EVENTSINK_MAP(RAFDirectiveResults, CDialog)
	ON_EVENT(RAFDirectiveResults, IDC_RLISTBOXCTRL1, 1 , OnSelectRlistboxctrl1, VTS_I4 VTS_I4)
END_EVENTSINK_MAP()

void RAFDirectiveResults::OnSelectRlistboxctrl1(long row, long column) 
{
	
}
void RAFDirectiveResults::Refresh()
{
	CDialog::OnInitDialog();
		CRListBox* rlistbox;
	rlistbox=GETDLGITEM(IDC_RLISTBOXCTRL1);
	rlistbox->AddString("",0);
	rlistbox->Clear();

		rlistbox->AddString(RESSTRING(SIZE),0);
		rlistbox->AddString(RESSTRING(TARGET),1);


			int i = 0;
	while (dr->dirresults[i].target != UID_NULL)
	{

		rlistbox->AddString(RESLIST(SQUADRONORLESS,dr->dirresults[i].unitsize),0);
		rlistbox->AddString(GetTargName(dr->dirresults[i].target),1);
		i++;
	}



}
BOOL RAFDirectiveResults::OnInitDialog() 
{
	CDialog::OnInitDialog();
	
		Refresh();
#if defined(BOB_LINUX)
	if (bob_scr_wanted()) {
		std::string j = "{\"side\":\"raf\",\"date\":";
		bob_scr_str(j, (const char*)(LPCTSTR)GetDateName((int)MMC.currdate, DATE_LONG));
		j += ",\"title\":\"RAF patrols planned\",\"intro\":\"This is what the planner made from your directives. OK starts these patrols; Back returns to the directives.\",\"columns\":[";
		bob_scr_str(j, (const char*)(LPCTSTR)RESSTRING(SIZE)); j += ",";
		bob_scr_str(j, (const char*)(LPCTSTR)RESSTRING(TARGET)); j += "],\"rows\":[";
		int n = 0;
		while (dr->dirresults[n].target != UID_NULL && n < 64) {
			if (n) j += ",";
			j += "[";
			bob_scr_str(j, (const char*)(LPCTSTR)RESLIST(SQUADRONORLESS, dr->dirresults[n].unitsize)); j += ",";
			bob_scr_str(j, (const char*)(LPCTSTR)GetTargName(dr->dirresults[n].target));
			j += "]";
			n++;
		}
		j += "],\"note\":\"\"}";
		if (bob_scr_results_open(j.c_str())) { fprintf(stderr, "[screens] planresults: RAF, %d patrol(s)\n", n); fflush(stderr); }
	}
#endif
	
	return TRUE;
}
void RAFDirectiveResults::OnCancel() 
{
#ifndef	BOB_DEMO_VER

	if (m_pView->m_currentpage==0)
		MiscToolBar().OpenRAFDirectivetoggle(dr);
#endif

	dr = NULL;
	
	CDialog::OnCancel();
}

void RAFDirectivesResults::MoveSquadron(int sqnum,  int loc0, int loc1, int loc2)
{

 	UniqueID uid = Node_Data.squadron[sqnum].homeairfield;
	TargetFighterField* af;
	af = Node_Data[uid];
	if	(af->truestatus < Target::TS_BADDAMAGE)
	{
		if (af->location == loc0)
		{
			loc0 = -1;
			loc1 = -1;
			loc2 = -1;
		}
		elseif (af->location == loc1)
		{
			loc1 = -1;
			loc2 = -1;
		}else
			loc2 = -1;
	}

		
	AirField Airfields[MAX_AF];

	int i = 0;
	int j;
	while (i < MAX_AF)
	{
		Airfields[i].uid = UID_NULL;
		i++;
	}

	j = 0;
	i = 0;
	while (	(j < (RAFDirectivesResults::MAX_AF-1)) && (Node_Data.sectorlist[i].uid != UID_NULL))
	{
			af = &Node_Data.sectorlist[i];
			if (		(af->location == loc0)
					||	(af->location == loc1)
					||	(af->location == loc2)
				)
			{
					int status = af->truestatus;
				if	(	(		(status < Target::TS_BADDAMAGE)
						)
						&&
						(Node_Data.SquadsAtField(af->uid) < af->maxsquads)
					)
				{
					if 	(af->location == loc0)
					{
						Airfields[j].priority = 0;
						Airfields[j].uid= af->uid;
						j++;
					}else if	(af->location == loc1)
					{
						Airfields[j].priority = 1;
						Airfields[j].uid= af->uid;
						j++;
					}else if	(af->location == loc2)
					{
						Airfields[j].priority = 2;
						Airfields[j].uid= af->uid;
						j++;
					}
				}
			}
			while ((af = af->nextsatelite())!= NULL)
			{
				if (		(af->location == loc0)
						||	(af->location == loc1)
						||	(af->location == loc2)
					)
				{
					int status = af->truestatus;
					if	(	(		(status == Target::TS_FLAG_UNKNOWN)
								||	(status < Target::TS_BADDAMAGE)
							)
							&&
							(Node_Data.SquadsAtField(af->uid) < af->maxsquads)
						)
					{
						if 	(af->location == loc0)
						{
							Airfields[j].priority = 0;
							Airfields[j].uid= af->uid;
							j++;
						}else if	(af->location == loc1)
						{
							Airfields[j].priority = 1;
							Airfields[j].uid= af->uid;
							j++;
						}else if	(af->location == loc2)
						{
							Airfields[j].priority = 2;
							Airfields[j].uid= af->uid;
							j++;
						}
					}
				}
			}
		
		i++;
	}
	Airfields[j].uid = UID_NULL;

	Squadron* sq = Node_Data.squadron[sqnum];
	int maxaf = j;
	if (j > 0)
	{
		int priority = 0;
		int af= FindAirfield(priority, maxaf, Airfields);
		if 	(af>=0)
			((BritSquadron*)sq)->moveto = Airfields[af].uid;
		else 
		{
			priority = 1;
			int af= FindAirfield(priority, maxaf, Airfields);
			if 	(af>=0)
				((BritSquadron*)sq)->moveto = Airfields[af].uid;
			else 
			{
				priority = 2;
				int af= FindAirfield(priority, maxaf, Airfields);
				if 	(af>=0)
					((BritSquadron*)sq)->moveto = Airfields[af].uid;
			}
		}
	}

}

int RAFDirectivesResults::FindAirfield(int priority, int maxaf, AirField* Airfields)
{
	int affound = -1;

	int   start = Math_Lib.rnd(maxaf);
	int cnt = start;
	cnt++;
	if (cnt >= maxaf)
		cnt = 0;

	while (	(cnt != start)	&&	(Airfields[cnt].priority != priority))
	{
		cnt++;
		if (cnt >= maxaf)
			cnt = 0;
	}
	if (Airfields[cnt].priority == priority)
		affound = cnt;

	return(affound);
}







void RAFDirectivesResults::MoveSquadronswrtFrontLine()
{
	int i = 0;
	while (		(Node_Data.squadron[i].squadron != SQ_ZERO)
		  )
	{
		UniqueID uid = Node_Data.squadron[i].homeairfield;
		TargetFighterField* af;
		af = Node_Data[uid];
		if 	(af->location == Target::LOC_N_LON)
		{
			if (newfrontlinefields	== COASTAL)
			{
				MoveSquadron(i, Target::LOC_COAST, Target::LOC_S_LON, -1);
			}else if (newfrontlinefields	== SOUTHLONDON)
			{
				MoveSquadron(i, Target::LOC_S_LON, Target::LOC_N_LON, -1);
			}
		}else if (af->location == Target::LOC_S_LON)
		{
			if (newfrontlinefields	== NORTHLONDON)
			{
				MoveSquadron(i, Target::LOC_N_LON, -1, -1);
			}else if (newfrontlinefields	== COASTAL)
			{
				MoveSquadron(i, Target::LOC_COAST, Target::LOC_S_LON, -1);
			}
		}else  if (af->location == Target::LOC_COAST)
		{
			if (newfrontlinefields	== NORTHLONDON)
			{
				MoveSquadron(i, Target::LOC_N_LON, -1, -1);
			}else if (newfrontlinefields	== SOUTHLONDON)
			{
				MoveSquadron(i, Target::LOC_S_LON, Target::LOC_N_LON, -1);
			}
		}
		i++;
	}

}
void RAFDirectiveResults::OnOK() 
{
#ifndef BOB_DEMO_VER
	if (dr->oldfrontlinefields != dr->newfrontlinefields)
		dr->MoveSquadronswrtFrontLine();

	MMC.directives.raf.current =	dr->tempdir;

	Node_Data.SetRAFReadiness();

	RAFDirectivesResults::MakeRAFPatrols(dr);
	m_pView->m_mapdlg.Invalidate();
	if (Save_Data.minsbetweensavegame)
		CFiling::SaveTimedGame();


	CDialog::OnOK();
#endif
}
void RAFDirectivesResults::MakeRAFPatrols(RAFDirectivesResults* dr)
{
			int i = 0;
	while (dr->dirresults[i].target != UID_NULL)
	{
		int packnum;
		packnum=Todays_Packages_NewPackage(dr->dirresults[i].target,
								dr->dirresults[i].mission);					
		if (packnum!=-1)
		{
			Todays_Packages[packnum].CalcRoutePositionsAndTime(MMC.currperiodtime+dr->dirresults[i].ETA );
		}
		i++;
	}

}
void RAFDirectivesResults::AutoRAFPatrols()
{

	RAFDirectivesResults*	dr = new RAFDirectivesResults;
	dr->tempdir = MMC.directives.raf.current;
	FindSquadsAvail(dr);
	SetDirectivesResults(dr);

	MakeRAFPatrols(dr);
	if (dr)
		delete dr;

}
void RAFDirectivesResults::RaidAcNumbers(int pack,int raid, int& strike, int& detachedescort, int& attachedescort, int& returnescort)
{
 	Profile& pk = Todays_Packages.pack[pack];

	int firstsquad=0;
	int lastsquad=pk.squadlist;
	strike=detachedescort=attachedescort=returnescort=0;
	if (raid>=0)
	{
		firstsquad = pk.raidnumentries[raid].squadliststart;
		lastsquad = pk.raidnumentries[raid+1].squadliststart;
		if (	(lastsquad > pk.squadlist) ||(lastsquad < firstsquad))
			lastsquad = pk.squadlist;
	}
	if (lastsquad > firstsquad)
	{

		int i=firstsquad;
		while (i < lastsquad)
 		{
			if (pk[i].method == pk.attackmethod)
			{
				strike += pk[i].numacoriginal;
			}
			if (pk[i].method >= Profile::AM_RETURNESCORT)
			{
				returnescort += pk[i].numacoriginal;
			}
			if (pk[i].method >= Profile::AM_ATTACHED)
			{
				attachedescort += pk[i].numacoriginal;
			}
			else if (pk[i].method >= Profile::AM_DETACHED)
			{
				detachedescort =+ pk[i].numacoriginal;
			}
			i++;
		}
	}
}

void	PackageList::SplitExistingResponsesTo(int targpack,int newraidind)
{
	int	numresponses=0;
	int raidsrespondedbits=0;
	int	raidsresponded=0;
	int reponses[10][40][2];
	for (int p=0;p<Profile::MAX_PACKS;p++)
		if (	pack[p].attackmethod<Profile::AM_LWPACKS
			&&	pack[p].packagestatus!=Profile::PS_SPARE 
			&&	pack[p].packagestatus<Profile::PS_ENEMYSIGHTED	)
		{
			int packtpack,packtsquad,packtraid;
			UniqueID packt=pack[p].packagetarget[0];
			if (packt>SagBANDEND)
			{
				packt=pack[p].packagetarget[1];
				if (packt>SagBANDEND)
					packt=UID_NULL;
			}
			if (packt && GetACSquadEntry(packt,packtpack) && packtpack==targpack)
			{

			}
		}
}
void RAFDirectivesResults::SetRAFIntercept(int pack,int raid,bool afteregress)
{
#ifndef	BOB_DEMO_VER
#if BOB_LINUX
	if (getenv("BOB_TRACE_DETECT")) {
		static long calls = 0, earlyout = 0, unsanctioned = 0, sanctionedn = 0;
		static bool dumped = false;
		calls++;
		if (!dumped) {
			dumped = true;
			fprintf(stderr,"[intercept] FIRST CALL pack=%d raid=%d afteregress=%d\n",
			        pack,raid,(int)afteregress);
			fprintf(stderr,"[intercept]   raf.current.interceptbeforetarget=%d convoylevel=%.3f "
			               "autoscramble=%d gameside=%d (SIDE_LW=%d)\n",
			        (int)MMC.directives.raf.current.interceptbeforetarget,
			        (double)MMC.directives.raf.current.convoylevel,
			        (int)MMC.autoscramble,(int)RFullPanelDial::gameside,
			        (int)RFullPanelDial::SIDE_LW);
			fprintf(stderr,"[intercept]   sanctioned: ANTISWEEP=%d ANTISINGLE=%d ANTIUNESC=%d "
			               "ANTIESC=%d ANTIBIG=%d\n",
			        (int)MMC.directives.raf.current.sanctioned[Directives::RAF::ANTISWEEP],
			        (int)MMC.directives.raf.current.sanctioned[Directives::RAF::MissTypes::ANTISINGLE],
			        (int)MMC.directives.raf.current.sanctioned[Directives::RAF::MissTypes::ANTIUNESC],
			        (int)MMC.directives.raf.current.sanctioned[Directives::RAF::MissTypes::ANTIESC],
			        (int)MMC.directives.raf.current.sanctioned[Directives::RAF::MissTypes::ANTIBIG]);
			fflush(stderr);
		}
		if (afteregress==MMC.directives.raf.current.interceptbeforetarget) {
			earlyout++;
			if (earlyout==1 || earlyout%50==0) {
				fprintf(stderr,"[intercept] EARLY-OUT #%ld of %ld calls "
				               "(afteregress=%d == interceptbeforetarget=%d) — no RAF tasked\n",
				        earlyout,calls,(int)afteregress,
				        (int)MMC.directives.raf.current.interceptbeforetarget);
				fflush(stderr);
			}
		}
		(void)unsanctioned; (void)sanctionedn;
	}
#endif

	if (afteregress==MMC.directives.raf.current.interceptbeforetarget)
		return;
	int strike=0,detachedescort =0, attachedescort =0, returnescort = 0;
	RaidAcNumbers(pack, raid, strike, detachedescort, attachedescort, returnescort);
	int totalescort = detachedescort+ attachedescort+returnescort;
	if (!MMC.directives.raf.current.sanctioned[Directives::RAF::ANTISWEEP])
	{
		int dummystrike;
		RaidAcNumbers(pack, -1, dummystrike, detachedescort, attachedescort, returnescort);
		totalescort = detachedescort+ attachedescort+returnescort;
	}

	bool sanctioned = false;
	if	(		(MMC.directives.raf.current.sanctioned[Directives::RAF::MissTypes::ANTISWEEP])
			&&	(strike == 0)	&&	(totalescort != 0)
		)
		sanctioned = true;
	else if	(		(MMC.directives.raf.current.sanctioned[Directives::RAF::MissTypes::ANTISINGLE])
			&&	(strike == 1)	&&	(totalescort == 0)
		)
			sanctioned = true;
	else if	(		(MMC.directives.raf.current.sanctioned[Directives::RAF::MissTypes::ANTIUNESC])
			&&	(strike > 1)	&&	(attachedescort == 0)
		)
		sanctioned = true;
	else if	(		(MMC.directives.raf.current.sanctioned[Directives::RAF::MissTypes::ANTIESC])
			&&	(strike > 1)	&&	(attachedescort != 0)
			)
		sanctioned = true;
	else if	(		(MMC.directives.raf.current.sanctioned[Directives::RAF::MissTypes::ANTIBIG])
				&&	(strike > 50)	&&	(attachedescort > 100)
			)
		sanctioned = true;

	if (sanctioned)
	{
		int uidband;
	 	Profile& pk = Todays_Packages.pack[pack];

		uidband=Persons2::getbandfromUID(pk.packagetarget[0].currentid);	
		if (uidband == BritBoatBAND)
		{
			float conv = 65536 * MMC.directives.raf.current.convoylevel;
			if (Math_Lib.rnd(RndValMAX) > conv)
				sanctioned = false;
		}
	}

	if (sanctioned)
	{
		if (		(RFullPanelDial::gameside == RFullPanelDial::SIDE_LW)
				||	(MMC.autoscramble)
			)
			RAFDirectivesResults::InterceptSanctioned(pack,raid);
		else
		{
				MainToolBar().OpenInterceptOffered(pack,raid); 
		}
		
	}
#endif
}
int	RAFDirectivesResults::InterceptSanctioned(int pack, int raid)
{
	int	packnum=-1;
	int firstpacknum=-1;
	Profile& pk = Todays_Packages.pack[pack];
#if BOB_LINUX
	if (!pk.raidnumentries && !getenv("BOB_NO_RAIDNUM_GUARD")) {
		fprintf(stderr, "[raidnum] InterceptSanctioned(pack=%d, raid=%d) REFUSED:"
		        " this package has no raidnumentries -- nothing to sanction\n", pack, raid);
		fflush(stderr);
		return -1;
	}
#endif
	int squadnum = pk.RaidNumEntriesMinSq(raid);
	int	squadmax = pk.RaidNumEntriesMaxSq(raid);
	for (int sqt=squadnum;sqt<=squadmax;sqt++)
		if (pk[sqt].playercansee)
		{
			squadnum=sqt;
			break;
		}
	pk.packagehasbeenintercepted=true;
	pk.raidnumentries[raid].raidintercepted=true;
	Directives::RAF::MissTypes 	misstype = RAFInterceptType(pack, squadnum);


#if BOB_LINUX
	if (pk[squadnum].instance && pk[squadnum].status >= Profile::PS_ACTIVE_MAX
	    && !getenv("BOB_NO_STALEINTERCEPT_GUARD")) {
		fprintf(stderr, "[intercept] InterceptSanctioned(pack=%d, raid=%d) REFUSED: the offer is stale --"
		        " raid squadron %d status=%d (>= PS_ACTIVE_MAX: landing/refuelling), nothing to intercept\n",
		        pack, raid, squadnum, (int)pk[squadnum].status);
		fflush(stderr);
		return -1;
	}
	if (pk[squadnum].instance && !getenv("BOB_NO_STALEINTERCEPT_GUARD")) {
		ItemBasePtr tgt = Persons2::ConvertPtrUID(UniqueID(pk[squadnum].instance));
		if (!tgt || (tgt->World.Y & 0x40000000)) {
			fprintf(stderr, "[intercept] InterceptSanctioned(pack=%d, raid=%d) REFUSED: the offer is stale --"
			        " raid squadron %d air group %d is %s, nothing to intercept\n",
			        pack, raid, squadnum, (int)pk[squadnum].instance, tgt ? "not yet positioned" : "no longer loaded");
			fflush(stderr);
			return -1;
		}
	}
#endif
	if (pk[squadnum].instance)
	{
		int strike=0,detachedescort =0, attachedescort =0, returnescort = 0;
		RaidAcNumbers(pack, raid, strike, detachedescort, attachedescort, returnescort);
		int totallw = strike + detachedescort+ attachedescort+returnescort;
 		if (!MMC.directives.raf.current.sanctioned[Directives::RAF::ANTISWEEP])
		{
			int dummystrike;
			RaidAcNumbers(pack, -1, dummystrike, detachedescort, attachedescort, returnescort);
			totallw =  detachedescort+ attachedescort+returnescort;
			totallw=totallw*strike/dummystrike;
			totallw+=strike;
		}

		int numac = MMC.directives.raf.userprofiles[misstype].hurr.numac;
		if (numac < 0)
			numac = numac * -12;

		int numspit= MMC.directives.raf.userprofiles[misstype].spit.numac;
		if (numspit < 0)
			numspit = numspit * -12;

		numac = numac + numspit;
		info_airgrpPtr ag=Persons2::ConvertPtrUID(pk[squadnum].instance);
		int	reqalt=0;
		if (ag->wpref)
		{
			info_waypointPtr wp=Persons2::ConvertPtrUID(ag->wpref);
			reqalt=(ag->knownposition.Y+wp->World.Y)/2;
		}

		int raids = totallw/(2 * numac);
		if	(raids < 1)
			raids = 1;
		for (int i = 0;i <raids; i++)
		{
			packnum=Todays_Packages_NewPackage(pk[squadnum].instance,
				MMC.directives.raf.userprofiles[misstype],reqalt);
			if (packnum!=-1)
			{
				if (MMC.directives.raf.current.interceptbeforetarget)
					Todays_Packages[packnum].CalcRoutePositionsAndTime(0,SGR_WPP_DogLeg);
				else
					Todays_Packages[packnum].CalcRoutePositionsAndTime(0,SGR_WPP_Egress);
				if (firstpacknum==-1)
					firstpacknum=packnum;
				Todays_Packages.InvalidateRoute(&Todays_Packages[packnum],true,true);



			}
			else
			{
				Node_Data.intel.AddMessage(IntelMsg::MED_MANAGEMENT_MAN,AS_NOTSWITCH,SCRIPT_ALLUP ,Todays_Packages[pack][squadnum].instance,Todays_Packages[pack][squadnum].instance,TargetIndexes(Todays_Packages[pack][squadnum].squadnum,Todays_Packages[pack].CountRaid(squadnum)));

			}

		}
	}
#if BOB_LINUX
	if (getenv("BOB_TRACE_INTERCEPT"))
		fprintf(stderr, "[intercept] InterceptSanctioned(pack=%d, raid=%d) -> first package %d\n",
		        pack, raid, firstpacknum), fflush(stderr);
#endif
	return(firstpacknum);
}

void	RAFDirectivesResults::SetUpRAFDirectives(Directives::RAF::HistTypes dirtype)
{
	MMC.directives.raf.current = MMC.directives.raf.histdir[dirtype];

	switch (dirtype)
	{
	case	Directives::RAF::HistTypes::HISTORICALSCENARIO_PHASE1:
		{
			MMC.directives.raf.current.sanctioned |= Directives::RAF::MissTypes::ANTIUNESC;
			MMC.directives.raf.current.sanctioned |= Directives::RAF::MissTypes::ANTIESC;
			MMC.directives.raf.current.sanctioned |= Directives::RAF::MissTypes::ANTIBIG;
			break;
		}
	case	Directives::RAF::HistTypes::HISTORICALSCENARIO_PHASE2:
		{
			MMC.directives.raf.current.sanctioned |= Directives::RAF::MissTypes::ANTIUNESC;
			MMC.directives.raf.current.sanctioned |= Directives::RAF::MissTypes::ANTIESC;
			MMC.directives.raf.current.sanctioned |= Directives::RAF::MissTypes::ANTIBIG;
			break;
		}
	case	Directives::RAF::HistTypes::HISTORICALSCENARIO_PHASE3:
		{
			MMC.directives.raf.current.sanctioned |= Directives::RAF::MissTypes::ANTIUNESC;
			MMC.directives.raf.current.sanctioned |= Directives::RAF::MissTypes::ANTIESC;
			MMC.directives.raf.current.sanctioned |= Directives::RAF::MissTypes::ANTIBIG;
			break;
		}
	case	Directives::RAF::HistTypes::HISTORICALSCENARIO_PHASE4:
		{
			MMC.directives.raf.current.sanctioned |= Directives::RAF::MissTypes::ANTIUNESC;
			MMC.directives.raf.current.sanctioned |= Directives::RAF::MissTypes::ANTIESC;
			MMC.directives.raf.current.sanctioned |= Directives::RAF::MissTypes::ANTIBIG;
			break;
		}
	case	Directives::RAF::HistTypes::HISTORICALSCENARIO_A:
		{
			MMC.directives.raf.current.sanctioned |= Directives::RAF::MissTypes::ANTIUNESC;
			MMC.directives.raf.current.sanctioned |= Directives::RAF::MissTypes::ANTIESC;
			MMC.directives.raf.current.sanctioned |= Directives::RAF::MissTypes::ANTIBIG;
			break;
		}
	case	Directives::RAF::HistTypes::HISTORICALSCENARIO_B:
		{
			MMC.directives.raf.current.sanctioned |= Directives::RAF::MissTypes::ANTIUNESC;
			MMC.directives.raf.current.sanctioned |= Directives::RAF::MissTypes::ANTIESC;
			MMC.directives.raf.current.sanctioned |= Directives::RAF::MissTypes::ANTIBIG;
			break;
		}
	case	Directives::RAF::HistTypes::HISTORICALSCENARIO_C:
		{
			MMC.directives.raf.current.sanctioned |= Directives::RAF::MissTypes::ANTIUNESC;
			MMC.directives.raf.current.sanctioned |= Directives::RAF::MissTypes::ANTIESC;
			MMC.directives.raf.current.sanctioned |= Directives::RAF::MissTypes::ANTIBIG;
			break;
		}
	case	Directives::RAF::HistTypes::HISTORICALSCENARIO_D:
		{
			MMC.directives.raf.current.sanctioned |= Directives::RAF::MissTypes::ANTIUNESC;
			MMC.directives.raf.current.sanctioned |= Directives::RAF::MissTypes::ANTIESC;
			MMC.directives.raf.current.sanctioned |= Directives::RAF::MissTypes::ANTIBIG;
			break;
		}
	case	Directives::RAF::HistTypes::HISTORICALSCENARIO_E:
		{
			MMC.directives.raf.current.sanctioned |= Directives::RAF::MissTypes::ANTIUNESC;
			MMC.directives.raf.current.sanctioned |= Directives::RAF::MissTypes::ANTIESC;
			MMC.directives.raf.current.sanctioned |= Directives::RAF::MissTypes::ANTIBIG;
			break;
		}
	case	Directives::RAF::HistTypes::HISTORICALSCENARIO_F:
		{
			MMC.directives.raf.current.sanctioned |= Directives::RAF::MissTypes::ANTIUNESC;
			MMC.directives.raf.current.sanctioned |= Directives::RAF::MissTypes::ANTIESC;
			MMC.directives.raf.current.sanctioned |= Directives::RAF::MissTypes::ANTIBIG;
			break;
		}
	case	Directives::RAF::HistTypes::HISTORICALSCENARIO_G:
		{
			MMC.directives.raf.current.sanctioned |= Directives::RAF::MissTypes::ANTIUNESC;
			MMC.directives.raf.current.sanctioned |= Directives::RAF::MissTypes::ANTIESC;
			MMC.directives.raf.current.sanctioned |= Directives::RAF::MissTypes::ANTIBIG;
			break;
		}
	case	Directives::RAF::HistTypes::HISTORICALSCENARIO_H:
		{
			MMC.directives.raf.current.sanctioned |= Directives::RAF::MissTypes::ANTIUNESC;
			MMC.directives.raf.current.sanctioned |= Directives::RAF::MissTypes::ANTIESC;
			MMC.directives.raf.current.sanctioned |= Directives::RAF::MissTypes::ANTIBIG;
			break;
		}
	}
}
Directives::RAF::MissTypes  RAFDirectivesResults::RAFMissType(int packnum)
{
	Profile& pk = Todays_Packages.pack[packnum];
	Directives::RAF::MissTypes misstype;
	if (pk.attackmethod == Profile::AM_PATROL)
	{
		misstype = Directives::RAF::PATROL;
	}else
	{

		int lwpack = 0, sq;
		UniqueID trguid = pk.packagetarget[0];
		int uidband=Persons2::getbandfromUID(trguid);	

		if (uidband == SagBAND)
		{
			Todays_Packages.GetACSquadEntry(trguid,lwpack,sq);
			misstype = RAFInterceptType(lwpack, sq);

		}else
			misstype = Directives::RAF::PATROL;


	}
	return (misstype);
}
Directives::RAF::MissTypes  RAFDirectivesResults::RAFInterceptType(int lwpack, int sqnum)
{
	Directives::RAF::MissTypes misstype;

	Profile& lwpk = Todays_Packages.pack[lwpack];
	int raidline = lwpk.GetRaidIndFromSquadEntry(sqnum);
	int i = lwpk.raidnumentries[raidline].squadliststart;
	int lastsq;
	lastsq = lwpk.RaidNumEntriesMaxSq(raidline);

 	int count = 0;
	bool nobombers = true, nofighters = true;
	SquadNum	gruppe;
	while (i <= lastsq)
	{
		count += lwpk[i].numacoriginal;
		gruppe = lwpk[i].squadnum;
		int actype = Node_Data[gruppe].AcType();
		if (actype >= PT_LW_BOMBERS)
			nobombers = false;
		else
			nofighters = false;
		i++;
	}
	if (count ==1)
 	{
		misstype = Directives::RAF::ANTISINGLE;
	}else if (count > 300)
	{
		misstype = Directives::RAF::ANTIBIG;
	}elseif (nobombers)
	{
		misstype = Directives::RAF::ANTISWEEP;
	}elseif(nofighters)
	{
		misstype = Directives::RAF::ANTIUNESC;
	}else
	{
		misstype = Directives::RAF::ANTIESC;
	}
	return (misstype);

}

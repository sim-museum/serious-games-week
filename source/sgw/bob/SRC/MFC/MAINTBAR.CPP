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
#include "MAINTBAR.H"
#include "MIGVIEW.H"
#include "MAINFRM.H"
#include	"PERSONS2.H"
#include "NODEBOB.H"
#include "RADIO.G"
#include "BSTREAM.H"
#include "MYMATH.H"
#include "MYTIME.H"
#include "RCHATTER.H"
extern "C" void bob_scr_enddayreview_open(void);

typedef	Profile::AttackMethod	AttackMethod;
MAKEFIELD (AttackMethod, Profile::AM_FIELD_MIN,Profile::AM_FIELD_MAX);
#ifdef _DEBUG
#ifndef	THIS_FILE_DEFINED
#undef THIS_FILE
static char THIS_FILE[] = __FILE__;
#endif
#endif
int   CMainToolbar::LWReview[LWENDDAYREVIEW]=
{	SCRIPT_LUFMSC1,SCRIPT_LUFMSC2,SCRIPT_LUFMSC3
}; 
int   CMainToolbar::RAFReview[RAFENDDAYREVIEW]=
{
	SCRIPT_RAFHEADON,SCRIPT_ROYAL,SCRIPT_CANNON,SCRIPT_RAFMSC1,SCRIPT_RAFMSC2,
	SCRIPT_RAFMSC3,SCRIPT_RAFMSC4
};

CMainToolbar::CMainToolbar(CWnd* pParent )
	: CRToolBar(pParent)
{
}


void CMainToolbar::DoDataExchange(CDataExchange* pDX)
{
	CRToolBar::DoDataExchange(pDX);

	for (int id=0;id<MAX_ID;id++)
		if (dialids[id])
		{
			DDX_Control(pDX,	dialids[id],	m_dialids[id]);		
		}

}


BEGIN_MESSAGE_MAP(CMainToolbar, CRToolBar)
	ON_WM_SHOWWINDOW()
END_MESSAGE_MAP()

BEGIN_EVENTSINK_MAP(CMainToolbar, CRToolBar)
	ON_EVENT(CMainToolbar, IDC_BASES, 1 , OnClickedBases, VTS_NONE)
	ON_EVENT(CMainToolbar, IDC_WEATHER, 1 , OnClickedWeather, VTS_NONE)
	ON_EVENT(CMainToolbar, IDC_AIRCRAFTALLOC, 1 , OnClickedAircraftalloc, VTS_NONE)
	ON_EVENT(CMainToolbar, IDC_SQUARONLIST, 1 , OnClickedSquaronlist, VTS_NONE)
	ON_EVENT(CMainToolbar, IDC_REVIEW, 1 , OnClickedReview, VTS_NONE)
	ON_EVENT(CMainToolbar, IDC_PILOTDATA, 1 , OnClickedPilotdata, VTS_NONE)
	ON_EVENT(CMainToolbar, IDC_ASSETLIST, 1 , OnClickedAssetlist, VTS_NONE)
	ON_EVENT(CMainToolbar, IDC_MISSIONFOLDER, 1 , OnClickedMissionfolder, VTS_NONE)
	ON_EVENT(CMainToolbar, IDC_HOSTILESLIST, 1 , OnClickedHostileslist, VTS_NONE)
END_EVENTSINK_MAP()
int CMainToolbar::dialids[]={
		IDC_AIRCRAFTALLOC,IDC_BASES,IDC_SQUARONLIST,IDC_WEATHER,IDC_REVIEW,
		IDC_PILOTDATA,IDC_ASSETLIST,IDC_MISSIONFOLDER,IDC_HOSTILESLIST,
		NULL ,NULL ,NULL ,NULL ,
		NULL , NULL , NULL };




void CMainToolbar::OnClickedBases() 
{
	if (RDialog::m_pView->m_currentpage != 0)
 		return;

	CloseAllDialogsBut(BASES);

	if (RFullPanelDial::gameside == RFullPanelDial::SIDE_LW)
	{
		if (!LoggedChild(BASES))
			LogChild(BASES,LuftFlotte::Make()
							);
		else
			CloseLoggedChild(BASES);
	}else
	{
		if (!LoggedChild(BASES))
			LogChild(BASES,BasesLuftflotte::Make()
							);
		else
			CloseLoggedChild(BASES);
	}
}


void CMainToolbar::OpenDirectives() 
{
}



void CMainToolbar::DialoguesVisible( bool vis)
{
		MakeChildrenVisible(vis);

}

void CMainToolbar::OnClickedPlayerlog() 
{

}

void CMainToolbar::OnClickedWeather() 
{
	if (RDialog::m_pView->m_currentpage != 0)
 		return;

	int f;
	f = FIL_D_WEATHER;
	if (!LoggedChild(WEATHER))
		LogChild(WEATHER,
			RDialog::MakeTopDialog(Place(POSN_CENTRE,POSN_CENTRE),
										DialBox((FileNum)f ,new CWeather)
				)					);	
	else
		CloseLoggedChild(WEATHER);
}

void CMainToolbar::ChildDialClosed(int dialnum,RDialog*,int rv)
{	if (dialids[dialnum])
		GETDLGITEM(dialids[dialnum])->SetPressed(FALSE);
}
#define	IsScriptRepeated(name)	IsScriptRepeated(ReviewBuffer::UnrepeatableScripts:: name)
#define	SetScriptRepeated(name)	SetScriptRepeated(ReviewBuffer::UnrepeatableScripts:: name)
void CMainToolbar::AnythingImportantToReview()
{
	Node_Data.FillRAFStrengthInfo(false);


   	if (RFullPanelDial::gameside == RFullPanelDial::SIDE_LW)
	{
		if 	(MMC.phasechanged)
		{
			MMC.phasechanged = 0;
			if 	(MMC.lwdir ==  Directives::LW::HistTypes::LWHISTORICALPHASE2A)
				Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,AS_NOTSWITCH,SCRIPT_LWPHASE2BEGINS);
			if 	(MMC.lwdir ==  Directives::LW::HistTypes::LWHISTORICALPHASE3A)
				Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,AS_NOTSWITCH,SCRIPT_LWPHASE3BEGINS);
			if 	(MMC.lwdir ==  Directives::LW::HistTypes::LWHISTORICALPHASE4A)
				Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,AS_NOTSWITCH,SCRIPT_LWPHASE4BEGINS);
		}
		if (MMC.currdate == SEP2nd1940)
			Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,AS_NOTSWITCH,SCRIPT_SEALION);
		if (MMC.currdate == SEP7th1940)
			Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,AS_NOTSWITCH,SCRIPT_SEALIONPOSTPONED);

		if (		(MMC.thisweekreview.raftodaylosses > MMC.thisweekreview.rafrecordlosses)
				&&	(MMC.thisweekreview.raftodaylosses >= 10)
		   )
		{
			MMC.thisweekreview.rafrecordlosses = MMC.thisweekreview.raftodaylosses;
			Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,AS_NOTSWITCH,SCRIPT_LWRECORDKILLS, UID_Null, UID_Null, TargetIndexes (SQ_ZERO,MMC.thisweekreview.rafrecordlosses) );
		}
		if (		(MMC.thisweekreview.lwtodaylosses > MMC.thisweekreview.lwrecordlosses)
				&&	(MMC.thisweekreview.lwtodaylosses >= 10)
		   )
		{
			MMC.thisweekreview.lwrecordlosses = MMC.thisweekreview.lwtodaylosses;
			Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,AS_NOTSWITCH,SCRIPT_RECORDLOSSES,  UID_Null, UID_Null, TargetIndexes (SQ_ZERO,MMC.thisweekreview.lwrecordlosses) );
		}

		if (		(Todays_Packages.BiggestRAFSquadronOnDay() >= 3)
				&&	(!Node_Data.review.SetScriptRepeated(SCRIPT_BIGWINGUSED))
			)
			Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,AS_NOTSWITCH,SCRIPT_BIGWINGUSED);

		int RAFsqCatAB =	Node_Data.RAFstrengthinfo[Node_Data.RAFTOTAL].catA +
							Node_Data.RAFstrengthinfo[Node_Data.RAFTOTAL].catB;

		if  (		(MMC.currdate >= SEP4th1940)
				&&	(RAFsqCatAB > 12)
				&&	(!Node_Data.review.SetScriptRepeated(SCRIPT_BIGWINGUSED))
			)
			Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,AS_NOTSWITCH,SCRIPT_SEALIONDOUBTS);
 
		if  (		(MMC.currdate >= SEP4th1940)
				&&	(RAFsqCatAB <6)
				&&	(!Node_Data.review.SetScriptRepeated(SCRIPT_SEALIONONCOURSE))
			)
			Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,AS_NOTSWITCH,SCRIPT_SEALIONONCOURSE);

		if	(		(MMC.pacsuccessful)
				&&	(!Node_Data.review.SetScriptRepeated(SCRIPT_LUFPAC))
			)
		Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,AS_NOTSWITCH,SCRIPT_LUFPAC);

		if (Node_Data.RAFstrengthinfo[Node_Data.RAFTOTAL].acready < 100)		
			Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,AS_NOTSWITCH,SCRIPT_RAFDECIMATED);

		if (		(MMC.currdate >= AUG12th1940)
				&&	(Todays_Packages.TargetDamaged(CLRadarBAND, LUF_FighterLF2BAND))
				&&	(!Node_Data.review.SetScriptRepeated(SCRIPT_RAFRADIONET))
			)
			Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,AS_NOTSWITCH,SCRIPT_RAFRADIONET);

		if (		(MMC.currdate >= AUG12th1940)
				&&	(Todays_Packages.TargetDestroyed(CLRadarBAND, LUF_FighterLF2BAND))
				&&	(!Node_Data.review.SetScriptRepeated(SCRIPT_RAFRADIONETSUCCESS))
			)
			Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,AS_NOTSWITCH,SCRIPT_RAFRADIONETSUCCESS);


	}else
	{
		if 	(MMC.phasechanged > 1)
		{
 			MMC.phasechanged = 0;

			if 	(MMC.lwdir ==  Directives::LW::HistTypes::LWHISTORICALPHASE2A)
				Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,AS_NOTSWITCH,SCRIPT_PHASE2BEGINS);
			if 	(MMC.lwdir ==  Directives::LW::HistTypes::LWHISTORICALPHASE3A)
				Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,AS_NOTSWITCH,SCRIPT_PHASE3BEGINS);
			if 	(MMC.lwdir ==  Directives::LW::HistTypes::LWHISTORICALPHASE4A)
				Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,AS_NOTSWITCH,SCRIPT_PHASE4BEGINS);
		}

		if (MMC.currdate == SEP10th1940)
			Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,AS_NOTSWITCH,SCRIPT_BARGESBUILDUP);

		if (MMC.thisweekreview.dayssincedeltapos[0] >= 7)
		{
			MMC.thisweekreview.dayssincedeltapos[0] = 0;
			Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,AS_NOTSWITCH,SCRIPT_SPITFIRESHORTAGEPREDICTED);
		}

		if (MMC.thisweekreview.dayssincedeltapos[1] >= 7)
		{
			MMC.thisweekreview.dayssincedeltapos[1] = 0;
			Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,AS_NOTSWITCH,SCRIPT_HURICANESHORTAGEPREDICTED);
		}

		if ((MMC.newpilotskill < SKILL_POOR)	&&	(!Node_Data.review.SetScriptRepeated(SCRIPT_PILOTSHORTAGE)))
			Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,AS_NOTSWITCH,SCRIPT_PILOTSHORTAGE);

		if	(Node_Data.RAFstrengthinfo[Node_Data.RAFTOTAL].catA == 0)
			Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,AS_NOTSWITCH,SCRIPT_FIGHTERCOMMANDEXHAUSTED);

		int totalsq =	Node_Data.RAFstrengthinfo[Node_Data.RAFTOTAL].catA +
						Node_Data.RAFstrengthinfo[Node_Data.RAFTOTAL].catB +
						Node_Data.RAFstrengthinfo[Node_Data.RAFTOTAL].catC; 
		int halfsq = totalsq/2;
		if	(Node_Data.RAFstrengthinfo[Node_Data.RAFTOTAL].catA < halfsq)
			Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,AS_NOTSWITCH,SCRIPT_FIGHTERCOMMANDNEARLYEXHAUSTED);
		if	(Node_Data.RAFstrengthinfo[Node_Data.RAFTOTAL].catC > halfsq)
			Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,AS_NOTSWITCH,SCRIPT_FIGHTERCOMMANDUNFIT);

		if (MMC.historictargetuiddamaged)
		{
			Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,AS_NOTSWITCH,SCRIPT_MONUMENTSURVIVES, MMC.historictargetuiddamaged, MMC.historictargetuiddamaged);
			MMC.historictargetuiddamaged = UID_NULL;
		}

		if (MMC.historictargetuiddestroyed)
		{
			Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,AS_NOTSWITCH,SCRIPT_MONUMENTDESTROYED, MMC.historictargetuiddestroyed, MMC.historictargetuiddestroyed);
			MMC.historictargetuiddestroyed = UID_NULL;
		}

		if (		(Node_Data.review.IsScriptRepeated(SCRIPT_LUFTWAFFEBOMBLONDON))
				&&	(!Node_Data.review.SetScriptRepeated(SCRIPT_RAFBOMBBERLIN))
		   )
			Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,AS_NOTSWITCH,SCRIPT_RAFBOMBBERLIN);

		if (		(Todays_Packages.LondonTargetted())
				&&	(!Node_Data.review.SetScriptRepeated(SCRIPT_LUFTWAFFEBOMBLONDON))
			)
			Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,AS_NOTSWITCH,SCRIPT_LUFTWAFFEBOMBLONDON);

		if (		(MMC.thisweekreview.lwtodaylosses > MMC.thisweekreview.lwrecordlosses)
				&&	(MMC.thisweekreview.lwtodaylosses >= 10)
			)
		{
			MMC.thisweekreview.lwrecordlosses = MMC.thisweekreview.lwtodaylosses;
			Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,AS_NOTSWITCH,SCRIPT_RAFRECORDKILLS, UID_Null, UID_Null, TargetIndexes (SQ_ZERO,MMC.thisweekreview.lwrecordlosses) );
		}

		int escortratio2;
		if (		(Todays_Packages.ThousandAcRaid(escortratio2))
				&&	(!Node_Data.review.SetScriptRepeated(SCRIPT_THOUSANDBOMBER))
			)
			Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,AS_NOTSWITCH,SCRIPT_THOUSANDBOMBER);

		if (		(escortratio2)
				&&	(!Node_Data.review.SetScriptRepeated(SCRIPT_BIGESCORT))
			)
			Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,AS_NOTSWITCH,SCRIPT_BIGESCORT);

		if (	(MMC.undefendedconvoylosses > 4)
				&&	(!Node_Data.review.SetScriptRepeated(SCRIPT_CRITICALSHIPPINGLOSS))
			)
			Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,AS_NOTSWITCH,SCRIPT_CRITICALSHIPPINGLOSS);
		if (	(MMC.undefendedconvoylosses > 6)
				&&	(!Node_Data.review.SetScriptRepeated(SCRIPT_CRITICALSHIPPINGLOSS2))
			)
			Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,AS_NOTSWITCH,SCRIPT_CRITICALSHIPPINGLOSS);

		if (		(MMC.undefendedcriticaltargetlosses > 20)
				&&	(!Node_Data.review.SetScriptRepeated(SCRIPT_CRITICALTARGETS))
			)
			Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,AS_NOTSWITCH,SCRIPT_CRITICALTARGETS);

		if	(		(MMC.pacsuccessful)
				&&	(!Node_Data.review.SetScriptRepeated(SCRIPT_LUFPAC))
			)
			Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,AS_NOTSWITCH,SCRIPT_RAFPAC);

		if (		(Todays_Packages.TargetDamaged(CLRadarBAND, LUF_FighterLF2BAND))
				&&	(!Node_Data.review.SetScriptRepeated(SCRIPT_RDFHOLES))
			)
			Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,AS_NOTSWITCH,SCRIPT_RDFHOLES);


  }

	if (MMC.currdate == AUG16th1940)
		Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,AS_NOTSWITCH,SCRIPT_REDIRECTCONVOYS);
}
void CMainToolbar::FindSomethingToReview()
{
	if (RFullPanelDial::gameside == RFullPanelDial::SIDE_LW)
	{
		if (		(MMC.thisweekreview.raftodaylosses > MMC.thisweekreview.lwtodaylosses)
				&&	(MMC.thisweekreview.raftodaylosses >= 10)
			)
		{
			if (MMC.thisweekreview.raftodaylosses  > 20)
				Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,
					AS_NOTSWITCH,SCRIPT_KILLS2, UID_NULL, UID_NULL, TargetIndexes(SQ_ZERO, (int)MMC.thisweekreview.raftodaylosses) );
			else
				Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,
					AS_NOTSWITCH,SCRIPT_KILLS, UID_NULL, UID_NULL, TargetIndexes(SQ_ZERO, (int)MMC.thisweekreview.raftodaylosses) );
		}else if (MMC.thisweekreview.lwtodaylosses > 0)
		{
			if (MMC.thisweekreview.lwtodaylosses  > 40)
 				Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,
					AS_NOTSWITCH,SCRIPT_LOSSES2, UID_NULL, UID_NULL, TargetIndexes(SQ_ZERO, (int)MMC.thisweekreview.lwtodaylosses));
			else
 				Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,
					AS_NOTSWITCH,SCRIPT_LOSSES, UID_NULL, UID_NULL, TargetIndexes(SQ_ZERO, (int)MMC.thisweekreview.lwtodaylosses));

		}else
			Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,
				AS_NOTSWITCH,SCRIPT_KILLSQUIET);

		int   index = Math_Lib.rnd(200);
		if (index < LWENDDAYREVIEW && LWReview[index])
			Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,
				AS_NOTSWITCH,ScriptTables(LWReview[index]));
	}else
	{

		if (MMC.thisweekreview.raftodaylosses < MMC.thisweekreview.lwtodaylosses)
		{
			if (MMC.thisweekreview.lwtodaylosses > 20)
				Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,
					AS_NOTSWITCH,SCRIPT_KILLS2, UID_NULL, UID_NULL, TargetIndexes(SQ_ZERO, (int)MMC.thisweekreview.lwtodaylosses) );
			else
				Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,
					AS_NOTSWITCH,SCRIPT_KILLS, UID_NULL, UID_NULL, TargetIndexes(SQ_ZERO, (int)MMC.thisweekreview.lwtodaylosses) );
		}else if (MMC.thisweekreview.raftodaylosses > 0)
		{
 			if (MMC.thisweekreview.raftodaylosses  > 20)
				Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,
					AS_NOTSWITCH,SCRIPT_LOSSES2, UID_NULL, UID_NULL, TargetIndexes(SQ_ZERO, (int)MMC.thisweekreview.raftodaylosses));
			else
				Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,
					AS_NOTSWITCH,SCRIPT_LOSSES, UID_NULL, UID_NULL, TargetIndexes(SQ_ZERO, (int)MMC.thisweekreview.raftodaylosses));

		}
		else
			Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,
				AS_NOTSWITCH,SCRIPT_KILLSQUIET);
		int   index = Math_Lib.rnd(100);
		if (index < RAFENDDAYREVIEW && RAFReview[index])
			Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,
				AS_NOTSWITCH,ScriptTables(RAFReview[index]));
	}

	
}
static int HistEndDate()
{
	const char* e=getenv("BOB_HIST_ENDDATE");
	if (e && e[0]=='0') return (int)SEP16th1940;
	return (int)OCT31st1940;
}
bool CMainToolbar::EndofWar()
{
	int latest  = Node_Data.review.latest;

	Node_Data.FillRAFStrengthInfo(false);
 	int RAFsqCatAB =	Node_Data.RAFstrengthinfo[Node_Data.RAFTOTAL].catA +
							Node_Data.RAFstrengthinfo[Node_Data.RAFTOTAL].catB;


   	if (RFullPanelDial::gameside == RFullPanelDial::SIDE_LW)
	{
		if (MMC.currdate == HistEndDate())
			Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,AS_NOTSWITCH,SCRIPT_SEALIONCANCELLED);

		if (MMC.currdate < SEP7th1940)
		{
			if (RAFsqCatAB < 15)
			 	Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,AS_NOTSWITCH,SCRIPT_LUFWIN2);
		}
		else
		{
			if (RAFsqCatAB < 8)
			 	Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,AS_NOTSWITCH,SCRIPT_LUFWIN1);
		}
	}else
	{
		if (MMC.undefendedconvoylosses > 8)
		{
			if (MMC.currdate < AUG15th1940)
				Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,AS_NOTSWITCH,SCRIPT_SHIPPINGLOSS_SACK);
			else
				Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,AS_NOTSWITCH,SCRIPT_CRITTARGSACK);
		}

		if (MMC.currdate == HistEndDate())
			Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,AS_NOTSWITCH,SCRIPT_RAFWIN);

		if (MMC.currdate < SEP7th1940)
		{
			if (RAFsqCatAB < 10)
		 		Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,AS_NOTSWITCH,SCRIPT_LUFWIN3);
		}
		else
		{
			if (RAFsqCatAB < 6)
				Node_Data.review.AddMessage(IntelMsg::MED_ANNOUNCEMENT_EXTERNAL,AS_NOTSWITCH,SCRIPT_LUFWIN4);
		}
	}
	if 	 (latest == Node_Data.review.latest)
		return (false);
	else
	{
		if (getenv("BOB_CAMP_NOEND"))
		{
			if (getenv("BOB_TRACE_HISTCAMP"))
				fprintf(stderr,"[campaign-end-ignored] currdate=%ld side=%s sep16=%d undefendedconvoylosses=%d RAFsqCatAB=%d\n",(long)MMC.currdate,
					RFullPanelDial::gameside==RFullPanelDial::SIDE_LW?"lw":"raf",(int)(MMC.currdate==HistEndDate()),(int)MMC.undefendedconvoylosses,RAFsqCatAB);
			return(false);
		}
		Node_Data.review.B[IntelBuffer::Bviewedupto] = latest;
		return(true);
	}

}
#undef	IsScriptRepeated
#undef	SetScriptRepeated

void CMainToolbar::EndDayReview()
{
		AnythingImportantToReview();
		if 	 (Node_Data.review.latest == Node_Data.review.B[IntelBuffer::Bviewedupto])
		{
			FindSomethingToReview();
		}
}
void CMainToolbar::EndDayRouting()
{
	Persons4::ShutDownMapWorld();

	if (EndofWar())
	{
		if (getenv("BOB_TRACE_HISTCAMP")) { Node_Data.FillRAFStrengthInfo(false); fprintf(stderr,"[campaign-end] war ended (endwarreview) currdate=%ld side=%s undefendedconvoylosses=%d RAFsqCatAB=%d\n",(long)MMC.currdate,RFullPanelDial::gameside==RFullPanelDial::SIDE_LW?"lw":"raf",(int)MMC.undefendedconvoylosses,(int)(Node_Data.RAFstrengthinfo[Node_Data.RAFTOTAL].catA+Node_Data.RAFstrengthinfo[Node_Data.RAFTOTAL].catB)); }
		RDialog::m_pView->LaunchFullPane(&RFullPanelDial::endwarreview,SaveData::UIR_FRAG);
	}
	else
	{
		if (getenv("BOB_TRACE_DAYEND")) fprintf(stderr,"[dayend] EndDayRouting -> LaunchFullPane(enddayreview) currpage=%d\n", (int)RDialog::m_pView->m_currentpage);
		RDialog::m_pView->LaunchFullPane(&RFullPanelDial::enddayreview,SaveData::UIR_FRAG);
		bob_scr_enddayreview_open();
	}
}
void CMainToolbar::OnClickedFrag2() 
{
	if (RDialog::m_pView->m_currentpage != 0)
 		return;

	if	(false)
	{
		int rv;
		rv = 1;
		if (rv < 2)	
		{
			
			CMainFrame* main=(CMainFrame*)AfxGetMainWnd();

			main->CloseToolChildren();

			MMC.msgwithsmacker = 0;
			MMC.smacker = FIL_NULL;


			MMC.NextMission();
 		}
	}
	else
	{

		Todays_Packages.HandleLaterEvents();

		Todays_Packages.SaveBin();
		FullScreen* fs;

		if (Save_Data.minsbetweensavegame)
			CFiling::SaveTimedGame();

		if (Todays_Packages.localplayer==NAT_RAF)
			CFiling::SaveGame("Auto Save.BSR");
		else
			CFiling::SaveGame("Auto Save.BSL");

		{
			char buffer[fileman::pathnamesize];
			BOStream bos(File_Man.namenumberedfile(
				File_Man.fakefile(FIL_SAVEGAMEDIR,"Package.dat"),buffer));
			if (bos.is_open())
				Todays_Packages.SaveGame(bos);
		}

		#if defined(BOB_LINUX)
		if (_DPlay.PlayerCreated && _DPlay.Host) { extern int bob_mpcamp_hostpack, bob_mpcamp_hostsq;
			bob_mpcamp_hostpack=Todays_Packages.hipack; bob_mpcamp_hostsq=Todays_Packages.hisquad; }
#endif
		if (_DPlay.PlayerCreated && _DPlay.Host)
		{
			_DPlay.SendSaveGame(false,false);
		}

		if (!RFullPanelDial::incomms)
		{
			RDialog::m_pView->LaunchFullPane(&RFullPanelDial::bobfrag,SaveData::UIR_FRAG);
		}
		else
		{
			if	(_DPlay.Side)
					if (_DPlay.UIPlayerType == DPlay::PLAYER_HOST)
						RDialog::m_pView->LaunchFullPane(&RFullPanelDial::readyroomhostcampaign,SaveData::UIR_FRAG);	
					else
						RDialog::m_pView->LaunchFullPane(&RFullPanelDial::readyroomguestcampaign,SaveData::UIR_FRAG);	

			else
#if defined(BOB_LINUX)
			if (_DPlay.UIPlayerType == DPlay::PLAYER_HOST)
				RDialog::m_pView->LaunchFullPane(&RFullPanelDial::readyroomhostcampaignred,SaveData::UIR_FRAG);
			else
#endif
				RDialog::m_pView->LaunchFullPane(&RFullPanelDial::readyroomguestcampaignred,SaveData::UIR_FRAG);
		}
	}
}

#if defined(BOB_LINUX)
void bob_scr_dossier_open(int item, int kind);
void bob_scr_acdossier_open(int item, int gruppe);
void bob_scr_route_open(void);
void bob_scr_takeover_open(void);
#endif
void CMainToolbar::OpenACDossier(int item, int gruppe) 
{
	if (item<Squadron::WN_LAST)
	{

		if (LoggedChild(ACDOSSIER))
			CloseLoggedChild(ACDOSSIER);

		LogChild(ACDOSSIER,AirfieldDossier::Make(item, gruppe));
		CRTabs* tab=(CRTabs*)LoggedChild(ACDOSSIER)->fchild->fchild->GetDlgItem(IDJ_TABCTRL);
		tab->SelectTab(gruppe);
	}else
	{
		if (LoggedChild(ACDOSSIER))
			CloseLoggedChild(ACDOSSIER);

		LogChild(ACDOSSIER,AirfieldDossier::Make(item, gruppe));
		CRTabs* tab=(CRTabs*)LoggedChild(ACDOSSIER)->fchild->fchild->GetDlgItem(IDJ_TABCTRL);
		if (tab && gruppe > 1)
 			tab->SelectTab(gruppe);
	}
#if defined(BOB_LINUX)
	bob_scr_acdossier_open(item, gruppe);
#endif

}
void CMainToolbar::OpenInterceptOffered(int pack,int raid) 
{

	if (!LoggedChild(INTERCEPTOFFERED))
	{
		LogChild(INTERCEPTOFFERED,InterceptOffered::Make(pack,raid));
	}
	else
		LoggedChild(INTERCEPTOFFERED)->fchild->RefreshData((pack<<16)+raid);

}
void IntelBuffer::OpenTakeOffOffered(int packf, int sqf, int latest) 
{

	if (!MainToolBar().LoggedChild(CMainToolbar::TAKEOVEROFFERED))
	{
		MainToolBar().LogChild(CMainToolbar::TAKEOVEROFFERED,TakeOverOffered::Make(packf,sqf, latest));
#if defined(BOB_LINUX)
		bob_scr_takeover_open();
#endif
	}


}
void CMainToolbar::OpenRoute() 
{
	if (LoggedChild(DOSSIER))
			CloseLoggedChild(DOSSIER);

	if (LoggedChild(MISSIONFOLDER))
		CloseLoggedChild(MISSIONFOLDER);

	if (RFullPanelDial::gameside == RFullPanelDial::SIDE_LW)
	{
		if (LoggedChild(ROUTE))
			CloseLoggedChild(ROUTE);
		LogChild(ROUTE,LWRouteTop::Make());
		CRTabs* tab=(CRTabs*)LoggedChild(ROUTE)->fchild->fchild->GetDlgItem(IDJ_TABCTRL);
		tab->SelectTab(1);

	}else
	{
		if (LoggedChild(ROUTE))
			CloseLoggedChild(ROUTE);
		LogChild(ROUTE,RAFRouteTop::Make());
		CRTabs* tab=(CRTabs*)LoggedChild(ROUTE)->fchild->fchild->GetDlgItem(IDJ_TABCTRL);
		tab->SelectTab(1);
	}
#if defined(BOB_LINUX)
	bob_scr_route_open();
#endif

}

#if defined(BOB_LINUX)
extern "C" void bob_scr_waypoint_open(void);
#endif
void CMainToolbar::OpenWP() 
{
	if (LoggedChild(DOSSIER))
			CloseLoggedChild(DOSSIER);

	if (LoggedChild(WAYPOINT))
		CloseLoggedChild(WAYPOINT);
	LogChild(WAYPOINT,WayPointDialog::Make());
#if defined(BOB_LINUX)
	bob_scr_waypoint_open();
#endif
		

}

#if defined(BOB_LINUX)
extern "C" void bob_scr_rafdiary_open(void);
extern "C" void bob_scr_lwdiary_open(void);
#endif
void CMainToolbar::OpenDiary(int squad) 
{
 	if (RFullPanelDial::gameside == RFullPanelDial::SIDE_LW)
	{
		if (!LoggedChild(DIARY))
			LogChild(DIARY,LWDiary::Make((SquadNum) squad)
							);
		else
			CloseLoggedChild(DIARY);
	}else
	{
		if (!LoggedChild(DIARY))
			LogChild(DIARY,RAFDiary::Make((SquadNum) squad)
							);
		else
			CloseLoggedChild(DIARY);
	}
#if defined(BOB_LINUX)
	{
		if (LoggedChild(DIARY)) { if (RFullPanelDial::gameside == RFullPanelDial::SIDE_LW) bob_scr_lwdiary_open(); else bob_scr_rafdiary_open(); }
	}
#endif

}
void CMainToolbar::OpenDossier(UniqueID item) 
{
	if (item&(UID_BIT15+UID_BIT14))
		return;
	int uidband;
	ItemPtr p=Persons2::ConvertPtrUID(item);
	UniqueID SGT=item;
	if (p && p->SGT)
		SGT=p->SGT;
	uidband=Persons2::getbandfromUID(SGT);
	if (uidband==SagBAND)
		return;
	if (	(uidband == RAF_FighterAFBAND)
#ifdef NDEBUG
		 &&	(RFullPanelDial::gameside != RFullPanelDial::SIDE_LW)
#endif
		 &&	(Node_Data[SGT]>=Target::TSS_TargetFighterField)
		)

	{
		if (item!=UID_AF_NEWCASTLE)
			OpenACDossier(item,0);
		else
		{
			if (!LoggedChild(BASES))
				LogChild(BASES,BasesLuftflotte::Make());

	 		CRTabs* tab=(CRTabs*)LoggedChild(BASES)->fchild->fchild->GetDlgItem(IDJ_TABCTRL);
			tab->SelectTab(3);
		}

	}else
	{
		if (LoggedChild(DOSSIER))
			CloseLoggedChild(DOSSIER);

		if (item!=UID_AF_NEWCASTLE)
			LogChild(DOSSIER,Dossier::Make(item));
#if defined(BOB_LINUX)
		if (item!=UID_AF_NEWCASTLE)
			bob_scr_dossier_open(item, 0);
#endif
	}

	
}
void CMainToolbar::CloseAllDialogs()
{
	for (int i = 0; i < MAX_ID; i++)
	{
		if 	(LoggedChild(i))
			 CloseLoggedChild(i);
	}
}
void CMainToolbar::CloseAllDialogsBut(int dialid)
{
	for (int i = 0; i < MAX_ID; i++)
	{
		if 	(		(LoggedChild(i))
				&&	(dialid != i)
			)
			 CloseLoggedChild(i);
	}
}

void CMainToolbar::TailorHints() 
{


	CRButton*	but = GETDLGITEM(dialids[SQUADRONLIST]);
	CRButton*	but2 = GETDLGITEM(dialids[ASSETLIST]);
	CRButton*	but3 = GETDLGITEM(dialids[HOSTILESLIST]);


	if (RFullPanelDial::gameside == RFullPanelDial::SIDE_LW)
	{
		but->SetHintString(RESSTRING(GESCHWADERLIST));
		but2->SetHintString(RESSTRING(TARGETLIST));
		but3->SetHintString("");
	}else
	{
		but->SetHintString(RESSTRING(SQUADRONLIST));
		but2->SetHintString(RESSTRING(ASSETLIST));
		but3->SetHintString(RESSTRING(HOSTILESLIST));
	}

}

void CMainToolbar::OnShowWindow(BOOL bShow, UINT nStatus) 
{
	CRToolBar::OnShowWindow(bShow, nStatus);

}

void CMainToolbar::OnClickedAircraftalloc() 
{
	if (RDialog::m_pView->m_currentpage != 0)
 		return;

	if (!LoggedChild(ACALLOC))
		LogChild(ACALLOC,AircraftAllocation::Make()
							);
	else
		CloseLoggedChild(ACALLOC);
	
}

void CMainToolbar::OnClickedSquaronlist() 
{
	if (RDialog::m_pView->m_currentpage != 0)
 		return;

	CloseAllDialogsBut(SQUADRONLIST);
 
	if (RFullPanelDial::gameside == RFullPanelDial::SIDE_LW)
	{
		if (!LoggedChild(SQUADRONLIST))
				LogChild(SQUADRONLIST,GeschwaderList::Make());
			else
				CloseLoggedChild(SQUADRONLIST);
	}else
	{
		if (!LoggedChild(SQUADRONLIST))
			LogChild(SQUADRONLIST,RAFSquadList::Make()
							);
		else
			CloseLoggedChild(SQUADRONLIST);
	}

	
}

void CMainToolbar::OnClickedReview() 
{ 
	if (RDialog::m_pView->m_currentpage != 0)
 		return;

 	if (RFullPanelDial::gameside == RFullPanelDial::SIDE_LW)
	{
		if (!LoggedChild(REVIEW))
				LogChild(REVIEW,LWReviewTop::Make()
									);
		else
				CloseLoggedChild(REVIEW);
	}else
	{
		if (!LoggedChild(REVIEW))
				LogChild(REVIEW,RAFReviewTop::Make()
									);
		else
				CloseLoggedChild(REVIEW);
	}
	
}

void CMainToolbar::OnClickedPilotdata() 
{
	if (RDialog::m_pView->m_currentpage != 0)
 		return;

 		if (!LoggedChild(PILOTDATA))
			LogChild(PILOTDATA,PilotLogBook::Make()
								);
		else
			CloseLoggedChild(PILOTDATA);

	
}

void CMainToolbar::OnClickedAssetlist() 
{
	if (RDialog::m_pView->m_currentpage != 0)
 		return;

	if (LoggedChild(ACALLOC))
		CloseLoggedChild(ACALLOC);

	typedef	HideEdgeControl	EDGE; 
	if (!LoggedChild(ASSETLIST))
		LogChild(ASSETLIST,
			RDialog::MakeTopDialog(Place(POSN_MIN,POSN_MIN),
								DialList(DialBox(FIL_NULL,new CAuthorise,Edges(EDGE::ALIGN_MIN,EDGE::ALIGN_MIN,EDGE::ALIGN_MAX + EDGE::OCCLUDE_INSIDE,EDGE::ALIGN_MAX + EDGE::OCCLUDE_INSIDE)),
									HTabBox(FIL_NULL,IdList(IDS_AIRFIELDS,IDS_DOCKS,IDS_RADARSTATIONS,IDS_CONVOYS,IDS_LONDON,IDS_FACTORIES),Edges(EDGE::ALIGN_MIN,EDGE::ALIGN_MIN,EDGE::ALIGN_MAX,EDGE::ALIGN_MAX), 
		  								DialBox(FIL_D_LIST_AIRFIELD,new CSupply(Target::TT_FIGHTERAF)),
		  								DialBox(FIL_D_LIST_DOCKS,new CSupply(Target::TT_DOCKS)),
		  								DialBox(FIL_D_LIST_RADAR,new CSupply(Target::TT_CHAINHOME)),
		  								DialBox(FIL_D_LIST_CONVOYS,new CSupply(Target::TT_CONVOY)),
										DialBox(FIL_D_LIST_FACTORIES,new CSupply(Target::TT_LONDON)),
										DialBox(FIL_D_LIST_FACTORIES,new CSupply(Target::TT_SPITASSEMBLY))
										
		  								)
								)	)	);
	else
		CloseLoggedChild(ASSETLIST);
	
}

void	CMainToolbar::OpenMissionfolder(bool special) 	
{
	if (LoggedChild(MISSIONFOLDER))
		CloseLoggedChild(MISSIONFOLDER);
	LogChild(MISSIONFOLDER, LWMissionFolder::Make(special));
	GETDLGITEM(dialids[MISSIONFOLDER])->SetPressed(TRUE);
}

void CMainToolbar::OnClickedMissionfolder() 
{
	if (RDialog::m_pView->m_currentpage != 0)
 		return;

	CloseAllDialogsBut(MISSIONFOLDER);
 	if (RFullPanelDial::gameside == RFullPanelDial::SIDE_LW)
	{
		if (!LoggedChild(MISSIONFOLDER))
			LogChild(MISSIONFOLDER, LWMissionFolder::Make()
							);
		else
			CloseLoggedChild(MISSIONFOLDER);
	}else
	{
		if (!LoggedChild(MISSIONFOLDER))
			LogChild(MISSIONFOLDER, RAFMissionFolder::Make()
							);
		else
			CloseLoggedChild(MISSIONFOLDER);

	}
}

void CMainToolbar::OnClickedHostileslist() 
{
	if (RDialog::m_pView->m_currentpage != 0)
 		return;

	OpenHostileslist();
}
void CMainToolbar::OpenHostileslist() 
{
 	if (RFullPanelDial::gameside == RFullPanelDial::SIDE_RAF)
	{
		if	(LoggedChild(HOSTILESLIST))
		{
			CloseLoggedChild(HOSTILESLIST);
		}else
		{
			CloseAllDialogsBut(HOSTILESLIST);
 			LogChild(HOSTILESLIST,HostilesList::Make());
		}	
	}
}


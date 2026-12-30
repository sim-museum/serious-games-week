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
#include "../H/RAFTASKS.H"

#ifdef _DEBUG
#ifndef THIS_FILE_DEFINED
#undef THIS_FILE
static char THIS_FILE[] = __FILE__;
#endif
#endif

RAFTaskSummary::WingInfo	RAFTaskSummary::winginfo[RAFTaskSummary::MIXWINGMAX] = 
{
	{1,1, IDS_SQUADRON},
	{2,2, IDS_SQUADRONS},
	{3,3, IDS_SQUADRONS},
	{4,4, IDS_SQUADRONS},
	{5,5, IDS_SQUADRONS},
	{6,6, IDS_SQUADRONS},
};
RAFTaskSummary::SquadInfo	RAFTaskSummary::squadinfo[RAFTaskSummary::SQUADMAX] = 
{
	{1,1, IDS_SQUADRONLEADER},
	{1,3, IDS_ELEMENT},
	{1,6, IDS_FLIGHT},
};

RDialog*	RAFTaskSummary::Make()
{
	return
		MakeTopDialog(::Place(POSN_CENTRE,POSN_CENTRE),
			DialBox(FIL_NULL,new RAFTaskSummary())
			);
}


RAFTaskSummary::RAFTaskSummary(CWnd* pParent )
	: RowanDialog(RAFTaskSummary::IDD, pParent)
{
	packnum=Todays_Packages.hipack;
}


void RAFTaskSummary::DoDataExchange(CDataExchange* pDX)
{
	CDialog::DoDataExchange(pDX);
	DDX_Control(pDX, IDC_RSPINBUT_HURRICANES, m_IDC_RSPINBUT_HURRICANES);
	DDX_Control(pDX, IDC_RSPINBUT_SPITFIRES, m_IDC_RSPINBUT_SPITFIRES);
	DDX_Control(pDX, IDC_RSTATICTOTAL, m_IDC_RSTATICTOTAL);
	DDX_Control(pDX, IDC_RSTATICCTRL24, m_IDC_TEMPLATE);
}


BEGIN_MESSAGE_MAP(RAFTaskSummary, CDialog)
	ON_WM_CLOSE()
			ON_MESSAGE( WM_SELECTTAB, OnSelectTab)

END_MESSAGE_MAP()

void	RAFTaskSummary::OnSelectTab()
{
	Refresh();
}
void RAFTaskSummary::Refresh()
{
	Profile& pk = Todays_Packages.pack[Todays_Packages.hipack];
	Directives::RAF::MissTypes  misstype=RAFDirectivesResults::RAFMissType(Todays_Packages.hipack);
	rafdirectivemisstype=misstype;
	CString templatename;
	if (misstype==Directives::RAF::PATROL)
		templatename=CSprintf("%s: %s",(LPCTSTR)RESSTRING(PATROL),(LPCTSTR)GetTargName(pk.packagetarget[0]));
	else
	{
		templatename=CSprintf("%s: %s",(LPCTSTR)RESSTRING(INTERCEPT),(LPCTSTR)RESLIST(FIGHTERSWEEP,misstype-1));
	}
	m_IDC_TEMPLATE.SetString(templatename);

	int	currentmixmode=MMC.directives.raf.userprofiles[misstype].acselectionrules&Profile::BR_B_EITHERWL;
	int	currentnumac=-1;
	int currentnumsquads= pk.squadlist;
	if (currentnumsquads==1)
		currentnumac=pk[0].numacoriginal;

	int	spitacavail,spitsqavail;
	int	hurracavail,hurrsqavail;
	Todays_Packages.RAFAcAvailable(NULL,PT_SPIT_A,PT_SPIT_B,spitacavail,spitsqavail,false);
	Todays_Packages.RAFAcAvailable(NULL,PT_HURR_A,PT_HURR_B,hurracavail,hurrsqavail,false);
	int numspitsqinpack=0,numhurrsqinpack=0;
	for (int s=0,m=pk.squadlist;s<m;s++)
		if (pk[s].Squadron().AcType()<PT_HURR_A)
			numspitsqinpack++;
		else
			numhurrsqinpack++;

	int allowanceindex=0;
	if (currentnumsquads==1)
	{
		if (	numspitsqinpack	||	spitsqavail || spitacavail>=currentnumac	)
			actypeoptions[allowanceindex++]=Profile::BR_B_SPITWL;
		if (	numhurrsqinpack	||	hurrsqavail || hurracavail>=currentnumac	)
			actypeoptions[allowanceindex++]=Profile::BR_B_HURRWL;
	}
	else
		if (currentnumsquads<=3)
		{
			if (numspitsqinpack+spitsqavail>=currentnumsquads)
				actypeoptions[allowanceindex++]=Profile::BR_B_SPITWL;
			if (numhurrsqinpack+hurrsqavail>=currentnumsquads)
				actypeoptions[allowanceindex++]=Profile::BR_B_HURRWL;
			if (numspitsqinpack && numhurrsqinpack)
				currentmixmode=Profile::BR_B_EITHERWL;
		}
		else
			currentmixmode=Profile::BR_B_EITHERWL;

	actypeoptions[allowanceindex++]=Profile::BR_B_EITHERWL;
	actypeoptions[allowanceindex]=0;

	m_IDC_RSPINBUT_SPITFIRES.Clear();
	for (int i=0;i<allowanceindex;i++)
	{
		switch (actypeoptions[i])
		{
		case 1:	m_IDC_RSPINBUT_SPITFIRES.AddString(RESSTRING(SPITFIRES));	break;
		case 2:	m_IDC_RSPINBUT_SPITFIRES.AddString(RESSTRING(HURRICANES));	break;
		case 3:	m_IDC_RSPINBUT_SPITFIRES.AddString(RESSTRING(MIXED));	break;
		}
		if (actypeoptions[i]==currentmixmode)
			m_IDC_RSPINBUT_SPITFIRES.SetIndex(i);
	}

	int maxsquads=0,maxac=-1;
	if (currentnumsquads==1)
	{
		BritSquadron* sq=pk[0].Squadron();
		int maxcurrentsquad=sq->acavail;
		bool currentsquadcangofull=false;
		if (maxcurrentsquad>=12)
		{
			maxcurrentsquad=12;
			currentsquadcangofull=true;
		}
		int unavailbits=(sq->usedacbits & !pk.squadlist.AcBitsFirstSquad());
		if (unavailbits)
		{
			currentsquadcangofull=false;
			for (int i=1;i<0x1000;i+=i)
				if (unavailbits&i)
					maxcurrentsquad--;
		}

		switch (currentmixmode)
		{
		case  Profile::BR_B_SPITWL:
		{
			if ((spitsqavail+currentsquadcangofull)>=3)
				maxsquads=3;
			else
			{
				
				if(spitsqavail+currentsquadcangofull)
					maxsquads=spitsqavail+currentsquadcangofull;
				else
					maxac=maxcurrentsquad;
			}
		}
		break;
		case  Profile::BR_B_HURRWL:
		{
			if ((hurrsqavail+currentsquadcangofull)>=3)
				maxsquads=3;
			else
			{
				
				if(hurrsqavail+currentsquadcangofull)
					maxsquads=hurrsqavail+currentsquadcangofull;
				else
					maxac=maxcurrentsquad;
			}

		}
		break;
		case  Profile::BR_B_EITHERWL:
		{
			if ((hurrsqavail+spitsqavail+currentsquadcangofull)>=6)
				maxsquads=6;
			else
			{
				
				if(hurrsqavail+spitsqavail+currentsquadcangofull)
					maxsquads=hurrsqavail+spitsqavail+currentsquadcangofull;
				else
					maxac=maxcurrentsquad;
			}
		}
		break;
		}


	}
	else
	{
		switch (currentmixmode)
		{
		case  Profile::BR_B_SPITWL:
		{
			maxsquads=currentnumsquads+spitsqavail;
			if (maxsquads>3)
				maxsquads=3;

		}
		break;
		case  Profile::BR_B_HURRWL:
		{
			maxsquads=currentnumsquads+hurrsqavail;
			if (maxsquads>3)
				maxsquads=3;
		}
		break;
		case  Profile::BR_B_EITHERWL:
		{
			maxsquads=currentnumsquads+spitsqavail+hurrsqavail;
			if (maxsquads>6)
				maxsquads=6;
		}
		break;
		}
	}
 	CRSpinBut* spinbut;

 	spinbut=GETDLGITEM(IDC_RSPINBUT_HURRICANES);
	spinbut->Clear();
	if (maxac==-1 || maxac>6)
	{
		spinbut->AddString(CSprintf("%i %s",squadinfo[0].numoutput,(LPCTSTR)LoadResString(squadinfo[0].name)));
		spinbut->AddString(CSprintf("%i %s",squadinfo[1].numoutput,(LPCTSTR)LoadResString(squadinfo[1].name)));
		spinbut->AddString(CSprintf("%i %s",squadinfo[2].numoutput,(LPCTSTR)LoadResString(squadinfo[2].name)));
		for (int i=1;i<=maxsquads;i++)
			spinbut->AddString(CSprintf("%i %s",winginfo[i-1].numoutput,(LPCTSTR)LoadResString(winginfo[i-1].name)));
	}
	else
	{
		spinbut->AddString(CSprintf("%i %s",squadinfo[0].numoutput,(LPCTSTR)LoadResString(squadinfo[0].name)));
		if (maxac>=3)
			spinbut->AddString(CSprintf("%i %s",squadinfo[1].numoutput,(LPCTSTR)LoadResString(squadinfo[1].name)));
		if (maxac>=6)
			spinbut->AddString(CSprintf("%i %s",squadinfo[2].numoutput,(LPCTSTR)LoadResString(squadinfo[2].name)));
	}
	if (currentnumsquads>1 || currentnumac>=9)
		spinbut->SetIndex(currentnumsquads+2);
	else
		spinbut->SetIndex(currentnumac/3);

	CString totalmsg;
	if (numspitsqinpack && numhurrsqinpack)
	{
		totalmsg=CSprintf("%s: %i %s (%i %s)\n%s: %i %s (%i %s)",
			(LPCTSTR)RESSTRING(SPITFIRES),numspitsqinpack,(LPCTSTR)LoadResString(winginfo[numspitsqinpack-1].name),numspitsqinpack*12,(LPCTSTR)RESSTRING(AIRCRAFT_PLURAL),
			(LPCTSTR)RESSTRING(HURRICANES),numhurrsqinpack,(LPCTSTR)LoadResString(winginfo[numspitsqinpack-1].name),numhurrsqinpack*12,(LPCTSTR)RESSTRING(AIRCRAFT_PLURAL));
	}
	else
	{
		if (numspitsqinpack)
			totalmsg=RESSTRING(SPITFIRES);
		else
			totalmsg=RESSTRING(HURRICANES);
		if (currentnumsquads>1 || currentnumac>=9)
			totalmsg=CSprintf("%s: %i %s (%i %s)",
				CSTR_VA(totalmsg),currentnumsquads,(LPCTSTR)LoadResString(winginfo[currentnumsquads-1].name),currentnumsquads*12,(LPCTSTR)RESSTRING(AIRCRAFT_PLURAL));
		else
			if (currentnumac!=1)
				totalmsg=CSprintf("%s: %i %s (%i %s)",
					CSTR_VA(totalmsg),squadinfo[currentnumac/3].numoutput,(LPCTSTR)LoadResString(squadinfo[currentnumac/3].name),currentnumac,(LPCTSTR)RESSTRING(AIRCRAFT_PLURAL));
			else
				totalmsg=CSprintf("%s: %i %s (%i %s)",
					CSTR_VA(totalmsg),squadinfo[0].numoutput,(LPCTSTR)LoadResString(squadinfo[0].name),currentnumac,(LPCTSTR)RESSTRING(AIRCRAFT));
	}
	m_IDC_RSTATICTOTAL.SetString(totalmsg);

}

BOOL RAFTaskSummary::OnInitDialog() 
{
	CDialog::OnInitDialog();
#if defined(BOB_LINUX)
	{ extern RAFTaskSummary* g_bobRTSum; g_bobRTSum = this; }
#endif
	
	CRStatic*   s;

	Refresh();

	return TRUE;
}

BEGIN_EVENTSINK_MAP(RAFTaskSummary, CDialog)
	ON_EVENT(RAFTaskSummary, IDC_RSPINBUT_HURRICANES, 1 , OnTextChangedRspinbutHurricanes, VTS_BSTR VTS_I2)
	ON_EVENT(RAFTaskSummary, IDC_RSPINBUT_SPITFIRES, 1 , OnTextChangedRspinbutSpitfires, VTS_BSTR VTS_I2)
END_EVENTSINK_MAP()

void RAFTaskSummary::OnTextChangedRspinbutHurricanes(LPCTSTR caption, short Index) 
{  
		Profile& pk = Todays_Packages.pack[Todays_Packages.hipack];
	int reqac=-1,reqsq=0;
	int orgac=-1,orgsq=0;
	if (Index>=3)
		reqsq=Index-2;
	else
		reqac=squadinfo[Index].number;
	if (pk.squadlist.Max()>1)
		orgsq=pk.squadlist.Max();
	else
		if (pk[0].numacoriginal>6)
			orgsq=1;
		else
			orgac=pk[0].numacoriginal;
		
	if (orgac!=reqac || orgsq!=reqsq)
	{
		Todays_Packages.InvalidateRoute(&pk,true,true);
		pk.RAFResetAcNumbers(MMC.directives.raf.userprofiles[rafdirectivemisstype].acselectionrules, orgsq, reqsq, reqac);
		Todays_Packages.CheckHilightValid();
		Todays_Packages.SetRAFTaskData();
		typedef	Profile::AttackMethod AttackMethod;
		MAKEFIELD(AttackMethod,Profile::AM_FIELD_MIN,Profile::AM_FIELD_MAX);
		AttackMethodField	am={0};
		pk.ReorderPackage(am);
		pk.packagetakeoff=pk[0].Squadron().homeairfield;
		pk.CalcRoutePositionsAndTime(pk.primarytargetETA,false);
		Todays_Packages.InvalidateRoute(&pk,true,true);
	}
	Refresh();
	
}

void RAFTaskSummary::OnTextChangedRspinbutSpitfires(LPCTSTR caption, short Index) 
{
	Profile::BetterRule oldmixtype=MMC.directives.raf.userprofiles[rafdirectivemisstype].acselectionrules;
	Profile::BetterRule newmixtype=Profile::BetterRule(actypeoptions[Index]);
	Profile& pk = Todays_Packages.pack[Todays_Packages.hipack];
	if (oldmixtype!=newmixtype)
	{
		int oldsquads=0,oldacs=-1;
		if (pk.squadlist.Max()>1 || pk[0].numacoriginal>6)
			oldsquads=pk.squadlist.Max();
		else
			oldacs=pk[0].numacoriginal;
		if (oldsquads>=1 || oldacs!=1)
			newmixtype=Profile::BetterRule(newmixtype+Profile::BR_B_LEADOPTNL+Profile::BR_B_ALLOWGRP11);
		else
			newmixtype=Profile::BetterRule(newmixtype+Profile::BR_B_ALLOWGRP11);
		MMC.directives.raf.userprofiles[rafdirectivemisstype].acselectionrules=newmixtype;
		if ((newmixtype&Profile::BR_B_EITHERWL)!=Profile::BR_B_EITHERWL)
		{
			Profile::BetterRule oppositerule=Profile::BetterRule(Profile::BR_B_EITHERWL&~newmixtype);
			Todays_Packages.InvalidateRoute(&pk,true,true);
			pk.DeleteNumerousSquadrons(oppositerule);
			pk.RAFResetAcNumbers(newmixtype,pk.squadlist.Max(),oldsquads,oldacs);
			Todays_Packages.SetRAFTaskData();
			typedef	Profile::AttackMethod AttackMethod;
			MAKEFIELD(AttackMethod,Profile::AM_FIELD_MIN,Profile::AM_FIELD_MAX);
			AttackMethodField	am={0};
			pk.ReorderPackage(am);
			pk.packagetakeoff=pk[0].Squadron().homeairfield;
			pk.CalcRoutePositionsAndTime(pk.primarytargetETA,false);
			Todays_Packages.CheckHilightValid();
			Todays_Packages.InvalidateRoute(&pk,true,true);
		}


		Refresh();
	}
}

void RAFTaskSummary::OnClose() 
{
	
	CDialog::OnClose();
}

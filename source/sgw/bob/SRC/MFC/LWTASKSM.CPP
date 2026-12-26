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
#include "LWTASKSM.H"

#ifdef _DEBUG
#ifndef THIS_FILE_DEFINED
#undef THIS_FILE
static char THIS_FILE[] = __FILE__;
#endif
#endif
int LWTaskSummary::AcSpin[LWTaskSummary::ACMAX]={1,2,3,5,6,9,30};
int LWTaskSummary::FighterSpin[LWTaskSummary::FIGHTERMAX]={0,1,2,4,8,30};

LWTaskSummary::SquadInfo	LWTaskSummary::squadinfo[LWTaskSummary::SQUADMAX] = 
{
	{1,1, IDS_STAFFEL},
	{2,2, IDS_L_STAFFELN},
	{3,1, IDS_GRUPPE},
	{6,2, IDS_GRUPPEN},
	{9,3, IDS_GRUPPEN},
	{12,4, IDS_GRUPPEN},
	{15,5, IDS_GRUPPEN},
	{18,2, IDS_GESCHWADER},
	{27,3, IDS_GESCHWADER},
	{36,4, IDS_GESCHWADER},
	{45,5, IDS_GESCHWADER},
	{54,6, IDS_GESCHWADER},
	{63,7, IDS_GESCHWADER},
	{72,8, IDS_GESCHWADER}
};
static	struct	Fractional
{
	short	toppc;
	char ratio[6];
	char*	GetFract(int pc)	{int i;for (i=0;this[i].toppc<pc;i++);return this[i].ratio;}
}	_Fractionals[]=
{
	{5,"  0%"},
	{15,"1:10"},{22,"1:4"},{29,"1:3"},{36,"1:2"},{45,"2:3"},
	{55,"1:1"},
	{63,"3:2"},{71,"2:1"},{78,"3:1"},{85,"4:1"},{95,"10:1"},
	{101,"100%"}
};

RDialog*	LWTaskSummary::Make()
{
	return
		MakeTopDialog(::Place(POSN_CENTRE,POSN_CENTRE),
			DialBox(FIL_NULL,new LWTaskSummary())
			);
}


LWTaskSummary::LWTaskSummary(CWnd* pParent )
	: RowanDialog(LWTaskSummary::IDD, pParent)
{
	packnum=Todays_Packages.hipack;
}


void LWTaskSummary::DoDataExchange(CDataExchange* pDX)
{
	CDialog::DoDataExchange(pDX);
	DDX_Control(pDX, IDC_RCOMBOBOMBERTYPE, m_IDC_RCOMBOBOMBERTYPE);
	DDX_Control(pDX, IDC_RCOMBOFIGHTERTYPE, m_IDC_RCOMBOFIGHTERTYPE);
	DDX_Control(pDX, IDC_RSPINBUT_BOMBERS, m_IDC_RSPINBUT_BOMBERS);
	DDX_Control(pDX, IDC_RSPINBUT_FIGHTERS, m_IDC_RSPINBUT_FIGHTERS);
	DDX_Control(pDX, IDC_RSPINBUT_PERCENTFIGHTERS, m_IDC_RSPINBUT_PERCENTFIGHTERS);
	DDX_Control(pDX, IDC_RSPINBUT_TARGETS, m_IDC_RSPINBUT_TARGETS);
	DDX_Control(pDX, IDC_PC_FIGHTERS, m_IDC_PC_FIGHTERS);
	DDX_Control(pDX, IDC_SPC_ATTACHED, m_IDC_SPC_ATTACHED);
	DDX_Control(pDX, IDC_SPC_DETACHED, m_IDC_SPC_DETACHED);
	DDX_Control(pDX, IDC_SPC_RETURNING, m_IDC_SPC_RETURNING);
	DDX_Control(pDX, IDC_TARGETS, m_IDC_TARGETS);
	DDX_Control(pDX, IDC_TICK_MAINTAIN_PC, m_IDC_TICK_MAINTAIN_PC);
}


BEGIN_MESSAGE_MAP(LWTaskSummary, CDialog)
	ON_WM_CLOSE()
		ON_MESSAGE( WM_SELECTTAB, OnSelectTab)
END_MESSAGE_MAP()

void	LWTaskSummary::OnSelectTab()
{
	Refresh();
	MakeFighterSpinLists(false);

}

int LWTaskSummary::FindAcSpinEntry(int ac)
{
   return (0);
}
void LWTaskSummary::Refresh()
{
	CRSpinBut* spinbut;

	CRStatic*   s;
	s=GETDLGITEM(IDC_TARGETS);
	s->SetString(CSprintf("%i",	Todays_Packages.taskdata.targetnum));

	int fighters = Todays_Packages.taskdata.totalfighter.acnum;
	int fightersquads = Todays_Packages.taskdata.totalfighter.squadnum;

	int percent =  100* Todays_Packages.taskdata.totalfighter.realacnum
						/(Todays_Packages.taskdata.totalfighter.realacnum+Todays_Packages.taskdata.strike.realacnum);

	s=GETDLGITEM(IDC_PC_FIGHTERS);
	s->SetString(CSprintf("%i",	percent));

  	spinbut=GETDLGITEM(IDC_RSPINBUT_BOMBERS);
	spinbut->Clear();

	int maxac =12;
	if (Todays_Packages.taskdata.strike.maxac != -1)
		maxac = Todays_Packages.taskdata.strike.maxac;
	int index = 0;
	int entry = 0;
	while (AcSpin[entry] <= maxac)
	{
		spinbut->AddString(CSprintf("%i %s", AcSpin[entry], (LPCTSTR)RESSTRING(AIRCRAFT)));
		if  (	(Todays_Packages.taskdata.strike.acnum != -1)
			&&	(Todays_Packages.taskdata.strike.acnum >= AcSpin[entry])
			)
			spinbut->SetIndex(index);
		index++;
		entry++;
	}

	if  (Todays_Packages.taskdata.strike.maxac == -1)
	{
		entry = 0;
		if (Todays_Packages.taskdata.strike.maxsquad>3*3*5)
			Todays_Packages.taskdata.strike.maxsquad=3*3*5;
		while (squadinfo[entry].numofsquads <= Todays_Packages.taskdata.strike.maxsquad)
		{
			spinbut->AddString(CSprintf("%i %s", squadinfo[entry].number, (LPCTSTR)LoadResString(squadinfo[entry].name)));
			if  (	(Todays_Packages.taskdata.strike.acnum == -1)
				&&	(Todays_Packages.taskdata.strike.squadnum >= squadinfo[entry].numofsquads)
				)
				spinbut->SetIndex(index);

			entry++;
			index++;
		}
	}
 
  	spinbut=GETDLGITEM(IDC_RSPINBUT_FIGHTERS);
	spinbut->Clear();
	

	 maxac =12;
	if (Todays_Packages.taskdata.attached.maxac != -1)
		maxac = Todays_Packages.taskdata.attached.maxac;


	index = 0;
	entry = 0;
	while (FighterSpin[entry] <= maxac)
	{
		spinbut->AddString(CSprintf("%i %s", FighterSpin[entry], (LPCTSTR)RESSTRING(AIRCRAFT)));
		if  (	(fighters != -1)
			&&	(fighters >= FighterSpin[entry])
			)
		{
			spinbut->SetIndex(index);
			oldindex = index;
		}
		index++;
		entry++;
	}

	if  (Todays_Packages.taskdata.attached.maxac == -1)
	{
		entry = 0;
		while (squadinfo[entry].numofsquads <= Todays_Packages.taskdata.attached.maxsquad)
		{
			spinbut->AddString(CSprintf("%i %s", squadinfo[entry].number, (LPCTSTR)LoadResString(squadinfo[entry].name)));
			if  (	(fighters == -1)
				&&	(fightersquads >= squadinfo[entry].numofsquads)
				)
			{
				spinbut->SetIndex(index);
	 			oldindex = index;
			}

			entry++;
			index++;
		}
	}




	CRCombo* combo;
	combo=GETDLGITEM(IDC_RCOMBOBOMBERTYPE);
	combo->Clear();
	int i = 0;
	while	( i < PackageList::STRIKEOPTIONS)
	{	
		if (Todays_Packages.taskdata.strikeactypes[i] != PackageList::NOTDEFINED)
		{
			if (Todays_Packages.taskdata.strikeactypes[i] == PackageList::MIXED)
				combo->AddString(RESSTRING(MIXED));
			else
				combo->AddString(RESLIST(SPIT_A, Todays_Packages.taskdata.strikeactypes[i]));
		}
		i++;
	};
	combo->SetIndex(0);

 	combo=GETDLGITEM(IDC_RCOMBOFIGHTERTYPE);
	if (fighters)
	{
		combo->Clear();
		int i = 0;
		while	(		( i < PackageList::ESCORTOPTIONS)
				&&	(Todays_Packages.taskdata.escortactypes[i] != PackageList::NOTDEFINED)
			)
		{	
			if (Todays_Packages.taskdata.escortactypes[i] == PackageList::MIXED)
				combo->AddString(RESSTRING(MIXED));
			else
				combo->AddString(RESLIST(SPIT_A, Todays_Packages.taskdata.escortactypes[i]));
			i++;
		};
		combo->SetIndex(0);

	}else
	{
		combo->Clear()->SetList(IDS_NO_AIRCRAFT,1)->
					SetIndex(0);

	}



}
BOOL LWTaskSummary::OnInitDialog() 
{
	CDialog::OnInitDialog();
#if defined(BOB_LINUX)
	{ extern LWTaskSummary* g_bobLTSum; g_bobLTSum = this; }
#endif
	GETDLGITEM(IDC_SPC_RETURNING)->EnableWindow(false);
	MakeFighterSpinLists(true);
	Refresh();


	 



	return TRUE;
}

BEGIN_EVENTSINK_MAP(LWTaskSummary, CDialog)
	ON_EVENT(LWTaskSummary, IDC_RCOMBOBOMBERTYPE, 1 , OnTextChangedRcombobombertype, VTS_BSTR VTS_I2)
	ON_EVENT(LWTaskSummary, IDC_RCOMBOFIGHTERTYPE, 1 , OnTextChangedRcombofightertype, VTS_BSTR VTS_I2)
	ON_EVENT(LWTaskSummary, IDC_RSPINBUT_BOMBERS, 1 , OnTextChangedRspinbutBombers, VTS_BSTR VTS_I2)
	ON_EVENT(LWTaskSummary, IDC_RSPINBUT_FIGHTERS, 1 , OnTextChangedRspinbutFighters, VTS_BSTR VTS_I2)
	ON_EVENT(LWTaskSummary, IDC_SPC_ATTACHED, 1 , OnTextChangedRspinbutSpcAttached, VTS_BSTR VTS_I2)
	ON_EVENT(LWTaskSummary, IDC_SPC_DETACHED, 1 , OnTextChangedRspinbutSpcDetached, VTS_BSTR VTS_I2)
END_EVENTSINK_MAP()
typedef	Profile::AttackMethod	AttackMethod;
MAKEFIELD(AttackMethod,Profile::AM_FIELD_MIN,Profile::AM_FIELD_MAX);

void LWTaskSummary::OnTextChangedRcombobombertype(LPCTSTR Caption, short index) 
{
	int actype = Todays_Packages.taskdata.strikeactypes[index];
	if (Todays_Packages.taskdata.strikeactypes[index] == PackageList::MIXED)
		Todays_Packages.taskdata.mixedstrikeset = true;
	else
	{
		Profile& pk = Todays_Packages.pack[Todays_Packages.hipack];
		Todays_Packages.InvalidateRoute(&pk,true,true);
		pk.ChangeStrikeAcType(actype);
		pk.ReShareSecondaries();
		AttackMethodField	am=pk.ScanAttackMethods();
		pk.ReorderPackage(am);
		pk.CalcRoutePositionsAndTime(pk.primarytargetETA,false);
		Todays_Packages.InvalidateRoute(&pk,true,true);
 	}

	Todays_Packages.SetTaskData();
	Refresh();
	MakeFighterSpinLists(false);
	
}

void LWTaskSummary::OnTextChangedRcombofightertype(LPCTSTR Caption, short index) 
{
	Todays_Packages.taskdata.mixedescortset = false;
	int actype = Todays_Packages.taskdata.escortactypes[index];
	if (actype == PackageList::MIXED)
		Todays_Packages.taskdata.mixedescortset = true;
	else
		if (index>0)
		{
			Profile& pk = Todays_Packages.pack[Todays_Packages.hipack];
			Todays_Packages.InvalidateRoute(&pk,true,true);
			for (int a=Profile::AM_ESCORTTYPES;a<=Profile::AM_RETURNESCORT;a+=Profile::AM_FIELD_MIN)
			{
				int numac=0,numstaff=0;
				Profile::SubMethod reqsubmethod=Profile::SM_ANYA2A;
				for (int s=0,max=pk.squadlist;s<max;s++)
					if ((pk[s].method&Profile::AM_GROUPMASK)==a)
					{
						if (numac)
							numstaff++;
						else
						{
							numac=pk[s].numacoriginal;
							reqsubmethod=pk[s].submethod;
						}
					}
				if (numstaff && numac)
				{
					numstaff++;
					numac=0;
				}
				numac=numac-numstaff;
				if (numac)
				{
					Profile::BetterRule	br=Profile::BR_R_109FONLY;
					if (actype!=PT_ME109)
						br=Profile::BR_R_110FONLY;
			 		pk.DeleteNumerousSquadrons(Profile::AttackMethod(a));
					pk.AddNumerousSquadrons(numac,Profile::AttackMethod(a),SQ_ZERO,br);
					pk.SetSubMethod((Profile::AttackMethod)a,reqsubmethod);
				}
			}
			AttackMethodField	am2=pk.ScanAttackMethods();
			pk.ReorderPackage(am2);
			pk.CalcRoutePositionsAndTime(pk.primarytargetETA,false);
			Todays_Packages.InvalidateRoute(&pk,true,true);
		}
	Todays_Packages.SetTaskData();
	Refresh();
	MakeFighterSpinLists(false);
									
}

void LWTaskSummary::OnTextChangedRspinbutBombers(LPCTSTR caption, short Index) 
{
	int maxac =12;
	if (Todays_Packages.taskdata.strike.maxac != -1)
		maxac = Todays_Packages.taskdata.strike.maxac;

	int acreq = 0;
	int squadreq = 0;

	int index = -1;
	int entry = 0;
	while (		(AcSpin[entry] <= maxac)
			&&	(index != Index)
		  )
	{
		index++;
		if (index == Index)
			acreq = AcSpin[entry];
		entry++;
	}

	if (index != Index)
	{
		acreq = -1;
		entry = 0;
		while	(		(squadinfo[entry].numofsquads <= Todays_Packages.taskdata.strike.maxsquad)
					&&	(index != Index)
				)
		{
			index++;
			if (index == Index)
				squadreq = squadinfo[entry].numofsquads;
			entry++;
		}
	}

	int orggrp, reqgrp, deltaac;
	if (	(acreq >=0)	||	(squadreq <3))
		reqgrp = 0;
	else
		reqgrp = squadreq/3;

	if (	(Todays_Packages.taskdata.strike.acnum >=0)	||	(Todays_Packages.taskdata.strike.squadnum <3))
		orggrp = 0;
	else
		orggrp = Todays_Packages.taskdata.strike.squadnum/3;
	if (reqgrp < 1)
	{
		if (acreq >=0)
			deltaac = acreq ;
		else
			deltaac = squadreq * 12 ;
	}else
		deltaac = -1;
	Profile& pk = Todays_Packages.pack[Todays_Packages.hipack];
	Todays_Packages.InvalidateRoute(&pk,true,true);
	pk.ResetAcNumbers((Profile::AttackMethod)Todays_Packages.taskdata.attackmethod, orggrp, reqgrp, deltaac);

	pk.ReShareSecondaries();
	AttackMethodField	am=pk.ScanAttackMethods();
	pk.ReorderPackage(am);
	pk.CalcRoutePositionsAndTime(pk.primarytargetETA,false);
	Todays_Packages.InvalidateRoute(&pk,true,true);
	Todays_Packages.SetTaskData();

	if (Todays_Packages.taskdata.mixedstrikeset)
	{
		bool mixed = false;
		int i = pk.FirstSquadofMethod(Profile::AM_LWPACKS);
		if (i < pk.squadlist)
		{
			int staffel, actype;
			int firstactype;
			staffel = pk[i].squadnum;
			firstactype = Node_Data[(SquadNum)staffel].AcType();
			while (i < pk.squadlist)
			{
				if (Profile::AM_LWPACKS == (pk[i].method&Profile::AM_GROUPMASK))
				{
					staffel = pk[i].squadnum;
					actype = Node_Data[(SquadNum)staffel].AcType();
					if (actype != firstactype)
						mixed = true;
				}
				i++;
			}
			if (!mixed)
			{
				Todays_Packages.taskdata.mixedstrikeset = false;
				Todays_Packages.SetTaskData();

			}
		}
	}






	Refresh();
	MakeFighterSpinLists(false);
	
}

void LWTaskSummary::OnTextChangedRspinbutFighters(LPCTSTR caption, short Index) 
{
	int maxac =12;
	if (Todays_Packages.taskdata.attached.maxac != -1)
		maxac = Todays_Packages.taskdata.attached.maxac;

	int acreq = 0;
	int squadreq = 0;

	int index = -1;
	int entry = 0;
	while (		(FighterSpin[entry] < maxac)
			&&	(index != Index)
		  )
	{
		index++;
		if (index == Index)
			acreq = FighterSpin[entry];
		entry++;
	}

	if (index != Index)
	{
		acreq = -1;
		entry = 0;
		while (	(index != Index)	)
		{
			index++;
			if (index == Index)
				squadreq = squadinfo[entry].numofsquads;
			entry++;
		}
	}

	int orggrp, reqgrp, deltaac;
	Profile::AttackMethod	changemethod=Profile::AM_RETURNESCORT;
	int currstaffeln;
	int deltastaffeln=squadreq-totalfighterstaffeln;
	if (squadreq)
	{
		float	currlevel=1.0-(attachedfraccurr+detachedfraccurr);
		if (deltastaffeln>0)
		{
			if (attachedfraccurr<=attachedfracreq && attachedfracreq!=0)
			{
				changemethod=Profile::AM_ATTACHED;
				currlevel=attachedfraccurr;
			}
			else
			if (detachedfraccurr<=detachedfracreq && detachedfracreq!=0)
			{
				changemethod=Profile::AM_DETACHED;
				currlevel=detachedfraccurr;
			}
		}
		else
		if (deltastaffeln<0)
		{
			if (attachedfraccurr>=attachedfracreq && attachedfraccurr!=0)
			{
				changemethod=Profile::AM_ATTACHED;
				currlevel=attachedfraccurr;
			}
			else
			if (detachedfraccurr>=detachedfracreq && detachedfraccurr!=0)
			{
				changemethod=Profile::AM_DETACHED;
				currlevel=detachedfraccurr;
			}
		}
		else
			return;
		currstaffeln=totalfighterstaffeln*currlevel+0.00000001;
	}
	else
		if (attachedfraccurr>0.00001)
			changemethod=Profile::AM_ATTACHED;
		else
		if (detachedfraccurr>0.00001)
			changemethod=Profile::AM_DETACHED;

	Profile& pk = Todays_Packages.pack[Todays_Packages.hipack];
	Todays_Packages.InvalidateRoute(&pk,true,true);

	if (squadreq)
	{

		if (deltastaffeln<0)
			if (currstaffeln<-deltastaffeln)
			{
				int otherdelta=deltastaffeln+currstaffeln;
				deltastaffeln=-currstaffeln;
				if (otherdelta && changemethod!=Profile::AM_ATTACHED && attachedfraccurr>0.000001)
				{
					int currstaffeln=attachedfraccurr*totalfighterstaffeln+0.00000001;
					if (currstaffeln>-otherdelta)
					{
			 			pk.DeleteNumerousSquadrons(Profile::AM_DETACHED,-otherdelta);
						otherdelta=0;
					}
					else
					{
			 			pk.DeleteNumerousSquadrons(Profile::AM_DETACHED);
						otherdelta+=currstaffeln;
					}
				}
				if (otherdelta && changemethod!=Profile::AM_DETACHED && detachedfraccurr>0.000001)
				{
					int currstaffeln=detachedfraccurr*totalfighterstaffeln+0.00000001;
					if (currstaffeln>-otherdelta)
					{
			 			pk.DeleteNumerousSquadrons(Profile::AM_ATTACHED,-otherdelta);
						otherdelta=0;
					}
					else
					{
			 			pk.DeleteNumerousSquadrons(Profile::AM_ATTACHED);
						otherdelta+=currstaffeln;
					}
				}
				if (otherdelta && changemethod!=Profile::AM_RETURNESCORT)
				{
					int currstaffeln=(1.0-attachedfraccurr-detachedfraccurr)*totalfighterstaffeln+0.00000001;
					if (currstaffeln>-otherdelta)
					{
			 			pk.DeleteNumerousSquadrons(Profile::AM_RETURNESCORT,-otherdelta);
						otherdelta=0;
					}
					else
					{
			 			pk.DeleteNumerousSquadrons(Profile::AM_RETURNESCORT);
						otherdelta+=currstaffeln;
						INT3;
					}
				}
			}
		if (pk.squadlist==1 && (pk.squadlist[0].method&Profile::AM_GROUPMASK)!=changemethod)
			pk.ResetAcNumbers(Profile::AttackMethod(pk.squadlist[0].method&Profile::AM_GROUPMASK), 0, 0,10);
		if (currstaffeln+deltastaffeln<3)
			pk.ResetAcNumbers(changemethod, 0, 0,(currstaffeln+deltastaffeln)*10);
		else
			pk.ResetAcNumbers(changemethod, currstaffeln/3, (currstaffeln+deltastaffeln)/3, 0);
	}
	else
		pk.ResetAcNumbers(changemethod, 0, 0, acreq);

	AttackMethodField	am2=pk.ScanAttackMethods();
	pk.ReorderPackage(am2);
	pk.CalcRoutePositionsAndTime(pk.primarytargetETA,false);
	Todays_Packages.InvalidateRoute(&pk,true,true);
	Todays_Packages.SetTaskData();

	if (Todays_Packages.taskdata.mixedescortset)
	{
		bool mixed = false;
		int i = pk.FirstSquadNotofMethod(Profile::AM_LWPACKS);
		if (i < pk.squadlist)
		{
			int staffel, actype;
			int firstactype;
			staffel = pk[i].squadnum;
			firstactype = Node_Data[(SquadNum)staffel].AcType();
			while (i < pk.squadlist)
			{
				if (Profile::AM_LWPACKS != (pk[i].method&Profile::AM_GROUPMASK))
				{
					staffel = pk[i].squadnum;
					actype = Node_Data[(SquadNum)staffel].AcType();
					if (actype != firstactype)
						mixed = true;
				}
				i++;
			}
			if (!mixed)
			{
				Todays_Packages.taskdata.mixedescortset = false;
				Todays_Packages.SetTaskData();
			}
		}
	}
	Refresh();
	MakeFighterSpinLists(false);
	
}
void	LWTaskSummary::MakeFighterSpinLists(bool setreq)
{
	int	dutycount[5]={0};
	Profile& pk = Todays_Packages.pack[Todays_Packages.hipack];
	for (int i=0,max=pk.squadlist;i<max;i++)
		dutycount[pk.squadlist[i].method/Profile::AM_FIELD_MIN]++;
	totalfighterstaffeln=dutycount[2]+dutycount[3]+dutycount[4];
	attachedfraccurr=float(dutycount[3])/totalfighterstaffeln;
	detachedfraccurr=float(dutycount[2])/totalfighterstaffeln;
	Float	returnfraccurr=float(dutycount[4])/totalfighterstaffeln;
	if (setreq)
	{
		attachedfracreq=attachedfraccurr;
		detachedfracreq=detachedfraccurr;
	}
	if (dutycount[2]>3||dutycount[3]>3||dutycount[4]>3)
		if (totalfighterstaffeln<60)
			stepsize=3.0/totalfighterstaffeln;
		else
			stepsize=0.05;
	else
		stepsize=1.0/totalfighterstaffeln;

	GETDLGITEM(IDC_SPC_ATTACHED)->Clear();	
	GETDLGITEM(IDC_SPC_DETACHED)->Clear();
	GETDLGITEM(IDC_SPC_RETURNING)->Clear();
	int index=0,attindex=0,detindex=0,retindex=0;
	if (totalfighterstaffeln)
	{
		for (Float v=0;v<=1.000001;v=v+stepsize,index++)
		{	
			int dispval=5*int(0.5+20.0*v);
			float	u=dispval*0.01-stepsize*0.5,
					w=dispval*0.01+stepsize*0.5;
			CString disp=CSprintf("%3i",dispval);
			GETDLGITEM(IDC_SPC_ATTACHED)->AddString(disp);	
			GETDLGITEM(IDC_SPC_DETACHED)->AddString(disp);
			GETDLGITEM(IDC_SPC_RETURNING)->AddString(disp);
			if (u<=attachedfraccurr && w>attachedfraccurr)
				attindex=index;
			if (u<=detachedfraccurr && w>detachedfraccurr)
				detindex=index;
			if (u<=returnfraccurr && w>returnfraccurr)
				retindex=index;
		}
	}
	else
	{
			GETDLGITEM(IDC_SPC_ATTACHED)->AddString("-");	
			GETDLGITEM(IDC_SPC_DETACHED)->AddString("-");
			GETDLGITEM(IDC_SPC_RETURNING)->AddString("-");
	}

	GETDLGITEM(IDC_SPC_ATTACHED)->SetIndex(attindex);	
	GETDLGITEM(IDC_SPC_DETACHED)->SetIndex(detindex);
	GETDLGITEM(IDC_SPC_RETURNING)->SetIndex(retindex);

}
void LWTaskSummary::OnTextChangedRspinbutSpcAttached(LPCTSTR caption, short Index) 
{
	Profile& pk = Todays_Packages.pack[Todays_Packages.hipack];
	Float newval=Index*stepsize;
	if (newval<=0 && attachedfraccurr>=0)
		return;
	if (newval>=1.0 && attachedfraccurr>=1.0)
		return;
	Profile::AttackMethod toincrease,todecrease;
	int returncount=totalfighterstaffeln-int((attachedfraccurr+detachedfraccurr)*totalfighterstaffeln+0.5);
	int	decreasecount=(attachedfraccurr*totalfighterstaffeln+0.5),increasecount=decreasecount;
	if (newval<attachedfraccurr)
	{
		increasecount=returncount;
		toincrease=Profile::AM_RETURNESCORT;
		todecrease=Profile::AM_ATTACHED;
	}
	else
	{
		toincrease=Profile::AM_ATTACHED;
		if (1.0-detachedfraccurr>=newval)
		{
			todecrease=Profile::AM_RETURNESCORT;
			decreasecount=returncount;
		}
		else
		{
			if (returncount)
				pk.ResetAcNumbers(Profile::AM_RETURNESCORT, 0, 0, 0);
			decreasecount=(detachedfraccurr*totalfighterstaffeln+0.5);
			todecrease=Profile::AM_DETACHED;
		}
	}
	int	numtochange=stepsize*totalfighterstaffeln+0.000001;
	Todays_Packages.InvalidateRoute(&pk,true,true);
	if (numtochange>=3)
	{
		pk.ResetAcNumbers(toincrease, increasecount/3, increasecount/3+1, -1);
		pk.ResetAcNumbers(todecrease, decreasecount/3, decreasecount/3-1, -1);
	}
	else
	{
		if (totalfighterstaffeln>1)
		{
			pk.ResetAcNumbers(toincrease,0, 0, increasecount*10+10*numtochange);
			pk.ResetAcNumbers(todecrease,0, 0, decreasecount*10-10*numtochange);
		}
		else
		{
			int	numac=pk.squadlist[0].numacoriginal;
			pk.ResetAcNumbers(toincrease,0, 0, numac);
			pk.ResetAcNumbers(todecrease,0, 0, 0);
		}
	}
	AttackMethodField	am2=pk.ScanAttackMethods();
	pk.ReorderPackage(am2);
	pk.CalcRoutePositionsAndTime(pk.primarytargetETA,false);
	Todays_Packages.InvalidateRoute(&pk,true,true);
	Todays_Packages.SetTaskData();
	MakeFighterSpinLists(true);
}
void LWTaskSummary::OnTextChangedRspinbutSpcDetached(LPCTSTR caption, short Index) 
{
	Profile& pk = Todays_Packages.pack[Todays_Packages.hipack];
	Float newval=Index*stepsize;
	if (newval<=0 && detachedfraccurr<=0)
		return;
	if (newval>=1.0 && detachedfraccurr>=1.0)
		return;
	Profile::AttackMethod toincrease,todecrease;
	int returncount=totalfighterstaffeln-int((attachedfraccurr+detachedfraccurr)*totalfighterstaffeln+0.5);
	int	decreasecount=(detachedfraccurr*totalfighterstaffeln+0.5),increasecount=decreasecount;
	if (newval<detachedfraccurr)
	{
		increasecount=returncount;
		toincrease=Profile::AM_RETURNESCORT;
		todecrease=Profile::AM_DETACHED;
	}
	else
	{
		toincrease=Profile::AM_DETACHED;
		if (1.0-attachedfraccurr>=newval)
		{
			todecrease=Profile::AM_RETURNESCORT;
			decreasecount=returncount;
		}
		else
		{
			if (returncount)
				pk.ResetAcNumbers(Profile::AM_RETURNESCORT, 0, 0, 0);
			decreasecount=(attachedfraccurr*totalfighterstaffeln+0.5);
			todecrease=Profile::AM_ATTACHED;
		}
	}
	int	numtochange=stepsize*totalfighterstaffeln+0.0000001;
	Todays_Packages.InvalidateRoute(&pk,true,true);
	if (numtochange>=3)
	{
		pk.ResetAcNumbers(toincrease, increasecount/3, increasecount/3+1, -1);
		pk.ResetAcNumbers(todecrease, decreasecount/3, decreasecount/3-1, -1);
	}
	else
	{
		if (totalfighterstaffeln>1)
		{
			pk.ResetAcNumbers(toincrease,0, 0, increasecount*10+10*numtochange);
			pk.ResetAcNumbers(todecrease,0, 0, decreasecount*10-10*numtochange);
		}
		else
		{
			int	numac=pk.squadlist[0].numacoriginal;
			pk.ResetAcNumbers(toincrease,0, 0, numac);
			pk.ResetAcNumbers(todecrease,0, 0, 0);
		}
	}
	AttackMethodField	am2=pk.ScanAttackMethods();
	pk.ReorderPackage(am2);
	pk.CalcRoutePositionsAndTime(pk.primarytargetETA,false);
	Todays_Packages.InvalidateRoute(&pk,true,true);
	Todays_Packages.SetTaskData();
	MakeFighterSpinLists(true);
}

void LWTaskSummary::OnClose() 
{
	CDialog::OnClose();
}

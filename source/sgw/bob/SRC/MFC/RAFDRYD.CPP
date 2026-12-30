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
#include	"SQDDIARY.H"
#include "RAFDIARY.H"
#include "RAFDRYD.H"
#include "MYTIME.H"
#include "WINMOVE.H"


#ifdef _DEBUG
#ifndef THIS_FILE_DEFINED
#undef THIS_FILE
static char THIS_FILE[] = __FILE__;
#endif
#endif

RDialog*	RAFDiaryDetails::Make(SquadNum* squadnumptr, int* currentryptr, SquadronBase**	sqdetailsptr, bool quickmsn)
{
	return
		MakeTopDialog(::Place(POSN_CENTRE,POSN_CENTRE),
			DialBox(FIL_NULL,new RAFDiaryDetails(squadnumptr, currentryptr, sqdetailsptr, quickmsn))
			);
}


RAFDiaryDetails::RAFDiaryDetails(SquadNum* squadnumptr, int* currentryptr, SquadronBase**	sqdetailsptr, bool quickmsn,CWnd* pParent )
	: RowanDialog(RAFDiaryDetails::IDD, pParent)
{
	sqnumptr = squadnumptr;
	currentptr = currentryptr;
	sqdtlsptr = sqdetailsptr;
	quickmission = quickmsn;
}


void RAFDiaryDetails::DoDataExchange(CDataExchange* pDX)
{
	CDialog::DoDataExchange(pDX);
	DDX_Control(pDX, IDC_RBUTTON_NEXT, m_IDC_RBUTTON_NEXT);
	DDX_Control(pDX, IDC_RBUTTON_PREV, m_IDC_RBUTTON_PREV);
	DDX_Control(pDX, IDC_RRADIODISPLAY, m_IDC_RRADIODISPLAY);
	DDX_Control(pDX, IDC_RSTATICDIARYDATE, m_IDC_RSTATICDIARYDATE);
	DDX_Control(pDX, IDC_RSTATICPERSONNEL, m_IDC_RSTATICPERSONNEL);
	DDX_Control(pDX, IDC_RSTATICSTRIKEFORCE, m_IDC_RSTATICSTRIKEFORCE);
	DDX_Control(pDX, IDC_RSTATICTASK, m_IDC_RSTATICTASK);
	DDX_Control(pDX, IDC_RSTATICTIME, m_IDC_RSTATICTIME);
	DDX_Control(pDX, IDC_RSTATICDETACHEDFORCE, m_IDC_RSTATICDETACHEDFORCE);
	DDX_Control(pDX, IDC_RSTATICDESTROYED, m_IDC_RSTATICDESTROYED);
	DDX_Control(pDX, IDC_RSTATICDAMAGED, m_IDC_RSTATICDAMAGED);
	DDX_Control(pDX, IDC_RSTATICATTACHEDFORCE, m_IDC_RSTATICATTACHEDFORCE);
	DDX_Control(pDX, IDC_RSTATICAIRCREW, m_IDC_RSTATICAIRCREW);
	DDX_Control(pDX, IDC_RLISTBOXOTHERS, m_IDC_RLISTBOXOTHERS);
	DDX_Control(pDX, IDC_RSTATICINTERCEPT1, m_IDC_RSTATICINTERCEPT1);
	DDX_Control(pDX, IDC_RSTATICINTERCEPT2, m_IDC_RSTATICINTERCEPT2);
	DDX_Control(pDX, IDC_RLISTBOXCTRL1, m_IDC_RLISTBOXCTRL1);
	DDX_Control(pDX, IDC_RSTATICCTRLHURR, m_IDC_RSTATICCTRLHURR);
	DDX_Control(pDX, IDC_RSTATICCTRLSPIT, m_IDC_RSTATICCTRLSPIT);
	DDX_Control(pDX, IDC_RSTATICCTRLTOTAL, m_IDC_RSTATICCTRLTOTAL);
	DDX_Control(pDX, IDC_RSTATICDATE, m_IDC_RSTATICDATE);
}


BEGIN_MESSAGE_MAP(RAFDiaryDetails, CDialog)
	ON_WM_DESTROY()
	ON_WM_TIMER()
END_MESSAGE_MAP()

BEGIN_EVENTSINK_MAP(RAFDiaryDetails, CDialog)
	ON_EVENT(RAFDiaryDetails, IDC_RRADIODISPLAY, 1 , OnSelectedRradiodisplay, VTS_I4)
	ON_EVENT(RAFDiaryDetails, IDC_RBUTTON_NEXT, 1 , OnClickedRbuttonNext, VTS_NONE)
	ON_EVENT(RAFDiaryDetails, IDC_RBUTTON_PREV, 1 , OnClickedRbuttonPrev, VTS_NONE)
	ON_EVENT(RAFDiaryDetails, IDC_RLISTBOXCTRL1, 1 , OnSelectRlistboxctrl1, VTS_I4 VTS_I4)
	ON_EVENT(RAFDiaryDetails, IDC_RLISTBOXOTHERS, 1 , OnSelectRlistboxothers, VTS_I4 VTS_I4)
END_EVENTSINK_MAP()

void RAFDiaryDetails::OnSelectedRradiodisplay(long ButtonNum) 
{
	parent->RefreshData(0);
	CRRadio* pradio;
	pradio=GETDLGITEM(IDC_RRADIODISPLAY);
	pradio->SetCurrentSelection(0);
	
}

void	RAFDiaryDetails::RefreshButtons()
{
	CRButton*	but;
	if (quickmission)
	{
		but = GETDLGITEM(IDC_RBUTTON_PREV);
		but->ShowWindow(false);
		but = GETDLGITEM(IDC_RBUTTON_NEXT);
		but->ShowWindow(false);
	}else
	{

		but = GETDLGITEM(IDC_RBUTTON_PREV);
		but->ShowWindow(true);
		if (*currentptr != 0)
		{
			but->SetForeColor(RGB(255,255,0));
			but->SetBackColor(RGB(255,255,0));
			but->SetDisabled(false);
		}else
		{
			but->SetForeColor(RGB(160,160,0));
			but->SetBackColor(RGB(160,160,0));
			but->SetDisabled(true);
		}

		but = GETDLGITEM(IDC_RBUTTON_NEXT);
		but->ShowWindow(true);
		if (sqdtlsptr[*currentptr +1] != NULL)
		{
			but->SetForeColor(RGB(255,255,0));
			but->SetBackColor(RGB(255,255,0));
			but->SetDisabled(false);
		}else
		{
			but->SetForeColor(RGB(160,160,0));
			but->SetBackColor(RGB(160,160,0));
			but->SetDisabled(true);
		}
	}
}

void RAFDiaryDetails::TotalUpAc(int& hurr, int& spit, int& total)
{ 
	Diary::Intercept* intercept;

	intercept = Squad_Diary.GetIntercept((Diary::Squadron*)sqdtlsptr[*currentptr]);
	Diary::Squadron* othersq = Squad_Diary.GetFirstSquadron(intercept);
	while (othersq)
	{
		Squadron* sq  = Node_Data[(SquadNum)othersq->squadnum];
		switch (sq->AcType())
		{
			case PT_SPIT_A:
			case PT_SPIT_B:
			{
				spit += othersq->noaclaunched;
				break;
			}
			case PT_HURR_A:
			case PT_HURR_B:
			{
				hurr += othersq->noaclaunched;
				break;
			}
		}
		total += othersq->noaclaunched;
		othersq = Squad_Diary.GetNextSquadron(othersq);
	}
}





void RAFDiaryDetails::Refresh()
{
		CRRadio* pradio;

	pradio=GETDLGITEM(IDC_RRADIODISPLAY);
	if (quickmission)
		pradio->ShowWindow(false);
	else
		pradio->ShowWindow(true);

	pradio->AddButton(RESSTRING(VIEWSINGLE));
	pradio->AddButton(RESSTRING(ALL));
	pradio->SetCurrentSelection(0);

	CRListBox* rlistbox;
	rlistbox=GETDLGITEM(IDC_RLISTBOXCTRL1);
	rlistbox->Clear();
	rlistbox->AddColumn(60);
	rlistbox->AddColumn(40);
	rlistbox->AddColumn(40);
	rlistbox->AddString(RESSTRING(TYPE),0);
	rlistbox->AddString(RESSTRING(L_ME109),0);
	rlistbox->AddString(RESSTRING(ME110),0);
	rlistbox->AddString(RESSTRING(L_JU87),0);
	rlistbox->AddString(RESSTRING(L_DO17),0);
	rlistbox->AddString(RESSTRING(JU88),0);
	rlistbox->AddString(RESSTRING(HE111),0);
	rlistbox->AddString(RESSTRING(TOTAL),0);
	rlistbox->AddString(RESSTRING(SEEN),1);
	rlistbox->AddString(RESSTRING(CLAIMS),2);



	rlistbox=GETDLGITEM(IDC_RLISTBOXOTHERS);
	rlistbox->Clear();
	rlistbox->AddColumn(60);
	rlistbox->AddColumn(60);
	rlistbox->AddString(RESSTRING(SQUADRON),0);
	rlistbox->AddString(RESSTRING(TASK),1);
	Diary::Intercept* intercept;
	

	if (*currentptr >= 0)
	{

		intercept = Squad_Diary.GetIntercept(sqdtlsptr[*currentptr]);
		if (intercept)
		{
			Diary::Squadron* othersq = Squad_Diary.GetFirstSquadron(intercept);
			while (othersq)
			{
				if (othersq != sqdtlsptr[*currentptr])
				{
					Squadron* sq = &Node_Data[(SquadNum)othersq->squadnum];
					if (othersq->noaclaunched)
					{
						if (sq->squadron>SQ_BR_END)
							rlistbox->AddString(RESLIST(SPIT_A,sq->AcType()),0);
						else
							rlistbox->AddString(sq->SubName(),0);

						intercept = Squad_Diary.GetIntercept(othersq);
						int cnt = int(!intercept->waspatrolinitially);

 						rlistbox->AddString(RESLIST(AM_PATROL, cnt),1);
					}
				}
				othersq = Squad_Diary.GetNextSquadron(othersq);
			}


			intercept = Squad_Diary.GetIntercept(sqdtlsptr[*currentptr]);

			CRStatic*   s;
			CRStatic*   ss;
			Diary::RaidGroup* raidgroup;
			raidgroup = Squad_Diary.GetRaidGroup(intercept);

			ss=GETDLGITEM(IDC_RSTATICDATE);
			s=GETDLGITEM(IDC_RSTATICDIARYDATE);
			if (quickmission)
			{
				s->SetString(RESLIST(SPIT_A,Node_Data[SquadNum(sqdtlsptr[*currentptr]->squadnum)].AcType()));
				ss->SetString(Node_Data[SquadNum(sqdtlsptr[*currentptr]->squadnum)].SubName());
			}else																			
			{
				s->ShowWindow(true);
				ss->ShowWindow(true);
			
				CString string = "";
				if (raidgroup)
				{
					Diary::RaidPack* raidpack = Squad_Diary.GetRaidPack(raidgroup);
					if (raidpack)
		 				string = GetDateName(raidpack->date * SECSPERDAY, DATE_LONG);
				}
				s->SetString(string);
			}			
			if (intercept->interceptloc)
			{
				CString str;
				_Radio.GetLocationString(str,intercept->interceptloc);
				str=CSprintf("%s %s: %i %s",CSTR_VA(str),(LPCTSTR)RESSTRING(ALT),
					(intercept->interceptheight+METRES100)/Save_Data.alt.longcm,
					(LPCTSTR)LoadResString(Save_Data.alt.longabbr));
				GETDLGITEM(IDC_RSTATICINTERCEPT1)->SetString(str);

				CString	missString;

				Squad_Diary.GetMissResult(sqdtlsptr[*currentptr],raidgroup,missString);

				GETDLGITEM(IDC_RSTATICINTERCEPT2)->SetString(missString);
			}
			else
			{
				GETDLGITEM(IDC_RSTATICINTERCEPT1)->SetString("");
				GETDLGITEM(IDC_RSTATICINTERCEPT2)->SetString("");
			}

			int hurr = 0, spit = 0, total = 0;
			TotalUpAc(hurr, spit, total);
 			int typeline=Node_Data[SquadNum(sqdtlsptr[*currentptr]->squadnum)].AcType()/2;
			s=GETDLGITEM(IDC_RSTATICCTRLHURR);
			if (typeline==1)
				s->SetString(CSprintf("%i/%i",sqdtlsptr[*currentptr]->noaclaunched,hurr));
			else
				s->SetString(CSprintf("%i",hurr));
			s=GETDLGITEM(IDC_RSTATICCTRLSPIT);
			if (typeline==0)
				s->SetString(CSprintf("%i/%i",sqdtlsptr[*currentptr]->noaclaunched,spit));
			else
				s->SetString(CSprintf("%i",spit));
			s=GETDLGITEM(IDC_RSTATICCTRLTOTAL);
			if (typeline==2)
				s->SetString(CSprintf("%i/%i",sqdtlsptr[*currentptr]->noaclaunched,total));
			else
				s->SetString(CSprintf("%i",total));

			s=GETDLGITEM(IDC_RSTATICTASK);
			int cnt = int(!intercept->waspatrolinitially);
			s->SetString(RESLIST(AM_PATROL, cnt));

			s=GETDLGITEM(IDC_RSTATICTIME);

			int	t;
			if (intercept->intercepttime)
				t = intercept->intercepttime;
			else
				t = intercept->takeofftime;

			t /= 60;
			s->SetString(CSprintf("%02i:%02i",t/60,t%60));

			s=GETDLGITEM(IDC_RSTATICDAMAGED);
			s->SetString(CSprintf("%i",sqdtlsptr[*currentptr]->numacdamaged));

			s=GETDLGITEM(IDC_RSTATICDESTROYED);
			s->SetString(CSprintf("%i",sqdtlsptr[*currentptr]->numlosses));
			s=GETDLGITEM(IDC_RSTATICAIRCREW);
			s->SetString(CSprintf("%i",sqdtlsptr[*currentptr]->numpilotslost));


			TotalEncounteredAc();

			CRListBox* rlistbox;
			rlistbox=GETDLGITEM(IDC_RLISTBOXCTRL1);
			for (cnt=0; cnt < (MAXTYPES); cnt++)
			{
				rlistbox->AddString(CSprintf("%i",enemyac[cnt].seen),1);
				rlistbox->AddString(CSprintf("%i/%i",enemyac[cnt].localkilled,enemyac[cnt].killed),2);
			}
		}else
		{

			CRStatic*   s;

			s=GETDLGITEM(IDC_RSTATICDIARYDATE);
			s->SetString("");
			s=GETDLGITEM(IDC_RSTATICINTERCEPT1);
			s->SetString("");
			s=GETDLGITEM(IDC_RSTATICINTERCEPT2);
			s->SetString("");

			s=GETDLGITEM(IDC_RSTATICCTRLHURR);
			s->SetString("");
			s=GETDLGITEM(IDC_RSTATICCTRLSPIT);
			s->SetString("");
			s=GETDLGITEM(IDC_RSTATICCTRLTOTAL);
			s->SetString("");


			s=GETDLGITEM(IDC_RSTATICTASK);
			s->SetString("");

			s=GETDLGITEM(IDC_RSTATICTIME);
			s->SetString("");

			s=GETDLGITEM(IDC_RSTATICDAMAGED);
			s->SetString("");
			s=GETDLGITEM(IDC_RSTATICDESTROYED);
			s->SetString("");
			s=GETDLGITEM(IDC_RSTATICAIRCREW);
			s->SetString("");
		}
	}
	RefreshButtons();

}
void RAFDiaryDetails::TotalEncounteredAc()
{
	for (int cnt=0; cnt < (MAXTYPES); cnt++)
	{
		enemyac[cnt].seen = 0;
		enemyac[cnt].killed = 0;
		enemyac[cnt].localkilled = 0;
	}
	Diary::Intercept* intercept;

	intercept = Squad_Diary.GetIntercept((Diary::Squadron*)sqdtlsptr[*currentptr]);
	Diary::RaidGroup* raidgroup;

	raidgroup = Squad_Diary.GetRaidGroup(intercept);
	if (raidgroup)
	{
		Diary::RaidPack*	raidpack = Squad_Diary.GetRaidPack(raidgroup);
		Diary::RaidGroup*	otherraidgroup = Squad_Diary.GetFirstRaidGroup(raidpack);

		while(otherraidgroup)
		{
			Diary::Gruppen* othergr = Squad_Diary.GetFirstSquadron(otherraidgroup);
			while (othergr)
			{
				Squadron* sq  = Node_Data[(SquadNum)othergr->squadnum];
				int index = (int)sq->AcType() - PT_GER_FLYABLE;
				if (	(index >=0)	&&	(index < (PT_LWTOTAL)))
				{
					enemyac[index].seen += othergr->noaclaunched;
					enemyac[PT_LWTOTAL].seen += othergr->noaclaunched;
				}

				othergr = Squad_Diary.GetNextSquadron(othergr);
			}
			otherraidgroup = Squad_Diary.GetNextRaidGroup(otherraidgroup);
		}

		Diary::Squadron*	squadptr = Squad_Diary.GetFirstSquadron(intercept);
		while (squadptr)
		{
			int	index;
			for (index=0; index < 5; index++)
			{
				enemyac[index].killed += squadptr->kills[index];
				enemyac[PT_LWTOTAL].killed += squadptr->kills[index];
			}

			squadptr = Squad_Diary.GetNextSquadron(squadptr);
		}
		squadptr=(Diary::Squadron*)sqdtlsptr[*currentptr];
			int	index;
			for (index=0; index < 5; index++)
			{
				enemyac[index].localkilled = squadptr->kills[index];
				enemyac[PT_LWTOTAL].localkilled += squadptr->kills[index];
			}

	}
}


BOOL RAFDiaryDetails::OnInitDialog() 
{
	CDialog::OnInitDialog();

	Refresh();
	
	rafdiary_timer=SetTimer(DPlay::TIMER_DEBRIEF,0,NULL);
	_DPlay.SendStatusChange(DPlay::CPS_DEBRIEF);

	return TRUE;
}

void RAFDiaryDetails::OnClickedRbuttonNext() 
{
	*currentptr = *currentptr + 1;
	Refresh();
}

void RAFDiaryDetails::OnClickedRbuttonPrev() 
{
	*currentptr = *currentptr - 1;
	Refresh();
	
}
void	RAFDiaryDetails::RefreshData(int effect)
{
	Refresh();
}

void RAFDiaryDetails::OnSelectRlistboxctrl1(long row, long column) 
{
	
}

void RAFDiaryDetails::OnSelectRlistboxothers(long row, long column) 
{
	if (*currentptr >= 0)
	{
		Diary::Intercept* intercept;
		intercept = Squad_Diary.GetIntercept((Diary::Squadron*)sqdtlsptr[*currentptr]);
		Diary::Squadron* othersq = Squad_Diary.GetFirstSquadron(intercept);
		int index = 0;
		while (othersq)
		{
			if ((othersq != sqdtlsptr[*currentptr])	&& (othersq->noaclaunched))
				index++;
			if (index == row)
				break;
			else
				othersq = Squad_Diary.GetNextSquadron(othersq);
		}
		if (index == row)
		{	
			*sqnumptr = (SquadNum)othersq->squadnum;
			RAFDiary::FillSquadronDetails(*sqnumptr,othersq,sqdtlsptr,*currentptr);
			parent->RefreshData(2);
			Refresh();
		}
	}
	
}

void RAFDiaryDetails::OnDestroy() 
{
	CDialog::OnDestroy();
	
	KillTimer(rafdiary_timer);
}

void RAFDiaryDetails::OnTimer(UINT nIDEvent) 
{
	if (nIDEvent==rafdiary_timer && _DPlay.PlayerCreated)
	{
		_DPlay.UIUpdateMainSheet();
	}
	
	CDialog::OnTimer(nIDEvent);
}

#if defined(BOB_LINUX)
#include "BOBSCRMAP.H"
void RAFDiaryDetails::BobDetail(int entry, std::vector<std::string>& out)
{
	out.clear();
	if (entry < 0 || entry >= RAFDiary::MAX_SQDETAILS || !sqdtlsptr[entry]) return;
	Diary::Intercept* intercept = Squad_Diary.GetIntercept(sqdtlsptr[entry]);
	if (!intercept) return;
	const int keep = *currentptr;
	*currentptr = entry;
	Diary::RaidGroup* raidgroup = Squad_Diary.GetRaidGroup(intercept);
	std::string date;
	if (raidgroup) { Diary::RaidPack* rp = Squad_Diary.GetRaidPack(raidgroup); if (rp) date = bsS(GetDateName(rp->date * SECSPERDAY, DATE_LONG)); }
	std::string task = bsS(RESLIST(AM_PATROL, int(!intercept->waspatrolinitially)));
	out.push_back(date.empty() ? task : date + ", " + task);
	int t = (intercept->intercepttime ? intercept->intercepttime : intercept->takeofftime) / 60;
	out.push_back("Time: " + bsS(CSprintf("%02i:%02i", t / 60, t % 60)));
	if (intercept->interceptloc) {
		CString str;
		_Radio.GetLocationString(str, intercept->interceptloc);
		out.push_back("Place: " + bsS(CSprintf("%s %s: %i %s", CSTR_VA(str), (LPCTSTR)RESSTRING(ALT),
			(intercept->interceptheight + METRES100) / Save_Data.alt.longcm, (LPCTSTR)LoadResString(Save_Data.alt.longabbr))));
		CString miss;
		Squad_Diary.GetMissResult(sqdtlsptr[entry], raidgroup, miss);
		if (!miss.IsEmpty()) out.push_back("Result: " + bsS(miss));
	}
	int hurr = 0, spit = 0, total = 0;
	TotalUpAc(hurr, spit, total);
	const int typeline = Node_Data[SquadNum(sqdtlsptr[entry]->squadnum)].AcType() / 2;
	const int n = sqdtlsptr[entry]->noaclaunched;
	std::string own = bsI(n) + "/";
	out.push_back("Launched: Hurricanes " + (typeline == 1 ? own : "") + bsI(hurr) + ", Spitfires " + (typeline == 0 ? own : "") + bsI(spit)
	              + ", total " + (typeline == 2 ? own : "") + bsI(total));
	out.push_back("Damaged " + bsI(sqdtlsptr[entry]->numacdamaged) + ", destroyed " + bsI(sqdtlsptr[entry]->numlosses) + ", aircrew lost "
	              + bsI(sqdtlsptr[entry]->numpilotslost));
	TotalEncounteredAc();
	const CString names[6] = { RESSTRING(L_ME109), RESSTRING(ME110), RESSTRING(L_JU87), RESSTRING(L_DO17), RESSTRING(JU88), RESSTRING(HE111) };
	for (int k = 0; k < MAXTYPES; k++) {
		if (!enemyac[k].seen && !enemyac[k].killed && !enemyac[k].localkilled) continue;
		out.push_back((k < 6 ? bsS(names[k]) : bsS(RESSTRING(TOTAL))) + ": seen " + bsI(enemyac[k].seen) + ", claims "
		              + bsI(enemyac[k].localkilled) + "/" + bsI(enemyac[k].killed));
	}
	std::string others;
	for (Diary::Squadron* o = Squad_Diary.GetFirstSquadron(intercept); o; o = Squad_Diary.GetNextSquadron(o)) {
		if (o == sqdtlsptr[entry] || !o->noaclaunched) continue;
		Squadron* sq = &Node_Data[(SquadNum)o->squadnum];
		Diary::Intercept* oi = Squad_Diary.GetIntercept(o);
		std::string nm = sq->squadron > SQ_BR_END ? bsS(RESLIST(SPIT_A, sq->AcType())) : bsS(sq->SubName());
		if (oi) nm += " (" + bsS(RESLIST(AM_PATROL, int(!oi->waspatrolinitially))) + ")";
		others += (others.empty() ? "" : ", ") + nm;
	}
	if (!others.empty()) out.push_back("Other units: " + others);
	*currentptr = keep;
}
#endif

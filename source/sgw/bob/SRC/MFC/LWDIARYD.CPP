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
#include "MYTIME.H"

#include "LWDIARYD.H"
#include "WINMOVE.H"

#ifdef _DEBUG
#ifndef THIS_FILE_DEFINED
#undef THIS_FILE
static char THIS_FILE[] = __FILE__;
#endif
#endif

RDialog*	LWDiaryDetails::Make(SquadNum* grupnumptr, int* currentryptr, SquadronBase**	grdetailsptr, bool quickmsn)
{
	return
		MakeTopDialog(::Place(POSN_CENTRE,POSN_CENTRE),
			DialBox(FIL_D_RAFDIRECTIVES,new LWDiaryDetails(grupnumptr, currentryptr, grdetailsptr,quickmsn))
			);
}


LWDiaryDetails::LWDiaryDetails(SquadNum* grupnumptr, int* currentryptr, SquadronBase**	grdetailsptr, bool quickmsn,CWnd* pParent )
	: RowanDialog(LWDiaryDetails::IDD, pParent)
{
	grnumptr = grupnumptr;
	currentptr = currentryptr;
	grdtlsptr = grdetailsptr;
	quickmission = quickmsn;

}


void LWDiaryDetails::DoDataExchange(CDataExchange* pDX)
{
	CDialog::DoDataExchange(pDX);
	DDX_Control(pDX, IDC_RRADIODISPLAY, m_IDC_RRADIODISPLAY);
	DDX_Control(pDX, IDC_RLISTBOXCTRL1, m_IDC_RLISTBOXCTRL1);
	DDX_Control(pDX, IDC_RSTATICDIARYDATE, m_IDC_RSTATICDIARYDATE);
	DDX_Control(pDX, IDC_RSTATICPERSONNEL, m_IDC_RSTATICPERSONNEL);
	DDX_Control(pDX, IDC_RSTATICRESULT, m_IDC_RSTATICRESULT);
	DDX_Control(pDX, IDC_RSTATICSTRIKEFORCE, m_IDC_RSTATICSTRIKEFORCE);
	DDX_Control(pDX, IDC_RSTATICTARGET, m_IDC_RSTATICTARGET);
	DDX_Control(pDX, IDC_RSTATICTASK, m_IDC_RSTATICTASK);
	DDX_Control(pDX, IDC_RSTATICTIME, m_IDC_RSTATICTIME);
	DDX_Control(pDX, IDC_RSTATICDETACHEDFORCE, m_IDC_RSTATICDETACHEDFORCE);
	DDX_Control(pDX, IDC_RSTATICATTACHEDFORCE, m_IDC_RSTATICATTACHEDFORCE);
	DDX_Control(pDX, IDC_RSTATICAIRCRAFT, m_IDC_RSTATICAIRCRAFT);
	DDX_Control(pDX, IDC_RLISTBOXOTHERS, m_IDC_RLISTBOXOTHERS);
	DDX_Control(pDX, IDC_RSTATICDAMAGED, m_IDC_RSTATICDAMAGED);
	DDX_Control(pDX, IDC_RSTATICDESTROYED, m_IDC_RSTATICDESTROYED);
	DDX_Control(pDX, IDC_RSTATICAIRCREW, m_IDC_RSTATICAIRCREW);
	DDX_Control(pDX, IDC_RBUTTON_NEXT, m_IDC_RBUTTON_NEXT);
	DDX_Control(pDX, IDC_RBUTTON_PREV, m_IDC_RBUTTON_PREV);
	DDX_Control(pDX, IDC_RSTATICDETACHED, m_IDC_RSTATICDETACHED);
	DDX_Control(pDX, IDC_RSTATICMAIN, m_IDC_RSTATICMAIN);
	DDX_Control(pDX, IDC_RSTATICATTACHED, m_IDC_RSTATICATTACHED);
}


BEGIN_MESSAGE_MAP(LWDiaryDetails, CDialog)
	ON_WM_DESTROY()
	ON_WM_TIMER()
END_MESSAGE_MAP()

BEGIN_EVENTSINK_MAP(LWDiaryDetails, CDialog)
	ON_EVENT(LWDiaryDetails, IDC_RRADIOSIZE, 1 , OnSelectedRradiosize, VTS_I4)
	ON_EVENT(LWDiaryDetails, IDC_RRADIODISPLAY, 1 , OnSelectedRradiodisplay, VTS_I4)
	ON_EVENT(LWDiaryDetails, IDC_RLISTBOXCTRL1, 1 , OnSelectRlistboxctrl1, VTS_I4 VTS_I4)
	ON_EVENT(LWDiaryDetails, IDC_RLISTBOXOTHERS, 1 , OnSelectRlistboxothers, VTS_I4 VTS_I4)
	ON_EVENT(LWDiaryDetails, IDC_RBUTTON_NEXT, 1 , OnClickedRbuttonNext, VTS_NONE)
	ON_EVENT(LWDiaryDetails, IDC_RBUTTON_PREV, 1 , OnClickedRbuttonPrev, VTS_NONE)
END_EVENTSINK_MAP()

void LWDiaryDetails::OnSelectedRradiosize(long ButtonNum) 
{
	
}

void	LWDiaryDetails::RefreshData(int gruppen)
{
		Refresh();


}
void	LWDiaryDetails::RefreshButtons()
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
			but->SetDisabled(false);
		}else
		{
			but->SetForeColor(RGB(160,160,0));
			but->SetBackColor(RGB(160,160,0));
			but->SetDisabled(true);
		}

		but = GETDLGITEM(IDC_RBUTTON_NEXT);
		but->ShowWindow(true);
		if (grdtlsptr[*currentptr +1] != NULL)
		{
			but->SetForeColor(RGB(255,255,0));
			but->SetDisabled(false);
		}else
		{
			but->SetForeColor(RGB(160,160,0));
			but->SetBackColor(RGB(160,160,0));
			but->SetDisabled(true);
		}
	}
}

void LWDiaryDetails::TotalEncounteredAc(EncounteredAcType * encounters)
{
	Diary::RaidGroup* raidgroup = Squad_Diary.GetRaidGroup(grdtlsptr[*currentptr]);
	Diary::Intercept* intercept = 	Squad_Diary.GetFirstIntercept(raidgroup);

	while(intercept)
	{
		Diary::Squadron* othersq = Squad_Diary.GetFirstSquadron(intercept);
		while (othersq)
		{
			Squadron* sq  = Node_Data[(SquadNum)othersq->squadnum];
			int encounter=sq->AcType()/2;
			encounters[encounter].encountered+=othersq->noaclaunched;
			if (othersq->noaclaunched)
				encounters[encounter].type=sq->AcType();
			encounters[encounter].totalkilled+=othersq->numlosses;

			othersq = Squad_Diary.GetNextSquadron(othersq);
		}


		intercept = Squad_Diary.GetNextIntercept(intercept);
	}
	Diary::Gruppen* thisrec=(Diary::Gruppen*)(grdtlsptr[*currentptr]);
	encounters[0].localkilled=thisrec->kills[0];
	encounters[1].localkilled=thisrec->kills[1];
	encounters[2].localkilled=thisrec->kills[2];

}


void LWDiaryDetails::TotalUpAc(int& strikeac, int& attachedac, int& detachedac,int& myrole)
{
	Diary::RaidGroup* raidgroup = Squad_Diary.GetRaidGroup(grdtlsptr[*currentptr]);
	myrole=raidgroup->misstype;
	Diary::RaidPack* raidpack = Squad_Diary.GetRaidPack(raidgroup);
	Diary::RaidGroup*	otherraidgroup = Squad_Diary.GetFirstRaidGroup(raidpack);
	while(otherraidgroup)
	{
		Diary::Gruppen* othergr = Squad_Diary.GetFirstSquadron(otherraidgroup);
		while (othergr)
		{
			switch (otherraidgroup->misstype)
			{
				case MT_RAID:
				case MT_RECON:
				case MT_PATROL:
				{
					strikeac +=  othergr->noaclaunched;
					break;
				}
				case MT_ESCORT:
				{
					detachedac += othergr->noaclaunched;
					break;
				}
				case MT_CLOSEESCORT:
				{
					detachedac += othergr->noaclaunched;
					break;
				}
			}

			othergr = Squad_Diary.GetNextSquadron(othergr);
		}


		otherraidgroup = Squad_Diary.GetNextRaidGroup(otherraidgroup);
	}

}
void LWDiaryDetails::Refresh()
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
	rlistbox->AddColumn(80);
	rlistbox->AddColumn(60);

	rlistbox=GETDLGITEM(IDC_RLISTBOXOTHERS);
	rlistbox->Clear();
	rlistbox->AddColumn(60);
	rlistbox->AddColumn(60);
	rlistbox->AddString(RESSTRING(GRUPPE),0);
	rlistbox->AddString(RESSTRING(TASK),1);
	CRStatic*   s;


	if (		(*currentptr >= 0)
			&&	(grdtlsptr[*currentptr])
		)
	{
		Diary::RaidGroup* raidgroup;
		Diary::Gruppen*	grentry;
	 	raidgroup = Squad_Diary.GetRaidGroup(grdtlsptr[*currentptr]);

		Diary::Gruppen* othergr = Squad_Diary.GetFirstSquadron(raidgroup);
		rlistbox=GETDLGITEM(IDC_RLISTBOXOTHERS);
	

		while (othergr)
		{
			if (othergr != grdtlsptr[*currentptr] && othergr->noaclaunched)
			{
				Squadron* sq = &Node_Data[(SquadNum)othergr->squadnum];
				CString name = sq->ShortName() + "/";
				name = name + sq->SubName();

				rlistbox->AddString(name,0);

				raidgroup = Squad_Diary.GetRaidGroup(othergr);
				int cnt = (int)	raidgroup->misstype;
	 			rlistbox->AddString(RESLIST(MT_RAID, cnt),1);
 
			}
			othergr = Squad_Diary.GetNextSquadron(othergr);
		}

		raidgroup = Squad_Diary.GetRaidGroup(grdtlsptr[*currentptr]);
		if (raidgroup)
		{
			int	theTime = 0;

			s=GETDLGITEM(IDC_RSTATICDIARYDATE);
			Diary::RaidPack* raidpack = Squad_Diary.GetRaidPack(raidgroup);
			if (raidpack)
			{
				s->SetString(GetDateName(raidpack->date * SECSPERDAY, DATE_LONG));

				int strikeac = 0, attachedac = 0, detachedac = 0,myrole=0;
				TotalUpAc( strikeac, attachedac, detachedac ,myrole);
				s=GETDLGITEM(IDC_RSTATICMAIN);
				myrole&=Profile::AM_GROUPMASK;
				if (myrole==Profile::AM_LWPACKS)
					s->SetString(CSprintf("%i/%i",grdtlsptr[*currentptr]->noaclaunched,strikeac));
				else
					s->SetString(CSprintf("%i",strikeac));
				s=GETDLGITEM(IDC_RSTATICDETACHED);
				if (myrole==Profile::AM_DETACHED)
					s->SetString(CSprintf("%i/%i",grdtlsptr[*currentptr]->noaclaunched,detachedac));
				else
					s->SetString(CSprintf("%i",detachedac));
				s=GETDLGITEM(IDC_RSTATICATTACHED);
				if (myrole>=Profile::AM_ATTACHED)
					s->SetString(CSprintf("%i/%i",grdtlsptr[*currentptr]->noaclaunched,attachedac));
				else
					s->SetString(CSprintf("%i",attachedac));

				EncounteredAcType seenac[3]={{PT_BADMAX}};
				int hurrseen = 0, spitseen = 0, hurrkilled = 0, spitkilled = 0;
				TotalEncounteredAc(seenac);
				CRListBox* rlistbox;
				rlistbox=GETDLGITEM(IDC_RLISTBOXCTRL1);
				rlistbox->AddString(RESSTRING(TYPE),0);
				rlistbox->AddString(RESSTRING(ENCOUNTERED),1);
				rlistbox->AddString(RESSTRING(CLAIMS),2);
				for (int i=0;i<3;i++)
					if (seenac[i].encountered)
					{	
						if (seenac[i].localkilled>seenac[i].totalkilled)
							seenac[i].localkilled=seenac[i].totalkilled;
							
						rlistbox->AddString(RESLIST(SPIT_A,seenac[i].type),0);
 						rlistbox->AddString(CSprintf("%i",seenac[i].encountered),1);
						rlistbox->AddString(CSprintf("%i/%i",seenac[i].localkilled,seenac[i].totalkilled),2);
					}
				rlistbox->AddString(RESSTRING(TOTAL),0);
				rlistbox->AddString(CSprintf("%i",
					seenac[0].encountered+seenac[1].encountered+seenac[2].encountered),1);
				rlistbox->AddString(CSprintf("%i/%i",
					seenac[0].localkilled+seenac[1].localkilled+seenac[2].localkilled,
					seenac[0].totalkilled+seenac[1].totalkilled+seenac[2].totalkilled
					),2);

				theTime = raidpack->takeofftime;
			}
			else
			{
				s->SetString("");
				s=GETDLGITEM(IDC_RSTATICMAIN);
				s->SetString("");
				s=GETDLGITEM(IDC_RSTATICDETACHED);
				s->SetString("");
				s=GETDLGITEM(IDC_RSTATICATTACHED);
				s->SetString("");


			}
			s=GETDLGITEM(IDC_RSTATICPERSONNEL);
			s->SetString("");

			s=GETDLGITEM(IDC_RSTATICTARGET);
			if(!raidgroup->target)
			{
				s->SetString("");
				s=GETDLGITEM(IDC_RSTATICRESULT);
				s->SetString("");
			}
			else
			{
				s->SetString(GetTargName(raidgroup->target));

				s=GETDLGITEM(IDC_RSTATICRESULT);

				CString	missString;

				Squad_Diary.GetMissResult(grdtlsptr[*currentptr],raidgroup,missString);

				s->SetString(missString);
			}

			s=GETDLGITEM(IDC_RSTATICTASK);
			s->SetString(RESLIST(MT_RAID, raidgroup->misstype));

			s=GETDLGITEM(IDC_RSTATICTIME);

			if (raidgroup->targettime)
				theTime = raidgroup->targettime;
 			theTime/=60;
			s->SetString(CSprintf("%02i:%02i",theTime/60,theTime%60));


			s=GETDLGITEM(IDC_RSTATICAIRCRAFT);
			Squadron* sq  = Node_Data[*grnumptr];
			s->SetString(RESLIST(SPIT_A, sq->AcType()));
		}

		s=GETDLGITEM(IDC_RSTATICDAMAGED);
		s->SetString(CSprintf("%i",grdtlsptr[*currentptr]->numacdamaged));

		s=GETDLGITEM(IDC_RSTATICDESTROYED);
		s->SetString(CSprintf("%i",grdtlsptr[*currentptr]->numlosses));
		s=GETDLGITEM(IDC_RSTATICAIRCREW);
		s->SetString(CSprintf("%i",grdtlsptr[*currentptr]->numpilotslost));

	}else
	{



		s=GETDLGITEM(IDC_RSTATICDIARYDATE);
		s->SetString("");
		s=GETDLGITEM(IDC_RSTATICTASK);
		s->SetString("");
		s=GETDLGITEM(IDC_RSTATICTIME);
		s->SetString("");

		s=GETDLGITEM(IDC_RSTATICAIRCRAFT);
		s->SetString("");
		s=GETDLGITEM(IDC_RSTATICRESULT);
		s->SetString("");
		s=GETDLGITEM(IDC_RSTATICTARGET);
		s->SetString("");

		s=GETDLGITEM(IDC_RSTATICMAIN);
		s->SetString("");
		s=GETDLGITEM(IDC_RSTATICDETACHED);
		s->SetString("");
		s=GETDLGITEM(IDC_RSTATICATTACHED);
		s->SetString("");


		s=GETDLGITEM(IDC_RSTATICPERSONNEL);
		s->SetString("");

		s=GETDLGITEM(IDC_RSTATICDAMAGED);
		s->SetString("");
		s=GETDLGITEM(IDC_RSTATICDESTROYED);
		s->SetString("");
		s=GETDLGITEM(IDC_RSTATICAIRCREW);
		s->SetString("");
	}
	RefreshButtons();
}

void LWDiaryDetails::OnSelectedRradiodisplay(long ButtonNum) 
{
	parent->RefreshData(0);
	CRRadio* pradio;
	pradio=GETDLGITEM(IDC_RRADIODISPLAY);
	pradio->SetCurrentSelection(0);
	
}

BOOL LWDiaryDetails::OnInitDialog() 
{
	CDialog::OnInitDialog();
	
	Refresh();

	lwdiary_timer=SetTimer(DPlay::TIMER_DEBRIEF,0,NULL);
	_DPlay.SendStatusChange(DPlay::CPS_DEBRIEF);

	return TRUE;
}

void LWDiaryDetails::OnSelectRlistboxctrl1(long row, long column) 
{
	
}

void LWDiaryDetails::OnSelectRlistboxothers(long row, long column) 
{
	if (row>0 && *currentptr >= 0)
	{
		Diary::RaidGroup* raidgroup;
		raidgroup = Squad_Diary.GetRaidGroup((Diary::Squadron*)grdtlsptr[*currentptr]);
		Diary::Gruppen* othergr = Squad_Diary.GetFirstSquadron(raidgroup);
		int index = 0;
		while (othergr)
		{
			if (othergr != grdtlsptr[*currentptr] && othergr->noaclaunched)
				index++;
			if (index == row)
				break;
			else
				othergr = Squad_Diary.GetNextSquadron(othergr);
		}
		if (index == row && othergr)
		{	
			*grnumptr = (SquadNum)othergr->squadnum;
			LWDiary::FillGruppeDetails(*grnumptr,othergr,grdtlsptr,*currentptr);

			parent->RefreshData(2);
			Refresh();
		}
	}
	
}

void LWDiaryDetails::OnClickedRbuttonNext() 
{
	*currentptr = *currentptr + 1;
	Refresh();
	
}

void LWDiaryDetails::OnClickedRbuttonPrev() 
{
	*currentptr = *currentptr - 1;
	Refresh();
	
}

void LWDiaryDetails::OnDestroy() 
{
	CDialog::OnDestroy();
	
	KillTimer(lwdiary_timer);
}

void LWDiaryDetails::OnTimer(UINT nIDEvent) 
{
	if (nIDEvent==lwdiary_timer && _DPlay.PlayerCreated)
	{
		_DPlay.UIUpdateMainSheet();
	}
	
	CDialog::OnTimer(nIDEvent);
}

#if defined(BOB_LINUX)
#include "BOBSCRMAP.H"
void LWDiaryDetails::BobDetail(int entry, std::vector<std::string>& out)
{
	out.clear();
	if (entry < 0 || entry >= LWDiary::MAX_SQDETAILS || !grdtlsptr[entry]) return;
	Diary::RaidGroup* raidgroup = Squad_Diary.GetRaidGroup(grdtlsptr[entry]);
	if (!raidgroup) return;
	const int keep = *currentptr;
	*currentptr = entry;
	Diary::RaidPack* raidpack = Squad_Diary.GetRaidPack(raidgroup);
	std::string task = bsS(RESLIST(MT_RAID, raidgroup->misstype));
	out.push_back(raidpack ? bsS(GetDateName(raidpack->date * SECSPERDAY, DATE_LONG)) + ", " + task : task);
	int theTime = raidpack ? raidpack->takeofftime : 0;
	if (raidgroup->targettime) theTime = raidgroup->targettime;
	theTime /= 60;
	Squadron* gsq = Node_Data[*grnumptr];
	out.push_back("Time: " + bsS(CSprintf("%02i:%02i", theTime / 60, theTime % 60)) + ", " + bsS(RESLIST(SPIT_A, gsq->AcType())));
	if (raidgroup->target) {
		out.push_back("Target: " + bsS(GetTargName(raidgroup->target)));
		CString miss;
		Squad_Diary.GetMissResult(grdtlsptr[entry], raidgroup, miss);
		if (!miss.IsEmpty()) out.push_back("Result: " + bsS(miss));
	}
	if (raidpack) {
		int strikeac = 0, attachedac = 0, detachedac = 0, myrole = 0;
		TotalUpAc(strikeac, attachedac, detachedac, myrole);
		myrole &= Profile::AM_GROUPMASK;
		std::string own = bsI(grdtlsptr[entry]->noaclaunched) + "/";
		out.push_back("Launched: strike " + (myrole == Profile::AM_LWPACKS ? own : "") + bsI(strikeac) + ", detached escort "
		              + (myrole == Profile::AM_DETACHED ? own : "") + bsI(detachedac) + ", attached escort "
		              + (myrole >= Profile::AM_ATTACHED ? own : "") + bsI(attachedac));
		EncounteredAcType seenac[3] = { { PT_BADMAX } };
		TotalEncounteredAc(seenac);
		for (int i = 0; i < 3; i++) if (seenac[i].encountered) {
			int lk = seenac[i].localkilled > seenac[i].totalkilled ? seenac[i].totalkilled : seenac[i].localkilled;
			out.push_back(bsS(RESLIST(SPIT_A, seenac[i].type)) + ": encountered " + bsI(seenac[i].encountered) + ", claims " + bsI(lk) + "/"
			              + bsI(seenac[i].totalkilled));
		}
	}
	out.push_back("Damaged " + bsI(grdtlsptr[entry]->numacdamaged) + ", destroyed " + bsI(grdtlsptr[entry]->numlosses) + ", aircrew lost "
	              + bsI(grdtlsptr[entry]->numpilotslost));
	std::string others;
	for (Diary::Gruppen* o = Squad_Diary.GetFirstSquadron(raidgroup); o; o = Squad_Diary.GetNextSquadron(o)) {
		if (o == grdtlsptr[entry] || !o->noaclaunched) continue;
		Squadron* sq = &Node_Data[(SquadNum)o->squadnum];
		Diary::RaidGroup* org = Squad_Diary.GetRaidGroup(o);
		std::string nm = bsS(sq->ShortName()) + "/" + bsS(sq->SubName());
		if (org) nm += " (" + bsS(RESLIST(MT_RAID, (int)org->misstype)) + ")";
		others += (others.empty() ? "" : ", ") + nm;
	}
	if (!others.empty()) out.push_back("Other units: " + others);
	*currentptr = keep;
}
#endif

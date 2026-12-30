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
#include "../H/ACALLOC.H"

#ifdef _DEBUG
#ifndef THIS_FILE_DEFINED
#undef THIS_FILE
static char THIS_FILE[] = __FILE__;
#endif
#endif

 RDialog*	AircraftAllocation::Make()
{
   	FileNum artnum;

	if (RFullPanelDial::gameside == RFullPanelDial::SIDE_LW)
  		artnum = FIL_D_LUFTWAFFE_ALLOC;
	else
		artnum = FIL_D_AIRCRAFTALLOC;



	 
	return
		MakeTopDialog(::Place(POSN_CENTRE,POSN_CENTRE),
			DialBox(artnum,new AircraftAllocation())
			);
}


AircraftAllocation::AircraftAllocation(CWnd* pParent )
	: RowanDialog(AircraftAllocation::IDD, pParent)
{
}


void AircraftAllocation::DoDataExchange(CDataExchange* pDX)
{
	CDialog::DoDataExchange(pDX);
	DDX_Control(pDX, IDC_STATIC_AIRCRAFT0, m_IDC_STATIC_AIRCRAFT0);
	DDX_Control(pDX, IDC_STATIC_AIRCRAFT1, m_IDC_STATIC_AIRCRAFT1);
	DDX_Control(pDX, IDC_STATIC_AIRCRAFT2, m_IDC_STATIC_AIRCRAFT2);
	DDX_Control(pDX, IDC_STATIC_AIRCRAFT3, m_IDC_STATIC_AIRCRAFT3);
	DDX_Control(pDX, IDC_STATIC_AIRCRAFT4, m_IDC_STATIC_AIRCRAFT4);
	DDX_Control(pDX, IDC_STATIC_AIRCRAFT5, m_IDC_STATIC_AIRCRAFT5);
	DDX_Control(pDX, IDC_STATIC_AIRFIELD0, m_IDC_STATIC_AIRFIELD0);
	DDX_Control(pDX, IDC_STATIC_AIRFIELD1, m_IDC_STATIC_AIRFIELD1);
	DDX_Control(pDX, IDC_STATIC_AIRFIELD2, m_IDC_STATIC_AIRFIELD2);
	DDX_Control(pDX, IDC_STATIC_AIRFIELD3, m_IDC_STATIC_AIRFIELD3);
	DDX_Control(pDX, IDC_STATIC_AIRFIELD4, m_IDC_STATIC_AIRFIELD4);
	DDX_Control(pDX, IDC_STATIC_AIRFIELD5, m_IDC_STATIC_AIRFIELD5);
	DDX_Control(pDX, IDC_STATIC_ETA0, m_IDC_STATIC_ETA0);
	DDX_Control(pDX, IDC_STATIC_ETA1, m_IDC_STATIC_ETA1);
	DDX_Control(pDX, IDC_STATIC_ETA2, m_IDC_STATIC_ETA2);
	DDX_Control(pDX, IDC_STATIC_ETA3, m_IDC_STATIC_ETA3);
	DDX_Control(pDX, IDC_STATIC_ETA4, m_IDC_STATIC_ETA4);
	DDX_Control(pDX, IDC_STATIC_ETA5, m_IDC_STATIC_ETA5);
	DDX_Control(pDX, IDC_STATIC_RATE0, m_IDC_STATIC_RATE0);
	DDX_Control(pDX, IDC_STATIC_RATE1, m_IDC_STATIC_RATE1);
	DDX_Control(pDX, IDC_STATIC_RATE2, m_IDC_STATIC_RATE2);
	DDX_Control(pDX, IDC_STATIC_RATE3, m_IDC_STATIC_RATE3);
	DDX_Control(pDX, IDC_STATIC_RATE4, m_IDC_STATIC_RATE4);
	DDX_Control(pDX, IDC_STATIC_RATE5, m_IDC_STATIC_RATE5);
	DDX_Control(pDX, IDC_RSTATICCTRL1, m_IDC_RSTATICCTRL1);
	DDX_Control(pDX, IDC_COMBO_SQUAD0, m_IDC_COMBO_SQUAD0);
	DDX_Control(pDX, IDC_COMBO_SQUAD1, m_IDC_COMBO_SQUAD1);
	DDX_Control(pDX, IDC_COMBO_SQUAD2, m_IDC_COMBO_SQUAD2);
	DDX_Control(pDX, IDC_COMBO_SQUAD3, m_IDC_COMBO_SQUAD3);
	DDX_Control(pDX, IDC_COMBO_SQUAD4, m_IDC_COMBO_SQUAD4);
	DDX_Control(pDX, IDC_COMBO_SQUAD5, m_IDC_COMBO_SQUAD5);
	DDX_Control(pDX, IDC_SPIN_REQUIREMENT0, m_IDC_SPIN_REQUIREMENT0);
	DDX_Control(pDX, IDC_SPIN_REQUIREMENT1, m_IDC_SPIN_REQUIREMENT1);
	DDX_Control(pDX, IDC_SPIN_REQUIREMENT2, m_IDC_SPIN_REQUIREMENT2);
	DDX_Control(pDX, IDC_SPIN_REQUIREMENT3, m_IDC_SPIN_REQUIREMENT3);
	DDX_Control(pDX, IDC_SPIN_REQUIREMENT4, m_IDC_SPIN_REQUIREMENT4);
	DDX_Control(pDX, IDC_SPIN_REQUIREMENT5, m_IDC_SPIN_REQUIREMENT5);
	DDX_Control(pDX, IDC_STAIC_READY0, m_IDC_STAIC_READY0);
	DDX_Control(pDX, IDC_STAIC_READY1, m_IDC_STAIC_READY1);
	DDX_Control(pDX, IDC_STAIC_READY2, m_IDC_STAIC_READY2);
	DDX_Control(pDX, IDC_STAIC_READY3, m_IDC_STAIC_READY3);
	DDX_Control(pDX, IDC_STAIC_READY4, m_IDC_STAIC_READY4);
	DDX_Control(pDX, IDC_STAIC_READY5, m_IDC_STAIC_READY5);
	DDX_Control(pDX, IDC_STATICPRODUCTIONPAUSED, m_IDC_STATICPRODUCTIONPAUSED);
}


BEGIN_MESSAGE_MAP(AircraftAllocation, CDialog)
END_MESSAGE_MAP()

void AircraftAllocation::SetSide()
{
	CRStatic*   s;
	CRCombo* combo;
	CRSpinBut* spinbut;

	int k,i;

	if (RFullPanelDial::gameside == RFullPanelDial::SIDE_LW)
	{
		s= GETDLGITEM(IDC_RSTATICCTRL1);
		s->SetString(RESSTRING(GRUPPE));
		
		k = 0;
		if (Node_Data.production[6].recipient	!= SQ_ZERO)
			actoalloc[k++] = 6;
		if (Node_Data.production[7].recipient	!= SQ_ZERO)
			actoalloc[k++] = 7;
		if (Node_Data.production[9].recipient	!= SQ_ZERO)
			actoalloc[k++] = 9;
		if (Node_Data.production[10].recipient	!= SQ_ZERO)
			actoalloc[k++] = 10;
		if (Node_Data.production[11].recipient	!= SQ_ZERO)
			actoalloc[k++] = 11;
		actoalloc[k] = -1;

	}else
	{
		s= GETDLGITEM(IDC_RSTATICCTRL1);
		s->SetString(RESSTRING(SQUADRON));
		k = 0;
		if (Node_Data.production[0].recipient	!= SQ_ZERO)
			actoalloc[k++] = 0;
		if (Node_Data.production[2].recipient	!= SQ_ZERO)
			actoalloc[k++] = 2;
		actoalloc[k] = -1;

	}
	for (i =0;i<k;i++)
	{
		s= GETDLGITEM(IDC_STATIC_AIRCRAFT0+i);
		s->ShowWindow(true);
		s= GETDLGITEM(IDC_STATIC_AIRFIELD0+i);
		s->ShowWindow(true);
		s= GETDLGITEM(IDC_STAIC_READY0+i);
		s->ShowWindow(true);
		s= GETDLGITEM(IDC_STATIC_ETA0+i);
		s->ShowWindow(true);
		s= GETDLGITEM(IDC_STATIC_RATE0+i);
		s->ShowWindow(true);
		combo=GETDLGITEM(IDC_COMBO_SQUAD0+i);
		combo->ShowWindow(true);
		spinbut=GETDLGITEM(IDC_SPIN_REQUIREMENT0+i);
		spinbut->ShowWindow(true);
		}
	for (i =k;i<5;i++)
	{
		s= GETDLGITEM(IDC_STATIC_AIRCRAFT0+i);
		s->ShowWindow(false);
		s= GETDLGITEM(IDC_STATIC_AIRFIELD0+i);
		s->ShowWindow(false);
		s= GETDLGITEM(IDC_STAIC_READY0+i);
		s->ShowWindow(false);
		s= GETDLGITEM(IDC_STATIC_ETA0+i);
		s->ShowWindow(false);
		s= GETDLGITEM(IDC_STATIC_RATE0+i);
		s->ShowWindow(false);
		combo=GETDLGITEM(IDC_COMBO_SQUAD0+i);
		combo->ShowWindow(false);
		spinbut=GETDLGITEM(IDC_SPIN_REQUIREMENT0+i);
		spinbut->ShowWindow(false);
	}

	s= GETDLGITEM(IDC_STATICPRODUCTIONPAUSED);
	if (k!=0)
		s->ShowWindow(false);
	else
		s->ShowWindow(true);

}

void AircraftAllocation::RefreshOneLine(int i)
{
	CRStatic*   s;
 	CRSpinBut* spinbut;
	Squadron* sq = &Node_Data[Node_Data.production[actoalloc[i]].recipient];

		s= GETDLGITEM(IDC_STATIC_AIRCRAFT0+i);
		s->SetString(RESLIST(SPIT_A, actoalloc[i]));

		s= GETDLGITEM(IDC_STATIC_AIRFIELD0+i);
		sq = &Node_Data[Node_Data.production[actoalloc[i]].recipient];
		s->SetString(GetTargName(sq->homeairfield));

		s= GETDLGITEM(IDC_STAIC_READY0+i);
		CString str = CSprintf("%i", sq->acavail) + "(" + 
						CSprintf("%i", sq->acavail + sq->acquickrepairable + sq->acslowrepairable) + ")";					
		s->SetString(str);


  		spinbut=GETDLGITEM(IDC_SPIN_REQUIREMENT0+i);
		if (RFullPanelDial::gameside == RFullPanelDial::SIDE_LW)
			spinbut->Clear()->MakeNumList(45,0,1)->SetIndex(Node_Data.production[actoalloc[i]].required);
		else
			spinbut->Clear()->MakeNumList(28,0,1)->SetIndex(Node_Data.production[actoalloc[i]].required);

		 
		s= GETDLGITEM(IDC_STATIC_ETA0+i);
		int t=Node_Data.production[actoalloc[i]].nextaceta/60;
		if (t>=22*60)
			if (t>=(22+22-7)*60)
			{
				t-=(22-7)*2*60;
				s->SetForeColor(RGB(255,0,0));
			}
			else
			{
				t-=(22-7)*60;
				s->SetForeColor(RGB(250,200,0));
			}
		s->SetString(CSprintf("%02i:%02i",t/60,t%60));

		s= GETDLGITEM(IDC_STATIC_RATE0+i);
		
		s->SetString(CSprintf("%i", Node_Data.production[actoalloc[i]].acperweek));

}
void AircraftAllocation::Refresh()
{

	int i = 0;

	while (actoalloc[i] != -1)
	{
		RefreshOneLine(i);


 		i++;
	}
}
void AircraftAllocation::FillOneSqCombo(int i)
{

	CRCombo* combo;
	int recipientfound = -1;

	combo=GETDLGITEM(IDC_COMBO_SQUAD0+i);
	combo->Clear();
	int j = 0;
	int recipcount=0;
	if (RFullPanelDial::gameside == RFullPanelDial::SIDE_LW)
	{
		int wader;
		Gruppen* sq;
	   	while (Node_Data.gruppe[j].squadron != SQ_ZERO)
		{


			sq = &Node_Data.gruppe[j];
			int actype= sq->AcType();
			if (
					(actype == actoalloc[i])
				&&	(sq->periodsuntilready != Gruppen::BUSY_IN_EUROPE)
				)
				{
					CString name = sq->ShortName() + "/";
					name = name + sq->SubName();
					combo->AddString(name);
					if (Node_Data.gruppe[j].squadron == Node_Data.production[actoalloc[i]].recipient)
						recipientfound = recipcount;
					recipcount++;
				}	
			j++;
		}
	}else
	{
		Squadron* sq;
		sq = Node_Data[Node_Data.production[actoalloc[i]].recipient];
		while (Node_Data.squadron[j].squadron != SQ_ZERO)
		{
			sq = Node_Data[Node_Data.squadron[j].squadron];
			int actype= sq->AcType();
			if (
					((actype&-2) == actoalloc[i])
				)
			{
				combo->AddString(sq->SubName());
				if (Node_Data.squadron[j].squadron == Node_Data.production[actoalloc[i]].recipient)
				recipientfound = recipcount;

				recipcount++;


			}
			j++;
		}
	}
	if (recipientfound!=-1)
		combo->SetIndex(recipientfound);


}

void AircraftAllocation::FillSqCombo()
{
	int i = 0;
	while (actoalloc[i] != -1)
	{
		FillOneSqCombo(i);
 		i++;
	}


}
BOOL AircraftAllocation::OnInitDialog() 
{
	CDialog::OnInitDialog();
	
	CRStatic*   s;
	CRCombo* combo;
 	CRSpinBut* spinbut;

	SetSide();

	Refresh();

	FillSqCombo();
#if defined(BOB_LINUX)
	BobScrOpen();
#endif
 
	return TRUE;
}

BEGIN_EVENTSINK_MAP(AircraftAllocation, CDialog)
	ON_EVENT_RANGE(AircraftAllocation, IDC_SPIN_REQUIREMENT0, IDC_SPIN_REQUIREMENT4,1 , OnTextChangedSpinRequirement0, VTS_I4 VTS_BSTR VTS_I2)
	ON_EVENT_RANGE(AircraftAllocation, IDC_COMBO_SQUAD0, IDC_COMBO_SQUAD4,1 , OnTextChangedComboSquad0, VTS_I4 VTS_BSTR VTS_I2)
END_EVENTSINK_MAP()

void AircraftAllocation::OnTextChangedSpinRequirement0(int id, LPCTSTR caption, short Index) 
{
	int linenum = id - IDC_SPIN_REQUIREMENT0;

	Node_Data.production[actoalloc[linenum]].required = Index;
  	RefreshOneLine(linenum);
	
}

void AircraftAllocation::OnTextChangedComboSquad0(int id, LPCTSTR Caption, short index) 
{

	int linenum = id - IDC_COMBO_SQUAD0;
	Squadron* sq;
	int recipient;
	{
			int j = 0, count = -1;
		if (RFullPanelDial::gameside == RFullPanelDial::SIDE_LW)
		{
			while  (		(Node_Data.gruppe[j].squadron != SQ_ZERO) &&	(count != index) )
			{
				sq = Node_Data[Node_Data.gruppe[j].squadron];
				int actype= sq->AcType();
				if (	(actype == actoalloc[linenum])		)
					count ++;
				j++;

			}
			if (index == count)
				Node_Data.production[actoalloc[linenum]].recipient = Node_Data.gruppe[j-1].squadron;

		}else
		{
			while  (		(Node_Data.squadron[j].squadron != SQ_ZERO)	 &&	(count != index)   )
			{
				sq = Node_Data[Node_Data.squadron[j].squadron];
				int actype= sq->AcType();
				if (	((actype&-2) == actoalloc[linenum])		)
					count ++;
				j++;

			}
 			if (index == count)
				Node_Data.production[actoalloc[linenum]].recipient = Node_Data.squadron[j-1].squadron;

		}
	}
	FillOneSqCombo(linenum);
  	RefreshOneLine(linenum);


	
}

#if defined(BOB_LINUX)
#include "BOBSCRMAP.H"
static AircraftAllocation* g_bobAlloc = NULL;
static int bobAllocAlive(void) { return g_bobAlloc && MainToolBar().LoggedChild(CMainToolbar::ACALLOC) != NULL; }
static std::string bobAllocRefresh(void) { return g_bobAlloc ? g_bobAlloc->BobScrJson() : std::string(); }
static void bobAllocEvent(void) { if (g_bobAlloc) g_bobAlloc->BobScrEvent(); }
static void bobAllocClose(void)
{
	bsLog("acalloc: closed by the player -> the toolbar's own close", "");
	g_bobAlloc = NULL;
	if (MainToolBar().LoggedChild(CMainToolbar::ACALLOC)) MainToolBar().CloseLoggedChild(CMainToolbar::ACALLOC);
}
AircraftAllocation::~AircraftAllocation() { if (g_bobAlloc == this) g_bobAlloc = NULL; }

static void bobAllocReceivers(int actype, std::vector<int>& sqs, std::vector<std::string>& names)
{
	if (RFullPanelDial::gameside == RFullPanelDial::SIDE_LW) {
		for (int j = 0; Node_Data.gruppe[j].squadron != SQ_ZERO; j++) {
			Gruppen* sq = &Node_Data.gruppe[j];
			if (sq->AcType() == actype && sq->periodsuntilready != Gruppen::BUSY_IN_EUROPE) {
				sqs.push_back(Node_Data.gruppe[j].squadron);
				names.push_back(bsS(sq->ShortName()) + "/" + bsS(sq->SubName()));
			}
		}
	} else {
		for (int j = 0; Node_Data.squadron[j].squadron != SQ_ZERO; j++) {
			Squadron* sq = Node_Data[Node_Data.squadron[j].squadron];
			if ((sq->AcType() & -2) == actype) { sqs.push_back(Node_Data.squadron[j].squadron); names.push_back(bsS(sq->SubName())); }
		}
	}
}

std::string AircraftAllocation::BobScrJson()
{
	bool lw = RFullPanelDial::gameside == RFullPanelDial::SIDE_LW;
	BobScrForm f;
	std::string who = lw ? bsS(RESSTRING(GRUPPE)) : bsS(RESSTRING(SQUADRON));
	int n = 0; while (n < 6 && actoalloc[n] != -1) n++;
	f.begin(lw ? "lw" : "raf", true, bsS(GetDateName((int)MMC.currdate, DATE_LONG)).c_str(), "Aircraft Allocation",
	        n ? "New aircraft from the factories go to the unit chosen for each type. Left and Right change the receiver and the number required."
	          : "Production is paused: there are no new aircraft to allocate.");
	if (!n) { f.section("Production"); f.info("New aircraft", "Production paused"); }
	for (int i = 0; i < n; i++) {
		int a = actoalloc[i];
		Squadron* sq = &Node_Data[Node_Data.production[a].recipient];
		f.section(bsS(RESLIST(SPIT_A, a)).c_str());
		std::vector<int> sqs; std::vector<std::string> names;
		bobAllocReceivers(a, sqs, names);
		int cur = -1;
		for (size_t k = 0; k < sqs.size(); k++) if (sqs[k] == Node_Data.production[a].recipient) cur = (int)k;
		std::string key = "recipient_" + bsI(i);
		if (names.size() >= 2 && names.size() <= 64 && cur >= 0) {
			std::vector<const char*> p; for (size_t k = 0; k < names.size(); k++) p.push_back(names[k].c_str());
			f.choice(key.c_str(), who.c_str(), cur, &p[0], (int)p.size());
		} else
			f.info(who.c_str(), cur >= 0 ? names[cur].c_str() : bsS(sq->SubName()).c_str());
		f.info("Airfield", bsS(GetTargName(sq->homeairfield)).c_str());
		f.info("Ready (total)", (bsI(sq->acavail) + " (" + bsI(sq->acavail + sq->acquickrepairable + sq->acslowrepairable) + ")").c_str());
		key = "required_" + bsI(i);
		f.num(key.c_str(), "Required", Node_Data.production[a].required, 0, lw ? 44 : 27);
		int t = Node_Data.production[a].nextaceta / 60;
		std::string when;
		if (t >= 22 * 60) { if (t >= (22 + 22 - 7) * 60) { t -= (22 - 7) * 2 * 60; when = " (the day after next)"; } else { t -= (22 - 7) * 60; when = " (the next day)"; } }
		f.info("ETA", (bsS(CSprintf("%02i:%02i", t / 60, t % 60)) + when).c_str());
		f.info("Rate per week", bsI(Node_Data.production[a].acperweek).c_str());
	}
	return f.end();
}

void AircraftAllocation::BobScrOpen()
{
	if (!bob_scr_wanted() || m_pView->m_currentpage != 0 || !bob_scr_listed("acalloc")) return;
	g_bobAlloc = this;
	std::string j = BobScrJson();
	if (bob_scr_open_live("acalloc", j, bobAllocClose, bobAllocEvent, bobAllocRefresh, bobAllocAlive))
		bsLog("acalloc: sent", bsI((long)j.size()) + " bytes");
	else
		g_bobAlloc = NULL;
}

void AircraftAllocation::BobScrEvent()
{
	std::string kind = bob_scr_event_str("kind");
	if (kind != "set") { bsLog("acalloc: unknown event ignored", kind); return; }
	std::string key = bob_scr_event_str("key");
	long v = bob_scr_event_int("value", -1);
	int n = 0; while (n < 6 && actoalloc[n] != -1) n++;
	size_t us = key.rfind('_');
	int i = us == std::string::npos ? -1 : atoi(key.c_str() + us + 1);
	if (i < 0 || i >= n || i > 4) { bsLog("acalloc: a line that is not shown ignored", key); return; }
	if (key.compare(0, 9, "required_") == 0) {
		if (v < 0 || v > (RFullPanelDial::gameside == RFullPanelDial::SIDE_LW ? 44 : 27)) return;
		OnTextChangedSpinRequirement0(IDC_SPIN_REQUIREMENT0 + i, "", (short)v);
		bsLog("acalloc: required -> OnTextChangedSpinRequirement0", key + "=" + bsI(v));
	} else if (key.compare(0, 10, "recipient_") == 0) {
		std::vector<int> sqs; std::vector<std::string> names;
		bobAllocReceivers(actoalloc[i], sqs, names);
		if (v < 0 || v >= (long)sqs.size()) return;
		Node_Data.production[actoalloc[i]].recipient = (SquadNum)sqs[v];
		FillOneSqCombo(i);
		RefreshOneLine(i);
		bsLog("acalloc: recipient -> production.recipient (FillOneSqCombo, RefreshOneLine)", key + "=" + names[v]);
	} else bsLog("acalloc: unknown row ignored", key);
}
#endif

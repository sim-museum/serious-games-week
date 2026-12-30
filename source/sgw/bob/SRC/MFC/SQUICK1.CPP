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
#include	"MATHASM.H"
#include	"BITFIELD.H"
#include "FULLPANE.H"
#include "RRADIO.H"
#include "COMMS.H"
#include "WINMOVE.H"   
#include "PACKAGE.H"
#if BOB_LINUX
extern "C" int bob_mp_game(int*);
extern "C" int bob_mp_matches_old(void);
extern "C" int bob_mp_story_mission(int);
extern "C" int bob_mp_offered_mission(int);
extern "C" int bob_mp_places_of(int i);
extern "C" int bob_mp_players_in(void);
#endif

#ifdef _DEBUG
#ifndef THIS_FILE_DEFINED
#undef THIS_FILE
static char THIS_FILE[] = __FILE__;
#endif
#endif

typedef	 QuickFields	Q;
typedef	 QuickFields::QFD	QFD;
#ifndef QFDFIELD
#define QFDFIELD
MAKEFIELD(QFD,0,Q::QFD_LAST);
#endif

QFDField	CSQuick1::nonplayer;
CSQuick1::CSQuick1(CWnd* pParent )
	: RowanDialog(CSQuick1::IDD, pParent)
{
	wassingle=false;
	if (currquickmiss==-1)
	{

		currquickmiss=0;
		currquickfamily=0;
		quickdef=quickmissions[currquickmiss];
		if (RFullPanelDial::incomms)
		{

			if (!_DPlay.Side && _DPlay.GameType==DPlay::COMMSQUICKMISSION)
				quickdef.plside=1;
		}
	}
	Todays_Packages[0].packagestatus=Profile::PS_SPARE;
	quickdef.parent=this;
	nonplayer=0;
	nonplayer	|=Q::QFD_BRIT_BOMBER_AUTO_ONLY;
	nonplayer	|=Q::QFD_BRIT_PLAYER_AUTO_IS_AUTO;
	nonplayer	|=Q::QFD_FIXED_AUTO;
	nonplayer	|=Q::QFD_FIXED_NUM_AUTO;
	nonplayer	|=Q::QFD_GERM_BOMBER_AUTO_ONLY;
	nonplayer	|=Q::QFD_GERM_BOMBER_PLAYER_AUTO_IS_AUTO;
}

void CSQuick1::MakeFlightCombo()
{
}
void CSQuick1::DoDataExchange(CDataExchange* pDX)
{
	quickdef.parent=this;
	CDialog::DoDataExchange(pDX);
	DDX_Control(pDX,IDC_SDETAIL1,m_IDC_SDETAIL1);
	DDX_Control(pDX,IDC_RSTATICCTRL4,m_IDC_RSTATICCTRL4);
	DDX_Control(pDX,IDC_SDETAIL2,m_IDC_SDETAIL2);
	DDX_Control(pDX,IDC_RSTATICCTRL24,m_IDC_RSTATICCTRL24);
	DDX_Control(pDX,IDC_RSTATICCTRL7,m_IDC_RSTATICCTRL7);
	DDX_Control(pDX,IDC_MISSLISTS,m_IDC_MISSLISTS);
	DDX_Control(pDX,IDC_FLIGHTNUM,m_IDC_FLIGHTNUM);
	DDX_Control(pDX,IDC_ELTNUM,m_IDC_ELTNUM);
	DDX_Control(pDX,IDC_WEATHER,m_IDC_WEATHER);
	DDX_Control(pDX,IDC_TARGTYPE,m_IDC_TARGTYPE);
	DDX_Control(pDX,IDC_TARGNAME,m_IDC_TARGNAME);
	DDX_Control(pDX,IDC_RRADIO,m_IDC_RRADIO);
	DDX_Control(pDX,IDC_DISABLEDEMO,m_IDC_DISABLEDEMO);
	DDX_Control(pDX, IDC_FAMILYLISTS, m_IDC_FAMILYLISTS);

}

BOOL CSQuick1::OnInitDialog() 
{

#if BOB_LINUX
	if (getenv("BOB_TRACE_QMLIST")) { static int done = 0; if (!done) { done = 1;
		for (int k = 0; quickmissions[k].missionname != NULL && k < 128; k++) {
			bool lone = false;
			for (int s = 0; s < 2; s++) for (int w = 0; w < 8; w++) for (int g = 0; g < 4; g++) {
				int d = quickmissions[k].line[s][w][g].duty & QuickFields::QFD_MASK;
				if (d == QuickFields::QFD_BRIT_LONE || d == QuickFields::QFD_GERM_LONE) lone = true; }
			fprintf(stderr, "[qmtable] %d \"%s\" lone=%d\n", k, (const char*)LoadResString(quickmissions[k].missionname), (int)lone); } } }
#endif

	CDialog::OnInitDialog();

	QuickParameters::SetWeather(CSQuick1::quickdef.weather);
	QuickParameters::SetTime(CSQuick1::quickdef.time);

	CRRadio* pradio;
	CString string;

	if (_DPlay.PlayerCreated)
	{
		FullPanel()->ResetQuitOption();
	}

	pradio=GETDLGITEM(IDC_RRADIO);
	string.LoadString(IDS_SCENARIO);
	pradio->AddButton(string);

	string.LoadString(IDS_PARAMETERS);
	pradio->AddButton(string);

	string.LoadString(IDS_UN);
	pradio->AddButton(string);
	string.LoadString(IDS_RED);
	pradio->AddButton(string);

	CRCombo* combo;
	combo=GETDLGITEM(IDC_FAMILYLISTS);
	char i = 0,j=0;
	int	currtitle = quickmissions[0].titlename;
	if (MissionsFound(i, currtitle))
	{
		combo->AddString(LoadResString(quickmissions[0].titlename));
 		missionfamily[j++] = 0;
	}
	while (quickmissions[i].missionname !=NULL)
	{
		if (quickmissions[i].titlename != currtitle)
		{
			currtitle = quickmissions[i].titlename;
 			if (MissionsFound(i, currtitle))
			{
				combo->AddString(LoadResString(quickmissions[i].titlename));
				missionfamily[j++] = i;
			}

		}
		i++;
	}
	missionfamily[j] = 255;
#if BOB_LINUX
	{ static int seeded = 0; const char* qix = getenv("BOB_QM_INDEX");
	  if (!qix && getenv("BOB_QM_PRESELECT")) qix = getenv("BOB_QM_PRESELECT");
	  static char mpq[16]; { int gi = 0;
	    if (!qix && RFullPanelDial::incomms && bob_mp_game(&gi) == DPlay::COMMSQUICKMISSION) { snprintf(mpq, sizeof mpq, "%d", gi); qix = mpq; } }
	  if (!seeded && (RFullPanelDial::incomms || getenv("BOB_QM_PRESELECT")) && qix) { seeded = 1; int q = atoi(qix), f = 0;
		while (f + 1 < j && missionfamily[f + 1] <= q) f++;
		currquickfamily = f; currquickmiss = q; quickdef = quickmissions[q];
		if (!_DPlay.Side && _DPlay.GameType == DPlay::COMMSQUICKMISSION) quickdef.plside = 1;
		if (getenv("BOB_TRACE_QMLIST")) fprintf(stderr, "[mpqs] preselect mission %d family %d of %d\n", q, f, (int)j); } }
#endif
#if defined(BOB_LINUX)
	if (getenv("BOB_TRACE_QS")) {
		for (int f = 0; f < j; f++) {
			char nm[128]; nm[0] = 127;
			int idx = missionfamily[f];
			const char* s = LoadResString(quickmissions[idx].titlename);
			fprintf(stderr, "[qs] family[%d] = quickmissions[%d] \"%s\"\n", f, idx, s ? s : "(null)");
		}
		fprintf(stderr, "[qs] %d families total\n", j);
	}
#endif
	combo->SetIndex(currquickfamily);


	RefreshMissionCombo();

	wassingle=false;
	ReinitCombo();

	if (_DPlay.PlayerCreated)
	{
		_DPlay.SendStatusChange(DPlay::CPS_MISSIONBRIEF);
	}

	 missbrief_timer=SetTimer(DPlay::TIMER_MISSIONBRIEF,0,NULL); 

	return TRUE;

}
bool	CSQuick1::MissionsFound(int i, int	currtitle)
{
	bool multifound = false;
	if (!RFullPanelDial::incomms)
		multifound=true;
	else
	{
		while (			(quickmissions[i].missionname !=NULL)
				  &&	(quickmissions[i].titlename == currtitle)
			  )
		{
			 if (MissionAllowed(i))
			 {
				multifound = true;
				break;
			 }
 			i++;
		}
	}
	return (multifound);
}
bool	CSQuick1::MissionAllowed(int i)
{
	bool	missallowed=true;
#if BOB_LINUX
	if (getenv("BOB_TRACE_QMLIST")) { static unsigned char seen[128]; if (i >= 0 && i < 128 && !seen[i]) { seen[i] = 1;
		fprintf(stderr, "[qmlist] mission %d \"%s\" incomms=%d\n", i, (const char*)LoadResString(quickmissions[i].missionname), (int)RFullPanelDial::incomms); } }
#endif
	if (RFullPanelDial::incomms)
	{
#if BOB_LINUX
		if (!bob_mp_matches_old()) {
			if (!bob_mp_offered_mission(i)) return false;
			int places = bob_mp_places_of(i);
			if (places > 0 && bob_mp_players_in() > places) return false;
			return true;
		}
		if (!getenv("BOB_NO_MPQS_LONE") && (i == 0 || i == 1 || i == 7 || i == 11 || i == 12))
			return true;
#endif


		int magic=9;

		if (i<magic)
			return false;

		for (int s=0;s<2;s++)
			for (int w=0;w<8;w++)
				for (int g=0;g<4;g++)
 						if (	(quickmissions[i].line[s][w][g].duty & QuickFields::QFD_MASK)
 									==QuickFields::QFD_BRIT_LONE
 							||	(quickmissions[i].line[s][w][g].duty & QuickFields::QFD_MASK)
 									==QuickFields::QFD_GERM_LONE
 							)
 							missallowed=false;
	}
	return (missallowed);
}



void	CSQuick1::RefreshMissionCombo()
{
	CRCombo* combo;
	combo=GETDLGITEM(IDC_MISSLISTS);
	combo->Clear();

	int i,j=0;
	i = missionfamily[currquickfamily];
	bool		currmissionfound = false;

	while (		(quickmissions[i].missionname !=NULL)
		&&	(i < missionfamily[currquickfamily+1])
	   )
	{
		if 	(currquickmiss == i)
			currmissionfound = true;
		i++;

	}
	if (!currmissionfound)
	 	currquickmiss = missionfamily[currquickfamily];


	i = missionfamily[currquickfamily];
	j=0;
	while (		(quickmissions[i].missionname !=NULL)
			&&	(i < missionfamily[currquickfamily+1])
		   )
	{
		if (MissionAllowed(i))
		{
			misslistbackindex[i]=j;
			misslistindex[j]=i;
			j++;
			combo->AddString(LoadResString(quickmissions[i].missionname));
		}
		else
			misslistbackindex[i]=255;
		i++;
	}
	if (misslistbackindex[currquickmiss]!=255)
	{
		combo->SetIndex(misslistbackindex[currquickmiss]);
	}
	else
	{
		currquickmiss=misslistindex[0];
		quickdef=quickmissions[currquickmiss];
		combo->SetIndex(0);
	}
}




void	CSQuick1::ReinitCombo()
{
	quickdef.parent=this;
 	CRRadio*	pradio=GETDLGITEM(IDC_RRADIO);
 	pradio->SetCurrentSelection(0);

	if (quickdef.currmissnum == FIL_NULL)
	{
		pradio->ShowWindow(SW_HIDE);

		GETDLGITEM(IDC_DISABLEDEMO)->ShowWindow(SW_SHOW);
	}
	else
	{
		pradio->ShowWindow(SW_SHOW);

		GETDLGITEM(IDC_DISABLEDEMO)->ShowWindow(SW_HIDE);
	}

}


BEGIN_MESSAGE_MAP(CSQuick1, CDialog)
	ON_WM_CLOSE()
	ON_WM_DESTROY()
	ON_WM_TIMER()
END_MESSAGE_MAP()

BEGIN_EVENTSINK_MAP(CSQuick1, CDialog)
	ON_EVENT(CSQuick1, IDC_MISSLISTS, 1 , OnTextChangedMisslists, VTS_BSTR VTS_I2)
	ON_EVENT(CSQuick1, IDC_FLIGHTNUM, 1 , OnTextChangedFlightnum, VTS_BSTR VTS_I2)
	ON_EVENT(CSQuick1, IDC_TARGTYPE, 1 , OnTextChangedTargtype, VTS_BSTR VTS_I2)
	ON_EVENT(CSQuick1, IDC_TARGNAME, 1 , OnTextChangedTargname, VTS_BSTR VTS_I2)
	ON_EVENT(CSQuick1, IDC_ELTNUM, 1 , OnTextChangedEltnum, VTS_BSTR VTS_I2)
	ON_EVENT(CSQuick1, IDC_RRADIO, 1 , OnSelectedRradio, VTS_I4)
	ON_EVENT(CSQuick1, IDC_FAMILYLISTS, 1 , OnTextChangedFamilylists, VTS_BSTR VTS_I2)
END_EVENTSINK_MAP()

void CSQuick1::OnTextChangedMisslists(LPCTSTR text, short index) 
{
	currquickmiss = misslistindex[index];
	quickdef=quickmissions[currquickmiss];
	if (RFullPanelDial::incomms)
	{
		if (!_DPlay.Side)
			quickdef.plside=1;
	}
	ReinitCombo();
	FullPanel()->QuickMissionDesc();
}

void CSQuick1::OnTextChangedFlightnum(LPCTSTR text, short Xindex) 
{
}

void CSQuick1::OnTextChangedTargtype(LPCTSTR text, short index) 
{
}

void CSQuick1::OnTextChangedTargname(LPCTSTR text, short index) 
{
	
}

int		QuickDef::SpareFlights(int squad)
{
	int rv=CSQuick1::MaxGrFlights(PlaneTypeSelect(squad));
	int w,g;
	for (int s=0;s<2;s++)
		for (w=0;w<8;w++)
			for(g=0;g<3;g++)
				if (line[s][w][g].actype==squad)
					rv-=line[s][w][g].flights;
	if (rv>3)
		rv=CSQuick1::MaxFlights(PlaneTypeSelect(squad));
		
	return rv;
}

void	QuickDef::FixOtherLines(int squad)
{
	int spares=SpareFlights(squad);
	int w,g;
	for (int s=0;s<2;s++)
		for (w=0;w<8;w++)
			for(g=0;g<3;g++)
					line[s][w][g].dialog->RecalcFlightsCombo(spares);
}		

void CSQuick1::OnTextChangedEltnum(LPCTSTR text, short index) 
{

	quickdef.plac=(quickdef.plac&-4)
					+GETDLGITEM(IDC_ELTNUM)->GetIndex();
	
}

void CSQuick1::OnClose() 
{
}

BOOL CSQuick1::DestroyWindow() 
{
	
	return CDialog::DestroyWindow();
}

void CSQuick1::OnDestroy() 
{
	CDialog::OnDestroy();
	
	_DPlay.UpdateMission=TRUE;

	KillTimer(missbrief_timer);
}

void CSQuick1::OnSelectedRradio(long ButtonNum) 
{
	switch (ButtonNum)
	{
	case 0:	FullPanel()->QuickMissionDesc();	break;
	case 1:	FullPanel()->QuickMissionParameters();	break;
	case 2:	FullPanel()->QuickMissionRed();	break;
	case 3:	FullPanel()->QuickMissionBlue();	break;
	}
}

void CSQuick1::OnTimer(UINT nIDEvent) 
{
	
	if (nIDEvent==missbrief_timer)
	{
		if (_DPlay.PlayerCreated)
		{
			_DPlay.UIUpdateMainSheet();
		}
	}

	CDialog::OnTimer(nIDEvent);
}

void CSQuick1::OnTextChangedFamilylists(LPCTSTR Caption, short index) 
{
	currquickfamily = index;
#if defined(BOB_LINUX)
	if (getenv("BOB_TRACE_QS"))
		fprintf(stderr, "[qs] family index=%d -> currquickfamily=%d currquickmiss=%d\n",
			(int)index, (int)currquickfamily, (int)currquickmiss);
#endif
	if (		(missionfamily[currquickfamily] > currquickmiss)
			||	(missionfamily[currquickfamily+1] <= currquickmiss)
		)
		currquickmiss = missionfamily[currquickfamily];

	RefreshMissionCombo();
	quickdef=quickmissions[currquickmiss];

	if (RFullPanelDial::incomms)
	{
		if (!_DPlay.Side)
			quickdef.plside=1;
	}

	ReinitCombo();
	FullPanel()->QuickMissionDesc();
#ifndef	BOB_DEMO_VER

	FullPanel()->ChangeFamilyAnim();

#endif	
}

#if BOB_LINUX
extern "C" int bob_mp_matches_old(void);
extern "C" int bob_mp_game(int* index);
extern "C" int bob_mp_side_rule_of(int i)
{
	if (bob_mp_matches_old()) return 0;
	if (i == 12) return 1;
	if (i >= 0 && i <= 11 && !(getenv("BOB_MP_LONE_ANYSIDE") && *getenv("BOB_MP_LONE_ANYSIDE") == '1')) return 2;
	return 0;
}
extern "C" int bob_mp_places_of(int i)
{
	switch (bob_mp_side_rule_of(i)) { case 1: return 2; case 2: return (i == 3 || i == 4 || i == 6) ? 0 : 4; default: return 0; }
}
extern "C" int bob_mp_qm_now(void)
{
	if (_DPlay.GameType != DPlay::COMMSQUICKMISSION) return -1;
	if (CSQuick1::quickdef.missionname)
		for (int i = 0; CSQuick1::quickmissions[i].missionname != NULL; i++)
			if (CSQuick1::quickmissions[i].missionname == CSQuick1::quickdef.missionname) return i;
	if (_DPlay.Host) { int n = 0; if (bob_mp_game(&n) == DPlay::COMMSQUICKMISSION) return n; return (int)CSQuick1::currquickmiss; }
	return (int)_DPlay.GameIndex;
}
extern "C" int bob_mp_side_rule(void) { int i = bob_mp_qm_now(); return i < 0 ? 0 : bob_mp_side_rule_of(i); }
extern "C" int bob_mp_places(void) { int i = bob_mp_qm_now(); return i < 0 ? 0 : bob_mp_places_of(i); }
extern "C" int bob_mp_players_in(void)
{
	int n = 0;
	for (int i = 0; i < MAXPLAYERS; i++) if (DPlay::H2H_Player[i].dpid && DPlay::H2H_Player[i].status != DPlay::CPS_NONE) n++;
	return n;
}
extern "C" int bob_mp_lone_seats_max(void) { return bob_mp_side_rule() == 1 ? 1 : 4; }

extern "C" int bob_mpqs_lone_seats(int sq)
{
	if (getenv("BOB_TRACE_QMLIST")) fprintf(stderr, "[mpqs] make_airgrp type=%d incomms=%d\n", sq, (int)RFullPanelDial::incomms);
	if (!RFullPanelDial::incomms || getenv("BOB_NO_MPQS_LONE") || sq < 0) return 0;
	QuickFields* line = NULL;
	for (int s = 0; s < 2 && !line; s++)
		for (int w = 0; w < 8 && !line; w++)
			for (int g = 0; g < 4 && !line; g++) {
				QuickFields& f = CSQuick1::quickdef.line[s][w][g];
				int d = f.duty & QuickFields::QFD_MASK;
				if ((f.flights || f.AllowZero()) && f.actype == sq && (d == QuickFields::QFD_BRIT_LONE || d == QuickFields::QFD_GERM_LONE))
					line = &f;
			}
	if (!line) return 0;
	int need = 1;
	for (int i = 0; i < MAXPLAYERS; i++)
		if (DPlay::H2H_Player[i].dpid && DPlay::H2H_Player[i].squadron == line->actype && DPlay::H2H_Player[i].position + 1 > need)
			need = DPlay::H2H_Player[i].position + 1;
	if (need > bob_mp_lone_seats_max()) need = bob_mp_lone_seats_max();
	if (getenv("BOB_TRACE_QMLIST")) {
		for (int i = 0; i < MAXPLAYERS; i++) if (DPlay::H2H_Player[i].dpid)
			fprintf(stderr, "[mpqs]   player %d squadron=%d position=%d team=%lu\n", i, DPlay::H2H_Player[i].squadron, DPlay::H2H_Player[i].position, (unsigned long)DPlay::H2H_Player[i].MyTeam);
		fprintf(stderr, "[mpqs] lone group type %d -> %d aircraft (seated players)\n", sq, need);
	}
	return need;
}

extern "C" int bob_qm_mp_seats(int i, int side)
{
	if (i < 0 || CSQuick1::quickmissions[i].missionname == NULL || side < 0 || side > 1) return -1;
	const QuickDef& q = CSQuick1::quickmissions[i];
	bool lone_mp = !getenv("BOB_NO_MPQS_LONE") && (bob_mp_offered_mission(i) || i == 0 || i == 1 || i == 7 || i == 11 || i == 12);
	if (!lone_mp) {
		if (i < 9) return -1;
		for (int s = 0; s < 2; s++) for (int w = 0; w < 8; w++) for (int g = 0; g < 4; g++) {
			int d = q.line[s][w][g].duty & QuickFields::QFD_MASK;
			if (d == QuickFields::QFD_BRIT_LONE || d == QuickFields::QFD_GERM_LONE) return -1;
		}
	}
	int seats = 0;
	for (int w = 0; w < 8; w++) for (int g = 0; g < 4; g++) {
		const QuickFields& f = q.line[side][w][g];
		if (!f.flights) continue;
		int t = f.actype;
		if (t >= PT_BADMAX && t < SQ_MAX) t = (int)Node_Data[SquadNum(t)].AcType();
		if (t < 0 || t >= PT_VEHICLES) t = PT_SPIT_A;
		bool human = side == 0 ? (t == PT_SPIT_A || t == PT_SPIT_B || t == PT_HURR_A || t == PT_HURR_B)
		                       : (t == PT_ME109 || t == PT_ME110 || t == PT_JU87);
		if (!human) continue;
		int d = f.duty & QuickFields::QFD_MASK, num = CSQuick1::ACPerFlight(PlaneTypeSelect(t));
		if (d == QuickFields::QFD_BRIT_LONE || d == QuickFields::QFD_GERM_LONE) num = (getenv("BOB_NO_MPQS_LONE") || bob_mp_side_rule_of(i) == 1) ? 1 : 4;
		else if (d == QuickFields::QFD_FIXED_NUM_PLAYER) num = 1;
		seats += f.flights * num;
	}
	return seats;
}
extern "C" void bob_qm_mp_seat_types(int i, int side, char* out, int n)
{
	if (n > 0) out[0] = 0;
	if (i < 0 || CSQuick1::quickmissions[i].missionname == NULL || side < 0 || side > 1 || n <= 0) return;
	const QuickDef& q = CSQuick1::quickmissions[i];
	int count[PT_VEHICLES] = {0};
	for (int w = 0; w < 8; w++) for (int g = 0; g < 4; g++) {
		const QuickFields& f = q.line[side][w][g];
		if (!f.flights) continue;
		int t = f.actype;
		if (t >= PT_BADMAX && t < SQ_MAX) t = (int)Node_Data[SquadNum(t)].AcType();
		if (t < 0 || t >= PT_VEHICLES) t = PT_SPIT_A;
		bool human = side == 0 ? (t == PT_SPIT_A || t == PT_SPIT_B || t == PT_HURR_A || t == PT_HURR_B)
		                       : (t == PT_ME109 || t == PT_ME110 || t == PT_JU87);
		if (!human) continue;
		int d = f.duty & QuickFields::QFD_MASK, num = CSQuick1::ACPerFlight(PlaneTypeSelect(t));
		if (d == QuickFields::QFD_BRIT_LONE || d == QuickFields::QFD_GERM_LONE) num = (getenv("BOB_NO_MPQS_LONE") || bob_mp_side_rule_of(i) == 1) ? 1 : 4;
		else if (d == QuickFields::QFD_FIXED_NUM_PLAYER) num = 1;
		count[t] += f.flights * num;
	}
	int k = 0;
	for (int t = 0; t < PT_VEHICLES && k < n - 16; t++)
		if (count[t]) k += snprintf(out + k, n - k, "%s%d:%d", k ? " " : "", t, count[t]);
}
#endif

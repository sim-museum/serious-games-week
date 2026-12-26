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
#include "CNTRLACL.H"

#ifdef _DEBUG
#ifndef THIS_FILE_DEFINED
#undef THIS_FILE
static char THIS_FILE[] = __FILE__;
#endif
#endif
int ControlAccel::NonRaidSpd[MAXSPDMAXINDEX]	={1,2,4,5,10,15,20,30,40,60,100,120,180,300,420,600};
int ControlAccel::ReconnSpd[MAXSPDMAXINDEX]		={1,2,4,5,10,15,20,30,40,60,100,120,180,300,420,600};
int ControlAccel::RaidSpd[MAXSPDMAXINDEX]		={1,2,4,5,10,15,20,30,40,60,100,120,180,300,420,600};
int ControlAccel::DialogSpd[DIALOGSPDMAXINDEX]={0,1,2,4,5,10};

RDialog*	ControlAccel::Make()
{
	return
		MakeTopDialog(::Place(POSN_CENTRE,POSN_CENTRE),
			DialBox(FIL_NULL,new ControlAccel())
			);
}


ControlAccel::ControlAccel(CWnd* pParent )
	: RowanDialog(ControlAccel::IDD, pParent)

{
	accelcontrols[MMC.ACCEL_DIALOGSPEED]=GETDLGITEM(IDC_RSPINBUT_DIALOGSPEED);
	accelcontrols[MMC.ACCEL_RAIDSPD]=GETDLGITEM(IDC_RSPINBUT_RAID);
	accelcontrols[MMC.ACCEL_RECONNSPD]=GETDLGITEM(IDC_RSPINBUT_RECONN);
	accelcontrols[MMC.ACCEL_NONRAIDSPD]=GETDLGITEM(IDC_RSPINBUT_NONRAID);
	acceltables[MMC.ACCEL_DIALOGSPEED]=	DialogSpd;
	acceltables[MMC.ACCEL_RAIDSPD]=	   RaidSpd;
	acceltables[MMC.ACCEL_RECONNSPD]=  ReconnSpd;
	acceltables[MMC.ACCEL_NONRAIDSPD]= NonRaidSpd;
}

void	ControlAccel::FixSpeedsInToRange(int against)
{
	int level=MMC.accelrates[against];
	{for (int r=against+1;r<MMC.ACCEL_MAX;r++)
		if (MMC.accelrates[r]>level)
		{
			MMC.accelrates[r]=level;
			int	index = FindIndex(acceltables[r], level);
			accelcontrols[r]->SetIndex(index);
	}	}

	{for (int r=against-1;r>MMC.ACCEL_NORMAL;r--)
		if (MMC.accelrates[r]<level)
		{
			MMC.accelrates[r]=level;
			int	index = FindIndex(acceltables[r], level);
			accelcontrols[r]->SetIndex(index);
	}	}
}

void ControlAccel::DoDataExchange(CDataExchange* pDX)
{
	CDialog::DoDataExchange(pDX);
	DDX_Control(pDX, IDC_RAIDFORMING, m_IDC_RAIDFORMING);
	DDX_Control(pDX, IDC_LOSSES, m_IDC_LOSSES);
	DDX_Control(pDX, IDC_GROUNDATTACK, m_IDC_GROUNDATTACK);
	DDX_Control(pDX, IDC_LANDING, m_IDC_LANDING);
	DDX_Control(pDX, IDC_LARGEENGAGEMENT, m_IDC_LARGEENGAGEMENT);
	DDX_Control(pDX, IDC_REACHCOAST, m_IDC_REACHCOAST);
	DDX_Control(pDX, IDC_RSPINBUT_NONRAID, m_IDC_RSPINBUT_NONRAID);
	DDX_Control(pDX, IDC_RSPINBUT_RAID, m_IDC_RSPINBUT_RAID);
	DDX_Control(pDX, IDC_RSPINBUT_RECONN, m_IDC_RSPINBUT_RECONN);
	DDX_Control(pDX, IDC_SCRAMBLE, m_IDC_SCRAMBLE);
	DDX_Control(pDX, IDC_SMALLENGAGEMENT, m_IDC_SMALLENGAGEMENT);
	DDX_Control(pDX, IDC_RSPINBUT_DIALOGSPEED, m_IDC_RSPINBUT_DIALOGSPEED);
	DDX_Control(pDX, IDC_RSTATIC_NRS, m_IDC_RSTATIC_NRS);
	DDX_Control(pDX, IDC_RSTATIC_RECONS, m_IDC_RSTATIC_RECONS);
	DDX_Control(pDX, IDC_RSTATIC_RS, m_IDC_RSTATIC_RS);
	DDX_Control(pDX, IDC_DIALOGSPD, m_IDC_DIALOGSPD);
}


BEGIN_MESSAGE_MAP(ControlAccel, CDialog)
END_MESSAGE_MAP()

int	 ControlAccel::FindIndex(int* spdarray,int spd, int maxindex)
{
	int retval = 0;
	int i = 0;
	int diff = 100;
	int tdiff;
	while (i <maxindex)
	{
		tdiff = spdarray[i] - spd;
		if (tdiff <0 )
			tdiff = -tdiff;
		if (tdiff < diff)
		{
			diff = tdiff;
			retval = i;
		}
		i++;
	}
	return (retval);
}
void ControlAccel::FillSpin(int* spdarray, CRSpinBut* spinbut, int maxindex)
{
	spinbut->Clear();
	CString string;
	for (int i=0;i<maxindex;i++)
	{
		string = CSprintf("%i",spdarray[i]);
		spinbut->AddString(string);
	}

}

void	ControlAccel::Refresh()
{
	CRSpinBut* spinbut;
	int index;

	CRStatic*	s;
	s=GETDLGITEM(IDC_RSTATIC_NRS);
	s->SetForeColor(RGB(0xBA,0xD8,0xF0));
	s=GETDLGITEM(IDC_RSTATIC_RECONS);
	s->SetForeColor(RGB(0xBA,0xD8,0xF0));
	s=GETDLGITEM(IDC_RSTATIC_RS);
	s->SetForeColor(RGB(0xBA,0xD8,0xF0));
	s=GETDLGITEM(IDC_DIALOGSPD);
	s->SetForeColor(RGB(0xBA,0xD8,0xF0));

	if (MMC.curracceltype == MMC.ACCEL_NONRAIDSPD)
 		GETDLGITEM(IDC_RSTATIC_NRS)->SetForeColor(RGB(0xFF,0x00,0x00));
	else if (MMC.curracceltype == MMC.ACCEL_RECONNSPD)
 		GETDLGITEM(IDC_RSTATIC_RECONS)->SetForeColor(RGB(0xFF,0x00,0x00));
	else if (MMC.curracceltype == MMC.ACCEL_RAIDSPD)
		GETDLGITEM(IDC_RSTATIC_RS)->SetForeColor(RGB(0xFF,0x00,0x00));
	else if (MMC.curracceltype == MMC.ACCEL_DIALOGSPEED)
		GETDLGITEM(IDC_DIALOGSPD)->SetForeColor(RGB(0xFF,0x00,0x00));


 	spinbut=GETDLGITEM(IDC_RSPINBUT_NONRAID);
	FillSpin(&NonRaidSpd[0], spinbut);
	index = FindIndex(&NonRaidSpd[0], MMC.accelrates[MMC.ACCEL_NONRAIDSPD]);
	spinbut->SetIndex(index);

	spinbut=GETDLGITEM(IDC_RSPINBUT_RECONN);
	FillSpin(&ReconnSpd[0], spinbut);
	index = FindIndex(&ReconnSpd[0], MMC.accelrates[MMC.ACCEL_RECONNSPD]);
	spinbut->SetIndex(index);


	spinbut=GETDLGITEM(IDC_RSPINBUT_RAID);
	FillSpin(&RaidSpd[0], spinbut);
	index = FindIndex(&RaidSpd[0], MMC.accelrates[MMC.ACCEL_RAIDSPD]);
	spinbut->SetIndex(index);

  	spinbut=GETDLGITEM(IDC_RSPINBUT_DIALOGSPEED);
	FillSpin(&DialogSpd[0], spinbut, DIALOGSPDMAXINDEX);
	index = FindIndex(&DialogSpd[0], MMC.accelrates[MMC.ACCEL_DIALOGSPEED], DIALOGSPDMAXINDEX);
	spinbut->SetIndex(index);


}
BOOL ControlAccel::OnInitDialog() 
{
	CDialog::OnInitDialog();
	
	GETDLGITEM(IDC_RAIDFORMING)->SetPressed(MMC.fav.decelon[AS_RAID_FORMING]);

	GETDLGITEM(IDC_SCRAMBLE)->SetPressed(MMC.fav.decelon[AS_TAKEOFF]);

	GETDLGITEM(IDC_SMALLENGAGEMENT)->SetPressed(MMC.fav.decelon[AS_SMALL_ENGAGEMENT]);

	GETDLGITEM(IDC_LANDING)->SetPressed(MMC.fav.decelon[AS_LAND]);

	GETDLGITEM(IDC_LARGEENGAGEMENT)->SetPressed(MMC.fav.decelon[AS_LARGE_ENGAGEMENT]);

	GETDLGITEM(IDC_LOSSES)->SetPressed(MMC.fav.decelon[AS_LOSSES]);

	GETDLGITEM(IDC_REACHCOAST)->SetPressed(MMC.fav.decelon[AS_COAST]);

	GETDLGITEM(IDC_GROUNDATTACK)->SetPressed(MMC.fav.decelon[AS_TARG]);

	Refresh();
	
	return TRUE;
}

BEGIN_EVENTSINK_MAP(ControlAccel, CDialog)
	ON_EVENT(ControlAccel, IDC_RAIDFORMING, 1 , OnClickedRaidforming, VTS_NONE)
	ON_EVENT(ControlAccel, IDC_SCRAMBLE, 1 , OnClickedScramble, VTS_NONE)
	ON_EVENT(ControlAccel, IDC_SMALLENGAGEMENT, 1 , OnClickedSmallengagement, VTS_NONE)
	ON_EVENT(ControlAccel, IDC_LANDING, 1 , OnClickedLanding, VTS_NONE)
	ON_EVENT(ControlAccel, IDC_GROUNDATTACK, 1 , OnClickedGroundattack, VTS_NONE)
	ON_EVENT(ControlAccel, IDC_LARGEENGAGEMENT, 1 , OnClickedLargeengagement, VTS_NONE)
	ON_EVENT(ControlAccel, IDC_LOSSES, 1 , OnClickedLosses, VTS_NONE)
	ON_EVENT(ControlAccel, IDC_RSPINBUT_NONRAID, 1 , OnTextChangedRspinbutNonraid, VTS_BSTR VTS_I2)
	ON_EVENT(ControlAccel, IDC_RSPINBUT_RAID, 1 , OnTextChangedRspinbutRaid, VTS_BSTR VTS_I2)
	ON_EVENT(ControlAccel, IDC_RSPINBUT_RECONN, 1 , OnTextChangedRspinbutReconn, VTS_BSTR VTS_I2)
	ON_EVENT(ControlAccel, IDC_REACHCOAST, 1 , OnClickedReachcoast, VTS_NONE)
	ON_EVENT(ControlAccel, IDC_RSPINBUT_DIALOGSPEED, 1 , OnTextChangedRspinbutDialogspeed, VTS_BSTR VTS_I2)
END_EVENTSINK_MAP()

void ControlAccel::OnClickedRaidforming() 
{
	if	(MMC.fav.decelon[AS_RAID_FORMING])
	   MMC.fav.decelon %= AS_RAID_FORMING;
	else
	   MMC.fav.decelon |= AS_RAID_FORMING;

}

void ControlAccel::OnClickedScramble() 
{
	if	(MMC.fav.decelon[AS_TAKEOFF])
	   MMC.fav.decelon %= AS_TAKEOFF;
	else
	   MMC.fav.decelon |= AS_TAKEOFF;
	
}

void ControlAccel::OnClickedSmallengagement() 
{
	if	(MMC.fav.decelon[AS_SMALL_ENGAGEMENT])
	   MMC.fav.decelon %= AS_SMALL_ENGAGEMENT;
	else
	   MMC.fav.decelon |= AS_SMALL_ENGAGEMENT;
	
}

void ControlAccel::OnClickedLanding() 
{
	if	(MMC.fav.decelon[AS_LAND])
	   MMC.fav.decelon %= AS_LAND;
	else
	   MMC.fav.decelon |= AS_LAND;
	
}

void ControlAccel::OnClickedGroundattack() 
{
	if	(MMC.fav.decelon[AS_TARG])
	   MMC.fav.decelon %= AS_TARG;
	else
	   MMC.fav.decelon |= AS_TARG;
	
}

void ControlAccel::OnClickedLargeengagement() 
{
	if	(MMC.fav.decelon[AS_LARGE_ENGAGEMENT])
	   MMC.fav.decelon %= AS_LARGE_ENGAGEMENT;
	else
	   MMC.fav.decelon |= AS_LARGE_ENGAGEMENT;
	
}

void ControlAccel::OnClickedLosses() 
{
	if	(MMC.fav.decelon[AS_LOSSES])
	   MMC.fav.decelon %= AS_LOSSES;
	else
	   MMC.fav.decelon |= AS_LOSSES;
	
}

void ControlAccel::OnTextChangedRspinbutNonraid(LPCTSTR caption, short Index) 
{
	MMC.accelrates[MMC.ACCEL_NONRAIDSPD] = NonRaidSpd[Index];
	FixSpeedsInToRange(MMC.ACCEL_NONRAIDSPD);
}

void ControlAccel::OnTextChangedRspinbutRaid(LPCTSTR caption, short Index) 
{
	MMC.accelrates[MMC.ACCEL_RAIDSPD] = RaidSpd[Index];	
	FixSpeedsInToRange(MMC.ACCEL_RAIDSPD);
	
}

void ControlAccel::OnTextChangedRspinbutReconn(LPCTSTR caption, short Index) 
{
	MMC.accelrates[MMC.ACCEL_RECONNSPD] = ReconnSpd[Index];	
	FixSpeedsInToRange(MMC.ACCEL_RECONNSPD);
	
}

void ControlAccel::OnTextChangedRspinbutDialogspeed(LPCTSTR caption, short Index) 
{
	MMC.accelrates[MMC.ACCEL_DIALOGSPEED] = DialogSpd[Index];	
	FixSpeedsInToRange(MMC.ACCEL_DIALOGSPEED);
	
}

void ControlAccel::OnClickedReachcoast() 
{
	if	(MMC.fav.decelon[AS_COAST])
	   MMC.fav.decelon %= AS_COAST;
	else
	   MMC.fav.decelon |= AS_COAST;
	
}
void ControlAccel::OnOK()
{
		MMC.curraccelrate = MMC.accelrates[MMC.curracceltype];
		CDialog::OnOK();
}

#if BOB_LINUX
#include "BOBSCRMAP.H"
#include "MAINFRM.H"
#include "TITLEBAR.H"
#include "CNTRLFLY.H"
struct BobCF : ControlFly { using ControlFly::FindSquadrons; using ControlFly::FindGeschwader; using ControlFly::Favorite; using ControlFly::maxsquads; };
static void bobTcFavNormalize(BobCF* cf)
{
	bool lw = RFullPanelDial::gameside == RFullPanelDial::SIDE_LW;
	bool found = false;
	if (lw) {
		cf->FindGeschwader();
		for (int i = 1; i < cf->maxsquads; i++) if (MMC.fav.geschwader == cf->Favorite[i]) found = true;
		if (!found) MMC.fav.geschwader = -1;
	} else {
		cf->FindSquadrons();
		for (int i = 1; i < cf->maxsquads; i++) if (MMC.fav.squadron == Node_Data.squadron[cf->Favorite[i]].squadron) found = true;
		if (!found) MMC.fav.squadron = 0;
	}
}
static void bobTcResChoice(BobScrForm& f, const char* key, const char* label, int first, int n, int value)
{
	std::vector<std::string> o; std::vector<const char*> op;
	for (int i = 0; i < n; i++) o.push_back(bsS(LoadResString(first + i)));
	for (int i = 0; i < n; i++) op.push_back(o[i].c_str());
	f.choice(key, label, value < 0 || value >= n ? 0 : value, &op[0], n);
}
static void bobTcFavRows(BobScrForm& f)
{
	bool lw = RFullPanelDial::gameside == RFullPanelDial::SIDE_LW;
	BobCF* cf = new BobCF();
	f.section("Favourite unit");
	std::vector<std::string> o;
	int sel = 0;
	const char* key; const char* label;
	if (lw) {
		static const int fl[3] = { IDS_LUFTFLOTTEBOTH, IDS_L_LUFTFLOTTE2, IDS_L_LUFTFLOTTE3 };
		std::vector<std::string> fo; std::vector<const char*> fp;
		for (int i = 0; i < 3; i++) fo.push_back(bsS(LoadResString(fl[i])));
		for (int i = 0; i < 3; i++) fp.push_back(fo[i].c_str());
		f.choice("fav_flotte", bsS(RESSTRING(LUFTFLOTTE)).c_str(), MMC.fav.flotte > 1 ? MMC.fav.flotte - 1 : MMC.fav.flotte, &fp[0], 3);
		bobTcResChoice(f, "fav_type", bsS(RESSTRING(GESCHWADERTYPE)).c_str(), IDS_L_ANY_A, 5, MMC.fav.geschwadertype == WN_BETTERRULE ? 0 : MMC.fav.geschwadertype + 1);
		cf->FindGeschwader();
		o.push_back(bsS(RESSTRING(L_ANY)));
		for (int i = 1; i < cf->maxsquads; i++) {
			o.push_back(bsS(RESLIST(J, Node_Data.geschwader[cf->Favorite[i]].wadername)) + bsI(Node_Data.geschwader[cf->Favorite[i]].wadernum));
			if (MMC.fav.geschwader == cf->Favorite[i]) sel = i;
		}
		key = "fav_geschwader"; label = "Geschwader";
	} else {
		bobTcResChoice(f, "fav_group", bsS(RESSTRING(GROUP)).c_str(), IDS_L_GRP_ANY, 4, MMC.fav.group);
		bobTcResChoice(f, "fav_ac", bsS(RESSTRING(AIRCRAFT)).c_str(), IDS_L_EITHERAC, 3, MMC.fav.ac);
		cf->FindSquadrons();
		o.push_back(bsS(RESSTRING(L_ANY)));
		for (int i = 1; i < cf->maxsquads; i++) {
			o.push_back(bsS(Node_Data.squadron[cf->Favorite[i]].SubName()));
			if (MMC.fav.squadron == Node_Data.squadron[cf->Favorite[i]].squadron) sel = i;
		}
		key = "fav_squadron"; label = "Squadron";
	}
	if (o.size() >= 2 && o.size() <= 64) {
		std::vector<const char*> op; for (size_t i = 0; i < o.size(); i++) op.push_back(o[i].c_str());
		f.choice(key, label, sel, &op[0], (int)op.size());
	} else
		f.info(label, o.size() > 64 ? (o[sel] + "  (narrow the list above to choose one)").c_str() : o[sel].c_str());
	if (lw) bobTcResChoice(f, "fav_gruppe", bsS(RESSTRING(GRUPPE)).c_str(), IDS_L_ANY, 4, MMC.fav.gruppe);
	delete cf;
}
static int bobTcFavSet(const std::string& key, long v)
{
	if (key.compare(0, 4, "fav_") || v < 0) return 0;
	BobCF* cf = new BobCF();
	if (key == "fav_group") MMC.fav.group = v;
	else if (key == "fav_ac") MMC.fav.ac = v;
	else if (key == "fav_flotte") MMC.fav.flotte = v > 0 ? v + 1 : v;
	else if (key == "fav_type") { if (v == 0) MMC.fav.geschwadertype = WN_BETTERRULE; else MMC.fav.geschwadertype = v - 1; }
	else if (key == "fav_gruppe") MMC.fav.gruppe = v;
	else if (key == "fav_squadron") { cf->FindSquadrons(); int fav = v < cf->maxsquads ? cf->Favorite[v] : -1; if (fav >= 0) MMC.fav.squadron = Node_Data.squadron[fav].squadron; else MMC.fav.squadron = 0; }
	else if (key == "fav_geschwader") { cf->FindGeschwader(); int fav = v < cf->maxsquads ? cf->Favorite[v] : -1; MMC.fav.geschwader = fav >= 0 ? fav : -1; }
	else { delete cf; return 0; }
	bobTcFavNormalize(cf);
	delete cf;
	bsLog("timecontrol: " + key + " -> " + bsI(v), "favourite: group " + bsI(MMC.fav.group) + " ac " + bsI(MMC.fav.ac) + " squadron " + bsI((long)MMC.fav.squadron)
	      + " flotte " + bsI(MMC.fav.flotte) + " type " + bsI((long)MMC.fav.geschwadertype) + " geschwader " + bsI(MMC.fav.geschwader) + " gruppe " + bsI(MMC.fav.gruppe));
	return 1;
}
static const struct { int as; const char* key; const char* label; } g_bobTcEv[] = {
	{ AS_RAID_FORMING, "raidforming", "A raid is forming" }, { AS_TAKEOFF, "takeoff", "Take-off (scramble)" },
	{ AS_COAST, "coast", "A raid reaches the coast" }, { AS_SMALL_ENGAGEMENT, "smallengagement", "A small engagement" },
	{ AS_LARGE_ENGAGEMENT, "largeengagement", "A large engagement" }, { AS_TARG, "groundattack", "A ground attack" },
	{ AS_LOSSES, "losses", "Losses" }, { AS_LAND, "landing", "Landing" },
};
static const int g_bobTcEvN = sizeof g_bobTcEv / sizeof g_bobTcEv[0];
static int bobTcAlive(void) { return RDialog::m_pView && RDialog::m_pView->m_currentpage == 0; }
static int bobTcIndex(const int* t, int n, int v) { int best = 0; for (int i = 1; i < n; i++) if (abs(t[i] - v) < abs(t[best] - v)) best = i; return best; }
static std::string bobTcJson(void)
{
	if (!bobTcAlive()) return std::string();
	bool lw = RFullPanelDial::gameside == RFullPanelDial::SIDE_LW;
	BobScrForm f;
	f.begin(lw ? "lw" : "raf", true, bsS(GetDateName((int)MMC.currdate, DATE_LONG)).c_str(), "Time controls",
	        "The game's fast forward runs at these speeds and drops back to normal time at the ticked events; a flight is offered at the "
	        "ticked events. Changes count at once.");
	f.section("Fast forward speeds");
	static const struct { int type; int* t; int n; const char* key; const char* label; } sp[] = {
		{ MMC.ACCEL_NONRAIDSPD, ControlAccel::NonRaidSpd, ControlAccel::MAXSPDMAXINDEX, "nonraid", "With no raid about" },
		{ MMC.ACCEL_RECONNSPD, ControlAccel::ReconnSpd, ControlAccel::MAXSPDMAXINDEX, "reconn", "With reconnaissance about" },
		{ MMC.ACCEL_RAIDSPD, ControlAccel::RaidSpd, ControlAccel::MAXSPDMAXINDEX, "raid", "With raids about" },
		{ MMC.ACCEL_DIALOGSPEED, ControlAccel::DialogSpd, ControlAccel::DIALOGSPDMAXINDEX, "dialog", "While a window is open" },
	};
	for (unsigned k = 0; k < sizeof sp / sizeof *sp; k++) {
		std::string o[ControlAccel::MAXSPDMAXINDEX]; const char* op[ControlAccel::MAXSPDMAXINDEX];
		for (int i = 0; i < sp[k].n; i++) { o[i] = "x" + bsI(sp[k].t[i]); op[i] = o[i].c_str(); }
		f.choice(sp[k].key, sp[k].label, bobTcIndex(sp[k].t, sp[k].n, MMC.accelrates[sp[k].type]), op, sp[k].n,
		         MMC.curracceltype == sp[k].type ? "running at this speed now" : "");
	}
	f.section("Back to normal time at");
	for (int i = 0; i < g_bobTcEvN; i++) f.flag((std::string("slow_") + g_bobTcEv[i].key).c_str(), g_bobTcEv[i].label, MMC.fav.decelon[(AccelSwitches)g_bobTcEv[i].as]);
	f.section("Offer a flight at (any unit)");
	for (int i = 0; i < g_bobTcEvN; i++) if (g_bobTcEv[i].as != AS_RAID_FORMING)
		f.flag((std::string("flyall_") + g_bobTcEv[i].key).c_str(), g_bobTcEv[i].label, MMC.fav.flyon[(AccelSwitches)g_bobTcEv[i].as]);
	f.section("Offer a flight at (the favourite unit)");
	for (int i = 0; i < g_bobTcEvN; i++) if (g_bobTcEv[i].as != AS_RAID_FORMING)
		f.flag((std::string("flyfav_") + g_bobTcEv[i].key).c_str(), g_bobTcEv[i].label, MMC.fav.flyonfav[(AccelSwitches)g_bobTcEv[i].as]);
	bobTcFavRows(f);
	return f.end();
}
static void bobTcClose(void) { bsLog("timecontrol: closed by the player", ""); }
static void bobTcEvent(void)
{
	if (!bobTcAlive()) return;
	std::string kind = bob_scr_event_str("kind"), key = bob_scr_event_str("key");
	if (kind != "set") { bsLog("timecontrol: unknown event ignored", kind); return; }
	long v = bob_scr_event_int("value", -1);
	if (bobTcFavSet(key, v)) return;
	static const struct { int type; int* t; int n; const char* key; } sp[] = {
		{ MMC.ACCEL_NONRAIDSPD, ControlAccel::NonRaidSpd, ControlAccel::MAXSPDMAXINDEX, "nonraid" },
		{ MMC.ACCEL_RECONNSPD, ControlAccel::ReconnSpd, ControlAccel::MAXSPDMAXINDEX, "reconn" },
		{ MMC.ACCEL_RAIDSPD, ControlAccel::RaidSpd, ControlAccel::MAXSPDMAXINDEX, "raid" },
		{ MMC.ACCEL_DIALOGSPEED, ControlAccel::DialogSpd, ControlAccel::DIALOGSPDMAXINDEX, "dialog" },
	};
	for (unsigned k = 0; k < sizeof sp / sizeof *sp; k++) if (key == sp[k].key) {
		if (v < 0 || v >= sp[k].n) { bsLog("timecontrol: a speed outside the list ignored", key); return; }
		const int against = sp[k].type, level = sp[k].t[v];
		MMC.accelrates[against] = level;
		for (int r = against + 1; r < MMC.ACCEL_MAX; r++) if (MMC.accelrates[r] > level) MMC.accelrates[r] = level;
		for (int r = against - 1; r > MMC.ACCEL_NORMAL; r--) if (MMC.accelrates[r] < level) MMC.accelrates[r] = level;
		if (MMC.curracceltype > MMC.ACCEL_NORMAL) MMC.curraccelrate = MMC.accelrates[MMC.curracceltype];
		bsLog("timecontrol: speed " + key + " -> x" + bsI(level), "rates " + bsI(MMC.accelrates[2]) + "/" + bsI(MMC.accelrates[3]) + "/" + bsI(MMC.accelrates[4]) + "/" + bsI(MMC.accelrates[5]));
		return;
	}
	size_t u = key.find('_');
	std::string grp = u == std::string::npos ? "" : key.substr(0, u), ev = u == std::string::npos ? "" : key.substr(u + 1);
	for (int i = 0; i < g_bobTcEvN; i++) if (ev == g_bobTcEv[i].key) {
		AccelSwitches a = (AccelSwitches)g_bobTcEv[i].as;
		AccelSwitchesField* fld = grp == "slow" ? &MMC.fav.decelon : grp == "flyall" ? &MMC.fav.flyon : grp == "flyfav" ? &MMC.fav.flyonfav : NULL;
		if (!fld || (grp != "slow" && a == AS_RAID_FORMING)) break;
		bool want = v != 0;
		if ((*fld)[a] != want) { if (want) *fld |= a; else *fld %= a; }
		bsLog("timecontrol: " + key + (want ? " on" : " off"), "");
		return;
	}
	bsLog("timecontrol: unknown key ignored", key);
}
extern "C" void bob_scr_timecontrol_open(void)
{
	if (!bob_scr_wanted() || !bobTcAlive() || !bob_scr_listed("timecontrol")) { TitleBarPtr().BobStripButton("timecontrol_game"); return; }
	{ BobCF* cf = new BobCF(); bobTcFavNormalize(cf); delete cf; }
	std::string j = bobTcJson();
	if (bob_scr_open_live("timecontrol", j, bobTcClose, bobTcEvent, bobTcJson, bobTcAlive)) bsLog("timecontrol: sent", bsI((long)j.size()) + " bytes");
}
#endif

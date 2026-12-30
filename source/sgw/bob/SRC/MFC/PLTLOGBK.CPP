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
#include "PLTLOGBK.H"
#include "MYTIME.H"

#ifdef _DEBUG
#ifndef THIS_FILE_DEFINED
#undef THIS_FILE
static char THIS_FILE[] = __FILE__;
#endif
#endif

RDialog*	PilotLogBook::Make()
{
	FileNum artnum;

	if (RFullPanelDial::gameside == RFullPanelDial::SIDE_LW)
  		artnum = FIL_D_GRUPPEN_LOGBOOK;
	else
		artnum = FIL_D_RAFLOGBOOK;


	return
		MakeTopDialog(::Place(POSN_CENTRE,POSN_CENTRE),
			DialBox(artnum,new PilotLogBook())
			);
}


PilotLogBook::PilotLogBook(CWnd* pParent )
	: RowanDialog(PilotLogBook::IDD, pParent)
{
}


void PilotLogBook::DoDataExchange(CDataExchange* pDX)
{
	CDialog::DoDataExchange(pDX);
	DDX_Control(pDX, IDC_RLISTBOXCTRL1, m_IDC_RLISTBOXCTRL1);
	DDX_Control(pDX, IDC_NAME, m_IDC_NAME);
	GETDLGITEM(IDC_RLISTBOXCTRL1)->AddString("",0);
}


BEGIN_MESSAGE_MAP(PilotLogBook, CDialog)
END_MESSAGE_MAP()

void PilotLogBook::RAFRefreshList()
{
		CRListBox* rlistbox;
	rlistbox=GETDLGITEM(IDC_RLISTBOXCTRL1);
	rlistbox->Clear();
	rlistbox->AddString(RESSTRING(DATE),0);
	rlistbox->AddString(RESSTRING(HOUR),1);
	rlistbox->AddString(RESSTRING(ACTYPE),2);
	rlistbox->AddString(RESSTRING(DUTY),3);
	rlistbox->AddString(RESSTRING(REMARKS),4);
	rlistbox->AddString(RESSTRING(CLAIMS),5);

	Diary::Player*	pptr;

	pptr = Squad_Diary.GetFirstPlayer();


	while(pptr)	
	{
		SquadronBase*	squad =	Squad_Diary.GetSquadron(pptr);
		if (squad)
		{
			Diary::RaidGroup* raidgroup;
			Diary::RaidPack* raidpack;
			Diary::Intercept* intercept;

			intercept = Squad_Diary.GetIntercept(squad);
			raidgroup = Squad_Diary.GetRaidGroup(intercept);
			if (raidgroup)
			{
				raidpack = Squad_Diary.GetRaidPack(raidgroup);
				if (raidpack)
				{
		 			rlistbox->AddString(GetDateName(raidpack->date * SECSPERDAY, DATE_LONG),0);

					int	t;
					if (intercept->intercepttime)
						t = intercept->intercepttime;
					else
						t = intercept->takeofftime;

					t /= 60;

					rlistbox->AddString(CSprintf("%02i:%02i",t/60,t%60),1);

					Squadron* sq  = Node_Data[(SquadNum)squad->squadnum];
					rlistbox->AddString(RESLIST(SPIT_A, sq->AcType()),2);

 					int cnt = int(!intercept->waspatrolinitially);
					rlistbox->AddString(RESLIST(AM_PATROL, cnt),3);

					CString	remarkstring;
					pptr->DamageReport(remarkstring);
					rlistbox->AddString(remarkstring,4);


 					int kills = 0;
					for (int k = 0; k < 6; k++)
							kills += pptr->kills[k];
 					rlistbox->AddString(CSprintf("%i", kills),5);
 
 
				}
			}
 

		}
		pptr = Squad_Diary.GetNextPlayerAll(pptr);



	}


}

void PilotLogBook::LWRefreshList()
{
	
	CRListBox* rlistbox;
	rlistbox=GETDLGITEM(IDC_RLISTBOXCTRL1);
	rlistbox->Clear();
	rlistbox->AddString(RESSTRING(DATE),0);
	rlistbox->AddString(RESSTRING(HOUR),1);
	rlistbox->AddString(RESSTRING(ACTYPE),2);
	rlistbox->AddString(RESSTRING(DUTY),3);
	rlistbox->AddString(RESSTRING(REMARKS),4);
	rlistbox->AddString(RESSTRING(CLAIMS),5);

	Diary::Player*	pptr;

	pptr = Squad_Diary.GetFirstPlayer();


	while(pptr)	
	{
		SquadronBase*	squad =	Squad_Diary.GetSquadron(pptr);
		if (squad)
		{
			Diary::RaidGroup* raidgroup;
			Diary::RaidPack* raidpack;
			raidgroup = Squad_Diary.GetRaidGroup(squad);
			if (raidgroup)
			{
				raidpack = Squad_Diary.GetRaidPack(raidgroup);
				if (raidpack)
				{
		 			rlistbox->AddString(GetDateName(raidpack->date * SECSPERDAY, DATE_LONG),0);
					int t=raidgroup->targettime/60;
 					rlistbox->AddString(CSprintf("%02i:%02i",t/60,t%60),1);

					Squadron* sq  = Node_Data[(SquadNum)squad->squadnum];
					rlistbox->AddString(RESLIST(SPIT_A, sq->AcType()),2);

					rlistbox->AddString(RESLIST(MT_RAID, raidgroup->misstype),3);

					CString	remarkstring;
					pptr->DamageReport(remarkstring);
					rlistbox->AddString(remarkstring,4);

					int kills = pptr->kills[0] + pptr->kills[1];
 					rlistbox->AddString(CSprintf("%i", kills),5);
 
 
				}
			}
 

		}
		pptr = Squad_Diary.GetNextPlayerAll(pptr);



	}

}

BOOL PilotLogBook::OnInitDialog() 
{
	CDialog::OnInitDialog();

	CREdit* edit=GETDLGITEM(IDC_NAME);
	edit->SetCaption(MMC.PlayerName);

	if (RFullPanelDial::gameside == RFullPanelDial::SIDE_LW)
	{
		LWRefreshList();
	}else
	{
		RAFRefreshList();
	}
#if defined(BOB_LINUX)
	BobScrOpen();
#endif
	return TRUE;
}

BEGIN_EVENTSINK_MAP(PilotLogBook, CDialog)
	ON_EVENT(PilotLogBook, IDC_RLISTBOXCTRL1, 1 , OnSelectRlistboxctrl1, VTS_I4 VTS_I4)
	ON_EVENT(PilotLogBook, IDC_NAME, 2 , OnTextChangedName, VTS_I4)
END_EVENTSINK_MAP()

void PilotLogBook::OnSelectRlistboxctrl1(long row, long column) 
{
#ifndef	BOB_DEMO_VER
	
	Diary::Player*	pptr = Squad_Diary.GetFirstPlayer();

	if (row > 0)
	{
 		row--;
		int index = -1;
		while(pptr && (index != row))
		{
			SquadronBase*	squad =	Squad_Diary.GetSquadron(pptr);
			if (squad)
			{
				Diary::RaidGroup* raidgroup;
				Diary::RaidPack* raidpack;
				raidgroup = Squad_Diary.GetRaidGroup(squad);
				if (raidgroup)
				{
					raidpack = Squad_Diary.GetRaidPack(raidgroup);
					if (raidpack)
					{
						index++;
 
					}
				}
 

			}
			pptr = Squad_Diary.GetNextPlayerAll(pptr);



		}

		if (index == row)
			TitleBarPtr().OpenCombatReport(index+1, true);
	}	
#endif
}

void PilotLogBook::OnTextChangedName(LPTSTR text) 
{
	CREdit* edit=GETDLGITEM(IDC_NAME);
	trunc(text,PLAYERNAMELEN - 1);	

 	strcpy(Save_Data.CommsPlayerName,text);
 	strcpy(MMC.PlayerName,text);
}

#if defined(BOB_LINUX)
#include "BOBSCRMAP.H"
static PilotLogBook* g_bobLog = NULL;
static int bobLogAlive(void) { return g_bobLog && MainToolBar().LoggedChild(CMainToolbar::PILOTDATA) != NULL; }
static std::string bobLogRefresh(void) { return g_bobLog ? g_bobLog->BobScrJson() : std::string(); }
static void bobLogEvent(void) { if (g_bobLog) g_bobLog->BobScrEvent(); }
static void bobLogClose(void)
{
	bsLog("logbook: closed by the player -> the toolbar's own close", "");
	g_bobLog = NULL;
	if (MainToolBar().LoggedChild(CMainToolbar::PILOTDATA)) MainToolBar().CloseLoggedChild(CMainToolbar::PILOTDATA);
}
PilotLogBook::~PilotLogBook() { if (g_bobLog == this) g_bobLog = NULL; }
static std::string bobLogNameJson(void)
{
	if (!bobLogAlive()) return std::string();
	bool lw = RFullPanelDial::gameside == RFullPanelDial::SIDE_LW;
	BobScrForm f;
	f.begin(lw ? "lw" : "raf", true, bsS(GetDateName((int)MMC.currdate, DATE_LONG)).c_str(), "Pilot name",
	        "A or Enter starts typing (the keys, or Up and Down for the letter on a pad); A or Enter again sets the name.");
	f.section("Log Book");
	f.text("name", "Name", MMC.PlayerName, PLAYERNAMELEN - 1);
	return f.end();
}
static void bobLogNameEvent(void)
{
	if (!bobLogAlive() || bob_scr_event_str("kind") != "set" || bob_scr_event_str("key") != "name") return;
	std::string v = bob_scr_event_str("value");
	if (v.empty()) { bsLog("logbook: an empty name is not taken", ""); return; }
	g_bobLog->BobScrName(v.c_str());
	bsLog("logbook: name -> OnTextChangedName", std::string("\"") + MMC.PlayerName + "\"");
}
void PilotLogBook::BobScrName(const char* name)
{
	char buf[PLAYERNAMELEN + 1];
	snprintf(buf, sizeof buf, "%s", name);
	OnTextChangedName(buf);
	CREdit* edit = GETDLGITEM(IDC_NAME);
	if (edit) edit->SetCaption(MMC.PlayerName);
}
static void bobLogNameClose(void) { bsLog("textentry: closed", ""); }
static void bobLogNameOpen(void)
{
	std::string j = bobLogNameJson();
	if (!j.empty() && bob_scr_open_live("textentry", j, bobLogNameClose, bobLogNameEvent, bobLogNameJson, bobLogAlive)) bsLog("textentry: sent (pilot name)", MMC.PlayerName);
}

std::string PilotLogBook::BobScrJson()
{
	bool lw = RFullPanelDial::gameside == RFullPanelDial::SIDE_LW;
	BobScrTbl t;
	std::string intro = std::string("Pilot: ") + MMC.PlayerName + ".  A opens the flight's combat report; Rename the pilot types a new name.";
	t.begin(lw ? "lw" : "raf", "Log Book", bsS(GetDateName((int)MMC.currdate, DATE_LONG)).c_str(), intro.c_str(), true);
	std::vector<std::pair<std::string, std::string> > c;
	c.push_back(std::make_pair("date", bsS(RESSTRING(DATE)))); c.push_back(std::make_pair("hour", bsS(RESSTRING(HOUR))));
	c.push_back(std::make_pair("aircraft", bsS(RESSTRING(ACTYPE)))); c.push_back(std::make_pair("duty", bsS(RESSTRING(DUTY))));
	c.push_back(std::make_pair("remarks", bsS(RESSTRING(REMARKS)))); c.push_back(std::make_pair("claims", bsS(RESSTRING(CLAIMS))));
	std::vector<bool> num(6, false); num[5] = true;
	t.tab("", c, num);
	int row = 0;
	for (Diary::Player* pptr = Squad_Diary.GetFirstPlayer(); pptr; pptr = Squad_Diary.GetNextPlayerAll(pptr)) {
		SquadronBase* squad = Squad_Diary.GetSquadron(pptr);
		if (!squad) continue;
		Diary::Intercept* intercept = lw ? NULL : Squad_Diary.GetIntercept(squad);
		Diary::RaidGroup* raidgroup = lw ? Squad_Diary.GetRaidGroup(squad) : Squad_Diary.GetRaidGroup(intercept);
		Diary::RaidPack* raidpack = raidgroup ? Squad_Diary.GetRaidPack(raidgroup) : NULL;
		if (!raidpack) continue;
		int tm;
		if (lw) tm = raidgroup->targettime / 60;
		else tm = (intercept->intercepttime ? intercept->intercepttime : intercept->takeofftime) / 60;
		Squadron* sq = Node_Data[(SquadNum)squad->squadnum];
		CString remarks; pptr->DamageReport(remarks);
		int kills = 0;
		if (lw) kills = pptr->kills[0] + pptr->kills[1];
		else for (int k = 0; k < 6; k++) kills += pptr->kills[k];
		std::vector<std::string> cells;
		cells.push_back(bsS(GetDateName(raidpack->date * SECSPERDAY, DATE_LONG)));
		cells.push_back(bsS(CSprintf("%02i:%02i", tm / 60, tm % 60)));
		cells.push_back(bsS(RESLIST(SPIT_A, sq->AcType())));
		cells.push_back(lw ? bsS(RESLIST(MT_RAID, raidgroup->misstype)) : bsS(RESLIST(AM_PATROL, int(!intercept->waspatrolinitially))));
		cells.push_back(bsS(remarks));
		cells.push_back(bsI(kills));
		t.row(++row, cells);
	}
	std::string j = t.end();
	if (!j.empty() && j[j.size() - 1] == '}') j.insert(j.size() - 1, ",\"buttons\":[{\"key\":\"rename\"}]");
	return j;
}

void PilotLogBook::BobScrOpen()
{
	if (!bob_scr_wanted() || m_pView->m_currentpage != 0 || !bob_scr_listed("logbook")) return;
	g_bobLog = this;
	std::string j = BobScrJson();
	if (bob_scr_open_live("logbook", j, bobLogClose, bobLogEvent, bobLogRefresh, bobLogAlive))
		bsLog("logbook: sent", std::string(MMC.PlayerName) + ", " + bsI((long)j.size()) + " bytes");
	else
		g_bobLog = NULL;
}

void PilotLogBook::BobScrEvent()
{
	if (bsGameWinEvent("logbook")) return;
	std::string kind = bob_scr_event_str("kind");
	if (kind == "button" && bob_scr_event_str("key") == "rename") { bobLogNameOpen(); return; }
	if (kind == "open") {
		long id = bob_scr_event_int("id", -1);
		if (id < 1) { bsLog("logbook: open of a row that is not listed ignored", bsI(id)); return; }
		OnSelectRlistboxctrl1(id, 0);
		bsLog("logbook: open -> OnSelectRlistboxctrl1", "row=" + bsI(id) + " combat report " + (TitleBarPtr().LoggedChild(TitleBar::COMBATREPORT) ? "open" : "not open"));
	} else if (kind != "tab") bsLog("logbook: unknown event ignored", kind);
}
#endif

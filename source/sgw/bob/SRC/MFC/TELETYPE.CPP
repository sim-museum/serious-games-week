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
#include "TELETYPE.H"

#ifdef _DEBUG
#ifndef THIS_FILE_DEFINED
#undef THIS_FILE
static char THIS_FILE[] = __FILE__;
#endif
#endif

TeleType::TeleType(MakeRtn maker,CWnd* pParent )
	: CRToolBar( pParent)
{
	makertn=maker;
}


void TeleType::DoDataExchange(CDataExchange* pDX)
{
	CDialog::DoDataExchange(pDX);
	DDX_Control(pDX, IDC_LINE1, m_IDC_LINE1);
	DDX_Control(pDX, IDC_LINE2, m_IDC_LINE2);
	DDX_Control(pDX, IDC_LINE3, m_IDC_LINE3);
	DDX_Control(pDX, IDC_ITEM1, m_IDC_ITEM1);
	DDX_Control(pDX, IDC_ITEM2, m_IDC_ITEM2);
	DDX_Control(pDX, IDC_ITEM3, m_IDC_ITEM3);
}


BEGIN_MESSAGE_MAP(TeleType, CRToolBar)
	ON_WM_INITMENU()
END_MESSAGE_MAP()

BEGIN_EVENTSINK_MAP(TeleType, CRToolBar)
	ON_EVENT(TeleType, IDC_LINE1, 1 , OnClickedLine1, VTS_NONE)
	ON_EVENT(TeleType, IDC_LINE2, 1 , OnClickedLine2, VTS_NONE)
	ON_EVENT(TeleType, IDC_LINE3, 1 , OnClickedLine3, VTS_NONE)
	ON_EVENT(TeleType, IDC_ITEM1, 1 , OnClickedLine1, VTS_NONE)
	ON_EVENT(TeleType, IDC_ITEM2, 1 , OnClickedLine2, VTS_NONE)
	ON_EVENT(TeleType, IDC_ITEM3, 1 , OnClickedLine3, VTS_NONE)
END_EVENTSINK_MAP()

void TeleType::OnClickedLine1() 
{
	if (RDialog::m_pView->m_currentpage != 0)
 		return;

	Refresh();
	if (makertn)
		if (!LoggedChild(0))
			LogChild(0,makertn(messages[3]));
		else
			CloseLoggedChild(0);
	
}

void TeleType::OnClickedLine2() 
{
	if (RDialog::m_pView->m_currentpage != 0)
 		return;

	Refresh();
	if (makertn)
		if (!LoggedChild(0))
			LogChild(0,makertn(messages[2]));
		else
			CloseLoggedChild(0);
	
}

void TeleType::OnClickedLine3() 
{
	if (RDialog::m_pView->m_currentpage != 0)
 		return;

	Refresh();
	if (makertn)
		if (!LoggedChild(0))
			LogChild(0,makertn(messages[1]));
		else
			CloseLoggedChild(0);
	
}

#if BOB_LINUX
void TeleType::BobOpenMessage(int msg)
{
	if (RDialog::m_pView->m_currentpage != 0) return;
	Refresh();
	if (!makertn) return;
	if (LoggedChild(0)) CloseLoggedChild(0);
	LogChild(0, makertn(msg));
}
#endif

void TeleType::Refresh(bool force)
{
	if  (		force
			||	(Node_Data.intel.latest != Node_Data.intel.B[IntelBuffer::Bviewedupto])
		)
	{	Node_Data.intel.B[IntelBuffer::Bviewedupto]=Node_Data.intel.latest;
		int i = 3;
		int msg = Node_Data.intel.latest;
		CString msgstr, placestr;
		while (	(i)	&&	(msg != Node_Data.intel.B[IntelBuffer::Bwrap]))
		{
			UniqueID uid = Node_Data.intel.messages[msg].what;
			if (uid)
				placestr = GetTargName(uid);
			else
				placestr = "";

			msgstr = Node_Data.intel.MessageTitleToText(msg);
			FillTextLines(3-i, msgstr, placestr);
			messages[i] = msg;
			i--;
			msg--;
			if (msg < 0)
				msg = IntelBuffer::BUFFERSIZE-1;
		}
		while (i)
		{
			FillTextLines(3-i, "", "");
			i--;
		}
	}	
		
}

void TeleType::OnInitMenu(CMenu* pMenu) 
{
	CRToolBar::OnInitMenu(pMenu);
	
	CRButton*	line = GETDLGITEM(IDC_LINE1);
	line->SetString("Hostiles Approaching");

}
void TeleType::FillTextLines( int line,CString str1,CString str2)
{
	CRButton *name=NULL,*text=NULL;
	switch(line)
	{
	case 0:
		text=GETDLGITEM(IDC_LINE1);
		name=GETDLGITEM(IDC_ITEM1);
	break;
	case 1:
		text=GETDLGITEM(IDC_LINE2);
		name=GETDLGITEM(IDC_ITEM2);
	break;
	case 2:
		text=GETDLGITEM(IDC_LINE3);
		name=GETDLGITEM(IDC_ITEM3);
	break;
	}
	text->SetString(str1);
	name->SetString(str2);
}

#if BOB_LINUX
enum { FOOTER_BAND_H = 128 };
extern "C" void bob_map_paint_teletype(int sw, int sh)
{
	const int by = sh - FOOTER_BAND_H;
	const int px = 6, py = by + 5, pw = 452, ph = 78;
	CDC dc; dc.m_bobScreen = true; dc.m_hDC = (HDC)1;
	dc.m_bobVpX = 0; dc.m_bobVpY = 0; dc.m_bobTextH = 15;
	dc.FillSolidRect(px, py, pw, ph, RGB(24,20,12));
	static int traced = 0;
	int shown = 0, i = 3, msg = Node_Data.intel.latest;
	int rowH = ph / 3;
	while (i && msg != Node_Data.intel.B[IntelBuffer::Bwrap]) {
		UniqueID uid = Node_Data.intel.messages[msg].what;
		CString place = uid ? GetTargName(uid) : CString("");
		CString msgstr = Node_Data.intel.MessageTitleToText(msg);
		int y = py + 3 + (3 - i) * rowH;
		dc.SetTextColor(RGB(210,200,140));
		dc.TextOut(px + 6, y, msgstr);
		if (uid) { dc.SetTextColor(RGB(150,180,255));
			dc.TextOut(px + pw - 150, y, place); }
		shown++;
		i--; msg--; if (msg < 0) msg = IntelBuffer::BUFFERSIZE - 1;
	}
	if (getenv("BOB_TRACE_MAP") && !traced) { traced = 1;
		fprintf(stderr, "[teletype] intel.latest=%d wrap=%d shown=%d\n",
			Node_Data.intel.latest, Node_Data.intel.B[IntelBuffer::Bwrap], shown); }
}
#endif

#if BOB_LINUX
#include "BOBSCRMAP.H"
static int g_bobStripRaf = 0;
static int g_bobStripComms = 0;
static int g_bobStripTab = 0;
struct BobMenuCmd { const char* key; const char* lw; const char* raf; char mn; int ctrl; const char* plainlw; const char* plainraf; };
static const BobMenuCmd g_bobMenu[] = {
	{ "acalloc",       "Aircraft allocation",      NULL,            'A', IDC_AIRCRAFTALLOC,   "acalloc",        NULL },
	{ "bases",         "Luftwaffe resources",      "RAF resources", 'R', IDC_BASES,           "bases",          NULL },
	{ "unitlist",      "Geschwader list",          "Squadron list", 'U', IDC_SQUARONLIST,     "geschwaderlist", "squadlist" },
	{ "weather",       "Weather",                  NULL,            'W', IDC_WEATHER,         "weather",        NULL },
	{ "review",        "Review",                   NULL,            'V', IDC_REVIEW,          "review",         NULL },
	{ "logbook",       "Log book",                 NULL,            'K', IDC_PILOTDATA,       "logbook",        NULL },
	{ "targetlist",    "Target list",              "Asset list",    'G', IDC_ASSETLIST,       "targetlist",     NULL },
	{ "missionfolder", "Mission folder",           NULL,            'M', IDC_MISSIONFOLDER,   "missionfolder",  NULL },
	{ "hostiles",      NULL,                       "Hostiles list", 'H', IDC_HOSTILESLIST,    NULL,             "hostiles" },
	{ "mapfilter",     "Map filter",               NULL,            'I', IDC_MAPFILTERS,      "mapfilter",      NULL },
	{ "loadsave",      "Load or save",             NULL,            'S', IDC_FILES,           "loadsave",       NULL },
	{ "zoomlevel",     "Zoom level",               NULL,            'Z', IDC_ZOOMLEVEL,       "zoomlevel",      NULL },
	{ "togglezoom",    "Zoom in or out",           NULL,            'N', IDC_TOGGLEZOOM,      NULL,             NULL },
	{ "directives",    "Directives pop-up",        NULL,            'D', IDC_DIRECTIVETOGGLE, NULL,             NULL },
	{ "thumbnail",     "Map overview (telephone)", NULL,            'B', IDC_THUMBNAIL,       NULL,             NULL },
	{ "replay",        "Replay",                   NULL,            'E', IDC_REPLAY,          NULL,             NULL },
	{ "replaylab",     "Replay Lab window during flights", NULL,    'Y', 0,                   NULL,             NULL },
	{ "recording",     "Recording every flight",   NULL,            'X', 0,                   NULL,             NULL },
	{ "quit",          "Quit the campaign",        NULL,            'Q', 0,                   NULL,             NULL },
};
extern "C" int  bob_flight_option(int k, int* from);
extern "C" void bob_flight_option_set(int k, int v);
static int bobMenuSwitch(const BobMenuCmd& c) { return !strcmp(c.key, "replaylab") ? 0 : !strcmp(c.key, "recording") ? 1 : -1; }
extern int bob_aids_off();
static int bobMenuSwitchLocked(const BobMenuCmd& c) { return bobMenuSwitch(c) == 0 && bob_aids_off(); }
static const int g_bobMenuN = sizeof g_bobMenu / sizeof g_bobMenu[0];
static const char* bobMenuLabel(const BobMenuCmd& c)
{
	if (!strcmp(c.key, "replay") && g_bobStripComms) return "Ready room";
	if (bobMenuSwitch(c) >= 0) {
		static char lab[2][96];
		const int k = bobMenuSwitch(c), v = bobMenuSwitchLocked(c) ? 0 : bob_flight_option(k, 0);
		snprintf(lab[k], sizeof lab[k], "%s: %s", c.lw, v == 2 ? "Auto" : v ? "On" : "Off");
		return lab[k];
	}
	if (g_bobStripRaf) return c.raf ? c.raf : c.lw;
	return c.lw;
}
static int bobMenuCtrl(const BobMenuCmd& c) { return !strcmp(c.key, "replay") && g_bobStripComms ? IDC_READYROOM : c.ctrl; }
static std::string bobMenuOpens(const BobMenuCmd& c)
{
	if (!strcmp(c.key, "togglezoom")) { char z[64]; snprintf(z, sizeof z, "the map (zoom now %.2f)", RDialog::m_pView ? (double)RDialog::m_pView->m_zoom : 0.0); return z; }
	if (!strcmp(c.key, "directives")) return MMC.directivespopup ? "on (press to turn off)" : "off (press to turn on)";
	if (!strcmp(c.key, "replay")) return "the Replay question (plain)";
	if (!strcmp(c.key, "quit")) return "the game's question (Save, Yes, Cancel), then back to the launcher";
	if (bobMenuSwitchLocked(c)) return "not available: the host has turned aids off";
	if (bobMenuSwitch(c) == 0) return bob_flight_option(0, 0) ? "press to turn it off" : "press to turn it on (opens beside the next flight)";
	if (bobMenuSwitch(c) == 1) return bob_flight_option(1, 0) ? "press to turn it off (replay and Replay Lab files)" : "press to turn it on (the launcher's Replay tab)";
	const char* pl = g_bobStripRaf && c.plainraf ? c.plainraf : c.plainlw;
	return pl && bob_scr_listed(pl) ? "plain screen" : "the game's window";
}
extern "C" int bob_plain_map(void);
extern "C" int bob_camp_simple(void);
extern "C" void bob_scr_press_toolbar(int id);
static int g_bobStripOk = 0;
static TeleType& bobReportBar(void) { return ((CMainFrame*)AfxGetMainWnd())->m_reportbar; }
static const struct { int cat; const char* key; const char* label; } g_bobMsgCat[] = {
	{ IntelMsg::FLIGHT, "cat_flight", "Flight messages" }, { IntelMsg::ENGAGEMENT, "cat_engagement", "Engagement messages" },
	{ IntelMsg::SPOTTING, "cat_spotting", "Spotting messages" }, { IntelMsg::TARGETSTATUS, "cat_targetstatus", "Target status messages" },
	{ IntelMsg::MANAGEMENT, "cat_management", "Management messages" },
};
static const int g_bobMsgCatN = sizeof g_bobMsgCat / sizeof g_bobMsgCat[0];
extern "C" int bob_intel_details_ok(int msg);
extern "C" int bob_intel_details(int msg);
static int g_bobMsgOpen = -1;
static int bobStripListed(int msg);
static int bobMsgAlive(void) { return g_bobMsgOpen >= 0 && RDialog::m_pView && RDialog::m_pView->m_currentpage == 0 && bobStripListed(g_bobMsgOpen); }
static std::string bobMsgJson(void)
{
	if (!bobMsgAlive()) return std::string();
	const int msg = g_bobMsgOpen;
	IntelMsg& m = Node_Data.intel.messages[msg];
	std::string title = bsS(Node_Data.intel.MessageTitleToText(msg));
	size_t b = title.find_first_not_of(' '); title = b == std::string::npos ? std::string("Message") : title.substr(b);
	BobScrForm f;
	f.begin(g_bobStripRaf ? "raf" : "lw", true, bsS(GetDateName((int)MMC.currdate, DATE_LONG)).c_str(), title.c_str(),
	        bob_intel_details_ok(msg) ? "Details opens what the message is about (the raid's list or folder, or the place's dossier)." : "");
	f.section("Message");
	f.info("Time", bsS(GetTimeName(m.time + HR04)).c_str());
	if (m.what) f.info("Place", bsS(GetTargName(m.what)).c_str());
	f.section("Text");
	{
		std::string body = bsS(Node_Data.intel.MessageBodyToText(msg)), line, word;
		for (size_t i = 0; i <= body.size(); i++) {
			char c = i < body.size() ? body[i] : ' ';
			if (c == '\n' || c == '\r') c = ' ';
			if (c != ' ') { word += c; continue; }
			if (word.empty()) continue;
			if (!line.empty() && line.size() + 1 + word.size() > 34) { f.info(line.c_str(), ""); line.clear(); }
			line += (line.empty() ? "" : " ") + word; word.clear();
		}
		if (!line.empty()) f.info(line.c_str(), "");
	}
	std::string j = f.end();
	if (bob_intel_details_ok(msg) && !j.empty() && j[j.size() - 1] == '}') j.insert(j.size() - 1, ",\"buttons\":[{\"key\":\"details\"}]");
	return j;
}
static void bobMsgClose(void) { g_bobMsgOpen = -1; bsLog("message: closed by the player (the menu comes back)", ""); }
static void bobMsgEvent(void)
{
	if (!bobMsgAlive()) return;
	if (bob_scr_event_str("kind") == "button" && bob_scr_event_str("key") == "details") {
		const int msg = g_bobMsgOpen;
		bsLog("message: Details -> the message window's own rule", bsI(msg));
		g_bobMsgOpen = -1;
		bob_scr_withdraw_named("message");
		bob_intel_details(msg);
		return;
	}
	bsLog("message: unknown event ignored", bob_scr_event_str("kind"));
}
static void bobMsgOpen(int msg)
{
	g_bobMsgOpen = msg;
	std::string j = bobMsgJson();
	if (j.empty() || !bob_scr_open_live("message", j, bobMsgClose, bobMsgEvent, bobMsgJson, bobMsgAlive)) { g_bobMsgOpen = -1; bobReportBar().BobOpenMessage(msg); return; }
	bsLog("message: sent", bsI((long)j.size()) + " bytes");
}
static std::string bobStripJson(void)
{
	BobScrTbl t;
	const char* acc = MMC.curracceltype == MMC.ACCEL_PAUSED ? "paused" : MMC.curracceltype == MMC.ACCEL_NORMAL ? "normal speed" : "fast forward";
	std::string clock = bsS(GetDateName(MMC.currdate, DATE_LONG)) + " " + bsS(GetTimeName(MMC.currtime)) + " x" + bsI(MMC.curraccelrate) + ", " + acc;
	t.begin(g_bobStripRaf ? "raf" : "lw", "Map menu", clock.c_str(),
	        "Every command of the map. A command opens its screen here, then the map is back; a message opens here and the menu comes back. Esc, M or the pad's Start closes this menu.", true, g_bobStripTab);
	{
		std::vector<std::string> sh; sh.push_back("Shown"); sh.push_back("Hidden");
		for (int c = 0; c < g_bobMsgCatN; c++) t.filter(g_bobMsgCat[c].key, g_bobMsgCat[c].label, MMC.intel[g_bobMsgCat[c].cat] ? 1 : 0, sh);
	}
	std::vector<std::pair<std::string, std::string> > c;
	c.push_back(std::make_pair("command", "Command")); c.push_back(std::make_pair("keys", "Keys")); c.push_back(std::make_pair("opens", "Opens"));
	t.tab("Commands", c, std::vector<bool>(3, false));
	std::string cmds;
	for (int i = 0; i < g_bobMenuN; i++) {
		const char* l = bobMenuLabel(g_bobMenu[i]);
		if (!l) continue;
		std::vector<std::string> cells;
		cells.push_back(l); cells.push_back(std::string("Alt+") + g_bobMenu[i].mn); cells.push_back(bobMenuOpens(g_bobMenu[i]));
		t.row(1000 + i, cells);
		if (!cmds.empty()) cmds += ',';
		cmds += std::string("{\"key\":\"") + g_bobMenu[i].key + "\",\"mn\":\"" + g_bobMenu[i].mn + "\",\"id\":" + bsI(1000 + i) + "}";
	}
	c.clear();
	c.push_back(std::make_pair("time", bsS(RESSTRING(TIME)))); c.push_back(std::make_pair("message", bsS(RESSTRING(MESSAGE)))); c.push_back(std::make_pair("place", bsS(RESSTRING(LOCATION))));
	t.tab("Messages", c, std::vector<bool>(3, false));
	int msg = Node_Data.intel.latest;
	for (int n = 0; n < IntelBuffer::BUFFERSIZE && msg != Node_Data.intel.B[IntelBuffer::Bwrap]; n++) {
		IntelMsg& m = Node_Data.intel.messages[msg];
		if (MMC.intel[m.pva.about]) { if (--msg < 0) msg = IntelBuffer::BUFFERSIZE - 1; continue; }
		std::vector<std::string> cells;
		cells.push_back(bsS(GetTimeName(m.time + HR04)));
		std::string title = bsS(Node_Data.intel.MessageTitleToText(msg));
		size_t b = title.find_first_not_of(' ');
		cells.push_back(b == std::string::npos ? std::string() : title.substr(b));
		cells.push_back(m.what ? bsS(GetTargName(m.what)) : std::string());
		t.row(msg, cells);
		if (--msg < 0) msg = IntelBuffer::BUFFERSIZE - 1;
	}
	std::string j = t.end();
	if (!j.empty() && j[j.size() - 1] == '}')
		j.insert(j.size() - 1, ",\"buttons\":[{\"key\":\"pause\"},{\"key\":\"play\"},{\"key\":\"fastforward\"},{\"key\":\"timecontrol\"}],\"commands\":[" + cmds + "]");
	return j;
}
static int bobStripListed(int msg)
{
	int m = Node_Data.intel.latest;
	for (int n = 0; n < IntelBuffer::BUFFERSIZE && m != Node_Data.intel.B[IntelBuffer::Bwrap]; n++) { if (m == msg) return 1; if (--m < 0) m = IntelBuffer::BUFFERSIZE - 1; }
	return 0;
}
static int bobStripAlive(void) { return g_bobStripOk; }
static int g_bobStripWanted = 0;
extern "C" int bob_camp_simple(void) { return bob_plain_map(); }
extern "C" int bob_camp_more_open(void) { return !strcmp(bob_scr_open_name(), "strip"); }
static void bobStripClose(void)
{
	g_bobStripWanted = 0; bsLog("strip: closed by the player: back to the map (More opens it again)", "");
}
static void bobStripEvent(void)
{
	std::string kind = bob_scr_event_str("kind");
	if (kind == "open") {
		long id = bob_scr_event_int("id", -1);
		if (id < 0 || id >= IntelBuffer::BUFFERSIZE || !bobStripListed((int)id)) { bsLog("strip: a message that is not listed ignored", bsI(id)); return; }
		if (bob_scr_listed("message")) { bsLog("strip: open -> the plain message", "msg=" + bsI(id)); bobMsgOpen((int)id); return; }
		bsLog("strip: open -> the message line's own click (IntellMessages)", "msg=" + bsI(id));
		bobReportBar().BobOpenMessage((int)id);
	} else if (kind == "button") {
		std::string key = bob_scr_event_str("key");
		if (key != "pause" && key != "play" && key != "fastforward" && key != "timecontrol") { bsLog("strip: unknown button ignored", key); return; }
		TitleBarPtr().BobStripButton(key.c_str());
		bsLog("strip: button -> the title bar's own", key + " type=" + bsI((long)MMC.curracceltype) + " rate=" + bsI(MMC.curraccelrate));
	} else if (kind == "command") {
		std::string key = bob_scr_event_str("key");
		for (int i = 0; i < g_bobMenuN; i++) {
			if (key != g_bobMenu[i].key || !bobMenuLabel(g_bobMenu[i])) continue;
			bsLog("strip: command -> the toolbar's own button", key + " ctrl=" + bsI(bobMenuCtrl(g_bobMenu[i])));
			if (bobMenuSwitch(g_bobMenu[i]) >= 0) {
				const int k = bobMenuSwitch(g_bobMenu[i]);
				if (bobMenuSwitchLocked(g_bobMenu[i])) { bsLog("strip: switch " + key + " not available:", "the host has turned aids off"); return; }
				bob_flight_option_set(k, bob_flight_option(k, 0) ? 0 : 1);
				bsLog("strip: switch " + key + " ->", bob_flight_option(k, 0) ? "on" : "off");
				return;
			}
			g_bobStripWanted = 0;
			if (key == "quit") { ((CMainFrame*)AfxGetMainWnd())->OnBye(); return; }
			bob_scr_press_toolbar(bobMenuCtrl(g_bobMenu[i]));
			return;
		}
		bsLog("strip: a command that is not on this side's menu ignored", key);
	} else if (kind == "filter") {
		std::string key = bob_scr_event_str("key"); long v = bob_scr_event_int("value", -1);
		for (int c = 0; c < g_bobMsgCatN; c++) if (key == g_bobMsgCat[c].key && (v == 0 || v == 1)) {
			MMC.intel[g_bobMsgCat[c].cat] = v == 1;
			bsLog("strip: " + key + (v ? " hidden" : " shown"), "");
			return;
		}
		bsLog("strip: unknown filter ignored", key);
	} else if (kind == "tab") {
		long i = bob_scr_event_int("index", 0);
		g_bobStripTab = i == 1 ? 1 : 0;
	} else bsLog("strip: unknown event ignored", kind);
}
extern "C" int bob_scr_strip_wake(const char* how)
{
	if (!bob_scr_wanted() || getenv("BOB_SCREENS_NO_STRIP") || !g_bobStripOk) { bsLog("strip: wake ignored (not on the map)", how); return 0; }
	if (!strcmp(bob_scr_open_name(), "strip")) {
		g_bobStripWanted = 0; bob_scr_withdraw_named("strip"); bsLog("strip: More again -> the menu closes, back to the map", how); return 0;
	}
	g_bobStripWanted = 1;
	bsLog("strip: wake -> the map menu opens again", how);
	return 1;
}
extern "C" void bob_scr_strip_tick(int ok, int raf, int comms)
{
	g_bobStripOk = ok;
	g_bobStripRaf = raf;
	g_bobStripComms = comms;
	if (!bob_scr_wanted() || getenv("BOB_SCREENS_NO_STRIP")) return;
	const char* open = bob_scr_open_name();
	if (*open && strcmp(open, "strip")) return;
	if (!ok) g_bobStripWanted = 0;
	if (!g_bobStripWanted) return;
	if (*open || !ok || !bob_scr_listed("strip")) return;
	std::string j = bobStripJson();
	if (bob_scr_open_live("strip", j, bobStripClose, bobStripEvent, bobStripJson, bobStripAlive)) {
		bob_scr_live_yields();
		static int said = 0;
		if (said++ < 3) bsLog("strip: sent", bsI((long)j.size()) + " bytes");
	}
}
#endif

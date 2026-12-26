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
#include "MIG.H"
#include "FILING.H"
#include "SAVEGAME.H"
#include "BSTREAM.H"
#include	"MIGVIEW.H"
#include "PACKAGE.H"
#include "UIICONS.H"
#include "MYMATH.H"
#ifdef _DEBUG
#ifndef THIS_FILE_DEFINED
#undef THIS_FILE
static char THIS_FILE[] = __FILE__;
#endif
#endif
CString  CFiling::selectedfile;

CFiling::CFiling(bool quitonok,CWnd* pParent )
	: RowanDialog(CFiling::IDD, pParent)
{
	this->quitonok=quitonok;
	acnum=LSD_SAVE;
}


void CFiling::DoDataExchange(CDataExchange* pDX)
{
	CDialog::DoDataExchange(pDX);
}


BEGIN_MESSAGE_MAP(CFiling, CDialog)
END_MESSAGE_MAP()

BEGIN_EVENTSINK_MAP(CFiling, CDialog)
	ON_EVENT(CFiling, IDJ_TITLE, 3 , OnOKTitle, VTS_NONE)
END_EVENTSINK_MAP()

bool	CFiling::LoadGame(CString	fname)
{
	char buffer[fileman::pathnamesize];
#if BOB_LINUX
	snprintf(buffer, sizeof(buffer), "savegame/%s", (const char*)(LPCSTR)fname);
	BIStream bis(buffer);
#else
	BIStream bis(File_Man.namenumberedfile(File_Man.fakefile(FIL_SAVEGAMEDIR,fname),buffer));
#endif
	if (!bis.is_open())
		return false;

#if BOB_LINUX
	{
		extern bool bob_savegame_stream_version_ok(BIStream&, const char*);
		if (not bob_savegame_stream_version_ok(bis, (const char*)(LPCSTR)fname))
			return false;
	}
#endif
	bis>>Miss_Man;
	m_pView->m_zoom=Save_Data.currzoom;
	m_pView->m_oldzoom=m_pView->m_zoom;
	m_pView->m_size.cx=Save_Data.currmapx;
	m_pView->m_size.cy=Save_Data.currmapy;
	m_pView->m_scrollpoint.x=Save_Data.currmapx2;
	m_pView->m_scrollpoint.y=Save_Data.currmapy2;
	m_pView->UpdateScrollbars();
	if ((Todays_Packages.britishisauto)	&&	(Todays_Packages.germanisauto))
		RFullPanelDial::gamestate = RFullPanelDial::PILOT;
	else
		RFullPanelDial::gamestate = RFullPanelDial::COMMANDER;
	if (Todays_Packages.localplayer==NAT_RAF)
	{
		RFullPanelDial::gameside = RFullPanelDial::SIDE_RAF;
		IconDescUI::LoadInstances(::GetDC(NULL),ICON_SET_1);
	}
	else
	{
		RFullPanelDial::gameside = RFullPanelDial::SIDE_LW;
		IconDescUI::LoadInstances(::GetDC(NULL),ICON_SET_1_LW);
	}

	RFullPanelDial::SetTitleText();


	return true;
}

bool	CFiling::SaveTimedGame()
{
	CString name=".BSL";
	if (Todays_Packages.localplayer==NAT_RAF)
		name=".BSR";
	short	day,month,year;
	Math_Lib.DateFromSecs (MMC.currdate,day,month,year);
	name=CSprintf("Supasave %s %2i-%i %02i-%02i-%02i%s",
			MMC.PlayerName,
			day,month,
			MMC.currtime/3600,(MMC.currtime/60)%60,MMC.currtime%60,
			CSTR_VA(name));
	return SaveGame(name);
}

bool	CFiling::SaveGame(CString	fname)
{
	char buffer[fileman::pathnamesize];
	Save_Data.currzoom=	m_pView->m_zoom;
	Save_Data.currmapx=m_pView->m_size.cx;
	Save_Data.currmapy=m_pView->m_size.cy;
	Save_Data.currmapx2=m_pView->m_scrollpoint.x;
	Save_Data.currmapy2=m_pView->m_scrollpoint.y;
#if BOB_LINUX
	snprintf(buffer, sizeof(buffer), "savegame/%s", (const char*)(LPCSTR)fname);
	BOStream bos(buffer);
#else
	BOStream bos(File_Man.namenumberedfile(File_Man.fakefile(FIL_SAVEGAMEDIR,fname),buffer));
#endif
	if (!bos.is_open())
		return false;
	bos<<Miss_Man;
	return true;

}

void CFiling::OnOK() 
{
#ifndef	BOB_DEMO_VER
	bool quit = quitonok;

	if (	(selectedfile!="" && selectedfile[0]!='.')	)
	{

		Save_Data.lastsavegame = selectedfile;
		if (acnum==LSD_LOAD || acnum==LSD_LOAD_DESELECT)
		{
			CMainFrame* main=(CMainFrame*)AfxGetMainWnd();
			m_pView->m_currentpage=1;
			main->CloseToolChildren(this);
			m_pView->m_currentpage=0;
			LoadGame(selectedfile);
			m_pView->m_mapdlg.Invalidate();
 			main->m_titlebar.Redraw();
			main->UpdateToolbars(false);


		}
		else
		{
			int rv = 1;
			if (File_Man.existnumberedfile(File_Man.fakefile(FIL_SAVEGAMEDIR,selectedfile)))
			{
				rv = RDialog::RMessageBox(IDS_SAVE, IDS_AREYOUSURE,NULL,IDS_YES,IDS_CANCEL);

			}

			if (rv == 1)
				SaveGame(selectedfile);
		}
	
		if (quit)
		{
			((CMainFrame*)AfxGetMainWnd())->ExitCampaign();
			RDialog::m_pView->LaunchFullPane(&RFullPanelDial::title);
		}
		else
			m_pView->m_mapdlg.Invalidate();
	}
#endif #ifndef	BOB_DEMO_VER
	CDialog::OnOK();	
}


void CFiling::OnOKTitle() 
{
	if (selectedfile=="" || selectedfile[0]=='.')
		if ((acnum&LDS_DISABLE_SEP) || acnum==LSD_SAVE)
			return;
	OnOK();
}

#if defined(BOB_LINUX)
#include "BOBSCRMAP.H"
#include <time.h>
#include <algorithm>
#include <io.h>
extern int bob_scr_files_alive(void);
extern void bob_scr_files_close(void);
static CFiling* g_bobFil = NULL;
static std::string g_bobFilExt, g_bobFilNew, g_bobFilLast;
static std::vector<std::string> g_bobFilNames;
CFiling::~CFiling() { if (g_bobFil == this) g_bobFil = NULL; }
static int bobFilAlive(void) { return g_bobFil && bob_scr_files_alive(); }
static void bobFilClose(void) { g_bobFil = NULL; bsLog("loadsave: closed by the player -> the toolbar's own close", ""); bob_scr_files_close(); }
static void bobFilEvent(void) { if (g_bobFil) g_bobFil->BobScrEvent(); }
static std::string bobFilJson(void)
{
	if (!g_bobFil) return g_bobFilLast;
	bool raf = Todays_Packages.localplayer == NAT_RAF;
	std::vector<std::pair<long, std::string> > f;
	_finddata_t fd;
	std::string spec = "savegame/*" + g_bobFilExt;
	long h = _findfirst(spec.c_str(), &fd);
	if (h != -1) {
		do {
			std::string n = fd.name;
			if (n.size() > g_bobFilExt.size()) f.push_back(std::make_pair((long)fd.time_write, n.substr(0, n.size() - g_bobFilExt.size())));
		} while (!_findnext(h, &fd));
		_findclose(h);
	}
	std::sort(f.begin(), f.end(), [](const std::pair<long, std::string>& a, const std::pair<long, std::string>& b) { return a.first != b.first ? a.first > b.first : a.second < b.second; });
	std::string day = bsS(GetDateName(MMC.currdate, DATE_LONG));
	size_t sp = day.find(' '); sp = sp == std::string::npos ? sp : day.find(' ', sp + 1);
	if (sp != std::string::npos) day = day.substr(0, sp);
	char hm[8]; snprintf(hm, sizeof hm, "%02d%02d", (int)(MMC.currtime / 3600) % 24, (int)(MMC.currtime / 60) % 60);
	std::string base = std::string(raf ? "RAF " : "Luftwaffe ") + day + " " + hm, name = base;
	for (int k = 2; k < 100; k++) {
		bool taken = false;
		for (size_t i = 0; i < f.size(); i++) if (!strcasecmp(f[i].second.c_str(), name.c_str())) taken = true;
		if (!taken) break;
		name = base + " " + bsI(k);
	}
	g_bobFilNew = name;
	BobScrTbl t;
	t.begin(raf ? "raf" : "lw", "Load or save the campaign", bsS(GetDateName((int)MMC.currdate, DATE_LONG)).c_str(),
	        "The first row saves under a made-up name; Save under a name types one of your own.", false);
	std::vector<std::pair<std::string, std::string> > c;
	c.push_back(std::make_pair("name", "Name")); c.push_back(std::make_pair("saved", "Saved"));
	t.tab("", c, std::vector<bool>(2, false));
	std::vector<std::string> cells; cells.push_back(name); cells.push_back("(new save)");
	t.row(0, cells);
	std::vector<std::string> a0; a0.push_back("save"); bsRowActs(t, a0);
	g_bobFilNames.clear();
	for (size_t i = 0; i < f.size() && i < 399; i++) {
		char when[32] = "";
		time_t w = (time_t)f[i].first; struct tm tmv;
		if (localtime_r(&w, &tmv)) strftime(when, sizeof when, "%Y-%m-%d %H:%M", &tmv);
		std::vector<std::string> r; r.push_back(f[i].second); r.push_back(when);
		g_bobFilNames.push_back(f[i].second);
		t.row((long)g_bobFilNames.size(), r);
		std::vector<std::string> a; a.push_back("load"); a.push_back("overwrite"); bsRowActs(t, a);
	}
	std::string j = t.end();
	std::vector<std::pair<std::string, std::string> > acts;
	acts.push_back(std::make_pair("load", "Load")); acts.push_back(std::make_pair("save", "Save")); acts.push_back(std::make_pair("overwrite", "Overwrite"));
	bsActions(j, acts);
	size_t at = j.find("{\"key\":\"overwrite\",\"label\":\"Overwrite\"}");
	if (at != std::string::npos) j.insert(at + strlen("{\"key\":\"overwrite\",\"label\":\"Overwrite\""), ",\"confirm\":\"Save over \\\"{row}\\\"? Press Overwrite again to replace it.\"");
	if (!j.empty() && j[j.size() - 1] == '}') j.insert(j.size() - 1, ",\"buttons\":[{\"key\":\"savename\"}]");
	g_bobFilLast = j;
	return j;
}
static std::string bobFilNameJson(void)
{
	if (!bobFilAlive()) return std::string();
	bool raf = Todays_Packages.localplayer == NAT_RAF;
	BobScrForm f;
	f.begin(raf ? "raf" : "lw", true, bsS(GetDateName((int)MMC.currdate, DATE_LONG)).c_str(), "Save under a name",
	        "A or Enter starts typing (the keys, or Up and Down for the letter on a pad); A or Enter again saves the campaign under it.");
	f.section("Load or save");
	f.text("name", "Name", g_bobFilNew.c_str(), 31);
	return f.end();
}
static void bobFilNameEvent(void)
{
	if (!bobFilAlive() || bob_scr_event_str("kind") != "set" || bob_scr_event_str("key") != "name") return;
	std::string v = bob_scr_event_str("value");
	for (size_t i = 0; i < v.size(); i++) if (strchr("/\\:*?\"<>|", v[i]) || (unsigned char)v[i] < 32) v[i] = '_';
	while (!v.empty() && (v[0] == ' ' || v[0] == '.')) v.erase(0, 1);
	if (v.empty()) { bsLog("loadsave: an empty name is not taken", ""); return; }
	g_bobFil->BobScrSaveAs(v.c_str());
}
static void bobFilNameClose(void) { bsLog("textentry: closed", ""); }
static void bobFilNameOpen(void)
{
	std::string j = bobFilNameJson();
	if (!j.empty() && bob_scr_open_live("textentry", j, bobFilNameClose, bobFilNameEvent, bobFilNameJson, bobFilAlive)) bsLog("textentry: sent (save name)", g_bobFilNew);
}
void CFiling::BobScrSaveAs(const char* name)
{
	std::string fn = std::string(name) + g_bobFilExt;
	bsLog("loadsave: save under a typed name -> the dialog's own OK (OnOK, save page)", fn);
	selectedfile = fn.c_str(); acnum = LSD_SAVE;
	OnOK();
}
void CFiling::BobScrOpen(const char* ext)
{
	if (!bob_scr_wanted() || m_pView->m_currentpage != 0 || !bob_scr_listed("loadsave") || !ext) return;
	g_bobFil = this; g_bobFilExt = ext;
	std::string j = bobFilJson();
	if (bob_scr_open_live("loadsave", j, bobFilClose, bobFilEvent, bobFilJson, bobFilAlive))
		bsLog("loadsave: sent", bsI((long)j.size()) + " bytes, " + bsI((long)g_bobFilNames.size()) + " saves, new name \"" + g_bobFilNew + "\"");
	else
		g_bobFil = NULL;
}
void CFiling::BobScrEvent()
{
	if (bsGameWinEvent("loadsave")) return;
	std::string kind = bob_scr_event_str("kind");
	if (kind == "button" && bob_scr_event_str("key") == "savename") { bobFilNameOpen(); return; }
	if (kind != "action") { if (kind != "tab") bsLog("loadsave: unknown event ignored", kind); return; }
	std::string key = bob_scr_event_str("key");
	long id = bob_scr_event_int("id", -1);
	if (key == "save" && id == 0) {
		std::string fn = g_bobFilNew + g_bobFilExt;
		bsLog("loadsave: save -> the dialog's own OK (OnOK, save page)", fn);
		selectedfile = fn.c_str(); acnum = LSD_SAVE;
		OnOK();
		return;
	}
	if (id < 1 || id > (long)g_bobFilNames.size() || (key != "load" && key != "overwrite")) { bsLog("loadsave: not a listed save or action, ignored", key + " row=" + bsI(id)); return; }
	std::string fn = g_bobFilNames[id - 1] + g_bobFilExt;
	if (key == "load") {
		bsLog("loadsave: load -> the dialog's own OK (OnOK, load page)", fn);
		selectedfile = fn.c_str(); acnum = LSD_LOAD;
		OnOK();
		return;
	}
	bsLog("loadsave: overwrite -> SaveGame, as OnOK does once its box is answered Yes", fn);
	selectedfile = fn.c_str();
	Save_Data.lastsavegame = selectedfile;
	bool ok = SaveGame(selectedfile);
	if (!ok) bsLog("loadsave: SaveGame could not write", fn);
	m_pView->m_mapdlg.Invalidate();
	bob_scr_files_close();
}
#endif

CString&	PackageList::CSprintf(const char* format,...)
{
	class	CS2:public CString
{
public:
	void FormatV(LPCTSTR lpszFormat, va_list argList)
	{CString::FormatV(lpszFormat,argList);}
};
	va_list v;
	va_start(v,format);
	static CS2 rv;
	rv.FormatV(format,v);
	va_end(v);
	return rv;


}

BOStream& BOStream::operator<<(const CString& s)
{
	return operator << ((const char*)s);
}

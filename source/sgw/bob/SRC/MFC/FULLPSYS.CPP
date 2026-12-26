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

#define F_SOUNDS
#define F_BATTLE
#define F_COMMON
#include <time.h>
#include "STDAFX.H"
#if defined(BOB_LINUX)
extern "C" void bob_replay_selftest(const char*);
extern "C" int bob_ole_key(int, int);
extern "C" int bob_acmi_begin(const char*);
#endif
#include "MIG.H"
#include "stdlib.h"
#include "FULLPANE.H"
#include "RTESTSH1.H"
#include "MESSAGES.H"
#include "MIGVIEW.H"
#include "REPLAY.H"
#include "PACKAGE.H"
#include "MISSSUB.H"
#include "FILING.H"
#include "BSTREAM.H"
#include "WINMOVE.H"
#include "AGGRGTOR.H"
#include "STUB3D.H"
#include "vfw.h"
#include	"MILES.H"

#define INITGUID
#include <streams.h>
#define WM_GRAPHNOTIFY  WM_USER+13
#define HELPER_RELEASE(x) { if (x) x->Release(); x = NULL; }

IGraphBuilder *pigb  = NULL;
IMediaControl *pimc  = NULL;
IMediaEventEx *pimex = NULL;
IVideoWindow  *pivw  = NULL;
IBasicAudio   *videoAudio = NULL;

const SLong videoWidth = 384;
const SLong videoHeight = 288;

int RFullPanelDial::resolutions[]={800,800,1024};



RFullPanelDial::RFullPanelDial(CWnd* pParent )
	: RowanDialog(RFullPanelDial::IDD, pParent)
{
	m_currentscreen=NULL;
	whichcamp=0;
	pdial[0]=NULL;
	pdial[1]=NULL;
	pdial[2]=NULL;
	m_timerID=NULL;
	m_currentres=-1;
}

RFullPanelDial::~RFullPanelDial()
{
	m_pView->m_pfullpane=NULL;

}



void RFullPanelDial::DoDataExchange(CDataExchange* pDX)
{
	CDialog::DoDataExchange(pDX);
	DDX_Control(pDX,IDC_RLISTBOX,m_IDC_RLISTBOX);
}


BEGIN_MESSAGE_MAP(RFullPanelDial, CDialog)
	ON_WM_TIMER()
	ON_WM_LBUTTONUP()
	ON_WM_CREATE()
	ON_WM_ENABLE()
	ON_WM_PAINT()
	ON_MESSAGE_CLASS( WM_GETGLOBALFONT,RFullPanelDial,OnGetGlobalFont)
	ON_MESSAGE_CLASS( WM_GETARTWORK,RFullPanelDial, OnGetArt)
	ON_MESSAGE_CLASS( WM_SELECTTAB,RFullPanelDial, OnMciDidQuit)
	ON_MESSAGE_CLASS( WM_GRAPHNOTIFY, RFullPanelDial, OnMciNotify)
END_MESSAGE_MAP()

extern int g_bob_dump_dlg_armed;
extern "C" int bob_gdi_dump_to(const char*);
extern "C" int bob_ole_replay_panels(CWnd*, CWnd*, CWnd*);
#if BOB_LINUX
extern "C" void bob_gdi_present(void);
extern "C" int  bob_gdi_text(int,int,const char*,int,unsigned);
extern "C" int  bob_gdi_text_width(const char*,int);
extern "C" void bob_gdi_set_face(int);
extern "C" int  bob_gdi_get_click(int*,int*);
extern "C" int bob_ole_draw_listbox(CWnd* wrapper, int x, int y, int w, int h, int textH);
extern "C" int bob_ole_draw_panel(CWnd* dialog, int ox, int oy);
extern "C" int bob_ole_click(CWnd* dialog, int x, int y);
extern "C" int bob_ole_ctrl_point(CWnd* dialog, int id, int col, int* px, int* py);
extern "C" int bob_ole_ctrl_point_rc(CWnd* dialog, int id, int col, int row, int* px, int* py);
extern "C" void bob_ole_dump_template_membership(int dlgId);
extern "C" void bob_ole_dump_drawn_rects(CWnd* dialog);
extern "C" void bob_gdi_restore_mode(void);
extern "C" int  bob_ole_col_rect(CWnd* ctrl, int col, int* x, int* y, int* w, int* h);
static int g_bobOleDraw = -1;
static int bobOleDraw() { if (g_bobOleDraw < 0) g_bobOleDraw = getenv("BOB_OLE_DRAW") ? 1 : 0; return g_bobOleDraw; }

static RFullPanelDial* g_bobActiveFP = NULL;
static struct { int x,y,w,h; } g_bobMenuRect[10];
static int g_bobMenuN = 0;
long g_bob_shot_t = 0;
long g_bob_shot_armed = -1;
extern "C" void bob_shot_arm(const char* why) {
	if (g_bob_shot_armed >= 0) return;
	g_bob_shot_armed = 0;
	fprintf(stderr, "[shot] ARMED by %s (BOB_SHOT_AFTER=%s)\n",
		why ? why : "?", getenv("BOB_SHOT_AFTER") ? getenv("BOB_SHOT_AFTER") : "(unset)");
	fflush(stderr);
}
extern "C" int bob_oob_any_dialog_open(void);
static bool bob_shot_state_ok(void) {
	const char* when = getenv("BOB_SHOT_WHEN");
	if (!when || !*when) return true;
	if (bob_oob_any_dialog_open()) return false;
	const char* wd = getenv("BOB_SHOT_DATE");
	if (wd && *wd && (long)MMC.currdate != atol(wd)) return false;
	const char* wt = getenv("BOB_SHOT_TIME_LT");
	if (wt && *wt && (long)MMC.currtime >= atol(wt)) return false;
	return true;
}

static bool bob_shot_due(void) {
	if (!bob_shot_state_ok()) return false;
	const char* after = getenv("BOB_SHOT_AFTER");
	if (after && *after) {
		if (g_bob_shot_armed < 0) return false;
		return ++g_bob_shot_armed >= atol(after);
	}
	const char* abs_ = getenv("BOB_SHOT");
	if (abs_ && *abs_) return ++g_bob_shot_t >= atol(abs_);
	return getenv("BOB_SHOT_WHEN") != NULL;
}
extern "C" int bob_mp_matches_old(void) { return getenv("BOB_MP_MATCHES_OLD") && *getenv("BOB_MP_MATCHES_OLD") == '1'; }
enum { BOB_MP_DEFAULT_QUICK = 12 };
extern "C" int bob_mp_story_mission(int i) { return (i >= 16 && i <= 18) || (i >= 20 && i <= 33); }
extern "C" int bob_mp_offered_mission(int i)
{
	const char* so = getenv("BOB_MP_STORY_ONLY");
	if (so && *so == '1') return bob_mp_story_mission(i) || i == 0 || i == 1 || i == 7 || i == 12;
	if (i < 0) return 0;
	for (int k = 0; k <= i; k++) if (CSQuick1::quickmissions[k].missionname == NULL) return 0;
	return 1;
}
extern "C" int bob_mp_game(int* index)
{
	if (index) *index = 0;
	const char* g = getenv("BOB_MP_GAME");
	const char* role = getenv("BOB_MP_ROLE");
	if (bob_mp_matches_old() && (!g || !*g || getenv("BOB_MP_GAME_OFF"))) return -1;
	if (!g || !*g) {
		if (role && !strcmp(role, "host")) { if (index) *index = BOB_MP_DEFAULT_QUICK; return DPlay::COMMSQUICKMISSION; }
		return -1;
	}
	const char* c = strchr(g, ':');
	int n = c ? atoi(c + 1) : 0, t = -1;
	size_t k = c ? (size_t)(c - g) : strlen(g);
	if (!strncmp(g, "deathmatch", k) && k == 10) t = DPlay::DEATHMATCH;
	else if (!strncmp(g, "teamplay", k) && k == 8) t = DPlay::TEAMPLAY;
	else if (!strncmp(g, "quick", k) && k == 5) t = DPlay::COMMSQUICKMISSION;
	else if (!strncmp(g, "campaign", k) && k == 8) t = DPlay::COMMSCAMPAIGN;
	if (t >= 0 && t <= DPlay::TEAMPLAY && !bob_mp_matches_old()) {
		static int said = 0; if (!said++) fprintf(stderr, "[mp-auto] BOB_MP_GAME='%s': matches are not offered; the default quick mission instead\n", g);
		t = DPlay::COMMSQUICKMISSION; n = BOB_MP_DEFAULT_QUICK;
	}
	if (t < 0) {
		static int said = 0; if (!said++) fprintf(stderr, "[mp-auto] BOB_MP_GAME='%s' not understood: %s\n", g, bob_mp_matches_old() ? "Deathmatch" : "the default quick mission");
		if (bob_mp_matches_old()) return -1;
		t = DPlay::COMMSQUICKMISSION; n = BOB_MP_DEFAULT_QUICK;
	}
	if (t == DPlay::COMMSQUICKMISSION && !bob_mp_offered_mission(n) && !bob_mp_matches_old()) {
		static int said = 0; if (!said++) fprintf(stderr, "[mp-auto] quick mission %d is not offered in multiplayer: mission %d instead\n", n, (int)BOB_MP_DEFAULT_QUICK);
		n = BOB_MP_DEFAULT_QUICK;
	}
	if (n < 0) n = 0;
	if (t == DPlay::COMMSCAMPAIGN && n > 3) n = 3;
	if (t <= DPlay::TEAMPLAY && n > 7) n = 7;
	if (index) *index = n;
	return t;
}
extern "C" int bob_mp_take_seat(void);
extern "C" int bob_mp_side(void)
{
	const char* s = getenv("BOB_MP_SIDE");
	if (!s || !*s) return -1;
	if (!strcasecmp(s, "luftwaffe") || !strcasecmp(s, "lw") || !strcmp(s, "1")) return 1;
	if (!strcasecmp(s, "raf") || !strcmp(s, "0")) return 0;
	return -1;
}
extern "C" int bob_mp_old_pages(void);
extern "C" void bob_mp_flight_starts(void);
static const char* bob_autoclick_env(void)
{
	static char seq[96]; static int made = 0;
	const char* ac = getenv("BOB_AUTOCLICK");
	if (ac && *ac) return ac;
	const char* role = getenv("BOB_MP_ROLE");
	if (!role || !*role) return ac;
	if (!made) {
		made = 1;
		int gi = 0, gt = bob_mp_game(&gi);
		if (!strcmp(role, "host")) {
			int n = getenv("BOB_MP_SEATS") ? atoi(getenv("BOB_MP_SEATS")) : 0;
			if (n >= 2 && bob_scr_wanted() && !bob_mp_old_pages() && !(getenv("BOB_MP_AUTOFLY") && *getenv("BOB_MP_AUTOFLY") == '1')) {
				fprintf(stderr, "[mp-auto] %d pilots at this computer: the host presses Fly on the seat list (BOB_MP_AUTOFLY=1: the walk flies)\n", n);
				n = 0;
			}
			if (gt == DPlay::COMMSQUICKMISSION) {
				if (n >= 2) snprintf(seq, sizeof seq, "2,1,1,1,S,a%d,1", n); else snprintf(seq, sizeof seq, "2,1,1,1,S");
			} else if (gt == DPlay::COMMSCAMPAIGN) {
				if (n >= 2) snprintf(seq, sizeof seq, "2,1,1,S,a%d,1", n); else snprintf(seq, sizeof seq, "2,1,1,S");
			} else if (n >= 2) snprintf(seq, sizeof seq, "2,1,1,p%d,1", n); else snprintf(seq, sizeof seq, "2,1,1");
		} else if (!strcmp(role, "join")) snprintf(seq, sizeof seq, "2,2,#%d:0.0,1,1,S", (int)IDC_RLIST_SELECTSESSION);
		else seq[0] = 0;
		fprintf(stderr, "[mp-auto] role=%s game=%d:%d side=%d -> BOB_AUTOCLICK=\"%s\"\n", role, gt, gi, bob_mp_side(), seq); fflush(stderr);
	}
	return seq[0] ? seq : 0;
}
static void bob_mp_apply_name(void)
{
	static int done = 0; if (done) return; done = 1;
	const char* nm = getenv("BOB_MP_NAME");
	if (!nm || !*nm) return;
	strncpy(Save_Data.CommsPlayerName, nm, sizeof(Save_Data.CommsPlayerName) - 1);
	Save_Data.CommsPlayerName[sizeof(Save_Data.CommsPlayerName) - 1] = 0;
	fprintf(stderr, "[mp-auto] player name \"%s\"\n", Save_Data.CommsPlayerName); fflush(stderr);
}

int g_bob_autoclick_seq = 0;
extern "C" int g_bob_mp_hold;
extern "C" long g_bob_start_held_presents;
static void bob_mp_hold_check(const char* ac)
{
	if (!g_bob_mp_hold) return;
	static unsigned long t0 = 0;
	unsigned long now = timeGetTime();
	if (!t0) t0 = now;
	const char* p = ac;
	for (int k = 0; k < g_bob_autoclick_seq && p; k++) { p = strchr(p, ','); if (p) p++; }
	const char* why = 0;
	if (!ac || !p || !*p) why = "the menus are walked";
	else if (strchr("pawHGS", *p)) why = "the menus are walked; waiting in the Ready Room";
	else {
		const char* hs = getenv("BOB_MP_HOLD_S");
		long lim = (hs && *hs) ? atol(hs) : 30;
		if (now - t0 >= (unsigned long)lim * 1000ul) why = "the walk did not reach the Ready Room in time; the game's screen is shown";
	}
	if (!why) return;
	g_bob_mp_hold = 0;
	const char* scr = "?";
	if (g_bobActiveFP) {
		FullScreen* c = g_bobActiveFP->m_currentscreen;
		FullScreen* rr[] = { &RFullPanelDial::readyroomhostmatch, &RFullPanelDial::readyroomguestmatch, &RFullPanelDial::readyroomhostmatchred,
			&RFullPanelDial::readyroomguestmatchred, &RFullPanelDial::readyroomhostqmission, &RFullPanelDial::readyroomguestqmission,
			&RFullPanelDial::readyroomhostcampaign, &RFullPanelDial::readyroomguestcampaign, &RFullPanelDial::readyroomhostqmissionred,
			&RFullPanelDial::readyroomguestqmissionred, &RFullPanelDial::readyroomhostcampaignred, &RFullPanelDial::readyroomguestcampaignred };
		scr = c == &RFullPanelDial::title ? "the title" : "another screen";
		for (FullScreen* r : rr) if (c == r) scr = "the Ready Room";
	}
	fprintf(stderr, "[mp-auto] %s after %d step(s), %lu ms: present released on %s (%ld presents were held)\n",
		why, g_bob_autoclick_seq, now - t0, scr, g_bob_start_held_presents);
	fflush(stderr);
}
extern "C" int bob_ole_state_summary(char* out, int outsz);
static void bob_shot_state_banner(const char* where)
{
	char panels[256]; panels[0] = 0;
	int ndlg = bob_ole_state_summary(panels, (int)sizeof(panels));
	{ const char* td = getenv("BOB_TRACE_DIR");
	  if (td && atoi(td) > 1) bob_ole_dump_template_membership(atoi(td)); }
	if (getenv("BOB_DUMP_HITTARGETS")) {
		fprintf(stderr, "[hittargets] menu rects: n=%d\n", g_bobMenuN);
		for (int i = 0; i < g_bobMenuN; i++)
			fprintf(stderr, "[hittargets]   menu[%d] = (%d,%d %dx%d)\n",
				i, g_bobMenuRect[i].x, g_bobMenuRect[i].y, g_bobMenuRect[i].w, g_bobMenuRect[i].h);
		if (g_bobActiveFP)
			for (int d = 0; d < 3; d++)
				if (g_bobActiveFP->pdial[d]) {
					fprintf(stderr, "[hittargets] panel %d hosted controls:\n", d);
					bob_ole_dump_drawn_rects((CWnd*)g_bobActiveFP->pdial[d]);
				}
	}
	const char* ac = bob_autoclick_env();
	int acTotal = 0; if (ac && *ac) { acTotal = 1; for (const char* p = ac; *p; p++) if (*p == ',') acTotal++; }
	long art = -1; int resw = 0, phase = -1;
	if (g_bobActiveFP) {
		phase = g_bobActiveFP->whichcamp;
		if (g_bobActiveFP->m_currentscreen) {
			art  = (long)g_bobActiveFP->m_currentscreen->resolutions[g_bobActiveFP->m_currentres].artwork;
			resw = RFullPanelDial::resolutions[g_bobActiveFP->m_currentres];
		}
	}
	fprintf(stderr,
		"[shot-state] where=%s tick=%ld fe_art=%ld resw=%d phase=%d date=%d time=%d "
		"autoclick=%d/%d dialogs=%d %s\n",
		where, g_bob_shot_t, art, resw, phase,
		(int)MMC.currdate, (int)MMC.currtime,
		g_bob_autoclick_seq, acTotal, ndlg, panels);
	fflush(stderr);
}

struct BobPoly { int n; int pt[6][2]; int item; };
static const BobPoly g_sideSelectPolys[] = {
	{ 4, {{0,0},{700,0},{300,650},{0,650}},                 0 },
	{ 5, {{1024,0},{1024,768},{300,768},{300,650},{700,0}}, 1 },
	{ 4, {{0,650},{300,650},{300,768},{0,768}},             2 },
};
static bool bob_pt_in_poly(int x, int y, const int pt[][2], int n) {
	bool in=false;
	for (int i=0,j=n-1; i<n; j=i++) {
		int xi=pt[i][0], yi=pt[i][1], xj=pt[j][0], yj=pt[j][1];
		if (((yi>y)!=(yj>y)) && (x < (long)(xj-xi)*(y-yi)/(double)(yj-yi)+xi)) in=!in;
	}
	return in;
}
static int bob_sideselect_hit(int cx, int cy, int resW) {
	double sx = resW/1024.0, sy = (resW*3/4)/768.0;
	for (unsigned k=0; k<sizeof(g_sideSelectPolys)/sizeof(g_sideSelectPolys[0]); k++) {
		int scaled[6][2]; const BobPoly& P=g_sideSelectPolys[k];
		for (int i=0;i<P.n;i++){ scaled[i][0]=(int)(P.pt[i][0]*sx); scaled[i][1]=(int)(P.pt[i][1]*sy); }
		if (bob_pt_in_poly(cx,cy,scaled,P.n)) return P.item;
	}
	return -1;
}
static bool bob_sideselect_centroid(int item, int resW, int* ox, int* oy) {
	double sx = resW/1024.0, sy = (resW*3/4)/768.0;
	for (unsigned k=0; k<sizeof(g_sideSelectPolys)/sizeof(g_sideSelectPolys[0]); k++) {
		const BobPoly& P=g_sideSelectPolys[k];
		if (P.item!=item) continue;
		long mx=0,my=0; for(int i=0;i<P.n;i++){ mx+=P.pt[i][0]; my+=P.pt[i][1]; }
		*ox=(int)(mx/P.n*sx); *oy=(int)(my/P.n*sy); return true;
	}
	return false;
}
static bool bob_on_sideselect() {
	return g_bobActiveFP && g_bobActiveFP->m_currentscreen == &RFullPanelDial::singleplayer;
}
static void bob_dump_menu(RFullPanelDial* self, FullScreen* scr)
{
	if (!getenv("BOB_DUMP_MENU") || !scr) return;
	static FullScreen* lastScr = 0;
	static int lastN = -1;
	if (scr == lastScr && g_bobMenuN == lastN) return;
	lastScr = scr; lastN = g_bobMenuN;
	fprintf(stderr, "[menu] screen=%p artnum=%d res=%d items=%d%s\n",
	        (void*)scr, (int)scr->resolutions[self->m_currentres].artwork,
	        (int)self->m_currentres, g_bobMenuN,
	        (scr->listalign & FullScreen::HORIZ) ? " HORIZ" : " VERT");
	for (int i = 0; i < g_bobMenuN && i < 10; i++) {
		CString s2; const char* txt = "(null)";
		if (scr->textlists[i].text) { s2.LoadString(scr->textlists[i].text); txt = (const char*)(LPCSTR)s2; }
		fprintf(stderr, "[menu]   %d \"%s\" rect=(%d,%d %dx%d) centre=(%d,%d) next=%p onselect=%d\n",
		        i, txt ? txt : "(null)",
		        g_bobMenuRect[i].x, g_bobMenuRect[i].y, g_bobMenuRect[i].w, g_bobMenuRect[i].h,
		        g_bobMenuRect[i].x + g_bobMenuRect[i].w / 2,
		        g_bobMenuRect[i].y + g_bobMenuRect[i].h / 2,
		        (void*)scr->textlists[i].nextscreen,
		        scr->textlists[i].onselect ? 1 : 0);
	}
}

static void bob_draw_menu(RFullPanelDial* self, FullScreen* scr, int resW)
{
	g_bobActiveFP = self; g_bobMenuN = 0;
	if (!scr) return;
	bob_gdi_set_face(0);
	bool horiz = (scr->listalign & FullScreen::HORIZ) != 0;
	int fh = resW * 36 / 1000; if (fh < 16) fh = 16;
	int lx = scr->resolutions[self->m_currentres].ListX;
	int ly = scr->resolutions[self->m_currentres].ListY;
	bool useXY = !getenv("BOB_NO_LISTXY")
	             && (lx > 0 || ly > 0) && lx >= 0 && ly >= 0 && lx < resW && ly < resW * 3 / 4;
	if (horiz) {
		int gap = resW * 14 / 1000, y = useXY ? ly : resW * 6 / 1000;
		int oleH = resW * 26 / 1000; if (oleH < 16) oleH = 16;
		int wids[10]; int sumw = 0, n = 0;
		for (; n < 10 && scr->textlists[n].text; n++) {
			CString s; s.LoadString(scr->textlists[n].text);
			wids[n] = bob_gdi_text_width((const char*)(LPCSTR)s, oleH);
			sumw += wids[n];
		}
		int total = sumw + gap * n;
		int x = useXY ? lx : (resW - total) / 2; if (x < 8) x = 8;
		int clipw = total;
		if (!getenv("BOB_NO_FOOTER_CLIP")) { clipw = resW - x - 8; if (clipw < total) clipw = total; }
		if (bobOleDraw() && bob_ole_draw_listbox((CWnd*)&self->m_IDC_RLISTBOX, x, y, clipw, fh + fh/2, oleH)) {
			int rx = x;
			int useDrawn = !getenv("BOB_NO_MENU_DRAWNRECT");
			for (int i = 0; i < n; i++) {
				int cx, cy, cw, ch;
				if (useDrawn && bob_ole_col_rect((CWnd*)&self->m_IDC_RLISTBOX, i, &cx, &cy, &cw, &ch)) {
					g_bobMenuRect[i].x=cx; g_bobMenuRect[i].y=cy; g_bobMenuRect[i].w=cw; g_bobMenuRect[i].h=ch;
				} else {
					g_bobMenuRect[i].x=rx; g_bobMenuRect[i].y=y; g_bobMenuRect[i].w=wids[i]; g_bobMenuRect[i].h=fh+fh/2;
				}
				rx += wids[i] + gap;
			}
			g_bobMenuN = n;
			bob_dump_menu(self, scr);
			return;
		}
		for (int i = 0; i < n; i++) {
			CString s; s.LoadString(scr->textlists[i].text);
			const char* t = (const char*)(LPCSTR)s;
			int w = bob_gdi_text_width(t, fh);
			bob_gdi_text(x + 2, y + 2, t, fh, 0x301800);
			bob_gdi_text(x,     y,     t, fh, 0xF0C030);
			g_bobMenuRect[i].x=x; g_bobMenuRect[i].y=y; g_bobMenuRect[i].w=w; g_bobMenuRect[i].h=fh+fh/2;
			x += w + gap;
		}
		g_bobMenuN = n;
		bob_dump_menu(self, scr);
		return;
	}
	int cx = useXY ? lx : resW / 4;
	int my = useXY ? ly : resW * 23 / 100;
	int step = resW * 35 / 1000;
	for (int i = 0; i < 10; i++) {
		if (scr->textlists[i].text == NULL) break;
		CString s; s.LoadString(scr->textlists[i].text);
		const char* t = (const char*)(LPCSTR)s;
		int w = bob_gdi_text_width(t, fh);
		int x = cx - w/2, y = my + i*step;
		bob_gdi_text(x + 2, y + 2, t, fh, 0x301800);
		bob_gdi_text(x,     y,     t, fh, 0xF0C030);
		g_bobMenuRect[i].x=x; g_bobMenuRect[i].y=y; g_bobMenuRect[i].w=w; g_bobMenuRect[i].h=step;
		g_bobMenuN = i+1;
	}
	bob_dump_menu(self, scr);
}
extern "C" void bob_gdi_setdibits_origin(int, int);
static void bob_oobtree_probe(RDialog* n, int depth)
{
	for (; n; n = n->sibling) {
		long off = n->OnGetXYOffset();
		CRect wr(0,0,0,0); n->GetWindowRect(&wr);
		fprintf(stderr,
			"[oobtree] %*snode=%p art=%d xyoff=(%d,%d) view=(%d,%d,%d,%d) home=(%d,%d,%d,%d) wr=(%d,%d,%d,%d) fchild=%p\n",
			depth*2, "", (void*)n, (int)n->artnum,
			(short)(off&0xFFFF), (short)((off>>16)&0xFFFF),
			n->viewsize.left, n->viewsize.top, n->viewsize.right, n->viewsize.bottom,
			n->homesize.left, n->homesize.top, n->homesize.right, n->homesize.bottom,
			wr.left, wr.top, wr.right, wr.bottom, (void*)n->fchild);
		if (n->fchild) bob_oobtree_probe(n->fchild, depth+1);
	}
}

static void bob_nested_walk(RDialog* n, int ox, int oyBase, int rowStep, int* rowIdx)
{
	for (; n; n = n->sibling) {
		int oy = oyBase + (*rowIdx) * rowStep;
		int drew = bob_ole_draw_panel((CWnd*)n, ox, oy);
		if (drew > 0) (*rowIdx)++;
		if (n->fchild) bob_nested_walk(n->fchild, ox, oyBase, rowStep, rowIdx);
	}
}
static void bob_fp_draw_nested(RDialog* top, int ox, int oy)
{
	static int off = -1; if (off < 0) off = getenv("BOB_NO_QS_NESTED") ? 1 : 0;
	if (off || !top || !top->fchild) return;
	int rowStep = 40;
	if (getenv("BOB_QS_ROWSTEP")) rowStep = atoi(getenv("BOB_QS_ROWSTEP"));
	int row = 0;
	bob_nested_walk(top->fchild, ox, oy, rowStep, &row);
}

static void bob_fp_repaint(RFullPanelDial* fp)
{
	if (getenv("BOB_TRACE_OOBTREE"))
		for (int d=0; d<3; d++) if (fp->pdial[d]) {
			fprintf(stderr, "[oobtree] === pdial[%d]=%p ===\n", d, (void*)fp->pdial[d]);
			bob_oobtree_probe(fp->pdial[d], 0);
		}
	fp->DoPaint(fp->GetDC());
	static int interleaved = -1; if (interleaved < 0) interleaved = getenv("BOB_REPAINT_INTERLEAVED") ? 1 : 0;
	if (!interleaved)
		for (int d=0; d<3; d++) if (fp->pdial[d]) fp->pdial[d]->DoPaint(fp->GetDC());
	for (int d=0; d<3; d++) if (fp->pdial[d]) {
		if (interleaved) fp->pdial[d]->DoPaint(fp->GetDC());
		if (bobOleDraw()) {
			int ox = fp->m_currentscreen->resolutions[fp->m_currentres].dials[d].X;
			int oy = fp->m_currentscreen->resolutions[fp->m_currentres].dials[d].Y;
			{ extern int g_bob_dial_idx; extern long g_bob_dial_art;
			  g_bob_dial_idx = d;
			  g_bob_dial_art = fp->m_currentscreen ? (long)fp->m_currentscreen->resolutions[fp->m_currentres].artwork : -1; }
			bob_ole_draw_panel((CWnd*)fp->pdial[d], ox, oy);
			bob_fp_draw_nested(fp->pdial[d], ox, oy);
		}
	}
	bob_draw_menu(fp, fp->m_currentscreen, RFullPanelDial::resolutions[fp->m_currentres]);
	bob_gdi_present();
}
extern "C" int g_bob_map_active;
extern "C" int bob_fp_timer_repaint(void)
{
	if (!g_bobActiveFP || !g_bobActiveFP->m_currentscreen || g_bob_map_active || Inst3d::InThe3D()) return 1;
	static unsigned long last = 0;
	unsigned long now = timeGetTime();
	if (last && now - last < 250) return 0;
	last = now;
	if (getenv("BOB_TRACE_DPLAY")) { static int n = 0; if (n++ < 20) fprintf(stderr, "[frontend] timer changed a control -> repaint\n"); }
	bob_fp_repaint(g_bobActiveFP);
	return 1;
}
static void bob_startflying_preflight(bool clickMode, bool firstTime)
{
	if (firstTime) {
		Save_Data.SetUnits();
		if (!getenv("BOB_NOINITPREFS")) {
			Save_Data.InitPreferences((intptr_t)Master_3d.winst);
			Save_Data.filtering = 1;
		}
		if (!getenv("BOB_NOCLOUDS")) {
			Save_Data.hardwareconfig |= HW_FLUFFYCLOUDS;
			Save_Data.hardwareconfig |= HW_WEATHEREFFECTS;
		}
		if (getenv("BOB_NOSOUND")) {
			Save_Data.vol.sfx = Save_Data.vol.engine = Save_Data.vol.anim = 0;
			Save_Data.vol.music = Save_Data.vol.rchat = Save_Data.vol.uisfx = Save_Data.vol.uiambient = 0;
		}
	}
	if (!clickMode || getenv("BOB_PREMISSION")) {
		Node_Data.BuildTargetTable();
		Node_Data.LoadCleanNodeTree();
		Miss_Man.currcampaignnum = MissMan::SCRAMBLECAMPAIGN;
		Miss_Man.camp = Miss_Man.campaigntable[MissMan::SCRAMBLECAMPAIGN];
		Miss_Man.camp.currtime = HR14;
		Miss_Man.camp.Sky.Conditions = 0;
	}
	RFullPanelDial::gamestate = RFullPanelDial::HOT;
	if (clickMode) {
		CSQuick1::currquickmiss = -1;
		CSQuick1::currquickfamily = -1;
		fprintf(stderr,"[startfly] pre-flight(click): world init done; QM left to CSQuick1 (currquickmiss=-1)\n");
	} else {
		const char* qix = getenv("BOB_QM_INDEX");
		int qi = qix ? atoi(qix) : 0;
		CSQuick1::currquickmiss = qi;
		CSQuick1::quickdef = CSQuick1::quickmissions[qi];
		QuickDef& q = CSQuick1::quickdef;
		MMC.playersquadron = q.line[q.plside][q.plwave][q.plgrp].actype;
		MMC.playeracnum = q.plac;
		fprintf(stderr,"[startfly] pre-flight(forced): texQ=%d filtering=%d vol.sfx=%d QM=%d playersquadron=%d\n",
			(int)Save_Data.textureQuality,(int)Save_Data.filtering,(int)Save_Data.vol.sfx,qi,(int)MMC.playersquadron);
	}
}

int g_campfly_shot = 0;
int g_campfly_go = 0;
extern int g_bob_flight_active;  int g_campfly_flown = 0;
extern "C" int bob_gdi_dump_to(const char*);
extern "C" int bob_ole_host_total(void);
static int g_bobFlightCloseId = -1;
static unsigned g_cf_lastraid = 0; static int g_cf_t = 0, g_cf_pack = -1, g_cf_sq = 0; static bool g_cf_done = false;
#if defined(BOB_LINUX)
static double cf_km(const Coords3D& a, const Coords3D& b) { const double ex = double(a.X - b.X), ez = double(a.Z - b.Z); return sqrt(ex*ex + ez*ez) * 1e-5; }
static BritSquadron* cf_predict_sq(UniqueID raid, Profile::BetterRule br) { return Node_Data.FindNearestBritSquad(raid, 12, br, SQ_ZERO); }
static double cf_base_km(BritSquadron* b, UniqueID raid) { if (!b || !raid) return 1e30; return cf_km(Persons2::ConvertPtrUID(b->homeairfield).World, Persons2::ConvertPtrUID(raid).World); }
static double cf_meet_min(const Coords3D& base, const Coords3D& raid, const Coords3D* tgt)
{	const char* e = getenv("BOB_CAMPFLY_T0"); const double t0 = e ? atof(e) : 6.0, vf = 7.5, vb = 4.5;
	const double px = double(raid.X - base.X) * 1e-5, pz = double(raid.Z - base.Z) * 1e-5;
	double ux = 0, uz = 0, tb = 30.0;
	if (tgt) { const double dx = double(tgt->X - raid.X) * 1e-5, dz = double(tgt->Z - raid.Z) * 1e-5, dl = sqrt(dx*dx + dz*dz);
		if (dl > 0.5) { ux = dx / dl; uz = dz / dl; tb = dl / vb; } else return 1e30; }
	for (double t = t0; t <= tb; t += 0.25) { const double qx = px + ux * vb * t, qz = pz + uz * vb * t;
		if (sqrt(qx*qx + qz*qz) <= vf * (t - t0)) return t; }
	return 1e30;
}
static unsigned cf_flown[32]; static int cf_flownpos = 0;
static double cf_take_km(int p, bool log)
{	Profile& pk = Todays_Packages.pack[p];
	if (pk.packagestatus == Profile::PS_SPARE || (int)pk.attackmethod != (int)Profile::AM_INTERCEPT) return 1e30;
	if ((int)pk.packagestatus < (int)Profile::PS_INCOMING || (int)pk.packagestatus > (int)Profile::PS_ENEMYSIGHTED || (int)(ULong)pk.squadlist < 1) return 1e30;
	const UniqueID raid = pk.packagetarget[0].currentid;
	if (!raid || (unsigned)raid == g_cf_lastraid) return 1e30;
	int tp = -1, ts = -1;
	if (!Todays_Packages.GetACSquadEntry(raid, tp, ts) || tp < 0 || ts < 0 || (int)Todays_Packages[tp][ts].numacleft <= 0) return 1e30;
	if ((int)Todays_Packages[tp].packagestatus > (int)Profile::PS_ENEMYSIGHTED) return 1e30;
	ItemBasePtr ri = &Persons2::ConvertPtrUID(raid); if (!ri) return 1e30;
	double bestq = 1e30;
	for (int sq = 0; sq < (int)(ULong)pk.squadlist; sq++) {
		const unsigned in = (unsigned)pk[sq].instance; if (!in) continue;
		for (int k = 0; k < 32; k++) if (cf_flown[k] == in) return 1e30;
		ItemBasePtr qi = &Persons2::ConvertPtrUID(pk[sq].instance);
		if (qi) { const double dq = cf_km(qi->World, ri->World); if (dq < bestq) bestq = dq; }
	}
	if (log && getenv("BOB_TRACE_CAMPFLY")) fprintf(stderr,"[campfly] take-over cand pack %d status=%d raid=%u (pack %d sq %d status %d) nearest_sq_to_raid=%.0f km\n",
		p, (int)pk.packagestatus, (unsigned)raid, tp, ts, (int)Todays_Packages[tp].packagestatus, bestq < 1e29 ? bestq : -1.0);
	return bestq;
}
static int cf_grp(BritSquadron* b) { TargetFighterFieldPtr f = TargetFighterFieldPtr(Node_Data[b->homeairfield]); return (f && f->getsectoraf()) ? (int)f->getsectoraf()->groupname : -1; }
static void cf_sqdump(UniqueID raid)
{	BritSquadron* near_[6] = {0}; double nd[6]; for (int i = 0; i < 6; i++) nd[i] = 1e30;
	for (BritSquadron* b = Node_Data.squadron; b->squadron; b++) { const double d = cf_base_km(b, raid);
		for (int i = 0; i < 6; i++) if (d < nd[i]) { for (int j = 5; j > i; j--) { nd[j] = nd[j-1]; near_[j] = near_[j-1]; } nd[i] = d; near_[i] = b; break; } }
	for (int i = 0; i < 6 && near_[i]; i++) { BritSquadron* b = near_[i]; int used = 0; for (int k = 0; k < 16; k++) used += (b->usedacbits >> k) & 1;
		fprintf(stderr, "[campfly]   near sq=%d actype=%d base_to_raid=%.0f km tote=%d acavail=%d used=%d grp=%d\n", (int)b->squadron, (int)b->actype, nd[i], (int)b->totestatus, (int)b->acavail, used, cf_grp(b)); }
}
#endif
extern "C" { void bob_sortie_begin(int, int); void bob_sortie_end(void); void bob_sortie_report(void); int bob_sortie_daycap_reached(void); }
static int g_bob_preview_3d = 0;
static int g_bob_preview_w = 0, g_bob_preview_h = 0;
extern "C" void bob_gdi_set_mode(int w, int h);
extern "C" void bob_gdi_screen_size(int* w, int* h);
extern "C" void bob_flight_close_request(int id) { g_bobFlightCloseId = id; }
void bob_capture_wm_command(unsigned int , unsigned int id)
{
	if (Rtestsh1::THISTHIS && Inst3d::InThe3D())
		g_bobFlightCloseId = (int)id;
}
static long bob_ms_since_start(void)
{
	static struct timespec t0; static int have0 = 0; struct timespec t;
	clock_gettime(CLOCK_MONOTONIC, &t);
	if (!have0) { t0 = t; have0 = 1; }
	return (long)((t.tv_sec - t0.tv_sec) * 1000 + (t.tv_nsec - t0.tv_nsec) / 1000000);
}
int bob_process_flight_close(void)
{
	if (g_bobFlightCloseId < 0) return 0;
	int id = g_bobFlightCloseId; g_bobFlightCloseId = -1;
	if (g_bob_preview_3d) {
		g_bob_preview_3d = 0;
		fprintf(stderr, "[preview] closed (id=%d) -> Rtestsh1 %s, back to the map  [t=%ldms]\n", id, id==IDOK ? "OnOK" : "OnCancel", bob_ms_since_start());
		if (Rtestsh1::THISTHIS) {
			if (id==IDOK) Rtestsh1::THISTHIS->OnOK();
			else          Rtestsh1::THISTHIS->OnCancel();
		}
		if (g_bob_preview_w > 0) bob_gdi_set_mode(g_bob_preview_w, g_bob_preview_h);
		fprintf(stderr, "[preview] map again at %dx%d: map_active=%d InThe3D=%d\n", g_bob_preview_w, g_bob_preview_h, g_bob_map_active, (int)Inst3d::InThe3D());
		fflush(stderr);
		return 1;
	}
	fprintf(stderr,"[startfly] flight close (id=%d) -> %s + OnFlyingClosed  [t=%ldms]\n",
		id, id==IDOK ? "OnOK" : "OnCancel", bob_ms_since_start());
	bob_sortie_end();
	if (getenv("BOB_CAMPFLY_CHAIN")) { const char* sm = getenv("BOB_SORTIE_SETTLE_MS"); usleep((sm ? atoi(sm) : 1500) * 1000); }
	if (Rtestsh1::THISTHIS) {
		if (id==IDOK) Rtestsh1::THISTHIS->OnOK();
		else          Rtestsh1::THISTHIS->OnCancel();
	}
	bob_shot_arm("flight-close");
	bob_gdi_restore_mode();
	if (g_bobActiveFP) {
		g_bobActiveFP->OnFlyingClosed(NULL, id);
		fprintf(stderr,"[startfly] back in front-end (InThe3D=%d)  [t=%ldms]\n",(int)Inst3d::InThe3D(), bob_ms_since_start());
	}
	{ extern int g_bob_flight_active; g_bob_flight_active = 0; }
	bob_sortie_report();
	if (getenv("BOB_CAMPFLY_CHAIN")) {
		const char* w = getenv("BOB_CAMPAIGN_FLY"); int wait = w ? atoi(w) : 30; const char* rw = getenv("BOB_CAMPFLY_REWAIT"); int rewait = rw ? atoi(rw) : 10;
		g_cf_done = false; g_cf_pack = -1; g_cf_sq = 0; g_cf_t = wait > rewait ? wait - rewait : 0; g_campfly_go = 0;
	}
	return 1;
}

extern "C" int g_bob_map_active = 0;
extern "C" void bob_map_paint_begin(void);
extern "C" void bob_map_paint_end(void);
extern "C" void bob_gdi_present(void);
extern "C" void bob_gdi_screen_size(int*, int*);
extern "C" void bob_map_paint_scalebar(CMIGView*, int, int);
extern "C" void bob_map_paint_titlebar(int, int);
extern "C" void bob_map_paint_teletype(int, int);
extern "C" void bob_map_paint_toolbars(int, int);
extern "C" int  bob_map_click_toolbars(int, int);
extern "C" int  bob_map_click_oob(int, int);
extern "C" int  bob_r37_close_first_logged(void);
extern "C" int  bob_sdl_push_click(int, int);
extern "C" int  bob_gdi_get_click(int*, int*);
extern "C" int  bob_gdi_get_mapnav(int*, int*, int*);
extern "C" void bob_map_nav(int, int, int);
extern "C" int  bob_map_select(int, int);
extern "C" int  bob_map_sag_point(int, int, int, int*, int*);

extern "C" int  g_bob_start_hold;
extern "C" long g_bob_start_held_presents;
void bob_qm_seed_from_env(void);

#include <fcntl.h>
#include <unistd.h>
static FILE* bob_fopen_native(const char* path, int write)
{
	int fd = write ? ::open(path, O_WRONLY | O_CREAT | O_TRUNC, 0644) : ::open(path, O_RDONLY);
	if (fd < 0) return NULL;
	FILE* f = fdopen(fd, write ? "w" : "r");
	if (!f) ::close(fd);
	return f;
}

static int bob_pref_sound_on = -1, bob_pref_sound_pct = -1;
static void bob_prefs_sound_apply(const char* where)
{
	if (bob_pref_sound_on < 0 && bob_pref_sound_pct < 0) return;
	int pct = bob_pref_sound_on == 0 ? 0 : (bob_pref_sound_pct >= 0 ? bob_pref_sound_pct : 100);
	Save_Data.vol.sfx = (SWord)(125 * pct / 100);   Save_Data.vol.uisfx = (SWord)(125 * pct / 100);
	Save_Data.vol.anim = (SWord)(125 * pct / 100);  Save_Data.vol.uiambient = (SWord)(64 * pct / 100);
	Save_Data.vol.music = (SWord)(64 * pct / 100);  Save_Data.vol.rchat = (SWord)(90 * pct / 100);
	Save_Data.vol.engine = (SWord)(64 * pct / 100);
	fprintf(stderr, "[prefs] %s: sound_on/sound_volume -> %d%% of the default volumes (sfx=%d engine=%d music=%d)\n",
		where, pct, (int)Save_Data.vol.sfx, (int)Save_Data.vol.engine, (int)Save_Data.vol.music);
	bob_pref_sound_on = bob_pref_sound_pct = -1;
}

struct BobPrefKey { const char* key; void (*set)(long); long (*get)(void); };
#define BOB_PBIT(k, fld, bit) { k, [](long v){ if (v) Save_Data.fld |= bit; else Save_Data.fld %= bit; }, \
                                    []()->long{ return Save_Data.fld[bit] ? 1 : 0; } }
#define BOB_PNUM(k, lv)       { k, [](long v){ lv = (decltype(lv))v; }, []()->long{ return (long)lv; } }
extern "C" void bob_set_map_scale_pref(int v);
extern "C" int bob_get_map_scale_pref(void);
extern "C" void bob_set_padlock_diamond_pref(int v);
extern "C" int bob_get_padlock_diamond_pref(void);
extern "C" void bob_set_ff_strength(int v);
extern "C" int bob_get_ff_strength(void);

static const BobPrefKey bob_pref_keys[] = {
	BOB_PBIT("flight.spins",               flightdifficulty, FD_SPINS),
	BOB_PBIT("flight.enginemanagement",    flightdifficulty, FD_ENGINEMANAGMENT),
	BOB_PBIT("flight.proppitch",           flightdifficulty, FD_PROPPITCH),
	BOB_PBIT("flight.powerboost",          flightdifficulty, FD_POWERBOOST),
	BOB_PBIT("flight.windeffects",         flightdifficulty, FD_WINDEFFECTS),
	BOB_PBIT("flight.windgusts",           flightdifficulty, FD_WINDGUSTS),
	BOB_PBIT("flight.accelerationdamage",  flightdifficulty, FD_EXCESSIVEACCELDAMAGE),
	BOB_PBIT("flight.slipstream",          flightdifficulty, FD_SLIPSTREAMEFFECTS),
	BOB_PBIT("flight.109fuel",             flightdifficulty, FD_109FUEL),
	BOB_PBIT("flight.storesweightdrag",    flightdifficulty, FD_STORESWEIGHTDRAG),
	BOB_PBIT("game.unlimitedammo",         gamedifficulty, GD_UNLIMITEDARM),
	BOB_PBIT("game.padlockonlywhenvisible",gamedifficulty, GD_PADLOCKONLYWHENVIS),
	BOB_PBIT("game.tacticalrange",         gamedifficulty, GD_TACTICALRANGE),
	BOB_PBIT("game.realisticgunsight",     gamedifficulty, GD_REALISTICRADARASSISTEDGUNSIGHT),
	BOB_PBIT("game.perfectgunsight",       gamedifficulty, GD_PERFECTRADARASSISTEDGUNSIGHT),
	BOB_PBIT("game.vulnerable",            gamedifficulty, GD_VULNERABLE),
	BOB_PBIT("game.groundcollisions",      gamedifficulty, GD_GROUNDCOLLISIONS),
	BOB_PBIT("game.collisions",            gamedifficulty, GD_COLLISIONS),
	BOB_PBIT("game.autopadlock",           gamedifficulty, GD_AUTOPADLOCKTOG),
	BOB_PBIT("game.viewmodeselect",        gamedifficulty, GD_VIEWMODESELECT),
	BOB_PBIT("game.uptogglesticks",        gamedifficulty, GD_UPTOGGLESTICKS),
	BOB_PBIT("game.aipilotsalltime",       gamedifficulty, GD_AIPILOTSALLTIME),
	BOB_PBIT("game.peripheralvision",      gamedifficulty, GD_PERIPHERALVISION),
	BOB_PBIT("game.mpviewrestricted",      gamedifficulty, GC_MULTIPLAYERVIEWRESTRICTED),
	BOB_PBIT("game.metric",                gamedifficulty, GD_UNITS),
	BOB_PBIT("game.guncameraatstart",      gamedifficulty, GD_GUNCAMERAATSTART),
	BOB_PBIT("game.guncameraontrigger",    gamedifficulty, GD_GUNCAMERAONTRIGGER),
	BOB_PBIT("game.autovectoring",         gamedifficulty, GD_AUTOVECTORING),
	BOB_PBIT("game.hud",                   gamedifficulty, GD_HUDINSTACTIVE),
	BOB_PBIT("game.visibleenemycheat",     gamedifficulty, GD_VISIBLEMIGSCHEAT),
	BOB_PBIT("game.displaymessages",       gamedifficulty, GD_DISPLAYMESSAGES),
	BOB_PBIT("game.noplayervoice",         gamedifficulty, GD_NOPLAYERVOICE),
	BOB_PBIT("game.autocanopy",            gamedifficulty, GD_AUTOCANOPY),
	BOB_PBIT("game.textinfo",              gamedifficulty, GD_TEXTINFO),
	BOB_PBIT("game.lwtactics",             gamedifficulty, GD_LWTACTICS),
	BOB_PBIT("game.mapplotting",           gamedifficulty, GD_MAPPLOTTING),
	BOB_PBIT("game.lwintell",              gamedifficulty, GD_LWINTELL),
	BOB_PBIT("game.flyoption",             gamedifficulty, GD_FLYOPTION),
	BOB_PBIT("game.raftactics",            gamedifficulty, GD_RAFTACTICS),
	BOB_PBIT("game.livereplaylab",         gamedifficulty, GD_LIVEREPLAYLAB),
	BOB_PNUM("game.skill.lw",              Save_Data.autopilotskillLW),
	BOB_PNUM("game.skill.raf",             Save_Data.autopilotskillRAF),
	BOB_PNUM("game.targetsize",            Save_Data.targetsize),
	BOB_PNUM("game.messagelines",          Save_Data.messagelines),
	BOB_PNUM("game.lwplots",               Save_Data.lwplots),
	BOB_PNUM("gfx.texturequality",         Save_Data.textureQuality),
	BOB_PNUM("gfx.filtering",              Save_Data.filtering),
	BOB_PNUM("gfx.contourdetail",          Save_Data.contourDetail),
	BOB_PNUM("gfx.itemshading",            Save_Data.itemShading),
	BOB_PNUM("gfx.desiredfps",             Save_Data.desiredfps),
	BOB_PNUM("gfx.gamma",                  Save_Data.gammacorrection),
	BOB_PNUM("gfx.viewwobble",             Save_Data.viewwobble),
	BOB_PBIT("gfx.clouds",                 hardwareconfig, HW_FLUFFYCLOUDS),
	BOB_PBIT("gfx.weathereffects",         hardwareconfig, HW_WEATHEREFFECTS),
	BOB_PBIT("gfx.geffects",               hardwareconfig, HW_GEFFECTS),
	BOB_PBIT("gfx.injuryeffects",          hardwareconfig, HW_INJURYEFFECTS),
	BOB_PBIT("gfx.whiteout",               hardwareconfig, HW_WHITEOUT),
	BOB_PBIT("gfx.horizonfade",            detail_3d, DETAIL3D_HORIZONFADE),
	BOB_PBIT("gfx.horizondist",            detail_3d, DETAIL3D_HORIZONDIST),
	BOB_PBIT("gfx.inconsequentials",       detail_3d, DETAIL3D_INCONSEQUENTIALS),
	BOB_PBIT("gfx.autodetail",             detail_3d, DETAIL3D_AUTODETAIL),
	BOB_PBIT("gfx.transsmoke",             detail_3d, DETAIL3D_TRANSSMOKE),
	BOB_PBIT("gfx.groundshading",          detail_3d, DETAIL3D_GROUNDSHADING),
	BOB_PBIT("gfx.itemshadows",            detail_3d, DETAIL3D_ITEMSHADOWS),
	BOB_PBIT("gfx.aircraftshadows",        detail_3d, DETAIL3D_AIRCRAFTSHADOWS),
	BOB_PBIT("gfx.routes",                 detail_3d, DETAIL3D_ROUTES),
	BOB_PBIT("gfx.contours",               detail_3d, DETAIL3D_CONTOURDETAIL),
	BOB_PBIT("gfx.padlockcheat",           detail_3d, DETAIL3D_PADLOCKCHEAT),
	BOB_PBIT("gfx.padlockcloud",           detail_3d, DETAIL3D_PADLOCKCLOUD),
	BOB_PBIT("gfx.cockpit.reflections",    cockpit3Ddetail, COCK3D_SKYIMAGES),
	BOB_PBIT("gfx.cockpit.interactive",    cockpit3Ddetail, COCK3D_INTERACTIVEON),
	BOB_PNUM("sound.sfx",                  Save_Data.vol.sfx),
	BOB_PNUM("sound.engine",               Save_Data.vol.engine),
	BOB_PNUM("sound.anim",                 Save_Data.vol.anim),
	BOB_PNUM("sound.music",                Save_Data.vol.music),
	BOB_PNUM("sound.radiochatter",         Save_Data.vol.rchat),
	BOB_PNUM("sound.uisfx",                Save_Data.vol.uisfx),
	BOB_PNUM("sound.uiambient",            Save_Data.vol.uiambient),
	BOB_PBIT("sound.rafvoice",             hardwareconfig, HW_RAFVOICE),
	BOB_PBIT("sound.lwvoice",              hardwareconfig, HW_LWVOICE),
	BOB_PBIT("sound.sfxquality",           hardwareconfig, HW_SFXQUALITY),
	BOB_PBIT("sound.3d",                   hardwareconfig, HW_3DSOUND),
	BOB_PBIT("diff_vulnerable",            gamedifficulty, GD_VULNERABLE),
	BOB_PBIT("diff_collisions",            gamedifficulty, GD_COLLISIONS),
	BOB_PBIT("diff_ground_collisions",     gamedifficulty, GD_GROUNDCOLLISIONS),
	BOB_PBIT("diff_padlock_visible",       gamedifficulty, GD_PADLOCKONLYWHENVIS),
	BOB_PBIT("diff_tactical_range",        gamedifficulty, GD_TACTICALRANGE),
	BOB_PBIT("gfx_reflections",            cockpit3Ddetail, COCK3D_SKYIMAGES),
	BOB_PNUM("gfx_detail",                 Save_Data.textureQuality),
	{ "gfx_clouds", [](long v){ if (v) { Save_Data.hardwareconfig |= HW_FLUFFYCLOUDS; Save_Data.hardwareconfig |= HW_WEATHEREFFECTS; }
	                            else   { Save_Data.hardwareconfig %= HW_FLUFFYCLOUDS; Save_Data.hardwareconfig %= HW_WEATHEREFFECTS; } },
	                []()->long{ return Save_Data.hardwareconfig[HW_FLUFFYCLOUDS] ? 1 : 0; } },
	{ "sound_on",     [](long v){ bob_pref_sound_on = v ? 1 : 0; },
	                  []()->long{ return (Save_Data.vol.sfx || Save_Data.vol.engine || Save_Data.vol.music || Save_Data.vol.uisfx) ? 1 : 0; } },
	{ "sound_volume", [](long v){ bob_pref_sound_pct = v < 0 ? 0 : v > 100 ? 100 : (int)v; },
	                  []()->long{ long p = (long)Save_Data.vol.sfx * 100 / 125; return p > 100 ? 100 : p; } },
	{ "gfx_map_scale", [](long v){ bob_set_map_scale_pref((int)v); }, []()->long{ return (long)bob_get_map_scale_pref(); } },
	{ "gfx.padlockdiamond", [](long v){ bob_set_padlock_diamond_pref((int)v); }, []()->long{ return (long)bob_get_padlock_diamond_pref(); } },
	{ "ff.strength", [](long v){ bob_set_ff_strength((int)v); }, []()->long{ return (long)bob_get_ff_strength(); } },
	{ "gfx_map_width", [](long v){ Save_Data.ui_horizontalres[SaveData::UIR_MAP] = (SWord)(v < 0 ? 0 : v); },
	                   []()->long{ return (long)Save_Data.ui_horizontalres[SaveData::UIR_MAP]; } },
	{ "gfx_fullscreen", [](long v){ fprintf(stderr, "[prefs] gfx_fullscreen=%ld: not supported through BOB_PREFS (set BOB_NO_FULLSCREEN=1 for a window) -- ignored\n", v); },
	                    []()->long{ return getenv("BOB_NO_FULLSCREEN") ? 0 : 1; } },
};
#undef BOB_PBIT
#undef BOB_PNUM
static const int bob_pref_nkeys = (int)(sizeof bob_pref_keys / sizeof bob_pref_keys[0]);

static int bob_pref_parse_value(const char* s, long* out)
{
	if (!strcasecmp(s, "on") || !strcasecmp(s, "true") || !strcasecmp(s, "yes")) { *out = 1; return 1; }
	if (!strcasecmp(s, "off") || !strcasecmp(s, "false") || !strcasecmp(s, "no")) { *out = 0; return 1; }
	char* end = 0; long v = strtol(s, &end, 0);
	if (end == s || *end) return 0;
	*out = v; return 1;
}

extern "C" int bob_desktop_size(int* w, int* h);
static int bob_pref_resolution(const char* v, const char* where)
{
	int w = 0, h = 0, dw = 0, dh = 0;
	const int haveDesk = bob_desktop_size(&dw, &dh);
	if (!strcasecmp(v, "desktop") || !strcmp(v, "0")) { w = dw; h = dh; }
	else if (sscanf(v, "%dx%d", &w, &h) != 2 || w <= 0 || h <= 0) {
		fprintf(stderr, "[prefs] %s: gfx_resolution=\"%s\" not understood (want WxH or desktop) -- ignored\n", where, v); return 0; }
	if (haveDesk && (w > dw || h > dh)) { fprintf(stderr, "[prefs] %s: gfx_resolution %dx%d is larger than the desktop: %dx%d\n", where, w, h, dw, dh); w = dw; h = dh; }
	if (w <= 0 || h <= 0 || !Master_3d.g_lpLib3d) {
		fprintf(stderr, "[prefs] %s: gfx_resolution=%s: no desktop or no 3-D driver yet -- ignored\n", where, v); return 0; }
	UIModes m; m.size = sizeof(UIModes);
	if (Master_3d.g_lpLib3d->GetModes(Save_Data.hDriver, m) != S_OK) { fprintf(stderr, "[prefs] %s: gfx_resolution: no mode list -- ignored\n", where); return 0; }
	int best = -1;
	for (int i = 0; i < m.numModes; i++)
		if (m.mode[i].width == w && m.mode[i].height == h && (best < 0 || m.mode[i].bpp > m.mode[best].bpp)) best = i;
	if (best < 0) { fprintf(stderr, "[prefs] %s: gfx_resolution %dx%d is not in the 3-D mode list -- the flight keeps mode %d\n", where, w, h, (int)Save_Data.hMode); return 0; }
	const int was = (int)Save_Data.hMode;
	Save_Data.hMode = m.mode[best].hMode;
	fprintf(stderr, "[prefs] %s: gfx_resolution=%s -> the flight's 3-D mode %dx%dx%d (hMode %d, was %d; desktop %dx%d)\n",
		where, v, (int)m.mode[best].width, (int)m.mode[best].height, (int)m.mode[best].bpp, (int)Save_Data.hMode, was, dw, dh);
	return 1;
}

static int bob_prefs_apply_file(const char* where)
{
	const char* path = getenv("BOB_PREFS");
	int applied = 0;
	if (path && *path) {
		FILE* f = bob_fopen_native(path, 0);
		if (!f) fprintf(stderr, "[prefs] %s: cannot open BOB_PREFS=%s -- no settings applied\n", where, path);
		else {
			char line[512]; int ln = 0;
			while (fgets(line, sizeof line, f)) {
				ln++;
				char* s = line; while (*s == ' ' || *s == '\t') s++;
				char* e = s + strlen(s);
				while (e > s && (e[-1] == '\n' || e[-1] == '\r' || e[-1] == ' ' || e[-1] == '\t')) *--e = 0;
				if (!*s || *s == '#' || *s == ';' || *s == '[') continue;
				char* eq = strchr(s, '=');
				if (!eq) { fprintf(stderr, "[prefs] %s:%d: no '=' -- ignored\n", path, ln); continue; }
				char* ke = eq; while (ke > s && (ke[-1] == ' ' || ke[-1] == '\t')) ke--;
				*ke = 0;
				char* v = eq + 1; while (*v == ' ' || *v == '\t') v++;
				if (!strcasecmp(s, "gfx_resolution")) { applied += bob_pref_resolution(v, where); continue; }
				const BobPrefKey* k = 0;
				for (int i = 0; i < bob_pref_nkeys; i++)
					if (!strcasecmp(bob_pref_keys[i].key, s)) { k = &bob_pref_keys[i]; break; }
				long val;
				if (!k) { fprintf(stderr, "[prefs] %s:%d: unknown key '%s' -- ignored\n", path, ln, s); continue; }
				if (!bob_pref_parse_value(v, &val)) {
					fprintf(stderr, "[prefs] %s:%d: bad value '%s' for %s -- ignored\n", path, ln, v, k->key); continue; }
				long was = k->get();
				k->set(val);
				fprintf(stderr, "[prefs] %s: %s=%ld (was %ld, now %ld)\n", where, k->key, val, was, k->get());
				applied++;
			}
			fclose(f);
			bob_prefs_sound_apply(where);
			Save_Data.SetUnits();
			fprintf(stderr, "[prefs] %s: %d setting(s) applied from %s\n", where, applied, path);
		}
	}
	const char* dump = getenv("BOB_PREFS_DUMP");
	if (dump && *dump) {
		FILE* d = bob_fopen_native(dump, 1);
		if (d) {
			fprintf(d, "# Battle of Britain settings (%s); keys as BOB_PREFS takes them\n", where);
			for (int i = 0; i < bob_pref_nkeys; i++)
				fprintf(d, "%s=%ld\n", bob_pref_keys[i].key, bob_pref_keys[i].get());
			{	UIModes m; m.size = sizeof(UIModes);
				if (Master_3d.g_lpLib3d && Master_3d.g_lpLib3d->GetModes(Save_Data.hDriver, m) == S_OK && (int)Save_Data.hMode < m.numModes)
					fprintf(d, "gfx_resolution=%dx%d\n", (int)m.mode[Save_Data.hMode].width, (int)m.mode[Save_Data.hMode].height); }
			fclose(d);
			fprintf(stderr, "[prefs] %s: wrote %d keys to %s\n", where, bob_pref_nkeys, dump);
		} else fprintf(stderr, "[prefs] %s: cannot write BOB_PREFS_DUMP=%s\n", where, dump);
	}
	return applied;
}

void bob_launcher_settings_apply(const char* where)
{
	bob_prefs_apply_file(where);
	const char* pn = getenv("BOB_PILOT_NAME");
	if (pn && *pn) {
		strncpy(Save_Data.CommsPlayerName, pn, PLAYERNAMELEN - 1);
		Save_Data.CommsPlayerName[PLAYERNAMELEN - 1] = 0;
		strcpy(MMC.PlayerName, Save_Data.CommsPlayerName);
		fprintf(stderr, "[start] BOB_PILOT_NAME -> player name \"%s\"\n", Save_Data.CommsPlayerName);
	}
	const char* cn = getenv("BOB_CAMP_NAME");
	if (cn && *cn) {
		Save_Data.lastsavegame = cn;
		fprintf(stderr, "[start] BOB_CAMP_NAME -> campaign save name \"%s\"\n", (const char*)(LPCTSTR)Save_Data.lastsavegame);
	}
	fflush(stderr);
}

static int bob_start_side(void)
{
	const char* e = getenv("BOB_SIDE");
	if (!e || !*e) return -1;
	if (!strcasecmp(e, "raf") || !strcmp(e, "0")) return 0;
	if (!strcasecmp(e, "lw") || !strcasecmp(e, "luftwaffe") || !strcmp(e, "1")) return 1;
	return -2;
}

static void bob_start_state_line(const char* what)
{
	fprintf(stderr, "[start] %s: currcampaignnum=%d date=%ld time=%ld localplayer=%d britishisauto=%d germanisauto=%d "
		"gamestate=%d(%s) gameside=%s autoscramble=%d playername=\"%s\" savename=\"%s\"\n", what,
		(int)Miss_Man.currcampaignnum, (long)MMC.currdate, (long)MMC.currtime, (int)Todays_Packages.localplayer,
		(int)Todays_Packages.britishisauto, (int)Todays_Packages.germanisauto, (int)RFullPanelDial::gamestate,
		RFullPanelDial::gamestate == RFullPanelDial::PILOT ? "pilot" : RFullPanelDial::gamestate == RFullPanelDial::COMMANDER ? "commander" : "other",
		RFullPanelDial::gameside == RFullPanelDial::SIDE_LW ? "lw" : "raf", (int)MMC.autoscramble,
		MMC.PlayerName, (const char*)(LPCTSTR)Save_Data.lastsavegame);
	fflush(stderr);
}

static int bob_start_quick(void)
{
	RFullPanelDial* fp = g_bobActiveFP;
	int nq = 0; while (CSQuick1::quickmissions[nq].missionname != NULL) nq++;
	const char* qix = getenv("BOB_QM_INDEX"); int qi = qix ? atoi(qix) : 0;
	if (qi < 0 || qi >= nq) { fprintf(stderr, "[start] FAILED: BOB_QM_INDEX=%d outside 0..%d\n", qi, nq - 1); return 0; }
	int side = bob_start_side();
	if (side == -2) { fprintf(stderr, "[start] FAILED: BOB_SIDE='%s' (raf|lw|0|1)\n", getenv("BOB_SIDE")); return 0; }
	if (side >= 0 && !getenv("BOB_QM_SIDE")) setenv("BOB_QM_SIDE", side ? "1" : "0", 1);
	FullScreen* fs = &RFullPanelDial::quickmission;
	fp->SetQuickState(fs);
	Node_Data.BuildTargetTable();
	Node_Data.LoadCleanNodeTree();
	bob_qm_seed_from_env();
	if (!fp->CheckForMissingMission(fs)) {
		fprintf(stderr, "[start] FAILED: quick mission %d has no mission file\n", qi); return 0; }
	strcpy(MMC.PlayerName, Save_Data.CommsPlayerName);
	RFullPanelDial::SetTitleText();
	fprintf(stderr, "[start] quick: mission %d plside=%d gameside=%s playersquadron=%d -> LaunchScreen(quickmissionflight)\n",
		qi, (int)CSQuick1::quickdef.plside, RFullPanelDial::gameside == RFullPanelDial::SIDE_LW ? "lw" : "raf",
		(int)MMC.playersquadron);
	fflush(stderr);
	fp->LaunchScreen(&RFullPanelDial::quickmissionflight);
	return 1;
}

static int bob_start_campaign(void)
{
	RFullPanelDial* fp = g_bobActiveFP;
	int side = bob_start_side();
	if (side == -2) { fprintf(stderr, "[start] FAILED: BOB_SIDE='%s' (raf|lw|0|1)\n", getenv("BOB_SIDE")); return 0; }
	const char* role = getenv("BOB_ROLE");
	int pilot = 0;
	if (role && *role) {
		if (!strcasecmp(role, "pilot")) pilot = 1;
		else if (strcasecmp(role, "commander")) { fprintf(stderr, "[start] FAILED: BOB_ROLE='%s' (pilot|commander)\n", role); return 0; }
	}
	const char* ph = getenv("BOB_CAMP_PHASE");
	int phase = 0;
	if (ph && *ph) {
		if (ph[0] < '0' || ph[0] > '3' || ph[1]) { fprintf(stderr, "[start] FAILED: BOB_CAMP_PHASE='%s' (0..3)\n", ph); return 0; }
		phase = ph[0] - '0';
	}
	RFullPanelDial::gameside  = side == 1 ? RFullPanelDial::SIDE_LW : RFullPanelDial::SIDE_RAF;
	RFullPanelDial::gamestate = pilot ? RFullPanelDial::PILOT : RFullPanelDial::COMMANDER;
	fp->whichcamp = phase;
	fprintf(stderr, "[campphase] whichcamp=%d (0=Convoys)\n", phase);
	Node_Data.BuildTargetTable();
	Node_Data.LoadCleanNodeTree();
	MMC.fav.flyon = 0;
	MMC.fav.flyonfav = -1;
	fprintf(stderr, "[start] campaign: side=%s role=%s phase=%d name=\"%s\" -> LaunchMapFirstTime\n",
		side == 1 ? "lw" : "raf", pilot ? "pilot" : "commander", phase, Save_Data.CommsPlayerName);
	fflush(stderr);
	FullScreen* fs = &RFullPanelDial::campaignentername;
	fp->LaunchMapFirstTime(fs);
	bob_start_state_line("campaign map");
	return 1;
}

static int bob_start_load(void)
{
	const char* nm = getenv("BOB_SAVE_NAME");
	if (!nm || !*nm) { fprintf(stderr, "[start] FAILED: BOB_START=load needs BOB_SAVE_NAME\n"); return 0; }
	CFiling::selectedfile = nm;
	bool ok = CFiling::LoadGame(CFiling::selectedfile);
	fprintf(stderr, "[start] load: \"%s\" -> LoadGame=%d (side=%s role=%s date=%ld time=%ld)\n", nm, (int)ok,
		RFullPanelDial::gameside == RFullPanelDial::SIDE_LW ? "lw" : "raf",
		RFullPanelDial::gamestate == RFullPanelDial::PILOT ? "pilot" : "commander", (long)MMC.currdate, (long)MMC.currtime);
	if (!ok) { fprintf(stderr, "[start] FAILED: could not load \"%s\"\n", nm); return 0; }
	Save_Data.lastsavegame = CFiling::selectedfile;
	if (getenv("BOB_PREFS")) bob_prefs_apply_file("after load");
	fflush(stderr);
	FullScreen* fs = &RFullPanelDial::loadgame;
	g_bobActiveFP->LaunchMap(fs, false);
	bob_start_state_line("loaded map");
	return 1;
}

static int g_bob_start_replay = 0;
extern "C" int bob_start_replay_active(void) { return g_bob_start_replay; }
static int bob_start_replay(void)
{
	const char* nm = getenv("BOB_REPLAY_FILE");
	if (!nm || !*nm) { fprintf(stderr, "[start] FAILED: BOB_START=replay needs BOB_REPLAY_FILE\n"); return 0; }
	const char* base = strrchr(nm, '/'); base = base ? base + 1 : nm;
	RFullPanelDial* fp = g_bobActiveFP;
	FullScreen* fs = &RFullPanelDial::replayload;
	fp->InitReplay(fs);
	char tmp[256]; snprintf(tmp, sizeof tmp, "%s", base);
	_Replay.LoadReplayData(tmp);
	if (!_Replay.ValidReplayFile()) { fprintf(stderr, "[start] FAILED: \"%s\" is not a valid replay in the VIDEOS folder\n", base); return 0; }
	fp->selectedfile = base;
	if (!fp->ReplayLoad(fs)) { fprintf(stderr, "[start] FAILED: ReplayLoad(\"%s\")\n", base); return 0; }
	g_bob_start_replay = 1;
	fprintf(stderr, "[start] replay: \"%s\" -> LaunchScreen(quickmissionflight) (the playback)\n", base);
	fflush(stderr);
	fp->LaunchScreen(&RFullPanelDial::quickmissionflight);
	return 1;
}

static int g_bob_replay_again = 0;
extern "C" int bob_start_replay_repeat(void)
{
	static int left = -1;
	if (left < 0) { const char* e = getenv("BOB_REPLAY_REPEAT"); left = (e && *e) ? atoi(e) : 0; }
	if (g_bob_replay_again) return 1;
	if (left <= 0) return 0;
	left--; g_bob_replay_again = 1;
	fprintf(stderr, "[start] replay: BOB_REPLAY_REPEAT -- the playback starts again (%d more after this)\n", left); fflush(stderr);
	return 1;
}

extern "C" void bob_flight_mode_label(char* out, int n)
{
	if (!out || n <= 0) return;
	if (RFullPanelDial::gamestate == RFullPanelDial::PILOT || RFullPanelDial::gamestate == RFullPanelDial::COMMANDER)
		snprintf(out, n, "Campaign %s", (const char*)(LPCTSTR)GetDateName((int)MMC.currdate, DATE_LONG));
	else if (RFullPanelDial::gamestate == RFullPanelDial::MATCH)
		snprintf(out, n, "Multiplayer");
	else
		snprintf(out, n, "Quick mission");
}

static int g_bob_start_fired = 0;
extern "C" void bob_request_quit(int code);
static int bob_title_exit_due(const FullScreen* fs)
{
	if (!g_bob_start_fired || fs != &RFullPanelDial::title || getenv("BOB_NO_TITLE_EXIT")) return 0;
	static int said = 0;
	if (!said) { said = 1; fprintf(stderr, "[start] back to the title page after BOB_START: the game exits (code 0), the launcher comes back\n"); fflush(stderr); }
	bob_request_quit(0);
	return 1;
}
static int bob_start_tick(void)
{
	static int state = -1;
	static int ticks = 0;
	{
		static int vr = -1, seen3d = 0;
		if (vr < 0) vr = getenv("BOB_DEBRIEF_VIEWREPLAY") && *getenv("BOB_DEBRIEF_VIEWREPLAY") != '0' ? 1 : 0;
		if (vr == 1) {
			if (Inst3d::InThe3D()) seen3d = 1;
			else if (seen3d && !_Replay.Playback) {
				vr = 2;
				FullScreen* fs = &RFullPanelDial::quickmissionflight;
				_Replay.MenuViewPlayback = false;
				if (g_bobActiveFP && g_bobActiveFP->ReplayView(fs)) {
					fprintf(stderr, "[start] BOB_DEBRIEF_VIEWREPLAY: the flight is over -> its replay (%s), as the debrief's View\n", _Replay.pfilename);
					fflush(stderr);
					g_bobActiveFP->LaunchScreen(&RFullPanelDial::quickmissionflight);
					return 1;
				}
				fprintf(stderr, "[start] BOB_DEBRIEF_VIEWREPLAY: no valid replay of the flight\n"); fflush(stderr);
			}
		}
	}
	if (g_bob_replay_again && !Inst3d::InThe3D()) {
		g_bob_replay_again = 0;
		if (!bob_start_replay()) { fprintf(stderr, "[start] exiting with status 3\n"); fflush(NULL); _exit(3); }
		return 1;
	}
	if (state == 0) return 0;
	if (state < 0) {
		state = g_bob_start_hold ? 1 : 0;
		if (!state) return 0;
	}
	static int delay = -1;
	if (delay < 0) { const char* d = getenv("BOB_START_DELAY"); delay = (d && *d) ? atoi(d) : 2; if (delay < 1) delay = 1; }
	if (++ticks < delay) return 1;
	state = 0;
	g_bob_start_fired = 1;
	const char* st = getenv("BOB_START");
	fprintf(stderr, "[start] BOB_START=%s at front-end tick %d (title screen held off the window: %ld presents)\n",
		st, ticks, g_bob_start_held_presents);
	fflush(stderr);
	int ok;
	if      (!strcasecmp(st, "quick"))    ok = bob_start_quick();
	else if (!strcasecmp(st, "campaign")) ok = bob_start_campaign();
	else if (!strcasecmp(st, "load"))     ok = bob_start_load();
	else if (!strcasecmp(st, "replay"))   ok = bob_start_replay();
	else { fprintf(stderr, "[start] FAILED: BOB_START='%s' (quick|campaign|load|replay)\n", st); ok = 0; }
	if (!ok) { fprintf(stderr, "[start] exiting with status 3\n"); fflush(NULL); _exit(3); }
	fprintf(stderr, "[start] done: map_active=%d in3d=%d; present released (%ld presents were held)\n",
		g_bob_map_active, (int)Inst3d::InThe3D(), g_bob_start_held_presents);
	fflush(stderr);
	g_bob_start_hold = 0;
	return 1;
}

#include "bob_screens.h"
#include "RCOMBOX.H"
#include "RAFCOMBT.H"
extern "C" RAFCombat* g_bob_scr_combat;
extern "C" void bob_request_quit(int code);

static int bob_scr_timeout_s(void)
{
	const char* t = getenv("BOB_SCREENS_TIMEOUT");
	return (t && *t) ? atoi(t) : 0;
}

static const char* bob_scr_side(void) { return RFullPanelDial::gameside == RFullPanelDial::SIDE_LW ? "lw" : "raf"; }

static std::string bob_scr_cs(const CString& c) { return std::string((const char*)(LPCTSTR)c); }

static int bob_scr_enddayreview_alive(void)
{
	return g_bobActiveFP && g_bobActiveFP->m_currentscreen == &RFullPanelDial::enddayreview
	    && RDialog::m_pView && RDialog::m_pView->m_currentpage == 1;
}

static void bob_scr_enddayreview_ok(const char*)
{
	if (!bob_scr_enddayreview_alive()) { fprintf(stderr, "[screens] enddayreview: reply ignored, the page was left\n"); fflush(stderr); return; }
	fprintf(stderr, "[screens] enddayreview: continue -> ReturnToMapAfterReview\n"); fflush(stderr);
	FullScreen* fs = NULL;
	g_bobActiveFP->ReturnToMapAfterReview(fs);
}

extern "C" void bob_scr_enddayreview_open(void)
{
	if (!bob_scr_wanted() || !g_bobActiveFP) return;
	if (Node_Data.review.latest == Node_Data.review.B[IntelBuffer::Bwrap]) return;
	if (Node_Data.review.messages[Node_Data.review.latest].title == IDS_PHRASE_TITLE_FIGHTERCOMMANDEXHAUSTED) return;
	std::string d = "{\"date\":";
	bob_scr_str(d, bob_scr_cs(GetDateName((int)MMC.currdate, DATE_LONG)).c_str());
	d += ",\"side\":\""; d += bob_scr_side(); d += "\",\"final\":false,\"selected\":0,\"messages\":[";
	int n = 0, msg = Node_Data.review.latest;
	while (n < 64 && msg != Node_Data.review.B[IntelBuffer::Bwrap]) {
		if (n) d += ',';
		d += "{\"date\":";
		bob_scr_str(d, bob_scr_cs(GetDateName(Node_Data.review.messages[msg].time * SECSPERDAY, DATE_LONG)).c_str());
		d += ",\"title\":";
		bob_scr_str(d, bob_scr_cs(Node_Data.review.MessageTitleToText(msg)).c_str());
		d += ",\"body\":";
		bob_scr_str(d, bob_scr_cs(Node_Data.review.MessageBodyToText(msg)).c_str());
		d += '}';
		n++; msg--; if (msg < 0) msg = 255;
	}
	d += "]}";
	if (n) bob_scr_open("enddayreview", d.c_str(), bob_scr_timeout_s(), "continue", bob_scr_enddayreview_ok, bob_scr_enddayreview_alive);
}

static int bob_scr_orders_alive(void)
{
	return RDialog::m_pView && RDialog::m_pView->m_currentpage == 0 && g_bob_map_active;
}

static void bob_scr_orders_ok(const char*)
{
	fprintf(stderr, "[screens] orders: continue -> the map (clock stays paused: the player starts it)\n"); fflush(stderr);
}

static int bob_scr_orders_json(std::string& d)
{
	bool lw = RFullPanelDial::gameside == RFullPanelDial::SIDE_LW;
	static const char* phases[4] = { "Convoys", "Radar", "Airfields", "Blitz" };
	int ph = (int)Miss_Man.currcampaignnum;
	char tm[16];
	snprintf(tm, sizeof tm, "%02d:%02d", (int)(MMC.currtime / 3600) % 24, (int)(MMC.currtime / 60) % 60);
	d = "{\"date\":";
	bob_scr_str(d, bob_scr_cs(GetDateName((int)MMC.currdate, DATE_LONG)).c_str());
	d += ",\"time\":\""; d += tm; d += "\",\"side\":\""; d += bob_scr_side(); d += "\",\"phase\":";
	bob_scr_str(d, (ph >= 0 && ph < 4) ? phases[ph] : "");
	d += ",\"pilot\":"; bob_scr_str(d, MMC.PlayerName);
	d += ",\"raids\":[";
	int n = 0;
	for (int p = 0; p < Profile::MAX_PACKS && n < 64; p++) {
		Profile& pk = Todays_Packages.pack[p];
		if (pk.packagestatus == Profile::PS_SPARE || pk.packagestatus == Profile::PS_COMPLETE) continue;
		bool lwpack = pk.attackmethod >= Profile::AM_LWPACKS;
		if (lwpack != lw) continue;
		if (!pk.raidnumentries || pk.squadlist <= 0) continue;
		int ac = 0;
		for (int i = 0; i < pk.squadlist; i++) ac += pk[i].numacleft;
		char id[24], tt[16];
		snprintf(id, sizeof id, Todays_Packages.RaidFormatString(p, 0), (int)pk.raidnumentries[0].raidnum);
		int t = pk.primarytargetETA / 60;
		snprintf(tt, sizeof tt, "%02d:%02d", (t / 60) % 24, t % 60);
		if (n) d += ',';
		d += "{\"id\":"; bob_scr_str(d, id);
		d += ",\"size\":"; d += std::to_string(ac);
		d += ",\"target\":"; bob_scr_str(d, bob_scr_cs(GetTargName(pk.packagetarget[0].currentid)).c_str());
		d += ",\"time\":\""; d += tt; d += "\",\"status\":";
		bob_scr_str(d, bob_scr_cs(RESLIST(PS_SPARE, pk.packagestatus)).c_str());
		d += '}';
		n++;
	}
	d += "],\"note\":";
	bob_scr_str(d, n ? "" : "No flights are planned for your side yet.");
	d += '}';
	return n;
}

static int g_scr_orders_armed = 0;
static unsigned long long g_scr_orders_t0 = 0, g_scr_orders_sent = 0;
static unsigned long long bob_scr_ms(void) { struct timespec ts; clock_gettime(CLOCK_MONOTONIC, &ts); return (unsigned long long)ts.tv_sec * 1000ULL + (unsigned long long)ts.tv_nsec / 1000000ULL; }

extern "C" void bob_scr_orders_arm(void)
{
	if (!bob_scr_wanted() || RFullPanelDial::gamestate != RFullPanelDial::PILOT) return;
	g_scr_orders_armed = 1; g_scr_orders_t0 = bob_scr_ms();
	fprintf(stderr, "[screens] orders: armed (waiting for the day's plan, at most 3 s)\n"); fflush(stderr);
}

static void bob_scr_orders_tick(void)
{
	if (!g_scr_orders_armed || !bob_scr_wanted() || !bob_scr_orders_alive()) return;
	std::string d;
	int n = bob_scr_orders_json(d);
	if (n == 0 && bob_scr_ms() - g_scr_orders_t0 < 3000) return;
	g_scr_orders_armed = 0;
	fprintf(stderr, "[screens] orders: %d raid(s) for %s (plan ready %llu ms after the map came up; its first paint was held)\n", n, RFullPanelDial::gameside == RFullPanelDial::SIDE_LW ? "the Luftwaffe" : "the RAF", bob_scr_ms() - g_scr_orders_t0); fflush(stderr);
	if (bob_scr_open("orders", d.c_str(), bob_scr_timeout_s(), "continue", bob_scr_orders_ok, bob_scr_orders_alive)) g_scr_orders_sent = bob_scr_ms();
}

static int bob_scr_hold_map_paint(void)
{
	static int first = 1;
	if (g_scr_orders_sent && !bob_scr_busy()) g_scr_orders_sent = 0;
	if (g_scr_orders_sent && bob_scr_ms() - g_scr_orders_sent > 5000) g_scr_orders_sent = 0;
	if (bob_scr_wanted() && (g_scr_orders_armed || g_scr_orders_sent)) return 1;
	if (first && bob_scr_wanted()) { first = 0; fprintf(stderr, "[screens] first map paint\n"); fflush(stderr); }
	return 0;
}

extern std::string bob_scr_raf_pilot_json();
extern std::string bob_scr_lw_pilot_json();
static int g_scr_pilot_open = 0, g_scr_pilot_type = 0, g_scr_pilot_rate = 0;

static int bob_scr_pilot_alive(void) { return RDialog::m_pView && RDialog::m_pView->m_currentpage == 0 && g_bob_map_active; }

static void bob_scr_pilot_restore(void)
{
	if (!g_scr_pilot_open) return;
	g_scr_pilot_open = 0;
	MMC.curracceltype = (decltype(MMC.curracceltype))g_scr_pilot_type;
	MMC.curraccelrate = g_scr_pilot_rate;
	fprintf(stderr, "[screens] directives (pilot): the clock is restored (type=%d rate=%d)\n", g_scr_pilot_type, g_scr_pilot_rate); fflush(stderr);
}

static void bob_scr_pilot_ok(const char*) { fprintf(stderr, "[screens] directives (pilot): ok -> the map\n"); fflush(stderr); bob_scr_pilot_restore(); }

static int g_scr_pilot_deferred = 0;
extern "C" void bob_scr_pilot_directives(int lw);

static void bob_scr_pilot_tick(void)
{
	if (g_scr_pilot_open && !bob_scr_busy()) bob_scr_pilot_restore();
	if (g_scr_pilot_deferred && !g_scr_orders_armed && !bob_scr_busy() && !g_scr_pilot_open) {
		int lw = g_scr_pilot_deferred - 1;
		g_scr_pilot_deferred = 0;
		if (bob_scr_pilot_alive()) { fprintf(stderr, "[screens] directives (pilot): the orders are answered; the plan follows\n"); fflush(stderr); bob_scr_pilot_directives(lw); }
	}
}

extern "C" void bob_scr_pilot_directives(int lw)
{
	if (!bob_scr_wanted() || RFullPanelDial::gamestate != RFullPanelDial::PILOT) return;
	if (g_scr_pilot_open) return;
	if (g_scr_orders_armed || bob_scr_busy()) {
		g_scr_pilot_deferred = 1 + lw;
		fprintf(stderr, "[screens] directives (pilot): another screen is up (the first day's orders, a debrief); the plan is shown after it\n"); fflush(stderr);
		return;
	}
	if (bob_scr_busy() || g_scr_pilot_open) return;
	{ static long shown_date = -1;
	  const char* each = getenv("BOB_PILOT_PLAN_EACH");
	  if (!(each && *each == '1')) {
		if (shown_date == (long)MMC.currdate) { fprintf(stderr, "[screens] directives (pilot): already shown today; the map goes on\n"); fflush(stderr); return; }
		shown_date = (long)MMC.currdate; } }
	std::string j = lw ? bob_scr_lw_pilot_json() : bob_scr_raf_pilot_json();
	if (bob_scr_open(lw ? "lwdirectives" : "rafdirectives", j.c_str(), bob_scr_timeout_s(), "ok", bob_scr_pilot_ok, bob_scr_pilot_alive)) {
		g_scr_pilot_open = 1; g_scr_pilot_type = (int)MMC.curracceltype; g_scr_pilot_rate = (int)MMC.curraccelrate;
		MMC.curracceltype = MMC.ACCEL_PAUSED; MMC.curraccelrate = MMC.accelrates[MMC.ACCEL_PAUSED];
		fprintf(stderr, "[screens] directives (pilot): read-only %s plan sent (%d bytes), the clock is paused (was type=%d rate=%d)\n", lw ? "Luftwaffe" : "RAF", (int)j.size(), g_scr_pilot_type, g_scr_pilot_rate); fflush(stderr);
	}
}

extern "C" int bob_scr_frag_alive(void) { return g_bobActiveFP && g_bobActiveFP->m_currentscreen == &RFullPanelDial::bobfrag; }
extern "C" int bob_scr_frag_menu(int idx)
{
	if (!bob_scr_frag_alive()) return 0;
	g_bobActiveFP->OnSelectRlistbox(idx, idx);
	return 1;
}
extern "C" int bob_mp_frag_press_fly(void)
{
	if (!g_bobActiveFP) return 0;
	FullScreen* cs = g_bobActiveFP->m_currentscreen;
	if (cs == &RFullPanelDial::commsfrag) { g_bobActiveFP->OnSelectRlistbox(1, 1); return 1; }
	if (cs == &RFullPanelDial::bobfrag) { g_bobActiveFP->OnSelectRlistbox(2, 2); return 1; }
	return 0;
}

extern "C" int bob_scr_last_combat_entry(int lw);
void bob_scr_logbook_json(std::string& d, int entry, int lw);
extern "C" int bob_debrief_analyse_enabled(void);
extern "C" int bob_live_replaylab_analyse(const char* acmi_path);
extern "C" const char* bob_acmi_kept_path(void);
static int bob_scr_analyse_ok(void) { return bob_debrief_analyse_enabled() && bob_acmi_kept_path()[0]; }
static const char* bob_scr_analyse_run(void)
{
	const char* rec = bob_acmi_kept_path();
	int ok = rec[0] && bob_live_replaylab_analyse(rec);
	fprintf(stderr, "[screens] analyse this fight: %s -> %s\n", rec[0] ? rec : "(no recording)", ok ? "the Replay Lab window" : "NOT opened"); fflush(stderr);
	return ok ? "The Replay Lab window shows this fight with its analysis."
	          : "The Replay Lab window could not be opened for this fight.";
}
static int (*g_scr_sub_alive)(void) = NULL;
static void (*g_scr_sub_back)(void) = NULL;
static int bob_scr_sub_alive(void) { return g_bob_scr_combat && g_scr_sub_alive && g_scr_sub_alive(); }
static void bob_scr_sub_close(void) { void (*b)(void) = g_scr_sub_back; g_scr_sub_back = NULL; fprintf(stderr, "[screens] debrief: its Report / Diary screen closed; the debrief again\n"); fflush(stderr); if (b) b(); }
static std::string bob_scr_report_flags(void)
{
	RAFCombat* c = g_bob_scr_combat;
	if (!c) return std::string();
	CREdit* e = c->BobReportBox();
	std::string f = ",\"diarytab\":true";
	if (e && e->GetEnabled()) f += ",\"report\":true";
	return f;
}
static std::string bob_scr_report_json(void)
{
	RAFCombat* c = g_bob_scr_combat;
	if (!c || !bob_scr_sub_alive()) return std::string();
	CREdit* e = c->BobReportBox();
	BobScrForm f;
	f.begin(bob_scr_side(), true, "", "General report",
	        "The report's own text. A or Enter starts typing (the keys, or Up and Down for the letter on a pad); A or Enter again keeps it.");
	f.section("Combat report");
	f.text("report", "General report", e ? bob_scr_cs(e->GetCaption()).c_str() : "", 400);
	return f.end();
}
static void bob_scr_report_event(void)
{
	RAFCombat* c = g_bob_scr_combat;
	if (!c || !bob_scr_sub_alive() || bob_scr_event_str("kind") != "set" || bob_scr_event_str("key") != "report") return;
	std::string v = bob_scr_event_str("value");
	if (CREdit* e = c->BobReportBox()) e->SetCaption(v.c_str());
	c->SaveText();
	fprintf(stderr, "[screens] report: the General Report -> RAFCombat::SaveText (%d chars)\n", (int)v.size()); fflush(stderr);
}
static int bob_scr_report_open(int (*alive)(void), void (*back)(void))
{
	g_scr_sub_alive = alive; g_scr_sub_back = back;
	std::string j = bob_scr_report_json();
	if (j.empty() || !bob_scr_open_live("textentry", j, bob_scr_sub_close, bob_scr_report_event, bob_scr_report_json, bob_scr_sub_alive)) { g_scr_sub_back = NULL; return 0; }
	fprintf(stderr, "[screens] report: the General Report form sent\n"); fflush(stderr);
	return 1;
}
extern std::string bob_scr_qdiary_json_raf(void);
extern std::string bob_scr_qdiary_json_lw(void);
static std::string bob_scr_qdiary_json(void)
{
	if (!bob_scr_sub_alive()) return std::string();
	return RFullPanelDial::gameside == RFullPanelDial::SIDE_LW ? bob_scr_qdiary_json_lw() : bob_scr_qdiary_json_raf();
}
static void bob_scr_qdiary_event(void) { }
static int bob_scr_qdiary_open(int (*alive)(void), void (*back)(void))
{
	g_scr_sub_alive = alive; g_scr_sub_back = back;
	std::string j = bob_scr_qdiary_json();
	if (j.empty() || !bob_scr_open_live("diary", j, bob_scr_sub_close, bob_scr_qdiary_event, bob_scr_qdiary_json, bob_scr_sub_alive)) { g_scr_sub_back = NULL; return 0; }
	fprintf(stderr, "[screens] diary: the flight's squadron diary sent (%d bytes)\n", (int)j.size()); fflush(stderr);
	return 1;
}
static int g_scr_cd_open = 0, g_scr_cd_type = 0, g_scr_cd_rate = 0;
static int g_scr_cd_inopen = 0;
static std::string bob_scr_cd_fields(int entry, int lw);
static std::string g_scr_cd_json;
static void bob_scr_cd_send(const char* note);
static int bob_scr_cd_alive(void) { return g_bob_scr_combat != NULL && RDialog::m_pView && RDialog::m_pView->m_currentpage == 0; }
static void bob_scr_cd_restore(void)
{
	if (!g_scr_cd_open) return;
	g_scr_cd_open = 0;
	MMC.curracceltype = (decltype(MMC.curracceltype))g_scr_cd_type;
	MMC.curraccelrate = g_scr_cd_rate;
	fprintf(stderr, "[screens] campdebrief: the clock is restored (type=%d rate=%d)\n", g_scr_cd_type, g_scr_cd_rate); fflush(stderr);
}
static void bob_scr_cd_back(void);
static void bob_scr_cd_ok(const char* action)
{
	if (action && !strcmp(action, "analyse")) {
		bob_scr_cd_send(bob_scr_analyse_run());
		return;
	}
	if (action && !strcmp(action, "report")) { if (!bob_scr_report_open(bob_scr_cd_alive, bob_scr_cd_back)) bob_scr_cd_send(""); return; }
	if (action && !strcmp(action, "diary")) { if (!bob_scr_qdiary_open(bob_scr_cd_alive, bob_scr_cd_back)) bob_scr_cd_send("No diary entry."); return; }
	fprintf(stderr, "[screens] campdebrief: map -> the combat report is closed\n"); fflush(stderr);
	if (g_bob_scr_combat) TitleBarPtr().CloseLoggedChild(TitleBar::COMBATREPORT);
	bob_scr_cd_restore();
}
extern "C" int bob_evt_fire(void*, const void*, int, int);
extern "C" void bob_map_click_item(int);
extern "C" int bob_map_fire_photo(void);
extern "C" void bob_scr_press_toolbar(int id)
{
	CRToolBar* tb = id >= 1800 ? (CRToolBar*)&MainToolBar() : (CRToolBar*)&MiscToolBar();
	bob_evt_fire((void*)tb, id >= 1800 ? (const void*)&typeid(CMainToolbar) : (const void*)&typeid(CMiscToolbar), id, 1);
}
static void bob_scr_map_test_press(const char* w)
{
	if (!strcmp(w, "squadlist")) { MainToolBar().OnClickedSquaronlist(); return; }
	if (!strncmp(w, "item:", 5)) { bob_map_click_item(atoi(w + 5)); return; }
	if (!strncmp(w, "photo:", 6)) { bob_map_click_item(atoi(w + 6)); return; }
	int id = atoi(w);
	if (id >= 1000) { bob_scr_press_toolbar(id); return; }
	MainToolBar().OnClickedBases();
}
static void bob_scr_map_test_tick(void)
{
	static int done = 0;
	static time_t t_open = 0;
	const char* w = getenv("BOB_SCREENS_MAP_TEST");
	if (!w) return;
	if (done == 1 && !strncmp(w, "photo:", 6)) {
		const char* ps = getenv("BOB_SCREENS_MAP_TEST_PHOTO_S");
		if (time(0) - t_open >= ((ps && *ps) ? atol(ps) : 3)) {
			done = 3; fprintf(stderr, "[screens] map test: the dossier's Photo button\n"); fflush(stderr);
			bob_map_fire_photo();
		}
		return;
	}
	if (done == 1) {
		const char* c = getenv("BOB_SCREENS_MAP_TEST_CLOSE");
		if (c && bob_scr_busy() && time(0) - t_open >= atol(c)) {
			done = 2; fprintf(stderr, "[screens] map test: pressing the toolbar button again\n"); fflush(stderr);
			bob_scr_map_test_press(w);
		}
		return;
	}
	if (done || (bob_scr_wanted() && (bob_scr_busy() || !bob_scr_listed("squadlist"))) || !g_bob_map_active || !RDialog::m_pView || RDialog::m_pView->m_currentpage != 0 || g_scr_orders_armed || MMC.currtime <= 0) return;
	done = 1; t_open = time(0);
	fprintf(stderr, "[screens] map test: pressing the toolbar button for %s\n", w); fflush(stderr);
	bob_scr_map_test_press(w);
}
extern "C" void bob_scr_campdebrief_open(void);
static int g_scr_cd_deferred = 0;
static void bob_scr_cd_back(void) { bob_scr_cd_send(""); }
static void bob_scr_cd_tick(void)
{
	if (g_scr_cd_open && !bob_scr_busy()) {
		fprintf(stderr, "[screens] campdebrief: the plain screen is gone; the game's own combat report %s\n", g_bob_scr_combat ? "stays over the map" : "is not open"); fflush(stderr);
		bob_scr_cd_restore();
	}
	if (g_scr_cd_deferred) {
		if (Inst3d::InThe3D()) { g_scr_cd_deferred = 0; fprintf(stderr, "[screens] campdebrief: a new flight started; the deferred debrief is dropped\n"); fflush(stderr); }
		else if (!bob_scr_busy() && g_bob_map_active && RDialog::m_pView && RDialog::m_pView->m_currentpage == 0) {
			fprintf(stderr, "[screens] campdebrief: the map is back; the deferred debrief follows\n"); fflush(stderr);
			bob_scr_campdebrief_open();
		}
	}
	static int done = 0;
	if (!done && getenv("BOB_SCREENS_CD_TEST") && bob_scr_wanted() && !bob_scr_busy() && bob_scr_cd_alive() == 0 && g_bob_map_active
	    && RDialog::m_pView && RDialog::m_pView->m_currentpage == 0 && !g_scr_orders_armed && MMC.currtime > 0) {
		done = 1; fprintf(stderr, "[screens] campdebrief: test request\n"); fflush(stderr);
		bob_scr_campdebrief_open();
	}
}

extern "C" void bob_scr_campdebrief_open(void)
{
	if (!bob_scr_wanted()) return;
	if (g_bob_scr_combat && !TitleBarPtr().LoggedChild(TitleBar::COMBATREPORT)) {
		fprintf(stderr, "[screens] campdebrief: the combat report pointer was stale (no such title bar dialog); cleared\n"); fflush(stderr);
		g_bob_scr_combat = NULL;
	}
	const char* why = NULL;
	if (!bob_scr_listed("campdebrief")) why = "the screens do not list it";
	else if (g_bob_scr_combat) why = "the game's own combat report is already open";
	else if (bob_scr_busy()) why = "another screen is open";
	else if (!(RDialog::m_pView && RDialog::m_pView->m_currentpage == 0)) why = "the map is not on show";
	if (why) {
		int defer = !strcmp(why, "another screen is open") || !strcmp(why, "the map is not on show");
		if (defer && !g_scr_cd_deferred) { fprintf(stderr, "[screens] campdebrief: not sent now (%s); it follows when the map is back\n", why); fflush(stderr); }
		else if (!defer) { fprintf(stderr, "[screens] campdebrief: not sent (%s)\n", why); fflush(stderr); }
		g_scr_cd_deferred = defer;
		return;
	}
	g_scr_cd_deferred = 0;
	int lw = RFullPanelDial::gameside == RFullPanelDial::SIDE_LW;
	int entry = bob_scr_last_combat_entry(lw);
	if (entry <= 0) { fprintf(stderr, "[screens] campdebrief: no combat report was filed for this flight\n"); fflush(stderr); return; }
	g_scr_cd_inopen = 1;
	TitleBarPtr().OpenCombatReport(entry, true);
	g_scr_cd_inopen = 0;
	std::string d = bob_scr_cd_fields(entry, lw);
	if (d.empty()) return;
	g_scr_cd_json = d;
	if (bob_scr_analyse_ok()) d += ",\"analyse\":true";
	d += "}";
	d.insert(d.size() - 1, bob_scr_report_flags());
	if (bob_scr_open("campdebrief", d.c_str(), bob_scr_timeout_s(), bob_scr_analyse_ok() ? "map,analyse,report,diary" : "map,report,diary", bob_scr_cd_ok, bob_scr_cd_alive)) {
		g_scr_cd_open = 1; g_scr_cd_type = (int)MMC.curracceltype; g_scr_cd_rate = (int)MMC.curraccelrate;
		MMC.curracceltype = MMC.ACCEL_PAUSED; MMC.curraccelrate = MMC.accelrates[MMC.ACCEL_PAUSED];
		fprintf(stderr, "[screens] campdebrief: entry %d sent (%d bytes), the clock is paused (was type=%d rate=%d)\n", entry, (int)d.size(), g_scr_cd_type, g_scr_cd_rate); fflush(stderr);
	} else {
		fprintf(stderr, "[screens] campdebrief: not taken; the game's own combat report stays\n"); fflush(stderr);
	}
}
static std::string bob_scr_cd_fields(int entry, int lw)
{
	RAFCombat* c = g_bob_scr_combat;
	if (!c) return std::string();
	std::string d = "{\"date\":"; bob_scr_str(d, bob_scr_cs(c->m_IDC_RSTATICCRDATE.GetString()).c_str());
	d += ",\"side\":\""; d += bob_scr_side(); d += "\",\"unit\":";
	bob_scr_str(d, bob_scr_cs(c->m_IDC_RSTATICFLIGHTSQUAD.GetString()).c_str());
	d += ",\"enemy\":{\"count\":";     bob_scr_str(d, bob_scr_cs(c->m_IDC_RSTATICENEMYAC.GetString()).c_str());
	d += ",\"type\":";                 bob_scr_str(d, bob_scr_cs(c->m_IDC_RSTATICTYPEENEMYAC.GetString()).c_str());
	d += ",\"formation\":";            bob_scr_str(d, bob_scr_cs(c->m_IDC_RSTATICENEMYCONC.GetString()).c_str());
	d += "},\"attack\":{\"time\":";    bob_scr_str(d, bob_scr_cs(c->m_IDC_RSTATICTIMEATTK.GetString()).c_str());
	d += ",\"place\":";                bob_scr_str(d, bob_scr_cs(c->m_IDC_RSTATICPLACEATTK.GetString()).c_str());
	d += ",\"height\":";               bob_scr_str(d, bob_scr_cs(c->m_IDC_RSTATICHTENEMY.GetString()).c_str());
	d += "},\"lost\":{\"aircraft\":";  bob_scr_str(d, bob_scr_cs(c->m_IDC_RSTATICOURAC.GetString()).c_str());
	d += ",\"pilots\":";               bob_scr_str(d, bob_scr_cs(c->m_IDC_RSTATICOURPERS.GetString()).c_str());
	d += "}"; bob_scr_logbook_json(d, entry, lw);
	return d;
}
static void bob_scr_cr_ok(const char* action)
{
	fprintf(stderr, "[screens] combat report (plain): %s -> the combat report is closed\n", action ? action : ""); fflush(stderr);
	if (g_bob_scr_combat) TitleBarPtr().CloseLoggedChild(TitleBar::COMBATREPORT);
}
extern "C" void bob_scr_combat_plain(int entry)
{
	if (g_scr_cd_inopen || !bob_scr_wanted() || !g_bob_scr_combat || !bob_scr_listed("campdebrief")) return;
	int lw = RFullPanelDial::gameside == RFullPanelDial::SIDE_LW;
	std::string d = bob_scr_cd_fields(entry, lw);
	if (d.empty()) return;
	d += "}";
	if (bob_scr_open_over("campdebrief", d.c_str(), 0, "map", bob_scr_cr_ok, bob_scr_cd_alive))
		fprintf(stderr, "[screens] combat report (plain): entry %d sent as campdebrief (%d bytes)\n", entry, (int)d.size());
	else
		fprintf(stderr, "[screens] combat report (plain): not taken; the game's own report shows\n");
	fflush(stderr);
}
extern "C" int bob_scr_is_lw(void) { return RFullPanelDial::gameside == RFullPanelDial::SIDE_LW; }
static void bob_scr_cd_send(const char* note)
{
	std::string d = g_scr_cd_json;
	if (bob_scr_analyse_ok()) d += ",\"analyse\":true";
	d += ",\"note\":"; bob_scr_str(d, note ? note : "");
	d += bob_scr_report_flags();
	d += "}";
	if (!bob_scr_open("campdebrief", d.c_str(), bob_scr_timeout_s(), bob_scr_analyse_ok() ? "map,analyse,report,diary" : "map,report,diary", bob_scr_cd_ok, bob_scr_cd_alive)) {
		fprintf(stderr, "[screens] campdebrief: the debrief again was not taken; the game's own combat report stays\n"); fflush(stderr);
	}
}

extern "C" int bob_acmi_save_as(const char* camname);
static std::string g_scr_debrief_json;
static int g_scr_debrief_after_replay = 0;
static int bob_scr_debrief_alive(void)
{
	if (!g_bobActiveFP) return 0;
	if (g_bobActiveFP->m_currentscreen == &RFullPanelDial::quickmissiondebrief) return 1;
	return g_scr_debrief_after_replay == 2 && g_bobActiveFP->m_currentscreen == &RFullPanelDial::replaysave;
}
static int bob_scr_debrief_replay_ok(void)
{
	return !RFullPanelDial::incomms && !_Replay.badrecord;
}
static int bob_scr_debrief_view_ok(void)
{
	return bob_scr_debrief_replay_ok();
}
static void bob_scr_debrief_send(const char* note);
static void bob_scr_debrief_back(void) { bob_scr_debrief_send(""); }
static void bob_scr_debrief_ok(const char* action)
{
	if (!bob_scr_debrief_alive()) { fprintf(stderr, "[screens] debrief: reply ignored, the page was left\n"); fflush(stderr); return; }
	if (!strcmp(action, "savereplay")) {
		char nm[64], cam[80], src[400], dst[400];
		time_t t = time(0); struct tm lt; localtime_r(&t, &lt);
		strftime(nm, sizeof nm, "Quick mission %Y-%m-%d %H-%M-%S", &lt);
		snprintf(cam, sizeof cam, "%s.cam", nm);
		strcpy(src, "replay.dat"); _Replay.GetReplayFilename(src);
		strcpy(dst, cam); _Replay.GetReplayFilename(dst);
		int ok = 0;
		if (bob_scr_debrief_replay_ok()) if (FILE* f = fopen(src, "rb")) { fclose(f); ok = CopyFile(src, dst, FALSE) ? 1 : 0; }
		if (ok) { Save_Data.lastreplayname = cam; bob_acmi_save_as(cam); }
		fprintf(stderr, "[screens] debrief: save replay %s -> %s: %s\n", src, dst, ok ? "saved" : "NOT saved"); fflush(stderr);
		char note[200];
		if (ok) snprintf(note, sizeof note, "Replay saved as \"%s\".", nm);
		else    snprintf(note, sizeof note, "The replay could not be saved: this flight has no replay.");
		bob_scr_debrief_send(note);
		return;
	}
	if (!strcmp(action, "analyse")) {
		bob_scr_debrief_send(bob_scr_analyse_run());
		return;
	}
	if (!strcmp(action, "report")) { if (!bob_scr_report_open(bob_scr_debrief_alive, bob_scr_debrief_back)) bob_scr_debrief_send(""); return; }
	if (!strcmp(action, "diary")) { if (!bob_scr_qdiary_open(bob_scr_debrief_alive, bob_scr_debrief_back)) bob_scr_debrief_send("This flight has no diary entry."); return; }
	if (!strcmp(action, "viewreplay")) {
		FullScreen* fs = &RFullPanelDial::quickmissionflight;
		_Replay.MenuViewPlayback = false;
		if (bob_scr_debrief_view_ok() && g_bobActiveFP->ReplayView(fs)) {
			g_scr_debrief_after_replay = 1;
			fprintf(stderr, "[screens] debrief: view replay -> playback (%s)\n", _Replay.pfilename); fflush(stderr);
			g_bobActiveFP->LaunchScreen(&RFullPanelDial::quickmissionflight);
		} else {
			fprintf(stderr, "[screens] debrief: view replay refused (no valid replay)\n"); fflush(stderr);
			bob_scr_debrief_send("The replay could not be played: this flight has no valid replay.");
		}
		return;
	}
	if (_DPlay.PlayerCreated && RFullPanelDial::incomms && !bob_mp_old_pages()) {
		fprintf(stderr, "[screens] debrief: ok -> the Ready Room (multiplayer: the next flight)\n"); fflush(stderr);
		g_bobActiveFP->OnSelectRlistbox(0, 0);
		return;
	}
	fprintf(stderr, "[screens] debrief: ok -> the game exits normally\n"); fflush(stderr);
	bob_request_quit(0);
}
static void bob_scr_debrief_send(const char* note)
{
	std::string d = g_scr_debrief_json;
	d += bob_scr_report_flags();
	d += ",\"replay\":"; d += bob_scr_debrief_replay_ok() ? "true" : "false";
	d += ",\"view\":"; d += bob_scr_debrief_view_ok() ? "true" : "false";
	const int an = bob_scr_analyse_ok();
	if (an) d += ",\"analyse\":true";
	d += ",\"note\":"; bob_scr_str(d, note ? note : "");
	d += "}";
	std::string acts = bob_scr_debrief_view_ok() ? "ok,viewreplay,savereplay" : "ok,savereplay";
	if (an) acts += ",analyse";
	acts += ",report,diary";
	bob_scr_open("debrief", d.c_str(), bob_scr_timeout_s(), acts.c_str(), bob_scr_debrief_ok, bob_scr_debrief_alive);
}
static void bob_scr_debrief_tick(void)
{
	if (g_scr_debrief_after_replay != 1 || !g_bobActiveFP || Inst3d::InThe3D() || bob_scr_busy()) return;
	if (g_bobActiveFP->m_currentscreen != &RFullPanelDial::replaysave) return;
	g_scr_debrief_after_replay = 2;
	fprintf(stderr, "[screens] debrief: the playback is over (the game's Replay page); the debrief again\n"); fflush(stderr);
	bob_scr_debrief_send("");
}

extern "C" void bob_scr_debrief_open(void)
{
	if (!bob_scr_wanted() || !g_bobActiveFP || bob_scr_busy() || !bob_scr_debrief_alive()) return;
	if (g_scr_debrief_after_replay == 1 && !g_scr_debrief_json.empty()) {
		g_scr_debrief_after_replay = 0;
		fprintf(stderr, "[screens] debrief: the playback is over (the game's debrief page); the debrief again\n"); fflush(stderr);
		bob_scr_debrief_send("");
		return;
	}
	if (!g_bob_scr_combat) return;
	RAFCombat* c = g_bob_scr_combat;
	std::string d = "{\"date\":\"\",\"side\":\""; d += bob_scr_side(); d += "\",\"unit\":";
	bob_scr_str(d, bob_scr_cs(c->m_IDC_RSTATICFLIGHTSQUAD.GetString()).c_str());
	d += ",\"enemy\":{\"count\":";     bob_scr_str(d, bob_scr_cs(c->m_IDC_RSTATICENEMYAC.GetString()).c_str());
	d += ",\"type\":";                 bob_scr_str(d, bob_scr_cs(c->m_IDC_RSTATICTYPEENEMYAC.GetString()).c_str());
	d += ",\"formation\":";            bob_scr_str(d, bob_scr_cs(c->m_IDC_RSTATICENEMYCONC.GetString()).c_str());
	d += "},\"attack\":{\"time\":";    bob_scr_str(d, bob_scr_cs(c->m_IDC_RSTATICTIMEATTK.GetString()).c_str());
	d += ",\"place\":";                bob_scr_str(d, bob_scr_cs(c->m_IDC_RSTATICPLACEATTK.GetString()).c_str());
	d += ",\"height\":";               bob_scr_str(d, bob_scr_cs(c->m_IDC_RSTATICHTENEMY.GetString()).c_str());
	d += "},\"lost\":{\"aircraft\":";  bob_scr_str(d, bob_scr_cs(c->m_IDC_RSTATICOURAC.GetString()).c_str());
	d += ",\"pilots\":";               bob_scr_str(d, bob_scr_cs(c->m_IDC_RSTATICOURPERS.GetString()).c_str());
	d += "}"; bob_scr_logbook_json(d, 0, RFullPanelDial::gameside == RFullPanelDial::SIDE_LW);
	g_scr_debrief_json = d;
	g_scr_debrief_after_replay = 0;
	bob_scr_debrief_send("");
}

extern "C" int bob_gdi_text(int x, int y, const char* str, int pixelH, unsigned color);
extern "C" int bob_gdi_text_width(const char* str, int pixelH);
extern "C" unsigned* bob_gdi_dc_bits(int* w, int* h);
extern "C" int bob_quit_requested(void);
static int g_scr_replay_page = 0;
static void bob_scr_replay_page_ok(const char* action)
{
	g_scr_replay_page = 0;
	if (!g_bobActiveFP || g_bobActiveFP->m_currentscreen != &RFullPanelDial::replaysave) return;
	if (!strcmp(action, "b0")) {
		char nm[64], cam[80], src[400], dst[400];
		time_t t = time(0); struct tm lt; localtime_r(&t, &lt);
		strftime(nm, sizeof nm, "Flight %Y-%m-%d %H-%M-%S", &lt);
		snprintf(cam, sizeof cam, "%s.cam", nm);
		strcpy(src, "replay.dat"); _Replay.GetReplayFilename(src);
		strcpy(dst, cam); _Replay.GetReplayFilename(dst);
		int ok = 0;
		if (!_Replay.badrecord) if (FILE* f = fopen(src, "rb")) { fclose(f); ok = CopyFile(src, dst, FALSE) ? 1 : 0; }
		if (ok) { Save_Data.lastreplayname = cam; bob_acmi_save_as(cam); }
		fprintf(stderr, "[screens] replay page: Save -> %s: %s\n", dst, ok ? "saved" : "NOT saved"); fflush(stderr);
		return;
	}
	int item = !strcmp(action, "b1") ? 2 : 0;
	fprintf(stderr, "[screens] replay page: %s -> the page's own item %d\n", item ? "View" : "Back", item); fflush(stderr);
	g_bobActiveFP->OnSelectRlistbox(item, item);
}
static int bob_scr_replay_page_alive(void) { return g_bobActiveFP && g_bobActiveFP->m_currentscreen == &RFullPanelDial::replaysave; }
extern "C" int bob_mp_old_pages(void);
std::string bob_mp_lobby_json(const char* title, const char* intro);
void bob_mp_page_button(const std::string& key);
extern int bob_mpcamp_guest_hostpack;
static FullScreen* g_mp_lobby_page = 0;
static std::string g_mp_lobby_title, g_mp_lobby_intro;
static int g_mp_lobby_reopen = 0;
extern "C" void bob_mp_leave_game(const char* why)
{
	fprintf(stderr, "[mp-seats] leave the game (%s): the session is closed, the game exits to the launcher\n", why); fflush(stderr);
	if (g_bobActiveFP && _DPlay.PlayerCreated) { FullScreen* fs = 0; g_bobActiveFP->CleanUpComms(fs); }
	bob_request_quit(0);
}
static bool bob_mp_rr_coop(FullScreen* c)
{
	return c == &RFullPanelDial::readyroomhostqmission || c == &RFullPanelDial::readyroomguestqmission
	    || c == &RFullPanelDial::readyroomhostqmissionred || c == &RFullPanelDial::readyroomguestqmissionred
	    || c == &RFullPanelDial::readyroomhostcampaign || c == &RFullPanelDial::readyroomguestcampaign
	    || c == &RFullPanelDial::readyroomhostcampaignred || c == &RFullPanelDial::readyroomguestcampaignred;
}
static int bob_mp_session_page(FullScreen* c, std::string& title, std::string& intro)
{
	const bool guest = getenv("BOB_MP_ROLE") && !strcmp(getenv("BOB_MP_ROLE"), "join");
	if (bob_mp_rr_coop(c)) {
		title = "Ready Room";
		if (_DPlay.GameType == DPlay::COMMSCAMPAIGN && !_DPlay.Host && bob_mpcamp_guest_hostpack < 0)
			intro = "The host is choosing today's flight on the campaign map. The seat list opens here as soon as the host has taken it.";
		else intro = "On the way to the seat list.";
		return 1;
	}
	if (c == &RFullPanelDial::selectservice || c == &RFullPanelDial::selectsession || c == &RFullPanelDial::multiplayer
	    || c == &RFullPanelDial::loadcommsgame) {
		title = "Multiplayer";
		intro = guest ? "Joining the host's game. If it takes long, the host's game may not be open yet: wait, or Leave the game."
		              : "Opening the game for the other players.";
		return 1;
	}
	if (_DPlay.PlayerCreated && (c == &RFullPanelDial::visitorsbook || c == &RFullPanelDial::radio || c == &RFullPanelDial::commsquick
	    || c == &RFullPanelDial::quickview || c == &RFullPanelDial::options3d || c == &RFullPanelDial::paintshop)) {
		title = "Ready Room"; intro = "On the way to the seat list.";
		return 1;
	}
	return 0;
}
extern "C" int bob_mp_on_commsfrag(void) { return g_bobActiveFP && g_bobActiveFP->m_currentscreen == &RFullPanelDial::commsfrag && !Inst3d::InThe3D(); }
static const char* bob_mp_page_name(FullScreen* c)
{
	struct { FullScreen* p; const char* n; } t[] = {
		{&RFullPanelDial::title, "title"}, {&RFullPanelDial::selectservice, "select service"}, {&RFullPanelDial::selectsession, "session list"},
		{&RFullPanelDial::multiplayer, "locker room"}, {&RFullPanelDial::visitorsbook, "visitors' book"}, {&RFullPanelDial::commsfrag, "frag (seat list)"},
		{&RFullPanelDial::radio, "radio"}, {&RFullPanelDial::commsquick, "comms quick mission"}, {&RFullPanelDial::quickview, "view mission"},
		{&RFullPanelDial::options3d, "options"}, {&RFullPanelDial::loadcommsgame, "load comms game"}, {&RFullPanelDial::quickmissionflight, "flight"},
		{&RFullPanelDial::quickmissiondebrief, "quick mission debrief"}, {&RFullPanelDial::quickmission, "quick mission"}, {&RFullPanelDial::replaysave, "replay"},
		{&RFullPanelDial::readyroomhostqmission, "Ready Room (host, quick)"}, {&RFullPanelDial::readyroomguestqmission, "Ready Room (guest, quick)"},
		{&RFullPanelDial::readyroomhostqmissionred, "Ready Room (host, quick, red)"}, {&RFullPanelDial::readyroomguestqmissionred, "Ready Room (guest, quick, red)"},
		{&RFullPanelDial::readyroomhostcampaign, "Ready Room (host, campaign)"}, {&RFullPanelDial::readyroomguestcampaign, "Ready Room (guest, campaign)"},
		{&RFullPanelDial::readyroomhostcampaignred, "Ready Room (host, campaign, red)"}, {&RFullPanelDial::readyroomguestcampaignred, "Ready Room (guest, campaign, red)"},
		{&RFullPanelDial::readyroomhostmatch, "Ready Room (host, match)"}, {&RFullPanelDial::readyroomguestmatch, "Ready Room (guest, match)"} };
	for (size_t i = 0; i < sizeof t / sizeof t[0]; i++) if (t[i].p == c) return t[i].n;
	return "another page";
}
extern "C" int bob_mp_lobby_alive(void) { return g_mp_lobby_page && g_bobActiveFP && g_bobActiveFP->m_currentscreen == g_mp_lobby_page && !Inst3d::InThe3D(); }
static std::string bob_mp_lobby_refresh(void) { return bob_mp_lobby_json(g_mp_lobby_title.c_str(), g_mp_lobby_intro.c_str()); }
static void bob_mp_lobby_close(void) { g_mp_lobby_reopen = 1; fprintf(stderr, "[mp-seats] the player closed the lobby screen: it opens again (Leave the game is the way out)\n"); fflush(stderr); }
static void bob_mp_lobby_event(void)
{
	std::string kind = bob_scr_event_str("kind"), key = bob_scr_event_str("key");
	fprintf(stderr, "[mp-seats] lobby event %s %s\n", kind.c_str(), key.c_str()); fflush(stderr);
	if (kind == "button") bob_mp_page_button(key);
}
static const char* bob_autoclick_env(void);
static char bob_walk_next(void)
{
	const char* p = bob_autoclick_env();
	for (int k = 0; k < g_bob_autoclick_seq && p; k++) { p = strchr(p, ','); if (p) p++; }
	return (p && *p) ? *p : 0;
}
static void bob_mp_page_guard(void)
{
	if (bob_mp_old_pages() || !bob_scr_wanted() || g_bob_mp_hold) return;
	if (!getenv("BOB_MP_ROLE") && !RFullPanelDial::incomms && !_DPlay.PlayerCreated) return;
	FullScreen* c = g_bobActiveFP->m_currentscreen;
	static FullScreen* logged = 0;
	if (c != logged) { logged = c; fprintf(stderr, "[mp-page] now: %s (plain screen up: %s)\n", bob_mp_page_name(c), bob_scr_busy() ? bob_scr_open_name() : "none"); fflush(stderr); }
	static int was_in_session = 0;
	if (_DPlay.PlayerCreated) was_in_session = 1;
	if (c == &RFullPanelDial::title && was_in_session && !_DPlay.PlayerCreated && !bob_scr_busy()) {
		static int said = 0;
		if (!said++) { fprintf(stderr, "[mp-seats] back on the title page after the session: the game exits, the launcher comes back\n"); fflush(stderr); }
		bob_request_quit(0);
		return;
	}
	std::string title, intro;
	static unsigned long t_deb = 0;
	if (c == &RFullPanelDial::quickmissiondebrief && _DPlay.PlayerCreated && RFullPanelDial::incomms) {
		const unsigned long n = timeGetTime();
		if (bob_scr_busy()) { t_deb = 0; return; }
		if (!t_deb) t_deb = n;
		if (n - t_deb >= 1500) {
			t_deb = 0;
			fprintf(stderr, "[mp-seats] the debrief page with no plain debrief: on to the Ready Room (the next flight)\n"); fflush(stderr);
			g_bobActiveFP->OnSelectRlistbox(0, 0);
		}
		return;
	}
	if (!bob_mp_session_page(c, title, intro)) { g_mp_lobby_page = 0; return; }
	static unsigned long t_frag = 0;
	const unsigned long now = timeGetTime();
	if (bob_mp_rr_coop(c) && _DPlay.PlayerCreated && bob_walk_next() != 'S' && now - t_frag >= 2000
	    && (_DPlay.GameType != DPlay::COMMSCAMPAIGN || _DPlay.Host || bob_mpcamp_guest_hostpack >= 0)) {
		t_frag = now;
		fprintf(stderr, "[mp-seats] Ready Room: on to the seat list (the page's Frag)\n"); fflush(stderr);
		g_mp_lobby_page = 0;
		g_bobActiveFP->OnSelectRlistbox(1, 0);
		return;
	}
	if (g_mp_lobby_page != c || g_mp_lobby_title != title || g_mp_lobby_intro != intro) {
		const bool was = g_mp_lobby_page == c;
		g_mp_lobby_page = c; g_mp_lobby_title = title; g_mp_lobby_intro = intro;
		if (!was) g_mp_lobby_reopen = 1;
	}
	static unsigned long t_open = 0; static int tries = 0;
	if (!bob_scr_busy() && (g_mp_lobby_reopen || !bob_scr_stacked("seats")) && now - t_open >= 2000 && tries < 20) {
		t_open = now;
		if (++tries == 20) { fprintf(stderr, "[mp-seats] the screens refused the lobby screen 20 times: the game's page stays\n"); fflush(stderr); }
		if (bob_scr_open_live("seats", bob_mp_lobby_refresh(), bob_mp_lobby_close, bob_mp_lobby_event, bob_mp_lobby_refresh, bob_mp_lobby_alive)) {
			g_mp_lobby_reopen = 0;
			fprintf(stderr, "[mp-seats] lobby screen over the game's page (%s): %s\n", title.c_str(), intro.c_str()); fflush(stderr);
		}
	}
}
struct BobPageName { FullScreen* p; const char* log; const char* title; };
static const BobPageName* bob_fp_page_entry(FullScreen* c)
{
	static const BobPageName t[] = {
		{&RFullPanelDial::quickmissionflight, "page quickmissionflight", "Flight"},
		{&RFullPanelDial::introsmack, "page introsmack", "Introduction"},
		{&RFullPanelDial::endwarreview, "page endwarreview", "End of the campaign"},
		{&RFullPanelDial::Blank, "page Blank", "Please wait"},
		{&RFullPanelDial::title, "page title", "Main menu"},
		{&RFullPanelDial::replayload, "page replayload", "Load a replay"},
		{&RFullPanelDial::replaysave, "page replaysave", "Replay"},
		{&RFullPanelDial::singleplayer, "page singleplayer", "Single player"},
		{&RFullPanelDial::gametype, "page gametype", "Game type"},
		{&RFullPanelDial::campaignselect, "page campaignselect", "Choose a campaign"},
		{&RFullPanelDial::campaignentername, "page campaignentername", "Campaign name"},
		{&RFullPanelDial::quickmission, "page quickmission", "Quick mission"},
		{&RFullPanelDial::bobfrag, "page bobfrag", "Briefing"},
		{&RFullPanelDial::quickmissiondebrief, "page quickmissiondebrief", "Debrief"},
		{&RFullPanelDial::quickmissiondebriefgrnd, "page quickmissiondebriefgrnd", "Debrief"},
		{&RFullPanelDial::options3d, "page options3d", "Options"},
		{&RFullPanelDial::gameoptions, "page gameoptions", "Game options"},
		{&RFullPanelDial::missionoptions, "page missionoptions", "Mission options"},
		{&RFullPanelDial::options3d2, "page options3d2", "Options"},
		{&RFullPanelDial::vieweroptions, "page vieweroptions", "View options"},
		{&RFullPanelDial::soundoptions, "page soundoptions", "Sound options"},
		{&RFullPanelDial::twodoptions, "page twodoptions", "Map options"},
		{&RFullPanelDial::controloptions, "page controloptions", "Control options"},
		{&RFullPanelDial::multiplayer, "page multiplayer", "Multiplayer"},
		{&RFullPanelDial::flightoptions, "page flightoptions", "Flight options"},
		{&RFullPanelDial::selectservice, "page selectservice", "Multiplayer connection"},
		{&RFullPanelDial::selectsession, "page selectsession", "Multiplayer games"},
		{&RFullPanelDial::visitorsbook, "page visitorsbook", "Visitors' book"},
		{&RFullPanelDial::commsfrag, "page commsfrag", "Seat list"},
		{&RFullPanelDial::radio, "page radio", "Radio messages"},
		{&RFullPanelDial::commsquick, "page commsquick", "Multiplayer quick mission"},
		{&RFullPanelDial::campover, "page campover", "Campaign over"},
		{&RFullPanelDial::enddayreview, "page enddayreview", "End of the day"},
		{&RFullPanelDial::lastdayreview, "page lastdayreview", "End of the last day"},
		{&RFullPanelDial::credits, "page credits", "Credits"},
		{&RFullPanelDial::mapspecials, "page mapspecials", "Map"},
		{&RFullPanelDial::deadpilot, "page deadpilot", "Pilot lost"},
		{&RFullPanelDial::specialdebrief, "page specialdebrief", "Debrief"},
		{&RFullPanelDial::paintshop, "page paintshop", "Paint shop"},
		{&RFullPanelDial::readyroomhostmatch, "page readyroomhostmatch", "Ready Room"},
		{&RFullPanelDial::readyroomguestmatch, "page readyroomguestmatch", "Ready Room"},
		{&RFullPanelDial::readyroomhostmatchred, "page readyroomhostmatchred", "Ready Room"},
		{&RFullPanelDial::readyroomguestmatchred, "page readyroomguestmatchred", "Ready Room"},
		{&RFullPanelDial::readyroomhostqmission, "page readyroomhostqmission", "Ready Room"},
		{&RFullPanelDial::readyroomguestqmission, "page readyroomguestqmission", "Ready Room"},
		{&RFullPanelDial::readyroomhostcampaign, "page readyroomhostcampaign", "Ready Room"},
		{&RFullPanelDial::readyroomguestcampaign, "page readyroomguestcampaign", "Ready Room"},
		{&RFullPanelDial::readyroomhostqmissionred, "page readyroomhostqmissionred", "Ready Room"},
		{&RFullPanelDial::readyroomguestqmissionred, "page readyroomguestqmissionred", "Ready Room"},
		{&RFullPanelDial::readyroomhostcampaignred, "page readyroomhostcampaignred", "Ready Room"},
		{&RFullPanelDial::readyroomguestcampaignred, "page readyroomguestcampaignred", "Ready Room"},
		{&RFullPanelDial::quickview, "page quickview", "Mission"},
		{&RFullPanelDial::loadgame, "page loadgame", "Load a game"},
		{&RFullPanelDial::loadcommsgame, "page loadcommsgame", "Load a multiplayer game"} };
	for (size_t i = 0; i < sizeof t / sizeof t[0]; i++) if (t[i].p == c) return &t[i];
	return 0;
}
extern "C" const char* bob_fp_page_name(void)
{
	if (!g_bobActiveFP || !g_bobActiveFP->m_currentscreen) return "a game page (no page yet)";
	const BobPageName* e = bob_fp_page_entry(g_bobActiveFP->m_currentscreen);
	return e ? e->log : "a game page (not named)";
}
extern "C" int bob_scr_open_id(void);
extern "C" void bob_scr_maptools_test_tick(void);
extern "C" void bob_scr_yields_now(void);
static FullScreen* g_gen_page = 0;
static int g_gen_id = 0, g_gen_n = 0;
static int bob_gen_alive(void) { return g_bobActiveFP && g_bobActiveFP->m_currentscreen == g_gen_page && !Inst3d::InThe3D(); }
static void bob_gen_ok(const char* action)
{
	FullScreen* c = g_gen_page; g_gen_page = 0; g_gen_id = 0;
	if (!g_bobActiveFP || g_bobActiveFP->m_currentscreen != c) return;
	if (action[0] == 'b' && action[1] >= '0' && action[1] <= '9' && !action[2]) {
		const int k = action[1] - '0';
		if (g_gen_n == 0) { fprintf(stderr, "[screens] plain page %s: Leave the game\n", bob_fp_page_name()); fflush(stderr); bob_request_quit(0); return; }
		if (k < g_gen_n) {
			fprintf(stderr, "[screens] plain page %s: item %d -> the page's own item\n", bob_fp_page_name(), k); fflush(stderr);
			g_bobActiveFP->OnSelectRlistbox(k, k);
		}
		return;
	}
	fprintf(stderr, "[screens] plain page %s: %s (the question comes again)\n", bob_fp_page_name(), action); fflush(stderr);
}
#include <map>
#include <algorithm>
#include <typeinfo>
extern "C" int bob_ole_enum(CWnd* dialog, CWnd** wraps, int* ids, const char** kinds, int* shown, int* rx, int* ry, int* rw, int* rh, int maxn);
extern "C" int bob_combo_items(CWnd* wrapper, char* buf, int n);
extern "C" int bob_spin_items(CWnd* wrapper, char* buf, int n);
extern "C" int bob_list_cols(CWnd* wrapper);
extern "C" int bob_list_rows(CWnd* wrapper, int col);
extern "C" int bob_list_cell(CWnd* wrapper, int row, int col, char* buf, int n);
extern "C" int bob_button_text(CWnd* wrapper, char* buf, int n);
struct BobPfCtl { CWnd* dlg; CWnd* w; int id, panel; std::string kind; int x, y, wd, ht; std::string label; bool used; };
static std::string bob_pf_u(const std::string& s)
{
	std::string o;
	for (size_t i = 0; i < s.size(); i++) { unsigned char c = (unsigned char)s[i]; if (c < 0x80) o += (char)c; else { o += (char)(0xC0 | (c >> 6)); o += (char)(0x80 | (c & 0x3F)); } }
	return o;
}
static std::string bob_pf_trim(std::string s)
{
	while (!s.empty() && (s[s.size() - 1] == ' ' || s[s.size() - 1] == ':' || s[s.size() - 1] == '\r' || s[s.size() - 1] == '\n')) s.erase(s.size() - 1);
	while (!s.empty() && (s[0] == ' ' || s[0] == '\r' || s[0] == '\n')) s.erase(0, 1);
	for (size_t i = 0; i < s.size(); i++) if (s[i] == '\r' || s[i] == '\n') s[i] = ' ';
	return s;
}
static std::vector<std::string> bob_pf_items(CWnd* w, bool spin)
{
	std::vector<std::string> v;
	static char buf[16384];
	int n = spin ? bob_spin_items(w, buf, sizeof buf) : bob_combo_items(w, buf, sizeof buf);
	if (n <= 0) return v;
	std::string all = buf; size_t at = 0;
	for (int i = 0; i < n; i++) { size_t e = all.find('\n', at); v.push_back(bob_pf_u(all.substr(at, e == std::string::npos ? std::string::npos : e - at))); if (e == std::string::npos) break; at = e + 1; }
	return v;
}
static std::string bob_pf_cell(CWnd* w, int r, int c) { char b[512]; b[0] = 0; bob_list_cell(w, r, c, b, sizeof b); return bob_pf_trim(bob_pf_u(b)); }
static int bob_pf_rows(CWnd* w) { int n = 0, c = bob_list_cols(w); for (int k = 0; k < c; k++) { int r = bob_list_rows(w, k); if (r > n) n = r; } return n; }
static void bob_pf_walk(RDialog* n, int panel, int depth, std::vector<BobPfCtl>& out)
{
	for (; n && depth < 5; n = n->sibling) {
		CWnd* wr[96]; int id[96], sh[96], x[96], y[96], ww[96], hh[96]; const char* k[96];
		int m = bob_ole_enum((CWnd*)n, wr, id, k, sh, x, y, ww, hh, 96);
		for (int i = 0; i < m; i++) {
			if (!sh[i]) continue;
			BobPfCtl c = { (CWnd*)n, wr[i], id[i], panel, k[i], x[i], y[i], ww[i], hh[i], std::string(), false };
			out.push_back(c);
		}
		bob_pf_walk(n->fchild, panel, depth + 1, out);
		if (depth == 0) break;
	}
}
static bool bob_pf_editable(const BobPfCtl& c)
{
	return c.kind == "CRComboCtrl" || c.kind == "CRSpinButCtrl" || c.kind == "CRListBoxCtrl";
}
static const char* bob_pf_known_label(int id);
static std::vector<BobPfCtl> bob_pf_collect(void)
{
	std::vector<BobPfCtl> v;
	if (!g_bobActiveFP) return v;
	for (int d = 0; d < 3; d++) if (g_bobActiveFP->pdial[d]) bob_pf_walk(g_bobActiveFP->pdial[d], d, 0, v);
	std::sort(v.begin(), v.end(), [](const BobPfCtl& a, const BobPfCtl& b) {
		if (a.panel != b.panel) return a.panel < b.panel;
		if (a.y != b.y) return a.y < b.y;
		if (a.x != b.x) return a.x < b.x;
		return a.id < b.id; });
	for (size_t i = 0; i < v.size(); i++) {
		if (!bob_pf_editable(v[i])) continue;
		if (const char* k = bob_pf_known_label(v[i].id)) if (v[i].id >= 1780 && v[i].id != 1473) { v[i].label = k; continue; }
		int best = -1, bestScore = 1 << 30;
		for (size_t j = 0; j < v.size(); j++) {
			if (v[j].kind != "CRStaticCtrl" || v[j].used || v[j].panel != v[i].panel || v[j].dlg != v[i].dlg) continue;
			const BobPfCtl& s = v[j];
			const int cy = v[i].y + v[i].ht / 2, sy = s.y + s.ht / 2;
			int score = -1;
			if (abs(cy - sy) <= (v[i].ht > s.ht ? v[i].ht : s.ht) && s.x < v[i].x) score = (v[i].x - (s.x + s.wd)) + 4 * abs(cy - sy);
			else if (s.y + s.ht <= v[i].y + 2 && v[i].y - (s.y + s.ht) < 24 && s.x < v[i].x + v[i].wd && s.x + s.wd > v[i].x) score = 1000 + v[i].y - (s.y + s.ht);
			if (score >= 0 && score < bestScore) { bestScore = score; best = (int)j; }
		}
		if (best >= 0) {
			std::string t = bob_pf_trim(bob_pf_u(std::string((LPCTSTR)((CRStatic*)v[best].w)->GetString())));
			if (!t.empty()) { v[i].label = t; v[best].used = true; }
		}
		if (v[i].label.empty()) if (const char* k = bob_pf_known_label(v[i].id)) v[i].label = k;
	}
	return v;
}
static const char* bob_pf_known_label(int id)
{
	static const struct { int id; const char* label; } t[] = {
		{1473, "Map screen size"}, {1472, "Colour depth"}, {1474, "Picture pages size"}, {1475, "Map event pages size"}, {1477, "Options pages size"},
		{1074, "Instruments on the head-up display"},
		{2146, "Input device to set up"},
		{2148, "Stick: device"}, {1968, "Stick: dead zone"}, {1972, "Stick: mode"},
		{2152, "Rudder: device"}, {1974, "Rudder: dead zone"}, {1978, "Rudder: mode"},
		{2150, "Throttle: device"}, {1982, "Throttle: dead zone"},
		{2159, "Second throttle: device"}, {1986, "Second throttle: dead zone"},
		{2158, "Propeller pitch: device"}, {1991, "Propeller pitch: dead zone"},
		{2160, "Second propeller pitch: device"}, {1995, "Second propeller pitch: dead zone"},
		{2154, "View pan: device"}, {1998, "View pan: dead zone"}, {2000, "View pan: mode"},
		{1850, "View pitch: device"},
		{1786, "View zoom: device"}, {2003, "View zoom: dead zone"}, {2005, "View zoom: mode"},
		{1793, "Cockpit and menus: device"}, {2009, "Cockpit and menus: mode"},
		{1791, "Gunner: device"}, {2011, "Gunner: dead zone"}, {2013, "Gunner: mode"},
		{1788, "Mouse"},
		{2007, "Force feedback: aerodynamic"}, {1953, "Force feedback: gun fire"}, {2015, "Force feedback: buffet"}, {1962, "Force feedback: airframe"},
	};
	for (size_t i = 0; i < sizeof t / sizeof t[0]; i++) if (t[i].id == id) return t[i].label;
	return 0;
}
static std::string bob_pf_key(const BobPfCtl& c) { return "c" + std::to_string(c.id) + "_" + std::to_string(c.panel); }
static FullScreen* g_pf_page = 0;
static int g_pf_nitems = 0;
static std::map<std::string, int> g_pf_listsel;
static std::vector<std::pair<std::string, std::string> > bob_pf_buttons(FullScreen* c, int& nitems, std::vector<BobPfCtl>* ctls)
{
	std::vector<std::pair<std::string, std::string> > b;
	nitems = 0;
	for (int n = 0; n < 10 && (c->textlists[n].text || c->textlists[n].nextscreen || c->textlists[n].onselect); n++) {
		nitems = n + 1;
		CString l; if (c->textlists[n].text) l.LoadString(c->textlists[n].text);
		std::string lab = bob_pf_trim(bob_pf_u((LPCTSTR)l));
		if (!strcasecmp(lab.c_str(), "Website") || !strcasecmp(lab.c_str(), "Credits")) continue;
		if (lab.empty()) {
			if (c->textlists[n].nextscreen == &RFullPanelDial::title) lab = "Back";
			else if (c == &RFullPanelDial::singleplayer && n == 0) lab = "RAF";
			else if (c == &RFullPanelDial::singleplayer && n == 1) lab = "Luftwaffe";
			else continue;
		}
		b.push_back(std::make_pair(std::string("b") + (char)('0' + n), lab));
	}
	if (ctls) for (size_t i = 0; i < ctls->size() && nitems + (int)b.size() < 10; i++) {
		BobPfCtl& k = (*ctls)[i];
		if (k.kind != "CRButtonCtrl" || !k.id) continue;
		char t[256]; if (bob_button_text(k.w, t, sizeof t) <= 0) continue;
		std::string lab = bob_pf_trim(bob_pf_u(t));
		if (lab.empty()) continue;
		bool dup = false;
		for (size_t q = 0; q < b.size(); q++) if (!strcasecmp(b[q].second.c_str(), lab.c_str())) dup = true;
		for (size_t q = 0; q < ctls->size() && !dup; q++) if ((*ctls)[q].kind == "CRStaticCtrl"
		    && !strcasecmp(bob_pf_trim(bob_pf_u(std::string((LPCTSTR)((CRStatic*)(*ctls)[q].w)->GetString()))).c_str(), lab.c_str())) dup = true;
		if (dup) continue;
		int key = nitems; for (size_t q = 0; q < b.size(); q++) { int kk = b[q].first[1] - '0'; if (kk >= key) key = kk + 1; }
		if (key > 9) break;
		b.push_back(std::make_pair(std::string("b") + (char)('0' + key), lab));
		k.label = std::string("b") + (char)('0' + key);
	}
	return b;
}
static std::string bob_pf_json(void)
{
	if (!g_bobActiveFP || g_bobActiveFP->m_currentscreen != g_pf_page || !g_pf_page) return std::string();
	std::vector<BobPfCtl> v = bob_pf_collect();
	const BobPageName* e = bob_fp_page_entry(g_pf_page);
	BobScrForm f;
	f.begin(bob_scr_side(), true, "", e ? e->title : "Combat Flight Sim 1940",
	        "The page's own settings: a change counts at once, as on the page. The buttons are the page's own.");
	f.section("Settings");
	int rows = 0;
	for (size_t i = 0; i < v.size() && rows < 64; i++) {
		BobPfCtl& c = v[i];
		const std::string key = bob_pf_key(c);
		std::string lab = c.label.empty() ? std::string("Setting ") + std::to_string(rows + 1) : c.label;
		if (c.kind == "CRComboCtrl" || c.kind == "CRSpinButCtrl") {
			const bool spin = c.kind == "CRSpinButCtrl";
			std::vector<std::string> o = bob_pf_items(c.w, spin);
			if (o.empty()) continue;
			long cur = spin ? ((CRSpinBut*)c.w)->GetIndex() : ((CRCombo*)c.w)->GetIndex();
			if (cur < 0 || cur >= (long)o.size()) cur = 0;
			if (o.size() < 2 || o.size() > 64) { f.info(lab.c_str(), o[cur].c_str()); rows++; continue; }
			std::vector<const char*> p; for (size_t q = 0; q < o.size(); q++) p.push_back(o[q].c_str());
			f.choice(key.c_str(), lab.c_str(), cur, &p[0], (int)p.size());
			rows++;
		} else if (c.kind == "CRListBoxCtrl") {
			const int nr = bob_pf_rows(c.w), nc = bob_list_cols(c.w);
			std::vector<std::string> o;
			if (nr <= 1 && nc > 1) for (int q = 0; q < nc && q < 64; q++) o.push_back(bob_pf_cell(c.w, 0, q));
			else for (int r = 1; r < nr && r <= 64; r++) o.push_back(bob_pf_cell(c.w, r, 0));
			if (c.label.empty()) lab = (nr <= 1 && nc > 1) ? (g_pf_page == &RFullPanelDial::campaignselect ? "Campaign" : "Choose") : bob_pf_cell(c.w, 0, 0);
			if (o.empty()) { f.info(lab.empty() ? "List" : lab.c_str(), "(empty)"); rows++; continue; }
			if (lab.empty()) lab = "Choose";
			int sel = g_pf_listsel.count(key) ? g_pf_listsel[key] : 0;
			if (sel < 0 || sel >= (int)o.size()) sel = 0;
			if (o.size() < 2) { f.info(lab.c_str(), o[0].c_str()); rows++; continue; }
			std::vector<const char*> p; for (size_t q = 0; q < o.size(); q++) p.push_back(o[q].c_str());
			f.choice(key.c_str(), lab.c_str(), sel, &p[0], (int)p.size(), "Choosing a row is the page's own click on it.");
			rows++;
		} else if ((c.kind == "CRStaticCtrl" && !c.used) || c.kind == "CREditCtrl") {
			std::string t = c.kind == "CRStaticCtrl" ? bob_pf_trim(bob_pf_u(std::string((LPCTSTR)((CRStatic*)c.w)->GetString()))) : std::string();
			if (t.empty() || t.size() > 200) continue;
			f.info(t.c_str(), ""); rows++;
		}
	}
	if (!rows) f.info("This page has nothing to set.", "");
	std::string j = f.end();
	std::vector<std::pair<std::string, std::string> > b = bob_pf_buttons(g_pf_page, g_pf_nitems, &v);
	if (b.empty()) b.push_back(std::make_pair(std::string("b0"), std::string("Leave the game")));
	std::string x = ",\"buttons\":[";
	for (size_t q = 0; q < b.size(); q++) { if (q) x += ','; x += "{\"key\":\"" + b[q].first + "\",\"label\":"; bob_scr_str(x, b[q].second.c_str()); x += '}'; }
	x += ']';
	if (!j.empty() && j[j.size() - 1] == '}') j.insert(j.size() - 1, x);
	return j;
}
static int bob_pf_alive(void) { return g_bobActiveFP && g_pf_page && g_bobActiveFP->m_currentscreen == g_pf_page && !Inst3d::InThe3D(); }
static void bob_pf_close(void) { fprintf(stderr, "[screens] pageform %s: Esc (the form comes again)\n", bob_fp_page_name()); fflush(stderr); }
static void bob_pf_event(void)
{
	if (!bob_pf_alive()) return;
	std::string kind = bob_scr_event_str("kind"), key = bob_scr_event_str("key");
	if (kind == "button" && key.size() == 2 && key[0] == 'b' && key[1] >= '0' && key[1] <= '9') {
		const int k = key[1] - '0';
		std::vector<BobPfCtl> v = bob_pf_collect();
		int nitems = 0;
		std::vector<std::pair<std::string, std::string> > b = bob_pf_buttons(g_pf_page, nitems, &v);
		if (b.empty() && k == 0) { fprintf(stderr, "[screens] pageform %s: Leave the game\n", bob_fp_page_name()); fflush(stderr); bob_request_quit(0); return; }
		if (k < nitems) {
			fprintf(stderr, "[screens] pageform %s: item %d -> the page's own item\n", bob_fp_page_name(), k); fflush(stderr);
			g_bobActiveFP->OnSelectRlistbox(k, k);
			return;
		}
		for (size_t i = 0; i < v.size(); i++) if (v[i].kind == "CRButtonCtrl" && v[i].label == key) {
			fprintf(stderr, "[screens] pageform %s: %s -> the panel button %d's own Clicked\n", bob_fp_page_name(), key.c_str(), v[i].id); fflush(stderr);
			bob_evtA0 = 0; bob_evtA1 = 0; bob_evtP = 0;
			bob_evt_fire((void*)v[i].dlg, &typeid(*v[i].dlg), v[i].id, 1);
			return;
		}
		fprintf(stderr, "[screens] pageform %s: button %s not on the page; ignored\n", bob_fp_page_name(), key.c_str()); fflush(stderr);
		return;
	}
	if (kind != "set") { fprintf(stderr, "[screens] pageform: event %s ignored\n", kind.c_str()); fflush(stderr); return; }
	long val = bob_scr_event_int("value", -1);
	std::vector<BobPfCtl> v = bob_pf_collect();
	for (size_t i = 0; i < v.size(); i++) {
		BobPfCtl& c = v[i];
		if (bob_pf_key(c) != key) continue;
		if (val < 0) break;
		static std::string cap;
		if (c.kind == "CRComboCtrl" || c.kind == "CRSpinButCtrl") {
			const bool spin = c.kind == "CRSpinButCtrl";
			std::vector<std::string> o = bob_pf_items(c.w, spin);
			if (val >= (long)o.size()) break;
			if (spin) ((CRSpinBut*)c.w)->SetIndex(val); else ((CRCombo*)c.w)->SetIndex(val);
			std::vector<std::string> raw; { static char buf[16384]; int n = spin ? bob_spin_items(c.w, buf, sizeof buf) : bob_combo_items(c.w, buf, sizeof buf); std::string all = n > 0 ? buf : ""; size_t at = 0; for (int q = 0; q < n; q++) { size_t e2 = all.find('\n', at); raw.push_back(all.substr(at, e2 == std::string::npos ? std::string::npos : e2 - at)); if (e2 == std::string::npos) break; at = e2 + 1; } }
			cap = val < (long)raw.size() ? raw[val] : std::string();
			bob_evtA0 = val; bob_evtA1 = 0; bob_evtP = (void*)cap.c_str();
			const int fired = bob_evt_fire((void*)c.dlg, &typeid(*c.dlg), c.id, 1);
			if (spin) { bob_evtA0 = 0; bob_evtP = 0; bob_evt_fire((void*)c.dlg, &typeid(*c.dlg), c.id, 2); }
			bob_evtP = 0;
			fprintf(stderr, "[screens] pageform %s: set %s (%s) = %ld \"%s\" -> %s\n", bob_fp_page_name(), key.c_str(), c.label.c_str(), val, bob_pf_u(cap).c_str(),
			        fired ? "its own TextChanged" : "the control (the page reads it when it is left)"); fflush(stderr);
		} else if (c.kind == "CRListBoxCtrl") {
			const int nr = bob_pf_rows(c.w), nc = bob_list_cols(c.w);
			int row, col;
			if (nr <= 1 && nc > 1) { row = 0; col = (int)val; } else { row = (int)val + 1; col = 0; }
			bob_evtA0 = row; bob_evtA1 = col; bob_evtP = 0;
			const int fired = bob_evt_fire((void*)c.dlg, &typeid(*c.dlg), c.id, 1);
			g_pf_listsel[key] = (int)val;
			fprintf(stderr, "[screens] pageform %s: set %s = row %d column %d -> %s\n", bob_fp_page_name(), key.c_str(), row, col, fired ? "its own Select" : "no handler"); fflush(stderr);
		}
		return;
	}
	fprintf(stderr, "[screens] pageform: set %s not on the page; ignored\n", key.c_str()); fflush(stderr);
}
static int bob_pf_wanted(FullScreen* c)
{
	if (getenv("BOB_NO_PAGEFORM") || !bob_scr_listed("pageform") || !g_bobActiveFP || g_bobActiveFP->m_currentscreen != c) return 0;
	if (c == &RFullPanelDial::singleplayer) return 1;
	std::vector<BobPfCtl> v = bob_pf_collect();
	for (size_t i = 0; i < v.size(); i++) if (bob_pf_editable(v[i])) return 1;
	return 0;
}
static std::string bob_pf_summary(const std::string& j)
{
	std::string out; size_t at = 0;
	while ((at = j.find("\"key\":\"", at)) != std::string::npos) {
		at += 7; size_t e = j.find('"', at); if (e == std::string::npos) break;
		std::string k = j.substr(at, e - at), lab;
		size_t l = j.find("\"label\":\"", e);
		if (l != std::string::npos && l < e + 40) { l += 9; size_t le = j.find('"', l); if (le != std::string::npos) lab = j.substr(l, le - l); }
		out += " " + k + "=" + lab;
		at = e;
	}
	return out;
}
static void bob_gen_page_tick(void)
{
	static FullScreen* seen = 0; static unsigned long since = 0;
	FullScreen* c = g_bobActiveFP->m_currentscreen;
	const unsigned long now = timeGetTime();
	const int mine = g_gen_id && bob_scr_open_id() == g_gen_id;
	if (!mine) g_gen_id = 0;
	if (c != seen || bob_scr_busy() || mine || !c) { seen = c; since = now; return; }
	if (now - since < 2000 || bob_quit_requested()) return;
	since = now;
	const BobPageName* e = bob_fp_page_entry(c);
	if (bob_pf_wanted(c)) {
		g_pf_page = c;
		if (c != g_gen_page) g_pf_listsel.clear();
		g_gen_page = c;
		std::string pj = bob_pf_json();
		if (!pj.empty() && bob_scr_open_live("pageform", pj, bob_pf_close, bob_pf_event, bob_pf_json, bob_pf_alive)) {
			bob_scr_yields_now();
			g_gen_id = bob_scr_open_id();
			static std::string said;
			const std::string nm = bob_fp_page_name();
			if (said.find("|" + nm + "|") == std::string::npos) { said += "|" + nm + "|"; fprintf(stderr, "[screens] PLAIN_PAGE_FORM %s: its settings and items as the plain page form (%d bytes):%s\n", nm.c_str(), (int)pj.size(), bob_pf_summary(pj).c_str()); fflush(stderr); }
			return;
		}
		g_gen_page = 0;
	}
	std::string j = "{\"side\":\""; j += bob_scr_side(); j += "\",\"title\":";
	bob_scr_str(j, e ? e->title : "Combat Flight Sim 1940");
	j += ",\"buttons\":[";
	std::string acts, labels;
	int n = 0;
	for (; n < 10 && c->textlists[n].text; n++) {
		CString l; l.LoadString(c->textlists[n].text);
		std::string lab = (LPCTSTR)l;
		while (!lab.empty() && (lab[lab.size() - 1] == ' ' || lab[lab.size() - 1] == '\r' || lab[lab.size() - 1] == '\n')) lab.erase(lab.size() - 1);
		if (lab.empty()) lab = "Next";
		if (!strcasecmp(lab.c_str(), "Website") || !strcasecmp(lab.c_str(), "Credits")) continue;
		char k[4] = { 'b', (char)('0' + n), 0, 0 };
		if (!acts.empty()) { j += ','; acts += ','; }
		j += "{\"key\":\""; j += k; j += "\",\"label\":"; bob_scr_str(j, lab.c_str()); j += '}';
		labels += (acts.empty() ? "" : " | "); labels += lab; acts += k;
	}
	if (acts.empty()) { n = 0; j += "{\"key\":\"b0\",\"label\":\"Leave the game\"}"; acts = "b0"; }
	j += "],\"text\":";
	bob_scr_str(j, n ? "Choose what to do next." : "There is nothing to choose here. Leave the game to go back to the launcher.");
	j += "}";
	acts += ",esc";
	g_gen_page = c; g_gen_n = n;
	if (bob_scr_open("msgbox", j.c_str(), 0, acts.c_str(), bob_gen_ok, bob_gen_alive)) {
		bob_scr_yields_now();
		g_gen_id = bob_scr_open_id();
		static std::string said;
		const std::string nm = bob_fp_page_name();
		if (said.find("|" + nm + "|") == std::string::npos) { said += "|" + nm + "|"; fprintf(stderr, "[screens] PLAIN_PAGE_GENERIC %s: its own items as a plain question (%d): %s\n", nm.c_str(), n, labels.c_str()); fflush(stderr); }
	} else g_gen_page = 0;
}
extern "C" int bob_video_page_hidden(int hide);
static void bob_scr_page_tick(void)
{
	if (!g_bobActiveFP || Inst3d::InThe3D()) return;
	if (bob_title_exit_due(g_bobActiveFP->m_currentscreen)) return;
	if (!bob_scr_wanted()) return;
	bob_mp_page_guard();
	if (bob_scr_replay_page_alive() && !g_scr_replay_page && !bob_scr_busy() && g_scr_debrief_after_replay == 0 && bob_scr_listed("msgbox")) {
		CString b0 = RESSTRING(SAVE), b1 = RESSTRING(VIEW), b2 = RESSTRING(QUICKMISSION1);
		std::string j = "{\"side\":\""; j += bob_scr_side(); j += "\",\"title\":";
		bob_scr_str(j, bob_scr_cs(RESSTRING(REPLAYTITLE)).c_str());
		j += ",\"text\":";
		bob_scr_str(j, _Replay.badrecord ? "This flight's recording could not be kept." : "The last flight's replay: save it under a new name, or view it.");
		j += ",\"buttons\":[";
		if (!_Replay.badrecord) { j += "{\"key\":\"b0\",\"label\":"; bob_scr_str(j, bob_scr_cs(b0).c_str()); j += "},{\"key\":\"b1\",\"label\":"; bob_scr_str(j, bob_scr_cs(b1).c_str()); j += "},"; }
		j += "{\"key\":\"b2\",\"label\":"; bob_scr_str(j, bob_scr_cs(b2).c_str()); j += "}]}";
		if (bob_scr_open("msgbox", j.c_str(), 0, "b0,b1,b2,esc", bob_scr_replay_page_ok, bob_scr_replay_page_alive)) {
			g_scr_replay_page = 1;
			fprintf(stderr, "[screens] replay page: the plain question sent (Save / View / Back)\n"); fflush(stderr);
		}
	}
	if (g_scr_replay_page && !bob_scr_busy()) g_scr_replay_page = 0;
	if (bob_plain_only()) {
		int cx, cy;
		while (bob_gdi_get_click(&cx, &cy)) {}
		if (!getenv("BOB_PLAIN_GUARD_OFF")) bob_video_page_hidden(1);
		bob_gen_page_tick();
		return;
	}
	static int covered = 0;
	if (bob_scr_busy() && !getenv("BOB_NO_PAGE_COVER")) {
		int cx, cy;
		while (bob_gdi_get_click(&cx, &cy)) {}
		bob_video_page_hidden(1);
		if (!covered) {
			fprintf(stderr, "[screens] page cover: the game's window is hidden while %s is up\n", bob_scr_open_name()); fflush(stderr);
		}
		covered = 1;
		return;
	}
	if (covered && bob_quit_requested()) return;
	if (covered) {
		covered = 0;
		bob_video_page_hidden(0);
		fprintf(stderr, "[screens] page cover: lifted; the game's page again\n"); fflush(stderr);
		bob_fp_repaint(g_bobActiveFP);
	}
}
extern "C" void bob_scr_strip_tick(int ok, int raf, int comms);
void bob_mp_show_refused_join(void);
extern "C" void bob_frontend_tick(void)
{
	if (_DPlay.PlayerCreated && _DPlay.Host) bob_mp_show_refused_join();
	bob_scr_tick();
	bob_scr_orders_tick();
	bob_scr_pilot_tick();
	bob_scr_cd_tick();
	bob_scr_debrief_tick();
	bob_scr_map_test_tick();
	bob_scr_msgbox_test_tick();
	bob_scr_maptools_test_tick();
	bob_scr_strip_tick(g_bob_map_active && RDialog::m_pView && RDialog::m_pView->m_currentpage == 0 && !g_scr_orders_armed && !g_scr_cd_open
	                   && !g_scr_cd_deferred && MMC.currtime > 0 && !Inst3d::InThe3D(), RFullPanelDial::gameside == RFullPanelDial::SIDE_RAF,
	                   RFullPanelDial::incomms ? 1 : 0);
	static int noPageGate = -1;
	if (noPageGate < 0) noPageGate = getenv("BOB_NO_PAGE_GATE") ? 1 : 0;
	int onMapPage = noPageGate || !RDialog::m_pView || RDialog::m_pView->m_currentpage == 0;
	if (getenv("BOB_TRACE_HEART")) {
		static long hb = 0;
		if ((hb++ % 400) == 0)
			fprintf(stderr, "[heart] tick=%ld map_active=%d page=%d msgbox=%d currinst=%p in3d=%d currtime=%ld date=%ld\n", hb,
				g_bob_map_active, RDialog::m_pView ? (int)RDialog::m_pView->m_currentpage : -1,
				(int)RDialog::messageboxopen, (void*)Master_3d.currinst, (int)Inst3d::InThe3D(),
				(long)MMC.currtime, (long)MMC.currdate);
	}
	if (g_bob_map_active && !onMapPage) {
		static long supp = 0;
		if ((supp++ % 600) == 0)
			fprintf(stderr, "[pagegate] map paint suppressed: m_currentpage=%d (frame %ld) -- game is "
				"on a full-screen page; clock drive is not running\n",
				(int)RDialog::m_pView->m_currentpage, supp);
	}
	if (g_bob_map_active && onMapPage && RDialog::m_pView && !Inst3d::InThe3D() && Rtestsh1::THISTHIS && !Rtestsh1::tmpinst
	    && (Rtestsh1::setup3dstatus & Rtestsh1::S3D_STARTSETUP) && Rtestsh1::THISTHIS->trg_uid != UID_Null && !getenv("BOB_NO_PREVIEW_3D")) {
		Rtestsh1::Start3d(Rtestsh1::S3D_DONEBACK);
		Rtestsh1::Start3d(Rtestsh1::S3D_DONESHEET);
		g_bob_preview_3d = 1;
		bob_gdi_screen_size(&g_bob_preview_w, &g_bob_preview_h);
		fprintf(stderr, "[preview] the 3D place preview of uid %d -> Launch3d  [t=%ldms]\n", (int)Rtestsh1::THISTHIS->trg_uid, bob_ms_since_start());
		fflush(stderr);
		Rtestsh1::THISTHIS->Launch3d(false);
		fprintf(stderr, "[preview] Launch3d done; InThe3D=%d\n", (int)Inst3d::InThe3D()); fflush(stderr);
		return;
	}
	if (g_bob_map_active && onMapPage && RDialog::m_pView && !Inst3d::InThe3D()) {
		int sw = 1024, sh = 768; bob_gdi_screen_size(&sw, &sh);
		CDC dc; dc.m_bobScreen = true; dc.m_hDC = (HDC)1; dc.m_bobVpX = 0; dc.m_bobVpY = 0;
		CRect rc(0, 0, sw, sh);
		{ const char* r37 = getenv("BOB_R37_CLOSE");
		  if (r37) { static int r37p = 0, r37done = 0; int want = atoi(r37); if (want < 1) want = 20;
			if (!r37done && ++r37p >= want) { r37done = 1; bob_r37_close_first_logged(); } } }
		{ int cx, cy; int haveClick = 0;
		  if (!getenv("BOB_NO_BUTTONS") && bob_gdi_get_click(&cx, &cy)) haveClick = 1;
		  static int mc_paints = 0, mc_done = 0; const char* mcxy = getenv("BOB_MAP_CLICK");
		  if (mcxy && !mc_done) { int mx, my, after = 6;
			int nf = sscanf(mcxy, "%d,%d,%d", &mx, &my, &after);
			if (nf >= 2 && ++mc_paints > after) { cx=mx; cy=my; haveClick=1; mc_done=1;
				fprintf(stderr,"[mapclick] injecting (%d,%d) after %d paints\n", cx, cy, after); } }
		  { static int mf_paints = 0, mf_done = 0; static unsigned mf_t0 = 0; const char* mf = getenv("BOB_MPCAMP_FRAG");
			const char* mfs = mf ? strchr(mf, ',') : 0;
			if (mf && !mf_t0 && RFullPanelDial::incomms) mf_t0 = timeGetTime();
			if (mf && !mf_done && RFullPanelDial::incomms && mf_paints % 300 == 0)
				fprintf(stderr, "[mpcamp] map paint %d: highlighted pack %d sq %d\n", mf_paints, (int)Todays_Packages.hipack, (int)Todays_Packages.hisquad);
			if (mf && !mf_done && RFullPanelDial::incomms && ++mf_paints >= atoi(mf)
			    && (!mfs || timeGetTime() - mf_t0 >= 1000u * (unsigned)atoi(mfs + 1))) { mf_done = 1;
				fprintf(stderr, "[mpcamp] map paint %d: Frag (as the mission folder's button), highlighted pack %d sq %d\n",
				        mf_paints, (int)Todays_Packages.hipack, (int)Todays_Packages.hisquad);
				MainToolBar().OnClickedFrag2(); } }
		  { static int ms_paints = 0; const char* mseq = getenv("BOB_MAP_CLICKS");
			if (mseq) { ms_paints++;
			  for (const char* q = mseq; q && *q; ) {
				int mx, my, at;
				if (sscanf(q, "%d,%d,%d", &mx, &my, &at) == 3 && at == ms_paints && !haveClick) {
					cx = mx; cy = my; haveClick = 1;
					fprintf(stderr, "[mapclick] sequence: injecting (%d,%d) at map paint %d\n", cx, cy, at);
				}
				q = strchr(q, ';'); if (q) q++;
			  } } }
		  if (getenv("BOB_SANCTION_LANDED")) { static int done = 0;
			for (int p = 0; !done && p < Profile::MAX_PACKS; p++) {
				Profile& pk = Todays_Packages.pack[p];
				if (pk.attackmethod < Profile::AM_LWPACKS || !pk.raidnumentries || !(int)pk.squadlist) continue;
				int sq = pk.RaidNumEntriesMinSq(0);
				if (sq < 0 || sq >= (int)pk.squadlist || !pk[sq].instance) continue;
				if (pk[sq].status < Profile::PS_ACTIVE_MAX) continue;
				done = 1;
				fprintf(stderr, "[sanction-landed] pack=%d squad=%d status=%d instance=%d currtime=%d -> InterceptSanctioned(%d,0)\n",
				        p, sq, (int)pk[sq].status, (int)pk[sq].instance, (int)MMC.currtime, p);
				fflush(stderr);
				int r = RAFDirectivesResults::InterceptSanctioned(p, 0);
				fprintf(stderr, "[sanction-landed] returned %d (campaign continues)\n", r);
				fflush(stderr);
			} }
		  { static int ci_open = 0, ci_done = 0; const char* cixy = getenv("BOB_MAP_CLICK_INTERCEPT");
			if (cixy && !ci_done && bob_intercept_offer_open()) { int mx, my, after = 2;
			  int nf = sscanf(cixy, "%d,%d,%d", &mx, &my, &after);
			  if (nf >= 2 && ++ci_open > after) { cx=mx; cy=my; haveClick=1; ci_done=1;
				fprintf(stderr,"[mapclick] intercept offer open %d paints: injecting (%d,%d) (currtime=%d)\n",
				        ci_open, cx, cy, (int)MMC.currtime); } } }
		  static int sc_paints = 0, sc_done = 0; const char* scxy = getenv("BOB_MAP_SDLCLICK");
		  if (scxy && !sc_done && ++sc_paints > 6) { int mx, my;
			if (sscanf(scxy, "%d,%d", &mx, &my) == 2) { bob_sdl_push_click(mx, my); sc_done = 1; } }
		  if (haveClick) {
			if (bob_map_click_oob(cx, cy)) { if (!g_bob_map_active) return; }
			else if (bob_map_click_toolbars(cx, cy)) { if (!g_bob_map_active) return; }
			else {
				int uid = bob_map_select(cx, cy);
				if (uid && !getenv("BOB_MAP_CLICK_SELECT_ONLY")) {
					fprintf(stderr, "[mapclick] (%d,%d) on uid=%d: the map's own click (OnClickItem)\n", cx, cy, uid); fflush(stderr);
					bob_map_click_item(uid);
					if (!g_bob_map_active) return;
				}
			}
		  }
		  if (const char* ss = getenv("BOB_MAP_SDLCLICK_SAG")) {
			static unsigned tprev = 0; static int next = 0;
			if (!tprev) tprev = timeGetTime();
			const char* q = ss;
			for (int k = 0; k < next && q; k++) { q = strchr(q, ';'); if (q) q++; }
			char side[8] = ""; int secs = 0;
			if (q && *q && sscanf(q, "%7[a-z],%d", side, &secs) == 2 && timeGetTime() - tprev >= 1000u * (unsigned)secs) {
				int mx, my, sw2 = 1024, sh2 = 768; bob_gdi_screen_size(&sw2, &sh2);
				const int want = !strcmp(side, "lw") ? 1 : !strcmp(side, "af") ? 2 : !strcmp(side, "place") ? 3 : 0;
				if (int u = bob_map_sag_point(want, sw2, sh2, &mx, &my)) {
					fprintf(stderr, "[maptest] click %d: a real SDL click on the %s marker uid=%d at (%d,%d)\n", next, side, u, mx, my);
					bob_sdl_push_click(mx, my);
					next++; tprev = timeGetTime();
				}
			}
		  }
		}
		{ int px, py, zs; int haveNav = bob_gdi_get_mapnav(&px, &py, &zs);
		  static int nv_paints = 0, nv_done = 0; const char* nvv = getenv("BOB_MAP_NAV");
		  if (nvv && !nv_done && ++nv_paints > 6) { if (sscanf(nvv, "%d,%d,%d", &px, &py, &zs) == 3) {
			haveNav = 1; nv_done = 1; fprintf(stderr,"[mapnav] injecting pan=(%d,%d) zoom=%d\n", px, py, zs); } }
		  if (haveNav) bob_map_nav(px, py, zs);
		}
		if (getenv("BOB_MAP_PLAY")) {
			static int paints = 0, done = 0;
			if (!done && ++paints > atoi(getenv("BOB_MAP_PLAY"))) {
				done = 1;
				CMainFrame* mf = (CMainFrame*)AfxGetMainWnd();
				fprintf(stderr,"[mapplay] pressing PLAY (m_currentpage=%d curracceltype=%d currtime=%d)\n",
					(int)RDialog::m_pView->m_currentpage,(int)MMC.curracceltype,(int)MMC.currtime);
				if (mf) mf->m_titlebar.ClickPlay();
				fprintf(stderr,"[mapplay] after PLAY: curracceltype=%d rate=%d\n",
					(int)MMC.curracceltype,(int)MMC.curraccelrate);
				fflush(stderr);
			}
		}
		bool droveThisPaint = false;
		if (getenv("BOB_MAP_TIMER") && (!getenv("BOB_POSTMISSION_GUARD") || !g_campfly_flown)) {
			MMC.curracceltype = MMC.ACCEL_RAIDSPD;
			MMC.curraccelrate = MMC.accelrates[MMC.ACCEL_RAIDSPD] > 0 ? MMC.accelrates[MMC.ACCEL_RAIDSPD] : 20;
			int ff = atoi(getenv("BOB_MAP_TIMER")); if (ff < 1) ff = 1; if (ff > 64) ff = 64;
			if (getenv("BOB_TRACE_DAYEND")) { static int tp=0; if ((tp++%200)==0)
				fprintf(stderr,"[mapdrive] m_currentpage=%d curracceltype=%d currtime=%d\n",
					(int)RDialog::m_pView->m_currentpage, (int)MMC.curracceltype, (int)MMC.currtime); }
			for (int z = 0; z < ff; z++) RDialog::m_pView->m_mapdlg.bob_drive_timer();
			droveThisPaint = true;
		}
		if (getenv("BOB_TRACE_CLOCK")) {
			static int lastType = -1, lastRate = -1;
			if ((int)MMC.curracceltype != lastType || (int)MMC.curraccelrate != lastRate) {
				lastType = (int)MMC.curracceltype; lastRate = (int)MMC.curraccelrate;
				fprintf(stderr, "[accel] band now type=%d rate=%d (currtime=%d)\n",
					lastType, lastRate, (int)MMC.currtime);
			}
		}
		if (!droveThisPaint && (!getenv("BOB_POSTMISSION_GUARD") || !g_campfly_flown)
		    && (MMC.curracceltype != MMC.ACCEL_PAUSED || !getenv("BOB_NO_PAUSED_TIMER"))) {
			int reps = MMC.curracceltype == MMC.ACCEL_PAUSED ? 1
			         : (MMC.curracceltype >= MMC.ACCEL_RAIDSPD ? 8 : 1);
			static int traceClock = -1;
			if (traceClock < 0) traceClock = getenv("BOB_TRACE_CLOCK") ? 1 : 0;
			long ct_before = traceClock ? (long)MMC.currtime : 0;
			static int liveOnce = 0; if (getenv("BOB_TRACE_MAP") && !liveOnce) { liveOnce = 1;
				fprintf(stderr,"[accel] live clock drive ON (curracceltype=%d rate=%d currtime=%d)\n",
					(int)MMC.curracceltype, (int)MMC.curraccelrate, (int)MMC.currtime); }
			for (int z = 0; z < reps; z++) RDialog::m_pView->m_mapdlg.bob_drive_timer();
			if (traceClock) {
				static long same = 0; static long lastReport = -1;
				if ((long)MMC.currtime == ct_before) same++; else { same = 0; lastReport = -1; }
				if (same == 600 || (same > 600 && same - lastReport >= 600)) {
					lastReport = same;
					fprintf(stderr, "[clock] STUCK for %ld paints: currtime=%ld rate=%d type=%d | "
						"m_currentpage=%d messageboxopen=%d Master_3d.currinst=%p campfly=%d\n",
						same, (long)MMC.currtime, (int)MMC.curraccelrate, (int)MMC.curracceltype,
						(int)RDialog::m_pView->m_currentpage, (int)RDialog::messageboxopen,
						(void*)Master_3d.currinst, g_campfly_flown);
				}
			}
		}
		if (getenv("BOB_DAYLOOP") && !getenv("BOB_DAYADV")) {
			static long lastDay = -1;
			if (MMC.currtime <= MORNINGPERIODSTART + 40 && (long)MMC.currdate != lastDay) {
				lastDay = (long)MMC.currdate;
				fprintf(stderr,"[dayloop] new day (date=%ld) -> full rebuild (StartUpMapWorld)\n", (long)MMC.currdate);
				long ct0 = (long)MMC.currtime;
				Node_Data.BuildTargetTable();
				Persons4::StartUpMapWorld();
				Node_Data.StartOfDay();
				if ((long)MMC.currtime != ct0) MMC.currtime = ct0;
				RDialog::m_pView->m_currentpage = 0;
				g_bob_map_active = 1;
			}
		}
		if (getenv("BOB_DAYADV") && g_bobActiveFP) {
			static int wasPage = 0, waited = 0;
			int pg = (int)RDialog::m_pView->m_currentpage;
			if (pg == 1 && wasPage == 0 && bob_scr_busy()) waited = 1;
			if (pg == 1 && waited && !bob_scr_busy()) { wasPage = 0; waited = 0; }
			if (pg == 1 && wasPage == 0 && !bob_scr_busy()) {
				fprintf(stderr,"[dayadv] enddayreview launched (currdate=%ld) -> ReturnToMapAfterReview\n", (long)MMC.currdate);
				FullScreen* fs = NULL;
				g_bobActiveFP->ReturnToMapAfterReview(fs);
			}
			wasPage = (int)RDialog::m_pView->m_currentpage;
		}
		if (getenv("BOB_CAMPAIGN_SAVE")) {
			static int sv_t = 0; static bool sv_done = false;
			if (!sv_done && ++sv_t >= atoi(getenv("BOB_CAMPAIGN_SAVE"))) {
				sv_done = true;
				const char* nm = getenv("BOB_SAVE_NAME"); if (!nm || !*nm) nm = "Auto Save.BSR";
				bool ok = CFiling::SaveGame(nm);
				fprintf(stderr,"[campsave] CFiling::SaveGame(\"%s\") -> %s (currtime=%d localplayer=%d)\n",
					nm, ok?"OK":"FAIL", (int)MMC.currtime, (int)Todays_Packages.localplayer);
			}
		}
		if (getenv("BOB_CAMPAIGN_LOAD")) {
			static int ld_t = 0; static bool ld_done = false;
			if (!ld_done && ++ld_t >= atoi(getenv("BOB_CAMPAIGN_LOAD"))) {
				ld_done = true;
				const char* nm = getenv("BOB_SAVE_NAME"); if (!nm || !*nm) nm = "Auto Save.BSR";
				int before = (int)MMC.currtime;
				fprintf(stderr,"[campload] entering CFiling::LoadGame(\"%s\")\n",nm); fflush(stderr);
				bool ok = CFiling::LoadGame(nm);
				fprintf(stderr,"[campload] CFiling::LoadGame(\"%s\") -> %s (currtime %d -> %d, localplayer=%d gamestate=%d GD_UNITS=%d[%s])\n",
					nm, ok?"OK":"FAIL", before, (int)MMC.currtime,
					(int)Todays_Packages.localplayer, (int)RFullPanelDial::gamestate,
					(int)Save_Data.gamedifficulty[GD_UNITS],
					Save_Data.gamedifficulty[GD_UNITS] ? "metric" : "imperial");
				if (ok) g_campfly_flown = 1;
			}
		}
		if (getenv("BOB_CAMPAIGN_FLY")) {
			int& cf_t = g_cf_t; bool& cf_done = g_cf_done;
			int& cf_pack = g_cf_pack; int& cf_sq = g_cf_sq;
			if (!cf_done && !bob_sortie_daycap_reached()) {
				int wait = atoi(getenv("BOB_CAMPAIGN_FLY")); if (wait < 1) wait = 1;
				if (++cf_t >= wait) {
					static int cf_log = 0; bool logScan = (cf_log++ % 60 == 0);
					bool lwPlayer = ((int)Todays_Packages.localplayer == (int)NAT_LUF);
					const bool chainFly = getenv("BOB_CAMPFLY_CHAIN") != NULL; static int chainIdx = 0; bool chainMatched = false;
					int found = -1, foundSq = 0, nNonSpare = 0, nMine = 0;
#if defined(BOB_LINUX)
					int cf_takeP = -1;
					if (chainFly && !lwPlayer && !getenv("BOB_CAMPFLY_NOTAKEOVER")) {
						const char* tk = getenv("BOB_CAMPFLY_TAKEKM"); double bq = tk ? atof(tk) : 50.0;
						for (int p = 0; p < Profile::MAX_PACKS; p++) { const double d = cf_take_km(p, logScan); if (d <= bq) { bq = d; cf_takeP = p; } }
					}
#endif
					for (int p = 0; p < Profile::MAX_PACKS; p++) {
						Profile& pk = Todays_Packages.pack[p];
						if (pk.packagestatus == Profile::PS_SPARE) continue;
						nNonSpare++;
						bool mine = lwPlayer ? ((int)pk.attackmethod >= (int)Profile::AM_LWPACKS)
						                     : ((int)pk.attackmethod <  (int)Profile::AM_FIELD_MIN);
						if (chainFly && !lwPlayer) mine = false;
#if defined(BOB_LINUX)
						if (chainFly && !lwPlayer && p == cf_takeP) mine = true;
#endif
						if (chainFly && lwPlayer && mine && ((int)pk.attackmethod < (int)Profile::AM_DIVEBOMB || ((int)pk.attackmethod > (int)Profile::AM_DIVEBOMB && !getenv("BOB_CAMPFLY_LEVELBOMB")) || (int)pk.packagestatus < (int)Profile::PS_TARGETAREA || (int)pk.packagestatus > (int)Profile::PS_ENEMYSIGHTED)) mine = false;
						if (mine) nMine++;
						if (getenv("BOB_TRACE_CAMPFLY") && logScan)
							fprintf(stderr,"[campfly] pack %d: method=%d status=%d squads=%d%s\n",
								p,(int)pk.attackmethod,(int)pk.packagestatus,(int)(ULong)pk.squadlist, mine?" MINE":"");
						bool airborne = ((int)pk.packagestatus > (int)Profile::PS_ACTIVE_MIN && (int)pk.packagestatus < (int)Profile::PS_ACTIVE_MAX);
						if (found < 0 && mine && !airborne && !getenv("BOB_SEENAC_NOGUARD") && getenv("BOB_TRACE_CAMPFLY") && logScan)
							fprintf(stderr,"[campfly] pack %d is MINE but not airborne (status=%d) -- skipped\n", p, (int)pk.packagestatus);
						if ((found < 0 || (chainFly && lwPlayer && !chainMatched)) && mine && (airborne || getenv("BOB_SEENAC_NOGUARD")) && (int)(ULong)pk.squadlist >= 1) {
							int ns = (int)(ULong)pk.squadlist;
							for (int sq = 0; sq < ns; sq++)
								if ((unsigned)pk[sq].instance != 0) {
									if (chainFly && (int)pk[sq].takeofftime + 120 > (int)MMC.currtime) continue;
									if (!chainFly || !lwPlayer) { found = p; foundSq = sq; break; }
									int at = (int)Node_Data[(SquadNum)pk[sq].squadnum].AcType(); bool isF = (at == (int)PT_ME109 || at == (int)PT_ME110);
									bool want = getenv("BOB_CAMPFLY_ESCORTPICK") ? (((chainIdx & 1) == 0) ? isF : !isF) : (getenv("BOB_CAMPFLY_LWBOMBER") ? true : isF);
									if (found < 0 || want) { found = p; foundSq = sq; chainMatched = want; if (want) break; }
								}
							if (found < 0 && getenv("BOB_TRACE_CAMPFLY") && logScan) {
								fprintf(stderr,"[campfly] pack %d is MINE but no squadron has launched yet\n", p);
								for (int sq = 0; sq < ns && sq < 8; sq++)
									fprintf(stderr,"[campfly]   pack %d sq %d: instance=%u takeofftime=%d (currtime=%d, %s)\n",
										p, sq, (unsigned)pk[sq].instance, (int)pk[sq].takeofftime, (int)MMC.currtime,
										(int)pk[sq].takeofftime > (int)MMC.currtime ? "future"
										  : ((int)pk[sq].takeofftime ? "PAST" : "unset"));
							}
						}
					}
					int enemy = -1, enemySq = -1; double bestD = 1e29;
					if (found < 0 && !lwPlayer) {
						for (int p = 0; p < Profile::MAX_PACKS && (enemy < 0 || (chainFly && !getenv("BOB_CAMPFLY_OLDPICK"))); p++) {
							Profile& pk = Todays_Packages.pack[p];
							if (pk.packagestatus == Profile::PS_SPARE) continue;
							if ((int)pk.attackmethod < (int)Profile::AM_LWPACKS) continue;
							if (chainFly && ((int)pk.attackmethod < (int)Profile::AM_DIVEBOMB || (int)pk.packagestatus < (int)Profile::PS_INCOMING || (int)pk.packagestatus > (int)Profile::PS_TARGETAREA)) continue;
							int ns = (int)(ULong)pk.squadlist;
							for (int s = 0; s < ns; s++) {
								if ((unsigned)pk[s].instance == 0) continue;
#if defined(BOB_LINUX)
								if (((int)pk[s].numacleft <= 0 || (int)pk[s].status == (int)Profile::PS_COMPLETE) && !getenv("BOB_UIDS_NOGUARD")) continue;
#endif
								if (chainFly && ((unsigned)pk[s].instance == g_cf_lastraid || (int)pk[s].takeofftime + 120 > (int)MMC.currtime)) continue;
								if (chainFly && !getenv("BOB_CAMPFLY_OLDPICK")) {
									double dd = 1e30;
									if (!getenv("BOB_CAMPFLY_SWEEPS") && RAFDirectivesResults::RAFInterceptType(p, s) == Directives::RAF::ANTISWEEP) continue;
									{ ItemBasePtr ri = &Persons2::ConvertPtrUID(pk[s].instance); ItemBasePtr ti = pk.packagetarget[0].currentid ? &Persons2::ConvertPtrUID(pk.packagetarget[0].currentid) : NULL;
									  if (ri && ti) { const double ex = double(ri->World.X - ti->World.X), ez = double(ri->World.Z - ti->World.Z); dd = sqrt(ex*ex + ez*ez) * 0.01 * 0.001; } }
									if (getenv("BOB_TRACE_CAMPFLY") && logScan) fprintf(stderr,"[campfly] cand raid pack=%d sq=%d status=%d dist_to_target=%.0f km\n", p, s, (int)pk.packagestatus, dd);
#if defined(BOB_LINUX)
									if (!getenv("BOB_CAMPFLY_TGTRANK")) {
										BritSquadron* pb = cf_predict_sq(pk[s].instance, MMC.directives.raf.userprofiles[RAFDirectivesResults::RAFInterceptType(p, s)].acselectionrules);
										ItemBasePtr ti = pk.packagetarget[0].currentid ? &Persons2::ConvertPtrUID(pk.packagetarget[0].currentid) : NULL;
										const double tm = pb ? cf_meet_min(Persons2::ConvertPtrUID(pb->homeairfield).World, Persons2::ConvertPtrUID(pk[s].instance).World, ti ? &ti->World : NULL) : 1e30;
										if (getenv("BOB_TRACE_CAMPFLY") && logScan) fprintf(stderr,"[campfly]   cand raid pack=%d sq=%d: scramble sq=%d tote=%d base_to_raid=%.0f km raid_to_target=%.0f km meet=%.1f min\n", p, s, pb ? (int)pb->squadron : -1, pb ? (int)pb->totestatus : -1, cf_base_km(pb, pk[s].instance), dd, tm < 1e29 ? tm : -1.0);
										dd = tm;
									}
#endif
									if (dd < bestD) { bestD = dd; enemy = p; enemySq = s; }
									continue;
								}
								if (enemySq < 0) { enemy = p; enemySq = s; }
								if (pk[s].playercansee) { enemy = p; enemySq = s; break; }
							}
						}
					}
					if (enemy >= 0 && chainFly && !getenv("BOB_CAMPFLY_OLDPICK")) {
						const char* md = getenv(getenv("BOB_CAMPFLY_TGTRANK") ? "BOB_CAMPFLY_MAXDIST" : "BOB_CAMPFLY_MEETMAX"); const double maxd = md ? atof(md) : (getenv("BOB_CAMPFLY_TGTRANK") ? 70.0 : 20.0);
						if (bestD > maxd) { if (logScan) fprintf(stderr,"[campfly] best raid: %.0f %s (> %.0f): waiting\n", bestD < 1e29 ? bestD : -1.0, getenv("BOB_CAMPFLY_TGTRANK") ? "km from its target" : "min to meet its scrambled squadron", maxd); enemy = -1; enemySq = -1; }
					}
					if (logScan)
						fprintf(stderr,"[campfly] scan: localplayer=%d(%s) nonspare=%d mine=%d own=%d enemyraid=%d sq=%d (currtime=%d)\n",
							(int)Todays_Packages.localplayer, lwPlayer?"LW":"RAF", nNonSpare, nMine, found, enemy, enemySq, (int)MMC.currtime);

					int hipack = found;
#if defined(BOB_LINUX)
					if (found >= 0 && chainFly && !lwPlayer && cf_pack < 0) {
						Profile& tpk = Todays_Packages.pack[found]; const UniqueID raid = tpk.packagetarget[0].currentid; g_cf_lastraid = (unsigned)raid;
						for (int q = 0; q < (int)(ULong)tpk.squadlist; q++) if ((unsigned)tpk[q].instance) cf_flown[cf_flownpos++ & 31] = (unsigned)tpk[q].instance;
						ItemBasePtr ri = raid ? &Persons2::ConvertPtrUID(raid) : NULL; ItemBasePtr qi = tpk[foundSq].instance ? &Persons2::ConvertPtrUID(tpk[foundSq].instance) : NULL;
						fprintf(stderr,"[campfly] take over RAF interception pack=%d sq=%d squadron=%d status=%d raid=%u sq_to_raid=%.0f km\n", found, foundSq, (int)tpk[foundSq].squadnum,
							(int)tpk.packagestatus, (unsigned)raid, (ri && qi) ? cf_km(qi->World, ri->World) : -1.0);
					}
#endif
					if (found >= 0 && getenv("BOB_TRACE_CAMPFLY")) {
						Profile& fp = Todays_Packages.pack[found]; int fns = (int)(ULong)fp.squadlist;
						fprintf(stderr,"[campfly] LAUNCH pack=%d status=%d method=%d squads=%d currtime=%d\n",
							found,(int)fp.packagestatus,(int)fp.attackmethod,fns,(int)MMC.currtime);
						for (int sq = 0; sq < fns && sq < 8; sq++)
							fprintf(stderr,"[campfly]   LAUNCH sq %d: actype=%d instance=%u takeofftime=%d (%s)\n",
								sq,(int)Node_Data[(SquadNum)fp[sq].squadnum].AcType(),(unsigned)fp[sq].instance,(int)fp[sq].takeofftime,
								(int)fp[sq].takeofftime > (int)MMC.currtime ? "future" : ((int)fp[sq].takeofftime ? "past" : "unset"));
					}
					if (cf_pack >= 0) hipack = cf_pack;
					if (hipack < 0 && enemy >= 0) {
						Profile& pk = Todays_Packages.pack[enemy];
						int sq = enemySq;
						UniqueID inst = pk[sq].instance; if (chainFly) g_cf_lastraid = (unsigned)inst;
						Directives::RAF::MissTypes mt = RAFDirectivesResults::RAFInterceptType(enemy, sq);
						fprintf(stderr,"[campfly] authorise intercept: raid pack=%d sq=%d inst=%u misstype=%d numacleft=%d status=%d\n",
							enemy, sq, (unsigned)inst, (int)mt, (int)pk[sq].numacleft, (int)pk.packagestatus);
#if defined(BOB_LINUX)
						BritSquadron* cf_pre = cf_predict_sq(inst, MMC.directives.raf.userprofiles[mt].acselectionrules);
#endif
						int packnum = Todays_Packages_NewPackage(inst, MMC.directives.raf.userprofiles[mt]);
						fprintf(stderr,"[campfly] NewPackage -> packnum=%d squads=%d\n", packnum, packnum >= 0 ? (int)(ULong)Todays_Packages[packnum].squadlist : -1);
#if defined(BOB_LINUX)
						{	BritSquadron* pb = cf_pre;
							ItemBasePtr ti = pk.packagetarget[0].currentid ? &Persons2::ConvertPtrUID(pk.packagetarget[0].currentid) : NULL;
							const double r2t = ti ? cf_km(Persons2::ConvertPtrUID(inst).World, ti->World) : -1.0;
							if (packnum >= 0 && (int)(ULong)Todays_Packages[packnum].squadlist >= 1) {
								BritSquadron* sb = (BritSquadron*)&Node_Data[(SquadNum)Todays_Packages[packnum][0].squadnum];
								fprintf(stderr,"[campfly] scrambled sq=%d actype=%d tote=%d grp=%d base_to_raid=%.0f km base_to_target=%.0f km raid_to_target=%.0f km predicted_sq=%d\n",
									(int)sb->squadron, (int)sb->actype, (int)sb->totestatus, cf_grp(sb), cf_base_km(sb, inst), ti ? cf_km(Persons2::ConvertPtrUID(sb->homeairfield).World, ti->World) : -1.0, r2t, pb ? (int)pb->squadron : -1);
								{ const double tm = cf_meet_min(Persons2::ConvertPtrUID(sb->homeairfield).World, Persons2::ConvertPtrUID(inst).World, ti ? &ti->World : NULL); fprintf(stderr,"[campfly] scrambled sq=%d meet=%.1f min\n", (int)sb->squadron, tm < 1e29 ? tm : -1.0); }
							}
							cf_sqdump(inst);
						}
#endif
#if defined(BOB_LINUX)
						if (packnum >= 0 && (int)(ULong)Todays_Packages[packnum].squadlist < 1 && !getenv("BOB_UIDS_NOSQGUARD")) {
							fprintf(stderr,"[campfly] NewPackage pack %d has no squadron -- deleting it, retrying later\n", packnum);
							Todays_Packages.DeletePack(packnum); packnum = -1;
						}
#endif
						if (packnum >= 0) {
							Todays_Packages[packnum].CalcRoutePositionsAndTime();
							Todays_Packages.InvalidateRoute(&Todays_Packages[packnum], true, true);
							hipack = packnum;
						}
					}

					if (hipack >= 0) {
						Todays_Packages.hipack = (char)hipack;
						if (cf_pack < 0) { cf_pack = hipack; cf_sq = (hipack == found) ? foundSq : 0; }
						Todays_Packages.hisquad = (char)cf_sq;
						if (getenv("BOB_CAMPFLY_READY")) {
							int st = (int)Todays_Packages[hipack][cf_sq].status;
							bool flyable = (st > (int)Profile::PS_ACTIVE_MIN && st < (int)Profile::PS_REFUELLING);
							if (!flyable) {
								static int rdy_t = 0;
								if ((rdy_t++ % 60) == 0)
									fprintf(stderr,"[campfly] READY: waiting on pack %d sq %d -- status=%d"
										" (need > %d and < %d), currtime=%d\n",
										hipack, cf_sq, st, (int)Profile::PS_ACTIVE_MIN,
										(int)Profile::PS_REFUELLING, (int)MMC.currtime);
								return;
							}
							fprintf(stderr,"[campfly] READY: pack %d sq %d is flyable now (status=%d) -- raising the briefing\n",
								hipack, cf_sq, st);
						}
						cf_done = true;
						chainIdx++;
						if (getenv("BOB_CAMPFLY_NOFLY")) {
							fprintf(stderr,"[campfly] NOFLY: intercepted pack=%d, staying in map sim (no bobfrag)\n", hipack);
							return;
						}
						{
							char pdbuf[fileman::pathnamesize];
							BOStream pdbos(File_Man.namenumberedfile(
								File_Man.fakefile(FIL_SAVEGAMEDIR,"Package.dat"),pdbuf));
							if (pdbos.is_open()) { Todays_Packages.SaveGame(pdbos);
								fprintf(stderr,"[campfly] wrote live Package.dat (pre-fly, mirrors OnClickedFrag2)\n"); }
						}
						if (RFullPanelDial::incomms) {
							fprintf(stderr,"[mpcamp] host takes pack %d sq %d (as TakeOverOffered::OnOK)\n", hipack, cf_sq);
							RDialog::m_pView->SetHiLightInfo(hipack, cf_sq, UID_Null);
							MainToolBar().OnClickedFrag2();
							return;
						}
						fprintf(stderr,"[campfly] LaunchFullPane(bobfrag, UIR_FRAG) hipack=%d hisquad=0\n", hipack);
						RDialog::m_pView->LaunchFullPane(&RFullPanelDial::bobfrag, SaveData::UIR_FRAG);
						if (const char* cs = getenv("BOB_CAMPFLY_SHOT")) {
							int n = atoi(cs); g_campfly_shot = (n > 0) ? n : 12;
						}
						if (getenv("BOB_CAMPFLY_GO"))   g_campfly_go   = 12;
						return;
					}
					if (logScan)
						fprintf(stderr,"[campfly] no live mission yet (currtime=%d) -- waiting for a raid to launch\n",(int)MMC.currtime);
				}
			}
		}
		if (bob_scr_hold_map_paint()) return;
		bob_map_paint_begin();
		RDialog::m_pView->UpdateBitmaps(&dc, rc);
		if (!getenv("BOB_NO_SCALEBAR"))
			bob_map_paint_scalebar(RDialog::m_pView, sw, sh);
		if (!getenv("BOB_NO_TITLEBAR")) {
			bob_map_paint_titlebar(sw, sh);
			if (getenv("BOB_TELETYPE_SCAFFOLD"))
				bob_map_paint_teletype(sw, sh);
		}
		if (!getenv("BOB_NO_BUTTONS"))
			bob_map_paint_toolbars(sw, sh);
		if (getenv("BOB_PROBE_OOB")) { extern void bob_probe_oob(void); bob_probe_oob(); }
		if (getenv("BOB_MAP_OOB")) { extern void bob_oob_open_bases(void);
			static int t=0; if (++t > 3) bob_oob_open_bases(); }
		if (getenv("BOB_MAP_DIRECTIVES")) { extern void bob_oob_open_directives(void);
			static int t=0; if (++t > 3) bob_oob_open_directives(); }
		if (getenv("BOB_MAP_CLOSEDLG")) { extern void bob_oob_close_dialogs(void);
			static int t=0; if (++t > atoi(getenv("BOB_MAP_CLOSEDLG"))) bob_oob_close_dialogs(); }
		if (getenv("BOB_MAP_NODIRECTIVES")) { extern void bob_oob_suppress_directives(void);
			static int t=0; if (++t > atoi(getenv("BOB_MAP_NODIRECTIVES"))) bob_oob_suppress_directives(); }
		if (getenv("BOB_MAP_ACCEPTDIR")) { extern void bob_oob_accept_directives(void);
			static int t=0; if (++t > atoi(getenv("BOB_MAP_ACCEPTDIR"))) bob_oob_accept_directives(); }
		if (!getenv("BOB_NO_OOB")) { extern int bob_map_paint_oob(int,int); bob_map_paint_oob(sw, sh); }
		bob_map_paint_end();
		if (getenv("BOB_SHOT") || getenv("BOB_SHOT_AFTER") || getenv("BOB_SHOT_WHEN")) {
			if (bob_shot_due()) {
				const char* sp = getenv("BOB_SHOT_PATH"); if (!sp || !*sp) sp = "/tmp/bobshot.ppm";
				bob_shot_state_banner("map");
				bob_gdi_present();
				int nz = bob_gdi_dump_to(sp);
				fprintf(stderr, "[shot] map paint %ld -> %s (nonblack=%d) -- exiting\n",
					g_bob_shot_t, sp, nz); fflush(stderr);
				_exit(0);
			}
		}
		static int mp = 0; if (getenv("BOB_TRACE_MAP") && (mp++ % 200) == 0) {
			int nItems=0; for (int k=0;k<WorldStuff::PITEMTABLESIZE;k++) if (WorldStuff::pItem[k]) nItems++;
			fprintf(stderr, "[map] paint#%d zoom=%.2f currtime=%d worlditems=%d\n",
				mp, (double)RDialog::m_pView->m_zoom, (int)MMC.currtime, nItems);
		}
		{ extern int g_bob_present_kind; g_bob_present_kind = 1; }
		bob_gdi_present();
		return;
	}

	if (!g_bobActiveFP) return;

	if (bob_start_tick()) return;
	bob_scr_page_tick();

	if (const char* ot = getenv("BOB_TRACE_OLETOTAL")) {
		static long t = 0; long every = atol(ot); if (every < 1) every = 100;
		if ((++t % every) == 0) {
			fprintf(stderr, "[oletotal] tick %ld: %d hosted controls\n", t, bob_ole_host_total());
			fflush(stderr);
		}
	}

	if (const char* tc = getenv("BOB_TEST_CHANGEMODE")) {
		static long ct = 0;
		if (++ct == atol(tc)) {
			fprintf(stderr, "[testcm] calling Save_Data.ChangeMode(UIR_FIRST)...\n"); fflush(stderr);
			Save_Data.ChangeMode(SaveData::UIR_FIRST);
			fprintf(stderr, "[testcm] ChangeMode RETURNED -- it is not the hang\n"); fflush(stderr);
		}
	}

	if (const char* ts = getenv("BOB_TEST_REPLAYSAVE")) {
		static int rs_done = 0;
		if (!rs_done) { rs_done = 1; bob_replay_selftest(ts); fflush(stderr); bob_request_quit(0); }
	}

	if (const char* tn = getenv("BOB_TEST_SAVEUI")) {
		static long ut = 0;
		if (g_bobActiveFP) {
			++ut;
			if (ut == 40) { bob_acmi_begin("save-ui test"); g_bobActiveFP->LaunchScreen(&RFullPanelDial::replaysave); fprintf(stderr, "[saveui] Save screen launched\n"); }
			if (ut >= 100 && ut < 100 + 16 && (ut & 1) == 0) bob_ole_key(8 , 0);
			if (ut >= 200 && ut < 200 + 40 && strcmp(tn, "-") && (ut & 1) == 0) { size_t k = (size_t)(ut - 200) / 2; if (k < strlen(tn)) bob_ole_key((unsigned char)tn[k], 1); }
			if (ut == 299) {
				char rp[150]; strcpy(rp, "replay.dat"); _Replay.GetReplayFilename(rp);
				if (FILE* f = fopen(rp, "rb")) fclose(f); else if (FILE* f = fopen(rp, "wb")) { fputs("saveui-test-stand-in", f); fclose(f); fprintf(stderr, "[saveui] no replay.dat; wrote a stand-in at %s\n", rp); }
				setenv("BOB_MODAL_AUTO", "300", 0);
			}
			if (ut == 300) { FullScreen* fs = 0; fprintf(stderr, "[saveui] typed '%s'; selectedfile now '%s'; pressing Save\n", tn, (const char*)g_bobActiveFP->selectedfile); fflush(stderr); g_bobActiveFP->ReplaySave(fs); fprintf(stderr, "[saveui] ReplaySave returned\n"); fflush(stderr); bob_request_quit(0); }
		}
	}

	if (const char* tq = getenv("BOB_TEST_QUIT")) {
		static long qt = 0;
		if (++qt == atol(tq)) {
			fprintf(stderr, "[testquit] tick %ld: requesting exit\n", qt); fflush(stderr);
			bob_request_quit(0);
		}
	}

	if (const char* tm = getenv("BOB_TEST_MODAL")) {
		static int fired = 0; static long ticks = 0;
		if (!fired && ++ticks >= atol(tm)) {
			fired = 1;
			fprintf(stderr, "[testmodal] calling RMessageBox(QUITGAME, AREYOUSURE, SAVE, YES, CANCEL)\n");
			fflush(stderr);
			int rv = RDialog::RMessageBox(IDS_QUITGAME, IDS_AREYOUSURE, IDS_SAVE, IDS_YES, IDS_CANCEL);
			fprintf(stderr, "[testmodal] RMessageBox returned %d  (%s)\n", rv,
			        rv == 0 ? "Save" : rv == 1 ? "Yes/quit" : rv == 2 ? "Cancel/stay" : "STUB -- no dialog ran");
			fflush(stderr);
			if (getenv("BOB_TEST_MODAL_EXIT")) _exit(0);
		}
	}

	if (getenv("BOB_SHOT") || getenv("BOB_SHOT_AFTER") || getenv("BOB_SHOT_WHEN")) {
		if (bob_shot_due()) {
			const char* sp = getenv("BOB_SHOT_PATH"); if (!sp || !*sp) sp = "/tmp/bobshot.ppm";
			bob_shot_state_banner("frontend");
			int nz = bob_gdi_dump_to(sp);
			fprintf(stderr, "[shot] frontend tick %ld -> %s (nonblack=%d) -- exiting\n",
				g_bob_shot_t, sp, nz); fflush(stderr);
			_exit(0);
		}
	}

	if (g_campfly_shot > 0) {
		if (--g_campfly_shot == 0) {
			const char* cp = getenv("BOB_CAMPFLY_SHOT_PATH");
			if (!cp || !*cp) cp = getenv("BOB_SHOT_PATH");
			if (!cp || !*cp) cp = "/tmp/bobfrag_shot.ppm";
			bob_shot_state_banner("campfly");
			int nz = bob_gdi_dump_to(cp);
			fprintf(stderr,"[campfly] one-shot bobfrag capture -> %s (nonblack=%d) -- exiting\n", cp, nz);
			fflush(stderr);
			_exit(0);
		}
	}
#if defined(BOB_LINUX)
	if (const char* tf = getenv("BOB_TEST_FRAGFLY")) {
		static int ff_n = -1, ff_tries = 0;
		if (g_bobActiveFP && g_bobActiveFP->m_currentscreen == &RFullPanelDial::bobfrag && ff_tries < 4) {
			if (ff_n < 0) ff_n = atoi(tf);
			if (ff_n-- == 0) {
				ff_tries++; ff_n = 200;
				if (ff_tries == 4) {
					if (getenv("BOB_TEST_FRAGBACK")) { fprintf(stderr, "[fragfly] test: Back -> OnSelectRlistbox(0)\n"); fflush(stderr); g_bobActiveFP->OnSelectRlistbox(0, 0); }
					return;
				}
				int flyIdx = g_bobMenuN > 0 ? g_bobMenuN - 1 : 2;
				fprintf(stderr, "[fragfly] test: Fly (try %d) playersquadron=%d acnum=%d hipack=%d -> OnSelectRlistbox(%d)\n", ff_tries,
					(int)MMC.playersquadron, (int)MMC.playeracnum, (int)Todays_Packages.hipack, flyIdx);
				fflush(stderr);
				g_bobActiveFP->OnSelectRlistbox(flyIdx, 0);
				return;
			}
		}
	}
#endif
	if (g_campfly_go > 0) {
		if (--g_campfly_go == 0) {
			if (MMC.playersquadron == -1) {
				int hp = Todays_Packages.hipack;
				if (hp >= 0 && (int)(ULong)Todays_Packages[hp].squadlist >= 1) {
					MMC.playersquadron = Todays_Packages[hp][(hp == g_cf_pack && g_cf_sq >= 0) ? g_cf_sq : 0].squadnum;
					MMC.playeracnum = 0;
					fprintf(stderr,"[campfly] set player squadron=%d (pack %d sq0 status=%d)\n",
						(int)MMC.playersquadron, hp, (int)Todays_Packages[hp][0].status);
				}
			}
			int flyIdx = g_bobMenuN > 0 ? g_bobMenuN - 1 : 2;
			if (getenv("BOB_MIRROR") && !(Save_Data.cockpit3Ddetail[COCK3D_SKYIMAGES])) {
				Save_Data.cockpit3Ddetail|=COCK3D_SKYIMAGES;
				fprintf(stderr,"[boot] BOB_MIRROR: reflections/mirror (COCK3D_SKYIMAGES) enabled (campaign path)\n");
				fflush(stderr);
			}
			fprintf(stderr,"[campfly] Fly: playersquadron=%d gamestate=%d menuN=%d -> OnSelectRlistbox(%d)\n",
				(int)MMC.playersquadron, (int)RFullPanelDial::gamestate, g_bobMenuN, flyIdx);
			g_campfly_flown = 1;
			g_bobActiveFP->OnSelectRlistbox(flyIdx, 0);
			return;
		}
	}

	if (getenv("BOB_CONFIGSCREEN")) {
		static int cs_t=0; static bool cs_done=false;
		if (!cs_done) {
			if (++cs_t < 30) return;
			const char* w=getenv("BOB_CONFIGSCREEN");
			FullScreen* scr=&RFullPanelDial::options3d;
			if      (strstr(w,"control")) scr=&RFullPanelDial::controloptions;
			else if (strstr(w,"sound"))   scr=&RFullPanelDial::soundoptions;
			else if (strstr(w,"2d"))      scr=&RFullPanelDial::twodoptions;
			else if (strstr(w,"sim")||strstr(w,"flight")) scr=&RFullPanelDial::flightoptions;
			else if (strstr(w,"game"))    scr=&RFullPanelDial::gameoptions;
			else if (strstr(w,"mission")) scr=&RFullPanelDial::missionoptions;
			else if (strstr(w,"view"))    scr=&RFullPanelDial::vieweroptions;
			else if (strstr(w,"quick"))   scr=&RFullPanelDial::quickview;
			else if (strstr(w,"gfx2"))    scr=&RFullPanelDial::options3d2;
			else if (strstr(w,"load"))    scr=&RFullPanelDial::loadgame;
			if (getenv("BOB_LOAD_GO") && scr==&RFullPanelDial::loadgame) {
				const char* nm=getenv("BOB_SAVE_NAME"); if(!nm||!*nm) nm="Auto Save.bsr";
				CFiling::selectedfile = nm;
			}
			fprintf(stderr,"[configscreen] LaunchScreen(%s)\n", w);
			g_bobActiveFP->LaunchScreen(scr);
			cs_done=true;
			return;
		}
	}

	if (getenv("BOB_LOAD_GO") && g_bobActiveFP) {
		static int lg_t=0; static bool lg_done=false;
		if (!lg_done && g_bobMenuN>0) {
			if (++lg_t >= atoi(getenv("BOB_LOAD_GO"))) {
				lg_done=true;
				const char* nm=getenv("BOB_SAVE_NAME"); if(!nm||!*nm) nm="Auto Save.bsr";
				CFiling::selectedfile = nm;
				if (!getenv("BOB_POSTLOAD_FF")) g_campfly_flown = 1;
				bool ok = CFiling::LoadGame(CFiling::selectedfile);
				fprintf(stderr,"[loadgo] selectedfile='%s' -> LoadGame=%d (currtime=%d) -> LaunchMap\n",
					nm, (int)ok, (int)MMC.currtime);
				if (ok) {
					Save_Data.lastsavegame = CFiling::selectedfile;
					FullScreen* fs = &RFullPanelDial::loadgame;
					g_bobActiveFP->LaunchMap(fs, false);
				}
				return;
			}
		}
	}

	if (!getenv("BOB_STARTFLYING") && Rtestsh1::THISTHIS && !Rtestsh1::tmpinst
	    && (Rtestsh1::setup3dstatus & Rtestsh1::S3D_STARTSETUP)) {
		Rtestsh1::Start3d(Rtestsh1::S3D_DONEBACK);
		Rtestsh1::Start3d(Rtestsh1::S3D_DONESHEET);
		fprintf(stderr,"[frontend] (bridge) StartFlying -> Launch3d(wasrunning=%d)\n",(int)Rtestsh1::THISTHIS->wasrunning);
		Rtestsh1::THISTHIS->Launch3d(Rtestsh1::THISTHIS->wasrunning);
		bob_mp_flight_starts();
		fprintf(stderr,"[frontend] (bridge) Launch3d done; tmpinst=%p tmpview=%p InThe3D=%d\n",
			(void*)Rtestsh1::tmpinst,(void*)Rtestsh1::tmpview,(int)Inst3d::InThe3D());
		if (getenv("BOB_CAMPFLY_CHAIN") && g_campfly_flown) { bob_sortie_begin((int)Todays_Packages.hipack, (int)Todays_Packages.hisquad); if (!getenv("BOB_SORTIE_REPLAY")) _Replay.Record = FALSE; }
		g_bob_flight_active = 1;
		return;
	}

	if (getenv("BOB_BOBFRAG") && g_bobActiveFP) {
		static int bf_t = 0; static int bf_phase = 0;
		if (bf_phase == 0) {
			if (++bf_t < 30) return;
			fprintf(stderr,"[bobfrag] pre-flight + LaunchScreen(quickmission)\n");
			bob_startflying_preflight(true, true);
			g_bobActiveFP->LaunchScreen(&RFullPanelDial::quickmission);
			bf_phase = 1; bf_t = 0; return;
		}
		if (bf_phase == 1) {
			if (++bf_t < 20) return;
			fprintf(stderr,"[bobfrag] LaunchScreen(bobfrag)\n");
			g_bobActiveFP->LaunchScreen(&RFullPanelDial::bobfrag);
			bf_phase = 2; return;
		}
		return;
	}

	if (getenv("BOB_STARTFLYING")) {
		const char* mode = getenv("BOB_STARTFLYING");
		bool clickMode = mode && strcmp(mode,"click")==0;
		int totalFlights = 1 + (getenv("BOB_REFLY") ? atoi(getenv("BOB_REFLY")) : 0);
		static int sf_t = 0;
		static bool sf_preflighted = false;
		static bool sf_bridged = false;
		static int  sf_flights = 0;

		if (sf_bridged && !Inst3d::InThe3D() && Rtestsh1::tmpinst==NULL) {
			if (sf_flights < totalFlights) {
				fprintf(stderr,"[startfly] === mission %d ended; chaining next (#%d/%d) ===\n",
					sf_flights, sf_flights+1, totalFlights);
				sf_bridged=false; sf_preflighted=false; sf_t=0;
			} else {
				return;
			}
		}
		if (sf_bridged) return;

		if (!sf_preflighted) {
			{ static int sf_delay = -1;
			  if (sf_delay < 0) { const char* d = getenv("BOB_STARTFLYING_DELAY");
			                      sf_delay = (d && *d) ? atoi(d) : 30; if (sf_delay < 1) sf_delay = 1; }
			  if (++sf_t < sf_delay) return; }
			fprintf(stderr,"[startfly] BOB_STARTFLYING=%s: pre-flight (mission %d/%d)\n", mode, sf_flights+1, totalFlights);
			bob_startflying_preflight(clickMode, sf_flights==0);
			sf_preflighted = true;
			if (!clickMode) {
				fprintf(stderr,"[startfly] forced LaunchScreen(quickmissionflight)\n");
				g_bobActiveFP->LaunchScreen(&RFullPanelDial::quickmissionflight);
			} else {
				fprintf(stderr,"[startfly] navigate to Fly by clicks (Fly is index 2 on this screen; BOB_DUMP_MENU=1 lists them)\n");
			}
			if (!clickMode) return;
		}

		if (!sf_bridged && Rtestsh1::THISTHIS && !Rtestsh1::tmpinst) {
			Rtestsh1::Start3d(Rtestsh1::S3D_DONEBACK);
			Rtestsh1::Start3d(Rtestsh1::S3D_DONESHEET);
			fprintf(stderr,"[startfly] Rtestsh1 up -> Launch3d(wasrunning=%d)  [t=%ldms]\n",(int)Rtestsh1::THISTHIS->wasrunning, bob_ms_since_start());
			Rtestsh1::THISTHIS->Launch3d(Rtestsh1::THISTHIS->wasrunning);
			fprintf(stderr,"[startfly] Launch3d returned; tmpinst=%p tmpview=%p\n",
				(void*)Rtestsh1::tmpinst,(void*)Rtestsh1::tmpview);
			sf_bridged = true; sf_flights++; g_bob_flight_active = 1;
			return;
		}
		if (sf_bridged) return;
	}
	int cx, cy; bool got = bob_gdi_get_click(&cx, &cy);
	const char* ac = bob_autoclick_env();
	if (ac) bob_mp_apply_name();
	bob_mp_hold_check(ac);
	if (!got && ac) { static int t=0; int& seq = g_bob_autoclick_seq;
		bool sideSel = bob_on_sideselect();
		if (++t % 120 == 0 && (g_bobMenuN>0 || sideSel)) {
			const char* p = ac; for (int k=0; k<seq && p; k++) { p=strchr(p,','); if(p) p++; }
			if (p && *p=='#') {
				int cid = atoi(p+1), ccol = 0, crow = -1;
				const char* c = strchr(p+1, ':');
				if (c && (!strchr(p,',') || c < strchr(p,','))) {
					ccol = atoi(c+1);
					const char* dot = strchr(c+1, '.');
					if (dot && (!strchr(p,',') || dot < strchr(p,','))) crow = atoi(dot+1);
				}
				for (int d=0; d<3 && !got; d++) {
					RDialog* pd = g_bobActiveFP->pdial[d];
					if (pd && pd->bob_ctrl_point_tree(cid, ccol, crow, &cx, &cy)) got=true;
				}
				if (got) { seq++; fprintf(stderr,"[frontend] autoclick step #%d:%d.%d -> (%d,%d)\n", cid, ccol, crow, cx, cy); }
				else fprintf(stderr,"[frontend] autoclick step #%d:%d.%d -- control not drawn yet (or no such row), retrying\n", cid, ccol, crow);
			}
			else if (p && (*p=='H' || *p=='G')) {
				extern int bob_mpcamp_hostpack;
				static unsigned long hg_log = 0;
				bool ok = (*p=='H') ? bob_mpcamp_hostpack >= 0 : bob_mpcamp_guest_hostpack >= 0;
				if (ok) { seq++; fprintf(stderr,"[frontend] autoclick step %c: done\n", *p); }
				else if (timeGetTime() - hg_log > 10000) { hg_log = timeGetTime();
					fprintf(stderr,"[frontend] autoclick step %c: waiting for the host's flight\n", *p); }
			}
			else if (p && *p=='S') {
				static unsigned long s_try = 0, s_log = 0;
				unsigned long now = timeGetTime();
				FullScreen* cs = g_bobActiveFP ? g_bobActiveFP->m_currentscreen : 0;
				bool rr = cs == &RFullPanelDial::readyroomhostqmission || cs == &RFullPanelDial::readyroomguestqmission
				       || cs == &RFullPanelDial::readyroomhostqmissionred || cs == &RFullPanelDial::readyroomguestqmissionred
				       || cs == &RFullPanelDial::readyroomhostcampaign || cs == &RFullPanelDial::readyroomguestcampaign
				       || cs == &RFullPanelDial::readyroomhostcampaignred || cs == &RFullPanelDial::readyroomguestcampaignred;
				if (_DPlay.GameType <= DPlay::TEAMPLAY && _DPlay.PlayerCreated) { seq++; fprintf(stderr,"[frontend] autoclick step S: a match, no seat to take\n"); }
				else if (now - s_try >= 2000) {
					s_try = now;
					int r = bob_mp_take_seat();
					if (r == 1) { seq++; fprintf(stderr,"[frontend] autoclick step S: seated\n"); }
					else if (r < 0 && rr && g_bobMenuN > 1
					         && (_DPlay.GameType != DPlay::COMMSCAMPAIGN || _DPlay.Host || bob_mpcamp_guest_hostpack >= 0)) {
						cx=g_bobMenuRect[1].x+g_bobMenuRect[1].w/2; cy=g_bobMenuRect[1].y+g_bobMenuRect[1].h/2; got=true;
						fprintf(stderr,"[frontend] autoclick step S: Frag\n");
					}
					else if (now - s_log > 10000) { s_log = now;
						fprintf(stderr,"[frontend] autoclick step S: waiting (frag=%d ready room=%d type=%d host's flight=%d)\n", r >= 0, (int)rr, (int)_DPlay.GameType, bob_mpcamp_guest_hostpack); }
				}
			}
			else if (p && *p=='a') {
				static unsigned long a_log = 0;
				int need = atoi(p+1); if (need < 1) need = 1;
				_DPlay.CountPlayers(false);
				bool ok = (int)_DPlay.CurrPlayers >= need && _DPlay.AllPlayersHaveSlots();
				if (ok) { seq++; fprintf(stderr,"[frontend] autoclick step a%d: %d player(s), all seated\n", need, (int)_DPlay.CurrPlayers); }
				else if (timeGetTime() - a_log > 5000) { a_log = timeGetTime();
					fprintf(stderr,"[frontend] autoclick step a%d: waiting (%d player(s), all seated=%d)\n", need, (int)_DPlay.CurrPlayers, (int)_DPlay.AllPlayersHaveSlots()); }
			}
			else if (p && *p=='p') {
				static unsigned long p_log = 0, p_ok = 0;
				int need = atoi(p+1); if (need < 1) need = 1;
				_DPlay.CountPlayers(false);
				bool rr = true;
				for (int n = 0; n < MAXPLAYERS; n++)
					if (DPlay::H2H_Player[n].status != DPlay::CPS_NONE && DPlay::H2H_Player[n].status != DPlay::CPS_READYROOM) rr = false;
				bool ok = (int)_DPlay.CurrPlayers >= need && rr;
				if (ok && !p_ok) p_ok = timeGetTime();
				if (!ok) p_ok = 0;
				if (ok && timeGetTime() - p_ok >= 3000) { seq++; fprintf(stderr,"[frontend] autoclick step p%d: %d player(s) in the Ready Room\n", need, (int)_DPlay.CurrPlayers); }
				else if (timeGetTime() - p_log > 5000) { p_log = timeGetTime();
					fprintf(stderr,"[frontend] autoclick step p%d: waiting (%d player(s), ready room=%d)\n", need, (int)_DPlay.CurrPlayers, (int)rr); }
			}
			else if (p && *p=='w') {
				static unsigned long w_until = 0;
				unsigned long now = timeGetTime();
				if (!w_until) { w_until = now + 1000ul * (unsigned long)atoi(p+1);
					fprintf(stderr,"[frontend] autoclick step w%d: waiting\n", atoi(p+1)); }
				if (now >= w_until) { w_until = 0; seq++; fprintf(stderr,"[frontend] autoclick step w: done\n"); }
			}
			else if (p && *p) {
				int n=atoi(p);
				int resW = RFullPanelDial::resolutions[g_bobActiveFP->m_currentres];
				if (sideSel && bob_sideselect_centroid(n, resW, &cx, &cy)) { got=true; seq++; }
				else if (g_bobMenuN>0) {
					if(n<0||n>=g_bobMenuN) n=0;
					cx=g_bobMenuRect[n].x+g_bobMenuRect[n].w/2; cy=g_bobMenuRect[n].y+g_bobMenuRect[n].h/2; got=true;
					seq++;
				}
			}
		}
	}
	if (got) {
		bool consumed = false;
		for (int i=0; i<g_bobMenuN; i++)
			if (cx>=g_bobMenuRect[i].x && cx<g_bobMenuRect[i].x+g_bobMenuRect[i].w &&
			    cy>=g_bobMenuRect[i].y && cy<g_bobMenuRect[i].y+g_bobMenuRect[i].h) {
				fprintf(stderr,"[frontend] click (%d,%d) -> menu item %d\n", cx, cy, i);
				g_bobActiveFP->OnSelectRlistbox(i, 0);
				consumed = true;
				break;
			}
		if (!consumed && bob_on_sideselect()) {
			int resW = RFullPanelDial::resolutions[g_bobActiveFP->m_currentres];
			int hit = bob_sideselect_hit(cx, cy, resW);
			if (hit >= 0) {
				fprintf(stderr,"[frontend] click (%d,%d) -> side-select item %d (%s)\n", cx, cy, hit,
					hit==0?"RAF":hit==1?"Luftwaffe":"Cancel");
				g_bobActiveFP->OnSelectRlistbox(hit, hit);
				consumed = true;
			}
		}
		if (!consumed && bobOleDraw())
			for (int d=0; d<3; d++) {
				RDialog* pd = g_bobActiveFP->pdial[d];
				if (pd && pd->bob_click_tree(cx, cy)) {
					fprintf(stderr,"[frontend] click (%d,%d) -> combo cycled (panel %d)\n", cx, cy, d);
					bob_fp_repaint(g_bobActiveFP);
					break;
				}
			}
	}
}

extern "C" int bob_ole_key(int ch, int isText);
extern "C" int bob_fp_key(int ch, int isText)
{
	static int s_on = -1;
	if (s_on < 0) s_on = getenv("BOB_NO_CHAT_KEYS") ? 0 : 1;
	if (!s_on) return 0;
	if (!bobOleDraw() || !g_bobActiveFP) return 0;
	if (!bob_ole_key(ch, isText)) return 0;
	bob_fp_repaint(g_bobActiveFP);
	return 1;
}
#endif
void RFullPanelDial::LaunchMain(FullScreen* startscreen)
{
	CRect rect;
	{

	m_pView->GetClientRect(rect);
	RDialog* dial=RDialog::MakeTopDialog(rect,
								DialBox(FIL_NULL,this,EDGES_NOSCROLLBARS_NODRAGGING)
							);
	GetParent()->BringWindowToTop();
	m_pStartScreen=startscreen;
	LaunchScreen(startscreen);
#if BOB_LINUX
	long lmArt = (long)artnum; int lmRes = m_currentres;
#endif
	UpdateSize();
#if BOB_LINUX
	if (getenv("BOB_FRONTEND") && !bob_title_exit_due(m_currentscreen)) {
		bool lmStale = ((long)artnum != lmArt) || (m_currentres != lmRes);
		if (getenv("BOB_ALWAYS_LAUNCHMAIN_PAINT")) {
			DoPaint(GetDC());
			bob_draw_menu(this, m_currentscreen, resolutions[m_currentres]);
			bob_gdi_present();
			fprintf(stderr, "[frontend] LaunchMain painted artnum=%d res=%d + menu + presented (forced)\n",
				(int)artnum, (int)resolutions[m_currentres]);
		} else if (lmStale) {
			bob_fp_repaint(this);
			fprintf(stderr, "[frontend] LaunchMain repainted artnum=%d res=%d + dials + menu + presented"
				" (UpdateSize moved it from artnum=%ld res=%d)\n",
				(int)artnum, (int)resolutions[m_currentres], lmArt, (int)(lmRes>=0&&lmRes<6?resolutions[lmRes]:0));
		} else {
			fprintf(stderr, "[frontend] LaunchMain: UpdateSize left artnum=%d res=%d unchanged"
				" -- keeping LaunchScreen's full frame\n",
				(int)artnum, (int)resolutions[m_currentres]);
		}
	}
#endif
	}
}

void RFullPanelDial::LaunchDial(RDialog* dial, UINT dialID,FileNum art)
{
	if (pdial[dialID]) 
	{
		pdial[dialID]->PreDestroyPanel();
		pdial[dialID]->DestroyPanel();
	}
	if (art==FIL_NULL)
		art=m_currentscreen->resolutions[m_currentres].artwork;
	pdial[dialID]=AddPanel(dial,
		m_currentscreen->resolutions[m_currentres].dials[dialID].flags & FullScreen::Dial::X2, 
		CRect(	m_currentscreen->resolutions[m_currentres].dials[dialID].X,
				m_currentscreen->resolutions[m_currentres].dials[dialID].Y,
				0,
				m_currentscreen->resolutions[m_currentres].dials[dialID].flags  & FullScreen::Dial::CENTRE
			),
		art,
		EDGES_NOSCROLLBARS_NODRAGGING);
	pdial[dialID]->m_bDrawBackground=pdial[dialID]->m_bDrawBackground||enablepanelselfdrawstate;
}
void RFullPanelDial::LaunchDial(UINT dialID,const DialBox* d)
{
	if (pdial[dialID]) 
	{
		pdial[dialID]->PreDestroyPanel();
		pdial[dialID]->DestroyPanel();
	}
	pdial[dialID]=AddPanel(d,
				m_currentscreen->resolutions[m_currentres].dials[dialID].flags & FullScreen::Dial::X2, 
				CRect(	m_currentscreen->resolutions[m_currentres].dials[dialID].X,
						m_currentscreen->resolutions[m_currentres].dials[dialID].Y,
						0,
						m_currentscreen->resolutions[m_currentres].dials[dialID].flags  & FullScreen::Dial::CENTRE
					)
				);
	pdial[dialID]->m_bDrawBackground=pdial[dialID]->m_bDrawBackground||enablepanelselfdrawstate;
}

FileNum	lastsmacker;

void RFullPanelDial::LaunchSmacker(int dialID,FileNum smackerID)
{
	int	X=	m_currentscreen->resolutions[m_currentres].dials[dialID].X;
	int	Y=	m_currentscreen->resolutions[m_currentres].dials[dialID].Y;
	pleasestartthissmacker=smackerID;
		if (smackerID)
		{
			File_Man.MakeRoomFor(10000000);
			File_Man.MakeRoomFor(-10000000);
			File_Man.DiscardDirList(smackerID);
			Bool exist=File_Man.ExistNumberedFile(smackerID);
#ifdef	BOB_DEMO_VER
			if (!exist)
			{
				pleasestartthissmacker=FIL_NULL;
				PostMessage(WM_SELECTTAB,0,0);
			}
			else
#endif
			{

			WCHAR wFile[MAX_PATH];
		    MultiByteToWideChar( CP_ACP, 0, FILEMAN.namenumberedfile(smackerID), -1, wFile, MAX_PATH );

			HRESULT hr =
				CoCreateInstance(CLSID_FilterGraph, NULL, CLSCTX_INPROC_SERVER, IID_IGraphBuilder, (void **)&pigb);

			if (SUCCEEDED(hr))
			{

				pigb->QueryInterface(IID_IMediaControl, (void **)&pimc);
				pigb->QueryInterface(IID_IMediaEventEx, (void **)&pimex);
				pigb->QueryInterface(IID_IVideoWindow, (void **)&pivw);
				pigb->QueryInterface(IID_IBasicAudio, (void **)&videoAudio);

				hr = pigb->RenderFile(wFile, NULL);

				pivw->put_Owner((OAHWND)m_hWnd);
				pivw->put_WindowStyle(WS_CHILD|WS_CLIPSIBLINGS|WS_CLIPCHILDREN);

				pimex->SetNotifyWindow((OAHWND)m_hWnd, WM_GRAPHNOTIFY, 0);

				if ( smackerID == FIL_VID_INTRO )
				{
					pivw->put_Left( X );
					pivw->put_Top( Y );
				} else
				{	
					pivw->SetWindowPosition(X, Y, videoWidth, videoHeight);	
				}

				if (!SUCCEEDED(hr))
					CloseVideo();

			}


				lastsmacker=smackerID;
				if (m_currentscreen->textlists[0].text==NULL)
					SetCapture();
			}
		}
		else
		{
				CloseVideo();
				lastsmacker=(FileNum)-1;
		}
}
void RFullPanelDial::ChangeSmacker(int dialID,FileNum aviID)
{
	CloseVideo();
	LaunchSmacker(dialID,aviID);
}


void RFullPanelDial::OnTimer(UINT nIDEvent) 
{
	if (nIDEvent==m_timerID)
	{
	}
}

void RFullPanelDial::OnLButtonUp(UINT nFlags, CPoint point) 
{
	if (m_currentscreen && m_currentscreen->textlists[0].text==NULL) 
	{
		OnSelectRlistbox(0,0);
	}

}

int RFullPanelDial::GetCurrentRes()
{
	CRect rect;
	AfxGetMainWnd()->GetWindowRect(rect);
	int bestresX=0;
	int res;
	for (res=0;res<6;res++)
	{
		if (resolutions[res] &&
			rect.Width()>=resolutions[res] && 
			rect.Width()-resolutions[res]<=rect.Width()-resolutions[bestresX])
			bestresX=res;
	}
	int bestresY=0;
	for (res=0;res<6;res++)
	{
		if (resolutions[res] &&
			rect.Height()*4>=resolutions[res]*3 && 
			rect.Height()-resolutions[res]<=rect.Width()-resolutions[bestresY])
			bestresY=res;
	}
	if (resolutions[bestresX]<=resolutions[bestresY]) res = bestresX;
	else res=bestresY;
	if (m_currentscreen)
		if (!m_currentscreen->resolutions[res].artwork)
			return res;
		else{}
	else
		return res;


	if (m_currentscreen)
	{
		if (!m_currentscreen->resolutions[res].artwork) return res;
		while (!m_currentscreen->resolutions[res].artwork || !FILEMAN.existnumberedfile(m_currentscreen->resolutions[res].artwork))
		{
			int currentres=resolutions[res];
			int closestres=0;
			for (int newres=0;newres<6;newres++)
			{
				if (resolutions[newres]<currentres && resolutions[newres]>closestres)
				{
					closestres=resolutions[newres];
					res=newres;
				}
			}
			if (closestres==0)
			{
				return 0;
			}
		}
	}
	return res;
}


void RFullPanelDial::LaunchScreen(FullScreen * pfullscreen)
{
	pleasestartthissmacker=FIL_NULL;
	bool	closedsmack=false;
	if ( pivw )
	{
		CloseVideo();
		closedsmack=true;
	}
	polylist.Clear();
	pdial[0]=pdial[1]=pdial[2]=NULL;
	Invalidate();
	m_currentscreen=pfullscreen;
#if defined(BOB_LINUX)
	if (m_currentres < 0 || m_currentres >= 6)
		m_currentres = GetCurrentRes();
	if (m_currentres < 0 || m_currentres >= 6)
		m_currentres = 0;
#endif
	artnum=pfullscreen->resolutions[m_currentres].artwork;
	PositionRListBox();
	localnote=NULL;
	enablepanelselfdrawstate=false;
	if (m_currentscreen->InitProc) (this->*m_currentscreen->InitProc)();
	enablepanelselfdrawstate=false;
#if BOB_LINUX
	if (bob_title_exit_due(pfullscreen)) return;
	if (getenv("BOB_FRONTEND")) {
		DoPaint(GetDC());
		for (int d=0; d<3; d++) if (pdial[d]) {
			pdial[d]->DoPaint(GetDC());
			if (bobOleDraw()) {
				int ox = m_currentscreen->resolutions[m_currentres].dials[d].X;
				int oy = m_currentscreen->resolutions[m_currentres].dials[d].Y;
				bob_ole_draw_panel((CWnd*)pdial[d], ox, oy);
				bob_fp_draw_nested(pdial[d], ox, oy);
			}
			{ RECT dr = {0,0,0,0}; if (pdial[d]->m_hWnd) pdial[d]->GetWindowRect(&dr);
			  fprintf(stderr, "[frontend]   dial[%d] painted at X=%d Y=%d rect=(%ld,%ld)-(%ld,%ld)\n", d,
				(int)m_currentscreen->resolutions[m_currentres].dials[d].X, (int)m_currentscreen->resolutions[m_currentres].dials[d].Y,
				(long)dr.left, (long)dr.top, (long)dr.right, (long)dr.bottom); }
		}
		bob_draw_menu(this, m_currentscreen, resolutions[m_currentres]);
		if (bobOleDraw())
			bob_ole_replay_panels((CWnd*)pdial[0], (CWnd*)pdial[1], (CWnd*)pdial[2]);
		bob_gdi_present();
		{ if (g_bob_dump_dlg_armed > 0 && --g_bob_dump_dlg_armed == 0) {
			const char* dp = getenv("BOB_DUMP_PATH");
			bob_gdi_dump_to(dp ? dp : "/tmp/bob_dumpdlg.ppm"); } }
		fprintf(stderr, "[frontend] painted screen artnum=%d + dials + menu + presented\n", (int)artnum);
	}
#endif
}

BEGIN_EVENTSINK_MAP(RFullPanelDial, CDialog)
	ON_EVENT(RFullPanelDial, IDC_RLISTBOX, 1 , OnSelectRlistbox, VTS_I4 VTS_I4)
END_EVENTSINK_MAP()

void RFullPanelDial::OnSelectRlistbox(long row, long column) 
{
	int x=max(row,column);
	Bool retval=TRUE;

	FullScreen* nextscreen=m_currentscreen->textlists[x].nextscreen;
	if (m_currentscreen->textlists[x].onselect) 
		retval=(this->*m_currentscreen->textlists[x].onselect)(nextscreen);
	if (retval && nextscreen)
	{
		RDialog* nextchild;

		for (int dialID=0;dialID<3;dialID++)
			if (pdial[dialID])
			{
				pdial[dialID]->PreDestroyPanel();
				pdial[dialID]->DestroyPanel();
				pdial[dialID]=NULL;
			}
		fchild=NULL;
		LaunchScreen(nextscreen);
	}
}

void RFullPanelDial::UpdateSize()
{
	int m_prevresart=m_currentscreen->resolutions[m_currentres].artwork;
	m_currentres=GetCurrentRes();
	int width=resolutions[m_currentres];
	int height=(resolutions[m_currentres]*3)/4;
	if (resolutions[m_currentres]==1280)
		height=1024;
	artnum=m_currentscreen->resolutions[m_currentres].artwork;
	CRect rect;
	AfxGetMainWnd()->GetClientRect(rect);
	if (m_currentscreen->textlists[0].text==NULL && height!=600)
		NOP;
	{
		parent->MoveWindow((rect.Width()-width)/2,(rect.Height()-height)/2,
				width,height);
		MoveWindow(0,0,width,height);
	}
	PositionRListBox();
	for (int x=0;x<3;x++)
	{
		if (pdial[x])
		{
			if (pdial[x]->artnum==m_prevresart)
				pdial[x]->artnum=artnum;
			pdial[x]->MoveWindow(GetDialPosition(pdial[x],x));
			if (m_currentscreen->resolutions[m_currentres].dials[x].flags & FullScreen::Resolutions::Dial::X2) pdial[x]->ScaleDialog(2);
			else pdial[x]->ScaleDialog(1);
		}
	}
}

CRect RFullPanelDial::GetDialPosition(RDialog * dial, UINT dialID)
{
	CRect rect;
	dial->GetClientRect(rect);
	CPoint bottomright=rect.BottomRight();
	rect+=CPoint(m_currentscreen->resolutions[m_currentres].dials[dialID].X,
					 m_currentscreen->resolutions[m_currentres].dials[dialID].Y);
	if (m_currentscreen->resolutions[m_currentres].dials[dialID].flags & FullScreen::Resolutions::Dial::CENTRE)
	{
		bottomright.x/=2;
		bottomright.y/=2;
		rect-=bottomright;
	}
	return rect;
}

void RFullPanelDial::PositionRListBox()
{
	CRListBox* prlistbox;
	prlistbox=GETDLGITEM(IDC_RLISTBOX);
	prlistbox->SetBorder(FALSE);
	prlistbox->Clear();
	int seperation=100;

	if (m_currentscreen->listalign & FullScreen::Align::HORIZ)
	{
		for (int x=0;x<10;x++)
		{
			if (m_currentscreen->textlists[x].text==NULL) break;
			prlistbox->AddColumn(seperation);
			CString string;
			string.LoadString(m_currentscreen->textlists[x].text);
			prlistbox->AddString(string,x);
		}
	}
	else
	{
		prlistbox->AddColumn(100);
		for (int x=0;x<10;x++)
		{
			if (m_currentscreen->textlists[x].text==NULL) break;
			CString string;
			string.LoadString(m_currentscreen->textlists[x].text);
			prlistbox->AddString(string,0);
		}
	}
	prlistbox->Shrink();
	prlistbox->ResizeToFit();
	CRect rect;
	prlistbox->GetClientRect(rect);
	CPoint bottomright=rect.BottomRight();
	CPoint topleft(m_currentscreen->resolutions[m_currentres].ListX,m_currentscreen->resolutions[m_currentres].ListY);
	switch (m_currentscreen->listalign&0xF8)
	{
		case FullScreen::Align::TOP:
			break;
		case FullScreen::Align::BOT:
			bottomright.x/=2;
			bottomright.y/=2;
			rect-=bottomright;
			break;
		case FullScreen::Align::MID:
			topleft.x-=bottomright.x/2;
			rect-=bottomright;
			break;
	}
	switch (m_currentscreen->listalign&0x3)
	{
		case FullScreen::Align::LEFT:
			prlistbox->SetCentred(FALSE);
			break;
		case FullScreen::Align::RIGHT:
			prlistbox->SetCentred(FALSE);
			break;
		case FullScreen::Align::CENTRE:
			prlistbox->SetCentred(TRUE);
			break;
		case FullScreen::Align::ONSPACE:
			prlistbox->SetCentred(FALSE);
			break;
	}
	prlistbox->MoveWindow(topleft.x,topleft.y,bottomright.x,bottomright.y);
}

#ifndef	BOB_DEMO_VER

extern "C" int g_bob_map_active;
Bool RFullPanelDial::LaunchMap(FullScreen*&fs, bool firsttime)
{
	CloseVideo();
	Save_Data.ChangeMode(SaveData::UIR_MAP);
	Node_Data.SetPlayerInfoLevel();
	m_pView->LaunchMap(firsttime);
#if BOB_LINUX
	g_bob_map_active = 1;
	MMC.curracceltype = MMC.ACCEL_PAUSED;
	MMC.curraccelrate = MMC.accelrates[MMC.ACCEL_PAUSED];
	fprintf(stderr,"[map] LaunchMap done -> strategic map active (firsttime=%d, paused)\n", (int)firsttime);
#endif
	return FALSE;
}
#endif

Bool RFullPanelDial::Launch3d(FullScreen*&fs)
{
	CloseVideo();
	return TRUE;
}

CFont* RFullPanelDial::OnGetGlobalFont(int fontnum)
{
	if (m_currentres==-1) m_currentres=GetCurrentRes();
	if (g_AllFonts[fontnum][1])
	{
		if (m_currentres>=3)
			return g_AllFonts[fontnum][3];
		else
			return g_AllFonts[fontnum][m_currentres];
	}
	else if (m_scalingfactor==2) return g_AllFonts[fontnum][3];
	else return g_AllFonts[fontnum][0];
}

void	RFullPanelDial::SetTitleText(bool clear)
{	
	if (clear)
		AfxGetMainWnd()->SetWindowText(RESSTRING(BOB));
	else
	if (Miss_Man.currcampaignnum!=Miss_Man.SCRAMBLECAMPAIGN)
		AfxGetMainWnd()->SetWindowText(RESSTRING(BOB)+": "+LoadResString(IDS_L_SCAMPAIGNSELECT1+Miss_Man.currcampaignnum));
	else
		if (CSQuick1::currquickmiss>=0)
		AfxGetMainWnd()->SetWindowText(RESSTRING(BOB)+": "+LoadResString(CSQuick1::quickmissions[CSQuick1::currquickmiss].missionname));
}

LRESULT RFullPanelDial::WindowProc(UINT message, WPARAM wParam, LPARAM lParam) 
{
	
	return CDialog::WindowProc(message, wParam, lParam);
}

BOOL RFullPanelDial::PreCreateWindow(CREATESTRUCT& cs) 
{
	
	return CDialog::PreCreateWindow(cs);
}

int RFullPanelDial::OnCreate(LPCREATESTRUCT lpCreateStruct) 
{
	if (CDialog::OnCreate(lpCreateStruct) == -1)
		return -1;
	
	return 0;
}

BOOL RFullPanelDial::OnInitDialog() 
{
	CDialog::OnInitDialog();
	
	return TRUE;
}

void RFullPanelDial::OnEnable(BOOL bEnable) 
{
	CDialog::OnEnable(bEnable);
	
}


void RFullPanelDial::OnPaint() 
{
	if (artnum)
		CDialog::OnPaint();
	else
	{
		PAINTSTRUCT paintstruct;
		CDC* pDC;
		pDC=BeginPaint(&paintstruct);
		Rtestsh1::Setup3dStatuses state=Rtestsh1::Start3d(Rtestsh1::S3D_DONEBACK);
		if (state==Rtestsh1::S3D_STOPPED)
		{
			paintstruct.fErase=TRUE;
			CRect rect;
			GetClientRect(rect);
			pDC->FillSolidRect(rect,RGB(0,0,0));
		}
		else
		if (state==Rtestsh1::S3D_STARTSETUP)
		{
			paintstruct.fErase=TRUE;
			CRect rect;
			GetClientRect(rect);
			pDC->FillSolidRect(rect,RGB(0,0,0));
		}
		EndPaint(&paintstruct);
		
	}
	if (pleasestartthissmacker && pimc)
	{
		pimc->Run();
		videoAudio->put_Volume( _Miles.SmackerOn(0) );
	}

	pleasestartthissmacker=FIL_NULL;
}

FileNum RFullPanelDial::OnGetArt()
{
	return artnum;
}


void	RFullPanelDial::ScaleHitAreas(int polygonscale)
{
	polylist.scale=polygonscale/resolutions[m_currentres];
}

void RFullPanelDial::CloseVideo()
{
    if (pivw)
	{
		pivw->put_Visible(OAFALSE);
		pivw->put_Owner(NULL);
		HELPER_RELEASE(pivw)
		ReleaseCapture();;
		_Miles.SmackerOff();
	}

    HELPER_RELEASE(pigb);
    HELPER_RELEASE(pimc);
    HELPER_RELEASE(pimex);
	HELPER_RELEASE(videoAudio);

}

void RFullPanelDial::OnMciDidQuit(int wParam,int lParam)
{
	OnLButtonUp(0, CPoint (0,0));


}

void RFullPanelDial::OnMciNotify(int wParam,int lParam)
{
	LONG		evCode;
	LONG		evParam1;
	LONG		evParam2;
	HRESULT		hr;

	if ( pimex )
		while (SUCCEEDED(pimex->GetEvent(&evCode, &evParam1, &evParam2, 0)))
		{

			hr = pimex->FreeEventParams(evCode, evParam1, evParam2);

			if (EC_COMPLETE == evCode)
			{
				CloseVideo();
				PostMessage(WM_SELECTTAB,0,0);
				break;
			}
		}

}

BOOL RFullPanelDial::OnCommand(WPARAM wParam, LPARAM lParam) 
{
	return CDialog::OnCommand(wParam, lParam);
}

BOOL RFullPanelDial::OnCmdMsg(UINT nID, int nCode, void* pExtra, AFX_CMDHANDLERINFO* pHandlerInfo) 
{
	
	return CDialog::OnCmdMsg(nID, nCode, pExtra, pHandlerInfo);
}

BOOL RFullPanelDial::OnNotify(WPARAM wParam, LPARAM lParam, LRESULT* pResult) 
{
	
	return CDialog::OnNotify(wParam, lParam, pResult);
}

BOOL RFullPanelDial::PreTranslateMessage(MSG* pMsg) 
{
	
	return CDialog::PreTranslateMessage(pMsg);
}

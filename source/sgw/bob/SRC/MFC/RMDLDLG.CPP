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

#if defined(BOB_LINUX)
#include "bob_mfc_pre.h"
#endif
#include "STDAFX.H"
#include "MIG.H"
#if defined(BOB_LINUX)
class ViewPoint;
#include "WORLDINC.H"
#include "RANGES.H"
#include "PACKAGE.H"
#include "MISSMAN2.H"
#include "NODEBOB.H"
#include "bob_mfc_post.h"
#endif
#include "RMDLDLG.H"
#include "MESSAGES.H"
#include "FILEMAN.H"
#include "MIGVIEW.H"
#include "UIICONS.H"

#ifdef _DEBUG
#ifndef THIS_FILE_DEFINED
#undef THIS_FILE
static char THIS_FILE[] = __FILE__;
#endif
#endif
extern CFont* (g_AllFonts[][4]);
extern CDC g_OffScreenDC;

RMdlDlg::RMdlDlg(CWnd* pParent )
	: CDialog(RMdlDlg::IDD, pParent)
{
	m_pfileblock=NULL;
	m_lbuttondown=FALSE;
}


void RMdlDlg::DoDataExchange(CDataExchange* pDX)
{
	CDialog::DoDataExchange(pDX);
	DDX_Control(pDX,IDC_OK,m_IDC_OK);
	DDX_Control(pDX,IDC_CANCEL,m_IDC_CANCEL);
	DDX_Control(pDX,IDJ_TITLE,m_IDJ_TITLE);

	DDX_Control(pDX,IDC_RETRY,m_IDC_RETRY);
	DDX_Control(pDX,IDC_MESSAGE_TEXT,m_IDC_MESSAGE_TEXT);
}


BEGIN_MESSAGE_MAP(RMdlDlg, CDialog)
	ON_WM_PAINT()
	ON_WM_LBUTTONDOWN()
	ON_WM_MOUSEMOVE()
	ON_WM_LBUTTONUP()
	ON_MESSAGE( WM_GETARTWORK, OnGetArt)
	ON_MESSAGE( WM_GETXYOFFSET, OnGetXYOffset)
	ON_MESSAGE( WM_GETGLOBALFONT, OnGetGlobalFont)
	ON_MESSAGE( WM_GETFILE, OnGetFile)
	ON_MESSAGE( WM_RELEASELASTFILE, OnReleaseLastFile)
	ON_MESSAGE( WM_GETX2FLAG, OnGetX2Flag)
	ON_MESSAGE( WM_GETOFFSCREENDC, OnGetOffScreenDC)
	ON_MESSAGE( WM_GETHINTBOX, OnGetHintBox)
	ON_MESSAGE( WM_PLAYSOUND, OnPlaySound)
	ON_MESSAGE( WM_GETCOMBODIALOG, OnGetComboDialog)
	ON_MESSAGE( WM_GETCOMBOLISTBOX, OnGetComboListbox)
	ON_MESSAGE( WM_GETSTRING, OnGetString)
	ON_MESSAGE( WM_ACTIVEXSCROLL, OnActiveXScroll)
	ON_WM_ERASEBKGND()
END_MESSAGE_MAP()

#if defined(BOB_LINUX)
LRESULT RMdlDlg::OnCommandHelp(WPARAM, LPARAM) { return 0; }
#endif

#define	 DIALCLASS	RMdlDlg
#pragma warnmsg("Windows message functions:")
#include	"RDIALMSG.CPP"
#undef	 DIALCLASS


FileNum RMdlDlg::OnGetArt()
{
	return m_artnum;
}

long RMdlDlg::OnGetXYOffset()
{
	return 0;
}

void RMdlDlg::OnActiveXScroll(int,int)
{
}

BEGIN_EVENTSINK_MAP(RMdlDlg, CDialog)
	ON_EVENT(RMdlDlg, IDC_OK, 1 , OnClickedOk, VTS_NONE)
	ON_EVENT(RMdlDlg, IDC_RETRY, 1 , OnClickedRetry, VTS_NONE)
	ON_EVENT(RMdlDlg, IDC_CANCEL, 1 , OnClickedCancel, VTS_NONE)
END_EVENTSINK_MAP()

void RMdlDlg::OnClickedOk() 
{
	EndDialog(0);
}

void RMdlDlg::OnClickedRetry() 
{
	EndDialog(2);
}

void RMdlDlg::OnClickedCancel() 
{
	EndDialog(1);
}

BOOL RMdlDlg::OnInitDialog() 
{
	CDialog::OnInitDialog();
	float yfactor=96.0f/RDialog::fontdpi;
	float xfactor=yfactor;
	if (xfactor!=1.0f)
		xfactor*=0.94f;
	CRect rect;
	CRect parentrect;
	CWnd* pControl;
	pControl=GetTopWindow();
	GetClientRect(parentrect);
	ClientToScreen(parentrect);
	while (pControl)
	{
		pControl->GetWindowRect(rect);
		rect-=parentrect.TopLeft();
		rect.right*=xfactor;
		rect.bottom*=yfactor;
		rect.left*=xfactor;
		rect.top*=yfactor;
		pControl->MoveWindow(rect);
		pControl=pControl->GetNextWindow();
	}
	CRect rect2;
	GetClientRect(rect2);
	rect2.right*=xfactor;
	rect2.bottom*=yfactor;

	CRButton* rbutton;
	CRStatic* rstatic;
	CString string;
	rbutton=GETDLGITEM(IDJ_TITLE);
	rbutton->SetString(m_TitleID);
	rstatic=GETDLGITEM(IDC_MESSAGE_TEXT);
	rstatic->SetString(m_MessageID);
	rbutton=GETDLGITEM(IDC_OK);
	if (m_Button0ID)
	{
		string.LoadString(m_Button0ID);
		rbutton->SetString(string);
	}
	else
		rbutton->ShowWindow(SW_HIDE);
	rbutton=GETDLGITEM(IDC_CANCEL);
	if (m_Button1ID)
	{
		string.LoadString(m_Button1ID);
		rbutton->SetString(string);
	}
	else
		rbutton->ShowWindow(SW_HIDE);
	rbutton=GETDLGITEM(IDC_RETRY);
	if (m_Button2ID)
	{
		string.LoadString(m_Button2ID);
		rbutton->SetString(string);
	}
	else
		rbutton->ShowWindow(SW_HIDE);
	GetDesktopWindow()->GetWindowRect(rect);
	MoveWindow((rect.Width()-rect2.Width())/2,(rect.Height()-rect2.Height())/2,rect2.Width(),rect2.Height());
	return TRUE;
}

void RMdlDlg::OnPaint() 
{
	PAINTSTRUCT paintstruct;
	CDC* pDC;
	pDC=this->BeginPaint(&paintstruct);
	paintstruct.fErase=TRUE;
	BYTE* pData;
	if (m_artnum)
	{
		fileblock picture(m_artnum);
		pData=(BYTE*)getdata(picture);
		if (pData[0]=='B' && pData[1]=='M')
		{
			BITMAPFILEHEADER* pFile=(BITMAPFILEHEADER*)pData;
			BITMAPINFO* pInfo=(BITMAPINFO*)(pData+sizeof(BITMAPFILEHEADER));
			pData+=pFile->bfOffBits;
			long offsets=OnGetXYOffset();
			SetDIBitsToDevice(pDC->m_hDC,short(offsets & 0x0000FFFF),short((offsets & 0xFFFF0000)>>16),pInfo->bmiHeader.biWidth, pInfo->bmiHeader.biHeight,
				0,0,0,pInfo->bmiHeader.biHeight,pData,pInfo,DIB_RGB_COLORS);
		}
	}
	this->EndPaint(&paintstruct);
}

void RMdlDlg::OnLButtonDown(UINT nFlags, CPoint point) 
{
	m_point=point;	
	m_lbuttondown=TRUE;
	SetCapture();
	CDialog::OnLButtonDown(nFlags, point);
}

void RMdlDlg::OnMouseMove(UINT nFlags, CPoint point) 
{
	if (m_lbuttondown)
	{
		CRect rect;
		GetWindowRect(rect);
		rect+=point-m_point;
		MoveWindow(rect);
	}
	CDialog::OnMouseMove(nFlags, point);
}

void RMdlDlg::OnLButtonUp(UINT nFlags, CPoint point) 
{
	m_lbuttondown=FALSE;
	ReleaseCapture();
	CDialog::OnLButtonUp(nFlags, point);
}

BOOL RMdlDlg::OnEraseBkgnd(CDC* pDC) 
{
	return TRUE;
}

#if defined(BOB_LINUX)
extern "C" {
void  bob_modal_set_at(void* dlg, int ox, int oy, int w, int h);
void  bob_modal_pump(void);
void  bob_gdi_present(void);
void  bob_gdi_screen_size(int* w, int* h);
int   bob_ole_draw_panel(CWnd*, int, int);
int   bob_gdi_dump_to(const char*);
void  bob_gdi_setdibits_origin(int x, int y);
void  bob_gdi_get_setdibits_origin(int* x, int* y);
void  bob_gdi_setdibits_clip(int x0, int y0, int x1, int y1);
void  bob_gdi_get_setdibits_clip(int* x0, int* y0, int* x1, int* y1);
int   bob_dlg_dialog_size(int dlgId, int* w, int* h);
}

extern "C" int bob_modal_take_esc(void);
#include "bob_screens.h"
#include <string>
extern "C" int bob_scr_is_lw(void);
extern "C" const char* g_bob_present_what;
static RMdlDlg* g_bobMbDlg = NULL;
static int g_bobMbState = 0;
static int bobMbAlive(void) { return g_bobMbDlg != NULL; }
static void bobMbOk(const char* action)
{
	int n = !strcmp(action, "b0") ? 0 : !strcmp(action, "b1") ? 1 : 2;
	fprintf(stderr, "[screens] msgbox: answer %s -> the box's button %d\n", action, n); fflush(stderr);
	g_bobMbState = 2;
	if (g_bobMbDlg) g_bobMbDlg->EndDialog(n);
}
static int bobMbAsk(RMdlDlg* d)
{
	if (!bob_scr_wanted() || (getenv("BOB_NO_PLAIN_MSGBOX") && !bob_plain_only())) return 0;
	std::string j = "{\"side\":"; bob_scr_str(j, bob_scr_is_lw() ? "lw" : "raf");
	j += ",\"title\":"; bob_scr_str(j, (LPCTSTR)d->m_TitleID);
	j += ",\"text\":"; bob_scr_str(j, (LPCTSTR)d->m_MessageID);
	j += ",\"buttons\":[";
	const UINT ids[3] = { d->m_Button0ID, d->m_Button1ID, d->m_Button2ID };
	std::string acts, labels;
	for (int i = 0; i < 3; i++) {
		if (!ids[i]) continue;
		CString l = LoadResString(ids[i]);
		if (!acts.empty()) { j += ','; acts += ','; labels += " / "; }
		char k[4] = { 'b', (char)('0' + i), 0, 0 };
		j += "{\"key\":\""; j += k; j += "\",\"label\":"; bob_scr_str(j, (LPCTSTR)l); j += '}';
		acts += k; labels += (LPCTSTR)l;
	}
	if (acts.empty() && bob_plain_only()) { j += "{\"key\":\"b2\",\"label\":\"OK\"}"; acts = "b2"; labels = "OK"; }
	j += "]}";
	if (acts.empty()) return 0;
	acts += ",esc";
	g_bobMbDlg = d; g_bobMbState = 1;
	if (!bob_scr_open_over("msgbox", j.c_str(), bob_scr_timeout_env(600), acts.c_str(), bobMbOk, bobMbAlive)) { g_bobMbDlg = NULL; g_bobMbState = 0; return 0; }
	fprintf(stderr, "[screens] msgbox: sent \"%s\" \"%.80s\" buttons %s\n", (LPCTSTR)d->m_TitleID, (LPCTSTR)d->m_MessageID, labels.c_str()); fflush(stderr);
	return 1;
}
int RMdlDlg::DoModal()
{
	Create(RMdlDlg::IDD, m_pBobParent);

	int sw = 800, sh = 600;
	bob_gdi_screen_size(&sw, &sh);
	int dluW = 272, dluH = 104;
	bob_dlg_dialog_size(RMdlDlg::IDD, &dluW, &dluH);
	const int dw = dluW * 6 / 4;
	const int dh = dluH * 13 / 8;
	int ox = (sw - dw) / 2; if (ox < 0) ox = 0;
	int oy = (sh - dh) / 2; if (oy < 0) oy = 0;
	static int noClip = -1;
	if (noClip < 0) noClip = getenv("BOB_NO_MODAL_CLIP") ? 1 : 0;
	fprintf(stderr, "[modal] template %dx%d DLU -> %dx%d px at (%d,%d)%s\n",
		dluW, dluH, dw, dh, ox, oy, noClip ? " (clip DISABLED)" : "");

	m_bobModalDone = 0;
	m_bobModalResult = 2;
	bob_modal_set_at(this, ox, oy, dw, dh);
	int bobPlain = bobMbAsk(this);

	int guard = 0;
	const int BOB_MODAL_MAX_ITERS = 200000;
	extern void bob_modal_service_comms(void);
	unsigned long modal_t0 = timeGetTime(), modal_svc = 0;
	const char* modal_auto = getenv("BOB_MODAL_AUTO");
	while (!m_bobModalDone && ++guard < BOB_MODAL_MAX_ITERS)
	{
		bob_modal_pump();
		if (timeGetTime() - modal_svc > 50) { modal_svc = timeGetTime(); bob_modal_service_comms(); }
		if (bob_modal_take_esc()) { fprintf(stderr, "[modal] Esc: closed (answer %d)\n", m_bobModalResult); break; }
		if (modal_auto && timeGetTime() - modal_t0 > (unsigned long)atoi(modal_auto)) {
			fprintf(stderr, "[modal] BOB_MODAL_AUTO: dismissed after %s ms (answer %d)\n", modal_auto, m_bobModalResult);
			break;
		}
		if (!bobPlain && g_bobMbState == 0 && bob_scr_wanted() && (!bob_scr_busy() || bob_plain_only()) && guard % 25 == 0) bobPlain = bobMbAsk(this);
		if (bobPlain && g_bobMbState == 1 && bob_plain_only() && !bob_scr_has("msgbox")) {
			g_bobMbState = 0; bobPlain = 0;
			fprintf(stderr, "[screens] msgbox: the plain screen ended unanswered; asked again\n"); fflush(stderr);
		}
		if (bobPlain && g_bobMbState == 1 && !bob_plain_only() && strcmp(bob_scr_open_name(), "msgbox")) {
			g_bobMbState = 3; bobPlain = 0;
			fprintf(stderr, "[screens] msgbox: the plain screen ended unanswered; the game's own box\n"); fflush(stderr);
		}
		if (bobPlain && g_bobMbState == 1) continue;
		if (bobPlain && g_bobMbState == 2) continue;
		int sox = 0, soy = 0, cx0 = 0, cy0 = 0, cx1 = 0, cy1 = 0;
		if (!noClip) {
			bob_gdi_get_setdibits_origin(&sox, &soy);
			bob_gdi_get_setdibits_clip(&cx0, &cy0, &cx1, &cy1);
			bob_gdi_setdibits_origin(ox, oy);
			bob_gdi_setdibits_clip(ox, oy, ox + dw, oy + dh);
		}
		OnPaint();
		if (!noClip) {
			bob_gdi_setdibits_origin(sox, soy);
			bob_gdi_setdibits_clip(cx0, cy0, cx1, cy1);
		}
		bob_ole_draw_panel(this, ox, oy);
		{ static std::string what; what = std::string("message box \"") + (LPCTSTR)m_TitleID + "\""; g_bob_present_what = what.c_str(); }
		bob_gdi_present();
		{ const char* ms = getenv("BOB_MODAL_SHOT");
		  if (ms && guard == 20) bob_gdi_dump_to(ms); }
	}
	if (guard >= BOB_MODAL_MAX_ITERS)
		fprintf(stderr, "[modal] dismissal never arrived after %d iterations -> Cancel\n", guard);
	if (g_bobMbState == 1) { bob_scr_withdraw_named("msgbox"); fprintf(stderr, "[screens] msgbox: the game answered first (%d); the plain screen is withdrawn\n", m_bobModalResult); fflush(stderr); }
	g_bobMbDlg = NULL; g_bobMbState = 0;

	bob_modal_set_at(0, 0, 0, 0, 0);
	return m_bobModalResult;
}
#endif

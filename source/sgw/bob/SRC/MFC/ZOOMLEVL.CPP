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
#include "ZOOMLEVL.H"

float ZoomLevel::zoomLevel[16]={	0.25,	0.5,	1,		2,
									4,		6,		8,		10,
									15,		20,		30,		40,
									50,		60,		80,		100};


#ifdef _DEBUG
#ifndef THIS_FILE_DEFINED
#undef THIS_FILE
static char THIS_FILE[] = __FILE__;
#endif
#endif

RDialog*	ZoomLevel::Make()
{
	return
		MakeTopDialog(::Place(POSN_CENTRE,POSN_CENTRE),
			DialBox(FIL_D_BLANK,new ZoomLevel())
			);
}


ZoomLevel::ZoomLevel(CWnd* pParent )
	: RowanDialog(ZoomLevel::IDD, pParent)
{
}


void ZoomLevel::DoDataExchange(CDataExchange* pDX)
{
	CDialog::DoDataExchange(pDX);
	DDX_Control(pDX, IDC_RSPINBUT_DEFAULTZOOM, m_IDC_RSPINBUT_DEFAULTZOOM);
	DDX_Control(pDX, IDC_RSPINBUT_SECONDZOOM, m_IDC_RSPINBUT_SECONDZOOM);
}


BEGIN_MESSAGE_MAP(ZoomLevel, CDialog)
END_MESSAGE_MAP()

BEGIN_EVENTSINK_MAP(ZoomLevel, CDialog)
	ON_EVENT(ZoomLevel, IDC_RSPINBUT_SECONDZOOM, 1 , OnTextChangedRspinbutSecondzoom, VTS_BSTR VTS_I2)
	ON_EVENT(ZoomLevel, IDC_RSPINBUT_DEFAULTZOOM, 1 , OnTextChangedRspinbutDefaultzoom, VTS_BSTR VTS_I2)
END_EVENTSINK_MAP()

BOOL ZoomLevel::OnInitDialog() 
{
	CDialog::OnInitDialog();
	

	CRSpinBut* spinbut;
	int index;

	spinbut=GETDLGITEM(IDC_RSPINBUT_DEFAULTZOOM);
	FillSpin(spinbut);
	index = FindIndex(Save_Data.defaultzoom);
	spinbut->SetIndex(index);

	spinbut=GETDLGITEM(IDC_RSPINBUT_SECONDZOOM);
	FillSpin(spinbut);
	index = FindIndex(Save_Data.secondzoom);
	spinbut->SetIndex(index);
#if defined(BOB_LINUX)
	BobScrOpen();
#endif

	
	return TRUE;
}

int	 ZoomLevel::FindIndex(float zoom)
{
	int retval = 0;
	int i = 0;
	float diff = 100;
	float tdiff;
	while (i <16)
	{
		tdiff = zoomLevel[i] - zoom;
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

void ZoomLevel::FillSpin(CRSpinBut* spinbut)
{
	spinbut->Clear();
	CString string;
	for (int i=0;i<16;i++)
	{
		string = CSprintf("%5.2f",zoomLevel[i]);
		spinbut->AddString(string);
	}

}

void ZoomLevel::OnTextChangedRspinbutSecondzoom(LPCTSTR text, short index) 
{
	m_pView->m_zoom =
		Save_Data.secondzoom = 
			zoomLevel[index];	
	RDialog::m_pView->OnZoom();

	
}

void ZoomLevel::OnTextChangedRspinbutDefaultzoom(LPCTSTR text, short index) 
{
	m_pView->m_zoom =
		Save_Data.defaultzoom = 
			zoomLevel[index];	
	RDialog::m_pView->OnZoom();
}

#if defined(BOB_LINUX)
#include "BOBSCRMAP.H"
static ZoomLevel* g_bobZoom = NULL;
static int bobZoomAlive(void) { return g_bobZoom != NULL && MiscToolBar().LoggedChild(CMiscToolbar::ZOOMLEVEL) != NULL; }
static std::string bobZoomJson(void) { return bobZoomAlive() ? g_bobZoom->BobScrJson() : std::string(); }
static void bobZoomClose(void)
{
	int a = bobZoomAlive();
	g_bobZoom = NULL;
	if (a) MiscToolBar().CloseLoggedChild(CMiscToolbar::ZOOMLEVEL);
	bsLog("zoomlevel: closed by the player -> the toolbar's own close", "");
}
static void bobZoomEvent(void)
{
	if (!bobZoomAlive()) return;
	if (bob_scr_event_str("kind") != "set") { bsLog("zoomlevel: unknown event ignored", bob_scr_event_str("kind")); return; }
	g_bobZoom->BobScrSet(bob_scr_event_str("key").c_str(), bob_scr_event_int("value", -1));
}
std::string ZoomLevel::BobScrJson()
{
	bool lw = RFullPanelDial::gameside == RFullPanelDial::SIDE_LW;
	std::string z[16];
	const char* o[16];
	for (int i = 0; i < 16; i++) { z[i] = bsS(CSprintf("%5.2f", zoomLevel[i])); o[i] = z[i].c_str(); }
	BobScrForm f;
	f.begin(lw ? "lw" : "raf", true, bsS(GetDateName((int)MMC.currdate, DATE_LONG)).c_str(), "Zoom Level",
	        "The map's two zooms: Zoom in or out switches between them. A change shows on the map at once.");
	f.section("Zoom");
	f.choice("defaultzoom", "Default zoom", FindIndex(Save_Data.defaultzoom), o, 16);
	f.choice("secondzoom", "Second zoom", FindIndex(Save_Data.secondzoom), o, 16);
	char now[32]; snprintf(now, sizeof now, "%.2f", RDialog::m_pView ? (double)RDialog::m_pView->m_zoom : 0.0);
	f.info("The map now", now);
	return f.end();
}
void ZoomLevel::BobScrSet(const char* key, long index)
{
	if (index < 0 || index >= 16) { bsLog("zoomlevel: a value outside the list ignored", bsI(index)); return; }
	bool second = !strcmp(key, "secondzoom");
	if (!second && strcmp(key, "defaultzoom")) { bsLog("zoomlevel: unknown key ignored", key); return; }
	if (second) OnTextChangedRspinbutSecondzoom("", (short)index); else OnTextChangedRspinbutDefaultzoom("", (short)index);
	CRSpinBut* sb = second ? GETDLGITEM(IDC_RSPINBUT_SECONDZOOM) : GETDLGITEM(IDC_RSPINBUT_DEFAULTZOOM);
	if (sb) sb->SetIndex((int)index);
	char v[80]; snprintf(v, sizeof v, "%s index=%ld -> default %.2f second %.2f map %.2f", key, index, (double)Save_Data.defaultzoom,
	                     (double)Save_Data.secondzoom, RDialog::m_pView ? (double)RDialog::m_pView->m_zoom : 0.0);
	bsLog("zoomlevel: set -> the spinner's own handler", v);
}
void ZoomLevel::BobScrOpen()
{
	if (!bob_scr_wanted() || RDialog::m_pView->m_currentpage != 0 || !bob_scr_listed("zoomlevel")) return;
	g_bobZoom = this;
	std::string j = BobScrJson();
	if (bob_scr_open_live("zoomlevel", j, bobZoomClose, bobZoomEvent, bobZoomJson, bobZoomAlive)) bsLog("zoomlevel: sent", bsI((long)j.size()) + " bytes");
	else g_bobZoom = NULL;
}
#endif

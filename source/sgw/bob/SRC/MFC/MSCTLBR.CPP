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
#include "../H/MSCTLBR.H"
#include "MIGVIEW.H"
#include "THUMNAIL.H"
#include "SAVEGAME.H"
#include "PACKAGE.H"
#include "REPLAY.H"

#ifdef _DEBUG
#ifndef THIS_FILE_DEFINED
#undef THIS_FILE
static char THIS_FILE[] = __FILE__;
#endif
#endif

CMiscToolbar::CMiscToolbar(CWnd* pParent )
	: CRToolBar(pParent)
{
}


void CMiscToolbar::DoDataExchange(CDataExchange* pDX)
{
	CRToolBar::DoDataExchange(pDX);
	DDX_Control(pDX,IDC_REPLAY,m_IDC_REPLAY);
	DDX_Control(pDX,IDC_READYROOM,m_IDC_READYROOM);
	for (int id=0;dialids[id];id++)
		DDX_Control(pDX,dialids[id],m_dialids[id]);

}


BEGIN_MESSAGE_MAP(CMiscToolbar, CRToolBar)
	ON_WM_SHOWWINDOW()
END_MESSAGE_MAP()

BEGIN_EVENTSINK_MAP(CMiscToolbar, CRToolBar)
	ON_EVENT(CMiscToolbar, IDC_REPLAY, 1 , OnClickedReplay, VTS_NONE)
	ON_EVENT(CMiscToolbar, IDC_READYROOM, 1 , OnClickedReadyRoom, VTS_NONE)
	ON_EVENT(CMiscToolbar, IDC_THUMBNAIL, 1 , OnClickedThumbnail, VTS_NONE)
	ON_EVENT(CMiscToolbar, IDC_FILES, 1 , OnClickedFiles, VTS_NONE)
	ON_EVENT(CMiscToolbar, IDC_MAPFILTERS, 1 , OnClickedMapfilters, VTS_NONE)
	ON_EVENT(CMiscToolbar, IDC_DIRECTIVETOGGLE, 1 , OnClickedDirectivetoggle, VTS_NONE)
	ON_EVENT(CMiscToolbar, IDC_TOGGLEZOOM, 1 , OnClickedTogglezoom, VTS_NONE)
	ON_EVENT(CMiscToolbar, IDC_ZOOMLEVEL, 1 , OnClickedZoomlevel, VTS_NONE)
END_EVENTSINK_MAP()
int CMiscToolbar::dialids[]={
		IDC_THUMBNAIL, IDC_ZOOMLEVEL,IDC_DIRECTIVETOGGLE,
			IDC_MAPFILTERS,IDC_FILES, NULL, 0};

void CMiscToolbar::OnClickedReplay() 
{
	if (RDialog::m_pView->m_currentpage != 0)
 		return;

	Todays_Packages.SaveBin();
	{
		if (_Replay.badrecord)
			RFullPanelDial::RMessageBox(IDS_BOB,IDS_BADREPLAY,NULL,IDS_OK);
		else
		{
			_Replay.MapPlayback=true;
			RDialog::m_pView->LaunchFullPane(&RFullPanelDial::replaysave,SaveData::UIR_FRAG);
		}
	}
		
}
void CMiscToolbar::OnClickedReadyRoom() 
{
	if (RDialog::m_pView->m_currentpage != 0)
 		return;

	if (_DPlay.UIPlayerType==DPlay::PLAYER_HOST)
		_DPlay.UpdateMission=TRUE;

	FullScreen* fs;
	RFullPanelDial::SelectReadyRoomStatic(fs);
	RDialog::m_pView->LaunchFullPane(fs,SaveData::UIR_FRAG);
		
}

#if defined(BOB_LINUX)
extern "C" void bob_scr_thumbnail_open(void);
#endif
void CMiscToolbar::OnClickedThumbnail() 
{
	if (RDialog::m_pView->m_currentpage != 0)
 		return;

	typedef	HideEdgeControl	EDGE;
	if (!LoggedChild(THUMBNAIL))
	{
		CMIGView::m_thumbnail=new CThumbnail;
		LogChild(THUMBNAIL,
			RDialog::MakeTopDialog(
			Place(POSN_MIN,POSN_MIN),
								DialBox(FIL_NULL,CMIGView::m_thumbnail,Edges(EDGE::ALIGN_MIN + EDGE::ACTIONS_SPLITTER,EDGE::ALIGN_MIN,EDGE::ALIGN_MAX + EDGE::OCCLUDE_INSIDE,EDGE::ALIGN_MAX + EDGE::OCCLUDE_INSIDE))
				)					);
#if defined(BOB_LINUX)
		bob_scr_thumbnail_open();
#endif
	}
	else
		CloseLoggedChild(THUMBNAIL);
}

void CMiscToolbar::ChildDialClosed(int dialnum,RDialog*,int rv)
{
	if (dialids[dialnum] && dialnum!=DIRECTIVESTOGGLE)
	{
		GETDLGITEM(dialids[dialnum])->SetPressed(FALSE);
		if (dialnum==0)
			CMIGView::m_thumbnail=NULL;
	}
}

void CMiscToolbar::OnClickedFiles() 
{
	if (RDialog::m_pView->m_currentpage != 0)
 		return;

	typedef	HideEdgeControl	EDGE; 
	CString	wildcard="*.bs";
	CFiling::selectedfile=Save_Data.lastsavegame;
	if (Todays_Packages.localplayer==NAT_RAF)
		wildcard+="R";
	else
		wildcard+="L";
	if (!LoggedChild(FILES))
	{
		CFiling* bobfiling = new CFiling;
		LogChild(FILES,
			RDialog::MakeTopDialog(Place(POSN_CENTRE,POSN_CENTRE),
								DialList(DialBox(FIL_NULL ,bobfiling,Edges(EDGE::ALIGN_MIN,EDGE::ALIGN_MIN,EDGE::ALIGN_MAX + EDGE::OCCLUDE_INSIDE,EDGE::ALIGN_MAX + EDGE::OCCLUDE_INSIDE)),
									HTabBox(FIL_NULL,IdList(IDS_SAVE,IDS_LOAD),Edges(EDGE::ALIGN_MIN,EDGE::ALIGN_MIN,EDGE::ALIGN_MAX,EDGE::ALIGN_MAX), 
									DialBox(FIL_D_BLANK ,new CLoad(IDDX_SAVE,LSD_SAVE,			FIL_SAVEGAMEDIR,wildcard,CFiling::selectedfile)),
			  						DialBox(FIL_D_BLANK ,new CLoad(IDDX_LOAD,LSD_LOAD_DESELECT,FIL_SAVEGAMEDIR,wildcard,CFiling::selectedfile))
				)					)	)	);
#if defined(BOB_LINUX)
		extern void bob_scr_files_tb(CMiscToolbar*); bob_scr_files_tb(this);
		bobfiling->BobScrOpen(strpbrk((const char*)(LPCTSTR)wildcard, "."));
#endif
	}
	else
		CloseLoggedChild(FILES);
	
}
#if defined(BOB_LINUX)
static CMiscToolbar* g_bobMiscTb = NULL;
int bob_scr_files_alive(void) { return g_bobMiscTb && g_bobMiscTb->LoggedChild(CMiscToolbar::FILES) != NULL; }
void bob_scr_files_close(void) { if (bob_scr_files_alive()) g_bobMiscTb->CloseLoggedChild(CMiscToolbar::FILES); }
void bob_scr_files_tb(CMiscToolbar* t) { g_bobMiscTb = t; }
#endif

void CMiscToolbar::OpenSaveOnly(bool quitafter) 
{
	typedef	HideEdgeControl	EDGE;
	CString	wildcard="*.bs";
	CFiling::selectedfile=Save_Data.lastsavegame;
	if (Todays_Packages.localplayer==NAT_RAF)
		wildcard+="R";
	else
		wildcard+="L";
	if (!LoggedChild(FILES))
		LogChild(FILES,
			RDialog::MakeTopDialog(Place(POSN_CENTRE,POSN_CENTRE),
								DialList(DialBox(FIL_NULL ,new CFiling(true),Edges(EDGE::ALIGN_MIN,EDGE::ALIGN_MIN,EDGE::ALIGN_MAX + EDGE::OCCLUDE_INSIDE,EDGE::ALIGN_MAX + EDGE::OCCLUDE_INSIDE)),
									HTabBox(FIL_NULL,IdList(IDS_QUITSAVE),Edges(EDGE::ALIGN_MIN,EDGE::ALIGN_MIN,EDGE::ALIGN_MAX,EDGE::ALIGN_MAX), 
									DialBox(FIL_D_BLANK ,new CLoad(IDDX_SAVE,LSD_SAVE,			FIL_SAVEGAMEDIR,wildcard,CFiling::selectedfile))
				)					)	)	);
	else
		;
}

void CMiscToolbar::OnShowWindow(BOOL bShow, UINT nStatus) 
{
	CRToolBar::OnShowWindow(bShow, nStatus);

	CRButton*	but = GETDLGITEM(IDC_REPLAY);
	but->SetPressed(FALSE);
	if (RFullPanelDial::incomms)
	{
		but->SetDisabled(true);
		but->SetHintString(RESSTRING(NOTAVAIL));

	}else
	{
		but->SetDisabled(false);
		but->SetHintString(RESSTRING(REPLAY));

	}

  	but = GETDLGITEM(IDC_READYROOM);
	but->SetPressed(FALSE);
	if (!RFullPanelDial::incomms)
	{
		but->SetDisabled(true);
		but->SetHintString(RESSTRING(NOTAVAIL));

	}else
	{
		but->SetDisabled(false);
		but->SetHintString(RESSTRING(READYROOM));

	}
	but = GETDLGITEM(dialids[DIRECTIVESTOGGLE]);
	but->SetPressed(!MMC.directivespopup);
	
		


}

void CMiscToolbar::OnClickedMapfilters() 
{
	if (RDialog::m_pView->m_currentpage != 0)
 		return;

	if (!LoggedChild(MAPFILTERS))
		LogChild(MAPFILTERS,MapFiltersTop::Make()
						);
	else
		CloseLoggedChild(MAPFILTERS);

	
}

void CMiscToolbar::OpenDirectiveResultsToggle(LWDirectivesResults* dirres) 
{
			
	if (LoggedChild(DIRECTIVERESULTS))
		CloseLoggedChild(DIRECTIVERESULTS);
	LogChild(DIRECTIVERESULTS,DirectiveResults::Make(dirres));

}
void CMiscToolbar::OpenEmptyDirectiveResults() 
{
			
	if (LoggedChild(DIRECTIVERESULTS))
		CloseLoggedChild(DIRECTIVERESULTS);
	LogChild(DIRECTIVERESULTS,DirectivesNoResults::Make());

}
void CMiscToolbar::OpenRAFDirectiveResultsToggle(RAFDirectivesResults* dirres) 
{
			
	if (LoggedChild(DIRECTIVERESULTS))
		CloseLoggedChild(DIRECTIVERESULTS);
	LogChild(DIRECTIVERESULTS,RAFDirectiveResults::Make(dirres));

}


void CMiscToolbar::OpenDirectivetoggle(LWDirectivesResults* dirres) 
{
#if defined(BOB_LINUX)
	if (getenv("BOB_TRACE_LWDIR")) {
		RDialog* had = LoggedChild(DIRECTIVES);
		fprintf(stderr, "[lwdir] OpenDirectivetoggle: had=%p -> %s\n",
		        (void*)had, had ? "CLOSE" : "open");
	}
#endif
	if (!LoggedChild(DIRECTIVES))
	{
		RDialog* d = LWDirectives::Make(dirres);
#if defined(BOB_LINUX)
		if (getenv("BOB_TRACE_LWDIR"))
			fprintf(stderr, "[lwdir]   LWDirectives::Make(%p) -> %p\n", (void*)dirres, (void*)d);
#endif
		LogChild(DIRECTIVES,d);
#if defined(BOB_LINUX)
		if (getenv("BOB_TRACE_LWDIR"))
			fprintf(stderr, "[lwdir]   after LogChild: LoggedChild(DIRECTIVES)=%p\n", (void*)LoggedChild(DIRECTIVES));
#endif
	}
	else
		CloseLoggedChild(DIRECTIVES);


}
void CMiscToolbar::OpenRAFDirectivetoggle(RAFDirectivesResults* dirres) 
{
	if (!LoggedChild(DIRECTIVES))
		LogChild(DIRECTIVES,RAFDirectives::Make(dirres)
							);
	else
		CloseLoggedChild(DIRECTIVES);

}
void CMiscToolbar::OnClickedDirectivetoggle() 
{
	if (RDialog::m_pView->m_currentpage != 0)
 		return;

	if	(MMC.directivespopup)
	   MMC.directivespopup = false;
	else
	   MMC.directivespopup = true;
	m_dialids[DIRECTIVESTOGGLE].SetHintString(RESSTRING(DIRECTIVES)+": "+RESLIST(OFF,!MMC.directivespopup));

}

void CMiscToolbar::OnClickedTogglezoom() 
{
	if (RDialog::m_pView->m_currentpage != 0)
 		return;

	float zoomdefault = m_pView->m_zoom	- Save_Data.defaultzoom;
	if (zoomdefault < 0)
		 zoomdefault = -zoomdefault;
	float secondzoom = m_pView->m_zoom	- Save_Data.secondzoom;
	if (secondzoom < 0)
		 secondzoom = -secondzoom;
	if (zoomdefault > secondzoom)
		m_pView->m_zoom = Save_Data.defaultzoom;
	else
		m_pView->m_zoom = Save_Data.secondzoom;

	RDialog::m_pView->OnZoom();
	
}

void CMiscToolbar::OnClickedZoomlevel() 
{
	if (RDialog::m_pView->m_currentpage != 0)
 		return;

 	if (!LoggedChild(ZOOMLEVEL))
		LogChild(ZOOMLEVEL,ZoomLevel::Make()
						);
	else
		CloseLoggedChild(ZOOMLEVEL);


}

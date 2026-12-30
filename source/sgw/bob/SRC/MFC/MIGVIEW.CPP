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
#include "_MFC.H"
#include "MIG.H"
#include "MIGDOC.H"
#include "MIGVIEW.H"
#include	"MYMATH.H"
#include "MYTIME.H"
#include <afxodlgs.h>
#include "MAINFRM.H"
#include "FULLPANE.H"
#include "BFNUMBER.H"
#include	"PERSONS2.H"
#include	"SAVEGAME.H"
#include	"NODE.H"
#include "UIICONS.H"
#include	"MONOTXT.H"
#include	"MILES.H"
#define FIELDOFFSET(type, field)    ((int)(intptr_t)&(((type *)0)->field))

#ifdef _DEBUG
#ifndef	THIS_FILE_DEFINED
#undef THIS_FILE
static char THIS_FILE[] = __FILE__;
#endif
#endif

const FileNum CMIGView::m_MapFiles[32][32]=
{
#include "FRMAP2.H"
}
;

const FileNum CMIGView::m_MapFiles32[16][16]=
{
#include "FRMAP3.H"
}
;

CThumbnail* CMIGView::m_thumbnail=NULL;
extern CFont* g_AllFonts[][4];
extern CDC g_OffScreenDC;

	CObject* PASCAL CMIGView::CreateObject() \
		{ return new CMIGView; } \
	IMPLEMENT_RUNTIMECLASS(CMIGView, CView, 0xFFFF, \
		CMIGView::CreateObject)


BEGIN_MESSAGE_MAP(CMIGView, CView)
	ON_WM_CONTEXTMENU()
	ON_WM_VSCROLL()
	ON_WM_HSCROLL()
	ON_WM_SIZE()
	ON_WM_ERASEBKGND()
	ON_WM_LBUTTONDOWN()
	ON_WM_MOUSEMOVE()
	ON_WM_LBUTTONUP()
	ON_WM_MOVE()
	ON_WM_MOUSEWHEEL()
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
	ON_COMMAND(ID_POPUP_ZOOM_IN, OnZoomIn)
	ON_COMMAND(ID_POPUP_ZOOM_OUT, OnZoomOut)
	ON_COMMAND_RANGE(1000,2000, OnToolBarMenuGrid)
   
END_MESSAGE_MAP()

BEGIN_EVENTSINK_MAP(CMIGView, CView)
	ON_EVENT(CMIGView, 1001, 1 , OnScrollHorzScrollbar, VTS_I4)
	ON_EVENT(CMIGView, 1000, 1 , OnScrollVertScrollbar, VTS_I4)
END_EVENTSINK_MAP()

CMIGView::CMIGView()
{

	m_doIexist=0;
	m_zoom = Save_Data.defaultzoom+0.0001;
	if (m_zoom < ZOOMMIN)
		m_zoom = ZOOMTHRESHOLD2+0.0001;
	m_size.cx=256*4*m_zoom-5;
	m_size.cy=256*4*m_zoom-5;
	m_oldzoom=m_zoom;
	m_LButtonDown=FALSE;
	m_scrollpoint=CPoint(400,800);
	RDialog::m_pView=this;
	m_pfullpane=NULL;
	m_drawing=FALSE;
	m_pfileblock=NULL;
	m_mapdlg.m_view=this;
}

CMIGView::~CMIGView()
{
	Persons4::ShutDownMapWorld();
}

BOOL CMIGView::PreCreateWindow(CREATESTRUCT& cs)
{

	return CView::PreCreateWindow(cs);
}

void CMIGView::OnDraw(CDC* pDC)
{
	CMIGDoc* pDoc = GetDocument();
	ASSERT_VALID(pDoc);

	if (m_currentpage==0)
		m_mapdlg.ShowWindow(SW_SHOW);
	CRect rect;
	GetClientRect(rect);
	pDC->FillSolidRect(rect.right-16,rect.bottom-16,16,16,RGB(0,0,0));
}

BOOL CMIGView::OnPreparePrinting(CPrintInfo* pInfo)
{
	return DoPreparePrinting(pInfo);
}

void CMIGView::OnBeginPrinting(CDC* , CPrintInfo* )
{
}

void CMIGView::OnEndPrinting(CDC* , CPrintInfo* )
{
}

#ifdef _DEBUG
void CMIGView::AssertValid() const
{
	CView::AssertValid();
}

void CMIGView::Dump(CDumpContext& dc) const
{
	CView::Dump(dc);
}

CMIGDoc* CMIGView::GetDocument()
{
	ASSERT(m_pDocument->IsKindOf(RUNTIME_CLASS(CMIGDoc)));
	return (CMIGDoc*)m_pDocument;
}
#endif

void CMIGView::OnInitialUpdate()
{
	m_currentpage=1;
	CRect rect;
	GetClientRect(rect);
	m_mapdlg.Create(CMapDlg::IDD,this);
	m_mapdlg.MoveWindow(0,0,30000,30000);
	m_rVertScrollBar.Create(NULL, WS_VISIBLE | WS_CHILD, CRect(-1,-1,-1,-1), this, 1000);
	m_rHorzScrollBar.Create(NULL, WS_VISIBLE | WS_CHILD, CRect(-1,-1,-1,-1), this, 1001);
	m_rVertScrollBar.SetParentPointer((long)this->m_hWnd);
	m_rHorzScrollBar.SetParentPointer((long)this->m_hWnd);
	m_rHorzScrollBar.SetHorzAlign(TRUE);

	ModifyStyleEx(GetExStyle(),NULL);
}


void CMIGView::OnZoomIn() 
{
	CRect rect;
	GetClientRect(rect);
	m_zoom=m_zoom*2;
	Zoom(CPoint(rect.right/2,rect.bottom/2));
}

void CMIGView::OnZoomOut() 
{
	CRect rect;
	GetClientRect(rect);
	m_zoom=m_zoom/2;
	Zoom(CPoint(rect.right/2,rect.bottom/2));
}

void CMIGView::OnToolBarMenuGrid(UINT nID)
{
#ifndef	BOB_DEMO_VER
	int	toolbarnum=(nID-1000)/10;
	int	toolbaritem=(nID-1000)%10;
	CMainFrame* main=(CMainFrame*)AfxGetMainWnd();
	switch (toolbarnum)
	{
	case 0:
		switch (toolbaritem)
		{
		case 0:		main->m_titlebar.OnClickedDatetime();	break;
		case 1:		main->m_titlebar.OnClickedControl();	break;
		case 2:		main->m_titlebar.OnClickedPause();		break;
		case 3:		main->m_titlebar.OnClickedPlay();		break;
		case 4:		main->m_titlebar.OnClickedFastforward();break;
		}
	break;
	case 1:
		switch (toolbaritem)
		{
		case 0:		main->m_toolbar2.OnClickedAircraftalloc();	break;
		case 1:		main->m_toolbar2.OnClickedBases();			break;
		case 2:		main->m_toolbar2.OnClickedSquaronlist();	break;
		case 3:		main->m_toolbar2.OnClickedWeather();		break;
		case 4:		main->m_toolbar2.OnClickedReview();			break;
		case 5:		main->m_toolbar2.OnClickedPilotdata();		break;
		case 6:		main->m_toolbar2.OnClickedAssetlist();		break;
		case 7:		main->m_toolbar2.OnClickedMissionfolder();	break;
		case 8:		main->m_toolbar2.OnClickedHostileslist();	break;
		}
	break;
	case 2:
		switch (toolbaritem)
		{
		case 0:		main->m_toolbar3.OnClickedThumbnail();		break;
		case 1:		main->m_toolbar3.OnClickedZoomlevel();		break;
		case 2:		main->m_toolbar3.OnClickedTogglezoom();		break;
		case 3:		main->m_toolbar3.OnClickedDirectivetoggle();break;
		case 4:		main->m_toolbar3.OnClickedMapfilters();		break;
		case 5:		main->m_toolbar3.OnClickedFiles();			break;
		case 6:		main->m_toolbar3.OnClickedReplay();			break;
	
		}
	break;
	case 3:
					main->m_reportbar.OnClickedLine1();			break;
	break;
	case 4:
		switch (toolbaritem)
		{
		case 0:	main->WinHelp(IDDT_TITLEBAR,HELP_CONTEXT);		break;
		case 1:	main->WinHelp(IDDT_MAINTOOLBAR,HELP_CONTEXT);	break;
		case 2:	main->WinHelp(IDDT_MISCTOOLBAR,HELP_CONTEXT);	break;
		case 3:	main->WinHelp(IDDT_TELETYPE,HELP_CONTEXT);		break;
		case 4:	main->WinHelp(IDDT_SCALE,HELP_CONTEXT);			break;

		case 9:	main->WinHelp(IDDT_SYSTEM,HELP_CONTEXT);		break;
		}

	break;
	}
#endif
}

bool	CMainFrame::MakeToolMenu(CPoint point,int helpdialindex)
{
		if (point.x == -1 && point.y == -1)
		{
			CRect rect;
			GetClientRect(rect);
			ClientToScreen(rect);

			point = rect.TopLeft();
			point.Offset(5, 5);
		}

	CMenu	menu,secondary;
	menu.CreatePopupMenu();

	secondary.CreatePopupMenu();
	menu.AppendMenu(MF_POPUP|MF_STRING,(UINT_PTR)secondary.m_hMenu,RESSTRING(TIMETOOLBAR));
		secondary.AppendMenu(MF_STRING,1000,RESSTRING(TIMETOOLBAR));
		secondary.AppendMenu(MF_STRING,1001,RESSTRING(SPEEDCONTROL));
		secondary.AppendMenu(MF_STRING,1002,RESSTRING(PAUSE));
		secondary.AppendMenu(MF_STRING,1003,RESSTRING(NORMALTIME));
		secondary.AppendMenu(MF_STRING,1004,RESSTRING(ACCELCONTROL));
	secondary.Detach();
	secondary.CreatePopupMenu();
	if (RFullPanelDial::gameside == RFullPanelDial::SIDE_LW)
	{
		menu.AppendMenu(MF_POPUP|MF_STRING,(UINT_PTR)secondary.m_hMenu,RESSTRING(MAIN));
			secondary.AppendMenu(MF_STRING,1010,RESSTRING(AIRCRAFTALLOC));
			secondary.AppendMenu(MF_STRING,1011,RESSTRING(RESOURCES));
			secondary.AppendMenu(MF_STRING,1012,RESSTRING(GESCHWADERLIST));
			secondary.AppendMenu(MF_STRING,1013,RESSTRING(WEATHER));
			secondary.AppendMenu(MF_STRING,1014,RESSTRING(REVIEW));
			secondary.AppendMenu(MF_STRING,1015,RESSTRING(PILOTINFO));
			secondary.AppendMenu(MF_STRING,1016,RESSTRING(TARGETLIST));
			secondary.AppendMenu(MF_STRING,1017,RESSTRING(MISSIONFOLDER));
	}else
	{
		menu.AppendMenu(MF_POPUP|MF_STRING,(UINT_PTR)secondary.m_hMenu,RESSTRING(MAIN));
			secondary.AppendMenu(MF_STRING,1010,RESSTRING(AIRCRAFTALLOC));
			secondary.AppendMenu(MF_STRING,1011,RESSTRING(RESOURCES));
			secondary.AppendMenu(MF_STRING,1012,RESSTRING(SQUADRONLIST));
			secondary.AppendMenu(MF_STRING,1013,RESSTRING(WEATHER));
			secondary.AppendMenu(MF_STRING,1014,RESSTRING(REVIEW));
			secondary.AppendMenu(MF_STRING,1015,RESSTRING(PILOTINFO));
			secondary.AppendMenu(MF_STRING,1016,RESSTRING(ASSETLIST));
			secondary.AppendMenu(MF_STRING,1017,RESSTRING(MISSIONFOLDER));
			secondary.AppendMenu(MF_STRING,1018,RESSTRING(HOSTILESLIST));

	}
	secondary.Detach();
	secondary.CreatePopupMenu();
	menu.AppendMenu(MF_POPUP|MF_STRING,(UINT_PTR)secondary.m_hMenu,RESSTRING(MAPTOOLS));
		secondary.AppendMenu(MF_STRING,1020,RESSTRING(THUMBNAILMAP));
		secondary.AppendMenu(MF_STRING,1021,RESSTRING(ZOOMLEVEL));
		secondary.AppendMenu(MF_STRING,1022,RESSTRING(ZOOMTOGGLE));
		secondary.AppendMenu(MF_STRING,1023,RESSTRING(DIRECTIVETOGGLE));
		secondary.AppendMenu(MF_STRING,1024,RESSTRING(MAPFILTERS));
		secondary.AppendMenu(MF_STRING,1025,RESSTRING(LOADSAVE));
		secondary.AppendMenu(MF_STRING,1026,RESSTRING(REPLAY));
	secondary.Detach();
	menu.AppendMenu(MF_STRING,1030,RESSTRING(MESSAGES));
	menu.AppendMenu(MF_STRING,1040+(helpdialindex%10),RESSTRING(PHRASE_HELPSHORT));
	CWnd* pWndPopupOwner = this;
	while (pWndPopupOwner->GetStyle() & WS_CHILD)
		pWndPopupOwner = pWndPopupOwner->GetParent();
	menu.TrackPopupMenu(TPM_LEFTALIGN | TPM_RIGHTBUTTON, point.x, point.y,
		pWndPopupOwner);
	return true;
}

void CMIGView::OnZoom() 
{
	CRect rect;
	GetClientRect(rect);
	Zoom(CPoint(rect.right/2,rect.bottom/2));
}

void CMIGView::OnContextMenu(CWnd*, CPoint point)
{
	if (m_currentpage) return;
		if (point.x == -1 && point.y == -1)
		{
			CRect rect;
			GetClientRect(rect);
			ClientToScreen(rect);

			point = rect.TopLeft();
			point.Offset(5, 5);
		}

		CMenu menu;

		VERIFY(menu.LoadMenu(CG_IDR_POPUP_MIG_ALLEY_MFCVIEW));
		CMenu* pPopup=menu.GetSubMenu(0);
		if (m_zoom >= ZOOMMAX)
			pPopup->EnableMenuItem(ID_POPUP_ZOOM_IN,MF_GRAYED | MF_BYCOMMAND);
		else
			pPopup->EnableMenuItem(ID_POPUP_ZOOM_IN,MF_ENABLED | MF_BYCOMMAND);

		if (m_zoom <= ZOOMMIN)
			pPopup->EnableMenuItem(ID_POPUP_ZOOM_OUT,MF_GRAYED | MF_BYCOMMAND);
		else
			pPopup->EnableMenuItem(ID_POPUP_ZOOM_OUT,MF_ENABLED | MF_BYCOMMAND);

		CWnd* pWndPopupOwner = this;
		while (pWndPopupOwner->GetStyle() & WS_CHILD)
			pWndPopupOwner = pWndPopupOwner->GetParent();

		pPopup->TrackPopupMenu(TPM_LEFTALIGN | TPM_RIGHTBUTTON, point.x, point.y,
			pWndPopupOwner);
		CRect rect;
		GetWindowRect(rect);
		m_popupPoint=point-rect.TopLeft();
	
}

void CMIGView::ZoomToUID(UniqueID uid, double zoom)
{
	int px,py;
	ItemBasePtr p;
	p=Persons2::ConvertPtrUID(uid);
	ASSERT(p);
	ScreenXY(p,px,py,0,0);
	CRect rect;
	GetClientRect(rect);
	m_scrollpoint.x=px-rect.right/2;
	m_scrollpoint.y=py-rect.bottom/2;
	m_zoom=zoom;
	Zoom(CPoint(rect.right/2,rect.bottom*3/8));
	m_mapdlg.Invalidate();

}

void	CMIGView::ScreenXY(int wx,int wz,int&px,int&py)
{
	ScreenXY(wx,wz,px,py,	-m_scrollpoint.x,-m_scrollpoint.y);
}
void	CMIGView::ScreenXY(int wx,int wz,int&px,int&py,int scrollx,int scrolly)
{
	px=((wx*m_zoom)/65536)+scrollx;
	py=(1024*m_zoom)-((wz*m_zoom)/65536)+scrolly;
}
void	CMIGView::ScreenXY(ItemBasePtr p,int&px,int&py)
{
	ScreenXY(p,px,py,	-m_scrollpoint.x,-m_scrollpoint.y);
}

static struct	BandPointOffset
{
	UniqueIDBand	b;
	POINT			p;
}	bandpoints[16]={PilotedAcBAND};

static int	nextpoint=0;
void	CMIGView::ScreenXY(Coords3D* w,int&px,int&py,int scrollx,int scrolly)
{
	ScreenXY(w->X,w->Z,px,py,scrollx,scrolly);

}
void	CMIGView::ScreenXY(ItemBasePtr p,int&px,int&py,int scrollx,int scrolly)
{
	if (p->Status.size==AIRSTRUCSIZE)
		ScreenXY(&info_airgrpPtr(*p)->knownposition,px,py,scrollx,scrolly);
	else
		ScreenXY(&p->World,px,py,scrollx,scrolly);
}
int	CMIGView::WorldXY(int& wx,int& wz,int sx,int sy)
{
	wx=((sx+m_scrollpoint.x)*65536.0)/m_zoom;
	wz=65536*1024-((sy+m_scrollpoint.y)*65536.0)/m_zoom;
	return BIGGEST_ICON_RADIUS*65536.0/m_zoom;
}

int	CMIGView::WorldXY(Coords3D& w,int sx,int sy)
{
	return WorldXY((int&)w.X,(int&)w.Z,sx,sy);
}

void CMIGView::LollyOut(CDC* pDC,int x,int y,CString shortname)
{
	if (shortname.GetLength()>3 && (shortname[1]==' ' || shortname[2]==' '))
	{
		CString l1,l2;
		if (shortname[1]==' ')
		{
			l1=shortname.Left(1);
			l2=(const char*)shortname+2;
			if (l2[0]=='(')
				l2=l2.Mid(1,l2.GetLength()-2);
		}
		else
		{
			l1=shortname.Left(2);
			l2=(const char*)shortname+3;
			if (l2[0]=='(')
				l2=l2.Mid(1,l2.GetLength()-2);
		}
		pDC->TextOut(x,y-5,l1);
		pDC->TextOut(x,y+7,l2);


	}
	else
	if (shortname.GetLength()>3 && (shortname[1]=='(' || shortname[2]=='('))
	{
		CString l1,l2;
		if (shortname[1]=='(')
		{
			l1=shortname.Left(1);
			l2=shortname.Mid(2,shortname.GetLength()-3);
		}
		else
		{
			l1=shortname.Left(2);
			l2=shortname.Mid(3,shortname.GetLength()-4);
		}
		pDC->TextOut(x,y-5,l1);
		pDC->TextOut(x,y+7,l2);


	}

	else
		pDC->TextOut(x,y,shortname);


}

void CMIGView::DrawIconExtra(CDC* pDC,int px,int py,IconsUI	f,UniqueID	i, bool hilight)
{
	enum	{LOLYBORDERX=12,LOLYBORDERY=3,
				RAFACX=18,RAFACY=4,RAFALTX=18,RAFALTY=24,
				LWRAIDX=-21,LWRAIDY=6-36,LWACX=-21,LWACY=28-36,LWALTX=-10,LWALTY=50-36
			};

	IconDescUI ICON=f;
	CPoint ICONWH=ICON.WH();
	if (ICONWH.x>40)
	{
		static int	letterspacing[]={11,11,11,11,11} ;
		static int	RAFletterspacing[]={16,16,16,16} ;

		UniqueIDBand b=Persons2::getbandfromUID(i);
		switch (b)
		{
		case	SagBAND:
		{
			px-=m_scrollpoint.x;
			py-=m_scrollpoint.y;
			CFont* oldfont=pDC->SelectObject(OnGetGlobalFont(13));
			pDC->SetBkMode(TRANSPARENT);
			pDC->SetTextAlign(TA_LEFT | TA_TOP | TA_NOUPDATECP);


			int packnum,sqline;
			if (Todays_Packages.GetACSquadEntry(i,packnum,sqline))
			{
				int numsquads=Todays_Packages[packnum].squadlist;
				int	totalac=0,raidline,firstsquadoriginal=0;
				int	sqlinemin;
				{
					raidline = Todays_Packages[packnum].GetRaidIndFromSquadEntry(sqline);
					int	sqlinemin=Todays_Packages[packnum].RaidNumEntriesMinSq(raidline);
					firstsquadoriginal=Todays_Packages[packnum][sqlinemin].numacoriginal;
					int	sqlinemax=Todays_Packages[packnum].RaidNumEntriesMaxSq(raidline);
					for(;sqlinemax>=sqlinemin;sqlinemax--)
						if (Todays_Packages[packnum][sqlinemax].playercansee)
							totalac+=Todays_Packages[packnum][sqlinemax].numacleft;
				}
				if (Todays_Packages[packnum].raidnumentries[raidline].detector)
				{


					if (Todays_Packages[packnum].attackmethod<Profile::AM_LWPACKS)
					{
						CPoint backupmain(px,py);
						IconDescUI	biglolypop(ICON_SQUAREPADDLE);
						py-=ICONWH.y/2;
						CPoint bigqwh=biglolypop.WH();
 						if (Todays_Packages.localplayer==NAT_RAF)
						{
							pDC->SetTextAlign(TA_CENTER | TA_TOP | TA_NOUPDATECP);

							if (hilight)
								pDC->SetTextColor(RGB(0,0,0));
							else
								pDC->SetTextColor(RGB(100,100,100));

							if (Todays_Packages[packnum].RaidNumEntriesMinSq(raidline)==sqline)
								if (numsquads==1)
								{
									px-=ICONWH.x/2;
									{	
										CPoint lolypos(px,py+1-bigqwh.y);
										biglolypop.MaskIcon(pDC,lolypos);
										CString shortname=Node_Data[SquadNum(Todays_Packages[packnum][0].squadnum)].ShortName();
										LollyOut(pDC,lolypos.x+LOLYBORDERX,lolypos.y+LOLYBORDERY,shortname);
										px+=bigqwh.x/3;
									}
									if (firstsquadoriginal<12)
									{
										int acbitssquad=Todays_Packages[packnum].squadlist.AcBitsFirstSquad();
									
										for (int	masknum=ICON_ROUNDPADDLE_R,flightmask=0x7;flightmask<0x1000;flightmask<<=3,masknum++)
										if (acbitssquad&flightmask)
										{

											IconDescUI	smalllolypop=IconsUI(masknum);


											CPoint bigqwh=smalllolypop.WH();
											CPoint lolypos(px,py-bigqwh.y);
											smalllolypop.MaskIcon(pDC,lolypos);
									
											px+=bigqwh.x/3;
										}
									}
								}
								else
								{
									CPoint lolypos(px,py+1-bigqwh.y);
									lolypos.x-=ICONWH.x/2+3;
									{
										biglolypop.MaskIcon(pDC,lolypos);
										CString shortname=Todays_Packages[packnum][0].Squadron().ShortName();
										LollyOut(pDC,lolypos.x+LOLYBORDERX,lolypos.y+LOLYBORDERY,shortname);
										lolypos.x+=bigqwh.x;
									}
									{
										biglolypop.MaskIcon(pDC,lolypos);
										CString shortname=Todays_Packages[packnum][1].Squadron().ShortName();
										LollyOut(pDC,lolypos.x+LOLYBORDERX,lolypos.y+LOLYBORDERY,shortname);
										lolypos.x+=bigqwh.x;
									}
									if (numsquads>2)
									{
										lolypos.x+=8-2*bigqwh.x;
										lolypos.y+=16;
										IconDescUI	biglolypop(ICON_SQUAREPADDLE2);
										{
											biglolypop.MaskIcon(pDC,lolypos);
											CString shortname=Todays_Packages[packnum][2].Squadron().ShortName();
											LollyOut(pDC,lolypos.x+LOLYBORDERX,lolypos.y+LOLYBORDERY,shortname);
											lolypos.x+=bigqwh.x;
										}
										if (numsquads>3)
										{
											biglolypop.MaskIcon(pDC,lolypos);
											CString shortname=Todays_Packages[packnum][3].Squadron().ShortName();
											LollyOut(pDC,lolypos.x+LOLYBORDERX,lolypos.y+LOLYBORDERY,shortname);
											lolypos.x+=bigqwh.x;
										}
									}
									if (numsquads>4)
									{
										lolypos.x+=8-2*bigqwh.x;
										lolypos.y+=16;
										IconDescUI	biglolypop(ICON_SQUAREPADDLE3);
										{
											biglolypop.MaskIcon(pDC,lolypos);
											CString shortname=Todays_Packages[packnum][4].Squadron().ShortName();
											LollyOut(pDC,lolypos.x+LOLYBORDERX,lolypos.y+LOLYBORDERY,shortname);
											lolypos.x+=bigqwh.x;
										}
										if (numsquads>5)
										{
											biglolypop.MaskIcon(pDC,lolypos);
											CString shortname=Todays_Packages[packnum][5].Squadron().ShortName();
											LollyOut(pDC,lolypos.x+LOLYBORDERX,lolypos.y+LOLYBORDERY,shortname);
											lolypos.x+=bigqwh.x;
										}
									}
								}
						}

						pDC->SetTextAlign(TA_LEFT | TA_TOP | TA_NOUPDATECP);

						px=backupmain.x;
						px-=ICONWH.x/2;
						CString	forcesize;
							forcesize.Format("%2i",totalac);
						if (hilight)
							pDC->SetTextColor(RGB(255,0,0));
						else
							pDC->SetTextColor(RGB(255,80,80));

						pDC->ExtTextOut(px+RAFACX,py+RAFACY,0,CRect(0,0,0,0),forcesize,RAFletterspacing);
						info_airgrp* a=Persons2::ConvertPtrUID(i);
						forcesize.Format("%2i",a->knownposition.Y/FT_1000);
						if (hilight)
							pDC->SetTextColor(RGB(255,255,255));
						else
							pDC->SetTextColor(RGB(160,160,160));
						pDC->ExtTextOut(px+RAFALTX,py+RAFALTY,0,CRect(0,0,0,0),forcesize,RAFletterspacing);
					}
					else
					{
						CString	forcesize;
						char* raidletter = Todays_Packages.RaidFormatString(packnum, raidline);
						forcesize.Format(CSprintf(raidletter, Todays_Packages[packnum].raidnumentries[raidline].raidnum));

						if (hilight)
							pDC->SetTextColor(RGB(55,55,55));
						else
							pDC->SetTextColor(RGB(130,130,130));
						pDC->ExtTextOut(px+LWRAIDX,py+LWRAIDY,0,CRect(0,0,0,0),forcesize,letterspacing);
						if (Todays_Packages.localplayer!=NAT_BLUE)
						{
							if (totalac>=100)
								totalac-=totalac%50;
							else
								if (totalac>=20)
									totalac-=totalac%10;
								else
									if (totalac>=5)
										totalac-=totalac%5;
							if (totalac>=1000)
								forcesize.Format("%4i",totalac);
							else
								forcesize.Format("%3i+",totalac);
						}
						else
							forcesize.Format("%3i",totalac);
						if (hilight)
							pDC->SetTextColor(RGB(255,255,255));
						else
							pDC->SetTextColor(RGB(170,170,170));
						pDC->ExtTextOut(px+LWACX,py+LWACY,0,CRect(0,0,0,0),forcesize,letterspacing);
						info_airgrp* a=Persons2::ConvertPtrUID(i);
						forcesize.Format("%2i",a->knownposition.Y/FT_1000);
						pDC->ExtTextOut(px+LWALTX,py+LWALTY,0,CRect(0,0,0,0),forcesize,letterspacing);
 						if (Save_Data.mapfilters[FILT_LWARROWS])
						{
							ANGLES angle=a->knownhdg+ANGLES_180Deg;
							double s,c;
							Math_Lib.high_sin_cos(angle,s,c);
							CPen* oldpen;
							POINT	arrowpoints[3];
	#define ARROW_FIXX 30
	#define ARROW_FIXY 35
	#define ARROW_RAD 25
	#define	ARROW_HEAD 15
	#define	ARROW_HF 6
	#define	ARROW_TAIL 4
							arrowpoints[0].x=px-ARROW_FIXX+c*ARROW_HEAD-s*ARROW_HF;	arrowpoints[0].y=py+ARROW_FIXY+s*ARROW_HEAD+c*ARROW_HF;
							arrowpoints[1].x=px-ARROW_FIXX-c*ARROW_HEAD-s*ARROW_HF;	arrowpoints[1].y=py+ARROW_FIXY-s*ARROW_HEAD+c*ARROW_HF;
							arrowpoints[2].x=px-ARROW_FIXX-s*ARROW_RAD;				arrowpoints[2].y=py+ARROW_FIXY+c*ARROW_RAD;
							int	time=a->knowntime;
							COLORREF arrowcolour=RGB(200,200,200);
							if (MMC.currtime-time<SECSPERMIN*15)
							{
								time/=SECSPERMIN*5;
								time%=3;
								switch (time)
								{
								case 0:	arrowcolour=RGB(255,0,0);	break;
								case 1:	arrowcolour=RGB(230,230,0);	break;
								case 2:	arrowcolour=RGB(0,0,255);	break;
								}

							}

			
							CBrush brush(arrowcolour);
							CBrush* pOldBrush = pDC->SelectObject(&brush);
							CPen newpen1(PS_SOLID,1,arrowcolour);
							oldpen=pDC->SelectObject(&newpen1);
							pDC->Polygon(arrowpoints,3);
							arrowpoints[0].x=px-ARROW_FIXX+c*ARROW_TAIL+s*ARROW_RAD;arrowpoints[0].y=py+ARROW_FIXY+s*ARROW_TAIL-c*ARROW_RAD;
							arrowpoints[1].x=px-ARROW_FIXX-c*ARROW_TAIL+s*ARROW_RAD;arrowpoints[1].y=py+ARROW_FIXY-s*ARROW_TAIL-c*ARROW_RAD;
							pDC->Polygon(arrowpoints,3);
							pDC->SelectObject(oldpen);
							pDC->SelectObject(pOldBrush);
						}
					}
				}
			}
			pDC->SelectObject(oldfont);
		}
		break;
		case	RAF_FighterAFBAND:
		{


		}
		break;
		default:;
		}
	}
}

Campaign::TimeColours	Campaign::TimeColour(int timetotest)
{
	if (timetotest)
	{
		if (currtime-timetotest>SECSPERMIN*15)
			return TC_OLD;
	}
	else
		timetotest=currtime;
	return TimeColours((timetotest/(SECSPERMIN*5))%3);
}

long g_bobIconsBlitted = 0, g_bobIconsSkipped = 0;
void	CMIGView::DrawIcon(CDC* pDC,int px,int py,IconsUI f)
{
	if (f>=0x10000)
	{
		IconDescUI icon(f);
		CPoint wh=icon.WH();
		int dx=wh.x/2,dy=wh.y/2;
		CPoint _mip(px-m_scrollpoint.x-dx,py-m_scrollpoint.y-dy+1);
		icon.MaskIcon(pDC  ,_mip);
		g_bobIconsBlitted++;
	}	   
	else
	{
		g_bobIconsSkipped++;
	}
}				
void	CMIGView::DrawIconText(CDC* pDC,int px,int py,UniqueID u, bool hilight)
{
	CString s;

	IconsUI i =IconsUI( RDialog::m_pView->DrawIconTest( NULL, u, hilight,false));
	if (i)
	{
		s=GetTargName(u,true);
		CSize size=pDC->GetTextExtent(s);
		CPoint iconsize=IconDescUI(i).WH();
		int dx=iconsize.x/2,dy=iconsize.y/2;
		pDC->SetBkMode(OPAQUE);
		if (hilight)
			pDC->SetTextColor(RGB(5,5,55));
		else
			pDC->SetTextColor(RGB(80,80,135));

		COLORREF backcol=RGB(230,230,230),normcol=RGB(80,80,135),hicol=RGB(5,5,55);
		if (u>=SagBAND && u<SagBANDEND)
		{
			info_airgrpPtr ag=Persons2::ConvertPtrUID(u);
			Campaign::TimeColours tc=MMC.TimeColour(ag->knowntime);
			if (ag->knowntime!=ag->lasttime)
				backcol=RGB(0,0,0);
			switch (tc)
			{
			case	Campaign::TC_RED:		normcol=RGB(255,50,50);hicol=RGB(240,0,0);			break;
			case	Campaign::TC_YELLOW:	normcol=RGB(180,180,0);hicol=RGB(140,140,0);		break;
			case	Campaign::TC_BLUE:		normcol=RGB(50,50,255);hicol=RGB(0,0,240);			break;
			case	Campaign::TC_OLD:		normcol=RGB(200,200,200);hicol=RGB(240,240,240);	break;
			}
		}

		pDC->SetBkColor(backcol);
		if (hilight)
			pDC->SetTextColor(hicol);
		else
			pDC->SetTextColor(normcol);
		

		if (dx>15)
			pDC->TextOut(px-m_scrollpoint.x-dx,py-m_scrollpoint.y+dy,s);
		else
			pDC->TextOut(px-m_scrollpoint.x+dx,py-m_scrollpoint.y-dy+2,s);
	}
}

void	CMapDlg::InvalidateIconExtra(int px,int py,ItemBasePtr p,IconsUI i)
{
	IconDescUI ICON=i;
	CPoint ICONWH=ICON.WH();
	if (ICONWH.x>40)
	{
		UniqueIDBand b=Persons2::getbandfromUID(p->uniqueID.count);
		switch (b)
		{
		case	SagBAND:
		{
			int packnum,sqline;
			if (Todays_Packages.localplayer==NAT_RAF)
				if (Todays_Packages.GetACSquadEntry(p->uniqueID.count,packnum,sqline))
				{
					int	raidline=Todays_Packages[packnum].GetRaidIndFromSquadEntry(sqline);

					if (Todays_Packages[packnum].attackmethod<Profile::AM_LWPACKS)
					{
 						IconDescUI	biglolypop(ICON_SQUAREPADDLE);
						ICONWH.x+=biglolypop.WH().x/2;
						py-=ICONWH.y/2;
						InvalidateRect(CRect(px-ICONWH.x/2,py-biglolypop.WH().y,px+ICONWH.x/2+1,py));
					}
					else
					{
 						if (Save_Data.mapfilters[FILT_LWARROWS])
							InvalidateRect(CRect(px-ARROW_FIXX-ARROW_RAD-1,py+ARROW_FIXY-ARROW_RAD-1,px-ARROW_FIXX+ARROW_RAD+1,py+ARROW_FIXY+ARROW_RAD+1));
					}


				}

		}
		default:;
		}
	}
}
void	CMapDlg::InvalidateIcon(int px,int py,IconsUI i)
{
		CPoint iconsize=IconDescUI(i).WH();
		int dx=iconsize.x/2,dy=iconsize.y/2;
		InvalidateRect(CRect(px-dx-1,py-dy-1,px+dx+1,py+dy+1));
}
void	CMapDlg::InvalidateDragIcon(int ox,int oy,int px,int py,IconsUI i)
{
		px=min(ox,px);
		py=min(oy,py);
		ox=max(ox,px);
		oy=max(oy,py);
		CPoint iconsize=IconDescUI(i).WH();
		int dx=iconsize.x/2,dy=iconsize.y/2;
		InvalidateRect(CRect(px-dx,py-dy,ox+dx,oy+dy));
}
void	CMapDlg::InvalidateIconText(CDC* pDC,int px,int py,UniqueID u)
{
	CString s=GetTargName(u,true);
	CSize size=pDC->GetTextExtent(s);
	IconsUI i =IconsUI( RDialog::m_pView->DrawIconTest( NULL, u, false,true));
	if (i)
	{
		CPoint iconsize=IconDescUI(i).WH();
		int dx=iconsize.x/2,dy=iconsize.y/2;
		if (dx>15)
			InvalidateRect(CRect(px-dx,py+dy,px-dx+size.cx,py+dy+1+size.cy+2));
		else
			InvalidateRect(CRect(px,py-dy+1,px+dx+1+size.cx,py-dy+1+size.cy+2));
	}
}
bool	CMapDlg::InsideIcon(IconsUI i,ItemBasePtr p,CPoint mousexy)
{
	int sx,sy;
	RDialog::m_pView->ScreenXY(p,sx,sy);
	CPoint iconsize=IconDescUI(i).WH();
	int dx=iconsize.x/2,dy=iconsize.y/2;
	if  (mousexy.x>sx-dx && mousexy.x<sx+dx && mousexy.y>sy-dy && mousexy.y<sy+dy)
		return true;
	return	InsideIconExtra(i,p,mousexy);
}
bool	CMapDlg::InsideIconExtra(IconsUI i,ItemBasePtr p,CPoint mousexy)
{
	return false;
}
void CMIGView::Zoom(CPoint screenpoint,bool redrawscalebar)
{
	CPoint prevscroll=m_scrollpoint;
	if (m_zoom<ZOOMMIN) m_zoom=ZOOMMIN;
	if (m_zoom>ZOOMMAX) m_zoom=ZOOMMAX;

	if (m_zoom<ZOOMTHRESHOLD3)
		{
			Float newzoom=0.25;
			Float oldzoom=m_zoom;
			while (oldzoom>0.45)
			{
				newzoom*=2;
				oldzoom/=2;
			}
			m_zoom=newzoom;
		}

	CRect rect;
	GetClientRect(rect);

	float oldsizecy = m_size.cy;
	float oldsizecx = m_size.cx;
	m_size.cx=256*4*m_zoom-5;
	m_size.cy=256*4*m_zoom-5;

	if (rect.bottom>m_size.cy&&rect.bottom>m_size.cy)
	{
		double m_zoom1 = m_oldzoom * rect.bottom/oldsizecy;
		double m_zoom2 = m_oldzoom * rect.right/oldsizecx;
		if (m_zoom1>m_zoom2)
			m_zoom1=m_zoom2;
		m_zoom1*=0.5;
		while (m_zoom<m_zoom1)
			m_zoom*=2;

		m_size.cx=256*4*m_zoom-5;
		m_size.cy=256*4*m_zoom-5;

	}

	m_scrollpoint += screenpoint;
	m_scrollpoint = CPoint(m_scrollpoint.x*(m_zoom/m_oldzoom),m_scrollpoint.y*(m_zoom/m_oldzoom));
	m_scrollpoint -= screenpoint;
	if (m_oldzoom!=m_zoom || prevscroll!=m_scrollpoint)
	{
		m_oldzoom=m_zoom;

		m_mapdlg.Invalidate();
		if (redrawscalebar)
			m_pScaleBar->RedrawWindow();
	}
	UpdateScrollbars();
}

void CMIGView::PlotFrontLine(CDC* pDC)
{
}
void CMIGView::PlotMainRoute(CDC* pDC, int pack,bool drawhilight,UniqueID onlythrough)
{
	UniqueID start=Todays_Packages[pack].route;
	if (start)
	{
		int targ=ENABLE_COMPLEX_VAL;
		int	squadline=-1;
		info_waypoint* wp=*Persons2::ConvertPtrUID(start);
		start=wp->NextWP(squadline,targ); 
		wp=*Persons2::ConvertPtrUID(start);
		CPen pen (PS_SOLID,2,drawhilight?RGB(255,255,255):RGB(160,160,160));
		CPen* oldpen=NULL;
		if (pDC)
			oldpen=pDC->SelectObject(&pen);
		UniqueID nextwp=wp->NextWP(squadline,targ);
		while (nextwp)
		{
			if (!onlythrough || start==onlythrough || nextwp==onlythrough)
				PlotLine(pDC,start,nextwp);
			info_waypoint* wp=*Persons2::ConvertPtrUID(nextwp);
			start=nextwp;
			nextwp=wp->NextWP(squadline,targ);
		}
		if (pDC && oldpen)
			pDC->SelectObject(oldpen);
	}	
}
void CMIGView::PlotTakeOffRoute(CDC* pDC, int pack,int squadline, bool drawhilight,UniqueID onlythrough)
{
	if (squadline && Todays_Packages[pack][squadline].squadnum==Todays_Packages[pack][squadline-1].squadnum && !drawhilight)
		return;
	UniqueID start=Todays_Packages[pack].route;
	if (start)
	{
		int targ=ENABLE_COMPLEX_VAL;
		info_waypoint* wp=*Persons2::ConvertPtrUID(start);
		start=Todays_Packages[pack][squadline].takeoffwp; 
		wp=*Persons2::ConvertPtrUID(start);
		CPen pen (PS_SOLID,1,drawhilight?RGB(255,255,255):RGB(160,160,160));
		CPen* oldpen=NULL;
		if (pDC)
			oldpen=pDC->SelectObject(&pen);
		UniqueID nextwp=wp->NextWP(squadline,targ);
		while (nextwp && wp->applygroup.Evaluate()!=ENABLE_COMPLEX_VAL)
		{
			wp=*Persons2::ConvertPtrUID(nextwp);
			if (	wp->uid.Evaluate()==-SGR_WPP_BombRendezvous
				&&	Todays_Packages[pack][squadline].method>=Profile::AM_DETACHED	)
				if (Todays_Packages[pack][squadline].method<Profile::AM_RETURNESCORT)
				{
					UniqueID escwp=wp->NextWP(squadline,targ),
							nwp2=escwp;
					if (escwp)
					do{
						nwp2=escwp;
						wp=*Persons2::ConvertPtrUID(escwp);
						escwp=wp->NextWP(squadline,targ);
					}while (escwp && wp->uid.Evaluate()==ENABLE_COMPLEX_VAL);
					if (escwp && wp->uid.Evaluate()==-SGR_WPP_EscRendezvous)
						nextwp=nwp2;
				}
				else
				{
					do{
						nextwp=wp->NextWP(squadline,targ);
						wp=Persons2::ConvertPtrUID(nextwp);
					}while (	wp->uid.Evaluate()!=-SGR_WPP_EscDisperse
							&&	wp->uid.Evaluate()!=-SGR_WPP_BombDisperse);
				}
			if (!onlythrough || start==onlythrough || nextwp==onlythrough)
				PlotLine(pDC,start,nextwp);
			start=nextwp;
			nextwp=wp->NextWP(squadline,targ);
		}
		while (nextwp && wp->uid.Evaluate()!=-SGR_WPP_EscDisperse && wp->uid.Evaluate()!=-SGR_WPP_BombDisperse)
		{
			start=nextwp;
			wp=*Persons2::ConvertPtrUID(nextwp);
			nextwp=wp->NextWP(squadline,targ);
		}
		UniqueID escstart=start;
		if (wp->uid.Evaluate()==-SGR_WPP_EscDisperse)
			while (nextwp && wp->uid.Evaluate()!=-SGR_WPP_BombDisperse)
			{
				start=nextwp;
				wp=*Persons2::ConvertPtrUID(nextwp);
				nextwp=wp->NextWP(squadline,targ);
			}
		if (nextwp==UID_NULL)
		{
			start=escstart;
			nextwp=escstart;
		}
		else
		if (	Todays_Packages[pack][squadline].method>=Profile::AM_DETACHED
			&&	Todays_Packages[pack][squadline].method<Profile::AM_RETURNESCORT
			)
		{
			nextwp=start;
			start=escstart;
		}
		else
			nextwp=start;
		wp=*Persons2::ConvertPtrUID(nextwp);
		nextwp=wp->NextWP(squadline,targ);
		while (nextwp)
		{
			if (!onlythrough || start==onlythrough || nextwp==onlythrough)
				PlotLine(pDC,start,nextwp);
			wp=*Persons2::ConvertPtrUID(nextwp);
			start=nextwp;
			nextwp=wp->NextWP(squadline,targ);
		}
		if (pDC && oldpen)
			pDC->SelectObject(oldpen);
	}	

}
void CMIGView::PlotTargetRoute(CDC* pDC, int pack,int target, bool drawhilight,UniqueID onlythrough)
{
	UniqueID start=Todays_Packages[pack].route;
	if (start)
	{
		CPen pen (PS_SOLID,1,drawhilight?RGB(255,255,255):RGB(160,160,160));
		CPen* oldpen=NULL;
		if (pDC)
			oldpen=pDC->SelectObject(&pen);

		int targ=target;
		int	squadline=ENABLE_COMPLEX_VAL;
		info_waypoint*	wp=*Persons2::ConvertPtrUID(start);
		UniqueID nextwp=wp->NextWP(squadline,targ);
		while (nextwp && wp->uid.Evaluate()!=-SGR_WPP_IP)
		{
			start=nextwp;
			wp=*Persons2::ConvertPtrUID(nextwp);
			nextwp=wp->NextWP(squadline,targ);
		}
		wp=*Persons2::ConvertPtrUID(nextwp);
		while (nextwp && wp->uid.Evaluate()!=-SGR_WPP_Egress)
		{
			if (!onlythrough || start==onlythrough || nextwp==onlythrough)
				PlotLine(pDC,start,nextwp);
			start=nextwp;
			wp=*Persons2::ConvertPtrUID(nextwp);
			nextwp=wp->NextWP(squadline,targ);
		}


		if (pDC && oldpen)
			pDC->SelectObject(oldpen);
	}
}
void	LineBetween(CDC* pDC,int px1,int py1,int px2,int py2)
{
	enum	{MIN_COORD=-5000,MAX_COORD=5000};
	if (px1>MAX_COORD)
		if (px2>MAX_COORD)
			return;
		else
		{
			py1=py2+Float(py1-py2)*(MAX_COORD-px2)/(px1-px2);
			px1=MAX_COORD;
		}
	if (py1>MAX_COORD)
		if (py2>MAX_COORD)
			return;
		else
		{
			px1=px2+Float(px1-px2)*(MAX_COORD-py2)/(py1-py2);
			py1=MAX_COORD;
		}
	if (px1<MIN_COORD)
		if (px2<MIN_COORD)
			return;
		else
		{
			py1=py2+Float(py1-py2)*(MIN_COORD-px2)/(px1-px2);
			px1=MIN_COORD;
		}
	if (py1<MIN_COORD)
		if (py2<MIN_COORD)
			return;
		else
		{
			px1=px2+Float(px1-px2)*(MIN_COORD-py2)/(py1-py2);
			py1=MIN_COORD;
		}
	if (px2>MAX_COORD)
	{
		py2=py1+Float(py2-py1)*(MAX_COORD-px1)/(px2-px1);
		px2=MAX_COORD;
	}
	if (px2<MIN_COORD)
	{
		py2=py1+Float(py2-py1)*(MIN_COORD-px1)/(px2-px1);
		px2=MIN_COORD;
	}
	if (py2>MAX_COORD)
	{
		px2=px1+Float(px2-px1)*(MAX_COORD-py1)/(py2-py1);
		py2=MAX_COORD;
	}
	if (py2<MIN_COORD)
	{
		px2=px1+Float(px2-px1)*(MIN_COORD-py1)/(py2-py1);
		py2=MIN_COORD;
	}
	pDC->MoveTo(CPoint(px1,py1));
	pDC->LineTo(CPoint(px2,py2));
}

void CMIGView::PlotLine(CDC* pDC, UniqueID thiswp,UniqueID nextwp,BOOL japanwp)
{
	if (!pDC) 
		m_mapdlg.InvalidateLine(thiswp,nextwp);	
	else
	{
		int px1,py1,px2,py2;
		ItemBasePtr pt1,pt2;
		pt1=Persons2::ConvertPtrUID(UniqueID(thiswp));
		pt2=Persons2::ConvertPtrUID(UniqueID(nextwp));
		if (!pt1 || !pt2) return;
		if (thiswp<WayPointBANDEND && nextwp<WayPointBANDEND)
		{

			info_base::VisibilityCondition tvc=info_waypointPtr(pt1)->GetVC(info_base::VCS_AFTER);
			info_base::VisibilityCondition nvc=info_waypointPtr(pt2)->GetVC(info_base::VCS_BEFORE);
			if (tvc&nvc& info_base::VC_KNOWN)
				if (((tvc|nvc)&info_base::VC_DRAWMASK)==info_base::VC_NODRAW)
					return;
		}

		ScreenXY(pt1,px1,py1,-m_scrollpoint.x,-m_scrollpoint.y);
		ScreenXY(pt2,px2,py2,-m_scrollpoint.x,-m_scrollpoint.y);
		LineBetween(pDC,px1,py1,px2,py2);

	}
}

#ifndef	NDEBUG
#endif
#ifndef	NDEBUG
void CMIGView::PlotAirfields(CDC* pDC)
{
	CPen pen (PS_SOLID,1,RGB(255,255,255));
	CPen* oldpen=pDC->SelectObject(&pen);
	UByte	pr=100,pg=0,pb=0;
	for (int i=0;Node_Data.sectorlist[i].uid;i++)
	{
		CPen pen2 (PS_SOLID,1,RGB(pr,pg,pb));
		pr+=1;pg+=10;pb+=100;
		pDC->SelectObject(&pen2);
		TargetFighterField* ff=&Node_Data.sectorlist[i];
		ItemBasePtr p;
		int px,py;
		p=Persons2::ConvertPtrUID(ff->uid);
		ScreenXY(p,px,py);
		pDC->MoveTo(px,py);
		while (ff->satelitelist)
		{
			UniqueID u2=ff->satelitelist;
			ff=Node_Data[u2];
			p=Persons2::ConvertPtrUID(u2);
			ScreenXY(p,px,py);
			pDC->LineTo(px,py);
		}
		pDC->SelectObject(&pen);
	}

	for (i=1;Node_Data.gruppe[i].squadron;i++)
	{
		CPen pen2 (PS_SOLID,1,RGB(pr,pg,pb));
		pDC->SelectObject(&pen2);
		if (Node_Data.gruppe[i].wadernum==Node_Data.gruppe[i-1].wadernum)
		{
			ItemBasePtr p;
			int px,py;
			p=Persons2::ConvertPtrUID(Node_Data.gruppe[i].homeairfield);
			ScreenXY(p,px,py);
			pDC->MoveTo(px,py);
			p=Persons2::ConvertPtrUID(Node_Data.gruppe[i-1].homeairfield);
			ScreenXY(p,px,py);
			pDC->LineTo(px,py);
			


		}
		else
		{
			pr+=1;pg+=10;pb+=100;
		}
		pDC->SelectObject(&pen);
	}
	pDC->SelectObject(oldpen);

}


void CMIGView::PlotSupplyingRoutes(CDC* pDC)
{
}
#endif
#ifndef NDEBUG
void	PlotInvalidateBoxes(CDC*	pDC)
{
	for (int pennum=0;pennum<debugboxmem.lastline;pennum++)
	{
		CPen pen(PS_SOLID,1,COLORREF(debugboxmem.debuglineRGB[pennum&7]));
		debugboxmem.debuglineRGB[pennum&7]+=0x1000;
		CPen* oldpen=pDC->SelectObject(&pen);
		for (int box=0;box<debugboxmem.lastbox;box++)
			if (debugboxmem.boxmem[box].linenum==pennum)
			{
				pDC->MoveTo(debugboxmem.boxmem[box].sx,debugboxmem.boxmem[box].sy);
				pDC->LineTo(debugboxmem.boxmem[box].ex,debugboxmem.boxmem[box].ey);
				pDC->LineTo(debugboxmem.boxmem[box].ex,debugboxmem.boxmem[box].sy);
				pDC->LineTo(debugboxmem.boxmem[box].sx,debugboxmem.boxmem[box].sy);
				pDC->LineTo(debugboxmem.boxmem[box].sx,debugboxmem.boxmem[box].ey);
				pDC->LineTo(debugboxmem.boxmem[box].ex,debugboxmem.boxmem[box].ey);
			}
		pDC->SelectObject(oldpen);
	}
	debugboxmem.lastline=0;
	debugboxmem.lastbox=0;
}
#endif

void CMIGView::PlotDebugInfo(CDC* pDC)
{
#ifndef NDEBUG
#endif
}

void CMIGView::InvalidateRoute(int	pack,bool iconsaswell,bool squadsaswell)
{
	Todays_Packages.SetVisibilityFlags();
	if (!m_currentpage && Todays_Packages.RouteAtAllVisible(pack))
	{
		PlotMainRoute(NULL,pack,false,UID_NULL);
		for (int group=0,maxgroup=Todays_Packages[pack].squadlist;group<maxgroup;group++)
			PlotTakeOffRoute(NULL, pack,  group, false,UID_NULL);
		int t;
		for (t=-2;t<0;t++)
			PlotTargetRoute(NULL, pack,  t, false,UID_NULL);
		for (;Todays_Packages[pack].packagetarget[t];t++)
			PlotTargetRoute(NULL, pack,  t, false,UID_NULL);
		if (iconsaswell)
		{
			UniqueID r=Todays_Packages[pack].route;
			while (r)
			{
				info_waypointPtr w=Persons2::ConvertPtrUID(r);
				m_mapdlg.InvalidateIcon(w);
				if (r==m_mapdlg.m_hintid)
				{
					int	px,py;
					CDC* pDC=GetDC();
					ScreenXY(w,px,py,-m_scrollpoint.x,-m_scrollpoint.y);
					m_mapdlg.InvalidateIconText(pDC,px,py,r);
				}
				r=w->nextwp;
			}
		}
		if (squadsaswell && Todays_Packages[pack][0].instance)
		{
			for (int s=0,m=Todays_Packages[pack].squadlist;s<m;s++)
			{
				UniqueID r=Todays_Packages[pack][s].instance;
				ItemBasePtr w=Persons2::ConvertPtrUID(r);
				m_mapdlg.InvalidateIcon(w);
				if (r==m_mapdlg.m_hintid)
				{
					int	px,py;
					CDC* pDC=GetDC();
					ScreenXY(w,px,py,-m_scrollpoint.x,-m_scrollpoint.y);
					m_mapdlg.InvalidateIconText(pDC,px,py,r);
				}

			}


		}
	}
}


void CMIGView::PlotRoutes(CDC* pDC,UniqueID onlythrough)
{

	for (int pack=0;pack<Profile::MAX_PACKS;pack++)
	{
		if (Todays_Packages.RouteAtAllVisible(pack))
		{
			int hipacktarg=-999;
			if (Todays_Packages.hipack != pack)
				PlotMainRoute(pDC,pack,false,onlythrough);
			else
				if (Todays_Packages[Todays_Packages.hipack].squadlist>Todays_Packages.hisquad)
					hipacktarg=Todays_Packages[pack][Todays_Packages.hisquad].WaveNum();

			for (int group=0,maxgroup=Todays_Packages[pack].squadlist;group<maxgroup;group++)
			{
				if  (		(Todays_Packages.hisquad != group)
						||	(Todays_Packages.hipack != pack)
						)
					PlotTakeOffRoute(pDC, pack,  group, false,onlythrough);
			}
			if ((Save_Data.mapfilters[FILT_LWTARGETLINES]))
			for (int t=-2;t<Profile::MAX_TARGETS;t++)
			{
				if  ((t!=hipacktarg))
					PlotTargetRoute(pDC, pack,  t, false,onlythrough);
			}
		}
	}
	if (Todays_Packages.RouteAtAllVisible(Todays_Packages.hipack))
	{
		PlotMainRoute(pDC, Todays_Packages.hipack, true,onlythrough);
		PlotTakeOffRoute(pDC, Todays_Packages.hipack, Todays_Packages.hisquad, true,onlythrough);
		PlotTargetRoute(pDC, Todays_Packages.hipack, Todays_Packages[Todays_Packages.hipack][Todays_Packages.hisquad].WaveNum(), true,onlythrough);
	}

}
#define NEWICONSYSTEM	  XX
#ifndef NEWICONSYSTEM
#define	TFILENUM	FileNum
#define	FIL(name)		FIL_##name
#define	I_NULL			FIL_NULL
#define	SETFILE(name)		filenum=FIL_##name,hifilenum=FIL_##name##_OFF2
#define	SETFILEOLD(name)		filenum=FIL_##name,hifilenum=FIL_##name##_OFF2
#define	SETFILENEW(name)
#define	SETFILE_ON(name)	filenum=FIL_##name##_ON,hifilenum=FIL_##name##_OFF2
#define	SETFILE_ONOLD(name)	filenum=FIL_##name##_ON,hifilenum=FIL_##name##_OFF2
#else
#define	TFILENUM	IconsUI
#define	FIL(name)	name
#define	I_NULL		ICON_NO_ICON
#define	SETFILE(name)		filenum=name;
#define	SETFILE_ON(name)	filenum=name;
#define	SETFILEOLD(name)
#define	SETFILE_ONOLD(name)
#define	SETFILENEW(name)	filenum=name;
#endif

void	PackageList::AllVisibilityUpdated()
{
	{for (int i=WayPointBAND;i<WayPointBANDEND;i++)
	{
		info_waypointPtr wp=*Persons2::ConvertPtrUID(UniqueID(i));
		if (wp)
		{
			wp->UpdateDrawLast(wp->VCS_BEFORE);
			wp->UpdateDrawLast(wp->VCS_AFTER);
		}
	}}
	{for (int i=SagBAND;i<SagBANDEND;i++)
	{
		info_airgrpPtr ag=*Persons2::ConvertPtrUID(UniqueID(i));
		if (ag)
			ag->UpdateDrawLast();
	}}


}

bool	PackageList::RouteAtAllVisible(int p)
{
	bool canseepackac,drawwps=false;
	if (	pack[p].packagestatus!=Profile::PS_SPARE
		&&	pack[p].packagestatus!=Profile::PS_COMPLETE	)
	{
		bool	isRAF=(pack[p].attackmethod<Profile::AM_LWPACKS);
		bool	needdetection=	isRAF!=(localplayer==NAT_RAF);
		if (isRAF)
			canseepackac=Save_Data.mapfilters[FILT_RAFSAG];
		else
			canseepackac=Save_Data.mapfilters[FILT_LWSAG];
		if (canseepackac)
		{
			if ((pack[p].attackmethod&Profile::AM_GROUPMASK)==Profile::AM_RAF)
				if (pack[p].attackmethod==Profile::AM_PATROL)
					drawwps=Save_Data.mapfilters[FILT_RAFPATROLS];
				else
					drawwps=Save_Data.mapfilters[FILT_RAFINTERCEPTS];
			else
				if (pack[p].attackmethod==Profile::AM_RECON)
					drawwps=Save_Data.mapfilters[FILT_RECONN];
				else
					drawwps=Save_Data.mapfilters[FILT_BOMBERS];
			if (p==hipack && !needdetection)
				drawwps=true;
		}
	}
	return drawwps;
}
bool	PackageList::CheckHilightValid()
{
	if (hipack==-1)
		return false;
	if (pack[hipack].packagestatus==Profile::PS_SPARE)
	{
		hipack=-1;
		hisquad=0;
		hiwp=UID_NULL;
		return true;
	}
	if (pack[hipack].squadlist.Max()<=hisquad)
	{
		hisquad=0;
		hiwp=UID_NULL;
		return true;
	}
	if (hisquad && pack[hipack][hisquad].instance==UID_NULL)
	{
		hisquad=0;
		hiwp=UID_NULL;
		return true;
	}


	if (hiwp)
		if (Persons2::ConvertPtrUID(hiwp)==NULL)
		{
			hiwp=UID_NULL;
			return true;
		}

	return false;
}
void	PackageList::SetVisibilityFlags()
{
	{for (int i=WayPointBAND;i<WayPointBANDEND;i++)
	{
		info_waypointPtr wp=*Persons2::ConvertPtrUID(UniqueID(i));
		if (wp)
		{
			wp->ClearDraw(wp->VCS_BEFORE);
			wp->ClearDraw(wp->VCS_AFTER);
			wp->ClearDraw(wp->VCS_ICON);
			wp->SetKnown(wp->VCS_BEFORE);
			wp->SetKnown(wp->VCS_AFTER);
			wp->SetKnown(wp->VCS_ICON);
		}
	}}
	{for (int i=SagBAND;i<SagBANDEND;i++)
	{
		info_airgrpPtr ag=*Persons2::ConvertPtrUID(UniqueID(i));
		if (ag)
		{
			ag->ClearDraw();
			ag->SetKnown();
		}
	}}
	{for (int p=0;p<Profile::MAX_PACKS;p++)
		if (	Todays_Packages[p].packagestatus!=Profile::PS_SPARE
			&&	Todays_Packages[p].packagestatus!=Profile::PS_COMPLETE	)
		{

			int r=0,max=Todays_Packages[p].squadlist;
			while(Todays_Packages[p].raidnumentries[r].squadliststart<max)
				r++;
			bool	isRAF=(Todays_Packages[p].attackmethod<Profile::AM_LWPACKS);
			bool	needdetection=	isRAF!=(Todays_Packages.localplayer==NAT_RAF);

			int		compareindex=FIELDOFFSET(Squadron,squadron.value);
			if (!isRAF && Save_Data.lwplots==PL_GESH)
					compareindex=FIELDOFFSET(Gruppen,wadernum);
			UByte	comparevalue;

			bool canseepackac;
			if (isRAF)
				canseepackac=Save_Data.mapfilters[FILT_RAFSAG];
			else
				canseepackac=Save_Data.mapfilters[FILT_LWSAG];
			if (canseepackac)
				while (--r>=0)					 
					if (!needdetection ||Todays_Packages[p].raidnumentries[r].detector)
					{
						int s=Todays_Packages[p].RaidNumEntriesMinSq(r);
						Profile::Squad* sl=&Todays_Packages[p][s];
						int	totalac=0;
						while (!sl->playercansee || sl->status==Profile::PS_COMPLETE)
						{
							if (sl->status!=Profile::PS_COMPLETE)
								totalac+=sl->numacleft;
							else
								totalac-=10000;
							sl++;
							s++;
							if (s>=max)
							{
								assert(totalac<0 || (!needdetection && totalac==0));
								break;
							}
						};
						if (s<max)
						{
							s++;
							info_airgrpPtr ac=*Persons2::ConvertPtrUID(sl->instance);
							if (ac) ac->SetDraw();
							if (Save_Data.lwplots>PL_RAID)
								if (Save_Data.lwplots<PL_STAFF)
								{
									if (isRAF)
										comparevalue=UByteP(&Node_Data.squadron[sl->squadnum-SQ_BR_START-1])[compareindex];
									else
										comparevalue=UByteP(&Node_Data.gruppe[sl->squadnum-SQ_LW_START-1])[compareindex];
									bool alreadyseen=true;
									for (;s<max;s++)
										{
											Profile::Squad* sl=&Todays_Packages[p][s];
											UByte squadtest;
											if (isRAF)
												squadtest=UByteP(&Node_Data.squadron[sl->squadnum-SQ_BR_START-1])[compareindex];
											else
												squadtest=UByteP(&Node_Data.gruppe[sl->squadnum-SQ_LW_START-1])[compareindex];
											if (squadtest!=comparevalue)
												alreadyseen=false;
											if (!alreadyseen && sl->playercansee && sl->status!=Profile::PS_COMPLETE)
											{
												alreadyseen=true;
												info_airgrpPtr ac=*Persons2::ConvertPtrUID(sl->instance);
												if (ac) ac->SetDraw();
												comparevalue=squadtest;
											}
										}
								}
								else
								{
									for (int s=Todays_Packages[p].raidnumentries[r].squadliststart+1;s<max;s++)
									{
										Profile::Squad* sl=&Todays_Packages[p][s];
										if (sl->playercansee && sl->status!=Profile::PS_COMPLETE)
										{
											info_airgrpPtr ac=*Persons2::ConvertPtrUID(sl->instance);
											if (ac) ac->SetDraw();
										}
									}

								}
						}
						max=Todays_Packages[p].raidnumentries[r].squadliststart;
					}
			limitscope
			{
				bool drawwps=false;
				if ((Todays_Packages[p].attackmethod&Profile::AM_GROUPMASK)==Profile::AM_RAF)
					if (Todays_Packages[p].attackmethod==Profile::AM_PATROL)
						drawwps=Save_Data.mapfilters[FILT_RAFPATROLS];
					else
						drawwps=Save_Data.mapfilters[FILT_RAFINTERCEPTS];
				else
					if (Todays_Packages[p].attackmethod==Profile::AM_RECON)
						drawwps=Save_Data.mapfilters[FILT_RECONN];
					else
						drawwps=Save_Data.mapfilters[FILT_BOMBERS];

				bool forcedrawselected=false;
				int	checkplayersquadline=ENABLE_COMPLEX_VAL;
				int	checkplayertargetindex=ENABLE_COMPLEX_VAL;
				if (p==Todays_Packages.hipack && Todays_Packages.hisquad!=-1 && !needdetection)
				{
					checkplayersquadline=Todays_Packages.hisquad;
					checkplayertargetindex=Todays_Packages[Todays_Packages.hipack][Todays_Packages.hisquad].targetindex;
					if (!drawwps)
					{
						forcedrawselected=true;
					}
				}
				if (drawwps || forcedrawselected)
				{
					info_waypointPtr wp=*Persons2::ConvertPtrUID(Todays_Packages[p].route);
					int		lastwave=ENABLE_COMPLEX_VAL;
					
					if (drawwps)
					for (;wp;wp=*Persons2::ConvertPtrUID(wp->nextwp))
					{
						if (wp->applygroup!=ENABLE_COMPLEX_VAL)
						{
							if (lastwave!=wp->applygroup)
								lastwave=wp->applygroup;
							else
								if (lastwave==checkplayersquadline)
									wp->SetHilight(wp->VCS_BEFORE);
								else
									wp->SetDraw(wp->VCS_BEFORE);

							if (lastwave==checkplayersquadline)
								wp->SetHilight(wp->VCS_AFTER);
							else
								wp->SetDraw(wp->VCS_AFTER);
						}
						else
							break;
					}
					else
					for (;wp;wp=*Persons2::ConvertPtrUID(wp->nextwp))
					{
						if (wp->applygroup!=ENABLE_COMPLEX_VAL)
						{
							if (wp->applygroup==checkplayersquadline)
							{
								if (lastwave!=wp->applygroup)
									lastwave=wp->applygroup;
								else
									wp->SetHilight(wp->VCS_BEFORE);
								wp->SetHilight(wp->VCS_AFTER);
							}
						}
						else
							break;
					}

					bool	gotdoubledisperse=true;
					if (wp->uid!=-SGR_WPP_EscRendezvous)
						if (	checkplayersquadline!=ENABLE_COMPLEX_VAL && 
								(Todays_Packages[p][checkplayersquadline].method&Profile::AM_GROUPMASK)==Profile::AM_LWPACKS
							)
						{
							do{
								wp->SetHilight(wp->VCS_AFTER);
								wp=*Persons2::ConvertPtrUID(wp->nextwp);
							}while (wp->uid!=-SGR_WPP_EscRendezvous);
						}
						elseif (drawwps)
						{
							do{
								wp->SetDraw(wp->VCS_AFTER);
								wp=*Persons2::ConvertPtrUID(wp->nextwp);
							}while (wp->uid!=-SGR_WPP_EscRendezvous);

						}
						else
						{
							do{
								wp=*Persons2::ConvertPtrUID(wp->nextwp);
							}while (wp->uid!=-SGR_WPP_EscRendezvous);

						}
					else
						gotdoubledisperse=false;

					if (checkplayersquadline!=ENABLE_COMPLEX_VAL)
						do{
							wp->SetHilight(wp->VCS_AFTER);
							wp=*Persons2::ConvertPtrUID(wp->nextwp);
							wp->SetHilight(wp->VCS_BEFORE);
						}while (wp->uid!=-SGR_WPP_IP);
					else
						do{
							wp->SetDraw(wp->VCS_AFTER);
							wp=*Persons2::ConvertPtrUID(wp->nextwp);
							wp->SetDraw(wp->VCS_BEFORE);
						}while (wp->uid!=-SGR_WPP_IP);
					wp=*Persons2::ConvertPtrUID(wp->nextwp);

					if (drawwps || Save_Data.mapfilters[FILT_LWTARGETLINES])
						for (;wp;wp=*Persons2::ConvertPtrUID(wp->nextwp))
						{
							if (wp->applywave!=ENABLE_COMPLEX_VAL)
							{
								if (wp->applywave!=-2||wp->uid!=-SGR_WPP_Target)
									if (wp->applywave==checkplayertargetindex)
									{
										wp->SetHilight(wp->VCS_AFTER);
										wp->SetHilight(wp->VCS_BEFORE);
									}
									else
									{
										wp->SetDraw(wp->VCS_AFTER);
										wp->SetDraw(wp->VCS_BEFORE);
									}
							}
							else
								break;
						}
					else
						for (;wp;wp=*Persons2::ConvertPtrUID(wp->nextwp))
						{
							if (wp->applywave!=ENABLE_COMPLEX_VAL)
							{
								if (wp->applywave==checkplayertargetindex)
								{
									wp->SetHilight(wp->VCS_BEFORE);
									wp->SetHilight(wp->VCS_AFTER);
								}
							}
							else
								break;
						}
					wp->SetHilight(wp->VCS_AFTER);
					wp=*Persons2::ConvertPtrUID(wp->nextwp);
			
					if (checkplayersquadline!=ENABLE_COMPLEX_VAL)
						while (wp->wpact!=wpdisperseno)
						{
							wp->SetHilight(wp->VCS_AFTER);
							wp->SetHilight(wp->VCS_BEFORE);
							wp=*Persons2::ConvertPtrUID(wp->nextwp);
						}
					else
						while (wp->wpact!=wpdisperseno)
						{
							wp->SetDraw(wp->VCS_AFTER);
							wp->SetDraw(wp->VCS_BEFORE);
							wp=*Persons2::ConvertPtrUID(wp->nextwp);
						}

					if (	(	checkplayersquadline!=ENABLE_COMPLEX_VAL && 
								(Todays_Packages[p][checkplayersquadline].method&Profile::AM_GROUPMASK)==Profile::AM_LWPACKS
							)
						||	drawwps
						)
						wp->SetDraw(wp->VCS_ICON);

					if (gotdoubledisperse)
						if (	checkplayersquadline!=ENABLE_COMPLEX_VAL && 
								(Todays_Packages[p][checkplayersquadline].method&Profile::AM_GROUPMASK)==Profile::AM_LWPACKS
							)
						{
							do{
								wp=*Persons2::ConvertPtrUID(wp->nextwp);
								wp->SetHilight(wp->VCS_BEFORE);
							}while (wp->wpact!=wpdisperseno);
						}
						elseif (drawwps)
						{
							do{
								wp=*Persons2::ConvertPtrUID(wp->nextwp);
								wp->SetDraw(wp->VCS_BEFORE);
							}while (wp->wpact!=wpdisperseno);

						}
						else
						{
							do{
								wp=*Persons2::ConvertPtrUID(wp->nextwp);
							}while (wp->wpact!=wpdisperseno);
						}
					wp=*Persons2::ConvertPtrUID(wp->nextwp);

					lastwave=ENABLE_COMPLEX_VAL;
					info_waypoint* prevwp=NULL;
					if (drawwps)
						while (wp)
						{

							if (lastwave!=wp->applygroup)
								lastwave=wp->applygroup;
							else
								if (lastwave==checkplayersquadline)
									prevwp->SetHilight(wp->VCS_AFTER);
								else
									prevwp->SetDraw(wp->VCS_AFTER);
							if (lastwave==checkplayersquadline)
								wp->SetHilight(wp->VCS_BEFORE);
							else
								wp->SetDraw(wp->VCS_BEFORE);
							prevwp=wp;
							wp=*Persons2::ConvertPtrUID(wp->nextwp);
						}
					else
						while (wp)
						{
							if (wp->applygroup==checkplayersquadline)
							{
								if (lastwave!=wp->applygroup)
									lastwave=wp->applygroup;
								else
									prevwp->SetHilight(wp->VCS_AFTER);
							wp->SetHilight(wp->VCS_BEFORE);
							}
							prevwp=wp;
							wp=*Persons2::ConvertPtrUID(wp->nextwp);
						}

				}
			}

	}	}

}
int Icon_Select_Add=0;

FileNum  CMIGView::DrawIconTest(ItemBasePtr p, UniqueID i, bool hilight,bool refresh)
{
	bool	dodrawonsize=true;
	IconsUI	filenum=ICON_NO_ICON;
	if (p==NULL && i!=UID_NULL)
		p=Persons2::ConvertPtrUID(i);
	if (p==NULL)
		dodrawonsize=false;
	else
	{
		if (((info_base*)p)->SGT != UID_Null)
			if (((Item*)p)->shape == EMPTY)
				dodrawonsize=false;
			else
				if (m_zoom < ZOOMTHRESHOLDDETAIL)
					dodrawonsize=false;
	}
	if (dodrawonsize)
	{
		int uidband;
		if (((info_base*)p)->SGT != UID_Null)
			uidband=Persons2::getbandfromUID(((info_base*)p)->SGT);	
		else	
			uidband=Persons2::getbandfromUID(i);

	{
		switch (uidband)
		{
			case		WayPointBAND:
			{
				info_waypoint* wp=*p;
				info_base::VisibilityCondition	
					vc1=wp->GetVC(wp->VCS_ICON);
				
				if (vc1&wp->VC_KNOWN)
					if (refresh)
						if (((vc1)&wp->VC_REFRESHMASK)!=wp->VC_NODRAW)
							filenum = ICON_WP;
						else
						{}
					else
						if (((vc1)&wp->VC_DRAWMASK)!=wp->VC_NODRAW)
							filenum = ICON_WP;
						else
						{}
				break;
			}
			case		BarrageBalloonBAND:
			{
				if (Save_Data.mapfilters[FILT_BALLOONZONES])
					filenum = 	ICON_BALLOON;
				break;
			}

			case		BritAAASiteBAND:
			case		BritAAALargeBAND:
			{
				if (Save_Data.mapfilters[FILT_FLAKZONES])
					filenum = ICON_FLAK;
				break;
			}
			case		GermAAASiteBAND:
			{
				if (Save_Data.mapfilters[FILT_FLAKZONES])
					filenum = ICON_FLAK;
				break;
			}
			case		CivilianBAND:
			{
				if (Save_Data.mapfilters[FILT_TOWN])
					filenum = ICON_TOWN;
				break;
			}
			case		BritBridgeBAND:
			{
				filenum=ICON_NO_ICON;
				break;
			}
			case		BritHistoricBAND:
			{
				filenum=ICON_NO_ICON;
				break;
			}
			case		GermMobileBAND:
			{
				filenum = ICON_TICK;
				break;
			}
			case		BritMobileBAND:
			{
				filenum = ICON_TICK;
				break;
			}
			case		RunwaySBAND:
			case		RunwayEBAND:
			case	  	NeutMiscBAND:
			case		SectorOpsBAND:
			{
				filenum=ICON_NO_ICON;
				break;
			}
			case		BritBoatBAND:
			{
				if (Save_Data.mapfilters[FILT_CONVOYS])
					filenum = ICON_CONVOY;
				break;
			}
			case		GermBoatBAND:
			{
				if (Save_Data.mapfilters[FILT_CONVOYS])
					filenum = ICON_CONVOY;
				break;
			}
			case		PowerStationBAND:
			{
				if (Save_Data.mapfilters[FILT_POWER])
					filenum = ICON_POWER;
				break;
			}
			case		OilRefineryBAND:
			{
				if (Save_Data.mapfilters[FILT_OIL])
					filenum = ICON_OIL;
				break;
			}
			case		IndustryBAND:
			{
				TargetGroup* g=Node_Data[i];
				if (g)
				switch (g->PlayerPriority())
				{
				case Target::TP_LARGERESOURCE:
					if (Save_Data.mapfilters[FILT_POWER])
						filenum = ICON_POWER;
					break;
				case Target::TP_SMALLRESOURCE:
					if (Save_Data.mapfilters[FILT_OIL])
						filenum = ICON_OIL;
					break;
				case Target::TP_INDUSTRY:
					if (Save_Data.mapfilters[FILT_FACTORYOTHER])
						filenum = ICON_TUNNEL;
					break;
				}
				break;
			}
			case		AircraftFactoryBAND:
			{
				TargetGroup* g=Node_Data[i];
				if (g)
				switch (g->PlayerType())
				{
					case Target::TT_WELLINGTON:
					case Target::TT_BEAUFIGHTER:
					case Target::TT_DEFIANT:
					case Target::TT_STIRLING:
					case Target::TT_BOMBERPARTS:
					case Target::TT_BOMBERS:
					{
						if (Save_Data.mapfilters[FILT_FACTORYBOMBER])
							filenum = ICON_BOMBER;
						break;
					}

					case Target::TT_CARS:
					case Target::TT_INDUSTRY:
					{
						if (Save_Data.mapfilters[FILT_FACTORYOTHER])
							filenum = ICON_TUNNEL;
						break;
					}
					case Target::TT_UNKNOWNAIRCRAFT:
					case Target::TT_SPITASSEMBLY:
					case Target::TT_HURRASSEMBLY:
					case Target::TT_SPITPARTS:
					case Target::TT_HURRPARTS:
					case Target::TT_ARMAMENTS:
					{
						if (Save_Data.mapfilters[FILT_FACTORYFIGHTER])
							filenum = ICON_FIGHTER;
						break;
					}
				}
				break;
			}
			case		DocksBAND:
			{
				if (Save_Data.mapfilters[FILT_DOCK_CIV])
					filenum = ICON_CIV;
				break;
			}
			case		PortBAND:
			{
				if (Save_Data.mapfilters[FILT_DOCK_CIV])
					filenum = ICON_CIV;
				break;
			}
			case		NavalBaseBAND:
			{
				if (Save_Data.mapfilters[FILT_DOCK_NAVAL])
					filenum = ICON_NAVAL;
				break;
			}
			case		CityBAND:
			{
				if (Save_Data.mapfilters[FILT_CITY])
					filenum = ICON_CITY;
				break;
			}
			case		TownBAND:
			{
				if (Save_Data.mapfilters[FILT_TOWN])
					filenum = ICON_TOWN;
				break;
			}
			case		VillageBAND:
			{
				if (Save_Data.mapfilters[FILT_VILLAGES])
					filenum = ICON_VILLAGE;
				break;
			}
			case		RAF_FighterAFBAND:
			case		RAF_BomberAFBAND:
			case		RAF_CoastalAFBAND:
			{
				TargetGroup* g=Node_Data[i];
				if (g)
				switch (g->PlayerType())
				{
				case Target::TT_FIGHTERAF:
				{
					if (Save_Data.mapfilters[FILT_AF_FIGHTER])
						filenum = ICON_AF_FIGHTER;
					break;
				}
				case Target::TT_BOMBERAF:
				case Target::TT_OTHERAF:
				{
					if (Save_Data.mapfilters[FILT_AF_BOMBER])
						filenum = ICON_AF_BOMBER;
					break;
				}
				case Target::TT_NAVALAF:
				{
					if (Save_Data.mapfilters[FILT_AF_COASTAL])
						filenum = ICON_AF_COASTAL;
					break;
				}
				}

			}
			break;
			case		CLRadarBAND:
			{
				if (Save_Data.mapfilters[FILT_CHL])
					filenum = ICON_CHL;
				break;
			}
			case		CHRadarBAND:
			{
				if (Save_Data.mapfilters[FILT_CH])
					filenum = ICON_CH;
				break;
			}
			case		LUF_FighterLF2BAND:
			{
				if (Save_Data.mapfilters[FILT_AF_FIGHTER])
					filenum = ICON_AF_FIGHTER;
				break;
			}
			case		LUF_FighterLF3BAND:
			{
				if (Save_Data.mapfilters[FILT_AF_FIGHTER])
					filenum = ICON_AF_FIGHTER;
				break;
			}
			case		LUF_BomberLF2BAND:
			{
				if (Save_Data.mapfilters[FILT_AF_BOMBER])
					filenum = ICON_AF_BOMBER;
				break;
			}
			case		LUF_BomberLF3BAND:
			{
				if (Save_Data.mapfilters[FILT_AF_BOMBER])
					filenum = ICON_AF_BOMBER;
				break;
			}
			case		SagBAND:	
			{
				info_itemS* ac=*Persons2::ConvertPtrUID(i);
				if (refresh)
				{
					info_base::VisibilityCondition vc=ac->GetVC();
					ac->UpdateDrawLast();
					if ((vc&ac->VC_REFRESHMASK)==ac->VC_NODRAW)
						break;
				}
				else
					if ((ac->GetVC()&ac->VC_DRAWMASK)==ac->VC_NODRAW)
						break;

				int packnum,sqline;
				if (Todays_Packages.GetACSquadEntry(i,packnum,sqline))
				{
					{
						if (Save_Data.lwplots == PL_REALISTIC)
						{
							{
								if (Todays_Packages[packnum].attackmethod>=Profile::AM_LWPACKS)
									filenum = ICON_BIGLW;
								else
									filenum = ICON_BIGRAF;
							}

						}else
						{
 							if (Todays_Packages[packnum].attackmethod==Profile::AM_PATROL)
 								filenum = ICON_RAF_PATROL;
 							else if (Todays_Packages[packnum].attackmethod==Profile::AM_INTERCEPT)
 								filenum = ICON_RAF_INTERECEPT;
 							else 
							{
								{
									if (Todays_Packages[packnum][sqline].method<Profile::AM_DIVEBOMB)
 										filenum = ICON_LW_RECONN;
	 								else if (Todays_Packages[packnum][sqline].method<Profile::AM_DETACHED)
 										filenum = ICON_LW_BOMBER;
 									else
 										filenum = ICON_LW_FIGHTER;

								}
							}
							if (!Todays_Packages[packnum][sqline].squaddetected)
								filenum = IconsUI(filenum+ICON_SELECT_2);
							else
								if (Todays_Packages[packnum][sqline].status>=Profile::PS_OUTGOING)
									filenum = IconsUI(filenum+ICON_SELECT_1);
						}
					}
				}
				break;
			}
			case		NavigationBAND:
			{
				if (Save_Data.mapfilters[FILT_LIGHTHOUSES])
					filenum = ICON_LIGHTHOUSE;
				break;
			}
			default:
			{
#ifndef NDEBUG
				filenum = ICON_TICK;
#endif
				break;
			}
		}
		if	(filenum != I_NULL)
		{
			TargetGroup* g=Node_Data[i];
			if (g)
				if (g->PlayerStatus()<Target::TS_MAXIMUM)
					if (g->PlayerStatus()>Target::TS_LIGHTDAMAGE)
						if (g->PlayerStatus()>Target::TS_NEARLYDESTROYED)
							if (Save_Data.mapfilters[FILT_DESTROYEDITEMS])
								filenum = IconsUI(filenum+ICON_SELECT_2);	
							else
								filenum=I_NULL;
						else
							if (Save_Data.mapfilters[FILT_DAMAGEDITEMS])
								filenum = IconsUI(filenum+ICON_SELECT_1);	
							else
								filenum=I_NULL;
					else
						if (!Save_Data.mapfilters[FILT_OPERATIONALITEMS])
							filenum=I_NULL;
						else
						{}
				else
				{}
			else
				if (!Save_Data.mapfilters[FILT_OPERATIONALITEMS])
					filenum=I_NULL;


		}
		if (hilight && filenum)
			filenum=IconsUI(filenum+ICON_SELECT_3);

	}
  }
  return FileNum(filenum);

}

void CMIGView::DrawIcons( CDC* pDC,CRect& bounds)
{	
	{
		extern long g_bobIconsBlitted, g_bobIconsSkipped;
		static int trace = -1;

		if (trace < 0) trace = getenv("BOB_TRACE_ICONS") ? 1 : 0;

		if (trace)
		{
			fprintf(stderr, "[icons] map paint: blitted=%ld skipped(low id)=%ld\n",
			        g_bobIconsBlitted, g_bobIconsSkipped);
			fflush(stderr);
			g_bobIconsBlitted = g_bobIconsSkipped = 0;
		}
	}
	ItemBasePtr p;
	int px,py;
	IconsUI  f;
	int rv;
	int	Wx1,Wx2,Wz1,Wz2;
	int	Wxb1,Wxb2,Wzb1,Wzb2;
	int radius=
		WorldXY(Wx1,Wz1,bounds.left,bounds.bottom);
		WorldXY(Wx2,Wz2,bounds.right,bounds.top);
	Wx1-=radius;
	Wx2+=radius;
	Wz1-=radius;
	Wz2+=radius;
	radius+=radius;
	Wxb1=Wx1-radius;
	Wxb2=Wx2+radius;
	Wzb1=Wz1-radius;
	Wzb2=Wz2+radius;
#if BOB_LINUX
	int _icScan=0,_icPass=0,_icDrawn=0;
#endif
	int dontdraw=m_mapdlg.m_buttonid;
	if (m_mapdlg.TargetSelectMode)
		dontdraw=0;
	for (int i=IllegalSepID;i>=UID_NULL;i--)
	{
		p=Persons2::ConvertPtrUID(UniqueID(i));
#if BOB_LINUX
		if (p) _icScan++;
#endif
		if (p)
			if (p->Status.size>=AIRSTRUCSIZE)
			{
				info_airgrpPtr ag=*p;
				if (Save_Data.lwplots == PL_REALISTIC)
				{
					if (	ag->knownposition.X>Wxb2 || ag->knownposition.X<Wxb1
						||	ag->knownposition.Z>Wzb2 || ag->knownposition.Z<Wzb1
						)
						p=NULL;
				}
				else
					if (	ag->knownposition.X>Wx2 || ag->knownposition.X<Wx1
						||	ag->knownposition.Z>Wz2 || ag->knownposition.Z<Wz1
						)
						p=NULL;
			}
			else
				if (	p->World.X>Wx2 || p->World.X<Wx1
					||	p->World.Z>Wz2 || p->World.Z<Wz1
					)
					p=NULL;
		if (p)
		{
#if BOB_LINUX
			_icPass++;
#endif
			bool	drawselected=false;
			switch (m_mapdlg.TargetSelectMode)
			{
			case	STM_NORMAL:
			break;
			case	STM_LWAC:
				if (i>=SagBAND&& i<SagBANDEND)
				{
					if (info_airgrpPtr(*p)->package->attackmethod>Profile::AM_LWPACKS)
						drawselected=true;
				}
			break;
			case	STM_RAFAC:
				if (i>=SagBAND&& i<SagBANDEND)
				{
					if (info_airgrpPtr(*p)->package->attackmethod<Profile::AM_LWPACKS)
						drawselected=true;
				}
			break;
			case	STM_GROUND:
				if (i>SagBANDEND)
					drawselected=true;
			break;
			}


			f = (IconsUI)DrawIconTest( p, UniqueID(i), drawselected,false);
		  	if ((f))
			{
#if BOB_LINUX
				_icDrawn++;
#endif
				ScreenXY(p,px,py,0,0);
				DrawIcon(pDC,px,py, (IconsUI)f);
				DrawIconExtra(pDC,px,py,IconsUI(f),UniqueID(i), drawselected);
			}

		}
	}
#if BOB_LINUX
	if (getenv("BOB_TRACE_ICONS")) {
		static int _icCall=0; _icCall++;
		if (_icCall<=4 || _icDrawn>0 || _icPass>0)
			fprintf(stderr,"[icons] call#%d zoom=%.2f bounds=(%d,%d,%d,%d) world=(%d,%d..%d,%d) radius=%d scan=%d cull_pass=%d drawn=%d\n",
				_icCall,(double)m_zoom,(int)bounds.left,(int)bounds.top,(int)bounds.right,(int)bounds.bottom,
				Wx1,Wz1,Wx2,Wz2,radius,_icScan,_icPass,_icDrawn);
	}
#endif
	p=Persons2::ConvertPtrUID(UniqueID(m_mapdlg.m_buttonid));
	if (p && !m_mapdlg.TargetSelectMode)
	{
		f = (IconsUI)DrawIconTest(p, UniqueID(m_mapdlg.m_buttonid), true,false);
	  	if ((f))
		{
		 	ScreenXY(p,px,py,0,0);
			DrawIcon(pDC,px,py, (IconsUI)f);
			DrawIconExtra(pDC,px,py,IconsUI(f),UniqueID(m_mapdlg.m_buttonid),true);
		}
	}

}

static FileNum	startfilescales[4]={FIL_MAP512_11,FIL_MAP256_11,FIL_MAP128_11,FIL_MAP64_11};
static void	PalTrans(void* &dataarea,ULong& datasize)
{
	BITMAPINFO* pInfo=(BITMAPINFO*)((char*)dataarea+sizeof(BITMAPFILEHEADER));
	if (pInfo->bmiHeader.biBitCount==8)
		for (int i=pInfo->bmiHeader.biClrUsed?pInfo->bmiHeader.biClrUsed-1:255;i;i--)
			(int&)pInfo->bmiColors[i]=((int&)pInfo->bmiColors[i]&0x00f8f8f8)+0x00040404;



}

void CMIGView::UpdateBitmaps(CDC* pDC,CRect bounds)
{
	Todays_Packages.SetVisibilityFlags();
	int areax;
	int areay;
	int zoomsquaresize;
	FileNum	startfile;
	const float mzoom=m_zoom;

	if (mzoom>=ZOOMTHRESHOLD3)
	{
		areax=32;
		areay=32;
		zoomsquaresize=32*mzoom;
	}
	else if (mzoom>=ZOOMTHRESHOLD2)
	{
		areax=16;
		areay=16;
		zoomsquaresize=64*mzoom;
	}
	else
	{
		areax=1;
		areay=1;
		zoomsquaresize=1024*(mzoom+0.00001);
		int filestart=0;
		while (zoomsquaresize>256)
		{
			filestart++;
			areax+=areax;
			areay+=areay;
			zoomsquaresize/=2.0;
		}
		startfile=startfilescales[filestart];
	}
	int startx=m_scrollpoint.x/zoomsquaresize;
	int starty=m_scrollpoint.y/zoomsquaresize;
	const int squaresize=256;
	CRect rect=bounds;
	HDC hDC;
	hDC = pDC->GetSafeHdc( );
	assert(areax==1 || startx<areax)
	assert(areay==1 || starty<areay)
#ifdef BOB_LINUX
	if (!getenv("BOB_NO_MAPCLAMP"))
	{
		const long maxx = (long)m_size.cx - (long)rect.right;
		const long maxy = (long)m_size.cy - (long)rect.bottom;

		if (maxx > 0 && m_scrollpoint.x > maxx) m_scrollpoint.x = maxx;
		if (maxy > 0 && m_scrollpoint.y > maxy) m_scrollpoint.y = maxy;
		if (m_scrollpoint.x < 0) m_scrollpoint.x = 0;
		if (m_scrollpoint.y < 0) m_scrollpoint.y = 0;
	}
#endif
	int sstartx=max((m_scrollpoint.x+rect.left)/zoomsquaresize,0);
	int sstarty=max((m_scrollpoint.y+rect.top)/zoomsquaresize,0);
	int endx=min((m_scrollpoint.x+rect.right+zoomsquaresize-1)/zoomsquaresize,areax);
	int endy=min((m_scrollpoint.y+rect.bottom+zoomsquaresize-1)/zoomsquaresize,areay);

#ifdef BOB_LINUX
	if (getenv("BOB_TRACE_MAPEXT"))
	{
		static time_t last = 0; time_t now = 0; ::time(&now);
		if (now != last)
		{
			last = now;
			fprintf(stderr, "[mapext] rect=(%ld,%ld)-(%ld,%ld) scroll=(%ld,%ld) zoom=%d zsq=%d "
					"area=(%d,%d) sstart=(%d,%d) end=(%d,%d)  covered_x=%d of %ld\n",
					(long)rect.left, (long)rect.top, (long)rect.right, (long)rect.bottom,
					(long)m_scrollpoint.x, (long)m_scrollpoint.y, (int)mzoom, (int)zoomsquaresize,
					(int)areax, (int)areay, sstartx, sstarty, endx, endy,
					(int)((endx - sstartx) * zoomsquaresize), (long)(rect.right - rect.left));
			fflush(stderr);
		}
	}
#endif
	BYTE* pData;

	if (mzoom>=ZOOMTHRESHOLD3)
	{
		int numnotloaded=0;
		{for (int x=sstartx;x<endx;x++)
			for (int y=sstarty;y<endy;y++)
				if (!File_Man.LoadedNumberedFile(m_MapFiles[31-y][x]))
					numnotloaded++;
		}
		if (numnotloaded>4)
		{
			pDC->FillSolidRect(CRect(rect.left,rect.top,rect.right,rect.bottom),
							RGB(127,147,137));
		}
		{for (int x=sstartx;x<endx;x++)
			for (int y=sstarty;y<endy;y++)
				fileblock(m_MapFiles[31-y][x],NULL);
		}
		for (int x=sstartx;x<endx;x++)
		{
			for (int y=sstarty;y<endy;y++)
			{
				fileblock fb(m_MapFiles[31-y][x]);
				pData=(BYTE*)getdata(fb);
				if (pData && pData[0]=='B' && pData[1]=='M')
				{
					BITMAPFILEHEADER* pFile=(BITMAPFILEHEADER*)pData;
					BITMAPINFO* pInfo=(BITMAPINFO*)(pData+sizeof(BITMAPFILEHEADER));
					pData+=pFile->bfOffBits;
					SetStretchBltMode(hDC,HALFTONE);
					if (mzoom>45)
					{
						int X=((x-startx)*zoomsquaresize)-(m_scrollpoint.x%zoomsquaresize),
							Y=((y-starty)*zoomsquaresize)-(m_scrollpoint.y%zoomsquaresize),
							SQS=zoomsquaresize/2+1,
							sqsp1o2=(squaresize+1)/2;
						StretchDIBits(hDC,X,Y+SQS,
							SQS,SQS,
							0,0,sqsp1o2,sqsp1o2,
							pData,pInfo,DIB_RGB_COLORS,SRCCOPY);
						StretchDIBits(hDC,X+SQS,Y+SQS,
							SQS,SQS,
							squaresize/2,0,sqsp1o2,sqsp1o2,
							pData,pInfo,DIB_RGB_COLORS,SRCCOPY);
						StretchDIBits(hDC,X,Y,
							SQS,SQS,
							0,squaresize/2,sqsp1o2,sqsp1o2,
							pData,pInfo,DIB_RGB_COLORS,SRCCOPY);
						StretchDIBits(hDC,X+SQS,Y,
							SQS,SQS,
							squaresize/2,squaresize/2,sqsp1o2,sqsp1o2,
							pData,pInfo,DIB_RGB_COLORS,SRCCOPY);
					}
					else
					{
						StretchDIBits(hDC,					
							((x-startx)*zoomsquaresize)-(m_scrollpoint.x%zoomsquaresize),
							((y-starty)*zoomsquaresize)-(m_scrollpoint.y%zoomsquaresize),
							zoomsquaresize,zoomsquaresize,
							0,0,squaresize,squaresize,
							pData,pInfo,DIB_RGB_COLORS,SRCCOPY);
					}
				}
				CRect block(
					((x-startx)*zoomsquaresize)-(m_scrollpoint.x%zoomsquaresize),
					((y-starty)*zoomsquaresize)-(m_scrollpoint.y%zoomsquaresize),
					((1+x-startx)*zoomsquaresize)-(m_scrollpoint.x%zoomsquaresize),
					((1+y-starty)*zoomsquaresize)-(m_scrollpoint.y%zoomsquaresize)
						),inter;
				inter.IntersectRect(block,bounds);
				DrawIcons(pDC,inter);
			}
		}
	}			
	else if (mzoom>=ZOOMTHRESHOLD2)
	{
		int numnotloaded=0;
		{for (int x=sstartx;x<endx;x++)
			for (int y=sstarty;y<endy;y++)
				if (!File_Man.LoadedNumberedFile(m_MapFiles32[15-y][x]))
					numnotloaded++;
		}
		if (numnotloaded>5)
		{
			pDC->FillSolidRect(CRect(rect.left,rect.top,rect.right,rect.bottom),
							RGB(127,147,137));
		}
		{for (int x=sstartx;x<endx;x++)
			for (int y=sstarty;y<endy;y++)
				fileblock(m_MapFiles32[15-y][x],PalTrans);
		}

		for (int x=sstartx;x<endx;x++)
		{
			for (int y=sstarty;y<endy;y++)
			{
				fileblock fb(m_MapFiles32[15-y][x],PalTrans);
				pData=(BYTE*)getdata(fb);
				if (pData && pData[0]=='B' && pData[1]=='M')
				{
					BITMAPFILEHEADER* pFile=(BITMAPFILEHEADER*)pData;
					BITMAPINFO* pInfo=(BITMAPINFO*)(pData+sizeof(BITMAPFILEHEADER));
					pData+=pFile->bfOffBits;
					{
						SetDIBitsToDevice(hDC,
							((x-startx)*zoomsquaresize)-(m_scrollpoint.x%zoomsquaresize),
							((y-starty)*zoomsquaresize)-(m_scrollpoint.y%zoomsquaresize),
							zoomsquaresize,zoomsquaresize,
							0,0,0,squaresize,
							pData,pInfo,DIB_RGB_COLORS);
					}
				}
				CRect block(
					((x-startx)*zoomsquaresize)-(m_scrollpoint.x%zoomsquaresize),
					((y-starty)*zoomsquaresize)-(m_scrollpoint.y%zoomsquaresize),
					((1+x-startx)*zoomsquaresize)-(m_scrollpoint.x%zoomsquaresize),
					((1+y-starty)*zoomsquaresize)-(m_scrollpoint.y%zoomsquaresize)
						),inter;
				inter.IntersectRect(block,bounds);
				DrawIcons(pDC,inter);
			}
		}
	}			
	else 
	{
		if (sstartx<0)	sstartx=0;
		if (sstarty<0)	sstarty=0;
		if (endx>=areax)	endx=areax;
		if (endy>=areay)	endy=areay;
		int	numnotloaded=0;
		{for (int x=sstartx;x<endx;x++)
			for (int y=sstarty;y<endy;y++)
				if (!File_Man.LoadedNumberedFile(FileNum(startfile+x+areax*(areay-y-1))))
					numnotloaded++;
		}
		if (numnotloaded>5)
		{
			pDC->FillSolidRect(CRect(rect.left,rect.top,rect.right,rect.bottom),
							RGB(127,147,137));
		}
		{for (int x=sstartx;x<endx;x++)
			for (int y=sstarty;y<endy;y++)
				fileblock(FileNum(startfile+x+areax*(areay-y-1)),PalTrans);
		}
		for (int x=sstartx;x<endx;x++)
		{
			for (int y=sstarty;y<endy;y++)
			{
				fileblock fb(FileNum(startfile+x+areax*(areay-y-1)),PalTrans);
				pData=(BYTE*)getdata(fb);
				if (pData && pData[0]=='B' && pData[1]=='M')
				{
					BITMAPFILEHEADER* pFile=(BITMAPFILEHEADER*)pData;
					BITMAPINFO* pInfo=(BITMAPINFO*)(pData+sizeof(BITMAPFILEHEADER));
					pData+=pFile->bfOffBits;
					SetDIBitsToDevice(hDC,
						((x-startx)*zoomsquaresize)-(m_scrollpoint.x%zoomsquaresize),
						((y-starty)*zoomsquaresize)-(m_scrollpoint.y%zoomsquaresize),
						zoomsquaresize,zoomsquaresize,
						0,0,0,squaresize,
						pData,pInfo,DIB_RGB_COLORS);
				}
				CRect block(
					((x-startx)*zoomsquaresize)-(m_scrollpoint.x%zoomsquaresize),
					((y-starty)*zoomsquaresize)-(m_scrollpoint.y%zoomsquaresize),
					((1+x-startx)*zoomsquaresize)-(m_scrollpoint.x%zoomsquaresize),
					((1+y-starty)*zoomsquaresize)-(m_scrollpoint.y%zoomsquaresize)
						),inter;
				inter.IntersectRect(block,bounds);
				DrawIcons(pDC,inter);

			}
		}
	}
	if (rect.right>m_size.cx) 
		pDC->FillSolidRect(CRect(m_size.cx,0,rect.right,rect.bottom),
							RGB(0,0,0));
	if (rect.bottom>m_size.cy)
		pDC->FillSolidRect(CRect(0,m_size.cy,rect.right,rect.bottom),
							RGB(0,0,0));
#if BOB_LINUX
	DrawIcons(pDC, bounds);
#endif

	PlotRoutes(pDC);
	if (m_mapdlg.m_LButtonDown && m_mapdlg.m_bDragging && m_mapdlg.m_buttonid)
		DrawDraggingRoutes(pDC,UniqueID(m_mapdlg.m_buttonid)) ;

	ItemBasePtr p;
	int px,py;
	p=Persons2::ConvertPtrUID(UniqueID(m_mapdlg.m_hintid));
	if (	(p))
	{
		ScreenXY(p,px,py,0,0);

			DrawIconText(pDC,px,py,UniqueID(m_mapdlg.m_hintid), m_mapdlg.m_buttonid==m_mapdlg.m_hintid);
	}

	PlotDebugInfo(pDC);
	m_drawing=FALSE;
}
void CMIGView::OnVScroll(UINT nSBCode, UINT nPos, CScrollBar* pScrollBar) 
{
}


void CMIGView::OnHScroll(UINT nSBCode, UINT nPos, CScrollBar* pScrollBar) 
{
}

void CMIGView::UpdateScrollbars()
{

	if (!m_mapdlg.m_hWnd) return;
#ifdef BOB_LINUX
	if (getenv("BOB_TRACE_MAPEXT"))
	{
		static int lastpage = -99; static time_t last = 0; time_t now = 0; ::time(&now);
		CRect r; GetClientRect(r);
		if (m_currentpage != lastpage || now != last)
		{
			lastpage = m_currentpage; last = now;
			fprintf(stderr, "[mapext] UpdateScrollbars page=%d scroll=(%ld,%ld) size=(%ld,%ld) client=(%ld,%ld)"
					"  limit=(%ld,%ld) %s\n",
					(int)m_currentpage, (long)m_scrollpoint.x, (long)m_scrollpoint.y,
					(long)m_size.cx, (long)m_size.cy, (long)r.right, (long)r.bottom,
					(long)(m_size.cx - r.right), (long)(m_size.cy - r.bottom),
					m_currentpage != 0 ? "-> SKIPS THE CLAMP" : "-> clamps");
			fflush(stderr);
		}
	}
#endif
	if (m_currentpage!=0)
	{
		m_rHorzScrollBar.ShowWindow(SW_HIDE);
		m_rVertScrollBar.ShowWindow(SW_HIDE);
	}
	else
	{
		CMainFrame* main=(CMainFrame*)AfxGetMainWnd();
		CRect rect;
		GetClientRect(rect);
		m_scrollpoint.x=min(m_scrollpoint.x,m_size.cx-rect.right);
		m_scrollpoint.x=max(m_scrollpoint.x,0);
		m_scrollpoint.y=min(m_scrollpoint.y,m_size.cy-rect.bottom);
		m_scrollpoint.y=max(m_scrollpoint.y,0);
		int vert=0;
		int horz=0;
		if (rect.right<(int)m_size.cx)
		{
			m_rHorzScrollBar.SetMinValue(0);
			m_rHorzScrollBar.SetMaxValue(m_size.cx-rect.right);
			m_rHorzScrollBar.SetPageSize(rect.right);
			m_rHorzScrollBar.SetScrollPos(m_scrollpoint.x);
			horz=16;
			m_rHorzScrollBar.ShowWindow(SW_SHOW);
			m_rHorzScrollBar.BringWindowToTop();
		}
		else
			m_rHorzScrollBar.ShowWindow(SW_HIDE);
		if (rect.bottom<(int)m_size.cy)
		{
			m_rVertScrollBar.SetMinValue(0);
			m_rVertScrollBar.SetMaxValue(m_size.cy-rect.bottom);
			m_rVertScrollBar.SetPageSize(rect.bottom);
			m_rVertScrollBar.SetScrollPos(m_scrollpoint.y);
			vert=16;
			if (m_rVertScrollBar.IsWindowVisible())
				main=NULL;
			m_rVertScrollBar.ShowWindow(SW_SHOW);
			if (main)
				main->PositionSysBox();
			m_rVertScrollBar.BringWindowToTop();
		}
		else
		{
			if (!m_rVertScrollBar.IsWindowVisible())
				main=NULL;
			m_rVertScrollBar.ShowWindow(SW_HIDE);
			if (main)
				main->PositionSysBox();
		}
		m_mapdlg.MoveWindow(0,0,rect.right-vert,rect.bottom-horz);
		m_rVertScrollBar.MoveWindow(rect.right-CRToolBar::SCROLLBAR_THICKNESS,0,CRToolBar::SCROLLBAR_THICKNESS,rect.bottom-horz);
		m_rHorzScrollBar.MoveWindow(0,rect.bottom-CRToolBar::SCROLLBAR_THICKNESS,rect.right-vert,CRToolBar::SCROLLBAR_THICKNESS);
#ifndef	BOB_DEMO_VER
		if (m_thumbnail)
			m_thumbnail->InvalidateMapOnly();
#endif
	}
}

void CMIGView::OnMove(int x, int y) 
{
	CView::OnMove(x, y);
	
}

void CMIGView::OnSize(UINT nType, int cx, int cy) 
{
	CView::OnSize(nType, cx, cy);
	if (m_doIexist>2)
	{
		if (m_pfullpane) m_pfullpane->UpdateSize();
		if (m_currentpage==0) m_mapdlg.Invalidate();
	}
	UpdateScrollbars();
	m_doIexist++;
}

BOOL CMIGView::OnEraseBkgnd(CDC* pDC) 
{
	if (m_currentpage!=0)
		{
			CRect rect;
			GetClientRect(rect);
			pDC->FillRect(rect, CBrush::FromHandle((HBRUSH)GetStockObject(BLACK_BRUSH)));
		}
	return TRUE;
}

void CMIGView::OnLButtonDown(UINT nFlags, CPoint point) 
{
	CView::OnLButtonDown(nFlags, point);

}

void CMIGView::OnMouseMove(UINT nFlags, CPoint point) 
{
		CRect rect;
		GetWindowRect(rect);
		m_popupPoint=point-rect.TopLeft();

	CView::OnMouseMove(nFlags, point);
}

void CMIGView::OnLButtonUp(UINT nFlags, CPoint point) 
{
	CView::OnLButtonUp(nFlags, point);
}

#ifndef	BOB_DEMO_VER

void CMIGView::LaunchMap(bool firsttime)
{

	_Miles.GoingToMapScreen();

	m_pfullpane->DestroyWindow();
#if BOB_LINUX
	fprintf(stderr, "[fullpane] LEAVE page=0 (LaunchMap firsttime=%d)\n", (int)firsttime);
#endif
	m_currentpage=0;
	m_pfullpane=NULL;
	CMainFrame* main=(CMainFrame*)AfxGetMainWnd();
	main->ShowToolbars(firsttime);
	main->m_reportbar.Refresh(true);
	main->m_titlebar.Redraw();
	m_mapdlg.ShowWindow(SW_SHOW);
	m_mapdlg.BringWindowToTop();
	m_mapdlg.Invalidate();
	UpdateScrollbars();

}

#endif

#if BOB_LINUX
extern "C" int g_bob_map_active;
#endif
void CMIGView::LaunchFullPane(FullScreen * startscreen,SaveData::ResUI reqres)
{
	m_currentpage=1;
#if BOB_LINUX
	{
		static int noHandoff = -1;
		if (noHandoff < 0) noHandoff = getenv("BOB_NO_PAGE_HANDOFF") ? 1 : 0;
		if (!noHandoff) {
			g_bob_map_active = 0;
		}
	}
	fprintf(stderr, "[fullpane] ENTER page=1 startscreen=%p reqres=%d caller=%p\n",
		(void*)startscreen, (int)reqres, __builtin_return_address(0));
#endif
	CMainFrame* main=(CMainFrame*)AfxGetMainWnd();
#ifndef	BOB_DEMO_VER
		main->HideToolbars();
	main->CloseToolChildren();
	m_mapdlg.ShowWindow(SW_HIDE);
#endif
	UpdateScrollbars();
	main->OnGoBig();
	Save_Data.ChangeMode(reqres);
	m_pfullpane=new RFullPanelDial;
	m_pfullpane->LaunchMain(startscreen);
}

void CMIGView::OnScrollHorzScrollbar(long nPos) 
{
	if (m_drawing) return;
	CPoint oldscrollpoint=m_scrollpoint;
	if (m_scrollpoint.x!=nPos)
	{
		m_drawing=TRUE;
		m_scrollpoint.x=nPos;
	}
	UpdateScrollbars();
	m_mapdlg.ScrollWindow(oldscrollpoint.x-m_scrollpoint.x,oldscrollpoint.y-m_scrollpoint.y);
}

void CMIGView::OnScrollVertScrollbar(long nPos) 
{
	if (m_drawing) return;
	CPoint oldscrollpoint=m_scrollpoint;
	if (m_scrollpoint.y!=nPos)
	{
		m_drawing=TRUE;
		m_scrollpoint.y=nPos;
	}
	UpdateScrollbars();
	m_mapdlg.ScrollWindow(oldscrollpoint.x-m_scrollpoint.x,oldscrollpoint.y-m_scrollpoint.y);
}

#define	 DIALCLASS	CMIGView
#pragma warnmsg("Windows message functions:")
#include	"RDIALMSG.CPP"
#undef	 DIALCLASS

FileNum  CMIGView::OnGetArt()
{
	return FIL_NULL;
}
long CMIGView::OnGetXYOffset()
{
	return 0;
}

void CMIGView::OnActiveXScroll(int,int)
{
}
void	CMIGView::SetHiLightInfo(int pack, int squadline, UniqueID wp, bool fullgroup)
{	
	bool	needtoredoglobrefs=wp &&(Todays_Packages.hipack!=pack || Todays_Packages.hiwp==UID_NULL);
	Todays_Packages.oldhipack = Todays_Packages.hipack;
	Todays_Packages.oldhisquad = Todays_Packages.hisquad;
	Todays_Packages.hipack = pack;
	Todays_Packages.hisquad = squadline;
	Todays_Packages.hiwp = wp;
	if (needtoredoglobrefs)
	{
		Todays_Packages.pack[pack].SetTargetGlobrefs();
		Todays_Packages.pack[pack].SetGlobRefsForRoute(Todays_Packages.pack[pack].route);

	}
	if(wp != UID_NULL)
		RDialog::m_pView->m_mapdlg.ResetIcon(Todays_Packages.hiwp);

}			  



CScrollBar* CMIGView::GetScrollBarCtrl(int nBar) const
{
	return CView::GetScrollBarCtrl(nBar);
}

BOOL CMIGView::OnMouseWheel(UINT nFlags, short zDelta, CPoint pt) 
{
	if (Rtestsh1::Start3d(Rtestsh1::S3D_STOPPED)==Rtestsh1::S3D_GOING)
		return false;
	if (!m_currentpage)
	{

		if (zDelta)
			if (zDelta<0)
				if (m_zoom>=ZOOMTHRESHOLD3)
					if (zDelta<-900)
						m_zoom=m_zoom*0.5;
					else
						m_zoom=m_zoom*(1.0+zDelta/1200.0);
				else
					m_zoom=m_zoom*0.5;
			else
				if (m_zoom>=ZOOMTHRESHOLD3)
					if (zDelta>900)
						m_zoom=m_zoom*2.0;
					else
						m_zoom=m_zoom*(1.0+zDelta/960.0);
				else
					if (m_zoom>=ZOOMTHRESHOLD2)
						m_zoom=ZOOMTHRESHOLD3;
					else
						m_zoom=m_zoom*2.0;

		Zoom(m_popupPoint);
	}
	return CView::OnMouseWheel(nFlags, zDelta, pt);
}



LRESULT CMIGView::DefWindowProc(UINT message, WPARAM wParam, LPARAM lParam) 
{
	
	int rv= CView::DefWindowProc(message, wParam, lParam);
	return rv;
}

#if BOB_LINUX
extern "C" void bob_map_nav(int dx, int dy, int zoomSteps)
{
	CMIGView* v = RDialog::m_pView;
	if (!v) return;
	if (dx || dy) {
		v->m_scrollpoint.x += dx;
		v->m_scrollpoint.y += dy;
		v->Zoom(CPoint(0,0), true);
	}
	if (zoomSteps) {
		CRect rect; v->GetClientRect(rect);
		CPoint centre(rect.right/2, rect.bottom/2);
		for (int i = 0; i < zoomSteps; i++) { v->m_oldzoom = v->m_zoom; v->m_zoom *= 2; v->Zoom(centre, true); }
		for (int i = 0; i > zoomSteps; i--) { v->m_oldzoom = v->m_zoom; v->m_zoom /= 2; v->Zoom(centre, true); }
	}
}
#endif

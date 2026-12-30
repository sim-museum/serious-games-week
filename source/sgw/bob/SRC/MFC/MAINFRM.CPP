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
#undef	HtmlHelp
#undef	HtmlHelpA
#undef	HtmlHelpU
#include	"HTMLHELP.H"


#include "MAINFRM.H"
#include <afxpriv.h>
#include "MIGVIEW.H"
#include "FILEMAN.H"
#include "UIICONS.H"
#include "WINMOVE.H"
#include	"STUB3D.H"
#include	"SHAPES.H"
#include	"MILES.H"
#include	"RCHATTER.H"
#ifdef _DEBUG
#ifndef	THIS_FILE_DEFINED
#undef THIS_FILE
static char THIS_FILE[] = __FILE__;
#endif
#endif
bool	HELPWASLAUNCHEDRECENTLY=false;

extern CFont* g_AllFonts[MAXFONTS][4];
#ifndef	BOB_DEMO_VER
CRToolBar*	CMainFrame::toolbars[TB_TOTAL]={NULL};
#endif

IMPLEMENT_DYNCREATE(CMainFrame, CFrameWnd)

BEGIN_MESSAGE_MAP(CMainFrame, CFrameWnd)
	ON_WM_CREATE()
	ON_WM_PAINT()
	ON_COMMAND(ID_HELP, OnHelp)
	ON_COMMAND(ID_HELP_FINDER, OnHelpFinder)
	ON_COMMAND(ID_CONTEXT_HELP, OnContextHelp)
	ON_WM_SIZE()
	ON_WM_MOVE()
	ON_WM_HSCROLL()
	ON_WM_VSCROLL()
	ON_WM_ERASEBKGND()
	ON_WM_CLOSE()
	ON_WM_GETMINMAXINFO()
	ON_WM_ACTIVATE()
	ON_WM_ACTIVATEAPP()
	ON_WM_DEVMODECHANGE()
	ON_COMMAND(ID_CONTEXT_HELP, CFrameWnd::OnContextHelp)
	ON_COMMAND(ID_DEFAULT_HELP, OnHelpFinder)
	ON_MESSAGE( WM_COMMANDHELP,OnCommandHelp)

END_MESSAGE_MAP()

static UINT indicators[] =
{
	ID_SEPARATOR,
	ID_INDICATOR_CAPS,
	ID_INDICATOR_NUM,
	ID_INDICATOR_SCRL,
};

#define NOT_TOPMOST

CMainFrame::CMainFrame()
#ifndef	BOB_DEMO_VER
:	m_reportbar(IntellMessages::Make),
	m_commsbar(RadioComms::Make)
#endif
{
	m_doIExist=0;
	m_bHideToolbars=TRUE;
	havedrawn=havesafe=false;
}

CMainFrame::~CMainFrame()
{
	for (int i=0;i<MAXFONTS;i++)
	{
		for (int j=0;j<4;j++)
		{
			if (g_AllFonts[i][j]!=NULL)
			{
				delete g_AllFonts[i][j];
			}
		}
	}
	if (RDialog::m_pMessageBox)
		delete RDialog::m_pMessageBox;
	if (RDialog::m_pHintBox)
		delete RDialog::m_pHintBox;
	if (RDialog::m_pListBox)
		delete RDialog::m_pListBox;
}

int CMainFrame::OnCreate(LPCREATESTRUCT lpCreateStruct)
{
	if (CFrameWnd::OnCreate(lpCreateStruct) == -1)
		return -1;
	return 0;
}

BOOL CMainFrame::PreCreateWindow(CREATESTRUCT& cs)
{

	return CFrameWnd::PreCreateWindow(cs);
}

#ifdef _DEBUG
void CMainFrame::AssertValid() const
{
	CFrameWnd::AssertValid();
}

void CMainFrame::Dump(CDumpContext& dc) const
{
	CFrameWnd::Dump(dc);
}

#endif

void CMainFrame::OnBye() 
{
#ifndef	BOB_DEMO_VER
	int rv = RDialog::RMessageBox(IDS_QUITGAME, IDS_AREYOUSURE,IDS_SAVE,IDS_YES,IDS_CANCEL);
	if (rv==0)
	{
		MiscToolBar().OpenSaveOnly(true);

		return;
	}
	else
	if (rv<2)
	{
		if (RFullPanelDial::incomms)
		{
 			_DPlay.ExitDirectPlay();
		}

		ExitCampaign();

		RDialog::m_pView->LaunchFullPane(&RFullPanelDial::title);	
	}
#endif
}

void	CMainFrame::ExitCampaign()
{
	SHAPESTUFF.UnLoadRequiredShapes();
	_Miles.KillAll();
	_Radio.Enter3D(false);


	Todays_Packages.WipeAll();
}

void CMainFrame::OnGoSmall() 
{
	if (m_bHideToolbars)
		ShowToolbars(false);
	else
		HideToolbars();
#ifndef	BOB_DEMO_VER
	m_wndSystemBox->InDialAncestor()->ShowWindow(SW_SHOW);
#endif
}

void CMainFrame::OnGoBig() 
{
		ModifyStyle(WS_THICKFRAME,NULL);
		HELPWASLAUNCHEDRECENTLY=false;
	ShowWindow(SW_SHOWMAXIMIZED);
}

void CMainFrame::OnGoNormal() 
{
		ModifyStyle(NULL,WS_THICKFRAME);
	ShowWindow(SW_SHOWNORMAL);
}

void CMainFrame::Initialise()
{
	CMIGView* view = (CMIGView*)GetActiveView();
		m_doIExist=2;	

		CRect rect;

#ifndef	BOB_DEMO_VER
		m_titlebar.Create(TitleBar::IDD,view);
		m_titlebar.GetWindowRect(rect);
		m_titlebar.Init(this,rect.Width(),rect.Width(),CRToolBar::TOOBAR_THICKNESS,AFX_IDW_DOCKBAR_BOTTOM,0,CBRS_ALIGN_TOP | CBRS_ALIGN_BOTTOM);

		m_toolbar2.Create(CMainToolbar::IDD,view);
		m_toolbar2.GetWindowRect(rect);
		m_toolbar2.Init(this,rect.Width(),rect.Width(),CRToolBar::TOOBAR_THICKNESS,AFX_IDW_DOCKBAR_BOTTOM,0,CBRS_ALIGN_TOP | CBRS_ALIGN_BOTTOM);
		m_reportbar.Create(m_reportbar.IDD,view);
		m_reportbar.GetWindowRect(rect);
		m_reportbar.Init(this,rect.Width(),rect.Width(),CRToolBar::TOOBAR_THICKNESS,AFX_IDW_DOCKBAR_BOTTOM,0,CBRS_ALIGN_TOP | CBRS_ALIGN_BOTTOM);

		m_toolbar3.Create(CMiscToolbar::IDD,view);
		m_toolbar3.GetWindowRect(rect);
		m_toolbar3.Init(this,rect.Width(),rect.Width(),CRToolBar::TOOBAR_THICKNESS,AFX_IDW_DOCKBAR_BOTTOM,0,CBRS_ALIGN_TOP | CBRS_ALIGN_BOTTOM);

		m_spacebar.Create(m_spacebar.IDD,view);
		m_spacebar.GetWindowRect(rect);
		m_spacebar.Init(this,1000,1000,CRToolBar::TOPBAR_THICKNESS,AFX_IDW_DOCKBAR_BOTTOM,0,CBRS_ALIGN_BOTTOM);
		m_toolbar4.Create(m_toolbar4.IDD,view);
		m_toolbar4.GetWindowRect(rect);
		m_toolbar4.Init(this,500,500,CRToolBar::SIDEBAR_THICKNESS,AFX_IDW_DOCKBAR_RIGHT,4,CBRS_ALIGN_TOP+CBRS_ALIGN_LEFT+CBRS_ALIGN_RIGHT+CBRS_GRIPPER);

		view->m_pScaleBar=&m_toolbar4;

		toolbars[TB_FILTERS]=NULL;
		toolbars[TB_MAIN]=&m_toolbar2;
		toolbars[TB_MISC]=&m_toolbar3;
		toolbars[TB_TITLE]=&m_titlebar;
		toolbars[TB_REPORT]=&m_reportbar;
		toolbars[TB_COMMS]=NULL;
		toolbars[TB_STATUS]=NULL;
		toolbars[TB_SCALE]=&m_toolbar4;
		toolbars[TB_SPACE]=&m_spacebar;


		typedef	HideEdgeControl	EDGE;
		RDialog::MakeTopDialog(CRect(0,0,CRToolBar::SIDEBAR_THICKNESS,CRToolBar::TOOBAR_THICKNESS),
			DialBox(FIL_NULL,m_wndSystemBox=new CSystemBox(this),Edges(EDGE::OCCLUDE_EXACT+EDGE::ALIGN_MIN,EDGE::ALIGN_MIN,EDGE::ALIGN_MAX + EDGE::OCCLUDE_INSIDE,EDGE::ALIGN_MAX + EDGE::OCCLUDE_INSIDE)));
		PositionSysBox();

#endif

		HideToolbars();
#if BOB_LINUX
		if (getenv("BOB_FRONTEND"))
			view->LaunchFullPane(&RFullPanelDial::title,SaveData::UIR_FIRST);
		else
#endif
		view->LaunchFullPane(&RFullPanelDial::introsmack,SaveData::UIR_FIRST);
		m_doIExist=1;
}

#if BOB_LINUX
extern "C" void bob_gdi_ensure_window(void);
#endif
void	CMainFrame::InitialiseSafe()
{
	havesafe=true;
#if BOB_LINUX
	if (getenv("BOB_FRONTEND")) {
		bob_gdi_ensure_window();
		havedrawn = true;
	}
#endif
	if (havedrawn)
		Initialise();
}
void CMainFrame::OnPaint() 
{
	havedrawn=true;
	if (m_doIExist==0)
	{
		if (havesafe)
			Initialise();

	}
	if (m_doIExist==1)
	{
	}
	PAINTSTRUCT ps;
	::BeginPaint(m_hWnd, &ps);
}

void	CMainFrame::PositionSysBox() 
{
#ifndef	BOB_DEMO_VER
	if (!m_doIExist)
		return;
	if (!m_wndSystemBox)
		return;
	CRect rect;
	GetWindowRect(rect);
	CRect systemrect;

	m_wndSystemBox->InDialAncestor()->GetClientRect(systemrect);
	CRect viewrect;
	CMIGView* view = (CMIGView*)GetActiveView();
	view->GetClientRect(viewrect);
	view->ClientToScreen(viewrect);
	int	bs=(viewrect.top-rect.top)%CRToolBar::BARTHICK_MODULO;
	if (viewrect.top-rect.top+10>systemrect.bottom || view->m_currentpage!=0)
		m_wndSystemBox->InDialAncestor()->MoveWindow(CRect(rect.right-systemrect.right-bs,rect.top+bs,rect.right-bs,rect.top+systemrect.bottom+bs));
	else 
	{
		CRect	insidenoscroll	(	viewrect.right-systemrect.right,	rect.top+bs,
									viewrect.right,						rect.top+systemrect.bottom+bs),

				insidescroll	(	viewrect.right-systemrect.right-CRToolBar::SCROLLBAR_THICKNESS,	rect.top+bs,
									viewrect.right-CRToolBar::SCROLLBAR_THICKNESS,					rect.top+systemrect.bottom+bs),

				outsidescroll	(	rect.right-bs-systemrect.right,		rect.top+bs,
									rect.right-bs,						rect.top+systemrect.bottom+bs);
		{


		}
		if (m_top.IsEmpty() && m_right.IsEmpty())
			if (view->m_rVertScrollBar.IsWindowVisible())
				m_wndSystemBox->InDialAncestor()->MoveWindow( insidescroll);
			else
				m_wndSystemBox->InDialAncestor()->MoveWindow( insidenoscroll);
		else
			if (!m_right.IsEmpty() || viewrect.top-rect.top>=systemrect.bottom)
				m_wndSystemBox->InDialAncestor()->MoveWindow(outsidescroll);
			else
				m_wndSystemBox->InDialAncestor()->MoveWindow( insidescroll);

	}
#endif
}

void CMainFrame::HideToolbars()
{
	m_bHideToolbars=TRUE;
#ifndef	BOB_DEMO_VER
	m_spacebar.ShowWindow(SW_HIDE);
	m_wndSystemBox->InDialAncestor()->ShowWindow(SW_HIDE);
	UpdateToolbars(true);
#endif #ifndef	BOB_DEMO_VER
}

void CMainFrame::ShowToolbars(bool firsttime)
{
#ifndef	BOB_DEMO_VER
	m_bHideToolbars=FALSE;
	m_wndSystemBox->InDialAncestor()->ShowWindow(SW_SHOW);
	UpdateToolbars(false);
#endif #ifndef	BOB_DEMO_VER
}

void CMainFrame::RePositionLayout(int dx,int dy) 
{
	RePositionLayout(dx,dy,&m_left);
	RePositionLayout(dx,dy,&m_top);
	RePositionLayout(dx,dy,&m_right);
	RePositionLayout(dx,dy,&m_bottom);
	PositionSysBox();

}
void CMainFrame::RePositionLayout(int dx,int dy,CMainFrame::ToolBarList* toollist)
{
	POSITION position;
	CRToolBar* pToolbar;
	position=toollist->GetHeadPosition();
	int	count=toollist->GetCount();
	for (int y=0;y<count;y++)
	{
		pToolbar=toollist->GetNext(position);
		CRect rect;
 		pToolbar->GetWindowRect(rect);
		pToolbar->MoveWindow(rect+CPoint(dx,dy));
	}
}
void CMainFrame::RecalcLayout(BOOL bNotify) 
{

	CFrameWnd::RecalcLayout(bNotify);
#ifndef	BOB_DEMO_VER
	if (!m_hWnd)
		return;
	if (m_doIExist==0) return;
	CMIGView* view = (CMIGView*)GetActiveView();
	if (!view) return;
	CRect rect2;
	GetClientRect(rect2);
	if (m_bHideToolbars) 
	{
		view->MoveWindow(rect2);
		return;
	}
	m_borderRect=CRect(0,0,0,0);
	int x;
	int y;
	int count;
	int start;
	int row;
	int total;
	int priority;
	CRToolBar* pToolbar;
	CRToolBar* pPriorityToolbar;
	BOOL foundend;
	POSITION position;
	CRect rect;
	view->GetWindowRect(rect);
	CRect systemrect;

	m_wndSystemBox->GetWindowRect(systemrect);

	int totalwidth=rect2.Width()-systemrect.Width()+1;
	int totalheight=rect2.Height();
	ClientToScreen(rect2);

	position=m_top.GetHeadPosition();
	count=m_top.GetCount();
	start=0;
	row=0;
	total=0;
	priority=0;
	foundend=FALSE;
	for (y=0;y<count;y++)
	{
		pToolbar=m_top.GetNext(position);
		pToolbar->toprow=&CRToolBar::toptoprow;
		pToolbar->m_currentlength=pToolbar->m_minlength;
		total+=pToolbar->m_minlength;
		if (total>totalwidth && start!=y)
		{
			y--;
			foundend=TRUE;
			total-=pToolbar->m_minlength;
		}
		else if (pToolbar->m_priority >= priority)
		{
			priority=pToolbar->m_priority;
			pPriorityToolbar=pToolbar;
		}
		if (foundend || y==count-1)
		{
			pPriorityToolbar->m_currentlength+=totalwidth-total;
			position=m_top.FindIndex(start);
			total=0;
			for (x=start;x<=y;x++)
			{
				pToolbar=m_top.GetNext(position);
				pToolbar->m_index=x+1;
				pToolbar->SetWindowPos(this,rect2.left+total,rect2.top+(row*pToolbar->m_width),pToolbar->m_currentlength,pToolbar->m_width,SWP_NOOWNERZORDER | SWP_NOACTIVATE | SWP_NOCOPYBITS);
				pToolbar->m_row=row;
				total+=pToolbar->m_currentlength;
			}
			m_borderRect.top+=pToolbar->m_width;
			if (foundend)
			{
				start=y+1;
				row++;
				totalwidth=rect2.Width();
				total=0;
				foundend=FALSE;
				priority=0;
			}
		}
	}
	totalwidth=rect2.Width();

	position=m_bottom.GetHeadPosition();
	count=m_bottom.GetCount();
	start=0;
	row=count-1;
	total=0;
	priority=0;
	foundend=FALSE;
	int	currbottom=0,worstheight=0;

	struct	RowDesc
	{	int	left,right,priority,height,width;	}
	rowdesc[8];
	
	int	rowindex=0;
	rowdesc[rowindex].left=0;
	rowdesc[rowindex].priority=0;
	rowdesc[rowindex].height=0;
	
	for (y=0;y<=count;y++)
	{
		rowdesc[rowindex].width=total;
		if (y<count)
		{
			pToolbar=m_bottom.GetNext(position);
			pToolbar->m_currentlength=pToolbar->m_minlength;
			total+=pToolbar->m_minlength;
		}
		else
		{
			total=totalwidth+1;
		}
		if ((total>totalwidth && y!=rowdesc[rowindex].left))
		{
			rowdesc[rowindex].right=y-1;
			rowdesc[rowindex].height=worstheight;

			rowindex++;
			if (y<count)
			{
				total=pToolbar->m_minlength;
				priority=pToolbar->m_priority;
				rowdesc[rowindex].priority=y;
				rowdesc[rowindex].left=y;
				worstheight=pToolbar->m_width;
				rowdesc[rowindex].width=total;
			}
		}
		else
			if (y<count)
			{
				if (pToolbar->m_priority >= priority)
				{
					priority=pToolbar->m_priority;
					rowdesc[rowindex].priority=y;
				}
				if (pToolbar->m_width>worstheight)
					worstheight=pToolbar->m_width;
			}
	}

	currbottom=0;
	for (row=0,count=rowindex-1;row<rowindex;row++,count--)
	{
		total=0;
		currbottom+=rowdesc[row].height;
		position=m_bottom.FindIndex(rowdesc[row].priority);
		pToolbar=m_bottom.GetNext(position);
		pToolbar->m_currentlength+=totalwidth-rowdesc[row].width;

		for (y=rowdesc[row].left;y<=rowdesc[row].right;y++)
		{
			position=m_bottom.FindIndex(y);
			pToolbar=m_bottom.GetNext(position);
			pToolbar->m_index=y+1;
			pToolbar->SetWindowPos(this,rect2.left+total,rect2.top+(totalheight)-currbottom,pToolbar->m_currentlength,pToolbar->m_width,SWP_NOOWNERZORDER | SWP_NOACTIVATE | SWP_NOCOPYBITS);
			pToolbar->m_row=count;
			total+=pToolbar->m_currentlength;
		}
	}
	m_borderRect.bottom+=currbottom;
	totalheight-=(m_borderRect.bottom+m_borderRect.top);

	position=m_left.GetHeadPosition();
	count=m_left.GetCount();
	start=0;
	row=0;
	total=0;
	priority=0;
	foundend=FALSE;
	for (y=0;y<count;y++)
	{
		pToolbar=m_left.GetNext(position);
		pToolbar->m_currentlength=pToolbar->m_minlength;
		total+=pToolbar->m_minlength;
		if (total>totalheight && start!=y)
		{
			y--;
			foundend=TRUE;
			total-=pToolbar->m_minlength;
		}
		else if (pToolbar->m_priority >= priority)
		{
			priority=pToolbar->m_priority;
			pPriorityToolbar=pToolbar;
		}
		if (foundend || y==count-1)
		{
			pPriorityToolbar->m_currentlength+=totalheight-total;
			position=m_left.FindIndex(start);
			total=0;
			for (x=start;x<=y;x++)
			{
				pToolbar=m_left.GetNext(position);
				pToolbar->m_index=x+1;
				pToolbar->MoveWindow(rect2.left+(row*pToolbar->m_width),rect2.top+(m_borderRect.top+total),pToolbar->m_width,pToolbar->m_currentlength);
				pToolbar->SetWindowPos(this,rect2.left+(row*pToolbar->m_width),rect2.top+(m_borderRect.top+total),pToolbar->m_width,pToolbar->m_currentlength,SWP_NOOWNERZORDER | SWP_NOACTIVATE | SWP_NOCOPYBITS);
				pToolbar->m_row=row;
				total+=pToolbar->m_currentlength;
			}
			m_borderRect.left+=pToolbar->m_width;
			if (foundend)
			{
				start=y+1;
				row++;
				total=0;
				foundend=FALSE;
				priority=0;
			}
		}
	}

	position=m_right.GetHeadPosition();
	count=m_right.GetCount();
	start=0;
	row=0;
	priority=0;
	foundend=FALSE;
	
	int	yfix=0;
	if (m_top.IsEmpty())
		yfix=systemrect.Height();
	total=yfix;
	for (y=0;y<count;y++)
	{
		pToolbar=m_right.GetNext(position);
		pToolbar->m_currentlength=pToolbar->m_minlength;
		total+=pToolbar->m_minlength;
		if (total>totalheight && start!=y)
		{
			y--;
			foundend=TRUE;
			total-=pToolbar->m_minlength;
		}
		else if (pToolbar->m_priority >= priority)
		{
			priority=pToolbar->m_priority;
			pPriorityToolbar=pToolbar;
		}
		if (foundend || y==count-1)
		{
			pPriorityToolbar->m_currentlength+=totalheight-total;
			position=m_right.FindIndex(start);
			total=yfix;
			yfix=0;
			for (x=start;x<=y;x++)
			{
				pToolbar=m_right.GetNext(position);
				pToolbar->m_index=x+1;
				pToolbar->SetWindowPos(this,rect2.left+totalwidth-pToolbar->m_width-(row*pToolbar->m_width),rect2.top+m_borderRect.top+total,pToolbar->m_width,pToolbar->m_currentlength,SWP_NOOWNERZORDER | SWP_NOACTIVATE | SWP_NOCOPYBITS);
				pToolbar->m_row=row;
				total+=pToolbar->m_currentlength;
			}
			m_borderRect.right+=pToolbar->m_width;
			if (foundend)
			{
				start=y+1;
				row++;
				total=0;
				foundend=FALSE;
				priority=0;
			}
		}
	}
	rect-=rect2.TopLeft();
	view->MoveWindow(CRect(rect.left+m_borderRect.left,rect.top+m_borderRect.top,rect.right-m_borderRect.right,rect.bottom-m_borderRect.bottom));

	m_wndSystemBox->InDialAncestor()->SetWindowPos(&wndTop,0,0,0,0,SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
	PositionSysBox();
#endif
}

void	Campaign::GlobalRefreshData()
{
#ifndef	BOB_DEMO_VER

	MainToolBar().GlobalRefreshData();
	MiscToolBar().GlobalRefreshData();
	TitleBarPtr().GlobalRefreshData();
	((CMainFrame*)AfxGetMainWnd())->m_reportbar.GlobalRefreshData();
#endif
}

#if BOB_LINUX
int	bob_intercept_offer_open()
{
	return MainToolBar().LoggedChild(CMainToolbar::INTERCEPTOFFERED) != NULL;
}
#endif
bool	Campaign::AnyDialogsOpen()
{
#ifndef	BOB_DEMO_VER

	if (MainToolBar().LoggedChild()!=-1) return true;
	if (MiscToolBar().LoggedChild()>MiscToolBar().ZOOMLEVEL) return true;
#endif
	return false;
}
LRESULT CMainFrame::WindowProc(UINT message, WPARAM wParam, LPARAM lParam) 
{
#ifndef NDEBUG
	return CFrameWnd::WindowProc(message, wParam, lParam);
#else
	return 0;
#endif

}

#ifndef	BOB_DEMO_VER

void CMainFrame::UpdateToolbars(bool	hideall)
{
	for (int t=0,i=0;t<TB_TOTAL;t++)
	{
		if (toolbars[t])
			if (hideall)
				toolbars[t]->ReAttach(false,false);
			else
				if (Save_Data.toolbars[ToolBars(t)])
					toolbars[t]->ReAttach(true,false,i++);
				else
					toolbars[t]->ReAttach(false,false);
	}
	RecalcLayout();
	MainToolBar().TailorHints();
	m_toolbar3.m_dialids[m_toolbar3.DIRECTIVESTOGGLE].SetPressed(!MMC.directivespopup);
	m_toolbar3.m_dialids[m_toolbar3.DIRECTIVESTOGGLE].SetHintString(RESSTRING(DIRECTIVES)+": "+RESLIST(OFF,!MMC.directivespopup));

}

#endif

#ifndef	BOB_DEMO_VER

void CMainFrame::CloseToolChildren(RDialog* skipthis)
{
	for (int t=0;t<TB_TOTAL;t++)
	{
		if (toolbars[t])
			toolbars[t]->CloseLoggedChildren(skipthis);
	}
	m_wndSystemBox->CloseLoggedChildren(skipthis);
}

#endif

void CMainFrame::OnHelp() 
{
	if (!Inst3d::InThe3D())
	{
		HELPWASLAUNCHEDRECENTLY=true;
		CFrameWnd::OnHelp() ;
	}
}

void CMainFrame::OnHelpFinder() 
{
	if (!Inst3d::InThe3D())
		CFrameWnd::OnHelpFinder() ;
	
}

void CMainFrame::OnContextHelp() 
{
	if (!Inst3d::InThe3D())
		CFrameWnd::OnContextHelp() ;
	
}
LRESULT CMainFrame::OnCommandHelp(WPARAM w, LPARAM lParam)
{
	if (!Inst3d::InThe3D())
	{
		CMIGView* view = (CMIGView*)GetActiveView();
		if ((disablehelp&1)==0 || (view && view->m_currentpage==0))
		{
			if (Todays_Packages.localplayer == NAT_RAF)
				AfxGetApp()->WinHelp(HID_BASE_RESOURCE+IDD_RAFCOMMANDBRIEFING);
			else
				AfxGetApp()->WinHelp(HID_BASE_RESOURCE+IDD_RAFCOMMANDBRIEFING);
		}
	}
	return 1;
}

void CMainFrame::WinHelp(DWORD dwData, UINT nCmd)
{
	if (RDialog::m_pHintBox)
		RDialog::m_pHintBox->ShowWindow(false);
	CWinApp* pApp = AfxGetApp();
	ASSERT_VALID(pApp);
	ASSERT(pApp->m_pszHelpFilePath != NULL);

	CWaitCursor wait;
	if (IsFrameWnd())
	{
		CFrameWnd* pFrameWnd = (CFrameWnd*)this;
		pFrameWnd->ExitHelpMode();
	}

	SendMessage(WM_CANCELMODE);
	SendMessageToDescendants(WM_CANCELMODE, 0, 0, TRUE, TRUE);

	CWnd* pWnd = GetTopLevelParent();
	pWnd->SendMessage(WM_CANCELMODE);
	pWnd->SendMessageToDescendants(WM_CANCELMODE, 0, 0, TRUE, TRUE);

	HWND hWndCapture = ::GetCapture();
	if (hWndCapture != NULL)
		::SendMessage(hWndCapture, WM_CANCELMODE, 0, 0);

	TRACE3("WinHelp: pszHelpFile = '%s', dwData: $%lx, fuCommand: %d.\n",
		pApp->m_pszHelpFilePath, dwData, nCmd);

	switch (nCmd)
	{
	case	HELP_CONTEXT:
			nCmd=HH_HELP_CONTEXT;
			break;
	}

	if (!HtmlHelp(pWnd->m_hWnd, pApp->m_pszHelpFilePath, nCmd, dwData&0xffff))
	{
		dwData=IDD_RAFCOMMANDBRIEFING;
		if (!HtmlHelp(pWnd->m_hWnd, pApp->m_pszHelpFilePath, nCmd, dwData&0xffff))
			AfxMessageBox((LPCSTR)(uintptr_t)AFX_IDP_FAILED_TO_LAUNCH_HELP);
	}
}

void CMainFrame::OnMove(int x, int y) 
{
	
}

void CMainFrame::OnSize(UINT nType, int cx, int cy)
{
	if (m_doIExist==1)
		PositionSysBox();
	if (nType==SIZE_MINIMIZED)
	{
		bAppMinimized=true;
	}
	else if (bAppMinimized)
	{
		bAppMinimized=false;
	}
	HELPWASLAUNCHEDRECENTLY=false;
	CFrameWnd::OnSize(nType,cx,cy);
}

void CMainFrame::OnHScroll(UINT nSBCode, UINT nPos, CScrollBar* pScrollBar) 
{
	
	CFrameWnd::OnHScroll(nSBCode, nPos, pScrollBar);
}

void CMainFrame::OnVScroll(UINT nSBCode, UINT nPos, CScrollBar* pScrollBar) 
{
	
	CFrameWnd::OnVScroll(nSBCode, nPos, pScrollBar);
}

BOOL CMainFrame::OnEraseBkgnd(CDC* pDC) 
{
	
	return true;
}

void CMainFrame::OnClose() 
{
	m_doIExist=false;
	fprintf(stderr,"[onclose] entered; calling ChangeMode(UIR_FIRST)\n"); fflush(stderr);
	Save_Data.ChangeMode(SaveData::UIR_FIRST);
	fprintf(stderr,"[onclose] ChangeMode RETURNED; calling CFrameWnd::OnClose()\n"); fflush(stderr);

	CFrameWnd::OnClose();
	fprintf(stderr,"[onclose] CFrameWnd::OnClose returned\n"); fflush(stderr);
}

void CMainFrame::OnGetMinMaxInfo(MINMAXINFO FAR* lpMMI) 
{
	
	CFrameWnd::OnGetMinMaxInfo(lpMMI);
	lpMMI->ptMinTrackSize=CPoint(300,400);
}

void CMainFrame::OnActivate(UINT nState, CWnd* pWndOther, BOOL bMinimized) 
{
#ifdef NDEBUG
 	if (!pWndOther)
		if (Inst3d::InThe3D())
		{
			if (!nState)	Inst3d::ReleaseDirectX();
			else
			{
				Inst3d::RestoreDirectX();
				CMIGView* view=(CMIGView*)GetActiveView();
				RFullPanelDial*	dial=GetFullPanel(view);
				dial->LaunchScreen(&RFullPanelDial::quickmissionflight);
			}
		}
#endif

	CFrameWnd::OnActivate(nState, pWndOther, bMinimized);
	
}
static BOOL CALLBACK EnumThreadWndProc(  HWND hwnd,  LPARAM lParam)
{
	*(intptr_t*)lParam=(intptr_t)hwnd;
	return	FALSE;
}
   

void CMainFrame::OnActivateApp(BOOL bActive, HTASK hTask) 
{
	CFrameWnd::OnActivateApp(bActive, (DWORD)(uintptr_t)hTask);
	
		if (!bActive)
		{  
		}
		else
		{
		}
	
}

void CMainFrame::OnDevModeChange(LPTSTR lpDeviceName) 
{
	CFrameWnd::OnDevModeChange(lpDeviceName);
	
}

LRESULT CMainFrame::DefWindowProc(UINT message, WPARAM wParam, LPARAM lParam) 
{
	
	int rv= CFrameWnd::DefWindowProc(message, wParam, lParam);
	return rv;
}

#if BOB_LINUX
extern "C" int bob_ole_draw_toolbar(CWnd*, int, int, int);
extern "C" int bob_ole_draw_toolbar_ids(CWnd*, int, int, int, const int*, int);
extern "C" int bob_ole_draw_panel(CWnd*, int, int);
extern "C" void bob_gdi_setdibits_origin(int, int);
static int g_sysboxX = 0, g_sysboxY = 0, g_sysboxW = 0, g_sysboxH = 0;
extern "C" int bob_dlg_dialog_size(int dlgId, int* w, int* h);
extern "C" int bob_ole_draw_panel(CWnd* dialog, int ox, int oy);
extern "C" int bob_plain_map(void);
extern "C" const char* bob_scr_open_name(void);
extern "C" int bob_scr_stacked(const char*);
extern "C" int bob_scr_revealed(void);
extern "C" int bob_camp_simple(void);
extern "C" int bob_plain_hides(int tb, int slot)
{
	if (!bob_plain_map()) return 0;
	const char* n = bob_scr_open_name();
	if (!n) n = "";
	static const struct { const char* name; int tb, slot; } m[] = {
		{ "dossier", TB_MAIN, CMainToolbar::DOSSIER }, { "dossier", TB_MAIN, CMainToolbar::ACDOSSIER },
		{ "takeover", TB_MAIN, CMainToolbar::TAKEOVEROFFERED },
		{ "acalloc", TB_MAIN, CMainToolbar::ACALLOC }, { "bases", TB_MAIN, CMainToolbar::BASES },
		{ "squadlist", TB_MAIN, CMainToolbar::SQUADRONLIST }, { "geschwaderlist", TB_MAIN, CMainToolbar::SQUADRONLIST },
		{ "weather", TB_MAIN, CMainToolbar::WEATHER }, { "review", TB_MAIN, CMainToolbar::REVIEW },
		{ "logbook", TB_MAIN, CMainToolbar::PILOTDATA }, { "targetlist", TB_MAIN, CMainToolbar::ASSETLIST },
		{ "missionfolder", TB_MAIN, CMainToolbar::MISSIONFOLDER }, { "hostiles", TB_MAIN, CMainToolbar::HOSTILESLIST },
		{ "squadrondetails", TB_MAIN, CMainToolbar::ACDOSSIER },
		{ "mapfilter", TB_MISC, CMiscToolbar::MAPFILTERS }, { "loadsave", TB_MISC, CMiscToolbar::FILES },
		{ "zoomlevel", TB_MISC, CMiscToolbar::ZOOMLEVEL },
		{ "diary", TB_MAIN, CMainToolbar::DIARY },
		{ "campdebrief", TB_TITLE, TitleBar::COMBATREPORT }, { "tote", TB_TITLE, TitleBar::TOTE },
		{ "task", TB_TITLE, TitleBar::TASK }, { "taskunits", TB_TITLE, TitleBar::TASK },
		{ "route", TB_MAIN, CMainToolbar::ROUTE }, { "waypoint", TB_MAIN, CMainToolbar::WAYPOINT },
		{ "unitpick", TB_TITLE, TitleBar::ACUNIT }, { "targetpick", TB_TITLE, TitleBar::SELTRG },
		{ "thumbnail", TB_MISC, CMiscToolbar::THUMBNAIL },
	};
	if (tb == TB_MAIN && slot == CMainToolbar::TAKEOVEROFFERED && bob_camp_simple()) return 1;
	for (unsigned i = 0; i < sizeof m / sizeof *m; i++)
		if (m[i].tb == tb && m[i].slot == slot) {
			if (!strcmp(m[i].name, n) && !bob_scr_revealed()) return 1;
			if (bob_scr_stacked(m[i].name)) return 1;
		}
	return 0;
}

#include <string>
extern "C" int bob_camp_simple(void);
extern "C" int bob_camp_more_open(void);
extern "C" int bob_scr_strip_wake(const char* how);
extern "C" int bob_takeover_pending(char* text, int n);
extern "C" int bob_takeover_fly(void);
extern "C" int bob_takeover_panel(void);
extern "C" void bob_gdi_fillrect(int x, int y, int w, int h, unsigned long rgb);
struct BobCampBtn { const char* key; const char* label; const char* hint; };
static const BobCampBtn g_campBtn[] = {
	{ "pause", "Pause", "Space / pad X" }, { "x1", "1x", "key 1" }, { "x2", "2x", "key 2" }, { "x4", "4x", "key 4" },
	{ "x8", "8x", "key 8" }, { "fly", "Fly", "F / pad A" }, { "more", "More", "M / pad Start" },
};
static const int g_campN = sizeof g_campBtn / sizeof g_campBtn[0];
static int g_campX[8], g_campY = -1, g_campW = 0, g_campH = 0;
static int g_campResume = 1;
static int g_campOfferLine = 0;
static int bob_camp_speed(void)
{
	if (MMC.curracceltype == MMC.ACCEL_PAUSED) return 0;
	if (MMC.curracceltype == MMC.ACCEL_NORMAL) { int r = (int)MMC.curraccelrate; if (r == 1 || r == 2 || r == 4 || r == 8) return r; }
	return -1;
}
static int bob_camp_ready(void)
{
	return bob_camp_simple() && RDialog::m_pView && RDialog::m_pView->m_currentpage == 0 && !RDialog::messageboxopen && !Inst3d::InThe3D();
}
extern "C" int bob_camp_key(const char* key, const char* how)
{
	if (!key || !bob_camp_ready()) return 0;
	std::string k = key;
	const int sp = bob_camp_speed();
	if (k == "slower" || k == "faster") {
		static const int steps[5] = { 0, 1, 2, 4, 8 };
		int i = 0; while (i < 5 && steps[i] != sp) i++;
		if (i == 5 && k == "faster") return 1;
		int j = k == "slower" ? i - 1 : i + 1;
		if (j < 0 || j > 4) return 1;
		k = steps[j] == 0 ? "pause" : std::string("x") + (char)('0' + steps[j]);
	}
	if (k == "pause") {
		if (sp == 0) k = std::string("x") + (char)('0' + g_campResume);
		else { if (sp > 0) g_campResume = sp; TitleBarPtr().BobStripButton("pause"); }
	}
	if (k.size() == 2 && k[0] == 'x') {
		TitleBarPtr().BobStripButton(k.c_str());
		if (bob_camp_speed() > 0) g_campResume = bob_camp_speed();
	} else if (k == "fly") {
		if (!bob_takeover_fly()) { fprintf(stderr, "[campui] %s: fly -> nothing to fly now (no offer stands)\n", how); return 1; }
	} else if (k == "more") {
		bob_scr_strip_wake(how);
	} else if (k == "offer") {
		if (!bob_takeover_panel()) { fprintf(stderr, "[campui] %s: offer -> no offer stands\n", how); return 1; }
	} else if (k != "pause") return 0;
	fprintf(stderr, "[campui] %s: %s -> type=%d rate=%d\n", how, key, (int)MMC.curracceltype, (int)MMC.curraccelrate);
	return 1;
}
static void bob_camp_text_fit(int x, int y, int maxw, const char* t, int px, unsigned col)
{
	std::string s = t;
	while (s.size() > 4 && bob_gdi_text_width(s.c_str(), px) > maxw) s = s.substr(0, s.size() - 5) + "...";
	bob_gdi_text(x + 1, y + 1, s.c_str(), px, 0x201000);
	bob_gdi_text(x, y, s.c_str(), px, col);
}
static void bob_camp_paint_bar(int sw, int by)
{
	const int x0 = 468, x1 = sw - 12, gap = 6;
	int bw = (x1 - x0 - gap * (g_campN - 1)) / g_campN;
	if (bw > 132) bw = 132;
	if (bw < 56) bw = 56;
	const int bh = 60, y = by + 8;
	const int sp = bob_camp_speed();
	char offer[400] = "";
	const int canfly = bob_takeover_pending(offer, (int)sizeof offer);
	const int more = bob_camp_more_open();
	for (int i = 0; i < g_campN; i++) {
		const int x = x0 + i * (bw + gap);
		g_campX[i] = x;
		const std::string k = g_campBtn[i].key;
		bool lit = (k == "pause" && sp == 0) || (k.size() == 2 && k[0] == 'x' && sp == k[1] - '0') || (k == "fly" && canfly) || (k == "more" && more);
		bool off = k == "fly" && !canfly;
		unsigned long face = lit ? (k == "fly" ? 0x40C040 : 0xF0C030) : off ? 0x3A2C1C : 0x5A3A14;
		unsigned txt = lit ? 0x201000 : off ? 0x8A7A60 : 0xF0C030;
		bob_gdi_fillrect(x, y, bw, bh, off ? 0x6A5A40 : 0xF0C030);
		bob_gdi_fillrect(x + 2, y + 2, bw - 4, bh - 4, face);
		const int lp = 24, hp = 12;
		int lw = bob_gdi_text_width(g_campBtn[i].label, lp);
		bob_gdi_text(x + (bw - lw) / 2, y + 8, g_campBtn[i].label, lp, txt);
		int hw = bob_gdi_text_width(g_campBtn[i].hint, hp);
		if (hw <= bw - 4) bob_gdi_text(x + (bw - hw) / 2, y + bh - 18, g_campBtn[i].hint, hp, txt);
	}
	g_campY = y; g_campW = bw; g_campH = bh; g_campOfferLine = canfly;
	{ static int said = 0; if (!said) { said = 1;
		fprintf(stderr, "[campui] simple view bar: %d buttons %dx%d at y=%d, x=", g_campN, bw, bh, y);
		for (int i = 0; i < g_campN; i++) fprintf(stderr, "%s%d(%s)", i ? "," : "", g_campX[i], g_campBtn[i].key);
		fprintf(stderr, " (window %d wide)\n", sw); } }
	std::string st;
	if (canfly) st = std::string("Take over? ") + offer + "  F or pad A: fly.  O or click here: the offer.";
	else if (sp == 0) st = "Time is paused. 1, 2, 4 or 8 runs it; Fly lights up when a flight is offered to you.";
	else if (sp > 0) st = std::string("Time runs at ") + (char)('0' + sp) + "x. Fly lights up when a flight is offered to you.";
	else st = "The game's fast forward (from More). Pause, 1x to 8x take the clock back.";
	bob_camp_text_fit(x0, y + bh + 8, x1 - x0, st.c_str(), 16, canfly ? 0x80F080 : 0xF0C030);
	bob_camp_text_fit(x0, y + bh + 30, x1 - x0, "Pad: X pause, LB / RB slower / faster, A fly, Start more. Click the map's squadrons, raids and places to open them.", 13, 0xD8B060);
}
static int bob_camp_click(int cx, int cy)
{
	if (!bob_camp_simple() || g_campY < 0) return 0;
	if (g_campOfferLine && cx >= g_campX[0] && cy >= g_campY + g_campH + 4 && cy < g_campY + g_campH + 28) {
		if (!bob_camp_key("offer", "click")) fprintf(stderr, "[campui] click: offer refused (not on the map now)\n");
		return 1;
	}
	if (cy < g_campY || cy >= g_campY + g_campH) return 0;
	for (int i = 0; i < g_campN; i++)
		if (cx >= g_campX[i] && cx < g_campX[i] + g_campW) {
			if (!bob_camp_key(g_campBtn[i].key, "click")) fprintf(stderr, "[campui] click: %s refused (not on the map now)\n", g_campBtn[i].key);
			return 1;
		}
	return 0;
}

extern "C" void bob_map_paint_toolbars(int sw, int sh)
{
	CMainFrame* mf = (CMainFrame*)AfxGetMainWnd();
	{ static int e = 0; if (!e) { e = 1;
		fprintf(stderr, "[sysbox] paint walk entered: mf=%p sysbox=%p\n",
			(void*)mf, (void*)(mf ? mf->m_wndSystemBox : 0)); } }
	if (!mf) return;
	const int band = 128, by = sh - band;
	if (CMainFrame::toolbars[TB_MISC] && !bob_plain_map())
		bob_ole_draw_toolbar((CWnd*)CMainFrame::toolbars[TB_MISC], 468, by + 8, 100);
	if (CMainFrame::toolbars[TB_MAIN] && !bob_plain_map())
		bob_ole_draw_toolbar((CWnd*)CMainFrame::toolbars[TB_MAIN], 468, by + 72, 100);
	if (bob_camp_simple()) bob_camp_paint_bar(sw, by);
	if (CMainFrame::toolbars[TB_TITLE]) {
		TitleBar* tb = (TitleBar*)CMainFrame::toolbars[TB_TITLE];
		tb->Redraw(false);
		bob_ole_draw_toolbar_ids((CWnd*)tb, 0, sh - 56, 100, 0, 0);
	}
	if (CMainFrame::toolbars[TB_REPORT]) {
		((TeleType*)CMainFrame::toolbars[TB_REPORT])->Refresh(true);
		bob_ole_draw_toolbar_ids((CWnd*)CMainFrame::toolbars[TB_REPORT], 6, sh - 128 + 5, 100, 0, 0);
	}
	if (mf->m_wndSystemBox) {
		int dw = 34, dh = 50;
		bob_dlg_dialog_size(IDDT_SYSTEM, &dw, &dh);
		int px = dw * 6 / 4, py = dh * 13 / 8;
		int ox = sw - px - 8; if (ox < 0) ox = 0;
		int drawn = bob_ole_draw_panel((CWnd*)mf->m_wndSystemBox, ox, 8);
		g_sysboxX = ox; g_sysboxY = 8; g_sysboxW = px; g_sysboxH = py;
		static int said = 0;
		if (!said) { said = 1;
			fprintf(stderr, "[sysbox] panel %dx%d DLU -> %dx%d px at (%d,8): %d controls drawn\n",
				dw, dh, px, py, ox, drawn); }
	}
	else { static int said0 = 0; if (!said0) { said0 = 1;
		fprintf(stderr, "[sysbox] m_wndSystemBox is NULL -- nothing to draw\n"); } }
}

extern "C" int bob_ole_click(CWnd*, int, int);
extern "C" int bob_ole_click(CWnd*, int, int);
extern "C" int bob_ole_last_click_id;
extern "C" int bob_ole_drawn_bounds(CWnd*, int*, int*, int*, int*);
static int bob_oob_drawn_bounds(RDialog* d, int depth, int* x0, int* y0, int* x1, int* y1)
{
	if (!d || depth > 4) return 0;
	int got = bob_ole_drawn_bounds((CWnd*)d, x0, y0, x1, y1);
	for (RDialog* c = d->fchild; c; c = c->sibling) {
		int cx0, cy0, cx1, cy1;
		if (!bob_oob_drawn_bounds(c, depth + 1, &cx0, &cy0, &cx1, &cy1)) continue;
		if (!got) { *x0 = cx0; *y0 = cy0; *x1 = cx1; *y1 = cy1; got = 1; continue; }
		if (cx0 < *x0) *x0 = cx0;
		if (cy0 < *y0) *y0 = cy0;
		if (cx1 > *x1) *x1 = cx1;
		if (cy1 > *y1) *y1 = cy1;
	}
	return got;
}
static int bob_oob_click_tree(RDialog* d, int cx, int cy, int depth)
{
	if (!d || depth > 4) return 0;
	if (bob_ole_click((CWnd*)d, cx, cy)) return 1;
	for (RDialog* c = d->fchild; c; c = c->sibling)
		if (bob_oob_click_tree(c, cx, cy, depth + 1)) return 1;
	return 0;
}
extern "C" int bob_oob_click_title_glyph(int, int);
extern "C" int bob_thumb_click(int, int);
extern "C" int bob_map_click_oob(int cx, int cy)
{
	if (getenv("BOB_NO_OOB_CLICK")) return 0;
	if (bob_oob_click_title_glyph(cx, cy)) return 1;
	if (bob_thumb_click(cx, cy)) return 1;
	int order[TB_TOTAL]; int nord = 0;
	{
		static int noZ = -1;
		if (noZ < 0) noZ = getenv("BOB_NO_OOB_ZORDER") ? 1 : 0;
		if (!noZ) {
			const int painted[] = { TB_TITLE, TB_REPORT, TB_MISC, TB_MAIN };
			for (unsigned k = 0; k < sizeof painted / sizeof *painted; k++) order[nord++] = painted[k];
		}
		for (int tb = 0; tb < TB_TOTAL; tb++) {
			int dup = 0;
			for (int k = 0; k < nord; k++) if (order[k] == tb) { dup = 1; break; }
			if (!dup) order[nord++] = tb;
		}
	}
	{ static int said = 0; if (!said && getenv("BOB_TRACE_ZORDER")) { said = 1;
		fprintf(stderr, "[oobclick] hit-test order:");
		for (int k = 0; k < nord; k++) fprintf(stderr, " %d", order[k]);
		fprintf(stderr, "  (paint order is TB_MAIN=%d, TB_MISC=%d, TB_REPORT=%d)\n",
			(int)TB_MAIN, (int)TB_MISC, (int)TB_REPORT); } }
	for (int oi = 0; oi < nord; oi++) {
		int tb = order[oi];
		CRToolBar* t = CMainFrame::toolbars[tb];
		if (getenv("BOB_TRACE_ZORDER") && t && t->dialoglinks.loggedchild) {
			for (int i = 0; i < t->dialoglinks.MAX_CHILD_DIALS; i++) {
				RDialog* c = t->dialoglinks.loggedchild[i];
				if (!c) continue;
				int ax0, ay0, ax1, ay1;
				int has = bob_oob_drawn_bounds(c, 0, &ax0, &ay0, &ax1, &ay1);
				fprintf(stderr, "[zorder]   toolbar %d child %d = %s drawn=%s (%d,%d)-(%d,%d)\n",
					tb, i, typeid(*c).name(), has ? "yes" : "NO", ax0, ay0, ax1, ay1);
			}
		}
		if (!t || !t->dialoglinks.loggedchild) continue;
		for (int i = 0; i < t->dialoglinks.MAX_CHILD_DIALS; i++) {
			RDialog* d = t->dialoglinks.loggedchild[i];
			if (!d) continue;
			if (bob_plain_hides(tb, i)) continue;
			if (bob_oob_click_tree(d, cx, cy, 0)) {
				fprintf(stderr, "[oobclick] (%d,%d) consumed by toolbar %d child %d ctrl id=%d\n",
					cx, cy, tb, i, bob_ole_last_click_id);
				return 1;
			}
			int bx0, by0, bx1, by1;
			int subtree = bob_oob_drawn_bounds(d, 0, &bx0, &by0, &bx1, &by1);
			if (subtree && cx >= bx0 && cx < bx1 && cy >= by0 && cy < by1) {
				CRect r(bx0, by0, bx1, by1);
				fprintf(stderr, "[oobclick] (%d,%d) inside dialog %d/%d (%d,%d)-(%d,%d), "
					"no control -- SWALLOWED\n", cx, cy, tb, i,
					(int)r.left, (int)r.top, (int)r.right, (int)r.bottom);
				return 1;
			}
		}
	}
	return 0;
}

static int bob_tbclick(int tb, const char* what, int cx, int cy)
{
	if (!CMainFrame::toolbars[tb]) return 0;
	if (!bob_ole_click((CWnd*)CMainFrame::toolbars[tb], cx, cy)) return 0;
	fprintf(stderr, "[tbclick] (%d,%d) consumed by %s (TB_%d) ctrl id=%d\n",
		cx, cy, what, tb, bob_ole_last_click_id);
	return 1;
}
extern "C" int bob_map_click_toolbars(int cx, int cy)
{
	if (!AfxGetMainWnd()) return 0;
	if (bob_camp_click(cx, cy)) return 1;
	if (bob_tbclick(TB_TITLE, "accel row", cx, cy)) return 1;
	if (!bob_plain_map() && bob_tbclick(TB_MISC,  "map tools", cx, cy)) return 1;
	if (!bob_plain_map() && bob_tbclick(TB_MAIN,  "OOB row",   cx, cy)) return 1;
	if (bob_tbclick(TB_REPORT, "event log", cx, cy)) return 1;
	{
		CMainFrame* mf = (CMainFrame*)AfxGetMainWnd();
		if (mf && mf->m_wndSystemBox && g_sysboxW > 0) {
			if (bob_ole_click((CWnd*)mf->m_wndSystemBox, cx, cy)) {
				fprintf(stderr, "[sysbox] click (%d,%d) consumed\n", cx, cy);
				return 1;
			}
			if (cx >= g_sysboxX && cx < g_sysboxX + g_sysboxW &&
			    cy >= g_sysboxY && cy < g_sysboxY + g_sysboxH) {
				fprintf(stderr, "[sysbox] click (%d,%d) inside panel but hit no control\n", cx, cy);
				return 1;
			}
		}
	}
	return 0;
}
#endif

#if BOB_LINUX
extern "C" int g_mapPaintActive;
static void bob_probe_walk(RDialog* d, int depth) {
	for (RDialog* n = d; n; n = n->sibling) {
		long off = n->OnGetXYOffset();
		fprintf(stderr, "[oob] %*snode=%p artnum=%d off=(%d,%d) fchild=%p\n", depth*2, "", (void*)n,
			(int)n->artnum, (short)(off&0xFFFF), (short)((off>>16)&0xFFFF), (void*)n->fchild);
		if (n->fchild) bob_probe_walk(n->fchild, depth+1);
	}
}
extern "C" void bob_probe_oob(void) {
	CMainFrame* mf = (CMainFrame*)AfxGetMainWnd();
	if (!mf || !CMainFrame::toolbars[TB_MAIN]) return;
	static int done = 0; if (done) return;
	RDialog* child = CMainFrame::toolbars[TB_MAIN]->LoggedChild(CMainToolbar::BASES);
	if (!child) { child = CMainFrame::toolbars[TB_MAIN]->LoggedChild(CMainToolbar::SQUADRONLIST); }
	if (child) { done = 1; fprintf(stderr, "[oob] BASES/SQUADRON logged child open:\n"); bob_probe_walk(child, 0); }
}

extern "C" void bob_gdi_setdibits_origin(int, int);
extern "C" int  bob_ole_draw_panel(CWnd*, int, int);
#if BOB_LINUX
static void bob_oob_paint_title_glyphs(RDialog* n, int ox, int oy);
#else
#define bob_oob_paint_title_glyphs(a,b,c) ((void)0)
#endif
extern "C" void bob_gdi_setdibits_clip(int x0, int y0, int x1, int y1);
static int bob_oob_clip_begin(RDialog* n, int ox, int oy)
{
	static int noClip = -1;
	if (noClip < 0) noClip = getenv("BOB_NO_OOB_CLIP") ? 1 : 0;
	if (noClip) return 0;
	int dw = 0, dh = 0;
	if (!bob_dlg_dialog_size(n->MY_IID, &dw, &dh) || dw <= 0 || dh <= 0) return 0;
	int px = dw * 6 / 4, py = dh * 13 / 8;
	{
		static int seen[64]; static int nseen = 0; int known = 0;
		for (int i = 0; i < nseen; i++) if (seen[i] == n->MY_IID) { known = 1; break; }
		if (!known && nseen < 64) { seen[nseen++] = n->MY_IID;
			fprintf(stderr, "[oobclip] dialog iid=%d (%s) -> %dx%d DLU = %dx%d px at (%d,%d)\n",
				n->MY_IID, typeid(*n).name(), dw, dh, px, py, ox, oy); }
	}
	bob_gdi_setdibits_clip(ox, oy, ox + px, oy + py);
	return 1;
}
static void bob_oob_clip_end(int on) { if (on) bob_gdi_setdibits_clip(0, 0, 0, 0); }
static int bob_oob_widest(RDialog* n, int depth);
extern "C" int  bob_wnd_hidden(void*);
extern "C" int  bob_ole_tabstrip_layout(CWnd*, int);
extern "C" int  bob_ole_has_tabstrip(CWnd*);
extern "C" void bob_ole_zero_panel(CWnd*);
extern "C" int  bob_dlg_lookup_in(int, int, int*, int*, int*, int*);
extern "C" int  bob_dlg_in_template(int, int);
static void bob_oob_zero_subtree(RDialog* d, int depth)
{
	for (; d && depth < 8; d = d->sibling) {
		bob_ole_zero_panel((CWnd*)d);
		bob_oob_zero_subtree(d->fchild, depth + 1);
	}
}
static int bob_oob_tree_tabbed(RDialog* n)
{
	if (getenv("BOB_NO_TABHEAD")) return 0;
	for (int k = 0; n && k < 8; n = n->fchild, k++)
		if (bob_ole_has_tabstrip((CWnd*)n)) return 1;
	return 0;
}
static void bob_oob_paint_node_art(RDialog* n, int ox, int oy)
{
	if (!n->artnum) return;
	CDC dc; dc.m_bobScreen = true; dc.m_hDC = (HDC)1;
	int clipped = bob_oob_clip_begin(n, ox, oy);
	bob_gdi_setdibits_origin(ox, oy);
	n->DoPaint(&dc);
	bob_gdi_setdibits_origin(0, 0);
	bob_oob_clip_end(clipped);
}
static void bob_oob_paint_tabbed(RDialog* n, int ox, int oy, int panelW)
{
	for (int depth = 0; n && depth < 8; depth++) {
		bob_oob_paint_node_art(n, ox, oy);
		if (bob_ole_has_tabstrip((CWnd*)n)) {
			int th = bob_ole_tabstrip_layout((CWnd*)n, panelW);
			bob_ole_draw_panel((CWnd*)n, ox, oy);
			RDialog* vis = NULL;
			for (RDialog* c = n->fchild; c; c = c->sibling)
				if (!vis && !bob_wnd_hidden(c)) vis = c;
			for (RDialog* c = n->fchild; c; c = c->sibling)
				if (c != vis) { bob_ole_zero_panel((CWnd*)c); bob_oob_zero_subtree(c->fchild, 1); }
			if (getenv("BOB_TRACE_TABS")) {
				static RDialog* lastVis = NULL;
				if (vis != lastVis) { lastVis = vis;
					fprintf(stderr, "[tabs] container %p (w=%d strip h=%d) shows page %p %s\n",
						(void*)n, panelW, th, (void*)vis, vis ? typeid(*vis).name() : "-"); }
			}
			n = vis; oy += th;
			continue;
		}
		bob_ole_draw_panel((CWnd*)n, ox, oy);
		bob_oob_paint_title_glyphs(n, ox, oy);
		int px, py, pw, ph;
		if (n->fchild && bob_dlg_in_template(n->MY_IID, IDJ_PANEL0) == 1
		    && bob_dlg_lookup_in(n->MY_IID, IDJ_PANEL0, &px, &py, &pw, &ph)) {
			ox += px * 6 / 4; oy += py * 13 / 8; panelW = pw * 6 / 4;
		}
		n = n->fchild;
	}
}
static void bob_oob_paint_tree(RDialog* n, int ox, int oy) {
	if (bob_oob_tree_tabbed(n)) {
		int dw = bob_oob_widest(n, 0);
		bob_oob_paint_tabbed(n, ox, oy, dw > 0 ? dw * 6 / 4 : 340);
		return;
	}
	for (; n; n = n->fchild) {
		if (n->artnum) {
			CDC dc; dc.m_bobScreen = true; dc.m_hDC = (HDC)1;
			int clipped = bob_oob_clip_begin(n, ox, oy);
			bob_gdi_setdibits_origin(ox, oy);
			n->DoPaint(&dc);
			bob_gdi_setdibits_origin(0, 0);
			bob_oob_clip_end(clipped);
			bob_ole_draw_panel((CWnd*)n, ox, oy);
			bob_oob_paint_title_glyphs(n, ox, oy);
		}
	}
}
static void bob_oob_paint_tree_deep(RDialog* n, int ox, int oy) {
	for (; n; n = n->sibling) {
		if (getenv("BOB_TRACE_PAINTORDER")) {
			static int seq = 0;
			fprintf(stderr, "[paintorder] %3d node=%p artnum=%d\n",
			        seq++, (void*)n, (int)n->artnum);
			fflush(stderr);
		}
		if (n->artnum) {
			CDC dc; dc.m_bobScreen = true; dc.m_hDC = (HDC)1;
			int clipped = bob_oob_clip_begin(n, ox, oy);
			bob_gdi_setdibits_origin(ox, oy);
			n->DoPaint(&dc);
			bob_gdi_setdibits_origin(0, 0);
			bob_oob_clip_end(clipped);
		}
		bob_ole_draw_panel((CWnd*)n, ox, oy);
		bob_oob_paint_title_glyphs(n, ox, oy);
		if (n->fchild) bob_oob_paint_tree_deep(n->fchild, ox, oy);
	}
}
#if BOB_LINUX
extern "C" int bob_ole_drawn_rect(CWnd*, int, int*, int*, int*, int*);
extern "C" int bob_icon_pagenum(const char*);
struct BobTitleGlyph { RDialog* dlg; int x, y, w, h, cmd; };
static BobTitleGlyph g_titleGlyph[16];
static int g_nTitleGlyph = 0;

static void bob_oob_paint_title_glyphs(RDialog* n, int , int )
{
	int tx, ty, tw, th;
	if (!bob_ole_drawn_rect((CWnd*)n, IDJ_TITLE, &tx, &ty, &tw, &th)) return;
	if (tw <= 0 || th <= 0) return;
	int sz = th > 4 ? th - 2 : th;
	if (sz > 20) sz = 20;
	int gap = sz / 4 + 2;
	int cy = ty + (th - sz) / 2;
	struct { const char* icon; int cmd; } g[3] = {
		{ "ICON_CROSS",         IDCANCEL },
		{ "ICON_TICK",          IDOK     },
		{ "ICON_RED_QUESTION",  0        },
	};
	int cx = tx + tw - gap - sz;
	CDC dc; dc.m_bobScreen = true; dc.m_hDC = (HDC)1;
	for (int i = 0; i < 3; i++) {
		int pv = bob_icon_pagenum(g[i].icon);
		if (pv) {
			IconDescUI ic = IconsUI(pv);
			CPoint pt(cx, cy);
			ic.MaskIcon(&dc, pt);
		}
		if (g_nTitleGlyph < 16 && g[i].cmd) {
			BobTitleGlyph& e = g_titleGlyph[g_nTitleGlyph++];
			e.dlg = n; e.x = cx; e.y = cy; e.w = sz; e.h = sz; e.cmd = g[i].cmd;
		}
		cx -= sz + gap;
	}
}

extern "C" int bob_close_logged_dialog(void* dlgp);

extern "C" int bob_r37_close_first_logged(void)
{
	if (!AfxGetMainWnd()) return 0;
	for (int tb = 0; tb < TB_TOTAL; tb++) {
		CRToolBar* t = CMainFrame::toolbars[tb];
		if (!t || !t->dialoglinks.loggedchild) continue;
		for (int i = 0; i < t->dialoglinks.MAX_CHILD_DIALS; i++) {
			RDialog* root = t->dialoglinks.loggedchild[i];
			if (!root) continue;
			fprintf(stderr, "[r37] closing logged child tb=%d slot=%d root=%p\n", tb, i, (void*)root);
			return bob_close_logged_dialog(root);
		}
	}
	fprintf(stderr, "[r37] no logged child found -- nothing to close\n");
	return 0;
}

extern "C" int bob_close_logged_dialog(void* dlgp)
{
	if (!dlgp || !AfxGetMainWnd()) return 0;
	RDialog* d = (RDialog*)dlgp;
	for (int tb = 0; tb < TB_TOTAL; tb++) {
		CRToolBar* t = CMainFrame::toolbars[tb];
		if (!t || !t->dialoglinks.loggedchild) continue;
		for (int i = 0; i < t->dialoglinks.MAX_CHILD_DIALS; i++) {
			RDialog* root = t->dialoglinks.loggedchild[i];
			if (!root) continue;
			int owns = (root == d);
			if (!owns) {
				for (RDialog* c = root->fchild; c && !owns; c = c->sibling) {
					if (c == d) { owns = 1; break; }
					for (RDialog* g = c->fchild; g; g = g->sibling)
						if (g == d) { owns = 1; break; }
				}
			}
			if (!owns) continue;
			fprintf(stderr, "[dlgclose] toolbar %d child %d closed (root=%p, asked=%p)\n",
				tb, i, (void*)root, (void*)d);
			if (getenv("BOB_R37_REVERT")) t->CloseLoggedChild((int)(long)root);
			else                          t->CloseLoggedChild(i);
			return 1;
		}
	}
	return 0;
}

extern "C" int bob_oob_click_title_glyph(int cx, int cy)
{
	for (int i = 0; i < g_nTitleGlyph; i++) {
		BobTitleGlyph& e = g_titleGlyph[i];
		if (cx < e.x || cx >= e.x + e.w || cy < e.y || cy >= e.y + e.h) continue;
		fprintf(stderr, "[titleglyph] (%d,%d) -> %s on dialog %p (%s)\n",
			cx, cy, e.cmd == IDOK ? "IDOK (accept)" : "IDCANCEL (close)", (void*)e.dlg,
			typeid(*e.dlg).name());
		static int tickOk = -1;
		if (tickOk < 0) { const char* e2 = getenv("BOB_TITLE_TICK_OK"); tickOk = e2 ? atoi(e2) : 1; }
		if (e.cmd == IDOK && tickOk) e.dlg->OnOK();
		bob_close_logged_dialog((void*)e.dlg);
		return 1;
	}
	return 0;
}
#endif
static int bob_oob_widest(RDialog* n, int depth)
{
	int best = 0;
	for (; n; n = n->sibling) {
		int dw = 0, dh = 0;
		if (bob_dlg_dialog_size(n->MY_IID, &dw, &dh) && dw > best) best = dw;
		if (n->fchild && depth < 4) {
			int c = bob_oob_widest(n->fchild, depth + 1);
			if (c > best) best = c;
		}
	}
	return best;
}
static int bob_oob_centre_x(RDialog* d, int sw)
{
	int px = 340;
	int dw = d ? bob_oob_widest(d, 0) : 0;
	if (dw > 0) px = dw * 6 / 4;
	int x = (sw - px) / 2;
	return x < 0 ? 0 : x;
}
static int bob_oob_art_width(RDialog* n, int depth)
{
	for (; n && depth < 4; n = n->sibling) {
		if (n->artnum) {
			fileblock picture((FileNum)n->artnum);
			BYTE* p = (BYTE*)getdata(picture);
			if (p && p[0] == 'B' && p[1] == 'M') return ((BITMAPINFO*)(p + sizeof(BITMAPFILEHEADER)))->bmiHeader.biWidth;
		}
		int w = bob_oob_art_width(n->fchild, depth + 1);
		if (w > 0) return w;
	}
	return 0;
}
static void bob_oob_paint_close_glyph(RDialog* root, int ox, int oy, int sw)
{
	if (!root || getenv("BOB_NO_CLOSE_GLYPH")) return;
	for (int i = 0; i < g_nTitleGlyph; i++) {
		RDialog* d = g_titleGlyph[i].dlg;
		if (g_titleGlyph[i].cmd != IDCANCEL || g_titleGlyph[i].x + g_titleGlyph[i].w > sw) continue;
		int mine = (d == root);
		for (RDialog* c = root->fchild; c && !mine; c = c->sibling) {
			if (c == d) mine = 1;
			for (RDialog* g = c->fchild; g && !mine; g = g->sibling) if (g == d) mine = 1;
		}
		if (!mine) continue;
		CDC dc; dc.m_bobScreen = true; dc.m_hDC = (HDC)1;
		for (int k = 0; k < g_nTitleGlyph; k++) {
			if (g_titleGlyph[k].dlg != d) continue;
			int pv = bob_icon_pagenum(g_titleGlyph[k].cmd == IDOK ? "ICON_TICK" : "ICON_CROSS");
			if (!pv) continue;
			IconDescUI ic = IconsUI(pv);
			CPoint pt(g_titleGlyph[k].x, g_titleGlyph[k].y);
			ic.MaskIcon(&dc, pt);
		}
		static RDialog* saidown = NULL;
		if (saidown != root) { saidown = root; fprintf(stderr, "[closeglyph] %s: its own cross at (%d,%d) drawn again on top of the page\n", typeid(*d).name(), g_titleGlyph[i].x, g_titleGlyph[i].y); fflush(stderr); }
		return;
	}
	int dw = bob_oob_widest(root, 0);
	int px = dw > 0 ? dw * 6 / 4 : 340;
	int aw = bob_oob_art_width(root, 0);
	if (aw > px) px = aw;
	if (ox + px > sw) px = sw - ox;
	const int sz = 18;
	int x = ox + px - sz - 6, y = oy + 4;
	int pv = bob_icon_pagenum("ICON_CROSS");
	if (pv) {
		CDC dc; dc.m_bobScreen = true; dc.m_hDC = (HDC)1;
		IconDescUI ic = IconsUI(pv);
		CPoint pt(x, y);
		ic.MaskIcon(&dc, pt);
	}
	if (g_nTitleGlyph < 16) {
		BobTitleGlyph& e = g_titleGlyph[g_nTitleGlyph++];
		e.dlg = root; e.x = x; e.y = y; e.w = sz; e.h = sz; e.cmd = IDCANCEL;
	}
	static RDialog* said = NULL;
	if (said != root) { said = root; fprintf(stderr, "[closeglyph] %s: the cross at (%d,%d) %dx%d\n", typeid(root->fchild ? *root->fchild : *root).name(), x, y, sz, sz); fflush(stderr); }
}
extern "C" void bob_thumb_paint_walk(int sw, int sh);
extern "C" int bob_plain_only(void);
extern "C" int bob_original_seen(const char* what);
static int bob_map_dlg_blocked(RDialog* child, int tb, int slot)
{
	if (!child || !bob_plain_only()) return 0;
	(void)tb; (void)slot;
	std::string w = std::string("map dialog ") + typeid(*child).name();
	return bob_original_seen(w.c_str());
}
extern "C" int bob_map_paint_oob(int sw, int sh) {
#if BOB_LINUX
	g_nTitleGlyph = 0;
#endif
	CRToolBar* tb = CMainFrame::toolbars[TB_MAIN];
	int n = 0;
	if (tb)
		for (int slot = 0; slot < CMainToolbar::MAX_ID; slot++) {
			RDialog* child = tb->LoggedChild(slot);
			if (child && bob_plain_hides(TB_MAIN, slot)) continue;
			if (bob_map_dlg_blocked(child, TB_MAIN, slot)) continue;
			if (child) { bob_oob_paint_tree(child, bob_oob_centre_x(child, sw), 40); n++; }
			if (child && slot == CMainToolbar::WEATHER) bob_oob_paint_close_glyph(child, bob_oob_centre_x(child, sw), 40, sw);
		}
	CRToolBar* tbm = CMainFrame::toolbars[TB_MISC];
	if (tbm)
		for (int slot = 0; slot < CMiscToolbar::LISTLEN; slot++) {
			RDialog* child = tbm->LoggedChild(slot);
			if (child && bob_plain_hides(TB_MISC, slot)) continue;
			if (bob_map_dlg_blocked(child, TB_MISC, slot)) continue;
			if (child) { bob_oob_paint_tree_deep(child, 44, 20); n++; }
			if (child && slot == CMiscToolbar::THUMBNAIL) bob_thumb_paint_walk(sw, sh);
			if (child && slot == CMiscToolbar::MAPFILTERS) bob_oob_paint_close_glyph(child, 44, 20, sw);
		}
	CRToolBar* tbr = CMainFrame::toolbars[TB_REPORT];
	if (tbr)
		for (int slot = 0; slot < tbr->dialoglinks.MAX_CHILD_DIALS; slot++) {
			RDialog* child = tbr->LoggedChild(slot);
			if (bob_map_dlg_blocked(child, TB_REPORT, slot)) continue;
			if (child) { bob_oob_paint_tree(child, bob_oob_centre_x(child, sw), 40); n++; }
		}
	CRToolBar* tbt = CMainFrame::toolbars[TB_TITLE];
	if (tbt && !getenv("BOB_NO_TOTE_PAINT")) {
		RDialog* child = tbt->LoggedChild(TitleBar::TOTE);
		if (child && bob_plain_hides(TB_TITLE, TitleBar::TOTE)) child = NULL;
		if (bob_map_dlg_blocked(child, TB_TITLE, TitleBar::TOTE)) child = NULL;
		if (child) {
			int dw = bob_oob_widest(child, 0);
			int px = dw > 0 ? dw * 6 / 4 : 330;
			int x = sw - px - 40;
			bob_oob_paint_tree(child, x < 0 ? 0 : x, 4);
			n++;
		}
	}
	if (tbt && !getenv("BOB_NO_PICK_PAINT")) {
		const int picks[2] = { TitleBar::ACUNIT, TitleBar::SELTRG };
		for (int k = 0; k < 2; k++) {
			RDialog* child = tbt->LoggedChild(picks[k]);
			if (child && bob_plain_hides(TB_TITLE, picks[k])) child = NULL;
			if (bob_map_dlg_blocked(child, TB_TITLE, picks[k])) child = NULL;
			if (child) { bob_oob_paint_tree(child, bob_oob_centre_x(child, sw), 20); n++; }
		}
	}
	if (tbt && !getenv("BOB_NO_COMBATREPORT_PAINT")) {
		RDialog* child = tbt->LoggedChild(TitleBar::COMBATREPORT);
		if (child && bob_plain_hides(TB_TITLE, TitleBar::COMBATREPORT)) child = NULL;
		if (bob_map_dlg_blocked(child, TB_TITLE, TitleBar::COMBATREPORT)) child = NULL;
		if (child) { bob_oob_paint_tree(child, bob_oob_centre_x(child, sw), 20); n++; }
	}
	return n;
}
#if BOB_LINUX
#include <unistd.h>
void bob_scr_msgbox_test_tick(void)
{
	const char* f = getenv("BOB_SCREENS_MSGBOX_TEST");
	if (!f || !*f || access(f, F_OK) != 0 || !AfxGetMainWnd()) return;
	unlink(f);
	fprintf(stderr, "[screens] msgbox test: the map's X (CMainFrame::OnBye)\n"); fflush(stderr);
	((CMainFrame*)AfxGetMainWnd())->OnBye();
	fprintf(stderr, "[screens] msgbox test: OnBye returned (still in the campaign)\n"); fflush(stderr);
}
#endif
extern "C" int bob_map_escape(void)
{
	if (!AfxGetMainWnd()) return 0;
	RDialog* top = 0; const char* where = "";
	CRToolBar* tbt = CMainFrame::toolbars[TB_TITLE];
	if (tbt && !getenv("BOB_NO_COMBATREPORT_PAINT") && !bob_plain_hides(TB_TITLE, TitleBar::COMBATREPORT)) { top = tbt->LoggedChild(TitleBar::COMBATREPORT); where = "title bar: combat report"; }
	if (!top && tbt && !getenv("BOB_NO_TOTE_PAINT") && !bob_plain_hides(TB_TITLE, TitleBar::TOTE)) { top = tbt->LoggedChild(TitleBar::TOTE); where = "title bar: Tote Board"; }
	CRToolBar* tbr = CMainFrame::toolbars[TB_REPORT];
	if (!top && tbr) for (int slot = tbr->dialoglinks.MAX_CHILD_DIALS - 1; slot >= 0 && !top; slot--) { top = tbr->LoggedChild(slot); where = "event log"; }
	CRToolBar* tbm = CMainFrame::toolbars[TB_MISC];
	if (!top && tbm) for (int slot = CMiscToolbar::LISTLEN - 1; slot >= 0 && !top; slot--) { top = tbm->LoggedChild(slot); where = "misc toolbar"; }
	CRToolBar* tb = CMainFrame::toolbars[TB_MAIN];
	if (!top && tb) for (int slot = CMainToolbar::MAX_ID - 1; slot >= 0 && !top; slot--) { top = tb->LoggedChild(slot); where = "main toolbar"; }
	if (!top) { fprintf(stderr, "[esc] map: no dialog open\n"); fflush(stderr); return 0; }
	fprintf(stderr, "[esc] map: closing the top dialog (%s, %s)\n", where, typeid(*top).name());
	fflush(stderr);
	return bob_close_logged_dialog((void*)top);
}
extern "C" int bob_evt_fire(void*, const void*, int, int);
extern "C" void bob_oob_open_bases(void) {
	static int done = 0; if (done) return; done = 1;
	CRToolBar* tb = CMainFrame::toolbars[TB_MAIN];
	if (!tb) return;
	int id = (getenv("BOB_MAP_OOB") && atoi(getenv("BOB_MAP_OOB")) == 2) ? 1829 : 1827;
	if (getenv("BOB_MAP_OOB") && atoi(getenv("BOB_MAP_OOB")) >= 1000) id = atoi(getenv("BOB_MAP_OOB"));
	fprintf(stderr,"[oob] firing OnClicked id=%d\n", id);
	bob_evt_fire((void*)tb, &typeid(*tb), id, 1);
}
extern "C" void bob_oob_open_directives(void) {
	static int done = 0; if (done) return; done = 1;
	fprintf(stderr,"[directives] OpenDirectivetoggle(NULL)\n");
	MiscToolBar().OpenDirectivetoggle(NULL);
}
extern "C" void bob_oob_suppress_directives(void) {
	static int done = 0; if (done) return; done = 1;
	CMiscToolbar& mtb = MiscToolBar();
	if (!MMC.directivespopup) bob_evt_fire((void*)&mtb, &typeid(mtb), 1007 , 1);
	fprintf(stderr,"[directives] popup suppressed: MMC.directivespopup=%d (open-index=%d)\n",
		(int)MMC.directivespopup, mtb.LoggedChild());
	for (int pass = 0; pass < 8; pass++) {
		int open = mtb.LoggedChild();
		if (open < 0) break;
		mtb.CloseLoggedChildren();
		if (mtb.LoggedChild() == open) { if (mtb.CloseLoggedChild(open)) break; }
		fprintf(stderr,"[directives]   dismiss pass %d: %d -> %d\n", pass, open, mtb.LoggedChild());
	}
	fprintf(stderr,"[directives] after dismiss: open-index=%d\n", mtb.LoggedChild());
	{ extern void bob_shot_arm(const char*); bob_shot_arm("suppress-directives"); }
}

extern "C" void bob_oob_accept_directives(void) {
	static int done = 0; static int each = -1;
	if (each < 0) { const char* e = getenv("BOB_MAP_ACCEPTDIR_EACHDAY"); each = (e && *e && *e != '0') ? 1 : 0; }
	if (!each) { if (done) return; done = 1; }
	CMiscToolbar& mtb = MiscToolBar();
	if (each) {
		int ix = mtb.LoggedChild(); if (ix < 0) return;
		RDialog* d0 = mtb.LoggedChild(ix); if (!d0) return;
		int isdir = 0;
		for (RDialog* c = d0->fchild; c; c = c->sibling) if (strstr(typeid(*c).name(), "Directive")) isdir = 1;
		if (!isdir) return;
		fprintf(stderr, "[directives] each-day accept (currdate=%ld)\n", (long)MMC.currdate);
	}
	for (int pass = 0; pass < 8; pass++) {
		int idx = mtb.LoggedChild();
		if (idx < 0) { fprintf(stderr,"[directives] accept: nothing logged after %d pass(es)\n", pass); break; }
		RDialog* dlg = mtb.LoggedChild(idx);
		if (!dlg) { fprintf(stderr,"[directives] accept: index %d has no dialog\n", idx); break; }
		int firedChild = 0;
		for (RDialog* c = dlg->fchild; c; c = c->sibling) {
			fprintf(stderr,"[directives]   child %p rtti=%s -- firing OK\n", (void*)c, typeid(*c).name());
			if (bob_evt_fire((void*)c, &typeid(RDialog), 21 , 3 )) firedChild = 1;
		}
		fprintf(stderr,"[directives] accept pass %d: child-fire=%d\n", pass, firedChild);
		fprintf(stderr,"[directives] accept pass %d: firing title-bar OK on child %d\n", pass, idx);
		bob_evt_fire((void*)dlg, &typeid(RDialog), 21 , 3 );
		if (mtb.LoggedChild() == idx) {
			fprintf(stderr,"[directives] accept: child %d still logged after OK; stopping\n", idx);
			break;
		}
	}
	fprintf(stderr,"[directives] accept done: open-index=%d\n", mtb.LoggedChild());
	{ extern void bob_shot_arm(const char*); bob_shot_arm("accept-directives"); }
}

#include "bob_screens.h"
static RDialog* bobScrResultsPanel(int* idxp)
{
	CMiscToolbar& mtb = MiscToolBar();
	int idx = mtb.LoggedChild();
	if (idx < 0) return NULL;
	RDialog* dlg = mtb.LoggedChild(idx);
	if (!dlg) return NULL;
	for (RDialog* c = dlg->fchild; c; c = c->sibling)
		if (strstr(typeid(*c).name(), "Result")) { if (idxp) *idxp = idx; return dlg; }
	return NULL;
}

static int bobScrResultsAlive(void) { return bobScrResultsPanel(NULL) != NULL; }

static void bobScrResultsReply(const char* action)
{
	int ok = !strcmp(action, "ok");
	int idx = -1;
	RDialog* dlg = bobScrResultsPanel(&idx);
	if (!dlg) { fprintf(stderr, "[screens] planresults: reply ignored, the dialog was left\n"); fflush(stderr); return; }
	CMiscToolbar& mtb = MiscToolBar();
	int disp = ok ? 3  : 2 ;
	for (RDialog* c = dlg->fchild; c; c = c->sibling) {
		fprintf(stderr, "[screens] planresults: %s -> %s of %s\n", action, ok ? "its OK" : "its Cancel", typeid(*c).name());
		bob_evt_fire((void*)c, &typeid(RDialog), 21 , disp);
	}
	if (mtb.LoggedChild() == idx && mtb.LoggedChild(idx) == dlg)
		bob_evt_fire((void*)dlg, &typeid(RDialog), 21 , disp);
	if (mtb.LoggedChild() == idx && mtb.LoggedChild(idx) == dlg) fprintf(stderr, "[screens] planresults: still logged after %s\n", ok ? "OK" : "Cancel");
	if (ok) {
		int np = 0, nlw = 0;
		for (int p = 0; p < Profile::MAX_PACKS; p++) {
			Profile& pk = Todays_Packages.pack[p];
			if (pk.packagestatus == Profile::PS_SPARE) continue;
			np++; if (pk.attackmethod >= Profile::AM_LWPACKS) nlw++;
		}
		fprintf(stderr, "[screens] results step done: %d package(s) in Todays_Packages (%d Luftwaffe), directives popup=%d\n", np, nlw, (int)MMC.directivespopup);
	} else
		fprintf(stderr, "[screens] results step: back to the directives\n");
	fflush(stderr);
}

extern "C" int bob_scr_results_open(const char* json)
{
	if (!bob_scr_wanted() || !json) return 0;
	return bob_scr_open("planresults", json, bob_scr_timeout_env(1800), "ok,back", bobScrResultsReply, bobScrResultsAlive);
}

extern "C" int bob_oob_any_dialog_open(void) {
	for (int tb = 0; tb < TB_TOTAL; tb++) {
		CRToolBar* t = CMainFrame::toolbars[tb];
		if (t && t->LoggedChild() >= 0) return 1;
	}
	return 0;
}

extern "C" void bob_oob_close_dialogs(void) {
	for (int tb = 0; tb < TB_TOTAL; tb++) {
		CRToolBar* t = CMainFrame::toolbars[tb];
		if (!t) continue;
		int had = t->LoggedChild();
		for (int pass = 0; pass < 4 && t->LoggedChild() >= 0; pass++) {
			int open = t->LoggedChild();
			t->CloseLoggedChildren();
			if (t->LoggedChild() == open) { if (t->CloseLoggedChild(open)) break; }
		}
		if (had >= 0)
			fprintf(stderr,"[directives] toolbar %d: %d -> %d\n", tb, had, t->LoggedChild());
	}
}
#endif

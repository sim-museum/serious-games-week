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

#include  <afxpriv.h>

#include "RTOOLBAR.H"
#include "MAINFRM.H"
#include "MIGVIEW.H"
#include "MESSAGES.H"
#include "FILEMAN.H"
#include "MILES.H"
#include "UIICONS.H"
#ifdef _DEBUG
#ifndef THIS_FILE_DEFINED
#undef THIS_FILE
static char THIS_FILE[] = __FILE__;
#endif
#endif

IMPLEMENT_DYNAMIC(CRToolBar,CDialog);

int	CRToolBar::toptoprow=0,CRToolBar::lefttoprow=0,CRToolBar::righttoprow=0,CRToolBar::bottoprow;

void	CRToolBar::OnOK()
{
	INT3;
}
void	CRToolBar::OnCancel()
{
	INT3;
}

CRToolBar::CRToolBar(CWnd* pParent )
	: CDialog(CRToolBar::IDD, pParent)
{
	m_init=TRUE; 
	m_pfileblock=NULL;
	hidedrawing=false;

	if (m_pCtrlSite)
		m_align=4;
}


void CRToolBar::DoDataExchange(CDataExchange* pDX)
{
	CDialog::DoDataExchange(pDX);
	if (m_pCtrlSite)
		m_align=4;
}

void	CRToolBar::DDX_Control(CDataExchange* pDX,int	dialid,CWnd&	m_dial)
{
	HWND tmp;
	GetDlgItem(dialid,&tmp);
	if (tmp)
		::DDX_Control(pDX,dialid,m_dial);
}


BEGIN_MESSAGE_MAP(CRToolBar, CDialog)
	ON_WM_LBUTTONDOWN()
	ON_WM_MOUSEMOVE()
	ON_WM_LBUTTONUP()
	ON_WM_CREATE()
	ON_WM_ERASEBKGND()
	ON_WM_CANCELMODE()
	ON_WM_CAPTURECHANGED()
	ON_WM_CHAR()
	ON_WM_CLOSE()
	ON_WM_CHARTOITEM()
	ON_WM_ENABLE()
	ON_WM_MOVE()
	ON_WM_CONTEXTMENU()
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
	ON_WM_HELPINFO()
	ON_WM_KEYDOWN()
	ON_MESSAGE( WM_COMMANDHELP,OnCommandHelp)

END_MESSAGE_MAP()

void CRToolBar::SetHorzAlign(BOOL bHorzAlign)
{
	if (m_bHorzAlign==bHorzAlign) return;
	m_bHorzAlign=bHorzAlign;
	CWnd* pControl;
	pControl=GetTopWindow();
	Invalidate();
	CRect parentrect;
	GetClientRect(parentrect);
	ClientToScreen(parentrect);
	CRect rect;
	while (pControl)
	{
		pControl->GetWindowRect(rect);
		rect-=parentrect.TopLeft();
		pControl->MoveWindow(rect.top,rect.left,rect.Height(),rect.Width());
		pControl=pControl->GetNextWindow();
	}
}

void CRToolBar::Init(CMainFrame * parent, int minlength, int length, int width, UINT nDockBarID, int priority, UINT dockablesides)
{
	if (m_pCtrlSite)
		m_align=4;
	m_pFrame=parent;
	m_pView=(CMIGView*)parent->GetActiveView();
	m_length=length;
	m_width=width;
	m_row=0;
	m_dockablesides=dockablesides;
	ASSERT(m_length>m_width);
	m_minlength=minlength;
	m_priority=priority;
	m_index=-1;
	m_bHorzAlign=TRUE;
	m_align=1;
	switch (nDockBarID)
	{
		case AFX_IDW_DOCKBAR_TOP:
		m_pFrame->m_top.AddTail(this);
		m_pList=&m_pFrame->m_top;
		m_index=m_pFrame->m_top.GetCount();
		m_bHorzAlign=TRUE;
		m_align=1;
		break;
		case AFX_IDW_DOCKBAR_LEFT:
		m_pFrame->m_left.AddTail(this);
		m_pList=&m_pFrame->m_left;
		m_index=m_pFrame->m_left.GetCount();
		m_bHorzAlign=FALSE;
		m_align=4;
		break;
		case AFX_IDW_DOCKBAR_RIGHT:
		m_pFrame->m_right.AddTail(this);
		m_pList=&m_pFrame->m_right;
		m_index=m_pFrame->m_right.GetCount();
		m_bHorzAlign=FALSE;
		m_align=2;
		break;
		case AFX_IDW_DOCKBAR_BOTTOM:
		m_pFrame->m_bottom.AddTail(this);
		m_pList=&m_pFrame->m_bottom;
		m_index=m_pFrame->m_bottom.GetCount();
		m_bHorzAlign=TRUE;
		m_align=3;
		break;
	}
	if (m_pCtrlSite)
		m_align=4;
	if (m_index>-1) ModifyStyle(WS_POPUP,WS_CHILD);
	m_init=FALSE;
}

void CRToolBar::OnLButtonDown(UINT nFlags, CPoint point) 
{
	if (point.x<48 && point.y<48 && (m_dockablesides&CBRS_GRIPPER))
	{

		m_LButtonDown=1;
		SetCapture();
		m_lastdown=point;
		Float();
		SetWindowPos(&wndTop,0,0,0,0,SWP_NOMOVE | SWP_NOSIZE);
		if (m_lastdown.x>m_length-(m_width/2)) m_lastdown.x=m_length-(m_width/2);
		if (m_lastdown.y>m_length-(m_width/2)) m_lastdown.y=m_length-(m_width/2);
	}
	else
	if (m_align && !AfxGetApp()->m_pMainWnd->IsZoomed())
	{
		m_LButtonDown=2;
		SetCapture();
		m_lastdown=point;
	}
	CDialog::OnLButtonDown(nFlags, point);
}

void CRToolBar::OnMouseMove(UINT nFlags, CPoint point) 
{
	switch (m_LButtonDown)
	{
	case 1:
	{
		if (RDialog::m_moving==TRUE) return;
		RDialog::m_moving=TRUE;
		CRect rect;
		GetWindowRect(rect);
		int dockside=GetDockSide(point,true);
		BOOL bNewHorzAlign=m_bHorzAlign;
		if (dockside==1 || dockside==3) bNewHorzAlign=TRUE;
		if (dockside==2 || dockside==4) bNewHorzAlign=FALSE;
		if (dockside>0 && dockside!=m_align) 
		{
			if (m_bHorzAlign!=bNewHorzAlign) m_lastdown=CPoint(m_width/2,m_width/2);
			m_align=dockside;
			Invalidate();
		}
		if (m_bHorzAlign!=bNewHorzAlign) SetHorzAlign(bNewHorzAlign);
		if (m_bHorzAlign)
		{
			rect.right=rect.left+m_length;
			rect.bottom=rect.top+m_width;
		}
		else
		{
			rect.right=rect.left+m_width;
			rect.bottom=rect.top+m_length;
		}
		switch (dockside)
		{
			case 1:
			m_pList=&m_pFrame->m_top;
			break;
			case 4:
			m_pList=&m_pFrame->m_left;
			break;
			case 2:
			m_pList=&m_pFrame->m_right;
			break;
			case 3:
			m_pList=&m_pFrame->m_bottom;
			break;
		}
		MoveWindow(rect+point-m_lastdown);
	}
	break;
	case 2:
	{
		CMainFrame* w=(CMainFrame*)AfxGetApp()->m_pMainWnd;
		CRect rect;
		w->GetWindowRect(rect);
		CPoint p2=point-m_lastdown;
 		w->MoveWindow(rect+p2);
		w->RePositionLayout(p2.x,p2.y);
		w->PositionSysBox();

	}
	break;
	}

	CDialog::OnMouseMove(nFlags, point);
}

void CRToolBar::OnLButtonUp(UINT nFlags, CPoint point) 
{
	
	switch (m_LButtonDown)
	{
	case 1:
		{
			m_LButtonDown=FALSE;
			ReleaseCapture();
			int dockside=GetDockSide(point,false);
			if (dockside>0)
			{
				switch (m_align)
				{
					case 1:
					m_pList=&m_pFrame->m_top;
					break;
					case 4:
					m_pList=&m_pFrame->m_left;
					break;
					case 2:
					m_pList=&m_pFrame->m_right;
					break;
					case 3:
					m_pList=&m_pFrame->m_bottom;

					break;
				}
				int insertafter=1000;
				CRect rect;
				m_pView->GetWindowRect(rect);
				CRect rect2;
				m_pFrame->GetClientRect(rect2);
				m_pFrame->ClientToScreen(rect2);
				CRect rect3;
				GetClientRect(rect3);
				ClientToScreen(rect3);
				point+=rect3.TopLeft();
				if (insertafter==1000) insertafter=m_pList->GetCount();
				if (insertafter>=0)
				{
					POSITION position;
					position=m_pList->FindIndex(insertafter);
					m_pList->InsertAfter(position,this);
				}
				ModifyStyle(WS_POPUP,WS_CHILD);
				m_pFrame->RecalcLayout();
			}
		}
		break;
	case 2:
		{
			m_LButtonDown=FALSE;
			ReleaseCapture();
			m_pFrame->RecalcLayout();
		}
		break;

	}
	CDialog::OnLButtonUp(nFlags, point);
}

int CRToolBar::OnCreate(LPCREATESTRUCT lpCreateStruct) 
{
	if (CDialog::OnCreate(lpCreateStruct) == -1)
		return -1;
	m_LButtonDown=FALSE;
	return 0;
}

int CRToolBar::GetDockSide(CPoint point,bool allowsideifgripper)
{
		CRect rect;
		m_pFrame->GetWindowRect(rect);
		CRect rect2;
		GetWindowRect(rect2);
		point+=rect2.TopLeft();
		int dockside=0;
		if (point.x>rect.right+m_width ||
			point.x<rect.left-m_width ||
			point.y>rect.bottom+m_width ||
			point.y<rect.top-m_width) return 0;
		if (point.x+m_width>rect.right-m_pFrame->m_borderRect.right) dockside=2;
		if (point.x-m_width<rect.left+m_pFrame->m_borderRect.left) dockside=4;
		if (point.y+m_width>rect.bottom-m_pFrame->m_borderRect.bottom) dockside=3;
		if (point.y-m_width<rect.top+m_pFrame->m_borderRect.top) dockside=1;
		if (allowsideifgripper)
			if (dockside>0 && m_dockablesides&CBRS_GRIPPER)	 return dockside;
		if (dockside==1 && !(m_dockablesides&CBRS_ALIGN_TOP)) return 0;
		if (dockside==2 && !(m_dockablesides&CBRS_ALIGN_RIGHT)) return 0;
		if (dockside==3 && !(m_dockablesides&CBRS_ALIGN_BOTTOM)) return 0;
		if (dockside==4 && !(m_dockablesides&CBRS_ALIGN_LEFT)) return 0;
		return dockside;
}

BOOL CRToolBar::OnEraseBkgnd(CDC* pDC) 
{
	CRect rect;
	GetWindowRect(rect);
	CRect viewrect;
	m_pFrame->GetWindowRect(viewrect);
	{
		FileNum artnum;
		artnum=OnGetArt();
		BYTE* pData;
		if (artnum)
		{
			fileblock picture(artnum);
			pData=(BYTE*)getdata(picture);
			if (pData && pData[0]=='B' && pData[1]=='M')
			{
				BITMAPFILEHEADER* pFile=(BITMAPFILEHEADER*)pData;
				BITMAPINFO* pInfo=(BITMAPINFO*)(pData+sizeof(BITMAPFILEHEADER));
				pData+=pFile->bfOffBits;
				int yoffset=0;
				int xoffset=0;
				if (m_bHorzAlign)
					xoffset=viewrect.right-rect.left-1280;
				else
					yoffset=viewrect.bottom-rect.top-1024;
				int xskip=0,yskip=0;
				xoffset=OnGetXYOffset();
				yoffset=xoffset>>16;
				xoffset=(SWord)xoffset;

				if (yoffset)
					yoffset=yoffset;
				SetDIBitsToDevice(pDC->m_hDC,
						xskip,yskip+yoffset,
						pInfo->bmiHeader.biWidth-xskip,pInfo->bmiHeader.biHeight-yskip,
						xskip-xoffset,yskip,
						0,pInfo->bmiHeader.biHeight,
						pData,pInfo,DIB_RGB_COLORS);

			COLORREF	rgb=RGB(66,75,99);
			if (yoffset>yskip)
				pDC->FillSolidRect(yskip,xskip,rect.Width()-xskip,yoffset-yskip,rgb);
			if (pInfo->bmiHeader.biHeight+yoffset<rect.Height())
				if (pInfo->bmiHeader.biHeight+yoffset<yskip)
					pDC->FillSolidRect(xskip,yskip,rect.Width()-xskip,rect.Height()-yskip,rgb);
				else
					pDC->FillSolidRect(xskip,pInfo->bmiHeader.biHeight+yoffset,rect.Width()-xskip,rect.Height()-yskip,rgb);
			if (xoffset>xskip)
				pDC->FillSolidRect(xskip,yskip,xoffset-xskip,rect.Height()-yskip,rgb);
			if (pInfo->bmiHeader.biWidth+xoffset<rect.Width())
				if (pInfo->bmiHeader.biWidth+xoffset<xskip)
					pDC->FillSolidRect(xskip,yskip,rect.Width()-xskip,rect.Height()-yskip,rgb);
				else
					pDC->FillSolidRect(pInfo->bmiHeader.biWidth+xoffset,yskip,rect.Width(),rect.Height()-yskip,RGB(78,100,78));

			}
		}
	}
	return TRUE;	
}


CRToolBar* CRToolBar::FindToolBar(CPoint point)
{
	// if it doesnt find one it will crash but this will never happen (tm)
	CRToolBar* pToolbar;
	pToolbar=(CRToolBar*)WindowFromPoint(point);
	if (pToolbar->IsKindOf(RUNTIME_CLASS(CRToolBar)) && pToolbar->m_index>-1) return pToolbar;
	if ((CWnd*)pToolbar==m_pFrame->m_wndSystemBox || 
		(CWnd*)pToolbar==m_pFrame ||
		(CWnd*)pToolbar==GetDesktopWindow()) 
		return NULL;
	pToolbar->ShowWindow(SW_HIDE);
	CRToolBar* pNewToolbar;
	pNewToolbar=FindToolBar(point);
	pToolbar->ShowWindow(SW_SHOW);
	return pNewToolbar;
}


#define	 DIALCLASS	CRToolBar
#pragma warnmsg("Windows message functions:")
#include	"RDIALMSG.CPP"
#undef	 DIALCLASS

FileNum  CRToolBar::OnGetArt()
{
	if (RFullPanelDial::gameside == RFullPanelDial::SIDE_LW)
	{
		if (m_bHorzAlign) 
			return FIL_TOOL_HORIZONTAL_LW;
		else
			return FIL_TOOL_VERTICAL_LW;
	}else
	{
		if (m_bHorzAlign) 
			return FIL_TOOL_HORIZONTAL;
		else
			return FIL_TOOL_VERTICAL;
	}
}
long CRToolBar::OnGetXYOffset()
{
	CRect rect;
	GetWindowRect(rect);
	CRect viewrect;
	m_pFrame->GetWindowRect(viewrect);
	int yoffset=0;
	int xoffset=0;
	if (m_index>-1)
	{
		if (m_bHorzAlign)
			xoffset=viewrect.right-rect.left-1280;
		else
			yoffset=viewrect.bottom-rect.top-1024;
		switch (m_align)
		{
		case 1:
			yoffset=-m_row*TOOBAR_THICKNESS;
		break;
		case 3:
			if (m_row==0)
				yoffset=0;
			else
				yoffset=-(TOOBAR_THICKNESS*(m_row-1)+TOPBAR_THICKNESS);
		break;
		case 2:
		break;
		case 4:
		break;
		}
	}
 	return (xoffset&0xffff)+(yoffset<<16);
}

void CRToolBar::OnActiveXScroll(int,int)
{
}

void CRToolBar::CalcWindowRect(LPRECT lpClientRect, UINT nAdjustType) 
{
	
	CDialog::CalcWindowRect(lpClientRect, nAdjustType);
}

BOOL CRToolBar::DestroyWindow() 
{
	
	return CDialog::DestroyWindow();
}

int CRToolBar::DoModal() 
{
	
	return CDialog::DoModal();
}

CScrollBar* CRToolBar::GetScrollBarCtrl(int nBar) const
{
	
	return CDialog::GetScrollBarCtrl(nBar);
}

BOOL CRToolBar::OnAmbientProperty(COleControlSite* pSite, DISPID dispid, VARIANT* pvar) 
{
	
	return CDialog::OnAmbientProperty(pSite, dispid, pvar);
}

BOOL CRToolBar::OnChildNotify(UINT message, WPARAM wParam, LPARAM lParam, LRESULT* pLResult) 
{
	
	return CDialog::OnChildNotify(message, wParam, lParam, pLResult);
}

BOOL CRToolBar::OnCmdMsg(UINT nID, int nCode, void* pExtra, AFX_CMDHANDLERINFO* pHandlerInfo) 
{
	
	return CDialog::OnCmdMsg(nID, nCode, pExtra, pHandlerInfo);
}

BOOL CRToolBar::OnCommand(WPARAM wParam, LPARAM lParam) 
{
	
	return CDialog::OnCommand(wParam, lParam);
}

void CRToolBar::OnFinalRelease() 
{
	
	CDialog::OnFinalRelease();
}

BOOL CRToolBar::OnNotify(WPARAM wParam, LPARAM lParam, LRESULT* pResult) 
{
	
	return CDialog::OnNotify(wParam, lParam, pResult);
}

void CRToolBar::OnSetFont(CFont* pFont) 
{
	
	CDialog::OnSetFont(pFont);
}

void CRToolBar::PostNcDestroy() 
{
	
	CDialog::PostNcDestroy();
}

BOOL CRToolBar::PreCreateWindow(CREATESTRUCT& cs) 
{
	
	return CDialog::PreCreateWindow(cs);
}

void CRToolBar::PreSubclassWindow() 
{
	
	CDialog::PreSubclassWindow();
}

BOOL CRToolBar::PreTranslateMessage(MSG* pMsg) 
{
	
	return CDialog::PreTranslateMessage(pMsg);
}

void CRToolBar::Serialize(CArchive& ar) 
{
	if (ar.IsStoring())
	{
	}
	else
	{
	}
}

void CRToolBar::WinHelp(DWORD dwData, UINT nCmd) 
{
	
	CDialog::WinHelp(dwData, nCmd);
}

void CRToolBar::OnCancelMode() 
{
	CDialog::OnCancelMode();
	
}

void CRToolBar::OnCaptureChanged(CWnd *pWnd) 
{
	
	CDialog::OnCaptureChanged(pWnd);
}

void CRToolBar::OnChar(UINT nChar, UINT nRepCnt, UINT nFlags) 
{
	
	CDialog::OnChar(nChar, nRepCnt, nFlags);
}

void CRToolBar::OnClose() 
{
	
	CDialog::OnClose();
}

int CRToolBar::OnCharToItem(UINT nChar, CListBox* pListBox, UINT nIndex) 
{
	
	return CDialog::OnCharToItem(nChar, pListBox, nIndex);
}

void CRToolBar::Float()
{
	if (m_index>-1)
	{
		ModifyStyle(WS_CHILD,WS_POPUP);
		POSITION position;
		position=m_pList->Find(this);
		if (position)
			m_pList->RemoveAt(position);
		m_index=-1;
		m_pFrame->RecalcLayout();
	}
}

int	CRToolBar::ReAttach(bool enable,bool resort)
{
	return	CRToolBar::ReAttach(enable,resort,m_index);
}
int	CRToolBar::ReAttach(bool enable,bool resort,int m_index)
{
	if (enable)
		if (!IsWindowVisible())
		{
			SetWindowPos(NULL,	-1000,-1000,0,0,
							SWP_SHOWWINDOW
							+SWP_NOSIZE+SWP_NOMOVE+SWP_NOREDRAW
							+SWP_NOZORDER+SWP_NOACTIVATE
							+SWP_NOSENDCHANGING+SWP_NOCOPYBITS+SWP_NOOWNERZORDER);
			if (m_index>-1 && m_pList)
			{
				POSITION position;
				position=m_pList->FindIndex(m_index-1);
				if (position)
					m_pList->InsertAfter(position,this);
				else
					if (m_index)
						m_pList->AddTail(this);
					else
						m_pList->AddHead(this);
			}
			else
			{

			}

		}
		else
		{}
	else
		{
			if (m_index>-1 && m_pList)
			{
				POSITION position;
				position=m_pList->Find(this);
				if (position)
					m_pList->RemoveAt(position);
			}
			ShowWindow(SW_HIDE);
		}

	if (resort)
		m_pFrame->RecalcLayout();
	if (enable)
		return m_index;
	else
		return -2;

}
void CRToolBar::OnMove(int x, int y) 
{
	hidedrawing=false;
	CDialog::OnMove(x, y);
	
}

void CRToolBar::Replace(CRToolBar* newtoolbar)
{
	newtoolbar->Float();
	newtoolbar->m_pList=m_pList;
	newtoolbar->m_align=m_align;
	newtoolbar->m_index=m_index;
	newtoolbar->SetHorzAlign(m_bHorzAlign);
	if (m_index>-1)
	{
		POSITION position;
		position=m_pList->FindIndex(m_index-1);
		m_pList->SetAt(position,newtoolbar);
		ModifyStyle(WS_CHILD,WS_POPUP);
		m_index=-1;
		ShowWindow(SW_HIDE);
		m_pFrame->RecalcLayout();
	}
	else
	{
		CRect parentrect;
		GetParent()->GetWindowRect(parentrect);
		GetParent()->ScreenToClient(parentrect);
		CRect rect;
		GetWindowRect(rect);
		rect-=parentrect.TopLeft();
		if (newtoolbar->m_bHorzAlign)
		{
			rect.right=rect.left+newtoolbar->m_length;
			rect.bottom=rect.top+newtoolbar->m_width;
		}
		else
		{
			rect.right=rect.left+newtoolbar->m_width;
			rect.bottom=rect.top+newtoolbar->m_length;
		}
		newtoolbar->MoveWindow(rect);
		ShowWindow(SW_HIDE);
	}
	MoveWindow(0,0,0,0);
}
extern	int	ScaleTranslate(int input,bool isy);
extern	UWord	scalinglookup[512][2][2];
BOOL CRToolBar::OnInitDialog()
{
	CDialog::OnInitDialog();
	if (!scalinglookup[1][0][1])
		for (int x=0;x<512;x++)
		{
			RECT baseunits={0,0,x,x};
			MapDialogRect(&baseunits);
			scalinglookup[x][0][1]=baseunits.right;
			scalinglookup[x][1][1]=baseunits.bottom;
		}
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
		rect.right=ScaleTranslate(rect.right,false);
		rect.bottom=ScaleTranslate(rect.bottom,true);
		rect.left=ScaleTranslate(rect.left,false);
		rect.top=ScaleTranslate(rect.top,true);
		pControl->MoveWindow(rect);
		pControl=pControl->GetNextWindow();
	}
	GetWindowRect(rect);
	GetParent()->GetClientRect(parentrect);
	GetParent()->ClientToScreen(parentrect);
	rect-=parentrect.TopLeft();
	Invalidate();
	MoveWindow(rect.left,rect.top,ScaleTranslate(rect.Width(),false),ScaleTranslate(rect.Height(),true));
	return TRUE;
}
LRESULT CRToolBar::OnCommandHelp(WPARAM w, LPARAM lParam)
{
	return CDialog::OnCommandHelp(w,lParam);

}

BOOL CRToolBar::Create(UINT nIDTemplate, CWnd* pParentWnd)
{
	m_nIDHelp=nIDTemplate;
	return	CDialog::Create(nIDTemplate,pParentWnd);
}

void CRToolBar::OnEnable(BOOL bEnable) 
{
	CDialog::OnEnable(bEnable);
	
}

void CRToolBar::OnContextMenu(CWnd* pWnd, CPoint point) 
{
	CMainFrame* main=(CMainFrame*)AfxGetMainWnd();
	int helpid=0;
	switch (m_nIDHelp)
	{
	case IDDT_TITLEBAR:		helpid=0;	break;
	case IDDT_MAINTOOLBAR:	helpid=1;	break;
	case IDDT_MISCTOOLBAR:	helpid=2;	break;
	case IDDT_TELETYPE:		helpid=3;	break;
	}
	main->MakeToolMenu(point,helpid)	;

}

BOOL CRToolBar::OnHelpInfo(HELPINFO* pHelpInfo) 
{
	
	return CDialog::OnHelpInfo(pHelpInfo);
}

void CRToolBar::OnKeyDown(UINT nChar, UINT nRepCnt, UINT nFlags) 
{
	
	CDialog::OnKeyDown(nChar, nRepCnt, nFlags);
}

BOOL CRToolBar::Create(LPCTSTR lpszClassName, LPCTSTR lpszWindowName, DWORD dwStyle, const RECT& rect, CWnd* pParentWnd, UINT nID, CCreateContext* pContext) 
{
	
	return CDialog::Create(IDD, pParentWnd);
}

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
#include "SYSBOX.H"
#include "MAINFRM.H"

#ifdef _DEBUG
#ifndef	THIS_FILE_DEFINED
#undef THIS_FILE
static char THIS_FILE[] = __FILE__;
#endif
#endif

void	CSystemBox::OnOK()	
{
	INT3;
}
void	CSystemBox::OnCancel()				
{
	INT3;
}


CSystemBox::CSystemBox(CMainFrame* mainf,CWnd* pParent )
	: RowanDialog(CSystemBox::IDD, pParent)
{
	m_pParent=mainf;
	once=false;
}

CSystemBox::~CSystemBox()
{
	CMainFrame* main=(CMainFrame*)AfxGetMainWnd();
	if (main)
		main->m_wndSystemBox=NULL;
}

void CSystemBox::DoDataExchange(CDataExchange* pDX)
{
	CDialog::DoDataExchange(pDX);
	DDX_Control(pDX,IDC_THUMBNAIL,m_IDC_THUMBNAIL);
	DDX_Control(pDX,IDC_ZOOMIN,m_IDC_ZOOMIN);
	DDX_Control(pDX,IDC_FILES,m_IDC_FILES);
}


BEGIN_MESSAGE_MAP(CSystemBox, CDialog)
	ON_WM_ERASEBKGND()
	ON_WM_ENABLE()
	ON_WM_CONTEXTMENU()
	ON_WM_MOVE()
	ON_WM_SIZE()
END_MESSAGE_MAP()

BEGIN_EVENTSINK_MAP(CSystemBox, CDialog)
	ON_EVENT(CSystemBox, IDC_FILES, 1 , OnClickedFiles, VTS_NONE)
	ON_EVENT(CSystemBox, IDC_THUMBNAIL, 1 , OnClickedThumbnail, VTS_NONE)
	ON_EVENT(CSystemBox, IDC_ZOOMIN, 1 , OnClickedZoomin, VTS_NONE)
END_EVENTSINK_MAP()

void CSystemBox::OnClickedFiles() 
{
	if (RDialog::m_pView->m_currentpage != 0)
 		return;

	m_pParent->OnBye();	
}

void CSystemBox::OnClickedThumbnail() 
{
	if (RDialog::m_pView->m_currentpage != 0)
 		return;

	if (!LoggedChild(0))
		LogChild(0,ToolBarControl::Make()
						);
	else
		CloseLoggedChild(0);


}

void CSystemBox::OnClickedZoomin() 
{
	if (RDialog::m_pView->m_currentpage != 0)
 		return;

	if (m_pParent->IsZoomed())
		m_pParent->OnGoNormal();
	else
		m_pParent->OnGoBig();

}


BOOL CSystemBox::OnEraseBkgnd(CDC* pDC) 
{
	
	return CDialog::OnEraseBkgnd(pDC);
}

void CSystemBox::OnEnable(BOOL bEnable) 
{
	CDialog::OnEnable(bEnable);
	
}

void CSystemBox::OnContextMenu(CWnd* pWnd, CPoint point) 
{
	CMainFrame* main=(CMainFrame*)AfxGetMainWnd();
	main->MakeToolMenu(point,9)	;
	
}

void CSystemBox::OnMove(int x, int y) 
{
	CDialog::OnMove(x, y);
	
}

void CSystemBox::OnSize(UINT nType, int cx, int cy) 
{
	CDialog::OnSize(nType, cx, cy);
	
}

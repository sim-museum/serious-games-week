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
#include "../H/CREDITS.H"

#ifdef _DEBUG
#ifndef THIS_FILE_DEFINED
#undef THIS_FILE
static char THIS_FILE[] = __FILE__;
#endif
#endif

CCredits::CCredits(int thestring,CWnd* pParent )
	: RowanDialog(CCredits::IDD, pParent)
{
	strnum=thestring;
}


void CCredits::DoDataExchange(CDataExchange* pDX)
{
	CDialog::DoDataExchange(pDX);
	DDX_Control(pDX,IDC_SDETAIL1,m_IDC_SDETAIL1);
	DDX_Control(pDX, IDC_SDETAIL9, m_IDC_SDETAIL9);
}


BEGIN_MESSAGE_MAP(CCredits, CDialog)
	ON_WM_TIMER()
	ON_WM_LBUTTONDOWN()
	ON_MESSAGE( WM_GETXYOFFSET, OnGetXYOffset)
	ON_WM_LBUTTONUP()
END_MESSAGE_MAP()

extern	char* compiledate;
BOOL CCredits::OnInitDialog() 
{
	CDialog::OnInitDialog();
	CString doc=__DATE__;
	creds=IDS_CT_DESIGNTEAMTITLE;

	CRStatic* text=GETDLGITEM(IDC_SDETAIL1);
	text->SetString(LoadResString(creds));
	m_timerID=SetTimer(1984,5500,NULL);

	
		void*	memptr;
		int		memsize;
		HGLOBAL	memhandle;
		HRSRC	reshandle;
 
		reshandle=FindResource(NULL,(char*)VS_VERSION_INFO,RT_VERSION); 
		memhandle=LoadResource(NULL,reshandle);
		memsize=GlobalSize(memhandle);
		memptr=LockResource(memhandle);
		ULong* search=(ULong*)memptr;
		while (*search!=0xFEEF04BD)
			search++;
		VS_FIXEDFILEINFO* info=(VS_FIXEDFILEINFO*)search;
		char	version[]="V 0.00@";
		version[2]+=info->dwProductVersionMS>>16;
		version[4]+=info->dwProductVersionMS&255;
		version[5]+=info->dwProductVersionLS>>16;
		version[6]+=info->dwProductVersionMS&255;
		if (version[6]=='@')
			version[6]=0;
		CString cr=LoadResString(IDS_CT_COPYRIGHT);
		int lastword=cr.ReverseFind(' ');
		if (lastword>cr.GetLength()-3)
		{
			cr=cr.Left(lastword);
			lastword=cr.ReverseFind(' ');
		}
		cr=cr.Left(lastword);
		text=GETDLGITEM(IDC_SDETAIL9);
#if !defined(BOB_PREVIEW_VER) && !defined(BOB_DEMO_VER)
		text->SetString(CString(version)+"     "+compiledate);
#else
		text->SetString(CString(version)+"  DEMO/PREVIEW VERSION     "+compiledate);
#endif


	return TRUE;
}

void CCredits::OnTimer(UINT nIDEvent) 
{
	CRStatic* text=GETDLGITEM(IDC_SDETAIL1);
	if (numcr!=-1)

	if (creds < IDS_CT_COPYRIGHT)
	{
		creds++;
		text->SetString(LoadResString(creds));
	}
	else
		if (!FILEMAN.existnumberedfile(FIL_VID_INTRO))
			FullPanel()->OnSelectRlistbox(0,0);

}

void CCredits::OnLButtonDown(UINT nFlags, CPoint point) 
{
	CDialog::OnLButtonDown(nFlags, point);
}

void CCredits::OnLButtonUp(UINT nFlags, CPoint point) 
{
	FullPanel()->OnLButtonUp(nFlags, point);	
}

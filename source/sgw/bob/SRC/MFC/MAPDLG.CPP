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
#include "MAPDLG.H"
#include "MESSAGES.H"
#include "FILEMAN.H"
#include "MIGVIEW.H"
#include "NODE.H"
#include "MYTIME.H"
#include "COMMS.H"
#include "MILES.H"
#include "PERSONS2.H"
#include "UIICONS.H"
#include	"RCHATTER.H"
#include	"MAPSFX.H"
#include "MONOTXT.H"
#include	"PLANETYP.H"
#ifdef _DEBUG
#ifndef	THIS_FILE_DEFINED
#undef THIS_FILE
static char THIS_FILE[] = __FILE__;
#endif
#endif

CMapDlg::CMapDlg(CWnd* pParent )
	: CDialog(CMapDlg::IDD, pParent)
{
	m_LButtonDown=FALSE;
	m_buttonid=0;
	m_hintid=0;
	TargetSelectSink=NULL;
	TargetSelectMode=STM_NORMAL;
}


void CMapDlg::DoDataExchange(CDataExchange* pDX)
{
	CDialog::DoDataExchange(pDX);
}


BEGIN_MESSAGE_MAP(CMapDlg, CDialog)
	ON_WM_ERASEBKGND()
	ON_WM_PAINT()
	ON_WM_LBUTTONDOWN()
	ON_WM_MOUSEMOVE()
	ON_WM_LBUTTONUP()
	ON_WM_TIMER()
	ON_WM_DESTROY()
END_MESSAGE_MAP()

#if defined(BOB_LINUX)
extern "C" const char* bob_scr_open_name(void);
extern "C" int bob_flight_panel(int uid);
static void bob_mapclick_after_dossier(int uid)
{
	CMainToolbar& tb = MainToolBar();
	const char* plain = bob_scr_open_name();
	if (tb.LoggedChild(CMainToolbar::ACDOSSIER))
		fprintf(stderr, "[mapclick] uid=%d: the airfield's dossier (plain screen: %s)\n", uid, plain && *plain ? plain : "none");
	else if (tb.LoggedChild(CMainToolbar::BASES))
		fprintf(stderr, "[mapclick] uid=%d: the RAF resources (plain `bases` when the screens list it)\n", uid);
	else if (tb.LoggedChild(CMainToolbar::DOSSIER))
		fprintf(stderr, "[mapclick] uid=%d: the target dossier (plain screen: %s)\n", uid, plain && *plain ? plain : "none");
	else
		fprintf(stderr, "[mapclick] uid=%d: nothing opens\n", uid);
	fflush(stderr);
}
struct BobMapDlgOpen : CMapDlg { using CMapDlg::OnClickItem; };
extern "C" void bob_map_click_item(int uid)
{
	if (!RDialog::m_pView) return;
	void (CMapDlg::*f)(int) = &BobMapDlgOpen::OnClickItem;
	(RDialog::m_pView->m_mapdlg.*f)(uid);
}
#include <typeinfo>
extern "C" int bob_evt_fire(void*, const void*, int, int);
static int bob_fire_photo_tree(RDialog* d, int depth)
{
	int n = 0;
	for (RDialog* c = d ? d->fchild : 0; c && depth < 4; c = c->sibling) {
		int k = bob_evt_fire((void*)c, &typeid(*c), 1824 , 1);
		if (k) fprintf(stderr, "[preview] Photo pressed on %s\n", typeid(*c).name());
		n += k;
		if (!n) n += bob_fire_photo_tree(c, depth + 1);
		if (n) break;
	}
	return n;
}
extern "C" int bob_map_fire_photo(void)
{
	CMainToolbar& tb = MainToolBar();
	int n = 0;
	if (RDialog* d = tb.LoggedChild(CMainToolbar::DOSSIER)) n = bob_fire_photo_tree(d, 0);
	if (!n) if (RDialog* d = tb.LoggedChild(CMainToolbar::ACDOSSIER)) n = bob_fire_photo_tree(d, 0);
	if (!n) fprintf(stderr, "[preview] no open dossier with a Photo button\n");
	fflush(stderr);
	return n;
}
#endif

void CMapDlg::OnClickItem(int m_buttonid)
{
#ifndef	BOB_DEMO_VER

	typedef	HideEdgeControl::EdgeCtrl	Edge;
	typedef	HideEdgeControl	EDGE;
	_Miles.UIPlaySample(FIL_SFX_OFFICE_PAPER3);

	if (TargetSelectSink)
	{
#if defined(BOB_LINUX)
		fprintf(stderr, "[mapclick] uid=%d: a target pick for the open dialog (no screen opens)\n", m_buttonid); fflush(stderr);
#endif
		switch (TargetSelectMode)
		{
		case	STM_LWAC:
			if (m_buttonid>=SagBAND&& m_buttonid<SagBANDEND)
			{
				info_airgrpPtr p=Persons2::ConvertPtrUID(UniqueID(m_buttonid));
				if (info_airgrpPtr(*p)->package->attackmethod>Profile::AM_LWPACKS)
					TargetSelectSink->RefreshData(m_buttonid);
			}
		break;
		case	STM_RAFAC:
			if (m_buttonid>=SagBAND&& m_buttonid<SagBANDEND)
			{
				info_airgrpPtr p=Persons2::ConvertPtrUID(UniqueID(m_buttonid));
				if (info_airgrpPtr(*p)->package->attackmethod<Profile::AM_LWPACKS)
					TargetSelectSink->RefreshData(m_buttonid);
			}
		break;
		case	STM_GROUND:
			if (m_buttonid>SagBANDEND
			&& (m_buttonid<LUF_FighterLF2BAND || m_buttonid>=LUF_FighterLF3BAND))
				TargetSelectSink->RefreshData(m_buttonid);
		break;
		}
	}
	else
	if (m_buttonid>=WayPointBAND && m_buttonid<WayPointBANDEND)
	{

		int pack,squad,target;
		if (Profile::GetPackageFromWP((UniqueID)m_buttonid, pack,squad,target))
		{
			if (squad<0)
				squad=0;
			RDialog::m_pView->SetHiLightInfo(pack, squad,(UniqueID)m_buttonid);
#if defined(BOB_LINUX)
			fprintf(stderr, "[mapclick] uid=%d: a waypoint: the Route window (the game's; no plain screen)\n", m_buttonid); fflush(stderr);
#endif
			MainToolBar().OpenWP();
			RDialog*	routedial = MainToolBar().LoggedChild(CMainToolbar::ROUTE);
			if (routedial)
			{
				CRTabs* tab=(CRTabs*)routedial->fchild->fchild->GetDlgItem(IDJ_TABCTRL);
				tab->SelectTab(1);
			}
			Invalidate();

		}


	}
	else 
	if (m_buttonid>=SagBAND && m_buttonid<SagBANDEND)
	{
		int packnum,sqline;
		if (Todays_Packages.GetACSquadEntry((UniqueID)m_buttonid,packnum,sqline))
		{
			RDialog::m_pView->SetHiLightInfo(packnum, sqline,UID_Null);
			Invalidate();
#if defined(BOB_LINUX)
			{
				bool lw = Todays_Packages[packnum].attackmethod>=Profile::AM_LWPACKS;
				const char* w = Todays_Packages.localplayer==NAT_RAF ? (lw ? "the Hostiles List" : "the Mission Folder") : (lw ? "the Mission Folder" : "nothing (an RAF flight on the Luftwaffe side: chosen only)");
				if (bob_flight_panel(m_buttonid)) {
					fprintf(stderr, "[mapclick] uid=%d: a %s raid or flight: the plain flight panel (its list, %s, is a button there)\n", m_buttonid, lw ? "Luftwaffe" : "RAF", w); fflush(stderr);
					return;
				}
				fprintf(stderr, "[mapclick] uid=%d: a %s raid or flight: %s (the toolbar's own handler: its plain screen when listed)\n", m_buttonid, lw ? "Luftwaffe" : "RAF", w); fflush(stderr);
			}
#endif
			if (Todays_Packages.localplayer==NAT_RAF)
			{
				if (Todays_Packages[packnum].attackmethod>=Profile::AM_LWPACKS)
				{
					MainToolBar().OnClickedHostileslist();
				}else
				{
					MainToolBar().OnClickedMissionfolder();
				}

			}else
			{
				if (Todays_Packages[packnum].attackmethod>=Profile::AM_LWPACKS)
				{
					MainToolBar().OnClickedMissionfolder();
				}
			}

		}
	}else
	{
		Invalidate();
		UniqueIDBand band=Persons2::GetBandFromUID(UniqueID(m_buttonid));
		switch (band)
		{
		default:
			MainToolBar().OpenDossier((UniqueID)m_buttonid);
#if defined(BOB_LINUX)
			bob_mapclick_after_dossier(m_buttonid);
#endif
		break;
		case	CivilianBAND:
		case	CityBAND:
		case	TownBAND:
		case	VillageBAND:
		case	NavigationBAND:
			if (Todays_Packages.localplayer==NAT_RAF)
				MainToolBar().OpenDossier((UniqueID)m_buttonid);
#if defined(BOB_LINUX)
			bob_mapclick_after_dossier(m_buttonid);
#endif
		break;

		case		BarrageBalloonBAND:
		case		BritAAASiteBAND:
		case		BritAAALargeBAND:
#if defined(BOB_LINUX)
			fprintf(stderr, "[mapclick] uid=%d: a balloon or flak site: nothing opens (the game's rule)\n", m_buttonid); fflush(stderr);
#endif
		break;
		}
	}
#endif #ifndef	BOB_DEMO_VER

}
void CMapDlg::OnFailClickItem(int m_buttonid)
{
 	if (m_buttonid>=WayPointBAND && m_buttonid<WayPointBANDEND)
	{
		int pack,squad,target;
		if (Profile::GetPackageFromWP((UniqueID)m_buttonid, pack,squad,target))
		{
			if (squad<0)
				squad=0;
			RDialog::m_pView->SetHiLightInfo(pack, squad,(UniqueID)m_buttonid);
		}
		Invalidate();
	}
	else
	if (m_buttonid>=SagBAND && m_buttonid<SagBANDEND)
	{
		int packnum,sqline;
		if (Todays_Packages.GetACSquadEntry((UniqueID)m_buttonid,packnum,sqline))
		{
			RDialog::m_pView->SetHiLightInfo(packnum, sqline,UID_Null);
			Invalidate();
		}
	}
	else
		Invalidate();

}

void CMapDlg::OnDragItem(int m_buttonid)
{
#ifndef	BOB_DEMO_VER

	ItemBasePtr p=Persons2::ConvertPtrUID(UniqueID(m_buttonid));
	if (!p)
		return;
	switch (p->Status.size)
	{
	case WAYPOINTSIZE:
		{
			int pack, wave, g;
			if (Profile::GetPackageFromWP((UniqueID)m_buttonid, pack))
			{
				RDialog::m_pView->SetHiLightInfo(pack, 0,(UniqueID)m_buttonid);

				info_waypoint* w=*p;
				if (w->World.X<METRES50KM)								w->World.X=METRES50KM;
				if (w->World.X>METRES500KM+METRES100KM+METRES50KM)		w->World.X=METRES500KM+METRES100KM+METRES50KM;
				if (w->World.Z<METRES50KM)								w->World.Z=METRES50KM;
				if (w->World.Z>METRES500KM+METRES100KM+METRES50KM)		w->World.Z=METRES500KM+METRES100KM+METRES50KM;

				Coords3D c=w->World;
				Todays_Packages[pack].SetTargetGlobrefs();
				Todays_Packages[pack].RecalcPrimaryPositions();
				if (w->target.Evaluate()!=ENABLE_COMPLEX_VAL)
					c-=Persons2::ConvertPtrUID(UniqueID(w->target.Evaluate()));
				Todays_Packages[pack].SetTargetGlobrefs();
				Todays_Packages[pack].RecalcPrimaryPositions();
				w->position.RecalcDeltasToMatch(c);
					Todays_Packages[pack].RecalcRoutePositionsAndTime();
				int fuel;
				Invalidate();

				bool cando=Todays_Packages[pack].CalcWPTimes();
				while (!cando)
				{
					Todays_Packages[pack].primarytargetETA+=SECSPERMIN;
					cando=Todays_Packages[pack].CalcWPTimes();
				}
				SquadNum sq;
				if ((sq=Todays_Packages[pack].CalcFuel(UID_NULL, fuel, fuel))!=SQ_ZERO)
				{
					Todays_Packages.MessageBoxFuelWarning(sq);
				}
				if (w->applygroup==ENABLE_COMPLEX_VAL)
				{

				}
				Campaign::GlobalRefreshData();
			}
		}
	break;
	}
#endif #ifndef	BOB_DEMO_VER

}

#if defined(BOB_LINUX)
#include <execinfo.h>
static void bob_trace_fuelwarning_stack(const char* what)
{
	static int n = 0;
	if (!getenv("BOB_TRACE_PACKS") || n++ >= 3) return;
	void* fr[24]; int k = backtrace(fr, 24);
	fprintf(stderr, "[packs] fuel warning (%s), stack:\n", what); fflush(stderr);
	backtrace_symbols_fd(fr, k, 2);
}
#endif
void	PackageList::MessageBoxFuelWarning(SquadNum sq)
{
#if defined(BOB_LINUX)
	bob_trace_fuelwarning_stack("squadron");
#endif
	Squadron* s=Node_Data[sq];
	CString message=s->FullName()+" ("+GetTargName(s->homeairfield)+")\n"+LoadResString(IDS_BINGOWARNING);
	if (!RDialog::messageboxopen)
		RDialog::RMessageBox(LoadResString(IDS_BINGOWARNINGTITLE),message ,NULL,IDS_OK);
}
void	PackageList::MessageBoxFuelWarning(int package)
{
	CString message=GetTargName(Todays_Packages[package][0].instance,true)+" ("+GetTargName(Todays_Packages[package].packagetarget[0])+")\n"+LoadResString(IDS_BINGOWARNING);
	if (!RDialog::messageboxopen)
		RDialog::RMessageBox(LoadResString(IDS_PHRASE_TITLE_ACFACTORYOUTBAD),message+"\n"+LoadResString(IDS_HIDC_RBUTTONDELETE) ,NULL,IDS_OK);
}

bool CMapDlg::AllowDragItem(int m_buttonid)
{
	if (TargetSelectSink)
		return false;

	if (m_buttonid<WayPointBAND)
		return	false;
	if (m_buttonid>=WayPointBANDEND)
		return	false;
	int	pack;
	if (!Profile::GetPackageFromWP((UniqueID)m_buttonid, pack))
		return false;
	if (Todays_Packages[pack].packagestatus>=Profile::PS_ACTIVE_MIN && Todays_Packages[pack].attackmethod>=Profile::AM_LWPACKS)
		return false;
	info_waypointPtr wp=Persons2::ConvertPtrUID(UniqueID(m_buttonid));
	switch (wp->uid.Evaluate())
	{
	case	-SGR_WPP_TakeOff:
	case	-SGR_WPP_EstPoint:
	case	-SGR_WPP_Target:
	case	-SGR_WPP_Landing:
	case	-SGR_WPC_TakeOff:
	case	-SGR_WPC_Target:
	case	-SGR_WPC_Landing:
	case	-SGR_WPC_FighterLimit:
		return false;
	default:;
	}
	switch (wp->wpact.Evaluate())
	{
	case	wpatakeoffno:
	case	wpalandingno:
	case	wpbombno:
	case	wpreccyno:
	case	WP_fighterlimit:
		return false;
	default:;
	}
	RDialog::m_pView->SetHiLightInfo(pack, 0,(UniqueID)m_buttonid);
	return true;
}



BOOL CMapDlg::OnEraseBkgnd(CDC* pDC) 
{

	return TRUE;
}
int	inside_move=0;
void CMapDlg::OnPaint() 
{
	PAINTSTRUCT paintstruct;
	inside_move=10;
	CDC* pDC;
	pDC=this->BeginPaint(&paintstruct);
	RECT& bounds=paintstruct.rcPaint;
	inside_move=11;

	RDialog::m_pView->UpdateBitmaps(pDC,bounds);

	inside_move=12;
	this->EndPaint(&paintstruct);
	inside_move=13;
	inside_move=0;

}


void	CMapDlg::InvalidateIcon(ItemBasePtr p)
{
	int	px,py;
	RDialog::m_pView->ScreenXY(p,px,py,-RDialog::m_pView->m_scrollpoint.x,-RDialog::m_pView->m_scrollpoint.y);
	IconsUI i =IconsUI( RDialog::m_pView->DrawIconTest( p, p->uniqueID.count, false,true));
	if (i != ICON_NO_ICON)
	{
		InvalidateIcon(px,py,i);
		InvalidateIconExtra(px,py,p,i);
	}
}

static int standardiconbands[][2]=
{
	{UID_NULL,SagBAND},
	{RealAcBAND,IllegalBAND},
	{0,0}
};

int	CMapDlg::FindMapItem(CPoint point)
{
	int	m_hintid=0;
	int	mwx,mwy;
	int worldicon=RDialog::m_pView->WorldXY(mwx,mwy,point.x,point.y);
	int mwl=mwx-worldicon;
	int	mwr=mwx+worldicon;
	int	mwt=mwy+worldicon;
	int	mwb=mwy-worldicon;
	FileNum  FL_Icon[100];

	ItemBasePtr p;
	FileNum  f;

	for	(int standardbandloop=0;standardiconbands[standardbandloop][1];standardbandloop++)
		for (int i=standardiconbands[standardbandloop][0],e=standardiconbands[standardbandloop][1];i<e;i++)
		{
			p=Persons2::ConvertPtrUID(UniqueID(i));
			if (p)
			{
				f = RDialog::m_pView->DrawIconTest(p, UniqueID(i), false,false);
				if (f)
					if (	p->World.X>mwl && p->World.X<mwr &&	p->World.Z>mwb && p->World.Z<mwt )
						if (InsideIcon(IconsUI(f),p,point))
							m_hintid=i;
			}
		}
	mwl=mwx-worldicon*2;
	mwr=mwx+worldicon*2;
	mwt=mwy+worldicon*2;
	mwb=mwy-worldicon*2;
	for (int i=SagBAND,e=RealAcBAND;i<e;i++)
	{
		info_airgrpPtr p=Persons2::ConvertPtrUID(UniqueID(i));
		if (p)
		{
			f = RDialog::m_pView->DrawIconTest(p, UniqueID(i), false,false);
			if (f)
				if (	p->knownposition.X>mwl && p->knownposition.X<mwr &&	p->knownposition.Z>mwb && p->knownposition.Z<mwt )
					if (InsideIcon(IconsUI(f),p,point))
						m_hintid=i;
		}
	}

	return m_hintid;
}
bool	CMapDlg::OverMapItem(UniqueID i,CPoint point)
{
			ItemBasePtr p=Persons2::ConvertPtrUID(i);
			if (p)
			{
				FileNum f = RDialog::m_pView->DrawIconTest(p, UniqueID(i), false,false);
				if (f)
					if (InsideIcon(IconsUI(f),p,point))
						return true;
			}
	  return false;
}

void CMapDlg::ResetIcon(UniqueID wpuid)
{
	int	oldbuttonid = m_buttonid;
	m_buttonid = wpuid;
	RedrawIcon(oldbuttonid);
}
void CMapDlg::RedrawIcon(int oldbuttonid)
{

	ItemBasePtr p;
	int px,py;
	if (m_buttonid)
	{
		p=Persons2::ConvertPtrUID(UniqueID(m_buttonid));
		if (p)
		{
			RDialog::m_pView->ScreenXY(p,px,py,-RDialog::m_pView->m_scrollpoint.x,-RDialog::m_pView->m_scrollpoint.y);
			IconsUI i =IconsUI( RDialog::m_pView->DrawIconTest( p, UniqueID(m_buttonid), false,true));
			if (i)
				InvalidateIcon(px,py,i);

		}
		else m_buttonid=UID_NULL;

	}
	if (oldbuttonid)
	{
		p=Persons2::ConvertPtrUID(UniqueID(oldbuttonid));
		if (p)
		{
			RDialog::m_pView->ScreenXY(p,px,py,-RDialog::m_pView->m_scrollpoint.x,-RDialog::m_pView->m_scrollpoint.y);
			IconsUI i =IconsUI( RDialog::m_pView->DrawIconTest( p, UniqueID(oldbuttonid), false,true));
			if (i)
				InvalidateIcon(px,py,i);
		}
		else
			oldbuttonid=UID_NULL;
	}
}
void CMapDlg::OnLButtonDown(UINT nFlags, CPoint point) 
{
	m_LButtonDown=TRUE;
	m_bDragging=FALSE;
	m_point=point;
	
	int oldbuttonid=m_buttonid;
	m_buttonid=NULL;
	m_buttonid=FindMapItem(point);
	RedrawIcon(oldbuttonid);
	CDialog::OnLButtonDown(nFlags, point);
}


void CMapDlg::OnMouseMove(UINT nFlags, CPoint point) 
{
	RDialog::m_pView->m_popupPoint=point;
	int px,py;
	ItemBasePtr p;
	CDC* pDC=GetDC();
	if (m_LButtonDown && !m_bDragging)
		if (m_buttonid)
		{
			if (!CRect(m_point.x-3,m_point.y-3,m_point.x+3,m_point.y+3).PtInRect(point))
				if (AllowDragItem(m_buttonid))
			{
				::SetCursor(AfxGetApp()->LoadStandardCursor(IDC_CROSS));
				m_bDragging=TRUE;
				SetCapture();
				p=Persons2::ConvertPtrUID(UniqueID(m_buttonid));
				RDialog::m_pView->ScreenXY(p,px,py,-RDialog::m_pView->m_scrollpoint.x,-RDialog::m_pView->m_scrollpoint.y);
				m_point.x=px;
				m_point.y=py;
				InvalidateIconText(pDC,px,py,UniqueID(m_hintid));
				m_hintid=NULL;
			}
		}
		else
		{
 			if (!CRect(m_point.x-3,m_point.y-3,m_point.x+3,m_point.y+3).PtInRect(point))
				::SetCursor(AfxGetApp()->LoadStandardCursor(IDC_SIZEALL));
		}
	if (m_LButtonDown && m_bDragging && m_buttonid)
	{
		ItemBasePtr p=Persons2::ConvertPtrUID(UniqueID(m_buttonid));
		if (p)
		{
			InvalidateRoutes(UniqueID(m_buttonid));
 			InvalidateDraggingRoutes(UniqueID(m_buttonid));

			RDialog::m_pView->WorldXY(p->World,point.x,point.y);

			InvalidateDragIcon(m_point.x,m_point.y,point.x,point.y, ICON_MAPFILTERS);
			m_oldpoint=m_point;

			m_point=point;
			InvalidateRoutes(UniqueID(m_buttonid));
			InvalidateDraggingRoutes(UniqueID(m_buttonid));
		}
		else
		{
			m_LButtonDown=FALSE;
			m_buttonid=UID_NULL;
		}
	}
	if (!m_LButtonDown)
	{
		int oldhintid=m_hintid;
		m_hintid=NULL;
		m_hintid=FindMapItem(point);
		if (oldhintid!=m_hintid)
		{
			if (m_hintid)
			{
				p=Persons2::ConvertPtrUID(UniqueID(m_hintid));
				RDialog::m_pView->ScreenXY(p,px,py,-RDialog::m_pView->m_scrollpoint.x,-RDialog::m_pView->m_scrollpoint.y);
				InvalidateIconText(pDC,px,py,UniqueID(m_hintid));
			}
			if (oldhintid)
			{
				p=Persons2::ConvertPtrUID(UniqueID(oldhintid));
				if (p)
				{
					RDialog::m_pView->ScreenXY(p,px,py,-RDialog::m_pView->m_scrollpoint.x,-RDialog::m_pView->m_scrollpoint.y);
					InvalidateIconText(pDC,px,py,UniqueID(oldhintid));
				}
			}
		}
	}
	CDialog::OnMouseMove(nFlags, point);
}

void CMapDlg::OnLButtonUp(UINT nFlags, CPoint point) 
{
	ReleaseCapture();
	if (m_LButtonDown)
	{
		m_LButtonDown=FALSE;
		if (m_buttonid)
		{
			if (!m_bDragging)
				if (OverMapItem(UniqueID(m_buttonid),point))
					OnClickItem(m_buttonid);
				else
					OnFailClickItem(m_buttonid);
			else
				OnDragItem(m_buttonid);
		}
		else
		{
			m_point-=point;
			CPoint	oldscrollpoint=RDialog::m_pView->m_scrollpoint;
			RDialog::m_pView->m_scrollpoint.x+=m_point.x;
			RDialog::m_pView->m_scrollpoint.y+=m_point.y;
			RDialog::m_pView->Zoom(0,0);
			m_point=point;
			RDialog::m_pView->m_mapdlg.ScrollWindow(oldscrollpoint.x-RDialog::m_pView->m_scrollpoint.x,oldscrollpoint.y-RDialog::m_pView->m_scrollpoint.y);

		}
	}
	::SetCursor(AfxGetApp()->LoadStandardCursor(IDC_ARROW));
	CDialog::OnLButtonUp(nFlags, point);
}
BOOL CMapDlg::OnSetCursor(CWnd* pWnd, UINT nHitTest, UINT message) 
{
	::SetCursor(AfxGetApp()->LoadStandardCursor(IDC_SIZEALL));
	
	return CDialog::OnSetCursor(pWnd, nHitTest, message);
}

void	PackageList::InvalidateRoute(Profile* p,bool andicons,bool andsquads)
{
	RDialog::m_pView->InvalidateRoute(p-pack,andicons,andsquads);
}
void	PackageList::InvalidateIcon(UniqueID acuid)
{
	ItemBasePtr w=Persons2::ConvertPtrUID(acuid);
	RDialog::m_pView->m_mapdlg.InvalidateIcon(w);
	if (acuid==RDialog::m_pView->m_mapdlg.m_hintid)
	{
		int	px,py;
		CDC* pDC=RDialog::m_pView->GetDC();
		RDialog::m_pView->ScreenXY(w,px,py,-RDialog::m_pView->m_scrollpoint.x,-RDialog::m_pView->m_scrollpoint.y);
		RDialog::m_pView->m_mapdlg.InvalidateIconText(pDC,px,py,acuid);
	}
}

void	CMapDlg::InvalidateDraggingRoutes(UniqueID through)
{
	info_basePtr p=Persons2::ConvertPtrUID(through);
	if (p && p->Status.size==WAYPOINTSIZE)
	{
		
		info_waypointPtr w=*p;
		WorldExpr* we=(WorldExpr*)(w->position.complex);
		UniqueID i1=UID_NULL,i2=UID_NULL;
		if (w->target.Evaluate()!=ENABLE_COMPLEX_VAL)
			i1=UniqueID(w->target.Evaluate());
		else
		{
			if (we->uniqueID.Evaluate()!=ENABLE_COMPLEX_VAL)
				i1=UniqueID(we->uniqueID.Evaluate());
		}
		if (we->rotate.complex)
		{
			RotExpr* re=(RotExpr*)we->rotate.complex;
			if (re->icpt.complex)
			{
				i2=UniqueID(re->icpt[1].Evaluate());
			}
		}
		if (i1)
			InvalidateLine(i1,through);
		if (i2)
			InvalidateLine(i2,through);
	}
}

void	CMIGView::DrawDraggingRoutes(CDC* pDC,UniqueID through)
{
	info_basePtr p=Persons2::ConvertPtrUID(through);
	if (p && p->Status.size==WAYPOINTSIZE)
	{
		
		info_waypointPtr w=*p;
		WorldExpr* we=(WorldExpr*)(w->position.complex);
		UniqueID i1=UID_NULL,i2=UID_NULL;
		if (w->target.Evaluate()!=ENABLE_COMPLEX_VAL)
			i1=UniqueID(w->target.Evaluate());
		else
		{
			if (we->uniqueID.Evaluate()!=ENABLE_COMPLEX_VAL)
				i1=UniqueID(we->uniqueID.Evaluate());
		}
		if (we->rotate.complex)
		{
			RotExpr* re=(RotExpr*)we->rotate.complex;
			if (re->icpt.complex)
			{
				i2=UniqueID(re->icpt[1].Evaluate());
			}
		}
		if (i1 || i2)
		{
			CPen pen (PS_SOLID,2,RGB(255,25,25));
			CPen* oldpen=NULL;
			if (pDC)
				oldpen=pDC->SelectObject(&pen);
			if (i1)
				PlotLine(pDC,i1,through);
			if (i2)
				PlotLine(pDC,i2,through);
			if (pDC && oldpen)
				pDC->SelectObject(oldpen);

		}
	}

}

void CMapDlg::InvalidateRoutes(UniqueID onlythrough)
{
	RDialog::m_pView->PlotRoutes(NULL,onlythrough);
}

void CMapDlg::InvalidateLine(UniqueID thiswp,UniqueID nextwp)
{
	ItemBasePtr pt1,pt2;
	pt1=Persons2::ConvertPtrUID(UniqueID(thiswp));
	pt2=Persons2::ConvertPtrUID(UniqueID(nextwp));
	if (!pt1 || !pt2) return;
	if (thiswp<WayPointBANDEND && nextwp<WayPointBANDEND)
	{

		info_base::VisibilityCondition tvc=info_waypointPtr(pt1)->GetVC(info_base::VCS_AFTER);
		info_base::VisibilityCondition nvc=info_waypointPtr(pt2)->GetVC(info_base::VCS_BEFORE);
		info_waypointPtr(pt1)->UpdateDrawLast(info_base::VCS_AFTER);
		info_waypointPtr(pt2)->UpdateDrawLast(info_base::VCS_BEFORE);

		if (tvc&nvc& info_base::VC_KNOWN)
			if (((tvc|nvc)&info_base::VC_REFRESHMASK)==info_base::VC_NODRAW)
				return;
	}

	int px1,py1,px2,py2;
		RDialog::m_pView->ScreenXY(pt1,px1,py1,-RDialog::m_pView->m_scrollpoint.x,-RDialog::m_pView->m_scrollpoint.y);
		RDialog::m_pView->ScreenXY(pt2,px2,py2,-RDialog::m_pView->m_scrollpoint.x,-RDialog::m_pView->m_scrollpoint.y);
	InvalidateLine(CPoint(px1,py1),CPoint(px2,py2));
	int f = RDialog::m_pView->DrawIconTest(pt1, thiswp, false,true);
	if (f)
		InvalidateIcon(px1,py1,IconsUI(f));
}

#ifndef	NDEBUG

DebugLineStats	debugboxmem
={{0x00,0x20,0x40,0x60,0x80,0xA0,0xC0,0xE0},0,0};
#endif

bool	ResetKnownPosition(info_airgrpPtr p,UniqueID i)
{

	int squadline;
	if (p->package->GetACSquadEntry(i,squadline))
	{
		if (p->package->squadlist[squadline].squaddetected)
		{
			p->knownposition=p->World;
			if (p->attitude.complex)
				p->knownhdg=Angles(p->attitude[1].Evaluate());
			else
				p->knownhdg=ANGLES_180Deg;
			p->knowntime=p->lasttime=MMC.currtime;
			return true;
		}
		else
		{
			int deltatime=MMC.currtime-p->lasttime;
			p->lasttime=MMC.currtime;
			int	ptype=p->type.Evaluate();
			ptype=p->package->squadlist[squadline].Squadron().AcType();
			PlaneInit* pi=Plane_Type_Translate[ptype];
			WheeledType* wi=(WheeledType*)pi;
			int distance=float(deltatime)*wi->cruisevel/VEL_1CMS;
			Float sin,cos;
			ANGLES hdg=p->knownhdg;
			if (p->package->squadlist[squadline].status>=Profile::PS_OUTGOING)
				if (p->package->attackmethod>Profile::AM_LWPACKS)
				{
					if (hdg<<ANGLES_30Deg || hdg>>ANGLES_240Deg)
						hdg=ANGLES_135Deg;
				}
				else
					if (hdg>>ANGLES_60Deg && hdg<<ANGLES_210Deg)
						hdg=ANGLES_315Deg;

			Math_Lib.high_sin_cos(hdg,sin,cos);
			p->knownposition.X+=sin*distance;
			p->knownposition.Z+=cos*distance;
			return false;
		}
	}
	return false;
}

int doing_item=0;
void CMapDlg::InvalidateMobiles(bool isnewposition,bool clocking)
{
	Todays_Packages.SetVisibilityFlags();
	for (int u=GermMobileBAND;u<PowerStationBAND;u++)
	{	doing_item=u;
		info_itemSPtr p=Persons2::ConvertPtrUID(UniqueID(u));
		if (p)
		{
			InvalidateIcon(p);
			doing_item+=0x40000;
			if (isnewposition)
				RefreshTargettingWaypoints(UniqueID(u));
			if (u==m_hintid)
			{
				int	px,py;
				CDC* pDC=GetDC();
				RDialog::m_pView->ScreenXY(p,px,py,-RDialog::m_pView->m_scrollpoint.x,-RDialog::m_pView->m_scrollpoint.y);
				doing_item+=0x80000;
				InvalidateIconText(pDC,px,py,UniqueID(m_hintid));
				doing_item=0;

			}
		}
	}
	info_airgrpPtr p;
	if (isnewposition==false)
		for (int i=SagBAND,j=0;i<SagBANDEND;i++,j++)
		{	doing_item=i;
			p=Persons2::ConvertPtrUID(UniqueID(i));
		 	IconsUI icon =IconsUI( RDialog::m_pView->DrawIconTest( NULL, UniqueID(i), false,true));
			if (p)
			{
				p->knownicon=icon;
			}

		}
	else
	{
		for (int i=SagBAND,j=0;i<SagBANDEND;i++,j++)
		{
			p=Persons2::ConvertPtrUID(UniqueID(i));
			if (p)
			{
		 		IconsUI icon =IconsUI( RDialog::m_pView->DrawIconTest( NULL, UniqueID(i), false,true));
				if (p && icon)
					p->knownicon=icon;
				else
					if (!p->knownicon)
					{
						ResetKnownPosition(p,UniqueID(i));
					}
			}
		}
		InvalidateAnotherItem();
	}

}
bool	CMapDlg::InvalidateAnotherItem()
{
	static int LastItemUID=SagBAND;
	for (int i=LastItemUID,jj=SagBAND;jj<SagBANDEND;i=((i<SagBANDEND-1)?(i+1):(SagBAND)),jj++)
	{
		info_airgrpPtr	p=Persons2::ConvertPtrUID(UniqueID(i));
		if (p)
		{
			int squad=p->type.Evaluate();
			do{
				if (p && p->knownicon)
				{
					int px,py;
					RDialog::m_pView->ScreenXY(p,px,py);
					InvalidateIcon(px,py,p->knownicon);
					InvalidateIconExtra(px,py,p,p->knownicon);
					if (i==m_hintid)
					{
						CDC* pDC=GetDC();
						InvalidateIconText(pDC,px,py,UniqueID(m_hintid));
					}
					ResetKnownPosition(p,UniqueID(i));
					RDialog::m_pView->ScreenXY(p,px,py);
					InvalidateIcon(px,py,p->knownicon);
					InvalidateIconExtra(px,py,p,p->knownicon);
					if (i==m_hintid)
					{
						CDC* pDC=GetDC();
						InvalidateIconText(pDC,px,py,UniqueID(m_hintid));
					}
					RefreshTargettingWaypoints(UniqueID(i));
					p->knownicon=ICON_NO_ICON;
				}
				i++;
				p=Persons2::ConvertPtrUID(UniqueID(i));
			}while (p &&  squad==p->type.Evaluate());
			LastItemUID=i;
			return true;
		}
	}
	return false;
}

int refresh_wp=0,refresh_wp_uid=0,substep=0;
void	CMapDlg::RefreshTargettingWaypoints(UniqueID trg)
{
	if (refresh_wp)	INT3;
	refresh_wp=1;
	for (int p=0;p<Profile::MAX_PACKS;p++)
		if (Todays_Packages[p].packagestatus<Profile::PS_ACTIVE_MAX)
			for (int t=0;t<Profile::MAX_TARGETS;t++)
				if (Todays_Packages[p].packagetarget[t]==trg)
				{
					refresh_wp=p*0x100+t+0x10000;
					UniqueID wpt0,wpt1,wpdummy,w;
					Todays_Packages[p].GetKeyMainWPs(wpdummy,wpdummy,wpt0,wpt1,wpdummy,wpdummy);
					
					w=wpt0;
					info_waypointPtr wp=Persons2::ConvertPtrUID(w);
					wpdummy=w;
					w=wp->NextWP(-1,t);
					Persons2::SetLoc(SGR_Pack_Target+t,Todays_Packages[p].packagetarget[t]);
					UniqueID redraw0=UID_NULL,redraw1=UID_NULL,redraw2=UID_NULL;
					substep=0x10000;
 					while (w!=wpt1)
					{
						if (substep++>0x10080) INT3;
						wp=Persons2::ConvertPtrUID(w);
						if ( wp->target==trg || wp->target.UsesGlobRef()==(SGR_Pack_Target+t) )
						{
							redraw0=wpdummy;
							redraw1=w;
							redraw2=wp->NextWP(-1,t);
							break;
							
						}
						else
						{
							wpdummy=w;
							w=wp->NextWP(-1,t);
						}

					}
					if (redraw1)
					{	substep=0x2000;
						refresh_wp_uid=redraw1;
						InvalidateLine(redraw0,redraw1);
						substep++;
						InvalidateLine(redraw2,redraw1);
						substep++;
						InvalidateIcon(wp);
						substep++;
						wp->position.EvalW(wp->World);
						substep++;
						wp->World+=Persons2::ConvertPtrUID(trg)->World;
						substep++;
						InvalidateLine(redraw0,redraw1);
						substep++;
						InvalidateLine(redraw2,redraw1);
						substep++;
						InvalidateIcon(wp);
					}
					substep=0x3000;					
					if (t==0)
					{
						w=wpt0;
						redraw1=UID_NULL;
						while (w!=wpt1)
						{	if (substep++>0x3080) INT3;
							wp=Persons2::ConvertPtrUID(w);
							if ( wp->uid.Evaluate()==-SGR_WPP_Target)
							{
								redraw0=wpdummy;
								redraw1=w;
								redraw2=wp->NextWP(-1,-2);
								break;
							}
							else
							{
								wpdummy=w;
								w=wp->NextWP(-1,-2);
							}
						}
						if (redraw1)
						{	substep=0x4000;
							refresh_wp_uid=redraw1+0x10000;
	 						InvalidateLine(redraw0,redraw1);
						substep++;
							InvalidateLine(redraw2,redraw1);
						substep++;
							InvalidateIcon(wp);
						substep++;
							wp->position.EvalW(wp->World);
						substep++;
							InvalidateLine(redraw0,redraw1);
						substep++;
							InvalidateLine(redraw2,redraw1);
						substep++;
							InvalidateIcon(wp);
						substep++;
						}
					}

				}
	refresh_wp=0;
}

void CMapDlg::InvalidateLine(CPoint point1,CPoint point2)
{

	const int RECTSIZE=50;
	CRect clientrect;
	CRect rect;
	CRect intersectrect;
	GetClientRect(clientrect);
	double dx=point2.x-point1.x;
	double dy=point2.y-point1.y;
	int steps;
	if (abs(dx)>abs(dy))
	{
		steps=abs(dx/RECTSIZE)+1;
		if (steps>1)
		{
			dy=dy/steps;
			dx=dx/steps;
		}
	}
	else
	{
		steps=abs(dy/RECTSIZE)+1;
		if (steps>1)
		{
			dy=dy/steps;
			dx=dx/steps;
		}
	}
	int radius=2;
	double x1,y1,x2,y2;
	if (dx>0)
	{
		x1=point1.x-dx/2-radius;
		x2=point1.x+dx/2+radius;
	}
	else
	{
		x2=point1.x-dx/2+radius;
		x1=point1.x+dx/2-radius;
	}
	if (dy>0)
	{
		y1=point1.y-dy/2-radius;
		y2=point1.y+dy/2+radius;
	}
	else
	{
		y2=point1.y-dy/2+radius;
		y1=point1.y+dy/2-radius;
	}
	for (int i=0;i<=steps;i++)
	{
		CRect rect(x1,y1,x2,y2);
		if (intersectrect.IntersectRect(clientrect,rect))
		{
			InvalidateRect(rect);
#ifndef NDEBUG
			debugboxmem.Set(rect);
#endif
		}
		x1+=dx;
		x2+=dx;
		y1+=dy;
		y2+=dy;
	}
#ifndef NDEBUG
	debugboxmem.lastline++;
#endif
}

extern	int	Icon_Select_Add;
#if defined(BOB_LINUX)
extern "C" void bob_offer_map_tick(void);
extern "C" void bob_takeover_map_tick(void);
int g_bobMapDriving = 0;
#endif
void CMapDlg::OnTimer(UINT nIDEvent) 
{
	bool wallcall=false;
#if defined(BOB_LINUX)
	{	static int mt_wall=-1; if (mt_wall<0) { const char* e=getenv("BOB_MAPTICK_WALL"); mt_wall=(e && *e && *e!='0')?1:0; }
		wallcall = getenv("BOB_MAP_TIMER") && !g_bobMapDriving && !mt_wall; }
	if (!wallcall && m_view->m_currentpage==0) { bob_offer_map_tick(); bob_takeover_map_tick(); }
#endif
#ifndef	BOB_DEMO_VER

#if BOB_LINUX
	if (getenv("BOB_TRACE_CLOCK")) {
		static int lp=-1, lm=-1, li=-1, lt=-1;
		int cp = (int)m_view->m_currentpage;
		int mb = (int)RDialog::messageboxopen;
		int ci = Master_3d.currinst ? 1 : 0;
		int at = (MMC.currtime==MORNINGPERIODSTART) ? 1 : 0;
		if (cp!=lp || mb!=lm || ci!=li || at!=lt) {
			lp=cp; lm=mb; li=ci; lt=at;
			fprintf(stderr,"[maptimer] currentpage=%d messageboxopen=%d currinst=%d "
			               "currtime=%d MORNINGPERIODSTART=%d accumulator=%d rate=%d -> %s\n",
			        cp, mb, ci, (int)MMC.currtime, (int)MORNINGPERIODSTART,
			        (int)MMC.accumulator, (int)MMC.curraccelrate,
			        cp!=0 ? "BLOCKED: a full-screen page is up"
			          : (mb ? "BLOCKED: a message box is open"
			              : (ci ? "BLOCKED: a 3D instance exists (Master_3d.currinst)"
			                    : (at ? "day-start branch" : "running branch"))));
			fflush(stderr);
		}
	}
#endif
	if (m_view->m_currentpage==0 && !wallcall)
	{
		if (RDialog::messageboxopen==false && !Master_3d.currinst)
			if (MMC.currtime==MORNINGPERIODSTART)
			{
				if (MMC.accumulator++)
				{
					MMC.accumulator=0;
					MMC.currtime+=SECSPERSAGFRAME;
					Node_Data.StartOfDay();

				}
			}
			else
			{
				if (MMC.curracceltype==MMC.ACCEL_DIALOGSPEED && MMC.curraccelrate<=3)
					if (!Campaign::AnyDialogsOpen())
						MMC.accumulator=0;
					else
					{
						CMainFrame* main=(CMainFrame*)AfxGetMainWnd();
	 					main->m_titlebar.Redraw();
					}


				MMC.accumulator+=MMC.curraccelrate;
				if (MMC.accumulator>=0)
				{  
					InvalidateMobiles(false,false);
					int	oldcolour=MMC.TimeColour();
					int nextperiod=Node_Data.PerformMoveCycle();
					Node_Data.PerformNextPeriod(nextperiod);
					InvalidateMobiles(true,oldcolour!=MMC.TimeColour());

					Campaign::GlobalRefreshData();

					CMainFrame* main=(CMainFrame*)AfxGetMainWnd();
					main->m_titlebar.Redraw();
					main->m_reportbar.Refresh();
					if (main->m_titlebar.LoggedChild(main->m_titlebar.CLOCK))
						main->m_titlebar.LoggedChild(main->m_titlebar.CLOCK)->fchild->RefreshData(-2);
			
				}

				if (_Radio.MessageFinished())
					Node_Data.intel.SayNextMessage();
			}
#if defined(BOB_LINUX)
		static unsigned amb_lcg = 12345u; amb_lcg = amb_lcg*1664525u + 1013904223u;
		if ((amb_lcg>>16) > 45000u)
#else
		if (Math_Lib.rnd() > 45000)
#endif
			_Miles.UIPlayAmbient(SFX_OfficeAmbience);

		_Miles.UIProcessAmbience();
	}
	if (nIDEvent==maptimer && _DPlay.PlayerCreated)
	{
		if (DPlay::H2H_Player[_DPlay.mySlot].status==DPlay::CPS_MAP)
		{

			_DPlay.UIUpdateMainSheet();
		}
	}
#endif
	CDialog::OnTimer(nIDEvent);
}

void	NodeData::PerformNextPeriod(int periodnum)
{
	switch (periodnum)
	{
	case 0:			break;
	case 1:
	case 2:	FourHourPeriod(false);	break;
	case 3:	EndOfDay();				break;
	}
}

int	NodeData::PerformMoveCycle()
{	
	int	periodrv=0;
	static volatile bool	insidemove=false;
	if (!insidemove)
	{
		insidemove=true;
		while(MMC.accumulator>=0)
		{
			if (Save_Data.minsbetweensavegame)
				if (Save_Data.savegamesecscounter)
					Save_Data.savegamesecscounter--;
				else
				{
					CFiling::SaveTimedGame();
					Save_Data.savegamesecscounter=Save_Data.minsbetweensavegame*3;
				}
			MMC.currtime+=SECSPERSAGFRAME;
			MMC.accumulator-=SECSPERSAGFRAME;
			if (MMC.accumulator>MMC.curraccelrate)
				MMC.accumulator=MMC.curraccelrate;
#if defined(BOB_LINUX)
			{ static int td=-1; if (td<0) td=getenv("BOB_TRACE_DET")?1:0; if (td) { fprintf(stderr,"[cyc] t=%d acc=%d rate=%d\n",(int)MMC.currtime,(int)MMC.accumulator,(int)MMC.curraccelrate);
				static unsigned lh=0; unsigned h=0; for (int pp=0;pp<Profile::MAX_PACKS;pp++) for (int ss=0,ms=Todays_Packages[pp].squadlist;ss<ms;ss++) h=h*31u+(unsigned)Todays_Packages[pp][ss].takeofftime*7u+(unsigned)Todays_Packages[pp][ss].status+(unsigned)Todays_Packages[pp][ss].squadnum*13u;
				if (h!=lh) { lh=h; fprintf(stderr,"[tkh] t=%d h=%u\n",(int)MMC.currtime,h); for (int pp=0;pp<Profile::MAX_PACKS;pp++) for (int ss=0,ms=Todays_Packages[pp].squadlist;ss<ms;ss++) fprintf(stderr,"[tk] p=%d s=%d sq=%d tk=%d st=%d method=%d\n",pp,ss,(int)Todays_Packages[pp][ss].squadnum,(int)Todays_Packages[pp][ss].takeofftime,(int)Todays_Packages[pp][ss].status,(int)Todays_Packages[pp].attackmethod); } } }
#endif
			Profile::MoveSAGs();
			if (Todays_Packages.localplayer==NAT_RAF)
			{
				int &enemycounter=Todays_Packages.nextraidnum;
				if (Todays_Packages.nextraidnum==0 || MMC.currtime/SECSPERHR>(MMC.currtime-SECSPERSAGFRAME)/SECSPERHR )
					if (MMC.currtime<HR16)
						enemycounter=100*((MMC.currtime/SECSPERHR)%10);	
					else
						enemycounter=100*((MMC.currtime/SECSPERHR)%10)+50;	
			}
			if (MMC.currtime>MMC.dusktime)
				periodrv=3;
			else
			{
				Node_Data.GenerateProductionRates();
				Node_Data.DeliverProductionRates(SECSPERSAGFRAME);
				Node_Data.UpdateReadiness(SECSPERSAGFRAME);
				if (	(MMC.currtime>MIDDAYPERIODSTART && MMC.currtime-SECSPERSAGFRAME<=MIDDAYPERIODSTART)	)
					periodrv=1;
				else
				if (	(MMC.currtime>AFTERNOONPERIODSTART && MMC.currtime-SECSPERSAGFRAME<=AFTERNOONPERIODSTART)	)
					periodrv=2;
			}
#if defined(BOB_LINUX)
			if (periodrv)
				break;
#endif
		}
		insidemove=false;
	}
	return	periodrv;
}

BOOL CMapDlg::OnInitDialog() 
{
	CDialog::OnInitDialog();
	
 	maptimer=SetTimer(DPlay::TIMER_MAP,1000,NULL);
	
	return TRUE;
}

void CMapDlg::OnDestroy() 
{
	CDialog::OnDestroy();
	
	KillTimer(maptimer);
	
}

LRESULT CMapDlg::DefWindowProc(UINT message, WPARAM wParam, LPARAM lParam) 
{
	
	int rv= CDialog::DefWindowProc(message, wParam, lParam);
	switch (message)
	{
	case	WM_NCCREATE:			case	WM_PARENTNOTIFY:
	case	WM_NCCALCSIZE:			case	0x04c8:
	case	WM_CREATE:				case	WM_NCPAINT:
	case	WM_SIZE:				case	WM_SETCURSOR:
	case	WM_MOVE:				case	WM_SETFONT:
	case	WM_INITDIALOG:			case	WM_DISPLAYCHANGE:
	case	WM_CTLCOLORSTATIC:		case	WM_IDLEUPDATECMDUI:
	case	WM_GETFONT:				case		WM_GETDLGCODE:
	case	WM_WINDOWPOSCHANGING:	case		WM_SETFOCUS:
	case	WM_SHOWWINDOW:			case		WM_USER:
	case	WM_PAINT:				case		0x0364:
	case	WM_WINDOWPOSCHANGED:	case		WM_KILLFOCUS:
	case	 WM_NCHITTEST:			case		WM_TIMER:



		return rv;
	}
	return rv;
}

#if BOB_LINUX
extern "C" int bob_map_select(int cx, int cy)
{
	int uid = RDialog::m_pView->m_mapdlg.FindMapItem(CPoint(cx, cy));
	if (!uid) { return 0; }
	if (uid >= SagBAND && uid < SagBANDEND) {
		int packnum, sqline;
		if (Todays_Packages.GetACSquadEntry((UniqueID)uid, packnum, sqline)) {
			RDialog::m_pView->SetHiLightInfo(packnum, sqline, UID_Null);
			if (getenv("BOB_TRACE_MAP")) fprintf(stderr,"[mapsel] squadron uid=%d -> pack=%d sq=%d (route hilit)\n", uid, packnum, sqline);
		}
	} else if (uid >= WayPointBAND && uid < WayPointBANDEND) {
		int pack, squad, target;
		if (Profile::GetPackageFromWP((UniqueID)uid, pack, squad, target)) {
			if (squad < 0) squad = 0;
			RDialog::m_pView->SetHiLightInfo(pack, squad, (UniqueID)uid);
			if (getenv("BOB_TRACE_MAP")) fprintf(stderr,"[mapsel] waypoint uid=%d -> pack=%d sq=%d (route hilit)\n", uid, pack, squad);
		}
	} else if (getenv("BOB_TRACE_MAP")) {
		fprintf(stderr,"[mapsel] uid=%d (airfield/target -- no route hilite)\n", uid);
	}
	return uid;
}
extern "C" int bob_map_sag_point(int wantlw, int sw, int sh, int* x, int* y)
{
	if (!RDialog::m_pView) return 0;
	CMapDlg& m = RDialog::m_pView->m_mapdlg;
	if (wantlw >= 2) {
		const int b0 = wantlw == 2 ? (int)RAF_FighterAFBAND : (int)CityBAND, b1 = wantlw == 2 ? (int)RAF_BomberAFBAND : (int)BarrageBalloonBAND;
		for (int i = b0; i < b1; i++) {
			ItemBasePtr p = Persons2::ConvertPtrUID(UniqueID(i));
			if (!p || !RDialog::m_pView->DrawIconTest(p, UniqueID(i), false, false)) continue;
			int sx, sy;
			RDialog::m_pView->ScreenXY(p, sx, sy);
			if (sx < 40 || sy < 40 || sx > sw - 40 || sy > sh - 170) continue;
			if (m.FindMapItem(CPoint(sx, sy)) != i) continue;
			*x = sx; *y = sy;
			fprintf(stderr, "[maptest] %s uid=%d at (%d,%d)\n", wantlw == 2 ? "airfield" : "place", i, sx, sy); fflush(stderr);
			return i;
		}
		return 0;
	}
	for (int pass = 0; pass < 2; pass++)
	for (int i = SagBAND; i < SagBANDEND; i++) {
		info_airgrpPtr p = Persons2::ConvertPtrUID(UniqueID(i));
		if (!p) continue;
		int pack, sq;
		if (!Todays_Packages.GetACSquadEntry((UniqueID)i, pack, sq)) continue;
		if ((Todays_Packages[pack].attackmethod >= Profile::AM_LWPACKS) != (wantlw != 0)) continue;
		if (pass == 0 && (Todays_Packages[pack][sq].status <= Profile::PS_ACTIVE_MIN || Todays_Packages[pack][sq].status >= Profile::PS_ACTIVE_MAX
		                  || Todays_Packages[pack].packagestatus > Profile::PS_LANDING)) continue;
		if (!RDialog::m_pView->DrawIconTest(p, UniqueID(i), false, false)) continue;
		int sx, sy;
		RDialog::m_pView->ScreenXY(p, sx, sy);
		if (sx < 40 || sy < 40 || sx > sw - 40 || sy > sh - 170) continue;
		int hit = m.FindMapItem(CPoint(sx, sy));
		if (hit < SagBAND || hit >= SagBANDEND) continue;
		*x = sx; *y = sy;
		fprintf(stderr, "[maptest] %s marker uid=%d (pack %d sq %d) at (%d,%d); FindMapItem there -> %d\n", wantlw ? "Luftwaffe" : "RAF", i, pack, sq, sx, sy, hit);
		fflush(stderr);
		return hit;
	}
	return 0;
}
#endif

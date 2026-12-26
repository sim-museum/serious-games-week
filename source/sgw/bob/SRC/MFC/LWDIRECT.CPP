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
#include "LWDIRECT.H"
#include "MYTIME.H"
#include "MYMATH.H"
#if defined(BOB_LINUX)
#include "bob_screens.h"
extern "C" void bob_scr_pilot_directives(int lw);
static LWDirectives* g_bobLwDir = NULL;
#endif
static const Float truncingfix=0.000001;
#ifdef _DEBUG
#ifndef THIS_FILE_DEFINED
#undef THIS_FILE
static char THIS_FILE[] = __FILE__;
#endif
#endif

BITABLE(Profile::BetterRule);
ADDORABLE(Profile::BetterRule);

RDialog*	LWDirectives::Make(LWDirectivesResults* dirres)
{


	
	return
		MakeTopDialog(::Place(POSN_CENTRE,POSN_CENTRE),
			DialBox(FIL_D_LWDIRECTIVES,new LWDirectives(dirres))
			);
}

LWDirectives::LWDirectives(LWDirectivesResults* dirres, CWnd* pParent )
	: RowanDialog(LWDirectives::IDD, pParent)
{
	dr = dirres; 
	if (dr == NULL)
	{
		dr = new LWDirectivesResults;
		dr->tempdir = MMC.directives.lw.current; 
	}
	ininitdialog=false;

}
LWDirectives::~LWDirectives()
{
#if defined(BOB_LINUX)
	if (g_bobLwDir == this) g_bobLwDir = NULL;
#endif
	if (dr)
		delete dr;
}

void LWDirectives::DoDataExchange(CDataExchange* pDX)
{
	CDialog::DoDataExchange(pDX);
	DDX_Control(pDX,IDC_RCOMBO_TIMING,m_IDC_RCOMBO_TIMING);
	DDX_Control(pDX,IDC_RSPINBUT_MORN,m_IDC_RSPINBUT_MORN);
	DDX_Control(pDX,IDC_RSPINBUT_MID,m_IDC_RSPINBUT_MID);
	DDX_Control(pDX, IDC_RSPINBUT_JU870, m_IDC_RSPINBUT_JU870);
	DDX_Control(pDX, IDC_RSPINBUT_JU871, m_IDC_RSPINBUT_JU871);
	DDX_Control(pDX, IDC_RSPINBUT_JU872, m_IDC_RSPINBUT_JU872);
	DDX_Control(pDX, IDC_RSPINBUT_JU873, m_IDC_RSPINBUT_JU873);
	DDX_Control(pDX, IDC_RSPINBUT_JU874, m_IDC_RSPINBUT_JU874);
	DDX_Control(pDX, IDC_RSPINBUT_JU875, m_IDC_RSPINBUT_JU875);
	DDX_Control(pDX, IDC_RSPINBUT_JU876, m_IDC_RSPINBUT_JU876);
	DDX_Control(pDX, IDC_RSPINBUT_JU877, m_IDC_RSPINBUT_JU877);
	DDX_Control(pDX, IDC_RSPINBUT_JU878, m_IDC_RSPINBUT_JU878);
	DDX_Control(pDX, IDC_RSPINBUT_JU88_0, m_IDC_RSPINBUT_JU88_0);
	DDX_Control(pDX, IDC_RSPINBUT_JU88_1, m_IDC_RSPINBUT_JU88_1);
	DDX_Control(pDX, IDC_RSPINBUT_JU88_2, m_IDC_RSPINBUT_JU88_2);
	DDX_Control(pDX, IDC_RSPINBUT_JU88_3, m_IDC_RSPINBUT_JU88_3);
	DDX_Control(pDX, IDC_RSPINBUT_JU88_4, m_IDC_RSPINBUT_JU88_4);
	DDX_Control(pDX, IDC_RSPINBUT_JU88_5, m_IDC_RSPINBUT_JU88_5);
	DDX_Control(pDX, IDC_RSPINBUT_JU88_6, m_IDC_RSPINBUT_JU88_6);
	DDX_Control(pDX, IDC_RSPINBUT_JU88_7, m_IDC_RSPINBUT_JU88_7);
	DDX_Control(pDX, IDC_RSPINBUT_JU88_8, m_IDC_RSPINBUT_JU88_8);
	DDX_Control(pDX, IDC_RSPINBUT_HE1110, m_IDC_RSPINBUT_HE1110);
	DDX_Control(pDX, IDC_RSPINBUT_HE1111, m_IDC_RSPINBUT_HE1111);
	DDX_Control(pDX, IDC_RSPINBUT_HE1112, m_IDC_RSPINBUT_HE1112);
	DDX_Control(pDX, IDC_RSPINBUT_HE1113, m_IDC_RSPINBUT_HE1113);
	DDX_Control(pDX, IDC_RSPINBUT_HE1114, m_IDC_RSPINBUT_HE1114);
	DDX_Control(pDX, IDC_RSPINBUT_HE1115, m_IDC_RSPINBUT_HE1115);
	DDX_Control(pDX, IDC_RSPINBUT_HE1116, m_IDC_RSPINBUT_HE1116);
	DDX_Control(pDX, IDC_RSPINBUT_HE1117, m_IDC_RSPINBUT_HE1117);
	DDX_Control(pDX, IDC_RSPINBUT_HE1118, m_IDC_RSPINBUT_HE1118);
	DDX_Control(pDX, IDC_RSPINBUT_DO17_0, m_IDC_RSPINBUT_DO17_0);
	DDX_Control(pDX, IDC_RSPINBUT_DO17_1, m_IDC_RSPINBUT_DO17_1);
	DDX_Control(pDX, IDC_RSPINBUT_DO17_2, m_IDC_RSPINBUT_DO17_2);
	DDX_Control(pDX, IDC_RSPINBUT_DO17_3, m_IDC_RSPINBUT_DO17_3);
	DDX_Control(pDX, IDC_RSPINBUT_DO17_4, m_IDC_RSPINBUT_DO17_4);
	DDX_Control(pDX, IDC_RSPINBUT_DO17_5, m_IDC_RSPINBUT_DO17_5);
	DDX_Control(pDX, IDC_RSPINBUT_DO17_6, m_IDC_RSPINBUT_DO17_6);
	DDX_Control(pDX, IDC_RSPINBUT_DO17_7, m_IDC_RSPINBUT_DO17_7);
	DDX_Control(pDX, IDC_RSPINBUT_DO17_8, m_IDC_RSPINBUT_DO17_8);
	DDX_Control(pDX, IDC_RSPINBUT_ME109_0, m_IDC_RSPINBUT_ME109_0);
	DDX_Control(pDX, IDC_RSPINBUT_ME109_1, m_IDC_RSPINBUT_ME109_1);
	DDX_Control(pDX, IDC_RSPINBUT_ME109_2, m_IDC_RSPINBUT_ME109_2);
	DDX_Control(pDX, IDC_RSPINBUT_ME109_3, m_IDC_RSPINBUT_ME109_3);
	DDX_Control(pDX, IDC_RSPINBUT_ME109_4, m_IDC_RSPINBUT_ME109_4);
	DDX_Control(pDX, IDC_RSPINBUT_ME109_5, m_IDC_RSPINBUT_ME109_5);
	DDX_Control(pDX, IDC_RSPINBUT_ME109_6, m_IDC_RSPINBUT_ME109_6);
	DDX_Control(pDX, IDC_RSPINBUT_ME109_7, m_IDC_RSPINBUT_ME109_7);
	DDX_Control(pDX, IDC_RSPINBUT_ME109_8, m_IDC_RSPINBUT_ME109_8);
	DDX_Control(pDX, IDC_RSPINBUT_ME1100, m_IDC_RSPINBUT_ME1100);
	DDX_Control(pDX, IDC_RSPINBUT_ME1101, m_IDC_RSPINBUT_ME1101);
	DDX_Control(pDX, IDC_RSPINBUT_ME1102, m_IDC_RSPINBUT_ME1102);
	DDX_Control(pDX, IDC_RSPINBUT_ME1103, m_IDC_RSPINBUT_ME1103);
	DDX_Control(pDX, IDC_RSPINBUT_ME1104, m_IDC_RSPINBUT_ME1104);
	DDX_Control(pDX, IDC_RSPINBUT_ME1105, m_IDC_RSPINBUT_ME1105);
	DDX_Control(pDX, IDC_RSPINBUT_ME1106, m_IDC_RSPINBUT_ME1106);
	DDX_Control(pDX, IDC_RSPINBUT_ME1107, m_IDC_RSPINBUT_ME1107);
	DDX_Control(pDX, IDC_RSPINBUT_ME1108, m_IDC_RSPINBUT_ME1108);
	DDX_Control(pDX, IDC_RSPINBUT_FREE_0, m_IDC_RSPINBUT_FREE_0);
	DDX_Control(pDX, IDC_RSPINBUT_FREE_1, m_IDC_RSPINBUT_FREE_1);
	DDX_Control(pDX, IDC_RSPINBUT_FREE_2, m_IDC_RSPINBUT_FREE_2);
	DDX_Control(pDX, IDC_RSPINBUT_FREE_3, m_IDC_RSPINBUT_FREE_3);
	DDX_Control(pDX, IDC_RSPINBUT_FREE_4, m_IDC_RSPINBUT_FREE_4);
	DDX_Control(pDX, IDC_RSPINBUT_FREE_5, m_IDC_RSPINBUT_FREE_5);
	DDX_Control(pDX, IDC_RSPINBUT_FREE_6, m_IDC_RSPINBUT_FREE_6);
	DDX_Control(pDX, IDC_RSPINBUT_FREE_7, m_IDC_RSPINBUT_FREE_7);
	DDX_Control(pDX, IDC_RSPINBUT_FREE_8, m_IDC_RSPINBUT_FREE_8);
	DDX_Control(pDX, IDC_RSPINBUT_TIED_0, m_IDC_RSPINBUT_TIED_0);
	DDX_Control(pDX, IDC_RSPINBUT_TIED_1, m_IDC_RSPINBUT_TIED_1);
	DDX_Control(pDX, IDC_RSPINBUT_TIED_2, m_IDC_RSPINBUT_TIED_2);
	DDX_Control(pDX, IDC_RSPINBUT_TIED_3, m_IDC_RSPINBUT_TIED_3);
	DDX_Control(pDX, IDC_RSPINBUT_TIED_4, m_IDC_RSPINBUT_TIED_4);
	DDX_Control(pDX, IDC_RSPINBUT_TIED_5, m_IDC_RSPINBUT_TIED_5);
	DDX_Control(pDX, IDC_RSPINBUT_TIED_6, m_IDC_RSPINBUT_TIED_6);
	DDX_Control(pDX, IDC_RSPINBUT_TIED_7, m_IDC_RSPINBUT_TIED_7);
	DDX_Control(pDX, IDC_RSPINBUT_TIED_8, m_IDC_RSPINBUT_TIED_8);
	DDX_Control(pDX, IDC_RSPINBUT_SIZE_0, m_IDC_RSPINBUT_SIZE_0);
	DDX_Control(pDX, IDC_RSPINBUT_SIZE_1, m_IDC_RSPINBUT_SIZE_1);
	DDX_Control(pDX, IDC_RSPINBUT_SIZE_2, m_IDC_RSPINBUT_SIZE_2);
	DDX_Control(pDX, IDC_RSPINBUT_SIZE_3, m_IDC_RSPINBUT_SIZE_3);
	DDX_Control(pDX, IDC_RSPINBUT_SIZE_4, m_IDC_RSPINBUT_SIZE_4);
	DDX_Control(pDX, IDC_RSPINBUT_SIZE_5, m_IDC_RSPINBUT_SIZE_5);
	DDX_Control(pDX, IDC_RSPINBUT_SIZE_6, m_IDC_RSPINBUT_SIZE_6);
	DDX_Control(pDX, IDC_RSPINBUT_SIZE_7, m_IDC_RSPINBUT_SIZE_7);
	DDX_Control(pDX, IDC_RSPINBUT_SIZE_8, m_IDC_RSPINBUT_SIZE_8);
	DDX_Control(pDX, IDC_RSTATIC_MISSIONS_0, m_IDC_RSTATIC_MISSIONS_0);
	DDX_Control(pDX, IDC_RSTATIC_MISSIONS_1, m_IDC_RSTATIC_MISSIONS_1);
	DDX_Control(pDX, IDC_RSTATIC_MISSIONS_2, m_IDC_RSTATIC_MISSIONS_2);
	DDX_Control(pDX, IDC_RSTATIC_MISSIONS_3, m_IDC_RSTATIC_MISSIONS_3);
	DDX_Control(pDX, IDC_RSTATIC_MISSIONS_4, m_IDC_RSTATIC_MISSIONS_4);
	DDX_Control(pDX, IDC_RSTATIC_MISSIONS_5, m_IDC_RSTATIC_MISSIONS_5);
	DDX_Control(pDX, IDC_RSTATIC_MISSIONS_6, m_IDC_RSTATIC_MISSIONS_6);
	DDX_Control(pDX, IDC_RSTATIC_MISSIONS_7, m_IDC_RSTATIC_MISSIONS_7);
	DDX_Control(pDX, IDC_RSTATIC_MISSIONS_8, m_IDC_RSTATIC_MISSIONS_8);
	DDX_Control(pDX, IDC_BOMBER_AFTER, m_IDC_BOMBER_AFTER);
	DDX_Control(pDX, IDC_ALLOW2_0, m_IDC_ALLOW2_0);
	DDX_Control(pDX, IDC_ALLOW2_1, m_IDC_ALLOW2_1);
	DDX_Control(pDX, IDC_ALLOW2_2, m_IDC_ALLOW2_2);
	DDX_Control(pDX, IDC_ALLOW2_3, m_IDC_ALLOW2_3);
	DDX_Control(pDX, IDC_ALLOW2_4, m_IDC_ALLOW2_4);
	DDX_Control(pDX, IDC_ALLOW2_5, m_IDC_ALLOW2_5);
	DDX_Control(pDX, IDC_ALLOW2_6, m_IDC_ALLOW2_6);
	DDX_Control(pDX, IDC_ALLOW2_7, m_IDC_ALLOW2_7);
	DDX_Control(pDX, IDC_STRAF_0, m_IDC_STRAF_0);
	DDX_Control(pDX, IDC_STRAF_1, m_IDC_STRAF_1);
	DDX_Control(pDX, IDC_STRAF_2, m_IDC_STRAF_2);
	DDX_Control(pDX, IDC_STRAF_3, m_IDC_STRAF_3);
	DDX_Control(pDX, IDC_STRAF_4, m_IDC_STRAF_4);
	DDX_Control(pDX, IDC_STRAF_5, m_IDC_STRAF_5);
	DDX_Control(pDX, IDC_STRAF_6, m_IDC_STRAF_6);
	DDX_Control(pDX, IDC_STRAF_7, m_IDC_STRAF_7);
	DDX_Control(pDX, IDC_TICK_A0, m_IDC_TICK_A0);
	DDX_Control(pDX, IDC_TICK_A1, m_IDC_TICK_A1);
	DDX_Control(pDX, IDC_TICK_A2, m_IDC_TICK_A2);
	DDX_Control(pDX, IDC_TICK_A3, m_IDC_TICK_A3);
	DDX_Control(pDX, IDC_TICK_A4, m_IDC_TICK_A4);
	DDX_Control(pDX, IDC_TICK_A5, m_IDC_TICK_A5);
	DDX_Control(pDX, IDC_TICK_D0, m_IDC_TICK_D0);
	DDX_Control(pDX, IDC_TICK_D1, m_IDC_TICK_D1);
	DDX_Control(pDX, IDC_TICK_D2, m_IDC_TICK_D2);
	DDX_Control(pDX, IDC_TICK_D3, m_IDC_TICK_D3);
	DDX_Control(pDX, IDC_TICK_D4, m_IDC_TICK_D4);
	DDX_Control(pDX, IDC_TICK_D5, m_IDC_TICK_D5);
	DDX_Control(pDX, IDC_RSPINBUT_RECONN_MISSIONS, m_IDC_RSPINBUT_RECONN_MISSIONS);
	DDX_Control(pDX, IDC_RSPINBUT_RECONN_AIRCRAFT, m_IDC_RSPINBUT_RECONN_AIRCRAFT);
	DDX_Control(pDX, IDC_RECONN_AMONLY, m_IDC_RECONN_AMONLY);
	DDX_Control(pDX, IDC_RECONN_ESCORT, m_IDC_RECONN_ESCORT);
	DDX_Control(pDX, IDC_RSTATIC_RECONN_MISSIONS, m_IDC_RSTATIC_RECONN_MISSIONS);
	DDX_Control(pDX, IDC_ESCORT_PROPORTION, m_IDC_ESCORT_PROPORTION);
	DDX_Control(pDX, IDC_JU87_PERIOD, m_IDC_JU87_PERIOD);
}


BEGIN_MESSAGE_MAP(LWDirectives, CDialog)
END_MESSAGE_MAP()

BEGIN_EVENTSINK_MAP(LWDirectives, CDialog)
	ON_EVENT(LWDirectives, IDC_RSPINBUT_MORN, 1 , OnTextChangedMorn, VTS_BSTR VTS_I2)
	ON_EVENT(LWDirectives, IDC_RSPINBUT_MID, 1 , OnTextChangedMid, VTS_BSTR VTS_I2)
	ON_EVENT(LWDirectives, IDC_RCOMBO_TIMING, 1 , OnTextChangedRcomboTiming, VTS_BSTR VTS_I2)
	ON_EVENT(LWDirectives, IDC_RSPINBUT_RECONN_AIRCRAFT, 1 , OnTextChangedRspinbutReconnAircraft, VTS_BSTR VTS_I2)
	ON_EVENT(LWDirectives, IDC_RSPINBUT_RECONN_MISSIONS, 1 , OnTextChangedRspinbutReconnMissons, VTS_BSTR VTS_I2)
	ON_EVENT(LWDirectives, IDC_RECONN_AMONLY, 1 , OnClickedReconnAmonly, VTS_NONE)
	ON_EVENT(LWDirectives, IDC_RECONN_ESCORT, 1 , OnClickedReconnEscort, VTS_NONE)
	ON_EVENT(LWDirectives, IDC_RBUTTONREST, 1 , OnClickedRbuttonrest, VTS_NONE)
	ON_EVENT(LWDirectives, IDC_ESCORT_PROPORTION, 1 , OnTextChangedEscortProportion, VTS_BSTR VTS_I2)
	ON_EVENT(LWDirectives, IDC_JU87_PERIOD, 1 , OnTextChangedJu87Period, VTS_BSTR VTS_I2)
 	ON_EVENT_RANGE(LWDirectives, IDC_ALLOW2_0, IDC_ALLOW2_7,1 , OnTextChangedRspinbutAllow2, VTS_I4 VTS_BSTR VTS_I2 )
	ON_EVENT_RANGE(LWDirectives, IDC_STRAF_0, IDC_STRAF_7,1 , OnClickedStraf, VTS_I4 )
	ON_EVENT_RANGE(LWDirectives, IDC_RSPINBUT_DO17_0, IDC_RSPINBUT_DO17_8,1 , OnTextChangedRspinbutDo17, VTS_I4 VTS_BSTR VTS_I2)
	ON_EVENT_RANGE(LWDirectives, IDC_RSPINBUT_HE1110,IDC_RSPINBUT_HE1118, 1 , OnTextChangedRspinbutHe111, VTS_I4 VTS_BSTR VTS_I2)
	ON_EVENT_RANGE(LWDirectives, IDC_RSPINBUT_JU870,IDC_RSPINBUT_JU878, 1 , OnTextChangedRspinbutJu87, VTS_I4 VTS_BSTR VTS_I2)
	ON_EVENT_RANGE(LWDirectives, IDC_RSPINBUT_JU88_0,IDC_RSPINBUT_JU88_8, 1 , OnTextChangedRspinbutJu88, VTS_I4 VTS_BSTR VTS_I2)
	ON_EVENT_RANGE(LWDirectives, IDC_RSPINBUT_ME109_0,IDC_RSPINBUT_ME109_8, 1 , OnTextChangedRspinbutMe109, VTS_I4 VTS_BSTR VTS_I2)
	ON_EVENT_RANGE(LWDirectives, IDC_RSPINBUT_ME1100,IDC_RSPINBUT_ME1108, 1 , OnTextChangedRspinbutMe110, VTS_I4 VTS_BSTR VTS_I2)
	ON_EVENT_RANGE(LWDirectives, IDC_RSPINBUT_TIED_0,IDC_RSPINBUT_TIED_7, 1 , OnTextChangedRspinbutTied, VTS_I4 VTS_BSTR VTS_I2)
	ON_EVENT_RANGE(LWDirectives, IDC_RSPINBUT_FREE_0,IDC_RSPINBUT_FREE_7, 1 , OnTextChangedRspinbutFree, VTS_I4 VTS_BSTR VTS_I2)
	ON_EVENT_RANGE(LWDirectives, IDC_TICK_A0, IDC_TICK_A5,1 , OnClickedAttached, VTS_I4 )
	ON_EVENT_RANGE(LWDirectives, IDC_TICK_D0, IDC_TICK_D5,1 , OnClickedDetached, VTS_I4 )
	ON_EVENT_RANGE(LWDirectives, IDC_RSPINBUT_SIZE_0, IDC_RSPINBUT_SIZE_7,1 , OnTextChangedRspinbutSize, VTS_I4  VTS_BSTR VTS_I2)
END_EVENTSINK_MAP()

static float	escortusage[]={0.33,0.50,0.67,0.80};
BOOL LWDirectives::OnInitDialog() 
{
	CDialog::OnInitDialog();
	GETDLGITEM(IDC_JU87_PERIOD)	->AddString(RESSTRING(NO_AIRCRAFT));
	GETDLGITEM(IDC_JU87_PERIOD)	->AddString(RESSTRING(L_MORNING));
	GETDLGITEM(IDC_JU87_PERIOD)	->AddString(RESSTRING(NOON));
	GETDLGITEM(IDC_JU87_PERIOD)	->AddString(RESSTRING(AFTERNOONa));
	GETDLGITEM(IDC_JU87_PERIOD)	->AddString(RESSTRING(MAINTAINPERCENTAGE));
	GETDLGITEM(IDC_JU87_PERIOD)	->SetIndex(dr->tempdir.ju87usage);
	GETDLGITEM(IDC_ESCORT_PROPORTION)	->AddString("1:2");
	GETDLGITEM(IDC_ESCORT_PROPORTION)	->AddString("1:1");
	GETDLGITEM(IDC_ESCORT_PROPORTION)	->AddString("2:1");
	GETDLGITEM(IDC_ESCORT_PROPORTION)	->AddString("3:1");
	GETDLGITEM(IDC_ESCORT_PROPORTION)	->SetIndex(int(dr->tempdir.escortproportion/.19)-1);


	LWDirectivesResults::FillTargetLists(dr);
	ininitdialog=true;
	Refresh();
	ininitdialog=false;
#if defined(BOB_LINUX)
	BobScrOpen();
#endif

	CRStatic*   s;
  	CRSpinBut* spinbut;

	return TRUE;
}

void LWDirectives::FillSpins(CRSpinBut* spinbut, int actype, int trgtype, int indexgrp, int maxgrp)
{

	spinbut->Clear();
	int i =0;
	while  (i <= maxgrp)
	{
		spinbut->AddString(CSprintf("%i", i));
		i++;
	}
	spinbut->SetIndex(indexgrp);

}
void LWDirectives::RefreshAcSplit()		 
{

	float maxindexfl=100.0;
	if (maxsquads>=10)
		maxindexfl = Profile::MAXLWPLANNEDSTAFFELN * 10.0 / maxsquads;
	if (maxindexfl>10.0)
		maxindexfl=10.0;
	int maxindex = (int)maxindexfl;
	CRSpinBut* spinbut;
	spinbut=GETDLGITEM(IDC_RSPINBUT_MORN);
	int indexmorn = (0.00001+dr->tempdir.morningquota) *10;
	int indexmid = (0.00001+dr->tempdir.middayquota) *10;

	if (indexmorn >= maxindex)
	{
		indexmorn = maxindexfl;
		dr->tempdir.morningquota = maxindexfl/10;
	}

	if (indexmid >= maxindex)
	{
		if (dr->tempdir.morningquota+maxindexfl*0.1>=1.0)
			maxindexfl=10.0-10.0*dr->tempdir.morningquota;
		indexmid = maxindexfl;
		dr->tempdir.middayquota = maxindexfl/10;
	}

	int index = 10 - (indexmorn + indexmid);
	if (index > maxindex)
		index = maxindex;

	spinbut->Clear()->MakeNumList(indexmorn+index+1,0,10)->SetIndex(indexmorn);
	if (MMC.currtime  >= MIDDAYPERIODSTART)
		spinbut->EnableWindow(false);
	else
		spinbut->EnableWindow(true);
	spinbut=GETDLGITEM(IDC_RSPINBUT_MID);

	spinbut->Clear()->MakeNumList(indexmid+index+1,0,10)->SetIndex(indexmid);
	if (MMC.currtime  >= AFTERNOONPERIODSTART)
		spinbut->EnableWindow(false);
	else
		spinbut->EnableWindow(true);

	CRStatic*   s;
	s=GETDLGITEM(IDC_BOMBER_AFTER);
	s->SetString(CSprintf("%i", index*10));


	CRCombo* combo;
	index = 0;
	if (dr->tempdir.arrivalminsseperation <= 2)
		index = 1;
	combo=GETDLGITEM(IDC_RCOMBO_TIMING);
	combo->Clear()->RESCOMBO(CONSEC,2)->
					SetIndex(index);




}
void LWDirectives::RefreshGruppe()
{
	for (int actype = PT_GER_FLYABLE; actype < PT_VEHICLES;actype++)
	{
		RefreshGruppe(PlaneTypeSelect(actype));
	}
}
void LWDirectives::RefreshGruppe(PlaneTypeSelect actype)
{
		float rest;
		int	total = 0;
		int acindex = actype-PT_GER_FLYABLE;

		for(int ttype =1; ttype<8;ttype++)
		{
			total += (truncingfix + dr->tempdir.targetlines[ttype][actype] * dr->LWGrAvail[acindex]);
		}
		rest = dr->LWGrAvail[acindex] - total;
		if (rest < 0)
			rest = 0;
		int maxgrp;

		for(int trgtype =1; trgtype<9;trgtype++)
		{
			int acindex = actype-PT_GER_FLYABLE;
			int indexgrp;
			float	index = dr->tempdir.targetlines[trgtype][actype];
			index = index * dr->LWGrAvail[acindex];
			indexgrp = index + truncingfix;
			maxgrp = indexgrp;
			maxgrp = maxgrp + rest;
			if (trgtype == 8)
				indexgrp = rest;
				int butt;
			switch (actype)
			{
				case	PT_ME109:
				{
					FillSpins(GETDLGITEM(IDC_RSPINBUT_ME109_0+trgtype), actype, trgtype, indexgrp, maxgrp);
					break;
				}
				case	PT_ME110:
				{
					FillSpins(GETDLGITEM(IDC_RSPINBUT_ME1100+trgtype), actype, trgtype, indexgrp, maxgrp);
					break;
				}
				case	PT_JU87:
				{
					FillSpins(GETDLGITEM(IDC_RSPINBUT_JU870+trgtype), actype, trgtype, indexgrp, maxgrp);
					break;
				}
				case	PT_DO17:
				{
					FillSpins(GETDLGITEM(IDC_RSPINBUT_DO17_0+trgtype), actype, trgtype, indexgrp, maxgrp);
					break;
				}
				case	PT_JU88:
				{
					FillSpins(GETDLGITEM(IDC_RSPINBUT_JU88_0+trgtype), actype, trgtype, indexgrp, maxgrp);
					break;
				}
				case	PT_HE111:
					{					 
					FillSpins(GETDLGITEM(IDC_RSPINBUT_HE1110+trgtype), actype, trgtype, indexgrp, maxgrp);
					break;
				}

			}
		}

}
void LWDirectives::RefreshEscort()		 
{
		for(int trgtype =1; trgtype<8;trgtype++)
		{
			RefreshEscort(trgtype);
		}
}
void LWDirectives::RefreshEscort(int trgtype)
{		 
	CRSpinBut* spinbut;

	float	tied = dr->tempdir.targetlines[trgtype].attached;
	tied = tied*10+0.1;
	float	free = dr->tempdir.targetlines[trgtype].detached;
	free = free*10+0.1;
	spinbut=GETDLGITEM(IDC_RSPINBUT_FREE_0+trgtype);
	spinbut->Clear()->MakeNumList(11,0,10)->SetIndex(free);

	spinbut=GETDLGITEM(IDC_RSPINBUT_TIED_0+trgtype);
	spinbut->Clear()->MakeNumList(11,0,10)->SetIndex(tied);


}
enum	{MTBF_DONTADDUP=0x10000,MTBF_ME110=0x20000,MTBF_NOESCORT=0x40000,MTBF_MISSIONS=0xFFFF};
void LWDirectives::RefreshMissions(int rownum)
{
	int miss=RefreshInternalMissions(rownum);
	RefreshMission(rownum, miss);

}
void LWDirectives::RefreshMissions()
{
	int k=0;
	int missions;

	k = LWDirectivesResults::FillReconnDirectivesLine(dr,k);

	for (int i = 1; i<8;i++)
	{
		k = LWDirectivesResults::FillOneDirectivesLine(dr, i, k, missions);
		RefreshMission(i, missions);

	}

	dr->dirresults[k].targets[0] = UID_NULL;

}

int	LWDirectives::RefreshInternalMissions(int rownumtoreport)
{
	int k=0;
	int missions;
	int rv=0;
	k = LWDirectivesResults::FillReconnDirectivesLine(dr,k);

	for (int i = 1; i<8;i++)
	{
		k = LWDirectivesResults::FillOneDirectivesLine(dr, i, k, missions);
		if (i==rownumtoreport)
			rv=missions;
	}

	dr->dirresults[k].targets[0] = UID_NULL;
	return rv;
}

void LWDirectives::RefreshMission(int i,  int missions)
{
#ifndef BOB_DEMO_VER
	CRSpinBut* spinbut;
	spinbut=GETDLGITEM(IDC_RSPINBUT_SIZE_0 + i);

	int	staffelperraid = dr->tempdir.targetlines[i].bombersperraid;
	staffelperraid = (3+staffelperraid)/10;
	if (ininitdialog)
	for(int entry = 0;entry< LWTaskSummary::SQUADSENSIBLEMAX;entry++)
	{
		spinbut->AddString(CSprintf("%i %s", LWTaskSummary::squadinfo[entry].number, (LPCTSTR)LoadResString(LWTaskSummary::squadinfo[entry].name)));
		int ac = LWTaskSummary::squadinfo[entry].numofsquads;
		if  (	(staffelperraid  == ac )
			)
				spinbut->SetIndex(entry);

	}

	CRStatic*   s;
	s=GETDLGITEM(IDC_RSTATIC_MISSIONS_0+i);
	int	missflags=missions;
	missions&=MTBF_MISSIONS;
	missflags-=missions;
	if (missflags==0)
		if (missions)
			s->SetForeColor(RGB(255,255,80));
		else
			s->SetForeColor(RGB(200,200,20));
	else
		if (missflags==MTBF_DONTADDUP)
			s->SetForeColor(RGB(255,0,0));
		else
			if (missflags==MTBF_NOESCORT)
				s->SetForeColor(RGB(255,160,50));
			else
				if (missions)
					s->SetForeColor(RGB(255,160,50));
				else
					s->SetForeColor(RGB(255,0,0));

	s->SetString(CSprintf("%i", missions));
#endif
 
}
void LWDirectives::RefreshReconn()
{
	CRSpinBut* spinbut;
	spinbut=GETDLGITEM(IDC_RSPINBUT_RECONN_AIRCRAFT);
	if (dr->tempdir.reconn.ac <1)
		dr->tempdir.reconn.ac =1;
	if (dr->tempdir.reconn.ac > 3)
		dr->tempdir.reconn.ac = 3;
	spinbut->Clear()->MakeNumList(3,1,1)->SetIndex(dr->tempdir.reconn.ac-1);

	int j = 0;
	int maxreconn = 0;
	while (Node_Data.gruppe[j].squadron != SQ_ZERO)
	{
		Gruppen* g  = Node_Data[Node_Data.gruppe[j].squadron];
		if  (!g->Busy())
		{
			if (Node_Data.geschwader[g->wadernum].reconn)
				maxreconn++;
		}
		j++;
	}
	if (maxreconn)
	{
		if (!dr->tempdir.reconn.morningonly)
			maxreconn = maxreconn/3;
		if (maxreconn <= 1)
			maxreconn = 1;

	}

	spinbut=GETDLGITEM(IDC_RSPINBUT_RECONN_MISSIONS);
	if (dr->tempdir.reconn.missions > maxreconn)
		dr->tempdir.reconn.missions = maxreconn;

	if (maxreconn)
	{
		spinbut->EnableWindow(true);
		spinbut->Clear()->MakeNumList(maxreconn+1,0,1)->SetIndex(dr->tempdir.reconn.missions);
	}else
	{
		spinbut->EnableWindow(false);
		spinbut->Clear()->MakeNumList(1,0,1)->SetIndex(0);
	}


	CRButton* b;
	b = GETDLGITEM(IDC_RECONN_AMONLY);
	b->SetPressed(dr->tempdir.reconn.morningonly);

	b = GETDLGITEM(IDC_RECONN_ESCORT);
	b->SetPressed(dr->tempdir.reconn.escort);
							
}
void LWDirectives::Refresh()		 
{
	maxsquads = LWDirectivesResults::FindMaxSquads(dr);
 	RefreshAcSplit();
	LWDirectivesResults::FindAcAvail(dr);
	RefreshReconn();
	RefreshGruppe();
 	RefreshEscort();
 	RefreshFlags();
	RefreshMissions();



}
void LWDirectives::RefreshFlags()		 
{
	CRButton* b;
	for(int trgtype =1; trgtype<8;trgtype++)
	{

	  	CRSpinBut* spinbut;

		spinbut= GETDLGITEM(IDC_ALLOW2_0+trgtype);
		spinbut->Clear()->MakeNumList(6,0,1)->SetIndex(dr->tempdir.targetlines[trgtype].secondarytargets);


		b = GETDLGITEM(IDC_STRAF_0+trgtype);
		b->SetPressed(dr->tempdir.targetlines[trgtype].flags & Directives::LW::Targ::FIGHTERSSTRAFFE);
	}

	for (int i = 0; i < 6; i++)
	{
		b = GETDLGITEM(IDC_TICK_A0+i);
		int am = Profile::AM_ATTACHED+1+i;
		b->SetPressed(dr->tempdir.escortmethods[(Profile::AttackMethod)am]);
		b = GETDLGITEM(IDC_TICK_D0+i);
		am = Profile::AM_DETACHED+1+i;
		b->SetPressed(dr->tempdir.escortmethods[(Profile::AttackMethod)am]);
	}
		

}

bool LWDirectives::ResetProportions(int actype, int line, int index)
{
	bool rv=false;
	if (index)
		if (actype == PT_JU87)
		{
			if (dr->tempdir.targetlines[line][PT_DO17])
			{
				dr->tempdir.targetlines[Directives::LW::Targ::RESTING][PT_DO17] +=
					dr->tempdir.targetlines[line][PT_DO17];
				dr->tempdir.targetlines[line][PT_DO17] = 0;
				rv=true;
			}
			if (dr->tempdir.targetlines[line][PT_HE111])
			{
				dr->tempdir.targetlines[Directives::LW::Targ::RESTING][PT_HE111] +=
					dr->tempdir.targetlines[line][PT_HE111];
				dr->tempdir.targetlines[line][PT_HE111] = 0;
				rv=true;
			}
			if (dr->tempdir.targetlines[line][PT_JU88])
			{
				dr->tempdir.targetlines[Directives::LW::Targ::RESTING][PT_JU88] +=
					dr->tempdir.targetlines[line][PT_JU88];
				dr->tempdir.targetlines[line][PT_JU88] = 0;
				rv=true;
			}

		}
		else
 		if (actype>PT_JU87)
		{
			if (dr->tempdir.targetlines[line][PT_JU87])
			{
				dr->tempdir.targetlines[Directives::LW::Targ::RESTING][PT_JU87] +=
					dr->tempdir.targetlines[line][PT_JU87];
				dr->tempdir.targetlines[line][PT_JU87] = 0;
				rv=true;
			}

		}

	float acavail = dr->LWGrAvail[actype -  PT_GER_FLYABLE];
	float newprop = index/(acavail);
	float oldprop = dr->tempdir.targetlines[line][actype];
	float change = newprop -oldprop;

	dr->tempdir.targetlines[line][actype] = newprop;
	dr->tempdir.targetlines[Directives::LW::Targ::RESTING][actype] -=
																  change;
	if(dr->tempdir.targetlines[Directives::LW::Targ::RESTING][actype] < 0.0)
		dr->tempdir.targetlines[Directives::LW::Targ::RESTING][actype] = 0.0;
	if(dr->tempdir.targetlines[Directives::LW::Targ::RESTING][actype] > 1.0)	
		dr->tempdir.targetlines[Directives::LW::Targ::RESTING][actype] = 1.0;

	return rv;
}

void LWDirectives::OnTextChangedRspinbutJu87(int id, LPCTSTR caption, short Index) 
{
	if (ResetProportions(PT_JU87, id - IDC_RSPINBUT_JU870, Index))
	{
		RefreshGruppe(PT_DO17);
		RefreshGruppe(PT_JU88);
		RefreshGruppe(PT_HE111);
	}
	RefreshMissions(id-IDC_RSPINBUT_JU870);
	RefreshGruppe(PT_JU87);
}

void LWDirectives::OnTextChangedRspinbutAllow2(int id, LPCTSTR caption, short Index) 
{
	dr->tempdir.targetlines[id - IDC_ALLOW2_0].secondarytargets = Index;
	RefreshMissions(id - IDC_ALLOW2_0);
}
void LWDirectives::OnTextChangedRspinbutDo17(int id, LPCTSTR caption, short Index) 
{
	if (ResetProportions(PT_DO17, id - IDC_RSPINBUT_DO17_0, Index))
		RefreshGruppe(PT_JU87);
	RefreshMissions(id - IDC_RSPINBUT_DO17_0);
	RefreshGruppe(PT_DO17);
}	


void LWDirectives::OnTextChangedRspinbutHe111(int id, LPCTSTR caption, short Index) 
{
	if (ResetProportions(PT_HE111, id - IDC_RSPINBUT_HE1110, Index))
		RefreshGruppe(PT_JU87);
	RefreshMissions(id - IDC_RSPINBUT_HE1110);
	RefreshGruppe(PT_HE111);
}	

void LWDirectives::OnTextChangedRspinbutJu88(int id, LPCTSTR caption, short Index) 
{
	if (ResetProportions(PT_JU88, id - IDC_RSPINBUT_JU88_0, Index))
		RefreshGruppe(PT_JU87);
	RefreshMissions(id - IDC_RSPINBUT_JU88_0);
	RefreshGruppe(PT_JU88);
	
}
void LWDirectives::OnTextChangedRspinbutMe109(int id, LPCTSTR caption, short Index) 
{
	ResetProportions(PT_ME109, id - IDC_RSPINBUT_ME109_0, Index);
	RefreshMissions(id - IDC_RSPINBUT_ME109_0);
	RefreshGruppe(PT_ME109);
	
}

void LWDirectives::OnTextChangedRspinbutMe110(int id, LPCTSTR caption, short Index) 
{
	ResetProportions(PT_ME110, id - IDC_RSPINBUT_ME1100, Index);
	RefreshMissions(id - IDC_RSPINBUT_ME1100);
	RefreshGruppe(PT_ME110);
	
}
 
void LWDirectives::OnTextChangedRspinbutTied(int id, LPCTSTR caption, short Index) 
{
	id = id - IDC_RSPINBUT_TIED_0;
	float tied = Index;
	tied = tied / 10;

	dr->tempdir.targetlines[id].attached = tied;
	if ((tied + dr->tempdir.targetlines[id].detached) > 1)
		dr->tempdir.targetlines[id].detached = 1 - tied;
	RefreshInternalMissions();
	RefreshEscort(id);
	
}
void LWDirectives::OnTextChangedRspinbutFree(int id, LPCTSTR caption, short Index) 
{
	id = id - IDC_RSPINBUT_FREE_0;
	float free = Index; 
	free = free	/ 10;
	dr->tempdir.targetlines[id].detached = free;
	if ((free + dr->tempdir.targetlines[id].attached) > 1)
		dr->tempdir.targetlines[id].attached = 1 - free;
	RefreshInternalMissions();
	RefreshEscort(id);
	
}

void LWDirectives::OnClickedStraf(int id) 
{
	id = id - IDC_STRAF_0;
	if (dr->tempdir.targetlines[id].flags & Directives::LW::Targ::FIGHTERSSTRAFFE)
			dr->tempdir.targetlines[id].flags = dr->tempdir.targetlines[id].flags & (~Directives::LW::Targ::FIGHTERSSTRAFFE);
	else
			dr->tempdir.targetlines[id].flags |= Directives::LW::Targ::FIGHTERSSTRAFFE;
	RefreshInternalMissions();

}

void LWDirectives::OnTextChangedRcomboTiming(LPCTSTR Caption, short index) 
{
	if (index == 0)
		dr->tempdir.arrivalminsseperation = 15;
	else
		dr->tempdir.arrivalminsseperation = 2;
	RefreshInternalMissions();
}
void LWDirectives::OnTextChangedMorn(LPCTSTR Caption, short index) 
{
	float i = index;
	dr->tempdir.morningquota = i/10;
	Refresh();	
}
void LWDirectives::OnTextChangedMid(LPCTSTR Caption, short index) 
{
	float i = index;
	dr->tempdir.middayquota = i/10;
	Refresh();	
}


void LWDirectives::OnOK() 
{
#ifndef	BOB_DEMO_VER

	LWDirectivesResults::FillTargetLists(dr);

#if BOB_LINUX
	if (getenv("BOB_TRACE_DIR")) {
		fprintf(stderr, "[dir] OnOK: dr=%p guard(dirresults[0].targets[0])=%ld\n",
			(void*)dr, dr ? (long)dr->dirresults[0].targets[0] : -1L);
		if (dr) for (int _d = 0; _d < 4; _d++)
			fprintf(stderr, "[dir]   dirresults[%d].targets[0]=%ld bombers=%d\n",
				_d, (long)dr->dirresults[_d].targets[0],
				(int)dr->dirresults[_d].mission.bombers);
		fflush(stderr);
	}
#endif

	if (dr->dirresults[0].targets[0])
	{
		MiscToolBar().OpenDirectiveResultsToggle(dr);
		dr = NULL;
	}
	else
	{	
		MMC.directives.lw.current=dr->tempdir;
		MiscToolBar().OpenEmptyDirectiveResults();
	}
	
#endif

	CDialog::OnOK();
}
void LWDirectives::OnCancel() 
{
#ifndef	BOB_DEMO_VER
	if (m_pView->m_currentpage==0)
		MiscToolBar().OpenEmptyDirectiveResults();
	CDialog::OnCancel();
#endif
}
void LWDirectives::OnClickedAttached(int id) 
{
	id = id - IDC_TICK_A0;
	int am = Profile::AM_ATTACHED+1+id;

	if	(dr->tempdir.escortmethods[(Profile::AttackMethod)am])
	   dr->tempdir.escortmethods %= (Profile::AttackMethod)am;
	else
	   dr->tempdir.escortmethods |= (Profile::AttackMethod)am;
	RefreshInternalMissions();

}
void LWDirectives::OnClickedDetached(int id) 
{
	id = id - IDC_TICK_D0;
	int am = Profile::AM_DETACHED+1+id;
	if	(dr->tempdir.escortmethods[(Profile::AttackMethod)am])
	   dr->tempdir.escortmethods %= (Profile::AttackMethod)am;
	else
	   dr->tempdir.escortmethods |= (Profile::AttackMethod)am;

	RefreshInternalMissions();

}
void LWDirectives::OnTextChangedRspinbutSize(int id, LPCTSTR caption, short Index) 
{
#ifndef BOB_DEMO_VER
	id = id - IDC_RSPINBUT_SIZE_0;
	dr->tempdir.targetlines[id].bombersperraid =
				LWTaskSummary::squadinfo[Index].numofsquads * 10;

	RefreshMissions(id); 
#endif
}
int	LWDirectivesResults::HowManyReconEscortRequiredThisPeriod(LWDirectivesResults* dr)
{
	if (dr->tempdir.reconn.escort)
		if (MMC.currtime  < MIDDAYPERIODSTART)
			return 	dr->tempdir.reconn.missions;
		else
			if (!dr->tempdir.reconn.morningonly)
				return 	dr->tempdir.reconn.missions;
	return 0;
}

bool HistJu87Withdrawn(); void HistCampTraceRaids();
int LWDirectivesResults::FindMaxSquads(LWDirectivesResults* dr)
{

	for (int actype = PT_GER_FLYABLE; actype < PT_VEHICLES;actype++)
		dr->LWGrAvail[actype - PT_GER_FLYABLE] = 0;


	int j = 0;
	int maxsquads = 0;
	while (Node_Data.gruppe[j].squadron != SQ_ZERO)
	{
		Gruppen* sq  = Node_Data[Node_Data.gruppe[j].squadron];
		if  (		(!sq->Busy())
				&&	(!Node_Data.geschwader[sq->wadernum].reconn)
				&&	(sq->acavail >= Gruppen::MIN_GRUPPEAC)
			)
		{
			int type = sq->AcType();
			if (type>=PT_JU87 || sq->acavail>=Gruppen::MIN_GRUPPEFIGHTERS)
			{
				type = type - PT_GER_FLYABLE;
				dr->LWGrAvail[type] ++;
				maxsquads += 3;
			}
		}
		j++;
	}
	int multiplier;
	if (MMC.currtime  < MIDDAYPERIODSTART)
		multiplier = 3;
	else if (MMC.currtime  < AFTERNOONPERIODSTART)
		multiplier = 2;
	else
		multiplier = 1;

	int ju87usage = HistJu87Withdrawn() ? (int)Directives::LW::JU_NONE : (int)dr->tempdir.ju87usage;
	if (ju87usage!=Directives::LW::JU_ANY)
		if (ju87usage+multiplier!=Directives::LW::JU_ANY)
		{
			maxsquads-=dr->LWGrAvail[PT_JU87-PT_GER_FLYABLE]*3;
			dr->LWGrAvail[PT_JU87-PT_GER_FLYABLE]=0;
		}


	if (int reconescortrequired=HowManyReconEscortRequiredThisPeriod(dr))
	{

		int escortreq ;
		if (dr->tempdir.reconn.morningonly)
			escortreq = reconescortrequired;
		else
		{
			escortreq = reconescortrequired * multiplier;
		}
		int actype = dr->tempdir.reconn.escortactype;
		int escortavail = dr->LWGrAvail[actype -  PT_GER_FLYABLE];
		if (escortavail >= escortreq)
		{
			dr->LWGrAvail[actype -  PT_GER_FLYABLE] -= escortreq;
		}else
		{
			dr->LWGrAvail[actype -  PT_GER_FLYABLE] = 0;
			if (actype ==  PT_ME109)
				actype = PT_ME110;
			else
				actype = PT_ME109;
			escortreq -= escortavail; 
			dr->LWGrAvail[actype -  PT_GER_FLYABLE] -= escortreq;
			if (dr->LWGrAvail[actype -  PT_GER_FLYABLE] < 0)
				dr->LWGrAvail[actype -  PT_GER_FLYABLE] = 0;

		}


	}
	return (maxsquads);
}
void LWDirectivesResults::FindAcAvail(LWDirectivesResults* dr)
{

	FindMaxSquads(dr);

	float quota;
	if (MMC.currtime  < MIDDAYPERIODSTART)
	{
		quota = dr->tempdir.morningquota;
		if  (	(quota > 0.29)
			&&	(quota < 0.35)
			)
			quota = 0.3334;
	}
	else
	if (	MMC.currtime  < AFTERNOONPERIODSTART	&&	dr->tempdir.morningquota!=1.00		)
		quota = dr->tempdir.middayquota/(1 - dr->tempdir.morningquota);
	else
		quota = 1.0;
	if (quota>1.0)
		quota=1.0;

	if (dr->tempdir.ju87usage!=Directives::LW::JU_ANY || HistJu87Withdrawn())
		dr->LWGrAvail[PT_JU87-PT_GER_FLYABLE]/=quota;

	int totalgrupp=0;
	{for(int ttype =0; ttype<PT_GERMCOUNT;ttype++)
		totalgrupp+=dr->LWGrAvail[ttype];
	}

	if (totalgrupp*quota>32)
		quota=32.0/totalgrupp;

	{for(int ttype =0; ttype<PT_GERMCOUNT;ttype++)
		dr->LWGrAvail[ttype] = dr->LWGrAvail[ttype] * quota;
	}
	if (totalgrupp>32)
	{
		int periodgrupp=0;double periodgruppf=0.0;
		{for(int ttype =0; ttype<PT_GERMCOUNT;ttype++)
		{

			periodgruppf+=dr->LWGrAvail[ttype];
			periodgrupp+=dr->LWGrAvail[ttype];
		}}
		if (periodgruppf>31.5)
			while (periodgrupp<31)
			{
				double highestnext=0.0;
				int highesttype=0;
				{for(int ttype =0; ttype<PT_GERMCOUNT;ttype++)
				{
					double rounding=dr->LWGrAvail[ttype]-int(dr->LWGrAvail[ttype]);
					if (rounding>highestnext)
					{
						highestnext=rounding;
						highesttype=ttype;
					}
				}}
				dr->LWGrAvail[highesttype]=(int)dr->LWGrAvail[highesttype]+1.00001;
				periodgrupp++;
			}
	}
	{for(int ttype =0; ttype<PT_GERMCOUNT;ttype++)
		dr->LWGrAvail[ttype]=(int)(dr->LWGrAvail[ttype]+0.00001)+0.00001;
	}
			
	for (int actype = PT_GER_FLYABLE; actype < PT_VEHICLES;actype++)
	{
		int total = 0;
		int acindex = actype-PT_GER_FLYABLE;
	 	if		(	(dr->LWGrAvail[acindex])
				&&	(dr->tempdir.targetlines[Directives::LW::Targ::RESTING][actype] < 0.99)
				)
		{
			float subtotal = 0, maxsubtotal = 0;
			int	maxttype= 1;
			for(int ttype =1; ttype<8;ttype++)
			{
				subtotal = dr->tempdir.targetlines[ttype][actype] * dr->LWGrAvail[acindex];
				if (subtotal > maxsubtotal)
				{
					maxsubtotal = subtotal;
					maxttype = ttype;
				}
				total += subtotal;
			}
			if (total == 0)
			{
				float newalloc =  0.001 +	 1/dr->LWGrAvail[acindex];
				if (newalloc > 1)
					newalloc = 1;
				float readjust = newalloc - dr->tempdir.targetlines[maxttype][actype];
				dr->tempdir.targetlines[maxttype][actype] = newalloc;
				for(int ttype =0; ttype<8;ttype++)
				{
					if (	(ttype != maxttype)	&&	(readjust > 0))
					{
						if (readjust > dr->tempdir.targetlines[ttype][actype])
						{
							readjust -=  dr->tempdir.targetlines[ttype][actype];
							dr->tempdir.targetlines[ttype][actype] = 0;
						}else
						{
							readjust = 0;
							dr->tempdir.targetlines[ttype][actype] = readjust;
						}

					}
				}


			}
		}
	}

}
int	LWDirectivesResults::FillReconnDirectivesLine(LWDirectivesResults* dr, int k)
{
	int j = 0;
	Profile::BetterRule br =  Profile::BR_NONE;
	while (Node_Data.gruppe[j].squadron != SQ_ZERO)
	{
		Gruppen* g  = Node_Data[Node_Data.gruppe[j].squadron];
		if  (!g->Busy())
		{
			if (Node_Data.geschwader[g->wadernum].reconn)
			{
			 	switch(g->AcType())
				{
		 			case	PT_ME110:
					{
						br |=  Profile::BR_R_110BONLY;
						break;
					}
					case	PT_DO17:
					{
						br |= Profile::BR_R_DO17ONLY;
						break;
					}
					case	PT_JU88:
					{
						br |= Profile::BR_R_JU88ONLY;
						break;
					}
					default:
					{
						break;
					}
				}
			}
		}
		j++;
	}

	j = 0;
	int	msn = dr->tempdir.reconn.missions;
	if	(		(!dr->tempdir.reconn.morningonly)
			||	(		(dr->tempdir.reconn.morningonly)
					&&	(MMC.currtime  < MIDDAYPERIODSTART)
				)
		)
	{
		while (	(msn > 0) && (dr->trgarray[0].target[j].target != IllegalBAND))
		{
			dr->dirresults[k].usesquadsavail=NULL;
			dr->dirresults[k].mission = MMC.directives.lw.userprofiles[Directives::LW::RECON];
   			dr->dirresults[k].targets[0] = dr->trgarray[0].target[j].target;
			int target = 1;
			while(target <= Directives::LW::OneDirResult::MAXTARGETS)
			{
				dr->dirresults[k].targets[target]  =   UID_NULL;
				target++;
			}
 			dr->dirresults[k].mission.bombers = dr->tempdir.reconn.ac;
			dr->dirresults[k].mission.bomberattackmethod = MMC.directives.lw.userprofiles[Directives::LW::RECON].bomberattackmethod;
			dr->dirresults[k].mission.escortmethods	=  Profile::AM_HIGH;
			dr->dirresults[k].mission.retfighters =	0;
			if 	(dr->tempdir.reconn.escort)
				dr->dirresults[k].mission.attfighters =	-1;
			else
				dr->dirresults[k].mission.attfighters =	0;
			dr->dirresults[k].mission.detfighters =	0;

			dr->dirresults[k].mission.acselectionrules = br;
 			j++;
			k++;
			msn--;
		}
	}
	return(k);
}
void	LWDirectivesResults::FillDirectivesResults(LWDirectivesResults* dr)
{
	int k=0;
	int missions ;
	
	k = FillReconnDirectivesLine(dr,k);

	for (int i = 1; i<8;i++)
		k = FillOneDirectivesLine(dr, i, k, missions);

	dr->dirresults[k].targets[0] = UID_NULL;

}
int	LWDirectivesResults::FillOneDirectivesLine(LWDirectivesResults* dr,int i, int k, int& missions)
{
	int group = 0;
	int	missionstopbitflags=0;
	float gr; 
	bool me110bombing = false;
	Profile::BetterRule br = Profile::BR_NONE;

	int actype; for (actype = PT_JU87; actype < PT_VEHICLES;actype++)
	{
		gr = dr->tempdir.targetlines[i][actype]* dr->LWGrAvail[actype -  PT_GER_FLYABLE]+truncingfix;
		if (gr >= 1.0)
		{
			if (actype == PT_JU87)
			{
				dr->dirresults[k].squadsavail[PT_JU87]	= (gr)*3;
				br = (Profile::BetterRule)(br+ Profile::BR_R_JU87ONLY);
				MMC.directives.lw.userprofiles[Directives::LW::ATTACK].bomberattackmethod =  Profile::AM_DIVEBOMB;
			}
			if (actype == PT_JU88)
			{
				dr->dirresults[k].squadsavail[PT_JU88]	= (gr)*3;
				MMC.directives.lw.userprofiles[Directives::LW::ATTACK].bomberattackmethod =  Profile::AM_LEVELBOMB;
				br = (Profile::BetterRule)(br + Profile::BR_R_JU88ONLY);
			}
			if (actype == PT_DO17)
			{
				dr->dirresults[k].squadsavail[PT_DO17]	= (gr)*3;
				MMC.directives.lw.userprofiles[Directives::LW::ATTACK].bomberattackmethod =  Profile::AM_LEVELBOMB;
				br = (Profile::BetterRule)(br + Profile::BR_R_DO17ONLY);
			}
			if (actype == PT_HE111)
			{
				dr->dirresults[k].squadsavail[PT_HE111]	= (gr)*3;
				MMC.directives.lw.userprofiles[Directives::LW::ATTACK].bomberattackmethod =  Profile::AM_LEVELBOMB;
				br = (Profile::BetterRule)(br  + Profile::BR_R_HE111ONLY);
			}


		}
		group += gr;
	}
	
	if (group < 1.0)
	{
		me110bombing = true;
		actype =PT_ME110;
		group = dr->tempdir.targetlines[i][actype]* dr->LWGrAvail[actype -  PT_GER_FLYABLE]+truncingfix;
		br = (Profile::BetterRule)(br + Profile::BR_R_110BONLY); 
		dr->dirresults[k].squadsavail[PT_ME110]	= (group)*3;
		if (group>=1.0 || dr->tempdir.targetlines[i][PT_ME109]* dr->LWGrAvail[PT_ME109 -  PT_GER_FLYABLE]>=1.0)
			missionstopbitflags=MTBF_ME110;
	}
	if (group >= 1)
	{
		float groupperraid = 1;
		if (dr->tempdir.targetlines[i].bombersperraid >= 30)
			groupperraid = dr->tempdir.targetlines[i].bombersperraid/30;

		missions = (group)/(groupperraid * (1+dr->tempdir.targetlines[i].secondarytargets));
		if (missions<1)
	 		missionstopbitflags=MTBF_DONTADDUP;
		else
			if (	dr->tempdir.targetlines[i][PT_ME110]* dr->LWGrAvail[PT_ME110 -  PT_GER_FLYABLE]<1.0-truncingfix
				&&	dr->tempdir.targetlines[i][PT_ME109]* dr->LWGrAvail[PT_ME109 -  PT_GER_FLYABLE]<1.0-truncingfix)
				missionstopbitflags=MTBF_NOESCORT;
	}else
		missions =0;
	int lastac = PT_ME110;
	if (me110bombing)
		lastac = PT_ME109;

	float fightergroups = 0;
	for (int actypeind = PT_ME109; actypeind <= lastac; actypeind++)
	{

		int grpavail =  int( truncingfix + dr->tempdir.targetlines[i][actypeind]* dr->LWGrAvail[actypeind -  PT_GER_FLYABLE]);
		fightergroups += grpavail;
		if (grpavail)
		{
			if (actypeind == PT_ME109)
			{
				dr->dirresults[k].squadsavail[PT_ME109]	= (grpavail)*3;
				br = (Profile::BetterRule)(br + Profile::BR_R_109FONLY);
			}else
			{
				br = (Profile::BetterRule)(br + Profile::BR_R_110FONLY);
				dr->dirresults[k].squadsavail[PT_ME110]	= (grpavail)*3;
			}
 		}
	}
	int fightergroupremainder = 0;
	if (	(missions == 0)	|| (fightergroups == 0))
	{
		dr->otherraids.ret = 0;
		dr->otherraids.att = 0;
		dr->otherraids.det = 0;

		dr->firstraids.ret = 0;
		dr->firstraids.att = 0;
		dr->firstraids.det = 0;

	}else
	{

		int minfightergroupsperraid = fightergroups/missions;

		float retescort = 1 - dr->tempdir.targetlines[i].detached - dr->tempdir.targetlines[i].attached;
		
		dr->otherraids.ret = int(retescort * minfightergroupsperraid);
		dr->otherraids.att = int(dr->tempdir.targetlines[i].attached * minfightergroupsperraid);
		dr->otherraids.det = minfightergroupsperraid - dr->otherraids.ret - dr->otherraids.att;

		fightergroupremainder = fightergroups - minfightergroupsperraid * missions; 

		int maxfightergroupsperraid = minfightergroupsperraid + 1;
		dr->firstraids.ret = int(retescort * maxfightergroupsperraid);
		dr->firstraids.att = int(dr->tempdir.targetlines[i].attached * maxfightergroupsperraid);
		dr->firstraids.det = maxfightergroupsperraid - dr->firstraids.ret - dr->firstraids.att;

	
	}
	int j = 0;
	int* usesquadsavail=dr->dirresults[k].squadsavail;
	int	msn = missions;
	if (msn > 0)
	{
		dr->tempdir.targetlines[i].lastdateandtimeused = MMC.currtime;
	}
	dr->dirresults[k].squadsavail[PT_SPIT_A] = 0;
	while (	(msn > 0) && (dr->trgarray[i].target[j].target != IllegalBAND))
	{
		dr->dirresults[k].usesquadsavail=usesquadsavail;
		if (i == Directives::LW::Targ::RECON)
		{	INT3;
			dr->dirresults[k].mission =	MMC.directives.lw.userprofiles[Directives::LW::RECON];
		}else if	(i == Directives::LW::Targ::SWEEPSNDECOYS) 
		{	INT3;
			dr->dirresults[k].mission =	MMC.directives.lw.userprofiles[Directives::LW::PATROL];
		}else
		{
			dr->dirresults[k].mission =	MMC.directives.lw.userprofiles[Directives::LW::ATTACK];
		}

		dr->dirresults[k].targets[0] = dr->trgarray[i].target[j].target;

		int maxtrg = dr->tempdir.targetlines[i].secondarytargets;
		if (maxtrg>5)
			maxtrg=5;
		int target = 1;
		int actualtarget = 1;
		TargetGroup* trg = Node_Data[dr->trgarray[i].target[j].target];

		while(	(target <= maxtrg)	&&	(trg->secondaries[target-1]))
		{
			TargetNoDetail* sectrg = Node_Data[trg->secondaries[target-1]];
			if (sectrg)
			{
				int status = sectrg->PlayerStatus();
				if (		(status == Target::TS_FLAG_UNKNOWN)
						||	(status < Target::TS_BADDAMAGE)
					)
				{
					 dr->dirresults[k].targets[actualtarget++]  =   trg->secondaries[target-1];
				}
			}

			target++;
		}
		int settargets = actualtarget;
		while(	(actualtarget <= Directives::LW::OneDirResult::MAXTARGETS))
		{
			dr->dirresults[k].targets[actualtarget]  =   UID_NULL;
			actualtarget++;
		}


		dr->dirresults[k].mission.bombers = -(settargets * dr->tempdir.targetlines[i].bombersperraid/10);
		if (j < fightergroupremainder)
		{
			dr->dirresults[k].mission.retfighters =	dr->firstraids.ret;
			dr->dirresults[k].mission.attfighters =	dr->firstraids.att;
			dr->dirresults[k].mission.detfighters =	dr->firstraids.det;

		}else
		{
			dr->dirresults[k].mission.retfighters =	dr->otherraids.ret;
			dr->dirresults[k].mission.attfighters =	dr->otherraids.att;
			dr->dirresults[k].mission.detfighters =	dr->otherraids.det;

		}
		dr->dirresults[k].mission.escortmethods	= dr->tempdir.escortmethods; 

		if (dr->tempdir.targetlines[i].flags & Directives::LW::Targ::FIGHTERSSTRAFFE)
		{
			 br = (Profile::BetterRule)(br | Profile::BR_R_ASTRAFE | Profile::BR_R_DSTRAFE);
		}

		dr->dirresults[k].mission.acselectionrules = br;


		j++;
		k++;
		dr->dirresults[k].squadsavail[PT_SPIT_A] = -1;

		msn--;
	}
	
	missions+=missionstopbitflags;
	return (k);

}

void	LWDirectivesResults::FillTargetLists(LWDirectivesResults* dr)
{
#ifndef BOB_DEMO_VER
	int i; for (i=1 ; i < 8; i++)
	{
		int uidbandstart, uidbandend;
		int panel = Target::TT_DUMMY0;

		switch (i)
		{
		case	Directives::LW::Targ::AIRFIELDS:
			{
				uidbandstart = 	RAF_FighterAFBAND;
				uidbandend =  RAF_CoastalAFBAND;
				break;
			}
		case	Directives::LW::Targ::DOCKS:
			{
				uidbandstart = 	DocksBAND;
				uidbandend =  CityBAND;
				break;
			}
		case	Directives::LW::Targ::RADARS:
			{
				uidbandstart = 	CLRadarBAND;
				uidbandend =  LUF_FighterLF2BAND;
				break;
			}
		case	Directives::LW::Targ::CONVOYS:
			{
				uidbandstart = 	BritBoatBAND;
				uidbandend =  GermBoatBAND;
				break;
			}
		case	Directives::LW::Targ::LONDON:
			{
				uidbandstart = 	PowerStationBAND;
				uidbandend =  PortBAND;
				panel = Target::TT_LONDON;
				break;
			}
		case	Directives::LW::Targ::FACTORIES:
			{
				uidbandstart = 	PowerStationBAND;
				uidbandend =  DocksBAND;
				break;
			}
 		case	Directives::LW::Targ::SWEEPSNDECOYS:
			{
				uidbandstart = 	RAF_FighterAFBAND;
				uidbandend =  RAF_BomberAFBAND;
				break;
			}
		default_neverreferenced; 
   
		}
		FillTargetList(dr->target,uidbandstart, uidbandend, panel);

		for (int j = 0; j <LWDirectivesResults::MAX_TARGETS; j++)
		{
			dr->trgarray[i].target[j] = dr->target[j];
		}
	}
	int recon = 0;
	dr->reconntrg[0] =1;
	dr->reconntrg[1] =2;
	if (dr->tempdir.targetlines[1].lastdateandtimeused < dr->tempdir.targetlines[2].lastdateandtimeused)
	{
		dr->reconntrg[0] =2;
		dr->reconntrg[1] =1;
	}
	if (dr->tempdir.targetlines[3].lastdateandtimeused > dr->tempdir.targetlines[dr->reconntrg[0]].lastdateandtimeused)
	{
		dr->reconntrg[2] =dr->reconntrg[1];
		dr->reconntrg[1] =dr->reconntrg[0];
		dr->reconntrg[0] =3;

	}else if (dr->tempdir.targetlines[3].lastdateandtimeused > dr->tempdir.targetlines[dr->reconntrg[1]].lastdateandtimeused)
	{
		dr->reconntrg[2] =dr->reconntrg[1];
		dr->reconntrg[1] =3;
	}else
		dr->reconntrg[2] =3;
	if (dr->tempdir.targetlines[5].lastdateandtimeused > dr->tempdir.targetlines[dr->reconntrg[0]].lastdateandtimeused)
	{
		dr->reconntrg[3] =dr->reconntrg[2];
		dr->reconntrg[2] =dr->reconntrg[1];
		dr->reconntrg[1] =dr->reconntrg[0];
		dr->reconntrg[0] =5;

	}else	if (dr->tempdir.targetlines[5].lastdateandtimeused > dr->tempdir.targetlines[dr->reconntrg[1]].lastdateandtimeused)
	{
		dr->reconntrg[3] =dr->reconntrg[2];
		dr->reconntrg[2] =dr->reconntrg[1];
		dr->reconntrg[1] =5;

	}else if (dr->tempdir.targetlines[5].lastdateandtimeused > dr->tempdir.targetlines[dr->reconntrg[2]].lastdateandtimeused)
	{
		dr->reconntrg[3] =dr->reconntrg[2];
		dr->reconntrg[2] =5;
	}else
		dr->reconntrg[3] =5;

	i = 0;
	while 	(i < LWDirectivesResults::MAX_TARGETS)
	{
		dr->trgarray[0].target[i++].target = (UniqueID)IllegalBAND;
	}

	for (i = 0; i < 4; i++)
	{
		for (int t = 0; t <LWDirectivesResults::MAX_TARGETS; t++)
		{
			UniqueID uid = 	(UniqueID)dr->trgarray[dr->reconntrg[i]].target[t].target;
			TargetNoDetail* trg = Node_Data[uid];
			if (trg)
			{
				if (trg->ReconAdvised())
					dr->trgarray[0].target[recon++].target = uid;
				if (recon >= LWDirectivesResults::MAX_TARGETS)
					break;
			}

		}

	}
#endif
}
void	LWDirectivesResults::AutoLWPackages()
{
#ifndef BOB_DEMO_VER

	
	MMC.directives.lw.userprofiles[Directives::LW::RECON].mainalt = METRES2000 + METRES1000*Math_Lib.rnd(4);
	MMC.directives.lw.userprofiles[Directives::LW::ATTACK].mainalt= METRES3000 + METRES1000*Math_Lib.rnd(4);


	Directives::LW::SetUpReconn();
	LWDirectivesResults*	dr = new LWDirectivesResults;
	dr->tempdir = MMC.directives.lw.current; 
	FillTargetLists(dr);
	FindAcAvail(dr);
	FillDirectivesResults(dr);
	MakeLWPackages(dr, false);
	HistCampTraceRaids();
	if (dr)
		delete dr;
#endif


}
bool	NodeData::GotBadWeatherPeriod(bool& alldayreturn,bool& informreturn)
{
	bool	alldaylocal;
	bool &badweatherallday=(&alldayreturn==NULL)?alldaylocal:alldayreturn;
	bool &infoofbadweather=(&informreturn==NULL)?alldaylocal:informreturn;
	badweatherallday = false;
	infoofbadweather=false;
	bool badweather = false;

	int daynum= (MMC.currdate-JUL10th1940)/SECSPERDAY;

	HistoricInfo::WeatherType weather;
	if (MMC.currtime<MIDDAYPERIODSTART)
	{
		weather = historicinfo.day[daynum].morning;
		if	(weather== HistoricInfo::NOFLY)
		{
			badweather = true;
			infoofbadweather = true;
			if (		(historicinfo.day[daynum].midday == HistoricInfo::NOFLY)
					&&	(historicinfo.day[daynum].afternoon == HistoricInfo::NOFLY)
				)
				badweatherallday = true;
		}

	}else if (	(MMC.currtime>MIDDAYPERIODSTART && MMC.currtime < AFTERNOONPERIODSTART)	)
	{
		weather = historicinfo.day[daynum].midday;
		if	(weather== HistoricInfo::NOFLY)
		{
				badweather = true;
				if	(historicinfo.day[daynum].morning != HistoricInfo::NOFLY)
					infoofbadweather = true;
		}

	}
	else if (MMC.currtime>AFTERNOONPERIODSTART 	)
	{
		weather = historicinfo.day[daynum].afternoon;
		if	(weather== HistoricInfo::NOFLY)
		{
			badweather = true;
			if	(		(historicinfo.day[daynum].midday !=  HistoricInfo::NOFLY)
				)
				infoofbadweather = true;
		}
	}

	return	badweather;

}

bool	NodeData::BadWeatherCheck()
{
	bool badweatherallday;
	bool infoofbadweather;
	bool badweather = GotBadWeatherPeriod(badweatherallday,infoofbadweather);
#ifndef	BOB_DEMO_VER
	CMainFrame* main=(CMainFrame*)AfxGetMainWnd();
	main->m_titlebar.Redraw();
	if	(badweatherallday)
	{
		if (RDialog::RMessageBox(IDS_BADWEATHER, IDS_NOFLYTODAY,IDS_SKIP_PERIOD,IDS_CONTINUE)==1)
			badweather=false;
	}
   	elseif	(badweather)
	{
		if (RDialog::RMessageBox(IDS_BADWEATHER, IDS_NOFLYSESSION,IDS_SKIP_PERIOD,IDS_CONTINUE)==1)
			badweather=false;
	}
	else
		if (MMC.phasechanged)
			MMC.phasechanged++;
#endif
	return(badweather);
}
void	PackageList::IsPlayerUsedInDirectives()
{
#ifndef	BOB_DEMO_VER
	SquadNum	playerslot[3]={SquadNum(MMC.fav.squadron)};
	if (localplayer==NAT_LUF)
		if (MMC.fav.geschwader>=0)
		{
			if (MMC.fav.gruppe>=0)
				playerslot[0]=Node_Data.gruppe[MMC.fav.geschwader*3+MMC.fav.gruppe].squadron;
			else
			{
				playerslot[0]=Node_Data.gruppe[MMC.fav.geschwader*3].squadron;
				playerslot[1]=Node_Data.gruppe[MMC.fav.geschwader*3+1].squadron;
				playerslot[2]=Node_Data.gruppe[MMC.fav.geschwader*3+2].squadron;

			}

		}

	int	package=-1;
	if (playerslot[0] && !GetSquadEntry(playerslot[0],package) && !GetSquadEntry(playerslot[1],package) && !GetSquadEntry(playerslot[2],package))
	{
		int	rv=RDialog::RMessageBox(IDS_AIRCRAFTALLOCATION, IDS_SQUADNOTFLYING,IDS_SKIP_PERIOD,IDS_TRANSFER,IDS_CONTINUE);
		if (rv==0)
		{
			int period;
			while ((period=Node_Data.PerformMoveCycle())==0)
				MMC.accumulator=SECSPERSAGFRAME;
			Node_Data.PerformNextPeriod(period);
		}
		else
			if (rv==1)
				TitleBarPtr().OpenTimeControl(1);
	}
#endif
}

void	LWDirectivesResults::LaunchDirectiveMissions()
{
#ifndef	BOB_DEMO_VER

		if (Math_Lib.rnd(RndValMAX) < RND50PC)
			MMC.directives.lw.current.reconn.escortactype = PT_ME109;
		else
			MMC.directives.lw.current.reconn.escortactype = PT_ME110;

		if (Todays_Packages.localplayer==NAT_RAF)
		{
			AutoLWPackages();
			if (Todays_Packages.britishisauto)
			{
				Node_Data.SetRAFReadiness();
				Directives::RAF::SessionAI();
				RAFDirectivesResults::AutoRAFPatrols();
#if defined(BOB_LINUX)
				bob_scr_pilot_directives(0);
#endif
				Todays_Packages.IsPlayerUsedInDirectives();
			}
			else
			if (!MMC.directivespopup)
				MiscToolBar().OpenRAFDirectivetoggle(NULL);
		}else
		{
			bool lwdone = false;
			if (Todays_Packages.germanisauto) { AutoLWPackages(); lwdone = true; }
			Node_Data.SetRAFReadiness();
			Directives::RAF::SessionAI();
			RAFDirectivesResults::AutoRAFPatrols();
#if defined(BOB_LINUX)
			if (getenv("BOB_TRACE_LWDIR"))
				fprintf(stderr, "[lwdir] LW player: germanisauto=%d directivespopup=%d -> %s\n",
					(int)Todays_Packages.germanisauto, (int)MMC.directivespopup,
					Todays_Packages.germanisauto ? "AutoLWPackages()"
					  : (!MMC.directivespopup ? "OpenDirectivetoggle(NULL)" : "NOTHING (popup already up)"));
#endif
			if (Todays_Packages.germanisauto)
			{
				if (!lwdone) AutoLWPackages();
#if defined(BOB_LINUX)
				bob_scr_pilot_directives(1);
#endif
				Todays_Packages.IsPlayerUsedInDirectives();
			}
			else
			if (!MMC.directivespopup)
				MiscToolBar().OpenDirectivetoggle(NULL);

		}
#endif
}
void	LWDirectivesResults::SetUpLWDirectives(Directives::LW::HistTypes dirtype)
{
	MMC.directives.lw.current = MMC.directives.lw.histdir[dirtype];

	{	static int t3off=-1; if (t3off<0) { const char* e=getenv("BOB_CAMP_TUNE3_OFF"); t3off=(e && *e && *e!='0')?1:0; }
		if (!t3off && (dirtype==Directives::LW::LWHISTORICALPHASE1C || dirtype==Directives::LW::LWHISTORICALPHASE1D))
		{
			Directives::LW::Targ& af=MMC.directives.lw.current.targetlines[Directives::LW::Targ::AIRFIELDS];
			Directives::LW::Targ& cv=MMC.directives.lw.current.targetlines[Directives::LW::Targ::CONVOYS];
			Directives::LW::Targ& dk=MMC.directives.lw.current.targetlines[Directives::LW::Targ::DOCKS];
			for (int ac=PT_GER_FLYABLE; ac<PT_VEHICLES; ac++)
			{
				float w=af[ac]; if (w<=0.0) continue;
				Directives::LW::Targ& to=(ac==PT_ME109||ac==PT_ME110||ac==PT_JU87)?cv:dk;
				to[ac]+=w; if (to[ac]>1.0) to[ac]=1.0;
				af[ac]=0.0;
			}
			if (af.flags & Directives::LW::Targ::FIGHTERSSTRAFFE) { cv.flags|=Directives::LW::Targ::FIGHTERSSTRAFFE; af.flags&=~Directives::LW::Targ::FIGHTERSSTRAFFE; }
		}
	}

	switch (dirtype)
	{												   
		case	Directives::LW::HistTypes::LWHISTORICALPHASE1A:
		{
			MMC.directives.lw.current.escortmethods |= Profile::AM_HIGH;
			MMC.directives.lw.current.escortmethods |= Profile::AM_ABOVE;
			break;
		}
		case	Directives::LW::HistTypes::LWHISTORICALPHASE1B:
		{
			MMC.directives.lw.current.escortmethods |= Profile::AM_HIGH;
			MMC.directives.lw.current.escortmethods |= Profile::AM_ABOVE;
			break;
		}
		case	Directives::LW::HistTypes::LWHISTORICALPHASE1C:
		{
			MMC.directives.lw.current.escortmethods |= Profile::AM_FORWARD_LOW;
			break;
		}
		case	Directives::LW::HistTypes::LWHISTORICALPHASE1D:
		{
			MMC.directives.lw.current.escortmethods |= Profile::AM_FORWARD_LOW;
			MMC.directives.lw.current.escortmethods |= Profile::AM_ABOVE;
			break;
		}
		case	Directives::LW::HistTypes::LWHISTORICALPHASE2A:
		{
			MMC.directives.lw.current.escortmethods |= Profile::AM_HIGH;
			MMC.directives.lw.current.escortmethods |= Profile::AM_ABOVE;
			break;
		}
		case	Directives::LW::HistTypes::LWHISTORICALPHASE2B:
		{
			MMC.directives.lw.current.escortmethods |= Profile::AM_HIGH;
			MMC.directives.lw.current.escortmethods |= Profile::AM_ABOVE;
			break;
		}
		case	Directives::LW::HistTypes::LWHISTORICALPHASE2C:
		{
			MMC.directives.lw.current.escortmethods |= Profile::AM_HIGH;
			MMC.directives.lw.current.escortmethods |= Profile::AM_ABOVE;
			break;
		}
		case	Directives::LW::HistTypes::LWHISTORICALPHASE2D:
		{
			MMC.directives.lw.current.escortmethods |= Profile::AM_HIGH;
			MMC.directives.lw.current.escortmethods |= Profile::AM_ABOVE;
			break;
		}
		case	Directives::LW::HistTypes::LWHISTORICALPHASE3A:
		{
			MMC.directives.lw.current.escortmethods |= Profile::AM_HIGH;
			MMC.directives.lw.current.escortmethods |= Profile::AM_ABOVE;
			break;
		}
		case	Directives::LW::HistTypes::LWHISTORICALPHASE3B:
		{
			MMC.directives.lw.current.escortmethods |= Profile::AM_HIGH;
			MMC.directives.lw.current.escortmethods |= Profile::AM_ABOVE;
			break;
		}
		case	Directives::LW::HistTypes::LWHISTORICALPHASE3C:
		{
			MMC.directives.lw.current.escortmethods |= Profile::AM_HIGH;
			MMC.directives.lw.current.escortmethods |= Profile::AM_ABOVE;
			break;
		}
		case	Directives::LW::HistTypes::LWHISTORICALPHASE3D:
		{
			MMC.directives.lw.current.escortmethods |= Profile::AM_HIGH;
			MMC.directives.lw.current.escortmethods |= Profile::AM_ABOVE;
			break;
		}
		case	Directives::LW::HistTypes::LWHISTORICALPHASE4A:
		{
			MMC.directives.lw.current.escortmethods |= Profile::AM_HIGH;
			MMC.directives.lw.current.escortmethods |= Profile::AM_ABOVE;
			MMC.directives.lw.current.escortmethods |= Profile::AM_PORT;
			break;
		}
		case	Directives::LW::HistTypes::LWHISTORICALPHASE4B:
		{
			MMC.directives.lw.current.escortmethods |= Profile::AM_HIGH;
			MMC.directives.lw.current.escortmethods |= Profile::AM_ABOVE;
			MMC.directives.lw.current.escortmethods |= Profile::AM_PORT;
			break;
		}
		case	Directives::LW::HistTypes::LWHISTORICALPHASE4C:
		{
			MMC.directives.lw.current.escortmethods |= Profile::AM_HIGH;
			MMC.directives.lw.current.escortmethods |= Profile::AM_ABOVE;
			MMC.directives.lw.current.escortmethods |= Profile::AM_PORT;
			break;
		}
		case	Directives::LW::HistTypes::LWHISTORICALPHASE4D:
		{
			MMC.directives.lw.current.escortmethods |= Profile::AM_HIGH;
			MMC.directives.lw.current.escortmethods |= Profile::AM_ABOVE;
			MMC.directives.lw.current.escortmethods |= Profile::AM_PORT;
			break;
		}

	}
}

void LWDirectives::OnTextChangedRspinbutReconnAircraft(LPCTSTR caption, short Index) 
{
	dr->tempdir.reconn.ac = Index+1;	
}

void LWDirectives::OnTextChangedRspinbutReconnMissons(LPCTSTR caption, short Index) 
{
	dr->tempdir.reconn.missions = Index;	
	Refresh();

}

void LWDirectives::OnClickedReconnAmonly() 
{
	if (dr->tempdir.reconn.morningonly)
		dr->tempdir.reconn.morningonly = false;		
	else
		dr->tempdir.reconn.morningonly = true;
	Refresh();
}

void LWDirectives::OnClickedReconnEscort() 
{
	if (dr->tempdir.reconn.escort)
		dr->tempdir.reconn.escort = false;		
	else
		dr->tempdir.reconn.escort = true;
	Refresh();

}
void	Directives::LW::SetUpReconn()
{
	if (Math_Lib.rnd(RndValMAX) >= RND90PC)
		MMC.directives.lw.current.reconn.morningonly = false;
	else
		MMC.directives.lw.current.reconn.morningonly = true;

	if (Math_Lib.rnd(RndValMAX) >= RND90PC)
		MMC.directives.lw.current.reconn.ac = 2;
	else
		MMC.directives.lw.current.reconn.ac = 1;

	if (Math_Lib.rnd(RndValMAX) >= RND75PC)
		MMC.directives.lw.current.reconn.missions = 1;
	else
		MMC.directives.lw.current.reconn.missions = 2;

	if (MMC.thisweekreview.DecayingLossRate(PT_DO17))
	   MMC.directives.lw.current.reconn.escort = true;
	else
	   MMC.directives.lw.current.reconn.escort = false;

}
void	Directives::LW::AI()
{
	 Directives::LW::HistTypes olddir = MMC.lwdir;

 	switch (olddir)
	{
		case	LWHISTORICALPHASE1A:
		{
			if	(Save_Data.gamedifficulty[GD_LWTACTICS])
			{
				if (MMC.currdate >= JUL15th1940)
					MMC.lwdir =  LWHISTORICALPHASE1D;
			}else
			{
			if (MMC.currdate >= JUL15th1940)
			   	 MMC.lwdir =  LWHISTORICALPHASE1B;
			}
			break;
		}
		case	LWHISTORICALPHASE1B:
		{
			if (MMC.currdate >= JUL20th1940)
		   		MMC.lwdir =  LWHISTORICALPHASE1C;
			break;
		}
		case	LWHISTORICALPHASE1C:
		{
			if (MMC.currdate >= JUL25th1940)
		   		MMC.lwdir =  LWHISTORICALPHASE1D;
			break;
		}
		case	LWHISTORICALPHASE1D:
		{
			if	(Save_Data.gamedifficulty[GD_LWTACTICS])
			{
				if (MMC.currdate >= JUL31st1940)
					MMC.lwdir =  LWHISTORICALPHASE2B;
			}else
			{
				if (MMC.currdate >= AUG12th1940)
					MMC.lwdir =  LWHISTORICALPHASE2A;
			}
			   	 
			break;
		}
		case	LWHISTORICALPHASE2A:
		case	LWHISTORICALPHASE2B:
		case	LWHISTORICALPHASE2C:
		case	LWHISTORICALPHASE2D:
		{
			if	(Save_Data.gamedifficulty[GD_LWTACTICS])
			{
				if 
				(		(Node_Data.LWFindPercentAvail(CLRadarBAND, LUF_FighterLF2BAND, Target::TP_RADAR_HP, Target::TP_RADAR) > 50)
						||	(MMC.currdate >= AUG23rd1940)
				)
				   	 MMC.lwdir =  LWHISTORICALPHASE3C;
				else
				   	 MMC.lwdir =  LWHISTORICALPHASE2B;
					
			}else
			{
				{	static int t3off=-1; if (t3off<0) { const char* e=getenv("BOB_CAMP_TUNE3_OFF"); t3off=(e && *e && *e!='0')?1:0; }
					if 	(MMC.currdate >= (t3off?(int)AUG15th1940:(int)AUG1940+12*(int)SECSPERDAY))
					   	 MMC.lwdir =  LWHISTORICALPHASE2B;
				}
				if 	(MMC.currdate >= AUG23rd1940)
				   	 MMC.lwdir =  LWHISTORICALPHASE3A;
			}
			break;
		}
		case	LWHISTORICALPHASE3A:
		{
			if	(Save_Data.gamedifficulty[GD_LWTACTICS])
			{
				if (		(Node_Data.LWFindPercentAvail(CLRadarBAND, LUF_FighterLF2BAND, Target::TP_RADAR_HP, Target::TP_RADAR) < 40)
						&&	(MMC.currdate >= AUG26th1940)
						&&	(MMC.currdate < AUG30th1940)
				   )
				   	 MMC.lwdir =  LWHISTORICALPHASE3B;
		  		if	(MMC.currdate < AUG28th1940)
				  	 MMC.lwdir =  LWHISTORICALPHASE3C;

			}else
			{
				if 	(MMC.currdate >= SEP7th1940)
				   	 MMC.lwdir =  LWHISTORICALPHASE4A;
			}
	  		if	(		(Node_Data.LWFindPercentAvail(RAF_FighterAFBAND, CLRadarBAND, Target::TP_PRIMARYCOASTALAF, Target::TP_SECONDARYINLANDAF) > 90)
					&&	(MMC.currdate >= AUG28th1940)
				)
				   	 MMC.lwdir =  LWHISTORICALPHASE3C;

			break;
		}
		case	LWHISTORICALPHASE3B:
		{
			if (	(Node_Data.LWFindPercentAvail(CLRadarBAND, LUF_FighterLF2BAND, Target::TP_RADAR_HP, Target::TP_RADAR) > 50)
					|| (MMC.currdate >= AUG30th1940)
				)
		   		MMC.lwdir =  LWHISTORICALPHASE3A;
			break;
		}
		case	LWHISTORICALPHASE3C:
		case	LWHISTORICALPHASE3D:
		{
			if	(Save_Data.gamedifficulty[GD_LWTACTICS])
			{
				if 	(MMC.currdate >= SEP15th1940)
				   	 MMC.lwdir =  LWHISTORICALPHASE4B;
		  		if	(		(Node_Data.LWFindPercentAvail(RAF_FighterAFBAND, CLRadarBAND, Target::TP_PRIMARYCOASTALAF, Target::TP_SECONDARYINLANDAF) < 45)
						||	(MMC.currdate >= AUG28th1940)
					)
				   	 MMC.lwdir =  LWHISTORICALPHASE3A;
			}else
			{
				if 	(MMC.currdate >= SEP7th1940)
				   	 MMC.lwdir =  LWHISTORICALPHASE4A;
			}
			break;
		}
		case	LWHISTORICALPHASE4A:
		case	LWHISTORICALPHASE4B:
		case	LWHISTORICALPHASE4C:
		case	LWHISTORICALPHASE4D:
		{
			if	(Save_Data.gamedifficulty[GD_LWTACTICS])
			{
 		  		if	(		(Node_Data.LWFindPercentAvail(RAF_FighterAFBAND, CLRadarBAND, Target::TP_PRIMARYCOASTALAF, Target::TP_SECONDARYINLANDAF) < 25)
					)
				   	 MMC.lwdir =  LWHISTORICALPHASE3A;

			}
			if 	(MMC.currdate >= SEP15th1940)
				   	 MMC.lwdir =  LWHISTORICALPHASE4B;
			break;
		}

	}



	if (olddir  != MMC.lwdir)
	{
		 MMC.phasechanged = 1;
		 LWDirectivesResults::SetUpLWDirectives(MMC.lwdir);
	}
	

}


void LWDirectives::OnClickedRbuttonrest() 
{
	for (int actype = PT_GER_FLYABLE; actype < PT_VEHICLES;actype++)
	{
		for(int ttype =1; ttype<Directives::LW::Targ::RESTING;ttype++)
			dr->tempdir.targetlines[ttype][actype] = 0;
		dr->tempdir.targetlines[Directives::LW::Targ::RESTING][actype] = 1;
		
	}	
	RefreshGruppe();
	RefreshMissions();
	
}

void LWDirectives::OnTextChangedEscortProportion(LPCTSTR Caption, short index) 
{
	dr->tempdir.escortproportion=escortusage[index];	
	Refresh();
}

void LWDirectives::OnTextChangedJu87Period(LPCTSTR Caption, short index) 
{
	dr->tempdir.ju87usage=(Directives::LW::Ju87Usage)index;
	Refresh();
}

#if defined(BOB_LINUX)
static const char* bobScrCs(const CString& c) { static std::string t[8]; static int i = 0; i = (i + 1) & 7; t[i] = (const char*)(LPCTSTR)c; return t[i].c_str(); }

static const char* const bobLwLineKey[7] = { "airfields", "docks", "radars", "convoys", "london", "factories", "sweeps" };
static const char* const bobLwLineName[7] = { "Airfields", "Docks", "Radar stations", "Convoys", "London", "Factories", "Sweeps and decoys" };
static const char* const bobLwTypeKey[6] = { "ju87", "ju88", "he111", "do17", "bf109", "bf110" };
static const char* const bobLwTypeName[6] = { "Ju 87", "Ju 88", "He 111", "Do 17", "Bf 109", "Bf 110" };
static const int bobLwType[6] = { PT_JU87, PT_JU88, PT_HE111, PT_DO17, PT_ME109, PT_ME110 };

static int bobLwHave(LWDirectivesResults* dr, int trg, int actype)
{
	float x = dr->tempdir.targetlines[trg][(PlaneTypeSelect)actype] * dr->LWGrAvail[actype - PT_GER_FLYABLE];
	return (int)(x + truncingfix);
}
static int bobLwSpare(LWDirectivesResults* dr, int actype)
{
	int total = 0;
	for (int ttype = 1; ttype < 8; ttype++)
		total += (truncingfix + dr->tempdir.targetlines[ttype][(PlaneTypeSelect)actype] * dr->LWGrAvail[actype - PT_GER_FLYABLE]);
	int rest = dr->LWGrAvail[actype - PT_GER_FLYABLE] - total;
	return rest < 0 ? 0 : rest;
}

static void bobLwQuota(LWDirectivesResults* dr, int maxsquads, int& morn, int& mid, int& mmax, int& dmax)
{
	float maxindexfl = 100.0;
	if (maxsquads >= 10) maxindexfl = Profile::MAXLWPLANNEDSTAFFELN * 10.0 / maxsquads;
	if (maxindexfl > 10.0) maxindexfl = 10.0;
	int maxindex = (int)maxindexfl;
	morn = (int)((0.00001 + dr->tempdir.morningquota) * 10);
	mid = (int)((0.00001 + dr->tempdir.middayquota) * 10);
	int index = 10 - (morn + mid);
	if (index > maxindex) index = maxindex;
	if (index < 0) index = 0;
	mmax = morn + index; dmax = mid + index;
}

std::string bob_scr_lw_form_json(LWDirectivesResults* dr, int maxsquads, bool commander)
{
	BobScrForm f;
	f.begin("lw", commander, bobScrCs(GetDateName((int)MMC.currdate, DATE_LONG)), commander ? "Luftwaffe directives" : "Luftwaffe directives: today's plan",
		commander ? "Plan the day's raids. Up and down choose a row, left and right change it." : "The computer plans the Luftwaffe's day. This is what it has set; you cannot change it in Pilot mode.");
	int morn, mid, mmax, dmax;
	bobLwQuota(dr, maxsquads, morn, mid, mmax, dmax);
	f.section("The day");
	if (MMC.currtime >= MIDDAYPERIODSTART) f.nextro = true;
	f.num("quota_morning", "Morning quota", morn, 0, mmax, "/ 10");
	if (MMC.currtime >= AFTERNOONPERIODSTART) f.nextro = true;
	f.num("quota_midday", "Midday quota", mid, 0, dmax, "/ 10");
	const char* arr[2] = { "15 minutes apart", "2 minutes apart" };
	f.choice("arrival", "Arrival separation", dr->tempdir.arrivalminsseperation <= 2 ? 1 : 0, arr, 2);
	std::string ju[5] = { bobScrCs(RESSTRING(NO_AIRCRAFT)), bobScrCs(RESSTRING(L_MORNING)), bobScrCs(RESSTRING(NOON)), bobScrCs(RESSTRING(AFTERNOONa)), bobScrCs(RESSTRING(MAINTAINPERCENTAGE)) };
	const char* jup[5] = { ju[0].c_str(), ju[1].c_str(), ju[2].c_str(), ju[3].c_str(), ju[4].c_str() };
	f.choice("ju87_period", "Ju 87 usage", (int)dr->tempdir.ju87usage, jup, 5);
	const char* esc[4] = { "1:2", "1:1", "2:1", "3:1" };
	int ei = int(dr->tempdir.escortproportion / .19) - 1; if (ei < 0) ei = 0; if (ei > 3) ei = 3;
	f.choice("escort_ratio", "Escort proportion", ei, esc, 4);
	f.flag("recon_am", "Reconnaissance in the morning only", dr->tempdir.reconn.morningonly != 0);
	f.flag("recon_escort", "Escort the reconnaissance", dr->tempdir.reconn.escort != 0);
	for (int line = 1; line < 8; line++) {
		std::string title = std::string("Target line: ") + bobLwLineName[line - 1];
		f.section(title.c_str());
		for (int t = 0; t < 6; t++) {
			std::string key = std::string(bobLwLineKey[line - 1]) + "." + bobLwTypeKey[t];
			std::string lab = std::string(bobLwTypeName[t]) + " aircraft";
			int have = bobLwHave(dr, line, bobLwType[t]);
			f.num(key.c_str(), lab.c_str(), have, 0, have + bobLwSpare(dr, bobLwType[t]), "aircraft");
		}
		std::string k = bobLwLineKey[line - 1];
		{
			static std::string sz[LWTaskSummary::SQUADSENSIBLEMAX];
			const char* szp[LWTaskSummary::SQUADSENSIBLEMAX];
			int staffelperraid = (3 + dr->tempdir.targetlines[line].bombersperraid) / 10, cur = 0;
			for (int e = 0; e < LWTaskSummary::SQUADSENSIBLEMAX; e++) {
				sz[e] = std::string(CSprintf("%i %s", LWTaskSummary::squadinfo[e].number, (LPCTSTR)LoadResString(LWTaskSummary::squadinfo[e].name)));
				szp[e] = sz[e].c_str();
				if (staffelperraid == LWTaskSummary::squadinfo[e].numofsquads) cur = e;
			}
			f.choice((k + ".size").c_str(), "Raid size", cur, szp, LWTaskSummary::SQUADSENSIBLEMAX, "How many aircraft go in one raid on this line.");
		}
		f.num((k + ".tied").c_str(), "Escort tied to the bombers", (int)(dr->tempdir.targetlines[line].attached * 10 + 0.1), 0, 10, "/ 10");
		f.num((k + ".free").c_str(), "Escort flying free", (int)(dr->tempdir.targetlines[line].detached * 10 + 0.1), 0, 10, "/ 10");
		f.num((k + ".second").c_str(), "Secondary targets allowed", dr->tempdir.targetlines[line].secondarytargets, 0, 5);
		f.flag((k + ".strafe").c_str(), "Fighters strafe", (dr->tempdir.targetlines[line].flags & Directives::LW::Targ::FIGHTERSSTRAFFE) != 0);
	}
	return f.end();
}

std::string bob_scr_lw_pilot_json()
{
	LWDirectivesResults* t = new LWDirectivesResults;
	t->tempdir = MMC.directives.lw.current;
	LWDirectivesResults::FindAcAvail(t);
	int ms = LWDirectivesResults::FindMaxSquads(t);
	std::string j = bob_scr_lw_form_json(t, ms, false);
	delete t;
	return j;
}

static int bobLwDirAlive(void) { return g_bobLwDir != NULL; }
static void bobLwDirOk(const char* action) { if (g_bobLwDir) g_bobLwDir->BobScrReply(action); else { fprintf(stderr, "[screens] lwdirectives: reply ignored, the dialog was left\n"); fflush(stderr); } }

void LWDirectives::BobScrOpen()
{
	if (!bob_scr_wanted() || m_pView->m_currentpage != 0) return;
	std::string j = bob_scr_lw_form_json(dr, maxsquads, true);
	g_bobLwDir = this;
	if (bob_scr_open("lwdirectives", j.c_str(), bob_scr_timeout_env(1800), "accept,back", bobLwDirOk, bobLwDirAlive))
		fprintf(stderr, "[screens] lwdirectives: commander form sent (%d bytes)\n", (int)j.size());
	else
		g_bobLwDir = NULL;
}

void LWDirectives::BobScrReply(const char* action)
{
	if (!strcmp(action, "accept")) {
		std::vector<std::pair<std::string, long> > v;
		bob_scr_reply_settings(v);
		int applied = 0;
		for (int pass = 0; pass < 2; pass++)
		for (size_t i = 0; i < v.size(); i++) {
			const std::string& k = v[i].first; long x = v[i].second;
			bool global = k.find('.') == std::string::npos;
			if (global != (pass == 0)) continue;
			short n = (short)(x < 0 ? 0 : (x > 99 ? 99 : x));
			if (global) {
				int morn, mid, mmax, dmax;
				bobLwQuota(dr, maxsquads, morn, mid, mmax, dmax);
				if (k == "quota_morning") { if (n > mmax) n = (short)mmax; if (n != morn) { OnTextChangedMorn("", n); applied++; } }
				else if (k == "quota_midday") { if (n > dmax) n = (short)dmax; if (n != mid) { OnTextChangedMid("", n); applied++; } }
				else if (k == "arrival") { int cur = dr->tempdir.arrivalminsseperation <= 2 ? 1 : 0; if (n > 1) n = 1; if (n != cur) { OnTextChangedRcomboTiming("", n); applied++; } }
				else if (k == "ju87_period") { if (n > 4) n = 4; if (n != (int)dr->tempdir.ju87usage) { OnTextChangedJu87Period("", n); applied++; } }
				else if (k == "escort_ratio") { int cur = int(dr->tempdir.escortproportion / .19) - 1; if (cur < 0) cur = 0; if (cur > 3) cur = 3; if (n > 3) n = 3; if (n != cur) { OnTextChangedEscortProportion("", n); applied++; } }
				else if (k == "recon_am") { if ((dr->tempdir.reconn.morningonly != 0) != (x != 0)) { OnClickedReconnAmonly(); applied++; } }
				else if (k == "recon_escort") { if ((dr->tempdir.reconn.escort != 0) != (x != 0)) { OnClickedReconnEscort(); applied++; } }
				else fprintf(stderr, "[screens] lwdirectives: unknown setting %s ignored\n", k.c_str());
				continue;
			}
			size_t dot = k.find('.');
			std::string lk = k.substr(0, dot), fk = k.substr(dot + 1);
			int line = 0;
			for (int l = 0; l < 7; l++) if (lk == bobLwLineKey[l]) line = l + 1;
			if (!line) { fprintf(stderr, "[screens] lwdirectives: unknown setting %s ignored\n", k.c_str()); continue; }
			int t = -1;
			for (int q = 0; q < 6; q++) if (fk == bobLwTypeKey[q]) t = q;
			if (t >= 0) {
				int ac = bobLwType[t];
				if (dr->LWGrAvail[ac - PT_GER_FLYABLE] <= 0) continue;
				int have = bobLwHave(dr, line, ac), mx = have + bobLwSpare(dr, ac);
				if (n > mx) n = (short)mx;
				if (n == have) continue;
				switch (ac) {
				case PT_JU87:  OnTextChangedRspinbutJu87(IDC_RSPINBUT_JU870 + line, "", n); break;
				case PT_JU88:  OnTextChangedRspinbutJu88(IDC_RSPINBUT_JU88_0 + line, "", n); break;
				case PT_HE111: OnTextChangedRspinbutHe111(IDC_RSPINBUT_HE1110 + line, "", n); break;
				case PT_DO17:  OnTextChangedRspinbutDo17(IDC_RSPINBUT_DO17_0 + line, "", n); break;
				case PT_ME109: OnTextChangedRspinbutMe109(IDC_RSPINBUT_ME109_0 + line, "", n); break;
				default:       OnTextChangedRspinbutMe110(IDC_RSPINBUT_ME1100 + line, "", n); break;
				}
				applied++;
			}
			else if (fk == "size") {
				int cur = 0, spr = (3 + dr->tempdir.targetlines[line].bombersperraid) / 10;
				for (int e = 0; e < LWTaskSummary::SQUADSENSIBLEMAX; e++) if (spr == LWTaskSummary::squadinfo[e].numofsquads) cur = e;
				if (n >= LWTaskSummary::SQUADSENSIBLEMAX) n = LWTaskSummary::SQUADSENSIBLEMAX - 1;
				if (n != cur) { OnTextChangedRspinbutSize(IDC_RSPINBUT_SIZE_0 + line, "", n); applied++; }
			}
			else if (fk == "tied") { if (n > 10) n = 10; if (n != (int)(dr->tempdir.targetlines[line].attached * 10 + 0.1)) { OnTextChangedRspinbutTied(IDC_RSPINBUT_TIED_0 + line, "", n); applied++; } }
			else if (fk == "free") { if (n > 10) n = 10; if (n != (int)(dr->tempdir.targetlines[line].detached * 10 + 0.1)) { OnTextChangedRspinbutFree(IDC_RSPINBUT_FREE_0 + line, "", n); applied++; } }
			else if (fk == "second") { if (n > 5) n = 5; if (n != (int)dr->tempdir.targetlines[line].secondarytargets) { OnTextChangedRspinbutAllow2(IDC_ALLOW2_0 + line, "", n); applied++; } }
			else if (fk == "strafe") { if (((dr->tempdir.targetlines[line].flags & Directives::LW::Targ::FIGHTERSSTRAFFE) != 0) != (x != 0)) { OnClickedStraf(IDC_STRAF_0 + line); applied++; } }
			else fprintf(stderr, "[screens] lwdirectives: unknown setting %s ignored\n", k.c_str());
		}
		fprintf(stderr, "[screens] lwdirectives: accept (%d settings, %d changed) -> morning=%d midday=%d ju87usage=%d airfields ju87=%d ju88=%d he111=%d bf109=%d size=%d -> OnOK\n", (int)v.size(), applied,
			(int)((0.00001 + dr->tempdir.morningquota) * 10), (int)((0.00001 + dr->tempdir.middayquota) * 10), (int)dr->tempdir.ju87usage,
			bobLwHave(dr, 1, PT_JU87), bobLwHave(dr, 1, PT_JU88), bobLwHave(dr, 1, PT_HE111), bobLwHave(dr, 1, PT_ME109), (3 + (int)dr->tempdir.targetlines[1].bombersperraid) / 10);
		fflush(stderr);
		g_bobLwDir = NULL;
		OnOK();
	} else {
		fprintf(stderr, "[screens] lwdirectives: back -> OnCancel\n"); fflush(stderr);
		g_bobLwDir = NULL;
		OnCancel();
	}
}
#endif

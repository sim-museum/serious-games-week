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
#include "SDETAIL.H"
#include "RCOMBO.H"
#include "SAVEGAME.H"
#include "DISPLAY.H"
#include "OVERLAY.H"
#include "GAMESET.H"
#include "COMMS.H"
#include "WINMOVE.H"
#include "REPLAY.H"
extern void GetDrivers(int&,char**&);
extern void GetModes(int&,SDrvrModes*&);

#ifdef _DEBUG
#ifndef THIS_FILE_DEFINED
#undef THIS_FILE
static char THIS_FILE[] = __FILE__;
#endif
#endif

CSDetail::CSDetail(CWnd* pParent )
	: RowanDialog(CSDetail::IDD, pParent)
{
}


void CSDetail::DoDataExchange(CDataExchange* pDX)
{
	CDialog::DoDataExchange(pDX);
	DDX_Control(pDX,IDC_SDETAIL1,m_IDC_SDETAIL1);
	DDX_Control(pDX,IDC_RSTATICCTRL2,m_IDC_RSTATICCTRL2);
	DDX_Control(pDX,IDC_RSTATICCTRL3,m_IDC_RSTATICCTRL3);
	DDX_Control(pDX,IDC_RSTATICCTRL4,m_IDC_RSTATICCTRL4);
	DDX_Control(pDX,IDC_RSTATICCTRL5,m_IDC_RSTATICCTRL5);
	DDX_Control(pDX,IDC_RSTATICCTRL6,m_IDC_RSTATICCTRL6);
	DDX_Control(pDX,IDC_RSTATICCTRL7,m_IDC_RSTATICCTRL7);
	DDX_Control(pDX,IDC_RSTATICCTRL8,m_IDC_RSTATICCTRL8);
	DDX_Control(pDX,IDC_RSTATICCTRL9,m_IDC_RSTATICCTRL9);
	DDX_Control(pDX,IDC_RSTATICCTRL10,m_IDC_RSTATICCTRL10);
	DDX_Control(pDX,IDC_RSTATICCTRL12,m_IDC_RSTATICCTRL12);
	DDX_Control(pDX,IDC_CBO_DISPLAYDRIVERS,m_IDC_CBO_DISPLAYDRIVERS);
	DDX_Control(pDX,IDC_CBO_RESOLUTIONS,m_IDC_CBO_RESOLUTIONS);
	DDX_Control(pDX,IDC_CBO_AUTOFRAMERATE,m_IDC_CBO_AUTOFRAMERATE);
	DDX_Control(pDX,IDC_CBO_LOWESTFRAMERATE,m_IDC_CBO_LOWESTFRAMERATE);
	DDX_Control(pDX,IDC_CBO_DISPLAYDRIVERS,m_IDC_CBO_DISPLAYDRIVERS);
	DDX_Control(pDX,IDC_CBO_GAMMACORRECTION,m_IDC_CBO_GAMMACORRECTION);
	DDX_Control(pDX,IDC_CBO_GROUNDSHADING,m_IDC_CBO_GROUNDSHADING);
	DDX_Control(pDX,IDC_CBO_ITEMSHADING,m_IDC_CBO_ITEMSHADING);
	DDX_Control(pDX,IDC_CBO_REFLECTIONS,m_IDC_CBO_REFLECTIONS);
	DDX_Control(pDX,IDC_RSTATICCTRL48,m_IDC_RSTATICCTRL48);
	DDX_Control(pDX,IDC_CBO_WEATHER,m_IDC_CBO_WEATHER);
}


BEGIN_MESSAGE_MAP(CSDetail, CDialog)
	ON_WM_CLOSE()
	ON_WM_DESTROY()
	ON_WM_TIMER()
END_MESSAGE_MAP()

#define OPTIONS	\
	SETFIELD(CHAR(gammacorrection,0,1),									IDC_CBO_GAMMACORRECTION,RESCOMBO(BLMHT_BOT,5),NOLEVEL)	\
	SETFIELD(BIT(detail_3d,DETAIL3D_AUTODETAIL),						IDC_CBO_AUTOFRAMERATE,RESCOMBO(OFF,2),	NOLEVEL)	\
	SETFIELD(CHAR(desiredfps,5,1),										IDC_CBO_LOWESTFRAMERATE,MakeNumList(30,5),NOLEVEL)	\
	SETFIELD(BIT(detail_3d,DETAIL3D_GROUNDSHADING),						IDC_CBO_GROUNDSHADING,RESCOMBO(OFF,2),	NOLEVEL)	\
	SETFIELD(CHAR(itemShading,0,1),										IDC_CBO_ITEMSHADING,RESCOMBO(OFF,3),	NOLEVEL)	\
	SETFIELD(BIT(cockpit3Ddetail,COCK3D_SKYIMAGES),						IDC_CBO_REFLECTIONS,RESCOMBO(OFF,2),	NOLEVEL)	\
	SETFIELD(ADDBIT(hardwareconfig,HW_FLUFFYCLOUDS,HW_WEATHEREFFECTS),	IDC_CBO_WEATHER,RESCOMBO(WEATHER_OFF,2),		NOLEVEL)	\

int	ironlevels;

#if BOB_LINUX
static int g_bobMapResW[64], g_bobMapResH[64], g_bobMapResN = 0;
#endif

BOOL CSDetail::OnInitDialog()
{

#define	SG2C_DISPLAY	setlevel
#include "SG2COMBO.H"
	
	CDialog::OnInitDialog();

	if (_DPlay.PlayerCreated)
	{
		_DPlay.SendStatusChange(DPlay::CPS_PREFS);
	}

	if (RFullPanelDial::gamestate!=RFullPanelDial::TITLE)
		_Replay.prefscheck=true;
	
	if (Save_Data.desiredfps<5) Save_Data.desiredfps=20;

	UIDrivers uiDrivers;
	UIModes uiModes;
	int selected;
	CRCombo* combo;
	CString temp;
	CLib3D *g_lpLib3d;

	g_lpLib3d=Master_3d.g_lpLib3d;

	uiDrivers.size=sizeof(UIDrivers);
	g_lpLib3d->GetDrivers(uiDrivers);
	
	combo=GETDLGITEM(IDC_CBO_DISPLAYDRIVERS);

	selected = 0;
	for (int i=0;i<uiDrivers.numDrivers;i++)
	{
		if (uiDrivers.driver[i].hDriver==Save_Data.hDriver)
			selected=i;
		combo->AddString((LPCTSTR)uiDrivers.driver[i].name);
	}
	combo->SetIndex(selected);

	uiModes.size=sizeof(UIModes);
	g_lpLib3d->GetModes(uiDrivers.driver[selected].hDriver,uiModes);

	combo=GETDLGITEM(IDC_CBO_RESOLUTIONS);

	selected=0;
	int i; for (i=0;i<uiModes.numModes;i++)
	{
		if (uiModes.mode[i].hMode==Save_Data.hMode)
		{
			selected=i;
		}
		char rezStr[64];
		sprintf(rezStr,"%d x %d x %d",uiModes.mode[i].width,uiModes.mode[i].height,uiModes.mode[i].bpp);
		combo->AddString(rezStr);
	}
	combo->SetIndex(selected);

#if BOB_LINUX
	{
		CRCombo* mapcombo = (CRCombo*)GetDlgItem(IDC_CBO_MAPSCREEN);
		if (mapcombo) {
			mapcombo->Clear();
			int msel = 0;
			g_bobMapResN = 0;
			for (int k = 0; k < uiModes.numModes && k < 64; k++) {
				char s[64];
				sprintf(s, "%d x %d x %d", uiModes.mode[k].width, uiModes.mode[k].height, uiModes.mode[k].bpp);
				mapcombo->AddString(s);
				g_bobMapResW[g_bobMapResN] = uiModes.mode[k].width;
				g_bobMapResH[g_bobMapResN] = uiModes.mode[k].height;
				g_bobMapResN++;
				if (Save_Data.ui_horizontalres[SaveData::UIR_MAP] == uiModes.mode[k].width) msel = k;
			}
			mapcombo->SetIndex(msel);
		}
	}
#endif

	OPTIONS
	ThreeDeePref_Timer=SetTimer(DPlay::TIMER_PREFS3D,0,NULL);

	if	(		(RFullPanelDial::incomms)
			&&	(_DPlay.UIPlayerType==DPlay::PLAYER_GUEST)
		)
	{
		combo=GETDLGITEM(IDC_CBO_WEATHER);
		combo->SetEnabled(false);
	}
	else
	{
		combo=GETDLGITEM(IDC_CBO_WEATHER);
		combo->SetEnabled(true);
	}
	return TRUE;
}


#define	SG2C_WRITEBACK
#include "SG2COMBO.H"

void CSDetail::OnClose()
{
	OPTIONS	
	CDialog::OnClose();
}

void CSDetail::OnDestroy()
{
	KillTimer(ThreeDeePref_Timer);
	CDialog::OnDestroy();
}

void CSDetail::PreDestroyPanel()
{
	UIDrivers	uiDrivers;
	UIModes		uiModes;
	int			selected;
	CLib3D		*g_lpLib3d;
 	CRCombo		*combo;

	OPTIONS


	g_lpLib3d=Master_3d.g_lpLib3d;
	uiDrivers.size=sizeof(UIDrivers);
	g_lpLib3d->GetDrivers(uiDrivers);

	combo=GETDLGITEM(IDC_CBO_DISPLAYDRIVERS);
	selected=combo->GetIndex();
	Save_Data.hDriver=uiDrivers.driver[selected].hDriver;

	uiModes.size=sizeof(UIModes);
	g_lpLib3d->GetModes(Save_Data.hDriver,uiModes);

 	combo=GETDLGITEM(IDC_CBO_RESOLUTIONS);
	selected=combo->GetIndex();
	Save_Data.hMode=uiModes.mode[selected].hMode;

}

#define SG2C_CLEANUP
#include "SG2COMBO.H"

void CSDetail::OnTimer(UINT nIDEvent) 
{
	if (nIDEvent==ThreeDeePref_Timer && _DPlay.PlayerCreated)
	{
		_DPlay.UIUpdateMainSheet();
	}
	
	CDialog::OnTimer(nIDEvent);
}

BEGIN_EVENTSINK_MAP(CSDetail, CDialog)
	ON_EVENT(CSDetail, IDC_CBO_DISPLAYDRIVERS, 1 , OnTextChangedCboDisplaydrivers, VTS_BSTR VTS_I2)
#if BOB_LINUX
	ON_EVENT(CSDetail, IDC_CBO_MAPSCREEN, 1 , OnTextChangedCboMapscreen, VTS_BSTR VTS_I2)
#endif
END_EVENTSINK_MAP()

#if BOB_LINUX
void CSDetail::OnTextChangedCboMapscreen(LPCTSTR, short index)
{
	if (index < 0 || index >= g_bobMapResN) return;
	Save_Data.ui_horizontalres[SaveData::UIR_MAP] = (SWord)g_bobMapResW[index];
	fprintf(stderr, "[campres] Campaign Resolution -> %d x %d (UIR_MAP=%d)\n",
		g_bobMapResW[index], g_bobMapResH[index],
		(int)Save_Data.ui_horizontalres[SaveData::UIR_MAP]);
}
#endif

void CSDetail::OnTextChangedCboDisplaydrivers(LPCTSTR text, short index)
{
	UIDrivers uiDrivers;
	UIModes uiModes;
	CLib3D *g_lpLib3d;
 	CRCombo *combo;
	int selected;

	g_lpLib3d=Master_3d.g_lpLib3d;

	combo=GETDLGITEM(IDC_CBO_DISPLAYDRIVERS);
	selected=combo->GetIndex();

	uiDrivers.size=sizeof(UIDrivers);
	g_lpLib3d->GetDrivers(uiDrivers);

	uiModes.size=sizeof(UIModes);
	HRESULT err = g_lpLib3d->GetModes(uiDrivers.driver[selected].hDriver,uiModes);

 	combo=GETDLGITEM(IDC_CBO_RESOLUTIONS);
 	combo->Clear();

	for (int i=0;i<uiModes.numModes;i++)
	{
		char rezStr[64];
		sprintf(rezStr,"%d x %d",uiModes.mode[i].width,uiModes.mode[i].height);
		combo->AddString((LPCTSTR)rezStr);
	}
	combo->SetIndex(0);

}

char* COverlay::LdStr(SLong resID)
{
	char* retval;
	CString str;
	str.LoadString(resID);
	const char* tmp=LPCTSTR(str);
	retval=new char[strlen(tmp)+1];
	strcpy(retval,tmp);
	return retval;
}

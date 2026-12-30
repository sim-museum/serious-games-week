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
#include "WEATHER.H"

#ifdef _DEBUG
#ifndef THIS_FILE_DEFINED
#undef THIS_FILE
static char THIS_FILE[] = __FILE__;
#endif
#endif

CWeather::CWeather(CWnd* pParent )
	: RowanDialog(CWeather::IDD, pParent)
{
}


void CWeather::DoDataExchange(CDataExchange* pDX)
{
	CDialog::DoDataExchange(pDX);
	DDX_Control(pDX,IDC_RSTATICCTRL2,m_IDC_RSTATICCTRL2);
	DDX_Control(pDX,IDC_CONDITIONS,m_IDC_CONDITIONS);
	DDX_Control(pDX,IDC_RSTATICCTRL4,m_IDC_RSTATICCTRL4);
	DDX_Control(pDX,IDC_CONTRAIL_BASE,m_IDC_CONTRAIL_BASE);
	DDX_Control(pDX,IDC_VISIBILITY,m_IDC_VISIBILITY);
	DDX_Control(pDX,IDC_CONTRAIL_TOP,m_IDC_CONTRAIL_TOP);
	DDX_Control(pDX,IDC_WINDSPEED0,m_IDC_WINDSPEED0);
	DDX_Control(pDX,IDC_WINDDIRECTION0,m_IDC_WINDDIRECTION0);
	DDX_Control(pDX,IDC_RSTATICCTRL10,m_IDC_RSTATICCTRL10);
	DDX_Control(pDX,IDC_RSTATICCTRL11,m_IDC_RSTATICCTRL11);
	DDX_Control(pDX,IDC_RSTATICCTRL12,m_IDC_RSTATICCTRL12);
	DDX_Control(pDX,IDC_RSTATICCTRL25,m_IDC_RSTATICCTRL25);
	DDX_Control(pDX,IDC_RSTATICCTRL26,m_IDC_RSTATICCTRL26);
	DDX_Control(pDX,IDC_TEMP,m_IDC_TEMP);
	DDX_Control(pDX,IDC_TEMPERATURE,m_IDC_TEMPERATURE);
	DDX_Control(pDX,IDC_RSTATICCTRL24,m_IDC_RSTATICCTRL24);
	DDX_Control(pDX,IDC_PRESSURE,m_IDC_PRESSURE);
	DDX_Control(pDX,IDC_RSTATICCTRL47,m_IDC_RSTATICCTRL47);
	DDX_Control(pDX,IDC_CLOUDLAYER,m_IDC_CLOUDLAYER);
	DDX_Control(pDX,IDC_RSTATICCTRL48,m_IDC_RSTATICCTRL48);
	DDX_Control(pDX,IDC_WINDSPEED1,m_IDC_WINDSPEED1);
	DDX_Control(pDX,IDC_WINDDIRECTION1,m_IDC_WINDDIRECTION1);
	DDX_Control(pDX,IDC_RSTATICCTRL49,m_IDC_RSTATICCTRL49);
	DDX_Control(pDX,IDC_RSTATICCTRL50,m_IDC_RSTATICCTRL50);
	DDX_Control(pDX,IDC_RSTATICCTRL51,m_IDC_RSTATICCTRL51);
	DDX_Control(pDX,IDC_RSTATICCTRL3,m_IDC_RSTATICCTRL3);
	DDX_Control(pDX,IDC_GUSTS,m_IDC_GUSTS);
	DDX_Control(pDX,IDC_RSTATICCTRL7,m_IDC_RSTATICCTRL7);
	DDX_Control(pDX,IDC_SPECIALNOTES,m_IDC_SPECIALNOTES);
	DDX_Control(pDX, IDC_CLOUD_0, m_IDC_CLOUD_0);
	DDX_Control(pDX, IDC_CLOUD_1, m_IDC_CLOUD_1);
	DDX_Control(pDX, IDC_CLOUD_2, m_IDC_CLOUD_2);
}


BEGIN_MESSAGE_MAP(CWeather, CDialog)
END_MESSAGE_MAP()

static void bobWeatherValues(CString v[11])
{
	if (!Node_Data.GotBadWeatherPeriod())
	{
		bool layerpresent = false;
		int index = 0;
		SLong lowalt = 0x7ffffff;
		for (int i =0; i < 3; i++)
		{
			if (MMC.Sky.Layer[i].Cover >= 32)
			{
				layerpresent = true;
				if (MMC.Sky.Layer[i].AltBase < lowalt)
					lowalt = MMC.Sky.Layer[i].AltBase;
				int alt= (MMC.Sky.Layer[i].AltBase*10)/Save_Data.alt.mediummm;
				alt = 100*((alt + 50)/100);
				v[3 + index++] = CSprintf("%i%s (%i/8)", alt,(LPCTSTR)LoadResString(Save_Data.alt.mediumabbr), MMC.Sky.Layer[i].Cover/32);
			}
		}
		if (!layerpresent)
			v[3 + index++] = RESSTRING(NONE);
		for (; index < 3; index++)
			v[3 + index] = "";
		if (layerpresent)
		{
			if ( lowalt < FT_5000)
				v[0] = RESSTRING(OVERCAST);
			else if ( lowalt < FT_10000)
				v[0] = RESSTRING(LOWCLOUD);
			else
				v[0] = RESSTRING(CLOUDY);
		}else
		{
			if (MMC.Sky.FluffyCloud.Cover > 32)
				v[0] = RESSTRING(PATCHYCLOUD);
			else
				v[0] = RESSTRING(L_CLEAR);
		}
		int mag = MMC.Sky.MaxMagnitude;
		if (mag > 2)
			mag = 2;
		v[10] = RESLIST(LIGHT,mag);
		int t = MMC.Sky.Temp0 - 272.65;
		v[1] = CSprintf("%i", t);
		int p = (MMC.Sky.Press0 + 0.5);
		v[2] = CSprintf("%i", p);
		v[6] = CSprintf("%i", (int)MMC.Sky.wind0);
		v[7] = CSprintf("%i", (int)MMC.Sky.dir0);
		v[8] = CSprintf("%i", (int)MMC.Sky.windalt);
		v[9] = CSprintf("%i", (int)MMC.Sky.diralt);
	}
	else
	{
		v[3] = CSprintf("%i%s (%i/8)", 1000,(LPCTSTR)LoadResString(Save_Data.alt.mediumabbr), 7);
		v[4] = v[5] = "";
		v[0] = RESSTRING(OVERCAST);
		v[10] = RESLIST(LIGHT,2);
		v[1] = CSprintf("%i", 10);
		v[2] = CSprintf("%i", 970);
		v[6] = CSprintf("%i", 25);
		v[7] = CSprintf("%i", (int)MMC.Sky.dir0);
		v[8] = CSprintf("%i", 45);
		v[9] = CSprintf("%i", (int)MMC.Sky.diralt);
	}
}

BOOL CWeather::OnInitDialog() 
{
	CDialog::OnInitDialog();
	CString v[11];
	bobWeatherValues(v);
	GETDLGITEM(IDC_CONDITIONS)->SetString(v[0]);
	GETDLGITEM(IDC_TEMPERATURE)->SetString(v[1]);
	GETDLGITEM(IDC_PRESSURE)->SetString(v[2]);
	for (int index = 0; index < 3; index++)
		GETDLGITEM(IDC_CLOUD_0+index)->SetString(v[3 + index]);
	GETDLGITEM(IDC_WINDSPEED0)->SetString(v[6]);
	GETDLGITEM(IDC_WINDDIRECTION0)->SetString(v[7]);
	GETDLGITEM(IDC_WINDSPEED1)->SetString(v[8]);
	GETDLGITEM(IDC_WINDDIRECTION1)->SetString(v[9]);
	GETDLGITEM(IDC_GUSTS)->SetString(v[10]);
#if defined(BOB_LINUX)
	if (!getenv("BOB_WEATHER_OLDLABELS")) {
		GETDLGITEM(IDC_RSTATICCTRL2)->SetString("Conditions");
		GETDLGITEM(IDC_TEMP)->SetString("Temperature, C");
		GETDLGITEM(IDC_RSTATICCTRL24)->SetString("Pressure, mb");
		GETDLGITEM(IDC_RSTATICCTRL47)->SetString("Cloud Base");
		GETDLGITEM(IDC_RSTATICCTRL12)->SetString("");
	}
	BobScrOpen();
#endif
	return TRUE;
}

#if defined(BOB_LINUX)
#include "BOBSCRMAP.H"
static int g_bobWeatherOpen = 0;
static int bobWeatherAlive(void) { return g_bobWeatherOpen && MainToolBar().LoggedChild(CMainToolbar::WEATHER) != NULL; }
static void bobWeatherEvent(void) { std::string k = bob_scr_event_str("kind"); if (k != "tab") bsLog("weather: event ignored (the screen is read only)", k); }
static void bobWeatherClose(void)
{
	bsLog("weather: closed by the player -> the toolbar's own close", "");
	g_bobWeatherOpen = 0;
	if (MainToolBar().LoggedChild(CMainToolbar::WEATHER)) MainToolBar().CloseLoggedChild(CMainToolbar::WEATHER);
}
static std::string bobWeatherJson(void)
{
	CString v[11];
	bobWeatherValues(v);
	BobScrTbl t;
	t.begin(RFullPanelDial::gameside == RFullPanelDial::SIDE_LW ? "lw" : "raf", "Weather", bsS(GetDateName((int)MMC.currdate, DATE_LONG)).c_str(),
	        "Today's weather over the Channel, as the game's own weather box gives it.", false);
	std::vector<std::pair<std::string, std::string> > c;
	c.push_back(std::make_pair("item", "Weather")); c.push_back(std::make_pair("value", "Value"));
	t.tab("", c, std::vector<bool>(2, false));
	const char* lbl[11] = { "Conditions", "Temperature, C", "Pressure, mb", "Cloud base, layer 1 (cover)", "Cloud base, layer 2 (cover)", "Cloud base, layer 3 (cover)",
	                        "Wind at sea level, knots", "Wind at sea level, direction (deg)", "Wind at 20,000 ft, knots", "Wind at 20,000 ft, direction (deg)", "Gusts" };
	for (int i = 0; i < 6; i++) {
		if (i >= 4 && v[i].IsEmpty()) continue;
		std::vector<std::string> cells;
		cells.push_back(lbl[i]); cells.push_back(bsS(v[i]));
		t.row(i, cells);
	}
	return t.end();
}
void CWeather::BobScrOpen()
{
	if (!bob_scr_wanted() || m_pView->m_currentpage != 0 || !bob_scr_listed("weather")) return;
	std::string j = bobWeatherJson();
	g_bobWeatherOpen = 1;
	if (bob_scr_open_live("weather", j, bobWeatherClose, bobWeatherEvent, bobWeatherJson, bobWeatherAlive))
		bsLog("weather: sent", bsI((long)j.size()) + " bytes");
	else
		g_bobWeatherOpen = 0;
}
#endif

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

#include "MAINFRM.H"
#include "MIGDOC.H"
#include "MIGVIEW.H"
#include "RDEMPTYD.H"
#include	"STUB3D.H"
#include "GAMESET.H"
#include "LISTBX.H"
#include "MONOTXT.H"
#include "UIICONS.H"
#include "OVERLAY.H"
#if BOB_LINUX
extern "C" int bob_qm_mp_seats(int, int);
extern "C" void bob_qm_mp_seat_types(int, int, char*, int);
#endif

#ifdef _DEBUG
#ifndef	THIS_FILE_DEFINED
#undef THIS_FILE
static char THIS_FILE[] = __FILE__;
#endif
#endif

BEGIN_MESSAGE_MAP(CMIGApp, CWinApp)
END_MESSAGE_MAP()

CMIGApp::CMIGApp()
{
	resourceInst=NULL;
	oldhelppath=m_pszHelpFilePath;

}

GameSettings gameSettings;

class RCommandLineInfo:public CCommandLineInfo
{
public:
	GameSettings m_gameSettings;
	RCommandLineInfo() {};
	~RCommandLineInfo() {}
	void ParseParam( LPCTSTR lpszParam, BOOL bFlag, BOOL bLast );
};

void RCommandLineInfo::ParseParam( LPCTSTR lpszParam, BOOL bFlag, BOOL bLast )
{	char* dummy;
	if (bFlag)
	{
		if (stricmp(lpszParam,"BORDER")==0)
		{
			m_gameSettings.m_bBorder=true;
		}

		if (strnicmp(lpszParam, "DIAGS",strlen("DIAGS"))==0  )
		{
			m_gameSettings.m_bDoTimerDiags=true;

			if ( strlen( lpszParam ) != strlen( "DIAGS" ) )
			{
				m_gameSettings.m_dwTimerBufferSize=strtol( lpszParam+strlen("DIAGS"), &dummy, 10 ); 
			} else
			{
				m_gameSettings.m_dwTimerBufferSize=500;
			}
		} else if (strcmpi(lpszParam,"USE16")==0)
		{
			m_gameSettings.m_bUse16=true;
		}
		else if (strcmpi(lpszParam,"NOMEM")==0)
		{
			m_gameSettings.m_bBypassMemCheck=true;
		}
		else if (strcmpi(lpszParam,"WINDOWED")==0)
			m_gameSettings.m_bFullScreenMode=false;
		else if (strcmpi(lpszParam,"HOST")==0)
		{
			_DPlay.UIPlayerType=DPlay::PLAYER_HOST;
		}
		else if (strcmpi(lpszParam,"GUEST")==0)
		{
			_DPlay.UIPlayerType=DPlay::PLAYER_GUEST;
		}
		else if (*lpszParam=='0')
			Save_Data.minsbetweensavegame=strtol(lpszParam+1,&dummy,10);
		else CCommandLineInfo::ParseParam(lpszParam,bFlag,bLast);
	}
	else CCommandLineInfo::ParseParam(lpszParam,bFlag,bLast);
}

CMIGApp theApp;

#if BOB_LINUX
CWinApp* g_pBobApp = &theApp;
CWnd* g_pBobMainWnd = NULL;
extern "C" int bob_init_instance(void) { return theApp.InitInstance() ? 1 : 0; }
extern "C" int bob_run(void)           { return theApp.Run(); }
#endif

CFont* (g_AllFonts[MAXFONTS][4])={{NULL}};
CDC g_OffScreenDC;


enum	FontInitListFlags {
	FI_4VER=		0x40000000,
	FI_BOLDMASK=	0x0000ffff,
	FI_ITAL=		0x00100000,
	FI_UL=			0x00200000,
	FI_STRIKE=		0x00400000
};
enum	Fonts {
	FO_ARIAL=0,
	FO_FUSIONBOLD,
	FO_INTEL,
	FO_FC_GLAMOUR_BOLD,
	FO_COURIER,
};

const char*	Fontnames[]=
{
	"Arial",
	"Fusion Bold\nFusion\nArial Black\nArial",
	"Intel\nTimes New Roman\nTimes\nArial",
	"FC-Glamour-Bold\nFC-Glamour\nTimes New Roman Bold\nTimes New Roman\nTimes\nArial",
	"Courier New\nCourier\nArial",
};
CString	Fontcstrings[5];

static struct	FontInitList
{
	int		pointsize;
	Fonts  	fontname;
	int		flags;


} Font_Init_List[]=
{
#include "FONTLIST.H"
#include "QUICKPAR.H"
	{0}
};
int __stdcall EnumFontFamExProc(
  const LOGFONT *lpelfe,
  const TEXTMETRIC *lpntme,
  DWORD FontType,
  LPARAM lParam
)
{
	int* rv=(int*)lParam;
	*rv=true;
	return false;
}

int	LoadFontNamesAndGetCharset()
{
	CString loadtest;
	loadtest=RESSTRING(LANGUAGE_fdwCharSet);
	if (loadtest.IsEmpty() || loadtest[0]<'0' || loadtest[0]>'9')
		return DEFAULT_CHARSET;
	int	rv=0;
	for (int c=0;loadtest[c]>='0' && loadtest[c]<='9';c++)
		rv=rv*10+loadtest[c]-'0';
	for (int i=0;i<5;i++)
		Fontnames[i]=Fontcstrings[i]=RESSTRING(FONT1_ARIAL+i);
	return rv;
}
void ReleaseFontNames()
{
	for (int i=0;i<5;i++)
		Fontcstrings[i].Empty();
}
void CreatePointFont(CDC* pdc,int ind, int point,Fonts fontname,int flags,int charset)
{
	char charsetnamebuffer[30];
	const char*	testnames=Fontnames[fontname];
	LOGFONT testset;
	while (testnames)
	{
		const char* nextname=strchr(testnames,'\n');
		testset.lfCharSet=charset;
		testset.lfPitchAndFamily=0;
		strncpy(testset.lfFaceName,testnames,32);
		if (nextname)
			testset.lfFaceName[nextname-testnames]=0;
		int gotit=0;
		EnumFontFamiliesEx(*pdc,&testset,(void*)EnumFontFamExProc,(long)&gotit,0);
		if (gotit)
			break;
		testnames=nextname+1;
	};
	Fontnames[fontname]=testnames;
	const char* name=testnames;
	if (testnames)
		name=testset.lfFaceName;
	enum	{POINT2PIXMUL=2,POINT2PIXDIV=15};
	point*=-POINT2PIXMUL;
	int	weight=flags&FI_BOLDMASK;
	int	italics=(flags&FI_ITAL)?TRUE:FALSE;
	int	underline=(flags&FI_UL)?TRUE:FALSE;
	int	strikeout=(flags&FI_STRIKE)?TRUE:FALSE;
	g_AllFonts[ind][0]=new CFont;
	g_AllFonts[ind][0]->CreateFont(point/POINT2PIXDIV,0,	0,0,	weight,	italics,underline,strikeout,
						charset,OUT_DEFAULT_PRECIS,CLIP_CHARACTER_PRECIS,
						DEFAULT_QUALITY,DEFAULT_PITCH,
						name);
	if (flags&FI_4VER)
	{
		g_AllFonts[ind][3]=new CFont;
		g_AllFonts[ind][3]->CreateFont(point*2/POINT2PIXDIV,0,	0,0,	weight,	italics,underline,strikeout,
							charset,OUT_DEFAULT_PRECIS,CLIP_CHARACTER_PRECIS,
							DEFAULT_QUALITY,DEFAULT_PITCH,
							name);
		g_AllFonts[ind][1]=new CFont;
		g_AllFonts[ind][1]->CreateFont((point*4)/(3*POINT2PIXDIV),0,	0,0,	weight,	italics,underline,strikeout,
						charset,OUT_DEFAULT_PRECIS,CLIP_CHARACTER_PRECIS,
						DEFAULT_QUALITY,DEFAULT_PITCH,
						name);
		g_AllFonts[ind][2]=new CFont;
		g_AllFonts[ind][2]->CreateFont((point*5)/(3*POINT2PIXDIV),0,	0,0,	weight,	italics,underline,strikeout,
						charset,OUT_DEFAULT_PRECIS,CLIP_CHARACTER_PRECIS,
						DEFAULT_QUALITY,DEFAULT_PITCH,
						name);
	}
}


#if BOB_LINUX
void bob_launcher_settings_apply(const char* where);
void bob_qm_seed_from_env(void)
{
	const char* qix = getenv("BOB_QM_INDEX");
	int qi = qix ? atoi(qix) : 0;
	CSQuick1::currquickmiss=qi;
	CSQuick1::quickdef=CSQuick1::quickmissions[qi];
	QuickDef& q = CSQuick1::quickdef;
	if (getenv("BOB_QM_SIDE")) q.plside = atoi(getenv("BOB_QM_SIDE")) ? 1 : 0;
	if (getenv("BOB_QM_TARGET")) q.target = (UniqueID)strtol(getenv("BOB_QM_TARGET"), 0, 0);
	if (getenv("BOB_QM_TIME"))    q.time    = (char)atoi(getenv("BOB_QM_TIME"));
	if (getenv("BOB_QM_WEATHER")) q.weather = (char)atoi(getenv("BOB_QM_WEATHER"));
	fprintf(stderr,"[boot] QM: time=%d weather=%d (BOB_QM_TIME / BOB_QM_WEATHER override)\n",(int)q.time,(int)q.weather);
	if (!getenv("BOB_QM_NOAPPLY")) {
		SLong before = MMC.currtime;
		MMC.Sky.SetMissionDawnDusk(51, MMC.currdate, MMC.dawntime, MMC.dusktime);
		QuickParameters::SetWeather(q.weather);
		{
			int cb,ct,cc; if (getenv("BOB_QM_CLOUD") && sscanf(getenv("BOB_QM_CLOUD"),"%d,%d,%d",&cb,&ct,&cc)==3) {
				MMC.Sky.SetMissionClouds(FEET2CM(cb),FEET2CM(ct),(UByte)cc, 0,0,0, 0,0,0, 0,0,0);
				fprintf(stderr,"[boot] BOB_QM_CLOUD: one layer %d..%d ft cover %d\n",cb,ct,cc); } }
		QuickParameters::SetTime(q.time);
		fprintf(stderr,"[boot] QM: applied time index %d -> MMC.currtime %ld (was %ld), weather index %d\n",
		        (int)q.time,(long)MMC.currtime,(long)before,(int)q.weather);
	}
	if (getenv("BOB_QM_ACTYPE")) q.line[q.plside][q.plwave][q.plgrp].actype = atoi(getenv("BOB_QM_ACTYPE"));
	if (getenv("BOB_QM_OPPTYPE")) q.line[1 - q.plside][0][0].actype = atoi(getenv("BOB_QM_OPPTYPE"));
	MMC.playersquadron=q.line[q.plside][q.plwave][q.plgrp].actype;
	MMC.playeracnum=q.plac;
	fprintf(stderr,"[boot] QM: idx=%d title=%d plside=%d plwave=%d plgrp=%d plac=%d playersquadron=%d\n",
		qi,(int)q.titlename,(int)q.plside,(int)q.plwave,(int)q.plgrp,(int)q.plac,(int)MMC.playersquadron);
}
#endif


BOOL CMIGApp::InitInstance()
{

	TRACE0("InitInstance starting...\n");

	if (!RDialog::actscrw)
	{
		HKEY k;
		DWORD type;
		unsigned char buff[10];
		DWORD size=9;
		RegOpenKeyEx( 
				HKEY_CURRENT_USER,
				"Control Panel\\desktop\\WindowMetrics",
				0, KEY_ALL_ACCESS, &k);
		RegQueryValueEx(k,"ScrollWidth",NULL,&type,buff,&size);
		if (type==REG_SZ)
			RDialog::actscrw=atoi((char*)buff)/12;
		else
			RDialog::actscrw=*(int*)buff/12;
		size=9;
		RegQueryValueEx(k,"ScrollHeight",NULL,&type,buff,&size);
		if (type==REG_SZ)
			RDialog::actscrh=atoi((char*)buff)/12;
		else
			RDialog::actscrh=*(int*)buff/12;
		size=9;
		RegQueryValueEx(k,"ScrollWidth",NULL,&type,buff,&size);
		if (type==REG_SZ)
			RDialog::actscrw=atoi((char*)buff)/12;
		else
			RDialog::actscrw=*(int*)buff/12;
		size=9;
		RegCloseKey(k);
		RegOpenKeyEx( 
				HKEY_CURRENT_CONFIG,
				"Display\\Settings",
				0, KEY_ALL_ACCESS, &k);
		size=9;
		RegQueryValueEx(k,"DPILogicalX",NULL,&type,buff,&size);
		if (type==REG_SZ)
			RDialog::fontdpi=atoi((char*)buff);
		else
			RDialog::fontdpi=*(int*)buff;
		RegCloseKey(k);
	}

	if (!AfxOleInit())
	{
		AfxMessageBox((LPCSTR)(uintptr_t)IDP_OLE_INIT_FAILED);
		return FALSE;
	}

	AfxEnableControlContainer();

#ifdef _AFXDLL
	Enable3dControls();
#else
	Enable3dControlsStatic();
#endif

	SetRegistryKey(_T("Rowan Software Ltd"));				

	LoadStdProfileSettings(0);

	CSingleDocTemplate* pDocTemplate;
	pDocTemplate = new CSingleDocTemplate(
		IDR_MAINFRAME,
		RUNTIME_CLASS(CMIGDoc),
		RUNTIME_CLASS(CMainFrame),
		RUNTIME_CLASS(CMIGView));
	pDocTemplate->SetContainerInfo(IDR_CNTR_INPLACE);
	AddDocTemplate(pDocTemplate);

	RCommandLineInfo cmdInfo;
	ParseCommandLine(cmdInfo);

	gameSettings=cmdInfo.m_gameSettings;

	if (!ProcessShellCommand(cmdInfo))
		return FALSE;
#if BOB_LINUX
	if (m_pMainWnd == NULL)
		m_pMainWnd = new CMainFrame;
	{ extern CWnd* g_pBobMainWnd; g_pBobMainWnd = m_pMainWnd; }
	if (RDialog::m_pView == NULL) {
		CMIGView::CreateObject();
		if (RDialog::m_pView)
			RDialog::m_pView->m_currentpage = 1;
	}
	if (RDialog::m_pView)
		((CFrameWnd*)m_pMainWnd)->SetActiveView((CView*)RDialog::m_pView);
#endif

	m_pMainWnd->ModifyStyle(m_pMainWnd->GetStyle(),WS_THICKFRAME);
	m_pMainWnd->SetMenu(NULL);
	m_pMainWnd->SetWindowText(RESSTRING(BOB));
	m_pMainWnd->ShowWindow(SW_SHOWMAXIMIZED);


	Master_3d.Init(m_hInstance,m_pMainWnd->m_hWnd);

	char buffer[fileman::pathnamesize];
 	resourceInst = LoadLibrary(File_Man.NameNumberedFile(FIL_LANGRESOURCEDLL,buffer));
	if (resourceInst != NULL)
		AfxSetResourceHandle(resourceInst);
	else
		_Error.ReallyEmitSysErr("Can't find language file:\n%s\n",buffer);

	oldhelppath=m_pszHelpFilePath ;
	if (File_Man.existnumberedfile(FIL_LANGRESOURCEHELPTABSANDPANELS))
	{
		m_pszHelpFilePath =  File_Man.NameNumberedFile(FIL_LANGRESOURCEHELPTABSANDPANELS,helpfilepath);
		((CMainFrame*)(m_pMainWnd))->disablehelp=0;
	}
	else
	if (File_Man.existnumberedfile(FIL_LANGRESOURCEHELPPANELS))
	{
		m_pszHelpFilePath =  File_Man.NameNumberedFile(FIL_LANGRESOURCEHELPPANELS,helpfilepath);
		((CMainFrame*)(m_pMainWnd))->disablehelp=1;
	}
	else
	if (File_Man.existnumberedfile(FIL_LANGRESOURCEHELPSEPARATETABS)) 
	{
		m_pszHelpFilePath =  File_Man.NameNumberedFile(FIL_LANGRESOURCEHELPSEPARATETABS,helpfilepath);
		((CMainFrame*)(m_pMainWnd))->disablehelp=2;
	}
	else
	if (File_Man.existnumberedfile(FIL_LANGRESOURCEHELP)) 
	{
		m_pszHelpFilePath =  File_Man.NameNumberedFile(FIL_LANGRESOURCEHELP,helpfilepath);
		((CMainFrame*)(m_pMainWnd))->disablehelp=3;

	}
	CDC* pdc=m_pMainWnd->GetDC();
	g_OffScreenDC.CreateCompatibleDC(pdc);
	g_OffScreenDC.SetMapMode(MM_TEXT);

	int charset=LoadFontNamesAndGetCharset();
	OverLay.languagesetbyresources=charset;
	for (int i=0;Font_Init_List[i].pointsize;i++)
		CreatePointFont(pdc,i,Font_Init_List[i].pointsize,Font_Init_List[i].fontname,Font_Init_List[i].flags,charset);
	ReleaseFontNames();
	IconDescUI::LoadInstances(*pdc,ICON_SET_1);
	m_pMainWnd->ReleaseDC(pdc);
	OverLay.FindLanguage();

	((CMainFrame*)(m_pMainWnd))->InitialiseSafe();
	m_pMainWnd->UpdateWindow();

#if BOB_LINUX
	if (getenv("BOB_FRONTEND") && !getenv("BOB_BOOT_FRONTEND")) {
		Save_Data.SetUnits();
		if (!getenv("BOB_NOINITPREFS")) {
			Save_Data.InitPreferences((intptr_t)Master_3d.winst);
			if (getenv("BOB_BILINEAR")) Save_Data.filtering = 1;
		}
		if (!getenv("BOB_NOCLOUDS")) {
			Save_Data.hardwareconfig |= HW_FLUFFYCLOUDS;
			Save_Data.hardwareconfig |= HW_WEATHEREFFECTS;
		}
		bob_launcher_settings_apply("frontend");
		if (const char* hud = getenv("BOB_HUD")) {
			if (hud[0] == '0') Save_Data.gamedifficulty%=GD_HUDINSTACTIVE; else Save_Data.gamedifficulty|=GD_HUDINSTACTIVE;
			fprintf(stderr,"[frontend] BOB_HUD=%s: HUD instruments %s\n", hud, hud[0] == '0' ? "off" : "on");
		}
		fprintf(stderr,"[frontend] device init (IntroSmackInit-equivalent): texQ=%d filtering=%d vol.sfx=%d ui res: first=%dx%d map=%d frag=%d (0 = the desktop)\n",
			(int)Save_Data.textureQuality,(int)Save_Data.filtering,(int)Save_Data.vol.sfx,
			(int)Save_Data.ui_horizontalres[SaveData::UIR_FIRST],(int)Save_Data.ui_horizontalres[SaveData::UIR_FIRSTH],
			(int)Save_Data.ui_horizontalres[SaveData::UIR_MAP],(int)Save_Data.ui_horizontalres[SaveData::UIR_FRAG]);
	}
#endif

	m_pMainWnd->DragAcceptFiles();

#if BOB_LINUX
	if (getenv("BOB_BOOT_FRONTEND")) {
		bool fullMission = getenv("BOB_OBJECT_VIEW") == NULL;
		fprintf(stderr, "[boot] new-campaign setup (scramble)...\n");
		Save_Data.SetUnits();
		bool initPrefs = !getenv("BOB_NOINITPREFS");
		if (initPrefs) {
			Save_Data.InitPreferences((intptr_t)Master_3d.winst);
			if (getenv("BOB_BILINEAR")) Save_Data.filtering = 1;
			fprintf(stderr,"[boot] R1.4: real init via SaveData::InitPreferences (default; BOB_NOINITPREFS reverts) -- texQ=%d filtering=%d vol.sfx=%d\n",
				(int)Save_Data.textureQuality,(int)Save_Data.filtering,(int)Save_Data.vol.sfx);
		}
		if (getenv("BOB_HUD") && atoi(getenv("BOB_HUD")) == 0 && getenv("BOB_HUD")[0] == '0') {
			Save_Data.gamedifficulty%=GD_HUDINSTACTIVE;
			fprintf(stderr,"[boot] BOB_HUD=0: HUD instruments off\n");
		} else if (getenv("BOB_HUD")) {
			Save_Data.gamedifficulty|=GD_HUDINSTACTIVE;
			fprintf(stderr,"[boot] BOB_HUD: HUD info bar (altitude/speed) enabled\n");
		}
		if (getenv("BOB_AUTOPADLOCK")) {
			if (atoi(getenv("BOB_AUTOPADLOCK"))) Save_Data.gamedifficulty|=GD_AUTOPADLOCKTOG; else Save_Data.gamedifficulty%=GD_AUTOPADLOCKTOG;
			fprintf(stderr,"[boot] BOB_AUTOPADLOCK=%d\n", atoi(getenv("BOB_AUTOPADLOCK")));
		}
		if (getenv("BOB_MIRROR")) {
			Save_Data.cockpit3Ddetail|=COCK3D_SKYIMAGES;
			fprintf(stderr,"[boot] BOB_MIRROR: reflections/mirror (COCK3D_SKYIMAGES) enabled\n");
		}
		Node_Data.BuildTargetTable();
		Node_Data.LoadCleanNodeTree();
		Miss_Man.currcampaignnum = MissMan::SCRAMBLECAMPAIGN;
		Miss_Man.camp = Miss_Man.campaigntable[MissMan::SCRAMBLECAMPAIGN];
		if (fullMission) {
			if (getenv("BOB_QM_LIST")) {
				for (int _qi = 0; CSQuick1::quickmissions[_qi].missionname != NULL; _qi++) {
					const QuickDef& _q = CSQuick1::quickmissions[_qi];
					const char* _t = LoadResString(_q.missionname);
					char _fam[128];
					{ const char* _f = LoadResString(_q.titlename); snprintf(_fam, sizeof _fam, "%s", _f ? _f : ""); }
					_t = LoadResString(_q.missionname);
					fprintf(stderr,"[qmlist] idx=%d plside=%d title=%d mission=%d actype=%d plac=%d family=\"%s\" \"%s\"\n",
					        _qi,(int)_q.plside,(int)_q.titlename,(int)_q.missionname,(int)_q.line[_q.plside][_q.plwave][_q.plgrp].actype,(int)_q.plac,_fam,_t?_t:"(null)");
					if (getenv("BOB_QM_SEATS")) {
						fprintf(stderr,"[qmseats] idx=%d raf=%d luf=%d\n",_qi,bob_qm_mp_seats(_qi,0),bob_qm_mp_seats(_qi,1));
						if (atoi(getenv("BOB_QM_SEATS")) >= 2) {
							char _r[160], _l[160];
							bob_qm_mp_seat_types(_qi, 0, _r, sizeof _r);
							bob_qm_mp_seat_types(_qi, 1, _l, sizeof _l);
							fprintf(stderr,"[qmtypes] idx=%d raf=\"%s\" luf=\"%s\"\n",_qi,_r,_l);
						}
					}
				}
				fflush(stderr);
				exit(0);
			}
			bob_qm_seed_from_env();
		}
		if (getenv("BOB_GROUNDSHADE")) {
			Save_Data.detail_3d|=DETAIL3D_GROUNDSHADING;
			fprintf(stderr,"[boot] BOB_GROUNDSHADE: ground shading (DETAIL3D_GROUNDSHADING) enabled\n");
		}
		if (!getenv("BOB_NOCLOUDS")) {
			Save_Data.hardwareconfig|=HW_FLUFFYCLOUDS;
			Save_Data.hardwareconfig|=HW_WEATHEREFFECTS;
			fprintf(stderr,"[boot] clouds: fluffy clouds + weather effects enabled (default; BOB_NOCLOUDS to disable)\n");
		}
		if (!initPrefs && !getenv("BOB_NOSOUND")) {
			Save_Data.vol.sfx = Save_Data.vol.engine = Save_Data.vol.anim = 100;
			Save_Data.vol.music = Save_Data.vol.rchat = Save_Data.vol.uisfx = Save_Data.vol.uiambient = 90;
			fprintf(stderr,"[boot] sound: volumes set 0..127 (sfx/engine/music/...); BOB_NOSOUND to disable\n");
		}
		if (getenv("BOB_NOSOUND")) {
			Save_Data.vol.sfx = Save_Data.vol.engine = Save_Data.vol.anim = 0;
			Save_Data.vol.music = Save_Data.vol.rchat = Save_Data.vol.uisfx = Save_Data.vol.uiambient = 0;
			fprintf(stderr,"[boot] BOB_NOSOUND: volumes zeroed\n");
		}
		if (getenv("BOB_TEXQ"))   Save_Data.textureQuality = atoi(getenv("BOB_TEXQ"));
		else if (!initPrefs)      Save_Data.textureQuality = 4;
		fprintf(stderr,"[boot] texture quality=%d (%s)\n",(int)Save_Data.textureQuality,
			getenv("BOB_TEXQ")?"BOB_TEXQ":(initPrefs?"InitPreferences":"legacy max"));
		if (getenv("BOB_FILTER")) { Save_Data.filtering = atoi(getenv("BOB_FILTER"));
			fprintf(stderr,"[boot] BOB_FILTER: Save_Data.filtering=%d\n",(int)Save_Data.filtering); }
		bob_launcher_settings_apply("boot");
		Persons4::StartUpMapWorld();
		{
			int nItems=0; int firstUid=-1;
			int sizeHist[16]={0}; int uidBySize[16]; for(int k=0;k<16;k++) uidBySize[k]=-1;
			long minX=0x7fffffffL,maxX=-0x7fffffffL,minZ=0x7fffffffL,maxZ=-0x7fffffffL;
			long hiY=-0x7fffffffL,hiX=0,hiZ=0; int hiUid=-1;
			for (int i=0;i<WorldStuff::PITEMTABLESIZE;i++)
				if (WorldStuff::pItem[i]!=NULL) {
					if (firstUid<0) firstUid=WorldStuff::pItem[i]->uniqueID.count;
					int sz=(int)WorldStuff::pItem[i]->Status.size;
					if (sz>=0 && sz<16) { sizeHist[sz]++; if(uidBySize[sz]<0) uidBySize[sz]=WorldStuff::pItem[i]->uniqueID.count; }
					long x=(long)WorldStuff::pItem[i]->World.X, y=(long)WorldStuff::pItem[i]->World.Y, z=(long)WorldStuff::pItem[i]->World.Z;
					if (x<minX)minX=x; if (x>maxX)maxX=x; if (z<minZ)minZ=z; if (z>maxZ)maxZ=z;
					if (y>hiY){hiY=y;hiX=x;hiZ=z;hiUid=WorldStuff::pItem[i]->uniqueID.count;}
					nItems++;
				}
			fprintf(stderr, "[boot] map items: %d firstUid=%d\n", nItems, firstUid);
			fprintf(stderr, "[boot] item extent: X[%ld..%ld] Z[%ld..%ld] centre=(%ld,%ld)\n", minX,maxX,minZ,maxZ,(minX+maxX)/2,(minZ+maxZ)/2);
			fprintf(stderr, "[boot] highest item: uid=%d World=(%ld,%ld,%ld)\n", hiUid,hiX,hiY,hiZ);
			for (int k=0;k<16;k++) if(sizeHist[k]) fprintf(stderr,"[boot]   size[%d]: %d items\n",k,sizeHist[k]);
			if (uidBySize[12]>=0) firstUid=uidBySize[12];
			else if (uidBySize[11]>=0) firstUid=uidBySize[11];
			const char* ov = getenv("BOB_VIEW_UID");
			if (ov) firstUid = atoi(ov);
			if (firstUid>=0) {
				fprintf(stderr, "[boot] InitViewFromMap(uid=%d)\n", firstUid);
				Persons4::InitViewFromMap((UniqueID)firstUid);
			}
		}
		for (int i=0;i<Master_3d.NUM_EVENTS;i++)
			if (!Master_3d.htable[i]) Master_3d.htable[i]=CreateEvent(0,0,0,0);
		Inst3d* inst; bool viewFlag;
		if (fullMission) {
			fprintf(stderr, "[boot] world ready; creating View3d (FULL mission / LoadSetPiece)...\n");
			inst = new Inst3d();
			viewFlag = false;
		} else {
			fprintf(stderr, "[boot] world ready; creating View3d (object-view path)...\n");
			inst = new Inst3d(true);
			viewFlag = true;
		}
		View3d* view = new View3d(inst, m_pMainWnd->m_hWnd, m_pMainWnd);
		view->MakeInteractive(WinMode::WIN, *(CRect*)NULL, viewFlag, true);
		if (fullMission && !getenv("BOB_CAM_X")) inst->Paused(FALSE);
		fprintf(stderr, "[boot] View3d interactive; draw thread running\n");
	}
#endif

	return TRUE;
}

int CMIGApp::ExitInstance() 
{

	return CWinApp::ExitInstance();
}
CMIGApp::~CMIGApp()
{

	m_pszHelpFilePath= oldhelppath;
    if (resourceInst != NULL)
        FreeLibrary(resourceInst);
}

int CMIGApp::Run() 
{	
	TRACE0("MessageLoop starting...\n");
	for (int i=0;i<Master_3d.NUM_EVENTS;i++)
		if (!Master_3d.htable[i])
			Master_3d.htable[i]=CreateEvent(0,0,0,0);

	if (m_pMainWnd == NULL && AfxOleGetUserCtrl())
	{
		TRACE0("Warning: m_pMainWnd is NULL in CWinApp::Run - quitting application.\n");
		AfxPostQuitMessage(0);
	}

 	ASSERT_VALID(this);
	BOOL bIdle = TRUE;
	LONG lIdleCount = 0;

#if BOB_LINUX
	extern int bob_process_flight_close(void);
#endif
	for (;;)
	{
#if BOB_LINUX
		if (getenv("BOB_FRONTEND")) bob_process_flight_close();
		if (bob_quit_requested()) {
			TRACE0("MessageLoop exitting (quit requested)...\n");
			fprintf(stderr, "[quit] leaving CMIGApp::Run -> ExitInstance()\n"); fflush(stderr);
			return ExitInstance();
		}
#endif

		int result;
		ULong t;;
		if (Inst3d::InThe3D()||!bIdle)
		{
			result=MsgWaitForMultipleObjects(Mast3d::NUM_EVENTS,Master_3d.htable,FALSE,INFINITE,QS_ALLINPUT);
		}
		else
		{
			result=MsgWaitForMultipleObjects(Mast3d::NUM_EVENTS,Master_3d.htable,FALSE,0,QS_ALLINPUT);
		}
		switch (result)
		{
		case WAIT_OBJECT_0+Mast3d::EVENT_KEYS:
			Inst3d::OnKeyInput();

			break;
		case WAIT_OBJECT_0+Mast3d::EVENT_MOUSE:
			break;

		case WAIT_OBJECT_0+Mast3d::EVENT_AGGREGATOR:
			break;

		case WAIT_OBJECT_0+Mast3d::NUM_EVENTS:
			while (::PeekMessage(&m_msgCur, NULL, NULL, NULL, PM_NOREMOVE))
			{
				bool fIn3d=Inst3d::InThe3D();
				if ((Rtestsh1::tempblockkeys || fIn3d) && m_msgCur.message>=WM_KEYFIRST &&  m_msgCur.message<=WM_KEYLAST)
				{
					while (::PeekMessage(&m_msgCur, NULL, WM_KEYFIRST, WM_KEYLAST,PM_REMOVE))
					{}
				}
				else
				{

					if (!PumpMessage())
					{
						TRACE0("MessageLoop exitting...\n");
						return ExitInstance();
					}
				}
			}
			if (IsIdleMessage(&m_msgCur))
			{
				lIdleCount = 0;
			}
			bIdle = TRUE;
			break;
		default:
			RDialog::m_moving=false;
			if (!OnIdle(lIdleCount++))
			{
				bIdle = FALSE;
			}
			else
				NOP;
		}
	}

	ASSERT(FALSE);
}




#if BOB_LINUX
extern "C" void bob_frontend_tick(void);
#endif
BOOL CMIGApp::OnIdle(LONG lCount)
{
#if BOB_LINUX
	if (getenv("BOB_FRONTEND")) bob_frontend_tick();
#endif
	if (CWinApp::OnIdle(lCount))
		return TRUE;
    if (RDialog::m_pView->m_currentpage==0)
		if (RDialog::m_pView->m_mapdlg.InvalidateAnotherItem())
			return TRUE;
		else
			return FALSE;
	else
		return FALSE;

}

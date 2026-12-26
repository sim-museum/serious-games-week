#ifndef	OVERLAY_Included
#define	OVERLAY_Included

#include "LANDSCAP.H"

#define	DEFAULT_OVERLAY 0

#ifndef	NDEBUG
#define	MaxNames	128
#else
#define	MaxNames	32
#endif

struct	AcNameTable
{
	SWord	x,y;
	ULong	colour;
	char	text[64];
};

struct ICON;
class MESSAGE_STRUC;
class R3DVERTEX;

#define INFOLINESMAX 3

#ifndef LIB3D_Included
class SVertex;
typedef SVertex Lib3DPoint;
#endif

struct GameSettings;

struct MapScr;

enum Key {	SEL_1,		SEL_2,	SEL_3,	SEL_4,		
			SEL_5,		SEL_6,	SEL_7,	SEL_8,		
			SEL_9,		SEL_0,	SEL_PLUS,
			SEL_MINUS,	SEL_ENTER,	SEL_ESC,
			SEL_UP,		SEL_DN,		SEL_LFT,	
			SEL_RGT,	SEL_PAUSE,	SEL_QUIT,
			SEL_BLANK,	SEL_EOL,
			SEL_NONE};

enum KeyFlags {	KF_NULL=0,
				KF_PAUSEON=1<<4,
				KF_PAUSEOFF=2<<4,
				KF_ACCELON=4<<4,
				KF_ACCELOFF=8<<4,
				KF_SLOWACCEL=1,
				KF_FASTACCEL=12,
				KF_BESTACCEL=15,
				KF_FLAGMASK=KF_PAUSEON+KF_PAUSEOFF+KF_ACCELON+KF_ACCELOFF,
				KF_ACCELFRAMESMASK=~KF_FLAGMASK
			};

struct IconEntry
{
	UWord imageMapNo;
	UWord x,y,w,h;
};

struct FRect
{
	Float top,bottom,left,right;
};

struct MapScr
{
	enum {	SCALE_NULL=0,

			SCALE_GRIDORIGIN=1,

			SCALE_GRIDELEMENTS=2,

			JUSTIFY_CENTRE_SX=4,

			JUSTIFY_CENTRE_SY=8,

			SCALE_GRIDWH=16,

			SCALE_GRIDOFFSETS=32,

			SCALE_DOUBLEIFGT800=64,

			SCALE_DYNAMICSIZE=128,

			FLAG_MOUSEOVERHI=256
		};

	typedef Key (__cdecl MapScr::*InitRtnPtr) (void);
	typedef MapScr* (__cdecl MapScr::*SelRtnPtr) (UByte&,Key);
	typedef void (__cdecl MapScr::*ExtraRtnPtr) (void);
	typedef Key InitRtn (void);
	typedef MapScr* SelRtn (UByte&,Key);
	typedef void ExtraRtn (void);

	UWord 	gridFlags;
	UWord 	windowLeft,
			windowTop;

	UWord 	windowWidth,
			windowHeight;

	UWord 	gridXOffset,
			gridYOffset;

	ULong 	wipeColour,
			textColour,
			hilightColour;

	UWord 	columnWidth,
			rowHeight;

	UByte 	numColumns,
			numRows;

	UWord 	highTimer;

	InitRtnPtr initRtn;

	ExtraRtnPtr extraRtn;

	struct OptionList
	{
		UWord resID;
		UByte resIDOffset;
		UByte key;
		SelRtnPtr selRtn;
	}
	optionList[32];

	InitRtn FirstMapInit,
			AccelMapInit,
			WaypointMapInit,
			RadioMapInit,
			CommsMsgMapInit,
			CommsRecipientMapInit,
			CommsMsgOrdersInit,
			CommsRecipientOrdersInit,
			ReplayScreenInit,
			CommsDialogInit,
			Orders3DInit,
			CommsTextInit,
			UserMsgInit,
			UserOptionsInit,
			MapViewScreenInit,
			ContinueQuitInit,
			UserOptsMapInit;

	SelRtn 	SelectFromFirstMap,
			SelectFromAccelMap,
			SelectFromWaypointMap,
			SelectFromRadioMap,
			SelectFromCommsMsgOrders,
			SelectFromCommsRecipientOrders,
			SelectFromReplayScreen,
			SelectFromCommsDialog,
			
			SelectCommsChat,
			SelectFrom3DOrders,
			SelectFromUserMsg,
			SelectFromUserOptions,
			SelectFromMapViewScreen,
			SelectFromContinueQuit,
			SelectFromUserOptsMap;

	ExtraRtn	UpdateMessageDisplay,
				UpdateWaypointDisplay,
				HandleUpDnLftRgtToggleKeys,
				ShowPositionIndicators,
				CommsTextUpdateDisplay,
				TimeLimitedDisplay,
				DisplayTargName;

	void	ShowItemIcons(bool);
	void	ShowItemIconsZoomed(bool);

};

#define MSBlankLine {0,0xFF,SEL_BLANK,NULL}
#define MSListEnd {0,0xFF,SEL_EOL,NULL}
#define MSEscapeLine(p1) {0,0xFF,SEL_ESC,(p1)}
#define MSAltXLine(p1) {0,0xFF,SEL_QUIT,(p1)}
#define MSPauseLine(p1) {0,0xFF,SEL_PAUSE,(p1)}
class	DecisionAI;
typedef struct 	ImageMap_Desc
				ImageMapDesc,
				*ImageMapDescPtr;
class	ViewPoint;
class CString;
enum	Colour : int;
class __declspec(dllimport) CLib3D;

struct	ScreenShot
{
	UByte**	framebuffer;
	int		currframe,maxframe;
	int		minframetime,maxfametime;
	int		angledelta,pixeldelta,currpixeloffset;
	struct	tagBITMAPINFOHEADER*	screenformat;
	int		headersize;
	CON		ScreenShot();
	bool	SaveScreenShot(CLib3D* g_lpLib3d);
	bool	SaveVideoStream(CLib3D* g_lpLib3d);
	bool	VideoShot(CLib3D* g_lpLib3d);

};
struct 	ImageMap_Desc;
typedef ImageMap_Desc
				ImageMapDesc,
				*ImageMapDescPtr;

class COverlay
{
private:
	int		lastArtHorizOffset;
	float cheatBoxX;
	float cheatBoxY;
	float cheatBoxZ;
	float cheatBoxScale;

#ifndef	NDEBUG
	char	diagnosticstring[256];

	float cheatBox2X;
	float cheatBox2Y;
	float cheatBox2Z;
#endif
	bool refreshLandscape;

public:
	void	SetPossibleLandscapeResfresh(void) { refreshLandscape = true; }
	void	DoPossibleLandscapeRefresh(void)
	{
		if ( refreshLandscape )
		{
			refreshLandscape = false;
			Land_Scape.PossibleTeleport();
		}
	}
#ifndef	NDEBUG
	void	Diagnostic(char*);
#endif
	void CancelAccel();
	void SetupCheatBox( void );
	volatile	int	accelcountdown;
	SWord	viewee_x,viewtype_x,viewrange_x,viewalt_x,viewbrg_x;
	bool	fTwoLines;

	bool		doInteractiveCockpit;

	AcNameTable	NameTable[MaxNames];
	int			nameTableCnt;

	struct ScrollyText
	{
		enum State {
			WaitingToScroll=0,
			ScrollingToEnd,
			WaitingToScrollBack,
			ScrollingToFront
		};
		enum TimerValues {
			WaitToScrollTime=2*100,
			ScrollToEndTime=10*100,
			WaitToScrollBackTime=WaitToScrollTime,
			ScrollToFrontTime=ScrollToEndTime
		};

		SWord timer;
		SWord index;
		SWord targetIndex;
		State state;

		ScrollyText(SWord ti=0):timer(WaitToScrollTime),index(0),state(WaitingToScroll),targetIndex(ti) {}
		SWord CharsToShuffle(SWord ft) 
		{
			if (!targetIndex) return 0;
			SLong toGo;
			toGo=(state==ScrollingToEnd)?targetIndex-index:index;
			if (toGo)
			{
				toGo=toGo*SLong(ft)/SLong(timer);
				if (!toGo) toGo=1;
			}
			else toGo=1;
			return SWord(toGo);
		}
		CString Scroll(CString&,SWord);
	}
	*pScrollyText;

		void Kludge();
	WayPointPtr curr_waypoint;
	AirStrucPtr	message_caller;
	AirStrucPtr	message_callee;
	itemptr		message_target;
	itemptr		target_item;

	int		languagesetbyresources;
	int GetTime();
	enum MessageType {PAUSEMESS=0,ACCELMESS,CLEARMESS,SENSMESS,IMPACTONMESS,IMPACTOFFMESS,NOVIEWMESS};
	bool TestMessageText();
	void TriggerMessage(MessageType,UWord val=0);
	bool fZoomedMap;
	SWord messageTimer;
	FileNum loader_art;
	ImageMapDesc* pball;

	CString* msgText;
	CString* otherText;

	CString* blankMsgText;
	CString* blankOtherText;

	struct	PBlobStruc
	{
		SWord	sx;
		SWord	sy;
		bool	nat;
	};

	PBlobStruc	pBlob[32];
	int			pBlobCnt;

	void ChopStr(CString&,CString&);
	void MakeDotDotDot(CString&);
	SWord CalcTargIndex(CString&);

	static MapScr 	firstMapScr,
					firstMapScrBomber,
					accelMapScr,
					waypointMapScr,
					radioMapScr,
					continueQuitScr,
					commsMsgOrdersScr,
					commsRecipientOrdersScr,
					replayScr,
					replayPlayingScr,
					commsDialog,
					orders3dScr,
					userMsgScrCOMMS,
					userMsgScrLead,
					userMsgScrLeadBomb,
					userMsgScrFoll,
					userMsgScrTower,
					userOptionsScr,
					mapViewScr,
					userOptsMapScr,
					commsChatDialog;

	MapScr	*pCurScr,*pNewScr;
	Key hilight;
	SWord highTimer;
	UWord commsDialReturn;
	SWord displayTimeLimit;
	char** indirectStringTable;
	CString* targName;
	void DisplayTargName();

	static IconEntry replayIconTable[];
	static IconEntry mapViewIconTable[];
	IconEntry* currIcons;

	void SendMessageAndCall(MESSAGE_STRUC*,DecisionAI*);
	void SetToMapScreen();
	void SetToCommsChatScr();
	void SetToContinueQuitScr();
	void SetToRadioScreen();
	void SetToMapAccelScreen();
	void SetToReplayScreen();
	void SetToMapViewScreen();
	void SetToOrdersScreen();
	void HotKeyTriggerMenu(SWord sel);
	void HotKeyTriggerMessage(SWord sel1,SWord sel2);
	void DecisionMessage(DecisionAI* dec,SWord option,AirStrucPtr caller,ItemBasePtr callee,AirStrucPtr target,Bool sayvox=TRUE);
	void AccelSelection(UByte hilight,ULong acceltype);
	UWord DisplayCommsQuitDialog();
	bool SetToUIScreen(MapScr*);
	void ProcessUIScreen();
	void SetGridDimensions(MapScr *);
	void MsgOptionSelected(MESSAGE_STRUC*,SLong);
	void SetTargName(char*);
	void	PatchFontTable(ImageMapDesc* imap);
	UByte startMarker,endMarker,curPos;

	UByte keyFlags;

	SWord mouseX,mouseY;
	SWord lastMouseX,lastMouseY;

	bool fIsWide;
	SLong physicalWidth,physicalHeight;
	ViewPoint* pvp;
	CLib3D* g_lpLib3d;
	SWord fontSize;
	char* messageText;
	SLong speed;
	SLong ammocount;
	SLong altitude;
	SLong thrust;
	SLong heading;
	SLong targRange;
	SLong targRelBrg;
	SLong targRelAlt;
	bool hard3D;
	GameSettings* pBackupSettings;

	void DoThreat();
	void DoArtHoriz();
	void DoCheatBox();
	void DrawLine(SWord,SWord,SWord,SWord,Colour);
	void DrawLine(SWord sx,SWord sy,SWord ex,SWord ey,ULong c);
	void DoClippedLine(SWord,SWord,SWord,SWord,Colour,SWord,SWord,SWord,SWord);
	void DrawPeripheralBlobs();

public:
	char *shortDistUnitStr,*longDistUnitStr,*heightUnitStr,*speedUnitStr;
	bool fDonePrefs;
	SLong averageFrameRate;
	bool	disableInteractiveMouse;

	void DrawWholeScreen();
	void DrawInfoBar();
	void DrawReplayBar();
	void DrawReplayIcons(bool pauseFlag=false);
	void RenderIcon(ICON&,bool clicked=false);
	void PutC(SWord&,SWord&,unsigned char);
	void PutC2(SWord&,SWord&,unsigned char);
	void PrintIcon(SLong,SLong,SLong,SLong,UWord);
	void PrintAt(SWord&,SWord&,const char*,const ULong& theCol=0x00FFFFFF);
	void PrintAt2(SWord&,SWord&,const char*,bool noWrap=false);
	void DrawTopText();
	void DrawMessageText();
	void DrawViewText();
	void PreFormatViewText();
	void SetFontSize(SWord fs) {fontSize=fs;}
	void DrawMapPad();
	void InitInfoTexts();
	void ReleaseInfoTexts();
	char* LdStr(SLong);

	void InitMousePos();
	bool UpdateMousePos();
	void DisplayMouseCursor();

	char	hitlinestr[256];
	void	HitLine(Float,Float,Float,Float,Float,Float);

	void	AddPeripheralBlob(const float, const float, bool);
	void	FindLanguage();


public:
	COverlay() 
	{	msgText=NULL;
		otherText=NULL;
		averageFrameRate=0;
		fontSize=16;
		messageText=NULL;
		pvp=NULL;
		g_lpLib3d=NULL;
		hard3D=false;
		pCurScr=pNewScr=NULL;
		pball=NULL;
		messageTimer=0;
		fZoomedMap=false;
		pScrollyText=NULL;
		lastArtHorizOffset=0x7fffffff;
		disableInteractiveMouse = false;
		refreshLandscape = false;

#ifndef	NDEBUG
		diagnosticstring[0]=0;
#endif
	};
	~COverlay() 
	{
		if (pball)
			delete[](UByte*)pball;
		pball=NULL;
		if (pScrollyText)
			delete pScrollyText;
		pScrollyText=NULL;
	};
	void SetViewpoint(ViewPoint* vp)
	{
		pvp=vp;
		nameTableCnt = 0;
		pBlobCnt = 0;
	}
	void SetScreen(CLib3D *lib3d) {g_lpLib3d=lib3d;}
	void SetInfoLines(SWord l);
	void RenderInfoPanel();
	void StepInfoBarUp();
	void SetMessageText(char* msg) {messageText=msg;}
	void SetInfoLineVals(SLong s,SLong m,SLong a, SLong h,SLong t);
	void RenderMapPad();
	void DisplayProfileData(bool );
	void SetViewVals(SLong rng,SLong relB,SLong relA);
	void LoaderScreen(int );
	void CommsWaitingScreen(int);
	void ActionMessage(MESSAGE_STRUC*);
	void CrossHair();
	void GetSurfaceDimensions(SLong& w,SLong& h);
	void PutC(ImageMapDesc*,const Lib3DPoint*,bool forceReload=false);
	void SmokedGlassBox(SLong x,SLong y,SLong width,SLong height);
	void SmokedGlassBox(const SLong x,const SLong y,const SLong width,const SLong height,const ULong col,ULong alpha);
	void	ShapeCheat(char*);
	void	PrintAt(ItemPtr,CString&,const ULong& theCol=0x00FFFFFF);
	void	PrintAt(Coords3D&,CString&,const ULong& theCol=0x00FFFFFF);
	void	PrintCentered(SWord,SWord,const char*,const ULong& theCol=0x00FFFFFF);
	void	PrintCentered(float&,float&,const char*,const ULong& theCol=0x00FFFFFF);
	SLong	StrPixelWidth(const char*);
	SLong	StrPixelWidthPadded(const char*);
	SLong   CharPixelWidth( const char theChar );
	void	PrintID(ItemPtr);
	ScreenShot screenshot;
	void	SetUp3DUIMouse();
	void	RestoreMouse();
	UByte	PreviousMouseState;
	bool	MouseSet;
	bool	MouseRestore;
	void	SetInteractiveMode();
	void	DrawPoly(const int,const SWord&,const SWord&,const SWord&,const SWord&,const SWord&,const SWord&,const SWord&,const SWord&);
	void	PreLoadImageMaps();


};


extern class COverlay OverLay;

#endif

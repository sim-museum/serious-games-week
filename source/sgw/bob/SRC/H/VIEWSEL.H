#ifndef	VIEWSEL_Included
#define	VIEWSEL_Included

#define	DEFAULT_VIEWSEL 0

	#include	"DOSDEFS.H"
	#include	"ENUMBITS.M"
	#include	"KEYTEST.H"
	#include	"WORLDINC.H"
	#include	"MYMATH.H"
	#include	"PALETTE.H"

#define	VIEW_SPECIAL_NULL	0
#define	VIEW_SPECIAL_MAP	1
#define	VIEW_SPECIAL_REPLAY	2

#ifndef	NDEBUG

#define AFX_CDECL __cdecl
typedef char CHAR;
#define CONST               const
typedef CONST CHAR *LPCSTR, *PCSTR;
typedef LPCSTR LPCTSTR;
void AFX_CDECL AfxTrace(LPCTSTR lpszFormat, ...);

#endif

const	UWord	PADLOCKTIMEOUT = 1000;
const	UWord	DEADTIMEOUT_NORM = 1500;
const	UWord	DEADTIMEOUT_DELAYED = 3000;
const	UWord	DEADTIMEOUT_RECYCLE = 0x8000;

const	SLong	DIRECTOR_VIEW_DELAY = 5*100;

const	SLong	MaxVisibleRange = 2500000;
const	SLong	CommsVisibleRange = 0x07FFFFFFF;

enum	DeathViewType
{
	DEATH_NULL = 0,
	DEATH_SKID,
	DEATH_WATER,
	DEATH_NORMAL,
	DEATH_AIRTOAIR,
	DEATH_AIRTOGROUND,
	DEATH_TUMBLE
};

enum	QuickView {QV_NULL=0,
					 QV_NorthEast,		QV_East,
					 QV_SouthEast,		QV_South,
					 QV_SouthWest,		QV_West,
					 QV_NorthWest,		QV_North,
					 QV_NorthEastUp,	QV_EastUp,
					 QV_SouthEastUp,	QV_SouthUp,
					 QV_SouthWestUp,	QV_WestUp,
					 QV_NorthWestUp,	QV_NorthUp,
					 QV_UpDownTog,
					 QV_PanLeft,
					 QV_PanRight,
					 QV_Up
					};


enum	DeathZoom {DZ_Slow = 2,
					DZ_Medium = 1,
					DZ_Fast	= 0};

enum	ViewTarg {VT_Player = 0,
					VT_Unlocked = VT_Player,
					VT_Enemy,	  VT_Friendly,
					VT_GroundTarg,VT_WayPoint,
					VT_Message,VT_AIUnfriendly,
					VT_Escortee};

enum	ViewMode {VM_InPadlock = 0,
					VM_Inside,
					VM_OutPadlock,
					VM_Track,
#ifndef NDEBUG
					VM_OutRevPadlock,
#endif
					VM_Satellite,
					VM_NrSatellite,
					VM_FlyBy,
					VM_Chase,
					VM_InsideCheat,
					VM_ZoomedMap,
					VM_Map,
					VM_Prefs,
					VM_RovingCamera
#if defined(NDEBUG) && defined(BOB_LINUX)
					,VM_OutRevPadlock
#endif
					};

enum	ViewSpec {VS_Null = 0x00,VS_Impact = 0x01,VS_Missile = 0x02};

enum	ZmRtFlags {ZR_NULL=0,
					ZR_ZoomIn = 0x01,	ZR_ZoomOut = 0x02,
					ZR_RotUp = 0x04,	ZR_RotDn = 0x08,
					ZR_RotLft = 0x10,	ZR_RotRght = 0x20,
					ZR_HeadLeft = 0x30,	ZR_HeadRight = 0x40,
					ZR_FrontGun = 0x50, ZR_TopGun = 0x60,
					ZR_BotGun = 0x70,
					ZR_HeadDown = 0x80,
					ZR_BIG=0x90};

enum	VisFlags {	VF_DontCare = 0,
						VF_CheckDeadArea,
						VF_CheckVisibleArea};

const	Angles		VIEWANGLESTEP = (Angles)(int(ANGLES_180Deg)/50);

enum	ViewPanRate {PR_MediumPan = 50, PR_FastPan = 100, PR_SlowPan = 25, PR_SlowMediumPan = 35};
enum	ViewCutType {Instant,Gradual,VSlow,Floating};

const	SLong		ViewRangeMin  = 0x00a0;
const	SLong		ViewRangeMax  = 0x030000;
const	SLong		FlyByRange = 0x01000;
const	SLong		FlyBySteps = 0x00800;

const UWord dpitchstrt = (UWord )ANGLES_70Deg;
const UWord dpitchend  = (UWord )((UWord)ANGLES_0Deg-1);

const UWord dhdgstrt = (UWord )ANGLES_135Deg;
const UWord dhdgend  = (UWord )ANGLES_225Deg;

enum	ViewChange {VC_NotChanged=0,
					VC_SuccessfulChange,
					VC_ImpactViewIsOn,
					VC_ImpactViewIsOff,
					VC_PadlockNotAvail,
					VC_FailedToChange,
					VC_FailedNoEnemyClose,
					VC_FailedNoEnemyVisible};

typedef	struct	ViewFlags
{
	ViewTarg	viewtarg;
	ViewMode	viewmode;
	ViewSpec	viewspec;
	ViewPanRate	viewpanrate;
	ViewCutType	viewcuttype;
	ViewChange	viewchanged;
	Bool		vieweestepped;
}
View_Flags,*View_FlagsP;

typedef	struct
tagPeripheralViewList
{
	SLong	sx,sy;
	UByte	intensity;
	UByte	edgeflag;
	Colour	clr;
}
PVList,*PVListP;

class CLib3D;
class	View3d;
class	Window;
class	ViewPoint : public mobileitem
{ 
	



	bool multiplayerViewsRestricted;
	View3d*	view3dwin;
	Window* currwin;
	friend class	InfoPanelSheet;
	friend class	DPlay;
	typedef void(__cdecl ViewPoint::*InitRtnP) (void );
	typedef void(InitRtn) (void );

	typedef void(__cdecl ViewPoint::*ZmRtRtnP) (ZmRtFlags );
	typedef void(ZmRtRtn) (ZmRtFlags );

	typedef void(__cdecl ViewPoint::*DrawRtnP) (void );
	typedef void(DrawRtn) (void );

	typedef void(__cdecl ViewPoint::*QVRtnP) (QuickView );
	typedef void(QVRtn) (QuickView );

	typedef struct	ViewRec
	{
		ViewRec() {};
		ViewRec(SLong d,ANGLES h,ANGLES p,ANGLES r,SLong rd,ANGLES rh,ANGLES rp,ANGLES rr)
		{range=d;hdg=h;pitch=p;roll=r;reset_range=rd;reset_hdg=rh;reset_pitch=rp;reset_roll=rr;}

		SLong	range;
		ANGLES	hdg,pitch,roll;
		SLong	reset_range;
		ANGLES	reset_hdg,reset_pitch,reset_roll;
	}
	View_Rec,
	*View_RecP;

	typedef	struct	ViewKey
	{
		KeyVal3D	keynum;
		InitRtnP	viewcode;
	}
	View_Key,
	*View_KeyP;

	typedef	struct	ZoomKey
	{
		KeyVal3D	keynum;
		ZmRtRtnP	viewcode;
		ZmRtFlags	zr_flags;
	}
	Zoom_Key,
	*Zoom_KeyP;

	typedef struct	Quickview
	{
		KeyVal3D	keynum;
		QVRtnP		viewcode;
		QuickView	qv_flags;
	}
	Quick_View,
	*Quick_ViewP;

	typedef	struct	ViewpointDelta
	{
		SLong	amplitude;
		ANGLES	anglevalue;
		SLong	scalefactor;
		SWord	lastdir;
	}
	Viewpoint_Delta,
	*Viewpoint_DeltaP;

	Viewpoint_Delta	xdelta,
					ydelta,
					zdelta;

	SLong	viewrangemin,viewrangemax;
	SLong	modViewRangeMin;

	SLong	directorcount;

	struct	RovingStruc
	{
		COORDS3D	World;
		Angles		rovingH,rovingP;
		SLong		rovingT;
	};

	RovingStruc rovingData;

private:
	static	View_Key	VieweeList[] ;
	static	View_Key	ViewTypeList[] ;
	static	View_Key	ViewSpecList[] ;

public:

	Float	perspective_FoV;
	Float	perspective_Width;

	itemptr	currentvehicle,
			trackeditem,
			trackeditem2,
			previousvehicle;
	ULong getFrameTimeMSecs( void ) { return frameTimeMSecs; }

private:

	int		draw_frametimeMS;
	int		draw_frametime;
	int		realdraw_frametime;
	int		totaldraw_frametime;
	ULong	frameTimeMSecs;

	SWord	eyeDeltaX;

	itemptr	currentenemyitem,
			currentfriendlyitem,
			currentdirectoritem,
			currentgndtargitem,
			currentmessageitem;

	WayPointPtr	currentwaypoint;

	View_KeyP	viewee_list,
				viewtype_list,
				viewspec_list;

	View_RecP	globalviewrec,
				currentviewrec,
				premapviewrec,
				paintshopviewrec,
				inpadlockviewrec,
				insidefwdviewrec,	insideviewrec, 		insidednviewrec,
				outpadlockviewrec,	trackviewrec,  		
#if !defined(NDEBUG) || defined(BOB_LINUX)
				outrevpadlockviewrec,
#endif
				satelliteviewrec,	nrsatelliteviewrec,
				flybyviewrec,		chaseviewrec,		insidecheatviewrec,
				fixedviewrec,
				quickviewrec,
				deathviewgndrec,
				deathviewwatrec,
				deathviewrotrec,
				deathviewairrec,
				deathviewtumblerec,
				maprec,
				prefsrec,
				parachuterec;

	Zoom_KeyP	viewrot_list,
				viewrot2_list,
				viewhead_list,
				viewrotgunner_list;

	Quick_ViewP	quickview_list,
				quickview2_list;

	Quick_ViewP fixedview_list,
				fixedview2_list;

	Bool		drawpolypit,
				premapdrawpolypit;
	Bool		bupdrawpolypit;
	Bool		enemytoofar;
	Bool		enemyvisible;
	Bool		bPadlockOut;

	ZmRtFlags	uiflag;

	Bool		nextentry;

	SWord		viewcodeframetime;

	SWord		jhead,jpitch,jroll,jzoom;

	ANGLES		reqhdg,reqpitch,reqroll;

	ANGLES		acthdg,actpitch,actroll;

	item		GroundTargItem;
	item		DirectorItem;
	int			currentmessage;
	ULong		quit3dtimer;
	SWord		analview[4];
	enum		{JOY_HEAD=0,JOY_PITCH,JOY_ROLL,JOY_ZOOM};

	SWord		flybytimeleft;
	bool		playingflyby;
	void		ClipToWorldLimits();
	inline void CheckPadlock(ItemBasePtr);

	bool		viewNotAvailable;

	ULong		avFrameTimeMS;
	SLong		avFrameCnt;
	ULong		avFrameTimeTotMS;

	public:

		void UnQuit3D() ;
		void Quit3D(ULong);
		bool Accel();
		void GetThreatData(SWord&,COORDS3D*,UByte*,const SLong);

		void ExecuteMapViewCommand(UByte);
		COORDS3D	trackedItemWorld,
					trackedItem2World;

		ItemBase*	itemTalkedAbout;

		int		timerFudgeFactor;
		Bool	StopDeadView;
		UByte	viewmodeselect;
		Bool	isMagic;
		UByte	MagicCode;
		bool	isLightShaded;
		UByte	deathspeed;
		Bool	deathview;
		ItemPtr	supercheatitem;
		UByte	flakwobble:3;
		UByte	stallwobble:3;

		SLong	visiblerange;

		View_Flags	viewnum,
					bupviewnum,
					dirviewnum,
					premapviewnum;

		SLong	viewitemrange;

		SLong	messagetime;

		short int	mach;
		SWord		right_aoa,
					left_aoa;

		SLong	bfviewtarg,
				bfviewmode,
				bfcuttype,	
				bfpanrate,	
				bfzoom,		
				bfheading,	
				bfpitch,		
				bfrollrate,
				bfrotaterate,
				bfcamitem,
				bftrgtitem,
				bfpitchrate;

		SLong	currentenemyrange,
				currentfriendlyrange,
				currentgroundtrgrange;

		DeathViewType	setDeath;
		ANGLES	ViewAngleStep;
		SLong	KeySteps;
		Bool	drawmap;
		ULong	drawSpecialFlags;

		SWord		eyeHeading;
		SWord		eyePitch;


		ULong	move_time_ms;
		CON		ViewPoint(CLib3D*,View3d* v);
 		DES		~ViewPoint();

		void ReturnFromMap();

		inline int	DrawFrameTimeMS(){return draw_frametimeMS;}
		inline int	DrawFrameTime(){return draw_frametime;}
		inline int	RealDrawFrameTime(){return realdraw_frametime;}
		inline int	TotalDrawFrameTime(){return totaldraw_frametime;}
		void	SetDrawFrameTime(ULong&);

		int	FrameTime();
		int TimeSinceLastMove();
		int	RealFrameTime(); 
		int	TimeOfDay();
		void	BlockTick(Bool q);
		void ViewFudge();
		void ViewUnFudge();

		SLong CockpitOrientation(Window*,PVList*,SLong);

		void SetViewRangeMinMax(SLong, SLong);

		void SetVisibleRange(SLong vrng) {visiblerange=vrng;};

		void UISetViewItemShape(ShapeNum );
		itemptr UIGetViewedItem();
		void SetToPaintShop();
		void UISelectView();
		void SetUIFlag(ZmRtFlags);
		void ClearUIFlag(ZmRtFlags);
		void UIResetView();

		void SelectView();
		void SetToPiloted(itemptr,bool replayreset=false);
		void SetToMapItem(itemptr);

		Bool PolyPitEnabled();
		Bool UseIdentityMatrix();
		Bool QuickViewing();
		void GetPolyPitAngles(ANGLES& , ANGLES& , ANGLES& );
		void GetViewRecAngles(ANGLES& , ANGLES& , ANGLES& );

		void AllOutsideAnglesReset();

		AirStrucPtr	GetViewedAc();
		void SetToDeathView(DeathViewType dtype=DEATH_NORMAL,DeathZoom	slowzoom=DZ_Fast,Bool	haltview=FALSE);
		void SetToResurrectView();
		void PossDirectorAction(Coords3D&);
		void SetToParachuteView(mobileitem*);
		void SetReplayView(Bool);
		void SetCheatItem(ItemPtr);
		void GetControlView(SWord&,SWord&);
		bool InCockpit();

		void	FocusCockpit();
		void	AddHeadOffset(const SLong, const SLong);
		void	GetControlViewNewEye(const SWord&, const SWord&, SWord&, SWord&);
		void	ForceToOutside();

	private:
		void	ReadJoystick(SWord&,SWord&,SWord&,SWord&);
		void	GetRoll4HdgAndPitch(ANGLES&,ANGLES&,ANGLES&);
		UByte 	WhichWay(itemptr);
		void	RelativeIntercept(itemptr src,itemptr trg,
									ANGLES& rhdg,ANGLES& rpitch);
		void ControlDirectorView();
		void ControlAircraftSelect();
		void ControlViewSelect();
		void ControlViewDraw();
		void BFViewSelect();
		void SetViewFromNum(View_Flags);
		itemptr GetItemPtrFromUID(SLong );
		void UpdateGlobalViewRec();
		void UpdateGlobalHPR();
		bool	DoWeAbortTrack();
		inline	bool	GuyIsAlive(const	ItemPtr);
		inline	void	CalcSmoothAngle(const ANGLES,ANGLES&);

		void	InitPadlockedItem();


	protected:

		void CopyPosition(itemptr, itemptr);
		void CopyPositionHP(itemptr, itemptr);
		void CopyPositionHPR(itemptr, itemptr);
		void CopyPositionHPVel(itemptr, itemptr);
		void CopyPositionHPRVel(itemptr, itemptr);
		void GetHPIntercept(itemptr ip1,itemptr, ANGLES&, ANGLES& ,int&);
		void AddViewRec();
		void AddViewRecInside();
		void ClipInsideAngles();
		void AddZoom();
		void AddCameraWobble();
		void NewCameraDelta(Viewpoint_Delta&);
		SLong GetCameraDisplacement(Viewpoint_DeltaP,ANGLES);
		void GetDeltaAxis(SWord, SWord, SLong, SLong, SLong&, SWord&);
		void	FixVieweePos();
		public:

		itemptr GetFirstAC();
		itemptr GetNextAC(itemptr);
		Float	RangeCheck(ItemPtr entry,Float minval,Float maxval);
		bool	VisibleConeCheck(ItemPtr	entry);
		itemptr GetFirstItem(	MobileItemPtr	list,
								MobileItemPtr	saglist,
								Nationality		side,
								SLong&			currrange
							);

		itemptr GetLastItem(	MobileItemPtr	list,
								MobileItemPtr	saglist,
								Nationality		side,
								SLong&			currrange
							);

		itemptr	GetFirstMessage();

		itemptr GetNextItem	(	MobileItemPtr	list,
								MobileItemPtr	saglist,
								MobileItemPtr	curr,
								Nationality		side,
								SLong&			currrange
							);

		itemptr GetPrevItem	(	MobileItemPtr	list,
								MobileItemPtr	saglist,
								MobileItemPtr	curr,
								Nationality		side,
								SLong&			currrange
							);
protected:

		InitRtn InitPiloted,
				InitEnemy,
				InitFriendly,
				InitGroundTarget,
				InitWayPoint,
				InitMessage,

				PInitEnemy,
				PInitFriendly,
				PInitGroundTarget,
				PInitWayPoint,

				InitFlyingView,
				ResetEnemy,
				ResetFriendly,
				ResetGroundTarget,
				NextGroundTarget,
				PrevGroundTarget,
				ResetWayPoint,
				RSetWP,
				ResetMessage,
				InitAIUnfriendly,
				InitEscortee,
				ToggleEnemy;

		InitRtn	List1Toggle,
				List2Toggle,
				List3Toggle,
				List4Toggle,
				List5Toggle,
				List7Toggle,
				List8Toggle,
				List9Toggle;

#if !defined(NDEBUG) || defined(BOB_LINUX)
		InitRtn	List6Toggle;
#endif

		InitRtnP viewsetuprtn;

		InitRtn	InitInPadlock,
				InitInside,
				InitOutPadlock,	InitTrack,	
#if !defined(NDEBUG) || defined(BOB_LINUX)
				InitOutRevPadlock,
#endif
				InitRovingCamera,
				InitSatellite,	InitNrSatellite,
				InitFlyBy,		InitChase,	InitInsideCheat,
				InitMap,		InitPrefs,	InitMapAccel;

		InitRtnP viewdrawrtn,
				 bupviewdrawrtn,
				 premapviewdrawrtn;

		InitRtn	DrawInside,
				DrawInsideLostLock,
				DrawInPadlock,
				DrawInPadlockB,
				DrawInsideFwd,
				DrawOutPadlock,
#if !defined(NDEBUG) || defined(BOB_LINUX)
				DrawOutRevPadlock,
#endif
				DrawTrack,
				DrawRovingCamera,
				DrawOutside,
				DrawChase,
				DrawFlyBy,
				DrawInsideCheat,
				DrawQuick,
				DrawFixed,
				InvalidDraw,
				DrawMap,
				DrawPrefs;

		InitRtn	ImpactToggle;

		ZmRtRtn	HandleZoom,
				HandleRotate,
				ResetZoomRotate,
				ResetZoomRotat2,
				HandleHead,
				HandleGunner,
				HandleGunnerRotate,
				HandleNull;

		QVRtn	HandleQuickView,
				HandleFixedView;

		item	*flybysrc,*flybydelta;

		void	StopZoom();
		void	StopRotate();

		Bool	ModifyView();

		Bool	VisibleTest(itemptr ,VisFlags );

		Bool	ItemInDeadZone(itemptr );
		void	UpdatePosWRTEye();
		void	AnalogRead();

};

#endif

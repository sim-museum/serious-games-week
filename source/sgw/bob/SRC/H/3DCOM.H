#ifndef	D3DCOM_Included
#define	D3DCOM_Included
#include    "DOSDEFS.H"
#include	"3DDEFS.H"
#include	"3DINSTR.H"
#include	"ANIMDATA.H"
#define	DEFAULT_D3DCOM 0

const	SLong	MAX_DOPOINTS	= 1024;
class	Window;

#ifndef	NDEBUG

#define AFX_CDECL __cdecl
typedef char CHAR;
#define CONST               const
typedef CONST CHAR *LPCSTR, *PCSTR;
typedef LPCSTR LPCTSTR;
void AFX_CDECL AfxTrace(LPCTSTR lpszFormat, ...);

#define	_SMOKETRAILDEBUG_

#endif

struct _D3DVECTOR;

class	ViewPoint;
class	shape;
class CLib3D;

#define	MaxColLogs	64
const SLong	specMax	=	95;

enum	ContactType { CT_Leftwing=0,CT_RightWing,CT_Nose,CT_Tail,CT_Wheel };

enum	AnimFlags
		{
		MINANIMFLAG = 0,
		ITEMSTATE = MINANIMFLAG,
		IMAGEMAPTAIL,
		IMAGEMAPBTMWING,
		IMAGEMAPFUSELAGE,
		IMAGEMAPOTHER,
		IMAGEMAPTOPWING,
		IMAGEMAPEMBLEM,
		SCARFFLAG,
		EXPLODEFRAME,
		MUZZLEFRAME,
		ACBITSFLAGS,
		ACBITSFLAGS2,
		ACAILERON,
		ACELEVATOR,
		ACRUDDER,

		RPMDIAL,
		VELDIAL,
		ALTDIAL,
		COMPASS,
		LSWITCH,
		RSWITCH,

		ACAILERONR,
		WINDSOCK,
		TROOPFRAME,
		MAXANIMFLAG
		};

struct	bvert
{
	SWord	number,image_x,image_y;
};

struct	ReplayGroupInfo
{
	SLong	shape:10,
			animdata:8,
			yoffset:14;
	SLong	xoffset;
	SLong	zoffset;
};

typedef struct SPHTREETYPE
{
	UByte		vertex;
	SPHTREETYPE	*left;
	SPHTREETYPE	*right;
}SphTreeType, *SphTreeTypeP;

struct	ColLogStuff
{
	ItemPtr	theShooter;
	ItemPtr	item;
	UWord	coloffset;
	UWord	coltype;
	UWord	colstrength;
	SWord	grpel;
	UByte	send;
	UWord	shapehit;
};

struct	ReplayAnimOffsets
{
	UWord	deltaoffset;
	UByte	newbyte;
};

struct	bumpmapdata
{
	ImageMapNumber	image,
					bump;

	SLong	vertexcount;

	bvert	vertexlist[4];
};

typedef	struct bumpmapdata BumpMapData,*BumpMapDataP;

typedef struct	MYGROUNDVECTOR
{
	SLong	gx,gy,gz;
} MyGroundVector, *MyGroundVectorPtr;


typedef struct	VAPANIMDAT
{
	UWord	depth:8,
			frameno:7,
			drawit:1;
} VapAnimDat, *VapAnimDatPtr;

struct	Coords3DList
{
	MyGroundVector	trailpoint;
	ULong			lifeleft:18,
					radius:14;
	ULong			LifeTime:18,
					FadeTime:12,
					KillMe:1,
					isFirst:1;
#ifdef	_SMOKETRAILDEBUG_
	UByte			trailIndex;
	UByte			nextkilled;
	UByte			prevkilled;
	UByte			probed;
#endif
	Coords3DList*	next;

public:

	void	Wipe();
};

typedef struct	TRAILRECORD
{
 	Coords3DList*	thelist;
	UWord			bitshift:4,
					transient:1,
					nopoints:11;
 	ULong			lifetime;
	SLong			lastwx,
					lastwy,
					lastwz;
	UByte			nextlist:7,
					beendrawn:1;
	SWord			LaunchCountdown;
	SWord			SampleTime;
	Coords3DList*	FakePointPtr;
	UByteP			SmkDescPtr;
	Bool			cloudlaunched;
	ULong			currTime;

#ifdef	_SMOKETRAILDEBUG_
	ItemPtr			theItemPtr;
#endif

} TrailRecord, *TrailRecordPtr;

enum	ProbeRequest
{
	PROBER_KILL = 0,
	PROBER_DEGRADE
};

struct	probeinfo
{
	ProbeRequest	action;
	SWord			index;
	TransientItem*	itm;
};

struct	ColBoxInfo
{
	Coords3D	pos;
	UWord		radius;
};

struct	SLightingRGB;

#define		MAX_VAPOURS	32
#define		REAL_MAX_VAPOURS	33
class	ViewPoint;

class	shape
{

 			typedef	void InterpProc (UByte*& );

			friend	class		DeadStream;
			static 	UByteP		animflags;

			UByteP				shape_ptr,
								draw_data;

			static SLong		fade_start,
								fade_end,
								object_dist;

			static FPMATRIX_PTR fpobject_matrix;
			static Obj3DPtr	  	object_obj3d;
			static FPMATRIX_PTR fprealobject_matrix;

			static CLib3D		*g_lpLib3d;
			static Colour		colour;
			static HMATERIAL	hMaterial;
			static ColourRange	range;
			static ImageMapNumber	image;

			static SWord 		shapescale,
								AnimWeaponPack;
			static Bool			ClearMorph;

			static struct GlobalAnimTime
			{
				SLong	centisec,
						tnthssec,
						secs;
			}
			globalanimtime;

			static	SLong	anim_posesize;
			static	SLong	anim_framesize;
			static  FPMATRIX		animlight_matrix;
			static  FPMATRIX		anim_matrix;
			static  FPMATRIX_PTR	fpanim_matrix;
			static  FPMATRIX_PTR	fplight_matrix;
			static	Coords3D		anim_translation;
			static	void*	theBlokeAnimPtr;
			static	float	anim_interpolatefrac;
			static	bool	anim_firstframe;
			static	UByteP	anim_nextframe;
			static	int 	anim_interpolatemul;
			static	int		anim_morphframe;
			static	void*	theNextBlokeAnimPtr;


			static UWord andedFlags;
			static UWord oredFlags;
			static SWord polyVertCount;
			static DoPointStruc* polyVertIndex[64];
			static bool specularEnabled;

			static	TrailRecord		traillist[REAL_MAX_VAPOURS];

			static	UByte	lastdamage[8];
			static	UByte	laststationdamage[8];
			static	UByteP	lastdamptr;

			static	UWord	HitThisOffset;
			static	Bool	CommsDamage;
			static	Bool	VapourCyl;

			static	DoPointStruc	CylPnt1;
			static	DoPointStruc	CylPnt2;

			static	UByte	VapourAnim;
			static	Bool	IsSubShape;

			static	SByte		VapDeadList[REAL_MAX_VAPOURS];
			static	int			VapDeadCnt;
			static	AirStrucPtr globinitairitem;
			static	SWord		oldAlphaSwitch;
			ItemPtr	RadarItemPtr;
			static  Bool		DamageNow;
			static  SLong		CollisionCnt;
			static  SphTreeTypeP	SphereTree;
			static  SphTreeTypeP	SphereTreeTable;
			static	UByte		SphereList[256];
			static	SLong		GlobSphereCnt;
			static  Bool		DrawnClouds;

			UWord	MaxMuzzles;
			static	ItemPtr		pTrailItm;

			static	MyGroundVectorPtr	damage_GrpOffset;
			static	ShapeNum	damage_Shape;
			static	UByteP		damage_Sdptr;
			static	SLong		damage_GrpElmt;
			static	animptr		damage_GrpAnimPrev;
			static	animptr		damage_GrpAnimNext;
			static	UByteP		damage_GrpPrev;
			static	UByteP		damage_GrpNext;
			static SWord dotNLineFadeValue;
			static  Float		DistScale;
			static	ULong		staticRGBlo,staticRGBhi,staticRGBamb;
			static	ULong		shadedRGBlo,shadedRGBhi,shadedRGBamb;
			static	animptr		damage_GrpTokenDep;
			static	UByte		damage_ItemState;
			static	UByte		current_level;
			static	UByte		IsAircraft;
			static	bool		oldMipMapState;
			static	SLong		animlag;

			static	ULong		bakRGBlo,bakRGBhi,bakRGBamb;

			static	ColBoxInfo	lastColBox;

			SLong		radarRange;
			ItemPtr		radarTmpItm;
			SLong		viewer_x,viewer_y,viewer_z;
			FPMATRIX	radarMatrix;
			SWord		radarTimer;

			static animptr		GlobalAdptr;
			ItemPtr		globinititem;
			static	bool		interactivefound;
			static	void*		globalSdptr;
			static	SWord		lastMX;
			static	SWord		lastMY;
			static	bool		lastMPressed;

			static	bool		reargunner_active;
			static	SWord		reargunner_index;
			static	SWord		reargunner_launcher;
			static	AirStrucPtr	reargunner_item;
			static	SWord		reargunner_cockpitindex;
			static	SWord		reargunner_launchtime;

			static	SWordP		intAnimMatrixPtr;
			static	SWord		intSubAnimMatrix[9];

			static	float		movegunmatrix[9];

			CockpitBuf	buffetData;

			bool	smokeFirstIsSpecial;

			static	UByte		alphaRestore[32];
			static	SWord		alphaRestoreCnt;

			static	int			collisionDepth;

			bool	lastMActive;

		public:
			static	UByte		RandTable[256];
			static	bool	fSpecialShade;
			static	bool	fPolyPitShade;
			void	FixUpColLog();
			static	Bool		FixUpCollision;
			void	AddToCollisionList(	SLong	uniqueid,
									SLong	element,
									SLong	hittype,
									SLong	hitstrength);
			static	ViewPoint*	View_Point;
			void	SetView(ViewPoint* v,CLib3D* lib3d) {View_Point=v;g_lpLib3d=lib3d;}
			static DoPointStruc	*newco;
			DoPointStruc	shpco[MAX_DOPOINTS];

			Bool	SunInVision;
			static	Bool	CollisionOn;
			static  FPMATRIX	light_matrix;
			static  LightVec	TransLightVector;
			static  LightVec	TransViewVector;
			static	LightVec	ViewLightVector;

			static	SWord	v_sin_ang;
			static	SWord	v_cos_ang;
			SWord	DoWhiteFade;
			Bool	SamplePntTime;
			Coords3D	GunSightPos;
			SLong		ClosestGap;
			SLong		RequiredRange;
			SLong		WingSpan;
			SWord		GunSightHdg;
			SWord		GunSightPitch;
			Bool		ValidGunSight;
			SLong		ClosestGap2;
			SWord		GunSightRoll;

			static		SLong	vd_width;
			static		SLong	vd_height;
			static		Float	vd_hoD;
			static		SLong	vd_originx;
			static		SLong	vd_originy;

			ReplayAnimOffsets	*AnimDeltaList;
			ColLogStuff			ColLog[MaxColLogs];
			SLong				ColLogCnt;
			SWord	OldWhiteFade;

			static	ItemPtr	damage_ItemPtr;
			static	animptr	damage_AnimPtr;
			static	SLong	damage_Scale;

			Float		SphereXScale;
			Float		SphereYScale;

			probeinfo	MakeProbes[256];
			int			newprobecnt;

			Bool		safeTrail;

			static FPMATRIX		subMatrix;
			static FPMATRIX_PTR	subMatrixP;

			static	SLong	gunsightX;
			static	SLong	gunsightY;
			static	SLong	gunsightZ;
			static	ULong	gunsightmvel;
			static	SWord	gunner_minHdg;
			static	SWord	gunner_arcHdg;
			static	SWord	gunner_minPitch;
			static	SWord	gunner_arcPitch;
			static	SLong	reargunner_pivotx;
			static	SLong	reargunner_pivoty;
			static	SLong	reargunner_pivotz;
			static	Coords3D	reargunner_eyeoffset;

			Coords3D	reargunner_eyestick;



			shape::shape(void );
			shape::~shape();

			void process_shape(CLib3D*,ViewPoint* vp,Obj3DPtr,FPMATRIX_PTR,Bool	subshape=FALSE,FPMATRIX_PTR this_objmatrix=NULL);

			void UpdateGlobalFlags(int ft);
			void process_shape(Window*,Obj3DPtr,FPMATRIX_PTR,Bool	subshape=FALSE);

			void UpdateGlobalFlags();
			SLong GetGroupElement(UByte *&, ShapeNum&, SLong&, SLong&, SLong& ,SLong range=0,UByteP *PrevIptr=NULL,SWordP heading=NULL,UByteP* NextIptr=NULL);
			int GetLiveElementPos(int eltnum, ItemPtr, SLong&, SLong&, SLong&);
			void	GetGroupDeps(UByteP,SLong&, SLong &);

			SLong SetAnimData(itemptr, SWord bombs=0 );
			UByteP CopyAnimData(animptr&, ShapeNum);

			void SetPilotedAcAnim(AirStrucPtr );
			WeapAnimData* GetWeaponLauncher(itemptr, UByte, SLong&,SLong&,SLong&, ULong&, UWord&, UWord&, SByte ltype=-1,UWord *bulletShape=NULL );
			void	GetContactPoint(itemptr, LnchrType, COORDS3D&,COORDS3D&,COORDS3D&);
			UByteP GetLauncherPos(ShapeNum, UByte );
			void	LauncherToWorld(itemptr,UByteP,UByte,SLong&,SLong&,SLong&,MyGroundVectorPtr);
			SLong	GetVapourPoint(itemptr,int,int,SLong&,SLong&,SLong&);
			void	KillVapourStream(int);
			UByteP	GetGroupItemAnim(itemptr, ShapeNum&, SByte, MyGroundVectorPtr );
			SLong 	GetAnimDataSize(ShapeNum );
			SLong 	GetElementAnimOffset(ShapeNum shpno)
			{
				return (GetAnimDataSize(shpno)+1);
			};

			SByte	GetElementYDelta(ShapeNum,animptr&,Coords3D&,SLong);
			UByte	GetGroupDeathToll(itemptr);
			Bool	GetNearestTrench(itemptr, SLong&,SLong&,SLong&,SWord& );
			void	RechargeWeapons(itemptr );
			void	ForceDamage(ItemPtr,ItemPtr,UByteP,BitStates,UByte HitterStrength = 4,Bool commsdamage=FALSE);
			Bool	TestHitBoxes(ItemPtr,ShapeNum,animptr&,UByteP);
			void 	animate_shape(Obj3DPtr,Coords3D&);
			SLong	DetatchVapourStream(int,int,bool novapour=false);
			SLong	DetatchAllVapourStreams(itemptr,int	LifeTime=0,bool novapour=false);
			UByte	NextFreeVapour(SWord,SWord,SWord,UByteP);
			void	UpdateVapourCoords(itemptr,animptr&,bool drawIt=true);
			SLong	ReduceLauncherLoad(AirStrucPtr,SWord,SWord count=1);
			SLong	WeapUnitWeight(LnchrType);
			void	UpdateSmokeDriftCoords(itemptr,animptr&);
			void	HandleVapourCoords(UByteP, itemptr,bool&);
			void 	dummy_animate_shape(itemptr,UByteP,bool&);

			SLong	Noise(SLong,SLong,SLong);
			UByteP	GetLightDataPtr(ShapeNum,int);
			void	InitTrailFields(UByteP,int,int,LnchrType);
			UByteP	GetWeaponPack(ShapeNum,int);
			void	KillVapourStreamDeadList();
			void	WingSpanUp();
			void	WingSpanDown();
			void	GunRangeUp();
			void	GunRangeDown();
			void 	sfx_shape(ItemPtr,_D3DVECTOR&,float&);
			void	RipStores(AirStrucPtr);
			Bool	AnimMap(animptr&,SWord,SWord,SWord,SWord&,SWord&,SWord,SWord);
			void	CalcRadarRange(AirStrucPtr);
			void	GetRadarItem(ItemPtr,SLong);
			void	ClearRadar();
			int		ScanAnimData(itemptr);
			void	DefaultAnimData(itemptr,animptr&,Bool isReplay=FALSE);
			void	PatchAnimData(itemptr,int);
			void	CollisionPlayback();
			void	InitCloudFade();
			void	SetCloudFade();
			WeapAnimData* DirectWeaponLauncher(itemptr,UByte,UWord&,SLong&,SLong&,SLong&,ULong&,UWord&,UByte&);
			Bool	ResetAnimData_NewShape(ItemPtr,ShapeNum,UByte weappack=0,bool sendPacket=false);
			void	KillGear(ItemPtr);
			void	FixUpGroupCol();
			void	SetGroupDamage(SLong,UByteP,UByteP,animptr&,animptr&,animptr&);
			SLong	GetAnimDataSizeAndCheck(ShapeNum,AnimSizes,Bool&);
			void	SetDistScale();
			Bool	SampleTrailList();
			Bool	GetSmokeTrailList(Bool dummy);
			void	DeleteAllSmokeTrails();
			void	ResetRadar(AirStrucPtr,SLong,SLong,SLong);
			void	SetRadar();
			UByteP	GetGroupItemAnimHdg(itemptr, ShapeNum&, SByte, MyGroundVectorPtr, UWord& );
			SLong	LogFuelDamage(ItemPtr,UByteP,SLong launcherindex=0);
			void	ProbeStaticTrail(UByteP,itemptr,animptr&);
			void	ReloadMassAndDrag(AirStrucPtr);
			void	SetGrpTokenVisibility(UByteP,animptr&,animptr&);
			SLong	GetGroupElementToken(UByte*&,ShapeNum&,SLong&,SLong&,SLong&,SLong,UByteP*,SWordP,ULong&,UByteP&);
			void	InitGlobalItem();
			SWord  InitItemAnim(animptr&, ShapeNum,SLong groupindex=-1);
			void	NavigationLightsActive(ItemPtr,Bool);
			void	ActivateBombBays(ItemPtr);
			void replay_animate_shape(ItemPtr	itm);
			void	GenerateProbeTrails();
			void	SetAnimDataFlags(ShapeNum,animptr&,SLong&);
			void	ReplayAnimData_NewShape(UWord,UWord);
			void	BombBayDoors(AirStrucPtr,SLong,bool setNow=false);
			void	ACtoSAG(AirStrucPtr,animptr&);
			void	SAGtoAC(animptr&,animptr&);
			void	TestInteractive(ShapeNum,animptr&);
			void	LogMousePos(SWord,SWord,SLong,SLong,const bool);
			void	GroupMemberInherit(ItemBasePtr,ShapeNum,ShapeNum,animptr&);
			void	GroupAnimInherit(ShapeNum,ShapeNum,ShapeNum,animptr&,animptr&);
			void	SimpleGroupItemAnim(animptr&,ShapeNum&,SLong,Coords3D&);
			void	ForceWeaponDamage(ItemPtr,ItemPtr,ShapeNum,animptr&,SLong,SLong,SLong,SLong,Coords3D* groupoffset=NULL);
			void	GetPilotPos(ItemPtr,UWord,Coords3D&,SWord&);
			SLong	GetTotalPilots(ShapeNum);
		    WeapAnimData* GetSuperLauncher(itemptr,Coords3D&,UWord&,UWord&,SByte,UWord* bulletShape=NULL);
			ShapeNum	GetWeaponShape(WeapAnimData*);
			void	SwitchToPilot(bool entering3d=false);
			void	SwitchToRearGunner(AirStrucPtr,int gunnerNumber=0);
			void	AllBombsDropped(ItemPtr);
			SLong	GetTotalFuelLaunchers(ShapeNum);
			void	GetFuelPos(ItemPtr,UWord,Coords3D&,SLong);
			void	GetDirectLauncherPos(ItemPtr,UWord,Coords3D&);
			void	ShootFin(AirStrucPtr,UByteP,bool);
			SLong	MostDamagedGroupItemAnim(animptr&,ShapeNum&,Coords3D&);
			SLong	DetachUnwantedVapourStreams(itemptr);
			bool	SafestPlace(ItemPtr,ItemPtr,Coords3D&);
			bool	CheckForDamage(ItemPtr,Coords3D&);
			bool	GetLauncherPoint(ItemPtr,SLong&,SLong,Coords3D&,SLong&);
			bool	SufficientDamage(const ItemPtr,void*);
			ShapeNum	GetCockpitShape(Coords3D&);
			void	GetEyePointAndHdg(ItemPtr,Coords3D&);
			void	GetGunClip(SLong,SWord&,SWord&,SWord&,SWord&);
			void	ClipGunner(SWord&,SWord&);
			void	WeaponToWorld(itemptr,void*,void*,UByte,SLong&,SLong&,SLong&,MyGroundVectorPtr);
			void	LauncherToWorld(ItemPtr,Coords3D&);
			Float	GetDistScale(){return DistScale;};
			void	SetCockpitBuffet(CockpitBuf*);

			static	void	SetLightingColour(const UByte&, const UByte&, const UByte&, SLightingRGB&);
			static	void	SetLightingColour(const UByte&, const UByte&, const UByte&);
			static	void	SetLightingColour(const ULong&, const ULong&, const ULong&);

			bool	UsingRearGunner(){return reargunner_active;}
			void	MistyMoistyMorning(const SLong&, const ULong&);

			int		GetCockpitIndex(){return reargunner_cockpitindex;}
			bool	WriteReplayGroup(ItemPtr);
			bool	ReadReplayGroup(ItemPtr, UByte);

			SLong	NumInGroup(ShapeNum);
			void	InitialiseBalloonGroup(ItemPtr);
			void	BreakOffTrail(const ItemPtr, const ShapeNum&, animptr&);
			SLong	GetTotalPilots(ItemPtr,animptr&);
			SWord GetRearGunner_Index(){return reargunner_index;}

			void	animate_shape_cockpit();
			void	CopyGroup(const ShapeNum, const ShapeNum);



							  

		private:
			void	MovePointWRTGun(ANGLES&,ANGLES&,Coords3D&,Coords3D&,D3DVECTOR&);

			void DrawHitBox(Obj3DPtr,MATRIX_PTR);
			void draw_shape(Obj3DPtr );

			void  InitAnimData(itemptr);
			SWord  InitLauncherAnim(animptr&, ShapeNum,int packno=0);
			UByte GetNumberOfLaunchers(ShapeNum );
			void	InitUndercarriageAnim(AirStrucPtr);
			void	FakeLauncherAnim(animptr&,ShapeNum,SLong);

			void  imapsphere(UWord,UWord,ImageMapNumber,SWord,SWord,SWord,SWord,bool ispivoted=false);
			void  imapcylinder(UWord,UWord,SLong,ImageMapNumber,UWord,UWord,UWord,UWord,UWord,UWord);
			void  omapcylinder(UWord,UWord,SLong,ImageMapNumber,UWord,UWord,UWord,UWord,UWord,UWord,UByte,UByte);
			void  imaptrailcyl(UWord,UWord,ImageMapNumber,SWord,SWord,SWord,SWord,UWord,UWord,UByte,UByte,SWord,SWord,SWord,SWord);
			void  LineStream(UWord,UWord,SWord,SWord,SWord,SWord,UWord,SWord,SWord,MyGroundVectorPtr,MyGroundVectorPtr,SWord,SWord);
			void  plaintrailcyl(UWord,UWord,SWord,SWord,SWord,SWord,SWord,SWord);
			void  imapsphereQuad(UWord,UWord,ImageMapNumber,SWord,SWord,SWord,SWord);
			Bool  ClipSphere(DoPointStruc&,DoPointStruc&,DoPointStruc&,DoPointStruc&,SLong);
			Bool  ClipCylinder(DoPointStruc&,DoPointStruc&,DoPointStruc&,DoPointStruc&,SLong,SLong);
			Bool  ClipSphereSpin(DoPointStruc&,DoPointStruc&,DoPointStruc&,DoPointStruc&,SLong,SWord);
			void  imapspherespin(UWord,UWord,ImageMapNumber,SWord,SWord,SWord,SWord,SWord);
			Bool  ClipSphereRatio(DoPointStruc&,DoPointStruc&,DoPointStruc&,DoPointStruc&,SLong,SWord,SWord,bool);
			void  FixedPolyOnFloor(Coords3DList*,Coords3DList*,SWord,SWord,SWord,SWord,ImageMapNumber,SWord,SWord,SWord,SWord);

			void	ResetAnimFlags();
			void	AircraftAnim(AircraftAnimData*,Bool pitset=FALSE );
			void	BlokesItemAnim(BlokesAnimData* );
			void	PolyPitItemAnim(PolyPitAnimData* );
			void	SunItemAnim(SunAnimData* );
			void	SetLauncherData(WeapAnimData* ,ShapeNum );
			void	FlameItemAnim(FireAnimData* );
			void	BalloonItemAnim(BalloonAnimData*, Obj3DPtr );
			void	WindsockItemAnim(WindsocAnimData* );
			void	BarageItemAnim(BarageAnimData* );
			void	FireballItemAnim(ExplodeAnimData* );
			void	MoveGunItemAnim(MoveGunAnimData* );
			void	TankItemAnim(MoveGunAnimData* );
			void	TruckItemAnim(MinAnimData*,UByteP);
			void	TrainItemAnim(TrainAnimData* );
			void	TroopItemAnim(TroopAnimData*,ItemPtr);
			void	BridgeItemAnim(ExplodeAnimData* );
			void	BirdLauncherItemAnim(BirdLauncherAnimData*,Coords3D&);

			
			void	AddNewVapourPoint(TrailRecord*,SLong,SLong,SLong,ULong,ULong );
			Float	DoTrailPoint(UWord, SLong, SLong, SLong);
			void*	FindWeapRecord(ShapeNum,SLong&);
			void	AddWeapToAnim(void*,MoveGunAnimData*,LnchrType,int,int&,int&,int&,int,int,bool);

			Bool	SampleSmokePnt(UByteP,SWord&,UByteP,SWord&,UWord);
			SLong	DrawSmokeTrail(SWord,UByteP,ULong,Bool,bool drawIt=true);
			void	AddVapourStreamToDeadList(int,ItemPtr);
			Bool	SampleDustPnt(UByteP,SWord&,UByteP,UWord,SLong,SWord);
			void	AddMassAndDrag(UByteP,int,int,int,int,SLong,SWord);
			void	AddSmokeCloud(TrailRecord*,ShapeNum,int);
			void	LogCollision(ItemPtr,ItemPtr,ShapeNum,UByteP,SLong,int,int,UByte);
			void	AddToTree(int);
			void	RecurseTree(SphTreeTypeP);
			SLong	EmptyTree();
			UWord	GetMuzzleIndex(LnchrType);
			void	DrawDirtTrail(SWord,UByteP,ULong,Bool);
			UWord	CalcDirtDeltas(Coords3DList*,Coords3DList*,UWord,SWord&,SWord&);

			static void SetLineAndDotShade(itemptr,ViewPoint*);
			void UpdateReplayVapourCoords(UByteP	rsdptr, itemptr	itm,animptr&	aptr);
			Bool ReplaySampleSmokePnt(	UByteP		smkinfo,
										SWord		&listindex,
										UByteP		instr_ptr,
										SWord		&Stores,
										UWord		LifeTime,
										SWord		&hdg,
										SWord		&pitch,
										SWord		&roll
										);

			void	AddFuelLauncher(UByteP, int, int);
			void	FakeDustTrail(Coords3D&,SLong,SWord,UByteP);
			void	DrawTempBlobTrail(SLong,UByteP,SLong,Bool);

	static	void	DoDrawTrail(UByteP,Coords3DList*,MyGroundVectorPtr,MyGroundVectorPtr,SLong,SLong,SLong,SLong);

			SWord	WeapInfo(int, const LnchrType);
			bool	FindWeaponRec(void*,const LnchrType,int&);
			void	DrawNonVisibleTrail(const itemptr, const void*, const int, const UWord&, const UByte&, const	ULong);

	static inline	int		GetLightingType(const UByte&);

			void	SetRearGunner(const AirStrucPtr, const SLong&, const SLong&);
			void	GetDefaultHdgPitch(int, SWord&, SWord&);

	inline  void	TransformSmokePoint(const UByteP, Coords3D&);


	static	void	InterpLoop(UByteP);

		protected:

			static	void shape::makeViewLightVec();
			static	SWord shape::plainPolyLight(DoPointStruc**);
			static	bool doingHW3D;

 			static	InterpProc
 					dopoint,		dopolygon,		dosetlc,		dosetcolour,
 					doline,			doret,			doifcross,		dogosub,
 					doifeq,			doifne,			donop,			dogroup,
 					dogoto,			doend,			dowindowdial,	doattitude,
 					dodot,			doscalesize,	dogunsight,		dowheelspray,
 					doifbright,		doquikpoly,		dofadeenvelope,	dowhiteout,
 					donpoints,		don4cmpnts,		do4cmpnt,		dondupvec,
 					dondeltapoints,	dodrawsun,	dosetcolour256,	doswitch,
 					dosetcolourall,	dopoint2x,		do4cmpt2x,		doifcase,
 					donincpnts,		dotransparenton,dotransparentoff,dosphere,
 					dosmokedon,		dosmokedoff,	donormal,		dosmoothpoly,
 					dovector,		dotransformlight,dolshadeon,	dorelpoly,
 					donspheres,		donspheresimapd,doweaponoff,	dodrawreflectpoly,
 					doresetanim,	dospin,			dosetcolourh,	doquiksmoothpoly,
 					dorepos,		dodepthcolour,	dodepthpoly,	doimagemap,
 					docreateipoly,	docreateivert,	dodrawipoly,	docopyivert,
 					dosmthrelpoly,	doquikrelpoly,	donsubs,		dobitsofffx,
 					doondamaged,	dosetmipmap,	donvec,			donextvec,
 					donpoint2x,		docallshape,	dosmokepnt,		dobitsoff,
 					doplumepnt,		doisphere,		dorealisphere,	docreaterpoly,
 					dodrawipolys,	domappoly,		dosetmapmap,	do3dbreak,
 					docylinder,		dontpoints,		dosetmapoff,	dosetmappingplaner,
 					dosetmappingtan,dosmktrail,		dooffsetpnt,	doicylinder,
 					docreatebpoly,	docopybvert,	dodrawbpoly,	dodrawrpoly,
 					dodrawopoly,	dolauncher,		dodial,			docompass,
 					doiswitch,		doincln,		dosetglassrange,drawbetween,
 					doanimation,	dodamage,		doeffect,		docollision,
 					dodrawstation,	docaserange,	doifpiloted,	doniverts,
 					dotrifan,		dotrizag,		dotrifanflat,	dotrizagflat,
 					dostretchpoint,	dostretchmap,	doflipvector,	doflipnvec,
					domorphpoint,	domorphnpoints,	douserealtime,	dotimerphase,
					doblobline,		dowheeldamage,	dolight,		dolighttimer,
					dodigitdial,	donianimverts,	dosetluminosity, dobitsoffcock,
					domorphsphere,	domorphsphereimapd, doheathaze,	doifhard3d,
					domorphnsphrs,	domorphnsphrsimapd,
					dontriangles,donmaxpoints,doanimmatrix,
					doenvanim,dosetpose,dobitsoffbloke,dosetmaterialtype,
					doanimtransform, docreatemirror, dointeractivehitbox,
					dotmorphnpoints, doabsolutetimerphase,
					doanimtransformhp, doontimer, dofinger, donanimvec,
					doambienton,	doambientoff,	domovegun, dobitsoffcockunset,
					doneedle,		dosetblendtype,	dousefadeenvelope,	dorestorealpha,
					docollisiongoto,dosetzbias;

			static	InterpProc*	*InterpTable;
			static	void		DrawSubShape(UByteP);
		};

	extern	class	shape	SHAPE;

#endif

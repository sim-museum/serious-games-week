#ifndef	WORLDINC_Included
#define	WORLDINC_Included
#include	"MOVEMENT.H"
#include	"MYANGLES.H"
#include	"SHAPENUM.G"
#include	"UNIQUEID.H"
#include	"FLYINIT.H"
#include	"BITCOUNT.H"
#include	"MODVEC.H"
#define	DEFAULT_WORLDINC 0

struct	GunnerInfo
{
	ShapeNum	theShape;
	SWord		eyeHdg;
	SWord		eyePitch;
};

typedef class Model* PMODEL;
typedef class AcmModel* PACMMODEL;
typedef class _instruments *PINSTRUMENTS;

#ifndef	NDEBUG
void	DbgMemTest2(void*);
#endif

class	MinAnimData;

typedef	ULong	AnimFlagField;
typedef	UWord	AnimSizeField;

const	AnimSizeField	ANIM_NULL = 0;
 
typedef	char	(MinAnimData::*Animfieldref);
typedef	char	(MinAnimData::*AFR);

enum TAKEOFFPOINT {
		TP_SQUADRONSTART,
		TP_SQUADRONTOUCHDOWN,
		TP_RUNWAYEND,
		TP_TAXI1,
		TP_TAXI2,
		TP_TAXI3,
		TP_SQUADRONTURN,
		TP_FLIGHTTURN,
		TP_ACPARK,
		TP_BOWSER1,
		TP_BOWSER2,
		TP_BOWSER3,
		TP_BOWSER4,
	};	

class	GrpMinAnimData;
class	SunAnimData;
class	ExplodeAnimData;
class	FireAnimData;
class	BalloonAnimData;
class	BarageAnimData;
class	TroopAnimData;
class	TrainAnimData;
class	BlokesAnimData;					
class	WeapAnimData;
class	MoveGunAnimData;
class	TwoGunAnimData;
class	AircraftAnimData;
class	PolyPitAnimData;
class	LauncherAnimData;
class	WindsocAnimData;
class	CloneAnimData;
class	FlareAnimData;
class	ParachuteAnimData;
class	ThugAnimData;
class	MissileAnimData;
class	DebrisAnimData;
class	SmokeTrailAnimData;
struct	Coords3DList;						
class	SimpleAircraftAnimData;
class	BirdLauncherAnimData;
class	BlastAnimData;
class	animptr
{

	void*	ptr;
#ifndef	NDEBUG
	AnimFlagField	flags;
	AnimSizeField	size;
#endif
public:

	animptr()	
	{
		ptr=NULL;
#ifndef	NDEBUG
		size = 0;
		flags = 0;
#endif
	}

	void	operator = (UByteP a){ptr = a;};
	UByte&	operator[] (int a);
	UByte&	operator[] (SWord a);
	UByte&	operator[] (UWord a);
	UByte&	operator[] (UByte a);
	Bool	operator == (void* a){if (ptr==a) return TRUE; return FALSE;}
	int		operator - (animptr& a);
	Bool	operator != (void* a){if (ptr!=a) return TRUE; return FALSE;}
	void	operator += (int a);
	void	operator ++ ();
	UByteP	operator & ();
	ULong	Offset(void*	a);
	inline void	SetItemState(const int);
	inline int	GetItemState();

#ifndef	NDEBUG
void	MemTest();
void	Delete()	{delete [](char*)ptr; ptr=NULL; size = 0; flags = 0;}
void	operator = (animptr& a){ptr = a.ptr; size = a.size; flags = a.flags;};
void	operator = (AnimSizeField a){size = UWord(a);if (a==0){ptr = NULL; flags=NULL;}};
void	operator = (AnimFlagField a){flags = ULong(a);if (a==0){ptr = NULL;size=0;}};

operator MinAnimData*();
operator GrpMinAnimData*();
operator SunAnimData*();
operator ExplodeAnimData*();
operator FireAnimData*();
operator BalloonAnimData*();
operator BarageAnimData*();
operator TroopAnimData*();
operator TrainAnimData*();
operator BlokesAnimData*();		
operator WeapAnimData*();
operator MoveGunAnimData*();
operator TwoGunAnimData*();
operator AircraftAnimData*();
operator PolyPitAnimData*();
operator LauncherAnimData*();
operator WindsocAnimData*();
operator CloneAnimData*();
operator FlareAnimData*();
operator ParachuteAnimData*();
operator ThugAnimData*();
operator MissileAnimData*();
operator DebrisAnimData*();
operator SmokeTrailAnimData*();
operator Coords3DList*();
operator void*();
operator SimpleAircraftAnimData*();
operator BirdLauncherAnimData*();
operator BlastAnimData*();
#else
void	Delete()	{delete [](char*)ptr; ptr=NULL;}
void	operator = (animptr& a){ptr = a.ptr;};
void	operator = (AnimSizeField a){if (a==0)ptr = NULL;};
void	operator = (AnimFlagField a){if (a==0)ptr = NULL;};

operator MinAnimData*(){return (MinAnimData*)ptr;}
operator GrpMinAnimData*(){return (GrpMinAnimData*)ptr;}
operator SunAnimData*(){return (SunAnimData*)ptr;}
operator ExplodeAnimData*(){return (ExplodeAnimData*)ptr;}
operator FireAnimData*(){return (FireAnimData*)ptr;}
operator BalloonAnimData*(){return (BalloonAnimData*)ptr;}
operator BarageAnimData*(){return (BarageAnimData*)ptr;}
operator TroopAnimData*(){return (TroopAnimData*)ptr;}
operator TrainAnimData*(){return (TrainAnimData*)ptr;}
operator BlokesAnimData*(){return (BlokesAnimData*)ptr;}
operator WeapAnimData*(){return (WeapAnimData*)ptr;}
operator MoveGunAnimData*(){return (MoveGunAnimData*)ptr;}
operator TwoGunAnimData*(){return (TwoGunAnimData*)ptr;}
operator AircraftAnimData*(){return (AircraftAnimData*)ptr;}
operator PolyPitAnimData*(){return (PolyPitAnimData*)ptr;}
operator LauncherAnimData*(){return (LauncherAnimData*)ptr;}
operator WindsocAnimData*(){return (WindsocAnimData*)ptr;}
operator CloneAnimData*(){return (CloneAnimData*)ptr;}
operator FlareAnimData*(){return (FlareAnimData*)ptr;}
operator ParachuteAnimData*(){return (ParachuteAnimData*)ptr;}
operator ThugAnimData*(){return (ThugAnimData*)ptr;}
operator MissileAnimData*(){return (MissileAnimData*)ptr;}
operator DebrisAnimData*(){return (DebrisAnimData*)ptr;}
operator SmokeTrailAnimData*(){return (SmokeTrailAnimData*)ptr;}
operator Coords3DList*(){return (Coords3DList*)ptr;}
operator void*(){return (void*)ptr;}
operator SimpleAircraftAnimData*(){return (SimpleAircraftAnimData*)ptr;}
operator BirdLauncherAnimData*(){return (BirdLauncherAnimData*)ptr;}
operator BlastAnimData*(){return (BlastAnimData*)ptr;}
#endif


};



typedef	struct WayPoint	*WayPointPtr;
typedef	FormationTypeIndex	FORMATIONDESC;
typedef	void	*msgptr;
struct	WEAPCLASS
{
	UWord	group,entry;
};
typedef	void	*CALLPTR;
typedef	void	*LIGHTS;
typedef	void	*animrtnref;
typedef	void	*shpintrpptr;
typedef	void	*weapptr;

struct	PlaneType;
typedef	PlaneType	*ClassPtr;

#define	TDXBASE	0
#define	TDZBASE	0

#define MAXNUMBEROFTRANSIENTS 64

struct	UNIQUE_ID
			{
				FIRSTFIELD (UWord,UniqueID,count,13)
				BITFIELD(Bool,changed,14,14)

				LASTFIELD(Bool,commsmove,	15,15)

#ifdef	TRACKBADASSIGNMENTS	
			operator=(UNIQUE_ID&);
#endif
			};

enum	ITEM_SIZE {	ItemBaseSize,WayPointSize,
						ItemSize,
						HdgSize,
						HPSize,
						RotatedSize,
						MovingSize,
						MobileSize,TransientSize,VIEWPOINTSIZE2,
						FormationSize,
						ShipSize,
						AirStrucSize,

						ITEMBASESIZE=0,WAYPOINTSIZE,
						ITEMSIZE,
						HDGSIZE,
						HPSIZE,
						ROTATEDSIZE,
						MOVINGSIZE,
						MOBILESIZE,TRANSIENTSIZE,VIEWPOINTSIZE,
						FORMATIONSIZE,
						SHIPSIZE,
						AIRSTRUCSIZE,


						ITEM_SIZE_ALIGN=255
						};

struct	ITEM_STATUS
{
	FIRSTFIELD	(UWord,	Bool,BlueLaunch,0)
		BITFIELD(Bool,ManLaunch,1,1)
		BITFIELD(Bool,Drawn,2,2)
		BITFIELD(ITEM_SIZE,size,3,7)
		BITFIELD(UByte,deadtime,8,12)
		BITFIELD(UByte,deadscale,13,14)
		LASTFIELD(Bool,deaded,15,15)

	ITEM_STATUS()
	{
#ifdef	__MSVC__
		overview_BlueLaunch.value=0;
#endif
	}
	ITEM_STATUS(Bool bl,Bool ml=FALSE,Bool d=FALSE,ITEM_SIZE is=ITEMBASESIZE,UByte dt=0,UByte ds=0)
	{
		BlueLaunch=bl;
		ManLaunch=ml;
		Drawn=d;
		size=is;
		deadtime=dt;
		deadscale=ds;
	}
#ifdef	TRACKBADASSIGNMENTS	
			operator=(ITEM_STATUS&);
#endif
};

inline ITEM_STATUS SetStatus(UByte dt,UByte ds) {ITEM_STATUS rv(TRUE,TRUE,TRUE,ITEMBASESIZE,dt,ds);return rv;};

struct	EventLog
{
		enum		Stage
				{	EMPTY,UNSEEN,SEENBYOTHERS,ATTACKEDBYOTHERS,
					SEENBYPLAYERS,HOSTILE,SPOTTEDDOGFIGHT,
					APPROACHED,ATTACKED,DAMAGED,KILLED,TAKEOFF,
					BENTWING,FATALCRASH,CRASHLAND,CRASHLANDTOOFAST,
					LANDOK,LANDOKATHOME,MIDAIRCOLLISION,
					DAMAGEDSTATIC,DAMAGEDTRUCK,KILLEDSTATIC,KILLEDTRUCK,
					PARACHUTED,
				};
	Stage	stage;
	EventLog()	{stage=UNSEEN;}

};
struct	EventLogPtr:EventLog
{
	EventLog* operator->()	{return this;}
	void	operator= (const int)	{;}
};

typedef Bool	TellLeader;
enum	NextLeadAct {NL_OnCourse,NL_CircleFlights,NL_CircleSingles,NL_Flights,NL_DoubleFlighs,NL_PrevRipple,NL_PrevDouble,NL_align=255};
enum	NextFollAct {NF_PersonalThreat,NF_CircleSingle,NF_Single,NF_Double,NF_ReDouble,NF_align=255};
class	ItemBase		;
class	item			;
class	hdgitem			;
class	hpitem			;
class	rotitem			;
class	MovingItem		;
class	mobileitem		;
class	TransientItem	;
class	formationitem	;
class	shipitem		;
class	AirStruc		;
struct	info_itemS;
struct	info_base;
struct	info_waypoint;
struct	info_grndgrp;
struct	info_airgrp;

struct	SAGAirstruc;
struct	SAGairgrp;

typedef ItemBase		*ItemBasePtr;
typedef item			Item,*ItemPtr,*itemptr;
typedef hdgitem			*HdgItemPtr;
typedef hpitem			*HpItemPtr;
typedef rotitem			*RotItemPtr;
typedef MovingItem		*MovingItemPtr;
typedef mobileitem		MobileItem,*MobileItemPtr;
typedef TransientItem	*TransientItemPtr;
typedef formationitem	FormationItem,*FormationItemPtr;
typedef shipitem		*ShipItemPtr;
typedef	AirStruc		*AirStrucPtr;

class	ItemBase
{
protected:
	ItemBase()	{Status.size=ItemBaseSize;(UWord&)uniqueID=(UWord&)Status=0;}
public:
	~ItemBase();
static	ULong	desposrange;
static	COORDS3D despos;

static	bool	OverFrance(Coords3D&);
	bool	OverFrance()
	{
		return ItemBase::OverFrance(this->World);
	}

	void	operator	delete(void*);
#ifndef	__BCPLUSPLUS__
	void	operator	delete(void* p,const char*,int)	{operator delete(p);}
#endif
	UNIQUE_ID	uniqueID;
	ITEM_STATUS	Status;
	COORDS3D	World;

#ifndef NDEBUG
#ifdef _OLDWORLD
	COORDS3D OldWorld;
	int		 OldSector;
#endif
#endif

#ifdef __WATCOMC__
#pragma warning	690	6
#endif
#ifdef	worldincassert
	#undef	worldincassert
#endif

#if !defined(NOWORLDINCASSERT) && defined(__MSVC__)
#if !defined(NDEBUG) && defined(GOTASSERT)
	#define	worldincassert
#else

#endif
#endif
#ifdef	__BCPLUSPLUS__
#define	__forceinline
#endif
__forceinline	ItemBase& operator*()	
		{return *this;}
__forceinline	ItemBase* operator->()	
		{return this;}
__forceinline	operator bool()
		{return this!=NULL;}
__forceinline	bool	operator !()
		{return this==NULL;}
__forceinline 	operator	ItemBase* ()
		{return(ItemBase*) (this);}

#ifndef	worldincassert
__forceinline 	operator	item* ()	  	{
	 			return(item*) (this);	}
__forceinline 	operator	WayPoint* ()  	{
	 			return(WayPoint*) (this);	}
	 
__forceinline 	operator	hdgitem* ()  	{
	 			return(hdgitem*) (this);	}
	 
__forceinline 	operator	hpitem* ()  	{
	 			return(hpitem*) (this);	}
	 
__forceinline 	operator	rotitem* ()  	{
	 			return(rotitem*) (this);	}
	 
__forceinline 	operator	mobileitem* ()  	{
	 			return(mobileitem*) (this);	}
	 
__forceinline 	operator	MovingItem* ()  	{
	 			return(MovingItem*) (this);	}
	 
__forceinline 	operator	TransientItem* ()  	{
	 			return(TransientItem*) (this);	}
	 
__forceinline 	operator	FormationItemPtr ()  	{
	 			return(FormationItemPtr) (this);	}
	 
__forceinline 	operator	ShipItemPtr ()  	{
	 			return(ShipItemPtr) (this);	}
	 
__forceinline 	operator	AirStrucPtr ()  	{
	 			return(AirStrucPtr) (this);	}
 
__forceinline	operator    info_itemS*	()		{
				return	(info_itemS*)(this);	}

__forceinline	operator    info_base*	()		{
				return	(info_base*)(this);	}

__forceinline	operator    info_waypoint*	()		{
				return	(info_waypoint*)(this);	}

__forceinline	operator    info_grndgrp*	()		{
				return	(info_grndgrp*)(this);	}

__forceinline	operator    info_airgrp*	()		{
				return	(info_airgrp*)(this);	}
__forceinline	operator    SAGAirstruc*	()		{
				return	(SAGAirstruc*)(this);	}
__forceinline	operator    SAGairgrp*	()		{
				return	(SAGairgrp*)(this);	}
#else
 	operator	item* ()	  	{
			 if (this)	 assert (Status.size>=ItemSize);
	 			return(item*) (this);	}
 	operator	WayPoint* ()  	{
			 if (this)	 assert ( Status.size==WayPointSize);
	 			return(WayPoint*) (this);	}
	 
 	operator	hdgitem* ()  	{
			 if (this)	 assert ( Status.size>=HdgSize);
	 			return(hdgitem*) (this);	}
	 
 	operator	hpitem* ()  	{
			 if (this)	 assert ( Status.size>=HPSize);
	 			return(hpitem*) (this);	}
	 
 	operator	rotitem* ()  	{
			 if (this)	 assert ( Status.size>=RotatedSize);
	 			return(rotitem*) (this);	}
	 
 	operator	MovingItem* ()  	{
			 if (this)	 assert ( Status.size>=MovingSize);
	 			return(MovingItem*) (this);	}
	 
 	operator	mobileitem* ()  	{
			 if (this)	 assert ( Status.size>=MobileSize);
	 			return(mobileitem*) (this);	}
	 
 	operator	TransientItem* ()  	{
			 if (this)	 assert ( Status.size>=TransientSize);
	 			return(TransientItem*) (this);	}
	 
 	operator	FormationItemPtr ()  	{
			 if (this)	 assert ( Status.size>=FormationSize);
	 			return(FormationItemPtr) (this);	}
	 
 	operator	ShipItemPtr ()  	{
			 if (this)	 assert ( Status.size>=ShipSize);
	 			return(ShipItemPtr) (this);	}
	 
 	operator	AirStrucPtr ()  	{
			 if (this)	 assert ( Status.size>=AirStrucSize);
	 			return(AirStrucPtr) (this);	}

	operator    info_itemS*	()		{
			 if (this)	 assert (Status.size>=ItemSize);
				return	(info_itemS*)(this);	}

	operator    info_base*	()		{
				return	(info_base*)(this);	}

	operator    info_waypoint*	()		{
			 if (this)	 assert ( Status.size==WayPointSize);
				return	(info_waypoint*)(this);	}

	operator    info_grndgrp*	()		{
			 if (this)	 assert ( Status.size>=MobileSize);
				return	(info_grndgrp*)(this);	}

	operator    info_airgrp*	()		{
			 if (this)	 assert ( Status.size>=AirStrucSize);
				return	(info_airgrp*)(this);	}

	operator    SAGAirstruc*	()		{
	 		 if (this)	assert (Status.size>=AirStrucSize);
				return	(SAGAirstruc*)(this);	}
	operator    SAGairgrp*	()		{
	 		 assert (this && Status.size>=AirStrucSize);
				return	(SAGairgrp*)(this);	}
#endif
#ifdef	worldincassert
	#undef	worldincassert
#endif
};

inline	COORDS3D&	operator += (COORDS3D& trg,COORDS3D& src)	{trg.X+=src.X;trg.Y+=src.Y;trg.Z+=src.Z;return(trg);}
inline	COORDS3D&	operator -= (COORDS3D& trg,COORDS3D& src)	{trg.X-=src.X;trg.Y-=src.Y;trg.Z-=src.Z;return(trg);}
inline	COORDS3D&	operator += (COORDS3D& trg,ItemBase* src)	{trg.X+=src->World.X;trg.Y+=src->World.Y;trg.Z+=src->World.Z;return(trg);}
inline	COORDS3D&	operator -= (COORDS3D& trg,ItemBase* src)	{trg.X-=src->World.X;trg.Y-=src->World.Y;trg.Z-=src->World.Z;return(trg);}

struct WPOverlayItem:public ItemBase
{	WayPointPtr	next;	WPOverlayItem()	{next=NULL;}	};
struct ItemOverlayWP:public ItemBase
{	ItemPtr	Next;		ItemOverlayWP()	{Next=NULL;}	};
struct InfoItemFlag:public ItemBase
{	int		Minus1;};
typedef	InfoItemFlag*	InfoItemFlagPtr;

struct	WayPoint:public	WPOverlayItem
{
	friend	COORDS3D* FindDesPos(WayPointPtr);
	void	operator delete(void* obj)	{::operator delete(obj);}
#ifndef	__BCPLUSPLUS__
	void	operator	delete(void* p,const char*,int)	{operator delete(p);}
#endif
	WayPointPtr		prev;
	SLong			range;
	itemptr			target;
	SLong			ETA;
	SLong			_vel;
	ONLYFIELD(UWord,BFieldWaypointActions,action);
	ONLYFIELD(UByte,WPNames,wpname);
	UByte			wpnum;
	ONLYFIELD(UWord,UniqueID,skipunder);
	ONLYFIELD(UWord,UniqueID,skipover);
	SWord			DUMMYSPARE;
protected:
	WayPoint*	NextWP(UniqueID uniqueID);
public:
	WayPoint*	NextWP(MobileItemPtr owner);
	WayPoint*	NextWP(AirStrucPtr sagableowner);

	WayPoint()	{Status.size=WayPointSize;target=NULL;next=prev=NULL;
					skipunder=UID_Null;skipover=IllegalSepID;}
	COORDS3D*	FindDesPos();
	WayPointPtr		FindWP(WPNames name);
#ifdef TRACKBADASSIGNMENTS
	operator=(WayPoint&);
#endif

};
COORDS3D* FindDesPos(WayPointPtr w);

struct	FormationType;

class	item:public	ItemOverlayWP
{
public:
	animptr		Anim;
	ONLYFIELD(UWord,ShapeNum,shape);
	ONLYFIELD(UWord,UniqueID,SGT);

static	ANGLES	PitchIntercept;
static	ANGLES	HdgIntercept;
static	SLong	Range;
	void	firstshape(UWord ,animptr );
	void	nextshape(UWord ,animptr );
	void	firstweap(UWord ,animptr );
	void	nextweap(UWord	,animptr );
	int		Distance3D(COORDS3D*);
static int	Distance3D(COORDS3D*, COORDS3D*);
	FP		Distance3DSquared(COORDS3D*);
	FP		DistanceApprox(COORDS3D*, COORDS3D*);
	void InterceptandRange (COORDS3D*);
static 	void item::InterceptandRange (COORDS3D* subject, COORDS3D* target);
	void InterceptandRange (ItemBasePtr i) {InterceptandRange(&i->World);}
	UByte&	AnimByte(Animfieldref);

	item()	{Status.size=ItemSize;Next=NULL;SGT=UID_NULL;shape=ShapeNum(0);}
#ifdef TRACKBADASSIGNMENTS
	operator=(Item&);
#endif
	COORDS3D*	Formation_xyz(ANGLES hdg,FormationType* formtype,int formindex);
};

inline	ItemBase::~ItemBase()
{	if ((int)Status.size>=(int)ItemSize)
	{
		((ItemPtr) this)->Anim.Delete();
	}
}

class	hdgitem:public	item
{
public:
	ANGLES		hdg;
	hdgitem()	{Status.size=HdgSize;}
	void	operator delete(void* obj)	{::operator delete(obj);}
#ifndef	__BCPLUSPLUS__
	void	operator	delete(void* p,const char*,int)	{operator delete(p);}
#endif
};

class	hpitem:public	hdgitem
{
public:
	ANGLES		pitch;
	hpitem()	{Status.size=HPSize;}
	void	operator delete(void* obj) {::operator delete(obj);}
#ifndef	__BCPLUSPLUS__
	void	operator	delete(void* p,const char*,int)	{operator delete(p);}
#endif
};

class	rotitem:public	hpitem
{
public:
	ANGLES		roll;
	rotitem()	{Status.size=RotatedSize;}
	void	operator delete(void* obj) {::operator delete(obj);}
#ifndef	__BCPLUSPLUS__
	void	operator	delete(void* p,const char*,int)	{operator delete(p);}
#endif
};

class	MovingItem:public	rotitem
{
public:

void CalcNewPos(SLong deltax,SLong deltay,SLong deltaz);

	SLong	vel_x,
			vel_y,
			vel_z,
			vel_;

	MovingItem()	{Status.size=MovingSize;}
};

class WorldStuff;
class	shape;
typedef shape Shape;
class	mobileitem:public	MovingItem
{
	friend class item;
	friend class ManualPilot;
	friend class Replay;
	friend class DPlay;
	friend class Persons2;	friend class Persons3;
	friend class TransObj;
	friend	void SendInit2Packet ();
	friend Shape;
	friend class State3dOnGoing;
	friend class ArtInt;
	friend class TrgListProc;
	friend class BoxCol;

public:
static	void MoveList(MobileItemPtr entry,WorldStuff& world);
private:
static	MobileItemPtr	MobileList;
protected:
static	void MoveItem(MobileItemPtr entry,WorldStuff&);
static	MobileItemPtr	ACList;
static	MobileItemPtr	SAGList;
public:
static  WorldStuff*		currworld;
static	UByte	timerseed;
static int	timeofday;
static	void SetWorld(WorldStuff* w)	{currworld=w;}
static	WorldStuff& GetWorld() {return *currworld;}
	void	operator delete(void* obj)	{::operator delete(obj);}
#ifndef	__BCPLUSPLUS__
	void	operator	delete(void* p,const char*,int)	{operator delete(p);}
#endif
static	void MoveAll(WorldStuff& world);
static	MobileItemPtr	GetACList(){return ACList;}
static	MobileItemPtr	GetSAGList(){return SAGList;}

	MobileItemPtr			nextmobile;
	WayPointPtr	waypoint;


	FIRSTFIELD( UByte,	AutoMoveCodeTypeSelect,movecode,	5)
	LASTFIELD(			Nationality,nationality,			6,7)

	mobileitem()	{Status.size=MobileSize;waypoint=NULL;}
	void AddToList();

void	ExecuteWayPointAction ();
void	DoWayPointAction (AutoMoveCodeTypeSelect	oldmove,WayPointPtr	oldwp,BFieldWaypointActions wpa);

void	NextWayPoint ();
void	TeleportWayPoint ();
BFieldWaypointActions
		EndLoopWayPoint ();
BFieldWaypointActions
		MidLoopWayPoint ();
bool	EscorteePastWP(WayPointPtr);
void	ForceBreakLoopWayPoint();		
void	WaitDeadWayPoint ();
void	StartBombing ();
void	StartStraffe ();
void	LandingWayPoint ();
void	KillItNow ();
COORDS3D*	FindDesPos();
void	CalcXYZVel ();
void	NewPosition ();
static	void	WinMove (int timeofday,WorldStuff* worldref);
static	void DosMove (int timeofday,WorldStuff* worldref);
WorldStuff* GetCurrWorld () { return currworld; }

static	void	ResetACGears();

void	BlokeDawdle();
void	BlokeTalk();
void	EmergencyService();

};

class	TransientItem:public	mobileitem
{
public:
	static int transcount;
	void	operator delete(void* obj)	{::operator delete(obj);}
#ifndef	__BCPLUSPLUS__
	void	operator	delete(void* p,const char*,int)	{operator delete(p);}
#endif
	TransientItem()
	{
		Status.size=TransientSize;
		transcount++;
		isDeleted=0;
		isArmed=0;
		isOwned = 0;
		TmpLaunchTime = 0;
	}
	void AddToList();
static	TransientItemPtr	TransientList;
static	void MoveTransList(TransientItemPtr entry, WorldStuff& world);
static	void MoveTransItem(TransientItemPtr entry,WorldStuff&);
static	void MoveAllTrans(WorldStuff& world);

	void	CalcVels();
	void	BombPitch();


	UByte	CollTestEnabled		:1,
			CollSuccessTrans	:1,
			isOwned				:1,
			isDeleted			:1,
			isArmed				:1;

	UWord	DrawOffset;
	itemptr	Launcher;
	itemptr Target;
	SLong	LaunchTime;

	TransientItemPtr	nexttrans;
	TransientItemPtr	nexttogo;

	UWord	TransRandom;
	UWord	TmpLaunchTime;
	ULong	TimeOfLaunch;

};

struct	ContourList;

class	formationitem:public	mobileitem
{
public:
	ONLYFIELD(UByte,FormationIndex,formpos);

	ONLYFIELD(UWord,	FormationTypeIndex,formation);

	FIRSTFIELD(UWord,	Bool,slowdownleader,		1)
		BITFIELD(		InFormation,information,	2,7)
		BITFIELD(		UWord,duty,				8,13)
		BITFIELD(		Bool,advantage,				14,14)
	LASTFIELD(		Bool,disadvantage,			15,15)


	FormationItemPtr
				leader,
				follower;

FormationItemPtr&	Leader()	{return (leader);}
FormationItemPtr&	Follower()	{return (follower);}
	ClassPtr	classtype;

	ContourList*	contourlist;
	
	UWord		manoeuvretime;

	formationitem()
	{	Status.size=FormationSize;
		leader=NULL;follower=NULL;contourlist=NULL;
	}

	void	operator delete(void* obj)	{::operator delete(obj);}
#ifndef	__BCPLUSPLUS__
	void	operator	delete(void* p,const char*,int)	{operator delete(p);}
#endif
	SWord TimeLeft();
	void SetManoeuvreTime (UWord time=6000);
	void	AutoTaxi ();
	void	AutoTaxiCornerUpTo();
	void	AutoTaxiCornerTurn();
	void	WaitToTaxi();
	SLong CalcReqVel ();
	Bool CalcVel ();
	Bool CalcVelSub (SLong reqvel);
	Bool CalcHdgRollFlat ();
	Bool AutoCalcPitch ();
	void MoveRollToZero(SWord	reqdeltahdg);	
	void GetFollower_xyz (FormationTypeIndex formationtype, FormationItemPtr leader = NULL);
	void BreakForm();
	void RemoveDeadMember();
	void	DisperseWayPoint();
	void	FighterLimitWayPoint();
#ifdef	FILE_Included
bool	PlayerSequenceAudible(FileNum f);
#endif

	ItemPtr				SelectTarget(ItemPtr currtarget,int* selectedelt=NULL,int counter=0);
	int					SelectElement(ItemPtr currtarget,int counter=0);
	FormationItemPtr	SelectConvoyMember(FormationItemPtr curr,int count);
	bool				EnoughDamage3D(ItemPtr currtarget);
	bool				FormationItem::SelectedElement(ItemPtr currtarget,int counter=0,Coords3D* coords=&despos);

	void	AutoBloke();
	void	AutoEmergencyVehicle();
	void	AutoSlowTaxi ();


};

class	shipitem:public	formationitem
{
public:
	shipitem()	{Status.size=ShipSize;}
};

class	SquadronBase;
struct	ai_info
{
	SquadronBase*	diaryptr;

	itemptr		unfriendly,
				spottedunfriendly[4],
				homebase;
	AirStrucPtr	Unfriendly()	{return *unfriendly;}
	AirStrucPtr	attacker;
	ONLYFIELD(UByte,SkillType,combatskill);
		enum	SubMethod {
			SM_ANYA2A,
			SM_NOTBOMBERS		=1,
			SM_NOTFIGHTERS		=2,
			SM_MASK_A2A			=0x03,
			SM_DOSTRAFFEGROUND	=4,

			SM_ATTACKMETHODUNDEFINED = 0,
			SM_DIVEANDZOOM = 8,
			SM_HEADON = 16,
			SM_LINEABREAST = 24,
			SM_LINEASTERN = 32,
			SM_VIC = 40,
			SM_INDIVIDUAL = 48,
			SM_ATTACKMETHODSALL = 56,
			SM_MASK_FIRST		=0x38,
			SM_RETURN_ESCORT	=0x40,
			SM_109RETURNING		=0x80
		};
		FIRSTFIELD(ULong,UByte,ManStep,4)
		BITFIELD(		Bool,radiosilent,			5,5)
		BITFIELD(		Bool,simpleacm,				6,6)
		BITFIELD(		Bool,beenseen,				7,7)
		BITFIELD(		SubMethod,submethod,		8,15)
		BITFIELD(		MANOEUVRE,manoeuvre,		16,22)
		BITFIELD(		Bool,moved,					23,23)
		LASTFIELD(		int,pilotnum,				24,31)
	UByte	morale;
	SByte	moraleinc;

	ONLYFIELD(UByte,tThreatLevel,			threatlevel);
	ONLYFIELD(UByte,tAggressionLevel,		aggressionlevel);
	ONLYFIELD(UByte,tFirstEncounterTactics,	firsttactic);
	ONLYFIELD(UByte,AcTactics,		elementtactics);
	ONLYFIELD(UByte,AcTactics,		flighttactics);
	ONLYFIELD(UByte,AcTactics,		squadrontactics);
	ANGLES		desiredroll,
				desiredpitch,
 				desiredaoa,
				oldpitchI,
				oldoldpitchI,
				oldoldoldpitchI,
				oldhdgI,
				oldoldhdgI,
				oldoldoldhdgI,
				desiredhdg;

	Float		desiredturn,
				desiredpitchrate;
	ULong		desiredrange,
				desiredalt;
	SLong		deltapitchsum;

	ULong&			DesEta()			{return desiredrange;}
	SLong&			DesVel()			{return deltapitchsum;}
	WayPointPtr&	LastClipped()		{return *(WayPointPtr*)&desiredroll;}
	BFieldWaypointActions& LastAction()	{return *(BFieldWaypointActions*)&desiredaoa;}
	ULong&			Lettering()			{return	*(ULong*)&oldoldpitchI;}
	EventLogPtr	eventlog;
	ai_info()	{unfriendly=homebase=NULL;attacker=NULL;eventlog=NULL;diaryptr=NULL;for(int i=0;i<4;i++)spottedunfriendly[i]=NULL;}
	enum	{PROPER_PILOT_MAX=1};
	int	squadnum()	{ return pilotnum-(int)PROPER_PILOT_MAX;	}
};
struct	weap_info
{
	int		reloadmass;
	int		reloaddrag;
	int		mass;
	int		drag;
};
struct	weap_ctl
{
	weap_info	right;
	weap_info	centre;
	weap_info	left;
	
	SWord		ShootDelay;
	FIRSTFIELD(UWord,Bool,UseIntFuel,0)
	BITFIELD(		Bool,FuelDumped,1,1)
	BITFIELD(		Bool,StoresDumped,2,2)
	BITFIELD(		Bool,Ejected,3,3)
	BITFIELD(		Bool,reportedbingo,4,4)
	BITFIELD(		Bool,reportedbingohurting,5,5)
	LASTFIELD(		int,Weapons,11,15)
	SByte	weapontype;
	UByte	shpweapindex;
	SWord		weapforce;
};

struct	flight_ctl
{
	AirStrucPtr	nextflight,
				leadflight,
				expandedsag;

	AirStrucPtr	leadelt();
	SWord		numinsag;
	SWord		rpm,
				thrustpercent;
	SWord		propsetting;

	ANGLES		cpitch;
	WayPointPtr	backupWP;
	SLong
				gforce;
	SLong		groundlevel;
	ONLYFIELD(UWord,FormationIndex,originalformpos);

	SByte		redeffect;
	UByte		callname;
	UByte		callnum;
	UByte		AeroDeviceCnt;

	SWord		aileron,
				elevator,
				rudder;


	PMODEL		pModel;
	PACMMODEL	pAcmModel;
	PINSTRUMENTS	pInst;

	Float		dhdg;

	int			fuel_content[4];
	bool		use_this_tank[4];

	SWord		rpm1;

	SWord		FuelCockPos;


	flight_ctl()	{backupWP=NULL;nextflight=leadflight=NULL;}

};

struct RequiredBankDataElement
	{
		ANGLESInst hdg; ANGLESInst roll;
	};

Bool NewModel (AirStrucPtr const);
void DeleteModel (AirStrucPtr const);

class	ACMAirStruc;
class	MoveAirStruc;
struct	SAGAirstruc;
struct	FormationType;
struct	WaypointOffsetSub;	
struct	GroupItterator;
typedef FormationType* SingleFormation;
class	AirStruc:public shipitem
{
public:
	UNIQUE_ID	lasthitter;

public:		
	ai_info		ai;
	weap_ctl	weap;
	flight_ctl	fly;

	FIRSTFIELD(UWord,UniqueID,CommsOwner,13)
	BITFIELD(Bool,sentcontracted,14,14)
	LASTFIELD(Bool,sentexpanded,15,15)


	operator   ACMAirStruc*()	{return  (ACMAirStruc*)this;}
	operator   MoveAirStruc*()	{return  (MoveAirStruc*)this;}
	operator   SAGAirstruc*()	{return  (SAGAirstruc*)this;}
	SAGAirstruc&   SAG()	{return  *(SAGAirstruc*)*this;}
	ACMAirStruc&   ACMAS()	{return  *(ACMAirStruc*)*this;}
	MoveAirStruc&   Move()	{return  *(MoveAirStruc*)*this;}

static UWord airdensityratiosquareroot[];

static UWord vel_to_aoa[];

	AirStruc()
	{
		Status.size = AirStrucSize;
		NewModel (this);
	}
	~AirStruc()
	{
		DeleteModel (this);
	}
#ifdef TRACKBADASSIGNMENTS
	operator=(AirStruc&);
#endif

	void AddToList();
	void	operator delete(void* obj)	{::operator delete(obj);}
#ifndef	__BCPLUSPLUS__
	void	operator	delete(void* p,const char*,int)	{operator delete(p);}
#endif

	void	AirStruc::TrackBogey();
	void	AirStruc::TrackBandit();

	void	FirstTimeInCombatMsg();
	bool	OutNumbered(AirStruc* trg);

	void	InformOfDanger(AirStruc* caller, AirStruc* callee);
	void AirCombat();
	void BreakCallandReaction(AirStrucPtr buddy,AirStrucPtr currac,AirStrucPtr unf);
	void BreakCallReaction(AirStrucPtr currac,AirStrucPtr unf);
	AirStrucPtr	FindFreeAcInGroup();
	void	SetLettering(int letteringcode);

	void SetDesiredVel();

	void	AutoToGrndPitchRoll(ANGLES grndroll,ANGLES grndpitch);
	void	SimpleMoveToRoll (SWord);
	UWord	CalcMaxPitchRate();

	void	FireABullet(SWord delaybetweenbursts,Bool isArmed=TRUE);
	void	FireARocket(SWord delaybetweenbursts,Bool isArmed=TRUE);
	Bool CheckForAnyWeapon();
	Bool CheckForWeapon(UByte ltype);
	Bool ChooseAWeapon();
	Bool CarryingNapalm();
	Bool SelectBombTarget(Bool NewTarg);
	Bool AnyoneInPhaseN(char PhaseNum);
	Bool IsThisBombLeader();
	bool IsLocalLeader();
	UWord CountGroup();
	COORDS3D* RotateToHdg(COORDS3D GlobDelta, COORDS3D& LocalDelta, ANGLES Heading);
	UniqueID FindLeadUID();
	void WindTrackCorrection(SLong, SWord, SWord, SLong&, SWord&, SWord&);
	void WindBulletDrift    (SLong, SWord, SWord, SLong&, SWord&, SWord&);
	void CalcBulletVel(SLong MuzVel, SWord &Hdg, SWord &Pitch, SLong &BullVel);
	void CalcBulletVel(SLong MuzVel, SLong posx, SLong posy, SLong posz, SLong& vx, SLong& vy, SLong& vz);

	Bool	HasSmoked();
	AirStrucPtr	FlyEscortTo();
	AirStrucPtr	FindLeadCandidate();
	AirStrucPtr	FindFormpos0();
	void	ChainBingoMessage(bool atbingohurting);

public:
AirStrucPtr&	Leader()	{return *(AirStrucPtr*)(&leader);}
AirStrucPtr&	Follower()	{return *(AirStrucPtr*)(&follower);}
	UByte	CombatFactor();
	UByte	FlyingFactor();

	void BreakForm();
	void SAGBreakForm();
	bool ShouldDumpAndRun(bool FromSpot, bool FromKill, AirStrucPtr Enemy = NULL);
	void DumpAndRun();

	Bool	IsUsingPilotedAcLog();
	COORDS3D*	FindDesPos ();
	COORDS3D*	InterceptandRangeFindDesPosAndVel();
static void		GenWaypointOffsetSub(FormationTypeIndex formation,WaypointOffsetSub& wos,bool isescort);
static	int		ModifyHdgRangeForFormation(int dhori);

	COORDS3D* FindCombatPos ();
	void GetFlightLeader_xyz (FormationTypeIndex formationtype, FormationItemPtr leader = NULL);
	void	GetFollower_xyz (FormationTypeIndex	formationtype, AirStrucPtr leader);
	void GetEscort_xyz (FormationTypeIndex formationtype, FormationItemPtr leader = NULL);
	COORDS3D* PositionWRTLeader (AirStrucPtr lf = NULL);
	COORDS3D* PositionTakeOffWRTLeader (AirStrucPtr lf = NULL);
	void SetManualFlightParams ();
	void LeaderBreakOff ();
	SWord RequiredDRoll (SWord);
	SWord RequiredDRollSub (SWord);
	void AirStruc::RemoveFuelLeakage(weap_info weapinfo, SWord Xpos, UWord NFrames);

	void FuelLeft (FP FuelRate);
	Bool AutoCalcPitch ();
	void NewPosition (bool withwind = true);
	void NewDeadPosition ();
	void CalcNewPosWithWind(SLong deltax,SLong deltay,SLong deltaz,SLong groundlevel);
	void	CalcXYZVel ();
	void	CheckManualCourse();
	Bool	FuelShort(int excesstime,int* avail=NULL,int* safety=NULL );
	Bool	AircraftDamaged();
static	void PrelimActivePilotChk ();
static	SkillType IncSkill (AirStrucPtr,SWord aircraft_no);
static	void PlayerDecision ();
static	void ModifySquadronMorale(MoraleType);
static	void ModifyPilotMorale(SWord, MoraleType);
static	void ModifyPlayerMerit(DeltaMeritType);
	ANGLES AirStruc::BestClimbAngle();
	Bool	IsHealthyMovecode(ULong&);

	SLong  CalcBestClimbSpeed();
	SWord  CalcBestClimbPitch();
	SLong  CalcMaxVelSL ();
	SLong  CalcMaxVelDive ();
	SLong  CalcAccel(SLong);
	void   AddAccel2Vel(SLong Accel);
	Bool CalcVelAlt ();
	Bool CalcVelAlt (SLong	reqvel);
	Bool CalcHdgRollLimited ();
	Bool CalcHdgRollLimited (SWord reqdeltahdg);
	void	SetWeaponForce(SLong mass=0,SLong velocity=0,SLong delay=1);
	void	SetFlightParams (bool dotimestuff=true);
	void	SetMaccaVels();

	Coords3D*	GetTakeOffPos(UniqueID takeoffID,Coords3D& postofill=despos);
	Coords3D*	GetTakeOffPoint(TAKEOFFPOINT point, Coords3D& postofill=despos);
	Bool	AmISmoking();

																	  
	AirStrucPtr	GroupLeader()
	{	AirStrucPtr	rv=this;
		if (leader)			rv=Leader();
		if (rv->formpos)	rv=rv->fly.leadflight;
		return	rv;
	}
	Bool	TargetOnSubjectTail(ANGLES);
	Bool	SubjectOnTargetTail(ANGLES);
	Bool	TargetFacingSubject(ANGLES);
	Bool	SubjectFacingTarget(ANGLES);
	void	SetFollowersTactic(tFirstEncounterTactics);

	inline ShapeNum&	GetDrawShape();
	ShapeNum&	_GetDrawShape();

protected:
	void CopyLeader (AirStrucPtr lf);
	Bool CopyLeaderSub (AirStrucPtr lf);
	SWord CalcWobbleDY();
	SWord CalcWobbleVY();
	SWord ReachedDesPos ();
	void SetRpm ();
	Bool RollLevel (int delta);
	Bool CalcVelWing (AirStrucPtr lf, SLong Dist);
	Bool CalcHdgRoll ();
	Bool CalcHdgRoll (SWord delta);
	SLong CalcHdg ();
	void WindCorrection();
	Bool SideSlip (AirStrucPtr);
	Bool SideSlide(AirStrucPtr);
	SWord FindRequiredRoll (SWord, RequiredBankDataElement*);
	void	SetControlSurfaces ();

	Float	Model_InstTurnRate(AirStrucPtr subject);
public:
	bool		AcIsFlightLeader()	{return	((int)position()==0);}
	bool		AcIsGroupLeader()	{return	((int)formpos==0);}
	AirStrucPtr		AcIsPlayer();
	AirStrucPtr		InPlayersElement();
 	AirStrucPtr		FindBuddy();
 	AirStrucPtr		PlayerInGroup();
 	AirStrucPtr		PlayerInFlight();
 	AirStrucPtr		FindAirEscortLeader();
 	AirStrucPtr		AcCloseAttackingOneOfGroup(bool& victimfound);
 	AirStrucPtr		RemoveElement();
	AirStruc*		FindGroupLeaderInFormation();
	AirStruc*		FindGroupLeaderClose();
	AirStruc*		FindGroupLeader();
	AirStrucPtr		FindABuddyWithPlayerGivenPriority();
	AirStrucPtr		FindABuddyNotPlayer();

	AirStrucPtr		FindBandit(int& count);
	AirStrucPtr		FindAnyBandit(SLong& range, int& count);
	AirStrucPtr		FindAcInGroup();
	bool			InSameWave(AirStruc* trg);
	AirStrucPtr	GetLeadAc();
	bool		IsUnexpandedSAG();
	bool	IsOutNumberedBy(FP factor = 1.0);
	void	SetUnfriendly(AirStrucPtr newtrg = NULL);
	Bool	ShouldGoHome();
	Bool	GroupShouldGoHome(FP fract = 0.5);

	AirStrucPtr		FindBanditOnTail();
	void			SetGroupWP(WayPoint*	newwp);
	AirStruc*	AcShouldGoHome();
	void	AiLeaderBingoInstructions();
	void	SayEndPatrolFuel();
	void	PublicFireABullet(SWord delaybetweenbursts,Bool isArmed=TRUE);
	int		position() {return (formpos&InWingMAX);}
	void	MissionDiceThrow(WayPointPtr targetwp=NULL);


	AirStrucPtr ActivateACFromSag(GroupItterator& gi);
	void	PatchGroupAndAnim(ShapeNum shapetouse,int numactoenable);
	void	PatchGroupAndAnim(SingleFormation wingmanpos,SingleFormation leaderpos,int numinwing);
	void	PatchGroupAndAnim(SingleFormation wingmanpos,SingleFormation leaderpos);
	void	PatchGroupAndAnim(FormationTypeIndex formation);
	void	PatchGroupAndAnim()	{PatchGroupAndAnim(formation);}
	void	ContractSag(bool forcedcontract=false);
	AirStrucPtr	ExpandSag(bool forceexpand=false);
	void	TryToExpandSag(bool forced=false);
	void	PreExpandSags(int baseSAGshape);
	void	DestroySag();
	Bool	SAGDeathSequenceOverride(AutoMoveCodeTypeSelect);
	void	RecycleAC();
	int		SAGCountSquadronSize();
	void	DoSAGChecks();
	void	DoAllSAGChecks();
	void	ClearUpAI();
};

enum	ScaleType {SHP_1CM=0,SHP_4CM,SHP_16CM,SHP_GRP};


#endif



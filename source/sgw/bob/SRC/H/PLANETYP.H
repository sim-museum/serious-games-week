#ifndef	PLANETYP_Included
#define	PLANETYP_Included
#include	"DOSDEFS.H"
#include	"FILES.G"
#include	"MYANGLES.H"
#include	"FLYINIT.H"
#include	"WORLDINC.H"

#ifdef	DEFAULT_PLANETYP
	#define	emptybasestruct(subname,parentname)						\
	struct	II_##subname			{

	#define	basestruct(subname)							\
	struct	II_##subname			{

	#define	substruct(subname,parentname)				\
	struct	II_##subname			{					\
		II_##parentname	parentinst;

	#define	endstruct(subname)		};					\
	union	I_##subname									\
		{	II_##subname II;subname I;}

	#define	startinst(strucname,instname)	 			\
		II_##strucname	I_##instname	=	{

	#define	endinst(strucname,instname)	 	};			\
		strucname&	instname=*(strucname*)&I_##instname;
#undef 	DEFAULT_PLANETYP
#else
#include	"SHAPENUM.G"
	#define	emptybasestruct(subname,parentname) struct	subname : parentname	{

	#define	basestruct(subname) struct	subname					{

	#define	substruct(subname,parentname) struct	subname : parentname	{

	#define	endstruct(subname)		}

enum	ModelPatch {PATCHWW1=1,PATCHWW2,PATCHWW3,PATCHMAX=0xffffffff};
enum	InstType {lightinstrumtypes=0};

MINMAX(WeightEmpty,0,100000);
MINMAX(FuelLoad,0,2000000000);
MINMAX(FuelTankCap,0,200000000);
MINMAX(FuelTankXpos,-32767,32767);
MINMAX(FuelABoff,0,65535);
MINMAX(ThrustperStage,0,65535);
MINMAX(ABStages,0,65535);
MINMAX(MilMax,0,65535);
MINMAX(MaxTurnRate,0,65535);
MINMAX(MaxRollRate,0,65535);
MINMAX(MaxPitchRate,0,65535);
MINMAX(MaxAil,0,65535);
MINMAX(MaxAccel,0,262143);
MINMAX(RollRateAccel,0,65535);
MINMAX(LandingSpeed,0,2147483647);
MINMAX(MaxDiveRpm,0,65535);
MINMAX(MaxRpm,0,65535);
MINMAX(FreeRpm,0,65535);
MINMAX(MaxTorque,0,65535);
MINMAX(MinRpm,0,65535);
MINMAX(BestClimbVel,0,2147483647);
MINMAX(MaxDiveVel,0,2147483647);

MINMAX(MaxVel,0,2147483647);
MINMAX(MinVel,0,2147483647);
MINMAX(CruiseVel,0,2147483647);
MINMAX(BestClimbAng,0,65536);
MINMAX(BestClimbSpeed,0,2147483647);
MINMAX(MaxVelSL,0,2147483647);

MINMAX(MaxVelDive_0km,0,2147483647);
MINMAX(MaxVelDive_11km,0,2147483647);
MINMAX(MaxVelDive_20km,0,2147483647);

MINMAX(MovableFireZoneType,-32768,32767);
MINMAX(Damage,0,65535);

enum	ACFlags {hooka=1,bda=2,HUDINACTIVE=4,etca=8};
MINMAX(FightCeiling,	0,10000000);
MINMAX(Abs_Ceiling,		0,10000000);
MINMAX(MuzzleVel,		0,2147483647);
#endif
#define	DEFAULT_PLANETYP 0

struct	DumbPlaneType;
struct	PlaneType;

basestruct(PlaneInit)
	WeightEmpty	weightempty;
	FuelLoad	maxintfuel;
	FuelTankCap fueltankcap[4];
	FuelTankXpos fueltankxpos[4];
	FuelTankType fueltanktype[4];
	operator	DumbPlaneType* ()	{return(DumbPlaneType*)this;}
	operator	PlaneType* ()	{return(PlaneType*)this;}

endstruct(PlaneInit);

substruct(WheeledType,PlaneInit)
	ShapeNum	shadowshpno;
	PlaneTypeSelect			planetext;
	ShapeNum	visible,SAGsubshape,commsVisible;
	FuelABoff	fuelaboff;
	
	int			 	maxvel;
	int				minvel;
	int			cruisevel;

	int		bestclimbvel;
		ANGLESInst		 	bestclimbpitch;
	int		 	maxdivevel;
	MaxAccel	maxaccel;
	ANGLESInst				turnpercs;
	int						radiusturn;

endstruct(WheeledType);

substruct(DumbPlaneType,WheeledType)
	ShapeNum	cockpit1;
	GunnerInfo	gunnerpit[4];
	Float		cockscale;
	ANGLESInst	hdgarc;
	ANGLESInst	pitchmax;
	ANGLESInst	pitchmin;
	SWord		finpitch;
	UWord		finlhdgmin;
	UWord		finlhdgmax;
	UWord		finrhdgmin;
	UWord		finrhdgmax;
	ULong		phrasename;
	AerobaticFactor	aerobaticfactor;
	ANGLESInst		deckangle;
	UWord			deckshunt;
	MaxRollRate	maxrollrate;
	MaxPitchRate	maxpitchrate;
	LandingSpeed	landingspeed;
	MaxDiveRpm	 	maxdiverpm;
	FreeRpm	 	freerpm;
	MaxRpm	 	maxrpm;
	MinRpm	 	minrpm;
	MovableFireZoneType	movablefirezonetype;
	Damage		damage;
	   
	FightCeiling	fightceiling;
	Abs_Ceiling		abs_ceiling;
	Float	 	maxturnrateaoaSL;

	MuzzleVel		muzzlevel;
	FileNum			gunsnd[5];
	FileNum			enginesnd;
	FileNum			enginesubsnd;
	FileNum			enginestartsnd;
	UByte			noGuns;
	SWord			gundelay;
	UWord			gunfrequency;

       
endstruct(DumbPlaneType);

substruct(PlaneType,DumbPlaneType)

	InstType	insttype;
	ACFlags		acflags;

	BestClimbAng	bestclimbang[21];
	BestClimbSpeed  bestclimbspeed[21];
	MaxVelSL		maxvelsl[21];
	
	MaxVelDive_0km	maxveldive_0km;
	MaxVelDive_11km	maxveldive_11km;
	MaxVelDive_20km	maxveldive_20km;

	ULong		version;

	void (*pSetupFunction) (AirStrucPtr const, ULong);

endstruct(PlaneType);

typedef	PlaneType	*PTypePtr;

#undef	basestruct
#undef	emptybasestruct
#undef	substruct
#undef	endstruct

extern	PlaneInit*	Plane_Type_Translate[];

#endif


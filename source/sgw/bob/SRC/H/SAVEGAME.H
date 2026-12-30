#ifndef	SAVEGAME_Included
#define	SAVEGAME_Included

#include "ANALOGUE.H"
#include "MYANGLES.H"
#include "BITCOUNT.H"
#include "CONFIG.H"

#define	DEFAULT_SAVEGAME 0

enum	{PLAYERNAMELEN			= 21};

enum	FlightDifficulty {FD_MIN = 0,
				FD_SPINS,
				FD_ENGINEMANAGMENT,
				FD_PROPPITCH,
				FD_POWERBOOST,
				FD_WINDEFFECTS,
				FD_WINDGUSTS,
				FD_EXCESSIVEACCELDAMAGE,
				FD_SLIPSTREAMEFFECTS,
				FD_109FUEL,
				FD_STORESWEIGHTDRAG,

								FD_MAX};

MAKEFIELD(FlightDifficulty,FD_MIN,FD_MAX);


enum	GameDifficulty {GD_MIN = 0,

		GD_UNLIMITEDARM = 0,
		GD_PADLOCKONLYWHENVIS,
		GD_TACTICALRANGE,
		GD_REALISTICRADARASSISTEDGUNSIGHT,
		GD_PERFECTRADARASSISTEDGUNSIGHT,
		GD_VULNERABLE,
		GD_GROUNDCOLLISIONS,
		GD_COLLISIONS,
		GD_AUTOPADLOCKTOG,
		GD_VIEWMODESELECT,
		GD_UPTOGGLESTICKS,
		GD_AIPILOTSALLTIME,
		GD_MAXOPTION,
		GD_WEATHEREFFECTS,
		GD_PERIPHERALVISION,
		GC_MULTIPLAYERVIEWRESTRICTED,
		GD_UNITS,
		GD_GUNCAMERAATSTART,
		GD_GUNCAMERAONTRIGGER,
		GD_AUTOVECTORING,
		GD_HUDINSTACTIVE,
		GD_VISIBLEMIGSCHEAT,
		GD_DISPLAYMESSAGES,
		GD_NOPLAYERVOICE,
		GD_AUTOCANOPY,
		GD_TEXTINFO,
		GD_LWTACTICS,
		GD_MAPPLOTTING,
		GD_LWINTELL,
		GD_FLYOPTION,
		GD_RAFTACTICS,
		GD_LIVEREPLAYLAB,

								GD_MAX = GD_LIVEREPLAYLAB};

MAKEFIELD(GameDifficulty,GD_MIN,GD_MAX);
#ifndef BOB_GD_SIZE_CHECKED
#define BOB_GD_SIZE_CHECKED
static_assert(GD_LIVEREPLAYLAB == 31, "GD_LIVEREPLAYLAB must be the last spare bit of the 4-byte field");
static_assert(sizeof(GameDifficultyField) == 4, "GameDifficultyField size must not shift (save-game / comms layout)");
#endif

enum	HardwareConfig {	HW_MIN = 0,
								HW_FRONTART,
								HW_MAPEVENTS,
								HW_OPTIONSDIALOG,
								HW_WEATHEREFFECTS,
								HW_GEFFECTS,
								HW_INJURYEFFECTS,
								HW_WHITEOUT,
								HW_RAFVOICE,
								HW_LWVOICE,
								HW_SFXQUALITY,
								HW_3DSOUND,
								HW_FLUFFYCLOUDS,

								HW_FF_GUN,
								HW_FF_BUFFET,
								HW_FF_AERODYNAMIC,
								HW_FF_AIRFRAME,

								HW_MAX
							};
MAKEFIELD(HardwareConfig, HW_MIN, HW_MAX );
enum	SG_Detail_3D {DETAIL3D_MIN = 0,
							DETAIL3D_HORIZONFADE=0,
							DETAIL3D_HORIZONDIST,
							DETAIL3D_INCONSEQUENTIALS,
							DETAIL3D_AUTODETAIL,
							DETAIL3D_TRANSSMOKE,
							DETAIL3D_GROUNDSHADING,
							DETAIL3D_ITEMSHADOWS,
							DETAIL3D_AIRCRAFTSHADOWS,
							DETAIL3D_ROUTES,
							DETAIL3D_CONTOURDETAIL,
							DETAIL3D_PADLOCKCHEAT,
							DETAIL3D_PADLOCKCLOUD,
							DETAIL3D_MAX};

MAKEFIELD(SG_Detail_3D,DETAIL3D_MIN,DETAIL3D_MAX);

enum	SG_Detail_Cockpit3D {
	COCK3D_MIN = 0,
	COCK3D_PANELPLAIN = 0,
	COCK3D_PANELHOODPLAIN,
	COCK3D_PANELIMAPDSPLIT,
	COCK3D_PANELGLASSFRONT,
	COCK3D_PANELSHADOWFRONT,
	COCK3D_DIALSROW1ON,
	COCK3D_DIALSROW2ON,
	COCK3D_DIALSROW3ON,
	COCK3D_DIALSROW4ON,
	COCK3D_FRONTQIMAPD,
	COCK3D_SIDEQIMAPD,
	COCK3D_REARQIMAPD,
	COCK3D_GUNSIGHTPANE,
	COCK3D_GUNSIGHTFURNITURE,
	COCK3D_GUNSIGHTTRANS,
	COCK3D_SKYTRANS,
	COCK3D_SKYIMAGES,
	COCK3D_SKYWHENDOWN,
	COCK3D_INTERACTIVEON,
	COCK3D_MAX
};											

MAKEFIELD(SG_Detail_Cockpit3D,COCK3D_MIN,COCK3D_MAX);

enum	MapFilters {
	MAPFILTERSMIN,

	FILT_OPERATIONALITEMS,
	FILT_DAMAGEDITEMS,
	FILT_DESTROYEDITEMS,
	FILT_STRIKE,

	FILT_AF_FIGHTER,
	FILT_AF_BOMBER,
	FILT_AF_COASTAL,
	FILT_LARGEICONS,

	FILT_BALLOONZONES,
	FILT_FLAKZONES,
	FILT_CH,
	FILT_CHL,
	FILT_DOCK_NAVAL,
	FILT_DOCK_CIV,
	FILT_CONVOYS,
	FILT_FACTORYFIGHTER,
	FILT_FACTORYBOMBER,
	FILT_FACTORYOTHER,
	FILT_OIL,
	FILT_POWER,

	FILT_CITY,
	FILT_TOWN,
	FILT_VILLAGES,
	FILT_LIGHTHOUSES,
	FILT_TUNNELS,

	MAPFILTERSMAXITEMS,
	FILT_LWARROWS,
	FILT_LWTARGETLINES,
	FILT_RAFINTERCEPTS,
	FILT_RAFPATROLS,
	FILT_BOMBERS,
	FILT_RECONN,
	FILT_RAFSAG,
	FILT_LWSAG,

	MAPFILTERSMAX
};
MAKEFIELD(MapFilters,MAPFILTERSMIN,MAPFILTERSMAX);
enum	ToolBars {	TB_TITLE,TB_MAIN,TB_REPORT,TB_MISC,TB_COMMS,TB_FILTERS,TB_STATUS,TB_SCALE,TB_SPACE,TB_TOTAL};
MAKEFIELD(ToolBars,0,TB_TOTAL);



enum ProcType {PROC_SLOW=0,PROC_MIN,PROC_MED,PROC_MAX};

enum	TargetSize {TS_MIN = 0,TS_SMALL=0,TS_MEDIUM,TS_LARGE,TS_MAX};

enum	DateOrder {DO_UK_DMY,DO_US_MDY,DO_JP_YMD};

struct	DistanceFactors
{
	int	shortnm,
		mediummm,
		longcm;
	int	shortname,
		mediumname,
		longname;
	int	shortabbr,
		mediumabbr,
		longabbr;
};

struct	AltitudeFactors
{
	int	shortnm,
		mediummm,
		longcm;
	int	shortname,
		mediumname,
		longname;
	int	shortabbr,
		mediumabbr,
		longabbr;
	int mediumstepsize,
		minstepcount,
		maxstepcount;
};
struct	SpeedFactors
{
	float
		mmpcs2persec,
		mmpcs2permin,
		mmpcs2perhr;
	int	persecname,
		perminname,
		perhrname;
	int	persecabbr,
		perminabbr,
		perhrabbr;

};
struct	MoneyFactors
{
	int		penceperunit;
	int		fractionsperunit;
	char	fractionseparator;
	int		fractionmane,
			unitname,
			fractionabbr,
			unitabbr;
};
struct	MassFactors
{
	int		gm;
	int		nametype;
	int		abbrtype;
};
struct	VolumeFactors
{
	int		type;
	int		nametype;
	int		abbrtype;
};
enum	PlotLevels {PL_REALISTIC,PL_RAID,PL_GESH,PL_GRUP,PL_STAFF};
class	SaveDataSoftware
{
public:
	enum	Units {METRIC,IMPERIAL,UNITS_LEN};
	enum	Currency {ENGLISH,CURRENCY_LEN};
	enum	{NAMEARRAYSIZE = 20};
	FlightDifficultyField	flightdifficulty;
	GameDifficultyField	gamedifficulty;
	MapFiltersField		mapfilters;
	PlotLevels			lwplots;
	ToolBarsField		toolbars;
	TargetSize targetsize;
	DateOrder	dateorder;
	UByte	metricdistance:1,
			metricspeed:1,
			metricalt:1;
	SWord	messagelines;
	SWord	autopilotskillLW;
	SWord	autopilotskillRAF;
	SWord	rangediv,speeddiv;
	DistanceFactors	dist;
	AltitudeFactors	alt;
	SpeedFactors	speed;
	MoneyFactors	curr;
	MassFactors		mass;
	int			keysensitivity;
	SWord	infoLineCount;
	float	defaultzoom;
	float	secondzoom;
	float	currzoom;
	int		currmapx,currmapy;
	int		currmapx2,currmapy2;
	char	CommsPlayerName[PLAYERNAMELEN];
	struct	DialPosMem
	{
		SWord	ID,
				l,t,r,b;
		SWord	flagsspare[3];
	};
	DialPosMem	dialposmem[70];
	UWord	nextdialposmem;
	int	minsbetweensavegame,savegamesecscounter;
};

class	SaveDataLoad:public SaveDataSoftware
{
public:
	enum	ResUI {UIR_SMACKER,UIR_SCRAMBLE,UIR_MAP,UIR_FRAG,UIR_FIRST,UIR_FIRSTH,UIR_FIRSTFREQ,UIR_FIRST_DEPTH,UIR_FIRST_FLAGS,UIR_APPBARSIDES_ON,UIR_APPBARSIDES_TOP,UIR_MAX};
	enum	ResUICopy {UIRC_DESK,UIRC_MAP};	
	HardwareConfigField		hardwareconfig;
	SWord	ui_horizontalres[UIR_MAX];
	SWord	ui_colourdepth;
	SWord	ui_winx,ui_winy,
			ui_winw,ui_winh;
	void	ChangeMode(ResUI modepoint);

	SG_Detail_3DField	detail_3d;
	SWord filtering;
	UWord textureQuality;
	SWord	pixelsize;
	SWord	gammacorrection;
	SWord	desiredfps;
	SWord	itemShading;
	struct	Vol {
				SWord	sfx;
				SWord	engine;
				SWord	anim;
				SWord	music;
				SWord	rchat;
				SWord	uisfx;
				SWord	uiambient;
				}	vol;
	GUID	MusicDevice;
	GUID	SFXDevice;
	ULong	hDriver;
	ULong	hMode;
	UWord	screenshotframe;
	ProcType processorType;
	UByte	viewwobble;
	UByte	contourDetail;
	SG_Detail_Cockpit3DField	cockpit3Ddetail;
	SWord	SeekStep,PingStep,PingDelay,SeekingDelay;
	ANGLES  fieldOfView;
	bool	successfulLoad;

	protected:
	private:

};
class	SaveDataNoLoad:public	SaveDataLoad
{
public:
#if defined(__AFX_H__) || defined(CSTRING_Included)
	CString		lastsavegame,lastreplayname,lastpackname;
#endif
	void InitPreferences(intptr_t);
	void	SavePreferences();
	void	SetUnits();
	bool	InitMusicDevice();
	bool	InitSoundDevice(int wh);
	bool	LoadedMusicDeviceOK();
	bool	LoadedSFXDeviceOK();

};

typedef SaveDataNoLoad	SaveData;

extern	SaveData Save_Data;
extern	SaveData Temp_Data;

class	BIStream;
class	BOStream;
class	MissMan;
class	SaveDataNoLoad;
typedef	SaveDataNoLoad	SaveData;

	BIStream& operator	>>	(BIStream&,MissMan&);
	BOStream& operator	<<	(BOStream&,MissMan&);
	BIStream& operator	>>	(BIStream&,SaveData&);
	BOStream& operator	<<	(BOStream&,SaveData&);




class	WorldStuff;
struct	DamageDef;
class	DeadStream
{
public:
	enum	{maxblocksize=1024};
	struct	DeadBlock
	{
		ONLYFIELD(UWord,UniqueID,SGT);
		UWord		dataused;
		DeadBlock*	nextblock;
		char data[maxblocksize];
		DeadBlock(UniqueID sgt=UID_NULL) {nextblock=0;(int&)(data[0])=0;dataused=0;SGT=sgt;}
	};
	typedef	DeadBlock* DeadBlockPtr;

	class	DeadBlockItterator;

	int	olddaytime;
	DeadBlock* firstblock;
	bool	ClearForSGT(UniqueID);

	void	SetWorldDead(WorldStuff* world);
	void	GetWorldDead(WorldStuff* world);
	void	ClrWorldDead();
	void	ReviveWorld(const int repairpointsinperiod=7,const int repairbridgepointsinperiod=2);
	int	DecodeDamage(UniqueID SGT,DamageDef* damagetable);
	static	bool	MainWorldBand(UniqueID u);
	static	bool	DontRecordBand(UniqueID u);
	void	FakeDamage(UniqueID,ULong newpercent,bool clearifreducedamage=false);

};
extern	DeadStream	Dead_Stream;
class	ItemBase;
typedef	ItemBase *ItemBasePtr;
#ifndef	__BCPLUSPLUS__
class	DeadStream::DeadBlockItterator
	{
		friend	DeadStream::DeadBlockItterator;
		bool newpage;
		UniqueID		SGT;
		DeadBlockPtr*	base;
		DeadBlockPtr	curr;
		int			off;
		void	DeleteTempBlock();
public:
		int			lastnumelts;
		SWord	lastuniqueID;
		SWord	lastStatus;
		SWord	lastshape;
		CON		DeadBlockItterator(DeadBlockPtr& deadbase,UniqueID sgt=UID_NULL);
		DES		~DeadBlockItterator();
		CON		DeadBlockItterator(const DeadBlockItterator* clone)
		{
			if (clone->newpage && !clone->off)
				INT3;
			*this=*clone;
			newpage=false;
		}
		bool	PutInfo(void*,int);
		bool	PutCountedInfo(void* v,int i) {bool rv=PutWord(i);rv|=PutInfo(v,i);return rv;}
		bool	PutByte(UByte i)	{return PutInfo(&i,1);}
		bool	PutWord(UWord i)	{return PutInfo(&i,2);}
		bool	PutLong(int i)		{return PutInfo(&i,4);}
		bool	PutItemID(ItemBasePtr);
		void	GetInfo(void*,int);
		int		GetCountedInfo(void* v,int max) 
		{int count=GetWord();if (count<max) {GetInfo(v,count); return count;} return -count;}
		int		SkipCountedInfo();
		UByte	GetByte()	{UByte	rv;GetInfo(&rv,1);return rv;}
		UWord	GetWord()	{UWord	rv;GetInfo(&rv,2);return rv;}
		int		GetLong()	{int	rv;GetInfo(&rv,4);return rv;}
		ItemBasePtr	GetItemID();
		UniqueID	NextSGT();
		bool	SkipToSGT(UniqueID sgt);
		char*	GetPointerToCurrent()	{return curr->data+off;}
		void	NextDeadElt(UByte&di1b,int&diplc,char*&dipld);
		void	SetNextDeadElt(char di1b,int diplc,char* dipld);
		void	SkipNextDeadElt();
	 	void	NextEltClearDamage();
		UniqueID	SkipItem();
		bool		SkipToItem(UniqueID u);
		bool	MoveOwnerOfRestOfListToEndOf(DeadStream::DeadBlock* second);
	};
#endif


#endif

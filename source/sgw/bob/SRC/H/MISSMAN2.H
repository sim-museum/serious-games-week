#ifndef	MISSMAN2_Included
#define	MISSMAN2_Included

#include	"SAVEGAME.H"
#define	DEFAULT_MISSMAN2 0

#define	f_common

#define		F_SOUNDS
#define		F_COMMON
#include	"FILES.G"
#include	"MYANGLES.H"
#include	"WORLDINC.H"
#ifdef	PACKAGE_INCLUDED
#include	"SKY.H"

#ifdef	DEFAULT_MISS_MAN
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

#else
	#define	basestruct(subname)							\
	struct	subname					{

	#define	substruct(subname,parentname)				\
	struct	subname : parentname	{

	#define	endstruct(subname)		}

#endif

#endif

#define	DEFAULT_MISS_MAN 0
struct	MissionType;
struct	PilotType;
struct	PeriodReview;
#ifndef	MISS_MAN_Included2

#include "BITFIELD.H"
#include	"MISSSUB.H"

#endif
#if defined(PACKAGE_INCLUDED)
basestruct	(CampaignBase)
	int	garbage;
	FileNum	introsmack;
	FileNum	introquarterart;
endstruct(CampaignBase);
substruct	(CampaignPtrs,CampaignBase)

endstruct(CampaignPtrs);

substruct	(CampaignStatic,CampaignPtrs)
	UniqueID		playerhomebase;
	UniqueID		playertakeoff;
	bool			firsttime;
	SLong			startdate;
	SLong			ripdate;
	SLong			currdate;
	SLong			lastdate;
	SLong			currtime;
	SLong			currperiodtime;
	SLong			dawntime;
	SLong			dusktime;
	SLong			sunsouth;
	UByte			sl_category;

	RankType		playerrank;
	SkillType		newpilotskill;
	SWord			frontdeltastrength,
					reservesavail;
	SWord			currentplayerslot;
	char	PlayerName[PLAYERNAMELEN];
	char	aircraftname[20];
	UniqueID	InitialFront[3];
	Directives::LW::HistTypes	lwdir;
	Directives::RAF::HistTypes	rafdir;
	FileNum			camp_win_anim;
	FileNum			camp_lost_anim;
endstruct(CampaignStatic);
substruct	(CampaignBlueSquad,CampaignStatic)
	Directives		directives;

endstruct(CampaignBlueSquad);
substruct	(CampaignSquad,CampaignBlueSquad)

endstruct(CampaignSquad);
substruct	(CampaignPackages,CampaignSquad)
enum					{MAX_MISSIONPERCAMPAIGN = 8};

endstruct(CampaignPackages);
substruct	(CampaignPilots,CampaignPackages)
endstruct(CampaignPilots);
#undef	basestruct
#undef	substruct
#undef	endstruct

#ifndef	MISS_MAN_Included2
#define	MISS_MAN_Included2

struct	CampaignZPilots:CampaignPilots
{
  PilotHist		dead_pilots[CASUALTYLIST];
};

struct	CampaignZero:CampaignZPilots
{
	PeriodReview	firstweek,prevweeks[6];
	LastWeekReview	thisweekreview;
	int				earliestquit3dtimecs;
	SWord			missionarea;
	MeritType		playermerit;
	SWord			killsonbestday;
	SWord			currmissionfamily;
	SWord			dayssincetransfer;
	SWord			nextdeadpilot;
	SWord			playersquadron,playeracnum;
	int				curr_score;
	int				curr_msn;
	bool			wincamp;	
	FileNum			smacker;
	int				msgwithsmacker;
	UByte			sl_group;
	UByte			sl_ac;
	UByte			sl_flotte;
	UByte			sl_geschwadertype;
	UByte			sl_status;
	UByte			sl_min_ac;
	UByte			sl_min_pilot;
	SLong			curraccelrate;
	SLong			accumulator;
	bool			directivespopup;
	bool			autoscramble;
	enum	AccelType {ACCEL_PAUSED,ACCEL_NORMAL,
				ACCEL_NONRAIDSPD,ACCEL_RECONNSPD,ACCEL_RAIDSPD,ACCEL_DIALOGSPEED, 
				ACCEL_MAX};
	AccelType		curracceltype;
	SLong			accelrates[ACCEL_MAX];
	HostileListFiltersField	hostilefilters;
	struct Fav
	{
		AccelSwitchesField	decelon,flyon, flyonfav;
		int				group;
		int				ac;
		int				sector;
		int				squadron;
		int				forcesquadron;
		int				flotte;
		int				geschwadertype;
		int				geschwader;
		int				gruppe;
		int				forcegruppe;

	}	fav;
	bool			rafplanned;
	bool			rafoutgoing;
	bool			rafengaged;
	bool			rafincoming;
	bool			raflanded;
	bool			rafpatrol;
	bool			rafintercept;
	bool			lwplanned;
	bool			lwactive;
	bool			lwlanded;
	bool			lwstrike;
	bool			lwattachedescort;
	bool			lwdetachedescort;
	bool			lwreconn;
	bool		intel[6];
	bool		pacsuccessful;
	UByte		phasechanged;
	UniqueID	historictargetuiddamaged;
	UniqueID	historictargetuiddestroyed;
	SWord		undefendedconvoylosses;
	SWord		undefendedcriticaltargetlosses;
			
	ATMOSPHERE		Sky;
 	char	CommsPassword[11];
	SWord	packageprevscores[10];

	void	SetCurrMission (MissionType*);
	bool	ChkEndCampaign();

	void	NextMission();
	void	NextDay();
	void	ReplenishAcStock();
	void	RotateMiGSquadron(int squad);
	void	ChkRotateMiGSquadrons();
	void	ModifyMiGAggressionLevel(int squad);
	void	SwapPilot(int groupnum, int src,int dest);	
	void	SwapElement(int groupnum, int src, int dest);
	void	SwapFlight(int groupnum, int src, int dest);
	void	RotateFlightsCheck();
	void	ModifySkill(int groupnum, int daysonduty);

	void	CampaignInit();
	void	InitIcons();
	void	UpdatePlayerLog();
	void	ZeroDisDay();
	FileNum	FindSmacker(int index);
	void	MakeNewPilot(int pilot);
	void	KillPilot(int pilot, pilotstatus status);
	void	MoveDeadPilots();
	void	SetOldPackScore(int packnum);
	bool	GetMissionSuccess(int packnum);
	enum	TimeColours {TC_RED,TC_YELLOW,TC_BLUE,TC_OLD};
	static bool	AnyDialogsOpen();
	static void	GlobalRefreshData();
	TimeColours	TimeColour(int timetotest=0);

	CampaignZero& operator = (CampaignBase	*);
	CampaignZero& operator = (CampaignZero&	);
	CampaignZero& operator += (CampaignBase	*);
	CampaignZero& operator += (CampaignZero&	);

};

struct	CampaignZero;
struct	CampaignBase;
typedef	CampaignZero	Campaign;

class	 MissMan
{
public:
	static enum	CampaignName {
		INTROCAMPAIGN = 0,
		CONVOY_CAMPAIGN = 0,
		RADAR_CAMPAIGN,
		ARFIELD_CAMPAIGN,
		BLITZ_CAMPAIGN,
 		SCRAMBLECAMPAIGN,
		MINCAMPAIGNNUM = 0,
 		MAXCAMPAIGNNUM = 5,
		} 	currcampaignnum;

	static CampaignBase	*campaigntable[MAXCAMPAIGNNUM];
	Campaign	camp;

};
extern	MissMan Miss_Man;
extern	Campaign&	MMC;
#define	MMC	Miss_Man.camp
#endif
#endif
class Atmosphere;
typedef Atmosphere ATMOSPHERE, *PATMOSPHERE;
	ATMOSPHERE&	MissManCampSky();
int	MissManDawnTime();
int	MissManDuskTime();
int	MissManSunSouth();


#endif





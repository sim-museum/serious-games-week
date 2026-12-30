#ifndef	MISSSUB_Included
#define	MISSSUB_Included

#define	DEFAULT_MISSSUB 0

#include	"RANGES.H"

enum	{	
				MAXTNKWPINROUTE = 2

			};

enum					{LOWCLOUD = 0,CLOUDAT10000FT,BADWEATHER,BADWEATHER10000FT, MAXWEATHERNUM = 4};

enum	SpecialEventBit {SpecialEventMIN = 0,HOMEBASEDESTROYED = 0,
						PLAYERKILLED, RESERVEEXHAUSTED,
						PLAYERWOUNDED,RESERVES_2LEFT,RESERVES_6LEFT,
						ACEKILLED,NEARTARGET,
						FATALITYINSQUAD,WOUNDEDINSQUAD,
						MORALEEXCELLENT,MORALEGOOD,MORALEPOOR,MORALEROCKBOTTOM,
						BESTDAY,
						LIEUTENANTPROMOTION,CAPTAINPROMOTION,

						CRASHLAND,BENTGEAR,GOODLANDING,
						QUITTOOSOON,QUITTOOSOONSO_1,

						CAMPAIGNLOSTTAEJONOVERRUN,
						CAMPAIGNWONENTEREDPYONGYANG,
						CAMPAIGNLOST,
						AWARDED_MEDALOFHONOUR,
						PLAYERLANDEDINCOUNTRY,PLAYERCAPTURED,
						ATTACKEDAIRFRIENDLY,KILLEDAIRFRIENDLY,KILLEDGROUNDFRIENDLY,
						ENEMYDESTROYEDTARGET,FRIENDLYDESTROYEDTARGET,
					  SpecialEventMAX};

MAKEFIELD (SpecialEventBit,SpecialEventMIN,SpecialEventMAX);


enum	NewsEvent {NewsEventMIN = 0, NEWSWOUNEDRECOVERED, NEWSACEIN,
									 NEWSACEOUT,NEWSMISSION,NEWSMERITPROMOTION,
									 NEWSDEADMANPROMOTION,NEWSTHEPROMOTION,
									NEWSWOUNDEDMANPROMOTION,
									 NEWSOPERATIONALGOOD,NEWSOPERATIONALBAD,
						NEWSLASTMISSIONOFCAMPAIGN,
						NEWSCRCUPDATE,	
						NEWS_HAT_25_GOOD,
						NEWS_HAT_25_BAD,
						NEWS_HAT_50_GOOD,
						NEWS_HAT_50_BAD,
						NEWS_HAT_75_GOOD,
						NEWS_HAT_75_BAD,
						NEWS_SPRING_25_GOOD,
						NEWS_SPRING_25_BAD,
						NEWS_SPRING_50_GOOD,
						NEWS_SPRING_50_BAD,
						NEWS_SPRING_75_GOOD,
						NEWS_SPRING_75_BAD,

									NEWSSTRONGPOSITION,NEWSWEAKPOSITION,NEWSAVERAGEPOSITION,
									NEWSBESTDAY,
										NewsEventMAX};


MAKEFIELD (NewsEvent,NewsEventMIN,NewsEventMAX);



enum	pilotstatus {NOTFLYING = 0,FLYING, WOUNDED, MIA, IS_DEAD = MIA, KIA};

enum 	RankType {SECLIEUTENANT= 0,SECLIEUTENANT_EXPERT,LIEUTENANT,CAPTAIN,MAJOR, RANK_INC = 1};
enum					{MAXCONVOYS = 12,MAXTANKCONVOYS = 8,MAXTRUCKCONVOYS = 6,MAXROUTES = 4,MAXGUNS = 16};

enum	HatMissionFamily {HP_VOLUNTEER = 0,
			HP_NOCHOICE = 0, HP_BALLOON,HP_PATROL,HP_ESCORT,HP_ROVING};

enum	SquadPanelSelection {PERSONNEL = 0, CONFIGURE, PREFERENCES, PAINTSHOP,SAVEGAME};
enum	ConfigureSelection {SAVECONFIGURE,RETURNFROMCONFIGURE,CANCELCONFIGURE,GOTOJOYSTICKCONFIG,
								CANCELSCRNCONFIG,ACCEPTSCREENCONFIG,TRYSELECTEDSCREENCONFIG

								};
enum	CtrlVar {
								GOTOACCEL,GOTOMAP
				};
enum	FlightInfoSelection { FLYNOW= 0, JUSTRETURN};

enum	{

		RADIOMESSAGELEN			= 64,
		PASSWORDNAMELEN			= 11,
		SESSIONNAMELEN			= 32,
#if defined(BOB_LINUX) || defined(FF_LINUX)
		MAXPLAYERS				=16,
#else
		MAXPLAYERS				=8,
#endif
		PILOTS_PER_SQUADRON 	= 24,
		PILOTABLE_SQUADRONS		=	5,
		PILOTS_PER_CAMPAIGN 	= (int)PILOTS_PER_SQUADRON* (int)PILOTABLE_SQUADRONS,
		PILOTACTIVE 			= 0,
		PILOTDEAD 				= -1,
		PILOTS_IN_RESERVE 		= 80,
		ACESLIST 				= 0,
		CASUALTYLIST 			= 20,
		FLIGHTSPERSQUADRON	 	= 4,
		FLYINGFLIGHTSPERSQUADRON= 32,

		WRAPMIGSQUADRONS		=4,
		MAXMIGSQUADRONS			=12,		
		};

struct	MissionType;
typedef	MissionType* DayMission [3];
typedef	MissionType* SingleMission;

typedef	MissionType* MissionFamily [6];
typedef MissionFamily MissionArea [5];

extern	SingleMission Spring51_Missions [];
extern	SingleMission PeaceTalk_Missions [];
extern	SingleMission Intro_Missions [];
extern	SingleMission Scramble_Missions [];
extern	SingleMission H2H_Missions [];
extern 	MissionArea Hat_Missions [2];

struct FormationPos
{
	SLong	range;
	ANGLESInst	bearing;
	SLong	delta_alt;
};

	enum					{MAXFLIGHT_FORMS_NUM = 4};
	enum					{MAXAC_FORMATIONS_NUM = 4,MAXAC_EXTENDEDFORMATIONS_NUM=10};
struct FormationType
{
	int		numentries;
#pragma warning( disable : 4200)
#if defined(BOB_LINUX)
	FormationPos	wingpos[16];
#else
	FormationPos	wingpos[];
#endif
#pragma warning( default : 4200)
	int	GetPerFl(int totalac)	
	{	int fl,fl2,fln=numentries;
		if (fln<0)	return -fln;
		if (fln<10) return fln;
		for (fl=fln%10,fl2=fln/10,fln=fl2%10,fl2=fl2/10; fln; fl=fln,fln=fl2%10,fl2=fl2/10)
			breakif (totalac%fl==0);
		return	fl;
	}
};

struct	ExtFormationType
{
	FormationType formationtype;

};

struct	WaypointOffsetSub
{
	int	deltatime,
		deltahori,
		deltavert;
};
struct	WayPointOffset
{

	WaypointOffsetSub	members[16];
};

typedef FormationType* SingleFormation;
extern SingleFormation Aircraft_Formations [];
extern SingleFormation Squadron_Formations [];
extern SingleFormation Escort_Formations [];
extern	ExtFormationType	TakeOff_FormationWing, TakeOff_FormationSquad,	TakeOff_RefuelSpots;
extern	WayPointOffset		WayPointOffsets_Escort,*WayPointOffsets_CourseSel[];
extern SingleFormation Ground_Formations [];

struct 	PilotName	{ UWord nameref;char initial1,initial2; };

struct PilotHist
{
	typedef PilotName Name;
	Name	name;
	SWord	kills;
	pilotstatus	status;
	RankType	rank;
	SLong		lastdate;
};

enum	HideSkills {
	HSflyingskill=0,
	HScombatskill=8,
	HSflyingpotential=16,
	HScombatpotential=24,
	HStoskill=4,
	HSmask=255,
	HSskillmask=15,
	HSallskills=0x01010101
};

enum	AccelSwitches : int {	AS_NOTSWITCH,
							AS_RAID_FORMING,
							AS_TAKEOFF,
							AS_COAST,
							AS_SMALL_ENGAGEMENT,
							AS_LARGE_ENGAGEMENT,
							AS_TARG,
							AS_LOSSES,
							AS_LAND,
							AS_MAX};
MAKEFIELD(AccelSwitches,0,AS_MAX);

enum	HostileListFilters {
							HL_FORMING,
							HL_INCOMING,	
							HL_TARGETAREA,
							HL_DETAILRAID,
							HL_ENEMYSIGHTED,
							HL_ENEMYNOTSIGHTED,
							HL_OUTGOING,
							HL_NORESPONSE,
							HL_RESPONSES,
							HL_MAX
								};

MAKEFIELD(HostileListFilters,0,HL_MAX);

enum	SelectTargetMode : int {STM_NORMAL,STM_LWAC,STM_RAFAC,STM_GROUND};

struct	Directives ;
#ifdef	PACKAGE_INCLUDED
#include "FLYINIT.H" 
#define	DIRECTIVES_DEFINED

struct	Directives
{	
	typedef	Profile::AttackMethod	AttackMethod;
	typedef	Profile::BetterRule	BetterRule;
	struct	LW
	{
		enum	MissTypes {PATROL,RECON,ATTACK,MAXMISSTYPES};
		enum	HistTypes {LWHISTORICALPHASE1A, LWHISTORICALPHASE1B,LWHISTORICALPHASE1C,LWHISTORICALPHASE1D,
							LWHISTORICALPHASE2A, LWHISTORICALPHASE2B, LWHISTORICALPHASE2C, LWHISTORICALPHASE2D, 
							LWHISTORICALPHASE3A, LWHISTORICALPHASE3B, LWHISTORICALPHASE3C, LWHISTORICALPHASE3D, 
							LWHISTORICALPHASE4A, LWHISTORICALPHASE4B, LWHISTORICALPHASE4C, LWHISTORICALPHASE4D, 
							MAXHISTTYPES};
		enum	Ju87Usage {JU_NONE,JU_AM,JU_MD,JU_PM,JU_ANY};
		MAKEFIELD(AttackMethod,Profile::AM_FIELD_MIN,Profile::AM_FIELD_MAX);

		struct	Targ
		{
			enum	Categories
			{RECON,AIRFIELDS,DOCKS,RADARS,CONVOYS,LONDON,FACTORIES,SWEEPSNDECOYS,RESTING,MAXTARGTYPES};

			float	attached,detached;
			enum	Flags {NONE = 0, FIGHTERSSTRAFFE=1};
			UByte	flags;
			UByte	secondarytargets;
			UWord	bombersperraid;
			float acproportions[PT_GERMCOUNT];
			ULong	lastdateandtimeused;
			float&	operator[](int ind)	{return acproportions[ind-PT_GER_FLYABLE];}
		};

		struct	Miss
		{
			AttackMethodField	escortmethods;
			ONLYFIELD(UWord,BetterRule,			acselectionrules);
			ONLYFIELD(UWord,FormationTypeIndex,	formations)[4];
			ONLYFIELD(UByte,AttackMethod,		bomberattackmethod);
			SWord		bombers,attfighters,detfighters,retfighters;
			UByte		NumTargets;
			ULong		mainalt;

		};
		struct Reconn 
		{
			UByte	missions;
			UByte	ac;
			bool	escort;
			bool	morningonly;
			int		escortactype;
		};
		struct	Dir
		{
			Targ	targetlines[Targ::MAXTARGTYPES];
			Reconn	reconn;
			float	morningquota,middayquota;
			AttackMethodField	escortmethods;
			int		arrivalminsseperation;
			Ju87Usage	ju87usage;
			float		escortproportion;
		};

		struct	OneDirResult
		{	enum	{MAXTARGETS=7};
			Miss	mission;
			UniqueID	targets[MAXTARGETS];
			int			ETA;
			int*		usesquadsavail;
			int			squadsavail[PT_VEHICLES];
		};

		Miss	userprofiles[MAXMISSTYPES];
		Dir		current;
		Dir		histdir[MAXHISTTYPES];
		static void	AI();
		static void	SetUpReconn();


	}	
	lw;


	struct	RAF
	{
		enum	MissTypes {PATROL,ANTISWEEP,ANTISINGLE,ANTIUNESC,ANTIESC,ANTIBIG,MAXMISSTYPES};
		enum	MissTypesBits {MTB_PATROL=1,MTB_ANTISWEEP=2,MTB_ANTISINGLE=4,MTB_ANTIUNESC=8,MTB_ANTIESC=16,MTB_ANTIBIG=32,MTB_MAXMISSTYPES=64,MTB_ANTIALL=64-2};
		enum	HistTypes {HISTORICALSCENARIO_PHASE1,
							HISTORICALSCENARIO_PHASE2,
							HISTORICALSCENARIO_PHASE3,
							HISTORICALSCENARIO_PHASE4,
							HISTORICALSCENARIO_A,
							HISTORICALSCENARIO_B,
							HISTORICALSCENARIO_C,
							HISTORICALSCENARIO_D,
							HISTORICALSCENARIO_E,
							HISTORICALSCENARIO_F,
							HISTORICALSCENARIO_G,
							HISTORICALSCENARIO_H,
							MAXHISTTYPES};
		MAKEFIELD(MissTypes,PATROL,MAXMISSTYPES);

		struct	Miss
		{
			ONLYFIELD(UWord,BetterRule,			acselectionrules);
			ONLYFIELD(UByte,Profile::AttackMethod,	packageattackmethod);
			int	mainalt;
			struct	PerType		
			{
				SByte				numac;
				ONLYFIELD(UByte,Profile::SubMethod,		what);
				ONLYFIELD(UWord,FormationTypeIndex,		formation);
			};
			PerType	hurr,spit;
		};
		struct	Dir
		{
			MissTypesField	sanctioned;
			enum  GeneralSize {ONESQ,PAIRED,BIGW};
			ONLYFIELD(UByte,AttackMethod,	approach);

			int		restifcatbelow,restifavailbelow;

			float	gr11radarpatrol,gr11convoypatrol,gr11coastalpatrol;
			float	gr1012afpat,gr1012acfactpat,gr1012supfactpat;

			float	convoylevel;
			bool	interceptbeforetarget;
			GeneralSize	unitsize;

		};
		struct	DirResult
		{
			Miss		mission;
			UniqueID	target;
			Dir::GeneralSize	unitsize;
			SquadNum	squadrons[6];
			int			ETA;
		};
		Miss	userprofiles[MAXMISSTYPES];
		Dir		current;
		Dir		histdir[MAXHISTTYPES];
		static void	SessionAI();
		static void	AI();
		static void	ModifyPatrols();

	}	raf;


};
int	Todays_Packages_NewPackage(UniqueID targ,Directives::RAF::Miss& missiondesc,int targetalt=0);
int	Todays_Packages_NewPackage(UniqueID targ,Directives::LW::Miss& missiondesc,UniqueID* secondarytrg= NULL, bool Gruppe = false,int* actypecounts=NULL);

struct	LWDirectivesResults
{
	struct	TargetList
	{
  	UniqueID	target;
	int			priority;
	};
	enum	{MAX_TARGETS = 300, MAX_RESULTS =100};

	TargetList target[MAX_TARGETS];

		struct FighterSplit
	{
		float ret;
		float att;
		float det;
	};
			struct	Targets
	{
		TargetList target[MAX_TARGETS];
	};

	Targets trgarray[8];
	int reconntrg[4];

	FighterSplit	otherraids;
	FighterSplit	firstraids;


	Directives::LW::OneDirResult	dirresults[MAX_RESULTS];
	Directives::LW::Dir		tempdir;
	float LWGrAvail[PT_GERMCOUNT];

	static int	InsertTarget(TargetList* target, UniqueID uid, int currtrg, int uidbandstart);
	static int TargetX(int i);

	static int	FillTargetList(TargetList* target,int uidbandstart, int uidbandend, int trgtype);
	static	void FillDirectivesResults(LWDirectivesResults* dr);
	static int	FillReconnDirectivesLine(LWDirectivesResults* dr, int k);
	static	int	HowManyReconEscortRequiredThisPeriod(LWDirectivesResults* dr);
	static	int	 FillOneDirectivesLine(LWDirectivesResults* dr, int i, int k, int& missions);
	static 	void FindAcAvail(LWDirectivesResults* dr);
	static int LWDirectivesResults::FindMaxSquads(LWDirectivesResults* dr);
	static	void SetLWDirectivesResults();
	static	void FillTargetLists(LWDirectivesResults* d);
	static	void MakeLWPackages(LWDirectivesResults* dr, bool manual);
	static	void AutoLWPackages();
	static	void LaunchDirectiveMissions();
	static  void LWDirectivesResults::SetUpLWDirectives(Directives::LW::HistTypes dirtype);
 	static Directives::LW::MissTypes  LWMissType();

};
struct	RAFDirectivesResults
{
	struct	AvailSquads
	{

		int gr11radarpatrol;
		int gr11convoypatrol;
		int gr11coastalpatrol;
		int gr11intercept;
		int gr11total;
		int	gr11maxtotal;

		int gr1012afpat;
		int	gr1012acfactpat;
		int gr1012supfactpat;
		int gr1012intercept;
		int gr1012total;
		int	gr1012maxtotal;

	};
	AvailSquads	availsquads;
	struct	TargetList
	{
  	UniqueID	target;
	int			priority;
	};
	enum	{MAX_TARGETS = 300, MAX_RESULTS =100};
	enum	{MAX_AF = 100};
	struct	AirField
	{
		UniqueID uid;
		int		priority;

	};

	TargetList target[MAX_TARGETS];
	enum	{COASTAL, SOUTHLONDON, NORTHLONDON};
	int oldfrontlinefields;
	int newfrontlinefields;
	static 	int	FindAfUsage();


	Directives::RAF::DirResult	dirresults[MAX_RESULTS];
	Directives::RAF::Dir		tempdir;
	static void	FillDirectivesResults(RAFDirectivesResults* dr);
	static void	FindSquadsAvail(RAFDirectivesResults* dr);
	static void SetDirectivesResults(RAFDirectivesResults* dr);
	static int	SetAfPatrols(RAFDirectivesResults* dr, int patrols, int k);
	static int	InsertTarget(TargetList* target, UniqueID uid, int currtrg);
	static void	SetAfPatrolTargets(RAFDirectivesResults* dr);
	static	void	SetFactPatrolTargets(RAFDirectivesResults* dr, bool acfact);
	static int SetPatrols(RAFDirectivesResults* dr, int patrols, int k, Profile::BetterRule br);
	static void	SetStdPatrolTargets(RAFDirectivesResults* dr,int uidbandstart, int uidbandend,bool patrolifalive);
	static	void MakeRAFPatrols(RAFDirectivesResults* dr);
	static	void AutoRAFPatrols();
	static	void SetRAFIntercept(int pack, int raid,bool afteregress);
	static	void RAFDirectivesResults::RaidAcNumbers(int pack,int raid, int& strike, int& detachedescort, int& attachedescort, int& returnescort);
	void 	MoveSquadronswrtFrontLine();
	static	int FindAirfield(int priority, int maxaf, AirField* Airfields);


	static void MoveSquadron(int sqnum,  int loc0, int loc1, int loc2);
	static	void	SetUpRAFDirectives(Directives::RAF::HistTypes dirtype);
	static  int	InterceptSanctioned(int pack, int raid);
   	static Directives::RAF::MissTypes  RAFMissType(int packnum);
	static Directives::RAF::MissTypes  RAFDirectivesResults::RAFInterceptType(int lwpack, int sqnum);


};

struct	PeriodReviewBase
{
	enum	ReviewType {KILL0,KILL1,KILL2,AVAILSTART,DAMAGE,REPAIR,DESTROY,CREATE,TOTALLOSSES, SORTIES, NEWREPAIRS,POTENTIALREPAIRS,REPAIRSINSYSTEM};
	struct	TypeStats
	{

		UWord	totalkills[3],

				availablestart,
				damaged,
				repaired,
				destroyed,
				created,
				totallosses,
				sorties,
				newrepairs,
				potentialrepairs,
				repairsinsystem
				;
	};
	TypeStats	raf[2],lw[6];
};

struct	LastWeekReview:PeriodReviewBase
{
	int	lwtodaylosses,lwrecordlosses;
	int	raftodaylosses,rafrecordlosses;
	int	acproductiondelta[2],dayssincedeltapos[2];
	float	rafloss[2],lwloss[5];

	int		Note(PlaneTypeSelect scorer,ReviewType field,int delta);
	void	SetNote(PlaneTypeSelect scorer,ReviewType field,int value);
	int		Note(PlaneTypeSelect scorer,PlaneTypeSelect target,int delta);
	void	ClearToday();
	float& DecayingLossRate(PlaneTypeSelect	actype);

};
struct	PeriodReview:PeriodReviewBase
{
	void	operator=(LastWeekReview* lwr)
	{ *(PeriodReviewBase*)this=*(PeriodReviewBase*)lwr;	}
};


#endif

#endif

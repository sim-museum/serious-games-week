#ifndef	SQDDIARY_Included
#define	SQDDIARY_Included

#define	DEFAULT_SQDDIARY 0

enum		MissResult {
	MR_NULL=0,
	MR_PATROLUNEVENTFUL,
	MR_INTERCEPTMISSED,
	MR_ENGAGEDGOODRES,
	MR_ENGAGEDMEDRES,
	MR_ENGAGEDBADRES,
	MR_LOSTAPPRTARG,
	MR_LOSTLEAVETARG,
	MR_ABORTEDTARG,
	MR_ATTACKNODAMAGE,
	MR_ATTACKSLIGHTDAMAGE,
	MR_ATTACKSUCCESS,
	MR_RECONCOMPLETED,

	MR_MISSCOMPLETEFLAG=0x80
};
enum		MissType {MT_RAID,MT_RECON, MT_PATROL,MT_ESCORT,MT_CLOSEESCORT};

enum	InterceptDesc {
	INT_UID_MASK = 0x0000FFFF,
	INT_UID_SHIFT = 0,
	INT_DIR_MASK = 0x000F0000,
	INT_DIR_SHIFT = 16,
	INT_RANGE_MASK = 0xFFF00000,
	INT_RANGE_SHIFT = 20
};

enum	DiaryDamage {
	DIARY_LEFTWING=0,
	DIARY_RIGHTWING,
	DIARY_ENGINE,
	DIARY_TAIL,
	DIARY_CANOPY,
	DIARY_FUSELAGE,
	DIARY_MAXDAMAGE
};

const	UWord	DIARY_EMPTYINDEX = 0xFFFF;
const	ULong	GRUPPENMASK	= 0x40000000;
const	ULong	DIARYMASK	= GRUPPENMASK-1;

class	AirStruc;
class	BIStream;
class	BOStream;
class	MinAnimData;
class	ViewPoint;
class	CString;

enum		LeadKilled {LK_NONE,LK_1ST,LK_2ND,LK_OTHER};

class	SquadronBase
{
public:

	UByte		squadnum;
	UByte		numlosses;
	UByte		numacdamaged;
	UByte		numpilotslost;
	LeadKilled	leaderkilled;
	UByte		noaclaunched;

	void		Clear()
	{
		squadnum = 0;
		numlosses = 0;
		numacdamaged = 0;
		numpilotslost = 0;
		noaclaunched = 0;
		leaderkilled = LK_NONE;
	}

	void	AddKilled(AirStruc*,const int&);
	void	CreditClaim(PlaneTypeSelect pt,int number);
	void	AddDamage();
	void	AddEjected(AirStrucPtr,int);

	void	KillPilot();
};

enum	EndFlightStatus {
	EFS_NULL = 0,
	EFS_LandedOK,
	EFS_LandedOtherAF,
	EFS_LandedField,
	EFS_DitchedField,
	EFS_ACLOST,
	EFS_KIA,
	EFS_BadCrashAF,
	EFS_PILOTLOST,
	EFS_Parachute,
	EFS_BadCrashField = EFS_BadCrashAF
};

enum	DiaryOneDay {
	D1DAY_PLAYER = 5,
	D1DAY_SQUAD = 35,
	D1DAY_GRUPPEN = 60,
	D1DAY_INTERCEPT = 30,
	D1DAY_RAIDGRP = 30,
	D1DAY_RAIDPACK = 15,
	D1DAY_PLAYERDESC = 512
};



struct	Profile;
struct	PackageList;
enum	SquadNum : int;



class	Diary
{
	enum	DSearchDir {
		DSEARCH_BACK, DSEARCH_FORWARD
	};

public:

	struct	Player
	{
		UWord			diarysquadindex;
		UByte			kills[6];
		EndFlightStatus	howendedmission;
		UByte			specificdamage[DIARY_MAXDAMAGE];
		UWord			descriptionstringindex;
		ULong			flyingcs;
		void	Tick(int cs)	{flyingcs+=cs;}
		Player()
		{
			Clear();
		}

		void	Clear()
		{
			diarysquadindex = DIARY_EMPTYINDEX;
			descriptionstringindex = DIARY_EMPTYINDEX;
			for (int i=0;i<DIARY_MAXDAMAGE;i++)	specificdamage[i]=0;
			kills[0]=kills[1]=kills[2]=kills[3]=kills[4]=kills[5]=0;
			howendedmission = EFS_NULL;
			flyingcs=0;
		}

		void	DamageReport(CString&);

	};

	struct	Intercept
	{
		UWord	diaryraidindex;
		bool	waspatrolinitially;
		bool	leadthere;
		ULong	takeofftime;
		ULong	intercepttime;
		ULong	interceptloc;
		ULong	interceptheight;
		UWord	firstsquadronrec;

		Intercept()
		{
			Clear();
		}

		void	Clear()
		{
			diaryraidindex = DIARY_EMPTYINDEX;
			leadthere = false;
			takeofftime = 0;
			waspatrolinitially = false;
			intercepttime = 0;
			interceptloc = 0;
			interceptheight = 0;
			firstsquadronrec = DIARY_EMPTYINDEX;
		}
	};

	class	Gruppen : public SquadronBase
	{
	public:

		UWord		diaryraidgroupindex;
		UByte		kills[3];

		Gruppen()
		{
			Clear();
		}

		void	Clear()
		{
			diaryraidgroupindex = DIARY_EMPTYINDEX;
			kills[0]=0;
			kills[1]=0;
			kills[2]=0;

			((SquadronBase*)this)->Clear();
		}
	};

	class	Squadron : public SquadronBase
	{
	public:

		UWord		diaryinterceptindex;
		UByte		kills[6];
		ULong		landingtime;
		FIRSTFIELD(UWord,	UniqueID,	takeoffairfield,	13);
		LASTFIELD(			bool,		wastransfer,		14,14);

		Squadron()
		{
			Clear();
		}

		void	Clear()
		{
			diaryinterceptindex = DIARY_EMPTYINDEX;
			wastransfer = false;
			landingtime = 0;
			takeoffairfield = UID_NULL;
			kills[0]=0;
			kills[1]=0;
			kills[2]=0;
			kills[3]=0;
			kills[4]=0;
			kills[5]=0;


			((SquadronBase*)this)->Clear();
		}
	};

	struct RaidPack
	{
		UWord		date;
		ULong		takeofftime;
		ULong		dispersetime;
		UWord		doglegpos;
		UWord		firstraidgrouprec;
		UWord		firstinterceptrec;

		RaidPack()
		{
			Clear();
		}

		void	Clear()
		{
			date = 0;
			takeofftime = 0;
			dispersetime = 0;
			doglegpos = 0;
			firstraidgrouprec = DIARY_EMPTYINDEX;
			firstinterceptrec = DIARY_EMPTYINDEX;
		}
	};

	struct	RaidGroup
	{
		UWord		diaryraidpackindex;
		ULong		targettime;
		UniqueID	target;
		UWord		attackheight;
		MissType	misstype;
		MissResult	missresult;
		UWord		firstgruppenrec;

		RaidGroup()
		{
			Clear();
		}

		void	Clear()
		{
			diaryraidpackindex = DIARY_EMPTYINDEX;
			targettime = 0;
			target = (UniqueID)0;
			attackheight = 0;
			missresult = MR_NULL;
			firstgruppenrec = DIARY_EMPTYINDEX;
		}
	};

	struct	Master
	{
		Player*	playertable;
		int				playertablenext;
		int				playertablemax;
		Squadron*	squadtable;
		int				squadtablenext;
		int				squadtablemax;
		Intercept*	intercepttable;
		int				intercepttablenext;
		int				intercepttablemax;
		Gruppen*	gruppentable;
		int				gruppentablenext;
		int				gruppentablemax;
		RaidPack*	raidpacktable;
		int				raidpacknext;
		int				raidpackmax;
		RaidGroup*	raidgrouptable;
		int				raidgroupnext;
		int				raidgroupmax;
		char*			playerdescspace;
		int				prevplayerdesc;
		int				nextplayerdesc;
		int				maxplayerdesc;

		bool			playerIsGruppen;

		Master()
		{
			playertable = NULL;
			squadtable = NULL;
			gruppentable = NULL;
			raidpacktable = NULL;
			raidgrouptable = NULL;
			playerdescspace = NULL;
			intercepttable = NULL;

			playerIsGruppen = false;

			Clear();
		}

		~Master()
		{
			Clear();
		}

		void	Clear()
		{
			delete [] playertable;
			delete [] squadtable;
			delete [] gruppentable;
			delete [] raidpacktable;
			delete [] raidgrouptable;
			delete [] playerdescspace;
			delete [] intercepttable;

			playertable = NULL;
			squadtable = NULL;
			gruppentable = NULL;
			raidpacktable = NULL;
			raidgrouptable = NULL;
			playerdescspace = NULL;
			intercepttable = NULL;

			playertablenext =
				squadtablenext =
				intercepttablenext =
				gruppentablenext =
				raidpacknext = 
				raidgroupnext = -1;
				
			prevplayerdesc =
				nextplayerdesc = -D1DAY_PLAYERDESC;

			playertablemax =
				squadtablemax = 
				intercepttablemax =
				gruppentablemax =
				raidpackmax =
				raidgroupmax =
				maxplayerdesc = 0;
		}
	};

private:

	bool			isQuickMission;
	EndFlightStatus	lastplayerstatus;
	Master	*diaryptr;
	AirStruc*		current_ac;
	ULong			current_itemstate;
	SLong			current_depth;
	ViewPoint*		vp;
	int				toBeKilled;
	int				current_pilotcount;
	int				trainingReport;
	animptr			current_adptr;

	void	NewDay_RaidPack();
	void	NewDay_RaidGroup();
	void	NewDay_Gruppen();
	void	NewDay_Intercept();
	void	NewDay_Squad();
	void	NewDay_Player();
	int		NewDay_Desc(int);

	int		AllocatePlayer(SLong,bool);
	int		AllocateRaidPack();
	int		AllocateRaidGroup(SLong);
	int		AllocateIntercept(SLong,SLong);
	int		AllocateIntercept(RaidGroup*,SLong);
	bool	AllocateGruppen(SLong,UWord,ULong&);
	int		AllocateSquadron(SLong,SLong);
	int		AllocateDesc();

	SquadronBase*	GruppenSearch(SquadronBase*,UWord,DSearchDir sdir=DSEARCH_BACK);
	SquadronBase*	SquadronSearch(SquadronBase*,UWord,DSearchDir sdir=DSEARCH_BACK);
	int				TextBufferSize(Player*,int&);

	void	SetDisperseTime(SquadronBase*,int);
	void	SetLandingTime(SquadronBase*,int);

	void	NewSession();


public:


	Diary()
	{
		current_pilotcount = 1;
		current_depth = 0;
		current_ac = NULL;
		current_itemstate = 0;
		diaryptr = NULL;
		New();

	}

	~Diary()
	{
		delete diaryptr;
	}

	void			New();
	void			Load(BIStream&);
	void			Save(BOStream&);
	Diary::Player*	CreatePlayer(SquadronBase*);
	void			CreateEntry(PackageList&,SLong);
	void			CreateLWEntry(Profile*);
	void			CreateRAFEntry(Profile*,SLong);
	void			New3DSession();

	SquadronBase*		FindLast(SquadNum);
	SquadronBase*		FindPrev(SquadronBase*);
	SquadronBase*		FindFirst(SquadNum);
	SquadronBase*		FindNext(SquadronBase*);
	
	Diary::RaidGroup*	GetRaidGroup(SquadronBase*);
	Diary::RaidPack*	GetRaidPack(RaidGroup*);

	Diary::RaidGroup*	GetFirstRaidGroup(RaidPack*);
	Diary::RaidGroup*	GetNextRaidGroup(RaidGroup*); 

	Diary::Intercept*	GetFirstIntercept(RaidGroup*);
	Diary::Intercept*	GetIntercept(SquadronBase*);
	Diary::Intercept*	GetNextIntercept(Intercept *); 

	Diary::Gruppen*		GetFirstSquadron(RaidGroup*);
	Diary::Squadron*	GetFirstSquadron(Intercept*);
	Diary::Gruppen*		GetNextSquadron(Gruppen*);
	Diary::Squadron*	GetNextSquadron(Squadron*);

	Diary::Player*		GetFirstPlayer(SquadronBase*);
	Diary::Player*		GetNextPlayerInSq(Player*);
	Diary::Player*		GetFirstPlayer();
	Diary::Player*		GetFirstPlayerInDay(int day);
	Diary::Player*		GetNextPlayerInDay(Player*);
	Diary::Player*		GetNextPlayerAll(Player*);
	Diary::Player*		GetFirstPlayerInRaid(SquadronBase*,RaidGroup*);

	Diary::RaidPack*	GetFirstRaidPack(int date);
	Diary::RaidPack*	GetNextPack(RaidPack*);
	Diary::RaidGroup*	GetRaidGroup(Intercept*);

	SquadronBase*		GetSquadron(Player*);
	SquadronBase*		GetDiaryPtr(ULong);

	char*		GetDiaryText(Player*);
	int			DiaryEditable(Player*);
	void		SetDiaryText(Player*,const char* externalcopy);

	void		UpdatePlayerLog(AirStruc*);
	void		UpdatePlayerLog(EndFlightStatus);

	void		CreateDailyRaidGroup(int date);
	void		EmptyDiary();
	void		CreateQuickEntry(ULong*,ULong*,ULong*,int,UWord);

	void		ArrivedAtTarget(ULong, void*);

	void		FillEndOfDayReport(Player*);
	void		AddTrainingReport(const int&);

	void		Enter3D(ViewPoint* thevp);

	void		SetAC(void*,animptr&);
	void		UpdateACDamage();
	void		AddKill(void*,AirStruc*);
	void		ArrivedAtTarget(AirStruc*,void*);
	void		RaidResult(AirStruc*,MissResult);
	void		HitTarget(void*, void*, void*);
	void		CreateTransfer(void*);
	void		SetLandingTime(SquadronBase*);
	void		SetLandingTime(ULong entry);

	void		SetDisperseTime(SquadronBase*);
	void		SetDisperseTime(ULong entry);

	void	UpdateIntercept(Intercept*, ItemPtr, const int&);

	void	SetACState(int);
	void	SetKilledAC(void*,animptr&);
	void	UpdateKilledAC();

	void	GetMissResult(SquadronBase*,RaidGroup*, CString&);


};

extern	Diary	Squad_Diary;

																		   

#endif

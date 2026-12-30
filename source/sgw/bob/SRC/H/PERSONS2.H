#ifndef	PERSONS2_Included
#define	PERSONS2_Included

	#include	"FLYINIT.H"
	#include	"ENUMBITS.M"
	#include	"WORLDINC.H"
	#include	"UNIQUEID.H"
	#include	"WORLD.H"
#include	"FILES.G"
#define	DEFAULT_PERSONS2 0
typedef MakeField<ShapeNum,ShapeNumMIN,ShapeNumMAX> ShapeNumField ;
typedef	ShapeNumField *ShapeNumFieldPtr;
struct EventVar;
#ifndef	MAKEBF_Included
enum	TokenCode {};
#endif
struct	PosCtrl
{
	COORDS3D	pos;
	UNIQUE_ID	refUID;
	ItemBasePtr		refptr;
	enum	AbsAxes {ABS_REL=0,ABS_X=1,ABS_Y=2,ABS_Z=4,ABS_ABS=7}
				absaxes;
	PosCtrl()	{	pos.X=0;pos.Y=0;pos.Z=00;absaxes=ABS_REL;
					refUID.count=IllegalSepID;refptr=NULL;
				};
};
BITABLE(PosCtrl::AbsAxes);

enum	UILogType {
    ptrcopy         = 1,
    worldcopy,
    addworldcopy,
    anglesaccopy,
    anglesmobcopy,
    followaccopy,
    followmobcopy,
};

struct  UnresolvedNodeData
#ifdef  BFNUMBER_Included
{
    UILogType       request;

    union
    {
        ItemBasePtr *attackerptr;
        ItemBasePtr posptr;
    };
        EventVal    posexpr;
}
#endif
;


struct  UnresolvedUidNode
#ifdef  BFNUMBER_Included
    :public UnresolvedNodeData
{
    UniqueID    uidattack;
    UnresolvedUidNode     *less;
    UnresolvedUidNode     *more;
	CON	  UnresolvedUidNode()	{less=more=NULL;posptr=NULL;}
}
#endif
;

#include	"INFOITEM.H"

#if  defined(__WATCOMC__) || defined (__MSVC__)
extern	ULong&	GR_firstobject;
#endif
#define	firstobject ((UniqueID&)GR_firstobject)

enum	PaintSchemes {PS_PLAYER,PS_AUTOPLAYER,PS_PAINTSHOP,PS_RANDOM,PS_DEFINED};
enum	Cols {COLS_MAP_SIZE=6,COLS_DAMAGE=6,COLS_BOMBS=8,COLS_ALL=10};

struct	ContourList;
struct	BfieldDesc;
class	ViewPoint;
class	Inst3d;
class	SupplyTree;
class	Persons2
{
	friend	struct	PackageList;
	friend 	class	NodeData
		;
	friend	class	DPlay;
	friend  class	Replay;
	friend	class	TSquadronDataForm;
	friend	class	TMissionEditor;
	friend	class	TWayPointForm;
	friend	class	TChooseBfForm;
	friend	class	DeadStream;
	friend	class	TCampaignEditDlg;
	friend	class	TFileLoadSave;
	friend	class	TBfieldForm;
public:
	int			selectedsquad;
	int			currbfindex;
	UniqueID	currsupergroup;

	char usedevents[32];
	Bool	UsedFixedUID;
	enum	JustScanning {
				LOAD,
				SCANNAMES,
				SCANSQUADS,
				SELECTSQUAD,
				NAMESQUAD
			}
			justscanning;
enum	BattlefieldType {	MAINWORLDBF = 0,
							BFMAXCOUNTER = 255,BFTYPE = 256,

							BFPHASESMASK=	+BFMAXCOUNTER*+BFTYPE,
							PACKPLAYERBF=	1*+BFTYPE,
							PACKTRGRESETBF,
							PACKTRGDETBF,
							PACKTORESETBF,
							PACKTODETBF,
							PACKACBF,
							PACKNEXTPACKBF,

							CONVOYBF=		20*+BFTYPE,
							PLAYROUTEBF=	30*+BFTYPE,
							TARGETDETBF,
							TARGETMOBBF,
							TAKEOFFDETBF,
							TAKEOFFMOBBF,
							TAKEOFFPTSBF,
							SECTRG0DETBF,
							SECTRG1DETBF,
							SECTRG2DETBF,
							SECTRG3DETBF,
							SECTRG4DETBF,
							SECTRG0MOBBF,
							SECTRG1MOBBF,
							SECTRG2MOBBF,
							SECTRG3MOBBF,
							SECTRG4MOBBF,
							ENDPLAYTARGBF,

							SCRAMBF =	40*+BFTYPE,
							SQ0TODETBF,
							SQ1TODETBF,
							SQ2TODETBF,
							SQ3TODETBF,
							SQ4TODETBF,
							SQ5TODETBF,
							SQ6TODETBF,
							SQ7TODETBF,
							SQ8TODETBF,
							SQ9TODETBF,
							SQ10TODETBF,
							SQ11TODETBF,
							SQ12TODETBF,
							LOADSCRAMBF,
							ENDSCRAMBF,

							FINISHBF =	+BFMAXCOUNTER*+BFTYPE,
							};
public:
enum	{UIDTABLESIZE = 64, 	PITEMTABLESIZE = IllegalBAND,
			RELOADABLEBOUNDARY=7,
			LOADEDBFS=256,LOADEDBFS2=276,LOADEDSGS=256};

	static AirStruc*	PlayerGhostAC;
	static AirStruc*	PlayerSeenAC;
static bool	pItemSet()	{return (pItem!=NULL);}

protected:
	ViewPoint* viewpoint;

static	UniqueIDBand	uidbandbase[UIDTABLESIZE];
static	UniqueID		uidbandmax[UIDTABLESIZE];
static	UniqueID		uidbandmin[UIDTABLESIZE];

static	FileNum			loadedBF[LOADEDBFS];
static	UniqueID		loadedSG[LOADEDSGS];

static	ItemBasePtr		*pItem;

	UnresolvedUidNode			*rootuidnode;
	WorldStuff*	myworld;
	ShapeNumFieldPtr	shapefield;
	void	AddSGToList(UniqueID newSGT);

void		processbfieldtoplevel(string& bfieldptr);
#ifdef	MAKEBF_Included
void		toplevel_string(string	&bfieldptr,TokenCode t);
Bool		toplevel_eventname(string &bfieldptr,info_event& E);
Bool		toplevel_agname(string &bfieldptr,info_airgrp& A);
#endif
void		toplevel_itemgrp(string	&bfieldptr);
void		toplevel_gndgrp(string	&bfieldptr);
void		toplevel_airgrp(string	&bfieldptr);
UniqueID	toplevel_route(string	&bfieldptr);
UniqueID	midlevel_waypoint(string	&bfieldptr,UniqueID);
void		toplevel_itemS(string	&bfieldptr,bool enabled);
void		toplevel_setval(string	&bfieldptr);
SLong		evaluateglobvar(string &bfieldptr,FormationIndex fi=FormationIndexMIN);
#ifdef BFNUMBER_Included
EventVal	constructvalue(string &bfieldptr,Bool isform=FALSE);
EventVal	constructposition(string &bfieldptr);
WorldExpr*	constructposition(string &bfieldptr,WorldExpr*	W);
EventVal	constructangles(string &bfieldptr);
Bool		lowlevel_squadron(	string& bfieldptr,info_airgrp&	I);
void		event_time(string& bfieldptr,EventVal&h,EventVal&m,EventVal&s);
void		event_event(string& bfieldptr,info_event& I);
EventVar	event_setval(string& bfieldptr);
void		midlevel_event(string& bfieldptr,info_event*& I);
void		midlevel_event(string& bfieldptr,info_event& I);
#endif

virtual	int			make_itemgroupcount(EventVal& E)=0;
virtual void		make_itemS(info_itemS& I,bool enabled)=0;
virtual void		make_airgrp(info_airgrp& I)=0;
virtual void		make_gndgrp(info_grndgrp& I)=0;
virtual UniqueID	make_waypoint(info_waypoint& I)=0;
virtual void		make_setval(EventVar& es)=0;
virtual void		make_string(string bfieldptr,int len,TokenCode t)=0;
virtual Bool		make_eventname(string bfieldptr,int len,info_event& E)=0;
virtual Bool		make_agname(string src,int len,info_airgrp& A)=0;
virtual void		make_events(info_event*& I,ItemBasePtr P)=0;
virtual void		used_globref(int index)=0;

void		getrelpos(string &bfieldptr,PosCtrl &position);
void		getposition(string &bfieldptr,PosCtrl &position);
void		pos_icpt(string&bfieldptr,ANGLES&tmpasp,ANGLES&tmpbrg,SLong&tmprange);
WayPoint*	getroute(string& bfieldptr);

void		throwtree(string& bfieldptr);
int			getloopcount(string & bfieldptr);
Bool	lowlevel_squadron(int snequ);

static void	FixupRouteOwner(UniqueID owner,UniqueID route);

Bool		setposition(ItemBasePtr	tmpitem,PosCtrl &position,Bool addwhenfilled);

void		setpointer(ItemBasePtr*,UniqueID);

UnresolvedUidNode**	searchtree(UniqueID srcuid) {return(searchtree(srcuid,&rootuidnode));}
UnresolvedUidNode**	searchtree(UniqueID srcuid,UnresolvedUidNode** nextnode);

virtual Bool		anyoutstanding()=0;

Inst3d*		inst3d;

public:
void			logUID(ItemBasePtr trgitemptr);
static void		tabulateUID(ItemBasePtr trgitemptr);
static UniqueID	findavailuid(UniqueIDBand	tmpband);
static UniqueID	assignuid(UniqueIDBand	tmpband);
static void		SetLoc(int	locnum,int value);


static int&			GetLoc(int	locnum);
protected:

void		LoadSubPiece(WorldStuff *worldptr, string& bfieldptr,int bfindex,JustScanning scanning=LOAD);
void 		LoadSubPiece(WorldStuff *worldptr, FileNum filenumber,int bfindex,JustScanning scanning=LOAD);
private:
void 		InitSetPiece();

virtual void		AddRoute(UniqueID)=0;
virtual void 		InitGamePiece()=0;
virtual void		InitSubPiece()=0;
virtual void		EndSubPiece()=0;
virtual void 		FinishSetPiece()=0;
public:
static void	InitTables();
protected:


virtual FileNum FindCommsNextBf (Persons2::BattlefieldType& bfctrl)=0;
FileNum	FindNextBf (BattlefieldType &nextbftype);
FileNum	LaunchMigPatrol(SquadSelect squad,int prefsize,UniqueID takeoff,int migdaytype,int migcaptime);
Bool	LaunchConvoy(FileNum,SWord);
void	SetSecondWP (WayPointPtr	tmpitem);

public:

static	bool	DeleteBFItems(FileNum bfieldtoremove);
static	bool	BFLoaded(FileNum f);
static	bool	GetSpareBFNumber(int& number);
static	int		DeleteOldestBF();

CON	Persons2(WorldStuff* world,ViewPoint* vp);

void	TankEndMission();
void	LaunchTankConvoy ();
Bool	LaunchTruckConvoy ();
void	LaunchTruckConvoyTest ();

static ItemBase&	ConvertPtrUID(UniqueID tmpUID);
static	ItemBasePtr		SlowConvertPtrUID(UniqueID tmpUID);

static void		delUID(UniqueID u);
static 	UniqueIDBand	getbandfromUID(UniqueID	tmpUID);
static 	UniqueIDBand	GetBandFromUID(UniqueID	tmpUID)	{return getbandfromUID(tmpUID);}
static 	UniqueIDBand	getbandMAXfromUID(UniqueID	tmpUID);
static	int				getbandnumfromUID(UniqueID	tmpUID);
void 		LoadSetPiece(WorldStuff *worldptr, FileNum filenumber);
void 		LoadSetPiece(WorldStuff *worldptr);

static void	UpdateLog(AirStrucPtr	eventlogowner,int	credits,EventLog::Stage stage);
static void	UpdateLog(EventLogPtr	eventlog,int	credits,EventLog::Stage stage,ItemBasePtr place=NULL);

FileNum		lastbfloaded;
ItemBasePtr	lasttarg,lastact;

ITEM_STATUS	ItemStatus(UniqueID uid,ITEM_STATUS s);
ITEM_STATUS	ItemStatus(UniqueID uid);
ITEM_STATUS	ConvoyStatus(UniqueID uid,UniqueID& nextwp,UniqueID& nextwptarg,SLong& livelength);


void	SaveBF(FileNum dirnum,char* fname,char* name,char* comment,bool newfile);

#ifdef BFNUMBER_Included
void	SaveAirGrp(FILE* f,ItemBasePtr B,char* fname,int tabs);
void	SaveGrndGrp(FILE* f,ItemBasePtr B,char* fname,int tabs);
void	SaveItem(FILE* f,ItemBasePtr B,char* fname,int tabs);
void	SaveNumber(FILE* f,EventVal& V,char* fname,int tabs,EnumListNames e=ENUM_RealInt);
void	SavePosition(FILE* f,EventVal& V,char* fname,int tabs,char* namedpos=NULL);
void	SaveRoute(FILE* f,UniqueID U,char* fname,int tabs);
void	PreSaveRoute(FILE* f,UniqueID U,char* fname,int tabs);
Bool	SaveEvents(FILE* f,info_event* E,char* fname,int tabs);
#endif

void	WipeGlobrefPackVars();
void	ClearGlobrefPackVars();
void	ResetGlobrefPackVars();
void	ClearGlobrefStaticVars();
void	ClearGlobrefGlobalVars();

Bool	SENT_REQ;
static	UniqueID	GetNthSGTMember(UniqueID SGT,UniqueIDBand base,int index);
static	int			GetNOfSGTMember(UniqueID SGT,UniqueIDBand uidband,UniqueID member);

static 	BfieldDesc*		bfdesc;
int	Pack_PlayerSquad,Pack_PlayerPos;
static void	SetUpDiary();
};
struct	Squadron;
struct PilotType;

struct	Post3DInfo;
class	Persons3:public	Persons2
{
	friend class	ArtInt;
	friend class	Mast3d;
enum	TakeOffState {TOS_SIMPLE,TOS_SECRET,TOS_MIGTAKEOFF,TOS_INAIR,TOS_TAKENOFF,TOS_TAKINGOFF,TOS_RUNWAY,TOS_NEXTFLIGHTS,TOS_TAXIING,TOS_HOLDING};
	AirStrucPtr	pilotedaircraft;
	int	gotgrpflags;int gotgrpnum;
	WPNames	nextwpname;
	UniqueID	lastroute;
	typedef	UniqueID	PairUID[2];
	PairUID	lastrouteposwaveacs[10];
	PairUID	lastroutenegwaveacs[4];
	int		nextwpnum;
	enum	{MAXCALLNAMES=40};
	char	callsignnamecount[MAXCALLNAMES];
	Squadron*			prevSAGsquadron;
	int		instancesSAG[PT_VEHICLES],instancesAC[PT_VEHICLES],formationleaderflights[PT_VEHICLES];
	int		offsetinformationleaderflights;

void	AddPreLoadFXShapes();
void	FixUpWaypointsToGroup(int grpnum,int wavenum,UniqueID route,UniqueID leader,int numinflight, AirStrucPtr leaderptr);

void	ColourRulePlayerSquadron(AirStrucPtr	newac,FormationIndex formtype,UByte*,int pilotmarking,UWord* damagetable);
FileNum FindCommsNextBf (Persons2::BattlefieldType& bfctrl);
void		SetAngles (AirStrucPtr	newac);
void		SetAngles (FormationItemPtr	newmob);

void		logworldcopy(ItemBasePtr,UniqueID,EventVal& pos,Bool addwhenfilled);
void		logworldcopy(ItemBasePtr,UniqueID,Bool addwhenfilled);
void		logsetangles(AirStrucPtr targitem,UniqueID srcUID);
void		logsetangles(FormationItemPtr targitem,UniqueID srcUID,UILogType=anglesmobcopy);
void		logpointercopy(ItemBasePtr*trgitemptr,UniqueID srcuid);

void		setfollowerposition(AirStrucPtr it);
void		setfollowerposition(FormationItemPtr it);
void		adduidrequest(ItemBasePtr trgitemptr,UniqueID srcuid,UILogType request);
void		adduidrequest(ItemBasePtr trgitemptr,UniqueID srcuid,EventVal& pos,UILogType request);
void		adduidrequest(ItemBasePtr *trgitemptr,UniqueID srcuid);
void		make_airgrp(info_airgrp& I);
UniqueID	Make3dAC(PlaneTypeSelect type);
void		fixupengagements(AirStrucPtr	firstac);
UniqueID	make_waypoint(info_waypoint& I);
int			make_itemgroupcount(EventVal& E);
void		make_itemS(info_itemS& I,bool enabled);
void		make_gndgrp(info_grndgrp& I);
void		make_events(info_event*& I,ItemBasePtr P);
void		make_setval(EventVar& es);
void		make_string(string bfieldptr,int len,TokenCode t);
Bool		make_eventname(string bfieldptr,int len,info_event& E);
Bool		make_agname(string src,int len,info_airgrp& A);
void		used_globref(int index);
COORDS3D*	setfolloweroffset(AirStrucPtr	newac);
COORDS3D*	setfolloweroffset(FormationItemPtr	newac);
Bool		setposition(ItemBasePtr	tmpitem,EventVal& pos,Bool addwhenfilled);
void		setpointer(ItemBasePtr*,UniqueID);
void		logUID(ItemBasePtr trgitemptr);
Bool		useUID(ItemBasePtr	selecteditem);
Bool		useUID(ItemBasePtr	selecteditem,UniqueID theuid);
Bool		recurseanyoutstanding(UnresolvedUidNode* node);
void		RecurseDeRefGlobRefs(UnresolvedUidNode* node);

Bool		anyoutstanding();
void 		InitGamePiece();
void		InitSubPiece();
void		EndSubPiece();
void 		FinishSetPiece();
void		ExpandPilotedFlights();
void	AddToWorld(ItemPtr	tmpitem);
void		AddRoute(UniqueID);
void	PreScanBF(FileNum f);
void		adduidrequest(UnresolvedUidNode* newnode,UniqueID srcuid);
public:
ShapeNum	baseSAGshape;

static void		Reset3dAC(AirStrucPtr currac,PlaneTypeSelect type);

private:

void		fixupengagements(AirStrucPtr	eyeF,AirStrucPtr trg);
void	Persons3::FixWavesToLastRoute();
static	Post3DInfo*	post3dinfo;

public:

CON		Persons3(WorldStuff* world,ViewPoint* vp,Inst3d* inst);
void	FreeRoutes();
void	FreeEvents();
void	ProcessLogList();
UniqueID	prevflightleader;
struct	SagExpansionCounter
{
	int			mintriggerrange;
	int			maxtriggerrange;
	int			currenttriggerrange;
	UniqueID	basenum;
	int			numavailable;
	int			numactive;
	int			reservedactive;
	int			SAGsoftype;
	int			SAGsexpanded;

	static	int	totalexpanded,
				highdemandrange;

};
static	SagExpansionCounter		sagexpcounts[PT_VEHICLES];
static 	void	SaveAircraftPositions(Inst3d* inst3d);
static 	void	RestoreAircraftPositions();

};

class	Persons4:public	Persons2
{
FileNum FindCommsNextBf (Persons2::BattlefieldType& bfctrl);
void		SquadAddDesc(string bfieldptr,int len,TokenCode t);
void		make_airgrp(info_airgrp& I);
UniqueID	make_waypoint(info_waypoint& I);

int			make_itemgroupcount(EventVal& E);
void		make_itemS(info_itemS& I,bool enabled);
void		make_gndgrp(info_grndgrp& I);
void		make_events(info_event*& I,ItemBasePtr P);
void		make_setval(EventVar& es);
void		make_string(string bfieldptr,int len,TokenCode t);
Bool		make_eventname(string bfieldptr,int len,info_event& E);
Bool		make_agname(string src,int len,info_airgrp& A);
void		used_globref(int index);
void		logUID(ItemBasePtr trgitemptr);
Bool		recurseanyoutstanding(UnresolvedUidNode* node);
Bool		anyoutstanding();
void 		InitGamePiece();
void		InitSubPiece();
void		EndSubPiece();
void 		FinishSetPiece();
void		AddRoute(UniqueID);

public:
CON		Persons4():Persons2(NULL,NULL)	{loadedSAGcount=0;}
static void	StartUpMapWorld(bool loadpackages=false,char* name=NULL);
static void	ShutDownMapWorld();
static void InitViewFromMap(UniqueID);
static void ShutDownViewFromMap();
static void	PleaseWarnUser(char* msg,char* title);
int	loadedSAGcount;
enum	{MAX_LOADEDSAG=150};
UniqueID	loadedSAG[MAX_LOADEDSAG];
	union
	{
		info_event*	keptevent;
		char*		keptstr;
	};

};

#endif

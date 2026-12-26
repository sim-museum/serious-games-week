#ifndef	RCHATTER_Included
#define	RCHATTER_Included

#define	DEFAULT_RCHATTER 0

#include	"RCHATXTR.H"
#include	"RADDEF.H"
#include	"RADIO.G"
#include	"RADIOCHT.H"

#define	MaxPhrases	48
#define	MaxSamples	128
#define	PHRASETYPE_MASK = 0xFF00
#define PHRASEELEMENT_MASK = 0xFF
#define SCRIPT_MASK	= 0xFF0000
#define	TIME_TIMEOUT	800

#ifndef NDEBUG
#endif

class	CString;
struct	RadioOnz;
struct	RadioSampleRec;
typedef	SIMPLEWAVHEADER	*SWAV_P;
class	ViewPoint;
enum	SquadNum : int;
enum	PlaneTypeSelect : int;
struct	SampListType
{
	UByteP	address;
	int		size:31,
			noCrossFade:1;
};

typedef struct	TargetIndexes
{
	mutable	SWord	targettype,
					targetname,
					targetmovement,
					targetdirection,
					weaponset,
					usermessage;
	mutable	SLong	targetheight;

	TargetIndexes()
	{
		targettype = 0;
		targetname = 0;
		targetmovement = 0;
		targetdirection = 0;
		weaponset = 0;
		usermessage = 0;
		targetheight = 0;
	}

	TargetIndexes(SWord	ttype, SWord tname, SWord tmove, SWord tdir, SWord weapset)
	{
		targettype = ttype;
		targetname = tname;
		targetmovement = tmove;
		targetdirection = tdir;
		weaponset = weapset;
		targetheight = 0;
	}

	TargetIndexes(SWord	usermsg)
	{
		targettype = 0;
		targetname = 0;
		targetmovement = 0;
		targetdirection = 0;
		weaponset = 0;
		usermessage = usermsg;
		targetheight = 0;
	}
	TargetIndexes(SquadNum sq,int numac=0)
	{
		targetname=sq;
		targetheight=numac;
	}
	TargetIndexes(PlaneTypeSelect pt,int level)
	{
		targettype=PHRASE_ONE_AIRCRAFT+pt+1;
		targetheight=level;
	}
	void	Init(SWord	ttype, SWord tname, SWord tmove, SWord tdir, SWord weapset)
	{
		targettype = ttype;
		targetname = tname;
		targetmovement = tmove;
		targetdirection = tdir;
		weaponset = weapset;
		targetheight = 0;
	}
	const TargetIndexes& SetType(SWord v)	const	{targettype = v;	return *this;}
	const TargetIndexes& SetName(SWord v)	const	{targetname = v;	return *this;}
	const TargetIndexes& SetMove(SWord v)	const	{targetmovement = v;return *this;}
	const TargetIndexes& SetDir (SWord v)	const	{targetdirection = v;return *this;}
	const TargetIndexes& SetWeap(SWord v)	const	{weaponset = v;		return *this;}

	const TargetIndexes& SetWeap(AirStrucPtr v) const;
	const TargetIndexes& SetOneWeap(AirStrucPtr v) const;
	const TargetIndexes& SetDir(ItemBasePtr from,ItemBasePtr delta) const;
	const TargetIndexes& SetHeight(SLong v)	const	{targetheight = v;		return *this;}
}
TARGET_INDEXES;

struct	PhraseBuffer
{
	SLong	phrase_buffer[MaxPhrases];
#ifdef	CHATTERTRACE
	SLong	master_phrase[MaxPhrases];
#endif
	SWord	phrase_count;

	PhraseBuffer()
	{
		phrase_count = 0;
	}
};

enum	MsgPriority {
	GAP = 0,
	PRI_LOW,
	PRI_MED,
	PRI_MEDMAX,
	PRI_MAX
};

enum	VoiceState {
	VOXSTATE_NORMAL = 0,
	VOXSTATE_EXCITED
};

enum	MsgVisibility {
	VIS_1 = 0,
	VIS_2,
	VIS_3,
	NOTVIS_1,
	NOTVIS_2,
	NOTVIS_3
};

enum	VoiceType {
	VOICE_PLAYER = 0,
	VOICE_XPLAYER,
	VOICE_LWPLAYER,
	VOICE_LWXPLAYER,
	VOICE_REST,
	VOICE_XREST,
	VOICE_LWREST,
	VOICE_LWXREST,
	VOICE_GROUND,
	VOICE_DENTIST = VOICE_GROUND,
 	VOICE_GROUND2,
	VOICE_FEMALE,
	VOICE_TOWER,
	VOICE_LWTOWER,
	VOICE_VOICE2,
	VOICE_LWVOICE2,
	VOICE_ANY,
	VOICE_MAX,
	VOICE_SILENT = 31,
	VOICE_SUPERMAX
};

enum		MsgType : int {
	MSG_DELAY = 0x100,
	MSG_REPEAT = 0x200,
	MSG_LP = 0x400,
	MSG_COMMS = 0x800,
	MSG_HIPRIORITY_X = 0x1000,
	MSG_MEDHIPRIORITY_X = 0x2000,
	MSG_BLOCKCHATTER = 0x4000,
	MSG_DONTBUFFER = 0x8000,

	MSG_NOMSG = 0,
	MSG_ADVISEFACFINISHEDREPLY_X,
	MSG_BANDITCALL_X,
	MSG_DENTISTREPORT_X,
	MSG_DISENGAGE_X,
	MSG_FACCONTACTREPLY_X,
	MSG_FACREMARKREPLY_X,
	MSG_GOHOMEREPLY_X,
	MSG_MAYDAYREPLY_X,
	MSG_NOBANDITCALL_X,
	MSG_PERSONALTHREAT_REPLY_X,
	MSG_STATUSREPORT_REPLY_X,
	MSG_STATUSRESPONSE_X,
	MSG_STATUSRESPONSEREPLY_X,
	MSG_WELCOMECLOSERANGEREPLY_X,

	MSG_CLEAR,
	MSG_ADVISEATTACK,
	MSG_ADVISEATTACKREPLY,
	MSG_ADVISEFACBINGO,
	MSG_ADVISEFACWINCHESTER,
	MSG_ASSISTFRIENDLIESUNDERATTACK,
	MSG_ATTACK,
	MSG_BINGOFUEL,
	MSG_BOGEYCALL,
	MSG_BOGEYCALLDENTIST,
	MSG_CHOSENMANOEUVRE,
	MSG_CLEARINGAREA,
	MSG_CONTRAILSREPORTED,
	MSG_COVERME,
	MSG_CROSSRIVER,
	MSG_DAMAGELEVEL1,
	MSG_DAMAGELEVEL1REPLY,
	MSG_DAMAGELEVEL2,
	MSG_DAMAGELEVEL2REPLY,
	MSG_SENDTOINVESTIGATE,
	MSG_SPOTTEDBYOTHERS,
	MSG_SPOTTED,
	MSG_FRIENDLIESUNDERATTACK,
	MSG_SPOTTEDASNEWUNFRIENDLY,
	MSG_FOLLOWME,
	MSG_FRIENDLIESNOTUNDERATTACK,
	MSG_PERSONALTHREAT,
	MSG_STATUSREQUEST,
	MSG_INITIALCOMBAT,
	MSG_INITIALCOMBATINFO,
	MSG_MIGREPORTED_REPLY,
	MSG_MIGSCOMING,
	MSG_OUTTURN,
	MSG_TOLDTOBREAK,
	MSG_NOTCLEAR_RPT_DELAY,
	MSG_INITIALCOMBATREPLY,
	MSG_BREAKCALL_REPLY_DELAY,
	MSG_STATUSREPORT,
	MSG_DESCRIBEFRIEND,
	MSG_DESCRIBETARGET,
	MSG_EJECTREPLY,
	MSG_ENOUGHHITS,
	MSG_FACCONTACT_X,
	MSG_FACTOOHOT,
	MSG_FAC_CEASEFIRE,
	MSG_FAC_SAYS_DAMAGE,
	MSG_FAC_SAYS_HIT,
	MSG_FLAKFIRING,
	MSG_FLAKREPORT,
	MSG_FORMATIONFLYING,
	MSG_HEADON,
	MSG_INITIALPOINT,
	MSG_KILLREPORT,
	MSG_KILLREPORTREPLY,
	MSG_LAUNCHMIGSREPORTED,
	MSG_MIGREPORTED,
	MSG_MISSTIMEOUT,
	MSG_MORETARGETS,
	MSG_MOVETOACTIVE,
	MSG_NOMORETARGETSREPLY,
	MSG_PLAYERKILLED_X,
	MSG_SECONDRUN,
	MSG_SEESMOKE,
	MSG_SEESMOKEREPLY,
	MSG_SHOOTHIM,
	MSG_SILENCE,
	MSG_STARTINGTRGTRUN,
	MSG_STATUS,
	MSG_TACTOOHOT,
	MSG_TAKEOFFBRAKEMSG,
	MSG_TAKEOFFREADY,
	MSG_TAKEOFFROLLING,
	MSG_TAKEOFFRUNUP,
	MSG_TOOFAST,
	MSG_WATCHROCKETS,
	MSG_WELCOMECLOSERANGE,
	MSG_WELCOMECLOSERANGEREPLYREPLY,
	MSG_WELCOMELONGRANGE,
	MSG_WELCOMELONGRANGEREPLY,
	MSG_WWALLOC,

	MSG_SPOT,
	MSG_SPOT_REPLY,
	MSG_SPOT_ACTION,
	MSG_TOP_COVER,
	MSG_SPLIT_FORCE,
	MSG_ATTACK_METHOD,
	MSG_INITIAL_COMBAT,
	MSG_WARN_HEADING,
	MSG_NEW_HEADING,
	MSG_NEW_SPEED,

	MSG_WIND_REQUEST,
	MSG_WIND_LOW_REPORT,
	MSG_WIND_HIGH_REPORT,

	MSG_BLOWUPREPORT,
	MSG_BLOWUPREPORTREPLY,
	MSG_COVERMEREPLY,
	MSG_COVERMEREPLYDELAY = MSG_COVERMEREPLY+MSG_DELAY,

	MSG_MEDHIPRIORITY = MSG_MEDHIPRIORITY_X + MSG_REPEAT,
	MSG_HIPRIORITY = MSG_HIPRIORITY_X + MSG_REPEAT,
	MSG_MIGSCOMING_RPT = MSG_MIGSCOMING +  MSG_REPEAT,
	MSG_ADVISEFACFINISHEDREPLY_DELAY_LP_RPT = MSG_ADVISEFACFINISHEDREPLY_X+MSG_DELAY+MSG_LP+MSG_REPEAT,
	MSG_BANDITCALL_DELAY_LP_RPT = MSG_BANDITCALL_X+MSG_DELAY+MSG_LP+MSG_REPEAT,
	MSG_DENTISTREPORT_REPEAT = MSG_DENTISTREPORT_X+MSG_REPEAT,
	MSG_DISENGAGE_DELAY_LP_RPT = MSG_DISENGAGE_X+MSG_REPEAT + MSG_LP+MSG_DELAY,
	MSG_FACCONTACTREPLY_DELAY_LP_RPT = MSG_FACCONTACTREPLY_X+MSG_DELAY+MSG_LP+MSG_REPEAT,
	MSG_FACREMARKREPLY_DELAY_LP_RPT = MSG_FACREMARKREPLY_X+MSG_DELAY+MSG_LP+MSG_REPEAT, 
	MSG_GOHOMEREPLY_DELAY_LP_RPT = MSG_GOHOMEREPLY_X+MSG_DELAY+MSG_LP+MSG_REPEAT,
	MSG_MAYDAYREPLY_DELAY_RPT = MSG_MAYDAYREPLY_X+MSG_DELAY+MSG_REPEAT,
	MSG_NOBANDITCALL_DELAY_LP_RPT = MSG_NOBANDITCALL_X+MSG_DELAY+MSG_LP+MSG_REPEAT,
	MSG_PERSONALTHREAT_REPLY_DELAY = MSG_PERSONALTHREAT_REPLY_X+MSG_DELAY,
	MSG_STATUSREPORT_REPLY_DELAY = MSG_STATUSREPORT_REPLY_X+MSG_DELAY,
	MSG_STATUSRESPONSE_DELAY_LP_RPT = MSG_STATUSRESPONSE_X+MSG_DELAY+MSG_LP+MSG_REPEAT,
	MSG_STATUSRESPONSEREPLY_DELAY_LP_RPT = MSG_STATUSRESPONSEREPLY_X+MSG_DELAY+MSG_LP+MSG_REPEAT,
	MSG_WELCOMECLOSERANGEREPLY_DELAY_RPT = MSG_WELCOMECLOSERANGEREPLY_X+MSG_DELAY+MSG_REPEAT,
	MSG_FACCONTACT_RPT	=MSG_FACCONTACT_X+MSG_REPEAT,
	MSG_STATUSRESPONSE_RPT = MSG_STATUSRESPONSE_X + MSG_REPEAT,
	MSG_FORMATIONFLYING_RPT = MSG_FORMATIONFLYING + MSG_REPEAT,
	MSG_INITIALCOMBATINFO_DELAY = MSG_INITIALCOMBATINFO + MSG_DELAY,
	MSG_PLAYERKILLED = MSG_COMMS + MSG_PLAYERKILLED_X + MSG_REPEAT,
	MSG_CLEAR_RPT = MSG_CLEAR + MSG_REPEAT,

	MSG_PLAYERDAMAGELEVEL1 = MSG_DAMAGELEVEL1 + MSG_MEDHIPRIORITY_X,
	MSG_PLAYERDAMAGELEVEL2 = MSG_DAMAGELEVEL2 + MSG_MEDHIPRIORITY_X,
	MSG_PLAYERLEAKING = MSG_DAMAGELEVEL2 + MSG_MEDHIPRIORITY_X + MSG_DELAY,
	MSG_PLAYERKILLREPORT = MSG_KILLREPORT + MSG_MEDHIPRIORITY_X,
	MSG_PLAYERBLOWUPREPORT = MSG_BLOWUPREPORT + MSG_MEDHIPRIORITY_X,

	MSG_WIND_REQUEST_RPT = MSG_WIND_REQUEST + MSG_REPEAT,
	MSG_WIND_LOW_REPORT_RPT = MSG_WIND_LOW_REPORT + MSG_REPEAT,
	MSG_WIND_HIGH_REPORT_RPT = MSG_WIND_HIGH_REPORT + MSG_REPEAT
};

enum	FudgePhrases
{
	PHRASE_IDSFUDGE = 255*256,
	PHRASE_TEXT_QUIT,
	PHRASE_TEXT_QUITGAME,
	PHRASE_TEXT_EXIT,
	PHRASE_TEXT_CONTINUE,
	PHRASE_TEXT_GAMECONTINUES
};

class	DecisionAI;
class	fileblock;

class	MESSAGE_STRUC
{
private:

	mutable	int				scriptno;

public:
	TARGET_INDEXES	targetinfo;
	mutable AirStrucPtr			caller;
	mutable ItemBasePtr			target;
	mutable AirStrucPtr			callee;
	mutable VoiceType		voiceindex;
	MsgType					messagetype;
	mutable DecisionAI*		decisionhandler;
	mutable MsgPriority		priority;
	MsgVisibility	visibility;
	mutable VoiceState		voxstate;
	Bool			isComms;
	Bool			blockchatter;
	mutable UByte	timeout;
	UWord	randomno;
#ifndef	NDEBUG
	ULong			messagecnt;
#endif


	
	void	SetVoiceType();
	void	ProcessUserMessage();
	void	ChooseScript(int) const;
	void	ProcessScript(int);

	MESSAGE_STRUC(int scrpt,MsgType mtype,MobileItemPtr from,ItemBasePtr about,AirStrucPtr to);
	MESSAGE_STRUC(int scrpt,MsgType mtype,VoiceType vox,ItemBasePtr about,AirStrucPtr to);
	MESSAGE_STRUC(int scrpt,MsgType mtype,MobileItemPtr from,ItemBasePtr about,AirStrucPtr to,const TARGET_INDEXES& tindex);

	const MESSAGE_STRUC& SetVoice(const VoiceType&) const;
	const MESSAGE_STRUC& SetDecision(DecisionAI*) const;
	const MESSAGE_STRUC& SetPriority(MsgPriority) const;
	const MESSAGE_STRUC& CheckCalleePlayer() const;
	const MESSAGE_STRUC& CheckCallerPlayer() const;
	const MESSAGE_STRUC& CheckTargetPlayer() const;
	const MESSAGE_STRUC& SetScript(int) const;
	const MESSAGE_STRUC& SetCaller(MobileItemPtr) const;

	const int&	GetScript() const;

private:

friend class MessageBuffer;

	MESSAGE_STRUC()
	{
		scriptno = 0;
		caller = NULL;
		target = NULL;
		callee = NULL;
		decisionhandler = NULL;
		priority = GAP;
		timeout = 0;
		visibility = VIS_1;
		blockchatter = FALSE;
		messagetype = MSG_NOMSG;
	}

};

typedef struct	RADIOMESSAGE
{
	mobileitem	*caller;
	mobileitem	*callee;
	mobileitem	*target;
	mobileitem	*target2;
	SLong		samplelength;
	SLong		distance;
	SWord		bearing;
	SWord		pitch;
	SLong		relheight;
	Bool		isPlaying;
	SWord		VolScale;
	VoiceType	theVoice;
	SLong		speed;
	SLong		realheight;
	UWord		theFrequency;
	SWord		heading;
	bool		usedigits;

	UByteP			PlayQueue;
	TargetIndexes	TargetStuff;
	Bool			isAudio;
	PhraseBuffer	*messbuffptr;
	UByte			IsExcited;
	UByte			randomvoice;
	Bool			TextNum;
	SWord			fakeplaytime;

	ULong			masterrandom;


	SLong			samplesize;
	SWord			nophrases;
	SampListType	phraselist[MaxPhrases];
	UByteP			sampleptr;
	RADIOMESSAGE	*next;

	PhraseTables	thePhrase;

	Bool	InitROL();
	void	AddSample(UByteP,int,int);
	Bool	BuildMessageAsSamples();
	void	AddPhrase(int);

	int		Random(int	numbits);

	Bool	FiddleROL();

	void	StripIsPlayer(UWordP&);
	void	StripCaller(UWordP&);
	void	DodgyRandomFix();



public:	
	RADIOMESSAGE(RADIOMESSAGE*&,ItemPtr,ItemPtr,ItemPtr,SWord,const TargetIndexes&,PhraseBuffer*,VoiceType,const bool&);

	void	MainStrip(UWordP&);
}
RadioMessage,*RadioMessageP;

typedef struct	SECTORNAME
{
	UWord	prefix;
	UWord	name;
	UWord	postfix;
}
SectorName,*SectorNameP;

struct	SNFileType
{
	fileblock	*theblock;
  	SectorNameP	PlaceNames;
	SLong		noelements;
};

struct	ScriptFileType
{
	fileblock	*theblock;
  	ULongP		ScriptTable;

	fileblock*	voiceBlock;
	ULongP		voicePtr;
};


#ifndef	NDEBUG

#define AFX_CDECL __cdecl
typedef char CHAR;
#define CONST               const
typedef CONST CHAR *LPCSTR, *PCSTR;
typedef LPCSTR LPCTSTR;
void AFX_CDECL AfxTrace(LPCTSTR lpszFormat, ...);

#endif

#define	MaxPilots	64

class	RadioChatter
{
	RadioSampleRec	radiosamples[MaxSamples][VOICE_MAX];
	RadioMessageP	RootMessPtr;
	SNFileType		theSectors;
	PhraseTables	lastPhrase;
	Bool			RelativeToPilot;
 	SWord			MessageCount;

	SLong			timesincelast;
	SLong			timesincestart;

	ScriptFileType	theScripts;

	SLong			windHeightSet;
	SLong			windSpeedSet;

	Bool			DigRange;
	bool			hipriSet;
	bool			lockout;

	bool			useAltitude;
	bool			in3D;

	SWord			randomvoice[MaxPilots];

	bool			samplesAllowed;

	ULong			ThrowOutMask[VOICE_SUPERMAX];

public:
	CON		RadioChatter();
	DES		~RadioChatter();

	ViewPoint*	View_Point;

	UByte			voicechoiceFAC;
	UByte			voicechoiceTOWER;
	UByte			voicechoiceV2;

	UByte	phraseused[2000];
	ULong	totmess;
	ULong	phrase_groundcontroller;

#ifndef	NDEBUG
	bool		damageMessage;
#endif

	void	Init();

	void	ExpandLocation(PhraseBuffer&,ULong);
	void	ExpandMessage(PhraseBuffer&,int,UWord&,const TargetIndexes&,ItemPtr,ItemPtr trg=NULL,ItemPtr callee=NULL);
	void	ExpandMessage(PhraseBuffer&,const MESSAGE_STRUC&);
	void	ExpandCallsign(PhraseBuffer&,ItemPtr,const VoiceType&);
	void	ExpandPlacename(PhraseBuffer&,ItemPtr);
	void	ExpandPlacename(PhraseBuffer&	phbuf, UWord place);
	ULong	PhraseToResource(SLong);

	void	PlayMessage(const MESSAGE_STRUC&,SLong vol=128,bool isChatter=false);
	void	ProcessMessages(SLong);
	Bool	TimeOut();
	const MESSAGE_STRUC&	TriggerMsg(const MESSAGE_STRUC&);

	void	ProcessVoice(const MESSAGE_STRUC&);

	void	PlayAll();

	void	Enter3D(bool);

	void	SetUpRandomVoices();

	static	UWord	GetPlaceNum(Coords3D* WPtr,int maxnum=40*64);

	void	ClearMessages(MsgType);
	void	ClearMessages(MsgPriority);
	void	ClearMessages(MsgType,ItemPtr);

	int		MsgInQ();

	void	GetPlaceDesc(Coords3D&,SLong&,SLong&,SLong&);
	UWord	GetPlaceUID(Coords3D&);
	void	GetRelative(SLong,SLong&,SLong&);
	SLong	GetUIDPhrase(SLong);

	bool	MessageFinished();
	void	PlayMessage(UWord*,VoiceType);
	void	SpeakPhrase(RadioMessageP,int);

	void	GetLocationString(CString&,ULong);
	VoiceType	GetVoice(const ScriptTables&, const VoiceType&);

	void	ScanScript(const MESSAGE_STRUC&);

	ULong	PanelPhraseToResource(SLong);

	void	ClearOldMessage();




private:
	RadioMessageP	CreateMessage(ItemPtr,ItemPtr,ItemPtr,UWord,const TargetIndexes&,VoiceType,PhraseBuffer* fbuffp=NULL,SWord vol=128,VoiceState voxstate=VOXSTATE_NORMAL);
	void			ComposeSample(RadioMessageP,int);
	void			DecomposeScript(RadioMessageP,int);
	void			Clear();
	RadioSampleRec	*LoadSample(RadioMessageP,int,int&,int&);
	SectorNameP		GetPlaceName(ItemPtr);
	SectorNameP		GetPlaceName(UWord);
	SectorNameP		LoadSectorNames(SLong);
	void			Message_DecomposeScript(RadioMessageP,int);
	UWordP			GetScript(SLong,RadioMessageP,PhraseTables&);
	void			ComposeDigitNumber(RadioMessageP,SLong,SWord nodigits=0);
	
	SectorNameP		GetFakePlaceName();
	void			ComposeFakeDigitNumber(RadioMessageP,SLong,SWord nodigits=0);
	void			ComposeFakeSample(RadioMessageP,PhraseTables&);
	RadioOnz*		PhraseFactors(int);
	SLong			GetPlaceBase(SLong);

	SLong	AircraftType(RadioMessageP,ItemBasePtr aci);
	SLong	SquadronName(AirStrucPtr);
	SLong	SquadronSectionColour(AirStrucPtr);
	SLong	SquadronSectionNumber(AirStrucPtr);
	void	WindBearingNo(RadioMessageP,bool);
	void	HdgOClock(RadioMessageP);
	void	Num_Height(RadioMessageP,SLong);
	void	Num_Place(RadioMessageP,ItemPtr);
	void	Num_Vector(RadioMessageP,ItemPtr);
	void	Height(RadioMessageP, RadioOnz*);
	void	Airfields(RadioMessageP,ItemPtr);
	void	LargeRanges(RadioMessageP);
	void	SmallRanges(RadioMessageP,bool&);
	void	Gen_LargeRanges(RadioMessageP,RadioOnz*);
	void	Gen_SmallRanges(RadioMessageP,RadioOnz*);
	void	ForceSize(RadioMessageP,SLong);
	void	Subject_GUnit(RadioMessageP,ItemPtr);
	SLong	SquadronNumber(RadioMessageP,ItemBasePtr aci);
	SLong	GetForceSize(RadioMessageP);
	void	SayRaidID(RadioMessageP,ItemPtr primary,ItemPtr secondary=NULL);

	void	ONE_AIRCRAFT(RadioMessageP);
	void	SUBJECT_GSQUADRAF(RadioMessageP,AirStrucPtr);
	void	SUBJECT_GWINGRAF(RadioMessageP,AirStrucPtr);
	void	SUBJECT_GLW(RadioMessageP,AirStrucPtr);
	void	SUBJECT_GRAF(RadioMessageP,AirStrucPtr);
	void	SUBJECT_GL(RadioMessageP,AirStrucPtr);
	void	SUBJECT_GFLIGHTRAF(RadioMessageP,AirStrucPtr);
	void	SUBJECT_GSECTIONRAF(RadioMessageP,AirStrucPtr);
	void	PLURAL_AIRCRAFT(RadioMessageP);
	void	SUBJECT_G(RadioMessageP,AirStrucPtr);
	void	SUBJECT_GSQUADLW(RadioMessageP,AirStrucPtr);
	void	DISTUNITS(RadioMessageP,bool);
	void	FIFTIES(RadioMessageP,SLong);
	void	HDGCARDINAL(RadioMessageP,SLong);
	void	NUMBER(RadioMessageP,int);
	void	SQUADNUMBERSHORT(RadioMessageP,ItemBasePtr);
	void	TENS(RadioMessageP,SLong);
	void	THOUSANDUNITS(RadioMessageP);
	void	VOLUMEUNITS(RadioMessageP);
	void	SUBJECT_SN(RadioMessageP,AirStrucPtr);
	void	SUBJECT_GSN(RadioMessageP, AirStrucPtr);
	void	SUBJECT_GSQUAD(RadioMessageP,AirStrucPtr);

	void	CALLEE_SN(RadioMessageP);
	void	CALLEE_S(RadioMessageP);
	void	CALLEE_GFLIGHTRAF(RadioMessageP);
	void	CALLER_GFLIGHTRAF(RadioMessageP);
	void	GROUNDCONTROLLERLW(RadioMessageP);
	void	GROUNDCONTROLLERRAF(RadioMessageP);
	void	CALLEE_GFIGHTERS(RadioMessageP);
	void	ONE_AIRCRAFT_EXCLAIM(RadioMessageP);
	void	PLACENAMES(RadioMessageP,ItemPtr,bool sayRange=true);
	void	TRG_RELHEIGHT(RadioMessageP);
	void	TRG_DESC_ESTIMATE(RadioMessageP);
	void	USER_DEFINED(RadioMessageP);
	void	FIGHTERSABOVE(RadioMessageP);
	void	WATCHFORESCORT(RadioMessageP);
	void	GUSTTYPE(RadioMessageP);
	void	BANDITSEX(RadioMessageP);
	void	CALLER_GSECTIONRAF(RadioMessageP);
	void	BEARINGS(RadioMessageP);
	void	BAREBEARINGS(RadioMessageP);
	void	TRG_HEIGHT(RadioMessageP);
	void	FUELLEVEL(RadioMessageP);
	void	TRG_RANGE(RadioMessageP);
	void	TRG_HDGCARDINAL(RadioMessageP);
	void	CALLER_HDGOCLOCK(RadioMessageP);
	void	TRG_NUM_ESTIMATE(RadioMessageP);
	void	RAID_ID(RadioMessageP);
	void	CALLEE_GSN(RadioMessageP);
	void	USER_NAMES(RadioMessageP,ItemPtr);
	void	CALLEE_GSQUAD(RadioMessageP);
	void	CALLER_GL(RadioMessageP);
	void	CALLER_GSQUAD(RadioMessageP);
	void	CALLER_GSQUADRAF(RadioMessageP);
	void	CALLER_GWINGRAF(RadioMessageP);
	void	CALLER_GSN(RadioMessageP);
	void	CALLER_SN(RadioMessageP);
	void	COMMSCALLER_SN(RadioMessageP);
	void	TRG_GSN(RadioMessageP);
	void	CALLEE_SQUADNUMBERSHORT(RadioMessageP);
	void	CALLEE_SQUADNUMBERLONG(RadioMessageP);
	void	SQUADNUMBERLONG(RadioMessageP);
	void	PATROL_PLACE(RadioMessageP);
	void	TRG_PLACE(RadioMessageP);
	void	COMMSTARGET(RadioMessageP);
	void	COMMS(RadioMessageP);
	void	CALLER_PLACE(RadioMessageP);
	void	TRG_NEAR(RadioMessageP);
	void	TRG_AC(RadioMessageP);
	void	TRG_1AC(RadioMessageP);
	void	TRG_BOMBERACS(RadioMessageP);
	void	TRG_BOMBER2ACS(RadioMessageP);
	void	TRG_BOMBERAC(RadioMessageP);
	void	SURFACEWINDBEARINGNO(RadioMessageP);
	void	ALTWINDBEARINGNO(RadioMessageP);
	void	WINDSPEED(RadioMessageP);
	void	AREANAMES(RadioMessageP,ItemPtr,bool sayRange=true);

	void	CALLEE_GL(RadioMessageP);
	void	CALLEE_GSECTIONRAF(RadioMessageP);
	void	CALLEE_GSQUADRAF(RadioMessageP);
	void	CALLEE_GWINGRAF(RadioMessageP);

	void	FIGHTERSCLOSE(RadioMessageP);
	void	HEIGHTUNITS(RadioMessageP);
	void	TRG_ANGELS(RadioMessageP);
	void	MY_HDGCARDINAL(RadioMessageP);
	void	TRG_RELCARDINAL(RadioMessageP);
	void	MY_RELCARDINAL(RadioMessageP);
	void	NUM_HDGOCLOCK(RadioMessageP);
	void	CALLEE_GS(RadioMessageP);
	void	TRG_GL(RadioMessageP);
	void	CALLER_NEAR(RadioMessageP);
	void	TRG_MANYAC(RadioMessageP);
	void	TRG_BOMBER2AC(RadioMessageP);
	void	FIGHTERESCORT(RadioMessageP);
	void	TRG_SPEED(RadioMessageP);
	void	TRG_VECTOR(RadioMessageP);



#ifndef	NDEBUG
public:
	RadioChatter& AfxTrace(char* s,int msg)	
	{
		UWord cw=GETFPCW();
#ifdef CHATTERTRACE
		::AfxTrace("Adding: %08x: %s\n",msg,s);
#endif
		SETFPCW(cw);
		return *this;
	}
#endif
};

extern	RadioChatter	_Radio;

#ifndef	NDEBUG
#define	TriggerMsg(param) AfxTrace(#param,_Radio.totmess).TriggerMsg(param)	
#endif

#endif

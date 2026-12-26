#ifndef	COMMS_Included
#define	COMMS_Included

#define	DEFAULT_COMMS 0

#define	CHOPPACKETSIZE 500

struct H2HPlayerInfo
{
	ULong	dpid;
	char	name[60];
	char	squadron;
	char	position;
	char	dialogue[100];
	SWord	status;
	SWord	kills;
	SWord	deaths;
	SWord	assists;
	ULong	MyTeam;
};
#if defined(BOB_LINUX)
inline int BobH2HSq(const H2HPlayerInfo& p) { return p.squadron == (char)-1 ? -1 : (int)(unsigned char)p.squadron; }
#endif

typedef struct Generic GENERIC;
typedef struct Generic* LPGENERIC;

struct Generic
{
	ULong	PacketID;	
	ULong	PlayerID;
	ULong	Slot;
};

typedef struct _uiplayerdata UIPLAYERDATA;
typedef struct _uiplayerdata* PUIPLAYERDATA;
struct _uiplayerdata : public Generic
{
	H2HPlayerInfo playerinfo;
};

typedef struct _initinfo INITINFO;
typedef struct _initinfo* PINITINFO;

struct _initinfo : Generic
{
	char	Name[21];
	ULong	ID;
};

typedef struct _password PASSWORDPACK;
typedef struct _password* LPPASSWORDPACK;

struct _password : Generic
{
	char	name[PLAYERNAMELEN];
	char	pword[PASSWORDNAMELEN];
};

typedef struct _slotpos SLOTPOSPACK;
typedef struct _slotpos* LPSLOTPOSPACK;

struct _slotpos : Generic
{
	char	squadron;
	char	position;
};

typedef struct _gamedetails GAMEDETAILS;
typedef struct _gamedetails* LPGAMEDETAILS;

struct _gamedetails : Generic
{
	UByte	DataRate;
	UByte	GameType;
	UByte	GameIndex;
	char	GameName[SESSIONNAMELEN];
};

#define CSSIZE 1134

typedef struct _csquickstruc CSQUICKSTRUC;
typedef struct _csquickstruc* LPCSQUICKSTRUC;

struct _csquickstruc : Generic
{
	ULong	newmissionnum;
	char	csquick[CHOPPACKETSIZE];
};

typedef struct _savegamep SAVEGAMEPACKET;
typedef struct _savegamep* LPSAVEGAMEPACKET;

struct _savegamep : Generic
{
	ULong	index;
	ULong	size;
	char	data[CHOPPACKETSIZE];
};

typedef struct _csstrucpart CSSTRUCPART;
typedef struct _csstrucpart* LPCSSTRUCPART;

struct _csstrucpart : Generic
{
	ULong	index;
	ULong	size;
	ULong	newmissionnum;
	char	data[CHOPPACKETSIZE];
};

#define COMMSRADIOMESSAGELEN 64

typedef struct _messages MESSAGEPACKET;
typedef struct _messages* LPMESSAGEPACKET;

struct _messages : Generic
{
	char	messages[NUMRADIOMESSAGES+1][COMMSRADIOMESSAGELEN];
};

typedef struct _prefs_data UIPREFSDATA;
typedef struct _prefs_data* PUIPREFSDATA;

struct _prefs_data : Generic
{
	FlightDifficultyField	flightdifficulty;
	GameDifficultyField	gamedifficulty;
	TargetSize targetsize;
	SWord	autopilotskillLW;
	SWord	autopilotskillRAF;
	bool	GEffects;
	bool	InjuryEffects;
	bool	WhiteOuts;
	bool	ACNames;
	bool	Clouds;
};

#define CONDSSIZE 131

typedef struct _miss_conds_packet CONDITIONSDATA;
typedef struct _miss_conds_packet* LPCONDITIONSDATA;

struct _miss_conds_packet : Generic
{
	char	conds[CONDSSIZE];
};

typedef struct _gamestuff GAMESTUFF;
typedef struct _gamestuff* LPGAMESTUFF;

struct _gamestuff : Generic
{
	bool 	pwordOK;
	ULong	newslot;
	ULong	groupID;
	ULong	aggID;
};

typedef struct _chat_dialogue CHATDIALOGUE;
typedef struct _chat_dialogue* LPCHATDIALOGUE;

struct _chat_dialogue : Generic
{
	char	chat[64];
};

enum PacketCodes {
	PID_PLAYERUPDATE,
	PID_IMHERE,
	PID_PLAYERQUIT,
	PID_MESSAGE,
 	PID_DATAREQUEST,
	PID_STATUSCHANGE,
	PID_PREFSDATA,
	PID_FLYNOW,
	PID_IAMIN,
	PID_PASSWORD,
	PID_VISITORUPDATE,
	PID_NEEDRESYNC,
	PID_PREFSREQUEST,
	PID_BFIELDREQUEST,
	PID_SLOTREQUEST,
	PID_SLOTINFOUPDATE,
	PID_GAMEDETAILSREQUEST,
	PID_GAMEDETAILSINFO,
	PID_PLAYERINFOREQUEST,
	PID_RESYNC,
	PID_PASSWORDVALID,
	PID_CSQUICKREQUEST,
	PID_HEX16,
	PID_HEX17,
	PID_ACDATA,
	PID_ACANIM,
	PID_MOBDATA,
	PID_MOBANIM,
	PID_MESSAGES,
	PID_MESSAGESREQUEST,
	PID_GOTWORLD,
	PID_BFIELDPACKETIDENT,
	PID_MISSCONDSREQUEST,
	PID_MISSIONCONDITIONS,
	PID_SAVEGAME,
	PID_SAVEGAMEBINARY,
	PID_READYWORLD,
	PID_RESTARTWORLDSYNC,
	PID_GUESTLEAVING,
	PID_NUMDEADBLOCKS,
	PID_DEADBLOCKDATA,
	PID_HOSTLEAVING,
	PID_SINGLEPILOTSTATUS,
	PID_ALLPILOTSSTATUS,
	PID_CAMPAIGNSTRUC,
	PID_CAMPAIGNSTRUCBINARY,
	PID_RANDREQUEST,
	PID_AAAPACKET,
	PID_RANDOMLIST,
	PID_PLAYERDIALOGUE,
	PID_UNIQUEID,
	PID_WORLDINFO,
	PID_CSSTRUCINIT,
	PID_CSSTRUCNEW,
	PID_CSSTRUCBINARY,
	PID_ITEMDATA,
	PID_ITEMANIM,
	PID_NUMACANIMS,
	PID_NUMMOBANIMS,
	PID_NUMITEMANIMS,
	PID_IDREQUEST,
	PID_ACARRAY,
	PID_PLAYERLETSGO,
	PID_HOSTLETSGO
};

#endif

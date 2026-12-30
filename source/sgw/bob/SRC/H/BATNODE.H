#if defined(BOB_LINUX)
#include	"ENUMBITS.M"
#endif

struct	TeamDef;
struct	SuperBattleNode;
struct	SuperBattleNode
{
	struct	IntraLink
	{
		enum	TerrainType {
			ATTACKEASY=1024-30,
			ATTACKADV=1024-10,
			NOADV=1024,
			DEFENDADV=1024+10,
			DEFENDEASY=1024+30,
			TERRAINFLAGS=-2048,
			TANKSHIDE=2048,
			TANKSLOST=4096,
			INITFORCE=32768

		};
		TerrainType	terrain;
		int	TerrainAdvantage() {return int(terrain &~TERRAINFLAGS)-NOADV;}
		FileNum		waitreinforcehere,
					attackmain,
					defendmain,
					retreatfromhere;
		UniqueID	uid;
		TeamDef*	occupier;
	};
	struct	InterLink
	{
		UniqueID	uid;
		FileNum		homeapproach,homeretreat,
					awayapproach,awayretreat;
		int		redtransportmethodname;
	};
	struct	FlankLink
	{
		enum	NonLinks {	ALL_LINKS_GOOD=0,
			NOT_OL=1,	NOT_OR=2,	NOT_OUT=3,
			NOT_ML=4,	NOT_MR=8,	NOT_MID=12,
			NOT_IL=16,	NOT_IR=32,	NOT_IN=48,
			NOT_LEFT=21,NOT_RIGHT=42,NOT_LINKED=63
		};
		UniqueID	left,right;
		NonLinks	nonlinks;
		SuperBattleNode		*leftnode,*rightnode;
	};

	UniqueID	mainuid;int	mainids;
	FlankLink	flanks;
	IntraLink	in,out;
	InterLink	innerlink;
	TeamDef*	occupier;
	SuperBattleNode	*innode,*firstoutnode;
};

BITABLE(SuperBattleNode::FlankLink::NonLinks);
BITABLE(SuperBattleNode::IntraLink::TerrainType);


struct	TeamDef
{
enum	Team {HOME,AWAY};

enum	ForceType {TROOPSONLY,MORTAR,MORTARTRUCK,TANKS,ARTILLARY,MAXFORCETYPES,MAXFORCENAMES};
enum	Action {	STAY_HERE,
					TELEPORT,
					LOSE_FORCE,
					MERGE_FORCE,
					MOVE_FORWARD,
					ATTACK,
					RETREAT,
					RETREAT_UNDER_FIRE,
					DEFEND_ATTACK,
					WAIT_REINFORCE,
					MOVE_REINFORCE,
					MOVE_TOATTACK=MOVE_REINFORCE,
					STAY_BIGGUNS,
					NEW_FORCE
				};
	SWord			strength;
 	Team			team;
	int				forcename;
	ForceType		forcetype;
	Action			action;
	Action			namedaction;
	enum			{LEFTFLANKFRIEND=0x10000,LEFTFLANKENEMY=0x20000,RIGHTFLANKFRIEND=0x40000,RIGHTFLANKENEMY=0x80000,REARGUNFRIEND=0x100000,REARGUNENEMY=0x200000};
	int				advantagepriority;
	UniqueID		location,nextlocation;
	enum	{MAX_LOSSES=16};
	UWord			lastlosses;
	UWord			lastlostforces;
	SuperBattleNode	*node,*nextnode;
	void	DiagnosticOutput(char*);
};


struct	BattleStruct
{
	bool	NextAttackDecisions();
	bool	PostAttackDecisions();
	bool	SetupFirstDay(Nationality hometeam,int homestrength,int awaystrength);
	bool	NewSetupFirstDay(const int* hometeamnames,const int* awayteamnames,int homestrength,int awaystrength);
	static	bool	NextAttackDecision(TeamDef* team);
	static	bool	PostAttackDecision(TeamDef* team);
	static	bool	PostMoveDecision(TeamDef* team);
	bool	BattleField(int teamnum,FileNum& fil,UniqueID& src,UniqueID& trg,int& mainforce,int& extraforce);
	enum	{MAXNODES=60,MAXTEAMS=32};
	SuperBattleNode	nodelist[MAXNODES];
	SuperBattleNode* homenodes;
	SuperBattleNode* awaynodes;

	TeamDef		teamlist[MAXTEAMS];
	int	usednodes,
		usedteams;
	int		LoadBattleNodes(FileNum f);
	void	LinkBattleNodes();
	void	LinkTeams();
	bool useFAC;
	TeamDef*	FindTeamAtLocation(UniqueID u);
	int			FindLocationDescription(UniqueID u);
	int faccallsign;
};

	
struct	SuperBattleDesc
{

	enum	{MAXNODES=BattleStruct::MAXNODES};
	struct
	{
		char*	filename;
		char*   equatename;
		char*	linenum;
	}	names;
	struct	Header
	{
		UniqueID	awayreinforceleft,
					homereinforceleft;
	}	header;
	SuperBattleNode	nodelist[MAXNODES];
};

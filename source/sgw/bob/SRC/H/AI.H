#ifndef	AI_Included
#define	AI_Included
#ifndef	__BCPLUSPLUS__
enum	PhraseTables : int;
enum	ScriptTables : int;
enum	MsgType : int;
#else
typedef	int	PhraseTables,ScriptTables,MsgType;
#endif

#define	DEFAULT_AI 0
#define	FRAMES_PER_SPOT 5

class	AirStruc;
class	ArtInt;
class	MESSAGE_STRUC;
class	DecisionAI
{
public:
struct	OptionRef
{
	PhraseTables	optionmsg;
	DecisionAI**	airesult;
	int	saidmsg;
};
	bool	UserMsgDecision(AirStrucPtr callee,ItemBasePtr trg,
		AirStrucPtr caller,ArtInt* artint,MESSAGE_STRUC* PriorityMessage);
	virtual OptionRef*	GetMsgOptions()=0;
	virtual	bool
		AutoMsgDecision(AirStrucPtr callee,ItemBasePtr trg,
		AirStrucPtr caller,ArtInt* artint,MESSAGE_STRUC* PriorityMessage=NULL)=0;
    #ifndef	__BCPLUSPLUS__
	PhraseTables GetDefaultPhrase(AirStrucPtr callee,ItemBasePtr trg);
    #endif
	enum	{OPTIONTABLEMAX=100};
	static DecisionAI* optiontable[OPTIONTABLEMAX];
	static int optiontablemax;
	int		optionnumber;
	DecisionAI()	{optiontable[optionnumber=++optiontablemax]=this;}
};



class	ArtInt
{
	friend	struct	AcArrayItterator;
	friend 	class	TrgListProc;
	friend	class	Replay;
	friend	class	DPlay;
	friend	class	Inst3d;
	friend 	class	AirStruc;
	friend 	class	MoveAirStruc;
	friend	struct	SleepList;
	int		spotcount;
protected:
	enum	{ACARRAYSIZE = 128,	MEMBERLISTSIZE = 4,	COLLIDECHECKLISTSIZE = 16,	COLLIDEAGAINSTLISTSIZE = 32};
	static	AirStruc*	ACArray[ACARRAYSIZE];
	static	AirStrucPtr	MemberList[MEMBERLISTSIZE];
	static	float		Dist2List[MEMBERLISTSIZE];

	static	AirStrucPtr	CollideCheckList[COLLIDECHECKLISTSIZE];
	static	AirStrucPtr	CollideAgainstList[COLLIDEAGAINSTLISTSIZE];
protected:
	int		gunstimer;
	enum	tGroupLevel {GROUP_LONER, GROUP_ELEMENT, GROUP_FLIGHT, GROUP_SQUADRON};
	enum	UnitSize {UNIT_VOID,	UNIT_RAF_WING,	  UNIT_RAF_SQUADRON, UNIT_RAF_FLIGHT,   UNIT_RAF_SECTION, UNIT_RAF_SINGLE,
			   UNIT_LUF_GESCHWADER, UNIT_LUF_GRUPPEN, UNIT_LUF_STAFFEL,	 UNIT_LUF_SCHWARME, UNIT_LUF_ROTTE,	  UNIT_LUF_SINGLE};
public:
	int		exittimer;
	DecisionAI*	blocking;
	ArtInt()	{blocking=NULL;}
	ViewPoint*	View_Point;
	int		ACArrayInd;
	int		MemberListInd;
	int		CollideListInd;
	UniqueID	GetSecondarySpotter(Coords3D& trg,UniqueID primary,int slot);
	UniqueID	GetSecondarySpotter(Coords3D& trg,UniqueID primary);
	int		GroundVisible(Coords3D& trg,int* failedspotter);
	int		GroundVisible(ItemPtr trg,int* failedspotter)	{return  GroundVisible(trg->World,failedspotter);}
	int		GroundVisible(ItemPtr trg)	{int dummy;return GroundVisible(trg,&dummy);}
	bool	Add(AirStruc*);
	bool	Remove(AirStruc*);
	bool	Visible(AirStruc*,AirStruc*);
	bool	Seen(AirStruc*	eye,AirStruc*	trg);
	void	VisibleCheck();
	void	CollisionCheck();
	void	MakeCollisionLists();
	void	CollisionAvoidance(AirStrucPtr ac1, AirStrucPtr ac2);
	void	ArtInt::VisibleAcCheck();
	void	ArtInt::MakeMemberList(AirStrucPtr ac);
	void	ArtInt::AddToMemberList(AirStrucPtr eye, AirStrucPtr ac, float dist2);
	void	ArtInt::VisibleAAACheck();
	bool	ArtInt::AlertFighters(AirStruc* eye,AirStruc* trg, AirStruc* friendlythatneedshelp);
	void ArtInt::InterceptRangeFromTo(AirStruc* from, AirStruc* to);
	SLong ArtInt::RangeFromTo(AirStruc* from, AirStruc* to);
	void ArtInt::ResetUnfriendly();
	bool ArtInt::LeaveTopCover(AirStruc* caller, AirStruc* trg);
 	bool ArtInt::EngageFormation(AirStrucPtr caller, AirStrucPtr trg);
 	bool ArtInt::EngageTrg(AirStrucPtr caller, AirStrucPtr trg);
 	bool ArtInt::MeBombersYouFighters(AirStrucPtr caller, AirStrucPtr trg);
 	bool ArtInt::MeFightersYouBombers(AirStrucPtr caller, AirStrucPtr trg);

	tGroupLevel ArtInt::GroupLevel(AirStruc* caller);
	tGroupLevel ArtInt::GroupLevelNotInFormation(AirStruc* caller);

	void	ArtInt::SetUpRemainderOfGroupToEngage(AirStruc* caller,AirStruc* trg,MANOEUVRE manoeuvre,ANGLES desiredhdg,ANGLES  desiredpitch, bool TRUE);

	AirStruc* FindEscort(AirStruc* caller);
    #ifndef __BCPLUSPLUS__
	ScriptTables BreakCall(AirStrucPtr caller, AirStrucPtr callee, AirStrucPtr agg);
	#endif
	void	DefensiveSplit(AirStruc* caller,AirStruc* trg, ANGLES leftpitch,ANGLES rightpitch);
	bool	ChooseManoeuvre(AirStruc* caller,AirStruc* trg, bool newspot);
#ifndef     __BCPLUSPLUS__
	MESSAGE_STRUC	ChooseBanditRelMsg(MsgType mtype, AirStruc* caller,AirStruc* trg, AirStruc* callee, bool newspot);
	MESSAGE_STRUC	ChooseBanditOnTailMsg(MsgType mtype, AirStruc* caller,AirStruc* trg, AirStruc* callee, bool newspot);
	MESSAGE_STRUC	ChooseBanditHeadOnMsg(MsgType mtype, AirStruc* caller,AirStruc* trg, AirStruc* callee, bool newspot);
#endif
	bool		EngageAppropriate(AirStruc* caller,AirStruc* trg);

	bool CallerOnRight(AirStruc* ac,AirStruc* trg);
	void SwitchCallerToLeft(AirStruc*& caller, AirStruc*& callee);

	void FindGroupAndLeader2(AirStruc*& caller, AirStruc*& caller2,tGroupLevel& group);

	ANGLES HdgIntFromTo(AirStruc* ac,AirStruc* trg);
	bool	ArtInt::TargetOnCallerTail(AirStruc*  caller,AirStruc*  trg,ANGLES angle);

	bool	ArtInt::TargetFacingCaller(AirStruc*  caller,AirStruc*  trg,ANGLES angle);
	AirStrucPtr	ArtInt::SetFollowerEngage(AirStrucPtr eye,AirStrucPtr trg,MANOEUVRE  manoeuvre,ANGLES desiredhdg,ANGLES  desiredpitch, bool surprised);

	bool	SpottedUnfriendly(AirStruc* eye,AirStruc* trg);
	ScriptTables ChooseSpottedScript(AirStrucPtr caller, AirStrucPtr trg);
	bool	AttackSpareInLeadersGroup(AirStruc* eye);

	void	ArtInt::SetEngage(AirStrucPtr eye,AirStrucPtr trg,MANOEUVRE manoeuvre,ANGLES   desiredhdg,ANGLES   desiredpitch, bool surprised);
	void	ArtInt::PrepareForCombat(AirStrucPtr caller);

	int		CountFormationSize(AirStrucPtr);
	int		CountSquadronSize(AirStrucPtr);
	int		GuessFormationSize(AirStrucPtr,AirStrucPtr);
	bool	SameFlight(AirStrucPtr a,AirStrucPtr b);
	void	SetPreEngage(AirStrucPtr eye,AirStrucPtr trg);
	AirStrucPtr	SetFollowerPreEngage(AirStrucPtr eye,AirStrucPtr trg);
	AirStrucPtr	SetFlightPreEngage(AirStrucPtr eye,AirStrucPtr trg);
	AirStrucPtr	SetFollowerWhoCanEngage(AirStrucPtr eye,AirStrucPtr trg);
	AirStrucPtr	SetFlightWhoCanEngage(AirStrucPtr eye,AirStrucPtr trg);
	AirStrucPtr	nextfl(AirStrucPtr trg,bool unassigned=TRUE);
	AirStrucPtr	nextfol(AirStrucPtr trg,bool unassigned=TRUE);
	bool	AircraftAreClose(AirStrucPtr trg, AirStrucPtr foll);

	void	AllBreakOff(AirStrucPtr leadac);
	void	BreakOff(AirStrucPtr ac);
	void	AllEngage(AirStrucPtr leadac);
	void	ClearFollowerFormation(AirStrucPtr	eye);
	void	CleanUp();
	void	PlayerHitConvoy(FormationItemPtr);
	bool	OkToAccel();
	bool	PersonalThreat(AirStrucPtr trg,AirStrucPtr agg, bool process=FALSE);
	void	PersonalThreatMsg(AirStrucPtr trg,AirStrucPtr agg);
	MANOEUVRE ChooseEvasiveManoeuvre(AirStrucPtr trg, AirStrucPtr agg);
	void	DisEngageAll(AirStruc* caller, MESSAGE_STRUC* prioritymessage);	
	void	AllChangeMovecode(AirStrucPtr leadac, AirStrucPtr trg, AutoMoveCodeTypeSelect movecode);
	AirStrucPtr SplitUnit(AirStrucPtr ac, UnitSize& unitsize);
	AirStrucPtr FindTailie(AirStrucPtr ac);
	bool	CanAttackType(AirStrucPtr ac, AirStrucPtr trg);
		
	bool	SendMsgAndCall(const MESSAGE_STRUC& msg,DecisionAI* processor);
	void	ArtInt::ExpandMigs(AirStrucPtr placeholder);
	void	ArtInt::ReallyExpandMigs(AirStrucPtr placeholder);

};
extern	ArtInt	Art_Int;

struct	AcArrayItterator
{
	AirStrucPtr		THISTHIS;
	AirStrucPtr*	THISTHIS2;
	int	index;
	AcArrayItterator()	
	{index=-1;THISTHIS2=Art_Int.ACArray-1;THISTHIS=NULL;}
	bool	Next()
	{	
		index++;
		THISTHIS2++;
		if (index<ArtInt::ACARRAYSIZE)
		{
			THISTHIS=*THISTHIS2;
			return true;
		}
		else
		{
			THISTHIS=NULL;
			return false;
		}
	}
	operator bool()	{return THISTHIS!=NULL;}
	operator int()	{return THISTHIS!=NULL;}
	operator AirStrucPtr()	{return THISTHIS;}
	AirStrucPtr operator->()	{return THISTHIS;}
};



#define	EXTERNAI(name,trgtype)	extern	DecisionAI*	name;

#define	DECISIONAI(name,trgtype)										\
class	trgtype##_##name##_AI:public ArtInt							 \
{																		  \
public:																	   \
  bool	name(AirStrucPtr eye,trgtype trg,AirStrucPtr sender,				\
					DecisionAI* currdecision,MESSAGE_STRUC* PM);			 \
};																			  \
class	trgtype##_##name:public	DecisionAI								 \
{																			  \
	static OptionRef opts[];													   \
public:																			\
	OptionRef*	GetMsgOptions() {return opts;}										 \
	bool	AutoMsgDecision(AirStrucPtr eye,ItemBasePtr trg,					  \
					AirStrucPtr sender,ArtInt* artint,MESSAGE_STRUC* PM)							   \
	{	return	((trgtype##_##name##_AI*)artint)->name(							\
							eye,(trgtype)*trg,sender,this,PM);}						 \
};																					  \
EXTERNAI(name,trgtype)


#define	OPTIONAI(name,trgtype)											\
class	trgtype##_##name##_AI:public ArtInt							 \
{																		  \
public:																	   \
  bool	name(AirStrucPtr eye,trgtype trg,AirStrucPtr sender,				\
					DecisionAI* currdecision,MESSAGE_STRUC* PM);			 \
};																			  \
class	trgtype##_##name:public	DecisionAI								 \
{																			  \
public:																			\
	OptionRef*	GetMsgOptions() {return NULL;}										 \
	bool	AutoMsgDecision(AirStrucPtr eye,ItemBasePtr trg,					  \
					AirStrucPtr sender,ArtInt* artint,MESSAGE_STRUC* PM)		   \
	{	return	((trgtype##_##name##_AI*)artint)->name(							\
							eye,(trgtype)*trg,sender,this,PM);}						 \
};																					  \
EXTERNAI(name,trgtype)

#define	TABLEAI(name,trgtype)							 \
DecisionAI::OptionRef	trgtype##_##name::opts[]	=

#define	INSTANCEAI(name,trgtype,...)							 \
trgtype##_##name	trgtype##_inst_##name;							  \
DecisionAI*	name=	&trgtype##_inst_##name;								\
bool	trgtype##_##name##_AI::name(AirStrucPtr callee,trgtype trg,AirStrucPtr caller,DecisionAI* currdecision,MESSAGE_STRUC* prioritymessage)

EXTERNAI(DoNothing,AirStrucPtr);
EXTERNAI(TestGuns,AirStrucPtr);
EXTERNAI(RealTestGuns,AirStrucPtr);
EXTERNAI(SetupQuitContinue,AirStrucPtr);
EXTERNAI(SecretMessages,ItemPtr);

#endif

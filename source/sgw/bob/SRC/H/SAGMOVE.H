#ifdef sagmove_REQUIRED
#ifndef PARAMS
#define PARAMS
#endif
struct	sagmove_REQUIRED
{
	static void	MoveAllSAGs(WorldStuff& world = *(WorldStuff*)NULL);
	void   MoveSAG(PARAMS);
	void   DecideSAG(PARAMS);
	void	SAGWPAction(PARAMS);

	void	SAGMovementWaitTakeOff(PARAMS);
	void	SAGDecisionWaitTakeOff(PARAMS);
	void	SAGMovementTakeOff(PARAMS);
	void	SAGDecisionTakeOff(PARAMS);
	void	SAGMovementFollowWP(PARAMS);
	void	SAGDecisionFollowWP(PARAMS);
	void	SAGMovementLanding(PARAMS);
	void	SAGDecisionLanding(PARAMS);
	void	SAGMovementPreCombat(PARAMS);
	void	SAGDecisionPreCombat(PARAMS);
	void	SAGMovementCombat(PARAMS);
	void	SAGDecisionCombat(PARAMS);
	void	SAGMovementCombatCircles(PARAMS);
	void	SAGDecisionCombatCircles(PARAMS);
	void	SAGMovementPostCombat(PARAMS);
	void	SAGDecisionPostCombat(PARAMS);
	void	SAGMovementBombingApproach(PARAMS);
	void	SAGDecisionBombingApproach(PARAMS);
	void	SAGMovementBombing(PARAMS);
	void	SAGDecisionBombing(PARAMS);
	void	SAGMovementTrackExpanded(PARAMS);
	void	SAGDecisionTrackExpanded(PARAMS);
	void	SAGMovementTrackExpandedCombat(PARAMS);
	void	SAGDecisionTrackExpandedCombat(PARAMS);
	void	SAGMovementDestroyed(PARAMS);
	void	SAGDecisionDestroyed(PARAMS);
	void	SAGMovementLanded(PARAMS);
	void	SAGDecisionLanded(PARAMS);
	void	SAGMovementDeathGlide(PARAMS);
	void	SAGDecisionDeathGlide(PARAMS);

	void	SAGMovementFollowWP(int p,int s,int sparesecs);
	void	SAGExecuteWaypoint(int p,int s);
	int		FakeDamage(UniqueID target,int numbombers,PlaneTypeSelect attackertype,UniqueID reportsuccess);
	static int	GetRefuellingTime(SquadNum sq);
	void	SetDisperse();
	void	SetLanding();
	void	SetBreakLoop(bool gobacktostart);
	info_airgrp* GetValidEscortee(int p,int s);
	void	FlyAsEscort(info_airgrp* escortee,int p,int s);
	int		FuelUse(Coords3D& pos,int velumcs,int timesecs);
	static bool	SendFighterPatrols(UniqueID packtrg,UniqueID instance,int pt,int st);
	UniqueID	SelectUnfriendly(int trgpack,int trgraid,int submethod,int& livesqs);
	bool PatchAppropriate();
};
#undef	sagmove_REQUIRED
#undef PARAMS
#endif sagmove_REQUIRED

typedef SAGAirstruc SAGAirStruc;


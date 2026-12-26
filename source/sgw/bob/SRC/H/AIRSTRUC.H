#ifndef	AIRSTRUC_INCLUDED
#define	AIRSTRUC_INCLUDED
#pragma once
class	ACMAirStruc:public	AirStruc
{
	friend	struct SAGAirstruc;
	friend	class MoveAirStruc;
	friend	class AirStruc;
	friend	class TransObj;

	void SimpleACM();	
	void ManualACM();

	void SelectNextEngageManoeuvre();
	void	SetACMType();
	void	ChooseRadioMessage();
	void SelectNextEvadeManoeuvre();

	ANGLES ActualLead(AirStrucPtr  subjt, AirStrucPtr trgt);
	void FrightenBogie();
	void SelectNextTwoSeaterManoeuvre ();
	void TwoSeaterDefence();

	void	MoveToHdg (ANGLES desiredhdg, ANGLES desiredpitch);
 
	void	MoveToHdgOnThisRoll (ANGLES,ANGLES);
	void	MoveToAoA (ANGLES);
	void	MoveToRudder (SWord);
	void	MoveToSlip (ANGLES);
	void	MoveToPitch (ANGLES,SWord);
	void	MoveToAcPitch (ANGLES);
	SWord	MoveToDesiredPitch (ANGLES,ANGLES);
	SWord	DesiredPitchChk (ANGLES,ANGLES);
	SWord	DesiredAcPitchChk (ANGLES,ANGLES);
	Bool	MoveToDesiredHdg (ANGLES desiredhdg,ANGLES desiredpitch,ANGLES target);

	Bool	ChkAtDesiredHdg (ANGLES,ANGLES);
	Bool	ChkAtDesiredAcHdg (ANGLES,ANGLES);
	Bool	ChkAtDesiredRoll (ANGLES desiredroll,ANGLES target);

	SWord	MoveToDesiredHdgOnThisRoll (ANGLES,ANGLES,ANGLES);
	void	ClimbAtBestSpeed ();
	void	MoveToRoll (SWord,SWord);
	void	MoveToThrust (SWord);
	void	SimpleMoveToThrust (SWord);
	void	SimpleCalcVel ();
	SWord 	ManoeuvreTimeLeft ();
	bool	WeldedWingSixOK();
	bool	BreakCallNecessary(AirStrucPtr currac,AirStrucPtr unf, int range);

 	void	AutoShoot (Bool manual);
	void	SplitS ();
	void	ZoomandDrop ();
	void	StandOnTail ( );
	void	GainHeight ( );
	void	ShootToFrighten ( );
	void	DiveAndZoom ( );
	void	FlatTurn ();
	void 	GainSpeed();
	void 	LookAround ();
	void	WeldedWingMan();
	void	BailOut();
	void 	TopCover ();
	void 	ForceTopCover();
	void	LineAbreast();
	void	Scatter();
	void	Pincer();
	void	MultiWave();

	void	LeadPursuit();
	void	LagPursuit();
	void	Circumvent();
	void	RoundAbout();
	void	SplitManoeuvre();
	void	ResetUnfriendly();
	void	HeadOn ( );
	void	LineAstern();
	void	VicAttack();
	void ShootTooEarly();

	void	LagRoll();
	void	ExtensionManoeuvre();
	void	DivingSpin();
	void	ReverseTurn();
	void	SelfAsBait();
	void	Jink();
	void	BreakTurn();
	void	LazyTurn();
	void	Break180();
	void	BreakLow();
	void	BreakHigh();
	void	Break90();
	void	HiGBarrelRoll();
	void	PanicTurn();
	void	UnBalancedFlight();
	void	LowAlt();
	void	SnapShot();
	void	StayOnTail();
	void	HeadOnAttack();
	void	Lufberry();
	void	SteepDive();
	void	UpAndUnder();
	void	StallTurn();
	void	SlashingAttack();
	void	ClimbTurn();
	void	Roll360();
	void	Straffe();
	void	PeelOff();
	void	FlyThroughCloud();
	void	Regroup();

	SWord	RollforTurn(SWord reqdeltapitch,SWord deltahdg, Float& desiredturn,COORDS3D	target);
	FP		CoarseRollAdjust(FP rroll, FP fpitch);
	FP		FineRollAdjust(SWord reqdeltapitch,SWord deltahdg,FP rroll, FP fpitch, FP fhdg);

	void	TurningFight();
	void	TurningFightBomber();
	void	CalcLead(AirStrucPtr  subject, AirStrucPtr target, SLong& velx,SLong& vely,SLong& velz, Bool cutcorner);

	void	TurnFightSub(ANGLES	HdgIntercept, Bool sitbehindtarget, ANGLES	deltapitch,COORDS3D	target);
	void	TurnFightPhase1(ANGLES	HdgIntercept, Bool sitbehindtarget, ANGLES	deltapitch,COORDS3D	target);

	void	SlowDownCheck(UWord reqdeltahdg_pos);
	void	SlowDown(FP velc);

	SWord	ThrustfromFF();

	void	TurnWithPitchChange(ANGLES	HdgIntercept, Bool sitbehindtarget,COORDS3D	target);

	void	HighYoYo();
	void	Zoom();
	void	TurnFightTargetNotOnNose(SWord	reqdeltahdg, SWord	reqdeltapitch, SWord	reqdeltapitch_sign,UWord	reqdeltapitch_pos, ANGLES	deltapitch);
	void	RollAndPull(SWord	reqdeltahdg, SWord dpitch);

	void	InterceptHigh();
	void	InterceptLow();
	
	Bool	BanditOnColdSide();

	Bool 	AllOnTopCover ();
	Bool	AllButLdrNotOnCombat ();
	void	BarrelRollAttack ( );
	void	Scissors ( );
	void	MildScissors ( );
	void	StraightandLevel ( );
	void	SpinOut ( );
	void	DiveforHome ( );
	void	ClimbforHome ( );
	void	StraightDive ( );
	void	GoHome ( );
	void	MakeForFriendly ( );
	void	MoveAway ( );
	void	SpinRecovery ( );
	void	LowGYoYo ( );
	void	RollAway ( );
	void	ImmelmannTurn ( );
	void	HeadOnOffset ( );
	void	Immelmann ( );
	void	StayWithPrey ( );
	void	CollisionAvoidance();
	void FlyWing(AirStrucPtr lead, ANGLES relhdg, int dist);


#if defined(BOB_LINUX)
	friend void bob_fm_bench(ACMAirStruc*);
	friend double fmb_accel(ACMAirStruc*, double, double, double, double, double);
#endif
	Float	CalcSimpleAccel ();

	void	SimpleLowAlt();

	void	SimpleTurningFight();
	void	SimpleTurningFightBomber();
	void	SimpleTurnWithPitchChange(ANGLES	HdgIntercept, Bool sitbehindtarget,COORDS3D	target);
	void	SimpleTurnFightSub(ANGLES	HdgIntercept, Bool sitbehindtarget, ANGLES	deltapitch,COORDS3D	target);
	void	SimpleTurnFightTargetNotOnNose(SWord	reqdeltahdg, SWord	reqdeltapitch, SWord	reqdeltapitch_sign, UWord	reqdeltapitch_pos, ANGLES	deltapitch);

	void	SimpleWeldedWingMan();
	void	SimpleBailOut();
	void	SimpleLineAbreast();
	void	SimpleScatter();
	void	SimplePincer();
	void	SimpleMultiWave();
	void	SimpleDiveAndZoom ();
	void	SimpleLeadPursuit();
	void	SimpleLagPursuit();
	void	SimpleCircumvent();
	void	SimpleRoundAbout();
	void	SimpleSplitManoeuvre();
	void	SimpleHeadOn ( );
	void	SimpleLineAstern();
	void	SimpleVicAttack();
	void SimpleShootTooEarly();
	void	SimpleLagRoll();
	void	SimpleExtensionManoeuvre();
	void	SimpleDivingSpin();
	void	SimpleReverseTurn();
	void	SimpleSelfAsBait();
	void	SimpleJink();
	void	SimpleBreakTurn();
	void	SimpleLazyTurn();
	void	SimpleBreak180();
	void	SimpleBreakLow();
	void	SimpleBreakHigh();
	void	SimpleBreak90();
	void	SimpleHiGBarrelRoll();
	void	SimplePanicTurn();
	void	SimpleUnBalancedFlight();
	void	SimpleTrackingShot();
	void	SimpleSnapShot();
	void	SimpleStayOnTail();
	void	SimpleHeadOnAttack();
	void	SimpleLufberry();
	void	SimpleSteepDive();
	void	SimpleUpAndUnder();
	void	SimpleStallTurn();
	void	SimpleSlashingAttack();
	void	SimpleClimbTurn();
	void	SimpleRoll360();
	void	SimpleStraffe();
	void	SimplePeelOff();
	void	SimpleFlyThroughCloud();
	void	SimpleRegroup();
	void	SimpleDisengaged();
	void	SimpleImGoingHome();
	void	SimpleCollisionAvoidance();
	void	SimpleCollide();
	
	Bool	SimpleTurnToHdgAndPitch();
	void	SimpleHotSideLagPursuitFight();
	Bool	SimpleSandwichManoeuvres();
	void	SimpleSustainedTurn();
	void	SimpleHighYoYo();
	void	SimpleZoom();
	void	SimpleLowYoYo ( );
	void	SimpleInterceptHigh();
	void	SimpleInterceptLow();
	void	SimpleClimbAtSustainedTurnSpeed();
	void	SimpleMakeForFriendly();
	void	SimpleImmelmann();
	void	SimpleGainSpeed();

	void	SimpleGatherSpeed ();
	void	SimpleLeadUnFriendly ();
	void	SimpleSplitS ();
	void	SimpleZoomandDrop ();
	void	SimpleGainHeight ( );
	void 	SimpleTopCover ();
	void 	SimpleForceTopCover ();
	void 	SimpleLookAround ();
	void 	SimpleBarrelRollAttack ( );
	void 	SimpleScissors ( );
	void 	SimpleMildScissors ( );
	void 	SimpleStraightandLevel ( );
	void 	SimpleAcmSideSlip ( );
	void 	SimpleSpinRecovery ();
	void 	SimpleSpinOut ( );
	void 	SimpleDiveforHome ( );
	void 	SimpleClimbforHome ( );
	void 	SimpleStraightDive ( );
	void 	SimpleStandOnTail ( );
	void 	SimpleShootToFrighten ( );
	void 	SimpleGoHome ( );
	void 	SimpleMoveAway ( );
	void 	SimpleAccidentalSpinOut ( );

	void 	SimpleLowGYoYo ( );
	void 	SimpleVerticalLoop ( );
	void	SimpleImmelmannTurn ( );
	void 	SimpleHeadOnOffset ( );
	void 	SimpleStayWithPrey ( );
	void 	SimpleTightTurn (SLong recovery_alt);
	void 	SimpleTightTurnSub (SLong recovery_alt,COORDS3D	target);
 	void	SimpleTightTurnSubSub (SWord	deltapitch);
 	void	SimpleTightClimbingTurn (ANGLES);
	Bool	SimpleMoveToDesiredHdg (ANGLES,ANGLES);
	void	SimpleMoveToHdg (ANGLES);
	SWord	SimpleMoveToDesiredPitch (ANGLES,ANGLES);
	void SimpleFlyWing(AirStrucPtr lead, ANGLES relhdg = ANGLES_0Deg, int dist = 2500);

	Bool	TimeToChangeToEvade ();
	Bool	WeHaveNumbersAdvantage ();
	Bool	DisengageAppropriate ();
	Bool	NoseToTail (ANGLES angle);
	void	SelectNextDisengageManoeuvre ();
	void	PanicManoeuvres();
	void	BanditHighManoeuvre();
	void	BanditLowManoeuvre();
	void	LowAltManoeuvre();
	Bool	TooLow();

	void	MoraleMod();

	Bool	LooseDeuceSituation();
	void	TakeLooseDeuceOption();
	Bool	TimeToChangeToDisengage ();
	Bool	ShouldDisengage();
	SLong SubjectClosure();
	Bool SubjectClosureGreaterThan(SLong dvel);
	Bool	SubjectLeadingTarget();
	Bool TargetClosureGreaterThan(SLong dvel);
	Bool ClosureLessThan(SLong dvel);
	Bool M_LagRoll();
	Bool 	M_FlightSeparation();
	bool AboveGround(SLong height);
	void	ManoeuvreBasedOnClosure();
	Bool 	M_BarrelRoll();
	Bool 	M_ZoomAndDrop();
	Bool 	M_SpinOut();
	Bool 	M_SelfAsBait();
	Bool	TargetHasCorrectLead(ANGLES lead, ANGLES maxlead);
	MANOEUVRE	ManoeuvreBasedOnSkill(SkillType skill, MANOEUVRE goodman, MANOEUVRE badman);
	Bool	SubjectHasEnergyAdvantage();
	Bool 	M_GunDefence(ANGLES lead);
	Bool 	M_UnSighted();
	Bool 	M_DiveForHome();
	Bool 	M_SplitS();
	Bool 	M_Scissors(ANGLES lead);
	Bool	M_ShootTooEarly();
	void	DefenceManoeuvre();
	Bool	M_ShootToFrighten();
	SLong		DeltaAltitude();
	void	AggressivePassManoeuvre();
	void	DefensivePassManoeuvre();
	void	SelectNoseToNoseManoeuvre();
	void	SelectNoseToTailManoeuvre();
	void SelectNoseToBeamManoeuvre();
	void	SelectBeamToNoseManoeuvre();
	void	SelectBeamToTailManoeuvre();
	void	SelectBeamToBeamManoeuvre();
	void	SelectTailToTailManoeuvre();
	void	SelectTailToBeamManoeuvre();
	void	SelectTailToNoseManoeuvre();
	SLong CornerSpeed();
	SLong SustainedTurnSpeed();

};


class	MoveAirStruc:public	AirStruc
{
	friend	struct SAGAirstruc;
	friend	class AirStruc;
	friend class mobileitem;
	friend class ACMAirStruc;
	friend struct SAGAirstruc;
	friend class Model;

	void AutoCommsAccel();
	void MoveMissionDiceThrow();
	void AutoTaxi();
	void AutoFollowWp ();
	void AutoCrossOverTurn();
	void AutoCrashSkid();
	void AutoCrashBelly();
	void AutoCrashDitch();
	void AutoCrashOneWheel();
	void AutoCrashNose();
	void AutoCrashFlip();
	void AutoCrashTumble();

	void AutoAccelerate();
	void AutoCrashRoll();
	void AutoFollowWpWing (AirStrucPtr MyLeader = NULL);
	void AutoWait4Time();
	void AutoTakeOff ();
	void AutoLanding ();
	void HeldACCheck();

	void AutoTakeOffWing ();
	void AutoFollowTheLeader();
	void TrackBogey();
	void TrackBandit();
	void AutoPreCombat ();
	void AutoDeathSequence();
	void AutoDeathGlide();
	void AutoResurrect(AirStrucPtr);
	void AutoStraffe();
	void CheckBombingStatus();
	void AutoBomb();
	void AutoSpiral2Ground(WorldStuff&);							
	void AutoBombHigh();
	void AutoBombLow();
	void AutoBombDive();
	void AutoBombFollow();
	void AutoOrbit(COORDS3D centre, int radius);
	void UpdateDeathTime(UWord,bool launchTransient=false);
	bool	AssignFuelTruck();

};
typedef	MoveAirStruc *MoveAirStrucPtr;
#endif	AIRSTRUC_INCLUDED

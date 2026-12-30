#ifndef	FLYMODEL_Included
#define	FLYMODEL_Included

	#include	"PLANETYP.H"


 enum	{	MAXAILERON	=	32767,
			AILERONFACTOR = 32767/38,
			MAXELEVATOR	=	32767,
			ELEVATORFACTOR = 32767/56,
			RUDDERFACTOR = 32767/64,
			RUDDER_B000	=	-20480,
			MAXELEVATORMOD=	29000,
			MAXRUDDER	=	32767};


#define	DEFAULT_FLYMODEL 0

typedef	void	*INSTABILITY;
const int STALLTIME = 500;
class	ViewPoint;
#pragma pack(push,1)
class	ManualPilot
{
	ViewPoint*	View_Point;
	WorldStuff*	myworld;
public:
	enum	CONTROLMODE {AUTO = 0,
						MANUAL,
						PILOTDEAD,
						TOGGLE,
						AUTOACCEL_WAYPT,
						AUTOACCEL_FWD,
						AUTOACCEL_MSG,
						AUTOACCEL_MISS,
						AUTOACCEL_HOME};
	CONTROLMODE	controlmode;
	AirStruc*	ControlledAC2;
	ItemBasePtr	acceltochanged;
	UWord		pilotframetime;
	SLong		lift;
	SWord		right_aoa,
				aoa_correction_right,
				aoa_correction_left,
				left_aoa;

private:

	SWord		airdensity,
				cl_coeff,
				sos,
				sinoldacpitch,
				cosoldacpitch,
				sinoldachdg,
				cosoldachdg,
				sinslip,
				cosslip,
				totalslip,
				sinoldacroll,
				cosoldacroll;

	SLong		totaldrag,
				trim,
				parasiticdrag,
				shockdrag,
				taildrag,
				rudderdrag,
				taillift,
				rudderlift,
				rightwinglift,
				leftwinglift,
				rightwingdrag,
				leftwingdrag,
				sideforce,
				dynamicpressure,
				groundlevel,
				vel_from_yaw,
				aoa_from_dihedral,
				vel_from_roll,
				hori_vel_left,
				hori_vel_right,
				vert_vel_left,
				vert_vel_right,
				aoa_from_aileron,
				vel_from_turn,
				aoa_from_turn,
				vel_from_pitch,
				aoa_from_pitch,
				mass,
				lastmsgtime,
				thrust;
	SWord		grndvel;
	SWord		flapsitu,flapcl,flapcmo;
	SWord	keyboardcontrol;
	SLong		velocity_p2;
	UWord		cycletimeres;
	UWord
				cntstick_f,
				cntstick_b,
				cntstick_l,
				cntstick_r,
				cntrudder_l,
				cntrudder_r;
	SWord		device;	

UWordP		elevatordeflectiondata,
			machdata,
				airdensitydata,
				airdensityratio,
				shokdata,
				parasiticdata;

private:
	void	SubManualPilot(AirStrucPtr const ControlledAC);
	void	FlightModelFixedTime(AirStrucPtr const ControlledAC2);
	void	MachDensity (AirStrucPtr const ControlledAC);
	void	WW2Thrust(AirStrucPtr const ControlledAC);
	void	CalcTailLift (AirStrucPtr const ControlledAC);
	void	CalcTailDrag (AirStrucPtr const ControlledAC);
	SLong	CalcTailLiftSub (AirStrucPtr const ControlledAC,SWord elevator,SWord aoa);
	void	CalcRudderLift (AirStrucPtr const ControlledAC);
	void	CalcRudderDrag (AirStrucPtr const ControlledAC);
	SLong	CalcLiftSub(AirStrucPtr const ControlledAC,SWord aoa,SLong vel);
	void	CalcSideForce (AirStrucPtr const ControlledAC);
	SWord	CalcK2 (AirStrucPtr const ControlledAC,SWord elevator);
	SWord	CalcK2Rudder (AirStrucPtr const ControlledAC);
	void	CalcDrag (AirStrucPtr const ControlledAC);
	void	CalcParasiteDrag (AirStrucPtr const ControlledAC);
	SLong	CalcDragSub(AirStrucPtr const ControlledAC,SWord aoa,SLong vel);
	void	CalcTrim (AirStrucPtr const ControlledAC);
	void	CalcRotas (AirStrucPtr const ControlledAC);
	void	CalcDeltas (AirStrucPtr const ControlledAC);

	void 	TransformAngles(ANGLES, ANGLES, ANGLES, SLong&, SLong&, SLong&);

	#ifndef	PUBLICVERSION
	void	CalcDeltasDebug ();
	#endif

	void	VcoAlfaBeta (AirStrucPtr const ControlledAC);
	void	CalcPosition (AirStrucPtr const ControlledAC);
	void	ChkLandedLocation (AirStrucPtr const ControlledAC);
	void	MoveToGrndPitchRoll(AirStrucPtr const ControlledAC,ANGLES grndroll,ANGLES grndpitch);
	void	CalcGrndInfo (AirStrucPtr const ControlledAC);
	void	DataTrans (AirStrucPtr const ControlledAC);
	void	DoTrim (AirStrucPtr const ControlledAC);
	void	RotasFixedRate_x(AirStrucPtr const ControlledAC);
	void	RotasFixedRate_y(AirStrucPtr const ControlledAC);
	void	RotasFixedRate_z(AirStrucPtr const ControlledAC);
	void	GetStickKeys (AirStrucPtr const ControlledAC);
	void	GetRPMABKeys(AirStrucPtr const ControlledAC);
	void	SensitivityMsg(AirStrucPtr const ControlledAC);
	void	GetKeyCommon(AirStrucPtr const ControlledAC);
	void	GetComplexEngineKeys(AirStrucPtr const ControlledAC);
	void	SecondaryControls (AirStrucPtr const ControlledAC2);

	void	ApplyDeadZone(AirStrucPtr const ControlledAC, SWord SrcVal, int& DstVal, SWord DeadZone);
	void	ApplyDeadZone2(AirStrucPtr const ControlledAC, SWord SrcVal, int& DstVal, SWord DeadZone);
	void	ApplyDeadZone3(AirStrucPtr const ControlledAC, SWord SrcVal, int& DstVal, SWord DeadZone);

public:
	ManualPilot();
	void	CalcLift (AirStrucPtr const A);
	void	MainManualPilot();
	void	ACMManualPilot(AirStrucPtr const A);
	void	InitManualPilot (AirStrucPtr const A);
	void	InitManualPilotSub (AirStrucPtr const A);
	void ManualPilot::InitFlightModelPos(AirStrucPtr const ControlledAC);
	void ManualPilot::AutoToggleAircraft(AirStrucPtr const ControlledAC, CONTROLMODE mode);

	void ManualPilot::InitSimpleAc(AirStrucPtr const ControlledAC);

	void	Associate(
			AirStruc*	manualas,
			CONTROLMODE		inmanual=MANUAL);
	void	SetWorldPtr(WorldStuff *worldptr)
			{myworld=worldptr;};
	void	AutoToggle(CONTROLMODE dead=TOGGLE);

	Bool	IsPiloted(ItemBasePtr i)	{return (Bool) (i==ControlledAC2);}

	Bool	DeathSequenceOverride(ItemPtr,int,bool commscalled=false);
	bool	DeathSequenceOverrideDiary(ItemPtr,int,bool commscalled=false);

};
#pragma pack(pop)

	extern	class ManualPilot Manual_Pilot;

#endif


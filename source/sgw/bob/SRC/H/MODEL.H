#ifndef	MODEL_Included
#define	MODEL_Included
class Ctrl ;
class NewCtrl ;
class Surface ;
class MainPlane ;
class Cylinder ;
class ThrustPoint ;
class AeroDevice ;

typedef class Ctrl *PCTRL;
typedef class NewCtrl *PNEWCTRL;
typedef class Surface *PSURFACE;
typedef class MainPlane *PMAINPLANE;
typedef class Cylinder *PCYLINDER;
typedef class ThrustPoint *PTHRUSTPOINT;
typedef class AeroDevice *PAERODEVICE;
#include "KEYTEST.H"
#include "LINK.H"
#include "CURVES.H"

#include "COLLIDED.H"
#include "SKY.H"
#include "GEAR.H"
#include "MODINT.H"
#include "AERODEV.H"
#include "ACMMODEL.H"
#include "ENGINE.H"

#include "MODINST.H"

#include "ANIMDATA.H"

#include "3DCODE.H"
#include "MYTIME.H"

#define	DEFAULT_MODEL 0

#define FRAMESPERCALC 128

#define EVERY512cs 0x007f
#define EVERY256cs 0x003f
#define EVERY64cs  0x000f
#define EVERY16cs  0x0003
#define EVERY8cs   0x0001

#define GRAVITY 0.098065

#define AILERONCTRL (FP)0.35

#define MAXAIRCRAFTSIZE 1200

#define MODLIMIT(val,lim) 	if (val>lim) val=lim; \
							elseif (val<-lim) val=-lim

#define MODSTEPUP(val,step)	if (val>0) val+=step; \
							elseif (val<0) val-=step

#define MODMAXMIN(val,min,max)	if (val<min) val=min; \
								elseif (val>max) val=max

#define CONTROL_RESET 999.999

#define CALC_FORCE_MOMENT_LIMITS
#define FULL_RANGE_JOYSTICK

#define	ANIM_GEAR_UP	255
#define	ANIM_GEAR_DOWN	0
#define	ANIM_GEAR_AUTO	-32768

#define	ANIM_BOMBDOORS_CLOSE	0
#define	ANIM_BOMBDOORS_OPEN		255
#define	ANIM_BOMBDOORS_AUTO		-32768

enum AIRCRAFT_TYPE {
	AT_VOID,

	AT_SPITFIRE,
	AT_HURRICANE,
	AT_BF109,
	AT_BF110,
	AT_JU87B,
	
	AT_DEFIANT,
	AT_BLENHIEM,
	AT_JU88,
	AT_HE111,
	AT_DO17,
	AT_HE59
};


enum ITERATION_MASK {
	ALL,
	Y_ONLY,
	XZ_ONLY,
	YZ_ONLY
};


enum ENGINE_SELECTED {
	ES_PORT,
	ES_STBD,
	ES_BOTH
};


enum FUELCOCK_TYPE {
	FC_VOID,
	FC_2LEVERS,
	FC_4POSITION
};


const FP MODEL_DT = Timer_Code.FRAMETIME;
const FP MODEL_ENGINE_DT = Timer_Code.FRAMETIME*4;

class Model {

	bool	subGunSet;
	Float	subGun_x;
	Float	subGun_y;
	Float	subGun_z;

	static SWord stretchyNeck;

public:

	LINKEDLIST<Model> List;

	ULong Ident;
	UWord FrameCount;

	Bool FirstCycle;
	AIRCRAFT_TYPE Type;

	FCRD PilotEyePos;

	Bool Controlled;
	Bool bACM;
	Bool Spinning;

	ACMMODEL ACMModel;

	FCRDlong Pos;

	FORI Ori;
	FORI GunOri;
	FORI BakOri;
	FCRD BakRotVel;
	bool fixgunsight;
																
	FCRD Vel;
	FCRD GunVel;
	FP	 Speed;
	FCRD CheatAcc;

	GUST Gust;

	SWord	replay_roll;
	SWord	replay_pitch;
	SWord	replay_hdg;

	FCRD RotVel;

	FCRD AirVel;
	FP AirSpeed;
	FP DynamicPressure;

	FCRD Acc;
	FCRD wAcc;
	FCRD RotAcc;

	FCRD NettForce;
	FCRD NettMoment;

	FCRD StoresForce;
	FCRD StoresMoment;

	FP DeltaCl;
	FP DeltaCd;
	FP DeltaCm;
	FP DeltaAlpha;

	Bool EmergencyGearUsed;
	Bool GearTouched;
	Bool GearSkid;
	Bool RestartEngine;
	SLong GroundHeight;


	FP TotalBuffet;

	FP PowerBoost;

	FP Mass;
	FCRD InertiaEmpty;
	FCRD RotInertia;

	FP MaxG, MinG;
	FP WingStrain, WingUltT, WingSettle, WingClock;
	int WingLimSet, WingOverFlag, WingOver;
	FCRD InertiaMoment;
	FCRD ShapeCoG;

	FP fHdg,fPitch,fRoll;

	INSTRUMENTS Inst;

	int Elevator;
	int Aileron;
	int Rudder;
	int ElevatorTrim;
	int AileronTrim;
	int RudderTrim;

	ENGINE_SELECTED EngineSelected;


	SWord ModelThrottle;
	SWord ModelPropSetting;
	bool  BoostCutout;
	SWord LeftWheelBrake;
	SWord RightWheelBrake;
	UWord BombingPhase;

 	SWord MaxElevatorTrim;
	SWord MaxAileronTrim;
	SWord MaxRudderTrim;
	SWord SlipstreamRudder;

	FP ControlLossV0;
	FP ControlLossV1;
	FP FControlLoss;

	int ControlForce;
	int BuffetForce;

	Bool Gear;

	FP AmbDensity;
	FP AmbTemp;
	FP AmbPres;

	FP ContrailDuration;

	UWord	CrashTime;

	FP Blood;

	bool			FuelCockTanks[4][4];
	FUELCOCK_TYPE	FuelCockType;

	void ClearLists ();

	void SetupAircraft (AirStrucPtr const ControlledAC);
	void RemoveStore(weap_info*,SLong,int mass, int drag, Bool fueltank);
	void RemoveMass(FP amount, FP massX, FP massY, FP massZ);
	void AddMass(FP amount, FP massX, FP massY, FP massZ);
	void SetMassInertias (AirStrucPtr const ControlledAC, FP EmptyIxx, FP EmptyIyy, FP EmptyIzz);
	void UpdateMassInertias (AirStrucPtr const ControlledAC);
	
	void SetTrim(SWord elevtrim, SWord ailtrim, SWord rudtrim);
	void SetFuelCockTanks(SWord, bool, bool, bool, bool);
	
	void CalcAirVel (AirStrucPtr const ControlledAC);
	void TrimAircraft(AirStrucPtr const ControlledAC);
	void SetLocalGust(COORDS3D AcPos, COORDS3D HitPos, SWord Strength);
	FP   CalcFuelRate(AirStrucPtr const ControlledAC);
	void SetFuelTank(AirStrucPtr const ControlledAC, bool player);	
	void InitialiseEngines(AirStrucPtr const ControlledAC);
	void ProcessEngines (AirStrucPtr const ControlledAC);
	void RestartEngines (AirStrucPtr const ControlledAC);
	void ProcessMainElements (AirStrucPtr const ControlledAC);
	void ProcessDevices ();
	void GearUp (AirStrucPtr const ControlledAC);
	void GearDown (AirStrucPtr const ControlledAC);
	void FlapsDown (AirStrucPtr const ControlledAC);
	bool AutoOpenCanopy();
	
	void ProcessStoresDrag (AirStrucPtr const ControlledAC);

	void ProcessCylinders (AirStrucPtr const ControlledAC);

	void ProcessGears (AirStrucPtr const ControlledAC, FP forcex, FP forcey, FP forcez, FP momenty);
	void CheckGearPos (AirStrucPtr const ControlledAC);

	void CalcNettForceMoment (FCRD&, FCRD&);
	void WingDamage (AirStrucPtr const ControlledAC, FP forcey);
	void WingDamageAI (AirStrucPtr const ControlledAC, FP forcey);
	void WingFailNew (AirStrucPtr const ControlledAC, FP forcey);

	void CalcAcc ();
	void CalcRotAcc ();

	void MovePilotEye();

	void SetSpeed(AirStrucPtr const ControlledAC, FP desiredspeed);
	void ModifyAcc(FCRD OldAcc, FCRD NewAcc);
	void ChangeDirection(AirStrucPtr const ControlledAC, FP DeltaPitch, FP DeltaYaw, FP DeltaRoll);
	void TransInt (ITERATION_MASK, FP);
	void RotInt (ITERATION_MASK);
	void RotVelInt ();

	void Ground (AirStrucPtr const ControlledAC);

	void CalcStickForceFeedback ();
	void ResetGearPos(bool);
	void	SetGunOri(Float,Float,Float);
	bool	GetGunOri(Float&,Float&,Float&);

	void	HandleHead(SLong,SLong,SWord&);

	bool	CanopyOpen();

#ifdef CALIBRATION_CODE
	void CalibrationInputs ();
#endif

public:

	PENGINE EngineList;
	PGEAR GearList;
	PMODELANIM AnimList;
	PTHRUSTPOINT ThrustList;
	PSURFACE SurfaceList;
	PMAINPLANE MainPlaneList;
	PCYLINDER CylinderList;
	PAERODEVICE DeviceList;

	Model ();
	~Model ();

	void Initialise (AirStrucPtr const ControlledAC, Bool);
	void Base (AirStrucPtr const ControlledAC);
	void SubBase (AirStrucPtr const ControlledAC);
	void RealBase (AirStrucPtr const ControlledAC);
	void ArcadeBase (AirStrucPtr const ControlledAC);
	void ACMBase (AirStrucPtr const ControlledAC);
	void DerivativeBase ();

	void ResetDeltaPos (AirStrucPtr const ControlledAC,SLong, SLong, SLong);
	void ResetPosition (AirStrucPtr const ControlledAC,SLong, SLong, SLong);
	void ResetVelocity (AirStrucPtr const ControlledAC,SLong, SLong, SLong, Bool);
	void ResetAngles (AirStrucPtr const ControlledAC,UWord, UWord, UWord);

	void UpdateAirStruc (AirStrucPtr const ControlledAC);
	void SetAirStrucPosition (AirStrucPtr const ControlledAC);
	void SetAirStrucOrientation (AirStrucPtr const ControlledAC);
	void SetAirStrucVelocity (AirStrucPtr const ControlledAC);
	void UpdateModel (AirStrucPtr const ControlledAC);
	void SetPlayerMoving (AirStrucPtr const ControlledAC);
	void TrainingTakeoff(AirStrucPtr const ControlledAC);
	void TrainingLanding(AirStrucPtr const ControlledAC);
	void CommsChecks(AirStrucPtr const ControlledAC);
	bool OnAnAirfield(AirStrucPtr ControlledAC);

	void Instruments (AirStrucPtr const ControlledAC);
	void ACMInstruments (AirStrucPtr const ControlledAC);
	void Animations (AirStrucPtr const ControlledAC, bool forced = false);

	void	DeathSequenceOverride(int);

	void	SetGearAnimPos(AirStrucPtr const ControlledAC,SWord,Bool killnow=FALSE);
	void	ProcessAeroPacket(AirStrucPtr const ControlledAC, UByte	DeviceID,SWord Attractor);
	void	CalcLauncherVel(SLong, SLong&, SLong&, SLong&, SLong gunposx = 0, SLong gunposy = 0, SLong gunposz = 0);
	void	CalcGunsightPos(SLong range, SWord gunvel, SLong& dx, SLong& dy, SLong& dz);
	void	RememberForGunSight(bool,AirStrucPtr);
	void	CalcParachuteVel(SLong&, SLong&, SLong&, SWord, SWord, SWord, SLong, SLong, SLong);
	void	CalcLauncherPos(SLong&,SLong&,SLong&);
	void	BackupForGunsight();
	void	TrashModelData(AirStrucPtr const ControlledAC);
	void	DamageGear(Coords3D&);

#ifdef WRITE_MODEL_LOG
void WriteModelLog ();
#endif

#define PSRANGE	5
#define MACHRANGE	52
#define LIFTLIMITRANGE	26
struct	TurnData
{
	FP			Ps;
	FP			rate[MACHRANGE];
};
struct ThrustData
{
	FP			alt;
	FP			thrust[14];
};
struct	DogHouseData
{
	FP			alt;
	FP			stallspd;
	FP			stallmach;
	FP			maxspd;
	FP			maxmachSL;
	FP			maxPs;
	FP			machatmaxPs;
	FP			ceiling;
	FP			thrust;
	FP			mass;
	FP			liftlimit[LIFTLIMITRANGE];
	TurnData	turndata[PSRANGE];
	FP			minmach[PSRANGE];
	FP			maxmach[PSRANGE];
	ThrustData	thrustatvel[11];
	FP			timeto16400;
	FP			timeto20000;
	FP			timeto30000;
	FP			timeto32800;
	FP			timeto40000;
};

#ifdef EMIT_HM_DATA
	void EmitHMData (AirStrucPtr const ControlledAC);
	DogHouseData	doghousedata;
#endif
 
#ifdef EMIT_DOGHOUSE_DATA
	void EmitDoghouseData (AirStrucPtr const ControlledAC,FP Height);
#endif

#ifdef PS_CALCS 
	Bool CalcPs (AirStrucPtr const ControlledAC,FP Height, FP Mach, FP& Vel, FP& Ps);
	void Model::CalcnAtPs (AirStrucPtr const ControlledAC,FP Height, FP Mach, FP& Vel, FP& Ps, FP& n);
	void Model::CalcnAtMaxLift (FP Height, FP Mach, FP& Vel,FP& n);
	void Model::CalcTurnRate(FP n, FP Vel, FP& TurnRate);
	Bool Model::FindFastestAtPsReq (AirStrucPtr const ControlledAC,FP Height, FP& Mach, FP& Vel, FP PsReq);
	void Model::EmitDoghouseData2 (AirStrucPtr const ControlledAC,FP Height);
	Bool Model::FindSlowestAtPsReq (AirStrucPtr const ControlledAC,FP Height, FP& Mach, FP& Vel, FP PsReq);
	void Model::EmitLiftLimitedData (FP Height);
	void Model::EmitThrustData (AirStrucPtr const ControlledAC,FP Height);
	void Model::CalcStallSpeed (FP Height, FP& Mach, FP& Vel);
	void Model::PrintDogHouseData(AirStrucPtr const ControlledAC,FP Height);
	void Model::ClrDogHouseData(FP Height);
	void EmitPsData (AirStrucPtr const ControlledAC,FP currheight);
	Bool PsSlope (AirStrucPtr const ControlledAC,FP Height, FP Mach, FP& Slope, FP& Ps);
	Bool FindMaxPs (AirStrucPtr const ControlledAC,FP Height, FP& Mach, FP& Vel, FP& Ps);
	Bool FindFastestZeroPs (AirStrucPtr const ControlledAC,FP Height, FP& Mach, FP& Vel);
	Bool FindCeiling (AirStrucPtr const ControlledAC,FP& Height, FP& Mach, FP& Vel);
	void CalibCalcThrust (AirStrucPtr const ControlledAC,FP Height, FP Mach, FP Vel, FP& Thrust);
#endif
	
};
typedef class Model MODEL;


#include "CTRL.H"


#include "ELMT.H"

extern void SetBuffetData(CockpitBuf* );


#ifdef DISPLAY_MONO_DATA
void PrintModelData (AirStrucPtr const ControlledAC,Model*, ULong, ULong);
#endif

void PrintVar (ULong, ULong, char*, ULong);
void PrintVar (ULong, ULong, char*, SLong);
void PrintVar (ULong, ULong, char*, FP);
void PrintVar (ULong, ULong, char*, SWord);
void PrintVar (ULong, ULong, char*, UWord);
void PrintVar (ULong, ULong, char*, UByte);
void PrintVar (ULong, ULong, char*, SByte);
void PrintString (ULong, ULong, char*);
void PrintHLine (ULong, ULong, ULong, char*);
void PrintVLine (ULong, ULong, ULong, char*);

extern Model _Model;

extern PMODEL ModelList;

void SPITFIRE_Setup (AirStrucPtr const, ULong);
void HURRICANE_Setup (AirStrucPtr const, ULong);
void BF109_Setup (AirStrucPtr const, ULong);
void BF110_Setup (AirStrucPtr const, ULong);
void JU87B_Setup (AirStrucPtr const, ULong);
	
void DUMMY_Setup (AirStrucPtr const, ULong);
	
void SPITFIRE_SetupAI (AirStrucPtr const, ULong);
void HURRICANE_SetupAI (AirStrucPtr const, ULong);
void BF109_SetupAI (AirStrucPtr const, ULong);
void BF110_SetupAI (AirStrucPtr const, ULong);

#endif

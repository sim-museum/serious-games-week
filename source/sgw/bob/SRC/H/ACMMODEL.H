#ifndef	ACMMODEL_Included
#define	ACMMODEL_Included
#include	<math.h>
#include	"BITFIELD.H"
#include	"WINMOVE.H"
typedef class Model* PMODEL;
typedef class AcmModel* PACMMODEL;

#define MAXCTRLDYNPRESS 0.18

typedef class AcmModel {

public:

	enum ACM_COMMAND : int {
		ACM_MIN = 0,
		ACM_NOTHING = 0,

		ACM_SETTHRUST,
		ACM_ROLLRATE,
		ACM_PITCHRATE,
		ACM_PITCH,
		ACM_VELPITCH,
		ACM_ROLL,
		ACM_FASTROLL,
		ACM_SPEED,
		ACM_CLIMBRATE,
		ACM_TURNRATE,
		ACM_HEIGHT,
		ACM_MINHEIGHT,
		ACM_HEADING,
		ACM_DESIREDROLL,
		ACM_FLYDESIREDROLL,
		ACM_VECTOR,
		ACM_KEEPWINGSLEVEL,
		ACM_MAXBANK,
		ACM_STAYVERTICAL,
		ACM_ZEROSPECIFICPOWER,
		ACM_YAWRATE,
		ACM_LIFTLIMIT,
		ACM_SPEEDWITHELEVATORS,
		ACM_RUDDER,
		ACM_ELEVATOR,
		ACM_AILERON,
		ACM_AOA,
		ACM_RELAOA,

		ACM_AERODEVICE_START,
		ACM_GEARIN,
		ACM_GEAROUT,
		ACM_FLAPSIN,
		ACM_FLAPSOUT,
		ACM_SLATSIN,
		ACM_SLATSOUT,
		ACM_SPEEDBRAKESIN,
		ACM_SPEEDBRAKESOUT,
		ACM_DIVEBRAKESIN,
		ACM_DIVEBRAKESOUT,
		ACM_CANOPYIN,
		ACM_CANOPYOUT,

		ACM_MAX
	};
	MAKEFIELD (ACM_COMMAND, ACM_MIN, ACM_MAX);

	FP BrakePower;
	FP SteerRatio;

	FP DeltaPitchForMaxElevator;
	FP lastdeltapitch;
	FP deltapitchsum;
	FP deltarollsum;
	FP deltayawsum;
	FP maxdeltaforclosework;

	FP pitchmodifier;
	FP turnmodifier;
	FP aoamodifier;
	FP MaxElevatorForTightTurn;

	FP rollmodifier;
	FP MaxAileron;

	FP yawmodifier;
	FP yawintmodifier;
	FP turnintmodifier;
	FP pitchratemodifier;
	FP pitchintmodifier;
	FP liftmodifier;

	FP rollintmodifier;
	FP IntPitchForMaxElevator;
	FP IntRollForMaxAileron;

	void Calc ();
	void Pilot (AirStrucPtr const ControlledAC);
	void ActionAeroDeviceCommands (AirStrucPtr const ControlledAC);
	Bool Logic (AirStrucPtr const ControlledAC);
	void Control (FORI&, FP);
	void Null ();
	
	ACM_COMMANDField AcmMode;
	SWord CtrlThrust;
	FP CtrlRollRate;
	FP CtrlPitchRate;
	FP CtrlPitch;
	FP CtrlRoll;
	FP OldCtrlRoll;
	FP CtrlSpeed;
	FP CtrlMach;
	FP CtrlClimbRate;
	FP CtrlTurnRate;
	FP OldCtrlTurnRate;
	FP CtrlYawRate;
	FP OldCtrlYawRate;
	FP CtrlHeight;
	FP CtrlMinHeight;
	FP CtrlHeading;
	FCRD CtrlVector;
	FP CtrlMaxBank;
	SLong	CtrlRudder;
	SLong	CtrlElevator;
	SLong	CtrlAileron;
	FP	CtrlAoA, OldAoa;

	FP desiredRoll;

	inline void SetThrust (AirStrucPtr const ControlledAC);
	inline void ModRollRate (AirStrucPtr const ControlledAC);
	inline void ModPitchRate (AirStrucPtr const ControlledAC);
	inline void ModPitch (AirStrucPtr const ControlledAC);
	inline void ModVelPitch (AirStrucPtr const ControlledAC);
	inline void ModRoll (AirStrucPtr const ControlledAC);
	inline void ModFastRoll (AirStrucPtr const ControlledAC);
	inline void ModSpeed (AirStrucPtr const ControlledAC);
	inline void ModClimbRate (AirStrucPtr const ControlledAC);

	inline void ModTurnRate (AirStrucPtr const ControlledAC);
	inline void ModSpeedWithElevators (AirStrucPtr const ControlledAC);
	inline void ModHeight (AirStrucPtr const ControlledAC);
	inline void ModMinHeight (AirStrucPtr const ControlledAC);
	inline void ModVector (AirStrucPtr const ControlledAC);
	inline void ModKeepWingsLevel (AirStrucPtr const ControlledAC);
	inline void ModStayVertical (Bool);
	inline void	ModZeroSpecificPower(AirStrucPtr const ControlledAC);
	inline void ModLiftLimit (AirStrucPtr const ControlledAC);
	inline void ModRudder (AirStrucPtr const ControlledAC);
	inline void ModElevator (AirStrucPtr const ControlledAC);
	inline void ModAileron (AirStrucPtr const ControlledAC);
	inline void ModAoA (AirStrucPtr const ControlledAC);
	inline void ModRelAoA (AirStrucPtr const ControlledAC);

	inline void	ModYawRate(AirStrucPtr const ControlledAC);

	void AcmModel::ZeroIntControl();

	Bool NearMaxAoA(AirStrucPtr const ControlledAC);
	FP	fLimitAoa(AirStrucPtr const ControlledAC);

	void Clear ()
	{
		AcmMode = ACM_NOTHING;
	}

	void Thrust (SWord thrust)
	{
		CtrlThrust = thrust;
		AcmMode |= ACM_SETTHRUST;
	}

	void ClimbRate (FP climbrate)
	{
		CtrlClimbRate = FEETPERMIN2MPS(climbrate);
		AcmMode |= ACM_CLIMBRATE;
	}
	void DisableClimbRate ()
	{
		AcmMode %= ACM_CLIMBRATE;
	}

	void Height (FP height)
	{
		CtrlHeight = height;
		AcmMode |= ACM_HEIGHT;
	}

	void MinHeight (FP minheight)
	{
		CtrlMinHeight = minheight;
		AcmMode |= ACM_MINHEIGHT;
	}

	void RollRate (FP rollrate)
	{
		CtrlRollRate = Rowan2Rads(rollrate);
		AcmMode |= ACM_ROLLRATE;
	}

	void Roll (FP roll)
	{
		CtrlRoll = Rowan2Rads(roll);
		AcmMode |= ACM_ROLL;
	}

	void FastRoll (FP roll)
	{
		CtrlRoll = Rowan2Rads(roll);
		AcmMode |= ACM_FASTROLL;
	}

	void Heading (FP heading)
	{
		CtrlHeading = Rowan2Rads(heading);
		AcmMode |= ACM_HEADING;
	}

	void DesiredRoll (FP desRoll)
	{
		desiredRoll = Rowan2Rads (desRoll);
	}

	void FlyDesiredRoll ()
	{
		AcmMode |= ACM_FLYDESIREDROLL;
	}

	void PitchRate (FP pitchrate)
	{
		CtrlPitchRate = pitchrate;
		AcmMode |= ACM_PITCHRATE;
	}
	void DisablePitchRate ()
	{
		AcmMode %= ACM_PITCHRATE;
	}

	void Pitch (FP pitch)
	{
		CtrlPitch = Rowan2Rads(pitch);
		AcmMode |= ACM_PITCH;
	}

	void VelPitch (FP pitch)
	{
		CtrlPitch = Rowan2Rads(pitch);	
		AcmMode |= ACM_VELPITCH;
	}

	void DisablePitch ()
	{
		AcmMode %= ACM_PITCH;
	}

	void Speed (FP speed)
	{
		CtrlSpeed = speed;
		AcmMode |= ACM_SPEED;
	}

	void SpeedWithElevators(FP mach)
	{
		CtrlMach = mach;
		AcmMode |= ACM_SPEEDWITHELEVATORS;
	}
	void TurnRate (FP turnrate)
	{
		CtrlTurnRate = turnrate;
		AcmMode |= ACM_TURNRATE;
	}
	void YawRate (FP yawrate)
	{
		CtrlYawRate = yawrate;
		AcmMode |= ACM_YAWRATE;
	}
	void LiftLimit ()
	{
		AcmMode |= ACM_LIFTLIMIT;
	}

	void SetRudder (int rudder)
	{
		CtrlRudder = rudder;
		AcmMode |= ACM_RUDDER;
	}
	void SetElevator (int elevator)
	{
		CtrlElevator = elevator;
		AcmMode |= ACM_ELEVATOR;
	}

	void SetAileron (int aileron)
	{
		CtrlAileron = aileron;
		AcmMode |= ACM_AILERON;
	}

	void SetAoA (int aoa)
	{
		CtrlAoA = Rowan2Rads(aoa);
		AcmMode |= ACM_AOA;
	}
	void SetRelAoA (int aoa)
	{
		CtrlAoA = Rowan2Rads(aoa);
		AcmMode |= ACM_RELAOA;
	}

	void Vector (FP i, FP j, FP k)
	{
		CtrlVector.x = i;
		CtrlVector.y = j;
		CtrlVector.z = k;
		AcmMode |= ACM_VECTOR;
	}

	void KeepWingsLevel ()
	{
		AcmMode |= ACM_KEEPWINGSLEVEL;
	}

	void MaxBank (FP angle)
	{
		CtrlMaxBank = Rowan2Rads(angle);
		AcmMode |= ACM_MAXBANK;
	}

	void StayVertical (AirStrucPtr const ControlledAC);

	void	ZeroSpecificPower()
	{
		AcmMode |= ACM_ZEROSPECIFICPOWER;

	}

	void GearUp ()
	{
		AcmMode |= ACM_GEARIN;
	}

	void GearDown ()
	{
		AcmMode |= ACM_GEAROUT;
	}

	void FlapsUp ()
	{
		AcmMode |= ACM_FLAPSIN;
	}

	void FlapsDown ()
	{
		AcmMode |= ACM_FLAPSOUT;
	}

	void SpeedBrakesIn ()
	{
		AcmMode |= ACM_SPEEDBRAKESIN;
	}

	void SpeedBrakesOut ()
	{
		AcmMode |= ACM_SPEEDBRAKESOUT;
	}

	void DiveBrakesIn ()
	{
		AcmMode |= ACM_DIVEBRAKESIN;
	}

	void DiveBrakesOut ()
	{
		AcmMode |= ACM_DIVEBRAKESOUT;
	}

	void CanopyClose ()
	{
		AcmMode |= ACM_CANOPYIN;
	}

	void CanopyOpen ()
	{
		AcmMode |= ACM_CANOPYOUT;
	}

} ACMMODEL, *PACMMODEL;

inline SWord DeltaAngle (UWord, UWord);
FP DeltaAngle (FP, FP);
SWord ControlAttractor (SWord, SWord, UWord);
SWord CtrlShiftRight (SWord, SWord);

inline Float AngleSign (Float ang)
{
	ang=fmod(ang,F2PIE);
	if (ang > FPIE)
		ang = ang - F2PIE;
	if (ang < -FPIE)
		ang = ang + F2PIE;

	return ang;
}

inline SWord AbsAngle(SWord ang)
{
	if(ang < 0)
		ang *= -1;
	if(ang < 0)
		ang = -(ang + 1);
	return ang;
}

#endif

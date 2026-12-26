/*
	 Battle of Britain
	 Copyright (C) 2000, 2001 Empire Interactive (Europe) Ltd,
	 677 High Road, North Finchley, London N12 0DA

	 Please see the document licence.doc for the full licence agreement

2. LICENCE
 2.1 	
 	Subject to the provisions of this Agreement we now grant to you the 
 	following rights in respect of the Source Code:
  2.1.1 
  	the non-exclusive right to Exploit  the Source Code and Executable 
  	Code on any medium; and 
  2.1.2 
  	the non-exclusive right to create and distribute Derivative Works.
 2.2 	
 	Subject to the provisions of this Agreement we now grant you the
	following rights in respect of the Object Code:
  2.2.1 
	the non-exclusive right to Exploit the Object Code on the same
	terms and conditions set out in clause 3, provided that any
	distribution is done so on the terms of this Agreement and is
	accompanied by the Source Code and Executable Code (as
	applicable).

3. GENERAL OBLIGATIONS
 3.1 
 	In consideration of the licence granted in clause 2.1 you now agree:
  3.1.1 
	that when you distribute the Source Code or Executable Code or
	any Derivative Works to Recipients you will also include the
	terms of this Agreement;
  3.1.2 
	that when you make the Source Code, Executable Code or any
	Derivative Works ("Materials") available to download, you will
	ensure that Recipients must accept the terms of this Agreement
	before being allowed to download such Materials;
  3.1.3 
	that by Exploiting the Source Code or Executable Code you may
	not impose any further restrictions on a Recipient's subsequent
	Exploitation of the Source Code or Executable Code other than
	those contained in the terms and conditions of this Agreement;
  3.1.4 
	not (and not to allow any third party) to profit or make any
	charge for the Source Code, or Executable Code, any
	Exploitation of the Source Code or Executable Code, or for any
	Derivative Works;
  3.1.5 
	not to place any restrictions on the operability of the Source 
	Code;
  3.1.6 
	to attach prominent notices to any Derivative Works stating
	that you have changed the Source Code or Executable Code and to
	include the details anddate of such change; and
  3.1.7 
  	not to Exploit the Source Code or Executable Code otherwise than
	as expressly permitted by  this Agreement.

questions about this file may be asked at bob@rowansoftware.com a
better place to ask is http://www.simhq.com/ or even :-
http://www.simhq.com/cgi-bin/boards/cgi-bin/forumdisplay.cgi?action=topics&forum=Battle+of+Britain&number=40&DaysPrune=20&LastLogin=
*/

#include <stdio.h>
#include <string.h>

#include "DOSDEFS.H"
#include "WORLDINC.H"
#include "MODVEC.H"
#include "MODEL.H"
#include "MONOTXT.H"
#include "SAVEGAME.H"
#include "RANGES.H"
#include	<math.h>
#include "PLANETYP.H"
#include	"REPLAY.H"
#include	"PERSONS2.H"

void AcmModel::Null ()
{
	ULong n = sizeof(AcmModel);
	for (UByte* p=(UByte*)this;n;n--,p++) {	*p = 0;	}
}

void AcmModel::Calc ()
{
}

void AcmModel::Pilot (AirStrucPtr const ControlledAC)
{
	PMODEL pModel = ControlledAC->fly.pModel;

	SWord OldElevator = pModel->Elevator;
	SWord OldAileron  = pModel->Aileron;
	SWord OldRudder   = pModel->Rudder;

	if (AcmMode[ACM_CLIMBRATE])
		ModClimbRate (ControlledAC);

	if (AcmMode[ACM_HEIGHT])
		ModHeight (ControlledAC);

	if (AcmMode[ACM_MINHEIGHT])
		ModMinHeight (ControlledAC);

	if (AcmMode[ACM_KEEPWINGSLEVEL])
		ModKeepWingsLevel (ControlledAC);

	if (AcmMode[ACM_ROLLRATE])
		ModRollRate (ControlledAC);

	if (AcmMode[ACM_ROLL])
		ModRoll (ControlledAC);

	if (AcmMode[ACM_FASTROLL])
		ModFastRoll (ControlledAC);

	if (AcmMode[ACM_SETTHRUST])
		SetThrust (ControlledAC);

	if (AcmMode[ACM_PITCHRATE])
		ModPitchRate (ControlledAC);

	if (AcmMode[ACM_PITCH])
		ModPitch (ControlledAC);

	if (AcmMode[ACM_VELPITCH])
		ModVelPitch (ControlledAC);

	if (AcmMode[ACM_SPEED])
		ModSpeed (ControlledAC);

	if (AcmMode[ACM_TURNRATE])
		ModTurnRate (ControlledAC);

	if (AcmMode[ACM_VECTOR])
		ModVector (ControlledAC);

	if (AcmMode[ACM_STAYVERTICAL])
		ModStayVertical (FALSE);

	if (AcmMode[ACM_ZEROSPECIFICPOWER])
		ModZeroSpecificPower (ControlledAC);

	if (AcmMode[ACM_YAWRATE])
		ModYawRate (ControlledAC);

	if (AcmMode[ACM_LIFTLIMIT])
		ModLiftLimit (ControlledAC);

	if (AcmMode[ACM_RUDDER])
		ModRudder (ControlledAC);

	if (AcmMode[ACM_ELEVATOR])
		ModElevator (ControlledAC);

	if (AcmMode[ACM_AILERON])
		ModAileron (ControlledAC);

	if (AcmMode[ACM_AOA])
		ModAoA (ControlledAC);

	if (AcmMode[ACM_RELAOA])
		ModRelAoA (ControlledAC);

	if((pModel->Rudder < 3277) && (pModel->Rudder > -3277))
	{
		pModel->Rudder = -pModel->RotVel.y / pModel->AirVel.z * yawmodifier;
		MODLIMIT(pModel->Rudder, 3276);
	}

	SWord MaxDelta = 6553 * MODEL_DT;
#if BOB_LINUX
	const SWord bdg_elev0 = pModel->Elevator, bdg_ail0 = pModel->Aileron;
	if ((ControlledAC->movecode == AUTO_COMBAT) && (ControlledAC->Status.size == AIRSTRUCSIZE))
	{
		extern bool bdg_fatigue_on(); extern float bdg_roll_capacity(AirStrucPtr), bdg_g_capacity(AirStrucPtr), bdg_pilot_fatigue(AirStrucPtr);
		extern void bdg_fatigue_roll(AirStrucPtr, float); extern void bdg_fatigue_tick(AirStrucPtr, float, int);
		if (bdg_fatigue_on())
		{
			const FP ail = 32767.0 * bdg_roll_capacity(ControlledAC), pull = 32767.0 * bdg_g_capacity(ControlledAC);
			if (pModel->Aileron > ail) pModel->Aileron = SWord(ail);
			if (pModel->Aileron < -ail) pModel->Aileron = SWord(-ail);
			if (pModel->Elevator < -pull) pModel->Elevator = SWord(-pull);
			MaxDelta = SWord(MaxDelta * (1.0 - 0.4 * bdg_pilot_fatigue(ControlledAC)));
			bdg_fatigue_roll(ControlledAC, float(pModel->Aileron < 0 ? -pModel->Aileron : pModel->Aileron) / 32767.0f);
			bdg_fatigue_tick(ControlledAC, float(pModel->NettForce.y / (pModel->Mass * GRAVITY)), 1);
		}
	}
#endif

	if(pModel->Elevator > OldElevator + MaxDelta)
		pModel->Elevator = OldElevator + MaxDelta;
	if(pModel->Elevator < OldElevator - MaxDelta)
		pModel->Elevator = OldElevator - MaxDelta;

	if(pModel->Aileron > OldAileron + MaxDelta)
		pModel->Aileron = OldAileron + MaxDelta;
	if(pModel->Aileron < OldAileron - MaxDelta)
		pModel->Aileron = OldAileron - MaxDelta;

	if(pModel->Rudder > OldRudder + MaxDelta)
		pModel->Rudder = OldRudder + MaxDelta;
	if(pModel->Rudder < OldRudder - MaxDelta)
		pModel->Rudder = OldRudder - MaxDelta;
#if BOB_LINUX
	{
		extern float bdg_break_since(AirStrucPtr); const float bs = bdg_break_since(ControlledAC);
		if (bs >= 0.0f && bs < 3.0f)
		{	FP aoa = pModel->MainPlaneList->aoa[0][0]; if (pModel->MainPlaneList->aoa[1][0] * pModel->MainPlaneList->aoa[1][0] > aoa * aoa) aoa = pModel->MainPlaneList->aoa[1][0];
			extern float bdg_g_limit(AirStrucPtr), bdg_g_capacity(AirStrucPtr);
			fprintf(stderr, "[brk] id=%d +%.2f man=%d st=%d dr=%.0f roll=%.0f p=%.0f rr=%.0f el0=%d el=%d ai0=%d ai=%d aoa=%.1f lim=%.1f fla=%.2f g=%.2f v=%.0f glim=%.1f gcap=%.2f ff=%d ll=%d\n",
			        int(ControlledAC->uniqueID.count), double(bs), int(ControlledAC->ai.manoeuvre), int(ControlledAC->ai.ManStep),
			        double(SWord(ControlledAC->ai.desiredroll)) * (360.0 / 65536.0), double(pModel->fRoll * 57.3), double(pModel->fPitch * 57.3), double(pModel->RotVel.z * 5730.0),
			        int(bdg_elev0), int(pModel->Elevator), int(bdg_ail0), int(pModel->Aileron), double(aoa * 57.3),
			        double(pModel->MainPlaneList->ACMmaxaoa * (256.0 + FP(ControlledAC->FlyingFactor())) / 512.0 * 57.3), double(fLimitAoa(ControlledAC)),
			        double(pModel->NettForce.y / (pModel->Mass * GRAVITY)), double(ControlledAC->vel_) * 1e-4, double(bdg_g_limit(ControlledAC)), double(bdg_g_capacity(ControlledAC)),
			        int(ControlledAC->FlyingFactor()), int(AcmMode[ACM_LIFTLIMIT] ? 1 : 0)); } }
#endif

	OldAoa = pModel->MainPlaneList->aoa[0][0];
	if(pModel->MainPlaneList->aoa[1][0] * pModel->MainPlaneList->aoa[1][0] > OldAoa * OldAoa)
		OldAoa = pModel->MainPlaneList->aoa[1][0];

	ActionAeroDeviceCommands (ControlledAC);

	Clear();
}

void AcmModel::ActionAeroDeviceCommands (AirStrucPtr const ControlledAC)
{
	PMODEL pModel = ControlledAC->fly.pModel;

	PAERODEVICE pAeroDevice = pModel->DeviceList;
	while (pAeroDevice != NULL)
	{

		ULong command = ((ULong)pAeroDevice->Type << 1) + ACM_AERODEVICE_START;

		if (AcmMode[(ACM_COMMAND)(command - 1)])
		{
			pAeroDevice->Attractor = 0x0000;
			AcmMode %= (ACM_COMMAND)(command - 1);
		}

		if (AcmMode[(ACM_COMMAND)command])
		{
			pAeroDevice->Attractor = 0x4000;
			AcmMode %= (ACM_COMMAND)command;
		}

		pAeroDevice->Action (ControlledAC, AeroDevice::CT_AUTO);

		pAeroDevice = pAeroDevice->List.NextItem ();
	}
}

inline void AcmModel::ModClimbRate (AirStrucPtr const ControlledAC)
{
}

inline void AcmModel::ModHeight (AirStrucPtr const ControlledAC)
{
}

inline void AcmModel::ModMinHeight (AirStrucPtr const ControlledAC)
{
	if (ControlledAC->fly.pModel->Pos.y - CtrlHeight < 0)	
		Pitch(ControlledAC->CalcBestClimbPitch());
}

inline void AcmModel::ModRollRate (AirStrucPtr const ControlledAC)
{
	PMODEL pModel = ControlledAC->fly.pModel;

	const	FP	MAXROLLRATEFACTOR = 100/FPIE;

	FP deltaroll = CtrlRollRate - pModel->RotVel.z;
	deltaroll = AngleSign (deltaroll);

	CtrlAileron = rollmodifier * MaxAileron * deltaroll * MAXROLLRATEFACTOR;
	ModAileron(ControlledAC);

#ifdef PRINT_AI_DATA
PrintVar(50, 23, "MRollR %.1f ", FP(CtrlRollRate * 57.3 * 100.0));
PrintVar(65, 23, "%.1f ", FP(pModel->RotVel.z * 57.3 * 100));
#endif
}

inline void AcmModel::ModRoll (AirStrucPtr const ControlledAC)
{
	PMODEL pModel = ControlledAC->fly.pModel;
	FP deltaroll = AngleSign (CtrlRoll - pModel->fRoll);
	FP aileron = deltaroll * rollmodifier;
	MODLIMIT(aileron, MaxAileron);
	pModel->Aileron = aileron;

#ifdef PRINT_AI_DATA
PrintVar(50, 23, "MRoll %.1f ", FP(CtrlRoll * 57.3));
PrintVar(65, 23, "%.1f ", FP(pModel->fRoll * 57.3));
#endif

}

inline void AcmModel::ModFastRoll (AirStrucPtr const ControlledAC)
{
	PMODEL pModel = ControlledAC->fly.pModel;

	FP deltaroll = AngleSign (CtrlRoll - pModel->fRoll);
	FP RollRate = pModel->RotVel.z;
	FP DesRollRate = deltaroll * 0.05;
	FP DesAileron  = (DesRollRate - RollRate) * 3.2767e6;
	MODLIMIT(DesAileron, MaxAileron);
	pModel->Aileron = DesAileron;

#ifdef PRINT_AI_DATA
PrintVar(50, 23, "MFastR %.1f ", FP(CtrlRoll * 57.3));
PrintVar(65, 23, "%.1f ", FP(pModel->fRoll * 57.3));
#endif

}

inline void AcmModel::ModKeepWingsLevel (AirStrucPtr const ControlledAC)
{
	PMODEL pModel = ControlledAC->fly.pModel;

	if ((pModel->fRoll > F1PIE2) && (pModel->fRoll < F3PIE2))
		CtrlRoll = FPIE;
	else
		CtrlRoll = 0;
	ModFastRoll(ControlledAC);
}

inline void AcmModel::SetThrust (AirStrucPtr const ControlledAC)
{
	PMODEL pModel = ControlledAC->fly.pModel;

	ControlledAC->fly.thrustpercent = CtrlThrust;
	pModel->ModelThrottle = CtrlThrust;
	for(PENGINE pEngine = pModel->EngineList; pEngine; pEngine = pEngine->List.NextItem() )
		pEngine->ThrottleSetting = pModel->ModelThrottle;
	AcmMode %= ACM_SETTHRUST;
}

inline void AcmModel::ModPitchRate (AirStrucPtr const ControlledAC)
{
	SLong	daileron;
	PMODEL pModel = ControlledAC->fly.pModel;

	daileron = -CtrlPitchRate/4;

	if (ControlledAC->roll >> ANGLES_180Deg)
		daileron = -daileron;
	if  (		(		(ControlledAC->roll << ANGLES_40Deg)
					&&	(daileron < 0)
				)
			||	(		(ControlledAC->roll >> ANGLES_320Deg)
					&&	(daileron > 0)
				)
		)
	{
		ModRoll(ControlledAC);
	}
	else
	{
		CtrlAileron = pModel->Aileron + daileron;
	}
	ModAileron(ControlledAC);
}


inline void AcmModel::ModAoA (AirStrucPtr const ControlledAC)
{
	PMODEL pModel = ControlledAC->fly.pModel;

	FP aoa0 = AngleSign (pModel->MainPlaneList->aoa[0][0]) + AngleSign (pModel->MainPlaneList->aoa[0][1]);
	FP aoa1 = AngleSign (pModel->MainPlaneList->aoa[1][0]) + AngleSign (pModel->MainPlaneList->aoa[1][1]);
	aoa0 *= 0.5;
	aoa1 *= 0.5;
	aoa0 = (aoa1+aoa0)/2;

	CtrlAoA = AngleSign (CtrlAoA);
	FP deltapitch = aoa0 - CtrlAoA;

	pModel->Elevator = aoamodifier * deltapitch;
	MODLIMIT(pModel->Elevator, MaxElevatorForTightTurn);
	pModel->Elevator *= fLimitAoa(ControlledAC);

#ifdef PRINT_AI_DATA
	PrintVar(50, 24, "MAoa %.1f ", FP(CtrlAoA * 57.3));
	PrintVar(65, 24, "%.1f ", FP(aoa0 * 57.3));
#endif

}

inline void AcmModel::ModRelAoA (AirStrucPtr const ControlledAC)
{
#ifdef PRINT_AI_DATA
PrintString(50, 23, "ModRelAoa                   ");
PrintString(50, 24, "PitchModifier Int           ");
#endif
	PMODEL pModel = ControlledAC->fly.pModel;

	UByte	FlyingFactor = ControlledAC->FlyingFactor();
	FP aoa0 = AngleSign (pModel->MainPlaneList->aoa[0][0]) + AngleSign (pModel->MainPlaneList->aoa[0][1]);
	FP aoa1 = AngleSign (pModel->MainPlaneList->aoa[1][0]) + AngleSign (pModel->MainPlaneList->aoa[1][1]);
	aoa0 *= 0.5;
	aoa1 *= 0.5;

	FP maxaoa = pModel->MainPlaneList->ACMmaxaoa;

	if (aoa0 < aoa1)
		aoa0 = aoa1;

	FP deltapitch = aoa0 - (maxaoa - CtrlAoA);

	if  (	(!NearMaxAoA(ControlledAC))
		||	(deltapitch > 0)
		)
	{
		if (deltapitch > DeltaPitchForMaxElevator)
			pModel->Elevator = MaxElevatorForTightTurn;
		else if (deltapitch < -DeltaPitchForMaxElevator)
			pModel->Elevator = -MaxElevatorForTightTurn;
		else
			pModel->Elevator =  pitchmodifier * MaxElevatorForTightTurn * deltapitch / DeltaPitchForMaxElevator;

		if (deltapitchsum > IntPitchForMaxElevator)
		{
			pModel->Elevator += MaxElevatorForTightTurn;
			deltapitchsum = IntPitchForMaxElevator;
		}
		else if (deltapitchsum < -IntPitchForMaxElevator)
		{
			pModel->Elevator -= MaxElevatorForTightTurn;
			deltapitchsum = -IntPitchForMaxElevator;
		}
		else
			pModel->Elevator +=  pitchintmodifier *MaxElevatorForTightTurn * deltapitchsum / IntPitchForMaxElevator;


		if (pModel->Elevator > MaxElevatorForTightTurn)
			pModel->Elevator = MaxElevatorForTightTurn;
		if (pModel->Elevator < -MaxElevatorForTightTurn)
			pModel->Elevator = -MaxElevatorForTightTurn;


		if  (		(ControlledAC->roll > ANGLES_90Deg)
				&&	(ControlledAC->roll < ANGLES_270Deg)
			)
				pModel->Elevator = -pModel->Elevator; 

		lastdeltapitch = deltapitch;
		deltapitchsum += deltapitch;

	}

}


Bool AcmModel::NearMaxAoA(AirStrucPtr const ControlledAC)
{
	PMODEL pModel = ControlledAC->fly.pModel;

	UByte	FlyingFactor = ControlledAC->FlyingFactor();
	FP aoa0 = AngleSign (pModel->MainPlaneList->aoa[0][1]);
	FP aoa1 = AngleSign (pModel->MainPlaneList->aoa[1][1]);

	FP maxaoa = pModel->MainPlaneList->ACMmaxaoa;

#ifdef PRINT_AI_DATA
	PrintString(60, 6, "               ");
#endif
	if( (aoa0 > maxaoa) || (aoa1 > maxaoa) )
	{
		CtrlElevator = 0;
		if (CtrlElevator > 0)
			CtrlElevator = 0;
		ModElevator(ControlledAC);	
#ifdef PRINT_AI_DATA
		PrintString(60, 6, "**** STALL ****");
#endif
		return (TRUE);
	}
	else
		return(FALSE);
}

FP AcmModel::fLimitAoa(AirStrucPtr const ControlledAC)
{
	FP retval = 1;
	PMODEL pModel = ControlledAC->fly.pModel;
	FP aoa	  = pModel->MainPlaneList->aoa[0][0];
	if(pModel->MainPlaneList->aoa[1][0] * pModel->MainPlaneList->aoa[1][0] > aoa * aoa)
		aoa = pModel->MainPlaneList->aoa[1][0];
	FP maxaoa = pModel->MainPlaneList->ACMmaxaoa * (256.0 + FP(ControlledAC->FlyingFactor())) / 512.0;

	FP AoaRate = (aoa - OldAoa) / MODEL_DT;
	if(aoa * AoaRate > 0)
	{
		if(aoa < 0) 
		{
			maxaoa *= -1;
			AoaRate *= -1;
		}
		FP f_aoa = 0.1 + (1.0 - 0.90 * aoa / maxaoa) * 0.0025 / AoaRate;
		MODMAXMIN(f_aoa, 0.1, 1);
		retval = f_aoa;
	}

#ifdef PRINT_AI_DATA
	PrintVar(45, 8 ,"MAoa %.1f ", FP(maxaoa * 57.3));
	PrintVar(55, 8 ,"FAoa %.2f ", FP(retval));
	
	static float aveaoa = 0;
	aveaoa = (aoa + 9 * aveaoa) / 10;
	PrintVar(45, 10 ,"AAoa %.2f ", FP(aveaoa * 57.3));
#endif

	return(retval);
}

inline void AcmModel::ModPitch (AirStrucPtr const ControlledAC)
{
	PMODEL pModel = ControlledAC->fly.pModel;
	FP deltapitch = AngleSign(CtrlPitch) - AngleSign(Rowan2Rads(ControlledAC->pitch));
	FP tempelev   = -pitchmodifier * deltapitch;

	Float sin, cos;								
	Math_Lib.high_sin_cos(ControlledAC->roll, sin, cos);
	pModel->Elevator = tempelev;
	if(cos < 0) 
		pModel->Elevator *= cos;
	MODLIMIT(pModel->Elevator, MaxElevatorForTightTurn);
	pModel->Elevator *= fLimitAoa(ControlledAC);

	pModel->Rudder   = tempelev * sin;

#ifdef PRINT_AI_DATA
PrintVar(50, 24, "MPitch %.1f ", FP(CtrlPitch * 57.3));
PrintVar(65, 24, "%.1f ", FP(ControlledAC->pitch / 182.04));
#endif

}

inline void AcmModel::ModVelPitch (AirStrucPtr const ControlledAC)
{
	PMODEL pModel = ControlledAC->fly.pModel;
	FP deltapitch = AngleSign(CtrlPitch) - AngleSign(Rowan2Rads(ControlledAC->fly.cpitch));
	FP tempelev   = -pitchmodifier * deltapitch;

	Float sin, cos;								
	Math_Lib.high_sin_cos(ControlledAC->roll, sin, cos);
	pModel->Elevator = tempelev;
	if(cos < 0) 
		pModel->Elevator *= cos;
	MODLIMIT(pModel->Elevator, MaxElevatorForTightTurn);
	pModel->Elevator *= fLimitAoa(ControlledAC);

	pModel->Rudder   = tempelev * sin;

#ifdef PRINT_AI_DATA
PrintVar(50, 24, "MVelP %.1f ", FP(CtrlPitch * 57.3));
PrintVar(65, 24, "%.1f ", FP(ControlledAC->fly.cpitch / 182.04));
#endif

}

inline void AcmModel::ModSpeed (AirStrucPtr const ControlledAC)
{
}

inline void AcmModel::ModSpeedWithElevators (AirStrucPtr const ControlledAC)
{
#ifdef PRINT_AI_DATA
PrintString(50, 23, "ModSpeedWithElevators       ");
PrintString(50, 24, "PitchIntModifier            ");
#endif
}

inline void AcmModel::ModTurnRate (AirStrucPtr const ControlledAC)
{
	PMODEL pModel = ControlledAC->fly.pModel;
	pModel->Elevator = -turnmodifier * CtrlTurnRate;
	MODLIMIT(pModel->Elevator, MaxElevatorForTightTurn);
	pModel->Elevator *= fLimitAoa(ControlledAC);

#ifdef PRINT_AI_DATA
PrintVar(50, 24, "MTurn %.1f ", FP(CtrlTurnRate * 57.3 * 100.0));
PrintVar(65, 24, "%.1f ", FP(-pModel->RotVel.x * 57.3 * 100.0));
#endif

}

inline void AcmModel::ModVector (AirStrucPtr const ControlledAC)
{
}


void AcmModel::ModYawRate(AirStrucPtr const ControlledAC)
{
	PMODEL pModel = ControlledAC->fly.pModel;

	FP velmodifier = 1;
	FP modifier = yawmodifier * velmodifier * velmodifier;
	FP intmodifier = yawintmodifier * velmodifier * velmodifier;

	FP	distancemod = 0.00001 * (ControlledAC->Range - METRES500);
	if (distancemod < 0)
		distancemod = 0;
	if (distancemod > 1)
		distancemod = 1;
	else
		distancemod = 1 - distancemod;

	int MaxIntRudder  = MaxElevatorForTightTurn/4;
 
	FP delta = OldCtrlYawRate - CtrlYawRate;
	if (delta < 0)
		delta = -delta;
	if(delta > 0.05)
	{
		deltayawsum = 0;
		OldCtrlYawRate = CtrlYawRate;
	}
 


		if (CtrlYawRate < -.5)
			pModel->Rudder = -modifier *  MaxElevatorForTightTurn * 0.5;
		else if (CtrlYawRate > 0.5)
			pModel->Rudder = modifier * MaxElevatorForTightTurn * 0.5;
		else
			pModel->Rudder =   modifier * MaxElevatorForTightTurn * CtrlYawRate;

		if (deltayawsum > 40)
		{
			pModel->Rudder += intmodifier *MaxIntRudder;
			if (CtrlYawRate < 0)
				deltayawsum += CtrlYawRate;
		}
		else if (deltayawsum < -40)
		{
			pModel->Rudder -= intmodifier *MaxIntRudder;
			if (CtrlYawRate >= 0)
				deltayawsum += CtrlYawRate;
		}
		else
		{
			pModel->Rudder +=  intmodifier * MaxIntRudder * deltayawsum / 40;
			deltayawsum += CtrlYawRate;
		}
		pModel->Rudder = pModel->Rudder * distancemod;
}


void AcmModel::ZeroIntControl()
{
	deltayawsum = 0;
	deltarollsum = 0;
	deltapitchsum = 0;

}


void AcmModel::ModLiftLimit (AirStrucPtr const ControlledAC)
{
	PMODEL pModel = ControlledAC->fly.pModel;
	CtrlAoA = pModel->MainPlaneList->ACMmaxaoa * (256.0 + FP(ControlledAC->FlyingFactor())) / 512.0;
	ModAoA(ControlledAC);

#ifdef PRINT_AI_DATA
PrintVar(50, 24, "MLift %.1f ", FP(CtrlAoA * 57.3));
#endif

}


void AcmModel::ModZeroSpecificPower (AirStrucPtr const ControlledAC)
{
	ModLiftLimit(ControlledAC);

#ifdef PRINT_AI_DATA
PrintVar(50, 24, "M0_SP %.0f ", FP(0));
#endif

}

void AcmModel::StayVertical (AirStrucPtr const ControlledAC)
{
	AcmMode |= ACM_STAYVERTICAL;
	ModStayVertical (TRUE);
}


inline void AcmModel::ModRudder(AirStrucPtr const ControlledAC)
{
	ControlledAC->fly.pModel->Rudder = CtrlRudder;

}


inline void AcmModel::ModElevator(AirStrucPtr const ControlledAC)
{
	ControlledAC->fly.pModel->Elevator = CtrlElevator;

}


inline void AcmModel::ModAileron(AirStrucPtr const ControlledAC)
{
	ControlledAC->fly.pModel->Aileron = CtrlAileron;

}


inline void AcmModel::ModStayVertical (Bool Init)
{
}

Bool AcmModel::Logic (AirStrucPtr const ControlledAC)
{
	return FALSE;
}

void AcmModel::Control (FORI& Ori, FP Speed)
{
}

inline SWord DeltaAngle (UWord a1, UWord a2)
{
	SLong dif = (SLong)a2 - (SLong)a1;
	if (dif > 32767) dif = dif - 65536;
	if (dif < -32768) dif = 65536 + dif;
	return (SWord)dif;
}

FP DeltaAngle (FP a1, FP a2)
{
	FP dif = a2 - a1;
	if (dif > FPIE) dif = dif - F2PIE;
	if (dif < -FPIE) dif = F2PIE + dif;
	return dif;
}

SWord ControlAttractor (SWord val, SWord att, UWord rate)
{
	SLong dval = (SLong)(att - val);
	if (dval > 0)
	{
		dval >>= rate;
		if (!dval) dval = 1;
		val += dval;
		return val;
	}
	if (dval < 0)
	{
		dval = -dval;
		dval >>= rate;
		if (!dval) dval = 1;
		val -= dval;
		return val;
	}
	return val;
}

SWord CtrlShiftRight (SWord val, SWord shift)
{
	if (!val) return val;
	val = val >> shift;
	if (!val) val = 1;
	return val;
}

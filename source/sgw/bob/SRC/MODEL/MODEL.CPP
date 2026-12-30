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

#ifndef	NDEBUG
#endif

#include <stdio.h>
#include <string.h>

#include "DOSDEFS.H"
#include "MONOTXT.H"
#include "WORLDINC.H"
#include "MODVEC.H"
#include "MODEL.H"
#include "RANGES.H"
#include "MYANGLES.H"
#include "PLANETYP.H"
#include "COLLIDED.H"
#include "MYTIME.H"
#include "MYERROR.H"
#include "SAVEGAME.H"
#include "3DINSTR.H"
#include "MILES.H"
#include "REPLAY.H"
#include "PERSONS2.H"
#include "FLYMODEL.H"
#include "stdio.h"
#include "AERODEV.H"
#include	"FASTMATH.H"
#include	"SQDDIARY.H"
#include	"GRID.H"

extern Replay _Replay;

#ifdef DISPLAY_MONO_DATA
#pragma message(__HERE__ "Mono fm output enabled!!!!!!!!!!!")
#else
#pragma message(__HERE__ "Mono fm output disabled")
#endif

static FCRD AveRotVel;

extern WayPoint WP_PATROL_BASE0;
extern WayPoint WP_PATROL_BASE1;

PMODEL ModelList = NULL;

SWord Model::stretchyNeck;

Bool NewModel (AirStrucPtr const ControlledAC)
{

	static ULong Count = 0;

	ControlledAC->fly.AeroDeviceCnt = 0;
	ControlledAC->fly.pModel = NULL;
	ControlledAC->fly.pModel = new Model ();
	if (ControlledAC->fly.pModel == NULL)
		return FALSE;

	ControlledAC->fly.pModel->Ident = Count;
	Count ++;

	ControlledAC->fly.pModel->FrameCount = ControlledAC->uniqueID.count;

	ControlledAC->fly.pAcmModel = &ControlledAC->fly.pModel->ACMModel;
	ControlledAC->fly.pInst = &ControlledAC->fly.pModel->Inst;
	ControlledAC->World.X = 0;
	ControlledAC->World.Y = 0;
	ControlledAC->World.Z = 0;

	return TRUE;
}

void DeleteModel (AirStrucPtr const ControlledAC)
{
	if (ControlledAC->fly.pModel != NULL)
	{
		delete ControlledAC->fly.pModel;
		ControlledAC->fly.pModel = NULL;
	}
}	

Model::Model ()
{
	NullVec (Pos);
	NullOri (Ori);

	NullVec (Vel);
	NullVec (ShapeCoG);

	EngineList = NULL;
	GearList = NULL;
	AnimList = NULL;
	ThrustList = NULL;
	SurfaceList = NULL;
	MainPlaneList = NULL;
	CylinderList = NULL;
	DeviceList = NULL;

	ControlLossV0 = 150;
	ControlLossV1 = 180;
	
	ControlForce = 100;
	BuffetForce  = 100; 

	List.Attach (&ModelList, this);

	CrashTime = 0;

}

Model::~Model ()
{
	ClearLists ();
	List.Detach (this);
}

void Model::ClearLists ()
{
	while (EngineList != NULL) delete EngineList;
	while (GearList != NULL) delete GearList;
 	while (AnimList != NULL) delete AnimList;

	while (ThrustList != NULL) delete ThrustList;
	while (SurfaceList != NULL) delete SurfaceList;
	while (MainPlaneList != NULL) delete MainPlaneList;
	while (CylinderList != NULL) delete CylinderList;
	while (DeviceList != NULL) delete DeviceList;
}

void Model::Initialise (AirStrucPtr const ControlledAC, Bool status)
{
	FirstCycle = TRUE;
	Type = AT_VOID;
#if defined(BOB_LINUX)
	WingStrain = WingUltT = WingClock = 0;  WingSettle = 2.0;  WingLimSet = 0;  WingOverFlag = 0;  WingOver = 0;
#endif

	Spinning = FALSE;

	ACMModel.Clear ();;

	Controlled = status;
	bACM = FALSE;
	RestartEngine = FALSE;

	ACMModel.Null ();

	NullVec(Vel);
	NullVec(RotVel);
	NullVec(AveRotVel);

	NullVec (Acc);
	NullVec (RotAcc);
	NullVec (NettForce);
	NullVec (NettMoment);

	NullVec (StoresForce);
	NullVec (StoresMoment);
	TotalBuffet = 0.0;

	AmbDensity = 0.0001225;
	AmbTemp = 288.15;
	AmbPres = 10.3215;
	NullVec (AirVel);
	AirSpeed = 0;
	DynamicPressure = 0;
	CheatAcc.x = 32767;
	CheatAcc.y = 32767;
	CheatAcc.z = 32767;
	Blood = 1;

	EmergencyGearUsed = FALSE;
	GearTouched = FALSE;
	GearSkid = FALSE;
	if(ControlledAC->ai.homebase)
		GroundHeight = ControlledAC->ai.homebase->World.Y;
	else
		GroundHeight = 0;

	Mass = 0;
	NullVec (RotInertia);
	NullVec (InertiaMoment);

	fRoll = 0;
	fPitch = 0;
	fHdg = 0;

	Inst.Null ();


	Elevator = 0;
	Aileron = 0;
	Rudder = 0;
	ElevatorTrim = 0;
	AileronTrim = 0;
	RudderTrim = 0;
	BombingPhase = 0;

	ModelThrottle = 100;
	ModelPropSetting = 100;
	BoostCutout = false;
	LeftWheelBrake = 0;
	RightWheelBrake = 0;

	PowerBoost = 1;
	MaxG = 9;
	MinG = -4;
	FuelCockType = FC_VOID;

	ContrailDuration = 0;

	SlipstreamRudder = 0;

#ifdef RESET_AC_POS
	if (Controlled)
	{
		if (ControlledAC->World.X == 0)
		{
			ControlledAC->World.X = 0x1215242;
			ControlledAC->World.Y = FT_15000;
			ControlledAC->World.Y = FT_2000;
			ControlledAC->World.Z = 0x194049c;
		}
	}
	if (!Controlled)
	{
		if (ControlledAC->World.X == 0)
		{
			ControlledAC->World.X = 0x1215242;
			ControlledAC->World.Y = FT_15000;
			ControlledAC->World.Y = FT_2000;
			ControlledAC->World.Z = 0x194049c;
		}
		ControlledAC->World.Y = FT_15000;
		ControlledAC->World.Y = FT_2000;
	}

	{
		ControlledAC->vel *= 8;
	}

#endif

#if defined(BOB_LINUX)
	if (Controlled && ControlledAC->vel_ < ControlledAC->classtype->minvel && !getenv("BOB_NO_PEN"))
	{
		extern int rowan_bdg_int(const char*, int); extern int bdg_quick_takeoff_field();
		static const struct { int uid; SLong x, elev, z; UWord hdg; } pens[] = {
			{ 0x3375, 0x1d5d651, 0x28eb, 0x2649d37, 0x871c },
			{ 0x3377, 0x1b4dc7a, 0x35e0, 0x1f941a8, 0xfd27 },
			{ 0x3379, 0x1c0aa00, 0x3a6c, 0x1fd7641, 0xa71c },
			{ 0x337a, 0x17bac2d, 0x0493, 0x1b225c5, 0xfdde },
			{ 0x34e5, 0x1d4c948, 0x01dc, 0x0e6769b, 0x8b60 },
			{ 0x34f4, 0x2748ade, 0x01a4, 0x1cd281a, 0xc666 },
			{ 0x34ff, 0x277584d, 0x04ac, 0x1497fe5, 0x16c1 } };
		const int af = rowan_bdg_int("START_FROM_PEN", 0) ? bdg_quick_takeoff_field() : 0;
		for (int i = 0; af && i < int(sizeof pens / sizeof pens[0]); i++)
			if (pens[i].uid == af)
			{
				const double dx = double(ControlledAC->World.X - pens[i].x), dz = double(ControlledAC->World.Z - pens[i].z);
				const bool nearby = dx * dx + dz * dz < 4.0e5 * 4.0e5;
				if (getenv("BOB_TRACE_PEN"))
					fprintf(stderr, "[pen] field 0x%x: player %.0f m from its pen -> %s\n", af, sqrt(dx * dx + dz * dz) / 100.0,
					        nearby ? "start in the pen" : "field start");
				if (nearby)
				{
					ResetAngles(ControlledAC, pens[i].hdg, 1792, 0);
					ResetPosition(ControlledAC, pens[i].x, 170 + pens[i].elev, pens[i].z);
				}
				break;
			}
	}
#endif
	UpdateModel (ControlledAC);
	SetupAircraft (ControlledAC);
	UpdateAirStruc (ControlledAC);

	if(		(	(ControlledAC->movecode == AUTO_WAIT4TIME)
			||	(ControlledAC->movecode == AUTO_TAKEOFF)
			||	(ControlledAC->movecode == AUTO_TRAININGTAKEOFF)
			||	(ControlledAC->movecode == AUTO_LANDING)
			||	(ControlledAC->movecode == AUTO_TRAININGLANDING)	)
		&&	(ControlledAC->vel_ < ControlledAC->classtype->minvel)	)
		GearDown(ControlledAC);
	else
		GearUp (ControlledAC);

	SHAPE.BombBayDoors(ControlledAC, ANIM_BOMBDOORS_CLOSE, true);

	ControlledAC->ai.desiredturn = 0;

	fixgunsight = true;


	if (Controlled)
	{
		switch(Type)
		{
			case AT_SPITFIRE:
			{	
				Inst.SetFuelGaugeSelector(0, 11700000, 1, 9500000, -1, -1, -1, -1);
				break;
			}
			case AT_HURRICANE:
			{	
				Inst.SetFuelGaugeSelector(0, 11700000, 2, 9500000, 1, 11700000, -1, -1);
				break;
			}
			case AT_BF109:
			{	
				Inst.SetFuelGaugeSelector(0, 30000000, -1, -1, -1, -1, -1, -1);
				break;
			}
			case AT_BF110:
			{	
				Inst.SetFuelGaugeSelector(2, 30000000, 0, 30000000, 1, 30000000, 3, 30000000);
				break;
			}
			case AT_JU87B:
			{	
				Inst.SetFuelGaugeSelector(0, 19500000, 1, 19500000, -1, -1, -1, -1);
				break;
			}
		}

		animptr	oldadptr	= ControlledAC->Anim;

		Inst.DialCnt = 0;
		Inst.DialSrcCnt = 0;
		Inst.TimedDialCnt = 0;

		ControlledAC->Anim = (AnimSizeField)sizeof(AircraftAnimData);
		ControlledAC->Anim = (AnimFlagField)((1<<MINANIM) + (1<<AIRCRAFTANIM) + (1<<POLYPITANIM));
		PolyPitAnimData*	adptr = (PolyPitAnimData*) ControlledAC->Anim;

		switch(Type)
		{
			case AT_SPITFIRE:
			{
				Inst.AddAutoDial(adptr,&adptr->acairspeed,&Inst,&Inst.I_IndicatedAirSpeed, 50.0, 400.0, 1.55);
				Inst.AddAutoDial(adptr,&adptr->acclimb,&Inst,&Inst.I_RateOfClimb, -4000.0, 4000.0);
				Inst.AddAutoDial(adptr,&adptr->acaltitude,&Inst,&Inst.I_Altitude, 0.0, 100000.0);
				Inst.AddAutoDial(adptr,&adptr->acalt10,&Inst,&Inst.I_Altitude, 0.0, 100000.0, 10);
				Inst.AddAutoDial(adptr,&adptr->acalt100,&Inst,&Inst.I_Altitude, 0.0, 100000.0, 100);
				Inst.AddAutoDial(adptr,&adptr->acturn,&Inst,&Inst.I_Turn, -4.0, 4.0);
				Inst.AddAutoDial(adptr,&adptr->acslip,&Inst,&Inst.I_Slip, -20.0, 20.0);
				Inst.AddAutoDial(adptr,&adptr->acelevatortrim,&Inst,&Inst.I_ElevatorTrimTab, -32767, 32767);
				Inst.AddAutoDial(adptr,&adptr->acfuelcontent,&Inst,&Inst.I_FuelContents, 0, 255);
				Inst.AddAutoDial(adptr,&adptr->acenginespeed,&Inst,&Inst.I_EngineRpm0, 0.0, 10000.0);
				Inst.AddAutoDial(adptr,&adptr->acboost,&Inst,&Inst.I_Boost0, 0.0, 13.0);
				Inst.AddAutoDial(adptr,&adptr->acvoltmeter,&Inst,&Inst.I_VoltMeter, 0.0, 24.0);

				Inst.AddAutoDial(adptr,&adptr->acfuelpressure,&Inst,&Inst.I_FuelPressure, 0, 150);
				Inst.AddAutoDial(adptr,&adptr->acoilpressure,&Inst,&Inst.I_OilPressure, 0, 150);
				Inst.AddAutoDial(adptr,&adptr->acoiltemp,&Inst,&Inst.I_OilTemperature, 0, 150);
				Inst.AddAutoDial(adptr,&adptr->acradiatortemp,&Inst,&Inst.I_RadiatorTemperature0, 0, 150);

				Inst.AddAutoDial(adptr,&adptr->accompass,&Inst,&Inst.I_Heading, 0, 360);
				Inst.AddAutoDial(adptr,&adptr->acdirection,&Inst,&Inst.I_Heading, 0, 360);

				Inst.AddAutoDial(adptr,&adptr->acundercarriage, &Inst,&Inst.I_UndercarraigePosition0, 0, 255);

				Inst.AddAutoDial(adptr,&adptr->i_throttle, &Inst,&Inst.C_Throttle0, 0.0, 100.0);
				Inst.AddAutoDial(adptr,&adptr->i_proppitch, &Inst,&Inst.C_PropPitch0, 0.0, 100.0);
				Inst.AddAutoDial(adptr,&adptr->i_flaps,&Inst,&Inst.C_FlapLever, 0, 1);
				Inst.AddAutoDial(adptr,&adptr->i_undercarriage,&Inst,&Inst.C_UndercarraigeLever, 0, 1);
				Inst.AddAutoDial(adptr,&adptr->i_emergencyunder,&Inst,&Inst.C_EmergencyUndercarraige, 0, 1);
				Inst.AddAutoDial(adptr,&adptr->i_hoodcatch,&Inst,&Inst.C_HoodCatch, 0, 1);
				Inst.AddAutoDial(adptr,&adptr->i_magnetos,&Inst,&Inst.C_Magnetos0, 0, 3);
				Inst.AddAutoDial(adptr,&adptr->i_fuelcock,&Inst,&Inst.C_FuelCock0, 0, 3);
				Inst.AddAutoDial(adptr,&adptr->i_enginestarter,&Inst,&Inst.C_StarterButton0, 0, 1);
				Inst.AddAutoDial(adptr,&adptr->i_elevator,&Inst,&Inst.C_ElevatorTrim, -32767.0, 32767.0);
				Inst.AddAutoDial(adptr,&adptr->i_rudder,&Inst,&Inst.C_RudderTrim, -32767.0, 32767.0);
				Inst.AddAutoDial(adptr,&adptr->i_primer,&Inst,&Inst.C_PrimerPump0, 0, 256);
				Inst.AddAutoDial(adptr,&adptr->acgyrocompass,&Inst,&Inst.I_Heading, 0, 360);

				Inst.AddAutoDial(adptr,&adptr->i_fueltankselect,&Inst,&Inst.C_FuelGuageSelector, 0, 2);

				break;
			}

			case AT_HURRICANE:
			{
				Inst.AddAutoDial(adptr,&adptr->acairspeed,&Inst,&Inst.I_IndicatedAirSpeed, 50.0, 400.0, 1.55);
				Inst.AddAutoDial(adptr,&adptr->acclimb,&Inst,&Inst.I_RateOfClimb, -4000.0, 4000.0);
				Inst.AddAutoDial(adptr,&adptr->acaltitude,&Inst,&Inst.I_Altitude, 0, 100000);
				Inst.AddAutoDial(adptr,&adptr->acalt10,&Inst,&Inst.I_Altitude, 0, 100000, 10);
				Inst.AddAutoDial(adptr,&adptr->acalt100,&Inst,&Inst.I_Altitude, 0, 100000, 100);
				Inst.AddAutoDial(adptr,&adptr->acturn,&Inst,&Inst.I_Turn, -4.0, 4.0);
				Inst.AddAutoDial(adptr,&adptr->acslip,&Inst,&Inst.I_Slip, -20.0, 20.0);
				Inst.AddAutoDial(adptr,&adptr->acfuelcontent,&Inst,&Inst.I_FuelContents, 0, 255);
				Inst.AddAutoDial(adptr,&adptr->acenginespeed,&Inst,&Inst.I_EngineRpm0, 0.0, 10000.0);
				Inst.AddAutoDial(adptr,&adptr->acboost,&Inst,&Inst.I_Boost0, 0.0, 13.5);
				Inst.AddAutoDial(adptr,&adptr->acvoltmeter,&Inst,&Inst.I_VoltMeter, 0.0, 24.0);
				Inst.AddAutoDial(adptr,&adptr->acflapindicator,&Inst,&Inst.I_FlapsIndicator, 0, 16384);

				Inst.AddAutoDial(adptr,&adptr->acfuelpressure,&Inst,&Inst.I_FuelPressure, 0, 150);
				Inst.AddAutoDial(adptr,&adptr->acoilpressure,&Inst,&Inst.I_OilPressure, 0, 150);
				Inst.AddAutoDial(adptr,&adptr->acoiltemp,&Inst,&Inst.I_OilTemperature, 0, 150);
				Inst.AddAutoDial(adptr,&adptr->acradiatortemp,&Inst,&Inst.I_RadiatorTemperature0, 0, 150);

				Inst.AddAutoDial(adptr,&adptr->accompass,&Inst,&Inst.I_Heading, 0, 360);
				Inst.AddAutoDial(adptr,&adptr->acdirection,&Inst,&Inst.I_Heading, 0, 360);

				Inst.AddAutoDial(adptr,&adptr->acundercarriage, &Inst,&Inst.I_UndercarraigePosition0, 0, 255);
				Inst.AddAutoDial(adptr,&adptr->acundercarriage2, &Inst,&Inst.I_UndercarraigePosition1, 0, 255);

				Inst.AddAutoDial(adptr,&adptr->i_throttle, &Inst,&Inst.C_Throttle0, 0, 100);
				Inst.AddAutoDial(adptr,&adptr->i_proppitch, &Inst,&Inst.C_PropPitch0, 0, 100);
				Inst.AddAutoDial(adptr,&adptr->i_flaps,&Inst,&Inst.C_FlapLever, -1, 1);
				Inst.AddAutoDial(adptr,&adptr->i_undercarriage,&Inst,&Inst.C_UndercarraigeLever, -1, 1);
				Inst.AddAutoDial(adptr,&adptr->i_emergencyunder,&Inst,&Inst.C_EmergencyUndercarraige, 0, 1);
				Inst.AddAutoDial(adptr,&adptr->i_hoodcatch,&Inst,&Inst.C_HoodCatch, 0, 1);
				Inst.AddAutoDial(adptr,&adptr->i_magnetos,&Inst,&Inst.C_Magnetos0, 0, 3);
				Inst.AddAutoDial(adptr,&adptr->i_fuelcock,&Inst,&Inst.C_FuelCock0, 0, 2);
				Inst.AddAutoDial(adptr,&adptr->i_enginestarter,&Inst,&Inst.C_StarterButton0, 0, 1);
				Inst.AddAutoDial(adptr,&adptr->i_boostcutout,&Inst,&Inst.C_BoostControlCutout, 0, 1);
				Inst.AddAutoDial(adptr,&adptr->i_fueltankselect,&Inst,&Inst.C_FuelGuageSelector, 0, 2);
				Inst.AddAutoDial(adptr,&adptr->i_primer,&Inst,&Inst.C_PrimerPump0, 0, 255);
				Inst.AddAutoDial(adptr,&adptr->i_elevator,&Inst,&Inst.C_ElevatorTrim, -32767, 32767);
				Inst.AddAutoDial(adptr,&adptr->i_rudder,&Inst,&Inst.C_RudderTrim, -32767, 32767);

				Inst.AddAutoDial(adptr,&adptr->acunderflap,&Inst,&Inst.C_H_Gate,0,4);

				Inst.AddAutoDial(adptr,&adptr->acgyrocompass,&Inst,&Inst.I_Heading, 0, 360);
				break;
			}

			case AT_BF109:
			{
				Inst.AddAutoDial(adptr,&adptr->acairspeed,&Inst,&Inst.I_IndicatedAirSpeed, 100.0, 750.0);
				Inst.AddAutoDial(adptr,&adptr->acaltitude,&Inst,&Inst.I_Altitude, 0., 100000.);
				Inst.AddAutoDial(adptr,&adptr->acalt10,&Inst,&Inst.I_Altitude, 0., 100000., 10.);
				Inst.AddAutoDial(adptr,&adptr->acalt100,&Inst,&Inst.I_Altitude, 0., 100000., 100.);
				Inst.AddAutoDial(adptr,&adptr->acturn,&Inst,&Inst.I_Turn, -4.0, 4.0);
				Inst.AddAutoDial(adptr,&adptr->acslip,&Inst,&Inst.I_Slip, -20.0, 20.0);
				Inst.AddAutoDial(adptr,&adptr->acfuelcontent,&Inst,&Inst.I_FuelContents, 0, 255);
				Inst.AddAutoDial(adptr,&adptr->acenginespeed,&Inst,&Inst.I_EngineRpm0, 300.0, 3800.0);
				Inst.AddAutoDial(adptr,&adptr->acboost,&Inst,&Inst.I_Boost0, 1.0, 2.0);

				Inst.AddAutoDial(adptr,&adptr->acfuelpressure,&Inst,&Inst.I_FuelPressure, 0, 150);
				Inst.AddAutoDial(adptr,&adptr->acoilpressure,&Inst,&Inst.I_OilPressure, 0, 150);
				Inst.AddAutoDial(adptr,&adptr->acoiltemp,&Inst,&Inst.I_OilTemperature, 0, 120);
				Inst.AddAutoDial(adptr,&adptr->acradiatortemp,&Inst,&Inst.I_RadiatorTemperature0, 0, 120);
				Inst.AddAutoDial(adptr,&adptr->acproppitch01,&Inst,&Inst.I_PropPitch0, 0.0, 120.0);
				Inst.AddAutoDial(adptr,&adptr->acproppitch02,&Inst,&Inst.I_PropPitch0, 0.0, 100.0, 10.0);
				Inst.AddAutoDial(adptr,&adptr->acgearindicator, &Inst,&Inst.I_MechanicalUndercarraigeIndicator, 0, 127);

				Inst.AddAutoDial(adptr,&adptr->acundercarriage, &Inst,&Inst.I_UndercarraigePosition0, 0, 255);
				Inst.AddAutoDial(adptr,&adptr->acundercarriage2, &Inst,&Inst.I_UndercarraigePosition1, 0, 255);

				Inst.AddAutoDial(adptr,&adptr->accompass,&Inst,&Inst.I_Heading, 0, 360);
				Inst.AddAutoDial(adptr,&adptr->acdirection,&Inst,&Inst.I_Heading, 0, 360);

				Inst.AddAutoDial(adptr,&adptr->i_throttle, &Inst,&Inst.C_Throttle0, 0, 100);
				Inst.AddAutoDial(adptr,&adptr->i_proppitch, &Inst,&Inst.C_PropPitch0, 0, 100);
				Inst.AddAutoDial(adptr,&adptr->i_flaps,&Inst,&Inst.C_FlapLever, 0, 16384);
				Inst.AddAutoDial(adptr,&adptr->i_undercarriage,&Inst,&Inst.C_UndercarraigeLever, 0, 1);
				Inst.AddAutoDial(adptr,&adptr->i_emergencyunder,&Inst,&Inst.C_EmergencyUndercarraige, 0, 1);
				Inst.AddAutoDial(adptr,&adptr->i_hoodcatch,&Inst,&Inst.C_HoodCatch, 0, 1);
				Inst.AddAutoDial(adptr,&adptr->i_magnetos,&Inst,&Inst.C_Magnetos0, 0, 3);
				Inst.AddAutoDial(adptr,&adptr->i_fuelcock,&Inst,&Inst.C_FuelCock0, 0, 1);
				Inst.AddAutoDial(adptr,&adptr->i_enginestarter,&Inst,&Inst.C_StarterButton0, 0, 1);
				Inst.AddAutoDial(adptr,&adptr->i_primer,&Inst,&Inst.C_PrimerPump0, 0, 255);
				Inst.AddAutoDial(adptr,&adptr->i_elevator,&Inst,&Inst.C_ElevatorTrim, -32767, 32767);
				break;
			}

			case AT_BF110:
			{
				Inst.AddAutoDial(adptr,&adptr->acairspeed,&Inst,&Inst.I_IndicatedAirSpeed, 100.0, 750.0);
				Inst.AddAutoDial(adptr,&adptr->acaltitude,&Inst,&Inst.I_Altitude, 0., 100000.);
				Inst.AddAutoDial(adptr,&adptr->acalt10,&Inst,&Inst.I_Altitude, 0., 100000., 10.);
				Inst.AddAutoDial(adptr,&adptr->acalt100,&Inst,&Inst.I_Altitude, 0., 100000., 100.);
				Inst.AddAutoDial(adptr,&adptr->acclimb,&Inst,&Inst.I_RateOfClimb, -2000.0, 2000.0);
				Inst.AddAutoDial(adptr,&adptr->acturn,&Inst,&Inst.I_Turn, -4.0, 4.0);
				Inst.AddAutoDial(adptr,&adptr->acslip,&Inst,&Inst.I_Slip, -20.0, 20.0);
				Inst.AddAutoDial(adptr,&adptr->acfuelcontent,&Inst,&Inst.I_FuelContents, 0, 255);
				Inst.AddAutoDial(adptr,&adptr->acenginespeed,&Inst,&Inst.I_EngineRpm0, 300.0, 3800.0);
				Inst.AddAutoDial(adptr,&adptr->acengine2speed,&Inst,&Inst.I_EngineRpm1, 300.0, 3800.0);
				Inst.AddAutoDial(adptr,&adptr->acboost,&Inst,&Inst.I_Boost0, 0.6, 1.8);
				Inst.AddAutoDial(adptr,&adptr->acboost2,&Inst,&Inst.I_Boost1, 0.6, 1.8);

				Inst.AddAutoDial(adptr,&adptr->acradiatortemp,&Inst,&Inst.I_RadiatorTemperature0, 0, 120);
				Inst.AddAutoDial(adptr,&adptr->acradiatortemp2,&Inst,&Inst.I_RadiatorTemperature1, 0, 120);
				Inst.AddAutoDial(adptr,&adptr->acproppitch01,&Inst,&Inst.I_PropPitch0, 0.0, 120.0);
				Inst.AddAutoDial(adptr,&adptr->acproppitch02,&Inst,&Inst.I_PropPitch0, 0.0, 100.0, 10.0);
				Inst.AddAutoDial(adptr,&adptr->acproppitch11,&Inst,&Inst.I_PropPitch1, 0.0, 120.0);
				Inst.AddAutoDial(adptr,&adptr->acproppitch12,&Inst,&Inst.I_PropPitch1, 0.0, 100.0, 10.0);

				Inst.AddAutoDial(adptr,&adptr->accompass,&Inst,&Inst.I_Heading, 0, 360);
				Inst.AddAutoDial(adptr,&adptr->acdirection,&Inst,&Inst.I_Heading, 0, 360);

				Inst.AddAutoDial(adptr,&adptr->acundercarriage, &Inst,&Inst.I_UndercarraigePosition0, 0, 255);
				Inst.AddAutoDial(adptr,&adptr->acundercarriage2, &Inst,&Inst.I_UndercarraigePosition1, 0, 255);

				Inst.AddAutoDial(adptr,&adptr->i_throttle, &Inst,&Inst.C_Throttle0, 0, 100);
				Inst.AddAutoDial(adptr,&adptr->i_throttle2, &Inst,&Inst.C_Throttle1, 0, 100);
				Inst.AddAutoDial(adptr,&adptr->i_proppitch, &Inst,&Inst.C_PropPitch0, 0, 100);
				Inst.AddAutoDial(adptr,&adptr->i_proppitch2, &Inst,&Inst.C_PropPitch1, 0, 100);
				Inst.AddAutoDial(adptr,&adptr->i_flaps,&Inst,&Inst.C_FlapLever, 0, 2);
				Inst.AddAutoDial(adptr,&adptr->i_undercarriage,&Inst,&Inst.C_UndercarraigeLever, 0, 2);
				Inst.AddAutoDial(adptr,&adptr->i_emergencyunder,&Inst,&Inst.C_EmergencyUndercarraige, 0, 1);
				Inst.AddAutoDial(adptr,&adptr->i_hoodcatch,&Inst,&Inst.C_HoodCatch, 0, 1);
				Inst.AddAutoDial(adptr,&adptr->i_magnetos,&Inst,&Inst.C_Magnetos0, 0, 3);
				Inst.AddAutoDial(adptr,&adptr->i_magnetos2,&Inst,&Inst.C_Magnetos1, 0, 3);
				Inst.AddAutoDial(adptr,&adptr->i_fuelcock,&Inst,&Inst.C_FuelCock0, 0, 3);
				Inst.AddAutoDial(adptr,&adptr->i_fuelcock2,&Inst,&Inst.C_FuelCock1, 0, 3);
				Inst.AddAutoDial(adptr,&adptr->i_enginestarter,&Inst,&Inst.C_StarterButton0, 0, 1);
				Inst.AddAutoDial(adptr,&adptr->i_enginestarter2,&Inst,&Inst.C_StarterButton1, 0, 1);
				Inst.AddAutoDial(adptr,&adptr->i_primer,&Inst,&Inst.C_PrimerPump0, 0, 255);
				Inst.AddAutoDial(adptr,&adptr->i_primer2,&Inst,&Inst.C_PrimerPump1, 0, 255);
				Inst.AddAutoDial(adptr,&adptr->i_fueltankselect,&Inst,&Inst.C_FuelGuageSelector, 0, 3);
				Inst.AddAutoDial(adptr,&adptr->i_elevator,&Inst,&Inst.C_ElevatorTrim, -32767, 32767);
				Inst.AddAutoDial(adptr,&adptr->i_rudder,&Inst,&Inst.C_RudderTrim, -32767, 32767);

		 		Inst.AddAutoDial(adptr,&adptr->acgyrocompass,&Inst,&Inst.I_Heading,0.0,360.0,-182.04);
				Inst.AddTimedDial(adptr,&adptr->acgyrocompass,ARC_1SEC,ARC_1SEC<<1);

				break;
			}

			case AT_JU87B:
			{
				Inst.AddAutoDial(adptr,&adptr->acaltitude,&Inst,&Inst.I_Altitude, 0.0, 100000.0);
				Inst.AddAutoDial(adptr,&adptr->acalt10,&Inst,&Inst.I_Altitude, 0.0, 100000.0, 10);
				Inst.AddAutoDial(adptr,&adptr->acalt100,&Inst,&Inst.I_Altitude, 0.0, 100000.0, 100);
				Inst.AddAutoDial(adptr,&adptr->acaltradio,&Inst,&Inst.I_RadioAltitude, 0.0, 10000.0);
				Inst.AddAutoDial(adptr,&adptr->acaltradio10,&Inst,&Inst.I_RadioAltitude, 0.0, 10000.0, 10);
 				Inst.AddAutoDial(adptr,&adptr->acdirection,&Inst,&Inst.I_Heading, 0, 360);
				Inst.AddAutoDial(adptr,&adptr->acturn,&Inst,&Inst.I_Turn, -4.0, 4.0);
				Inst.AddAutoDial(adptr,&adptr->acslip,&Inst,&Inst.I_Slip, -20.0, 20.0);
				Inst.AddAutoDial(adptr,&adptr->acairspeed,&Inst,&Inst.I_IndicatedAirSpeed, 100.0, 750.0);
				Inst.AddAutoDial(adptr,&adptr->acclimb,&Inst,&Inst.I_RateOfClimb, -16.0, 16.0);

				Inst.AddAutoDial(adptr,&adptr->acenginespeed,&Inst,&Inst.I_EngineRpm0, 600.0, 3600.0);
				Inst.AddAutoDial(adptr,&adptr->acboost,&Inst,&Inst.I_Boost0, 0.6, 1.8);

				Inst.AddAutoDial(adptr,&adptr->acfuelcontent,&Inst,&Inst.I_FuelContents, 0, 255);
				Inst.AddAutoDial(adptr,&adptr->acradiatortemp,&Inst,&Inst.I_RadiatorTemperature0, 0, 150);
				Inst.AddAutoDial(adptr,&adptr->acoiltemp,&Inst,&Inst.I_OilTemperature, 0, 150);
				Inst.AddAutoDial(adptr,&adptr->acoilcontent,&Inst,&Inst.I_OilContent, 0, 150);
				
				Inst.AddAutoDial(adptr,&adptr->acfuelpressure,&Inst,&Inst.I_FuelPressure, -30, 30);
				Inst.AddAutoDial(adptr,&adptr->accompass,&Inst,&Inst.I_Heading, 0, 360);

				Inst.AddAutoDial(adptr,&adptr->acgyrocompass,&Inst,&Inst.I_Heading,0.0,360.0,-182.04);
				Inst.AddTimedDial(adptr,&adptr->acgyrocompass,ARC_1SEC,ARC_1SEC<<1);
				
				Inst.AddAutoDial(adptr,&adptr->i_throttle, &Inst,&Inst.C_Throttle0, 0, 100);
				Inst.AddAutoDial(adptr,&adptr->i_proppitch, &Inst,&Inst.C_PropPitch0, 0, 100);
				Inst.AddAutoDial(adptr,&adptr->i_elevator,&Inst,&Inst.C_ElevatorTrim, -32767, 32767);

				Inst.AddAutoDial(adptr,&adptr->i_flaps,&Inst,&Inst.C_FlapLever, 0, 3);
				Inst.AddAutoDial(adptr,&adptr->i_divebrakes,&Inst,&Inst.C_DiveBrakeLever, 0, 1);
				Inst.AddAutoDial(adptr,&adptr->i_hoodcatch,&Inst,&Inst.C_HoodCatch, 0, 1);

				Inst.AddAutoDial(adptr,&adptr->i_magnetos,&Inst,&Inst.C_Magnetos0, 0, 3);
				Inst.AddAutoDial(adptr,&adptr->i_enginestarter,&Inst,&Inst.C_StarterButton0, 0, 1);
				Inst.AddAutoDial(adptr,&adptr->i_primer,&Inst,&Inst.C_PrimerPump0, 0, 255);
				Inst.AddAutoDial(adptr,&adptr->i_fuelcock,&Inst,&Inst.C_FuelCock0, 0, 1);
				Inst.AddAutoDial(adptr,&adptr->i_fuelcock2,&Inst,&Inst.C_FuelCock1, 0, 1);
				break;
			}
		}

		_Miles.SetEngine();
		ControlledAC->Anim = oldadptr;
	}

	subGunSet = false;

	stretchyNeck = 0;
	if(ControlledAC->vel_ > 500000)
		ControlledAC->fly.thrustpercent = ModelThrottle = 75;
	else
		ControlledAC->fly.thrustpercent = ModelThrottle = 0;

	SLong AltHome = 0;
	if(ControlledAC->ai.homebase)
		AltHome = ControlledAC->ai.homebase->World.Y;
	FP Altitude = (ControlledAC->World.Y - AltHome) * 0.032808;
		
	if (Controlled)
		OverLay.SetInfoLineVals(ControlledAC->vel_ / 1000, 0, Altitude, Inst.I_Heading, ControlledAC->fly.thrustpercent); 
}

void Model::SetupAircraft (AirStrucPtr const ControlledAC)
{
	ClearLists ();
	ACMModel.BrakePower = 1;
	ACMModel.SteerRatio = 8e-6;

	ControlledAC->classtype->pSetupFunction (ControlledAC, ControlledAC->classtype->version);
}

void Model::Base (AirStrucPtr const ControlledAC)
{

#ifdef WRITE_MODEL_LOG
	WriteModelLog ();
#endif


	for (ULong n = 0; n < 1; n++)
	{
		SubBase (ControlledAC);
	}

#ifdef DISPLAY_MONO_DATA

	PMODEL pModel = ModelList;
	ULong x = 25;
	ULong c = 0;

	while (pModel != NULL)
	{
		if(this == pModel)
		{
 			if(pModel->Controlled)	PrintModelData (ControlledAC,this,0,0);
			else if(x <= 50)		PrintModelData (ControlledAC,this,x,0);
		}
		if(!pModel->Controlled) x += 25;

		pModel = pModel->List.NextItem ();
		c++;
	}


#endif
}

void Model::SubBase (AirStrucPtr const ControlledAC)
{

	ControlledAC->fly.gforce = 0;

#ifdef COPY_ACM_INTO_PLAYER_AC
	static COORDS3D acPos = { 0,0,0 };

	static ANGLES acHdg = ANGLES_0Deg;
	static ANGLES acPitch = ANGLES_0Deg;
	static ANGLES acRoll = ANGLES_0Deg;
#endif

	bACM = FALSE;

	if (!Controlled)
		bACM = TRUE;

#ifdef COPY_ACM_INTO_PLAYER_AC
	if (Controlled)
	{

		ControlledAC->World.X = acPos.X;
		ControlledAC->World.Y = acPos.Y + 743;
		ControlledAC->World.Z = acPos.Z - FT_75;

		ControlledAC->hdg = ANGLES_0Deg;
		ControlledAC->pitch = ANGLES_342Deg;
		ControlledAC->roll = ANGLES_0Deg;

		return;
	}
#endif

	if(bACM)
		ACMBase (ControlledAC);
	else
	{
		if(FirstCycle)
		{
			if(!Save_Data.flightdifficulty[FD_SPINS])
			{
				Save_Data.flightdifficulty %= FD_ENGINEMANAGMENT;
				Save_Data.flightdifficulty %= FD_PROPPITCH;
			}
			else 
				if(Save_Data.flightdifficulty[FD_ENGINEMANAGMENT])
					Save_Data.flightdifficulty |= FD_PROPPITCH;
		}

		if(Save_Data.flightdifficulty[FD_SPINS])
			RealBase(ControlledAC);
		else
			ArcadeBase(ControlledAC);
	}

#ifdef COPY_ACM_INTO_PLAYER_AC
	if (!Controlled)
	{
		acPos.X = ControlledAC->World.X;
		acPos.Y = ControlledAC->World.Y;
		acPos.Z = ControlledAC->World.Z;

		acHdg = ControlledAC->hdg;
		acPitch = ControlledAC->pitch;
		acRoll = ControlledAC->roll;
	}
#endif

}

void Model::RealBase (AirStrucPtr const ControlledAC)
{

#ifdef	_LOCKTOGROUND_
	COORDS3D AcPos;
	AcPos.X = ControlledAC->World.X;
	if(ControlledAC->World.Y > 5000)
		AcPos.Y = ControlledAC->World.Y - 5000;
	else AcPos.Y = 0;
	AcPos.Z = ControlledAC->World.Z;
	GroundHeight = _Collide.GroundAltitude(AcPos);
	Pos.y = GroundHeight + 180;
	UpdateAirStruc(ControlledAC);
#endif	

#ifdef	_NOFLIGHTMODEL_
ControlledAC->vel_x = 0;
ControlledAC->vel_y = 0;
ControlledAC->vel_z = 0;
ControlledAC->vel_ = 0;
Blood=1;
return;
#endif

	if((FirstCycle) || !(FrameCount & EVERY256cs))
	{
		MissManCampSky().Ambient (Pos.y, AmbDensity, AmbTemp, AmbPres);
		FP FuelUsageRate = CalcFuelRate(ControlledAC);
		SetFuelTank(ControlledAC, true);
		ControlledAC->FuelLeft(FuelUsageRate);

		UpdateMassInertias(ControlledAC);
		Persons2::PlayerGhostAC->weap.right=ControlledAC->weap.right;
		Persons2::PlayerGhostAC->weap.left=ControlledAC->weap.left;
		Persons2::PlayerGhostAC->weap.centre=ControlledAC->weap.centre;
		for(SWord i = 0; i < 4; i++)
			Persons2::PlayerGhostAC->fly.fuel_content[i] = ControlledAC->fly.fuel_content[i];

	}
	FrameCount++;

#ifdef CALIBRATION_CODE
	CalibrationInputs ();
#endif

	GearTouched = FALSE;
	GearSkid = FALSE;

	if((FirstCycle) && (ControlledAC->vel_ > 100000))
	{
		TrimAircraft(ControlledAC);
		SetFuelTank(ControlledAC, false);
	}


	CalcAirVel (ControlledAC);

	TotalBuffet = 0.0;

	if(!(FrameCount & EVERY8cs) || (FirstCycle) )
		ProcessEngines (ControlledAC);
	ProcessDevices ();
	ProcessMainElements (ControlledAC);

	FCRD force;
	FCRD moment;

	NullVec (force);
	NullVec (moment);
	CalcNettForceMoment (force, moment);

	if( (Save_Data.flightdifficulty [FD_EXCESSIVEACCELDAMAGE]
#if defined(BOB_LINUX)
		|| getenv("BOB_TEST_AIRFRAME")
#endif
		) && (!(FrameCount & EVERY8cs)) )
		WingDamage(ControlledAC, force.y);
		
	force.z += ControlledAC->weap.weapforce;

	ProcessGears(ControlledAC, force.x, force.y, force.z, moment.y);

	PTHRUSTPOINT pThrust = ThrustList;
	while (pThrust != NULL)
	{
		if((Save_Data.flightdifficulty [FD_POWERBOOST]) && (!GearTouched))
		{
			pThrust->Force.x *= PowerBoost;
			pThrust->Force.y *= PowerBoost;
			pThrust->Force.z *= PowerBoost;
		}
		FCRD dmoment;
		AddVec (force, force, pThrust->Force);
		AddVec (moment, moment, pThrust->Moment);
		CPrd (dmoment, pThrust->Force, pThrust->Pos);
		AddVec (moment, moment, dmoment);
		pThrust = pThrust->List.NextItem ();
	}

	PGEAR pGear = GearList;
	while( (pGear != NULL) && (GearTouched) )
	{
		if(pGear->Touched)
		{
			FCRD dmoment;
			AddVec(force, force, pGear->TyreForce);
			CPrd (dmoment, pGear->TyreForce, pGear->WheelPos);
			AddVec (moment, moment, dmoment);
		}
		pGear = pGear->List.NextItem ();
	}

	CopyVec (force, NettForce);
	CopyVec (moment, NettMoment);

	CalcAcc ();
	CalcRotAcc ();
	MovePilotEye();
  

#ifdef LOCK_X_Z_POS
	FP posx = Pos.x;
	FP posy = Pos.y;
	FP posz = Pos.z;
	TransInt (ALL);
	Pos.x = posx;
	Pos.y = posy;
	Pos.z = posz;
	RotInt (ALL);
#else
	RotInt (ALL);	
	TransInt (ALL, 1);	
#endif

	CheckGearPos(ControlledAC);
	SetPlayerMoving(ControlledAC);

	Instruments (ControlledAC);
	Ground (ControlledAC);

	AircraftAnimData*	adptr = (AircraftAnimData*) ControlledAC->Anim;

	PENGINE pEngine = EngineList;
	if(pEngine)
	{
		static EngineInfo	left_engine;
		static EngineInfo	right_engine;
		float	cockdam = adptr->CANOPY*adptr->CANOPY;
		float	cockopen = adptr->accanopy*adptr->accanopy;
		SLong	cocknobble;

		fastMath.FloatToInt(&cocknobble,fastMath.FastSqrt(cockdam+cockopen));
		if (cocknobble > 255)	cocknobble=255;

		left_engine.rpm_engine = Inst.I_EngineRpm0;
		FP power = 238.0 * pEngine->Power / pEngine->p0;
		MODMAXMIN(power, 0, 255);
		left_engine.power = power;
		left_engine.rpm_starter = 0;
		if((pEngine->Starting) && (power == 0))
		{
			if(pEngine->Starter == ES_ELECTRIC)
				left_engine.rpm_starter = left_engine.rpm_engine;
			else if(pEngine->Starter == ES_INERTIA)
				left_engine.rpm_starter = pEngine->StarterSpeed;
		}
		left_engine.rattle = adptr->ENGINELEFT;			
		left_engine.cockpitnobble = cocknobble;
		left_engine.velocity = ControlledAC->vel_;
		left_engine.xoffset = pEngine->pThrustPoint->Pos.x;

		pEngine = pEngine->List.NextItem();
		if(pEngine)
		{
			right_engine.rpm_engine = Inst.I_EngineRpm0;
			FP power = 238.0 * pEngine->Power / pEngine->p0;
			MODMAXMIN(power, 0, 255);
			right_engine.power = power;
			right_engine.rpm_starter = 0;
			if((pEngine->Starting) && (power == 0))
			{
				if(pEngine->Starter == ES_ELECTRIC)
					right_engine.rpm_starter = right_engine.rpm_engine;
				else if(pEngine->Starter == ES_INERTIA)
					right_engine.rpm_starter = pEngine->StarterSpeed;
			}
			right_engine.rattle = adptr->ENGINERIGHT;			
			right_engine.cockpitnobble = cocknobble;
			right_engine.velocity = ControlledAC->vel_;
			right_engine.xoffset = pEngine->pThrustPoint->Pos.x;
		}
		else
			right_engine = left_engine;

		_Miles.PlayEngine(ControlledAC,left_engine,right_engine);

	}

	_Miles.PlayWindyMiller(ControlledAC);
	
	if (_Analogue.FFdevice)
		CalcStickForceFeedback();

	if(FirstCycle)
		NullVec(AveRotVel);

	const int fSmooth = 75;
	AveRotVel.x = ((fSmooth - 1) * AveRotVel.x + RotVel.x) / fSmooth;
	AveRotVel.y = ((fSmooth - 1) * AveRotVel.y + RotVel.y) / fSmooth;
	AveRotVel.z = ((fSmooth - 1) * AveRotVel.z + RotVel.z) / fSmooth;

	if(ControlledAC->movecode == AUTO_TRAININGTAKEOFF) 
		TrainingTakeoff(ControlledAC);
	else if(ControlledAC->movecode == AUTO_TRAININGLANDING)
		TrainingLanding(ControlledAC);
		
	static SByte landed2;
	if(FirstCycle)
		landed2 = -1;
	if((landed2 != 1) && (Pos.y > ControlledAC->ai.homebase->World.Y + FT_500))
		landed2 = 0;

	FirstCycle = FALSE;
	UpdateAirStruc (ControlledAC);

	CommsChecks(ControlledAC);

	if((landed2 == 0) && (Speed < 10) && (GearTouched))
	{
		if(ControlledAC->Distance3DSquared(&ControlledAC->ai.homebase->World) < FP(100000) * FP(100000))
			Squad_Diary.UpdatePlayerLog(EFS_LandedOK);
		else if(OnAnAirfield(ControlledAC))
			Squad_Diary.UpdatePlayerLog(EFS_LandedOtherAF);
		else
			Squad_Diary.UpdatePlayerLog(EFS_LandedField);

		landed2 = 1;
		Art_Int.exittimer = 1000;
	}
}

void Model::ACMBase (AirStrucPtr const ControlledAC)
{

	FP dist2 =	  (Pos.x - FP(ControlledAC->World.X)) * (Pos.x - FP(ControlledAC->World.X))
				+ (Pos.y - FP(ControlledAC->World.Y)) * (Pos.y - FP(ControlledAC->World.Y))
				+ (Pos.z - FP(ControlledAC->World.Z)) * (Pos.z - FP(ControlledAC->World.Z));
	if(dist2 > 250.0 * 250.0)
	{
		INT3;
		UpdateModel(ControlledAC);
	}

	if((FirstCycle) || !(FrameCount & EVERY256cs))
	{
		MissManCampSky().Ambient (Pos.y, AmbDensity, AmbTemp, AmbPres);
		FP FuelUsageRate = CalcFuelRate(ControlledAC);
		SetFuelTank(ControlledAC, false);
		ControlledAC->FuelLeft(FuelUsageRate);
	}
	FrameCount++;

	if(FirstCycle) TrimAircraft(ControlledAC);

	CalcAirVel (ControlledAC);

	if (!Controlled) ACMModel.Pilot (ControlledAC);


	{
		GearTouched = FALSE;
		GearSkid = FALSE;

		if(!(FrameCount & EVERY8cs) || (FirstCycle) )
			ProcessEngines (ControlledAC);

		ProcessDevices ();

		TotalBuffet = 0;

		ProcessMainElements (ControlledAC);

		FCRD force;
		FCRD moment;

		NullVec (force);
		NullVec (moment);

		CalcNettForceMoment (force, moment);

		force.z += ControlledAC->weap.weapforce;
		
		PTHRUSTPOINT pThrust = ThrustList;
		while (pThrust != NULL)
		{
			FCRD dmoment;
			AddVec (force, force, pThrust->Force);
			AddVec (moment, moment, pThrust->Moment);
			CPrd (dmoment, pThrust->Force, pThrust->Pos);
			AddVec (moment, moment, dmoment);
			pThrust = pThrust->List.NextItem ();
		}


		CopyVec (force, NettForce);
		CopyVec (moment, NettMoment);

		CalcAcc ();
	   
		CalcRotAcc ();

		
		if( (CheatAcc.x != 32767) || (CheatAcc.y != 32767) || (CheatAcc.z != 32767) )
		{
			FCRD OldAcc;
			OldAcc.x = NettForce.x / Mass;
			OldAcc.y = NettForce.y / Mass;
			OldAcc.z = NettForce.z / Mass;
			ModifyAcc(OldAcc, CheatAcc);
		}

#if defined(BOB_LINUX)
		if (!(FrameCount & EVERY8cs)) WingDamageAI(ControlledAC, NettForce.y);
#endif

#ifdef LOCK_X_Z_POS
		FP posx = Pos.x;
		FP posz = Pos.z;
		TransInt (ALL);
		Pos.x = posx;
		Pos.z = posz;
		RotInt (ALL);
#else
		RotInt (ALL);
		TransInt (ALL, 1.0);
#endif

	}

	CheatAcc.x = 32767;
	CheatAcc.y = 32767;
	CheatAcc.z = 32767;

	UpdateAirStruc (ControlledAC);


	ACMInstruments (ControlledAC);

	Ground (ControlledAC);

	FirstCycle = FALSE;

#ifdef ACM_PILOT_DATA
	PrintVar( 0,  2, "Alt  %.0f ", (FP)Pos.y / 100);
	PrintVar( 0,  3, "Vel  %.1f ", AirSpeed   );
	PrintVar( 0,  4, "Mach %.2f ", Inst.I_MachNo);

	PrintVar(15,  2, "Pitch %.1f ", FP(AngleSign(Inst.I_PitchAngle) * 57.3));
	PrintVar(15,  3, "Roll  %.1f ", FP(AngleSign(Inst.I_RollAngle ) * 57.3));
	PrintVar(15,  4, "Headg %.1f ", Inst.I_Heading);

	PrintVar(30,  2, "AirVel.x %.1f ", -AirVel.x);
	PrintVar(30,  3, "AirVel.y %.1f ", -AirVel.y);
	PrintVar(30,  4, "AirVel.z %.1f ", -AirVel.z);

	PrintVar(45,  2, "Elevator %.0f ", (FP)(Elevator / 327.67));
	PrintVar(45,  3, "Aileron  %.0f ", (FP)(Aileron  / 327.67));
	PrintVar(45,  4, "Rudder   %.0f ", (FP)(Rudder   / 327.67));
	PrintVar(45,  5, "Throttle %.0f ", (FP)(ControlledAC->fly.thrustpercent));

	PMAINPLANE pMainPlane = MainPlaneList;
	PrintVar( 0,  8, "Aoa  %.1f ", (FP)(57.3 * pMainPlane->aoa[1][1]) );
	PrintVar(15,  8, " %.1f " 	 , (FP)(57.3 * pMainPlane->aoa[1][0]) );
	PrintVar(25,  8, " %.1f "	 , (FP)(57.3 * pMainPlane->aoa[0][0]) );
	PrintVar(35,  8, " %.1f "	 , (FP)(57.3 * pMainPlane->aoa[0][1]) );

	PrintVar(0,  10, "T Pitch %.1f ", (FP)( (ControlledAC->PitchIntercept - ControlledAC->pitch) / 182.04) );
	PrintVar(0,  11, "T Headg %.1f ", (FP)( (ControlledAC->HdgIntercept - ControlledAC->hdg)  / 182.04) );
	PrintVar(0,  12, "T Range %.0f ", (FP)(ControlledAC->Range / 100) );

	PrintVar(20,  10, "C Pitch %.0f ", (FP)( (ControlledAC->PitchIntercept) / 182.04) );
	PrintVar(20,  11, "C Roll  %.0f ", (FP)( (ACMModel.CtrlRoll           ) / 182.04) );
	PrintVar(20,  12, "C Headg %.0f ", (FP)( (ControlledAC->HdgIntercept  ) / 182.04) );


	switch (Type)
	{
		case AT_SPITFIRE:	{ PrintString(0, 23, "AT_SPIT		");    break; }
		case AT_HURRICANE:	{ PrintString(0, 23, "AT_HURR		");    break; }
		case AT_BF109:		{ PrintString(0, 23, "AT_BF109		");    break; }
		case AT_BF110:		{ PrintString(0, 23, "AT_BF110		");    break; }
	}
	
	switch (ControlledAC->ai.manoeuvre)
	{
		case MANOEUVRE_SELECT:						{ PrintString(0,  24, "MANOEUVRE_SELECT						");    break; }
		case MANOEUVRE_LOOKROUND:					{ PrintString(0,  24, "MANOEUVRE_LOOKROUND					");    break; }
		case MANOEUVRE_WELDEDWINGMAN:				{ PrintString(0,  24, "MANOEUVRE_WELDEDWINGMAN				");    break; }
		case MANOEUVRE_BAILOUT:						{ PrintString(0,  24, "MANOEUVRE_BAILOUT					");    break; }
		case MANOEUVRE_TOPCOVER:					{ PrintString(0,  24, "MANOEUVRE_TOPCOVER					");    break; }
		case MANOEUVRE_LINEABREAST:					{ PrintString(0,  24, "MANOEUVRE_LINEABREAST				");    break; }
		case MANOEUVRE_PINCER:						{ PrintString(0,  24, "MANOEUVRE_PINCER						");    break; }
		case MANOEUVRE_MULTIWAVE:					{ PrintString(0,  24, "MANOEUVRE_MULTIWAVE					");    break; }
		case MANOEUVRE_DIVEANDZOOM:					{ PrintString(0,  24, "MANOEUVRE_DIVEANDZOOM				");    break; }
		case MANOEUVRE_LEADPURSUIT:					{ PrintString(0,  24, "MANOEUVRE_LEADPURSUIT				");    break; }
		case MANOEUVRE_LAGPURSUIT:					{ PrintString(0,  24, "MANOEUVRE_LAGPURSUIT					");    break; }
		case MANOEUVRE_SPLITMANOEUVRE:				{ PrintString(0,  24, "MANOEUVRE_SPLITMANOEUVRE				");    break; }
		case MANOEUVRE_HEADON:						{ PrintString(0,  24, "MANOEUVRE_HEADON						");    break; }
		case MANOEUVRE_LINEASTERN:					{ PrintString(0,  24, "MANOEUVRE_LINEASTERN					");    break; }
		case MANOEUVRE_BARRELROLLATTACK:			{ PrintString(0,  24, "MANOEUVRE_BARRELROLLATTACK			");    break; }
		case MANOEUVRE_SCISSORS:					{ PrintString(0,  24, "MANOEUVRE_SCISSORS					");    break; }
		case MANOEUVRE_MILDSCISSORS:				{ PrintString(0,  24, "MANOEUVRE_MILDSCISSORS				");    break; }
		case MANOEUVRE_TURNINGFIGHT:				{ PrintString(0,  24, "MANOEUVRE_TURNINGFIGHT				");    break; }
		case MANOEUVRE_SPLITS:						{ PrintString(0,  24, "MANOEUVRE_SPLITS						");    break; }
		case MANOEUVRE_ZOOMANDDROP:					{ PrintString(0,  24, "MANOEUVRE_ZOOMANDDROP				");    break; }
		case MANOEUVRE_STRAIGHTANDLEVEL:			{ PrintString(0,  24, "MANOEUVRE_STRAIGHTANDLEVEL			");    break; }
		case MANOEUVRE_SPINOUT:						{ PrintString(0,  24, "MANOEUVRE_SPINOUT					");    break; }
		case MANOEUVRE_DIVEFORHOME:					{ PrintString(0,  24, "MANOEUVRE_DIVEFORHOME				");    break; }
		case MANOEUVRE_GOHOME:						{ PrintString(0,  24, "MANOEUVRE_GOHOME						");    break; }
		case MANOEUVRE_MAKEFORFRIENDLY:				{ PrintString(0,  24, "MANOEUVRE_MAKEFORFRIENDLY			");    break; }
		case MANOEUVRE_MOVEAWAY:					{ PrintString(0,  24, "MANOEUVRE_MOVEAWAY					");    break; }
		case MANOEUVRE_ACCIDENTALSPINOUT:			{ PrintString(0,  24, "MANOEUVRE_ACCIDENTALSPINOUT			");    break; }
		case MANOEUVRE_VERTICALLOOP:				{ PrintString(0,  24, "MANOEUVRE_VERTICALLOOP				");    break; }
		case MANOEUVRE_IMMELMANNTURN:				{ PrintString(0,  24, "MANOEUVRE_IMMELMANNTURN				");    break; }
		case MANOEUVRE_IMMELMANN:					{ PrintString(0,  24, "MANOEUVRE_IMMELMANN					");    break; }
		case MANOEUVRE_STAYWITHPREY:				{ PrintString(0,  24, "MANOEUVRE_STAYWITHPREY				");    break; }
		case MANOEUVRE_CLIMBFORHOME:				{ PrintString(0,  24, "MANOEUVRE_CLIMBFORHOME				");    break; }
		case MANOEUVRE_STRAIGHTDIVE:				{ PrintString(0,  24, "MANOEUVRE_STRAIGHTDIVE				");    break; }
		case MANOEUVRE_STANDONTAIL:					{ PrintString(0,  24, "MANOEUVRE_STANDONTAIL				");    break; }
		case MANOEUVRE_SHOOTTOFRIGHTEN:				{ PrintString(0,  24, "MANOEUVRE_SHOOTTOFRIGHTEN			");    break; }
		case MANOEUVRE_SHOOTTOOEARLY:				{ PrintString(0,  24, "MANOEUVRE_SHOOTTOOEARLY				");    break; }
		case MANOEUVRE_GAINHEIGHT:					{ PrintString(0,  24, "MANOEUVRE_GAINHEIGHT					");    break; }
		case MANOEUVRE_LAGROLL:						{ PrintString(0,  24, "MANOEUVRE_LAGROLL					");    break; }
		case MANOEUVRE_EXTENSION:					{ PrintString(0,  24, "MANOEUVRE_EXTENSION					");    break; }
		case MANOEUVRE_DIVINGSPIN:					{ PrintString(0,  24, "MANOEUVRE_DIVINGSPIN					");    break; }
		case MANOEUVRE_REVERSETURN:					{ PrintString(0,  24, "MANOEUVRE_REVERSETURN				");    break; }
		case MANOEUVRE_SELFASBAIT:					{ PrintString(0,  24, "MANOEUVRE_SELFASBAIT					");    break; }
		case MANOEUVRE_JINK:						{ PrintString(0,  24, "MANOEUVRE_JINK						");    break; }
		case MANOEUVRE_BREAKTURN:					{ PrintString(0,  24, "MANOEUVRE_BREAKTURN					");    break; }
		case MANOEUVRE_LAZYTURN:					{ PrintString(0,  24, "MANOEUVRE_LAZYTURN					");    break; }
		case MANOEUVRE_BREAKLOW:					{ PrintString(0,  24, "MANOEUVRE_BREAKLOW					");    break; }
		case MANOEUVRE_BREAKHIGH:					{ PrintString(0,  24, "MANOEUVRE_BREAKHIGH					");    break; }
		case MANOEUVRE_BREAK90:						{ PrintString(0,  24, "MANOEUVRE_BREAK90					");    break; }
		case MANOEUVRE_HIGBARRELROLL:				{ PrintString(0,  24, "MANOEUVRE_HIGBARRELROLL				");    break; }
		case MANOEUVRE_PANICTURN:					{ PrintString(0,  24, "MANOEUVRE_PANICTURN					");    break; }
		case MANOEUVRE_UNBALANCEDFLIGHT:			{ PrintString(0,  24, "MANOEUVRE_UNBALANCEDFLIGHT			");    break; }
		case MANOEUVRE_LOWALT:						{ PrintString(0,  24, "MANOEUVRE_LOWALT						");    break; }
		case MANOEUVRE_TURNTOHDGANDPITCH:			{ PrintString(0,  24, "MANOEUVRE_TURNTOHDGANDPITCH			");    break; }
		case MANOEUVRE_HIGHYOYO:					{ PrintString(0,  24, "MANOEUVRE_HIGHYOYO					");    break; }
		case MANOEUVRE_ZOOM:						{ PrintString(0,  24, "MANOEUVRE_ZOOM						");    break; }
		case MANOEUVRE_LOWYOYO:						{ PrintString(0,  24, "MANOEUVRE_LOWYOYO					");    break; }
		case MANOEUVRE_INTERCEPTHIGH:				{ PrintString(0,  24, "MANOEUVRE_INTERCEPTHIGH				");    break; }
		case MANOEUVRE_GAINSPEED:					{ PrintString(0,  24, "MANOEUVRE_GAINSPEED					");    break; }
		case MANOEUVRE_SPINRECOVERY:				{ PrintString(0,  24, "MANOEUVRE_SPINRECOVERY				");    break; }
		case MANOEUVRE_HEADONATTACK:				{ PrintString(0,  24, "MANOEUVRE_HEADONATTACK				");    break; }
		case MANOEUVRE_LUFBERRY:					{ PrintString(0,  24, "MANOEUVRE_LUFBERRY					");    break; }
		case MANOEUVRE_STEEPDIVE:					{ PrintString(0,  24, "MANOEUVRE_STEEPDIVE					");    break; }
		case MANOEUVRE_UPANDUNDER:					{ PrintString(0,  24, "MANOEUVRE_UPANDUNDER					");    break; }
		case MANOEUVRE_STALLTURN:					{ PrintString(0,  24, "MANOEUVRE_STALLTURN					");    break; }
		case MANOEUVRE_SLASHINGATTACK:				{ PrintString(0,  24, "MANOEUVRE_SLASHINGATTACK				");    break; }
		case MANOEUVRE_CLIMBTURN:					{ PrintString(0,  24, "MANOEUVRE_CLIMBTURN					");    break; }
		case MANOEUVRE_ROLL360:						{ PrintString(0,  24, "MANOEUVRE_ROLL360					");    break; }
		case MANOEUVRE_STRAFFE:						{ PrintString(0,  24, "MANOEUVRE_STRAFFE					");    break; }
	}

	PrintVar(30, 24, "Phase %.0f ", (FP)ControlledAC->ai.ManStep);
	PrintVar(40, 24, "Time %.0f ", (FP)ControlledAC->manoeuvretime);
	PrintVar(70, 21, "Thr %.0f ", FP(EngineList->ThrottleSetting));
	PrintVar(70, 22, "RPM %.0f ", FP(EngineList->Speed * 954.9));
#endif
}

void Model::CalcAirVel (AirStrucPtr const ControlledAC)
{

	FCRD wind;
	NullVec(wind);

	if((Save_Data.flightdifficulty [FD_WINDEFFECTS]) || (Save_Data.flightdifficulty [FD_WINDGUSTS]))
		MissManCampSky().GetWind (ControlledAC, wind, Pos.y);

	Speed = VecLen (Vel);

	FP wind_frac = 1;											

	AirVel.x = (wind_frac * wind.x) - Vel.x;
	AirVel.y = (wind_frac * wind.y) - Vel.y;
	AirVel.z = (wind_frac * wind.z) - Vel.z;

	TnsAxs (AirVel, AirVel, Ori);

	AirSpeed = VecLen (AirVel);

	DynamicPressure = 0.5 * AmbDensity * AirSpeed * AirSpeed;

	Inst.I_MachNo = AirSpeed / FSqrt (402.7 * AmbTemp);

}

void Model::TrimAircraft(AirStrucPtr const ControlledAC)
{
	UByte Texture;
	GroundHeight = _Collide.GroundAltitude(ControlledAC->World, &Texture);

	MissManCampSky().Ambient (Pos.y, AmbDensity, AmbTemp, AmbPres);

	CalcAirVel(ControlledAC);
	ProcessDevices();
	UWord n = 0;

	FP OldAirVely = AirVel.y;

	for(;;)
	{
		FCRD NettForce, NettMoment;
		NullVec(NettForce);
		NullVec(NettMoment);

		ProcessMainElements(ControlledAC);
		CalcNettForceMoment(NettForce, NettMoment);

		FP NormG  = NettForce.y / (Mass * GRAVITY);
		
		FP GError = NormG - 1.0;
		if( (GError > -0.001) && (GError < 0.001) ) break;
		AirVel.y += AirVel.z * GError * 0.02;
		n += 1;
		if(n > 100) return;
	}


	FCRD DeltaVel;
	DeltaVel.x = 0;
	DeltaVel.y = OldAirVely - AirVel.y ;
	DeltaVel.z = 0;

	TnsPnt(DeltaVel, DeltaVel, Ori);

	AddVec(Vel, Vel, DeltaVel);
	CalcAirVel(ControlledAC);

	Elevator = 0;
}

void Model::SetLocalGust(COORDS3D AcPos, COORDS3D HitPos, SWord Strength)
{
	FCRD DirVec;
	DirVec.x = AcPos.X - HitPos.X;
	DirVec.y = AcPos.Y - HitPos.Y;
	DirVec.z = AcPos.Z - HitPos.Z;

	NrmVec(DirVec, DirVec);

	Gust.ACTIVE = TRUE;
	
	Gust.Vec.x = DirVec.x * (FP)Strength;
	Gust.Vec.y = DirVec.y * (FP)Strength;
	Gust.Vec.z = DirVec.z * (FP)Strength;

	Gust.Time = 100;
}

void Model::InitialiseEngines (AirStrucPtr const ControlledAC)
{
	EngineSelected = ES_BOTH;
	ModelThrottle = ControlledAC->fly.thrustpercent;

	PENGINE pEngine = EngineList;
	PGEAR   pGear   = GearList;

	if(Speed < 50)
		GearTouched = TRUE;

	while(pEngine != NULL)
	{
		pEngine->ThrottleSetting = ModelThrottle;

		switch (pEngine->Type)
		{
			case ET_VOID:
			break;
				
			case ET_PISTON:
			{
				if(ControlledAC->vel_ < 100000)
				{
					if(		(ControlledAC == Persons2::PlayerSeenAC) && (!Persons2::PlayerGhostAC->fly.expandedsag)
						&&	(Save_Data.flightdifficulty[FD_ENGINEMANAGMENT])	)
						
					{
						pEngine->Speed = 0;
						pEngine->PropInc = pEngine->PropMinPitch;
						pEngine->SlipRot = 0;
						pEngine->SlipVel = 0;
						pEngine->PropVel = 0;
						pEngine->PropSetting = 1.0;
						pEngine->ThrottleSetting = 0;
						pEngine->FuelInPipes = 0;
						pEngine->Temperature = 0;
						pEngine->Magnetos = 0;
					}
					else
					{
						pEngine->Speed = (15.0 + 0.85 * pEngine->ThrottleSetting) * pEngine->Rpm100 * 0.001047197 * 0.01;
						pEngine->PropInc = pEngine->PropMinPitch;
						pEngine->SlipRot = 0;
						pEngine->SlipVel = 15.0 + 0.55 * pEngine->ThrottleSetting;
						pEngine->PropVel = pEngine->SlipVel / 2.0;
						pEngine->PropSetting = 0;
						pEngine->ThrottleSetting = 0;
						pEngine->FuelInPipes = 1;
						pEngine->Temperature = 100;
						pEngine->Magnetos = 3;
					}
				}
				else
				{
					pEngine->ThrottleSetting = 75;
					pEngine->Speed = pEngine->Rpm100 * 0.75 * 0.001047197;
					switch (pEngine->PropType)
					{
						case PT_FIXED:
							pEngine->PropSetting = 1.0;
							break;
						case PT_2PITCH:
							pEngine->PropSetting = 0.0;
							break;
						case PT_VARIABLE:
							pEngine->PropSetting = 0.01;
							break;
						case PT_CONSTSPEED:
							pEngine->PropSetting = 0.67;
							break;
						break;
					}

					pEngine->PropInc = 60;
					pEngine->SlipVel = Speed;
					pEngine->PropVel = Speed;
					pEngine->SlipRot = 0;

					pEngine->FuelInPipes = 1;
					pEngine->Temperature = 100;
					pEngine->Magnetos = 3;
				}

				ModelThrottle = SWord(pEngine->ThrottleSetting);
				ControlledAC->fly.thrustpercent = ModelThrottle;

				ModelPropSetting = SWord(pEngine->PropSetting * 100.0);
				ControlledAC->fly.propsetting = ModelPropSetting;

				break;
			}
		
		}
		pEngine = pEngine->List.NextItem();
	}
}

void Model::ProcessEngines (AirStrucPtr const ControlledAC)
{
	if(FirstCycle) 
		InitialiseEngines(ControlledAC);

	for(SWord i = 0; i < 4; i++)
		ControlledAC->fly.use_this_tank[i] = FuelCockTanks[ControlledAC->fly.FuelCockPos][i];


	for(PENGINE pEngine = EngineList; pEngine; pEngine = pEngine->List.NextItem())
	{
		switch (pEngine->Type)
		{
			case ET_VOID:
				break;

			case ET_PISTON:
				pEngine->ProcessPistonEngine (ControlledAC);
				break;

		}
	}
}

void Model::RestartEngines (AirStrucPtr const ControlledAC)
{
}

FP Model::CalcFuelRate (AirStrucPtr const ControlledAC)
{
	FP usage = 0;
	UWord NoEngines = 0;
	PENGINE pEngine = EngineList;

	while(pEngine != NULL)
	{
		FP RateTemp;
		{
			RateTemp = pEngine->ThrottleSetting * 0.01;
			if(RateTemp < 0.1)	RateTemp = 0.1;
			RateTemp *=	pEngine->Speed * 945.93 / pEngine->Rpm100;
		}
		if(pEngine->FuelInPipes)
			usage += RateTemp;
		NoEngines++;
		pEngine = pEngine->List.NextItem ();
	}

	if(NoEngines)
		usage /= NoEngines;

	return(usage);
}

void Model::SetFuelTank(AirStrucPtr const ControlledAC, bool player)
{
#if BOB_LINUX
	static const bool bdgFuelcock = !getenv("BOB_NO_BDG_FUELCOCK");
	static const bool testEM = getenv("BOB_TEST_ENGINEMGMT") != NULL;
	if (testEM) Save_Data.flightdifficulty |= FD_ENGINEMANAGMENT;
	static bool planted = false;
	if (player && !planted && getenv("BOB_TEST_FUELCOCK_POS")) {
		planted = true;
		ControlledAC->fly.FuelCockPos = (SWord)atoi(getenv("BOB_TEST_FUELCOCK_POS"));
	}
	const bool cockInvalid = ControlledAC->fly.FuelCockPos < 0 || ControlledAC->fly.FuelCockPos > 3;
	if (getenv("BOB_TRACE_FUELCOCK"))
		fprintf(stderr, "[fuelcock] SetFuelTank player=%d enginemgmt=%d FuelCockPos=%d%s\n", (int)player,
		        (int)(Save_Data.flightdifficulty[FD_ENGINEMANAGMENT] ? 1 : 0), (int)ControlledAC->fly.FuelCockPos,
		        cockInvalid ? " (out of range)" : "");
	if((!player) || (!Save_Data.flightdifficulty[FD_ENGINEMANAGMENT]) || (bdgFuelcock && cockInvalid))
#else
	if((!player) || (!Save_Data.flightdifficulty[FD_ENGINEMANAGMENT]))
#endif
	{
		bool usingdroptanks = false;
		SLong maxfuel  = 0;
		SLong bestcock = 0;
		
		for(SWord cock = 0; cock < 4; cock++)
		{
			SLong totfuel = 0;
			for(SWord tank = 0; tank < 4; tank++)
				if((ControlledAC->classtype->fueltanktype[tank] == FT_DROPTANK) && (FuelCockTanks[cock][tank]))
					totfuel += ControlledAC->fly.fuel_content[tank];
			if(totfuel > maxfuel)
			{
				bestcock = cock;
				maxfuel  = totfuel;
			}
		}
		
		if(maxfuel == 0)
		{

			for(SWord cock = 0; cock < 4; cock++)
			{
				SLong totfuel = 0;
				SLong biggesttank = 0;
				SWord tank;
				for(tank = 0; tank < 4; tank++)
					if((FuelCockTanks[cock][tank]) && (ControlledAC->fly.fuel_content[tank]))
						if(ControlledAC->classtype->fueltankcap[tank] > biggesttank)
							biggesttank = ControlledAC->classtype->fueltankcap[tank];

				if(biggesttank > 0)
				{
					for(tank = 0; tank < 4; tank++)
						if(FuelCockTanks[cock][tank])
						{
							totfuel -= 1;
							if((ControlledAC->classtype->fueltankcap[tank] == biggesttank) && (ControlledAC->fly.fuel_content[tank]))
								totfuel += ControlledAC->classtype->fueltankcap[tank];
						}
					
					if(totfuel > maxfuel)
					{
						bestcock = cock;
						maxfuel = totfuel;
					}
				}
			}
		}
		
		for(SWord i = 0; i < 4; i++)
			ControlledAC->fly.use_this_tank[i] = FuelCockTanks[bestcock][i];

		ControlledAC->fly.FuelCockPos = bestcock;
	}
}

void Model::ProcessDevices ()
{

	DeltaCl = 0;
	DeltaCd = 0;
	DeltaCm = 0;
	DeltaAlpha = 0;

	PAERODEVICE pDevice = DeviceList;

	while (pDevice != NULL)
	{
		pDevice->Process ();
		pDevice = pDevice->List.NextItem ();
	}

}

void Model::GearUp (AirStrucPtr const ControlledAC)
{

	PAERODEVICE pDevice = DeviceList;

	while (pDevice != NULL)
	{
		pDevice->GearUp ();
		pDevice = pDevice->List.NextItem ();
	}
	SetGearAnimPos(ControlledAC,ANIM_GEAR_UP);
	SHAPE.NavigationLightsActive(ControlledAC, FALSE);
}

void Model::GearDown (AirStrucPtr const ControlledAC)
{

	PAERODEVICE pDevice = DeviceList;

	while (pDevice != NULL)
	{
		pDevice->GearDown ();
		pDevice = pDevice->List.NextItem ();
	}
	Animations(ControlledAC, true);
	SHAPE.NavigationLightsActive(ControlledAC, TRUE);
}

void Model::ProcessMainElements (AirStrucPtr const ControlledAC)
{
	if(AirSpeed < ControlLossV0)
		FControlLoss = 1;
	else
	{
		if(AirSpeed < ControlLossV1)
			FControlLoss = 1.0 - 0.8 * (AirSpeed - ControlLossV0) / (ControlLossV1 - ControlLossV0);
		else
			FControlLoss = 0.2;

		if(ControlledAC == Persons2::PlayerSeenAC)
		{
			SLong temp1 = (Elevator * Elevator) >> 15;
			SLong temp2 = (Aileron  * Aileron ) >> 15;
			if(temp2 > temp1)	temp1 = temp2;
			temp2 = (Rudder * Rudder) >> 15;
			if(temp2 > temp1)	temp1 = temp2;
			if(Math_Lib.rnd(32768) < (0.01 * temp1 / FControlLoss))
				_Miles.PlayOnce(FIL_SFX_OUT_OF_BREATH1, 128);
		}
	}

	PMAINPLANE pMainPlane = MainPlaneList;
	while (pMainPlane != NULL)
	{
		pMainPlane->Process (ControlledAC);
		pMainPlane = pMainPlane->List.NextItem ();
	}

	PSURFACE pSurface = SurfaceList;
	while (pSurface != NULL)
	{
		if (pSurface->Type != ST_MAINPLANE)
			pSurface->Process (ControlledAC);
		pSurface = pSurface->List.NextItem ();
	}

	PCYLINDER pCylinder = CylinderList;
	while (pCylinder != NULL)
	{
		pCylinder->Process (ControlledAC);
		pCylinder = pCylinder->List.NextItem ();
	}

	PTHRUSTPOINT pThrust = ThrustList;
	while (pThrust != NULL)
	{
		pThrust->Process ();
		pThrust = pThrust->List.NextItem ();
	}

		ProcessStoresDrag(ControlledAC);

	FCRD TempFCRD;
	TempFCRD.x = RotVel.x * RotInertia.x;
	TempFCRD.y = RotVel.y * RotInertia.y;
	TempFCRD.z = RotVel.z * RotInertia.z;

	CPrd(InertiaMoment, TempFCRD, RotVel);
	
	InertiaMoment.x *= -1;
	InertiaMoment.y *= -1;
	InertiaMoment.z *= -1;
}

void Model::ProcessStoresDrag (AirStrucPtr const ControlledAC)
{
	StoresForce.x = 0.0;
	StoresForce.y = 0.0;
	StoresForce.z = -( ControlledAC->weap.left.drag + ControlledAC->weap.centre.drag 
						+ ControlledAC->weap.right.drag );
	StoresForce.z *= DynamicPressure;

	FP Pos = ControlledAC->fly.pModel->MainPlaneList->Pos[0][1].x;
	StoresMoment.x = 0.0;
	StoresMoment.y =  ControlledAC->weap.right.drag - ControlledAC->weap.left.drag;
	StoresMoment.y *= DynamicPressure * Pos;
	StoresMoment.z = 0.0;
}

void Model::CalcNettForceMoment (FCRD& Force, FCRD& Moment)
{
	FCRD dmoment;

	FILE* fp;

	PMAINPLANE pMainPlane = MainPlaneList;
	while (pMainPlane != NULL)
	{
		for(SWord wing = 0; wing < 2; wing++)
			for(SWord section = 0; section < 2; section++)
			{
				AddVec (Force,  Force,  pMainPlane->eForce[wing][section]);
				AddVec (Moment, Moment, pMainPlane->eMoment[wing][section]);
		
				CPrd (dmoment, pMainPlane->eForce[wing][section], pMainPlane->Pos[wing][section]);
				AddVec (Moment, Moment, dmoment);

			}
		pMainPlane = pMainPlane->List.NextItem ();
	}

	PSURFACE pSurface = SurfaceList;
	while (pSurface != NULL)
	{
		AddVec (Force, Force, pSurface->Force);
		AddVec (Moment, Moment, pSurface->Moment);

		CPrd (dmoment, pSurface->Force, pSurface->Pos);
		AddVec (Moment, Moment, dmoment);

		pSurface = pSurface->List.NextItem ();

	}

	PCYLINDER pCylinder = CylinderList;
	while (pCylinder != NULL)
	{
		AddVec (Force, Force, pCylinder->Force);

		CPrd (dmoment, pCylinder->Force, pCylinder->Pos);
		AddVec (Moment, Moment, dmoment);

		pCylinder = pCylinder->List.NextItem ();

	}

	{
		AddVec (Force, Force, StoresForce);
		AddVec (Moment, Moment, StoresMoment);
	}

	AddVec (Moment, Moment, InertiaMoment);

#ifdef CALC_FORCE_MOMENT_LIMITS

	static FCRD MaxForce = {0,0,0};
	static FCRD MinForce = {0,0,0};

	static FCRD MaxMoment = {0,0,0};
	static FCRD MinMoment = {0,0,0};

	if (Force.x > MaxForce.x) MaxForce.x = Force.x;
	if (Force.y > MaxForce.y) MaxForce.y = Force.y;
	if (Force.z > MaxForce.z) MaxForce.z = Force.z;

	if (Force.x < MinForce.x) MinForce.x = Force.x;
	if (Force.y < MinForce.y) MinForce.y = Force.y;
	if (Force.z < MinForce.z) MinForce.z = Force.z;

	if (Moment.x > MaxMoment.x) MaxMoment.x = Moment.x;
	if (Moment.y > MaxMoment.y) MaxMoment.y = Moment.y;
	if (Moment.z > MaxMoment.z) MaxMoment.z = Moment.z;

	if (Moment.x < MinMoment.x) MinMoment.x = Moment.x;
	if (Moment.y < MinMoment.y) MinMoment.y = Moment.y;
	if (Moment.z < MinMoment.z) MinMoment.z = Moment.z;

	#define XFORCELIMIT 600000
	#define YFORCELIMIT 2500000
	#define ZFORCELIMIT 600000

	#define XMOMENTLIMIT 250000000
	#define YMOMENTLIMIT 250000000
	#define ZMOMENTLIMIT 250000000

	UWord bits = 0;

	if (Force.x > XFORCELIMIT)
	{
		Force.x = XFORCELIMIT;
		bits |= 0x4000;
	}
	if (Force.x < -XFORCELIMIT)
	{
		Force.x = -XFORCELIMIT;
		bits |= 0x400;
	}
	if (Force.y > YFORCELIMIT)
	{
		Force.y = YFORCELIMIT;
		bits |= 0x2000;
	}
	if (Force.y < -YFORCELIMIT)
	{
		Force.y = -YFORCELIMIT;
		bits |= 0x200;
	}
	if (Force.z > ZFORCELIMIT)
	{
		Force.z = ZFORCELIMIT;
		bits |= 0x1000;
	}
	if (Force.z < -ZFORCELIMIT)
	{
		Force.z = -ZFORCELIMIT;
		bits |= 0x100;
	}

	if (Moment.x > XMOMENTLIMIT)
	{
		Moment.x = XMOMENTLIMIT;
		bits |= 0x40;
	}
	if (Moment.x < -XMOMENTLIMIT)
	{
		Moment.x = -XMOMENTLIMIT;
		bits |= 0x4;
	}
	if (Moment.y > YMOMENTLIMIT)
	{
		Moment.y = YMOMENTLIMIT;
		bits |= 0x20;
	}
	if (Moment.y < -YMOMENTLIMIT)
	{
		Moment.y = -YMOMENTLIMIT;
		bits |= 0x2;
	}
	if (Moment.z > ZMOMENTLIMIT)
	{
		Moment.z = ZMOMENTLIMIT;
		bits |= 0x10;
	}
	if (Moment.z < -ZMOMENTLIMIT)
	{
		Moment.z = -ZMOMENTLIMIT;
		bits |= 0x1;
	}

#endif


}

#if defined(BOB_LINUX)
static bool bob_wingfail_old() { static int s = -1; if (s < 0) s = (getenv("BOB_WINGFAIL_OLD") && atoi(getenv("BOB_WINGFAIL_OLD"))) ? 1 : 0; return s == 1; }
static bool bob_wing_tr() { static int s = -1; if (s < 0) s = getenv("BOB_TRACE_WINGFAIL") ? 1 : 0; return s == 1; }
static const char* bob_wing_tname(int t)
{
	switch (t) { case AT_SPITFIRE: return "SPITFIRE"; case AT_HURRICANE: return "HURRICANE"; case AT_BF109: return "BF109";
	case AT_BF110: return "BF110"; case AT_JU87B: return "JU87B"; case AT_DEFIANT: return "DEFIANT"; case AT_BLENHIEM: return "BLENHEIM";
	case AT_JU88: return "JU88"; case AT_HE111: return "HE111"; case AT_DO17: return "DO17"; case AT_HE59: return "HE59"; }
	return "VOID";
}
static void bob_wing_limits(Model& m, AirStrucPtr const ac)
{
	if (m.WingLimSet || m.Type == AT_VOID) return;
	m.WingLimSet = 1;
	FP up = 8.0, down = -4.0;
	switch (m.Type)
	{	case AT_BF110: case AT_JU87B: up = 6.0; down = -3.0; break;
		case AT_JU88: up = 5.0; down = -2.5; break;
		case AT_BLENHIEM: case AT_HE111: up = 4.5; down = -2.0; break;
		case AT_DO17: up = 4.0; down = -2.0; break;
		case AT_HE59: up = 3.5; down = -1.5; break;
		default: break; }
	if (ac == Persons2::PlayerSeenAC && getenv("BOB_WINGFAIL_LIMIT") && atof(getenv("BOB_WINGFAIL_LIMIT")) > 0) up = atof(getenv("BOB_WINGFAIL_LIMIT"));
	m.MaxG = up; m.MinG = down;
}
static FP bob_wing_strength(AirStrucPtr const ac)
{
	const AircraftAnimData* a = (const AircraftAnimData*) ac->Anim;
	int in = a->LEFTWINGIN > a->RIGHTWINGIN ? a->LEFTWINGIN : a->RIGHTWINGIN;
	int out = a->LEFTWINGOUT > a->RIGHTWINGOUT ? a->LEFTWINGOUT : a->RIGHTWINGOUT;
	if (in > BS_DAMLV2) in = BS_DAMLV2;	if (out > BS_DAMLV2) out = BS_DAMLV2;
	const FP si = 1.0 - 0.2 * FP(in) / BS_DAMLV2, so = 1.0 - 0.1 * FP(out) / BS_DAMLV2;
	return si < so ? si : so;
}
float bob_wing_limit(AirStrucPtr ac)
{	Model& m = *ac->fly.pModel; bob_wing_limits(m, ac); return float(m.MaxG * bob_wing_strength(ac)); }
static void bob_wing_ev(Model& m, AirStrucPtr const ac, const char* ev, FP n, FP lim, FP S)
{
	if (!bob_wing_tr()) return;
	fprintf(stderr, "[wingfail] id=%d type=%s ai=%d t=%.2f ev=%s g=%.2f limit=%.2f ultimate=%.2f S=%.2f strain=%.3f\n", int(ac->uniqueID.count),
	        bob_wing_tname(m.Type), ac == Persons2::PlayerSeenAC ? 0 : 1, double(m.WingClock), ev, double(n), double(lim), double(1.5 * lim), double(S), double(m.WingStrain));
}
void Model::WingFailNew (AirStrucPtr const ac, FP forcey)
{
	if (Mass <= 0) return;
	const FP n = forcey / (Mass * GRAVITY);
	const FP dt = (EVERY8cs + 1) * MODEL_DT * 0.01;
	WingClock += dt;
	AircraftAnimData* adptr = (AircraftAnimData*) ac->Anim;
	if (adptr->LEFTWINGIN == BS_DEAD && adptr->RIGHTWINGIN == BS_DEAD) return;
	if (WingSettle > 0) { WingSettle -= dt; return; }
	bob_wing_limits(*this, ac);
	const FP S = bob_wing_strength(ac);
	const FP lim = (n >= 0 ? MaxG : MinG) * S;
	const FP r = lim != 0 ? n / lim : 0;
	if (bob_wing_tr() && atoi(getenv("BOB_TRACE_WINGFAIL")) >= 2 && r > 0.6) bob_wing_ev(*this, ac, "g", n, lim, S);
	if (r <= 1.0) { WingUltT = 0; WingOver = 0; return; }
	if (!WingOver) { WingOver = 1; bob_wing_ev(*this, ac, "limit", n, lim, S); }
	if (r >= 1.5)
	{	if (!(WingOverFlag & 2)) { WingOverFlag |= 2; bob_wing_ev(*this, ac, "ultimate", n, lim, S); }
		WingUltT += dt;
		if (WingUltT >= 0.15 || r >= 1.65)
		{	if (Type == AT_BF109)
				SHAPE.ForceDamage(ac, ac, &adptr->TAIL, BS_DEAD);
			else
			{	SHAPE.ForceDamage(ac, ac, &adptr->LEFTWINGIN, BS_DEAD);
				SHAPE.ForceDamage(ac, ac, &adptr->RIGHTWINGIN, BS_DEAD); }
			_Miles.PlayOnce(FIL_SFX_METAL_SNAP, ac);
			bob_wing_ev(*this, ac, "fail", n, lim, S);
			return; }
	}
	else WingUltT = 0;
	if (!(WingOverFlag & 1)) { WingOverFlag |= 1; }
	WingStrain += (r - 1.0) * dt;
	const UByte want = WingStrain >= 0.6 ? UByte(BS_DAMLV2) : WingStrain >= 0.15 ? UByte(BS_DAMLV1) : UByte(BS_ALIVE);
	bool set = false;
	if (adptr->LEFTWINGIN < want) { SHAPE.ForceDamage(ac, ac, &adptr->LEFTWINGIN, BitStates(want)); set = true; }
	if (adptr->RIGHTWINGIN < want) { SHAPE.ForceDamage(ac, ac, &adptr->RIGHTWINGIN, BitStates(want)); set = true; }
	if (set)
	{	_Miles.PlayOnce(FIL_SFX_CREAK7, 128);
		bob_wing_ev(*this, ac, want == BS_DAMLV2 ? "set2" : "set1", n, lim, S); }
	else _Miles.PlayOnce(FIL_SFX_CREAK7, (int)(128.0 * (r - 0.5) > 128.0 ? 128.0 : 128.0 * (r - 0.5)));
}
void Model::WingDamageAI (AirStrucPtr const ac, FP forcey)
{
	static int s = -1; if (s < 0) s = (getenv("BOB_WINGFAIL_AI") && !strcmp(getenv("BOB_WINGFAIL_AI"), "0")) ? 0 : 1;
	if (bob_wingfail_old() || !s) return;
	WingFailNew(ac, forcey);
}
#endif

void Model::WingDamage (AirStrucPtr const ControlledAC, FP forcey)
{
	FP NumG = forcey / (Mass * GRAVITY);
#if defined(BOB_LINUX)
	if (!bob_wingfail_old()) { WingFailNew(ControlledAC, forcey); return; }
#endif
	if( (NumG > MinG) && (NumG < MaxG) ) return;

	FP StressLevel = 0;

	if(NumG > MaxG) StressLevel = NumG / MaxG;
	if(NumG < MinG) StressLevel = NumG / MinG;

	if(StressLevel < 1.5)
		_Miles.PlayOnce(FIL_SFX_CREAK7, (int)(128.0 * (StressLevel - 0.5)));
	else
	{
		if(Math_Lib.rnd() <= 6554 * Timer_Code.FRAMETIME)
		{
			AircraftAnimData*	adptr = (AircraftAnimData*) ControlledAC->Anim;
			if(Type == AT_BF109)
				SHAPE.ForceDamage(ControlledAC,ControlledAC, &adptr->TAIL, BS_DEAD);
			else
			{
				SHAPE.ForceDamage(ControlledAC,ControlledAC, &adptr->LEFTWINGOUT, BS_DEAD);
				SHAPE.ForceDamage(ControlledAC,ControlledAC, &adptr->RIGHTWINGOUT, BS_DEAD);
			}
		}
		else
			_Miles.PlayOnce(FIL_SFX_CREAK7);
	}


}

void Model::CalcAcc ()
{

	Acc.x = NettForce.x / Mass - GRAVITY * Ori.x.y;
	Acc.y = NettForce.y / Mass - GRAVITY * Ori.y.y;
	Acc.z = NettForce.z / Mass - GRAVITY * Ori.z.y;

	TnsPnt(NettForce, wAcc, Ori);
	
	wAcc.x /= Mass;
	wAcc.y /= Mass;
	wAcc.z /= Mass;

	wAcc.y -= GRAVITY;
}

void Model::CalcRotAcc ()
{
	RotAcc.x = (NettMoment.x / RotInertia.x);
	RotAcc.y = (NettMoment.y / RotInertia.y);
	RotAcc.z = (NettMoment.z / RotInertia.z);
}

void Model::MovePilotEye ()
{
	CockpitBuf EyePos;
	CockpitBuf* pEyePos = &EyePos;

	FCRD NumG;
	FCRD DeltaEye;
	FP Scale = 1024.0;

	if(Trans_Obj.View_Object->trackeditem2)
	{
		DeltaEye.x = 0;	
		DeltaEye.y = 0;
		DeltaEye.z = 0;	
	}
	else
	{
		FP OneOverMass = 1 / Mass;
		FP OneOverG	   = 1 / GRAVITY;

		if((PilotEyePos.x == 0) && (PilotEyePos.y == 0) && (PilotEyePos.z == 0))
		{
			PilotEyePos.x = 0;
			PilotEyePos.y = 65;
			PilotEyePos.z = -150;
		}

		CPrd(NumG, PilotEyePos, RotAcc);

		NumG.x += NettForce.x * OneOverMass;
		NumG.y += NettForce.y * OneOverMass;
		NumG.z += NettForce.z * OneOverMass;

		NumG.x *= OneOverG;
		NumG.y *= OneOverG;
		NumG.z *= OneOverG;

		DeltaEye.x = -NumG.x * Scale * 4.0;	
		DeltaEye.y = -(NumG.y - 1.0) * Scale * 1.0;
		DeltaEye.z = -NumG.z * Scale * 4.0;	
		
		MODLIMIT(DeltaEye.x, 4.0 * Scale);
		MODLIMIT(DeltaEye.y, 4.0 * Scale);
		MODLIMIT(DeltaEye.z, 4.0 * Scale);
	}

	if( (TotalBuffet) && (!GearTouched) )
	{	
		if(FrameCount & 0x0001)
			DeltaEye.y += 0.075 * Scale * TotalBuffet;
		else
			DeltaEye.y -= 0.075 * Scale * TotalBuffet;

		if(FrameCount & 0x0002)
			DeltaEye.x += 0.025 * Scale * TotalBuffet;
		else
			DeltaEye.x -= 0.025 * Scale * TotalBuffet;

	}

#if BOB_LINUX
	{
		static const bool bdgFlap = !getenv("BOB_NO_BDG_FLAPBUFFET");
		SLong bvol = SLong(64.0 * TotalBuffet);
		if (GearTouched && bvol && getenv("BOB_TRACE_BUFFET")) {
			static int n = 0;
			if ((n++ % 50) == 0)
				fprintf(stderr, "[buffet] on the ground: TotalBuffet=%.2f vol=%d -> %s (n=%d)\n", (double)TotalBuffet,
				        (int)bvol, bdgFlap ? "silenced" : "played", n);
		}
		if (bdgFlap && GearTouched)
			bvol = 0;
		_Miles.PlayBuffet(bvol);
	}
#else
	_Miles.PlayBuffet(SLong(64.0 * TotalBuffet));
#endif

	fastMath.FloatToInt(&EyePos.delta.X,DeltaEye.x);
	fastMath.FloatToInt(&EyePos.delta.Y,DeltaEye.y);
	fastMath.FloatToInt(&EyePos.delta.Z,DeltaEye.z);
	
	EyePos.delta.X += (stretchyNeck<<10);

	SHAPE.SetCockpitBuffet(pEyePos);

	if(Save_Data.hardwareconfig[HW_GEFFECTS])
	{
		FP gBlack = 4.5;
		FP gRed   = -1.5;
		if (Save_Data.flightdifficulty[FD_POWERBOOST])
		{  gBlack *= 1.25;	gRed   *= 1.25;	}

		FP G = Inst.I_NormalAcc;
		if(Blood <= 1)
		{
			FP OldBlood = Blood;	
			FP BloodFlow = (gBlack - G) * 0.00025;
			if(	   ((BloodFlow > 0) && (Blood < 1))
				|| ((BloodFlow < 0) && (Blood > 0)) )
				Blood += BloodFlow * MODEL_DT;
			if(    ((OldBlood > 0.6667) && (Blood < 0.6667))
				|| ((OldBlood > 0.5)    && (Blood < 0.5)) )
				_Miles.PlayOnce(FIL_SFX_OUT_OF_BREATH2,128);

		}
		else
		{
			FP BloodFlow = (gRed - G) * 0.00025;
			if(	   ((BloodFlow > 0) && (Blood < 1.5))
				|| ((BloodFlow < 0) && (Blood > 1)) )
				Blood += BloodFlow * MODEL_DT;
		}
	}
	else
		Blood = 1;
}

void	Model::HandleHead(SLong	flags, SLong frameTime, SWord& eyeDeltaX)
{
	SWord MaxHeadX = 25;
	switch(Type)
	{
		case AT_SPITFIRE:	MaxHeadX = 25;	break;
		case AT_HURRICANE:	MaxHeadX = 30;	break;
		case AT_BF109:		MaxHeadX = 30;	break;
		case AT_BF110:		MaxHeadX = 40;	break;
		case AT_JU87B:		MaxHeadX = 40;	break;
	}

	if(!AutoOpenCanopy())
		MaxHeadX /= 3;

	SWord desdelta = 0;
	if(flags == ZR_HeadLeft)
		desdelta = -MaxHeadX;
	else if(flags == ZR_HeadRight)
		desdelta = MaxHeadX;
#if BOB_LINUX
	else if(flags == 0x45)
		desdelta = 3;
	else if(Type == AT_BF109)
	{
		extern int rowan_bdg_int(const char*, int);
		static int abg = -1; if (abg < 0) abg = rowan_bdg_int("ALWAYS_BEHIND_GUNSIGHT", 0);
		if (abg) desdelta = 3;
	}
#endif

	stretchyNeck = (stretchyNeck + desdelta) / 2;
	eyeDeltaX = stretchyNeck;

}

void Model::SetSpeed(AirStrucPtr const ControlledAC, FP desiredspeed)
{
	FP DesiredSpeed = 0.0001 * desiredspeed;
	PENGINE pEngine = EngineList;
	FP TotalThrust = 0;

	while (pEngine != NULL)
	{
		if(pEngine->Type == ET_JET) TotalThrust += pEngine->MaxThrust;
		pEngine = pEngine->List.NextItem ();
	}
	
	FP MaxAccel = 0;
	if(TotalThrust > 0) MaxAccel = TotalThrust / Mass;
	else MaxAccel = 0.1;

	MaxAccel *= 4.0;
	if(Save_Data.flightdifficulty [FD_POWERBOOST])
		MaxAccel *= 1.5;
	
	FCRD GroundVel;
	TnsAxs(Vel, GroundVel, Ori);

	FP RequiredAcc = (DesiredSpeed - GroundVel.z) / MODEL_DT;

	FP AbsReqAcc = RequiredAcc;
	if(AbsReqAcc < 0) AbsReqAcc *= -1;
	if(AbsReqAcc > MaxAccel) CheatAcc.z = MaxAccel;
	else
		CheatAcc.z = AbsReqAcc;

	if(RequiredAcc < 0) CheatAcc.z *= -1;


	CheatAcc.z = CheatAcc.z - RotVel.x * GroundVel.y + RotVel.y * GroundVel.x;
}

void Model::ModifyAcc(FCRD OldAcc, FCRD NewAcc)
{
	FCRD DeltaAcc;
	NullVec(DeltaAcc);
	if(NewAcc.x != 32767)	DeltaAcc.x = NewAcc.x - OldAcc.x;
	if(NewAcc.y != 32767)	DeltaAcc.y = NewAcc.y - OldAcc.y;
	if(NewAcc.z != 32767)	DeltaAcc.z = NewAcc.z - OldAcc.z;

	TnsPnt(DeltaAcc, DeltaAcc, Ori);
	AddVec(wAcc, wAcc, DeltaAcc);
}

void Model::ChangeDirection(AirStrucPtr const ControlledAC, FP DeltaPitch, FP DeltaYaw, FP DeltaRoll)
{
	FCRD GroundVel;
	TnsAxs(Vel, GroundVel, Ori);

	MODMAXMIN(DeltaPitch, -0.00250 * MODEL_DT, 0.00500 * MODEL_DT);
	MODMAXMIN(DeltaYaw  , -0.00125 * MODEL_DT, 0.00125 * MODEL_DT);
	MODMAXMIN(DeltaRoll , -0.02500 * MODEL_DT, 0.02500 * MODEL_DT);

	RotOriXVec(Ori, DeltaPitch);	
	RotOriYVec(Ori, DeltaYaw);	
	RotOriZVec(Ori, DeltaRoll);	

	NrmVec(Ori.y, Ori.y);
	NrmVec(Ori.z, Ori.z);

	CPrdX(Ori);
	NrmVec(Ori.x, Ori.x);
	TnsPnt(GroundVel, Vel, Ori);

	NullVec(RotVel);

	UpdateAirStruc (ControlledAC);
}

void Model::TransInt (ITERATION_MASK mask, FP TimeFactor)
{
	FP dT = MODEL_DT * TimeFactor;

	switch (mask)
	{
		case ALL:
			Vel.x += wAcc.x * dT;
			Vel.y += wAcc.y * dT;
			Vel.z += wAcc.z * dT;

			MODLIMIT(Vel.x, 500);
			MODLIMIT(Vel.y, 500);
			MODLIMIT(Vel.z, 500);

			
			Pos.x += Vel.x * dT;
			Pos.y += Vel.y * dT;
			Pos.z += Vel.z * dT;

			break;

		case YZ_ONLY:

			Vel.y += wAcc.y * dT;
			Vel.z += wAcc.z * dT;

			Pos.y += Vel.y * dT;
			Pos.z += Vel.z * dT;

			break;

		case Y_ONLY:

			Vel.y += wAcc.y * dT;

			Pos.y += Vel.y * dT;

			break;
	}
}

void Model::RotInt (ITERATION_MASK mask)
{
	if (mask == XZ_ONLY)
	{
		RotVel.x += RotAcc.x * MODEL_DT;
		RotVel.z += RotAcc.z * MODEL_DT;

		RotOriXVec (Ori, RotVel.x * MODEL_DT);
		RotOriZVec (Ori, RotVel.z * MODEL_DT);
	}

	if (mask == ALL)
	{
		RotVel.x += RotAcc.x * MODEL_DT;
		RotVel.y += RotAcc.y * MODEL_DT;
		RotVel.z += RotAcc.z * MODEL_DT;

		MODLIMIT(RotVel.x, F2PIE * 0.01);
		MODLIMIT(RotVel.y, F2PIE * 0.01);
		MODLIMIT(RotVel.z, F2PIE * 0.01);

		RotVelInt ();
	}
}

void Model::RotVelInt ()
{
	RotOriZVec (Ori, RotVel.z * MODEL_DT * 0.5);
	RotOriYVec (Ori, RotVel.y * MODEL_DT * 0.5);
	RotOriXVec (Ori, RotVel.x * MODEL_DT);
	RotOriYVec (Ori, RotVel.y * MODEL_DT * 0.5);
	RotOriZVec (Ori, RotVel.z * MODEL_DT * 0.5);

	CPrdX (Ori);
	CPrdZ (Ori);

	NrmVec (Ori.x, Ori.x);
	NrmVec (Ori.y, Ori.y);
	NrmVec (Ori.z, Ori.z);
}

void Model::RemoveStore(weap_info *weapptr,SLong pos,int mass, int drag, Bool fueltank)
{
	if(pos > 0) pos = MainPlaneList->Pos[0][1].x;
	if(pos < 0) pos = MainPlaneList->Pos[1][1].x;
	if (weapptr->mass < mass)
		mass = weapptr->mass;
	weapptr->mass -= mass;
	weapptr->drag -= drag;
	if (weapptr->drag < 0)
		weapptr->drag = 0;
	if (fueltank)
	{
	}

}

void Model::RemoveMass(FP amount,FP massX, FP massY, FP massZ)
{
	Mass -= amount;

	FP distance;
	distance     =  VecLen2D (massY, massZ);
	RotInertia.x -= amount * distance * distance;	
	
	distance     =  VecLen2D (massX, massZ);
	RotInertia.y -= amount* distance * distance;	
	
	distance     =  VecLen2D (massX, massY);
	RotInertia.z -= amount * distance * distance;

	if(Mass < 1) Mass = 1;
	if(RotInertia.x < InertiaEmpty.x) RotInertia.x = InertiaEmpty.x;
	if(RotInertia.y < InertiaEmpty.y) RotInertia.y = InertiaEmpty.y;
	if(RotInertia.z < InertiaEmpty.z) RotInertia.z = InertiaEmpty.z;
}

void Model::AddMass(FP amount,FP massX, FP massY, FP massZ)
{
	Mass += amount;
	
	FP distance;
	distance     =  VecLen2D (massY, massZ);
	RotInertia.x += amount * distance * distance;	
	
	distance     =  VecLen2D (massX, massZ);
	RotInertia.y += amount * distance * distance;	
	
	distance     =  VecLen2D (massX, massY);
	RotInertia.z += amount * distance * distance;	
}

void Model::SetMassInertias (AirStrucPtr const ControlledAC, FP EmptyIxx, FP EmptyIyy, FP EmptyIzz)
{
	int	fuelfactor = 2;
	
	InertiaEmpty.x = EmptyIxx * 1000000;
	InertiaEmpty.y = EmptyIyy * 1000000;
	InertiaEmpty.z = EmptyIzz * 1000000;

	UpdateMassInertias(ControlledAC);
	
}
	
void Model::SetTrim (SWord elevtrim, SWord ailtrim, SWord rudtrim)
{
	MaxElevatorTrim = elevtrim;
	MaxAileronTrim  = ailtrim;
	MaxRudderTrim   = rudtrim;
}

void Model::SetFuelCockTanks(SWord index, bool b0, bool b1, bool b2, bool b3)
{
	FuelCockTanks[index][0] = b0;
	FuelCockTanks[index][1] = b1;
	FuelCockTanks[index][2] = b2;
	FuelCockTanks[index][3] = b3;
}

void Model::UpdateMassInertias (AirStrucPtr const ControlledAC)
{
	Mass	   = ControlledAC->classtype->weightempty;
	RotInertia = InertiaEmpty;

	if((_DPlay.Implemented) && (_DPlay.GameType < DPlay::COMMSQUICKMISSION))
		return;

	for(SWord i = 0; i < 4; i++)
		{
			FP mass = ControlledAC->fly.fuel_content[i] * 0.001;
			FP dist = ControlledAC->classtype->fueltankxpos[i];
			Mass += mass;
			RotInertia.y += mass * dist * dist;
			RotInertia.z += mass * dist * dist;
		}

	{
		FP dist = 0;
		if(MainPlaneList)
			dist = MainPlaneList->Pos[0][0].x;

		FP mass = ControlledAC->weap.centre.mass * 0.001;
		Mass += mass;
		mass = (ControlledAC->weap.left.mass + ControlledAC->weap.right.mass) * 0.001;
		Mass += mass;
		RotInertia.y += mass * dist * dist;
		RotInertia.z += mass * dist * dist;
	}
}

void Model::Instruments (AirStrucPtr const ControlledAC)
{
	Inst.SetInstruments (ControlledAC,this);

	if (Controlled)
	{
		SLong AltHome = 0;
		if(ControlledAC->ai.homebase)
			AltHome = ControlledAC->ai.homebase->World.Y;
		FP Altitude = (ControlledAC->World.Y - AltHome) * 0.032808;
		
		PolyPitAnimData*	ppadptr = (PolyPitAnimData*)ControlledAC->Anim;
		int		totalammo = ppadptr->actotalammoleft;

 		OverLay.SetInfoLineVals(10 * Speed, totalammo, Altitude, Inst.I_Heading, ControlledAC->fly.thrustpercent); 
		if (ControlledAC->ai.unfriendly)
		{
			ControlledAC->InterceptandRange (&ControlledAC->ai.unfriendly->World);
	 		SWord HI = (SWord) (ControlledAC->HdgIntercept - ControlledAC->hdg);
			HI = Rowan2Degs(HI);
		}
	}


#ifdef PRINTINSTRUMENTS
	PrintInstruments (this);

	PrintVar (0,9,"thrust lbf %.0f  ", EngineList->Thrust * 0.224769611);

#endif

}

void Model::ACMInstruments (AirStrucPtr const ControlledAC)
{
	Inst.I_TrueGroundSpeed = 0;
	if(EngineList)
		Inst.I_EngineRpm0 = EngineList->Speed * 954.93;
	else
		Inst.I_EngineRpm0 = 0;

	if(EngineList->List.NextItem())
		Inst.I_EngineRpm1 = EngineList->List.NextItem()->Speed * 954.93;
	else
		Inst.I_EngineRpm1 = 0;

	Inst.I_NormalAcc = Acc.y / GRAVITY + Ori.y.y;
}

void Model::Ground (AirStrucPtr const ControlledAC)
{
	Grid_Base* cornerAlt = (Grid_Base*)Grid_Base::gridfiles[Grid_Base::GF_CORNERALT].getdata();
	int Y = cornerAlt->getWorld(Pos.x, Pos.z);

	if(Pos.y > Y + FT_1000)
	{
		if(!(FrameCount & 0xff))
			GroundHeight = _Collide.GroundAltitude(ControlledAC->World);
		return;
	}

	Collide::Pos landed = _Collide.LANDED_OK;
	ANGLES Temp1, Temp2;
	landed = _Collide.HaveWeLanded (ControlledAC, Temp1, Temp2);
	if(landed == _Collide.NOTTOUCHED)
	{
		if (SHAPESTUFF.GetShapePtr(ControlledAC->shape)->AnimDataSize == AIRCRAFTANIM)
		{
			AircraftAnimData	*adptr = (AircraftAnimData*) ControlledAC->Anim;

			if ((ControlledAC == Persons2::PlayerSeenAC) && adptr->justlanded)
				_Miles.StopSample(FIL_SFX_LANDING_GRASS_LOOP,ControlledAC);

			adptr->hasdust = FALSE;
			adptr->justlanded = FALSE;
		}
	}
	else
	{
		if ((Manual_Pilot.ControlledAC2 == ControlledAC) && GearTouched)
			_Miles.PlayLanded(ControlledAC, (int)(Speed * 100), GearSkid);

		if (landed != _Collide.LANDED_OK)
			Trans_Obj.LandedEffect(ControlledAC,landed);
	}
}

void	Model::DeathSequenceOverride(int	newmovecode)
{
}

void	Model::ProcessAeroPacket(AirStrucPtr const ControlledAC, UByte DeviceID, SWord Att)
{
	UByte		devcnt = 0;
	PAERODEVICE pAeroDevice = DeviceList;
	while (pAeroDevice != NULL)
	{
		if (devcnt == DeviceID)
		{

			pAeroDevice->OldAttractor=Att;
			pAeroDevice->Attractor=Att;

			pAeroDevice->Action (ControlledAC, AeroDevice::CT_AUTO,FALSE);
			break;
		}
		else
		{
			pAeroDevice = pAeroDevice->List.NextItem ();
			devcnt++;
		}
	}
}

void Model::CalcStickForceFeedback()
{
	const int _Damping	= 0;
	const int _StiffX	= 1;
	const int _StiffZ	= 2;
	const int _WaveX	= 3;

	SWord WhatThisFrame = _Damping;
	WhatThisFrame = FrameCount & 0x03;
	
	switch(WhatThisFrame)
	{
		case _Damping:
		{
			FP damp = 1000;
			if(_Analogue.FF_aerodynamic)
			{
				damp = 0.5 * AmbDensity * AirSpeed * (FP)ControlForce * (100000.0 * 0.01) / FControlLoss;
				damp = (damp * _Analogue.FF_aerodynamic) / 5;
				MODLIMIT(damp, 10000);
			}
			_Analogue.FFdamp.Set(damp, damp);
			break;
		}

		case _StiffX:
		{
			FP Stiffx = 5000;
			if(_Analogue.FF_aerodynamic)
			{
				Stiffx = 0.5 * AmbDensity * AirSpeed * (FP)ControlForce * (1000000.0 * 0.01) / FControlLoss;
				Stiffx = (Stiffx * _Analogue.FF_aerodynamic) / 5;
				MODLIMIT(Stiffx, 10000);
			}
			_Analogue.FFstiff.SetX(0, Stiffx);
			break;
		}

		case _StiffZ:
		{
			FP Stiffz = 5000;
			if(_Analogue.FF_aerodynamic)
			{
				FP DynPress = 0.5 * AmbDensity * AirSpeed;
				PENGINE pEngine = EngineList;
				if(pEngine->Type == ET_PISTON)
					DynPress = 0.5 * AmbDensity * pEngine->SlipVel;

				Stiffz = DynPress * (FP)ControlForce * (1000000.0 * 0.01) / FControlLoss;
				Stiffz = (Stiffz * _Analogue.FF_aerodynamic) / 5;
				MODLIMIT(Stiffz, 10000);
			}
			_Analogue.FFstiff.SetZ(0, Stiffz);
			break;
		}

		case _WaveX:
		{
			FP FwaveX = 0, MwaveX = 0; 
			Bool SetForce = FALSE;
			if((!Key_Tests.KeyHeld3d(SHOOT)) || (!_Analogue.FF_gun))
			{
				if(_Analogue.FF_airframe)
				{
					if(GearTouched)
					{
						FwaveX = Speed;
						MwaveX = Speed * 100.0;
						MwaveX = (MwaveX * _Analogue.FF_airframe) / 5;
						MODMAXMIN(MwaveX, 0, 10000);
						SetForce = TRUE;
					}
				}
				if((_Analogue.FF_buffet) && (!SetForce))
				{
					{
						FwaveX = 10;
						MwaveX = 2500.0 * TotalBuffet * 0.01 * (FP)BuffetForce;
						MwaveX = (MwaveX * _Analogue.FF_buffet) / 5;
						SetForce = TRUE;
					}
				}
				if(SetForce)
				{
					MODLIMIT(MwaveX, 10000);
					_Analogue.FFshake.SetX(MwaveX, FwaveX, FALSE);
				}
				break;
			}
		}

		break;
	}
}

void	Model::SetGunOri(Float	vx, Float vy, Float vz)
{
	subGunSet = true;

	subGun_x = vx;
	subGun_y = vy;
	subGun_z = vz;
}

bool	Model::GetGunOri(Float&	vx, Float& vy, Float& vz)
{
	vx=subGun_x;
	vy=subGun_y;
	vz=subGun_z;

	return subGunSet;
}

void	Model::CalcLauncherVel(SLong mvel, SLong &vx, SLong &vy, SLong &vz, SLong gunposx, SLong gunposy, SLong gunposz)
{
	SLong wx, wy, wz;

#define BULLETSCONVERGE
#ifdef  BULLETSCONVERGE
	if(		gunposx
		&& (this == Persons2::PlayerSeenAC->fly.pModel)
		&&	!SHAPE.UsingRearGunner()	)
	{
#if BOB_LINUX
		static Float CONVERGENCE = -1;
		if (CONVERGENCE < 0)
		{
			extern double rowan_bdg_float(const char*, double);
			const double yd = rowan_bdg_float("CONVERGENCE", 0.0);
			CONVERGENCE = (yd >= 50.0 && yd <= 1000.0) ? Float(yd * 91.44) : Float(22500);
			if (getenv("BOB_TRACE_CONVERGENCE"))
				fprintf(stderr, "[convergence] bdg.txt CONVERGENCE=%.0f yd -> %.0f cm (Rowan 22500)\n", yd, (double)CONVERGENCE);
		}
#else
		const Float CONVERGENCE = 22500;
#endif
		FP velx = FP(mvel) * ((Pos.x + CONVERGENCE * Ori.z.x + 100.0 * Ori.y.x) - FP(gunposx)) / CONVERGENCE + 10000.0 * Vel.x;
		FP vely = FP(mvel) * ((Pos.y + CONVERGENCE * Ori.z.y + 100.0 * Ori.y.y) - FP(gunposy)) / CONVERGENCE + 10000.0 * Vel.y;
		FP velz = FP(mvel) * ((Pos.z + CONVERGENCE * Ori.z.z + 100.0 * Ori.y.z) - FP(gunposz)) / CONVERGENCE + 10000.0 * Vel.z;

		fastMath.FloatToInt(&vx,float(velx));
		fastMath.FloatToInt(&vy,float(vely));
		fastMath.FloatToInt(&vz,float(velz));

		MissManCampSky().GetWind(Pos.y, wx, wy, wz);

		vx += wx;
		vy += wy;
		vz += wz;

		return;
	}
#endif
	
	float	muzvel = float(mvel)*0.0001;
	float	vvx;
	float	vvy;
	float	vvz;

	if (subGunSet)
	{
		float	fx = subGun_x;
		float	fy = subGun_y;
		float	fz = subGun_z;

		vvx = (GunOri.x.x * fx)+(GunOri.y.x * fy)+(GunOri.z.x * fz);
		vvy = (GunOri.x.y * fx)+(GunOri.y.y * fy)+(GunOri.z.y * fz);
		vvz = (GunOri.x.z * fx)+(GunOri.y.z * fy)+(GunOri.z.z * fz);

		float	rmag = fastMath.FastInvSqrt(vvx*vvx+vvy*vvy+vvz*vvz);
		vvx *= rmag;
		vvy *= rmag;
		vvz *= rmag;

		subGunSet = false;
	}
	else
	{
		vvx = GunOri.z.x;
		vvy = GunOri.z.y;
		vvz = GunOri.z.z;
	}

	vvx *= muzvel;
	vvy *= muzvel;
	vvz *= muzvel;

 	vvx += GunVel.x;
 	vvy += GunVel.y;
 	vvz += GunVel.z;

	vvx *= 10000.0;
	vvy *= 10000.0;
	vvz *= 10000.0;

	fastMath.FloatToInt(&vx,vvx);
	fastMath.FloatToInt(&vy,vvy);
	fastMath.FloatToInt(&vz,vvz);

	MissManCampSky().GetWind(Pos.y, wx, wy, wz);

	vx += wx;
	vy += wy;
	vz += wz;
}

void	Model::BackupForGunsight()
{
	BakRotVel = AveRotVel;
	BakOri = Ori;
}
	
void	Model::CalcGunsightPos(SLong range, SWord gunvel, SLong& dx, SLong& dy, SLong& dz)
{
	if(fixgunsight)
	{
		FP VerticalOffset = 0;
		FCRD delta;
		delta.x = 10000 * BakOri.z.x;
		delta.y = 10000 * BakOri.z.y - VerticalOffset * BakOri.y.y;
		delta.z = 10000 * BakOri.z.z;

		dx = (SLong)delta.x;
		dy = (SLong)delta.y;
		dz = (SLong)delta.z;

		return;
	}

	FP fgunvel = FP(gunvel * 0.1);
	FP frange  = FP(range * 0.01);
	FP ftime   = frange / fgunvel;
	FCRD sightoffset;

	FCRD gBulletVel;
	gBulletVel.x = fgunvel * BakOri.z.x;
	gBulletVel.y = fgunvel * BakOri.z.y;
	gBulletVel.z = fgunvel * BakOri.z.z;

	sightoffset.x = gBulletVel.x * ftime;
	sightoffset.y = gBulletVel.y * ftime;
	sightoffset.z = gBulletVel.z * ftime;

	FCRD gRotVel;
	TnsPnt(BakRotVel, gRotVel, BakOri);
	gRotVel.x *= 100.0;
	gRotVel.y *= 100.0;
	gRotVel.z *= 100.0;

	FCRD targvel;
	CPrd(targvel, sightoffset, gRotVel);
	
	sightoffset.x -= targvel.x * ftime;
	sightoffset.y -= targvel.y * ftime;
	sightoffset.z -= targvel.z * ftime;

	sightoffset.y -= 0.5 * 9.8065 * ftime * ftime;

	sightoffset.x *= 100.0;
	sightoffset.y *= 100.0;
	sightoffset.z *= 100.0;
	dx = SLong(sightoffset.x);
	dy = SLong(sightoffset.y);
	dz = SLong(sightoffset.z);
}


void	Model::CalcLauncherPos(SLong&	posx, SLong& posy, SLong& posz)
{
	if (_Replay.Playback)
	{
		Ori.x.x = 1;
		Ori.x.y = 0;
		Ori.x.z = 0;
		Ori.y.x = 0;
		Ori.y.y = 1;
		Ori.y.z = 0;
		Ori.z.x = 0;
		Ori.z.y = 0;
		Ori.z.z = 1;

		SetOri (Ori, Rowan2Rads(replay_pitch), Rowan2Rads(replay_hdg), Rowan2Rads(replay_roll));
	}

	Float	posx2, posy2, posz2;
  	Float	fx, fy, fz;

	fx = Float(posx);
	fy = Float(posy);
	fz = Float(posz);

	posx2 = (Ori.x.x * fx);
	posx2 += (Ori.y.x * fy);
	posx2 += (Ori.z.x * fz);

	posy2 = (Ori.x.y * fx);
	posy2 += (Ori.y.y * fy);
	posy2 += (Ori.z.y * fz);

	posz2 = (Ori.x.z * fx);
	posz2 += (Ori.y.z * fy);
	posz2 += (Ori.z.z * fz);

	posx = SLong(posx2);
	posy = SLong(posy2);
	posz = SLong(posz2);
}

void	Model::RememberForGunSight(bool fixsight, AirStrucPtr	ac)
{
	if (ac->classtype->aerobaticfactor == AEROBATIC_LOW)
	{
		GunOri.x.x = 1;
		GunOri.x.y = 0;
		GunOri.x.z = 0;
		GunOri.y.x = 0;
		GunOri.y.y = 1;
		GunOri.y.z = 0;
		GunOri.z.x = 0;
		GunOri.z.y = 0;
		GunOri.z.z = 1;

		SetOri (GunOri, Rowan2Rads(ac->pitch), -Rowan2Rads(ac->hdg), Rowan2Rads(ac->roll));

		GunVel.x = 0.0001 * Float(ac->vel_x);
		GunVel.y = 0.0001 * Float(ac->vel_y);
		GunVel.z = 0.0001 * Float(ac->vel_z);
	}
	else
	{
		GunOri = Ori;
		GunVel = Vel;
	}

	fixgunsight = fixsight;
}

void	Model::SetPlayerMoving(AirStrucPtr const ControlledAC)
{
}

#ifdef DISPLAY_MONO_DATA

void PrintModelData (AirStrucPtr const ControlledAC,Model* mod, ULong x, ULong y)
{

	Bool Pos		 = FALSE;
	Bool Instruments = FALSE;
	Bool Interactive = FALSE;
	Bool Engine		 = FALSE;
	Bool Controls	 = FALSE;
	Bool Aoas		 = FALSE;
	Bool Atmosphere	 = FALSE;
	Bool Mass		 = FALSE;
	Bool Anims		 = FALSE;
	Bool Gear		 = FALSE;
	Bool Acm		 = FALSE;
	Bool AnglesForces= FALSE;
	Bool Fin		 = FALSE;
	Bool Tune		 = FALSE;

	ULong n;


	if (Pos)
	{
		y++;

		PrintVar(x, y++, "X: %.0f  ", (FP)mod->Pos.x);
		PrintVar(x, y++, "Z: %.0f  ", (FP)mod->Pos.z);
	}


	if (Instruments)
	{
		PrintVar(x, y++, "I_TrueGroundSpeed        %.0f  ", FP(mod->Inst.I_TrueGroundSpeed));
		PrintVar(x, y++, "I_TrueAirSpeed           %.0f  ", FP(mod->Inst.I_TrueAirSpeed));
		PrintVar(x, y++, "I_IndicatedAirSpeed      %.0f  ", FP(mod->Inst.I_IndicatedAirSpeed));
		PrintVar(x, y++, "I_MachNo                 %.2f  ", FP(mod->Inst.I_MachNo));
		PrintVar(x, y++, "I_PitchAngle             %.1f  ", FP(mod->Inst.I_PitchAngle));
		PrintVar(x, y++, "I_RollAngle              %.1f  ", FP(mod->Inst.I_RollAngle));
		PrintVar(x, y++, "I_Heading                %.0f  ", FP(mod->Inst.I_Heading));
		PrintVar(x, y++, "I_RateOfClimb            %.0f  ", FP(mod->Inst.I_RateOfClimb));
		PrintVar(x, y++, "I_Altitude               %.0f  ", FP(mod->Inst.I_Altitude));
		PrintVar(x, y++, "I_RadioAltitude          %.0f  ", FP(mod->Inst.I_RadioAltitude));
		PrintVar(x, y++, "I_Turn                   %.1f  ", FP(mod->Inst.I_Turn));
		PrintVar(x, y++, "I_Slip                   %.1f  ", FP(mod->Inst.I_Slip));
		PrintVar(x, y++, "I_UndercarraigePosition0 %.0f  ", FP(mod->Inst.I_UndercarraigePosition0));
		PrintVar(x, y++, "I_UndercarraigePosition1 %.0f  ", FP(mod->Inst.I_UndercarraigePosition1));
		PrintVar(x, y++, "I_MechanicalUndercgeIndi %.0f  ", FP(mod->Inst.I_MechanicalUndercarraigeIndicator));
		PrintVar(x, y++, "I_ElevatorTrimTab        %.0f  ", FP(mod->Inst.I_ElevatorTrimTab));
		PrintVar(x, y++, "I_FuelContents           %.0f  ", FP(mod->Inst.I_FuelContents));
		PrintVar(x, y++, "I_FuelWarningLamp0       %.0f  ", FP(mod->Inst.I_FuelWarningLamp0));
		PrintVar(x, y++, "I_FuelWarningLamp1       %.0f  ", FP(mod->Inst.I_FuelWarningLamp1));
		PrintVar(x, y++, "I_FuelWarningLamp2       %.0f  ", FP(mod->Inst.I_FuelWarningLamp2));
		PrintVar(x, y++, "I_FuelWarningLamp3       %.0f  ", FP(mod->Inst.I_FuelWarningLamp3));
		PrintVar(x, y++, "I_FuelPressure           %.0f  ", FP(mod->Inst.I_FuelPressure));
		PrintVar(x, y++, "I_OilContent             %.0f  ", FP(mod->Inst.I_OilContent));
		PrintVar(x, y++, "I_OilPressure            %.0f  ", FP(mod->Inst.I_OilPressure));
		PrintVar(x, y++, "I_OilTemperature         %.1f  ", FP(mod->Inst.I_OilTemperature));

		x = 40;
		y = -1;

		PrintVar(x, y++, "I_RadiatorTemperature0   %.1f  ", FP(mod->Inst.I_RadiatorTemperature0));
		PrintVar(x, y++, "I_Boost0                 %.2f  ", FP(mod->Inst.I_Boost0));
		PrintVar(x, y++, "I_EngineRpm0             %.0f  ", FP(mod->Inst.I_EngineRpm0));
		PrintVar(x, y++, "I_VoltMeter              %.0f  ", FP(mod->Inst.I_VoltMeter));
		PrintVar(x, y++, "I_PropPitch0             %.0f  ", FP(mod->Inst.I_PropPitch0));
		PrintVar(x, y++, "I_FlapsIndicator         %.0f  ", FP(mod->Inst.I_FlapsIndicator));
		PrintVar(x, y++, "I_NormalAcc              %.2f  ", FP(mod->Inst.I_NormalAcc));
	}

	if(Interactive)
	{
		y++;
		PrintVar(x, y++, "C_FlapLever              %.0f  ", FP(mod->Inst.C_FlapLever));
		PrintVar(x, y++, "C_UndercarraigeLever     %.0f  ", FP(mod->Inst.C_UndercarraigeLever));
		PrintVar(x, y++, "C_H_Gate                 %.0f  ", FP(mod->Inst.C_H_Gate));
		PrintVar(x, y++, "C_EmergencyUndercarraige %.0f  ", FP(mod->Inst.C_EmergencyUndercarraige));
		PrintVar(x, y++, "C_DiveBrakeLever         %.0f  ", FP(mod->Inst.C_DiveBrakeLever));
		PrintVar(x, y++, "C_ElevatorTrim           %.0f  ", FP(mod->Inst.C_ElevatorTrim));
		PrintVar(x, y++, "C_RudderTrim             %.0f  ", FP(mod->Inst.C_RudderTrim));
		PrintVar(x, y++, "C_Throttle0              %.0f  ", FP(mod->Inst.C_Throttle0));
		PrintVar(x, y++, "C_PropPitch0             %.0f  ", FP(mod->Inst.C_PropPitch0));
		PrintVar(x, y++, "C_Magnetos0              %.0f  ", FP(mod->Inst.C_Magnetos0));
		PrintVar(x, y++, "C_PrimerPump0            %.0f  ", FP(mod->Inst.C_PrimerPump0));
		PrintVar(x, y++, "C_FuelCock0              %.0f  ", FP(mod->Inst.C_FuelCock0));
		PrintVar(x, y++, "C_StarterButton0         %.0f  ", FP(mod->Inst.C_StarterButton0));
		PrintVar(x, y++, "C_BoostControlCutout     %.0f  ", FP(mod->Inst.C_BoostControlCutout));
		PrintVar(x, y++, "C_HoodCatch              %.0f  ", FP(mod->Inst.C_HoodCatch));
		PrintVar(x, y++, "C_FuelGuageSelector      %.0f  ", FP(mod->Inst.C_FuelGuageSelector));
	}

	if (Gear)
	{
		PrintVar( 0, 3, "Vel.Z %.2f ", FP(-mod->AirVel.z));
		PrintVar( 0, 4, "Vel.X %.2f ", FP(-mod->AirVel.x));
		PrintVar( 0, 5, "Roll  %.4f ", FP(mod->fRoll * 57.3));
		PrintVar( 0, 6, "Pitch %.4f ", FP(mod->fPitch * 57.3));

		PGEAR pGear = mod->GearList;

		while (pGear != NULL)
		{
			FCRD GlobForce;
			TnsPnt(pGear->TyreForce, GlobForce, mod->Ori);

			switch(pGear->Ident)
			{
				case NOSE:
				{
					PrintVar(30,  5, "LegPos  %.4f ", FP(pGear->LegPos));
					PrintVar(30,  6, "Force.X %.0f ", FP(GlobForce.x));
					PrintVar(30,  7, "Force.Y %.0f ", FP(GlobForce.y));
					PrintVar(30,  8, "Force.Z %.0f ", FP(GlobForce.z));
					break;
				}
				case PORT:
				{
					PrintVar( 0, 10, "LegPos  %.4f ", FP(pGear->LegPos));
					PrintVar( 0, 11, "Force.X %.0f ", FP(GlobForce.x));
					PrintVar( 0, 12, "Force.Y %.0f ", FP(GlobForce.y));
					PrintVar( 0, 13, "Force.Z %.0f ", FP(GlobForce.z));
					break;
				}
				case STBD:
				{
					PrintVar(60, 10, "LegPos  %.4f ", FP(pGear->LegPos));
					PrintVar(60, 11, "Force.X %.0f ", FP(GlobForce.x));
					PrintVar(60, 12, "Force.Y %.0f ", FP(GlobForce.y));
					PrintVar(60, 13, "Force.Z %.0f ", FP(GlobForce.z));
					break;
				}
				case TAIL:
				{
					PrintVar(30, 15, "LegPos  %.4f ", FP(pGear->LegPos));
					PrintVar(30, 16, "Force.X %.0f ", FP(GlobForce.x));
					PrintVar(30, 17, "Force.Y %.0f ", FP(GlobForce.y));
					PrintVar(30, 18, "Force.Z %.0f ", FP(GlobForce.z));
					break;
				}
			}
			pGear = pGear->List.NextItem ();
		}
	}

	if (Acm && !mod->Controlled)
	{
		y++;
		PrintVar (x,y++, "ACM  %.8x   ", (ULong)ControlledAC->ai.manoeuvre);
		PrintVar (x,y++, "Phase %ld   ", ControlledAC->ai.ManStep);
	}	

	if( (AnglesForces) && (!mod->bACM) )
	{
		x = 35;
		y = 0;

		PrintVar(x+0 , y, "Alt: %.2f ", (FP)mod->Pos.y / 100);
		PrintVar(x+13, y, "Rho: %.3f ", (FP)mod->AmbDensity * 10000);
		PrintVar(x+25, y, "IAS: %.1f ", (FP)mod->Inst.I_IndicatedAirSpeed);

		PrintVar(x+33, y, "M: %.2f ", (FP)(mod->Mass * 0.01));
		y++;
		PrintVar(x+0, y++, "Ail: %.0f ", (FP)mod->Aileron);
		PrintVar(x+0, y++, "Ele: %.0f ", (FP)mod->Elevator);
		PrintVar(x+0, y++, "Rud: %.0f ", (FP)mod->Rudder);

		x = 50;
		y = 1;

		PrintVar(x+0, y++, "Pitch: %.2f ", (FP)(mod->fPitch * 57.3));
		PrintVar(x+0, y++, "Hdg:   %.2f ", (FP)(mod->fHdg * 57.3));
		PrintVar(x+0, y++, "Roll   %.2f ", (FP)(mod->fRoll * 57.3));

		x = 0;
		y = 0;

		PrintVar(0 , y, "V :x %.1f ", (FP)-mod->AirVel.x);
		PrintVar(12, y, "V :y %.1f ", (FP)-mod->AirVel.y);
		PrintVar(20, y, "V :z %.1f ", (FP)-mod->AirVel.z);

		y++;
 		PrintVar(0 , y, "A :x %.1f ", FP(100*mod->Acc.x));
 		PrintVar(12 , y,   "y %.1f ", FP(100*mod->Acc.y));
 		PrintVar(20 , y,   "z %.1f ", FP(100*mod->Acc.z));

		y++;
		PrintVar(0 , y, "RV:x %.2f ", FP(100*mod->RotVel.x));
 		PrintVar(12, y,    "y %.2f ", FP(100*mod->RotVel.y));
		PrintVar(20 ,y,    "z %.2f ", FP(100*mod->RotVel.z));

		y++;
		PrintVar(0 , y, "RA:x %.2f ", FP(10000*mod->RotAcc.x));
		PrintVar(12, y,    "y %.2f ", FP(10000*mod->RotAcc.y));
		PrintVar(20, y,    "z %.2f ", FP(10000*mod->RotAcc.z));

		y++;
		SWord yy = 0;

		PMAINPLANE pMainPlane = mod->MainPlaneList;
		while (pMainPlane != NULL)
		{
			y++;

			for(SWord wing = 0; wing < 2; wing++)
				for(SWord section = 0; section < 2; section++)
				{
					x = 15 + 35 * (1 - wing) + 15 * section * (1 - 2 * wing);
					yy = y;

					PrintVar(x , yy++, "W Aa: %.2f ", FP(180/FPIE * pMainPlane->aoa[wing][section]));
					PrintVar(x , yy++, "W Fx: %.0f ", FP(pMainPlane->eForce[wing][section].x));
					PrintVar(x , yy++, "W Fy: %.0f ", FP(pMainPlane->eForce[wing][section].y));
					PrintVar(x , yy++, "W Fz: %.0f ", FP(pMainPlane->eForce[wing][section].z));
					PrintVar(x , yy++, "W Mx: %.0f ", FP(pMainPlane->eMoment[wing][section].x));
					PrintVar(x , yy++, "W My: %.0f ", FP(pMainPlane->eMoment[wing][section].y));
					PrintVar(x , yy++, "W Mz: %.0f ", FP(pMainPlane->eMoment[wing][section].z));
				}
			pMainPlane = pMainPlane->List.NextItem ();
			if(yy>20)
				FP BreakPoint0 = 0.0;
		}

		PrintVar(60, 15, "Buffet %.1f ", FP(mod->TotalBuffet));

		PrintVar(50, 13, "DownWash S %.1f ", FP(mod->MainPlaneList->DownWashAng[0] * 57.3));
		PrintVar(50, 14, "DownWash P %.1f ", FP(mod->MainPlaneList->DownWashAng[1] * 57.3));
		

		PCYLINDER Cylinder = mod->CylinderList;
		while (Cylinder != NULL)
		{
			x = 39 + (40 * Cylinder->Pos.x) / 500 - 5;
			y++;

			PrintVar(x, y++, "C Fx: %.0f ", FP(Cylinder->Force.x));
			PrintVar(x, y++, "C Fy: %.0f ", FP(Cylinder->Force.y));
			PrintVar(x, y++, "C Fz: %.0f ", FP(Cylinder->Force.z));

			Cylinder = Cylinder->List.NextItem ();
		}
	
		y++;
		y++;

		PSURFACE Surface = mod->SurfaceList;
		while (Surface != NULL)
		{
			x = 39 + (40 * Surface->Pos.x) / 150 - 5;
			yy = y;

			PrintVar(x, yy++, "S Fx: %.0f ", FP(Surface->Force.x));
			PrintVar(x, yy++, "S Fy: %.0f ", FP(Surface->Force.y));
			PrintVar(x, yy++, "S Fz: %.0f ", FP(Surface->Force.z));
	
			Surface = Surface->List.NextItem ();
		}

		y = yy;

		PTHRUSTPOINT ThrustPoint = mod->ThrustList;
		while (ThrustPoint != NULL)
		{
			x = 39 + (40 * ThrustPoint->Pos.x) / 500 - 5;
			y = 23;

			PrintVar(x, y, "T Fz: %.0f ", FP(ThrustPoint->Force.z));
			PrintVar(x, y+1, "E Rpm: %.0f ", FP(ThrustPoint->pEngine->Speed * 954.9296586));

			ThrustPoint = ThrustPoint->List.NextItem ();
		}

		PGEAR Gear = mod->GearList;
		while(Gear != NULL)
		{
			switch(Gear->Ident)
			{
				case NOSE:
	 				PrintVar(10, 13, "G y: %.4f ", FP(Gear->LegPos));
	 				PrintVar(10, 14, "G F: %.0f ", FP(Gear->TyreForce.y));
					break;
				case PORT:
	 				PrintVar( 0, 15, "G y: %.4f ", FP(Gear->LegPos));
	 				PrintVar( 0, 16, "G F: %.0f ", FP(Gear->TyreForce.y));
					break;
				case STBD:
	 				PrintVar(20, 15, "G y: %.4f ", FP(Gear->LegPos));
	 				PrintVar(20, 16, "G F: %.0f ", FP(Gear->TyreForce.y));
					break;
				case TAIL:
	 				PrintVar(10, 17, "G y: %.4f ", FP(Gear->LegPos));
	 				PrintVar(10, 18, "G F: %.0f ", FP(Gear->TyreForce.y));
					break;
			}
			Gear = Gear->List.NextItem();
		}
	}
}

#endif

void PrintVar (ULong x, ULong y, char* text, ULong var)
{
#ifdef NO_MONO_DATA
	return;
#endif
	char strg [128];
	sprintf (strg, text, var);
	Mono_Text.PrintAt (x,y,(UByte*)strg);
}
void PrintVar (ULong x, ULong y, char* text, SLong var)
{
#ifdef NO_MONO_DATA
	return;
#endif
	char strg [128];
	sprintf (strg, text, var);
	Mono_Text.PrintAt (x,y,(UByte*)strg);
}
void PrintVar (ULong x, ULong y, char* text, FP var)
{
#ifdef NO_MONO_DATA
	return;
#endif
	char strg [128];
	sprintf (strg, text, var);
	Mono_Text.PrintAt (x,y,(UByte*)strg);
}
void PrintVar (ULong x, ULong y, char* text, SWord var)
{
#ifdef NO_MONO_DATA
	return;
#endif
	char strg [128];
	sprintf (strg, text, var);
	Mono_Text.PrintAt (x,y,(UByte*)strg);
}
void PrintVar (ULong x, ULong y, char* text, UWord var)
{
#ifdef NO_MONO_DATA
	return;
#endif
	char strg [128];
	sprintf (strg, text, var);
	Mono_Text.PrintAt (x,y,(UByte*)strg);
}
void PrintVar (ULong x, ULong y, char* text, UByte var)
{
#ifdef NO_MONO_DATA
	return;
#endif
	char strg [128];
	sprintf (strg, text, var);
	Mono_Text.PrintAt (x,y,(UByte*)strg);
}
void PrintVar (ULong x, ULong y, char* text, SByte var)
{
#ifdef NO_MONO_DATA
	return;
#endif
	char strg [128];
	sprintf (strg, text, var);
	Mono_Text.PrintAt (x,y,(UByte*)strg);
}
void PrintString (ULong x, ULong y, char* text)
{
#ifdef NO_MONO_DATA
	return;
#endif
	Mono_Text.PrintAt (x,y,(UByte*)text);
}

void PrintHLine (ULong x, ULong y, ULong size, char* c)
{
#ifdef NO_MONO_DATA
	return;
#endif
	for (ULong p=x;p<x+size;p++) Mono_Text.PrintAt (p,y,(UByte*)c);
}
void PrintVLine (ULong x, ULong y, ULong size, char* c)
{
#ifdef NO_MONO_DATA
	return;
#endif
	for (ULong p=y;p<y+size;p++) Mono_Text.PrintAt (x,p,(UByte*)c);
}

void	Model::CalcParachuteVel(SLong &vvx,
								SLong &vvy,
								SLong &vvz,
								SWord thehdg,
								SWord thepitch,
								SWord theroll,
								SLong vel,
								SLong pushvel,
								SLong Alt)
{
	Float	vx;
	Float	vy;
	Float	vz;

	if ((!Controlled && !bACM) || _Replay.Playback)
	{
		Ori.x.x = 1;
		Ori.x.y = 0;
		Ori.x.z = 0;
		Ori.y.x = 0;
		Ori.y.y = 1;
		Ori.y.z = 0;
		Ori.z.x = 0;
		Ori.z.y = 0;
		Ori.z.z = 1;

		SetOri (Ori, Rowan2Rads(thepitch), Rowan2Rads(thehdg), Rowan2Rads(theroll));

		Vel.x = Float(vel) * Ori.z.x;
		Vel.y = Float(vel) * Ori.z.y;
		Vel.z = Float(vel) * Ori.z.z;

		SLong wx, wy, wz;
		MissManCampSky().GetWind(Alt, wx, wy, wz);
		Vel.x += wx * 0.0001;
		Vel.y += wy * 0.0001;
		Vel.z += wz * 0.0001;
	}

	vx = Ori.y.x;
	vy = Ori.y.y;
	vz = Ori.y.z;

	vx *= Float(pushvel);
	vy *= Float(pushvel);
	vz *= Float(pushvel);

	vx += Vel.x;
	vy += Vel.y;
	vz += Vel.z;

	vvx = SLong(vx*10000);
	vvy = SLong(vy*10000);
	vvz = SLong(vz*10000);
}

void Model::TrashModelData(AirStrucPtr const ControlledAC)
{
	FrameCount = 1;
	FirstCycle = TRUE;

	Spinning = TRUE;

	NullVec(Pos);

	NullOri(Ori);
	NullOri(GunOri);
	NullOri(BakOri);
	NullVec(BakRotVel);
																
	NullVec(Vel);
	NullVec(GunVel);
	Speed = 0;
	NullVec(CheatAcc);

	Gust.ACTIVE = TRUE;	
	Gust.Time   = 10000;
	NullVec(Gust.Vec);

	replay_roll  = ANGLES_180Deg;
	replay_pitch = ANGLES_180Deg;
	replay_hdg   = ANGLES_180Deg;

	NullVec(RotVel);

	NullVec(AirVel);
	AirSpeed = 0;
	DynamicPressure = 0;

	NullVec(Acc);
	NullVec(wAcc);
	NullVec(RotAcc);

	NullVec(NettForce);
	NullVec(NettMoment);

	NullVec(StoresForce);
	NullVec(StoresMoment);

	DeltaCl = 100;
	DeltaCd = 100;
	DeltaCm = 100;
	DeltaAlpha = 100;

	GearTouched = TRUE;
	GearSkid = TRUE;
	RestartEngine = TRUE;
	GroundHeight = 65535;

	Mass = 0;
	NullVec(RotInertia);

	NullVec(InertiaMoment);

	fHdg   = 0;
	fPitch = 0;
	fRoll  = 0;

	Elevator = 32767;

	ModelThrottle  = 0;
	ModelPropSetting = 0;
	LeftWheelBrake  = 32767;
	RightWheelBrake = 32767;

	FControlLoss = 0;

	Gear = TRUE;

	AmbDensity = 0;
	AmbTemp    = 0;
	AmbPres    = 0;

	CrashTime = 0;

	Blood = 10;

	ControlledAC->fly.use_this_tank[0] = false;
	ControlledAC->fly.use_this_tank[1] = false;
	ControlledAC->fly.use_this_tank[2] = false;
	ControlledAC->fly.use_this_tank[3] = false;

	for(PMAINPLANE pMainPlane = MainPlaneList; pMainPlane; pMainPlane = pMainPlane->List.NextItem())
	{
		pMainPlane->aoa[0][0] = -1;
		pMainPlane->aoa[0][1] = -1;
		pMainPlane->aoa[1][0] = -1;
		pMainPlane->aoa[1][1] = -1;

		pMainPlane->fCd0Mach = -1;
		pMainPlane->fKMach   = -1;

		pMainPlane->DownWashAng[0] = -1;
		pMainPlane->DownWashAng[1] = -1;

		pMainPlane->BuffetAoaMin = 0;
		pMainPlane->BuffetAoaMax = 0;

		NullVec(pMainPlane->eForce[0][0]);
		NullVec(pMainPlane->eForce[0][1]);
		NullVec(pMainPlane->eForce[1][0]);
		NullVec(pMainPlane->eForce[1][1]);
		
		NullVec(pMainPlane->eMoment[0][0]);
		NullVec(pMainPlane->eMoment[0][1]);
		NullVec(pMainPlane->eMoment[1][0]);
		NullVec(pMainPlane->eMoment[1][1]);
	}

	for(PSURFACE pSurface = SurfaceList; pSurface; pSurface = pSurface->List.NextItem())
	{
		NullVec(pSurface->Force);
		NullVec(pSurface->Moment);
	}

	for(PTHRUSTPOINT pThrust = ThrustList; pThrust; pThrust = pThrust->List.NextItem())
	{
		NullVec(pThrust->Force);
		NullVec(pThrust->Moment);
	}

	for(PCYLINDER pCylinder = CylinderList; pCylinder; pCylinder = pCylinder->List.NextItem())
	{
		NullVec(pCylinder->Force);
	}
  
	for(PAERODEVICE pDevice = DeviceList; pDevice; pDevice = pDevice->List.NextItem())
	{
		pDevice->Val		  = 32767;
		pDevice->Attractor	  = 32767;
		pDevice->OldAttractor = 32767;
		pDevice->ReqVal		  = 32767;
		pDevice->Broken		  = TRUE;
	}

	for(PENGINE pEngine = EngineList; pEngine; pEngine = pEngine->List.NextItem())
	{
	   	pEngine->Speed     = -1;
		pEngine->SpeedRpm  = -1;
		pEngine->Power0    = -1;
		pEngine->Power100  = -1;
		pEngine->Power     = -1;
		pEngine->MaxThrust = -1;
		pEngine->Thrust    = -1;
		pEngine->Torque    = -1;
		NullVec(pEngine->moment);
		pEngine->PropInc = -1;
		pEngine->PropVel = -1;
		pEngine->SlipVel = -1;
 		pEngine->SlipRot = -100;
 		pEngine->FuelInPipes = -1;
	}
}

void Model::ArcadeBase (AirStrucPtr const ControlledAC)
{
	if(!(FrameCount & EVERY256cs))
	{
		MissManCampSky().Ambient (Pos.y, AmbDensity, AmbTemp, AmbPres);
		FP FuelUsageRate = CalcFuelRate(ControlledAC);
		SetFuelTank(ControlledAC, true);
		ControlledAC->FuelLeft(FuelUsageRate);
		UpdateMassInertias(ControlledAC);
		Persons2::PlayerGhostAC->weap.right=ControlledAC->weap.right;
		Persons2::PlayerGhostAC->weap.left=ControlledAC->weap.left;
		Persons2::PlayerGhostAC->weap.centre=ControlledAC->weap.centre;
	}

	FrameCount++;

	CalcAirVel (ControlledAC);
	if(Speed <= 0) Speed = 0.01;
	FP airspeed  = -AirVel.z;

	if(AirSpeed < ControlLossV0)
		FControlLoss = 1;
	else if(AirSpeed < ControlLossV1)
			FControlLoss = 1.0 - 0.8 * (AirSpeed - ControlLossV0) / (ControlLossV1 - ControlLossV0);
		else
			FControlLoss = 0.2;
	AircraftAnimData* adptr = (AircraftAnimData *)ControlledAC->Anim;

	int totalfuel =		ControlledAC->fly.fuel_content[0] + ControlledAC->fly.fuel_content[1]
					+	ControlledAC->fly.fuel_content[2] + ControlledAC->fly.fuel_content[3];
			
	FP Throttle = FP(ControlledAC->fly.thrustpercent) * 0.01;

	if(totalfuel <= 0)
		Throttle = 0;
	
	if((Type == AT_SPITFIRE) || (Type == AT_HURRICANE))
		if(Inst.I_NormalAcc < 0)
			Throttle = 0;

	PENGINE pEngine = EngineList;
	while(pEngine != NULL)
	{
		if(adptr->ENGINELEFT >= 254)
		{
			pEngine->Speed  = 0;
			pEngine->Power  = 0;
			pEngine->Thrust = 0;
			pEngine->SlipVel = AirSpeed;
		}
		else
		{
			FP NewVel = airspeed;
			if(NewVel < 100)
			{
				NewVel = (1.0 - airspeed / 100.0);
				NewVel = airspeed + 33.0 * NewVel * NewVel;
			}
			pEngine->Power =  pEngine->pPower100->GetValue(pEngine->Speed * 954.93 / pEngine->Rpm100);
			pEngine->Power *= pEngine->pPowerAlt->GetValue(Pos.y * 0.01);
			pEngine->Power *= pEngine->p0;

			pEngine->Thrust = Throttle * pEngine->Power / NewVel + (1 - Throttle) * -0.2 * airspeed * airspeed;
			pEngine->Thrust *= 0.91;

			FP speed1 = 1.15 * pEngine->Rpm100;
			if(pEngine->pThrustPoint->Pos.x <= 0)
			{
				speed1 *= 1.0 - adptr->ENGINELEFT / 255.0;
				speed1 *= 1.0 - adptr->FRONT / 255.0;
			}
			else
				speed1 *= 1.0 - adptr->ENGINERIGHT / 255.0;
			FP factor = FP(ControlledAC->vel_) / FP(ControlledAC->CalcMaxVelSL());
			FP speed0 = speed1 * factor / 2;
			pEngine->PropSetting = factor;
			pEngine->PropInc = factor * pEngine->PropMaxPitch + (1 - factor) * pEngine->PropMinPitch;
			if(totalfuel > 0)
				MODMAXMIN(speed0, pEngine->Rpm0, speed1);

			FP speed = speed0 * (1 - Throttle) + (speed1) * Throttle;
			if(speed < 0.1 * speed1)
				speed = 0;
			speed *= 0.001047197;

			pEngine->Speed += (speed - pEngine->Speed) * MODEL_DT / 50; 
			pEngine->SlipVel = AirSpeed;
			if(Throttle)
				pEngine->FuelInPipes = 1;
			else
				pEngine->FuelInPipes = 0;
		}
		pEngine = pEngine->List.NextItem();
	}

	FP Thrust = 0;
	PTHRUSTPOINT pThrust = ThrustList;
	while (pThrust != NULL)
	{
		pThrust->Process ();
		Thrust += pThrust->Force.z;
		pThrust = pThrust->List.NextItem ();
	}
	if((Save_Data.flightdifficulty [FD_POWERBOOST]))
		Thrust *= PowerBoost;


	FP CLmax, CLmin, dCL, Area, AreaFrac;
	FP Alpha, CL, CD, Lift, Drag;
	FP PitchRate, RollRate, YawRate;
	const Angles MaxAoa = ANGLES_15Deg;

	ProcessDevices ();

	PMAINPLANE pMainPlane = MainPlaneList;
	{
		Area  = (pMainPlane->wArea[0] + pMainPlane->wArea[1]) * 2;
		AreaFrac = 2 * pMainPlane->wArea[0] / Area;
		dCL	  = DeltaCl * AreaFrac;
		CLmax = pMainPlane->pClCurve->GetValue( Rowan2Rads(MaxAoa)) + dCL;
		CLmin = pMainPlane->pClCurve->GetValue(-Rowan2Rads(MaxAoa)) + dCL;
	}

	Area *= (1.0 - (FP(adptr->RIGHTWINGIN) + FP(adptr->RIGHTWINGOUT) + FP(adptr->LEFTWINGIN) + FP(adptr->LEFTWINGOUT)) * (1.0 / (4.0 * 255.0)));

	FP qS = 0.5 * AmbDensity * airspeed * airspeed * Area;
	
	GearTouched = FALSE;
	FP GroundAlt;
	int geary = 0;
	bool lwheeldown = false;
	bool rwheeldown = false;
	if(ControlledAC->World.Y < HIGHESTGROUND)
	{
		UByte Texture;
		GroundAlt = _Collide.GroundAltitude(ControlledAC->World, &Texture);
		if(ControlledAC->World.Y < GroundAlt + MAXAIRCRAFTSIZE)
		{
			if(!IsWater(Texture))
			{
				FCRD wpos0, wpos1;
				TnsPnt(GearList->pos0, wpos0, Ori);
				TnsPnt(GearList->List.NextItem()->pos0, wpos1, Ori);
				geary = -wpos0.y;
				if(wpos1.y < wpos0.y)
					geary = -wpos1.y;

				if(Pos.y < GroundAlt + geary + 5)
				{
					for(PAERODEVICE pDevice = DeviceList; pDevice; pDevice = pDevice->List.NextItem())
						if( (pDevice->Type == AeroDevice::DT_GEAR) && (pDevice->Val == 16384) )
						{
							GearTouched = TRUE;
							if(pDevice->UpKey != NULLKEY)
								lwheeldown = true;
							else
								rwheeldown = true;
						}

					if(Type == AT_JU87B)
						GearTouched = TRUE;
					if((GearTouched) && (Save_Data.gamedifficulty[GD_GROUNDCOLLISIONS]) && (IsRaised(Texture)))
					{
						Manual_Pilot.DeathSequenceOverrideDiary(ControlledAC, AUTO_CRASHTUMBLE);
						Trans_Obj.View_Object->SetToDeathView(DEATH_SKID);
					}
				}
			}
			Ground(ControlledAC);
		}
	}

	if(GearTouched)
	{
		Pos.y = GroundAlt + geary;

		Vel.y = 0;
		Alpha = Ori.z.y * 10430.4;
		pMainPlane->aoa[0][0] = Rowan2Rads(Alpha);
		pMainPlane->aoa[1][0] = pMainPlane->aoa[0][0];
		CL = CLmin + (Alpha + MaxAoa) / (2 * MaxAoa) * (CLmax - CLmin);
		CD = pMainPlane->Cdo + pMainPlane->k * CL * CL + DeltaCd * AreaFrac;
		Lift = CL * qS;
		Drag = CD * qS;

		if(Lift > Mass * GRAVITY)
		{
			Alpha -= 91.0;
			Pos.y += 5;
		}
		
		PitchRate = 0.002;
		RollRate  = 0;
		if(-ControlledAC->roll > ANGLES_1Deg)	RollRate += 0.001;
		if( ControlledAC->roll > ANGLES_1Deg)	RollRate -= 0.001;

		PitchRate -= airspeed * FP(Elevator) * 0.000000005;
		if(PitchRate > 0)
		{
			if(ControlledAC->pitch > ControlledAC->classtype->deckangle)
				PitchRate -= 0.002;
			FP maxpitchrate = SWord(ANGLES(ControlledAC->classtype->deckangle)) - SWord(ControlledAC->pitch);
			maxpitchrate *= (1.0 / (182.04 * 57.3 * MODEL_DT));
			if(PitchRate > maxpitchrate)
				PitchRate = maxpitchrate;
		}
		YawRate = Speed * FP(Rudder) * 0.000000005;
	}
	else
	{
		FP CL_1g = 0;
		if(qS > 0)	CL_1g = Mass * GRAVITY / qS;
		MODMAXMIN(CL_1g, CLmin, CLmax);

		if(Elevator <= 0)	CL = CL_1g - FP(Elevator) / 32767.0 * (CLmax - CL_1g);
		else				CL = CL_1g + FP(Elevator) / 32767.0 * (CLmin - CL_1g);

		FP desalpha = (-1.0 + 2.0 * (CL - CLmin) / (CLmax - CLmin)) * FP(MaxAoa);
		FP maxdelta = 200.0;
		FP oldalpha = Rads2Rowan(pMainPlane->aoa[0][0]);
		if((desalpha >= oldalpha - maxdelta) && (desalpha <= oldalpha + maxdelta))
			Alpha = desalpha;
		else 
			if(desalpha < oldalpha - maxdelta)
				Alpha = oldalpha - maxdelta;
			else
				Alpha = oldalpha + maxdelta;
		CL = CLmin + (CLmax - CLmin) * (Alpha + MaxAoa) / (2 * MaxAoa);

		CD = pMainPlane->Cdo + pMainPlane->k * CL * CL + DeltaCd * AreaFrac;
		Lift = CL * qS;
		Drag = CD * qS;
		
		Float SinR, CosR;
		Math_Lib.high_sin_cos(ControlledAC->roll, SinR, CosR);

		Float SinP, CosP;
		Math_Lib.high_sin_cos(ControlledAC->pitch, SinP, CosP);

		PitchRate = (Lift - Mass * GRAVITY * Ori.y.y) / (Mass * Speed);
		YawRate   = GRAVITY * SinR * CosP / Speed;
		FP RollReq = FP(Aileron) * (1.0 - (FP(adptr->RIGHTWINGOUT) + FP(adptr->LEFTWINGOUT)) / 512.0);
		RollReq += (2.0 * FP(adptr->RIGHTWINGOUT) + FP(adptr->RIGHTWINGIN) - 2.0 * FP(adptr->LEFTWINGOUT) - FP(adptr->LEFTWINGIN)) * 32.0;
		MODLIMIT(RollReq, 32767.0);

		RollRate =  RollReq * Rowan2Rads(FP(ControlledAC->classtype->maxrollrate)) * (1.0 / 32768.0 / 100.0);
		YawRate  += FP(Rudder)  * 0.25 * (1.0 / 32768.0 / 100.0);
		FP alpharad = Rowan2Rads(Alpha);
		if(alpharad > FPIE)
			alpharad -= F2PIE;
		PitchRate += (alpharad - pMainPlane->aoa[0][0]) / MODEL_DT;
		pMainPlane->aoa[0][0] = alpharad;
		pMainPlane->aoa[1][0] = alpharad;
		if(alpharad < pMainPlane->buffetAoa0) 
			alpharad = pMainPlane->buffetAoa0;
		TotalBuffet = 4.0 * (alpharad - pMainPlane->buffetAoa0) / (pMainPlane->buffetAoa1 - pMainPlane->buffetAoa0);
	}

	Float SinA, CosA;
	Math_Lib.high_sin_cos(Angles(SWord(Alpha)), SinA, CosA);

	
	FP acc = (Thrust * CosA - Drag) / Mass - GRAVITY * Vel.y / Speed;
	if(GearTouched)
	{
		acc -= 0.002;
		if(Key_Tests.KeyHeld3d(LEFTWHEELBRAKE))
			if((Type == AT_JU87B) || (lwheeldown))
			{
				acc -= 0.02;
				YawRate -= Speed * 0.00025;
			}
		if(Key_Tests.KeyHeld3d(RIGHTWHEELBRAKE))
			if((Type == AT_JU87B) || (rwheeldown))
			{
				acc -= 0.02;
				YawRate += Speed * 0.00025;
			}
	}
	Speed += acc * MODEL_DT;
	if(Speed < 0)
		Speed = 0;

	FCRD LocalVel;
	LocalVel.x = 0;
	LocalVel.y = -Speed * SinA;
	LocalVel.z =  Speed * CosA;

	
	TnsPnt(LocalVel, Vel, Ori);
	
	SLong wx = 0;
	SLong wy = 0;
	SLong wz = 0;
	if(!GearTouched)
		MissManCampSky().GetWind(ControlledAC->World.Y, wx, wy, wz);

	Pos.x += (Vel.x + wx * 0.0001) * MODEL_DT;
	Pos.y += (Vel.y + wy * 0.0001) * MODEL_DT;
	Pos.z += (Vel.z + wz * 0.0001) * MODEL_DT;

	RotVel.x = PitchRate;
	RotVel.y = -YawRate;
	RotVel.z = RollRate;
	
	RotVelInt();

	NettForce.x = (-RotVel.y * Speed + GRAVITY * Ori.x.y) * Mass;
	if(GearTouched)
		NettForce.y = Mass * GRAVITY * CosA;
	else
		NettForce.y = Lift;
	NettForce.z	= Thrust - Drag;
		
	CalcAcc();

#ifdef ARCADE_MODEL_DATA

	PrintVar(0, 3, "Elevator %.0f     ", FP(Elevator));
	PrintVar(0, 4, "Aileron  %.0f     ", FP(Aileron));
	PrintVar(0, 5, "Rudder   %.0f     ", FP(Rudder));
	PrintVar(0, 7, "Mass     %.0f     ", FP(Mass * 0.01));
	PrintVar(0, 8, "Vel      %.2f     ", FP(Speed));
	PrintVar(0, 11, "PitchRate    %.4f ", FP(PitchRate    * 100.0 * 57.3));
	PrintVar(0, 15, "RollRate %.4f ", FP(RollRate * 100.0 * 57.3));
	PrintVar(0, 16, "YawRate  %.4f ", FP(YawRate  * 100.0 * 57.3));
	PrintVar(0, 20, "CLmin  %.4f ", FP(CLmin));
	PrintVar(0, 21, "CL     %.4f ", FP(CL));
	PrintVar(0, 22, "CLmax  %.4f ", FP(CLmax));
	PrintVar(0, 24, "Alpha  %.4f ", FP(Alpha / 182.04));
	PrintVar(30, 5, "Thrust  %.0f ", FP(Thrust));
	PrintVar(30, 6, "Drag    %.0f ", FP(Drag));
	PrintVar(30, 7, "Acc     %.4f ", FP(Acc * 100.0));
#endif
	
	Instruments (ControlledAC);
	MovePilotEye();

	if(EngineList)
	{
		static	EngineInfo	left_engine;
		static	EngineInfo	right_engine;
		float	cockdam = adptr->CANOPY*adptr->CANOPY;
		float	cockopen = adptr->accanopy*adptr->accanopy;
		SLong	cocknobble;

		fastMath.FloatToInt(&cocknobble,fastMath.FastSqrt(cockdam+cockopen));
		if (cocknobble > 255)	cocknobble=255;

		if (EngineList->Type == ET_PISTON)
		{
			FP power = 238.0 * EngineList->Power / EngineList->p0;
			MODMAXMIN(power, 0, 255);
			left_engine.power = power;
		}

		left_engine.rpm_starter = 0;
		left_engine.rattle = 0;
		left_engine.cockpitnobble = cocknobble;
		left_engine.rpm_engine = Inst.I_EngineRpm0;
		left_engine.velocity = ControlledAC->vel_;

		_Miles.PlayEngine(ControlledAC,left_engine,left_engine);
	}

	_Miles.PlayWindyMiller(ControlledAC);

	if (_Analogue.FFdevice)
		CalcStickForceFeedback();

	if(ControlledAC->movecode == AUTO_TRAININGTAKEOFF) 
		TrainingTakeoff(ControlledAC);
	else if(ControlledAC->movecode == AUTO_TRAININGLANDING)
		TrainingLanding(ControlledAC);
		
	static SByte landed;
	if(FirstCycle)
		landed = -1;
	if((landed != 1) && (Pos.y > ControlledAC->ai.homebase->World.Y + FT_500))
		landed = 0;

	FirstCycle = FALSE;
	UpdateAirStruc (ControlledAC);

	CommsChecks(ControlledAC);

	if((landed == 0) && (Speed < 10) && (GearTouched))
	{
		if(ControlledAC->Distance3DSquared(&ControlledAC->ai.homebase->World) < FP(100000) * FP(100000))
			Squad_Diary.UpdatePlayerLog(EFS_LandedOK);
		else if(OnAnAirfield(ControlledAC))
			Squad_Diary.UpdatePlayerLog(EFS_LandedOtherAF);
		else
			Squad_Diary.UpdatePlayerLog(EFS_LandedField);

		landed = 1;
		Art_Int.exittimer = 1000;
	}
}

void	Model::DamageGear(Coords3D&	hitpos)
{
	if (Math_Lib.rnd() < 4096)
	{
		for(PAERODEVICE pDevice = DeviceList; pDevice; pDevice = pDevice->List.NextItem())
			if(pDevice->Type == AeroDevice::DT_GEAR)
			{
				pDevice->Attractor = Math_Lib.rnd(0x4000);
				pDevice->OldAttractor = pDevice->Attractor;
			}
	}
}

void Model::TrainingTakeoff(AirStrucPtr ControlledAC)
{
	static bool finished;
	static bool stalled;
	static bool wingdrop;
	static bool liftedoff;
	static bool bounced;
	static SLong takeofftime;

	const SWord wingdropang = ANGLES_10Deg;
	const FP    badbuffet   = 1.0;
	const ULong goodtakeofftime = 40 * SECS100;
	const ULong oktakeofftime   = 50 * SECS100;
	const ULong badtakeofftime  = 60 * SECS100;

	if(FirstCycle)
	{
		AirStrucPtr callee = ControlledAC->FindFormpos0();
		_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_TO_TRAINING, MSG_CLEAR_RPT, VOICE_TOWER, NULL, callee));

		if(!ControlledAC->formpos)
		{
			ScriptTables windrep = SCRIPT_NOWIND;
			if(Save_Data.flightdifficulty [FD_WINDEFFECTS])
				if(Save_Data.flightdifficulty [FD_WINDGUSTS])
					windrep = SCRIPT_CALLEE_SURFACEWIND_BEARINGNO_SPEED_GUSTS;
				else
					windrep = SCRIPT_CALLEE_SURFACEWIND_BEARINGNO_SPEED;
						
			_Radio.TriggerMsg(MESSAGE_STRUC(windrep, MSG_WIND_LOW_REPORT, VOICE_TOWER, NULL, callee));
		}
		finished	= false;
		stalled		= false;
		wingdrop	= false;
		liftedoff	= false;
		bounced		= false;
		takeofftime = 0;
	}

	if(finished)
		return;

	SWord absroll = AbsAngle(SWord(ControlledAC->roll));
	if(absroll > wingdropang)
		wingdrop = true;

	if((liftedoff) && (TotalBuffet > badbuffet))
		stalled = true;

	bool offground = true;
	if(this->GearTouched)
		offground = false;

	if(offground)
		liftedoff = true;
	else
		if(liftedoff)
			bounced = true;

	takeofftime += MODEL_DT;

	if(ControlledAC->World.Y - ControlledAC->ai.homebase->World.Y > FT_50)
	{
		int	theScript = SCRIPT_NULL;

		if((!stalled) && (!wingdrop) && (!bounced))
		{
			if(takeofftime < goodtakeofftime) 
				theScript = SCRIPT_WELLDONE_TO;
			else if(takeofftime < oktakeofftime) 
				theScript = SCRIPT_NICE_TO;
			else if(takeofftime < badtakeofftime) 
				theScript = SCRIPT_TOOSLOW;
			else
				theScript = SCRIPT_MINCEMEAT;
		}
		else
		{
			if(takeofftime < goodtakeofftime) 
				theScript = SCRIPT_QUICKUNTIDY;
			else if(takeofftime < badtakeofftime) 
			{
				if(takeofftime < oktakeofftime) 
					theScript = SCRIPT_SLOWUNTIDY;
				else
					theScript = SCRIPT_TOOSLOW;
				if(wingdrop)
					theScript = SCRIPT_WATCHWING;
				else
					theScript = SCRIPT_TREATGENTLEY;
			}
			else
				theScript = SCRIPT_MINCEMEAT;
		}

		_Radio.TriggerMsg(MESSAGE_STRUC(theScript, MSG_STATUS, VOICE_TOWER, NULL, ControlledAC));
		Squad_Diary.AddTrainingReport(theScript);

		finished = true;
		Art_Int.exittimer = 1000;
	}
}

void Model::TrainingLanding(AirStrucPtr ControlledAC)
{
	static bool finished;
	static bool startdamaged;
	static bool startbadlydamaged;
	static bool enddamaged;
	static bool toucheddown;
	static bool bounced;

	if(FirstCycle)
	{
		AirStrucPtr callee = ControlledAC->FindFormpos0();
		_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_CALLEE_CLEARTOLAND, MSG_CLEAR_RPT, VOICE_TOWER, callee, callee));
		ScriptTables windrep = SCRIPT_NOWIND;
		if(Save_Data.flightdifficulty [FD_WINDEFFECTS])
			if(Save_Data.flightdifficulty [FD_WINDGUSTS])
				windrep = SCRIPT_CALLEE_SURFACEWIND_BEARINGNO_SPEED_GUSTS;
			else
				windrep = SCRIPT_CALLEE_SURFACEWIND_BEARINGNO_SPEED;
					
		_Radio.TriggerMsg(MESSAGE_STRUC(windrep, MSG_WIND_LOW_REPORT, VOICE_TOWER, NULL, callee));
		finished	= false;
		enddamaged	= false;
		toucheddown = false;
		bounced		= false;

		AircraftAnimData* adptr = (AircraftAnimData*)ControlledAC->Anim;
		SLong damage = adptr->ENGINELEFT + adptr->LEFTWINGIN + adptr->RIGHTWINGIN;

		if(damage > BS_DAMLV1)	startdamaged = true;
		else				  	startdamaged = false;

		if(damage > BS_DEAD)	startbadlydamaged = true;
		else					startbadlydamaged = false;
	}

	if(finished)
		return;

	bool offground = true;
	if(GearTouched)
	{
		offground = false;
		for(PGEAR pGear = GearList; pGear; pGear = pGear->List.NextItem())
			if(pGear->LegPos == 1)
				enddamaged = true;
	}

	if(offground)
	{
		if((toucheddown) && (ControlledAC->World.Y > GroundHeight + (3 * ControlledAC->classtype->deckshunt) / 2))
			bounced = true;
	}
	else
		toucheddown = true;


	if((toucheddown) && (Speed < ControlledAC->classtype->landingspeed / 20000))
	{
		for(PAERODEVICE pDevice = DeviceList; pDevice; pDevice = pDevice->List.NextItem())
			if(pDevice->Broken)
				enddamaged = true;

		int	theScript = SCRIPT_NULL;

		if(!enddamaged)
		{
			if((!bounced) && (ControlledAC->Distance3DSquared(&ControlledAC->ai.homebase->World) < FP(100000) * FP(100000)))
				theScript = SCRIPT_GOODLANDING;
			else
				theScript = SCRIPT_BADLANDING;

			if(startbadlydamaged)
				theScript = SCRIPT_LANDEDBADLYDAMAGEDAC;
			else if(startdamaged)
				theScript = SCRIPT_LANDEDDAMAGEDAC;
		}
		else
			theScript = SCRIPT_DAMAGEONLANDING;

		_Radio.TriggerMsg(MESSAGE_STRUC(theScript, MSG_STATUS, VOICE_TOWER, NULL, ControlledAC));
		Squad_Diary.AddTrainingReport(theScript);

		finished = true;
		Art_Int.exittimer = 1000;
	}
}

void Model::CommsChecks(AirStrucPtr ControlledAC)
{
	if((!_DPlay.Implemented) || (_DPlay.GameType >= DPlay::COMMSQUICKMISSION))
		return;

	if((GearTouched) && (Speed < 1.0))
	{
		ControlledAC->ai.desiredalt += MODEL_DT;
		if(!(ControlledAC->ai.desiredalt & 0x64))
			_Miles.PlaySample(FIL_SFX_GUN_RELOADING4);
		if(ControlledAC->ai.desiredalt >= 1000)
		{
			_Miles.PlaySample(FIL_SFX_CANOPY_BLOW);
			Manual_Pilot.controlmode = ManualPilot::PILOTDEAD;
			ControlledAC->movecode = AUTO_NOPPILOT;
			ControlledAC->ai.desiredalt = 0;
		}
	}
	else
		ControlledAC->ai.desiredalt = 0;
}

bool Model::OnAnAirfield(AirStrucPtr ControlledAC)
{
	int	start = RAF_FighterAFBAND, stop = CLRadarBAND;
	if(ControlledAC->nationality == NAT_BLUE)
		start = LUF_FighterLF2BAND, stop = LUF_BomberBANDEND;

	for(int i = start; i < stop; i++)
	{
		ItemPtr thisaf = Persons2::ConvertPtrUID(UniqueID(i));
		if((thisaf) && (ControlledAC->Distance3DSquared(&thisaf->World) < FP(100000) * FP(100000)))
			return(true);
	}

	return(false);
}

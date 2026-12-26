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

#define F_GRAFIX
#define F_BATTLE
#include	<stdio.h>
#include "DOSDEFS.H"
#include "WORLDINC.H"
#include "MODVEC.H"
#include "MODEL.H"
#include "RANGES.H"
#include "MYANGLES.H"
#include "PLANETYP.H"
#include "COLLIDED.H"
#include "MYTIME.H"
#include "MYERROR.H"
#include "MONOTXT.H"
#include "FILES.G"
#include "MILES.H"
#include "REPLAY.H"
#include "PERSONS2.H"
#include "FLYMODEL.H"
#include "3DCOM.H"

#define MODLIMIT(val,lim) 	if (val>lim) val=lim; \
							elseif (val<-lim) val=-lim

void Model::ResetDeltaPos (AirStrucPtr const ControlledAC,SLong x, SLong y, SLong z)
{

	Pos.x += x;
	Pos.y += y;
	Pos.z += z;

	SetAirStrucPosition (ControlledAC);

}

void Model::ResetPosition (AirStrucPtr const ControlledAC,SLong x, SLong y, SLong z)
{

	Pos.x = x;
	Pos.y = y;
	Pos.z = z;

	SetAirStrucPosition (ControlledAC);

}

void Model::ResetVelocity (AirStrucPtr const ControlledAC,SLong x, SLong y, SLong z, Bool Align)
{

	Vel.x = x;
	Vel.y = y;
	Vel.z = z;

	SetAirStrucVelocity (ControlledAC);

	if (Align)
	{
		Ori.z.x = Vel.x;
		Ori.z.y = Vel.y;
		Ori.z.z = Vel.z;

		NrmVec (Ori.z, Ori.z);

		Ori.y.x = 0;
		Ori.y.y = 1;
		Ori.y.z = 0;

		CPrdX (Ori);
		CPrdY (Ori);

		SetAirStrucOrientation (ControlledAC);
	}
}

void Model::ResetAngles (AirStrucPtr const ControlledAC,UWord hdg, UWord pitch, UWord roll)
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

	SetOri (Ori, Rowan2Rads(pitch), Rowan2Rads(hdg), Rowan2Rads(roll));

	SetAirStrucOrientation (ControlledAC);

}

void Model::UpdateAirStruc (AirStrucPtr const ControlledAC)
{

	SetAirStrucVelocity (ControlledAC);
	SetAirStrucOrientation (ControlledAC);
	SetAirStrucPosition (ControlledAC);
}

void Model::SetAirStrucPosition (AirStrucPtr const ControlledAC)
{

	FCRD CoGOffset;
	TnsPnt(ShapeCoG, CoGOffset, Ori);

	COORDS3D OldWorld = ControlledAC->World;
	
	ControlledAC->World.X = (SLong)(Pos.x + 0.5 - CoGOffset.x);
	ControlledAC->World.Y = (SLong)(Pos.y + 0.5 - CoGOffset.y);
	ControlledAC->World.Z = (SLong)(Pos.z + 0.5 - CoGOffset.z);

	ControlledAC->uniqueID.changed = TRUE;

}

void Model::SetAirStrucOrientation (AirStrucPtr const ControlledAC)
{

	if ((Ori.z.x == 0) && (Ori.z.z == 0))
		fHdg = CalcAngle (Ori.y.z, Ori.y.x);
	else
		fHdg = CalcAngle (Ori.z.z, Ori.z.x);

	fPitch = CalcAngle (VecLen2D (Ori.z.x, Ori.z.z), Ori.z.y);

	FCRD vecx;
	FCRD vecz;
	FP sin, cos;

	sin = Ori.z.x;
	cos = Ori.z.z;
	NrmVec2D (sin, cos);
	RotVecYSC (Ori.x, vecx, -sin, cos);
	RotVecYSC (Ori.z, vecz, -sin, cos);

	RotVecXSC (vecx, vecx, vecz.y, vecz.z);

	fRoll = CalcAngle (vecx.x, -vecx.y);

	if(ControlledAC == Persons2::PlayerSeenAC)
	{
		Three_Dee.viewer_oldhdg   = ControlledAC->hdg;
		Three_Dee.viewer_oldpitch = ControlledAC->pitch;
		Three_Dee.viewer_oldroll  = ControlledAC->roll;
	}

	ControlledAC->hdg	= (Angles)(Rads2Rowan(fHdg));
	ControlledAC->pitch	= (Angles)(Rads2Rowan(fPitch));
	ControlledAC->roll	= (Angles)(Rads2Rowan(fRoll));

	FP	velpitch = CalcAngle (VecLen2D(Vel.x, Vel.z), Vel.y);
	velpitch = AngleSign (velpitch);
	ControlledAC->fly.cpitch = (Angles)(Rads2Rowan(velpitch));

}

void Model::SetAirStrucVelocity (AirStrucPtr const ControlledAC)
{
	SLong wx, wy, wz;	
	MissManCampSky().GetWind(Pos.y, wx, wy, wz);

	ControlledAC->vel_x = (SLong)(10000 * Vel.x - wx);
	ControlledAC->vel_y = (SLong)(10000 * Vel.y - wy);
	ControlledAC->vel_z = (SLong)(10000 * Vel.z - wz);

	FCRD temp;
	temp.x = ControlledAC->vel_x;
	temp.y = ControlledAC->vel_y;
	temp.z = ControlledAC->vel_z;
	ControlledAC->vel_ = SLong(VecLen(temp));
}

void Model::UpdateModel (AirStrucPtr const ControlledAC)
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
	if (ControlledAC->pitch==ANGLES_90Deg)
		ControlledAC->pitch=ANGLES_90BareDeg;
	else
	if (ControlledAC->pitch==ANGLES_270Deg)
		ControlledAC->pitch=ANGLES_270BareDeg;
	RotOriYVec (Ori, -Rowan2Rads(ControlledAC->hdg));
	RotOriXVec (Ori, Rowan2Rads(ControlledAC->pitch));
	RotOriZVec (Ori, Rowan2Rads(ControlledAC->roll));

	CPrdX (Ori);
	CPrdY (Ori);

	NrmVec (Ori.x, Ori.x);
	NrmVec (Ori.y, Ori.y);
	NrmVec (Ori.z, Ori.z);

	Vel.x = Ori.z.x * FP(ControlledAC->vel_) * 0.0001;
	Vel.y = Ori.z.y * FP(ControlledAC->vel_) * 0.0001;
	Vel.z = Ori.z.z * FP(ControlledAC->vel_) * 0.0001;

	if(ControlledAC->vel_ != 0)
	{
		SLong wx, wy, wz;

		MissManCampSky().GetWind(ControlledAC->World.Y, wx, wy, wz);
		Vel.x += wx * 0.0001;
		Vel.y += wy * 0.0001;
		Vel.z += wz * 0.0001;
	}

	NullVec (RotVel);

	Coords3D w,c1,c2;
	FCRD CoGOffset;

	SHAPE.GetContactPoint(ControlledAC, CT_GRAVITY, w, c1, c2);
	ShapeCoG.x = c1.X;
	ShapeCoG.y = c1.Y;
	ShapeCoG.z = c1.Z;

	TnsPnt(ShapeCoG, CoGOffset, Ori);

	Pos.x = ControlledAC->World.X + CoGOffset.x;
	Pos.y = ControlledAC->World.Y + CoGOffset.y;
	Pos.z = ControlledAC->World.Z + CoGOffset.z;
}

ModelAnim::ModelAnim (AirStrucPtr const ControlledAC,MODELANIMTYPE type, PGEAR gear, void* pbyte, ULong min, ULong max)
{

	Type = type;

	pModel = gear->pModel;

	pGear = gear;

	pOffset = ControlledAC->Anim.Offset(pbyte);
	pAnim = NULL;

	Min = min;
	Max = max;

	List.Attach (&gear->pModel->AnimList, this);

}

ModelAnim::ModelAnim (	AirStrucPtr		ControlledAC,
						MODELANIMTYPE	type,
						PMODEL			pmodel,
						void*			psrce,
						void*			pbyte,
						SLong			minval,
						SLong			maxval,
						SLong			scale,
						Bool			AnimAC)
{

	Type = type;

	pModel = pmodel;

	pGear = NULL;

	pOffset = ControlledAC->Anim.Offset(pbyte);
	if (AnimAC)
	{
		pSrcOffset = (UByteP)psrce - (UByteP)ControlledAC;
		pSrce = NULL;
	}
	else
	{
		pSrcOffset = -1;
		pSrce = psrce;
	}

	pAnim = NULL;

	Min = minval;
	Max = maxval;

	Scale = Max - Min;

	List.Attach (&pModel->AnimList, this);

}

ModelAnim::~ModelAnim ()
{
	List.Detach (this);
}

void ModelAnim::ProcAnimSuspension ()
{
  	if (!pGear->Touched)
  	{
  		*(UByte*)pAnim = Min;
  		return;
  	}
  
	FP fVal = pGear->LegPos * 255;
  	SLong val = (int)fVal;
  	MODMAXMIN(val, Min, Max);
  
  	*(UByte*)pAnim = (UByte)val;
}

void ModelAnim::ProcAnimSurface ()
{
	SLong num = (SLong)*(SWord*)pSrce;
	num = (255 * num) / Scale;

	*(UByte*)pAnim = num;
}

void ModelAnim::ProcAnimGenericFP ()
{
	SLong val = (*(SWordP)pSrce);

	if(Scale > 0)
		*(UWord*)pAnim = (255 * val) / Scale;
	else
		*(UWord*)pAnim = 255 + (255 * val) / Scale;

}

void Model::Animations (AirStrucPtr const ControlledAC, bool forced)
{
	if (this)
		if(		(	(ControlledAC == Persons2::PlayerSeenAC)
				&&	(ControlledAC->classtype->aerobaticfactor != AEROBATIC_LOW)
				&&	(!ControlledAC->Status.deadtime)	)
			||	(	(ControlledAC->movecode == AUTO_COMBAT)
				&&	(!ControlledAC->ai.simpleacm)	)
			||	(ControlledAC->movecode == AUTO_FOLLOWTHELEADER)
			||	(forced)	)
		{
			PMODELANIM pModelAnim = AnimList;

			while (pModelAnim != NULL)
			{
				pModelAnim->pAnim = (void*)&ControlledAC->Anim[(int)pModelAnim->pOffset];
				switch (pModelAnim->Type)
				{
					case MA_SURFACE:
						pModelAnim->pSrce = (void*)(pModelAnim->pSrcOffset + (uintptr_t)ControlledAC);

					case MA_AEROSURFACE:
						pModelAnim->ProcAnimSurface ();
						break;

					case MA_SUSPENSION:
						pModelAnim->ProcAnimSuspension ();
						break;

					case MA_GENERICFP:
						if(pModelAnim->pSrcOffset >= 0)
							pModelAnim->pSrce = (void*)(pModelAnim->pSrcOffset + (uintptr_t)ControlledAC);
						pModelAnim->ProcAnimGenericFP ();
						break;
				}
				pModelAnim = pModelAnim->List.NextItem ();
			}


		}

}

void	Model::SetGearAnimPos(AirStrucPtr const ControlledAC,SWord	val,Bool	killnow)
{
	SWord desval = 0;

	if(val == ANIM_GEAR_UP)
		desval = 255;

	if(ControlledAC->fly.numinsag)
	{
	}
	else
	{	
		AircraftAnimData* adptr = (AircraftAnimData*)ControlledAC->Anim;

		adptr->acleglowerb = desval;
		adptr->acleglowerf = desval;
		adptr->acleglowerl = desval;
		adptr->acleglowerr = desval;
	}

#pragma warnmsg("***** SetGearAnimPos	DEADED *****")

}

void INSTRUMENTS::SetInstruments (AirStrucPtr const ControlledAC,PMODEL pModel)
{
	PAERODEVICE pDevice;

	FP fuelcont = 255.0 * FP(ControlledAC->fly.fuel_content[FuelGuageTank[C_FuelGuageSelector]]) / FP(FuelGuageScale[C_FuelGuageSelector]);
	MODMAXMIN(fuelcont, 0, 255);
	I_FuelContents = UWord(fuelcont);

	switch(pModel->Type)
	{
		case AT_SPITFIRE:
		{
			I_TrueGroundSpeed = pModel->Speed;
			I_TrueAirSpeed = pModel->AirSpeed / 0.44704;
			I_IndicatedAirSpeed = FSqrt(pModel->AmbDensity / 0.0001225) * I_TrueAirSpeed;
			I_PitchAngle = pModel->fPitch;
			I_RollAngle = pModel->fRoll;
			I_RateOfClimb = pModel->Vel.y * 3.2808 * 60.0;
			SLong TempGroundAlt = 0;
			if(ControlledAC->ai.homebase)
				TempGroundAlt = ControlledAC->ai.homebase->World.Y;
			I_Altitude = 0.032808 * (pModel->Pos.y - TempGroundAlt);

			I_Turn = (pModel->fHdg * 57.3 - I_Heading) / MODEL_DT * 100.0;
			MODLIMIT(I_Turn, 4);

			FP temp = 0;
			if(pModel->AirVel.z != 0)	temp = pModel->AirVel.x / pModel->AirVel.z * 57.3;
			MODLIMIT(temp, 20);
			I_Slip = (1.0 * I_Slip + temp) / 2.0;

			I_Heading = pModel->fHdg * 57.3;

			bool GearUp = true;
			bool GearDown = true;
			for(pDevice = pModel->DeviceList; pDevice; pDevice = pDevice->List.NextItem())
				if(pDevice->Type == AeroDevice::DT_GEAR)
				{
					if(pDevice->Val != 0x0000)	GearUp = false;
					if(pDevice->Val != 0x4000)	GearDown = false;
				}
			I_UndercarraigePosition0 = 0;
			if(GearUp)	 I_UndercarraigePosition0 = 1;
			if(GearDown) I_UndercarraigePosition0 = 2;

			I_ElevatorTrimTab = 32767.0 * FP(pModel->ElevatorTrim) / FP(pModel->MaxElevatorTrim);

			I_EngineRpm0 = pModel->EngineList->Speed * 954.93;
			I_Boost0 = pModel->EngineList->ThrottleSetting * I_EngineRpm0 * (6.25 / (90.0 * 3000.0));;

			I_VoltMeter = 12.0;
			if(I_EngineRpm0 > 500)
			{
				if(I_EngineRpm0 > 1000)
					I_VoltMeter = 18.0;
				else
					I_VoltMeter = 12.0 + 6.0 * (I_EngineRpm0 - 500.0) / 500.0;
			}

			I_NormalAcc = pModel->Acc.y / GRAVITY + pModel->Ori.y.y;
			

			for(pDevice = pModel->DeviceList; pDevice; pDevice = pDevice->List.NextItem())
				if(pDevice->Type == AeroDevice::DT_CANOPY)
				{	C_HoodCatch = (pDevice->Val > 0);	break;	}

			if(pModel->EmergencyGearUsed)
				C_EmergencyUndercarraige = 1;
			else
				C_EmergencyUndercarraige = 0;

			for(pDevice = pModel->DeviceList; pDevice; pDevice = pDevice->List.NextItem())
				if(pDevice->Type == AeroDevice::DT_FLAPS)
				{	C_FlapLever = pDevice->ReqVal;	break;	}

			for(pDevice = pModel->DeviceList; pDevice; pDevice = pDevice->List.NextItem())
				if((pDevice->Type == AeroDevice::DT_GEAR) && (pDevice->UpKey != NULLKEY))
				{	C_UndercarraigeLever = 1 - pDevice->ReqVal;	break;	}

			C_ElevatorTrim = I_ElevatorTrimTab;
			C_RudderTrim = 32767.0 * pModel->RudderTrim / pModel->MaxRudderTrim;

			C_Throttle0 = pModel->EngineList->ThrottleSetting;
			C_PropPitch0 = pModel->EngineList->PropSetting * 100.0;

			I_FuelPressure = 100;
			AircraftAnimData* adptr = (AircraftAnimData*) ControlledAC->Anim;
			I_OilPressure = 128 - adptr->ENGINELEFT / 2;
			if(I_EngineRpm0 < 400)
				I_OilPressure = I_OilPressure * I_EngineRpm0 / 400.0;

			I_OilTemperature = pModel->EngineList->Temperature;
			I_RadiatorTemperature0 = pModel->EngineList->Temperature;

			switch(pModel->EngineList->Magnetos)
			{
				case 0:		C_Magnetos0 = 3;	break;
				case 1:		C_Magnetos0 = 2;	break;
				case 2:		C_Magnetos0 = 1;	break;
				case 3:		C_Magnetos0 = 0;	break;
			}

			switch(ControlledAC->fly.FuelCockPos)
			{
				case 0:		C_FuelCock0 = 3;	break;
				case 1:		C_FuelCock0 = 2;	break;
				case 2:		C_FuelCock0 = 1;	break;
				case 3:		C_FuelCock0 = 0;	break;
			}
  
			C_StarterButton0 = SWord(pModel->EngineList->Starting);

			if(ControlledAC == Persons2::PlayerSeenAC)
			{
				if((C_Throttle0 < 25) && (I_UndercarraigePosition0 != 2) && (Save_Data.flightdifficulty[FD_SPINS]))
					_Miles.PlayOnce(FIL_SFX_HORN_THROTTLE, 32);
				else
					_Miles.PlayOnce(FIL_SFX_HORN_THROTTLE, 0);
			}

			break;
		}

		case AT_HURRICANE:
		{
			I_TrueGroundSpeed = pModel->Speed;
			I_TrueAirSpeed = ControlledAC->vel_ * (0.0001 / 0.44704);
			I_IndicatedAirSpeed = FSqrt(pModel->AmbDensity / 0.0001225) * I_TrueAirSpeed;
			I_RateOfClimb = pModel->Vel.y * 3.2808 * 60.0;
			I_PitchAngle = pModel->fPitch;
			I_RollAngle = pModel->fRoll;
			SLong TempGroundAlt = 0;
			if(ControlledAC->ai.homebase)
				TempGroundAlt = ControlledAC->ai.homebase->World.Y;
			I_Altitude = 0.032808 * (pModel->Pos.y - TempGroundAlt);

			I_Turn = (pModel->fHdg * 57.3 - I_Heading) / MODEL_DT * 100.0;
			MODLIMIT(I_Turn, 4);

			FP temp = 0;
			if(pModel->AirVel.z != 0)	temp = pModel->AirVel.x / pModel->AirVel.z * 57.3;
			MODLIMIT(temp, 20);
			I_Slip = (1.0 * I_Slip + temp) / 2.0;

			I_Heading = pModel->fHdg * 57.3;

			
			for(pDevice = pModel->DeviceList; pDevice; pDevice = pDevice->List.NextItem())
				if((pDevice->Type == AeroDevice::DT_GEAR) && (pDevice->UpKey != NULLKEY))
					break;

			I_UndercarraigePosition0 = 0;
			if(pDevice->Val == 0x0000)	I_UndercarraigePosition0 = 1;
			if(pDevice->Val == 0x4000)	I_UndercarraigePosition0 = 2;

			for(pDevice = pModel->DeviceList; pDevice; pDevice = pDevice->List.NextItem())
				if((pDevice->Type == AeroDevice::DT_GEAR) && (pDevice->UpKey == NULLKEY))
					break;

			I_UndercarraigePosition1 = 0;
			if(pDevice->Val == 0x0000)	I_UndercarraigePosition1 = 1;
			if(pDevice->Val == 0x4000)	I_UndercarraigePosition1 = 2;

			I_EngineRpm0 = pModel->EngineList->Speed * 954.93;
			I_Boost0 = pModel->EngineList->ThrottleSetting * I_EngineRpm0 * (6.25 / (90.0 * 3000.0));;

			I_VoltMeter = 12.0;
			if(I_EngineRpm0 > 500)
			{
				if(I_EngineRpm0 > 1000)
					I_VoltMeter = 18.0;
				else
					I_VoltMeter = 12.0 + 6.0 * (I_EngineRpm0 - 500.0) / 500.0;
			}
			
			I_NormalAcc = pModel->Acc.y / GRAVITY + pModel->Ori.y.y;

			for(pDevice = pModel->DeviceList; pDevice; pDevice = pDevice->List.NextItem())
				if(pDevice->Type == AeroDevice::DT_CANOPY)
				{	C_HoodCatch = (pDevice->Val > 0);	break;	}

			if(pModel->EmergencyGearUsed)
				C_EmergencyUndercarraige = 1;
			else
				C_EmergencyUndercarraige = 0;

			for(pDevice = pModel->DeviceList; pDevice; pDevice = pDevice->List.NextItem())
				if(pDevice->Type == AeroDevice::DT_FLAPS)
				{	
					I_FlapsIndicator = pDevice->Val;
					C_FlapLever = 0;
					if(pDevice->Attractor > pDevice->Val)	C_FlapLever = 1;
					if(pDevice->Attractor < pDevice->Val)	C_FlapLever = -1;
					break;
				}

			for(pDevice = pModel->DeviceList; pDevice; pDevice = pDevice->List.NextItem())
				if((pDevice->Type == AeroDevice::DT_GEAR) && (pDevice->UpKey != NULLKEY))
				{	
					C_UndercarraigeLever = 0;
					if(pDevice->Attractor > pDevice->Val)	C_UndercarraigeLever = 1;
					if(pDevice->Attractor < pDevice->Val)	C_UndercarraigeLever = -1;
					break;
				}

			C_H_Gate = 0;
			if(C_FlapLever == -1)			C_H_Gate = 3;
			if(C_FlapLever == 1)			C_H_Gate = 4;
			if(C_UndercarraigeLever == -1)	C_H_Gate = 2;
			if(C_UndercarraigeLever == 1)	C_H_Gate = 1;

			C_ElevatorTrim = 32767.0 * FP(pModel->ElevatorTrim) / FP(pModel->MaxElevatorTrim);
			C_RudderTrim   = 32767.0 * pModel->RudderTrim / pModel->MaxRudderTrim;

			C_Throttle0 = pModel->EngineList->ThrottleSetting;
			C_PropPitch0 = pModel->EngineList->PropSetting * 100.0;

			I_FuelPressure = 100;
			AircraftAnimData* adptr = (AircraftAnimData*) ControlledAC->Anim;
			I_OilPressure = 128 - adptr->ENGINELEFT / 2;
			if(I_EngineRpm0 < 400)
				I_OilPressure = I_OilPressure * I_EngineRpm0 / 400.0;

			I_OilTemperature = pModel->EngineList->Temperature;
			I_RadiatorTemperature0 = pModel->EngineList->Temperature;

			C_Magnetos0 = 3 - pModel->EngineList->Magnetos;
			C_StarterButton0 = SWord(pModel->EngineList->Starting);
			C_BoostControlCutout = SWord(pModel->BoostCutout);

			switch(ControlledAC->fly.FuelCockPos)
			{
				case 0:		C_FuelCock0 = 0;	break;
				case 1:		C_FuelCock0 = 1;	break;
				case 2:		C_FuelCock0 = 2;	break;
			}

			break;
		}

		case AT_BF109:
		{
			I_TrueGroundSpeed = pModel->Speed;
			I_TrueAirSpeed = ControlledAC->vel_ * (0.0001 * 3.6);
			I_IndicatedAirSpeed = FSqrt(pModel->AmbDensity / 0.0001225) * I_TrueAirSpeed;
			I_PitchAngle = pModel->fPitch;
			I_RollAngle = pModel->fRoll;
			SLong TempGroundAlt = 0;
			if(ControlledAC->ai.homebase)
				TempGroundAlt = ControlledAC->ai.homebase->World.Y;
			I_Altitude = 0.01 * (pModel->Pos.y - TempGroundAlt);

			I_Turn = (pModel->fHdg * 57.3 - I_Heading) / MODEL_DT * 100.0;
			MODLIMIT(I_Turn, 4);

			FP temp = 0;
			if(pModel->AirVel.z != 0)	temp = pModel->AirVel.x / pModel->AirVel.z * 57.3;
			MODLIMIT(temp, 20);
			I_Slip = (1.0 * I_Slip + temp) / 2.0;

			I_Heading = pModel->fHdg * 57.3;

			
			for(pDevice = pModel->DeviceList; pDevice; pDevice = pDevice->List.NextItem())
				if((pDevice->Type == AeroDevice::DT_GEAR) && (pDevice->UpKey != NULLKEY))
					break;

			I_UndercarraigePosition0 = 0;
			if(pDevice->Val == 0x0000)	I_UndercarraigePosition0 = 1;
			if(pDevice->Val == 0x4000)	I_UndercarraigePosition0 = 2;
			I_MechanicalUndercarraigeIndicator = pDevice->Val / 2;


			for(pDevice = pModel->DeviceList; pDevice; pDevice = pDevice->List.NextItem())
				if((pDevice->Type == AeroDevice::DT_GEAR) && (pDevice->UpKey == NULLKEY))
					break;

			I_UndercarraigePosition1 = 0;
			if(pDevice->Val == 0x0000)	I_UndercarraigePosition1 = 1;
			if(pDevice->Val == 0x4000)	I_UndercarraigePosition1 = 2;
			I_MechanicalUndercarraigeIndicator += pDevice->Val / 2;


			if(ControlledAC->fly.fuel_content[0] < ControlledAC->classtype->fueltankcap[0] * (1000 / 10))
				I_FuelWarningLamp0 = 1;
			else
				I_FuelWarningLamp0 = 0;

			I_EngineRpm0 = pModel->EngineList->Speed * 954.93;
			I_Boost0 = 1 + pModel->EngineList->ThrottleSetting * I_EngineRpm0 * (0.4 / (90.0 * 2400.0));;
			
			I_NormalAcc = pModel->Acc.y / GRAVITY + pModel->Ori.y.y;

			for(pDevice = pModel->DeviceList; pDevice; pDevice = pDevice->List.NextItem())
				if(pDevice->Type == AeroDevice::DT_CANOPY)
				{	C_HoodCatch = pDevice->ReqVal;	break;	}

			if(pModel->EmergencyGearUsed)
				C_EmergencyUndercarraige = 1;
			else
				C_EmergencyUndercarraige = 0;

			for(pDevice = pModel->DeviceList; pDevice; pDevice = pDevice->List.NextItem())
				if(pDevice->Type == AeroDevice::DT_FLAPS)
				{	C_FlapLever = pDevice->Val;		break;	}

			for(pDevice = pModel->DeviceList; pDevice; pDevice = pDevice->List.NextItem())
				if((pDevice->Type == AeroDevice::DT_GEAR) && (pDevice->UpKey != NULLKEY))
				{
					C_UndercarraigeLever = pDevice->ReqVal;
					I_MechanicalUndercarraigeIndicator = (pDevice->Val + pDevice->List.NextItem()->Val) / 256;
					break;
				}

			C_ElevatorTrim = 32767.0 * FP(pModel->ElevatorTrim) / FP(pModel->MaxElevatorTrim);

			C_Throttle0 = pModel->EngineList->ThrottleSetting;
			C_PropPitch0 = pModel->EngineList->PropSetting * 100.0;

			I_PropPitch0 = pModel->EngineList->PropInc * 57.3 - 35.0;

			I_FuelPressure = 100;
			AircraftAnimData* adptr = (AircraftAnimData*) ControlledAC->Anim;
			I_OilPressure = 128 - adptr->ENGINELEFT / 2;
			if(I_EngineRpm0 < 400)
				I_OilPressure = I_OilPressure * I_EngineRpm0 / 400.0;

			I_OilTemperature = pModel->EngineList->Temperature;
			I_RadiatorTemperature0 = pModel->EngineList->Temperature;

			C_Magnetos0 = pModel->EngineList->Magnetos;
			C_StarterButton0 = SWord(pModel->EngineList->Starting);
			C_BoostControlCutout = SWord(pModel->BoostCutout);
			C_FuelCock0 = SWord(ControlledAC->fly.FuelCockPos);

			break;
		}

		case AT_BF110:
		{
			I_TrueGroundSpeed = pModel->Speed;
			I_TrueAirSpeed = ControlledAC->vel_ * (0.0001 * 3.6);
			I_IndicatedAirSpeed = FSqrt(pModel->AmbDensity / 0.0001225) * I_TrueAirSpeed;
			I_RateOfClimb = pModel->Vel.y * 60.0;
			I_PitchAngle = pModel->fPitch;
			I_RollAngle = pModel->fRoll;
			SLong TempGroundAlt = 0;
			if(ControlledAC->ai.homebase)
				TempGroundAlt = ControlledAC->ai.homebase->World.Y;
			I_Altitude = 0.01 * (pModel->Pos.y - TempGroundAlt);

			I_Turn = (pModel->fHdg * 57.3 - I_Heading) / MODEL_DT * 100.0;
			MODLIMIT(I_Turn, 4);

			FP temp = 0;
			if(pModel->AirVel.z != 0)	temp = pModel->AirVel.x / pModel->AirVel.z * 57.3;
			MODLIMIT(temp, 20);
			I_Slip = (1.0 * I_Slip + temp) / 2.0;

			I_Heading = pModel->fHdg * 57.3;
			
			for(pDevice = pModel->DeviceList; pDevice; pDevice = pDevice->List.NextItem())
				if((pDevice->Type == AeroDevice::DT_GEAR) && (pDevice->UpKey != NULLKEY))
					break;

			I_UndercarraigePosition0 = 0;
			if(pDevice->Val == 0x0000)	I_UndercarraigePosition0 = 1;
			if(pDevice->Val == 0x4000)	I_UndercarraigePosition0 = 2;

			for(pDevice = pModel->DeviceList; pDevice; pDevice = pDevice->List.NextItem())
				if((pDevice->Type == AeroDevice::DT_GEAR) && (pDevice->UpKey == NULLKEY))
					break;

			I_UndercarraigePosition1 = 0;
			if(pDevice->Val == 0x0000)	I_UndercarraigePosition1 = 1;
			if(pDevice->Val == 0x4000)	I_UndercarraigePosition1 = 2;

			if(ControlledAC->fly.fuel_content[0] < ControlledAC->classtype->fueltankcap[0] * (1000 / 10))
				I_FuelWarningLamp0 = 1;
			else
				I_FuelWarningLamp0 = 0;
			if(ControlledAC->fly.fuel_content[1] < ControlledAC->classtype->fueltankcap[1] * (1000 / 10))
				I_FuelWarningLamp1 = 1;
			else
				I_FuelWarningLamp1 = 0;
			if(ControlledAC->fly.fuel_content[2] < ControlledAC->classtype->fueltankcap[2] * (1000 / 10))
				I_FuelWarningLamp2 = 1;
			else
				I_FuelWarningLamp2 = 0;
			if(ControlledAC->fly.fuel_content[3] < ControlledAC->classtype->fueltankcap[3] * (1000 / 10))
				I_FuelWarningLamp3 = 1;
			else
				I_FuelWarningLamp3 = 0;

			I_NormalAcc = pModel->Acc.y / GRAVITY + pModel->Ori.y.y;

			PENGINE pEngine = pModel->EngineList;
			I_EngineRpm0 = pEngine->Speed * 954.93;
			I_Boost0 = 1 + pEngine->ThrottleSetting * I_EngineRpm0 * (0.4 / (90.0 * 2400.0));;
			I_PropPitch0 = pEngine->PropInc * 57.3 - 35.0;
			C_Throttle0 = pEngine->ThrottleSetting;
			C_PropPitch0 = pEngine->PropSetting * 100.0;	
			I_RadiatorTemperature0 = pEngine->Temperature;
			C_Magnetos0 = pEngine->Magnetos;
			C_StarterButton0 = SWord(pEngine->Starting);

			pEngine = pModel->EngineList->List.NextItem();
			I_EngineRpm1 = pEngine->Speed * 954.93;
			I_Boost1 = 1 + pEngine->ThrottleSetting * I_EngineRpm1 * (0.4 / (90.0 * 2400.0));;
			I_PropPitch1 = pEngine->PropInc * 57.3 - 35.0;
			C_Throttle1 = pEngine->ThrottleSetting;
			C_PropPitch1 = pEngine->PropSetting * 100.0;	
			I_RadiatorTemperature1 = pEngine->Temperature;
			C_Magnetos1 = pEngine->Magnetos;
			C_StarterButton1 = SWord(pEngine->Starting);

			for(pDevice = pModel->DeviceList; pDevice; pDevice = pDevice->List.NextItem())
				if(pDevice->Type == AeroDevice::DT_CANOPY)
				{	C_HoodCatch = pDevice->ReqVal;	break;	}

			for(pDevice = pModel->DeviceList; pDevice; pDevice = pDevice->List.NextItem())
				if((pDevice->Type == AeroDevice::DT_GEAR) && (pDevice->UpKey != NULLKEY))
				{	
					if(pModel->EmergencyGearUsed)
					{
						C_UndercarraigeLever = 0;
						if(pDevice->Attractor > pDevice->Val)	C_EmergencyUndercarraige = 1;
						if(pDevice->Attractor < pDevice->Val)	C_EmergencyUndercarraige = 2;
					}
					else
					{
						C_UndercarraigeLever = 0;
						if(pDevice->Attractor > pDevice->Val)	C_UndercarraigeLever = 1;
						if(pDevice->Attractor < pDevice->Val)	C_UndercarraigeLever = 2;
					}
					break;
				}

			for(pDevice = pModel->DeviceList; pDevice; pDevice = pDevice->List.NextItem())
				if(pDevice->Type == AeroDevice::DT_FLAPS)
					{
						C_FlapLever = 0;
						if(pDevice->Attractor > pDevice->Val)	C_FlapLever = 1;
						if(pDevice->Attractor < pDevice->Val)	C_FlapLever = 2;
						break;
					}

			C_ElevatorTrim = 32767.0 * FP(pModel->ElevatorTrim) / FP(pModel->MaxElevatorTrim);
			C_RudderTrim   = 32767.0 * FP(pModel->RudderTrim)   / FP(pModel->MaxRudderTrim);

			switch(ControlledAC->fly.FuelCockPos)
			{
				case 0:		C_FuelCock0 = 0;	C_FuelCock1 = 0;	break;
				case 1:		C_FuelCock0 = 1;	C_FuelCock1 = 0;	break;
				case 2:		C_FuelCock0 = 0;	C_FuelCock1 = 1;	break;
				case 3:		C_FuelCock0 = 1;	C_FuelCock1 = 1;	break;
			}
			break;
		}

		case AT_JU87B:
		{
			SLong TempGroundAlt = 0;
			if(ControlledAC->ai.homebase)
				TempGroundAlt = ControlledAC->ai.homebase->World.Y;
			I_Altitude = 0.01 * (pModel->Pos.y - TempGroundAlt);

			COORDS3D AcPos;
			AcPos.X = ControlledAC->World.X;
			if(ControlledAC->World.Y > 5000)
				AcPos.Y = ControlledAC->World.Y - 5000;
			else AcPos.Y = 0;
			AcPos.Z = ControlledAC->World.Z;
			TempGroundAlt = _Collide.GroundAltitude(AcPos);
			I_RadioAltitude = 0.01 * (pModel->Pos.y - TempGroundAlt);

			I_Turn = (pModel->fHdg * 57.3 - I_Heading) / MODEL_DT * 100.0;
			MODLIMIT(I_Turn, 4);

			FP temp = 0;
			if(pModel->AirVel.z != 0)	temp = pModel->AirVel.x / pModel->AirVel.z * 57.3;
			MODLIMIT(temp, 20);
			I_Slip = (1.0 * I_Slip + temp) / 2.0;

			I_Heading = pModel->fHdg * 57.3;
			I_PitchAngle = pModel->fPitch;
			I_RollAngle = pModel->fRoll;
			
			I_TrueGroundSpeed = pModel->Speed;
			I_TrueAirSpeed = ControlledAC->vel_ * (0.0001 * 3.6);
			I_IndicatedAirSpeed = FSqrt(pModel->AmbDensity / 0.0001225) * I_TrueAirSpeed;
			I_RateOfClimb = pModel->Vel.y;

			I_EngineRpm0 = pModel->EngineList->Speed * 954.93;
			I_Boost0 = 1 + pModel->EngineList->ThrottleSetting * I_EngineRpm0 * (0.3 / (90.0 * 2400.0));;

			if(ControlledAC->fly.fuel_content[0] < ControlledAC->classtype->fueltankcap[0] * (1000 / 10))
				I_FuelWarningLamp0 = 1;
			else
				I_FuelWarningLamp0 = 0;
			if(ControlledAC->fly.fuel_content[1] < ControlledAC->classtype->fueltankcap[1] * (1000 / 10))
				I_FuelWarningLamp1 = 1;
			else
				I_FuelWarningLamp1 = 0;

			for(pDevice = pModel->DeviceList; pDevice; pDevice = pDevice->List.NextItem())
				if(pDevice->Type == AeroDevice::DT_FLAPS)
				{	C_FlapLever = 3 - pDevice->ReqVal;	break;	}

			for(pDevice = pModel->DeviceList; pDevice; pDevice = pDevice->List.NextItem())
				if(pDevice->Type == AeroDevice::DT_CANOPY)
				{	C_HoodCatch = (pDevice->Val > 0);	break;	}

			for(pDevice = pModel->DeviceList; pDevice; pDevice = pDevice->List.NextItem())
				if(pDevice->Type == AeroDevice::DT_DIVEBRAKES)
				{
					C_DiveBrakeLever = 1 - pDevice->ReqVal;
					if (ControlledAC == Persons2::PlayerSeenAC)
					{
						if((pDevice->ReqVal > 0) && (I_RadioAltitude > 700) && (I_RadioAltitude < 1300))
							_Miles.PlayOnce(FIL_SFX_HORN_ALTITUDE, 255);
						else
							_Miles.PlayOnce(FIL_SFX_HORN_ALTITUDE, 0);

						if(pDevice->ReqVal == 1)
							_Miles.diveBrakesOn = true;
						else
							_Miles.diveBrakesOn = false;
					}
				}

			I_NormalAcc = pModel->Acc.y / GRAVITY + pModel->Ori.y.y;

			for(pDevice = pModel->DeviceList; pDevice; pDevice = pDevice->List.NextItem())
				if(pDevice->Type == AeroDevice::DT_CANOPY)
				{	C_HoodCatch = pDevice->ReqVal;	break;	}

			C_ElevatorTrim = 32767.0 * pModel->ElevatorTrim / pModel->MaxElevatorTrim;

			C_Throttle0 = pModel->EngineList->ThrottleSetting;
			C_PropPitch0 = pModel->EngineList->PropSetting * 100.0;

			I_FuelPressure = 0;

			I_RadiatorTemperature0 = pModel->EngineList->Temperature;
			I_OilTemperature = pModel->EngineList->Temperature;
			AircraftAnimData* adptr = (AircraftAnimData*) ControlledAC->Anim;
			I_OilContent = 128 - adptr->ENGINELEFT / 2;

			C_Magnetos0 = 3 - pModel->EngineList->Magnetos;
			C_FuelCock0	= ControlledAC->fly.FuelCockPos & 0x01;
			C_FuelCock1 = ControlledAC->fly.FuelCockPos & 0x02;
			C_StarterButton0 = SWord(pModel->EngineList->Starting);
			C_BoostControlCutout = SWord(pModel->BoostCutout);

			break;
		}
	}
}

SLong	INSTRUMENTS::EngineDamage(UByteP	animptr, int  noengines)
{
	PolyPitAnimData*	adptr = (PolyPitAnimData*) animptr;
	SLong				total = 0;

	total += adptr->ENGINELEFT;
	total += adptr->ENGINERIGHT;

	total /= noengines;

	return(total);
}

SLong INSTRUMENTS::SetTimedAnim (SLong	&SrcVal, UWord  &TimerCount, SLong Desired, UWord timeup, UWord timedown)
{
	SLong	scaled;
	SLong	gap;

	gap = Desired - SrcVal;
	if (gap)
	{
		if (gap > 0)
		{
			scaled = (TimerCount * gap) / timeup;
			if (scaled > gap)
			{
				scaled = 0;
				SrcVal = Desired;
			}
		}
		else
		{
			scaled = (TimerCount * gap) / timedown;
			if (scaled < gap)
			{
				scaled = 0;
				SrcVal = Desired;
			}
		}
	}
	else
	{
		TimerCount = 0;
		scaled = 0;
		SrcVal = Desired;
	}

	return(scaled);
}

void	INSTRUMENTS::SetCockpitAnims(ItemPtr	itm, UByteP	animptr)
{
	PolyPitAnimData*	adptr = (PolyPitAnimData*) animptr;
	SLong				scaled, scaled2, TotalEngineDamage, animstep;
	SLong				index;

	for (index = 0; index < DialCnt; index++)
		DialList[index].SetDialValue(itm, animptr,(UByteP*)DialSrcList);

	TotalEngineDamage = EngineDamage((UByteP)adptr,1);

	for (index = 0; index < TimedDialCnt; index++)
		TimedDialList[index].SetTimedAnim(animptr);
}

void	INSTRUMENTS::UpdateCockpitTimers(SLong	theframetime)
{
	int	index;
	for (index=0; index < TimedDialCnt; index++)
#if defined(BOB_LINUX)
	{
		static int sat = -1, seeded = 0, calls = 0;
		if (sat < 0) sat = getenv("BOB_TDIAL_NO_SATURATE") ? 0 : 1;
		if (!seeded && index == TimedDialCnt - 1 && ++calls >= 300) { const char* s = getenv("BOB_TDIAL_SEED");
			if (s) for (int i = 0; i < TimedDialCnt; i++) TimedDialList[i].theTimer = (SWord)atoi(s);
			seeded = 1; }
		int nt = (int)TimedDialList[index].theTimer + theframetime;
		TimedDialList[index].theTimer = (sat && nt > 32767) ? 32767 : (SWord)nt;
		if (index == 0 && getenv("BOB_TRACE_TIMEDDIAL")) {
			static int n = 0, wraps = 0;
			const int wrap = TimedDialList[0].theTimer < 0;
			if ((n++ % 100) == 0 || (wrap && wraps++ < 20))
				fprintf(stderr, "[tdial] n=%d #0 off=%d timer=%d old=%d%s\n", n - 1, TimedDialList[0].destOffset,
				        (int)TimedDialList[0].theTimer, (int)TimedDialList[0].OldVal, wrap ? "   <-- TIMER WRAPPED" : "");
		}
	}
#else
		TimedDialList[index].theTimer += theframetime;
#endif
}

void	DialSpec::SetDialValue(ItemPtr	itm, UByteP	adptr,UByteP	*SrcListPtr)
{
	UByteP	SrcValPtr;
	SLong	theValue = 0;

	switch (btype)
	{
	case SBASE_DEFAULT:
		SrcValPtr = SrcListPtr[SrcValStructIndex];
		SrcValPtr += SrcValOffset;
		 break;
	case SBASE_AC:
		SrcValPtr = (UByteP)itm;
		SrcValPtr += SrcValOffset;
		break;
	case SBASE_ANIM:
		SrcValPtr = (UByteP)&itm->Anim[0];
		SrcValPtr += SrcValOffset;
		break;
	}

	adptr += DestValOffset;

	if (useint)
	{
		switch (shiftsrc)
		{
		case 8:
			theValue = *SrcValPtr;
			break;
		case 15:
			theValue = *((SWord*)SrcValPtr);
			break;
		case 31:
			theValue = *((SLong*)SrcValPtr);
			break;
		}

		if (theValue < minIntval)
			theValue = minIntval;

		theValue -= minIntval;

		if (theValue >= maxIntval)
		{
			theValue = maxIntval;
			theValue <<= shiftdest;
			theValue--;
		}
		else
			theValue <<= shiftdest;

		theValue /= Intvalscale;
	}
	else
	{
		FP theValue2 = *((FP*)SrcValPtr);

		if (theValue2 < minval)
			theValue2 = minval;

		theValue2 -= minval;

		if (theValue2 > maxval)
			theValue2 = maxval;

		theValue2 *= ValScale;
		theValue = theValue2;
	}

	if (shiftdest == 8)
		*adptr = theValue;
	else
		*((SWord*)adptr) = theValue;
}

void	INSTRUMENTS::NewDialValue(	void*	animptr,
									UByteP	animdestptr,
									void*	vstrucptr,
									UByteP	srcptr,
									int		minval,
									int		maxval,
									int		scaler,
									UByte	shiftsrc,
									UByte	shiftdest,
									UWord	restrot		)
{
	if (DialCnt < MaxAutoDial)
	{
		int	i;
		DialSpec	*DPtr = &DialList[DialCnt];
		UByteP		adptr = (UByteP) animptr;
		UByteP		strucptr = (UByteP) vstrucptr;

		DPtr->useint = 1;
		DPtr->DestValOffset = animdestptr - adptr;
		DPtr->btype = SBASE_DEFAULT;

		if (vstrucptr != (void*)this)
		{
			if (vstrucptr == (void*)Manual_Pilot.ControlledAC2)
				DPtr->btype = SBASE_AC;
			else
			{
				if (vstrucptr == (void*)&Manual_Pilot.ControlledAC2->Anim[0])
					DPtr->btype = SBASE_ANIM;
			}
		}

		if (DPtr->btype == SBASE_DEFAULT)
		{
			for (i=0; i < DialSrcCnt; i++)
			{
				if (DialSrcList[i] == strucptr)
					break;
			}

			if (i == DialSrcCnt)
			{
				if (DialSrcCnt < MaxDialSrc)
					DialSrcList[DialSrcCnt++] = strucptr;
			}

			DPtr->SrcValStructIndex = i;
		}
		else
			DPtr->SrcValStructIndex = 0;

		DPtr->SrcValOffset = srcptr - strucptr;
		DPtr->minIntval = minval;
		DPtr->maxIntval = maxval - minval;
		if (scaler == 0)
			DPtr->Intvalscale = DPtr->maxIntval;
		else
			DPtr->Intvalscale = scaler;

		DPtr->shiftsrc = shiftsrc;
		DPtr->shiftdest = shiftdest;
		DPtr->torestval = restrot;

		if (	(DPtr->DestValOffset < 0)
			||	(DPtr->SrcValOffset < 0)	)
		{
			_Error.EmitSysErr(__FILE__":Dial Offset Wrong!");
		}

		DialCnt++;
	}
}

void	INSTRUMENTS::NewDialValue(	void*	animptr,
									UByteP	animdestptr,
									void*	vstrucptr,
									UByteP	srcptr,
									FP		minval,
									FP		maxval,
									FP		scaler,
									UByte	shiftdest,
									UWord	restrot		)
{
	if (DialCnt < MaxAutoDial)
	{
		int	i;
		DialSpec	*DPtr = &DialList[DialCnt];
		UByteP		adptr = (UByteP) animptr;
		UByteP		strucptr = (UByteP) vstrucptr;

		DPtr->useint = 0;
		DPtr->DestValOffset = animdestptr - adptr;
		DPtr->btype = SBASE_DEFAULT;

		if (vstrucptr != (void*)this)
		{
			if (vstrucptr == (void*)Manual_Pilot.ControlledAC2)
				DPtr->btype = SBASE_AC;
			else
			{
				if (vstrucptr == (void*)&Manual_Pilot.ControlledAC2->Anim[0])
					DPtr->btype = SBASE_ANIM;
			}
		}

		if (DPtr->btype == SBASE_DEFAULT)
		{
			for (i=0; i < DialSrcCnt; i++)
			{
				if (DialSrcList[i] == strucptr)
					break;
			}

			if (i == DialSrcCnt)
			{
				if (DialSrcCnt < MaxDialSrc)
					DialSrcList[DialSrcCnt++] = strucptr;
			}

			DPtr->SrcValStructIndex = i;
		}
		else
			DPtr->SrcValStructIndex = 0;

		DPtr->SrcValOffset = srcptr - strucptr;
		DPtr->minval = minval;
		DPtr->maxval = maxval - minval;
		if (scaler == 0)
		{
			switch (shiftdest)
			{
			case 8:
				DPtr->ValScale = 255.0 / DPtr->maxval;
				break;
			case 15:
				DPtr->ValScale = 65535.0 / DPtr->maxval;
				break;
			}
		}
		else
		{
			switch (shiftdest)					
			{													
			case 8:												
				DPtr->ValScale = 255.0 * (scaler / DPtr->maxval);			
				break;										
			case 15:											
				DPtr->ValScale = 65535.0 * (scaler / DPtr->maxval);	
				break;											
			}
		}

		DPtr->shiftdest = shiftdest;
		DPtr->torestval = restrot;

		if (	(DPtr->DestValOffset < 0)
			||	(DPtr->SrcValOffset < 0)	)
		{
			_Error.EmitSysErr(__FILE__":Dial Offset Wrong!");
		}

		DialCnt++;
	}
}

void	INSTRUMENTS::AddAutoDial(	void*	animptr,
									UByteP	animdestptr,
									void*	strucptr,
									FP*		srcptr,
									FP		minval,
									FP		maxval,
									FP		scaler	)
{
	NewDialValue(animptr,animdestptr,strucptr,(UByteP)srcptr,minval,maxval,scaler,8);
}

void	INSTRUMENTS::AddAutoDial(	void*	animptr,
									SWordP	animdestptr,
									void*	strucptr,
									FP*		srcptr,
									FP		minval,
									FP		maxval,
									FP		scaler	)
{
	NewDialValue(animptr,(UByteP)animdestptr,strucptr,(UByteP)srcptr,minval,maxval,scaler,15);
}

void	INSTRUMENTS::AddAutoDial(	void*	animptr,
									UByteP	animdestptr,
									void*	strucptr,
									SWordP	srcptr,
									int		minval,
									int		maxval,
									int		scaler	)
{
	NewDialValue(animptr,animdestptr,strucptr,(UByteP)srcptr,minval,maxval,scaler,15,8);
}

void	INSTRUMENTS::AddAutoDial(	void*	animptr,
									SWordP	animdestptr,
									void*	strucptr,
									SWordP	srcptr,
									int		minval,
									int		maxval,
									int		scaler	)
{
	NewDialValue(animptr,(UByteP)animdestptr,strucptr,(UByteP)srcptr,minval,maxval,scaler,15,15);
}

void	INSTRUMENTS::AddAutoDial(	void*	animptr,
									UByteP	animdestptr,
									void*	strucptr,
									ULongP	srcptr,
									int		minval,
									int		maxval,
									int		scaler	)
{
	NewDialValue(animptr,animdestptr,strucptr,(UByteP)srcptr,minval,maxval,scaler,31,8);
}

void	INSTRUMENTS::AddAutoDial(	void*	animptr,
									SWordP	animdestptr,
									void*	strucptr,
									ULongP	srcptr,
									int		minval,
									int		maxval,
									int		scaler	)
{
	NewDialValue(animptr,(UByteP)animdestptr,strucptr,(UByteP)srcptr,minval,maxval,scaler,31,15);
}

void	INSTRUMENTS::AddAutoDial(	void*	animptr,
									UByteP	animdestptr,
									void*	strucptr,
									SLongP	srcptr,
									int		minval,
									int		maxval,
									int		scaler	)
{
	NewDialValue(animptr,(UByteP)animdestptr,strucptr,(UByteP)srcptr,minval,maxval,scaler,31,8);
}

void	INSTRUMENTS::AddAutoDial(	void*	animptr,
									SWordP	animdestptr,
									void*	strucptr,
									SLongP	srcptr,
									int		minval,
									int		maxval,
									int		scaler	)
{
	NewDialValue(animptr,(UByteP)animdestptr,strucptr,(UByteP)srcptr,minval,maxval,scaler,31,15);
}

void	INSTRUMENTS::AddTimedDial(	void*	adptr,
									UByteP	animdp,
									int		timeUp,
									int		timeDown,
									Bool	signedSrc	)
{
	int	doffset = ((UByteP)animdp) - ((UByteP)adptr);

	NewTimedDial(doffset,timeUp,timeDown,signedSrc,FALSE,8);
}

void	INSTRUMENTS::AddTimedDial(	void*	adptr,
									SByteP	animdp,
									int		timeUp,
									int		timeDown,
									Bool	signedSrc	)
{
	int	doffset = ((UByteP)animdp) - ((UByteP)adptr);

	NewTimedDial(doffset,timeUp,timeDown,signedSrc,TRUE,8);
}

void	INSTRUMENTS::AddTimedDial(	void*	adptr,
									UWordP	animdp,
									int		timeUp,
									int		timeDown,
									Bool	signedSrc	)
{
	int	doffset = ((UByteP)animdp) - ((UByteP)adptr);

	NewTimedDial(doffset,timeUp,timeDown,signedSrc,FALSE,16);
}

void	INSTRUMENTS::AddTimedDial(	void*	adptr,
									SWordP	animdp,
									int		timeUp,
									int		timeDown,
									Bool	signedSrc	)
{
	int	doffset = ((UByteP)animdp) - ((UByteP)adptr);

	NewTimedDial(doffset,timeUp,timeDown,signedSrc,TRUE,16);
}

void	INSTRUMENTS::AddTimedDial(	void*	adptr,
									ULongP	animdp,
									int		timeUp,
									int		timeDown,
									Bool	signedSrc	)
{
	int	doffset = ((UByteP)animdp) - ((UByteP)adptr);

	NewTimedDial(doffset,timeUp,timeDown,signedSrc,FALSE,32);
}

void	INSTRUMENTS::AddTimedDial(	void*	adptr,
									SLongP	animdp,
									int		timeUp,
									int		timeDown,
									Bool	signedSrc	)
{
	int	doffset = ((UByteP)animdp) - ((UByteP)adptr);

	NewTimedDial(doffset,timeUp,timeDown,signedSrc,TRUE,32);
}

void	INSTRUMENTS::NewTimedDial(	int		doffset,
									int		tup,
									int		tdown,
									Bool	signedSrc,
									Bool	signedDest,
									UByte	nobits	)
{
	if (TimedDialCnt < MaxAutoDial)
	{
		TimedDialList[TimedDialCnt].OldVal = 0;
		TimedDialList[TimedDialCnt].OldGap = 0;
		TimedDialList[TimedDialCnt].theTimer = 0;
		TimedDialList[TimedDialCnt].SrcVal = 0;
		TimedDialList[TimedDialCnt].destOffset = doffset;
		TimedDialList[TimedDialCnt].timeUp = tup;
		TimedDialList[TimedDialCnt].timeDown = tdown;
		TimedDialList[TimedDialCnt].signedDest = signedDest;
		TimedDialList[TimedDialCnt++].nobitsDest = nobits;
	}
}

void	TimedDialSpec::SetTimedAnim(void*	adptr)
{
	SLong	scaled=0;
	SLong	gap;
	SLong	Desired = 0;
	UByteP	animp = ((UByteP)adptr) + destOffset;
	SLong	dist = 255;
	SLong	ROld;

	if (!signedDest)
	{
		switch (nobitsDest)
		{
		case 8:
			Desired = *animp;
			break;
		case 16:
			Desired = *((UWordP)animp);
			dist = 65535;
			break;
		}
	}
	else
	{
		switch (nobitsDest)
		{
		case 8:
			Desired = *((SByteP)animp);
			break;
		case 16:
			Desired = *((SWordP)animp);
			dist = 65535;
			break;
		}
	}

	ROld = Desired - OldVal;
	gap = Desired - SrcVal;

	if (gap)
	{
		if (gap > 0)
		{
			if (ROld <= 0)
			{
				theTimer = 0;
				SrcVal = OldVal;
			}
			else
			{
				scaled = (theTimer * dist) / timeUp;
				if (scaled > gap)
				{
					scaled = 0;
					SrcVal = Desired;
				}
			}
		}
		else
		{
			if (ROld >= 0)
			{
				theTimer = 0;
				SrcVal = OldVal;
			}
			else
			{
				scaled = (theTimer * -dist) / timeDown;
				if (scaled < gap)
				{
					scaled = 0;
					SrcVal = Desired;
				}
			}
		}

		scaled += SrcVal;
		switch (nobitsDest)
		{
		case 8:
			*((UByteP)animp) = scaled;
			break;
		case 16:
			*((UWordP)animp) = scaled;
			break;
		case 32:
			*((ULongP)animp) = scaled;
			break;
		}

		OldVal = scaled;
		OldGap = gap;
	}
	else
	{
		theTimer = 0;
		if (ROld)
		{
			SrcVal = OldVal;
			OldGap = -OldGap;
		}
		else
		{
			SrcVal = Desired;
			OldVal = SrcVal;
			OldGap = 0;
		}
	}
}

void INSTRUMENTS::SetFuelGaugeSelector(SWord tank1, ULong scale1, SWord tank2, ULong scale2, SWord tank3, ULong scale3, SWord tank4, ULong scale4)
{
	FuelGuageTank[0] = tank1;
	FuelGuageTank[1] = tank2;
	FuelGuageTank[2] = tank3;
	FuelGuageTank[3] = tank4;
	
	FuelGuageScale[0] = scale1;
	FuelGuageScale[1] = scale2;
	FuelGuageScale[2] = scale3;
	FuelGuageScale[3] = scale4;
}


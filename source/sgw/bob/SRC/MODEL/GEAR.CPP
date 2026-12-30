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
#define	F_BATTLE
#include	"FILEMAN.H"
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
#include "SAVEGAME.H"
#include "AERODEV.H"
#include "RCHATTER.H"
#include "OVERLAY.H" 
#include "3DCOM.H"
#include "AREATYPE.H"
#include "MILES.H"
#include "PERSONS2.H"
#include "NODE.H"

Gear::Gear (PMODEL pmodel, GEAR_IDENT id)
{

	pModel = pmodel;

	Ident = id;
	pDevice = NULL;

	LegPos = 0;
	OldLegPos = 0;
	NullVec (LegForce);
	NullVec (GroundForce);
	NullVec (TyreForce);

	List.Attach (&pModel->GearList, this);

}

Gear::~Gear ()
{

	List.Detach (this);

}

void Gear::SetDimensions (FP x0, FP y0, FP z0, FP x1, FP y1, FP z1)
{

	pos0.x = x0;
	pos0.y = y0;
	pos0.z = z0;

	pos1.x = x1;
	pos1.y = y1;
	pos1.z = z1;

	SubVec (LegVec, pos1, pos0);
	LegLength = VecLen (LegVec);
}

void Gear::SetSuspension (FP Cstiffness, FP Cdamping)
{
	CStiffness = Cstiffness;
	CDamping   = Cdamping;
}

void Gear::SetTyres (FP rollres, FP friction, FP brakepower)
{

	RollRes   = rollres;
	CFriction = friction;
	CBrake    = brakepower;
}

void Gear::SetGearDevice(AeroDevice::DT_TYPE dt_type, KeyVal3D key)
{
	pDevice = NULL;
	if(dt_type == AeroDevice::DT_VOID)
		return;

	for(PAERODEVICE pAeroDevice = pModel->DeviceList; pAeroDevice; pAeroDevice = pAeroDevice->List.NextItem())
		if((pAeroDevice->Type == dt_type) && (pAeroDevice->UpKey == key))
		{
			pDevice = pAeroDevice;
			break;
		}
}

Bool Gear::CalcIntL (UByte* pTexture)
{

	FCRD wpos0, wpos1;
	FCRDlong WPos0, WPos1;

	TnsPnt (pos0, wpos0, pModel->Ori);
	
	WPos0.x = wpos0.x;
	WPos0.y = wpos0.y;
	WPos0.z = wpos0.z;

	AddVec (WPos0, WPos0, pModel->Pos);

	COORDS3D iwpos0;
	iwpos0.X = WPos0.x;
	iwpos0.Y = WPos0.y;
	if(iwpos0.Y > 5000)	iwpos0.Y -= 5000;
	else				iwpos0.Y =  0;
	iwpos0.Z = WPos0.z;

	FP delta = 0;
	{
		SWord px = iwpos0.X * 16;
		SWord pz = iwpos0.Z * 16;
		Float sx, cx, sz, cz;
		Math_Lib.high_sin_cos(Angles(px), sx, cx);
		Math_Lib.high_sin_cos(Angles(pz), sz, cz);
		delta = 4.0 * FP(sx) * FP(sz);
	}

	FP g0 = _Collide.GroundAltitude (iwpos0, pTexture);
	g0 += delta;

#ifdef PRINT_GEAR_DATA
	switch(Ident)
	{
		case NOSE:
			PrintVar(50, 13, "GH %.2f ", (FP)(g0 / 100.0));
			break;
		case PORT:
			PrintVar(45, 15, "GH %.2f ", (FP)(g0 / 100.0));
			break;
		case STBD:
			PrintVar(55, 15, "GH %.2f ", (FP)(g0 / 100.0));
			break;
		case TAIL:
			PrintVar(50, 17, "GH %.2f ", (FP)(g0 / 100.0));
			break;
	}
#endif

	TnsPnt (pos1, wpos1, pModel->Ori);

	WPos1.x = wpos1.x;
	WPos1.y = wpos1.y;
	WPos1.z = wpos1.z;

	AddVec (WPos1, WPos1, pModel->Pos);

	COORDS3D iwpos1;
	iwpos1.X = WPos1.x;
	iwpos1.Y = WPos1.y;
	if(iwpos1.Y > 5000)	iwpos1.Y -= 5000;
	else				iwpos1.Y =  0;
	iwpos1.Z = WPos1.z;
	FP g1 = _Collide.GroundAltitude (iwpos1);
	g1 += delta;

	FP div = (WPos1.y - WPos0.y);

	if (div == 0) return FALSE;

	if (WPos1.y <= WPos0.y) return FALSE;

	IntL = (g0 - WPos0.y) / div;

	return TRUE;
}

void Gear::CalcIntPos ()
{

}

void Model::ProcessGears (AirStrucPtr const ControlledAC, FP forcex, FP forcey, FP forcez, FP momenty)
{
	static bool HandBrakeOn = FALSE;
	static bool Takenoff    = FALSE;
	static bool Landed      = FALSE;
	static bool Exitted     = FALSE;

	if(GearList == NULL) return;
	PGEAR pGear;

	if(FirstCycle)
	{

		COORDS3D AcPos;
		AcPos.X = ControlledAC->World.X;
		if(ControlledAC->World.Y > 5000)
			AcPos.Y = ControlledAC->World.Y - 5000;
		else AcPos.Y = 0;
		AcPos.Z = ControlledAC->World.Z;
		GroundHeight = _Collide.GroundAltitude(AcPos);

		if((AcPos.Y - GroundHeight) < MAXAIRCRAFTSIZE)
		{
			HandBrakeOn = TRUE;
			Takenoff    = FALSE;
			Landed      = FALSE;
			Exitted     = FALSE;

			Bool NoseWheel = FALSE;

			pGear = GearList;
			while (pGear != NULL)
			{
				if(pGear->Ident == NOSE) NoseWheel = TRUE; 
				pGear->LegPos = 0.333;
				pGear->OldLegPos = 0.333;
				pGear = pGear->List.NextItem();
			}

			FP z1 = 0, y1 = 0;
			FP z2 = 0, y2 = 0;

			pGear = GearList;
			while (pGear != NULL)
			{
				if(NoseWheel)
				{
					if(pGear->Ident == NOSE)
					{
						z1 = (pGear->pos0.z + pGear->pos0.z + pGear->pos1.z) / 3.0; 
						y1 = (pGear->pos0.y + pGear->pos0.y + pGear->pos1.y) / 3.0; 
					}
					if(pGear->Ident == PORT)
					{
						z2 = (pGear->pos0.z + pGear->pos0.z + pGear->pos1.z) / 3.0; 
						y2 = (pGear->pos0.y + pGear->pos0.y + pGear->pos1.y) / 3.0; 
					}
				}
				else
				{
					if(pGear->Ident == PORT)
					{
						z1 = (pGear->pos0.z + pGear->pos0.z + pGear->pos1.z) / 3.0; 
						y1 = (pGear->pos0.y + pGear->pos0.y + pGear->pos1.y) / 3.0; 
					}
					if(pGear->Ident == TAIL)
					{
						z2 = (pGear->pos0.z + pGear->pos0.z + pGear->pos1.z) / 3.0; 
						y2 = (pGear->pos0.y + pGear->pos0.y + pGear->pos1.y) / 3.0; 
					}
				}
				pGear = pGear->List.NextItem();
			}
			FP fnewpitch = CalcAngle(z1 - z2, y2 - y1);
			UWord newpitch = UWord(Rads2Rowan(fnewpitch));
			ResetAngles(ControlledAC, -ControlledAC->hdg, newpitch, 0);
			
			FP newalt = -y1 * FCos(fnewpitch) - z1 * FSin(fnewpitch);
			Pos.y = GroundHeight + newalt + 3;
		}
	}


	if((Pos.y > HIGHESTGROUND) || ((Pos.y - GroundHeight) > MAXAIRCRAFTSIZE))
	{
		pGear = GearList;
		while (pGear != NULL)
		{
			pGear->LegPos = 0;
			pGear->OldLegPos = 0;
			NullVec(pGear->LegForce);
			NullVec(pGear->TyreForce);
			pGear = pGear->List.NextItem();
		}
		return;
	}


	if((LeftWheelBrake > 0) || (RightWheelBrake > 0))
		HandBrakeOn = FALSE;
	
	if(HandBrakeOn)
		LeftWheelBrake = RightWheelBrake = 0x4000;
	
	pGear = GearList;
	UByte Texture = 0;

	Bool nose_tail_touching = FALSE;
	while (pGear != NULL)
	{
		if((pGear->pDevice) && (pGear->pDevice->Val < 0x3000))
		{
			pGear->LegPos = 0;
			pGear->OldLegPos = 0;
			NullVec(pGear->LegForce);
			NullVec(pGear->TyreForce);
		}
		else
		{
			pGear->CalcLegForce_Reaction(ControlledAC, &Texture);
			pGear->WheelPos.x = pGear->pos0.x + pGear->LegPos * pGear->LegVec.x;
			pGear->WheelPos.y = pGear->pos0.y + pGear->LegPos * pGear->LegVec.y;
			pGear->WheelPos.z = pGear->pos0.z + pGear->LegPos * pGear->LegVec.z;
		}
		pGear = pGear->List.NextItem();
	}

#ifdef PRINT_GEAR_DATA
	for(pGear = GearList; pGear; pGear = pGear->List.NextItem())
		switch(pGear->Ident)
		{
			case NOSE:
				PrintVar(10, 13, "GP: %.2f ", pGear->LegPos);
				break;
			case PORT:
				PrintVar( 5, 15, "GP: %.2f ", pGear->LegPos);
				break;
			case STBD:
				PrintVar(15, 15, "GP: %.2f ", pGear->LegPos);
				break;
			case TAIL:
				PrintVar(10, 17, "GP: %.2f ", pGear->LegPos);
				break;
		}
#endif


	FP TotalReaction = 0;
	pGear = GearList;
	while (pGear != NULL)
	{
		TotalReaction += pGear->GroundForce.y;
		pGear = pGear->List.NextItem();
	}

	PGEAR pNose = NULL;
	PGEAR pTail = NULL;
	PGEAR pPort = NULL;
	PGEAR pStbd = NULL;

	for(pGear = GearList; pGear; pGear = pGear->List.NextItem())
		switch(pGear->Ident)
		{
			case NOSE:	pNose = pGear;	break;
			case TAIL:	pTail = pGear;	break;
			case PORT:	pPort = pGear;	break;
			case STBD:	pStbd = pGear;	break;
			break;
		}
	
	Bool NoseWheel = FALSE;
	for(pGear = GearList; pGear; pGear = pGear->List.NextItem())
	{
		NullVec(pGear->TyreForce);
		if(pGear->Ident == NOSE) NoseWheel = TRUE;
	}


	if(NoseWheel)
	{
		for(pGear = GearList; pGear; pGear = pGear->List.NextItem())
			pGear->CalcTyreSideForce(ControlledAC, TotalReaction, forcex, Texture);
	}
	else
	{
		if((!pTail->LegPos) && (!pPort->LegPos) && (!pStbd->LegPos))
			return;

		FCRD GroundVel;
		GroundVel.x = Vel.x;
		GroundVel.y = Vel.y;
		GroundVel.z = Vel.z;

		RotateVec2D(GroundVel.x, GroundVel.z, fHdg);

		FP ReqForceX = -GroundVel.x * Mass / 10 - forcex;
		if(!pTail->LegPos)
		{
			pPort->TyreForce.x = ReqForceX * pPort->LegPos / (pPort->LegPos + pStbd->LegPos);
			pStbd->TyreForce.x = ReqForceX - pPort->TyreForce.x;

			pPort->TyreForce.z = pPort->GroundForce.y * pPort->RollRes;
			pStbd->TyreForce.z = pStbd->GroundForce.y * pStbd->RollRes;
			if(LeftWheelBrake)
				pPort->TyreForce.z += pPort->CBrake;
			if(RightWheelBrake)
				pStbd->TyreForce.z += pStbd->CBrake;

			if(GroundVel.z > 0)
			{
				pPort->TyreForce.z *= -1;
				pStbd->TyreForce.z *= -1;
			}
			FCRD tempfcrd = pPort->TyreForce;
			MODLIMIT(pPort->TyreForce.x, pPort->GroundForce.y * pPort->CFriction);
			MODLIMIT(pPort->TyreForce.z, pPort->GroundForce.y * pPort->CFriction);
			if((tempfcrd.x != pPort->TyreForce.x) || (tempfcrd.z != pPort->TyreForce.z))
				GearSkid = TRUE;
			tempfcrd = pStbd->TyreForce;
			MODLIMIT(pStbd->TyreForce.x, pStbd->GroundForce.y * pStbd->CFriction);
			MODLIMIT(pStbd->TyreForce.z, pStbd->GroundForce.y * pStbd->CFriction);
			if((tempfcrd.x != pStbd->TyreForce.x) || (tempfcrd.z != pStbd->TyreForce.z))
				GearSkid = TRUE;
		}
		else if((!pPort->LegPos) && (!pStbd->LegPos))
		{
			pTail->TyreForce.x = ReqForceX;
			FP FSteering = Rudder;
			if(Save_Data.flightdifficulty [FD_SLIPSTREAMEFFECTS])
				FSteering -= SlipstreamRudder;
			FSteering *= -GroundVel.z * 0.025;
			pTail->TyreForce.x += FSteering;
			MODLIMIT(pTail->TyreForce.x, pTail->GroundForce.y * pTail->CFriction);
		}
		else 
		{
			FP ReqMomentY = -RotVel.y * RotInertia.y / 25 - momenty;
			pTail->TyreForce.x = (ReqMomentY + ReqForceX * pPort->pos0.z) / (pPort->pos0.z - pTail->pos0.z);
			FP FSteering = Rudder;
			if(Save_Data.flightdifficulty [FD_SLIPSTREAMEFFECTS])
				FSteering -= SlipstreamRudder;
			FSteering *= -GroundVel.z * 0.025;
			pTail->TyreForce.x += FSteering;

			FP MainForce = ReqForceX - pTail->TyreForce.x;
			pPort->TyreForce.x = MainForce * pPort->LegPos / (pPort->LegPos + pStbd->LegPos);
			pStbd->TyreForce.x = MainForce * pStbd->LegPos / (pPort->LegPos + pStbd->LegPos);
			pPort->TyreForce.z = pPort->GroundForce.y * pPort->RollRes;
			pStbd->TyreForce.z = pStbd->GroundForce.y * pStbd->RollRes;
			if(LeftWheelBrake)
				pPort->TyreForce.z += pPort->CBrake;
			if(RightWheelBrake)
				pStbd->TyreForce.z += pStbd->CBrake;

			if(GroundVel.z > 0)
			{
				pPort->TyreForce.z *= -1;
				pStbd->TyreForce.z *= -1;
			}
			MODLIMIT(pPort->TyreForce.x, pPort->GroundForce.y * pPort->CFriction);
			MODLIMIT(pPort->TyreForce.z, pPort->GroundForce.y * pPort->CFriction);
			MODLIMIT(pStbd->TyreForce.x, pStbd->GroundForce.y * pStbd->CFriction);
			MODLIMIT(pStbd->TyreForce.z, pStbd->GroundForce.y * pStbd->CFriction);
			MODLIMIT(pTail->TyreForce.x, pTail->GroundForce.y * pTail->CFriction);
			MODLIMIT(pTail->TyreForce.z, pTail->GroundForce.y * pTail->CFriction);

			FP deltaforce = (pPort->TyreForce.z + pStbd->TyreForce.z + pTail->TyreForce.z);
			deltaforce /= (-Mass * GroundVel.z / MODEL_DT - forcez);
			
			if(deltaforce > 1.0)
			{
				deltaforce = 1.0 / deltaforce;
				pPort->TyreForce.z *= deltaforce;
				pStbd->TyreForce.z *= deltaforce;
				pTail->TyreForce.z *= deltaforce;
			}
		}

		for(pGear = GearList; pGear; pGear = pGear->List.NextItem())
		{
			RotateVec2D(pGear->TyreForce.x, pGear->TyreForce.z, -fHdg);
			pGear->TyreForce.y += pGear->GroundForce.y;
			TnsAxs(pGear->TyreForce, pGear->TyreForce, Ori);
			pGear->TyreForce.y = pGear->LegForce.y;
		}
	}


	if((!Takenoff) && (TotalReaction <= 0) && (Speed > 40))	
	{
		HandBrakeOn = FALSE;
		Takenoff	= TRUE;	
		Landed		= FALSE;
		Exitted		= FALSE;
		return;
	}

	if((!Landed) && (Takenoff) && (Speed < 10))
	{
		itemptr NearestAF;
		int AFRange = -1;

		int EnemyColour = NAT_ALIGN;
		if (ControlledAC->nationality==NAT_BLUE) EnemyColour = NAT_RED;
		if (ControlledAC->nationality==NAT_RED)  EnemyColour = NAT_BLUE;

		SWord i = 0;
		
		Landed   = TRUE;
		Takenoff = FALSE;	
	}
	
}

void	Model::ResetGearPos(bool	gearBlocked)
{
	if (this)
	{
		for (PAERODEVICE p=DeviceList;p;p=p->List.NextItem())
		{
			if (!gearBlocked || (p->Type != AeroDevice::DT_GEAR))
			{
				p->Val = 0;
				p->Attractor = 0;
				p->OldAttractor = 0;
				p->ReqVal = 0;
			}
		}
	}
}

void Model::CheckGearPos (AirStrucPtr const ControlledAC)
{
	if(GearList == NULL) return;
	if(!GearTouched) return;

	PGEAR pGear = GearList;

	while (pGear != NULL)
	{
		FCRD wpos1;
		FCRDlong WPos1;
		TnsPnt (pGear->pos1, wpos1, Ori);
		WPos1.x = wpos1.x;
		WPos1.y = wpos1.y;
		WPos1.z = wpos1.z;

		AddVec (WPos1, WPos1, Pos);

		COORDS3D iwpos1;
		iwpos1.X = WPos1.x;
		iwpos1.Y = WPos1.y;
		if(iwpos1.Y > 5000)	iwpos1.Y -= 5000;
		else				iwpos1.Y =  0;
		iwpos1.Z = WPos1.z;

		FP g1 = _Collide.GroundAltitude (iwpos1);
		if(g1 > WPos1.y)
		{
			Pos.y += (g1 - WPos1.y);
		}

		pGear = pGear->List.NextItem();
	}
}

void Gear::CalcLegForce_Reaction (AirStrucPtr const ControlledAC, UByte* Texture)
{
	AircraftAnimData*	adptr = (AircraftAnimData*) ControlledAC->Anim;
	if(		((Ident == PORT) && (adptr->LEFTWHEEL	== BS_DEAD))
		||	((Ident == STBD) && (adptr->RIGHTWHEEL	== BS_DEAD)) )
	{
		Touched = FALSE;
		LegPos = 0;
		OldLegPos = 0;
		NullVec(LegForce);
		NullVec(TyreForce);
		NullVec(GroundForce);
		return;
	}
	if(CalcIntL(Texture) )
	{
		OldLegPos = LegPos;
		LegPos = IntL;

		if ( IsWater(*Texture) )
			LegPos = 0;

		if((LegPos > 0) && (Save_Data.gamedifficulty[GD_GROUNDCOLLISIONS]) && (IsRaised(*Texture)))
		{
			Manual_Pilot.DeathSequenceOverrideDiary(ControlledAC, AUTO_CRASHTUMBLE);
			Trans_Obj.View_Object->SetToDeathView(DEATH_SKID);
		}

		if(LegPos <= 0)
		{
			Touched = FALSE;
			LegPos = 0;
			OldLegPos = 0;
			NullVec(LegForce);
			NullVec(TyreForce);
			NullVec(GroundForce);
			return;
		}

		if( ((LegPos > 0) && (LegPos < 1)) || (OldLegPos == 1) )
		{
			FP Force = CStiffness * LegPos + CDamping * (LegPos - OldLegPos) / MODEL_DT;
			if(Force < 0)
			{
				Touched = FALSE;
				LegPos = OldLegPos * CDamping / (CDamping + CStiffness * MODEL_DT);
				NullVec(LegForce);
				NullVec(GroundForce);
				return;
			}
			else
			{
				Touched = TRUE;
				pModel->GearTouched = TRUE;

				LegForce.x = Force * LegVec.x / LegLength;
				LegForce.y = Force * LegVec.y / LegLength;
				LegForce.z = Force * LegVec.z / LegLength;

				TnsPnt(LegForce, GroundForce, pModel->Ori);
				return;
			}
		}

		if( (LegPos >= 1)  )
		{
			_Miles.PlaySample(FIL_SFX_DROP_BOMB);
			Touched = TRUE;
			pModel->GearTouched = TRUE;
			LegPos = 1;
			OldLegPos = 1;

			FCRD GearRotVel;
			FCRD GearVel;
			
			CPrd(GearRotVel, pos1, pModel->RotVel);
			TnsPnt(GearRotVel, GearRotVel, pModel->Ori);
			AddVec(GearVel, pModel->Vel, GearRotVel);

			if(GearVel.y < 0)
			{
				FP ReqAcc = -GearVel.y / MODEL_DT;

				GroundForce.x = 0;
				GroundForce.y = 1;
				GroundForce.z = 0;
				TnsAxs(GroundForce, LegForce, pModel->Ori);
				
				FCRD moment, acRotAcc, LocalAcc;
				CPrd(moment, LegForce, pos1);
				acRotAcc.x = moment.x / pModel->RotInertia.x;
				acRotAcc.y = moment.y / pModel->RotInertia.y;
				acRotAcc.z = moment.z / pModel->RotInertia.z;
	
				CPrd(LocalAcc, pos1, acRotAcc);
				
				LocalAcc.x += LegForce.x / pModel->Mass;
				LocalAcc.y += LegForce.y / pModel->Mass;
				LocalAcc.z += LegForce.z / pModel->Mass;
	
				TnsPnt(LocalAcc, LocalAcc, pModel->Ori);
	
				FP ForceFactor = ReqAcc / LocalAcc.y;
				GroundForce.y = 0;
	
				pModel->Vel.y += ForceFactor / pModel->Mass * MODEL_DT;
	
				pModel->RotVel.x += ForceFactor * acRotAcc.x * MODEL_DT;
				pModel->RotVel.y += ForceFactor * acRotAcc.y * MODEL_DT;
				pModel->RotVel.z += ForceFactor * acRotAcc.z * MODEL_DT;
	
				CPrd(GearRotVel, pos1, pModel->RotVel);
				TnsPnt(GearRotVel, GearRotVel, pModel->Ori);
				AddVec(GearVel, pModel->Vel, GearRotVel);
			}
			
			NullVec(GroundForce);

			AircraftAnimData*	adptr = (AircraftAnimData*) ControlledAC->Anim;

#define DamageRollRes 2

			if(RollRes < DamageRollRes)
				if(		((Ident == PORT) && (adptr->LEFTWHEEL > BS_DAMLV2))
					||	((Ident == STBD) && (adptr->RIGHTWHEEL > BS_DAMLV2)) )
				{
					RollRes		= DamageRollRes;
					CFriction	= 1000;
					_Miles.PlayOnce(FIL_SFX_METAL_SNAP,ControlledAC);					
				}

			return;
		}
	}

	else
	{
		LegPos = 0;
		NullVec(LegForce);
		NullVec(TyreForce);
		NullVec(GroundForce);
	}
}

void Gear::CalcTyreSideForce (AirStrucPtr const ControlledAC, FP TotalReaction, FP forcex, UByte Texture)
{
	if(GroundForce.y <= 0)
	{
		NullVec(GroundForce);
		NullVec(TyreForce);
		return;
	}

	FP MaxSideForce = GroundForce.y * CFriction;

	FCRD WheelVel;
	CPrd(WheelVel, WheelPos, pModel->RotVel);

	TnsPnt(WheelVel, WheelVel, pModel->Ori);

	AddVec(WheelVel, WheelVel, pModel->Vel);

	FP angle = ControlledAC->fly.pModel->fHdg;
	
	SWord FSteering = pModel->Rudder;
	if(Save_Data.flightdifficulty[FD_SLIPSTREAMEFFECTS])
		FSteering -= pModel->SlipstreamRudder;
	if (Ident == NOSE) angle += FSteering * pModel->ACMModel.SteerRatio;
	if (Ident == TAIL) angle -= FSteering * pModel->ACMModel.SteerRatio;

	RotateVec2D (WheelVel.x, WheelVel.z, angle);

	FP brake = 0;
	if( ((pModel->LeftWheelBrake)  && (Ident == PORT)) || ((pModel->RightWheelBrake) && (Ident == STBD)) )
		brake = CBrake;

	if( ((Ident == NOSE) || (Ident == TAIL)) && (pModel->LeftWheelBrake != pModel->RightWheelBrake) )
	{
		if(WheelVel.x > 0) 
		{
			WheelVel.x -= 0.0875 * WheelVel.z;
			if(WheelVel.x < 0) WheelVel.x = 0;
		}
		else
		{
			WheelVel.x += 0.0875 * WheelVel.z;
			if(WheelVel.x > 0) WheelVel.x = 0;
		}
	}

	FP xReqAcc	= -WheelVel.x / MODEL_DT - forcex / pModel->Mass;
	FP xAcc1	= 1 / pModel->Mass;
	FP yRotAcc	= WheelPos.z / pModel->RotInertia.y;
	FP zRotAcc	= WheelPos.y / pModel->RotInertia.z;
	FP xAcc		= WheelPos.y * zRotAcc + WheelPos.z * yRotAcc + xAcc1;
	
	GroundForce.x = xReqAcc / xAcc * GroundForce.y / TotalReaction;

	if(WheelVel.z > 0)	GroundForce.z = -RollRes * GroundForce.y - brake;
	else				GroundForce.z =  RollRes * GroundForce.y + brake;

	FP DeltaV = TotalReaction / GroundForce.y * GroundForce.z / pModel->Mass * MODEL_DT;
	if( (WheelVel.z > 0) && (-DeltaV > WheelVel.z) )
		GroundForce.z *= -WheelVel.z / DeltaV;
	if( (WheelVel.z < 0) && (DeltaV > -WheelVel.z) )
		GroundForce.z *= -WheelVel.z / DeltaV;

	TyreForce.x = GroundForce.x;
	TyreForce.y = GroundForce.y;
	TyreForce.z = GroundForce.z;

	FP OldForceX = TyreForce.x;
	FP OldForceZ = TyreForce.z;

	MODLIMIT(TyreForce.x, MaxSideForce);
	MODLIMIT(TyreForce.z, MaxSideForce);

	if((TyreForce.x != OldForceX) || (TyreForce.z != OldForceZ))
		pModel->GearSkid = TRUE;

	FCRD temp = TyreForce;
	FP sinang = FSin(pModel->fRoll);
	FP cosang = FCos(pModel->fRoll);
	
	TyreForce.x = temp.x * cosang - temp.y * sinang;
	TyreForce.y = temp.y * cosang + temp.x * sinang;
	TyreForce.z = temp.z;

	temp = TyreForce;
	sinang = FSin(pModel->fPitch);
	cosang = FCos(pModel->fPitch);

	TyreForce.x = temp.x;
	TyreForce.y = temp.y * cosang - temp.z * sinang;
	TyreForce.z = temp.z * cosang + temp.y * sinang;

	if(Save_Data.gamedifficulty[GD_GROUNDCOLLISIONS])
	{
		FP AbsVelx = WheelVel.x;
		if(AbsVelx < 0) AbsVelx *= -1;
		FP AbsVelz = WheelVel.z;
		if(AbsVelz < 0) AbsVelz *= -1;
		if(AbsVelz > AbsVelx) AbsVelx = AbsVelz;

		FP MaxVelY = 10;

		FP MaxVel = 0;
		switch(Texture & AT_MASK)
		{
		case AT_darkGrass:
		case AT_midGrass:
		case AT_lightGrass:
		case AT_garden:
		case AT_golfCourse:
		case AT_spread1:
		case AT_spread2:
		case AT_spread3:
		case AT_spread4:
		case AT_spread5:
		{
			MaxVel = 150;
			break;
		}
		case AT_field1:
		case AT_field2:
		case AT_field3:
		case AT_field4:
		case AT_field5:
		{
			MaxVel = 75;
			break;
		}
		case AT_rough:
		case AT_roughGrass:
		case AT_patchyGrass:
		case AT_sand:
		{
			MaxVel = 50;
			break;
		}
		break;
		}

		AircraftAnimData*	adptr = (AircraftAnimData*) ControlledAC->Anim;
		switch(Ident)
		{
			case PORT:
			{
				MaxVel *= 1 - (FP)adptr->LEFTWHEEL / (FP)BS_DEAD;
				MaxVelY *= 1 - (FP)adptr->LEFTWHEEL / (FP)BS_DEAD;
				break;
			}
			case STBD:
			{
				MaxVel *= 1 - (FP)adptr->RIGHTWHEEL / (FP)BS_DEAD;
				MaxVelY *= 1 - (FP)adptr->RIGHTWHEEL / (FP)BS_DEAD;
				break;
			}
		}

		if( (RollRes < DamageRollRes) && ((AbsVelx > MaxVel) || (-WheelVel.y > MaxVelY)) )
		{
			RollRes		= DamageRollRes;
			CFriction	= 1000;
			_Miles.PlayOnce(FIL_SFX_METAL_SNAP,ControlledAC);					
		}
	}

#ifdef PRINT_GEAR_FORCES
	switch(Ident)
	{
		case NOSE:
			PrintVar(20,  2, "Pos:    %.3f ", LegPos);
			PrintVar(20,  3, "Vel_X   %.2f ", WheelVel.x);
			PrintVar(20,  4, "Vel_Z   %.2f ", WheelVel.z);
			PrintVar(20,  5, "Force_X %.0f ", TyreForce.x);
			PrintVar(20,  6, "Force_Y %.0f ", TyreForce.y);
			PrintVar(20,  7, "Force_Z %.0f ", TyreForce.z);
			break;		   

		case PORT:
			PrintVar(10,  9, "Pos:    %.3f ", LegPos);
			PrintVar(10, 10, "Vel_X   %.2f ", WheelVel.x);
			PrintVar(10, 11, "Vel_Z   %.2f ", WheelVel.z);
			PrintVar(10, 12, "Force_X %.0f ", TyreForce.x);
			PrintVar(10, 13, "Force_Y %.0f ", TyreForce.y);
			PrintVar(10, 14, "Force_Z %.0f ", TyreForce.z);
			break;

		case STBD:
			PrintVar(30,  9, "Pos:    %.3f ", LegPos);
			PrintVar(30, 10, "Vel_X   %.2f ", WheelVel.x);
			PrintVar(30, 11, "Vel_Z   %.2f ", WheelVel.z);
			PrintVar(30, 12, "Force_X %.0f ", TyreForce.x);
			PrintVar(30, 13, "Force_Y %.0f ", TyreForce.y);
			PrintVar(30, 14, "Force_Z %.0f ", TyreForce.z);
			break;

		case TAIL:
			PrintVar(20, 16, "Pos:    %.3f ", LegPos);
			PrintVar(20, 17, "Vel_X   %.2f ", WheelVel.x);
			PrintVar(20, 18, "Vel_Z   %.2f ", WheelVel.z);
			PrintVar(20, 19, "Force_X %.0f ", TyreForce.x);
			PrintVar(20, 20, "Force_Y %.0f ", TyreForce.y);
			PrintVar(20, 21, "Force_Z %.0f ", TyreForce.z);
			break;
	}
#endif

}


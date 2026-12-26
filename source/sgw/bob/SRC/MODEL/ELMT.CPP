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
#include "RANGES.H"
#include "MYANGLES.H"
#include "PLANETYP.H"
#include "COLLIDED.H"
#include "MYTIME.H"
#include "MYERROR.H"
#include "MONOTXT.H"
#include "SAVEGAME.H"
#include "REPLAY.H"

#define	CylinderCD 0.75
#define EasyModel 0
#define IsPlayer  (Manual_Pilot.ControlledAC2 == ControlledAC)

#if defined(BOB_LINUX)
static double bob_fm_cdo_scale(PMODEL pm)
{ static double sc[3] = {1.0, 1.0, 1.0}; static int init = 0;
  if (!init) { init = 1; if (getenv("BOB_FM_FULL_OLD")) sc[0] = sc[1] = sc[2] = 1.0; else if (const char* e = getenv("BOB_FM_FULL_CDO")) sscanf(e, "%lf,%lf,%lf", &sc[0], &sc[1], &sc[2]); }
  return (pm->Type == AT_SPITFIRE) ? sc[0] : (pm->Type == AT_HURRICANE) ? sc[1] : (pm->Type == AT_BF109) ? sc[2] : 1.0; }
#else
static inline double bob_fm_cdo_scale(PMODEL) { return 1.0; }
#endif
void MainPlane::Process (AirStrucPtr const ControlledAC)
{
	Bool BUFFET_ON = TRUE;

	FILE* fp;

	if(!(pModel->FrameCount & EVERY8cs) || (pModel->FirstCycle) )
	{
		if(pCompCd0Curve != NULL) fCd0Mach = pCompCd0Curve->GetValue (pModel->Inst.I_MachNo);
		if(pCompKCurve != NULL)   fKMach   = pCompKCurve->GetValue (pModel->Inst.I_MachNo);
	
		FP _buffetM0 = buffetM0;
		FP _buffetM1 = buffetM1;
		if(Save_Data.flightdifficulty[FD_POWERBOOST])
		{
			_buffetM0 *= 1.414213562;
			_buffetM1 *= 1.414213562;
		}

		BuffetAoaMin = pModel->Inst.I_MachNo / _buffetM0;
		BuffetAoaMin = BuffetAoaMin * BuffetAoaMin * BuffetAoaMin * BuffetAoaMin;
		BuffetAoaMin = buffetAoa0 * (1 - BuffetAoaMin);
		if(BuffetAoaMin < 0) BuffetAoaMin = 0;
		
		BuffetAoaMax = pModel->Inst.I_MachNo / _buffetM1;
		BuffetAoaMax = BuffetAoaMax * BuffetAoaMax * BuffetAoaMax * BuffetAoaMax;
		BuffetAoaMax = buffetAoa1 * (1 - BuffetAoaMax);
		if(BuffetAoaMax < 0) BuffetAoaMax = 0;

	}

	for(SWord wing = 0; wing < 2; wing++)
		for(SWord section = 0; section < 2; section++)
		{
			Bool TIP_STALL = FALSE;
			FCRD Vel;
			FCRD AirVelAc;
			FCRD AirVelEl;
			FP	 airspeed;
			FP	 Aoa;
			FP	 Cl, Cd, Cmx, Cmy, Cmz;
			FP	 dAoa, dCl, dCd, dCm;
			FP	 DynPressSF;
			FP	 fMasking;
			FP	 lift, drag, momX, momY, momZ;	
			FCRD Lift, Drag, Mom;

			CPrd(Vel, Pos[wing][section], pModel->RotVel);
			SubVec(AirVelAc, pModel->AirVel, Vel);

			FP MomentSlipstream = 0;

			if((IsPlayer) && (Save_Data.flightdifficulty [FD_SLIPSTREAMEFFECTS]) && (pSlipThrustPoint[wing] != NULL) && (section == 0) )
				if(pSlipThrustPoint[wing]->pEngine->Type == ET_PISTON)
				{
					MomentSlipstream  = 223.4 * 0.5 * pModel->AmbDensity * pSlipThrustPoint[wing]->pEngine->SlipVel * wArea[section];
					MomentSlipstream *= wSpan[section] * pSlipThrustPoint[wing]->pEngine->SlipRot;
					MomentSlipstream *= pSlipThrustPoint[wing]->pEngine->RotateDirection;

					FP slip_fact = pSlipThrustPoint[wing]->pEngine->PropVel / pSlipThrustPoint[wing]->pEngine->SlipVel;
					if(slip_fact < 0)	slip_fact = 1;
					FP slip_area = 0.01 * FP(AmountInSlipstream) * FSqrt(slip_fact);
					if(slip_area > 1)	slip_area = 1;

					MomentSlipstream *= slip_area * slip_area;

					AirVelAc.z = slip_area * -pSlipThrustPoint[wing]->pEngine->SlipVel + (1 - slip_area) * AirVelAc.z;
				}

			TnsAxs(AirVelAc, AirVelEl, Ori[wing][section]);

			airspeed = VecLen  (AirVelEl);
			FP AirVelHori = VecLen2D(AirVelEl.x, AirVelEl.z);
			if(AirVelEl.z > 0) AirVelHori *= -1;
			Aoa		 = AngleSign( CalcAngle(AirVelHori, AirVelEl.y) );	

			Cl = Cd = Cmx = Cmy = Cmz = 0.0;
			dAoa = dCl = dCd = dCm    = 0.0;

			if(section == 0)
			{
				dAoa = pModel->DeltaAlpha;
				dCl  = pModel->DeltaCl;
				dCd  = pModel->DeltaCd;
				dCm  = pModel->DeltaCm;
			}

			else if ((pNewCtrls != NULL) && (!TIP_STALL))
				{
					if (wing == 0) pNewCtrls->Process(dAoa, dCl, TRUE);
					if (wing == 1) pNewCtrls->Process(dAoa, dCl, FALSE);
					
					if(Aoa * dAoa < 0)
					{
						FP factor = Aoa;
						if(factor < 0) factor *= -1;

						for(;;)
						{
							if(factor < Degs2Rads(15) )
							{
								factor = 1;
								break;
							}
							if(factor > Degs2Rads(22.5) )
							{
								factor = 0;
								break;
							}
							factor = (factor - Degs2Rads(15) ) / Degs2Rads(22.5 - 15);
							factor = 1 - factor * factor;
							break;
						}
						dAoa *= factor;
						dCl  *= factor;
					}
				}

			if(TIP_STALL)
			{
				dAoa = 0;
				dCl  = 0;
				dCm  = 0;
			}


			if(AirVelEl.z > 0) 
			{
				dAoa *= -1;
				dCl	  =  0;
				dCm	  =  0;
			}
			Aoa += dAoa;

			if(pClCurve != NULL)	Cl = pClCurve->GetValue(Aoa);
			Cl += dCl;

			if((Aoa > AoaMin) && (Aoa < AoaMax))
				Cd = Cdo * fCd0Mach * bob_fm_cdo_scale(pModel) + (k * Cl * Cl) * fKMach;
			else
			{
				if(pCdCurve != NULL)
				{
					Cd = pCdCurve->GetValue(Aoa);
					FP KCl2 = Cd - Cdo;
					Cd = Cdo * fCd0Mach + KCl2 * fKMach;
				}
			}
			Cd += dCd;

			if(pCmCurve != NULL)	Cmx = pCmCurve->GetValue(Aoa);
			Cmx += dCm;
			
			if(TIP_STALL)
			{
				Cl *= 0.8;
				Cd *= 1.1;
			}

			FP AbsAoa = Aoa;
			if(AbsAoa < 0) AbsAoa *= -1;

			FP BuffetIntensity = 0.0;	
		
			if ( (!pModel->bACM) && (BUFFET_ON) )
				if(AbsAoa < BuffetAoaMin)		BuffetIntensity = 0.0;
				else if(AbsAoa > BuffetAoaMax) 	BuffetIntensity = 1.0;
				else 
					BuffetIntensity = (AbsAoa - BuffetAoaMin) / (BuffetAoaMax - BuffetAoaMin);

			pModel->TotalBuffet += BuffetIntensity;




			FCRD ExtraDamping;
			NullVec(ExtraDamping);

			if(IsPlayer)
			{
				if((EasyModel) || (Key_Tests.KeyHeld3d (SPINRECOVERY)))
				{
					ExtraDamping.x += -5.0;
					ExtraDamping.y += -0.5;
					ExtraDamping.z += -0.5;
				}
			}

			if(airspeed > 0)
			{
				FP One_Over_2v = 1 / (2 * airspeed);
				Cmx += (dCMdq + ExtraDamping.x) * pModel->RotVel.x * Chord * One_Over_2v;
				Cmy  = (dCMdr + ExtraDamping.y) * pModel->RotVel.y * Span  * One_Over_2v;
				Cmz  = (dCMdp + ExtraDamping.z) * pModel->RotVel.z * Span  * One_Over_2v;
			}

			if(pModel->Pos.y - pModel->GroundHeight < 2000)
			{
				FP HeightAboveGround  =  pModel->Pos.y - pModel->GroundHeight;
				HeightAboveGround *= 0.01;
				FP GroundEffectFactor =  0.56142 - 0.056142 * HeightAboveGround 
										 + 0.00140355 * HeightAboveGround * HeightAboveGround;
				GroundEffectFactor    /= 2.5 + HeightAboveGround;
				Cl *= 1 + GroundEffectFactor;
			}


			if(section == 0)
				DownWashAng[wing] = 2 * Cl / (FPIE * (FP)Span / (FP)Chord);

			DynPressSF = 0.5 * pModel->AmbDensity * airspeed * airspeed * wArea[section];
			lift = Cl * DynPressSF;
			drag = Cd * DynPressSF;
			momX = Cmx * DynPressSF * wChord[section];
			momY = Cmy * DynPressSF * wSpan[section];
			momZ = Cmz * DynPressSF * wSpan[section];
			momZ += MomentSlipstream;

			AircraftAnimData*	adptr;
			adptr = (AircraftAnimData *)ControlledAC->Anim;

			FP fDamage = 0;
			if( (wing == 0) && (section == 0) )	fDamage = adptr->RIGHTWINGIN;
			if( (wing == 0) && (section == 1) )	fDamage = adptr->RIGHTWINGOUT;
			if( (wing == 1) && (section == 0) )	fDamage = adptr->LEFTWINGIN;
			if( (wing == 1) && (section == 1) )	fDamage = adptr->LEFTWINGOUT;
	
			if(fDamage == BS_DEAD) 
			{
				lift = 0;
				drag = 0;
				momX = 0;
				momY = 0;
				momZ = 0;
			} 
			else if(fDamage)
			{
				fDamage =  fDamage / 256;
				lift    *= 1 - fDamage;
				drag    *= 1 + fDamage;
				momX    *= 1 - fDamage;
				momY    *= 1 - fDamage;
				momZ    *= 1 - fDamage;
			}

			CPrd(Lift, AirVelAc, Ori[wing][section].y);
			CPrd(Lift, Lift, AirVelAc);
			NrmVec(Lift, Lift);

			Lift.x *= lift;
			Lift.y *= lift;
			Lift.z *= lift;
			NrmVec(AirVelAc, Drag);

			Drag.x *= drag;
			Drag.y *= drag;
			Drag.z *= drag;

			AddVec(eForce[wing][section], Lift, Drag);

			Mom.x = momX;
			Mom.y = momY;
			Mom.z = momZ;

			TnsPnt(Mom, eMoment[wing][section], Ori[wing][section]);

			aoa[wing][section] = Aoa;
		}

	pModel->Spinning = FALSE;

	if(!EasyModel)
		if(		((aoa[0][0] > 0.3054) && (aoa[1][0] < 0.3054) && (pModel->RotVel.y > 0.0025))
			||	((aoa[0][0] < 0.3054) && (aoa[1][0] > 0.3054) && (pModel->RotVel.y < -0.0025))	)
			pModel->Spinning = TRUE;

}

void Surface::Process (AirStrucPtr const ControlledAC)
{
	FCRD Vel;
	FCRD AirVel;
	FCRD AcAirVel;

	FP Cl,Cd;
	FP aoa;

	FCRD Lift;
	FCRD Drag;
 
	CPrd (Vel, Pos, pModel->RotVel);

	FCRD localairvec;

	localairvec.x = pModel->AirVel.x;
	localairvec.y = pModel->AirVel.y;
	localairvec.z = pModel->AirVel.z;

	if(pModel->MainPlaneList != NULL)
	{
		if(Pos.x > 0) localairvec.y += localairvec.z * pModel->MainPlaneList->DownWashAng[0];
		if(Pos.x < 0) localairvec.y += localairvec.z * pModel->MainPlaneList->DownWashAng[1];
	}

	SubVec (AcAirVel, localairvec, Vel);

	FP MomentSlipstream = 0;
	if( (Save_Data.flightdifficulty [FD_SLIPSTREAMEFFECTS]) && (pSlipThrustPoint != NULL) )
		for(;;)
		{
			if(pSlipThrustPoint->pEngine->Type != ET_PISTON) break;
			
			FCRD dist;
			FCRD SlipstreamVel;
			FCRD SlipstreamRot;	
	
			SubVec(dist, Pos, pSlipThrustPoint->Pos);	

			SlipstreamRot.x = 0;
			SlipstreamRot.y = 0;
			SlipstreamRot.z = pSlipThrustPoint->pEngine->SlipRot;	
			SlipstreamRot.z *= pSlipThrustPoint->pEngine->RotateDirection;	

			CPrd (SlipstreamVel, dist, SlipstreamRot);
			SlipstreamVel.z = -pSlipThrustPoint->pEngine->SlipVel;

			FP slip_fact = 0;
			if(pSlipThrustPoint->pEngine->SlipVel > 0)
				slip_fact = pSlipThrustPoint->pEngine->PropVel / pSlipThrustPoint->pEngine->SlipVel;
			
			FP slip_area = 0;
			if(slip_fact > 0)
				slip_area = 0.01 * AmountInSlipstream * FSqrt(slip_fact);
			if(slip_area > 1) slip_area = 1;
			
			SlipstreamVel.x *= 1;
			SlipstreamVel.y *= 1;
			AcAirVel.x += slip_area * SlipstreamVel.x;
			AcAirVel.y += slip_area * SlipstreamVel.y;
			AcAirVel.z =  slip_area * SlipstreamVel.z + (1 - slip_area) * AcAirVel.z;

			MomentSlipstream  = 149.0 * 0.5 * pModel->AmbDensity * pSlipThrustPoint->pEngine->SlipVel * Area;
			MomentSlipstream *= Span * pSlipThrustPoint->pEngine->SlipRot;
			MomentSlipstream *= pSlipThrustPoint->pEngine->RotateDirection;

			MomentSlipstream *= slip_area * slip_area;

			break;
		}

	TnsAxs (AcAirVel, AirVel, Ori);

	FCRD LocalRotVel;
	TnsAxs(pModel->RotVel, LocalRotVel, Ori);

	FP airspeed;


	airspeed = VecLen(AirVel);
	FP AirVelHori = VecLen2D(AirVel.z, AirVel.x);
	if(AirVel.z > 0) AirVelHori *= -1;
	aoa = AngleSign( CalcAngle( AirVelHori, AirVel.y) );

	Cl = Cd = 0.0;

	FP dCl  = 0.0;
	FP dAoa = 0.0;

	if(pNewCtrls != NULL)
		pNewCtrls->Process (dAoa, dCl, FALSE);

	if(AirVel.z > 0) 
	{
		dAoa *= -1;
		dCl   =  0;
	}

	aoa += dAoa;

	if (pClCurve != NULL)  Cl = pClCurve->GetValue (aoa);

	Cl += dCl;

	if (pCdCurve != NULL)  Cd = pCdCurve->GetValue (aoa);

	FP fMasking = 1.0;
	if(MaskAngle != 0.0)
	{
		FP sideslip = CalcAngle(-AirVel.z, -AirVel.x);
		sideslip = AngleSign(sideslip);
		fMasking = sideslip / MaskAngle;
		MODMAXMIN(fMasking, 0, 1);
		if(fMasking > 0)
			fMasking = 1 - MaskArea * 0.01 * fMasking;
		else fMasking = 1.0;
	}

	FP dynpres = 0.5 * pModel->AmbDensity * airspeed * airspeed;

	FP lift   = Cl * dynpres * Area;
	FP drag   = Cd * dynpres * Area;

	AircraftAnimData*	adptr;
	adptr = (AircraftAnimData *)ControlledAC->Anim;

	FP fDamage = 0;
	if((Desc == SD_FIN)	&& (Pos.x > 0))	fDamage = adptr->FINRIGHT;
	else if (Desc == SD_FIN)				fDamage = adptr->FINLEFT;
	if(Desc == SD_TAILPLANE)			fDamage = adptr->TAIL;

	if(fDamage == BS_DEAD) 
	{
		lift = 0;
		drag = 0;
	} 
	else if(fDamage)
	{
		fDamage =  fDamage / 512;
		lift    *= 1 - fDamage;
		drag    *= 1 + fDamage;
	}

	CPrd(Lift, AcAirVel, Ori.y);
	CPrd(Lift, Lift, AcAirVel);
	NrmVec(Lift, Lift);

	Lift.x *= lift;
	Lift.y *= lift;
	Lift.z *= lift;

	NrmVec (AcAirVel, Drag);
	Drag.x *= drag;
	Drag.y *= drag;
	Drag.z *= drag;
	

	Force.x = Lift.x + Drag.x;
	Force.y = Lift.y + Drag.y;
	Force.z = Lift.z + Drag.z;

	Moment.x = 0;
	Moment.y = 0;
	Moment.z = MomentSlipstream;

	TnsPnt(Moment, Moment, Ori);

}

void Cylinder::Process (AirStrucPtr const ControlledAC)
{
	FCRD Vel;
	CPrd(Vel, Pos, pModel->RotVel);
	FCRD AirVelAC, AirVelEl;
	SubVec (AirVelAC, pModel->AirVel, Vel);

	TnsAxs(AirVelAC, AirVelEl, Ori);

	FP airspeed = VecLen (AirVelEl);
	
	FP HalfRhoLCd = 0.5 * pModel->AmbDensity * Length * CylinderCD * airspeed; 

	Force.x = HalfRhoLCd * DiameterY * AirVelEl.x;

	Force.y = HalfRhoLCd * DiameterX * AirVelEl.y;
	
	Force.z = 0;

	TnsPnt(Force, Force, Ori);
}

void ThrustPoint::Process ()
{
	switch (Type)
	{
		case TT_JET:
			Force.x = Vec.x * pEngine->Thrust;
			Force.y = Vec.y * pEngine->Thrust;
			Force.z = Vec.z * pEngine->Thrust;
			NullVec (Moment);
			break;

		case TT_PROP:
			Force.x = Vec.x * pEngine->Thrust;
			Force.y = Vec.y * pEngine->Thrust;
			Force.z = Vec.z * pEngine->Thrust;
			if( (Save_Data.flightdifficulty [FD_SLIPSTREAMEFFECTS]) && (pEngine->Type == ET_PISTON) )
			{
				Moment.x = Vec.x * pEngine->Torque;
				Moment.y = Vec.y * pEngine->Torque;
				Moment.z = Vec.z * pEngine->Torque;

				AddVec(Moment, Moment, pEngine->moment);
			}
 			else
				NullVec (Moment);
			break;
	}
}



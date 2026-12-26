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

#if defined(BOB_LINUX)
bool bob_fm_fbench_immune(void*);
#endif
#include <stdio.h>
#include <string.h>
#include <stdlib.h>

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

Engine::Engine (PMODEL pmodel,
				ENGINE_TYPE type,
				FP		t100,
				FP		rpm100,
				FP		oneovermoi,
				PCURVE	machfact,
				PCURVE	thrustrpm,
				PCURVE	windmilldrag,
				PCURVE	windmillrpm)
{

}

Engine::Engine (PMODEL pmodel, ENGINE_TYPE type)
{

	NullThis ();

	pModel = pmodel;
	Type = type;

	FP ACspeed = VecLen(pModel->Vel);
	if(ACspeed < 10) ACspeed = 10;
	PropVel = ACspeed;
	SlipVel = ACspeed;
	SlipRot = 0;
	PropInc = 44;

	Magnetos     = 0;
	Temperature  = 0;
	FuelInPipes  = 0;
	StarterSpeed = 0;
	Priming		 = 0;
	Starting	 = false;

	List.Attach (&pModel->EngineList, this);

}

void Engine::NullThis ()
{
	ULong n = sizeof(Engine);
	for (UByte* p=(UByte*)this;n;n--,p++) {	*p = 0;	}
}

Engine::~Engine ()
{

	List.Detach (this);

}

void Engine::ProcessPistonEngine (AirStrucPtr const ControlledAC)
{
	AircraftAnimData* adptr = (AircraftAnimData *)ControlledAC->Anim;
	SWord iDamage = 255 - (255 - UWord(adptr->ENGINELEFT)) * (255 - UWord(adptr->FRONT)) / 255;
	if(pThrustPoint->Pos.x > 0)
		iDamage = adptr->ENGINERIGHT;
	
	FP MaxSpeed = 2 * Rpm100 * 0.001047197;
	if(iDamage == 254)
		MaxSpeed = 0;
	FP fDamage = 1.0 - FP(iDamage) * (1.0 / 255.0);
		
	if (Speed > MaxSpeed) Speed = MaxSpeed;	

	FP EngRPM    = Speed * 954.9296586;
	FP PropSpeed = Speed * GearRatio;
	FP PropSwirl = SlipRot * 0.5;

	const FP BladeFract = 0.60;

	FCRD Vel;
	CPrd(Vel, pThrustPoint->Pos, pModel->RotVel);
	Vel.z -= pModel->AirVel.z;
	
	FP PropAirVel = BladeFract * (PropSpeed - PropSwirl) * BladeRadius;
	FP InflowAng = CalcAngle (PropAirVel, PropVel);

	if((!Save_Data.flightdifficulty [FD_PROPPITCH]) || (ControlledAC != Persons2::PlayerSeenAC))
	{
		switch(PropType)
		{
			case PT_FIXED:
				break;

			case PT_2PITCH:
				if(EngRPM > 1.15 * Rpm100)
					PropSetting = 0;
				if(EngRPM < 0.7 * Rpm100)
					PropSetting = 1;
				break;

			case PT_VARIABLE:
				PropSetting = 1.0 - 1.15 * ControlledAC->vel_ / ControlledAC->classtype->maxvel;
				MODMAXMIN(PropSetting, 0.01, 1);
				break;

			case PT_CONSTSPEED:
				if(ThrottleSetting <= 75)
					PropSetting = 0;
				else
					PropSetting = (ThrottleSetting - 75.0) / 25.0;
				break;
		}
	}

	switch(PropType)
	{
		case PT_FIXED:
		{
			PropInc = PropMaxPitch;
			break;
		}
		case PT_2PITCH:
		{
			FP DesiredInc = PropMaxPitch;
			if(PropSetting > 0.5)
				DesiredInc = PropMinPitch;
			if(DesiredInc > PropInc)
			{
				PropInc += 0.002 * MODEL_ENGINE_DT;
				if(PropInc > DesiredInc) PropInc = DesiredInc;
			}
			if(DesiredInc < PropInc)
			{
				PropInc -= 0.002 * MODEL_ENGINE_DT;
				if(PropInc < DesiredInc) PropInc = DesiredInc;
			}
			break;
		}
		case PT_VARIABLE:
		{
			FP DesiredInc = PropMaxPitch;
			if(PropSetting > 0)
			{
				FP Ratio = 0.5 * (PropSetting + 1.0);
				DesiredInc = PropMinPitch * Ratio + PropMaxPitch * (1 - Ratio);
			}

			if(DesiredInc > PropInc)
			{
				PropInc += 0.002 * MODEL_ENGINE_DT;
				if(PropInc > DesiredInc) PropInc = DesiredInc;
			}
			if(DesiredInc < PropInc)
			{
				PropInc -= 0.002 * MODEL_ENGINE_DT;
				if(PropInc < DesiredInc) PropInc = DesiredInc;
			}
			break;
		}
		case PT_CONSTSPEED:
		{
			FP DesiredRpm = Rpm100 * (0.7 + 0.45 * PropSetting);
			FP PropPitchRate = (EngRPM - DesiredRpm) * 0.00001;
			PropInc += PropPitchRate * MODEL_ENGINE_DT;
			break;
		}
	}	

	MODMAXMIN(PropInc, PropMinPitch, PropMaxPitch);

	FP BladeSpeed = FSqrt(PropAirVel * PropAirVel + PropVel * PropVel);
	FP BladeQS  =  0.5 * pModel->AmbDensity * BladeSpeed * BladeArea;
	
	FP BladeL = 4.53 * (PropInc - InflowAng);
	FP BladeD = 0.005 + (0.071 * BladeL * BladeL);	
	MODMAXMIN(BladeL, -1.0, 1.5);

	BladeL *= BladeQS;
	BladeD *= BladeQS;

	Thrust = BladeL * PropAirVel - BladeD * PropVel;
	Torque = BladeD * PropAirVel + BladeL * PropVel;
	Torque *= BladeRadius * 0.5;

	Power100 = pPower100->GetValue (EngRPM / Rpm100);
	Power0   = pPower0->GetValue (EngRPM / Rpm100);

	FP fPower  = 0;
	FP dTorque = 0;

	ComplexEngineProcess(ControlledAC, fDamage, fPower, dTorque);

	const FP MinThrottle = 0.125;
	FP PowerFract = MinThrottle + ThrottleSetting * (1 - MinThrottle) * 0.01;

	PowerFract *= fPower;

	FP oldpower = Power;
	Power = Power0 + ((Power100 - Power0) * PowerFract);
	
	if((oldpower <= 0) && (Power > 0))
		Trans_Obj.LaunchEngineStartup((mobileitem*)ControlledAC, *ControlledAC->currworld);

	if((oldpower > 0) && (Power <= 0) && (ControlledAC == Persons2::PlayerSeenAC))
		_Miles.PlayOnce(FIL_SFX_ENGINE_COUGH,Save_Data.vol.engine);

	Power *= pPowerAlt->GetValue(pModel->Pos.y * 0.01);
	Power *= p0;
#if defined(BOB_LINUX)
	{ static int aold = -1; static double a5 = 1.00, a6 = 0.92;
	  if (aold < 0) { aold = getenv("BOB_FM_ALT_OLD") ? 1 : 0; const char* e = getenv("BOB_FM_ALT109"); if (e) sscanf(e, "%lf,%lf", &a5, &a6); }
	  if (!aold && pModel->Type == AT_BF109) {
		FP h = pModel->Pos.y * 0.01;
		if (h > 4500.0 && h < 7000.0) {
			FP nw = (h < 5000.0) ? (1.0 + (a5 - 1.0) * (h - 4500.0) / 500.0) : (h < 6000.0) ? (a5 + (a6 - a5) * (h - 5000.0) / 1000.0) : (a6 + (0.70 - a6) * (h - 6000.0) / 1000.0);
			FP od = pPowerAlt->GetValue(h);
			if (od > 0.01) Power *= nw / od;
		}
	  } }
	{ static int sold = -1; static double s6 = 0.0;
	  if (sold < 0) { sold = getenv("BOB_FM_ALT_OLD") ? 1 : 0; const char* e = getenv("BOB_FM_ALT_SPIT6"); if (e) s6 = atof(e); }
	  if (!sold && s6 > 0.0 && pModel->Type == AT_SPITFIRE) {
		FP h = pModel->Pos.y * 0.01;
		if (h > 5000.0 && h < 8000.0) {
			FP nw = (h < 6000.0) ? (1.00 + (s6 - 1.00) * (h - 5000.0) / 1000.0) : (s6 + (0.73 - s6) * (h - 6000.0) / 2000.0);
			FP od = pPowerAlt->GetValue(h);
			if (od > 0.01) Power *= nw / od;
		}
	  } }
	{ static double sc[3] = {-1, 1, 1}; static int old = -1;
	  if (old < 0) { old = getenv("BOB_FM_FULL_OLD") ? 1 : 0; sc[0] = 1.03; sc[1] = 1.09; sc[2] = 0.90; const char* e = getenv("BOB_FM_FULL_PWR"); if (e) sscanf(e, "%lf,%lf,%lf", &sc[0], &sc[1], &sc[2]); }
	  if (!old) { if (pModel->Type == AT_SPITFIRE) Power *= sc[0]; else if (pModel->Type == AT_HURRICANE) Power *= sc[1]; else if (pModel->Type == AT_BF109) Power *= sc[2]; } }
#endif

#ifdef ENGINE_DATA
{
	PrintVar(20, 15, "Power    %.0f ", FP(Power / 745.7));
	PrintVar(20, 16, "RPM      %.0f ", FP(EngRPM));
	PrintVar(20, 17, "Prop Inc %.2f ", FP(Rads2Degs(PropInc)));
	PrintVar(20, 18, "Vel      %.2f ", FP(-pModel->AirVel.z));
	PrintVar(20, 19, "PropVel  %.2f ", FP(PropVel));
	PrintVar(20, 20, "SlipVel  %.2f ", FP(SlipVel));
	PrintVar(20, 21, "Alpha    %.2f ", FP(Rads2Degs(PropInc - InflowAng)));
	PrintVar(20, 24, "ROC fpm  %.0f ", FP(pModel->Vel.y * 3.2808 * 60.0));
	PrintVar(20, 22, "Thrust   %.1f ", FP(Thrust));
	PrintVar(20, 23, "Eff      %.3f ", FP(Thrust * -pModel->AirVel.z / Power));
}
#endif


	FP EngTorque = 0;
	if(Speed > 0) 
		EngTorque = Power / Speed;
	
	EngTorque += dTorque;

	FP OldSlipRot = SlipRot;
	FP SlipInertia = BladeRadius * BladeRadius * BladeRadius * BladeRadius 
		              * 0.5 * FPIE * PropVel * pModel->AmbDensity;
	if(SlipInertia > 0)
		SlipRot	   = (Torque / SlipInertia + OldSlipRot) * 0.5;
	else
		SlipRot = 0;
	if(SlipRot > PropSpeed) SlipRot = PropSpeed;

	FP OldSlipVel = SlipVel;
	FP PropArea = FPIE * BladeRadius * BladeRadius;
	FP TempSlip = 2 * Thrust / (pModel->AmbDensity * PropArea) + Vel.z * Vel.z;
	if (TempSlip < 0) SlipVel = -Vel.z;
	else 
		SlipVel = sqrt(TempSlip);
	SlipVel = (SlipVel + OldSlipVel) * 0.5;
	PropVel = 0.5 * (0.5 * (Vel.z + SlipVel) + PropVel);

	FP EngRotAcc = (EngTorque - Torque * GearRatio) / MoI;

	Speed += MODEL_ENGINE_DT * EngRotAcc;


	if(Speed < 0) Speed = 0;
	
	if (Speed > MaxSpeed) Speed = MaxSpeed;		
				

	Torque	= -Torque * RotateDirection;

	if (Save_Data.flightdifficulty [FD_SLIPSTREAMEFFECTS])
	{
		FCRD TempRot;
		CopyVec(pModel->RotVel, TempRot);
		TempRot.z += Speed * RotateDirection;

		moment.x = TempRot.x * PropInertia.x;
		moment.y = TempRot.y * PropInertia.y;
		moment.z = TempRot.z * PropInertia.z;
		
		CPrd(moment, moment, TempRot);
		moment.x *= -1;
		moment.y *= -1;
		moment.z *= -1;
	}
	else 
		NullVec(moment);
}	

#if defined(BOB_LINUX)
#include <map>
#include <stdlib.h>
bool bob_negg_step(double& tneg, double& rem, double nz, double dt)
{	static int oldr = -1; if (oldr < 0) oldr = getenv("BOB_NEGG_OLD") ? 1 : 0;
	const double LEAN_DELAY = 0.5, LEAN_RECOVER = 1.5, RICH_AFTER = 2.0, RICH_RECOVER = 5.0;
	if (oldr) { if (nz < 0) rem = 1.0; else if (rem > 0) rem -= dt; return rem > 0; }
	if (nz < 0) { tneg += dt; if (tneg >= LEAN_DELAY) rem = (tneg >= RICH_AFTER) ? RICH_RECOVER : LEAN_RECOVER; }
	else { tneg = 0; if (rem > 0) rem -= dt; }
	return rem > 0;
}
#endif

void Engine::ComplexEngineProcess(AirStrucPtr const ControlledAC, FP fDamage, FP& fPower, FP& dTorque)
{
	FP fuel = 0;
	for(SWord i = 0; i < 4; i++)
		if((ControlledAC->fly.use_this_tank[i]) && (ControlledAC->fly.fuel_content[i] > 0))
			fuel = 1;

#if defined(BOB_LINUX)
	bool neggCut = false, neggNew = false;
	if((pModel->Type == AT_SPITFIRE) || (pModel->Type == AT_HURRICANE))
	{
		static int oldr = -1, tst = -1; if (oldr < 0) { oldr = getenv("BOB_NEGG_OLD") ? 1 : 0; tst = getenv("BOB_NEGG_TEST") ? 1 : 0; }
		struct NS { double tneg, rem, ts; bool prev; };
		static std::map<const void*, NS> ns; static const void* testwho = 0;
		NS& st = ns[this];
		double nz = pModel->Inst.I_NormalAcc;
		if (tst) { if (!testwho) testwho = this; if (testwho == this) { st.ts += MODEL_DT * 0.01; double t = st.ts;
			nz = (t >= 5 && t < 5.3) ? -0.2 : (t >= 12 && t < 14) ? -0.5 : (t >= 25 && t < 28) ? -1.0 : 1.0; } }
		if (!bob_fm_fbench_immune((void*)ControlledAC))
		{	if (oldr) { if (nz < 0) fuel = 0; }
			else { neggNew = true; neggCut = bob_negg_step(st.tneg, st.rem, nz, MODEL_DT * 0.01); }
		}
		if (neggNew && !neggCut && st.prev) FuelInPipes = 1;
		if (neggNew) st.prev = neggCut;
	}
#else
	if((pModel->Type == AT_SPITFIRE) || (pModel->Type == AT_HURRICANE))
		if(pModel->Inst.I_NormalAcc < 0)
			fuel = 0;
#endif

	if(fuel == 0)	FuelInPipes -= 0.010 * MODEL_DT;
	else			FuelInPipes += 0.001 * MODEL_DT;

	MODMAXMIN(FuelInPipes, 0, 1);
#if defined(BOB_LINUX)
	if (neggCut) FuelInPipes = 0;
#endif

	fPower = 1;
	if(FuelInPipes < 0.75)
	{	
		if(FuelInPipes < 0.25)
			fPower = 0;
		else
			if(Math_Lib.rnd(500) > 1000.0 * FuelInPipes - 250.0)
				fPower = 0;
	}
#if defined(BOB_LINUX)
	{	static int tst2 = -1; if (tst2 < 0) tst2 = getenv("BOB_NEGG_TEST") ? 1 : 0;
		if (tst2 && ((pModel->Type == AT_SPITFIRE) || (pModel->Type == AT_HURRICANE)))
		{	static const void* tw = 0; static FP lastp = -1; static double ts = 0;
			if (!tw) tw = this;
			if (tw == this) { ts += MODEL_DT * 0.01; if (fPower != lastp) { lastp = fPower; fprintf(stderr, "[neggt] t=%.2f power=%.0f pipes=%.2f\n", ts, double(fPower), double(FuelInPipes)); } } }
	}
#endif
#if defined(BOB_LINUX)
	{
		static int tr = -1; if (tr < 0) tr = getenv("BOB_TRACE_NEGG") ? 1 : 0;
		if (tr && ((pModel->Type == AT_SPITFIRE) || (pModel->Type == AT_HURRICANE)))
		{	static const void* who[64]; static float lost[64]; static int st[64]; int k = 0;
			while (k < 64 && who[k] && who[k] != this) k++;
			if (k < 64)
			{	if (!who[k]) { who[k] = this; st[k] = 0; lost[k] = 0; }
				if (fPower == 0) lost[k] += float(MODEL_DT) * 0.01f;
				if (!st[k] && FuelInPipes < 1.0) { st[k] = 1; lost[k] = 0; fprintf(stderr, "[neggc] t=%.2f ac=%u %s DRAIN nz=%.2f\n", double(mobileitem::timeofday) * 0.01, unsigned(ControlledAC->uniqueID.count), ControlledAC == Persons2::PlayerSeenAC ? "seat" : "ai", double(pModel->Inst.I_NormalAcc)); }
				else if (st[k] && FuelInPipes >= 1.0) { st[k] = 0; fprintf(stderr, "[neggc] t=%.2f ac=%u FULL power lost %.2f s\n", double(mobileitem::timeofday) * 0.01, unsigned(ControlledAC->uniqueID.count), double(lost[k])); } } } }
#endif

	if(fDamage < 1.0)
	{
		if(ThrottleSetting > -100.0 + 200.0 * fDamage)
			if(Math_Lib.rnd(200) < ThrottleSetting + 100.0 - 200.0 * fDamage)
				fPower = 0;
	}

	if(ControlledAC != Persons2::PlayerSeenAC)
		return;

	FP MaxSafeThrottle;

	if(Save_Data.flightdifficulty [FD_ENGINEMANAGMENT])
	{
		FP MagFactor = 0.9;
		if(Magnetos == 0)	MagFactor = 0;
		if(Magnetos == 3)	MagFactor = 1;

		fPower *= MagFactor;

		switch(Starter)
		{
			case ES_ELECTRIC:
			{
				if(Starting)
					dTorque += p0 * 0.075;
				break;
			}
			case ES_INERTIA:
			{
				FP DeltaVel = -StarterSpeed;
				if(Starting)
					DeltaVel += 1;
				else
					dTorque += p0 * 0.4 * StarterSpeed;

				StarterSpeed += (DeltaVel * MODEL_ENGINE_DT) / 400.0;
				MODMAXMIN(StarterSpeed, 0, 1);
				break;
			}
		}

		FP frpm = Speed * 954.9296586 / Rpm100;
		if(fPower > 0)
		{
			FP temp = 0.4 - 0.0025 * Temperature;
			if(Priming > 0) 
				temp = 0.15;
			if(frpm < temp)
				fPower = 0;
		}
		Priming -= frpm * MODEL_ENGINE_DT * 0.0075;
		if(Priming < 0)
			Priming = 0;

		FP MaxSafeThrottle = -90.0 + 180.0 * fDamage;
		MODMAXMIN(MaxSafeThrottle, 0, 100);
		FP DesTemp = 100.0 + 2.0 * (ThrottleSetting - MaxSafeThrottle);
		MODMAXMIN(DesTemp, 100, 150);
		if((Power100 <= 0) || (fPower == 0))
			DesTemp = 0;
		if(Temperature < DesTemp)
			Temperature += (DesTemp - Temperature) * 0.00005 * MODEL_ENGINE_DT;
		else
			Temperature -= Temperature * 0.000025 * MODEL_ENGINE_DT;
	}
	else
	{
		Magnetos = 3;
		MaxSafeThrottle = -100.0 + 200.0 * fDamage;
		MODMAXMIN(MaxSafeThrottle, 0, 100);
		FP DesTemp = 100.0 + 2.0 * (ThrottleSetting - MaxSafeThrottle);
		MODMAXMIN(DesTemp, 100, 150);
		if((Power100 <= 0) || (fPower == 0))
			DesTemp = 0;
		if(Temperature < DesTemp)
			Temperature += 0.001 * MODEL_ENGINE_DT;
		else
			Temperature -= 0.001 * MODEL_ENGINE_DT;
	}

	
	AircraftAnimData*	adptr = (AircraftAnimData*) ControlledAC->Anim;
	SWord Damage = adptr->ENGINELEFT;
	if(pThrustPoint->Pos.x > 0)
		Damage = adptr->ENGINERIGHT;
	
#if defined(BOB_LINUX)
	float bob_ct = 0; { extern float bob_coolant_temp(AirStrucPtr, int); bob_ct = bob_coolant_temp(ControlledAC, pThrustPoint->Pos.x > 0); if(bob_ct >= 0) Temperature = bob_ct; }
	if(bob_ct < 0)
#endif
	#if defined(BOB_LINUX)
	if(!bob_fm_fbench_immune((void*)ControlledAC))
#endif
if((Damage < 254) && (Temperature > 100) && (Temperature - 100 > Math_Lib.rnd(16384 / MODEL_ENGINE_DT)))
	{
		Damage += 1;
		BitStates BS_Damage = BitStates(Damage);
		if(pThrustPoint->Pos.x > 0)
			SHAPE.ForceDamage(ControlledAC, ControlledAC, &adptr->ENGINERIGHT, BS_Damage);
		else
			SHAPE.ForceDamage(ControlledAC, ControlledAC, &adptr->ENGINELEFT, BS_Damage);

		if(Damage == 254)
			_Miles.PlaySample(FIL_SFX_EXPLOSION_ENGINE);
	}

#ifdef ENGINE_DATA																	  
	PrintVar(40, 16, "Primer  %.0f ", FP(pModel->Inst.C_PrimerPump0));
	PrintVar(40, 17, "Priming %.3f ", FP(Priming));
	PrintVar(40, 20, "Temp   %.2f ", FP(Temperature));
	PrintVar(40, 21, "Start  %.3f ", FP(StarterSpeed));
	PrintVar(40, 22, "Fuel   %.3f ", FP(FuelInPipes));
	PrintVar(40, 23, "Power  %.3f ", FP(fPower));
	PrintVar(40, 24, "Damage %.1f ", FP(Damage * 100.0 / 255.0));
#endif
}

void Engine::ProcessJetEngine (AirStrucPtr const ControlledAC)
{
}


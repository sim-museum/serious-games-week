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
#define F_COMMON
#define F_BATTLE

#include <stdio.h>
#include <string.h>


#include "COLLIDED.H"
#include "DOSDEFS.H"		
#include "WORLDINC.H"

#include "RANGES.H"
#include "MODVEC.H"
#include "MODEL.H"



#include "FLYMODEL.H"
#include "MYMATH.H"
#include "ENUMBITS.M"
#include "MYTIME.H"
#include "RANGES.H"
#include "MISSMAN2.H"
#include "MOVEMENT.H"
#include "TRANSITE.H"


#include "AI.H"
#include "MILES.H"
#include "LANDSCAP.H"
#include "VIEWSEL.H"
#include "3DCOM.H"
#include "SPEED.H"
#include "PERSONS2.H"

#include "MODEL.H"
#include "MONOTXT.H"

#include "MATRIX.H"
#include "WINMOVE.H"
#include "AIRSTRUC.H"  
#include "RCHATTER.H"
#include "BOBHISTG.H"
#if defined(BOB_LINUX)
bool bob_ai_sees(AirStrucPtr eye, AirStrucPtr trg);
#endif

static RequiredBankDataElement 	GentleBankData[] =
	{
		{ANGLES_0Deg,		ANGLES_0Deg},
		{ANGLES_30Deg,		ANGLES_60Deg},
		{ANGLES_180BareDeg, ANGLES_60Deg}
	};

ANGLES const	STALL_ANGLE = ANGLES_15Deg;

ANGLES const	STALL_ANGLE_MINUSONE = STALL_ANGLE - ANGLES_1Deg;
ANGLES const	STALL_ANGLE_MINUSTWO = STALL_ANGLE - ANGLES_2Deg;
ANGLES const	STALL_ANGLE_MINUSTHREE = STALL_ANGLE - ANGLES_3Deg;
SLong	const	ELEVATOR_DELTA = 40;
SLong	const	ELEVATOR_DELTA_DOWN = ELEVATOR_DELTA * 2;
SLong	const	RUDDER_DELTA = 1000;

ANGLES const	DSLIPFORMAXRUDDER = ANGLES_10Deg;
ANGLES const	DPITCHFORMAXELEVATOR = ANGLES_60Deg;
ANGLES const	DAOAFORMAXELEVATOR = ANGLES_15Deg;
ANGLES const	DIFFPITCHFORMAXELEVATOR = ANGLES_10Deg;
ANGLES const	DHDGFORMAXAILERON = ANGLES_22Deg;
SLong const MAXELEVATORFORTIGHTTURN = -25000;
SLong const SLIGHTPULLELEVATOR = -4000;
SLong const MEDIUMPULLELEVATOR = -12000;
SLong const HEAVYPULLELEVATOR = -20352;


extern RequiredBankDataElement 	CombatReqBankData[];

void	ACMAirStruc::MoveToThrust (SWord thrust)
{
}

 void	ACMAirStruc::MoveToHdg (ANGLES desiredhdg, ANGLES desiredpitch)
 {
  	ACMMODEL& ACM = *fly.pAcmModel;

	SWord	reqdeltahdg,reqdeltahdg_sign;
	UWord	reqdeltahdg_pos;
	SWord	reqdeltapitch,reqdeltapitch_sign;
	UWord	reqdeltapitch_pos;

	reqdeltahdg = (SWord)hdg - (SWord)desiredhdg;
	Math_Lib.Pos (reqdeltahdg,reqdeltahdg_pos,reqdeltahdg_sign);

	reqdeltapitch = (SWord)desiredpitch - (SWord)fly.cpitch;
	Math_Lib.Pos (reqdeltapitch,reqdeltapitch_pos,reqdeltapitch_sign);

	if((reqdeltahdg > ANGLES_10Deg) || (reqdeltahdg < -ANGLES_10Deg))
		TurnFightTargetNotOnNose(reqdeltahdg, reqdeltapitch, reqdeltapitch_sign, reqdeltapitch_pos, ANGLES_0Deg);
	else
	{
		if( ((SWord)roll > ANGLES_45Deg) || ((SWord)roll < -ANGLES_45Deg) )
			;
		else
			ACM.VelPitch(desiredpitch);
		SWord reqroll = FindRequiredRoll (reqdeltahdg,CombatReqBankData);
		ACM.Roll(reqroll);
	}

	ACM.SetRudder(0);
  }
 
Bool	ACMAirStruc::MoveToDesiredHdg (ANGLES desiredhdg,ANGLES desiredpitch,ANGLES target)

{
	Bool	retval;

	MoveToHdg (desiredhdg, desiredpitch);
	retval = ChkAtDesiredHdg (desiredhdg,target);
	return (retval);
}

ANGLES GetRequiredRoll(rotitem& srcItem,COORDS3D trg, Float& pitch, Float& hdg)

{
 	FPMATRIX fpmMatrix;
	_matrix.generate(-srcItem.hdg,-srcItem.pitch,-srcItem.roll,&fpmMatrix);
	IFShare	x,y,z;
	x.i=trg.X-srcItem.World.X;
	y.i=trg.Y-srcItem.World.Y;
	z.i=trg.Z-srcItem.World.Z;
	_matrix.transform(&fpmMatrix,x,y,z);
	if (z.f<0.) z.f=-z.f;
	x.f/=z.f;
	hdg = x.f;
	y.f/=z.f;
#if defined(BOB_LINUX)
	x.f = (Float)__builtin_atan2(x.f, y.f);
#else
	_asm {
		fld x.f;
		fld y.f;
		fpatan;
		fstp x.f;
	}
#endif
	x.f=Float(32768)*x.f/FPIE;
	pitch = y.f;
	return (Angles)(UWord)x.f;
}

void ACMAirStruc::FlyWing(AirStrucPtr lead, ANGLES relhdg = ANGLES_0Deg, int dist = 2500)
{
	ACMMODEL& ACM = *fly.pAcmModel;

	const SLong aimtime = 250;
	COORDS3D aimworld;
	if(relhdg == ANGLES_0Deg)
		aimworld = *PositionWRTLeader(lead);
	else
	{
		relhdg += lead->hdg;
		Float sin, cos;
		Math_Lib.high_sin_cos(relhdg, sin, cos);
		aimworld.X = lead->World.X + sin * Float(dist);
		aimworld.Y = lead->World.Y;
		aimworld.Z = lead->World.Z + cos * Float(dist);
	}
	if(lead->vel_ < classtype->minvel) 
		aimworld.Y += 15000;

	aimworld.X += (lead->vel_x * aimtime) / 10000;
	aimworld.Y += (lead->vel_y * aimtime) / 10000;
	aimworld.Z += (lead->vel_z * aimtime) / 10000;
	InterceptandRange(&aimworld);
	ACM.VelPitch(PitchIntercept);
	SWord desroll = FindRequiredRoll (hdg - HdgIntercept, CombatReqBankData);
	ACM.FastRoll(desroll);

	SLong desvel = lead->vel_ + (Range - (lead->vel_ * aimtime) / 10000) * 100;
	if(desvel < classtype->minvel)
		desvel = classtype->minvel;
	if(vel_ < desvel)
		ACM.Thrust(100);
	else
		ACM.Thrust(0);
}

void ACMAirStruc::LookAround ()
{
	ACMMODEL& ACM = *fly.pAcmModel;
	MODEL& MOD = *fly.pModel;

	switch (ai.ManStep)
	{
		case PHASE0:
		{
 			ACM.Thrust(100);
			if(formpos == 0)
				SetManoeuvreTime(3000);
			else
				SetManoeuvreTime(1500);
			ai.desiredroll = - (ANGLES)ANGLES_45Deg + (Angles)(ANGLES_90Deg * Math_Lib.rnd(2)); 
			ai.ManStep = PHASE1;
		}

		case PHASE1:
		{
			if(!formpos)
			{
				AirStrucPtr buddy = fly.leadflight;
				if(!buddy)
					buddy = FindBuddy();;
				if(buddy)
				{
					despos = buddy->World;
					InterceptandRange(&despos);
					SWord reqdeltahdg = hdg - HdgIntercept;
			 		SWord reqroll = FindRequiredRoll(reqdeltahdg, CombatReqBankData);
					ACM.FastRoll(reqroll);
					ACM.VelPitch(PitchIntercept);
				}
				else
				{
					ACM.FastRoll(ai.desiredroll);
					ACM.VelPitch(BestClimbAngle());
				}
			}
			else
			{
				InterceptandRange(FindFormpos0());
				SWord reqdeltahdg = hdg - HdgIntercept;
			 	SWord reqroll = FindRequiredRoll(reqdeltahdg, CombatReqBankData);
				ACM.FastRoll(reqroll);
				ACM.VelPitch(PitchIntercept);
			}

			if (!ManoeuvreTimeLeft())
			{
		    	ai.ManStep = PHASE0;
				if(formpos == 0)
				{
					if(AllButLdrNotOnCombat ())
						ai.manoeuvre = MANOEUVRE_TOPCOVER;
					else
						ai.manoeuvre = MANOEUVRE_LOOKROUND;
				}
				else
					if(FindFormpos0()->ai.manoeuvre == MANOEUVRE_TOPCOVER)
						ai.manoeuvre = MANOEUVRE_TOPCOVER;
					else
						Art_Int.AttackSpareInLeadersGroup(*this);	
 			}

			break;
		}
	}

}

void	ACMAirStruc::WeldedWingMan()
{
	
	ACMMODEL& ACM = *fly.pAcmModel;
	MODEL& MOD = *fly.pModel;

	switch (ai.ManStep)
	{
		case PHASE0:
		{
			MOD.Rudder = 0;
			ACM.Thrust (ThrustfromFF());
			ai.ManStep = PHASE1;
			ACM.maxdeltaforclosework = 0.0;
			SetManoeuvreTime (3000);


		}
		case PHASE1:
		{
			if (WeldedWingSixOK())
			{
				if (		(fly.leadflight)					
						&&	 (fly.leadflight->ai.manoeuvre == MANOEUVRE_TOPCOVER)
					)
						ai.manoeuvre = MANOEUVRE_SELECT;
				
				if (!leader)
					ai.manoeuvre = MANOEUVRE_SELECT;
				else
				{
					double	desiredturn;

					COORDS3D	target;
					target = leader->World;
					target.Y +=	FT_500;
					InterceptandRange(&target);

					SWord	reqdeltahdg,reqdeltahdg_sign;
					UWord	reqdeltahdg_pos;
					reqdeltahdg = 	hdg - HdgIntercept;
					Math_Lib.Pos (reqdeltahdg,reqdeltahdg_pos,reqdeltahdg_sign);

					SWord	reqdeltapitch,reqdeltapitch_sign;
					UWord	reqdeltapitch_pos;
					reqdeltapitch = (SWord)PitchIntercept - (SWord)fly.cpitch;
					Math_Lib.Pos (reqdeltapitch,reqdeltapitch_pos,reqdeltapitch_sign);

									
					if  (		(		(reqdeltahdg_pos < ANGLES_40Deg)
						&&	(ACM.maxdeltaforclosework == 0.0)
						)
						||
							(		(reqdeltahdg_pos < ANGLES_45Deg)
								&&	(ACM.maxdeltaforclosework != 0.0)
							)		
						)
					{
				 		SWord reqroll = RollforTurn(reqdeltapitch, reqdeltahdg, desiredturn, target);
						ACM.Roll ((Angles)reqroll);
		
					}else
					{
						ACM.maxdeltaforclosework = 0.0;
						TurnFightTargetNotOnNose(reqdeltahdg, reqdeltapitch, reqdeltapitch_sign, reqdeltapitch_pos, ANGLES_0Deg);
						ACM.SetRudder(0);
					}
					InterceptandRange (&leader->World);
					UWord DesRange = 256 * ai.morale;
					if(DesRange < WEAPONSRANGE) DesRange = WEAPONSRANGE;

					if (Range < DesRange)
						ACM.Thrust (0);
					else
						ACM.Thrust (ThrustfromFF());
				
				}
			}
		}
	}


}

void	ACMAirStruc::BailOut()
{
	ACMMODEL& ACM = *fly.pAcmModel;
	MODEL& MOD = *fly.pModel;

#if defined(BOB_LINUX)
	if (getenv("BOB_TRACE_BAILOUT")) { static int lastStep = -1; static unsigned lastUid = 0; static int n = 0;
		if ((ai.ManStep != lastStep || uniqueID.count != lastUid) && n++ < 40)
			fprintf(stderr, "[bailout] BailOut uid=0x%x ManStep=%d roll=%d timeleft=%d\n", (unsigned)uniqueID.count,
			        (int)ai.ManStep, (int)(SWord)roll, (int)TimeLeft());
		lastStep = ai.ManStep; lastUid = uniqueID.count; }
#endif
	switch (ai.ManStep)
	{
		case PHASE0:
		{
			ACM.Thrust(0);	 
			ACM.CanopyOpen();
#if defined(BOB_LINUX)
			if (!getenv("BOB_NO_BDG_GRUNT") && !getenv("BOB_TEST_JAMCANOPY"))
				Trans_Obj.LaunchCanopyEject(this,*mobileitem::currworld);
#endif
			AirStrucPtr	unfriendly = *ai.unfriendly;
			unfriendly->SetUnfriendly(NULL);
			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{
			ACM.Roll(ANGLES_180Deg);
			ACM.Pitch(ANGLES_0Deg);
			SWord swroll = roll;
			if((swroll > ANGLES_135Deg) || (-swroll > ANGLES_135Deg))
			{
				ai.ManStep = PHASE2;
				SetManoeuvreTime(100);
			}
			break;
		}
		case PHASE2:
#if defined(BOB_LINUX)
		case PHASE3:
		case PHASE4:
#endif
		{
			ACM.Roll(ANGLES_180Deg);
			ACM.SetElevator(16384);
			if(!TimeLeft())
			{
				Trans_Obj.LaunchParachute(this,this->World,0,*mobileitem::currworld);
#if defined(BOB_LINUX)
				if (!weap.Ejected && !getenv("BOB_NO_BDG_GRUNT"))
				{
					if (ai.ManStep < PHASE4)
					{
						if (!getenv("BOB_TEST_JAMCANOPY"))
							Trans_Obj.LaunchCanopyEject(this,*mobileitem::currworld);
						ai.ManStep = (ai.ManStep == PHASE2) ? PHASE3 : PHASE4;
						SetManoeuvreTime(200);
					}
					else
					{
						ai.manoeuvre = MANOEUVRE_MAKEFORFRIENDLY;
						ai.ManStep = PHASE0;
					}
					if (getenv("BOB_TRACE_BAILOUT"))
						fprintf(stderr, "[bailout] uid=0x%x could not get out -> %s\n", (unsigned)uniqueID.count,
						        ai.manoeuvre == MANOEUVRE_MAKEFORFRIENDLY ? "gives up, heads for home" : "tries the canopy again");
				}
#endif
				
				if((nationality == NAT_RAF) && (!PlayerInGroup()) && (!Math_Lib.rnd(20)))
				{
					AirStrucPtr caller = FindBuddy();
					AirStrucPtr callee = FindGroupLeader();
					if((caller) && (callee) && (caller != callee))
					{
						_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_MAYDAYORBIT, MSG_DESCRIBEFRIEND, caller, *this, callee));
						_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_MAYDAYACKNOWLEDGE, MSG_EJECTREPLY, callee, *this, caller));
					}
				}
			}
			break;
		}
	}
}

void ACMAirStruc::TopCover ()
{
	ACMMODEL& ACM = *fly.pAcmModel;
	MODEL&    MOD = *fly.pModel;

	if(formpos == 0)
	{
		switch(ai.ManStep)
		{
			case PHASE0:
			{
				ACM.Thrust(90);
				ai.desiredroll = Angles(ANGLES_30Deg - ANGLES_60Deg * Math_Lib.rnd(2));
				SetManoeuvreTime(3000);
				ai.ManStep = PHASE1;
			}
			
			case PHASE1:
			{
				ACM.FastRoll(ai.desiredroll);
				ACM.VelPitch(BestClimbAngle());
				
				if(!TimeLeft())
				{
					if(AllOnTopCover())			
						Art_Int.AllBreakOff(this);
					else						
						SetManoeuvreTime(1500);
				}
			}
		}
	}
	else
	{
		switch(ai.ManStep)
		{
			case PHASE0:
			{
				ai.ManStep = PHASE1;
			}

			case PHASE1:
			{
		  		AirStrucPtr lead = FindGroupLeader();
				if(lead == Persons2::PlayerGhostAC)
					Art_Int.BreakOff(this);
				FlyWing(lead);
			}
		}

	}

}

void ACMAirStruc::ForceTopCover()
{
	ai.simpleacm = TRUE;
	SimpleForceTopCover();
}

void	ACMAirStruc::LineAbreast()
{

	ACMMODEL& ACM = *fly.pAcmModel;
	MODEL& MOD = *fly.pModel;

	if (!leader) 
	{
			ai.ManStep = PHASE0;
			ai.manoeuvre = MANOEUVRE_DIVEANDZOOM;			
	}else
	{
		if (Range < DANGERRANGE)
		{
			FireABullet(100);
		}
		else
		{
			switch (ai.ManStep)
			{
				case PHASE0:
				{
					MOD.Rudder = 0;
					ACM.Thrust (ThrustfromFF());
					ai.ManStep = PHASE1;
					ACM.maxdeltaforclosework = 0.0;

				}
				case PHASE1:
				{
					if(		(!leader) || (leader->movecode != AUTO_COMBAT) 
						||	(		(Leader()->ai.manoeuvre != MANOEUVRE_DIVEANDZOOM)
								&&	(Leader()->ai.manoeuvre != MANOEUVRE_ZOOM)
								&&	(Leader()->ai.manoeuvre != MANOEUVRE_LINEABREAST)
								&&	(Leader()->ai.manoeuvre != MANOEUVRE_COLLISIONAVOIDANCE)	)	)
					{
						ai.manoeuvre = MANOEUVRE_SELECT;
						ai.firsttactic = TACTIC_NULL;
					}
					else
						FlyWing(Leader(), ANGLES_90Deg, 128 * (formpos & 0xf0));
				}
			}
		}
	}
}

void	ACMAirStruc::Scatter()
{

}
void	ACMAirStruc::Pincer()
{

	ACMMODEL& ACM = *fly.pAcmModel;
	MODEL& MOD = *fly.pModel;

	switch (ai.ManStep)
	{
		case PHASE0:
		{
			MOD.Rudder = 0;
			ACM.Thrust (ThrustfromFF());
			SetManoeuvreTime (2000);
			ai.ManStep = PHASE1;

		}
		case PHASE1:
		{
			AirStrucPtr	unfriendly = *ai.unfriendly;
			SWord	sinbearing,cosbearing;
			SLong	range = METRES1200;
			ANGLES brg;

			brg = (Angles)((SWord)ai.desiredhdg + (SWord)unfriendly->hdg);
			Math_Lib.high_sin_cos(brg,sinbearing,cosbearing);

			despos = unfriendly->World; 			
			despos.X += MULDIVSIN (sinbearing,range,ANGLES_FRACT);
			despos.Z += MULDIVSIN (cosbearing,range,ANGLES_FRACT);
			despos.Y += FT_500;
			InterceptandRange (&despos);


			MoveToDesiredHdg (HdgIntercept,PitchIntercept, ANGLES_5Deg);
			if	(	(		(!ManoeuvreTimeLeft())
						&&	(Range < COMBATRANGE)
					)
					||
					(!SubjectFacingTarget(ANGLES_80Deg))
				 )
			{
				ai.manoeuvre = MANOEUVRE_SELECT;
			}
			break;
		}
	}

}
void	ACMAirStruc::MultiWave()
{
	ACMMODEL& ACM = *fly.pAcmModel;
	MODEL& MOD = *fly.pModel;

	switch (ai.ManStep)
	{
		case PHASE0:
		{
			MOD.Rudder = 0;
			ACM.Thrust (ThrustfromFF());
			SetManoeuvreTime (3000);
			ai.ManStep = PHASE1;
   		}
		case PHASE1:
		{
			MoveToDesiredHdg (HdgIntercept, ANGLES_10Deg, ANGLES_5Deg);
			if  (		(!ManoeuvreTimeLeft())
					&&	(Range < ENGAGERANGE)
				)
					ai.manoeuvre = MANOEUVRE_SELECT;
		}
	}

}
#if defined(BOB_LINUX)
static bool bdg_energymode(ACMAirStruc* me)
{
	static int no = -1; if (no < 0) no = getenv("BOB_NO_AI_ENERGY") ? 1 : 0;
	AirStrucPtr unf = AirStrucPtr(me->ai.unfriendly);
	return	!no && unf && me->fly.pModel && ((me->fly.pModel->Type == AT_BF109) || (me->fly.pModel->Type == AT_BF110))
		&&	((unf->classtype->visible == SPIT) || (unf->classtype->visible == HURR));
}
#endif
void ACMAirStruc::DiveAndZoom()
{
   	ACMMODEL& ACM = *fly.pAcmModel;

	switch(ai.ManStep)
	{
		case PHASE0:
		{
			if((Range > FT_3000) && (World.Y < ai.unfriendly->World.Y + FT_1000))
			{
				ai.manoeuvre = MANOEUVRE_ZOOM;
				break;
			}
			ACM.Thrust(100);
			ai.ManStep = PHASE1;
#if defined(BOB_LINUX)
			if (bdg_energymode(this)) SetManoeuvreTime(2000);
#endif
		}
		case PHASE1:
		{
			SWord deltahdg = HdgIntercept - hdg;
			SWord desroll = deltahdg;
			MODLIMIT(desroll, ANGLES_75_5Deg);
			ACM.FastRoll(desroll);
			if((deltahdg < -ANGLES_45Deg) && (deltahdg > ANGLES_45Deg))
				ACM.VelPitch(ANGLES_0Deg);
			else
				ACM.VelPitch(SWord(PitchIntercept) / 2);
			if(Range < WEAPONSRANGE)
			{
				ai.ManStep = PHASE2;
#if defined(BOB_LINUX)
				if (bdg_energymode(this)) SetManoeuvreTime(400);
#endif
			}
#if defined(BOB_LINUX)
			else if (bdg_energymode(this) && !TimeLeft()) { ai.manoeuvre = MANOEUVRE_ZOOM; ai.ManStep = PHASE0; }
#endif
			break;
		}
		case PHASE2:
		{
			ACM.Pitch(PitchIntercept);
			SLong desroll = 5 * SLong(SWord(HdgIntercept - hdg));
			MODLIMIT(desroll, ANGLES_75_5Deg);
			ACM.FastRoll(desroll);
			if((Range < WEAPONSRANGE / 5)
#if defined(BOB_LINUX)
				|| (bdg_energymode(this) && !TimeLeft())
#endif
				)
			{
				ai.manoeuvre = MANOEUVRE_ZOOM;
				ai.ManStep = PHASE0;
			}
		}
	}

}

void	ACMAirStruc::PanicTurn()
{
	ACMMODEL& ACM = *fly.pAcmModel;
	MODEL& MOD = *fly.pModel;
	COORDS3D	target;
	AirStrucPtr	unfriendly = *ai.unfriendly;

	switch (ai.ManStep)
	{
		case PHASE0:
		{
			MOD.Rudder = 0;
			ACM.Thrust (ThrustfromFF());
 			ai.desiredhdg = hdg + ANGLES_60Deg; 

			SetManoeuvreTime (1500);

			ai.ManStep = PHASE1;
		}
		case PHASE1:
 		{
 			if  (		(!ManoeuvreTimeLeft())
				)
 			{
 				ai.ManStep = PHASE3;
				SetManoeuvreTime (6000);
 			}
 			if (MoveToDesiredHdg (ai.desiredhdg, ANGLES_5Deg, ANGLES_5Deg))
 			{
				if (Math_Lib.rnd(6))
				{
					ai.ManStep = PHASE3;
					SetManoeuvreTime (6000);
				}else
				{
 					ai.ManStep = PHASE2;
 					ai.desiredhdg = hdg - ANGLES_120Deg; 
				}
 			}
 			break;
 		}
 		case PHASE2:
 		{
 			if (	(!ManoeuvreTimeLeft())
 					||	(Range > COMBATRANGE)
 					)
 			{
 				ai.ManStep = PHASE3;
				SetManoeuvreTime (6000);
 			}
 			if (MoveToDesiredHdg (ai.desiredhdg,ANGLES_5Deg,ANGLES_5Deg))
 			{
				if (Math_Lib.rnd(6))
				{
					ai.ManStep = PHASE3;
					SetManoeuvreTime (6000);
				}else
				{
	 				ai.ManStep = PHASE1;
 					ai.desiredhdg = hdg + ANGLES_120Deg; 
				}
 			}
 			break;
 		}

		case PHASE3:
		{
			ACM.maxdeltaforclosework = 0.1;
			target.X = ai.unfriendly->World.X;
			target.Y = ai.unfriendly->World.Y;
			target.Z = ai.unfriendly->World.Z;
			InterceptandRange (&target);
			TurnFightPhase1(HdgIntercept, FALSE, ANGLES_0Deg, target);
 			if (!ManoeuvreTimeLeft())
 			{
  				ai.manoeuvre = MANOEUVRE_SELECT;
 			}

		}
	}




}

void	ACMAirStruc::LeadPursuit()
{

}
void	ACMAirStruc::LagPursuit()
{
	ACMMODEL& ACM = *fly.pAcmModel;
	MODEL& MOD = *fly.pModel;
	COORDS3D	target;
	SLong		time;
	AirStrucPtr	unfriendly = *ai.unfriendly;

	switch (ai.ManStep)
	{
		case PHASE0:
		{
			MOD.Rudder = 0;
			ACM.Thrust (ThrustfromFF());

			SetManoeuvreTime (2000);
			ai.ManStep = PHASE1;
			ai.desiredroll = unfriendly->roll;
			if (unfriendly->roll << ANGLES_180Deg)
				ai.desiredhdg = ANGLES_270Deg;
			else
				ai.desiredhdg = ANGLES_90Deg;

		}
		case PHASE1:
		{
				SWord c,s;
				SWord newhdg;
				SLong range;
				newhdg = unfriendly->hdg + ai.desiredhdg;
				Math_Lib.high_sin_cos((Angles)newhdg,s,c);
				if (SubjectOnTargetTail(ANGLES_90Deg))
					range = METRES200;
				else
					ai.manoeuvre = MANOEUVRE_SELECT;

				target.X = unfriendly->World.X + MULSHSIN(s, range, ANGLES_SHIFT);
				target.Y = unfriendly->World.Y;
				target.Z = unfriendly->World.Z + MULSHSIN(c, range, ANGLES_SHIFT);
				InterceptandRange (&target);

			TurnFightPhase1(HdgIntercept, FALSE, ANGLES_0Deg, target);
			if  (		(!ManoeuvreTimeLeft())
					||	(		(ai.desiredroll << ANGLES_180Deg)
							&&	(unfriendly->roll >>ANGLES_180Deg)
						)
					||	(		(ai.desiredroll >> ANGLES_180Deg)
							&&	(unfriendly->roll << ANGLES_180Deg)
						)
				)
				ai.manoeuvre = MANOEUVRE_SELECT;

		}
	}





}

void	ACMAirStruc::Circumvent()
{
}
void	ACMAirStruc::RoundAbout()
{

	ACMMODEL& ACM = *fly.pAcmModel;
	MODEL& MOD = *fly.pModel;

	switch (ai.ManStep)
	{
		case PHASE0:
		{
			MOD.Rudder = 0;

			ACM.Thrust (ThrustfromFF());
			SetManoeuvreTime (1500);
 			ai.desiredroll = -(ANGLES)ANGLES_60Deg +
					(Angles)(ANGLES_120Deg * Math_Lib.rnd(2)); 


			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{
			SWord desroll = ai.desiredroll;
			UWord desroll_pos;
			SWord desroll_sign;
			Math_Lib.Pos (desroll,desroll_pos,desroll_sign);
			if	(SubjectFacingTarget(ANGLES_45Deg))
				desroll_pos = desroll_pos/2;
			else
				desroll_pos = desroll_pos;
			if (desroll_sign==MathLib::NEGATIVE)
				desroll_pos = -desroll_pos;
			desroll = desroll_pos;
			ACM.Roll ((Angles)desroll);

			ACM.VelPitch (BestClimbAngle());
 			if  (		((Range - (World.Y - ai.unfriendly->World.Y)) < ENGAGERANGE)
					&&	((World.Y - ai.unfriendly->World.Y) > FT_3000)
				)
			{
 		    	ai.ManStep = PHASE0;
				ai.manoeuvre = MANOEUVRE_DIVEANDZOOM;
			}

		}

	}

}
void	ACMAirStruc::ResetUnfriendly()
{
}
void	ACMAirStruc::SplitManoeuvre()
{
	ACMMODEL& ACM = *fly.pAcmModel;
	MODEL& MOD = *fly.pModel;

	switch (ai.ManStep)
	{
		case PHASE0:
		{
			MOD.Rudder = 0;
			ACM.Thrust (ThrustfromFF());
			SetManoeuvreTime (1500);
			ai.ManStep = PHASE1;

		}
		case PHASE1:
		{
			if  (		(MoveToDesiredHdg (ai.desiredhdg, ai.desiredpitch, ANGLES_40Deg))
					||	(!ManoeuvreTimeLeft())
				)
			{
				RndVal	rndnum = Math_Lib.rnd();
				if (		(rndnum > RND50PC)
						&&	(ai.morale < MORALE_MEDIUM)
					)
				{
					ai.ManStep = PHASE0;
					ai.manoeuvre = MANOEUVRE_EXTENSION;
				}else
					ai.manoeuvre = MANOEUVRE_SELECT;
			}

		}
	}






}
void	ACMAirStruc::HeadOn ( )
{

		ACMMODEL& ACM = *fly.pAcmModel;
	MODEL& MOD = *fly.pModel;
	AirStrucPtr	unfriendly = *ai.unfriendly;

	SLong temp_range;
	temp_range = Range; 	
	COORDS3D	target;
	SWord c,s;
	SWord newhdg;
	UByte	FF = FlyingFactor();

	switch (ai.ManStep)
	{
		case PHASE0:
		{
			MOD.Rudder = 0;
			ACM.Thrust (ThrustfromFF());
			SetManoeuvreTime (2000);
			SWord dhdg = HdgIntercept - hdg;
			if ((dhdg) > 0)
				ai.desiredhdg = ANGLES_90Deg;
			else
				ai.desiredhdg = ANGLES_270Deg;
			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{
			ANGLES bca = BestClimbAngle();
			if (PitchIntercept > bca )
				ACM.VelPitch (bca);
			else
				ACM.Pitch (PitchIntercept);

			ANGLES desiredhdg = ai.desiredhdg;
			ANGLES unfHdgIntercept = HdgIntercept;
			SLong	unfRange = Range;
			newhdg = unfriendly->hdg + ai.desiredhdg;

			Math_Lib.high_sin_cos((Angles)newhdg,s,c);
			target.X = unfriendly->World.X + ((METRES30 * s) >> ANGLES_SHIFT);
			target.Y = unfriendly->World.Y;
			target.Z = unfriendly->World.Z + ((METRES30 * c) >> ANGLES_SHIFT);
			InterceptandRange (&target);
			desiredhdg = HdgIntercept;

			SWord	reqdeltahdg = hdg - desiredhdg;
		 	SWord reqroll = FindRequiredRoll (reqdeltahdg,CombatReqBankData);
			ACM.Roll ((Angles)reqroll);


			int decisionpoint = Math_Lib.rnd(2);

			if  (		(Range < (2 * BREAKTURNRADIUS ))
					&&	(FF < 200)
				)
			{
				if (decisionpoint)
				{
					if (FF < 90)
					{
						ai.manoeuvre = MANOEUVRE_PANICTURN;
						ai.ManStep = PHASE0;
					}else  
					{
						ai.manoeuvre = MANOEUVRE_BREAKTURN;
						ai.ManStep = PHASE0;
					}
				}else
				{
					ai.ManStep = PHASE2;
				}

			}else if	(		(Range < BREAKTURNRADIUS)
							
						)
			{
				if (decisionpoint)
				{
					ai.manoeuvre = MANOEUVRE_BREAKTURN;
					ai.ManStep = PHASE0;
				}else
				{
					ai.desiredhdg = ai.desiredhdg  + ANGLES_180Deg;
					ai.ManStep = PHASE2;
				}
			}

			if  (!ManoeuvreTimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;
			break;
		}
		case PHASE2:
		{
			ANGLES bca = BestClimbAngle();
			if (PitchIntercept > bca )
				ACM.VelPitch (bca);
			else
				ACM.Pitch (PitchIntercept);

			ANGLES desiredhdg = ai.desiredhdg;
			ANGLES unfHdgIntercept = HdgIntercept;
			SLong	unfRange = Range;
			newhdg = unfriendly->hdg + ai.desiredhdg;

			Math_Lib.high_sin_cos((Angles)newhdg,s,c);
			target.X = unfriendly->World.X + ((METRES30 * s) >> ANGLES_SHIFT);
			target.Y = unfriendly->World.Y;
			target.Z = unfriendly->World.Z + ((METRES30 * c) >> ANGLES_SHIFT);
			InterceptandRange (&target);
			desiredhdg = HdgIntercept;

			SWord	reqdeltahdg = hdg - ai.desiredhdg;
		 	SWord reqroll = FindRequiredRoll (reqdeltahdg,CombatReqBankData);
			MODLIMIT(reqroll, ANGLES_45Deg);
			ACM.Roll ((Angles)reqroll);

			if  (!ManoeuvreTimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;
			if	(SubjectOnTargetTail(ANGLES_80Deg))
			{
				if	(		(ai.unfriendly == Manual_Pilot.ControlledAC2)
						&&	(((AirStruc*)ai.unfriendly)->Follower())
					)
					_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_HEADON, MSG_HEADON, ((AirStruc*)ai.unfriendly)->Follower(), *this, ((AirStruc*)ai.unfriendly)));

				int startpoint = Math_Lib.rnd(2);
				ai.ManStep = PHASE0;
				if (FF < 90)
				{
					if (startpoint)
						ai.manoeuvre = MANOEUVRE_JINK;
					else
						ai.manoeuvre = MANOEUVRE_MILDSCISSORS;
				}else 
				{
					if (startpoint)
							ai.manoeuvre = MANOEUVRE_TURNINGFIGHT;
					else
							ai.manoeuvre = MANOEUVRE_BREAKTURN;
				}
			}
		}
	}
	
}

void	ACMAirStruc::LineAstern()
{
	ACMMODEL& ACM = *fly.pAcmModel;
	MODEL& MOD = *fly.pModel;

	if (!leader) 
	{
			ai.ManStep = PHASE0;
			ai.manoeuvre = MANOEUVRE_TURNINGFIGHT;
	}else
	{
		if (Range < WEAPONSRANGE)
		{
			ai.manoeuvre = MANOEUVRE_DIVEANDZOOM;
			ai.ManStep = PHASE0;
		}
		else
		{
			switch (ai.ManStep)
			{
				case PHASE0:
				{
					MOD.Rudder = 0;
					ACM.Thrust (ThrustfromFF());
					ai.ManStep = PHASE1;
					ACM.maxdeltaforclosework = 0.0;

				}
				case PHASE1:
				{
					if(		(!leader) || (leader->movecode != AUTO_COMBAT) 
						||	(		(Leader()->ai.manoeuvre != MANOEUVRE_DIVEANDZOOM)
								&&	(Leader()->ai.manoeuvre != MANOEUVRE_LINEABREAST)
								&&	(Leader()->ai.manoeuvre != MANOEUVRE_COLLISIONAVOIDANCE)	)	)
					{
						ai.manoeuvre = MANOEUVRE_SELECT;
						ai.firsttactic = TACTIC_NULL;
					}
					else
						FlyWing(Leader(), ANGLES_90Deg, 128 * (formpos & 0xf0));
						
				}
			}
		}
	}
}

void ACMAirStruc::VicAttack()
{
	ACMMODEL& ACM = *fly.pAcmModel;
	MODEL& MOD = *fly.pModel;

	switch(ai.ManStep)
	{
		case PHASE0:
		{
			ACM.Thrust(90);
			if(position())
				ai.ManStep = PHASE2;
			else
			{
				ai.ManStep = PHASE1;
				SetManoeuvreTime(250 * formpos);
			}
		}

		case PHASE1:
		{
			ACM.VelPitch(ANGLES_0Deg);
			ACM.Roll(ANGLES_0Deg);
			if(!TimeLeft())
				ai.ManStep = PHASE2;
			break;
		}

		case PHASE2:
		{
			if(position() == 0)
			{
				InterceptandRange(ai.unfriendly);
				ACM.VelPitch(PitchIntercept);
				SWord desroll = FindRequiredRoll (hdg - HdgIntercept, GentleBankData);
				ACM.Roll(desroll);
			}
			else
			{
				AirStrucPtr lead = FindLeadCandidate();
				if((lead) && (lead->ai.manoeuvre == MANOEUVRE_VICATTACK))
					FlyWing(lead);
			}
			
			if(Distance3DSquared(&ai.unfriendly->World) < FP(50000) * FP(50000))
			{
				ACM.Thrust(100);
				ai.ManStep = PHASE3;
			}
			break;
		}

		case PHASE3:
		{
			InterceptandRange(ai.unfriendly);
			ACM.Pitch(PitchIntercept);
			SWord desroll = FindRequiredRoll (hdg - HdgIntercept, CombatReqBankData);
			ACM.FastRoll(desroll);

			if(Range < 5000)
			{
				ai.ManStep = PHASE4;
				SetManoeuvreTime(500);
			}
			break;
		}

		case PHASE4:
		{
			ACM.Pitch(ANGLES_315Deg);
			ACM.Roll(ANGLES_0Deg);
			if(!TimeLeft())
			{
				ai.firsttactic = TACTIC_NULL;
				ai.manoeuvre = MANOEUVRE_SELECT;
			}
			break;
		}
	}
}

void	ACMAirStruc::BarrelRollAttack ( )
{

	ACMMODEL& ACM = *fly.pAcmModel;
	MODEL& MOD = *fly.pModel;

	switch (ai.ManStep)
	{
		case PHASE0:
		{
			ACM.Thrust (100);
			SetManoeuvreTime (1500);
 			ai.desiredroll = ANGLES_0Deg; 
			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{
			ACM.Roll (ai.desiredroll);
			ACM.SetRelAoA(ANGLES_4Deg);

			if  ( !ManoeuvreTimeLeft())
  				ai.manoeuvre = MANOEUVRE_SELECT;
			if (TargetOnSubjectTail(ANGLES_40Deg))
				ai.ManStep = PHASE2;
			break;

		}
		case PHASE2:
		{
			COORDS3D	target;
			Float fpitch,fhdg;
			AirStrucPtr	unfriendly = *ai.unfriendly;
			target = ai.unfriendly->World;

			SWord	reqdeltahdg,reqdeltahdg_sign;
			UWord	reqdeltahdg_pos;
			reqdeltahdg = 	hdg - HdgIntercept;
 			Math_Lib.Pos (reqdeltahdg,reqdeltahdg_pos,reqdeltahdg_sign);

			ANGLES reqroll = roll + GetRequiredRoll(*(rotitem*)this, (COORDS3D)target, fpitch, fhdg );
			ACM.Roll (reqroll);
			ACM.TurnRate(fpitch);

			if((reqdeltahdg_pos < ANGLES_50Deg) || (World.Y < unfriendly->World.Y))
			{
				ai.manoeuvre = MANOEUVRE_TURNINGFIGHT;
				ai.ManStep = PHASE0;
			}
		}
	}


}

void	ACMAirStruc::Scissors ( )

{
	ACMMODEL& ACM = *fly.pAcmModel;
	MODEL& MOD = *fly.pModel;

 	switch (ai.ManStep)
 	{
 		case PHASE0:
 		{
			MOD.Rudder = 0;
 			ACM.Thrust (70);
			SetManoeuvreTime (1500);
 			ai.ManStep = PHASE1;
 			ai.desiredhdg = hdg - ANGLES_60Deg; 
 		}
 		case PHASE1:
 		{
 			if (!ManoeuvreTimeLeft())
 			{
 				ai.ManStep = PHASE3;
 			}
 			if (MoveToDesiredHdg (ai.desiredhdg,ANGLES_5Deg, ANGLES_5Deg))
 			{
 				ai.ManStep = PHASE2;
 				ai.desiredhdg = hdg + ANGLES_120Deg; 
 			}
 			break;
 		}
 		case PHASE2:
 		{
 			if (	(!ManoeuvreTimeLeft())
 				||	 (!(TargetFacingSubject(ANGLES_40Deg)))
 					||	(Range > COMBATRANGE)
 					)
 			{
 				ai.ManStep = PHASE3;
 			}
 			if (MoveToDesiredHdg (ai.desiredhdg,ANGLES_5Deg,ANGLES_5Deg))
 			{
 				ai.ManStep = PHASE1;
 				ai.desiredhdg = hdg - ANGLES_120Deg; 
 			}
 			break;
 		}
 		case PHASE3:
 		{
 
 			ai.manoeuvre = MANOEUVRE_SELECT;
 			break;
 		}
 	}
}

void	ACMAirStruc::MildScissors ( )

{
	
	ACMMODEL& ACM = *fly.pAcmModel;
	MODEL& MOD = *fly.pModel;

 	switch (ai.ManStep)
 	{
 		case PHASE0:
 		{
			MOD.Rudder = 0;
 			ACM.Thrust (70);
			SetManoeuvreTime (1500);
 			ai.ManStep = PHASE1;
 			ai.desiredhdg = hdg - ANGLES_15Deg; 
 		}
 		case PHASE1:
 		{
 			if (!ManoeuvreTimeLeft())
 			{
 				ai.ManStep = PHASE3;
 			}
 			if (MoveToDesiredHdg (ai.desiredhdg,ANGLES_5Deg,ANGLES_5Deg))
 			{
 				ai.ManStep = PHASE2;
 				ai.desiredhdg = hdg + ANGLES_30Deg; 
 			}
 			break;
 		}
 		case PHASE2:
 		{
 			if (	(!ManoeuvreTimeLeft())
 				||	 (!(TargetFacingSubject(ANGLES_40Deg)))
 					||	(Range > COMBATRANGE)
 					)
 			{
 				ai.ManStep = PHASE3;
 			}
 			if (MoveToDesiredHdg (ai.desiredhdg,ANGLES_5Deg,ANGLES_5Deg))
 			{
 				ai.ManStep = PHASE1;
 				ai.desiredhdg = hdg - ANGLES_30Deg; 
 			}
 			break;
 		}
 		case PHASE3:
 		{
 
 			ai.manoeuvre = MANOEUVRE_SELECT;
 			break;
 		}
 	}

}

void	ACMAirStruc::SplitS ()

{
	ACMMODEL& ACM = *fly.pAcmModel;
	MODEL& MOD = *fly.pModel;
 	SWord 	deltaroll;
 	UWord	deltaroll_pos;
 	SWord	deltaroll_sign;
	AirStrucPtr	unfriendly = *ai.unfriendly;
	Float fpitch, fhdg;

	switch (ai.ManStep)
	{
		case PHASE0:
		{
			int groundlevel = Land_Scape.GetGroundLevel(this);
			if(World.Y - groundlevel < 150000)
			{
				if(Math_Lib.rnd(1))
					ai.manoeuvre = MANOEUVRE_SCISSORS;
				else
 					ai.manoeuvre = MANOEUVRE_BREAKTURN;
				SetManoeuvreTime(0);
			}
			else
			{
				MOD.Rudder = 0;
				ACM.Thrust (ThrustfromFF());
				COORDS3D	target;
				target = unfriendly->World;
				ANGLES reqroll = (roll + GetRequiredRoll(*(rotitem*)this, (COORDS3D)target, fpitch,fhdg ));
				if (	(reqroll >> ANGLES_120Deg)
					&&	(reqroll << ANGLES_240Deg)
					)
					ai.desiredroll = reqroll;
				else
					ai.desiredroll = ANGLES_180Deg;
				SetManoeuvreTime (1000);

				ai.ManStep = PHASE1;
			}
		}
		case PHASE1:
		{

			ACM.FastRoll (ai.desiredroll);
			deltaroll = (SWord) (ai.desiredroll - roll);
			Math_Lib.Pos (deltaroll,deltaroll_pos,deltaroll_sign);
			if  (		( roll >> ANGLES_90Deg)
					&&	(roll << ANGLES_270Deg)
					&&	(deltaroll_pos <ANGLES_30Deg)
				)
				ACM.LiftLimit();
			else
				ACM.SetElevator(0);

			if (deltaroll_pos <ANGLES_20Deg)
			{
				ai.ManStep = PHASE2;
				SetManoeuvreTime (1500);
			}
			break;
		}
 		case PHASE2:
		{
			MOD.Aileron = 0;
			ACM.LiftLimit();
			if  ( 		(!ManoeuvreTimeLeft())
					||  (		(DesiredPitchChk (ANGLES_315Deg,ANGLES_20Deg))
							&&	(		(roll << ANGLES_90Deg)
									||	(roll >> ANGLES_270Deg)
								)						
						)
				)
	 			{
 					ai.manoeuvre = MANOEUVRE_SELECT;
	 			}
	 			break;
		}
	}

}

void	ACMAirStruc::ZoomandDrop ()
{

	ACMMODEL& ACM = *fly.pAcmModel;
	MODEL& MOD = *fly.pModel;

	switch (ai.ManStep)
	{
		case PHASE0:
		{
			SetManoeuvreTime (500);
			MOD.Rudder = 0;
			ACM.Thrust (0);
			ACM.SpeedBrakesOut ();

			ai.ManStep = PHASE1;
		}

		case PHASE1:
		{
			ACM.KeepWingsLevel ();
			ACM.Pitch (ANGLES_40Deg);
			if(!ManoeuvreTimeLeft())
			{
				ACM.Clear ();
				ACM.Thrust (ThrustfromFF());
				ACM.SpeedBrakesIn ();
				SWord	reqdeltahdg,reqdeltahdg_sign;
				UWord	reqdeltahdg_pos;
				reqdeltahdg = 	hdg - HdgIntercept;
	 			Math_Lib.Pos (reqdeltahdg,reqdeltahdg_pos,reqdeltahdg_sign);
				if (reqdeltahdg_pos < ANGLES_30Deg)
				{
					ai.ManStep = PHASE0;
					ai.manoeuvre=MANOEUVRE_TURNINGFIGHT;
				}
				else
				{
					SetManoeuvreTime (500);
					ai.ManStep = PHASE2;
				}
			}

			break;
		}


		case PHASE2:
		{
			ACM.Pitch (ANGLES_290Deg);
			ACM.KeepWingsLevel ();
			if (!ManoeuvreTimeLeft ())
				ai.manoeuvre = MANOEUVRE_SELECT;
			break;
		}

	}


}

void	ACMAirStruc::StraightandLevel ()
{

	ACMMODEL& ACM = *fly.pAcmModel;
	MODEL& MOD = *fly.pModel;


	UByte	FF = FlyingFactor();

	switch (ai.ManStep)
	{
		case PHASE0:
		{
			SetManoeuvreTime (2000);
			MOD.Rudder = 0;
			ACM.Thrust (ThrustfromFF());
			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{
				FP	Mach = MOD.Inst.I_MachNo;
			if (Mach < 0.5)
				ACM.Thrust (ThrustfromFF());
			else
				ACM.Thrust (0);

			if (FF > 160)
			{
				if (Mach > 0.9)
					Mach = 0.9;
				if (Mach < 0.3)
					Mach = 0.3;

				ANGLES desiredpitch;
				SWord deltapitch;
				deltapitch = ANGLES_5Deg * ((Mach - 0.3)/0.6);
				desiredpitch = (Angles)((SWord)ANGLES_355Deg + deltapitch);
				ACM.Pitch (desiredpitch);

			}else
				ACM.Pitch (ANGLES_1Deg);
			ACM.KeepWingsLevel ();
			if (!ManoeuvreTimeLeft ())
				ai.manoeuvre = MANOEUVRE_SELECT;
			break;
		}
	}
}

void	ACMAirStruc::SpinOut ( )

{
	SWord	deltaroll;
	UWord	deltayaw_pos;
	SWord	deltayaw_sign;

	ACMMODEL& ACM = *fly.pAcmModel;
	MODEL& MOD = *fly.pModel;

	
	switch (ai.ManStep)
	{
		case PHASE0:
		{
			ACM.Thrust (0);
			ACM.SetElevator(-MAXELEVATOR/2);
			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{
			if (MOD.RotVel.y > 0)
			{
				MOD.Rudder = MAXRUDDER;
			}else
			{
				MOD.Rudder = -MAXRUDDER;
			}
			ai.ManStep = PHASE2;
			SetManoeuvreTime (2000);
			break;
		}
		case PHASE2:
		{
			ACM.SetElevator(-MAXELEVATOR);
			if (!ManoeuvreTimeLeft())
			{
				ai.ManStep = PHASE0;
				ACM.SetElevator(0);
				MOD.Rudder = 0;
				ai.manoeuvre = MANOEUVRE_SPINRECOVERY;

			}
			break;
		}
	}

}

void	ACMAirStruc::DiveforHome ()
{
	ACMMODEL& ACM = *fly.pAcmModel;
	switch (ai.ManStep)
	{
		case PHASE0:
		{
 			ACM.Thrust(100);
			ai.ManStep = PHASE1;
			InterceptandRange (&ai.homebase->World);
			ai.desiredhdg = HdgIntercept; 
			SetManoeuvreTime(1500);
		}
		case PHASE1:
		{
			if (World.Y < FT_1000)
				ACM.VelPitch(ANGLES_0Deg);
			else
				ACM.VelPitch(ANGLES_345Deg);
			SWord desroll = FindRequiredRoll(hdg - ai.desiredhdg, CombatReqBankData);
			ACM.FastRoll(desroll);

			if(!TimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;
		}
	}

}

void	ACMAirStruc::GoHome ( )

{
	ACMMODEL& ACM = *fly.pAcmModel;
	MODEL& MOD = *fly.pModel;

 	SLong	temp_range;
 
 	temp_range = Range; 	
 	switch (ai.ManStep)
 	{
 		case PHASE0:
 		{
			MOD.Rudder = 0;
  			MoveToThrust (100);
 			SetManoeuvreTime (2000);
 			ai.ManStep = PHASE1;

			ACM.Thrust (ThrustfromFF());

			if (ai.homebase)
				InterceptandRange (&ai.homebase->World);
			else
				ai.manoeuvre = MANOEUVRE_SELECT;
 			ai.desiredhdg = HdgIntercept; 
			Range = temp_range;
 			if	(		TargetOnSubjectTail(ANGLES_10Deg)
 					&&	(Range < 2 * WEAPONSRANGE)
 					&&	(ai.combatskill >= SKILL_REGULAR)
 				)
 				ai.desiredhdg = HdgIntercept + ANGLES_20Deg; 

 		}
 		case PHASE1:
 		{
			Range = temp_range; 	
			if (Range < DANGERRANGE)
			{
				ai.manoeuvre = MANOEUVRE_SELECT;
			}
			if  (!ManoeuvreTimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;


				FP	Mach = MOD.Inst.I_MachNo;
				if (Mach > 0.9)
					Mach = 0.9;
				if (Mach < 0.3)
					Mach = 0.3;

				ANGLES desiredpitch;
				SWord deltapitch;
				deltapitch = ANGLES_5Deg * ((Mach - 0.3)/0.6);
				desiredpitch = (Angles)((SWord)ANGLES_355Deg + deltapitch);

 			MoveToHdg (ai.desiredhdg, desiredpitch);
 		}
 	}

}

void	ACMAirStruc::MakeForFriendly ( )

{
	
}

void	ACMAirStruc::MoveAway ()
{
	ACMMODEL& ACM = *fly.pAcmModel;
	MODEL& MOD = *fly.pModel;

	switch(ai.ManStep)
	{
		case PHASE0:
		{
			MOD.Rudder = 0;
			ACM.Thrust (ThrustfromFF());
			SetManoeuvreTime(500);
			ai.ManStep = PHASE1;
		}

		case PHASE1:
		{
			ACM.VelPitch(ANGLES_345Deg);
			SWord reqroll = FindRequiredRoll(hdg - HdgIntercept + ANGLES_180Deg, CombatReqBankData);
			ACM.FastRoll(reqroll);
			if(!TimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;
		}
	}
}	

void	ACMAirStruc::HeadOnOffset ( )

{
	ACMMODEL& ACM = *fly.pAcmModel;
	MODEL& MOD = *fly.pModel;
	AirStrucPtr	unfriendly = *ai.unfriendly;

	SLong temp_range;
	temp_range = Range; 	
	COORDS3D	target;
	SWord c,s;
	SWord newhdg;
	UByte	FF; 
	SWord	reqdeltahdg;


	switch (ai.ManStep)
	{
		case PHASE0:
		{
			MOD.Rudder = 0;
			ACM.Thrust (ThrustfromFF());
			SetManoeuvreTime (2000);
			SWord dhdg = HdgIntercept - hdg;
			if ((dhdg) > 0)
				ai.desiredhdg = ANGLES_90Deg;
			else
				ai.desiredhdg = ANGLES_270Deg;
			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{

			ANGLES bca = BestClimbAngle();
			if (PitchIntercept > bca )
				ACM.VelPitch (bca);
			else
				ACM.Pitch (PitchIntercept);




			ANGLES desiredhdg = ai.desiredhdg;
			ANGLES unfHdgIntercept = HdgIntercept;
			SLong	unfRange = Range;
			newhdg = unfriendly->hdg + ai.desiredhdg;

			Math_Lib.high_sin_cos((Angles)newhdg,s,c);
			target.X = unfriendly->World.X + ((BREAKTURNRADIUS * s) >> ANGLES_SHIFT);
			target.Y = unfriendly->World.Y;
			target.Z = unfriendly->World.Z + ((BREAKTURNRADIUS * c) >> ANGLES_SHIFT);
			InterceptandRange (&target);
			desiredhdg = HdgIntercept;

			SWord	reqdeltahdg = hdg - desiredhdg;
		 	ANGLES reqroll = (Angles)FindRequiredRoll (reqdeltahdg,CombatReqBankData);
			if  (		(reqroll >> ANGLES_30Deg)
					&&	(reqroll << ANGLES_180Deg)
				)
				reqroll = ANGLES_30Deg;
			if  (		(reqroll << ANGLES_330Deg)
					&&	(reqroll >> ANGLES_180Deg)
				)	
				reqroll = ANGLES_330Deg;

			ACM.Roll (reqroll);

			if (unfRange < Range)
				Range = unfRange;
			if  (!ManoeuvreTimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;
			if	(		(SubjectOnTargetTail(ANGLES_85Deg))
					||	(TargetOnSubjectTail(ANGLES_85Deg))
				)
			{
		  		ai.ManStep = PHASE0;
				ai.manoeuvre = MANOEUVRE_TURNINGFIGHT;						
			}else if (Range < (BREAKTURNRADIUS))
			{
				FF = Math_Lib.rnd(4);
				if (		(FF  < 2)
						&&	(		(unfriendly->roll >> ANGLES_30Deg)
								&&	(unfriendly->roll << ANGLES_330Deg)
							)
					)
				{
					reqdeltahdg = 	hdg - unfHdgIntercept;
					if (reqdeltahdg < 0)
					{
						ai.desiredroll = ANGLES_85Deg;
						ai.desiredhdg = ANGLES_90Deg + hdg;
					}else
					{
						ai.desiredhdg = ANGLES_270Deg + hdg;
						ai.desiredroll = ANGLES_275Deg;
					}
					ai.ManStep = PHASE2;
				}else
				{
					ai.ManStep = PHASE3;
				}
			}
			break;
		}
		case PHASE2:
		{
			ACM.Roll (ai.desiredroll);
			ACM.ZeroSpecificPower();
			if (ChkAtDesiredHdg (ai.desiredhdg,ANGLES_5Deg))
			{
		  		ai.ManStep = PHASE0;
				ai.manoeuvre = MANOEUVRE_TURNINGFIGHT;						
			}
			break;
		}
		case PHASE3:
		{
				ACM.Pitch (PitchIntercept);
			ANGLES desiredhdg = ai.desiredhdg;

			newhdg = unfriendly->hdg + ai.desiredhdg;
			Math_Lib.high_sin_cos((Angles)newhdg,s,c);
			target.X = unfriendly->World.X + ((BREAKTURNRADIUS * s) >> ANGLES_SHIFT);
			target.Y = unfriendly->World.Y;
			target.Z = unfriendly->World.Z + ((BREAKTURNRADIUS * c) >> ANGLES_SHIFT);
			InterceptandRange (&target);
			desiredhdg = HdgIntercept;

			SWord	reqdeltahdg = hdg - desiredhdg;
		 	SWord reqroll = FindRequiredRoll (reqdeltahdg,CombatReqBankData);
			if  (		(reqroll >> ANGLES_30Deg)
					&&	(reqroll << ANGLES_180Deg)
				)
				reqroll = ANGLES_30Deg;
			if  (		(reqroll << ANGLES_330Deg)
					&&	(reqroll >> ANGLES_180Deg)
				)	
				reqroll = ANGLES_330Deg;

			ACM.Roll ((Angles)reqroll);

			if  (!ManoeuvreTimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;
			else if	(		(SubjectOnTargetTail(ANGLES_80Deg))
					||	(TargetOnSubjectTail(ANGLES_80Deg))
				)
			{
				if  (		(unfriendly->roll << ANGLES_30Deg)
						||	(unfriendly->roll >> ANGLES_330Deg)
					)
				{
			  		ai.ManStep = PHASE0;
					ai.manoeuvre = MANOEUVRE_TURNINGFIGHT;						

				}else 
				{
					if (		(roll >> ANGLES_30Deg)
							&&	(roll << ANGLES_180Deg)
						)
					{
						ai.desiredroll = ANGLES_85Deg;
						ai.desiredhdg = ANGLES_90Deg + hdg;
					}else if (	(roll << ANGLES_330Deg)
								&&	(roll >> ANGLES_180Deg)
							 )
					{
						ai.desiredhdg = ANGLES_270Deg + hdg;
						ai.desiredroll = ANGLES_275Deg;
					}else if ((hdg - HdgIntercept) < 0)
					{
						ai.desiredroll = ANGLES_85Deg;
						ai.desiredhdg = ANGLES_90Deg + hdg;
					}else
					{
						ai.desiredhdg = ANGLES_270Deg + hdg;
						ai.desiredroll = ANGLES_275Deg;
					}
					
			  		ai.ManStep = PHASE4;
				}
			}		
			break;

		}
		case PHASE4:
		{
			ACM.Roll (ai.desiredroll);
			ACM.ZeroSpecificPower();
			if (ChkAtDesiredHdg (ai.desiredhdg,ANGLES_5Deg))
			{
		  		ai.ManStep = PHASE0;
				ai.manoeuvre = MANOEUVRE_TURNINGFIGHT;						
			}

		}
	}
}

void	ACMAirStruc::StayWithPrey ( )

{
	
}

void	ACMAirStruc::Immelmann ( )

{
	AirStrucPtr	unfriendly = *ai.unfriendly;

	ACMMODEL& ACM = *fly.pAcmModel;
	MODEL& MOD = *fly.pModel;

	switch (ai.ManStep)
	{
		case PHASE0:
		{
			MOD.Rudder = 0;
			ACM.Thrust (100);
			SetManoeuvreTime (2000);
			if (		(MOD.Inst.I_MachNo != 0)
					&&	(MOD.Inst.I_MachNo < 0.55)
				)
			{
				ai.manoeuvre = MANOEUVRE_TURNINGFIGHT;
			}else
				ai.ManStep = PHASE1;
			break;
		}
		case PHASE1:
		{
			ACM.Pitch (ANGLES_355Deg);
			if (!ManoeuvreTimeLeft ())
				ai.manoeuvre = MANOEUVRE_SELECT;
			if (MOD.Inst.I_MachNo > 0.6)
			{
				ai.desiredroll = ANGLES_0Deg;
				SetManoeuvreTime (1000);
				ai.ManStep = PHASE2;
			}
			break;
		}
		case PHASE2:
		{
			SWord 	deltaroll;
			UWord	deltaroll_pos;
		 	SWord	deltaroll_sign;
			ACM.Roll (ai.desiredroll);
 			deltaroll = (SWord) (ai.desiredroll - roll);
 			Math_Lib.Pos (deltaroll,deltaroll_pos,deltaroll_sign);
 			if (deltaroll_pos <ANGLES_5Deg)
			{
				ai.ManStep = PHASE3;
				SetManoeuvreTime (1000);
				ai.desiredhdg = hdg;
			}
			if (!ManoeuvreTimeLeft ())
				ai.manoeuvre = MANOEUVRE_SELECT;
			break;
		}
		case PHASE3:
		{
			ACM.LiftLimit();
			ACM.Roll (ANGLES_0Deg);
 			if  (	(roll >> ANGLES_90Deg)
				&&	(roll << ANGLES_270Deg)
				)
			{
				ai.ManStep = PHASE4;
				SetManoeuvreTime (1000);
			}
			if (!ManoeuvreTimeLeft ())
				ai.manoeuvre = MANOEUVRE_SELECT;
			break;
		}
		case PHASE4:
		{
			SWord 	deltaroll;
			UWord	deltaroll_pos;
		 	SWord	deltaroll_sign;
			Float fpitch,fhdg;
			COORDS3D	target;
			target = ai.unfriendly->World;

			ANGLES reqroll = roll + GetRequiredRoll(*(rotitem*)this, (COORDS3D)target, fpitch, fhdg );
			ACM.Roll (reqroll);

			int ele = MOD.Elevator + MODEL_DT * 3000;
			if (ele >0)
				ele = 0;
			ACM.SetElevator(ele);
			
			deltaroll = (SWord) (reqroll - roll);
			Math_Lib.Pos (deltaroll,deltaroll_pos,deltaroll_sign);
			if (deltaroll_pos <ANGLES_5Deg)
			{
				ai.ManStep = PHASE5;
				SetManoeuvreTime (1000);
			}
			if (!ManoeuvreTimeLeft ())
				ai.manoeuvre = MANOEUVRE_SELECT;
			break;
		}
		case PHASE5:
		{
			ACM.KeepWingsLevel ();
			ACM.LiftLimit();
			if   (	(DesiredPitchChk (ANGLES_0Deg, ANGLES_10Deg))
				 ||	(!ManoeuvreTimeLeft ())
				 )
				ai.manoeuvre = MANOEUVRE_SELECT;

		}
	}



}

void ACMAirStruc::ImmelmannTurn()
{
	ACMMODEL& ACM = *fly.pAcmModel;

	switch (ai.ManStep)
	{
		case PHASE0:
		{
			ACM.Thrust(100);
			ACM.SetRudder(0);
			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{
			ACM.Pitch(ANGLES_90Deg);
			ACM.FastRoll(ANGLES_0Deg);
			if(pitch > ANGLES_60Deg)
				ai.ManStep = PHASE2;
			break;
		}
		case PHASE2:
		{
			ACM.Pitch(ANGLES_90Deg);
			
			SWord desroll = ANGLES_180Deg + SWord(hdg) - SWord(HdgIntercept);
			SWord deltaroll = desroll - roll;

			SWord deltahdg = HdgIntercept - hdg;
			if(deltaroll > 0)
				ACM.SetAileron(32767);
			else
				ACM.SetAileron(-32767);

			if((-deltaroll < ANGLES_10Deg) && (deltaroll < ANGLES_10Deg))
			{
				ai.ManStep = PHASE3;
				SetManoeuvreTime(256);
			}
			break;
		}
		case PHASE3:
		{
			ACM.FastRoll(ANGLES_180Deg);
			ACM.LiftLimit();
			if(SWord(pitch) < ANGLES_45Deg)
			{
				ai.manoeuvre = MANOEUVRE_TURNINGFIGHT;
				ai.ManStep = 0;
			}
			break;
		}
	}
}

void	ACMAirStruc::ClimbforHome ( )
{
	ACMMODEL& ACM = *fly.pAcmModel;
	switch (ai.ManStep)
	{
		case PHASE0:
		{
 			ACM.Thrust(100);
			ai.ManStep = PHASE1;
			InterceptandRange (&ai.homebase->World);
			ai.desiredhdg = HdgIntercept; 
			SetManoeuvreTime(1500);
		}
		case PHASE1:
		{
			if(vel_ < classtype->bestclimbvel)
				ACM.VelPitch(ANGLES_0Deg);
			else
				ACM.VelPitch(ANGLES_15Deg);
			SWord desroll = FindRequiredRoll(hdg - ai.desiredhdg, CombatReqBankData);
			ACM.FastRoll(desroll);

			if(!TimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;
		}
	}

}

void	ACMAirStruc::StraightDive ()
{
	ACMMODEL& ACM = *fly.pAcmModel;
	MODEL& MOD = *fly.pModel;

	switch (ai.ManStep)
	{
		case PHASE0:
		{
			MOD.Rudder = 0;
			SetManoeuvreTime (2000);
			ACM.Thrust (ThrustfromFF());

			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{
			ACM.FastRoll (ANGLES_0Deg);
			ACM.Pitch (ANGLES_330Deg);
			if (MOD.Pos.y < FT_2000)
				ai.manoeuvre = MANOEUVRE_SELECT;
			if  (!ManoeuvreTimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;
			break;
		}
	}


}

void	ACMAirStruc::StandOnTail ()
{
	ACMMODEL& ACM = *fly.pAcmModel;
	MODEL& MOD = *fly.pModel;

	switch (ai.ManStep)
	{
		case PHASE0:
		{
			MOD.Rudder = 0;
			SetManoeuvreTime (2000);
			ACM.Thrust (100);

			ACM.ClimbRate (0);
			ACM.KeepWingsLevel ();
			ai.ManStep = PHASE1;
			break;
		}

		case PHASE1:
		{
			if (MOD.Speed > 200)
			{

				ACM.Clear ();
				ACM.Thrust (100);

				ai.ManStep = PHASE2;
			}
			break;
		}

		case PHASE2:
		{
 			if (!ManoeuvreTimeLeft())
 				ai.manoeuvre = MANOEUVRE_SELECT;

			break;
		}
	}

}
void	ACMAirStruc::ShootToFrighten ( )

{
	ACMMODEL& ACM = *fly.pAcmModel;
	switch (ai.ManStep)
	{
		case PHASE0:
		{
			ACM.Clear ();
			SetManoeuvreTime (1000);
			ACM.maxdeltaforclosework = 0.0;
			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{
			SWord	reqdeltahdg,reqdeltahdg_sign;
			UWord	reqdeltahdg_pos;
			COORDS3D	target;
			SLong		time;
			MODEL& MOD = *fly.pModel;
			AirStrucPtr	unfriendly = *ai.unfriendly;

			reqdeltahdg = 	Rads2Rowan(MOD.fHdg) - HdgIntercept;
			Math_Lib.Pos (reqdeltahdg,reqdeltahdg_pos,reqdeltahdg_sign);

			if (		(Range < METRES400)
					&&	(reqdeltahdg_pos < (SWord)ANGLES_30Deg)
				)		
			{
				time = Range / bob_ai_muzzle(this);
				target.X = ai.unfriendly->World.X + (unfriendly->vel_x * time ) / 1000;
				target.Y = ai.unfriendly->World.Y + (unfriendly->vel_y * time ) / 1000;
				target.Z = ai.unfriendly->World.Z + (unfriendly->vel_z * time ) / 1000;
				InterceptandRange (&target);
			}else
				target = ai.unfriendly->World;

			TurnFightPhase1(HdgIntercept, TRUE, ANGLES_0Deg, target);
			if (		(Range < ENGAGERANGE)
					&&	((unfriendly->vel_ - vel_) > 0)
					&&	(		(unfriendly->roll << ANGLES_10Deg)
							||	(unfriendly->roll >> ANGLES_350Deg)
						)
				)	
			{
						FireABullet(100);
						if	(	(		(unfriendly->ai.morale < MORALE_GOOD)
									||	(unfriendly->ai.combatskill < SKILL_VETERAN)
								)
								&&
								(ai.unfriendly != Persons2::PlayerGhostAC)
							)
						{
							unfriendly->ai.manoeuvre = MANOEUVRE_PANICTURN;
							unfriendly->ai.ManStep = PHASE0;
						}
			}


		}
	}



}
void	ACMAirStruc::ShootTooEarly()
{
	ACMMODEL& ACM = *fly.pAcmModel;
	switch (ai.ManStep)
	{
		case PHASE0:
		{
			ACM.Clear ();
			SetManoeuvreTime (1000);
			ACM.maxdeltaforclosework = 0.0;
			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{
			SWord	reqdeltahdg,reqdeltahdg_sign;
			UWord	reqdeltahdg_pos;
			COORDS3D	target;
			SLong		time;
			MODEL& MOD = *fly.pModel;
			AirStrucPtr	unfriendly = *ai.unfriendly;

			target = ai.unfriendly->World;

			reqdeltahdg = 	Rads2Rowan(MOD.fHdg) - HdgIntercept;
			Math_Lib.Pos (reqdeltahdg,reqdeltahdg_pos,reqdeltahdg_sign);

			if((Range < METRES400) && (reqdeltahdg_pos < (SWord)ANGLES_30Deg))		
			{
				time = (10000 * Range) / bob_ai_muzzle(this);
				target.X = ai.unfriendly->World.X + (unfriendly->vel_x * time ) / 10000;
				target.Y = ai.unfriendly->World.Y + (unfriendly->vel_y * time ) / 10000;
				target.Z = ai.unfriendly->World.Z + (unfriendly->vel_z * time ) / 10000;
				InterceptandRange (&target);
			}else
				target = ai.unfriendly->World;

			if((Range < ENGAGERANGE) && (vel_ > unfriendly->vel_))	
				FireABullet(100);

			TurnFightPhase1(HdgIntercept, TRUE, ANGLES_0Deg, target);
		}
	}

}

ANGLES	AirStruc::BestClimbAngle()
{
	SWord LocalBestClimbPitch = CalcBestClimbPitch();
	return(Angles(LocalBestClimbPitch));
}

void	ACMAirStruc::GainHeight ( )

{
	
	ACMMODEL& ACM = *fly.pAcmModel;
	MODEL& MOD = *fly.pModel;

	switch (ai.ManStep)
	{
		case PHASE0:
		{
			SWord reqdeltahdg = 	hdg - HdgIntercept;
			ACM.Thrust (ThrustfromFF());
			SetManoeuvreTime (1500);
#if defined(BOB_LINUX)
			if (bdg_energymode(this) && (ai.combatskill >= SKILL_ACE))
				SetManoeuvreTime (600);
#endif
			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{

			SWord reqpitch = CalcBestClimbPitch();
			SLong climbvel = CalcBestClimbSpeed();
			SLong deltapitch = (vel_ - climbvel) * 2.0 / 1000.0;
			MODLIMIT(deltapitch, reqpitch);
			reqpitch += deltapitch;
			ACM.VelPitch(reqpitch);

			InterceptandRange(ai.unfriendly);
			SWord	reqdeltahdg = HdgIntercept - hdg;
#if defined(BOB_LINUX)
			if (bdg_energymode(this) && (ai.combatskill >= SKILL_ACE) && getenv("BOB_TRACE_ENERGY"))
			{	static unsigned s_m = 0; if (!(s_m++ % 50))
					fprintf(stderr, "[sunclimb] gate world=%d sunpos=(%d,%d,%d) sunhdg=%d range=%d\n", mobileitem::currworld ? 1 : 0,
					        mobileitem::currworld ? int(mobileitem::currworld->sunpos.X) : 0, mobileitem::currworld ? int(mobileitem::currworld->sunpos.Y) : 0,
					        mobileitem::currworld ? int(mobileitem::currworld->sunpos.Z) : 0,
					        mobileitem::currworld ? int(UWord(mobileitem::currworld->sunhdg)) * 360 / 65536 : 0, int(Range / 100)); }
			if (	bdg_energymode(this) && (ai.combatskill >= SKILL_ACE) && mobileitem::currworld
				&&	(mobileitem::currworld->sunpos.Y > 0) && (Range < 400000)	)
			{
				reqdeltahdg = SWord(mobileitem::currworld->sunhdg) - hdg;
				{	static unsigned s_n = 0; if (getenv("BOB_TRACE_ENERGY") && !(s_n++ % 50))
						fprintf(stderr, "[sunclimb] hdg=%d sunhdg=%d sunpitch=%d delta=%d range=%d\n", int(UWord(hdg)) * 360 / 65536,
						        int(UWord(mobileitem::currworld->sunhdg)) * 360 / 65536, int(SWord(mobileitem::currworld->sunpitch)) * 360 / 65536,
						        int(reqdeltahdg) * 360 / 65536, int(Range / 100)); }
				if ((reqdeltahdg < SWord(ANGLES_10Deg)) && (reqdeltahdg > -SWord(ANGLES_10Deg)))
				{
					ACM.FastRoll(ANGLES_0Deg);
					if (!ManoeuvreTimeLeft())
						ai.manoeuvre = MANOEUVRE_SELECT;
					break;
				}
				ACM.FastRoll((reqdeltahdg > 0) ? ANGLES_60Deg : ANGLES_300Deg);
				if (!ManoeuvreTimeLeft())
					ai.manoeuvre = MANOEUVRE_SELECT;
				break;
			}
#endif
			if(reqdeltahdg > 0)
				ACM.FastRoll(ANGLES_30Deg);
			else
				ACM.FastRoll(ANGLES_330Deg);

			if  (		(!ManoeuvreTimeLeft())
				)
				ai.manoeuvre = MANOEUVRE_SELECT;
			
			
			
			break;	
			
		}

	}

}

void	ACMAirStruc::LagRoll()
{

	HighYoYo();

}

void	ACMAirStruc::ExtensionManoeuvre()
{
	ACMMODEL& ACM = *fly.pAcmModel;
	MODEL&    MOD = *fly.pModel;
#if defined(BOB_LINUX)
	extern bool bdg_ext_fly(AirStrucPtr); if (bdg_ext_fly(this)) return;
#endif

	switch(ai.ManStep)
	{
		case PHASE0:
		{
			MOD.Rudder = 0;
			ACM.Thrust(100);
			ai.desiredroll = roll;
			ai.desiredpitch = -PitchIntercept;
			SetManoeuvreTime(500);
			ai.ManStep = PHASE1;
		}

		case PHASE1:
		{
			SLong desroll = (ai.desiredroll * manoeuvretime) / 500;
			ACM.FastRoll(desroll);
			ACM.VelPitch(ai.desiredpitch);
			if(!TimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;
		}
	}

}


void	ACMAirStruc::DivingSpin()
{
	ACMMODEL& ACM = *fly.pAcmModel;

	switch(ai.ManStep)
	{
		case 0:
		{
			ACM.Thrust(100);
			ACM.SetRudder(0);
			ai.ManStep = 1;
			SetManoeuvreTime(1000);
		}
		case 1:
		{
			SWord deltapitch = pitch - ANGLES_345Deg;
			SWord desroll = ANGLES_90Deg - deltapitch;
			if(SWord(roll) < 0)
				desroll *= -1;
			ACM.FastRoll(desroll);
			ACM.LiftLimit();
			if(!TimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;
		}
	}
	
}

void	ACMAirStruc::ReverseTurn()
{
	ACMMODEL& ACM = *fly.pAcmModel;
	MODEL& MOD = *fly.pModel;

	switch (ai.ManStep)
	{
		case PHASE0:
		{
			MOD.Rudder = 0;
			ACM.Thrust(100);
			ACM.SetElevator(0);

			ai.desiredroll = ANGLES_85Deg;
			if(roll > 0)
				ai.desiredroll = -ai.desiredroll; 

			ai.ManStep = PHASE1;
			SetManoeuvreTime(500);
		}
		case PHASE1:
		{
			ACM.FastRoll (ai.desiredroll);
			SWord dRoll = SWord(roll) - SWord(ai.desiredroll);
			if((dRoll < ANGLES_10Deg) && (-dRoll < ANGLES_10Deg))
				ACM.LiftLimit();

			if(!ManoeuvreTimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;
		}
	}
}

void	ACMAirStruc::SelfAsBait()
{

	ACMMODEL& ACM = *fly.pAcmModel;
	MODEL& MOD = *fly.pModel;
	SWord	reqdeltahdg;
	reqdeltahdg = 	hdg - HdgIntercept;

	switch (ai.ManStep)
	{
		case PHASE0:
		{
			MOD.Rudder = 0;
			ACM.Thrust (50);
			SetManoeuvreTime (1500);
			if (roll << ANGLES_90Deg)
				ai.desiredroll = ANGLES_30Deg;
			else
				ai.desiredroll = ANGLES_330Deg;

			ai.ManStep = PHASE1;

		}
		case PHASE1:
		{
			ACM.Roll (ai.desiredroll);
			if (ChkAtDesiredRoll(ai.desiredroll, ANGLES_5Deg))
				ACM.Pitch (ANGLES_10Deg);
			ACM.MinHeight (FT_2000);

			if  (		(Range < WEAPONSRANGE)
					||	(!ManoeuvreTimeLeft())
				)
			{
				ai.manoeuvre = MANOEUVRE_TURNINGFIGHT;
				ai.ManStep = PHASE0;
			}


		}
	}

}
void	ACMAirStruc::Jink()
{
	ACMMODEL& ACM = *fly.pAcmModel;
	MODEL& MOD = *fly.pModel;
#if defined(BOB_LINUX)
	extern bool bdg_maxjink_fly(AirStrucPtr); if (bdg_maxjink_fly(this)) return;
#endif

	switch (ai.ManStep)
 	{
 		case PHASE0:
 		{
 			SetManoeuvreTime (500);
 			ai.desiredhdg = (Angles)(1 + Math_Lib.rnd(2));
 			ai.ManStep = PHASE1;
 			if (MOD.Aileron >= 0)
			{
				ai.desiredroll = ANGLES_90Deg;
				ACM.SetAileron(32767);
			}
			else
			{
				ai.desiredroll = ANGLES_270Deg;
 				ACM.SetAileron(-32767);
			}
 		}
 		case PHASE1:
 		{
			SWord 	deltaroll;
			UWord	deltaroll_pos;
		 	SWord	deltaroll_sign;

			deltaroll = (SWord) (ai.desiredroll - roll);
			Math_Lib.Pos (deltaroll,deltaroll_pos,deltaroll_sign);
			if (deltaroll_pos <ANGLES_10Deg)
				ACM.LiftLimit();
			ACM.FastRoll(ai.desiredroll);
 			if (!ManoeuvreTimeLeft())
 			{
				ai.desiredhdg--;
				if (((SWord)ai.desiredhdg) <0)
 					ai.manoeuvre = MANOEUVRE_SELECT;
				else
				{
					if (Math_Lib.rnd(2) == 0)
						ai.desiredroll = (Angles)(ANGLES_50Deg + Math_Lib.rnd((SWord)(ANGLES_45Deg)));
					else	
						ai.desiredroll = (Angles)(ANGLES_260Deg+ Math_Lib.rnd((SWord)(ANGLES_45Deg)));
		 			SetManoeuvreTime (200 + Math_Lib.rnd(300));
				}
 			}
 			break;
 		}
 	}


}
void	ACMAirStruc::BreakTurn()
{
	SWord	reqdeltahdg;
	ACMMODEL& ACM = *fly.pAcmModel;
	MODEL& MOD = *fly.pModel;
#if defined(BOB_LINUX)
	extern bool bdg_maxbreak_fly(AirStrucPtr); if (bdg_maxbreak_fly(this)) return;
#endif

	reqdeltahdg = 	hdg - HdgIntercept;


	switch (ai.ManStep)
	{
		case PHASE0:
		{
			MOD.Rudder = 0;
			ACM.Thrust (ThrustfromFF());

			SetManoeuvreTime (200);
			RndVal	rndnum = Math_Lib.rnd();
			if (FlyingFactor() > 120)
			{
				if (reqdeltahdg < 0)
					ai.desiredroll = ANGLES_85Deg;
				else
					ai.desiredroll = ANGLES_275Deg;
			}else
			{
				if (rndnum > RND50PC)
					ai.desiredroll = ANGLES_60Deg;
				else
					ai.desiredroll = ANGLES_300Deg;
			}
			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{

			ACM.FastRoll (ai.desiredroll);

		 	SWord 	deltaroll;
		 	UWord	deltaroll_pos;
		 	SWord	deltaroll_sign;
 			deltaroll = (SWord) (ai.desiredroll - roll);
 			Math_Lib.Pos (deltaroll,deltaroll_pos,deltaroll_sign);
 			if (deltaroll_pos <ANGLES_5Deg)
				ACM.LiftLimit();

			if(!ManoeuvreTimeLeft())
					ai.manoeuvre = MANOEUVRE_SELECT;
			break;
		}

		case PHASE2:
		{
			COORDS3D	target = ai.unfriendly->World;
			TurnFightPhase1(HdgIntercept, TRUE, ANGLES_0Deg, target);
			if  (		(!ManoeuvreTimeLeft())
				)
				ai.manoeuvre = MANOEUVRE_SELECT;
		}
	}
}

void	ACMAirStruc::LazyTurn()
{
	ACMMODEL& ACM = *fly.pAcmModel;
	MODEL& MOD = *fly.pModel;

	switch (ai.ManStep)
	{
		case PHASE0:
		{
			MOD.Rudder = 0;
			ACM.Thrust (80);

			SetManoeuvreTime (2000);
   			RndVal	rndnum = Math_Lib.rnd();
			if (rndnum > RND50PC)
				ai.desiredroll = ANGLES_60Deg;
			else
				ai.desiredroll = ANGLES_300Deg;

			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{
			ACM.Roll (ai.desiredroll);
			SWord pitch = PitchIntercept;
			if (pitch > ANGLES_10Deg)
				pitch = ANGLES_10Deg;
			if (pitch < ANGLES_2Deg)
				pitch = ANGLES_2Deg;
			ACM.Pitch (pitch);
			ACM.MinHeight (FT_2000);
			if((!ManoeuvreTimeLeft()) || ((Range < WEAPONSRANGE) && (ai.morale > MORALE_GOOD)) )
				ai.manoeuvre = MANOEUVRE_SELECT;
		}
	}

}
void	ACMAirStruc::Break180()
{
	ACMMODEL& ACM = *fly.pAcmModel;
	MODEL& MOD = *fly.pModel;
 	SWord 	deltaroll;
 	UWord	deltaroll_pos;
 	SWord	deltaroll_sign;
	AirStrucPtr	unfriendly = *ai.unfriendly;


	switch (ai.ManStep)
	{
		case PHASE0:
		{
			MOD.Rudder = 0;
			ACM.Thrust (ThrustfromFF());
			ai.desiredroll = ANGLES_180Deg;
			SetManoeuvreTime (1000);

			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{

			ACM.FastRoll (ai.desiredroll);
			deltaroll = (SWord) (ai.desiredroll - roll);
			Math_Lib.Pos (deltaroll,deltaroll_pos,deltaroll_sign);
			if (deltaroll_pos <ANGLES_10Deg)
			{
				ai.ManStep = PHASE2;
				SetManoeuvreTime (1500);
			}
			break;
		}
 		case PHASE2:
		{
			MOD.Aileron = 0;
			ACM.LiftLimit();
			if  ( 		(!ManoeuvreTimeLeft())
					||  (		(DesiredPitchChk (ANGLES_270Deg,ANGLES_10Deg))
						)
				)
	 			{
 					ai.manoeuvre = MANOEUVRE_TURNINGFIGHT;
					ai.ManStep = PHASE0;
	 			}
	 			break;
		}
	}

}

void	ACMAirStruc::BreakLow()
{
	ACMMODEL& ACM = *fly.pAcmModel;

 	switch (ai.ManStep)
 	{
 		case PHASE0:
 		{
			ACM.SetRudder(0);
 			MoveToThrust(100);
			if(SWord(HdgIntercept - hdg) > 0)
				ai.desiredroll = ANGLES_135Deg;
			else
				ai.desiredroll = ANGLES_225Deg;
			ai.ManStep = PHASE1;
			SetManoeuvreTime(500);
 			break;	
 		}
 		case PHASE1:
 		{	
			ACM.FastRoll(ai.desiredroll);
 			ACM.LiftLimit();
			if(!TimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;
		}
	}
}

void	ACMAirStruc::BreakHigh()
{
	ACMMODEL& ACM = *fly.pAcmModel;

 	switch (ai.ManStep)
 	{
 		case PHASE0:
 		{
			ACM.SetRudder(0);
 			MoveToThrust(100);
			if(SWord(HdgIntercept - hdg) > 0)
				ai.desiredroll = ANGLES_45Deg;
			else
				ai.desiredroll = ANGLES_315Deg;
			ai.ManStep = PHASE1;
			SetManoeuvreTime(500);
 			break;	
 		}
 		case PHASE1:
 		{	
			ACM.FastRoll(ai.desiredroll);
 			ACM.LiftLimit();
			if(!TimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;
		}
	}
	 
}

void	ACMAirStruc::Break90()
{
	ACMMODEL& ACM = *fly.pAcmModel;

 	switch (ai.ManStep)
 	{
 		case PHASE0:
 		{
			ACM.SetRudder(0);
 			MoveToThrust(100);
			if(SWord(HdgIntercept - hdg) > 0)
				ai.desiredroll = ANGLES_90Deg;
			else
				ai.desiredroll = ANGLES_270Deg;
			ai.ManStep = PHASE1;
			SetManoeuvreTime(500);
 			break;	
 		}
 		case PHASE1:
 		{	
			ACM.FastRoll(ai.desiredroll);
 			ACM.LiftLimit();
			if(!TimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;
		}
	}
	 
}

void	ACMAirStruc::HiGBarrelRoll()
{

	ACMMODEL& ACM = *fly.pAcmModel;
	MODEL& MOD = *fly.pModel;

	UByte	FF = FlyingFactor();

	switch(ai.ManStep)
	{
		case PHASE0:
		{
			MOD.Rudder = 0;
			SWord thrust = 100 - FF / 3;
			ACM.Thrust(thrust);
			SetManoeuvreTime(1000);
			ai.ManStep = PHASE1;
			break;
		}
		case PHASE1:
		{
			SWord desroll = ANGLES_60Deg;
			SWord swroll = roll;
			if(swroll < 0)
				desroll *= -1;
			
			ACM.Pitch(0);
			ACM.FastRoll(desroll);
			if((swroll - desroll < ANGLES_5Deg) && (desroll - swroll < ANGLES_5Deg))
			{
				ai.ManStep = PHASE2;
				if(swroll < 0)
					ACM.SetAileron(16384);
				else
					ACM.SetAileron(-16384);
			}
			if(!ManoeuvreTimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;
			break;
		}
		case PHASE2:
		{
			ACM.LiftLimit();
			if(MOD.Aileron > 0) 
				ACM.SetAileron(16384);
			else
				ACM.SetAileron(-16384);
			SWord swroll = roll;
			if((swroll > ANGLES_90Deg) || (-swroll > ANGLES_90Deg))
				ai.ManStep = PHASE3;

			if(!ManoeuvreTimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;
			break;
		}
		case PHASE3:
		{
			ACM.LiftLimit();
			if(MOD.Aileron > 0) 
				ACM.SetAileron(16384);
			else
				ACM.SetAileron(-16384);

			SWord desroll = ANGLES_60Deg;
			if(MOD.Aileron > 0) 
				desroll *= -1;

			SWord swroll = roll;
			if((swroll - desroll < ANGLES_5Deg) && (desroll - swroll < ANGLES_5Deg))
				ai.manoeuvre = MANOEUVRE_SELECT;

			if(!ManoeuvreTimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;
			break;
		}
	}

}
void	ACMAirStruc::UnBalancedFlight()
{
	ACMMODEL& ACM = *fly.pAcmModel;
	MODEL& MOD = *fly.pModel;

 	switch (ai.ManStep)
 	{
 		case PHASE0:
 		{
 			SetManoeuvreTime (200);
			if  (roll << ANGLES_20Deg)
				ai.desiredhdg = hdg + ANGLES_60Deg;
			else if  (roll >> ANGLES_340Deg)
				ai.desiredhdg = hdg - ANGLES_60Deg;
			else if ( roll == ANGLES_0Deg)
			{
				RndVal	rndnum = Math_Lib.rnd();
				if (rndnum > RND50PC)
					ai.desiredhdg = hdg + ANGLES_60Deg;
				else
					ai.desiredhdg = hdg - ANGLES_60Deg;
			}else
 				ai.desiredhdg = hdg;
			ai.desiredroll = (Angles)(2 + Math_Lib.rnd(2));
 			ai.ManStep = PHASE1;
 			if (MOD.Aileron >= 0)
 			{
 				ACM.SetRudder(MAXRUDDER);
 			}else
 			{
 				ACM.SetRudder(-MAXRUDDER);
 			}
			RndVal	rndnum = Math_Lib.rnd();
			if (rndnum > RND50PC)
				ai.desiredpitch = ANGLES_5Deg;
			else
				ai.desiredpitch = ANGLES_355Deg;
 			
 		}
 		case PHASE1:
 		{
 			SWord TempCtrlRudder = ACM.CtrlRudder;
			MoveToHdg (ai.desiredhdg, ai.desiredpitch);
			ACM.CtrlRudder = TempCtrlRudder;
 			if (!ManoeuvreTimeLeft())
 			{
				ai.desiredroll--;
				if (((SWord)ai.desiredroll) < 0)
				{
	 				MOD.Rudder = 0;
					ACM.CtrlRudder = 0;
					ai.manoeuvre = MANOEUVRE_SELECT;
 
				}else
				{
					if (MOD.Rudder > 0)
		 				ACM.SetRudder(-MAXRUDDER);
 					else
		 				ACM.SetRudder(MAXRUDDER);
					RndVal	rndnum = Math_Lib.rnd();
					if (rndnum > RND50PC)
						ai.desiredpitch = ANGLES_5Deg;
					else
						ai.desiredpitch = ANGLES_355Deg;
		 			SetManoeuvreTime (200);
				}
 			}
 			break;
 		}
 	}

}
void	ACMAirStruc::LowAlt()
{
 	ACMMODEL& ACM = *fly.pAcmModel;

	switch (ai.ManStep)
	{
		case PHASE0:
		{
			ACM.Thrust(100);

			SetManoeuvreTime(1000);
			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{
			FP despitch = FP(CalcBestClimbPitch()) * FP(vel_) / FP(CalcBestClimbSpeed());
			if((ai.unfriendly) && (TargetFacingSubject(ANGLES_45Deg)))
				despitch *= 0.5;
			ACM.VelPitch(despitch);

			FP desroll = FindRequiredRoll (hdg - HdgIntercept, GentleBankData);
			desroll = desroll * (1000.0 - manoeuvretime) / 1000.0;
			ACM.FastRoll(desroll);

			if(!ManoeuvreTimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;
		}
	}
}

void	ACMAirStruc::SnapShot()
{
	SWord	reqdeltahdg,reqdeltahdg_sign;
	UWord	reqdeltahdg_pos;
	COORDS3D	target;
	SLong		time;
	MODEL& MOD = *fly.pModel;
	AirStrucPtr	unfriendly = *ai.unfriendly;

	reqdeltahdg = 	Rads2Rowan(MOD.fHdg) - HdgIntercept;
	Math_Lib.Pos (reqdeltahdg,reqdeltahdg_pos,reqdeltahdg_sign);

	if (		(Range < DANGERRANGE)
			&&	(reqdeltahdg_pos < (SWord)ANGLES_30Deg)
		)		
	{
		time = Range / bob_ai_muzzle(this);
		target.X = ai.unfriendly->World.X + (unfriendly->vel_x * time ) / 1000;
		target.Y = ai.unfriendly->World.Y + (unfriendly->vel_y * time ) / 1000;
		target.Z = ai.unfriendly->World.Z + (unfriendly->vel_z * time ) / 1000;
		InterceptandRange (&target);
	}else
		target = ai.unfriendly->World;

	if (Range < THRUST_0_RANGE)
	{
		ai.ManStep = PHASE0;
		ai.manoeuvre=MANOEUVRE_ZOOM;
	}
	else
		TurnFightPhase1(HdgIntercept, FALSE, ANGLES_0Deg, target);

}
void	ACMAirStruc::StayOnTail()
{
	SWord	reqdeltahdg,reqdeltahdg_sign;
	UWord	reqdeltahdg_pos;
	COORDS3D	target;
	MODEL& MOD = *fly.pModel;
	AirStrucPtr	unfriendly = *ai.unfriendly;
	SLong vx = 0, vy = 0, vz = 0;

	reqdeltahdg = 	hdg - HdgIntercept;
	Math_Lib.Pos (reqdeltahdg,reqdeltahdg_pos,reqdeltahdg_sign);

	if (	(reqdeltahdg_pos < (SWord)ANGLES_90Deg)
		)		
	{
		CalcLead(*this, *ai.unfriendly,vx,vy,vz, TRUE);

		target.X = ai.unfriendly->World.X + vx;
		target.Y = ai.unfriendly->World.Y + vy;
		target.Z = ai.unfriendly->World.Z + vz;
		InterceptandRange (&target);
	}else
		target = ai.unfriendly->World;

	TurnWithPitchChange(HdgIntercept, TRUE, target);

}

void ACMAirStruc::HeadOnAttack()
{
	ACMMODEL& ACM = *fly.pAcmModel;

	switch(ai.ManStep)
	{
		case PHASE0:
		{
			if(World.Y < ai.unfriendly->World.Y)
			{
				ai.manoeuvre = MANOEUVRE_SELECT;
				return;
			}
			if(formpos == 0)
			{
				AirStrucPtr unf = AirStrucPtr(ai.unfriendly);
				AirStrucPtr target = unf->GetLeadAc();

				if(target != unf)
				{
					SetUnfriendly(target);
				}
			}
			ACM.SetRudder(0);
			ACM.Thrust(90);
			SetManoeuvreTime(6000);
			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{
			if(formpos == 0)
			{
				COORDS3D despos = ai.unfriendly->World;
				Float sin, cos;
				Math_Lib.high_sin_cos(AirStrucPtr(ai.unfriendly)->hdg, sin, cos);
				despos.X += sin * 200000.0;
				despos.Y += 75000;
				despos.Z += cos * 200000.0;
				Range = Distance3D(&despos, &World);
				AirStrucPtr unf = AirStrucPtr(ai.unfriendly);

				FP deltaTX = (10000.0 * FP(despos.X - World.X)) / FP(vel_x - unf->vel_x);
				FP deltaTZ = (10000.0 * FP(despos.Z - World.Z)) / FP(vel_z - unf->vel_z);

				MODMAXMIN(deltaTX, 0, 6000);
				MODMAXMIN(deltaTZ, 0, 6000);

				despos.X += unf->vel_x * (deltaTX + deltaTZ) * 0.5 * 0.0001;
				despos.Z += unf->vel_z * (deltaTX + deltaTZ) * 0.5 * 0.0001;

				InterceptandRange(&despos);
				
				ACM.VelPitch(PitchIntercept);
				SWord desroll = FindRequiredRoll (hdg - HdgIntercept, GentleBankData);
				ACM.FastRoll(desroll);
				if(Range < 5000)
					ai.ManStep = PHASE2;
				if(!TimeLeft())
					ai.manoeuvre = MANOEUVRE_SELECT;
				break;
			}
			else
			{
				AirStrucPtr lf = FindGroupLeader();

				despos = *PositionWRTLeader(lf);
				despos.X -= (lf->vel_x * Timer_Code.FRAMETIME) / 10000;
				despos.Y -= (lf->vel_y * Timer_Code.FRAMETIME) / 10000;
				despos.Z -= (lf->vel_z * Timer_Code.FRAMETIME) / 10000;

				FP leadrange = 25000;
				despos.X += FP(lf->vel_x) * leadrange / FP(lf->vel_);
				despos.Y += FP(lf->vel_y) * leadrange / FP(lf->vel_);
				despos.Z += FP(lf->vel_z) * leadrange / FP(lf->vel_);
				InterceptandRange(&despos);
				FP desroll = FindRequiredRoll(SWord(hdg) - SWord(HdgIntercept), CombatReqBankData);
				ACM.FastRoll(desroll);
				ACM.VelPitch(PitchIntercept);

				FP range	 = FP(despos.X - World.X) * FP(lf->vel_x) + FP((despos.Z - World.Z)) * FP(lf->vel_z);
				range       /= FP(lf->vel_);
				FP desvel	 = lf->vel_ + 10 * (range - leadrange);

				if(vel_ < desvel)
					ACM.Thrust(100);
				else
					ACM.Thrust(50);

				if(lf->ai.ManStep == PHASE2)
				{
					AirStrucPtr leadbomber = AirStrucPtr(lf->ai.unfriendly);
					AirStrucPtr target     = leadbomber;
					for(AirStrucPtr t = leadbomber; t; t = t->Follower())
						if( (t->position()) && ((position() & 0x01) == (t->position() & 0x01)) )
						{
							target = t;
							break;
						}

					SetUnfriendly(target);

					ai.ManStep = PHASE2;
				}
				break;
			}
		}
		case PHASE2:
		{
			ACM.SetElevator(0);
			ACM.SetRudder(0);
			ACM.FastRoll(ANGLES_180Deg);
			SWord swroll = roll;
			if((swroll > ANGLES_170Deg) || (-swroll > ANGLES_170Deg))
				ai.ManStep = PHASE3;
			break;
		}
		case PHASE3:
		{
			ACM.SetAileron(0);
			ACM.LiftLimit();
			SWord swroll = roll;
			if((swroll < ANGLES_90Deg) && (-swroll < ANGLES_90Deg))
			{
				ai.ManStep = PHASE4;
				SetManoeuvreTime(1000);
			}
			break;
		}
		case PHASE4:
		{
			AirStrucPtr unf = AirStrucPtr(ai.unfriendly);
			COORDS3D targ = unf->World;
			InterceptandRange(ai.unfriendly);
			SWord dhdg   = SWord(hdg)   - SWord(HdgIntercept);
			SWord dpitch = SWord(pitch) - SWord(PitchIntercept);

			SWord swpitch = PitchIntercept;
			SWord deltahdg = unf->hdg - ANGLES_180Deg - HdgIntercept;
			HdgIntercept -= deltahdg;

			SWord swhdg = SWord(hdg) - SWord(HdgIntercept);
			if(-SWord(pitch) > ANGLES_45Deg)
			{
				ACM.LiftLimit();
				ACM.FastRoll(-2.0 * swhdg);
				fly.pModel->Rudder = 0;
			}
			else
			{
				ACM.Pitch(2.0 * swpitch);
				SWord desroll = -2.0 * swhdg;
				ACM.FastRoll(desroll);
				fly.pModel->Rudder = 0;
			}

			if(Range < 2 * INSIDEWEAPONSRANGE)
			{
				if(dhdg   < 0)	dhdg   *= -1;
				if(dpitch < 0)	dpitch *= -1;
				if(dpitch < dhdg) dpitch = dhdg;
				if((Range < WEAPONSRANGE) && (FP(Range) * FP(dpitch) * 0.0001 < 1000))
					FireABullet(100);

			}

			if(!TimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;			

			if(Range < 35000)
			{	
				ai.ManStep = PHASE5;
				SetManoeuvreTime(200);
			}
			break;
		}
		case PHASE5:
		{
			ACM.FastRoll(0);
			ACM.SetElevator(16384 + SWord(pitch) * 2);
			if(!TimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;
			break;
		}
	}
}

void	ACMAirStruc::Lufberry()
{
	if((!leader) && (!follower))
	{
		ai.manoeuvre = MANOEUVRE_SELECT;
		return;
	}

	ACMMODEL& ACM = *fly.pAcmModel;
	switch(ai.ManStep)
	{
		case PHASE0:
		{
			SetManoeuvreTime(3000);
			ACM.SetRudder(0);
			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{
			SWord no_ac = 0;
			FP x = 0;
			FP y = 0;
			FP z = 0;
			for(AirStrucPtr ac = FindGroupLeader(); ac; ac = ac->fly.nextflight)
				for(AirStrucPtr f = ac; f; f = f->Follower())
				{
					no_ac++;
					x += f->World.X;
					y += f->World.Y;
					z += f->World.Z;
				}

			x /= no_ac;
			y /= no_ac;
			z /= no_ac;

			COORDS3D targ;
			targ.X = x;
			targ.Y = y;
			targ.Z = z;

			AirStrucPtr target = NULL;
			if(formpos == 0)
			{
				for(AirStrucPtr nf = this; nf; nf = nf->fly.nextflight)
					if(nf->fly.nextflight == NULL)
						for(AirStrucPtr f = nf; f; f = f->Follower())
							target = f;
			}
			else
			{
				AirStrucPtr leadac = FindGroupLeader();

				for(AirStrucPtr nf = leadac; nf; nf = nf->fly.nextflight)
				{
					if(nf->fly.nextflight == this)
						for(AirStrucPtr f = nf; f; f = f->Follower())
							target = f;
					else
						for(AirStrucPtr f = nf; f; f = f->Follower())
							if(f->follower == this)
								target = f;
				}
			}
			

			InterceptandRange(&targ);
			FP desrange = 4400 * no_ac;
			FP rangesq = Distance3DSquared(&(target->World));
			if(rangesq > (50000.0 * 50000.0))
				ACM.Thrust(100);
			else
				ACM.Thrust(50);

			SWord deshdg;
			if(Range > 3 * desrange)
				deshdg = HdgIntercept;
			else
				deshdg = HdgIntercept + ANGLES_90Deg * (3 - Range / desrange) * 0.5;

			SWord deltahdg = SWord(hdg) - SWord(deshdg);
			SWord desroll = FindRequiredRoll(deltahdg, CombatReqBankData);
			ACM.FastRoll(desroll);
			SWord despitch = SWord(PitchIntercept) / 2;
			ACM.VelPitch(despitch);
			
			if(!TimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;
			break;
		}
	}

}

void	ACMAirStruc::SteepDive()
{
 	ACMMODEL& ACM = *fly.pAcmModel;
	switch(ai.ManStep)
	{
		case PHASE0:
		{
			ACM.SetRudder(0);
			ACM.Thrust(100);
			SetManoeuvreTime(1000);
			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{
			SWord swroll = roll;
			if((swroll < ANGLES_90Deg) && (-swroll < ANGLES_90Deg))
				ACM.FastRoll(ANGLES_0Deg);
			else
				ACM.FastRoll(ANGLES_180Deg);
			ACM.Pitch(ANGLES_300Deg);
			if(!TimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;
			break;
		}
	}
}

void	ACMAirStruc::UpAndUnder()
{
	if(ai.unfriendly == NULL)
	{
		ai.manoeuvre = MANOEUVRE_SELECT;
		return;
	}

 	ACMMODEL& ACM = *fly.pAcmModel;
	PMODEL pModel = fly.pModel;
	switch(ai.ManStep)
	{
		case PHASE0:
		{
			ACM.SetRudder(0);
			ACM.Thrust(100);
			ai.ManStep = PHASE1;
			SetManoeuvreTime(3000);
		}
		case PHASE1:
		{
			const Float desrange = 30000;
			const Float deltaalt = 10000;

			AirStrucPtr unf = AirStrucPtr(ai.unfriendly);
			COORDS3D target = unf->World;
			Float sin, cos;
			Math_Lib.high_sin_cos(unf->hdg, sin, cos);
			target.X -= desrange * sin;
			target.Y -= deltaalt;
			target.Z -= desrange * cos;
			InterceptandRange(&target);
			ACM.VelPitch(PitchIntercept);
		
			SWord reqroll = FindRequiredRoll(hdg - HdgIntercept, CombatReqBankData);
			ACM.FastRoll(reqroll);

			if(!TimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;

			if(Range < 1000)
			{
				ai.ManStep = PHASE2;
				SetManoeuvreTime(3000);
			}
			break;
		}
		case PHASE2:
		{
			COORDS3D target = ai.unfriendly->World;
			SLong dx, dy, dz;
			CalcLead(this, AirStrucPtr(ai.unfriendly), dx, dy, dz, FALSE);
			target.X += dx;
			target.Y += dy;
			target.Z += dz;

			InterceptandRange(&target);
			ACM.Pitch(PitchIntercept);

			SWord reqroll = FindRequiredRoll(hdg - HdgIntercept, CombatReqBankData);
			ACM.FastRoll(reqroll);

			if(!TimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;

			if(Range < 20000)
			{
				ai.manoeuvre=MANOEUVRE_TURNINGFIGHT;
				ai.ManStep = PHASE0;
				SetManoeuvreTime(1500);
			}
			break;
		}
	}
}

void	ACMAirStruc::StallTurn()
{
 	ACMMODEL& ACM = *fly.pAcmModel;
	PMODEL pModel = fly.pModel;
	switch(ai.ManStep)
	{
		case PHASE0:
		{
			ACM.SetRudder(0);
			ACM.Thrust(0);
			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{
			ACM.Pitch(ANGLES_60Deg);
			ACM.FastRoll(0);
			if(vel_ < 1.5 * classtype->minvel)
			{
				ai.ManStep = PHASE2;
				SetManoeuvreTime(1000);
			}
			break;
		}
		case PHASE2:
		{
			if(SWord(roll) > ANGLES_0Deg)
				ACM.SetRudder(32767);
			else
				ACM.SetRudder(-32767);
			ACM.SetAileron(-pModel->Rudder);
			ACM.SetElevator(-16384);
			if((!TimeLeft()) || (-SWord(pitch) > ANGLES_60Deg) || (vel_ > 1.5 * classtype->minvel))
			{
				ai.ManStep = PHASE3;
				ACM.Thrust(100);
				ACM.SetAileron(pModel->Rudder);
				SetManoeuvreTime(250);
			}
			break;
		}
		case PHASE3:
		{
			ACM.SetAileron(0);
			ACM.SetRudder(0);
			ACM.SetElevator(0);
			if(!TimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;
			break;
		}
	}
}

void	ACMAirStruc::SlashingAttack()
{
	if(ai.unfriendly == NULL)
	{
		ai.manoeuvre = MANOEUVRE_SELECT;
		return;
	}

	ACMMODEL& ACM = *fly.pAcmModel;
	switch(ai.ManStep)
	{
		case PHASE0:
		{
			ACM.Thrust(100);
			ACM.SetRudder(0);
			SetManoeuvreTime(1000);
			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{
			InterceptandRange(ai.unfriendly);
			ACM.VelPitch(PitchIntercept);

			SWord reqroll = FindRequiredRoll(hdg - HdgIntercept, CombatReqBankData);
			ACM.FastRoll(reqroll);

			if(!TimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;

			if(Range < INSIDEWEAPONSRANGE)
			{
				SWord deltahdg   = SWord(hdg)   - SWord(HdgIntercept);
				SWord deltapitch = SWord(pitch) - SWord(PitchIntercept);
				if(deltahdg   < 0)	deltahdg   *= -1;
				if(deltapitch < 0)	deltapitch *= -1;
				if((deltahdg < ANGLES_30Deg) && (deltapitch < ANGLES_30Deg))
				{
					ai.ManStep = PHASE2;
					SetManoeuvreTime(2000);
				}
			}
			break;
		}
		case PHASE2:
		{
			COORDS3D target = ai.unfriendly->World;
			SLong	 dx, dy, dz;
			CalcLead(this, AirStrucPtr(ai.unfriendly), dx, dy, dz, FALSE);
			target.X += dx;
			target.Y += dy;
			target.Z += dz;
			InterceptandRange(&target);

			SWord deshdg = ANGLES_30Deg;
			deshdg *= (55000.0 - FP(Range)) / 30000.0;
			if(SWord(roll) < 0)
				deshdg *= -1;
			deshdg += HdgIntercept;
			
			SWord deltahdg = deshdg - SWord(hdg);
			SWord desroll = ANGLES_60Deg;
			
			if(deltahdg < 0)
			{
				desroll  *= -1;
				deltahdg *= -1;
			}
			SWord deltaroll = desroll - SWord(roll);
			if((deltaroll < ANGLES_20Deg) && (-deltaroll < ANGLES_20Deg))
			{
				ACM.LiftLimit();
				ACM.SetRudder(0);
				if(desroll > 0)
					desroll += 5 * (SWord(pitch) - SWord(PitchIntercept));
				else
					desroll -= 5 * (SWord(pitch) - SWord(PitchIntercept));
			}
			else
				ACM.Pitch(PitchIntercept);

			ACM.FastRoll(desroll);

			if((!TimeLeft()) || (Range < 10000))
				ai.manoeuvre = MANOEUVRE_SELECT;
			break;
		}
	}
}

void	ACMAirStruc::ClimbTurn()
{
 	ACMMODEL& ACM = *fly.pAcmModel;
	switch(ai.ManStep)
	{
		case PHASE0:
		{
			ACM.Thrust(100);
			ACM.SetRudder(0);
			SetManoeuvreTime(2000);
			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{
			ACM.Pitch(ANGLES_30Deg);
			SWord desroll = ANGLES_45Deg;
			if(SWord(roll) < ANGLES_0Deg)
				desroll *= -1;
			ACM.FastRoll(desroll);
			if(!TimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;
			break;
		}
	}
}

void	ACMAirStruc::Roll360()
{
 	ACMMODEL& ACM = *fly.pAcmModel;
	switch(ai.ManStep)
	{
		case PHASE0:
		{
			ACM.Thrust(100);
			ACM.SetRudder(0);
			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{
			ACM.FastRoll(ANGLES_0Deg);
			ACM.Pitch(ANGLES_30Deg);
			SWord swroll  = roll;
			SWord swpitch = pitch;
			if((swroll < ANGLES_5Deg) && (-swroll < ANGLES_5Deg) && (swpitch > ANGLES_25Deg) && (swpitch < ANGLES_35Deg))
			{				
				ai.ManStep = PHASE2;
				SetManoeuvreTime(1000);
			}
			break;
		}
		case PHASE2:
		{
			ACM.Pitch(ANGLES_30Deg);
			FP desroll = TimeLeft();
			if(!desroll)
				ai.manoeuvre = MANOEUVRE_SELECT;
			desroll *= 65.536;
			ACM.FastRoll(SWord(desroll));
			break;
		}
	}
}

void	ACMAirStruc::Straffe()
{
	if((ai.unfriendly != NULL) && (ai.unfriendly->Status.size == AIRSTRUCSIZE) && ((AirStrucPtr(ai.unfriendly))->vel_ < 100000))
	{
	}
	else
	{
		ai.manoeuvre = MANOEUVRE_SELECT;
		return;
	}

	ACMMODEL& ACM = *fly.pAcmModel;
	switch(ai.ManStep)
	{
		case PHASE0:
		{
			ACM.Thrust(100);
			ACM.SetRudder(0);
			SetManoeuvreTime(1000);
			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{

			COORDS3D target = ai.unfriendly->World;
			InterceptandRange(&target);
			SWord deltahdg = SWord(HdgIntercept - hdg);
			SLong reqroll = 10 * deltahdg;
			MODLIMIT(reqroll, ANGLES_75_5Deg);
			if(Range < 75000)
			{
				reqroll = 0;
				ai.ManStep = 3;
				SetManoeuvreTime(2000);
			}
			ACM.FastRoll(reqroll);
			ACM.VelPitch(0);
			if((deltahdg < ANGLES_10Deg) && (-deltahdg < ANGLES_10Deg) && (Range < 500000))
				ai.ManStep = PHASE2;
			break;
		}
		case PHASE2:
		{
			InterceptandRange(ai.unfriendly);
			ACM.Pitch(PitchIntercept);
			SWord deltahdg   = SWord(HdgIntercept   - hdg) ;
			SWord deltapitch = SWord(PitchIntercept - pitch) ;
			SLong reqroll = 10 * deltahdg;
			MODLIMIT(reqroll, ANGLES_75_5Deg);
			ACM.FastRoll(reqroll);

			if(deltahdg   < 0)	deltahdg   *= -1;
			if(deltapitch < 0)	deltapitch *= -1;
			if(deltapitch < deltahdg) deltapitch = deltahdg;
			if((Range < WEAPONSRANGE) && (FP(Range) * FP(deltapitch) * 0.0001 < 1000))
				FireABullet(100);

			if(Range < 20000)
			{
				ai.ManStep = PHASE3;
				SetManoeuvreTime(1500);
			}
			break;
		}
		case PHASE3:
		{
			ACM.FastRoll(0);
			ACM.VelPitch(ANGLES_20Deg);
			if(!TimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;
			break;
		}
	}
}

void ACMAirStruc::PeelOff()
{
	ACMMODEL& ACM = *fly.pAcmModel;
	switch(ai.ManStep)
	{
		case PHASE0:
		{
			ACM.Thrust(100);
			ai.ManStep = PHASE1;
			if(SWord(HdgIntercept - hdg) > 0)
				ai.desiredroll = ANGLES_90Deg;
			else
				ai.desiredroll = ANGLES_270Deg;
			int numac = 0;
			for(AirStrucPtr ld = FindFormpos0(); ld; ld = ld->fly.nextflight)
				for(AirStrucPtr ac = ld; ac; ac = ac->Follower())
					if(ac != this)
					{
						FP dotprod = FP(vel_z) * FP(ac->World.X - World.X) - FP(vel_x) * FP(ac->World.Z - World.Z);
						dotprod /= FP(vel_) * FSqrt(FP(ac->World.X - World.X) * FP(ac->World.X - World.X) + FP(ac->World.Z - World.Z) * FP(ac->World.Z - World.Z));
						if((dotprod > 0) == (ai.desiredroll == ANGLES_90Deg))
							numac++;
					}
			SetManoeuvreTime(50 * numac);
#if BOB_LINUX
			if (!getenv("BOB_NO_ATTACK_SPREAD"))
			{
				const ULong h = ULong(uniqueID.count) * 2246822519u;
				const SWord droll = SWord((FP((h >> 4) & 0xff) / 255.0 * 30.0 - 15.0) * 65536.0 / 360.0);
				ai.desiredroll = (Angles)(SWord(ai.desiredroll) + ((ai.desiredroll == ANGLES_90Deg) ? droll : -droll));
				SetManoeuvreTime(50 * numac + int((h >> 12) & 0x1f));
			}
#endif
		}
		case PHASE1:
		{
			ACM.FastRoll(ANGLES_0Deg);
			ACM.Pitch(ANGLES_0Deg);
			if(!TimeLeft())
			{
				ai.ManStep = PHASE2;
				SetManoeuvreTime(100);
				ai.desiredpitch = ANGLES_0Deg;
#if BOB_LINUX
				if (!getenv("BOB_NO_ATTACK_SPREAD"))
				{
					const ULong h = ULong(uniqueID.count) * 2246822519u;
					SetManoeuvreTime(80 + int((h >> 20) & 0x3f) * 50 / 63);
					ai.desiredpitch = (Angles)SWord((FP((h >> 26) & 0x3f) / 63.0 * 15.0 - 5.0) * 65536.0 / 360.0);
				}
#endif
				InterceptandRange(Persons2::PlayerGhostAC);
				SWord dhdg = HdgIntercept - hdg;
				if(ai.desiredroll < 0)	dhdg = -dhdg;
				if((Range < 2500) && (dhdg > ANGLES_45Deg) && (dhdg < ANGLES_135Deg))
					if(SWord(PitchIntercept) < 0)
						ai.desiredpitch = ANGLES_45Deg;
					else
						ai.desiredpitch = ANGLES_135Deg;
			}
			break;
		}
		case PHASE2:
		{
			ACM.FastRoll(ai.desiredroll);
			ACM.Pitch(ai.desiredpitch);
			if(!TimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;
		}
	}
}

void	ACMAirStruc::FlyThroughCloud()
{
	ACMMODEL& ACM = *fly.pAcmModel;
	if(ai.ManStep == 0)
	{
		AirStrucPtr unf = AirStrucPtr(ai.unfriendly);
		if(unf)
		{
			FP dt = 1000;
			if(MissManCampSky().CloudLayerCover(&World) > 0)
				dt = 3000;
			Coords3D targ = unf->World;
			targ.X += unf->vel_x * dt / 10000;
			targ.Y += unf->vel_y * dt / 10000;
			targ.Z += unf->vel_z * dt / 10000;
			InterceptandRange(&targ);
			ai.desiredhdg   = HdgIntercept;
			ai.desiredpitch = PitchIntercept;
		}
		else
		{
			ai.desiredpitch = pitch;
			ai.desiredhdg   = hdg;
		}

		SetUnfriendly(NULL);
		SetManoeuvreTime(300);
		ai.ManStep = PHASE1;
	}

	SWord deltahdg = SWord(ai.desiredhdg) - SWord(hdg);
	ai.desiredroll = Angles(FindRequiredRoll(-deltahdg, CombatReqBankData));
	ACM.VelPitch(ai.desiredpitch);
	ACM.FastRoll(ai.desiredroll);
	if(!TimeLeft())
	{
		if((ai.unfriendly) || (ai.ManStep >= 10))
			ai.manoeuvre = MANOEUVRE_SELECT;
		else
		{
			ai.ManStep = SWord(ai.ManStep) + 1;
			SetManoeuvreTime(300);
		}
	}
}

void	ACMAirStruc::Regroup()
{
	if(ai.unfriendly)
		SetUnfriendly(NULL);

	ACMMODEL& ACM = *fly.pAcmModel;
	switch(ai.ManStep)
	{
		case PHASE0:
		{
			MoveToThrust(100);
			SetManoeuvreTime(3000);
			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{
			AirStrucPtr lead = FindFormpos0();
			despos = lead->World;
			if(despos.Y < fly.pModel->GroundHeight + FT_500)
				despos.Y = fly.pModel->GroundHeight + FT_500;

			InterceptandRange(&despos);

			ACM.Pitch(SWord(PitchIntercept));
			SWord reqroll = FindRequiredRoll(hdg - HdgIntercept, CombatReqBankData);
			ACM.FastRoll(reqroll);

			if(!TimeLeft())
				if(Range < HALFVISIBLERANGE)
				{
					if(!Art_Int.AttackSpareInLeadersGroup(this))
					{
						ai.manoeuvre = MANOEUVRE_DISENGAGED;
						ai.simpleacm = TRUE;
					}
				}
				else
					ai.ManStep = PHASE0;
		}
	}
}

FP	ACMAirStruc::FineRollAdjust(SWord reqdeltapitch,SWord deltahdg,FP rroll, FP fpitch, FP fhdg)
{
	ACMMODEL& ACM = *fly.pAcmModel;
	MODEL& MOD = *fly.pModel;
	AirStrucPtr	unfriendly = *ai.unfriendly;
	SWord	reqdeltapitch_sign;
	UWord	reqdeltapitch_pos;
	FP altmod;
	FP deltahdgmod = 0.0005;
	SWord	deltahdg_sign, dhdg, dpitch;
	UWord	deltahdg_pos;
	FP	desiredturn;
	
	ACM.maxdeltaforclosework = 0.2;

	{
		
		FP AveHeadgRate = AngleSign (Rowan2Rads(HdgIntercept   - (SWord)ai.oldoldoldhdgI  )) / (3 * MODEL_DT);
		FP AvePitchRate = AngleSign (Rowan2Rads(PitchIntercept - (SWord)ai.oldoldoldpitchI)) / (3 * MODEL_DT);
		rroll			= FPATan(MOD.Speed * AveHeadgRate, (MOD.Speed * AvePitchRate + GRAVITY));
		FP DeltaRroll = 0;
		if(MOD.RotVel.x > 0)
			DeltaRroll = 0.01 * fhdg / MOD.RotVel.x;			
		MODLIMIT(DeltaRroll, 0.25);
			rroll += DeltaRroll;
	}
	rroll = AngleSign(rroll);
#ifdef PRINT_AI_DATA
	PrintVar(50, 18, "Rroll     %.1f ", (FP)(57.3 * rroll));	
	PrintVar(50, 19, "RPitch    %.1f ", (FP)(57.3 * fpitch));	
#endif

	{
#ifdef PRINT_AI_DATA
	PrintString(0, 20, "FINE ROLL ADJUST");
#endif

		ACM.TurnRate(fpitch);
	}

	return(rroll);
}

FP	ACMAirStruc::CoarseRollAdjust(FP rroll, FP fpitch)
{
#ifdef PRINT_AI_DATA
	PrintString(0, 19, "Coarse Roll Adjust");
#endif

	MODEL& MOD = *fly.pModel;
	ACMMODEL& ACM = *fly.pAcmModel;

	ACM.maxdeltaforclosework = 0.1;
	MOD.Rudder = 0;
	ACM.deltayawsum = 0;

	if((fpitch > 0) && (ACM.deltapitchsum < 0)) ACM.deltapitchsum = 0;
	if((fpitch < 0) && (ACM.deltapitchsum > 0)) ACM.deltapitchsum = 0;

	rroll = AngleSign(rroll);

	FP AbsRroll;
	if(rroll > 0)	AbsRroll =  rroll;
	else			AbsRroll = -rroll;

	if((AbsRroll < FPIE / 6) || (AbsRroll > (1 - 1/6) * FPIE))	ACM.TurnRate(fpitch);
	else ACM.TurnRate(0);

	rroll += Rowan2Rads(roll);
	rroll = AngleSign(rroll);

	return(rroll);
}

SWord	ACMAirStruc::RollforTurn(SWord reqdeltapitch,SWord deltahdg, Float& desiredturn,COORDS3D	target)
{
	ACMMODEL& ACM = *fly.pAcmModel;
	MODEL& MOD = *fly.pModel;
		
		if(ACM.maxdeltaforclosework < 0.1)
		ACM.maxdeltaforclosework = 0.1;
#ifdef PRINT_AI_DATA
	PrintVar(15, 20, "MaxDelta %.1f ", ACM.maxdeltaforclosework);
#endif

	FP rroll;
	Float fpitch,fhdg;

	FP gdpitch =  AngleSign( Rowan2Rads(reqdeltapitch) );
	FP gdhdg   = -AngleSign( Rowan2Rads(deltahdg) );
	Float sinroll, cosroll;
	Math_Lib.high_sin_cos(roll, sinroll, cosroll);
	fpitch = gdpitch * cosroll + gdhdg   * sinroll;
	fhdg   = gdhdg   * cosroll - gdpitch * sinroll;
	fpitch = AngleSign(fpitch);
	fhdg   = AngleSign(fhdg);
	ANGLES reqroll = Angles(Rads2Rowan(FPATan(fhdg, fpitch) ) );
	
#ifdef PRINT_AI_DATA
	PrintVar(35, 10, "ReqDPitch %.2f ", (FP)(fpitch * 57.3) );
	PrintVar(35, 11, "ReqDRoll  %.2f ", (FP)(reqroll / 182.04) );
	PrintVar(35, 12, "ReqDHeadg %.2f ", (FP)(fhdg * 57.3) );
	PrintVar(35, 13, "Range     %.2f ", (FP)(Range * 0.01) );
#endif

		FP rr = Rowan2Rads(reqroll);
		rroll =  AngleSign(rr);

	if(
			(fpitch < ACM.maxdeltaforclosework)
		&&	(fpitch > -ACM.maxdeltaforclosework)
		&&	(fhdg < ACM.maxdeltaforclosework)
		&&	(fhdg > -ACM.maxdeltaforclosework)	)
	{
		rroll = FineRollAdjust(reqdeltapitch, deltahdg, rroll, fpitch, fhdg);
	}
	else
		rroll = CoarseRollAdjust(rroll, fpitch);

	return(Rads2Rowan (rroll));
}

SWord	ACMAirStruc::ThrustfromFF()
{
 	return(100);
}

void	ACMAirStruc::SlowDown(FP velc)
{
		FP time;
			MODEL& MOD = *fly.pModel;
		SWord thrust;
  	SWord maxthrust = ThrustfromFF();
		ACMMODEL& ACM = *fly.pAcmModel;
	thrust = maxthrust;


	if (velc != 0)
		time = (Range - IDEALCOMBATRANGE)/velc;
	else
		time = 100;
	if (time < 0)
	{
				if (Range < METRES150)
				{
					thrust = maxthrust;
					ACM.SpeedBrakesIn();
					ai.ManStep = PHASE0;
					if (SubjectLeadingTarget())
						ai.manoeuvre=ManoeuvreBasedOnSkill(SKILL_REGULAR, MANOEUVRE_LAGROLL, MANOEUVRE_ZOOM);
					else
						ai.manoeuvre=ManoeuvreBasedOnSkill(SKILL_REGULAR, MANOEUVRE_LAGPURSUIT, MANOEUVRE_ZOOM);
				}else
				{
					thrust = 0;
					ACM.SpeedBrakesOut();
				}
	}
	else
	{
		FP decell = -velc/time;

		FP fMass = 0;
		for(SWord i = 0; i < 4; i++)
				fMass += fly.fuel_content[i];

			fMass += weap.left.mass     + weap.centre.mass     + weap.right.mass;

		fMass = fMass * 0.001 + classtype->weightempty;

		FP deltaforce = (decell) * fMass;
		FP Tn = MOD.EngineList->Thrust + deltaforce;
		thrust = 100 * Tn/MOD.EngineList->MaxThrust;
		if (thrust < 0)
		{
			if  (	(thrust < - 300)
				&&	(Range < METRES150)
				)
			{
				thrust = maxthrust;
				ACM.SpeedBrakesIn();
				ai.ManStep = PHASE0;
				if (SubjectLeadingTarget())
					ai.manoeuvre=ManoeuvreBasedOnSkill(SKILL_REGULAR, MANOEUVRE_LAGPURSUIT, MANOEUVRE_TURNINGFIGHT);
				else
					ai.manoeuvre=ManoeuvreBasedOnSkill(SKILL_REGULAR, MANOEUVRE_LAGPURSUIT, MANOEUVRE_TURNINGFIGHT);
			}else
			{
				thrust = 0;
				ACM.SpeedBrakesOut();
			}
		}else
			ACM.SpeedBrakesIn();
		if (thrust > maxthrust)
			thrust = maxthrust;
	}
	ACM.Thrust (thrust);
}



void	ACMAirStruc::SlowDownCheck(UWord reqdeltahdg_pos)
{
	SWord thrust = 100;
	MODEL& MOD = *fly.pModel;
	ACMMODEL& ACM = *fly.pAcmModel;
	AirStrucPtr	unfriendly = *ai.unfriendly;

 	if((!SubjectFacingTarget(ANGLES_45Deg)) || (!SubjectOnTargetTail(ANGLES_45Deg)))
		thrust = ThrustfromFF();
	else
	{
		SLong ReqVel = 0;
		SLong MaxAcc = 0;
		Bool TooClose = FALSE;
		if(Range < IDEALCOMBATRANGE) TooClose = TRUE;

		if(TooClose)
			MaxAcc = -CalcAccel(2000000000);
		else
			MaxAcc = -CalcAccel(0);
 		MaxAcc = MaxAcc / 2;

		if(MaxAcc == 0)
		{
			if(TooClose)
				thrust = 0;
			else
				thrust = ThrustfromFF();
		}
		else
		{
			FP velfactor = ((FP)MaxAcc * ((FP)Range - (FP)IDEALCOMBATRANGE)) * (2.0 * 1000.0);
			if (velfactor > 0)
			{
				if(Range > IDEALCOMBATRANGE)
					ReqVel = unfriendly->vel_ + FSqrt(velfactor);
				else
					ReqVel = unfriendly->vel_ - FSqrt(velfactor);
			}
			else
				ReqVel = unfriendly->vel_;

#ifdef PRINT_AI_DATA
PrintVar(40, 2, "Unf Vel %.1f ", (FP)(unfriendly->vel_ * 0.0001));
PrintVar(40, 3, "Req Vel %.1f ", (FP)(ReqVel * 0.0001));
PrintVar(40, 4, "Act Vel %.1f ", (FP)(vel_ * 0.0001));
PrintVar(40, 5, "Throttl %.0f ", (FP)(fly.thrustpercent));
#endif

			if(ReqVel > vel_)
			{
				thrust = ThrustfromFF();
				if(TooClose) 
		 		   ACM.SpeedBrakesIn();
			}
			else
			{
				thrust = 0;
				if(Range < IDEALCOMBATRANGE / 2) 
		 		   ACM.SpeedBrakesOut();
			}
		}
	}

	ACM.Thrust (thrust);

}

		
void	ACMAirStruc::TurnFightTargetNotOnNose(SWord	reqdeltahdg, SWord	reqdeltapitch, SWord	reqdeltapitch_sign, UWord	reqdeltapitch_pos, ANGLES	deltapitch)
{

 	MODEL& MOD = *fly.pModel;
	ACMMODEL& ACM = *fly.pAcmModel;
	SWord delta;
	SWord dpitch;

	if (reqdeltapitch_pos > ANGLES_10Deg)
		dpitch = ANGLES_10Deg;
	else
		dpitch = reqdeltapitch_pos;
	if (reqdeltapitch_sign < 0)
		dpitch = - dpitch;
	RollAndPull(reqdeltahdg,dpitch);
}


void	ACMAirStruc::RollAndPull(SWord	reqdeltahdg, SWord dpitch)
{
	MODEL& MOD = *fly.pModel;
	ACMMODEL& ACM = *fly.pAcmModel;
	
	SWord reqroll;

	if (reqdeltahdg > 0)
		reqroll = -1;
	else
		reqroll = 1;

	SWord c,s;
	Math_Lib.high_sin_cos(fly.cpitch,s,c);
	FP x, r;
	FP g = MOD.Inst.I_NormalAcc;
	if (g < 1)
		g = 1;
	FP	gmodifier = dpitch;
		gmodifier = 1 + gmodifier/ANGLES_10Deg;
	x = gmodifier/(g * c / 32768);
	if (x > 1)
		x = 1;
	if (x < -1)
		x = -1;
	x = FSqrt((1-x*x)/(x*x));
	r = FPATan (x,1);
	if (r < 0.5)
		r = 0.5;

	if (reqroll > 0)
		reqroll = Rads2Rowan(r);
	else
		reqroll = -Rads2Rowan(r);

#ifdef PRINT_AI_DATA
	PrintVar(60, 11, "R Roll %.1f", (FP)(reqroll/182.04));
#endif

 	if (		(ai.manoeuvre != MANOEUVRE_SPLITMANOEUVRE)
			&&	(BanditOnColdSide())
		)
 		if (	(Range < DANGERRANGE)	&& (ai.combatskill > SKILL_REGULAR))
 				reqroll = -reqroll;

	ACM.FastRoll ((Angles)reqroll);
	ACM.ZeroSpecificPower();
}
void	ACMAirStruc::TurnFightSub(ANGLES	HdgIntercept, Bool sitbehindtarget, ANGLES	deltapitch,COORDS3D	target)
{
	ACMMODEL& ACM = *fly.pAcmModel;

	switch (ai.ManStep)
	{
		case PHASE0:
		{
			ACM.Clear ();
			SetManoeuvreTime (1000);
			ACM.maxdeltaforclosework = 0.0;
			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{
			TurnFightPhase1(HdgIntercept, sitbehindtarget, deltapitch, target);
		}
	}

}

void	ACMAirStruc::TurnFightPhase1(ANGLES	HdgIntercept, Bool sitbehindtarget, ANGLES	deltapitch,COORDS3D	target)
{
	ACMMODEL& ACM = *fly.pAcmModel;
	MODEL& MOD = *fly.pModel;
	AirStrucPtr	unfriendly = *ai.unfriendly;

	SLong temp_range;
	temp_range = Range; 	

	SWord	reqdeltahdg,reqdeltahdg_sign;
	UWord	reqdeltahdg_pos;
	SWord	reqdeltapitch,reqdeltapitch_sign;
	UWord	reqdeltapitch_pos;
	Float desiredturn;
	SLong		time;

		reqdeltahdg = 	hdg - HdgIntercept;

 			Math_Lib.Pos (reqdeltahdg,reqdeltahdg_pos,reqdeltahdg_sign);

			reqdeltapitch = PitchIntercept - pitch;
			Math_Lib.Pos (reqdeltapitch,reqdeltapitch_pos,reqdeltapitch_sign);

			ANGLES delta = unfriendly->hdg + ANGLES_180Deg + ANGLES_30Deg - hdg;

			if	(SubjectFacingTarget(ANGLES_45Deg))
			{
				if	(	(delta << ANGLES_60Deg)
						&&	(Range > DANGERRANGE)
						&&	(reqdeltapitch_pos << ANGLES_15Deg)
						&&	(ai.manoeuvre != MANOEUVRE_DIVEANDZOOM)
					)
				{
							ai.manoeuvre = MANOEUVRE_HEADON;
						ai.ManStep = PHASE0;
				}
			}
			if  (		(PitchIntercept >> ANGLES_180Deg)
					&&	(PitchIntercept << ANGLES_340Deg)
					&&	((World.Y - ai.unfriendly->World.Y) > FT_3000)
					&&	(ai.manoeuvre != MANOEUVRE_DIVEANDZOOM)
				)
			{
				ai.ManStep = PHASE0;
				ai.manoeuvre = MANOEUVRE_DIVEANDZOOM;
			}

#ifdef PRINT_AI_DATA
PrintString(0, 18, "                    ");
PrintString(0, 19, "                    ");
PrintString(0, 20, "                    ");
PrintString(0, 21, "                    ");
#endif

			{
				if (sitbehindtarget)
					SlowDownCheck(reqdeltahdg_pos);
				else
					ACM.Thrust(100);
	
				if(unfriendly->classtype->aerobaticfactor > AEROBATIC_LOW)
				{
					if(		((reqdeltahdg_pos < ANGLES_40Deg) && (ACM.maxdeltaforclosework == 0.0))
						||	((reqdeltahdg_pos < ANGLES_45Deg) && (ACM.maxdeltaforclosework != 0.0))		)
					{
	#ifdef PRINT_AI_DATA
		PrintString(0, 18, "Lift Line Calc");
	#endif
						SWord reqroll = RollforTurn(reqdeltapitch, reqdeltahdg, desiredturn, target);
						ACM.FastRoll ((Angles)reqroll);
					}
					else
					{
						ACM.maxdeltaforclosework = 0.0;
						SWord rollpos = roll;
						if (rollpos < 0)
							rollpos = -rollpos;

						TurnFightTargetNotOnNose(reqdeltahdg, reqdeltapitch, reqdeltapitch_sign, reqdeltapitch_pos, deltapitch);
						
					}
				}
				else
				{
					ACM.Pitch(SWord(PitchIntercept));
					SLong desroll = -5 * reqdeltahdg;
					MODLIMIT(desroll, ANGLES_60Deg);
					ACM.FastRoll(desroll);
				}

				if(!ManoeuvreTimeLeft())
				{
					ai.ManStep = PHASE0;
					if((Range > ENGAGERANGE) &&	(ai.firsttactic == TACTIC_LINEABREAST))
						ai.manoeuvre = MANOEUVRE_LINEABREAST;
					else if((Range > ENGAGERANGE) &&	(ai.firsttactic == TACTIC_LINEASTERN))
						ai.manoeuvre = MANOEUVRE_LINEASTERN;
					else
					{
						SWord absdhdg   = AbsAngle(SWord(HdgIntercept)   - SWord(hdg));
						SWord absdpitch = AbsAngle(SWord(PitchIntercept) - SWord(pitch));
						if((absdhdg < ANGLES_30Deg) && (absdpitch < ANGLES_30Deg))
						{
							if((fly.leadflight) && (fly.leadflight->ai.manoeuvre == MANOEUVRE_TOPCOVER))
								ai.manoeuvre = MANOEUVRE_SELECT;
							else
							{
								AirStruc* unf		= (AirStruc*)ai.unfriendly;
								AirStruc* unfbuddy	= unf->FindBuddy();
								if (		(unfbuddy)
										&&	(unf == Persons2::PlayerGhostAC)
										&&	(Range > DANGERRANGE)
										&&	(Range < ENGAGERANGE)
									)
								{
								 	RndVal	rndpc = (RndVal)Math_Lib.rnd(RndValMAX);	
									if	((rndpc > RND50PC)	&&	(Range < VISIBLERANGE))
										_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_BANDIT_RELPOS, MSG_MIGSCOMING_RPT, unfbuddy, *this, unf));
								}
								advantage = TRUE;
								disadvantage = FALSE;
								MoraleMod();
								SetManoeuvreTime (1000);
							}
						}
						else 
							ai.manoeuvre = MANOEUVRE_SELECT;
					}
				}
			}
}


Float	AirStruc::Model_InstTurnRate(AirStrucPtr subject)
{
	FP tr, tr2;


	if (!subject)
		return 0.0;

	tr = subject->fly.dhdg * 0.00009587	/ Timer_Code.FRAMETIME;					

	return(tr);
}


#if BOB_LINUX
#include "BALLIST.H"
#include "BOBHISTG.H"
#endif
long bob_ai_muzzle(AirStruc* a)
{	const long m = long(a->classtype->muzzlevel);
	if (!bob_hist_guns()) return m;
	const int v = int(a->classtype->visible);
	int cannon = 0;
	if ((v == int(ME109) || v == int(ME110)) && a->Anim != NULL)
		for (int i = 0; i < 6 && !cannon; i++)
		{	SLong x, y, z; ULong mv; UWord d, b;
			WeapAnimData* w = SHAPE.GetWeaponLauncher(a, i, x, y, z, mv, d, b, LT_CANNON);
			if (w && w->LoadedStores > 0) cannon = 1; }
	const long r = bob_flown_muzzle(m, v, cannon);
	if (bob_trace_guns())
	{	static long seen[64]; static int ns = 0; const long key = v * 4 + cannon; int k = 0;
		for (; k < ns; k++) if (seen[k] == key) break;
		if (k == ns && ns < 64) { seen[ns++] = key; fprintf(stderr, "[muz] type=%d cannonleft=%d typevalue=%ld flown=%ld\n", v, cannon, m, r); } }
	return r; }

void	ACMAirStruc::CalcLead(AirStrucPtr  subject, AirStrucPtr target, SLong& deltax,SLong& deltay,SLong& deltaz, Bool cutcorner)
{
	if(Range > 2 * WEAPONSRANGE)
	{
		deltax = deltay = deltaz = 0;
		return;
	}

	FP targetvelx = target->vel_x;
	FP targetvely = target->vel_y;
	FP targetvelz = target->vel_z;

	FP VelComp = (subject->vel_x * targetvelx + subject->vel_y * targetvely + subject->vel_z * targetvelz) / subject->vel_;

	FP range = Range;
	range -= 0.0001 * subject->vel_ * Timer_Code.FRAMETIME;
	if(!target->ai.moved)
		range += 0.0001 * target->vel_ * Timer_Code.FRAMETIME;
		
	FP shoottime = FP(range) / ((FP)subject->vel_ - VelComp + (FP)bob_ai_muzzle(subject));
#if BOB_LINUX
	shoottime *= bob_tof_factor(bob_round_of_mvel(long(bob_ai_muzzle(subject))), subject->World.Y * 0.01, range * 0.01,
	                            double(bob_ai_muzzle(subject)) * 1e-4, double(subject->vel_) * 1e-4);
#endif

	deltax = targetvelx * shoottime;
	deltay = targetvely * shoottime;
	deltaz = targetvelz * shoottime;

	deltay += 5000000.0 * shoottime * shoottime;
}

void	ACMAirStruc::TurningFight()
{
	if((ai.unfriendly) && (AirStrucPtr(ai.unfriendly)->classtype->aerobaticfactor == AEROBATIC_LOW))
	{
		TurningFightBomber();
		return;
	}

	switch(ai.ManStep)
	{
		case 0:
		{
			ai.ManStep = 1;
			SetManoeuvreTime(1500);
		}
		case 1:
		{
			SWord	reqdeltahdg,reqdeltahdg_sign;
			UWord	reqdeltahdg_pos;
			COORDS3D	target;
			MODEL& MOD = *fly.pModel;
			AirStrucPtr	unfriendly = *ai.unfriendly;
			SLong vx = 0, vy = 0, vz = 0;

			if(!TimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;

			reqdeltahdg = 	hdg - HdgIntercept;
			Math_Lib.Pos (reqdeltahdg,reqdeltahdg_pos,reqdeltahdg_sign);

		#ifdef PRINT_AI_DATA
			PrintString(0, 15, "Target Tracking");
			PrintString(0, 16, "               ");
		#endif

			if(reqdeltahdg_pos < SWord(ANGLES_90Deg))		
			{
		#ifdef PRINT_AI_DATA
			PrintString(0, 15, "               ");
			PrintString(0, 16, "Lead Tracking  ");
		#endif

				target.X = ai.unfriendly->World.X;
				target.Y = ai.unfriendly->World.Y;
				target.Z = ai.unfriendly->World.Z;
				InterceptandRange (&target);

				CalcLead(*this, *ai.unfriendly,vx,vy,vz, TRUE);

				target.X += vx;
				target.Y += vy;
				target.Z += vz;
				InterceptandRange (&target);

			}
			else
				target = ai.unfriendly->World;

#if BOB_LINUX
			{
				extern void bdg_pursuit_offset(ACMAirStruc*, AirStrucPtr, COORDS3D&, MobileItemPtr);
				const COORDS3D was = target;
				bdg_pursuit_offset(this, AirStrucPtr(ai.unfriendly), target, ACList);
				if (was.X != target.X || was.Y != target.Y || was.Z != target.Z) InterceptandRange(&target);
			}
#endif
			if(AirStrucPtr(ai.unfriendly)->classtype->aerobaticfactor == AEROBATIC_LOW)
				TurnFightSub(HdgIntercept, FALSE, ANGLES_0Deg, target);
			else
				TurnFightSub(HdgIntercept, TRUE, ANGLES_0Deg, target);
		}
	}
}

void ACMAirStruc::TurningFightBomber()
{
	switch(ai.ManStep)
	{
		case 0:
		{
			SetManoeuvreTime(1500);
			ai.ManStep = 1;
		}
		case 1:
		{
			AirStrucPtr	unf = AirStrucPtr(ai.unfriendly);
			if(!unf)
			{
				ai.manoeuvre = MANOEUVRE_SELECT;
				return;
			}

			ACMMODEL& ACM = *fly.pAcmModel;
#if BOB_LINUX
			{
				static int s_no = -1; if (s_no < 0) s_no = getenv("BOB_NO_ATTACK_SPREAD") ? 1 : 0;
				const bool far = Distance3DSquared(&unf->World) > FP(INSIDEWEAPONSRANGE) * FP(INSIDEWEAPONSRANGE);
				ACM.Thrust((s_no || !far) ? 100 : 90 + int((ULong(uniqueID.count) * 2654435761u >> 23) % 11));
			}
#else
			ACM.Thrust(100);
#endif

			if(Distance3DSquared(&unf->World) < FP(INSIDEWEAPONSRANGE) * FP(INSIDEWEAPONSRANGE))
			{
				SLong dx, dy, dz;
				CalcLead(this, unf, dx, dy, dz, FALSE);
				despos.X = unf->World.X + dx;
				despos.Y = unf->World.Y + dy;
				despos.Z = unf->World.Z + dz;
			}
			else
			{
				FP deltas = FP(unf->vel_x) * FP(unf->World.X - World.X) + FP(unf->vel_y) * FP(unf->World.Y - World.Y) + FP(unf->vel_z) * FP(unf->World.Z - World.Z);
				deltas /= FP(unf->vel_);
				FP deltav = FP(vel_x) * FP(unf->vel_x) + FP(vel_y) * FP(unf->vel_y) + FP(vel_z) * FP(unf->vel_z);
				deltav = deltav / FP(unf->vel_) - FP(unf->vel_);
				FP time = 1.25 * deltas / deltav;
				if(deltav < 0)
					time = 0;
				else
					MODMAXMIN(time, 0, 100); 
				despos = unf->World;
				despos.X = FP(despos.X) + time * FP(unf->vel_x);
				despos.Y = FP(despos.Y) + time * FP(unf->vel_y);
				despos.Z = FP(despos.Z) + time * FP(unf->vel_z);
#if BOB_LINUX
				{ extern void bdg_pursuit_offset(ACMAirStruc*, AirStrucPtr, COORDS3D&, MobileItemPtr); bdg_pursuit_offset(this, unf, despos, ACList); }
#endif
			}
#if BOB_LINUX
			{
				extern MANOEUVRE bdg_bomber_pass_done(ACMAirStruc*, bool);
				const MANOEUVRE brk = bdg_bomber_pass_done(this, Distance3DSquared(&unf->World) < FP(INSIDEWEAPONSRANGE) * FP(INSIDEWEAPONSRANGE));
				if (brk != MANOEUVRE_SELECT) { ai.manoeuvre = brk; ai.ManStep = 0; return; }
			}
#endif
			
			InterceptandRange(&despos);

			PitchIntercept += ai.combatskill / 2;
			ACM.Pitch(PitchIntercept);
			SLong desroll = 5 * SWord(HdgIntercept - hdg);
			MODLIMIT(desroll, ANGLES_75_5Deg);
			ACM.FastRoll(desroll);

			if(!TimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;
		}
	}
}
	
void	ACMAirStruc::TurnWithPitchChange(ANGLES	HdgIntercept, Bool sitbehindtarget,COORDS3D	target)
{
		TurnFightSub(HdgIntercept, sitbehindtarget, ANGLES_0Deg, target);
}


Bool	ACMAirStruc::BanditOnColdSide()
{
	SWord reqdeltahdg = hdg - HdgIntercept;

	if	(		(reqdeltahdg < ANGLES_90Deg)
			||	(reqdeltahdg > ANGLES_270Deg)
		)	
	{
		return (FALSE);
	}

	if	(	(		(reqdeltahdg > 0)
				&&	(roll << ANGLES_90Deg)
			)
			||
			(		(reqdeltahdg < 0)
				&&	(roll >> ANGLES_270Deg)
			)
		)
		return(TRUE);
	else
		return(FALSE);

}

void	ACMAirStruc::HighYoYo()
{
	TurningFight();
	return;

}
void ACMAirStruc::Zoom()
{
	ACMMODEL& ACM = *fly.pAcmModel;

	switch(ai.ManStep)
	{
		case PHASE0:
		{
			SetManoeuvreTime(1500);
			ACM.Thrust(100);
			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{
			ACM.VelPitch(ANGLES_45Deg);
			SWord desroll = 0;
			if(ai.unfriendly)
				desroll = SWord(HdgIntercept - hdg);
			MODLIMIT(desroll, ANGLES_45Deg);
			ACM.FastRoll(desroll);

			if(		(!TimeLeft())
				||	((ai.unfriendly) && (World.Y > ai.unfriendly->World.Y + FT_1000))
				||	(vel_ < (3 * classtype->minvel) / 2)	)
			{
				if(ShouldGoHome())
				{
					ai.manoeuvre = MANOEUVRE_SELECT;
					ai.firsttactic = TACTIC_NULL;
					return;
				}

				if(ai.firsttactic == TACTIC_LINEABREAST)
 					ai.manoeuvre = MANOEUVRE_LINEABREAST;
 				else if(ai.firsttactic == TACTIC_LINEASTERN)
 					ai.manoeuvre = MANOEUVRE_LINEASTERN;
 				else if(ai.firsttactic == TACTIC_DIVEANDZOOM)
 					ai.manoeuvre = MANOEUVRE_DIVEANDZOOM;
				else
					ai.manoeuvre = MANOEUVRE_SELECT;
			}
		}
	}

}

void ACMAirStruc::InterceptHigh()
{
	ACMMODEL& ACM = *fly.pAcmModel;
	switch(ai.ManStep)
	{
		case 0:
		{
			ACM.Thrust(100);
			SetManoeuvreTime(1500);
			ai.ManStep = 1;
		}
		case 1:
		{
#if BOB_LINUX
			{ extern void bdg_pursuit_resteer(ACMAirStruc*, MobileItemPtr); bdg_pursuit_resteer(this, ACList); }
#endif
			SWord dhdg = HdgIntercept - hdg;
			if(dhdg < 0)	dhdg = -dhdg;
			PitchIntercept += Angles(dhdg / 4);
			
			ACM.Pitch(PitchIntercept);

			FP desroll = FindRequiredRoll (hdg - HdgIntercept, CombatReqBankData);
			ACM.FastRoll(desroll);

			if(!ManoeuvreTimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;
		}
	}

}

void ACMAirStruc::InterceptLow()
{
	ACMMODEL& ACM = *fly.pAcmModel;
	switch(ai.ManStep)
	{
		case 0:
		{
			ACM.Thrust(100);
			SetManoeuvreTime(1500);
			ai.ManStep = 1;
		}
		case 1:
		{
#if BOB_LINUX
			{ extern void bdg_pursuit_resteer(ACMAirStruc*, MobileItemPtr); bdg_pursuit_resteer(this, ACList); }
#endif
			SWord dhdg = HdgIntercept - hdg;
			if(dhdg < 0)	dhdg = -dhdg;
			PitchIntercept += Angles(dhdg / 4);

			ACM.Pitch(PitchIntercept);

			FP desroll = FindRequiredRoll (hdg - HdgIntercept, CombatReqBankData);
			ACM.FastRoll(desroll);

			if(!ManoeuvreTimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;
		}
	}
}

void	ACMAirStruc::SpinRecovery ()
{
	ACMMODEL& ACM = *fly.pAcmModel;
	MODEL& MOD = *fly.pModel;
	FP rotvelymod;

	switch (ai.ManStep)
	{
		case PHASE0:
		{
			ACM.Thrust (100);

			SetManoeuvreTime (200);

			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{
			MOD.Elevator = 0;
			MOD.Aileron = 0;
			if (MOD.RotVel.y > 0)
			{
				MOD.Rudder = +MAXRUDDER;
			}else
			{
				MOD.Rudder = -MAXRUDDER;
			}

			MOD.RotVel.y = 0.95 * MOD.RotVel.y;
			rotvelymod =  MOD.RotVel.y;
			if (rotvelymod < 0)
				rotvelymod = - rotvelymod;

			if  (rotvelymod < 0.0005)
				ai.ManStep = PHASE2;
			break;
				
		}
		case PHASE2:
		{
			MOD.Rudder = 0;
			MOD.RotVel.y = MOD.RotVel.y/2;
			rotvelymod =  MOD.RotVel.y;
			if (rotvelymod < 0)
				rotvelymod = - rotvelymod;
			if  (rotvelymod > 0.0005)
				ai.ManStep = PHASE1;
			ACM.FastRoll (ANGLES_0Deg);
			ACM.Pitch (ANGLES_5Deg + pitch);
			if (	(pitch >> ANGLES_340Deg)
					||
					(pitch << ANGLES_90Deg)
				)
				ai.manoeuvre = MANOEUVRE_SELECT;
		}
	}
}

void	ACMAirStruc::GainSpeed()
{
	ACMMODEL& ACM = *fly.pAcmModel;
	MODEL& MOD = *fly.pModel;

	switch (ai.ManStep)
	{
		case PHASE0:
		{
			MOD.Rudder = 0;
			SWord reqdeltahdg = 	hdg - HdgIntercept;
			ACM.Thrust (ThrustfromFF());
			if (reqdeltahdg > 0)
				ai.desiredroll = ANGLES_330Deg;
			else
				ai.desiredroll = ANGLES_30Deg;

			SetManoeuvreTime (500);
			ACM.GearUp ();
			ACM.Thrust (ThrustfromFF());
			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{
				ACM.Pitch (ANGLES_355Deg);
			ACM.FastRoll (ai.desiredroll);

			if (!ManoeuvreTimeLeft())
				ai.manoeuvre = MANOEUVRE_SELECT;
			break;
		}
	}
}

void	ACMAirStruc::CollisionAvoidance()
{
	ACMMODEL& ACM = *fly.pAcmModel;

	switch(ai.ManStep)
	{
		case PHASE0:
		{
			ACM.Thrust(100);
			ai.ManStep = PHASE1;
		}
		case PHASE1:
		{
			ACM.VelPitch(ai.desiredpitch);

			SWord deltapitch = SWord(ai.desiredpitch - pitch);
			if(deltapitch < 0) deltapitch *= -1;

			SWord reqroll = FindRequiredRoll(hdg - ai.desiredhdg, CombatReqBankData);
			SWord maxroll = ANGLES_90Deg - 2 * deltapitch;

			MODLIMIT(reqroll, maxroll);
			ACM.FastRoll(reqroll);

			if(!TimeLeft())
			{
				if(ShouldGoHome())
					ai.manoeuvre = MANOEUVRE_DISENGAGED;
				else if(ai.firsttactic == TACTIC_DIVEANDZOOM)
					ai.manoeuvre = MANOEUVRE_DIVEANDZOOM;
				else if(ai.firsttactic == TACTIC_HEADONATTACK)
					ai.manoeuvre = MANOEUVRE_HEADONATTACK;
				else if(ai.firsttactic == TACTIC_LINEABREAST)
					ai.manoeuvre = MANOEUVRE_LINEABREAST;
				else if(ai.firsttactic == TACTIC_LINEASTERN)
					ai.manoeuvre = MANOEUVRE_LINEASTERN;
				else if(ai.firsttactic == TACTIC_VICATTACK)
					ai.manoeuvre = MANOEUVRE_VICATTACK;
				else
					ai.manoeuvre = MANOEUVRE_SELECT;
			}
		}
	}
}

Bool	ACMAirStruc::AllButLdrNotOnCombat ()

{
	AirStrucPtr		ac,leadac;	
	if (formpos == 0)
	{
		ac = *this;
	}else
	{
		ac = fly.leadflight;
	}
	leadac =ac;
	do
	{
		do
		{
			if  (	(ac->movecode==AUTO_COMBAT)
				&&  (	(ac->ai.manoeuvre != MANOEUVRE_TOPCOVER)
					&&	(ac->ai.manoeuvre != MANOEUVRE_LOOKROUND)
					&&	(ac->ai.manoeuvre != MANOEUVRE_DIVEFORHOME)	
					&&	(ac->ai.manoeuvre != MANOEUVRE_CLIMBFORHOME)
					&&	(ac->ai.manoeuvre != MANOEUVRE_STRAIGHTDIVE)
					&&	(ac->ai.manoeuvre != MANOEUVRE_GOHOME )		
					&&	(ac->ai.manoeuvre != MANOEUVRE_WELDEDWINGMAN )
					)
				&&
					(formpos != 0)
				)
				return (FALSE);
			ac = *ac->Follower();
		}
		while (ac);
	leadac = *leadac->fly.nextflight;
	ac = leadac;
	}
	while (leadac);
	return (TRUE);

}
Bool	ACMAirStruc::AllOnTopCover ()

{
	AirStrucPtr		ac,leadac;	
	if (formpos == 0)
	{
		ac = *this;
	}else
	{
		ac = fly.leadflight;
	}
	leadac =ac;

	do
	{
		do
		{
			if (	ac->movecode==AUTO_COMBAT
				&&	ac->ai.manoeuvre != MANOEUVRE_TOPCOVER
				&&  (InterceptandRange(ac),Range<METRES4000)
				)
				return (FALSE);
			ac = *ac->Follower();
		}
		while (ac);
	leadac = *leadac->fly.nextflight;
	ac = leadac;
	}
	while (leadac);
	return (TRUE);

}

void	ACMAirStruc::ClimbAtBestSpeed ()
{

}

void	ACMAirStruc::AutoShoot (Bool manual)
{
	if((ai.unfriendly == NULL) || (AirStrucPtr(ai.unfriendly)->nationality == nationality))
		return;

	AirStrucPtr unf = AirStrucPtr(ai.unfriendly);
	FP velx = vel_x;
	FP vely = vel_y;
	FP velz = vel_z;

	COORDS3D trg = unf->World;
	FP dotprod = velx * FP(trg.X - World.X) + vely * FP(trg.Y - World.Y) + velz * FP(trg.Z - World.Z);
	if(dotprod < 0)
		return;

	FP range = Distance3D(&World, &trg);
	int maxrange = WEAPONSRANGE;
	if(range > maxrange)
		return;

	if(dotprod < 0.9 * FP(vel_) * range)
		return;

	SLong dx, dy, dz;
	Range = range;
	CalcLead(this, unf, dx, dy, dz, FALSE);
	{ extern float bdg_gun_lead(AirStrucPtr); const float lf = bdg_gun_lead(this); if (lf < 1.0f) { dx = SLong(dx * lf); dy = SLong(dy * lf); dz = SLong(dz * lf); } }
	trg.X += dx;
	trg.Y += dy;
	trg.Z += dz;

	FP targsize = 1000;

	InterceptandRange(&trg);
	FP perror = (SWord(PitchIntercept) - SWord(pitch));
	if(perror < 0)	perror *= -1;
	FP herror = (SWord(HdgIntercept) - SWord(hdg));
	if(herror < 0)	herror *= -1;
	if(herror > perror)	perror = herror;
	perror = perror * Range / 10431.0;

	{	static const int s_ga = getenv("BOB_TRACE_GUNAIM") ? 1 : 0;
		if (s_ga && unf->classtype && unf->classtype->aerobaticfactor == AEROBATIC_LOW && range < 70000)
		{	FP cosoff = dotprod / (FP(vel_) * range + 1.0);
			fprintf(stderr, "[gunai-r] t=%.2f id=%d tgt=%d d=%.0f cosoff=%.4f perr=%.1f fire=%d sd=%d v=%.0f\n", timeofday * 0.01, int(uniqueID.count), int(unf->uniqueID.count), range * 0.01, double(cosoff), double(perror) * 0.01, perror < targsize ? 1 : 0, int(weap.ShootDelay), double(vel_) * 1e-4); } }
	if(perror < targsize)
		FireABullet(128);			
	else
		if((follower) && (!Math_Lib.rnd(100)))
			_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_SHOOTHIM, MSG_SHOOTHIM, Follower(), NULL, this));

	if(		(unf->movecode == AUTO_COMBAT) && (unf != Persons2::PlayerGhostAC)
		&&	(Math_Lib.rnd() < 2 * unf->ai.combatskill) && (unf->ai.unfriendly != this)	)
	{
		if(unf->fly.numinsag)
			unf->SetUnfriendly(fly.expandedsag);
		else
			unf->SetUnfriendly(this);
		unf->ai.manoeuvre = MANOEUVRE_SELECT;
		unf->ai.ManStep = 0;
	}

}

void	AirStruc::PublicFireABullet(SWord delaybetweenbursts, Bool isArmed)
{
	FireABullet(delaybetweenbursts,isArmed);
}
#if defined(BOB_LINUX)
static bool bob_friend_in_line(AirStruc* me)
{
	static int on = -1;
	if (on < 0) { const char* e = getenv("BOB_FRIENDFIRE_GUARD"); on = !(e && e[0] == '0'); }
	if (!on || Manual_Pilot.ControlledAC2 == me) return false;
	double vx = double(me->vel_x), vy = double(me->vel_y), vz = double(me->vel_z);
	const double vl = sqrt(vx*vx + vy*vy + vz*vz);
	if (vl < 1.0) return false;
	vx /= vl; vy /= vl; vz /= vl;
	double tr = 1e30;
	if (me->ai.unfriendly) {
		const double tx = double(me->ai.unfriendly->World.X - me->World.X), ty = double(me->ai.unfriendly->World.Y - me->World.Y), tz = double(me->ai.unfriendly->World.Z - me->World.Z);
		tr = sqrt(tx*tx + ty*ty + tz*tz);
	}
	for (MobileItemPtr m = mobileitem::GetACList(); m; m = m->nextmobile) {
		AirStruc* o = (AirStruc*)m;
		if (o == me || o->Status.size != AIRSTRUCSIZE || o->nationality != me->nationality || o->Status.deadtime || o->Status.deaded) continue;
		const double dx = double(o->World.X - me->World.X), dy = double(o->World.Y - me->World.Y), dz = double(o->World.Z - me->World.Z);
		const double along = dx*vx + dy*vy + dz*vz;
		if (along <= 0.0 || along > 60000.0 || along > tr + 10000.0) continue;
		const double d2 = dx*dx + dy*dy + dz*dz, perp2 = d2 - along*along;
		if (perp2 < 1200.0 * 1200.0) {
			if (getenv("BOB_TRACE_FFGUARD")) { static int n = 0; if (n++ < 20) fprintf(stderr, "[ffguard] id=0x%x holds fire: friendly 0x%x %.0f m ahead, %.1f m off the line (target %.0f m)\n", (unsigned)me->uniqueID.count, (unsigned)o->uniqueID.count, along * 0.01, sqrt(perp2 > 0 ? perp2 : 0) * 0.01, tr < 1e29 ? tr * 0.01 : -1.0); }
			return true;
		}
	}
	return false;
}
#endif
void	AirStruc::FireABullet(SWord delaybetweenbursts, Bool isArmed)
{
#if defined(BOB_LINUX)
	if (weap.ShootDelay <= 0 && bob_friend_in_line(this)) return;
#endif
	WeapAnimData*	weapon;
	SLong			xpos, ypos, zpos;
	UWord			index;
	ULong			mvel;
	UWord			mdelay,mburst;
	UWord			theShape;

	if (weap.ShootDelay <=0)
	{
		WorldStuff*	worldptr = mobileitem::currworld;
		SLong			highestammo = 0;
		UWord			indexlist[6];
		UWord			indexcnt;
		WeapAnimData*	useweapon = NULL;
		SLong			usexpos, useypos, usezpos;
		ULong			usemvel;
		UWord			useindex;
		UWord			usemdelay;
		UWord			usemburst;
		UWord			useShape;

		if(Distance3DSquared(&Persons2::PlayerGhostAC->World) < 10000.0 * 10000.0)
			Trans_Obj.PlayGunSound((mobileitem* )this,*worldptr);

		theShape = BULLET;

		SByte bullettype = LT_BULLET;
		indexcnt = 0;

		if((classtype->visible == ME109) || (classtype->visible == ME110))
		{
			bullettype = LT_CANNON;
			for (index = 0; index < 6; index++)
			{
				weapon = SHAPE.GetWeaponLauncher(this,index,xpos,ypos,zpos,mvel,mdelay,mburst,bullettype,&theShape);
				if (weapon)
				{
					indexlist[indexcnt++] = index;
					if (weapon->LoadedStores > highestammo)
					{
				 		highestammo = weapon->LoadedStores;
						useweapon = weapon;
						usexpos = xpos;
						useypos = ypos;
						usezpos = zpos;
						useindex = index;
						usemdelay = mdelay;
						usemburst = mburst;
						useShape = theShape;
						usemvel = mvel;
					}



						if (this==Persons2::PlayerSeenAC)
						{
							_DPlay.NewBullet(mburst,index);
						}
				}
			}
		}

		if(!useweapon)
		{
			bullettype = LT_BULLET;
			if (bob_hist_guns()) indexcnt = 0;
			for (index = 0; index < 6; index++)
			{
				weapon = SHAPE.GetWeaponLauncher(this,index,xpos,ypos,zpos,mvel,mdelay,mburst,bullettype,&theShape);
				if (weapon)
				{
					indexlist[indexcnt++] = index;
					if (weapon->LoadedStores > highestammo)
					{
				 		highestammo = weapon->LoadedStores;
						useweapon = weapon;
						usexpos = xpos;
						useypos = ypos;
						usezpos = zpos;
						useindex = index;
						usemdelay = mdelay;
						usemburst = mburst;
						useShape = theShape;
						usemvel = mvel;
					}



						if (this==Persons2::PlayerSeenAC)
						{
							_DPlay.NewBullet(mburst,index);
						}
				}
			}
		}

		if (useweapon)
		{
			SLong	i;
			SLong	otherindex = useindex;
			for (i=0; i < indexcnt; i++)
			{
				if (indexlist[i] != useindex)
				{
					otherindex = indexlist[i];
					break;
				}
			}

 			if (bob_gun_known(int(classtype->visible)))
 				usemdelay = bob_gun_period(usemdelay);
 			SLong	mydelaybetweenbursts = usemburst * usemdelay;
 			if (mydelaybetweenbursts > delaybetweenbursts)
 				delaybetweenbursts = mydelaybetweenbursts;

			ULong	numrealbullets = usemburst;
			Trans_Obj.LaunchManyGunBullets(	(mobileitem* )this,
		 									usemvel,
		 									numrealbullets,
		 									usemdelay,
		 									useindex,
		 									otherindex,
		 									(ShapeNum)useShape,
		 									usexpos,
		 									useypos,
		 									usezpos,
		 									*worldptr,
		 									ANGLES_0Deg,
											bullettype,
											isArmed);
		 
			if (bob_trace_guns())
				fprintf(stderr, "[gunai] t=%d type=%d lt=%d burst=%d dly=%d muz=%ld stores=%d\n", bob_gun_now(), int(classtype->visible), int(bullettype), int(usemburst), int(usemdelay), long(usemvel), int(useweapon->LoadedStores));
			if (!bob_gun_known(int(classtype->visible)))
			useweapon->LoadedStores -= classtype->noGuns;

			if (this==Persons2::PlayerSeenAC)
			{
			 	_DPlay.NewBullet(usemburst,useindex);
			}
		}

		weap.ShootDelay = delaybetweenbursts;
	}
}

void	AirStruc::FireARocket(SWord delaybetweenbursts,Bool isArmed)
{
	WeapAnimData*	weapon;
	SLong			xpos, ypos, zpos;
	UWord			index;
	ULong			mvel;
	UWord			mdelay,mburst;
	UWord			theShape;

	if (weap.ShootDelay <=0)
	{
		WorldStuff*	worldptr = mobileitem::currworld;
		SLong			highestammo = 0;
		UWord			indexlist[6];
		UWord			indexcnt;
		WeapAnimData*	useweapon = 0;
		SLong			usexpos, useypos, usezpos;
		ULong			usemvel;
		UWord			useindex;
		UWord			usemdelay;
		UWord			usemburst;
		UWord			useShape;

		indexcnt = 0;

		for (index = 0; index < 6; index++)
		{
			weapon = SHAPE.GetWeaponLauncher(this,index,xpos,ypos,zpos,mvel,mdelay,mburst,LT_ROCKET,&theShape);
			if (weapon)
			{
				indexlist[indexcnt++] = index;
				if (weapon->LoadedStores > highestammo)
				{
				 	highestammo = weapon->LoadedStores;
					useweapon = weapon;
					usexpos = xpos;
					useypos = ypos;
					usezpos = zpos;
					useindex = index;
					usemdelay = mdelay;
					usemburst = mburst;
					useShape = theShape;
					usemvel = mvel;
				}



					if (this==Persons2::PlayerSeenAC)
					{
						_DPlay.NewBullet(mburst,index);
					}
			}
		}

		if (useweapon)
		{
			SLong	i;
			SLong	otherindex = useindex;
			for (i=0; i < indexcnt; i++)
			{
				if (indexlist[i] != useindex)
				{
					otherindex = indexlist[i];
					break;
				}
			}
#ifdef PRINT_AI_DATA
	PrintVar(20, 14, "Muz Vel %.1f ", (FP)(usemvel / 10) );
#endif

			WorldStuff*	worldptr = mobileitem::currworld;
			Trans_Obj.LaunchRocket( (mobileitem*)this,
									(ShapeNum)useShape,
									usexpos, 
									useypos,
									usezpos,			  
									*worldptr);
		 	
			useweapon->LoadedStores--;
			weap.ShootDelay = usemdelay;
			

			if (this==Persons2::PlayerSeenAC)
			{
			 	_DPlay.NewBullet(usemburst,useindex);
			}
		}
	}

}
	
SWord	ACMAirStruc::ManoeuvreTimeLeft ()

{
	return(TimeLeft());

}

bool	ACMAirStruc::WeldedWingSixOK()
{
	bool sixok = true;
	int range = ENGAGERANGE;
	if  ( !ManoeuvreTimeLeft())
	{
#if defined(BOB_LINUX)
		if (ai.attacker && bob_ai_sees(this, ai.attacker))
#else
		if (ai.attacker)
#endif
		{
			if (BreakCallNecessary(this, ai.attacker, range))
			{
				sixok = false;
				MANOEUVRE manoeuvre;
				RndVal	rndnum = Math_Lib.rnd();
				if	(rndnum < RND50PC)
					manoeuvre = MANOEUVRE_BREAKTURN;
				else
					manoeuvre = MANOEUVRE_SPLITS;

				Art_Int.SetEngage(this,ai.attacker,manoeuvre,ANGLES_0Deg,ANGLES_0Deg, FALSE);
				if (leader)
					_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_NOTCLEAR, MSG_CLEAR_RPT, *this, NULL, ((AirStrucPtr)leader)));
			}

		}
#if defined(BOB_LINUX)
		if (	(leader)	&&	(((AirStrucPtr)leader)->ai.attacker) && bob_ai_sees(this, ((AirStrucPtr)leader)->ai.attacker))
#else
		if (	(leader)	&&	(((AirStrucPtr)leader)->ai.attacker))
#endif
		{
			if (BreakCallNecessary(((AirStrucPtr)leader), ((AirStrucPtr)leader)->ai.attacker, range))
			{
				sixok = false;
			   BreakCallandReaction(this, ((AirStrucPtr)leader), ((AirStrucPtr)leader)->ai.attacker);


			}
		}
		if(sixok)
		{
			int drange = range - DANGERRANGE;
			if (drange < 0)
				drange = 0;
			int time = 200 + drange/100;
			SetManoeuvreTime (time);
		}else
			SetManoeuvreTime (200);
	}
	return(sixok);

}

bool	ACMAirStruc::BreakCallNecessary(AirStrucPtr currac,AirStrucPtr unf, int range)
{
	bool Break = false;
	if (		(currac->ai.unfriendly != unf)
			||	(currac->AcIsPlayer())
		)
	{
  		ANGLES	oldhdgint, oldpitchint;
		SLong	oldrange;
		ANGLES	hdgint;
		oldhdgint = HdgIntercept;
		oldpitchint = PitchIntercept;
		oldrange  = Range;

		Art_Int.InterceptRangeFromTo(currac, unf);
		range = Range;
		if (Range < ENGAGERANGE)
		{
			ANGLES delta = HdgIntercept + ANGLES_180Deg + ANGLES_45Deg - currac->hdg;
			if ((delta) << (ANGLES_90Deg))
				Break = true;
		}
		PitchIntercept = oldpitchint;
		HdgIntercept = oldhdgint;
		Range = oldrange;
	}

	return(Break);
}

void AirStruc::SetFollowersTactic(tFirstEncounterTactics TACTIC)
{
	AirStrucPtr Lead, Foll;
	for(Lead = FindGroupLeader(); Lead; Lead = Lead->fly.nextflight)
		for(Foll = Lead; Foll; Foll = Foll->Follower())
			if(Foll->ai.manoeuvre != MANOEUVRE_FORCETOPCOVER)
				Foll->ai.firsttactic = TACTIC;
}

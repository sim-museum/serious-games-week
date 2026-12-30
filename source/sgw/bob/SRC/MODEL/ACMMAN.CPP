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

#include	"COLLIDED.H"
#include	"DOSDEFS.H"
#include	"WORLDINC.H"
#include	"FLYMODEL.H"
#include	"MYMATH.H"
#include	"ENUMBITS.M"
#include	"time.h"
#include	"RANGES.H"
#include	"MISSMAN2.H"
#include	"MOVEMENT.H"
#include	"TRANSITE.H"
#include	"AI.H"
#include	"MILES.H"
#include	"LANDSCAP.H"
#include	"VIEWSEL.H"
#include	"3DCOM.H"
#include	"SPEED.H"
#include	"PERSONS2.H"
#include "MONOTXT.H"
#include "MODVEC.H"
#include "MODEL.H"
#include "ACMMODEL.H"
#include	"REPLAY.H"
#include "OVERLAY.H"
#if defined(BOB_LINUX)
#include <map>
#include <math.h>
#include <stdio.h>
#include <stdlib.h>
void bob_fm_bench(ACMAirStruc*);
void bob_fm_fbench(ACMAirStruc*);
#endif

struct RequiredElevatorElement
	{
		ANGLESInst pitch; SWord elevator;
	};




static RequiredElevatorElement 	RequiredElevatorData[] =
			{
				{ANGLES_FifthDeg, 1},
				{ANGLES_HalfDeg, 4},
				{ANGLES_1Deg, 6},
				{ANGLES_2Deg, 8},
				{ANGLES_3Deg, 10},
				{ANGLES_4Deg, 12},
				{ANGLES_5Deg, 14},
				{ANGLES_6Deg, 16},
				{ANGLES_10Deg, 20},
				{ANGLES_22Deg, MAXELEVATOR},
				{ANGLES_180Deg, MAXELEVATOR}
			};



struct RequiredAileronElement
	{
		ANGLESInst roll; SWord aileron;
	};



static RequiredAileronElement 	RequiredAileronData[] =
			{
				{ANGLES_FifthDeg, 2},
				{ANGLES_HalfDeg, 3},
				{ANGLES_1Deg, 4},
				{ANGLES_2Deg, 6},
				{ANGLES_3Deg, 10},
				{ANGLES_4Deg, 12},
				{ANGLES_5Deg, 16},
				{ANGLES_6Deg, 20},
				{ANGLES_10Deg, 24},
				{ANGLES_22Deg, 28},
				{ANGLES_90Deg, 60},
				{ANGLES_180Deg, 60}
			};

Bool	AirStruc::TargetOnSubjectTail(ANGLES angle)

{
	AirStrucPtr	unfriendly = *ai. unfriendly;
	
	ANGLES delta = HdgIntercept + ANGLES_180Deg + angle - hdg;
	ANGLES anglerange = angle + angle;

	if ((delta) << (anglerange))
	{
		delta = - PitchIntercept + angle - pitch;
		if ((delta) << (anglerange))
		{
		 	return (TRUE);
		}else
		{
			return (FALSE);
		}
	}else
	{
		return (FALSE);
	}

}

Bool	AirStruc::SubjectOnTargetTail(ANGLES angle)

{

	AirStrucPtr	unfriendly = *ai.unfriendly;
	SWord temp;
	SWord range = angle;
	
	temp = HdgIntercept  - unfriendly->hdg; 
	if  (		(temp < range)
			&&	(temp > -range)
		)
	{
		temp = PitchIntercept - unfriendly->pitch;
		if  (		(temp < range)
				&&	(temp > -range)
			)
		{
	 		return (TRUE);
		}else
		{
			return (FALSE);
		}
	}else
	{
		return (FALSE);
	}


}
Bool	ACMAirStruc::NoseToTail (ANGLES angle)
{
	AirStrucPtr	unfriendly = *ai.unfriendly;

	if ((hdg + ANGLES_180Deg + angle - unfriendly->hdg) << (angle + angle))
	{
	 	return (TRUE);
	}else
	{
		return (FALSE);
	}

}	

Bool	AirStruc::TargetFacingSubject(ANGLES angle)
{
	AirStrucPtr	unfriendly = *ai.unfriendly;

	if ((HdgIntercept + ANGLES_180Deg + angle - unfriendly->hdg) << (angle + angle))
	{
	 	return (TRUE);
	}else
	{
		return (FALSE);
	}

}

Bool	AirStruc::SubjectFacingTarget(ANGLES angle)
{
	if ((HdgIntercept + angle - hdg) << (angle + angle))
	{
	 	return (TRUE);
	}else
	{
		return (FALSE);
	}

}

Bool	AirStruc::AircraftDamaged()
{
	AirStrucPtr ac = this;
	if(ac == Persons2::PlayerGhostAC)
		ac = Persons2::PlayerSeenAC;

	if(!fly.numinsag)
	{
		AircraftAnimData* acanim = (AircraftAnimData*)(ac->Anim);
		if(		(acanim->LEFTWINGOUT	> 63)
			||	(acanim->LEFTWINGIN		> 63)
			||	(acanim->RIGHTWINGOUT	> 63)
			||	(acanim->RIGHTWINGIN	> 63)
			||	(acanim->ENGINELEFT		> 63)
			||	(acanim->ENGINERIGHT	> 63)
			||	(acanim->TAIL			> 127)
			||	(acanim->FINLEFT		> 127)
			||	(acanim->FINRIGHT		> 127)
			||	(acanim->FRONT			> 127)
			||	(acanim->LEFTWHEEL		> 127)
			||	(acanim->RIGHTWHEEL		> 127)
			||	(acanim->FUELTANK		> 127)
			||	(acanim->CANOPY			> 127)
			||	(acanim->OTHER			> 127)	)
			return(TRUE);
	}
	else
	{
		SimpleAircraftAnimData* acanim = (SimpleAircraftAnimData*)(ac->Anim);
		if(		(acanim->LEFTWINGOUT	> 63)
			||	(acanim->LEFTWINGIN		> 63)
			||	(acanim->RIGHTWINGOUT	> 63)
			||	(acanim->RIGHTWINGIN	> 63)
			||	(acanim->ENGINELEFT		> 63)
			||	(acanim->ENGINERIGHT	> 63)
			||	(acanim->OTHER			> 127)	)
			return(TRUE);
	}

	return(FALSE);

}

UByte	AirStruc::CombatFactor()
{
	UWord retval;

	retval = (ai.morale)*(64.0/MORALE_TOPMORALE) + (ai.combatskill)*(192.0/SKILL_MAX);
	if (retval > 255)
		retval = 255;
	

	return((UByte)retval);
}
UByte	AirStruc::FlyingFactor()
{
	UWord retval;
	
	retval = (ai.morale)*(64.0/MORALE_TOPMORALE) + (ai.combatskill)*(192.0/SKILL_MAX);
	if (retval > 255)
		retval = 255;
	
	return((UByte)retval);
}

void	ACMAirStruc::SelectNextDisengageManoeuvre ()
{
	AirStrucPtr	unfriendly = NULL;
	if (ai.unfriendly && ai.unfriendly->Status.size == AIRSTRUCSIZE)
		unfriendly = *ai.unfriendly;

	if(!unfriendly)
	{
		ai.manoeuvre = MANOEUVRE_DISENGAGED;
		ai.simpleacm = TRUE;
		ai.ManStep = 0;
		return;
	}

	if(Distance3DSquared(&FindFormpos0()->World) > Float(HALFVISIBLERANGE) * Float(HALFVISIBLERANGE))
		if((!ai.unfriendly) || (!TargetFacingSubject(ANGLES_90Deg)))
		{
			SetUnfriendly(NULL);
			ai.manoeuvre = MANOEUVRE_REGROUP;
			ai.ManStep = 0;
			return;
		}


	if(!ai.attacker)
	{
		if(ai.unfriendly)
			SetUnfriendly(NULL);
		ai.manoeuvre = MANOEUVRE_DISENGAGED;
		ai.simpleacm = TRUE;
		ai.ManStep = 0;
		return;
	}

	if((unfriendly->classtype->aerobaticfactor > AEROBATIC_MEDIUM) && (classtype->aerobaticfactor == AEROBATIC_MEDIUM))
	{
		if(Range > ENGAGERANGE)
			ai.manoeuvre = MANOEUVRE_EXTENSION;
		else if (AboveGround(FT_1000))
			ai.manoeuvre = MANOEUVRE_DIVINGSPIN;
		else
			ai.manoeuvre = MANOEUVRE_BREAK90;
	}
	else if((Range > ENGAGERANGE) && (AircraftDamaged()))
	{
		if(ai.morale < MORALE_GOOD)
			ai.manoeuvre = MANOEUVRE_DIVEFORHOME;
		else if	(ai.combatskill < SKILL_REGULAR)
			ai.manoeuvre = MANOEUVRE_GOHOME;
		else
			ai.manoeuvre = MANOEUVRE_CLIMBFORHOME;

		AirStrucPtr	u=*ai.unfriendly;
		if(u)
		{
			SetUnfriendly(NULL);
		}
	}
	else if(	(!unfriendly)
			||	(Range > BREAKOFFRANGE)		)
	{
		ai.manoeuvre = MANOEUVRE_DISENGAGED;
		SetUnfriendly(NULL);
		ai.simpleacm = TRUE;
	}
	else
	{
		if(AircraftDamaged())
			if (SubjectFacingTarget(ANGLES_60Deg))
				ai.manoeuvre = MANOEUVRE_MOVEAWAY;
			else
				ai.manoeuvre = MANOEUVRE_EXTENSION;

		if(ai.morale < MORALE_POOR)
		{
			if(ai.combatskill <= SKILL_POOR)
				ai.manoeuvre = MANOEUVRE_TURNINGFIGHT;
			else if (ai.combatskill < SKILL_REGULAR)
				ai.manoeuvre = MANOEUVRE_DIVEFORHOME;
			else
				ai.manoeuvre = MANOEUVRE_EXTENSION;
		}
		else
		{
			if(TargetFacingSubject(ANGLES_60Deg))
				SelectTailToNoseManoeuvre();
			else
			{
				if(SubjectFacingTarget(ANGLES_60Deg))
					ai.manoeuvre = MANOEUVRE_MOVEAWAY;
				else
					ai.manoeuvre = MANOEUVRE_EXTENSION;
			}
		}
	}
}

void	ACMAirStruc::PanicManoeuvres()
{
	int startpoint = Math_Lib.rnd(6);
	switch (startpoint)
	{
		case	0:
		{
			if (!(M_SpinOut()))
				ai.manoeuvre=MANOEUVRE_MILDSCISSORS;
			break;
		}
		case	1:
		{
			if (World.Y > FT_3000)
				ai.manoeuvre = MANOEUVRE_DIVEFORHOME;
			else
				ai.manoeuvre= MANOEUVRE_GOHOME;
			break;
		}
		case	2:
		{
			if (World.Y > FT_3000)
				ai.manoeuvre = MANOEUVRE_STRAIGHTDIVE;
			else
				ai.manoeuvre = MANOEUVRE_MILDSCISSORS;
			break;
  		}
  		case	3:
		{
			ai.manoeuvre = MANOEUVRE_MILDSCISSORS;
			break;
		}
		case	4:
		{
			ai.manoeuvre = MANOEUVRE_PANICTURN;
			break;
		}
		case	5:
		{
			ai.manoeuvre = MANOEUVRE_PANICTURN;
			break;
		}

	}

	advantage = FALSE;
	disadvantage = FALSE;
}

void	ACMAirStruc::BanditHighManoeuvre()
{
	if(TargetFacingSubject(ANGLES_45Deg))
	{
		if(ai.morale > MORALE_MEDIUM)
			ai.manoeuvre = MANOEUVRE_GAINHEIGHT;
		else
			PanicManoeuvres();
	}
	else
	{
		if(ai.morale > MORALE_MEDIUM)
		{
			if(Math_Lib.rnd(2))
			{
					ai.manoeuvre=ManoeuvreBasedOnSkill(SKILL_REGULAR,MANOEUVRE_TURNINGFIGHT,MANOEUVRE_BREAKTURN);
			}else
			ai.manoeuvre = MANOEUVRE_GAINHEIGHT;
		}else
			ai.manoeuvre = MANOEUVRE_EXTENSION;
	}
}


void	ACMAirStruc::LowAltManoeuvre()
{
}


Bool	ACMAirStruc::TooLow()
{
	Bool retval = FALSE;
	if((vel_y < 0) && (SWord(pitch) < 0) && (World.Y < HIGHESTGROUND))
	{
		FP TimeToRoll =  SWord(roll) * 100.0;
		TimeToRoll    /= classtype->maxrollrate;

		FP fvely = vel_y;
		FP TimeToLevelOut = -FP(SWord(pitch)) / FP(CalcMaxPitchRate() * 0.01);
		FP AltLoss        = -fvely * 0.0001 * (TimeToRoll + TimeToLevelOut * 0.55);
		AltLoss -= 0.0256 * fvely;

		int groundlevel = Land_Scape.GetGroundLevel(this);
		if((ai.simpleacm) && (ai.unfriendly != Persons2::PlayerGhostAC))
			groundlevel += 10000;
		else
			groundlevel += 5000;

		if(groundlevel > World.Y - AltLoss)
			retval = TRUE;
	}

	return (retval);
}

void	ACMAirStruc::BanditLowManoeuvre()
{
	AirStrucPtr	unfriendly = *ai. unfriendly;

	if(unfriendly->classtype->aerobaticfactor == AEROBATIC_LOW)
		ai.manoeuvre = MANOEUVRE_DIVEANDZOOM;
	else if(SubjectFacingTarget(ANGLES_45Deg))
	{
		if((SubjectOnTargetTail(ANGLES_45Deg)) && (ai.combatskill > SKILL_REGULAR))
			ai.manoeuvre = MANOEUVRE_UPANDUNDER;
		else if((ai.morale > MORALE_MEDIUM) || (Math_Lib.rnd(20)))
		{
			if(Math_Lib.rnd(2))
				ai.manoeuvre = MANOEUVRE_TURNINGFIGHT;
			else
				ai.manoeuvre = MANOEUVRE_DIVEANDZOOM;
		}
		else
			ai.manoeuvre = MANOEUVRE_LAZYTURN;
	}
	else
	{
		MANOEUVRE tempman;
		if(SubjectFacingTarget(ANGLES_90Deg))
			tempman = MANOEUVRE_TURNINGFIGHT;
		else
			tempman = MANOEUVRE_SPLITS;
		if((ai.morale > MORALE_MEDIUM) || (!Math_Lib.rnd(20)))
		{
			if (ai.morale < MORALE_GOOD)	
				ai.manoeuvre=ManoeuvreBasedOnSkill(SKILL_REGULAR,MANOEUVRE_TURNINGFIGHT,tempman);
			else
				ai.manoeuvre=ManoeuvreBasedOnSkill(SKILL_REGULAR,tempman,MANOEUVRE_TURNINGFIGHT);
		}
		else
			ai.manoeuvre = MANOEUVRE_LAZYTURN;
	}
}

void	ACMAirStruc::ChooseRadioMessage()
{
	ANGLES trgtlead = ActualLead(*ai.unfriendly, *this);

	if  (		(Range	< INSIDEWEAPONSRANGE)
			&&	(TargetHasCorrectLead(trgtlead, ANGLES_3Deg))
		)
	{
		AirStrucPtr	unfriendly = *ai. unfriendly;
		AirStrucPtr	unfbuddy = unfriendly->FindBuddy();
		if (unfbuddy && !unfbuddy->AcIsPlayer())
			_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_SHOOTHIM, MSG_SHOOTHIM, unfbuddy, *this, unfriendly));
	}

 	if	 (		(Range	< DANGERRANGE)
			&&	(Math_Lib.rnd(RndValMAX) < RND10PC)
			&&	(TargetOnSubjectTail(ANGLES_45Deg))
		 )
	{
		SWord	droll = roll - ((AirStruc*)ai.unfriendly)->roll;
		if (droll < 0)
			droll = -droll;
		
		if (		(roll >> ANGLES_60Deg)
				&& 	(roll << ANGLES_300Deg)
				&&	(droll < 6536)
					
		   )
		{
			SWord	dhdg = fly.dhdg;
			if (dhdg < 0)
				dhdg = -dhdg;
			SWord	trgdhdg = ((AirStruc*)ai.unfriendly)->fly.dhdg;
			if (trgdhdg < 0)
				trgdhdg = -trgdhdg;
			SWord delta = trgdhdg - dhdg;
			if (		(delta > 0)
					&&	((dhdg * 100/Timer_Code.FRAMETIME) > ((SWord)ANGLES_5Deg))
					&&	((trgdhdg * 100/Timer_Code.FRAMETIME) > ((SWord)ANGLES_6Deg))
			   )
			{
				AirStruc*	callee = FindBuddy();
				if (callee)
				{
					if(Math_Lib.rnd(2))
						_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_OUTTURN, MSG_OUTTURN, *this, NULL, callee));
					else
						_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_TURNINSIDE, MSG_OUTTURN, *this, NULL, callee));
				}
			}
		}
	}



}
bool bob_fai_all();
#if defined(BOB_LINUX)
static bool bob_acmt_seen() { static int on = -1; if (on < 0) on = getenv("BOB_ACMTYPE_OLD") ? 0 : 1; return on != 0; }
#endif
void	ACMAirStruc::SetACMType()
{
	if	(
			(
					(ai.unfriendly == Persons2::PlayerGhostAC)
				||	(ai.attacker == Persons2::PlayerGhostAC)
#if defined(BOB_LINUX)
				||	(bob_acmt_seen() && Persons2::PlayerSeenAC && ((ai.unfriendly == Persons2::PlayerSeenAC) || (ai.attacker == Persons2::PlayerSeenAC)))
#endif
				||	(this == Manual_Pilot.ControlledAC2)
			   	||	(
							(Save_Data.gamedifficulty [GD_AIPILOTSALLTIME] || bob_fai_all())
						||	(ai.unfriendly && ai.unfriendly->uniqueID.commsmove)
						||	(ai.attacker && ai.attacker->uniqueID.commsmove)
					)
			)
			&& (classtype->visible != DEF)
			&& (classtype->visible != JU87)
		)
	{
		if(ai.simpleacm)
		{
			Manual_Pilot.InitFlightModelPos(this);
		}
		ai.simpleacm = FALSE;
	}
	else
	{
#if defined(BOB_LINUX)
		{ static int s_tr = -1; if (s_tr < 0) s_tr = getenv("BOB_TRACE_ACMT") ? 1 : 0;
		  if (s_tr && !ai.simpleacm) fprintf(stderr, "[acmt] t=%.2f id=%d SetACMType -> simple: unf=%d att=%d ghost=%d man=%d eq=%d vis=%d def=%d ju87=%d p=%p g=%p s=%p\n", double(mobileitem::timeofday) * 0.01, int(uniqueID.count),
		      ai.unfriendly ? int(ai.unfriendly->uniqueID.count) : -1, ai.attacker ? int(ai.attacker->uniqueID.count) : -1, Persons2::PlayerGhostAC ? int(Persons2::PlayerGhostAC->uniqueID.count) : -1, int(ai.manoeuvre), int(ai.unfriendly == Persons2::PlayerGhostAC), int(classtype->visible), int(DEF), int(JU87), (void*)ai.unfriendly, (void*)Persons2::PlayerGhostAC, (void*)Persons2::PlayerSeenAC); }
#endif
		ai.simpleacm = TRUE;
	}
}

void ACMAirStruc::SelectNextEngageManoeuvre()
{
  	ai.ManStep = PHASE0;
	SetManoeuvreTime(0);

	SetACMType();
	if((ai.unfriendly == NULL) || (ai.unfriendly->Status.deaded))
	{								
		ai.ManStep = PHASE0;
		if(		((fly.pModel->Type == AT_SPITFIRE) || (fly.pModel->Type == AT_HURRICANE))
			&&	(ai.morale > MORALE_MEDIUM) && (!Math_Lib.rnd(10))	)
			ai.manoeuvre = MANOEUVRE_ROLL360;
		else
		{
			ai.manoeuvre = MANOEUVRE_DISENGAGED;
			ai.simpleacm = TRUE;
		}

		SetUnfriendly(NULL);
		return;
	}

	FP gohomefract = 0.5;
	if((ai.unfriendly) && (AirStrucPtr(ai.unfriendly)->ai.manoeuvre == MANOEUVRE_SCREWYOUGUYSIMGOINGHOME))
		gohomefract = 0.25;
	if((!formpos) && (GroupShouldGoHome(gohomefract)))
	{
		if(follower)
   			_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_ALLGOHOME, MSG_STATUSREPORT, *this, NULL, Follower()));
		else if(fly.nextflight)
   			_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_ALLGOHOME, MSG_STATUSREPORT, *this, NULL, fly.nextflight));

		for(AirStrucPtr nf = this; nf; nf = nf->fly.nextflight)
			for(AirStrucPtr f = nf; f; f = f->Follower())
			{
				f->waypoint = f->waypoint->FindWP(WPNAME_EscDisperse);
				if((f->movecode != AUTO_COMBAT) || (!f->ai.unfriendly))
				{
					f->SetUnfriendly(NULL);
					f->movecode = AUTO_FOLLOWWP;
					f->information = IF_OUT_POS;
					f->manoeuvretime = 0;
					f->ai.manoeuvre = MANOEUVRE_SCREWYOUGUYSIMGOINGHOME;
				}
			}
	}
	else
	{
		bool goinghome = false;
		for(AirStrucPtr ld = FindFormpos0(); (ld) && (!goinghome); ld = ld->fly.nextflight)
			for(AirStrucPtr fl = ld; (fl) && (!goinghome); fl = fl->Follower())
				if(fl->ai.manoeuvre == MANOEUVRE_SCREWYOUGUYSIMGOINGHOME)
					goinghome = true;

		if(goinghome)
		{
			ai.manoeuvre = MANOEUVRE_SCREWYOUGUYSIMGOINGHOME;
			return;
		}
	}

	if(TimeToChangeToDisengage())
	{
		if (AcIsGroupLeader())
		{
			if(follower)
	   			_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_REGROUP, MSG_STATUSREPORT, *this, NULL, Follower()));
			else if(fly.nextflight)
	   			_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_REGROUP, MSG_STATUSREPORT, *this, NULL, fly.nextflight));
		}
		advantage = FALSE;
		disadvantage = FALSE;
		SelectNextDisengageManoeuvre ();
		return;
	}
	ChooseRadioMessage();


	extern int bdg_nerve(AirStrucPtr); if((bdg_nerve(this) < 30) && (AirStrucPtr(ai.unfriendly)->classtype->aerobaticfactor != AEROBATIC_LOW))
	{
		switch(Math_Lib.rnd(5))
		{
			case 0:	ai.manoeuvre = MANOEUVRE_STRAIGHTANDLEVEL;	return;
			case 1:	ai.manoeuvre = MANOEUVRE_MOVEAWAY;			return;
			case 2:	ai.manoeuvre = MANOEUVRE_GAINHEIGHT;		return;
			case 3:	ai.manoeuvre = MANOEUVRE_GAINSPEED;			return;
			case 4:	ai.manoeuvre = MANOEUVRE_LAZYTURN;			return;
		}
	}


	enum CombatStatus {CS_THREATENING, CS_HUNTER, CS_NEUTRAL, CS_HUNTED, CS_THREATENED};
	CombatStatus combatstatus = CS_NEUTRAL;

	AirStrucPtr unf = AirStrucPtr(ai.unfriendly);
	FP dist2 = Distance3DSquared(&unf->World);
	if(dist2 < FP(COMBATRANGE) * FP(COMBATRANGE))
	{
		FP MYdotprod  = FP(unf->World.X - World.X) * FP(vel_x) + FP(unf->World.Y - World.Y) * FP(vel_y) + FP(unf->World.Z - World.Z) * FP(vel_z);
		FP UNFdotprod = FP(World.X - unf->World.X) * FP(unf->vel_x) + FP(World.Y - unf->World.Y) * FP(unf->vel_y) + FP(World.Z - unf->World.Z) * FP(unf->vel_z);

		if(MYdotprod > UNFdotprod)
			combatstatus = CS_HUNTER;
		else
			combatstatus = CS_HUNTED;
		
		if(dist2 < FP(WEAPONSRANGE) * FP(WEAPONSRANGE))
		{
			Range = Distance3D(&unf->World);
			MYdotprod  /= FP(Range) * FP(vel_);
			UNFdotprod /= FP(Range) * FP(unf->vel_);

			if(combatstatus == CS_HUNTER)
			{
				if(MYdotprod * MYdotprod + UNFdotprod * UNFdotprod > 1.0)
					combatstatus = CS_THREATENING;
			}
			else
			{
				if(MYdotprod * MYdotprod + UNFdotprod * UNFdotprod > 1.0)
					{ extern bool bdg_threat_allows(AirStrucPtr, AirStrucPtr); if (bdg_threat_allows(this, unf)) combatstatus = CS_THREATENED; }
			}
		}
	}
	else
	{
		if((classtype->visible == JU87) || (classtype->visible == DEF))
		{
			SetUnfriendly(NULL);
			ai.manoeuvre = MANOEUVRE_DISENGAGED;
			ai.simpleacm = TRUE;
			ai.ManStep = 0;
			SetManoeuvreTime(0);
		}
		else
		{
			movecode = AUTO_PRECOMBAT;
			SetManoeuvreTime(0);
			information = IF_OUT_POS;
		}
		return;
	}

	if((unf->vel_ <= 100000) && (combatstatus <= CS_HUNTED))
	{
		ai.manoeuvre = MANOEUVRE_STRAFFE;
		ai.ManStep = 0;
		return;
	}

#if defined(BOB_LINUX)
	{
		extern int bdg_bfm_pick(AirStrucPtr, AirStrucPtr, bool);
		const int sm = bdg_bfm_pick(this, unf, false);
		if (sm >= 0) { ai.manoeuvre = MANOEUVRE(sm); return; }
	}
#endif
	bool choosegood = false;
	bool choosebad  = false;

	int rnd = Math_Lib.rnd(65536);
	int goodval = 65536 - ai.combatskill * ai.combatskill;
	int badval  = (256 - ai.combatskill) * (256 - ai.combatskill);

	if(rnd > goodval)
		choosegood = true;
	else if(rnd < badval)
		choosebad = true;
#if defined(BOB_LINUX)
	{
		extern float bdg_tom_knowledge(AirStrucPtr), bdg_tom_crisp(AirStrucPtr);
		static int s_noTom = -1; if (s_noTom < 0) s_noTom = getenv("BOB_NO_TOM") ? 1 : 0;
		const float know = s_noTom ? 0.0f : bdg_tom_knowledge(this);
		if (know > 0.05f)
		{
			const bool wasbad = choosebad, wasgood = choosegood;
			const bool tired = (bdg_tom_crisp(this) < 0.7f) && (combatstatus <= CS_HUNTER);
			const int r2 = Math_Lib.rnd(65536);
			if (choosebad && (r2 < int(know * 0.6f * 65536.0f)))	choosebad = false;
			else if (!choosegood && (tired || (r2 < int(know * 0.25f * 65536.0f))))	{ choosegood = true; choosebad = false; }
			if (getenv("BOB_TRACE_TOM") && ((wasbad != choosebad) || (wasgood != choosegood)))
				fprintf(stderr, "[tom] id=%d decide status=%d know=%.2f crisp=%.2f %s -> %s\n", int(uniqueID.count), int(combatstatus), double(know),
				        double(bdg_tom_crisp(this)), wasbad ? "bad" : wasgood ? "good" : "plain", choosebad ? "bad" : choosegood ? (tired ? "good (bandit tiring)" : "good") : "plain");
		}
	}
	if (getenv("BOB_TRACE_SEL")) fprintf(stderr, "[sel] t=%.1f id=%d type=%d shape=%d skill=%d status=%d good=%d bad=%d unfaero=%d\n", double(mobileitem::timeofday) * 0.01, int(uniqueID.count),
	                                 fly.pModel ? int(fly.pModel->Type) : -1, int(classtype->visible), int(ai.combatskill), int(combatstatus), int(choosegood), int(choosebad), int(unf->classtype->aerobaticfactor));
#endif

	if(unf->classtype->aerobaticfactor == AEROBATIC_LOW) 
	{
		switch(combatstatus)
		{
			case CS_THREATENING:
			{
				if((unf != Persons2::PlayerSeenAC) && (Range < 25000) && (!Math_Lib.rnd(5)))
				{
					AircraftAnimData* adptr = (AircraftAnimData*)Anim;
					if((adptr->LEFTWINGIN > 128) || (adptr->RIGHTWINGIN > 128) || (adptr->ENGINELEFT > 128))
					{
						ai.manoeuvre = MANOEUVRE_COLLIDE;
						return;
					}
				}

				if(choosebad)
					ai.manoeuvre = MANOEUVRE_SLASHINGATTACK;
				else
					ai.manoeuvre = MANOEUVRE_TURNINGFIGHT;
				return;
			}
			case CS_HUNTER:
			{
				if(choosebad)
					ai.manoeuvre = MANOEUVRE_TURNTOHDGANDPITCH;
				else
					ai.manoeuvre = MANOEUVRE_TURNINGFIGHT;
				return;
			}
			case CS_HUNTED:
			{
				if(choosegood)
					ai.manoeuvre = MANOEUVRE_TURNTOHDGANDPITCH;
				else if(choosebad)
					ai.manoeuvre = MANOEUVRE_GAINHEIGHT;
				else
					ai.manoeuvre = MANOEUVRE_IMMELMANNTURN;
				return;
			}
			case CS_THREATENED:
			{
				if(choosegood)
					ai.manoeuvre = MANOEUVRE_ZOOM;
				else
					ai.manoeuvre = MANOEUVRE_GAINHEIGHT;
				return;
			}
		}
		return;
	}

	if((fly.pModel->Type == AT_SPITFIRE) || (fly.pModel->Type == AT_HURRICANE))
	{
		switch(combatstatus)
		{
			case CS_THREATENING:
			{
				ai.manoeuvre = MANOEUVRE_TURNINGFIGHT;
				return;
			}
			case CS_HUNTER:
			{
				if(choosebad)
					ai.manoeuvre = MANOEUVRE_TURNTOHDGANDPITCH;
				else
					ai.manoeuvre = MANOEUVRE_TURNINGFIGHT;
				return;
			}
			case CS_HUNTED:
			{
				if(choosegood)
					ai.manoeuvre = MANOEUVRE_TURNINGFIGHT;
				else if(choosebad)
					ai.manoeuvre = MANOEUVRE_TURNTOHDGANDPITCH;
				else
					ai.manoeuvre = MANOEUVRE_IMMELMANNTURN;
				return;
			}
			case CS_THREATENED:
			{
				if(choosegood)
					switch(Math_Lib.rnd(5))
					{
						case 0:	ai.manoeuvre = MANOEUVRE_DIVINGSPIN;	return;
						case 1:	ai.manoeuvre = MANOEUVRE_HIGBARRELROLL;	return;
						case 2:	ai.manoeuvre = MANOEUVRE_SPLITS;		return;
						case 3:
						case 4:	ai.manoeuvre = MANOEUVRE_CLIMBTURN;		return;
					}
				else if(choosebad)
					switch(Math_Lib.rnd(4))
					{
						case 0:	ai.manoeuvre = MANOEUVRE_SCISSORS;		return;
						case 1:	ai.manoeuvre = MANOEUVRE_REVERSETURN;	return;
						case 2:	ai.manoeuvre = MANOEUVRE_JINK;			return;
						case 3:	ai.manoeuvre = MANOEUVRE_BREAKTURN;		return;
					}
				else
					switch(Math_Lib.rnd(5))
					{
						case 0:	ai.manoeuvre = MANOEUVRE_BREAKLOW;			return;
						case 1:	ai.manoeuvre = MANOEUVRE_BREAKHIGH;			return;
						case 2:	ai.manoeuvre = MANOEUVRE_BREAK90;			return;
						case 3:	ai.manoeuvre = MANOEUVRE_PANICTURN;			return;
						case 4:	ai.manoeuvre = MANOEUVRE_UNBALANCEDFLIGHT;	return;
					}
				return;
			}
		}
		return;
	}

	if((fly.pModel->Type == AT_BF109) || (fly.pModel->Type == AT_BF110))
	{
#if defined(BOB_LINUX)
		static int s_noEnergy = -1;
		if (s_noEnergy < 0) s_noEnergy = getenv("BOB_NO_AI_ENERGY") ? 1 : 0;
		extern float bdg_tom_turn(AirStrucPtr);
		if (	!s_noEnergy && !choosebad && ((ai.combatskill >= SKILL_REGULAR) || (bdg_tom_turn(this) > 1.15f)) && (combatstatus != CS_THREATENED)
			&&	((unf->classtype->visible == SPIT) || (unf->classtype->visible == HURR))	)
		{
			FP v = FP(vel_) / 10000.0, vu = FP(unf->vel_) / 10000.0;
			FP dE = FP(World.Y - unf->World.Y) / 100.0 + (v * v - vu * vu) / 19.62;
			const FP margin = FP(FT_1000) / 100.0;
			if ((ai.combatskill >= SKILL_ACE) && (Distance3D(&unf->World) >= 200000))
			{
				SLong dh = World.Y - unf->World.Y;
				if ((combatstatus == CS_THREATENING) || ((dh >= 2 * FT_1000) && (dE >= margin)))
																		ai.manoeuvre = MANOEUVRE_DIVEANDZOOM;
				else if ((combatstatus == CS_HUNTED) && (dE < -margin))	ai.manoeuvre = MANOEUVRE_STEEPDIVE;
				else													ai.manoeuvre = MANOEUVRE_GAINHEIGHT;
				if (getenv("BOB_TRACE_ENERGY"))
					fprintf(stderr, "[energy] ace id=%d status=%d dE=%.0f m dh=%.0f m v=%.0f vu=%.0f sunhdg=%d -> man=%d\n", int(uniqueID.count),
					        int(combatstatus), double(dE), double(dh) / 100.0, double(v), double(vu),
					        mobileitem::currworld ? int(UWord(mobileitem::currworld->sunhdg)) * 360 / 65536 : -1, int(ai.manoeuvre));
				return;
			}
			if ((combatstatus == CS_THREATENING) || (dE >= margin))	ai.manoeuvre = MANOEUVRE_DIVEANDZOOM;
			else if ((combatstatus == CS_HUNTED) && (dE < -margin))			ai.manoeuvre = MANOEUVRE_STEEPDIVE;
			else if (World.Y - unf->World.Y >= FT_1000)			ai.manoeuvre = MANOEUVRE_GAINSPEED;
			else if (vel_ > 2 * classtype->minvel)					ai.manoeuvre = MANOEUVRE_ZOOM;
			else													ai.manoeuvre = MANOEUVRE_GAINSPEED;
			if (getenv("BOB_TRACE_ENERGY"))
				fprintf(stderr, "[energy] id=%d status=%d dE=%.0f m dh=%.0f m v=%.0f vu=%.0f -> man=%d\n", int(uniqueID.count),
				        int(combatstatus), double(dE), double(World.Y - unf->World.Y) / 100.0, double(v), double(vu), int(ai.manoeuvre));
			return;
		}
#endif
		switch(combatstatus)
		{
			case CS_THREATENING:
			{
				ai.manoeuvre = MANOEUVRE_TURNINGFIGHT;
				return;
			}
			case CS_HUNTER:
			{
				if(choosegood)
				{
					if(Distance3DSquared(&unf->World) < FP(INSIDEWEAPONSRANGE) * FP(INSIDEWEAPONSRANGE))
						ai.manoeuvre = MANOEUVRE_TURNINGFIGHT;
					else if(	(SWord(unf->roll) < ANGLES_15Deg)  && (-SWord(unf->roll) < ANGLES_15Deg)
							&&	(SWord(unf->pitch) < ANGLES_15Deg) && (-SWord(unf->pitch) < ANGLES_15Deg)	)
						ai.manoeuvre = MANOEUVRE_UPANDUNDER;
					else
						if(World.Y < ai.unfriendly->World.Y)
							ai.manoeuvre = MANOEUVRE_INTERCEPTHIGH;
						else
							ai.manoeuvre = MANOEUVRE_INTERCEPTLOW;
				}
				else if(choosebad)
					ai.manoeuvre = MANOEUVRE_TURNTOHDGANDPITCH;
				else
					if(World.Y < ai.unfriendly->World.Y)
						ai.manoeuvre = MANOEUVRE_INTERCEPTHIGH;
					else
						ai.manoeuvre = MANOEUVRE_INTERCEPTLOW;
				return;
			}
			case CS_HUNTED:
			{
				if(choosegood)
				{
					if(Math_Lib.rnd(2))
						ai.manoeuvre = MANOEUVRE_IMMELMANNTURN;
					else
						ai.manoeuvre = MANOEUVRE_INTERCEPTHIGH;
				}
				else if(choosebad)
				{
					if(Math_Lib.rnd(2))
						ai.manoeuvre = MANOEUVRE_TURNINGFIGHT;
					else
						ai.manoeuvre = MANOEUVRE_STALLTURN;
				}
				else
					if(World.Y < ai.unfriendly->World.Y)
						ai.manoeuvre = MANOEUVRE_INTERCEPTHIGH;
					else
						ai.manoeuvre = MANOEUVRE_INTERCEPTLOW;
				return;
			}
			case CS_THREATENED:
			{
				if(choosegood)
					switch(Math_Lib.rnd(3))
					{
						case 0:	
						case 1:	if(unf->World.Y > World.Y)		ai.manoeuvre = MANOEUVRE_ZOOM;
								else							ai.manoeuvre = MANOEUVRE_STEEPDIVE;
								return;
						case 2:	ai.manoeuvre = MANOEUVRE_HIGBARRELROLL;	return;
					}
				else if(choosebad)
					switch(Math_Lib.rnd(5))
					{
						case 0:	ai.manoeuvre = MANOEUVRE_SCISSORS;		return;
						case 1:	ai.manoeuvre = MANOEUVRE_REVERSETURN;	return;
						case 2:	ai.manoeuvre = MANOEUVRE_JINK;			return;
						case 3:	ai.manoeuvre = MANOEUVRE_BREAKTURN;		return;
						case 4:	ai.manoeuvre = MANOEUVRE_STALLTURN;		return;
					}
				else
					switch(Math_Lib.rnd(5))
					{
						case 0:	ai.manoeuvre = MANOEUVRE_BREAKLOW;			return;
						case 1:	ai.manoeuvre = MANOEUVRE_BREAKHIGH;			return;
						case 2:	ai.manoeuvre = MANOEUVRE_BREAK90;			return;
						case 3:	ai.manoeuvre = MANOEUVRE_PANICTURN;			return;
						case 4:	ai.manoeuvre = MANOEUVRE_UNBALANCEDFLIGHT;	return;
					}
				return;
			}
		}
		return;
	}

	{
		switch(combatstatus)
		{
			case CS_THREATENING:
			{
				ai.manoeuvre = MANOEUVRE_TURNINGFIGHT;
				return;
			}
			case CS_HUNTER:
			{
				if(choosegood)
				{
					if(Math_Lib.rnd(2))
						ai.manoeuvre = MANOEUVRE_DIVEFORHOME;
					else
						ai.manoeuvre = MANOEUVRE_MAKEFORFRIENDLY;
				}
				else if(choosebad)
				{
					if(Math_Lib.rnd(2))
						ai.manoeuvre = MANOEUVRE_MOVEAWAY;
					else
						ai.manoeuvre = MANOEUVRE_EXTENSION;
				}
				else
				{
					if(Math_Lib.rnd(2))
						ai.manoeuvre = MANOEUVRE_CLIMBFORHOME;
					else
						ai.manoeuvre = MANOEUVRE_GOHOME;
				}
				return;
			}
			case CS_HUNTED:
			{  
				if(choosegood)
					switch(Math_Lib.rnd(3))
					{
						case 0:	ai.manoeuvre = MANOEUVRE_DIVEFORHOME;	return;
						case 1:	ai.manoeuvre = MANOEUVRE_CLIMBFORHOME;	return;
						case 2:	ai.manoeuvre = MANOEUVRE_GOHOME;		return;
					}
				else if(choosebad)
					switch(Math_Lib.rnd(2))
					{
						case 0:	ai.manoeuvre = MANOEUVRE_MAKEFORFRIENDLY;	return;
						case 1:	ai.manoeuvre = MANOEUVRE_LUFBERRY;			return;
					}
				else
					switch(Math_Lib.rnd(3))
					{
						case 0:	ai.manoeuvre = MANOEUVRE_MOVEAWAY;			return;
						case 1:	ai.manoeuvre = MANOEUVRE_STRAIGHTDIVE;		return;
						case 2:	ai.manoeuvre = MANOEUVRE_EXTENSION;			return;
					}
				return;
			}
			case CS_THREATENED:
			{
				if(choosegood)
					switch(Math_Lib.rnd(2))
					{
						case 0:	ai.manoeuvre = MANOEUVRE_DIVEFORHOME;	return;
						case 1:	ai.manoeuvre = MANOEUVRE_STEEPDIVE;		return;
					}
				else if(choosebad)
					switch(Math_Lib.rnd(3))
					{
						case 0:	ai.manoeuvre = MANOEUVRE_LAZYTURN;		return;
						case 1:	ai.manoeuvre = MANOEUVRE_STRAIGHTDIVE;	return;
						case 2:	ai.manoeuvre = MANOEUVRE_BAILOUT;		return;
					}
				else
					switch(Math_Lib.rnd(3))
					{
						case 0:	ai.manoeuvre = MANOEUVRE_MILDSCISSORS;	return;
						case 1:	ai.manoeuvre = MANOEUVRE_STALLTURN;		return;
						case 2:	ai.manoeuvre = MANOEUVRE_REVERSETURN;	return;
					}
				return;
			}
		}
		return;
	}
}

void	ACMAirStruc::MoraleMod()

{
	return;

}

Bool	ACMAirStruc::LooseDeuceSituation()
{
	AirStrucPtr	unfriendly = *ai. unfriendly;

	if (	(leader)
		&&	(ai.elementtactics == LOOSEDEUCE)
		&&	(unfriendly == ((AirStrucPtr)leader)->ai.unfriendly)
		)
	{
		return (TRUE);
	}else
		return(FALSE);
}
void	ACMAirStruc::TakeLooseDeuceOption()
{
	if	(		(SubjectFacingTarget(ANGLES_45Deg))
			&&	(Range < DANGERRANGE)
		)
	{
  	 	ai.manoeuvre = 	MANOEUVRE_LEADPURSUIT;
	}else if(		((ai.combatskill < SKILL_REGULAR)	&& (vel_ < CornerSpeed()))
				||	((ai.combatskill > SKILL_REGULAR)	&& (vel_ < SustainedTurnSpeed()))
			)
	{
	  	 	ai.manoeuvre = 	MANOEUVRE_GAINHEIGHT;
	}
	else	
		ai.manoeuvre=ManoeuvreBasedOnSkill(SKILL_REGULAR,MANOEUVRE_IMMELMANN,MANOEUVRE_GAINHEIGHT);
}

Bool	ACMAirStruc::TimeToChangeToDisengage ()
{
	WeapAnimData*	weapon;
	SLong			xpos, ypos, zpos;
	UWord			index;
	AirStrucPtr	unfriendly = *ai. unfriendly;
	ULong			mvel;
	UWord			mdelay,mburst;

	SWord combatfactor = CombatFactor() * 50;
#if defined(BOB_LINUX)
	{
		static int tr = -1; if (tr < 0) tr = getenv("BOB_TRACE_GFR") ? 1 : 0;
		if (tr && this == Manual_Pilot.ControlledAC2)
		{	static double last = -1e9; const double t = double(mobileitem::timeofday) * 0.01;
			if (t - last >= 2.0 || t < last)
			{	last = t; int ammo = 0;
				for (index = 0; index < 6; index++) { weapon = SHAPE.GetWeaponLauncher(this,index,xpos,ypos,zpos,mvel,mdelay,mburst,LT_BULLET); if (weapon) ammo += weapon->LoadedStores; }
				fprintf(stderr, "[seatdis] t=%.1f ammo=%d damaged=%d range=%ld morale=%d aggr=%d man=%d\n", t, ammo, int(AircraftDamaged()), long(Range), int(ai.morale), int(ai.aggressionlevel), int(ai.manoeuvre)); } } }
	{
		static int pur = -1; if (pur < 0) pur = getenv("BOB_AI_SEAT_PURSUE") && getenv("BOB_AI_PILOT") && !getenv("BOB_AI_SEAT_QUITS") ? 1 : 0;
		static int lwp = -1; if (lwp < 0) lwp = getenv("BOB_CAMPFLY_CHAIN") && getenv("BOB_AI_PILOT") && !getenv("BOB_AI_SEAT_QUITS") && !getenv("BOB_CAMPFLY_LWPASSIVE") ? 1 : 0;
		if ((pur || (lwp && nationality == NAT_LUF)) && this == Manual_Pilot.ControlledAC2)
		{	int ammo = 0;
			for (index = 0; index < 6; index++) { weapon = SHAPE.GetWeaponLauncher(this,index,xpos,ypos,zpos,mvel,mdelay,mburst,LT_BULLET); if (weapon) ammo += weapon->LoadedStores; }
			return ammo > 0 ? FALSE : TRUE; } }
#endif

	FP gohomefract = 0.5;
	if((ai.unfriendly) && (AirStrucPtr(ai.unfriendly)->ai.manoeuvre == MANOEUVRE_SCREWYOUGUYSIMGOINGHOME))
		gohomefract = 0.25;
	if((!formpos) && (GroupShouldGoHome(gohomefract)))
		{ if (getenv("BOB_TRACE_GFR") && this == Manual_Pilot.ControlledAC2) fprintf(stderr,"[seatdis] return TRUE reason=%d\n",2); return(TRUE); }

	if(Range > VISIBLERANGE)
		{ if (getenv("BOB_TRACE_GFR") && this == Manual_Pilot.ControlledAC2) fprintf(stderr,"[seatdis] return TRUE reason=%d\n",3); return(TRUE); }

	if(unfriendly->vel_ > vel_)
		if(Range > BREAKOFFRANGE * (1.0 + 2.0 * FP(ai.morale) / FP(MORALE_TOPMORALE)))
		{
			FP chasing = (  FP(unfriendly->World.X - World.X) * FP(vel_x)
						  + FP(unfriendly->World.Y - World.Y) * FP(vel_y)
						  + FP(unfriendly->World.Z - World.Z) * FP(vel_z)	) / Range;
			FP runaway = (  FP(unfriendly->World.X - World.X) * FP(unfriendly->vel_x)
						  + FP(unfriendly->World.Y - World.Y) * FP(unfriendly->vel_y)
						  + FP(unfriendly->World.Z - World.Z) * FP(unfriendly->vel_z)	) / Range;

			if((chasing > 0.75) && (runaway > 0.75))
				{ if (getenv("BOB_TRACE_GFR") && this == Manual_Pilot.ControlledAC2) fprintf(stderr,"[seatdis] return TRUE reason=%d\n",5); return(TRUE); }
		}

	if((formpos) && (Distance3DSquared(&FindFormpos0()->World) > FP(HALFVISIBLERANGE) * FP(HALFVISIBLERANGE)))
		{ if (getenv("BOB_TRACE_GFR") && this == Manual_Pilot.ControlledAC2) fprintf(stderr,"[seatdis] return TRUE reason=%d\n",6); return(TRUE); }
	
	SLong		oldrange;
	ANGLES		oldHI, oldPI;
	oldrange = Range;
	oldHI = HdgIntercept;
	oldPI = PitchIntercept;
	Bool bingofuel = FuelShort(10 * 60 * 100);
	Range			= oldrange;
	HdgIntercept	= oldHI;
	PitchIntercept	= oldPI;

	if (bingofuel)
		{ if (getenv("BOB_TRACE_GFR") && this == Manual_Pilot.ControlledAC2) fprintf(stderr,"[seatdis] return TRUE reason=%d\n",7); return(TRUE); }

	if (AircraftDamaged())
		{ if (getenv("BOB_TRACE_GFR") && this == Manual_Pilot.ControlledAC2) fprintf(stderr,"[seatdis] return TRUE reason=%d\n",8); return(TRUE); }

	bool gotammo = false;
	for (index = 0; index < 6; index++)
	{
		weapon = SHAPE.GetWeaponLauncher(this,index,xpos,ypos,zpos,mvel,mdelay,mburst,LT_BULLET);
		if((weapon)	&& (weapon->LoadedStores > 0))
			gotammo = true;
	}
 	if(!gotammo)
		{ if (getenv("BOB_TRACE_GFR") && this == Manual_Pilot.ControlledAC2) fprintf(stderr,"[seatdis] return TRUE reason=%d\n",9); return(TRUE); }

	if(fly.leadflight)
		if(fly.leadflight->ai.manoeuvre == MANOEUVRE_TOPCOVER)
			{ if (getenv("BOB_TRACE_GFR") && this == Manual_Pilot.ControlledAC2) fprintf(stderr,"[seatdis] return TRUE reason=%d\n",10); return(TRUE); }

	if( (ai.morale < MORALE_MEDIUM) && (Range > (2 * WEAPONSRANGE)) && (TargetOnSubjectTail(ANGLES_30Deg)) )
		{ if (getenv("BOB_TRACE_GFR") && this == Manual_Pilot.ControlledAC2) fprintf(stderr,"[seatdis] return TRUE reason=%d\n",11); return(TRUE); }

	switch (ai.aggressionlevel)
	{
		case	AL_TRAINING:
		case	AL_DEFENSIVE:
			{ if (getenv("BOB_TRACE_GFR") && this == Manual_Pilot.ControlledAC2) fprintf(stderr,"[seatdis] return TRUE reason=%d\n",12); return(TRUE); }
		case	AL_ATTACKBOMBERSONLY:
			if (unfriendly->classtype->aerobaticfactor == AEROBATIC_HIGHEST)
		 		return(DisengageAppropriate());
		case	AL_SPLITFORCE:
		case	AL_ATTACKWEAKNESSES:
		{
			if (unfriendly->classtype->aerobaticfactor < AEROBATIC_HIGHEST)
			{
		 		return (FALSE);
			}else if (WeHaveNumbersAdvantage ())
		 	{
		 		return (FALSE);
		 	}else
		 		return(DisengageAppropriate());
		}
		case	AL_ATTACKANYTHING:
				return (FALSE);

 	}
	return (FALSE);

}
 
Bool ACMAirStruc::ShouldDisengage()
{

	return(FALSE);
} 

Bool	ACMAirStruc::WeHaveNumbersAdvantage ()
{
	SWord	unfriendlycount = 0;
	SWord	friendlycount = 1;

	if (ai.unfriendly !=NULL)
	{
		unfriendlycount = Art_Int.CountFormationSize (*ai.unfriendly);
		friendlycount = Art_Int.CountFormationSize (this);
		if (unfriendlycount > friendlycount)
		{
			return (FALSE);
		}else
		{
			return (TRUE);
		}
	}else
	{
			return (TRUE);

	}
}
Bool	ACMAirStruc::DisengageAppropriate ()
{
	if(		(		(SubjectOnTargetTail(ANGLES_60Deg))
				&&	(TargetOnSubjectTail(ANGLES_60Deg))
				&&	(Range > (ENGAGERANGE))
			)
		||	 (Range > COMBATRANGE)
	)
		return (TRUE);
	else
		return (FALSE);
}


void	ACMAirStruc::FrightenBogie()
{
	if (		(ai. unfriendly)
			&&	(ai. unfriendly->Status.size==AIRSTRUCSIZE)
		)	
	{
    		AirStrucPtr	unfriendly = *ai. unfriendly;
		InterceptandRange (&ai.unfriendly->World);
		RndVal	rndpc = (RndVal)Math_Lib.rnd(RndValMAX);	

		if (		(rndpc < RND25PC)
				&&	(SubjectOnTargetTail(ANGLES_45Deg))
				&&	(SubjectFacingTarget(ANGLES_45Deg))
		   )
		{
			if (unfriendly->ai.morale <= MORALE_MEDIUM)
			{
				if	(		(Range > WEAPONSRANGE)
						&&	(Range < ENGAGERANGE)
					)
				{
		  			unfriendly->ai.ManStep = PHASE0;
					unfriendly->ai.manoeuvre = MANOEUVRE_MILDSCISSORS;
				}
			}else if (unfriendly->ai.morale <= MORALE_VERYGOOD)
			{
				if	(		(Range > WEAPONSRANGE)
						&&	(Range < DANGERRANGE)
					)
				{
		  			unfriendly->ai.ManStep = PHASE0;
					unfriendly->ai.manoeuvre = MANOEUVRE_SCISSORS;
				}
			}
		}
	}
}

bool	AirStruc::OutNumbered(AirStruc* trg)
{

	if((trg->nationality == Persons2::PlayerGhostAC->nationality) && (!trg->PlayerInGroup()))
	{
		AirStruc* caller = FindGroupLeaderInFormation();
		int count = 0;
		while (caller->fly.nextflight)
		{
			AirStruc* agg = caller;
			while (agg)
			{
				if (agg->ai.unfriendly == trg)
					count++;
				agg = (AirStruc*)agg->follower;
			}
			caller = caller->fly.nextflight;		
		}
		if (count > 2)
		{
			AirStrucPtr callee = FindBuddy();
			if((callee) && (trg->nationality == NAT_RAF))
			{
				_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_OUTNUMBERED, MSG_INITIALCOMBAT, trg, NULL, callee));
			
				AirStrucPtr backup = AirStrucPtr(trg->ai.unfriendly)->ai.attacker;
				if((backup) && (backup != trg))
					_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_OUTNUMBEREDREPLY, MSG_INITIALCOMBAT, backup, NULL, trg));
			}
			return true;
		}else
			return false;
	}else
		return false;
}

void	AirStruc::FirstTimeInCombatMsg()
{
	if((formpos != 0) || (!ai.unfriendly))
		return;

	AirStrucPtr callee = Follower();
	if(!callee)
		callee = fly.nextflight;
	if(!callee)
		return;

	AirStrucPtr unf = AirStrucPtr(ai.unfriendly);
	if((unf->ai.unfriendly) && (unf->ai.unfriendly->Status.size == AIRSTRUCSIZE))
	{
		if(AirStrucPtr(unf->ai.unfriendly)->FindFormpos0() == this)
		{
			if(Math_Lib.rnd(2))
			{
				if((unf->World.Y > World.Y) && (unf->vel_y < -500000))
					_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_BANDITSCOMING, MSG_INITIALCOMBAT, *this, unf, callee));
				else
					if(FP(vel_x) * FP(World.X - unf->World.X) + FP(vel_z) * FP(World.Z - unf->World.Z))
						_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_COMINGINBEHIND, MSG_INITIALCOMBAT, *this, unf, callee));
					else
						_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_COMINGINAHEAD, MSG_INITIALCOMBAT, *this, unf, callee));
			}
			else
			{
				ScriptTables sc;
				switch(Math_Lib.rnd(3))
				{
					case 0:		sc = SCRIPT_INITALCOMBATWING_MIGS;		break;
					case 1:		sc = SCRIPT_COMINGINABEAM;				break; 
					case 2:		sc = SCRIPT_INITALCOMBATLDR;			break;
				}			
				_Radio.TriggerMsg(MESSAGE_STRUC(sc, MSG_INITIALCOMBAT, *this, unf, callee));
			}
		}
		else
		{
			if((World.Y > unf->World.Y + FT_500) && (!Math_Lib.rnd(3)))
				_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_JOINFIGHT, MSG_INITIALCOMBAT, *this, unf, callee));
			else if((nationality == NAT_RAF) && (!Math_Lib.rnd(3)))
				_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_HELPONWAY, MSG_INITIALCOMBAT, VOICE_DENTIST, *this, AirStrucPtr(unf->ai.unfriendly)));
		}
	}
	else
		if(follower)
		{
			ScriptTables sc = SCRIPT_NULL;
			if(ai.elementtactics == WELDEDWING)
			{
				switch(Math_Lib.rnd(3))
				{
					case 0:		sc = SCRIPT_COVERME_RAND;	break;
					case 1:		sc = SCRIPT_COVERME;		break;
					case 2:		sc = SCRIPT_STAYCLOSE;		break;
				}
			}
			else 
				if(!Math_Lib.rnd(5))
					sc = SCRIPT_CALLEE_KEEPINSIGHT;
				else if(!Math_Lib.rnd(4))
					sc = SCRIPT_SPREADOUT;

			if (sc != SCRIPT_NULL)
				_Radio.TriggerMsg(MESSAGE_STRUC(sc, MSG_ATTACK, *this, NULL, Follower()));
		}
}

void	AirStruc::AirCombat()
{
#if defined(BOB_LINUX)
	{ extern bool bob_fm_fbench_immune(void*); extern void bob_fm_fbench(ACMAirStruc*);
	  if (bob_fm_fbench_immune((void*)this) && fly.pModel && fly.pAcmModel && !ai.simpleacm) { bob_fm_fbench((ACMAirStruc*)this); Manual_Pilot.ACMManualPilot(this); return; } }
#endif
#if defined(BOB_LINUX)
	{ static int s_tr = -1; if (s_tr < 0) s_tr = getenv("BOB_TRACE_ACMT") ? 1 : 0;
	  if (s_tr) { static unsigned s_id[64]; static long s_t[64]; const int k = uniqueID.count & 63; const long tt = long(mobileitem::timeofday / 100);
	    static int s_sm[64], s_mn[64]; const bool chg = s_id[k] == unsigned(uniqueID.count) && (s_sm[k] != int(ai.simpleacm) || (s_mn[k] != int(ai.manoeuvre) && tt >= 0)); const int pm = s_mn[k]; s_sm[k] = int(ai.simpleacm); s_mn[k] = int(ai.manoeuvre);
	    if (chg) fprintf(stderr, "[acmt] t=%.2f id=%d CHANGE man %d -> %d simple=%d\n", double(mobileitem::timeofday) * 0.01, int(uniqueID.count), pm, int(ai.manoeuvre), int(ai.simpleacm));
	    if (s_id[k] != unsigned(uniqueID.count) || s_t[k] != tt) { s_id[k] = uniqueID.count; s_t[k] = tt;
	      fprintf(stderr, "[acmt] t=%ld id=%d mc=%d man=%d step=%d simple=%d unf=%d att=%d alt=%.0f v=%.0f ghost=%d seen=%d ug=%d us=%d ag=%d as=%d\n", tt, int(uniqueID.count), int(movecode), int(ai.manoeuvre), int(ai.ManStep), int(ai.simpleacm),
	              ai.unfriendly ? int(ai.unfriendly->uniqueID.count) : -1, ai.attacker ? int(ai.attacker->uniqueID.count) : -1, double(World.Y) * 0.01, double(vel_) * 1e-4, Persons2::PlayerGhostAC ? int(Persons2::PlayerGhostAC->uniqueID.count) : -1, Persons2::PlayerSeenAC ? int(Persons2::PlayerSeenAC->uniqueID.count) : -1, int(ai.unfriendly == Persons2::PlayerGhostAC), int(ai.unfriendly == Persons2::PlayerSeenAC), int(ai.attacker == Persons2::PlayerGhostAC), int(ai.attacker == Persons2::PlayerSeenAC)); } } }
#endif

	ACMMODEL& ACM = *fly.pAcmModel;
	MODEL& MOD = *fly.pModel;
	{
		static int tr = -1; if (tr < 0) tr = getenv("BOB_TRACE_ACM") ? 1 : 0;
		if (tr) {
			static UWord lastid[64]; static int lastman[64]; int slot = uniqueID.count & 63;
			AirStrucPtr u = AirStrucPtr(ai.unfriendly);
			if (lastid[slot] != uniqueID.count || lastman[slot] != int(ai.manoeuvre) || !(MOD.FrameCount & 63))
				fprintf(stderr, "[acm] f=%u id=%d type=%d %s man=%d step=%d alt=%d vel=%d hdg=%d pitch=%d skill=%d simple=%d unf=%d ualt=%d uvel=%d range=%d\n",
					unsigned(MOD.FrameCount), int(uniqueID.count), int(fly.pModel->Type),
					(lastid[slot] == uniqueID.count && lastman[slot] == int(ai.manoeuvre)) ? "smp" : "chg",
					int(ai.manoeuvre), int(ai.ManStep), int(World.Y / 100), int(vel_), int(UWord(hdg)) * 360 / 65536, int(SWord(pitch)) * 360 / 65536, int(ai.combatskill), int(ai.simpleacm),
					u ? int(u->uniqueID.count) : -1, u ? int(u->World.Y / 100) : 0, u ? int(u->vel_) : 0, u ? int(Distance3D(&u->World) / 100) : 0);
			lastid[slot] = uniqueID.count; lastman[slot] = int(ai.manoeuvre);
		}
	}

	UWord EveryXcs;	
	if((ai.simpleacm) && (AirStrucPtr(ai.unfriendly) != Persons2::PlayerGhostAC))
		EveryXcs = EVERY256cs;
	else
		EveryXcs = EVERY64cs;
	if(!(MOD.FrameCount & EveryXcs))
	{
		if ( (ACMAS().TooLow())	&& (ai.manoeuvre != MANOEUVRE_LOWALT) && (ai.manoeuvre != MANOEUVRE_STRAFFE))
		{
			ai.ManStep = PHASE0;
			ai.manoeuvre = MANOEUVRE_LOWALT;
		}
		else
		{
			if((ai.unfriendly) && ((MissManCampSky().CloudLayerCover(&World) > 0) || (0 )) )
			{
				FP hunter = vel_x * (ai.unfriendly->World.X - World.X) + vel_y * (ai.unfriendly->World.Y - World.Y) + vel_z * (ai.unfriendly->World.Z - World.Z);
				if(hunter > 0)
				{
					ai.ManStep = PHASE0;
					ai.manoeuvre = MANOEUVRE_FLYTHROUGHCLOUD;
				}
				else
				{
					ai.ManStep = PHASE0;
					if(Math_Lib.rnd(256) < FlyingFactor() )
					{	
						SWord rnd = Math_Lib.rnd(3);
						switch(rnd)
						{
							case 0:		ai.manoeuvre = MANOEUVRE_BREAKHIGH;		break;
							case 1:		ai.manoeuvre = MANOEUVRE_BREAKLOW;		break;
							case 2:		ai.manoeuvre = MANOEUVRE_BREAK90;		break;
						}
					}
					else
						ai.manoeuvre = MANOEUVRE_FLYTHROUGHCLOUD;
				}
			}
		}
	}
	EveryXcs = EVERY512cs;

	if((!formpos) && ((MOD.FrameCount & 0x1fff) == 0))
	{
		FP gohomefract = 0.5;
		if((ai.unfriendly) && (AirStrucPtr(ai.unfriendly)->ai.manoeuvre == MANOEUVRE_SCREWYOUGUYSIMGOINGHOME))
			gohomefract = 0.25;
		if(GroupShouldGoHome(gohomefract))
		{
			if(follower)
   				_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_ALLGOHOME, MSG_STATUSREPORT, *this, NULL, Follower()));
			else if(fly.nextflight)
   				_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_ALLGOHOME, MSG_STATUSREPORT, *this, NULL, fly.nextflight));
			{
				SetUnfriendly(NULL);
				movecode = AUTO_FOLLOWWP;
				information = IF_OUT_POS;
				manoeuvretime = 0;
				ai.manoeuvre = MANOEUVRE_SCREWYOUGUYSIMGOINGHOME;
			}

			for(AirStrucPtr nf = this; nf; nf = nf->fly.nextflight)
				for(AirStrucPtr f = nf; f; f = f->Follower())
				{
					f->waypoint = f->waypoint->FindWP(WPNAME_EscDisperse);
					if((f->movecode != AUTO_COMBAT) || (!f->ai.unfriendly))
					{
						f->SetUnfriendly(NULL);
						f->movecode = AUTO_FOLLOWWP;
						f->information = IF_OUT_POS;
						f->manoeuvretime = 0;
						f->ai.manoeuvre = MANOEUVRE_SCREWYOUGUYSIMGOINGHOME;
					}
				}
		}
	}
	
	{
		if( 	(!ai.simpleacm)
			&&	(MOD.Spinning)
			&&	(ai.manoeuvre != MANOEUVRE_SPINOUT)
 			&&	(ai.manoeuvre != MANOEUVRE_ACCIDENTALSPINOUT)
 			&&	(ai.manoeuvre != MANOEUVRE_STALLTURN)
 			&&	(ai.manoeuvre != MANOEUVRE_SPINRECOVERY)
 			&&	(ai.manoeuvre != MANOEUVRE_LOWALT)	)
		{
			ai.ManStep = PHASE0;
			ai.manoeuvre=MANOEUVRE_SPINRECOVERY;
		}
		else if (ai.unfriendly==NULL)
		{
			if(		(ai.manoeuvre != MANOEUVRE_TOPCOVER)
				&&	(ai.manoeuvre != MANOEUVRE_LOOKROUND)
				&&	(ai.manoeuvre != MANOEUVRE_DIVEFORHOME)
				&&	(ai.manoeuvre != MANOEUVRE_CLIMBFORHOME)
				&&	(ai.manoeuvre != MANOEUVRE_STRAIGHTDIVE)
				&&	(ai.manoeuvre != MANOEUVRE_GOHOME )
				&&	(ai.manoeuvre != MANOEUVRE_SPINRECOVERY )
				&&	(ai.manoeuvre != MANOEUVRE_STRAIGHTANDLEVEL)
				&&	(ai.manoeuvre != MANOEUVRE_WELDEDWINGMAN)
				&&	(ai.manoeuvre != MANOEUVRE_REGROUP)		
				&&	(ai.manoeuvre != MANOEUVRE_DISENGAGED)	
				&&	(ai.manoeuvre != MANOEUVRE_SCREWYOUGUYSIMGOINGHOME)	
				&&	(ai.manoeuvre != MANOEUVRE_COLLISIONAVOIDANCE)		
				&&	(ai.manoeuvre != MANOEUVRE_FORCETOPCOVER)	
				&&	(ai.manoeuvre != MANOEUVRE_LOWALT)	
				&&	(ai.manoeuvre != MANOEUVRE_GAINSPEED)		)
			{
				MOD.Rudder = 0;
		  		ai.ManStep = PHASE0;
				ai.manoeuvre = MANOEUVRE_DISENGAGED;
				ai.simpleacm = TRUE;
			}
		}
		else
			 InterceptandRange (&ai.unfriendly->World);

		if((ai.ManStep == PHASERESET) || (ai.manoeuvre == MANOEUVRE_SELECT))
		{
			Manual_Pilot.InitFlightModelPos(this);
			WorldStuff*	worldptr = mobileitem::currworld;
			
			if(CheckForWeapon(LT_BOMB))
			{
				Trans_Obj.DropAllStores((mobileitem*)this, *worldptr);
				waypoint = waypoint->FindWP(WPNAME_EscDisperse);
			}
			ai.ManStep = PHASE0;
			ACMAS().SetACMType();
		}

		if(ai.manoeuvre == MANOEUVRE_SELECT)
		{
			if(ai.unfriendly)
			{
				AirStrucPtr unf = AirStrucPtr(ai.unfriendly);
				if((unf->fly.numinsag) && (unf->fly.expandedsag))
				{
					SetUnfriendly(unf->fly.expandedsag->FindFreeAcInGroup());
				}
			}
			{ static const int s_tm = getenv("BOB_TRACE_MAN") ? 1 : 0; if (s_tm && ai.unfriendly) { AirStrucPtr u_ = AirStrucPtr(ai.unfriendly);
			  fprintf(stderr, "[man] id=%d unf=%d rc=%u mc=%d dist2=%lld w=%ld,%ld,%ld uw=%ld,%ld,%ld v=%ld,%ld,%ld,%ld uv=%ld,%ld,%ld,%ld cs=%d mo=%d tom=%d\n", int(uniqueID.count), int(u_->uniqueID.count), (unsigned)Math_Lib.GetRndCount(), int(movecode), (long long)Distance3DSquared(&u_->World), (long)World.X,(long)World.Y,(long)World.Z,(long)u_->World.X,(long)u_->World.Y,(long)u_->World.Z,(long)vel_,(long)vel_x,(long)vel_y,(long)vel_z,(long)u_->vel_,(long)u_->vel_x,(long)u_->vel_y,(long)u_->vel_z, int(ai.combatskill), int(ai.morale), int(manoeuvretime)); } }
			ACMAS().SelectNextEngageManoeuvre ();
#if defined(BOB_LINUX)
			{
				extern bool bdg_tom_threatened(AirStrucPtr), bdg_tom_failed(AirStrucPtr, int); extern void bdg_tom_tried(AirStrucPtr, int);
				if ((movecode == AUTO_COMBAT) && ai.unfriendly && bdg_tom_threatened(this))
				{
					const int was = int(ai.manoeuvre);
					if (bdg_tom_failed(this, was))
					{
						ACMAS().SelectNextEngageManoeuvre ();
						if (getenv("BOB_TRACE_TOM")) fprintf(stderr, "[tom] id=%d drops man=%d (keeps failing vs this bandit) -> man=%d\n", int(uniqueID.count), was, int(ai.manoeuvre));
					}
					bdg_tom_tried(this, int(ai.manoeuvre));
				}
			}
			{
				extern int bdg_tact_adapt(AirStrucPtr, int);
				if ((movecode == AUTO_COMBAT) && ai.unfriendly && (ai.manoeuvre != MANOEUVRE_SELECT))
					ai.manoeuvre = MANOEUVRE(bdg_tact_adapt(this, int(ai.manoeuvre)));
			}
#endif
		}
		if((movecode == AUTO_COMBAT) && (ai.manoeuvre == MANOEUVRE_SELECT))
		{
#if defined(BOB_LINUX)
			{ static const int s_gfr = getenv("BOB_TRACE_GFR") ? 1 : 0; if (s_gfr) fprintf(stderr, "[breakoff] t=%.2f id=%d BreakOff after the selection left SELECT (unf=%d)\n", double(mobileitem::timeofday) * 0.01, int(uniqueID.count), ai.unfriendly ? int(ai.unfriendly->uniqueID.count) : -1); }
#endif
			Art_Int.BreakOff(this);
#if defined(BOB_LINUX)
			{ static const int s_gfr = getenv("BOB_TRACE_GFR") ? 1 : 0; if (s_gfr) fprintf(stderr, "[breakoff] id=%d now movecode=%d man=%d unf=%d\n", int(uniqueID.count), int(movecode), int(ai.manoeuvre), ai.unfriendly ? int(ai.unfriendly->uniqueID.count) : -1); }
#endif
			MoveItem(this,*currworld);
		}
		else
		{
#ifndef NDEBUG
if((ai.unfriendly) && (ai.unfriendly->Status.deadtime) && !_DPlay.Implemented)
	INT3;
#endif

			if (	(classtype->visible != SPIT)
				&&	(classtype->visible != HURR)
				&&	(classtype->visible != ME109)
				&&	(classtype->visible != ME110)	)
				ai.simpleacm = TRUE;

			if (ai.simpleacm)
				ACMAS().SimpleACM ();
			else
				ACMAS().ManualACM ();
		}
	}

}

void	ACMAirStruc::SimpleACM ()
{

	SWord oldpitch = pitch;

	switch (ai.manoeuvre)
		{
			case MANOEUVRE_LOOKROUND:
			{						  
 				SimpleLookAround ();		  
				break;				  
			}			
			case MANOEUVRE_WELDEDWINGMAN:
			{
				SimpleWeldedWingMan();
				break;
			}
			case MANOEUVRE_BAILOUT:
			{
				SimpleBailOut();
				break;
			}
			case MANOEUVRE_TOPCOVER:
			{						  
				SimpleTopCover ();		  
				break;				  
			}			
			case MANOEUVRE_FORCETOPCOVER:
			{						  
				SimpleForceTopCover ();		  
				break;				  
			}			
			case MANOEUVRE_LINEABREAST:
			{
 				SimpleLineAbreast();
				break;
			}
			case MANOEUVRE_PINCER:
			{
 				SimplePincer();
				break;
			}
			case MANOEUVRE_MULTIWAVE:
			{
 				SimpleMultiWave();
				break;
			}
			case MANOEUVRE_DIVEANDZOOM:
			{
 				SimpleDiveAndZoom();
				break;
			}
			case MANOEUVRE_LEADPURSUIT:
			{
				SimpleTurningFight();
				break;
			}
			case MANOEUVRE_LAGPURSUIT:
			{
				SimpleTurningFight();
				break;
			}
			case MANOEUVRE_SPLITMANOEUVRE:
			{
				SimpleSplitManoeuvre();
				break;
			}
			case MANOEUVRE_HEADON:
			{
				SimpleHeadOn();
				break;
			}
			case MANOEUVRE_LINEASTERN:
			{
				SimpleLineAstern();
				break;
			}
			case MANOEUVRE_VICATTACK:
			{
				SimpleVicAttack();
				break;
			}
			case MANOEUVRE_BARRELROLLATTACK:							
			{													
				SimpleTurningFight();
				break;											
			}													
			case MANOEUVRE_SCISSORS:							
			{													
				SimpleScissors ();									
				break;											
			}													
			case MANOEUVRE_MILDSCISSORS:						
			{													
				SimpleMildScissors ();								
				break;											
			}													
			case MANOEUVRE_SPLITS:								
			{													
				SimpleSplitS ();										
				break;											
			}													
			case MANOEUVRE_ZOOMANDDROP:							
			{													
				SimpleTurningFight();
				break;											
			}													
			case MANOEUVRE_STRAIGHTANDLEVEL :					
			{													
				SimpleStraightandLevel ( );							
				break;											
			}													
			case MANOEUVRE_SPINOUT :							
			{													
				SimpleTurningFight();
				break;											
			}													
			case MANOEUVRE_DIVEFORHOME :						
			{													
				SimpleDiveforHome ( );								
				break;											
			}													
			case MANOEUVRE_GOHOME :								
			{													
				SimpleGoHome ( );										
				break;											
			}													
			case MANOEUVRE_MAKEFORFRIENDLY :							
			{													
				SimpleRegroup();
				break;											
			}													
			case MANOEUVRE_MOVEAWAY :							
			{													
				SimpleMoveAway ( );									
				break;											
			}													
			case MANOEUVRE_ACCIDENTALSPINOUT :					
			{													
				SimpleTurningFight();
				break;											
			}													
			case MANOEUVRE_VERTICALLOOP :						
			{													
				SimpleTurningFight();
				break;											
			}													
			case MANOEUVRE_IMMELMANNTURN :						
			{													
				SimpleImmelmannTurn();
				break;											
			}													
			case MANOEUVRE_IMMELMANN :						
			{													
				SimpleTurningFight();
				break;											
			}													
			case MANOEUVRE_STAYWITHPREY :						
			{													
				SimpleTurningFight();
				break;											
			}													
			case MANOEUVRE_CLIMBFORHOME :						
			{													
				SimpleClimbforHome ( );								
				break;											
			}													
			case MANOEUVRE_STRAIGHTDIVE:						
			{													
				SimpleStraightDive ( );								
				break;											
			}													
			case MANOEUVRE_STANDONTAIL:							
			{													
				SimpleTurningFight();
				break;											
			}													
			case MANOEUVRE_SHOOTTOFRIGHTEN:						
			{													
				SimpleTurningFight();
				break;											
			}													
			case MANOEUVRE_SHOOTTOOEARLY:						
			{													
				SimpleTurningFight();
				break;											
			}													
			case MANOEUVRE_GAINHEIGHT:							
			{													
	 			SimpleGainHeight ( );									
				break;											
			}													
			case MANOEUVRE_LAGROLL:
			{
				SimpleTurningFight();
				break;
			}
			case MANOEUVRE_EXTENSION:
			{
				SimpleMoveAway ( );

				break;
			}
			case MANOEUVRE_DIVINGSPIN:
			{
				SimpleDivingSpin();
				break;
			}
			case MANOEUVRE_REVERSETURN:
			{
				SimpleBreak90();
				break;
			}
			case MANOEUVRE_SELFASBAIT:
			{
				SimpleTurningFight();
				break;
			}
			case MANOEUVRE_JINK:
			{
				SimpleScissors();
				break;
			}
			case MANOEUVRE_BREAKTURN:
			{
				SimpleBreak90();
				break;
			}
			case MANOEUVRE_LAZYTURN:
			{
				SimpleMildScissors();
				break;
			}
			case MANOEUVRE_BREAKLOW:
			{
				SimpleBreakLow();
				break;
			}
			case MANOEUVRE_BREAKHIGH:
			{
				SimpleBreakHigh();
				break;
			}
			case MANOEUVRE_BREAK90:
			{
				SimpleBreak90();
				break;
			}
			case MANOEUVRE_HIGBARRELROLL:
			{
				SimpleHiGBarrelRoll();
				break;
			}
			case MANOEUVRE_PANICTURN:
			{
				SimpleBreak90();
				break;
			}
			case MANOEUVRE_UNBALANCEDFLIGHT:
			{
				SimpleScissors();
				break;
			}
			case MANOEUVRE_LOWALT:
			{
				SimpleLowAlt();
				break;
			}
			case MANOEUVRE_TURNTOHDGANDPITCH:
			{
				SimpleTurnToHdgAndPitch();
				break;
			}
			case MANOEUVRE_TURNINGFIGHT:
			{
				SimpleTurningFight();
				break;
			}
			case MANOEUVRE_ZOOM:
			{
 				SimpleZoom();
				break;
			}
			case MANOEUVRE_INTERCEPTHIGH:
			{
				SimpleInterceptHigh();
				break;
			}
			case MANOEUVRE_INTERCEPTLOW:
			{
				SimpleInterceptLow();
				break;
			}
			case MANOEUVRE_GAINSPEED:						
			{													
				SimpleGainSpeed ( );								
				break;											
			}													
			case MANOEUVRE_HEADONATTACK:
			{													
				SimpleHeadOnAttack();	
				break;
			}
			case MANOEUVRE_LUFBERRY:						
			{													
				SimpleLufberry();	
				break;
			}
			case MANOEUVRE_STEEPDIVE:
			{													
				SimpleSteepDive();
				break;
			}
			case MANOEUVRE_UPANDUNDER:
			{													
				SimpleUpAndUnder();
				break;
			}
			case MANOEUVRE_STALLTURN:
			{													
				SimpleStallTurn();
				break;
			}
			case MANOEUVRE_SLASHINGATTACK:
			{													
				SimpleSlashingAttack();
				break;
			}
			case MANOEUVRE_CLIMBTURN:
			{													
				SimpleClimbTurn();
				break;
			}
			case MANOEUVRE_ROLL360:						
			{													
				SimpleRoll360();
				break;
			}
			case MANOEUVRE_STRAFFE:						
			{													
				SimpleStraffe();
				break;
			}													
			case MANOEUVRE_PEELOFF:
			{													
				SimplePeelOff();
				break;
			}													
			case MANOEUVRE_FLYTHROUGHCLOUD:						
			{													
				SimpleFlyThroughCloud();
				break;
			}													
			case MANOEUVRE_REGROUP:						
			{													
				SimpleRegroup();
				break;
			}													
			case MANOEUVRE_DISENGAGED:						
			{													
				SimpleDisengaged();
				break;
			}													
			case MANOEUVRE_SCREWYOUGUYSIMGOINGHOME:						
			{													
				SimpleImGoingHome();
				break;
			}													
			case MANOEUVRE_SPINRECOVERY:						
			{													
				SimpleTurningFight();
				break;											
			}	
			case MANOEUVRE_COLLISIONAVOIDANCE:						
			{													
				SimpleCollisionAvoidance();
				break;											
			}	
			case MANOEUVRE_COLLIDE:						
			{													
				SimpleCollide();
				break;											
			}	
		}

	hdg += (Angles) CalcHdg ();

#if defined(BOB_LINUX)
	{ static int fmb = -1; if (fmb < 0) fmb = getenv("BOB_FM_BENCH") ? 1 : 0; if (fmb) bob_fm_bench(this); }
#endif
	SWord oldthrust = fly.thrustpercent;
	if((classtype->visible == SPIT) || (classtype->visible == HURR) || (classtype->visible == DEF))
	{
		FP pitchrate = FP(SWord(pitch) - oldpitch);
		FP upright = SWord(roll);
		if((upright > -16384) && (upright < 16384))
			upright = 1;
		else
			upright = -1;
#if defined(BOB_LINUX)
		static int off = -1, trace = -1;
		if (off < 0) { off = getenv("BOB_NO_NEGG_CUTOUT") ? 1 : 0; trace = getenv("BOB_TRACE_NEGG") ? 1 : 0; }
		extern bool bob_negg_step(double&, double&, double, double);
		static std::map<const void*, double> negg;
		if (!off)
		{
			const double dt = Timer_Code.FRAMETIME * 0.01, NEGG_RECOVER = 1.0;
			const double q = upright * pitchrate * (6.2831853 / 65536.0) / dt;
			const double pr = double(SWord(pitch)) * (6.2831853 / 65536.0);
			const double nz = upright * cos(pr) + double(vel_) * 1e-4 * q / 9.80665;
			static std::map<const void*, int> age;
			if (++age[this] < 60) goto negg_done;
			double& rem = negg[this];
			const bool was = rem > 0;
			static std::map<const void*, double> tneg;
			bob_negg_step(tneg[this], rem, nz, dt); (void)NEGG_RECOVER;
			if (rem > 0) fly.thrustpercent = 0;
			if (trace && (rem > 0) != was) fprintf(stderr, "[negg] %p %s nz=%.2f V=%.0f\n", (const void*)this, rem > 0 ? "CUT" : "restored", nz, double(vel_) * 1e-4);
		}
		negg_done:;
#else
		if(upright * pitchrate < 0)
			fly.thrustpercent = 0;
#endif
	}

	SimpleCalcVel (); 
	CalcXYZVel();
	NewPosition ();
	SetFlightParams ();
	fly.thrustpercent = oldthrust;

	if((vel_ < classtype->minvel) && (ai.manoeuvre != MANOEUVRE_SPINRECOVERY) && (ai.manoeuvre != MANOEUVRE_STALLTURN))
	{
		if(ai.manoeuvre != MANOEUVRE_GAINSPEED)
			ai.ManStep = 0;
		ai.manoeuvre = MANOEUVRE_GAINSPEED;
	}

	if(vel_ < 100000)
	{
		if(ai.manoeuvre != MANOEUVRE_STEEPDIVE)
			ai.ManStep = 0;
		ai.manoeuvre = MANOEUVRE_STEEPDIVE;
	}


	if((ai.unfriendly!=NULL) && (ai.manoeuvre != MANOEUVRE_WELDEDWINGMAN))
		AutoShoot(TRUE);

}

void	AirStruc::NewDeadPosition()
{
	SLong	deltax,deltay,deltaz;	
	SLong	timedelta = Timer_Code.FRAMETIME;
										
	deltax =  (vel_x * timedelta) / 10000;
	deltay =  (vel_y * timedelta) / 10000;
	deltaz =  (vel_z * timedelta) / 10000;
			  								
	CalcNewPos (deltax,deltay,deltaz);		
}

SLong ACMAirStruc::SubjectClosure()
{
	SLong sx, sy, sz, svx, svy, svz;
	SLong tx, ty, tz, tvx, tvy, tvz;

	sx = World.X;
	sy = World.Y;
	sz = World.Z;
	svx = vel_x;
	svy = vel_y;
	svz = vel_z;

	tx = ai.unfriendly->World.X;
	ty = ai.unfriendly->World.Y;
	tz = ai.unfriendly->World.Z;
	tvx = AirStrucPtr(ai.unfriendly)->vel_x;
	tvy = AirStrucPtr(ai.unfriendly)->vel_y;
	tvz = AirStrucPtr(ai.unfriendly)->vel_z;
	Range = Distance3D(&World, &ai.unfriendly->World);

	SLong closure = ((tx - sx) * (svx - tvx) + (ty - sy) * (svy - tvy) +  (tz - sz) * (svz - tvz)) / Range;
	return(closure);
}
Bool ACMAirStruc::SubjectClosureGreaterThan(SLong dvel)
{
	SLong	closure;
	

	closure = SubjectClosure();
	if (closure > dvel)
		return(TRUE);
	else
		return(FALSE);
}
Bool	ACMAirStruc::SubjectLeadingTarget()
{
	AirStrucPtr	unfriendly = *ai. unfriendly;
	SWord beta = unfriendly->hdg - HdgIntercept;
	SWord alpha = hdg - HdgIntercept;
	if (beta > 0)
		if (alpha > 0)
			return (TRUE);
		else
			return (FALSE);
	else
		if (alpha < 0)
			return (TRUE);
		else
			return (FALSE);
}
Bool ACMAirStruc::TargetClosureGreaterThan(SLong dvel)
{
	SLong sx, sy, sz, svx, svy, svz;
	SLong tx, ty, tz, tvx, tvy, tvz;

	sx = World.X;
	sy = World.Y;
	sz = World.Z;
	svx = vel_x;
	svy = vel_y;
	svz = vel_z;

	tx = ai.unfriendly->World.X;
	ty = ai.unfriendly->World.Y;
	tz = ai.unfriendly->World.Z;
	tvx = AirStrucPtr(ai.unfriendly)->vel_x;
	tvy = AirStrucPtr(ai.unfriendly)->vel_y;
	tvz = AirStrucPtr(ai.unfriendly)->vel_z;
	
	SLong closure = ((sx - tx) * (tvx - svx) + (sy - ty) * (tvy - svy) +  (sz - tz) * (tvz - svz)) / Range;

	if (closure > dvel)
		return(TRUE);
	else
		return(FALSE);
}

Bool ACMAirStruc::ClosureLessThan(SLong dvel)
{
	SLong	closure;

	closure = SubjectClosure();

	if (closure < dvel)
		return(TRUE);
	else
		return(FALSE);
}

Bool ACMAirStruc::M_LagRoll()
{
			if (SubjectClosureGreaterThan(MPH50))
			{
				ai.manoeuvre = MANOEUVRE_LAGROLL;
				return(TRUE);
			}else
				return(FALSE);
}
Bool 	ACMAirStruc::M_FlightSeparation()
{
	AirStrucPtr	unfriendly = *ai. unfriendly;

	SWord combatfactor = CombatFactor();
	if  (		(PitchIntercept >> ANGLES_180Deg)
			&&	(PitchIntercept << ANGLES_350Deg)
		)
		combatfactor += 10;
	if(vel_ > unfriendly->vel_)
		combatfactor += (vel_ - unfriendly->vel_)/10000;
		ai.manoeuvre = MANOEUVRE_HEADON;
	return(TRUE);
}
bool ACMAirStruc::AboveGround(SLong height)
{
	SLong lowestsafealt = Land_Scape.GroundHuggingAltitude(this);

	if (World.Y > (height + lowestsafealt))
		return(TRUE);
	else
		return(FALSE);

}
void	ACMAirStruc::ManoeuvreBasedOnClosure()
{
	AirStrucPtr	unfriendly = *ai. unfriendly;

		if (SubjectClosureGreaterThan(MPH100))
		{
			if (	(ai.morale 	> 	MORALE_MEDIUM)
				)
			{
				if (SubjectLeadingTarget())
				{
						ai.manoeuvre= MANOEUVRE_TURNINGFIGHT;
				}
				else
				{	
					if ((vel_ - unfriendly->vel_) > MPH50)
						ai.manoeuvre=ManoeuvreBasedOnSkill(SKILL_REGULAR, MANOEUVRE_LAGPURSUIT, MANOEUVRE_TURNINGFIGHT);
					else
						ai.manoeuvre = MANOEUVRE_TURNINGFIGHT;
				}
			}else if (ai.morale 	== 	MORALE_MEDIUM)
				ai.manoeuvre=ManoeuvreBasedOnSkill(SKILL_REGULAR, MANOEUVRE_ZOOM, MANOEUVRE_EXTENSION);
			else
				ai.manoeuvre = MANOEUVRE_EXTENSION;

		}else if(		(ai.combatskill >= SKILL_VETERAN)
					&&  (AboveGround(FT_1000))
					&&	( Range > WEAPONSRANGE)
					&&	(ClosureLessThan(MPH15))
				)
			ai.manoeuvre = MANOEUVRE_INTERCEPTLOW;
		else if (SubjectLeadingTarget())
		{
			if (SubjectClosureGreaterThan(MPH50))
			{
				if (SubjectOnTargetTail(ANGLES_30Deg))
					ai.manoeuvre = MANOEUVRE_TURNINGFIGHT;
				else	
					ai.manoeuvre = MANOEUVRE_INTERCEPTHIGH;
			}
			else if (Range > WEAPONSRANGE)
			{
				ai.manoeuvre = MANOEUVRE_LEADPURSUIT;
			}else
				ai.manoeuvre = MANOEUVRE_TURNINGFIGHT;
		}
		else if (SubjectOnTargetTail(ANGLES_30Deg))
			ai.manoeuvre = MANOEUVRE_TURNINGFIGHT;
		else	
			ai.manoeuvre = MANOEUVRE_INTERCEPTHIGH;
		
}	
Bool 	ACMAirStruc::M_BarrelRoll()
{

	if  (	(!AircraftDamaged())
		&&	(	(fly.cpitch << ANGLES_50Deg)	||	(fly.cpitch >> ANGLES_310Deg))
		&&  (AboveGround(FT_500))
		)
	{
		ai.manoeuvre = MANOEUVRE_BARRELROLLATTACK;
		return (TRUE);
	}else
		return(FALSE);

}
Bool 	ACMAirStruc::M_ZoomAndDrop()
{
	if  (	(fly.cpitch < ANGLES_10Deg)
		&&	(	(roll << ANGLES_20Deg)
			|| 	(roll >> ANGLES_340Deg)
			)
		&&	(ai.morale 	> 	MORALE_GOOD)
		&& 	(ai.combatskill < SKILL_REGULAR)

		)
	{
		ai.manoeuvre = MANOEUVRE_ZOOMANDDROP;
		return (TRUE);
	}else
		return(FALSE);

}
Bool 	ACMAirStruc::M_SpinOut()
{
	RndVal	rndnum = Math_Lib.rnd();
	if(		((AircraftDamaged()) && (AboveGround(FT_20000)) && (rndnum > RND75PC))
		||	((ai.combatskill < SKILL_REGULAR) && (AboveGround(FT_10000)) && (rndnum > RND50PC)) )
	{
		ai.manoeuvre = MANOEUVRE_SPINOUT;
		return (TRUE);
	}
	else
		return(FALSE);
}

Bool 	ACMAirStruc::M_SelfAsBait()
{
	return(FALSE);

}

Bool	ACMAirStruc::TargetHasCorrectLead(ANGLES lead, ANGLES maxlead)
{
	ANGLES delta = lead + maxlead;
	ANGLES anglerange = maxlead + maxlead;
	if ((delta) << (anglerange))
	{
	 	return (TRUE);
	}else
	{
		return (FALSE);
	}
}
ANGLES ACMAirStruc::ActualLead(AirStrucPtr  subjt, AirStrucPtr trgt)
{
	COORDS3D	target;
	COORDS3D	subject;
	SLong		t,actualrange, oldrange;
	ANGLES		HItoTarget, oldHI, oldPI;


	oldrange = Range;
	oldHI = HdgIntercept;
	oldPI = PitchIntercept;

	subject.X = subjt->World.X;
	subject.Y = subjt->World.Y;
	subject.Z = subjt->World.Z;

	target.X = trgt->World.X;
	target.Y = trgt->World.Y;
	target.Z = trgt->World.Z;
	InterceptandRange (&subject, &target);
	HItoTarget = HdgIntercept;

	SLong	vx,vy,vz;

	CalcLead(subjt,trgt, vx,vy,vz, FALSE);
	target.X = trgt->World.X + vx;
	target.Y = trgt->World.Y + vy;
	target.Z = trgt->World.Z + vz;

	InterceptandRange (&subject, &target);
	ANGLES Lead;
	Lead = HdgIntercept - subjt->hdg;
	if (HdgIntercept >> HItoTarget)
		Lead = -Lead;

	Range			= oldrange;
	HdgIntercept	= oldHI;
	PitchIntercept	= oldPI;


	return (Lead);

}
MANOEUVRE	ACMAirStruc::ManoeuvreBasedOnSkill(SkillType combatskill, MANOEUVRE goodman, MANOEUVRE badman)
{
	int acskill  = int(ai.combatskill);
	int cutoff   = int(combatskill);
	int maxskill = int(SKILL_MAX);

	ULong reqval;
	if(acskill < cutoff)
		reqval = (32768 * acskill * acskill) / (cutoff * cutoff);
	else
		reqval = 65535 - (32768 * (maxskill - acskill) * (maxskill - acskill)) / ((maxskill - cutoff) * (maxskill - cutoff));

	if(Math_Lib.rnd(65536) < reqval)
		return(goodman);
	else
		return(badman);
}

Bool	ACMAirStruc::SubjectHasEnergyAdvantage()
{
	AirStrucPtr	unfriendly = *ai. unfriendly;

	if (		(DeltaAltitude() > FT_2000)
			||	((vel_ - unfriendly->vel_) > MPH100)
		)
		return (TRUE);
	else
		return(FALSE);


}
Bool 	ACMAirStruc::M_GunDefence(ANGLES lead)
{
	MODEL& MOD = *fly.pModel;
	
	if (!TargetHasCorrectLead(lead, ANGLES_3Deg))
	{
		return(FALSE);
	}else
	{

		if (	(ai.combatskill < SKILL_REGULAR)
			&&	(ai.morale > MORALE_GOOD)
			)
		{
			if (Range < WEAPONSRANGE)
				ai.manoeuvre = MANOEUVRE_BREAKTURN;
			else
				ai.manoeuvre = MANOEUVRE_LAZYTURN;
		}else
		{
			SWord combatfactor = CombatFactor();
			int rnd = Math_Lib.rnd((int)ai.morale);
			RndVal	rndnum = Math_Lib.rnd();
			if ( rnd <= (int)MORALE_POOR)
				 ai.manoeuvre=ManoeuvreBasedOnSkill(SKILL_REGULAR,MANOEUVRE_SCISSORS,MANOEUVRE_MILDSCISSORS);
			else if	(		(rndnum < RND25PC)
						&&	(MOD.Inst.I_MachNo > 0.6)
					)
				ai.manoeuvre= MANOEUVRE_ZOOM;
			else if (!M_SplitS())
			{
				if (	(TargetFacingSubject(ANGLES_5Deg))
					&&	(TargetOnSubjectTail(ANGLES_5Deg))
					&&	(TargetClosureGreaterThan(MPH50))
					)
				{
						ai.manoeuvre = MANOEUVRE_HIGBARRELROLL;

				}else if(		(roll << ANGLES_20Deg)
							|| 	(roll >> ANGLES_340Deg)
						)
				{
					RndVal	rndnum = Math_Lib.rnd();
					if	(rndnum < RND25PC)
						ai.manoeuvre = MANOEUVRE_JINK;
					else if	(rndnum < RND50PC)
						ai.manoeuvre = MANOEUVRE_UNBALANCEDFLIGHT;
					else
						ai.manoeuvre = MANOEUVRE_BREAKTURN;
				}else
				{
					if	(rndnum < RND25PC)
						ai.manoeuvre = MANOEUVRE_JINK;
					else if	(rndnum < RND50PC)
					{
						if (!AboveGround(FT_1000))
							ai.manoeuvre = MANOEUVRE_JINK;
						else
							ai.manoeuvre = MANOEUVRE_BREAK90;
					}
					else
					{
						if (!AboveGround(FT_3000))
							ai.manoeuvre = MANOEUVRE_JINK;
						else
							ai.manoeuvre = MANOEUVRE_BREAK90;
					}

				}
			}
		}
		return(TRUE);
	}
}

Bool 	ACMAirStruc::M_UnSighted()
{
	if  (	(roll <<  ANGLES_45Deg)
		||	(roll >>  ANGLES_315Deg)
		||	(	(PitchIntercept >> ANGLES_30Deg)
			&&	(PitchIntercept << ANGLES_330Deg)
			)
		)
	{
		return (FALSE);
	}else
	{
		SWord	brg = HdgIntercept - hdg;
		if	(	(		((roll >>  ANGLES_45Deg)	&&	(brg < 0))
					||	((roll >>  ANGLES_45Deg)	&&	(brg < 0))
				)
			&&
				(	(ai.morale < MORALE_MEDIUM)
				||	(ai.combatskill < SKILL_REGULAR)
				)
			)
			{
				ai.manoeuvre = MANOEUVRE_BREAKTURN;
				return (TRUE);

			}else
			{
				return (FALSE);
			}
	}			

}
Bool 	ACMAirStruc::M_DiveForHome()
{

	if	(	(		(AircraftDamaged())
			&&	(ai.combatskill < SKILL_REGULAR)
			)
		||	(
					(ai.combatskill < SKILL_REGULAR)
				&&	(ai.combatskill > SKILL_POOR)
				&&	(ai.morale 	< 	MORALE_MEDIUM)
			)

		)
		{
			ai.manoeuvre = MANOEUVRE_DIVEFORHOME;
			return (TRUE);
		}else
			return(FALSE);
}
Bool 	ACMAirStruc::M_SplitS()
{
	RndVal	rndnum = Math_Lib.rnd();
	if	(	(	(roll >> ANGLES_10Deg)
			|| 	(roll << (ANGLES_350Deg))
			)
			&&  (AboveGround(FT_10000))
			&&	(!AircraftDamaged())
		)
		{
			if	(rndnum < RND25PC)
				ai.manoeuvre = MANOEUVRE_BREAK90;
			else if	(rndnum < RND50PC)
			{
					ai.manoeuvre = MANOEUVRE_BREAKLOW;
			}
			else
				ai.manoeuvre = MANOEUVRE_SPLITS;
			return (TRUE);
		}else if	(	(	(roll >> ANGLES_10Deg)
			|| 	(roll << (ANGLES_350Deg))
			)
			&&  (AboveGround(FT_5000))
		)
		{
			if	(rndnum < RND25PC)
				ai.manoeuvre = MANOEUVRE_BREAK90;
			else if	(rndnum < RND50PC)
				ai.manoeuvre = MANOEUVRE_BREAKLOW;
			else
				ai.manoeuvre = MANOEUVRE_BREAKHIGH;
			return (TRUE);
		}else
			return(FALSE);

}

Bool 	ACMAirStruc::M_Scissors(ANGLES lead)
{
	if  (	(	(lead << ANGLES_90Deg)
				||
				(lead >> ANGLES_358Deg)
			)
			&&	(	(roll >> ANGLES_30Deg)
				&& 	(roll << ANGLES_330Deg)
				)
		)
	{
		if	(	(	(ai.combatskill >= SKILL_VETERAN))
				&&	(lead << ANGLES_90Deg)
				)
		{
			ai.manoeuvre = MANOEUVRE_REVERSETURN;
			return (TRUE);
		}else
		{
			RndVal	rndnum = Math_Lib.rnd();
			if	(rndnum < RND50PC)
			{
			 	if (ai.combatskill >= SKILL_REGULAR)
					ai.manoeuvre = MANOEUVRE_SCISSORS;
				else
					ai.manoeuvre = MANOEUVRE_MILDSCISSORS;
				return (TRUE);
			}else
				return(FALSE);	
		}
	}else
		return(FALSE);	
}

Bool	ACMAirStruc::M_ShootTooEarly()
{

	if	(		SubjectFacingTarget(ANGLES_10Deg)
			&&	(SubjectOnTargetTail(ANGLES_20Deg))
			&&	(ai.combatskill < SKILL_REGULAR)
		)
		{
			ai.manoeuvre = MANOEUVRE_SHOOTTOOEARLY;
	 		return (TRUE);
 	}else
 		return(FALSE);
}
void	ACMAirStruc::DefenceManoeuvre()
{
#if defined(BOB_LINUX)
	if (getenv("BOB_TRACE_ACM")) {
		static long _dm = 0;
		if ((_dm++ % 100) == 0) { fprintf(stderr,"[acm] DefenceManoeuvre calls=%ld\n", _dm); fflush(stderr); }
	}
#endif
	if(Math_Lib.rnd(255) < ai.combatskill)
#if defined(BOB_LINUX)
		for(SWord i = 0; i <= (getenv("BOB_KEEP_CLOUD_OVERRUN") ? 3 : 2); i++)
#else
		for(SWord i = 0; i <= 3; i++)
#endif
		{
			PCLOUD cloud = &MissManCampSky().Layer[i];
			if(cloud->Cover >= 128)
			{
				if((World.Y < cloud->AltBase) && (World.Y > cloud->AltBase - METRES100))
				{
					ai.manoeuvre = MANOEUVRE_GAINHEIGHT;
					return;
				}
				else if((World.Y > cloud->AltTop) && (World.Y < cloud->AltTop + METRES100))
				{
					ai.manoeuvre = MANOEUVRE_STRAIGHTDIVE;
					return;
				}
			}
		}

	if(ai.morale > MORALE_GOOD)
	{
		if(TargetClosureGreaterThan(MPH50))
			switch(Math_Lib.rnd(2))
			{
				case 0:		ai.manoeuvre = MANOEUVRE_HIGBARRELROLL;		break;
				case 1:		ai.manoeuvre = MANOEUVRE_ZOOMANDDROP;		break;
			}
		else
			switch(Math_Lib.rnd(15))
			{
				case 0:		ai.manoeuvre = MANOEUVRE_SPLITS;			break;
				case 1:		ai.manoeuvre = MANOEUVRE_SCISSORS;			break;
				case 2:		ai.manoeuvre = MANOEUVRE_STRAIGHTDIVE;		break;
				case 3:		ai.manoeuvre = MANOEUVRE_BREAKLOW;			break;
				case 4:		ai.manoeuvre = MANOEUVRE_BREAKHIGH;			break;
				case 5:		ai.manoeuvre = MANOEUVRE_BREAK90;			break;
				case 6:		ai.manoeuvre = MANOEUVRE_BREAKTURN;			break;
				case 7:		ai.manoeuvre = MANOEUVRE_REVERSETURN;		break;
				case 8:		ai.manoeuvre = MANOEUVRE_JINK;				break;
				case 9:		ai.manoeuvre = MANOEUVRE_DIVINGSPIN;		break;
				case 10:	ai.manoeuvre = MANOEUVRE_UNBALANCEDFLIGHT;	break;
				case 11:
				case 12:
				case 13:
				case 14:
				{
					ai.manoeuvre = MANOEUVRE_SCISSORS;
					switch(fly.pModel->Type)
					{
						case AT_SPITFIRE:
						case AT_HURRICANE:
							ai.manoeuvre = MANOEUVRE_CLIMBTURN;		break;
						case AT_BF109:
						{
							if(Math_Lib.rnd(2))
								ai.manoeuvre = MANOEUVRE_STEEPDIVE;
							else
								ai.manoeuvre = MANOEUVRE_ZOOM;
							break;
						}
						case AT_BF110:
							ai.manoeuvre = MANOEUVRE_STALLTURN;		break;
					}
				}
			}
	}
	else
	{
		if(Math_Lib.rnd(5120) < 128 - ai.morale)
			ai.manoeuvre = MANOEUVRE_BAILOUT;
		else
			switch(Math_Lib.rnd(4))
			{
				case 0:		ai.manoeuvre = MANOEUVRE_PANICTURN;			break;
				case 1:		ai.manoeuvre = MANOEUVRE_MILDSCISSORS;		break;
				case 2:		ai.manoeuvre = MANOEUVRE_MAKEFORFRIENDLY;	break;
				case 3:		ai.manoeuvre = MANOEUVRE_SPINOUT;			break;
			}
	}
}

Bool	ACMAirStruc::M_ShootToFrighten()
{
	if	(		SubjectFacingTarget(ANGLES_10Deg)
			&&	(SubjectOnTargetTail(ANGLES_20Deg))
			&&	(ClosureLessThan(MPH00))
			&&	(ai.combatskill > SKILL_VETERAN)
		)
	{
		ai.manoeuvre = MANOEUVRE_SHOOTTOFRIGHTEN;
		return (TRUE);
 	}else
 		return(FALSE);

}
SLong		ACMAirStruc::DeltaAltitude()
{
	return (World.Y - ai.unfriendly->World.Y);
}
void	ACMAirStruc::AggressivePassManoeuvre()
{
		ai.manoeuvre = MANOEUVRE_TURNINGFIGHT;
}

void	ACMAirStruc::DefensivePassManoeuvre()
{
	RndVal	rndnum = Math_Lib.rnd();
	 if (rndnum < RND25PC)
		ai.manoeuvre=MANOEUVRE_TURNINGFIGHT;
	 else if (rndnum < RND50PC)
		ai.manoeuvre = MANOEUVRE_EXTENSION;
	else
		ai.manoeuvre = MANOEUVRE_ZOOM;


}
void	ACMAirStruc::SelectNoseToNoseManoeuvre()
{
	if (Range > ENGAGERANGE)
	{
		if (DeltaAltitude() > FT_2000)
			ai.manoeuvre = MANOEUVRE_INTERCEPTHIGH;
		else if (DeltaAltitude() < FT_2000)
			ai.manoeuvre = MANOEUVRE_GAINHEIGHT;
		else
			M_FlightSeparation();
	}else
	{
		if  (DeltaAltitude() > FT_2000)
			ai.manoeuvre = MANOEUVRE_DIVEANDZOOM;
		else 
			M_FlightSeparation();
	}

	if(!Math_Lib.rnd(10))
	{
		if(AirStrucPtr buddy = FindBuddy())
			_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_HEADON, MSG_INITIALCOMBAT, *this, AirStrucPtr(ai.unfriendly), buddy));
	}

}

void	ACMAirStruc::SelectNoseToTailManoeuvre()
{ 
	if (Range > DANGERRANGE)
	{
		ai.manoeuvre = MANOEUVRE_TURNINGFIGHT;
	}
	else
	{
		if (follower)
		{
			if	(Math_Lib.rnd(RndValMAX) < RND50PC)
				_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_COVERME, MSG_STATUSREPORT, *this, NULL, Follower()));
			else
				_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_STAYCLOSE, MSG_STATUSREPORT , *this, NULL,Follower()));
		}	

		AirStruc* unf		= (AirStruc*)ai.unfriendly;
		AirStruc* unfbuddy	= this;
		if((classtype->visible != ME110) && (classtype->visible != JU87) && (classtype->visible != DEF))
			unfbuddy = unf->FindBuddy();
		
		if  (unfbuddy)
		{
		   BreakCallandReaction(unfbuddy, unf, this);
		}
		if (Range > WEAPONSRANGE)
		{
			if (ai.combatskill > SKILL_REGULAR)
			{
				if (!M_ShootToFrighten())
					ManoeuvreBasedOnClosure();
			}
			else
			{
				if (!M_ShootTooEarly())
					ManoeuvreBasedOnClosure();
			}
		}
		else
		{
			if(		(AirStrucPtr(ai.unfriendly)->classtype->aerobaticfactor == AEROBATIC_LOW) 
				&&	(ai.combatskill < SKILL_REGULAR)
				&&	(Math_Lib.rnd(2))
			)
				ai.manoeuvre = MANOEUVRE_SLASHINGATTACK;
			else
				ManoeuvreBasedOnClosure();
		}
	}
}

void ACMAirStruc::SelectNoseToBeamManoeuvre()
{
	if (Range > ENGAGERANGE)
		ai.manoeuvre = MANOEUVRE_TURNINGFIGHT;
	else if (Range > DANGERRANGE)
		ManoeuvreBasedOnClosure();
	else
	{
		if (Range > WEAPONSRANGE)
		{
			if (ai.combatskill > SKILL_REGULAR)
			{
				if (!M_ShootToFrighten())
					ManoeuvreBasedOnClosure();
			}else
			{
				if (!M_ShootTooEarly())
					ManoeuvreBasedOnClosure();
			}
		}
		else
			ManoeuvreBasedOnClosure();
	}
}
void	ACMAirStruc::SelectBeamToNoseManoeuvre()
{
	if(AirStrucPtr(ai.unfriendly)->classtype->aerobaticfactor == AEROBATIC_LOW)
	{
		ai.manoeuvre = MANOEUVRE_TURNINGFIGHT;
		return;
	}

	if (Range > COMBATRANGE)
	{
		SelectNextDisengageManoeuvre ();
	}else if (Range > ENGAGERANGE)
	{
		if	(ai.morale 	> 	MORALE_MEDIUM)
		{
			if (SubjectHasEnergyAdvantage())
			{
					ai.manoeuvre=ManoeuvreBasedOnSkill(SKILL_REGULAR,MANOEUVRE_TURNINGFIGHT,MANOEUVRE_ZOOM);
			}else
				ai.manoeuvre = MANOEUVRE_TURNINGFIGHT;
		}
	}else if (Range > DANGERRANGE)
	{
		if (!M_UnSighted())
			ai.manoeuvre = MANOEUVRE_TURNINGFIGHT;
	}else 
	{
		ANGLES trgtlead = ActualLead(*ai.unfriendly, *this);
		if (!M_GunDefence(trgtlead))
			if	(!M_Scissors(trgtlead))
				DefenceManoeuvre();
	}

}
void	ACMAirStruc::SelectBeamToTailManoeuvre()
{
	if	(ai.morale 	> 	MORALE_GOOD)
		ai.manoeuvre = MANOEUVRE_TURNINGFIGHT;
	else if (Range > COMBATRANGE)
	{
		if	(ai.morale 	< 	MORALE_MEDIUM)
			SelectNextDisengageManoeuvre ();
		else
		{
			if (SubjectHasEnergyAdvantage())
			{
					ai.manoeuvre=ManoeuvreBasedOnSkill(SKILL_REGULAR,MANOEUVRE_TURNINGFIGHT,MANOEUVRE_ZOOM);
			}else
				ai.manoeuvre = MANOEUVRE_TURNINGFIGHT;
		}
	}else if (Range > ENGAGERANGE)
	{
		if	(ai.morale 	> 	MORALE_MEDIUM)
		{
			if (SubjectHasEnergyAdvantage())
			{
					ai.manoeuvre=ManoeuvreBasedOnSkill(SKILL_REGULAR,MANOEUVRE_TURNINGFIGHT,MANOEUVRE_ZOOM);
			}else
				ai.manoeuvre = MANOEUVRE_TURNINGFIGHT;
		}else
			ai.manoeuvre = MANOEUVRE_TURNINGFIGHT;
	}else
	{
		if (ai.morale >= MORALE_MEDIUM)
			ai.manoeuvre=MANOEUVRE_TURNINGFIGHT;
		else
			ai.manoeuvre = MANOEUVRE_EXTENSION;

	}

}
void	ACMAirStruc::SelectBeamToBeamManoeuvre()
{
	if	(ai.morale 	> 	MORALE_GOOD)
		ai.manoeuvre = MANOEUVRE_TURNINGFIGHT;
	else if (Range > COMBATRANGE)
	{
		if	(ai.morale 	< 	MORALE_MEDIUM)
			SelectNextDisengageManoeuvre ();
		else
		{
			if (SubjectHasEnergyAdvantage())
			{
					ai.manoeuvre=ManoeuvreBasedOnSkill(SKILL_REGULAR,MANOEUVRE_TURNINGFIGHT,MANOEUVRE_ZOOM);
			}else
				ai.manoeuvre = MANOEUVRE_TURNINGFIGHT;
		}
	}else if (Range > 2 * BREAKTURNRADIUS)
	{
		if	(ai.morale 	> 	MORALE_MEDIUM)
		{
			if (SubjectHasEnergyAdvantage())
			{
				MANOEUVRE tempman;
				{
					if (DeltaAltitude() > FT_2000)
						tempman = MANOEUVRE_BREAKTURN;
					else
						tempman = MANOEUVRE_ZOOM; 
					ai.manoeuvre=ManoeuvreBasedOnSkill(SKILL_REGULAR,MANOEUVRE_TURNINGFIGHT,MANOEUVRE_ZOOM);
				}
			}else
				ai.manoeuvre = MANOEUVRE_TURNINGFIGHT;
		}else
			SelectNextDisengageManoeuvre ();

	}else
	{
		if (NoseToTail(ANGLES_45Deg))
		{
			if (ai.morale >= MORALE_VERYGOOD)
				AggressivePassManoeuvre();
			else
				DefensivePassManoeuvre();
		}else
		{
			ai.manoeuvre=MANOEUVRE_TURNINGFIGHT;
		}
	}

}

void	ACMAirStruc::SelectTailToTailManoeuvre()
{

	if (Range > COMBATRANGE)
	{
		if	(ai.morale 	< 	MORALE_MEDIUM)
			SelectNextDisengageManoeuvre ();
		else
		{
			SLong d_alt = World.Y - ai.unfriendly->World.Y;
			if (d_alt > FT_3000)
				ai.manoeuvre=ManoeuvreBasedOnSkill(SKILL_REGULAR,MANOEUVRE_INTERCEPTHIGH,MANOEUVRE_SPLITS);
			else if (d_alt < -FT_3000)
				ai.manoeuvre=ManoeuvreBasedOnSkill(SKILL_REGULAR,MANOEUVRE_GAINHEIGHT,MANOEUVRE_IMMELMANN);
			else if (SubjectHasEnergyAdvantage())
			{
					ai.manoeuvre=ManoeuvreBasedOnSkill(SKILL_REGULAR,MANOEUVRE_TURNINGFIGHT,MANOEUVRE_BREAKTURN);
			}else
				ai.manoeuvre = MANOEUVRE_TURNINGFIGHT;
		}
	}else 
	{
		if	(ai.morale 	> 	MORALE_MEDIUM)
		{
				ai.manoeuvre=ManoeuvreBasedOnSkill(SKILL_REGULAR,MANOEUVRE_TURNINGFIGHT,MANOEUVRE_BREAKTURN);
		}else
			ai.manoeuvre = MANOEUVRE_STRAIGHTANDLEVEL;
	}


}
void	ACMAirStruc::SelectTailToBeamManoeuvre()
{
	if	(ai.morale 	> 	MORALE_GOOD)
		ai.manoeuvre = MANOEUVRE_TURNINGFIGHT;
	else if (Range > COMBATRANGE)
	{
		if	(ai.morale 	< 	MORALE_MEDIUM)
			SelectNextDisengageManoeuvre ();
		else
		{
			if (SubjectHasEnergyAdvantage())
			{
						ai.manoeuvre=ManoeuvreBasedOnSkill(SKILL_REGULAR,MANOEUVRE_TURNINGFIGHT,MANOEUVRE_ZOOM);
			}else
				 ai.manoeuvre=ManoeuvreBasedOnSkill(SKILL_REGULAR,MANOEUVRE_TURNINGFIGHT,MANOEUVRE_ZOOM);
		}
	}else if (Range > ENGAGERANGE)
	{
		if	(ai.morale 	> 	MORALE_MEDIUM)
		{
			if (SubjectHasEnergyAdvantage())

			{
					ai.manoeuvre=ManoeuvreBasedOnSkill(SKILL_REGULAR,MANOEUVRE_TURNINGFIGHT,MANOEUVRE_ZOOM);
			}else
				ai.manoeuvre = MANOEUVRE_TURNINGFIGHT;
		} else
			 ai.manoeuvre=ManoeuvreBasedOnSkill(SKILL_REGULAR,MANOEUVRE_TURNINGFIGHT,MANOEUVRE_ZOOM);
	}else
	{
		if (ai.combatskill < SKILL_REGULAR)
		{
			ai.manoeuvre = MANOEUVRE_REVERSETURN;
		}else
		{
			if (SubjectHasEnergyAdvantage())
				 ai.manoeuvre=ManoeuvreBasedOnSkill(SKILL_REGULAR,MANOEUVRE_ZOOM,MANOEUVRE_TURNINGFIGHT);
			else
				 ai.manoeuvre=ManoeuvreBasedOnSkill(SKILL_REGULAR,MANOEUVRE_TURNINGFIGHT,MANOEUVRE_ZOOM);
		}
	}
}

void	ACMAirStruc::SelectTailToNoseManoeuvre()
{
	if(AirStrucPtr(ai.unfriendly)->classtype->aerobaticfactor == AEROBATIC_LOW)
	{
		ai.manoeuvre = MANOEUVRE_TURNINGFIGHT;
		return;
	}

	if (!M_SelfAsBait())
	{
		if (!M_DiveForHome())
		{
			if (Range > (METRES600 + COMBATRANGE))
			{
				ai.manoeuvre= MANOEUVRE_TURNINGFIGHT;
			}else if (Range > ENGAGERANGE)
			{
				if (vel_ > MINIMUMCOMBATSPEED)
					ai.manoeuvre = MANOEUVRE_TURNINGFIGHT;
				else			
					ai.manoeuvre=ManoeuvreBasedOnSkill(SKILL_REGULAR, MANOEUVRE_GAINHEIGHT, MANOEUVRE_GAINSPEED);

			}else if (Range > DANGERRANGE)
			{
				if  (!M_UnSighted())
				{
					if (vel_ < MINIMUMCOMBATSPEED)
						ai.manoeuvre=ManoeuvreBasedOnSkill(SKILL_REGULAR, MANOEUVRE_GAINSPEED, MANOEUVRE_TURNINGFIGHT);
					else			
						ai.manoeuvre=ManoeuvreBasedOnSkill(SKILL_REGULAR, MANOEUVRE_TURNINGFIGHT, MANOEUVRE_GAINHEIGHT);
				}

			}else
			{
				ANGLES trgtlead = ActualLead(*ai.unfriendly, *this);
				if (!M_GunDefence(trgtlead))
					if (!M_UnSighted())
						if	(!M_Scissors(trgtlead))
							if (!M_ZoomAndDrop())
								DefenceManoeuvre();
			}
		}	
	}
	
	if((ai.morale < MORALE_MEDIUM) && (!Math_Lib.rnd(10)))
	{
		AirStrucPtr buddy = FindBuddy();
		if(buddy)
			_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_HELP, MSG_PERSONALTHREAT, *this, NULL, buddy));
	}			
}

SLong ACMAirStruc::CornerSpeed()
{
	SLong retval = CORNERSPEED;
	return(retval);
}

SLong ACMAirStruc::SustainedTurnSpeed()
{

		SLong retval = SUSTAINEDTURNSPEED;
		return(retval);
}
void AirStruc::SetDesiredVel()
{
#define IDEALCOMBATRANGE2 30000
	Float rangefactor;
	Float velfactor = 0.05;
	AirStrucPtr	unfriendly = *ai. unfriendly;

	Float v;
	rangefactor = Range - IDEALCOMBATRANGE2;
	if (rangefactor < -METRES100)
		rangefactor = -METRES100;
	rangefactor = rangefactor * velfactor / IDEALCOMBATRANGE2;
	v = unfriendly->vel_ * (1 - rangefactor);
	fly.pModel->SetSpeed(this,v);

	if (Range  < COLLISIONRANGE)
		_Miles.SequenceAudible(MOOD_HERO);
	else if (Range  < DANGERRANGE)
		_Miles.SequenceAudible(MOOD_CONFIDENT);
	else
		_Miles.SequenceAudible(MOOD_HOPEFUL);

}
#if defined(BOB_LINUX)
bool bob_fai_fly(AirStrucPtr me);
#endif
void	ACMAirStruc::ManualACM ()
{
#if defined(BOB_LINUX)
	if (getenv("BOB_TRACE_GROUNDTURN") && fly.pModel && fly.pModel->GearTouched && !AcIsPlayer())
	{	static unsigned seen[64]; static int nseen = 0; bool first = true;
		for (int q = 0; q < nseen; q++) if (seen[q] == uniqueID.count) first = false;
		if (first && nseen < 64) { seen[nseen++] = uniqueID.count;
			fprintf(stderr, "[groundturn] uid=0x%x nat=%d movecode=%d manoeuvre=%d ON THE GROUND in combat ACM\n",
			        (unsigned)uniqueID.count, (int)nationality, (int)movecode, (int)ai.manoeuvre); } }
#endif
#if defined(BOB_LINUX)
	{
		static int after = -2; static time_t t0 = 0; static bool done = false;
		if (after == -2) { const char* e = getenv("BOB_TEST_BAILOUT_AFTER"); after = e ? atoi(e) : -1; }
		if (after >= 0 && !done && !AcIsPlayer())
		{
			if (!t0) t0 = time(0);
			if (time(0) - t0 >= after)
			{
				done = !getenv("BOB_TEST_BAILOUT_ALL");
				if (ai.manoeuvre != MANOEUVRE_BAILOUT)
				{
					ai.manoeuvre = MANOEUVRE_BAILOUT;
					ai.ManStep = PHASE0;
					fprintf(stderr, "[bailout] test: uid=0x%x nat=%d forced into BAILOUT\n", (unsigned)uniqueID.count, (int)nationality);
				}
			}
		}
	}
#endif
	
#if defined(BOB_LINUX)
		extern bool bdg_gdef_frame(AirStrucPtr); bdg_gdef_frame(this);
		extern bool bob_fai_tact_frame(AirStrucPtr, bool);
		if (!bob_fai_tact_frame(this, bob_fai_fly(this)))
#endif
		switch (ai.manoeuvre)
		{
			case MANOEUVRE_LOOKROUND:
			{						  
 				LookAround ();		  
				break;				  
			}			
			case MANOEUVRE_WELDEDWINGMAN:
			{
				WeldedWingMan();
				break;
			}
			case MANOEUVRE_BAILOUT:
			{
 				BailOut();
				break;
			}
			case MANOEUVRE_TOPCOVER:
			{						  
				TopCover ();		  
				break;				  
			}			
			case MANOEUVRE_FORCETOPCOVER:
			{						  
				ForceTopCover ();		  
				break;				  
			}			
			case MANOEUVRE_LINEABREAST:
			{
 				LineAbreast();
				break;
			}
			case MANOEUVRE_PINCER:
			{
 				Pincer();
				break;
			}
			case MANOEUVRE_MULTIWAVE:
			{
 				MultiWave();
				break;
			}
			case MANOEUVRE_DIVEANDZOOM:
			{
 				DiveAndZoom();
				break;
			}
			case MANOEUVRE_LEADPURSUIT:
			{
				TurningFight();
				break;
			}
			case MANOEUVRE_LAGPURSUIT:
			{
 				LagPursuit();
				break;
			}
			case MANOEUVRE_SPLITMANOEUVRE:
			{
 				SplitManoeuvre();
				break;
			}
			case MANOEUVRE_HEADON:
			{
  				HeadOn();
				break;
			}
			case MANOEUVRE_LINEASTERN:
			{
				LineAstern();
				break;
			}
			case MANOEUVRE_VICATTACK:
			{
				VicAttack();
				break;
			}
			case MANOEUVRE_BARRELROLLATTACK:							
			{													
				BarrelRollAttack ();									
				break;											
			}													
			case MANOEUVRE_SCISSORS:							
			{													
 				Scissors ();									
				break;											
			}													
			case MANOEUVRE_MILDSCISSORS:						
			{													
 				MildScissors ();								
				break;											
			}													
			case MANOEUVRE_SPLITS:								
			{													
 				SplitS ();										
				break;											
			}													
			case MANOEUVRE_ZOOMANDDROP:							
			{													
 				ZoomandDrop ();									
				break;											
			}													
			case MANOEUVRE_STRAIGHTANDLEVEL :					
			{													
 				StraightandLevel ( );							
				break;											
			}													
			case MANOEUVRE_SPINOUT :							
			{													
 				SpinOut ( );									
				break;											
			}													
			case MANOEUVRE_DIVEFORHOME :						
			{													
				DiveforHome ( );								
				break;											
			}													
			case MANOEUVRE_GOHOME :								
			{													
 				GoHome ( );										
				break;											
			}													
			case MANOEUVRE_MAKEFORFRIENDLY :							
			{													
				Regroup();
				break;											
			}													
			case MANOEUVRE_MOVEAWAY :							
			{													
 				MoveAway ( );									
				break;											
			}													
			case MANOEUVRE_ACCIDENTALSPINOUT :					
			{
				SpinOut ( );							
				break;											
			}													
			case MANOEUVRE_VERTICALLOOP :						
			{	
				TurningFight();
				break;											
			}													
			case MANOEUVRE_IMMELMANNTURN :						
			{													
				ImmelmannTurn();								
				break;											
			}													
			case MANOEUVRE_IMMELMANN :						
			{													
 				Immelmann ( );								
				break;											
			}													
			case MANOEUVRE_STAYWITHPREY :						
			{													
				TurningFight();
				break;											
			}													
			case MANOEUVRE_CLIMBFORHOME :						
			{													
 				ClimbforHome ( );								
				break;											
			}													
			case MANOEUVRE_STRAIGHTDIVE:						
			{													
				StraightDive ( );								
				break;											
			}													
			case MANOEUVRE_STANDONTAIL:							
			{													
				TurningFight();
				break;											
			}													
			case MANOEUVRE_SHOOTTOFRIGHTEN:						
			{													
 				ShootToFrighten ( );							
				break;											
			}													
			case MANOEUVRE_SHOOTTOOEARLY:						
			{													
 				ShootTooEarly ( );							
				break;											
			}													
			case MANOEUVRE_GAINHEIGHT:							
			{													
				GainHeight ( );									
				break;											
			}													
			case MANOEUVRE_LAGROLL:
			{
				LagRoll();
				break;
			}
			case MANOEUVRE_EXTENSION:
			{
 				ExtensionManoeuvre();
				break;
			}
			case MANOEUVRE_DIVINGSPIN:
			{
 				DivingSpin();
				break;
			}
			case MANOEUVRE_REVERSETURN:
			{
 				ReverseTurn();
				break;
			}
			case MANOEUVRE_SELFASBAIT:
			{
 				SelfAsBait();
				break;
			}
			case MANOEUVRE_JINK:
			{
 				Jink();
				break;
			}
			case MANOEUVRE_BREAKTURN:
			{
				BreakTurn();
				break;
			}
			case MANOEUVRE_LAZYTURN:
			{
				LazyTurn();
				break;
			}
			case MANOEUVRE_BREAKLOW:
			{
 				BreakLow();
				break;
			}
			case MANOEUVRE_BREAKHIGH:
			{
 				BreakHigh();
				break;
			}
			case MANOEUVRE_BREAK90:
			{
 				Break90();
				break;
			}
			case MANOEUVRE_HIGBARRELROLL:
			{
 				HiGBarrelRoll();
				break;
			}
			case MANOEUVRE_PANICTURN:
			{
				PanicTurn();
				break;
			}
			case MANOEUVRE_UNBALANCEDFLIGHT:
			{
 				UnBalancedFlight();
				break;
			}
			case MANOEUVRE_LOWALT:
			{
 				LowAlt();
				break;
			}
			case MANOEUVRE_TURNTOHDGANDPITCH:
			{
				TurningFight();
				break;
			}
			case MANOEUVRE_TURNINGFIGHT:
			{
				TurningFight();
				break;
			}
			case MANOEUVRE_ZOOM:
			{
 				Zoom();
				break;
			}
			case MANOEUVRE_INTERCEPTHIGH:
			{
				InterceptHigh();
				break;
			}
			case MANOEUVRE_INTERCEPTLOW:
			{
				InterceptLow();
				break;
			}
			case MANOEUVRE_GAINSPEED:						
			{													
				if (ai.unfriendly)
					TurningFight();
				else
					GainSpeed();
				break;											
			}													
			case MANOEUVRE_HEADONATTACK:
			{													
				HeadOnAttack();	
				break;
			}
			case MANOEUVRE_LUFBERRY:						
			{													
				Lufberry();	
				break;
			}
			case MANOEUVRE_STEEPDIVE:
			{													
				SteepDive();
				break;
			}
			case MANOEUVRE_UPANDUNDER:
			{													
				UpAndUnder();
				break;
			}
			case MANOEUVRE_STALLTURN:
			{													
				StallTurn();
				break;
			}
			case MANOEUVRE_SLASHINGATTACK:
			{													
				SlashingAttack();
				break;
			}
			case MANOEUVRE_CLIMBTURN:
			{													
				ClimbTurn();
				break;
			}
			case MANOEUVRE_ROLL360:						
			{													
				Roll360();
				break;
			}
			case MANOEUVRE_STRAFFE:						
			{													
				Straffe();
				break;
			}													
			case MANOEUVRE_PEELOFF:						
			{													
				PeelOff();
				break;
			}													
			case MANOEUVRE_FLYTHROUGHCLOUD:						
			{													
				FlyThroughCloud();
				break;
			}													
			case MANOEUVRE_REGROUP:						
			{													
				Regroup();
				break;
			}													
			case MANOEUVRE_DISENGAGED:						
			{													
				ai.simpleacm = TRUE;
				break;
			}													
			case MANOEUVRE_SCREWYOUGUYSIMGOINGHOME:						
			{													
				ai.simpleacm = TRUE;
				break;
			}													
			case MANOEUVRE_SPINRECOVERY:						
			{													
 				SpinRecovery ( );								
				break;											
			}
			case MANOEUVRE_COLLISIONAVOIDANCE:						
			{													
 				CollisionAvoidance();								
				break;											
			}
			case MANOEUVRE_COLLIDE:						
			{													
				ai.simpleacm = TRUE;
				SimpleCollide();
				break;											
			}	
		}

		ai.oldoldoldhdgI = ai.oldoldhdgI;
		ai.oldoldhdgI = ai.oldhdgI;
		ai.oldhdgI = HdgIntercept;

		ai.oldoldoldpitchI = ai.oldoldpitchI;
		ai.oldoldpitchI = ai.oldpitchI;
		ai.oldpitchI = PitchIntercept;

#if defined(BOB_LINUX)
	bob_fm_fbench(this);
#endif
	Manual_Pilot.ACMManualPilot(this);	

		if(ai.unfriendly!=NULL)
			AutoShoot(TRUE);

}

void	AirStruc::BreakCallandReaction(AirStrucPtr buddy,AirStrucPtr currac,AirStrucPtr unf)
{
	if(currac->classtype->aerobaticfactor != AEROBATIC_LOW)
	{
		SWord dhdg = unf->hdg - HdgIntercept;
		if(buddy == currac)
		{
			if(currac->ai.morale > MORALE_MEDIUM)
				_Radio.TriggerMsg(MESSAGE_STRUC(Art_Int.BreakCall(buddy, currac, unf), MSG_TOLDTOBREAK, currac, unf, currac).SetVoice(VOICE_REST));
			else
				_Radio.TriggerMsg(MESSAGE_STRUC(Art_Int.BreakCall(buddy, currac, unf), MSG_TOLDTOBREAK, currac, unf, currac).SetVoice(VOICE_XREST));
		}
		else
			_Radio.TriggerMsg(MESSAGE_STRUC(Art_Int.BreakCall(buddy, currac, unf), MSG_TOLDTOBREAK, buddy, unf, currac));

		BreakCallReaction(currac, unf);
	}
}
			
void	AirStruc::BreakCallReaction(AirStrucPtr currac,AirStrucPtr unf)
{
	if(		(currac->classtype->aerobaticfactor == AEROBATIC_LOW)
		||	(currac->vel_ < currac->classtype->minvel)	)
		return;
		
		MANOEUVRE manoeuvre = MANOEUVRE_SELECT;
		MANOEUVRE goodmanoeuvre = MANOEUVRE_SELECT;
		if 	(currac->ai.combatskill >= SKILL_VETERAN)
			 goodmanoeuvre = MANOEUVRE_SPLITS;

		if 	(currac->ai.combatskill >= SKILL_REGULAR)
		{
			{
				RndVal	rndnum = Math_Lib.rnd();
				if	(rndnum < RND33PC)
					manoeuvre = MANOEUVRE_SCISSORS;
				else if	(rndnum < RND67PC)
					manoeuvre = MANOEUVRE_BREAKTURN;
				else
					manoeuvre = goodmanoeuvre;
			}
		}
		Art_Int.SetEngage(currac,unf,manoeuvre,ANGLES_0Deg,ANGLES_0Deg, FALSE);

}
			
AirStrucPtr AirStruc::FindFreeAcInGroup()
{
	AirStrucPtr backup = NULL;
	for(AirStrucPtr leadac = FindFormpos0(); leadac; leadac = leadac->fly.nextflight)
		for(AirStrucPtr ac = leadac; ac; ac = ac->Follower())
			if(!ac->Status.deadtime)
			{
				if(!ac->ai.attacker)
					return(ac);
				backup = ac;
			}
	return(backup);
}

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

#include	"DOSDEFS.H"
#define F_GRAFIX
#define F_COMMON
#include	"FILES.G"
#include	"WORLDINC.H"
#include	"PLANETYP.H"
#include	"MYANGLES.H"
#include	"ENUMBITS.M"
#include	"MYTIME.H"
#include	"FLYMODEL.H"
#include	"MYMATH.H"
#include	"VERTEX.H"
#include	"MATRIX.H"
#include	"VIEWSEL.H"
#include	"HARDPASM.H"
#include	"3DCOM.H"
#include	"LANDSCAP.H"
#include	"MISSMAN2.H"
#include	"SAVEGAME.H"
#include	"MILES.H"
#include	"WORLD.H"
#include	"TRANSITE.H"
#include	"COLLIDED.H"
#include	"SPEED.H"
#include "PERSONS2.H"
#include	"RANGES.H"
#include	"WINMOVE.H"
#include	"MODVEC.H"
#include	"MODEL.H"
#include	"SHAPES.H"
#include	"REPLAY.H"
#include	"SQDDIARY.H"
#include	"BOXCOL.H"

extern DPlay _DPlay;

ManualPilot	Manual_Pilot;

	ManualPilot::ManualPilot()
{
	View_Point=NULL;
	ControlledAC2=NULL;

}

void	ManualPilot::Associate	(
			AirStruc*	manualas,
			CONTROLMODE		inmanual)
{
	if  (inmanual!=controlmode || ControlledAC2!=manualas)
	{
		controlmode=inmanual?MANUAL:AUTO;
		ControlledAC2=manualas;
		InitManualPilot(ControlledAC2);
	}
}

void	ManualPilot::AutoToggle(CONTROLMODE dead)
{
	if (dead==PILOTDEAD)
		controlmode=PILOTDEAD;
	else
		if (controlmode!=PILOTDEAD)
		{
			ControlledAC2->information=IF_ALLBAD;
			ControlledAC2->slowdownleader=FALSE;
			if (dead==TOGGLE)
			{
				dead=controlmode==AUTO?MANUAL:AUTO;
				Associate(ControlledAC2,dead);
			}
			else AutoToggleAircraft(ControlledAC2,dead);
		}
}

void	ManualPilot::MainManualPilot()
{

	if (ControlledAC2)
	{
		WorldStuff &world = mobileitem::GetWorld();
		UWord	oldsector=	world.GetSector(ControlledAC2);

#if BOB_LINUX
		if (getenv("BOB_TRACE_KEYRUDDER")) { static int n = 0; if ((n++ % 200) == 0)
			fprintf(stderr, "[keyrudder] controlmode=%d (MANUAL=%d) frame %d\n", (int)controlmode, (int)MANUAL, n); }
#endif
		if(controlmode == MANUAL)
		{
			if((Persons2::PlayerGhostAC->timeofday & 0x07ff == 0) && (Persons2::PlayerGhostAC->slowdownleader))
			{
				Persons2::PlayerGhostAC->slowdownleader = FALSE;
				AirStrucPtr found = NULL;
				for(AirStrucPtr l = Persons2::PlayerGhostAC; (l) && (!found); l = l->fly.nextflight)
					for(AirStrucPtr w = l; (w) && (!found); w = w->Follower())
						if((w->movecode == AUTO_FOLLOWWP) && (w->information == IF_OUT_POS) && (Persons2::PlayerGhostAC->vel_ > w->vel_))
						{
							found = w;
							_Radio.TriggerMsg(MESSAGE_STRUC(SCRIPT_TOOFAST, MSG_FORMATIONFLYING_RPT, found, NULL, Persons2::PlayerGhostAC));
						}
			}

			GetKeyCommon (ControlledAC2);

			if (!_Replay.Playback)
			{
				_DPlay.CheckSeen();
				_DPlay.AddDeltas(Persons2::PlayerSeenAC,FALSE,1); 				
#ifndef	_NOFLIGHTMODEL_
 				FlightModelFixedTime(Persons2::PlayerSeenAC);
#endif
 				Persons2::PlayerSeenAC->SetManualFlightParams ();

				_DPlay.AddDeltas(Persons2::PlayerSeenAC,TRUE,1);				
				_DPlay.BackupSeen();
			}


			SHAPE.RipStores(ControlledAC2);

		}
		else if (controlmode==AUTOACCEL_WAYPT || controlmode==AUTOACCEL_FWD ||
				controlmode==AUTOACCEL_MSG || controlmode==AUTOACCEL_MISS ||
				controlmode==AUTOACCEL_HOME)
		{
			_DPlay.CheckSeen();
			_DPlay.AddDeltas(Persons2::PlayerSeenAC,FALSE,2);
			AutoMoveCodeTypeSelect bupMoveCode=ControlledAC2->movecode;
			ControlledAC2->movecode=AUTO_ACCELERATE;
			mobileitem::MoveItem((MobileItemPtr)ControlledAC2,world);
			ControlledAC2->movecode=bupMoveCode;
			_DPlay.AddDeltas(Persons2::PlayerSeenAC,TRUE,2);
			_DPlay.BackupSeen();
		}
		else
		{

			if (!_Replay.Playback)
			{													
																
				_DPlay.CheckSeen();
				_DPlay.AddDeltas(ControlledAC2,FALSE,3);			
				mobileitem::MoveItem((MobileItemPtr)(ControlledAC2),world);
				_DPlay.AddDeltas(ControlledAC2,TRUE,3);
				_DPlay.BackupSeen();

				if (_DPlay.Implemented)
		 			OverLay.SetInfoLineVals(Persons2::PlayerSeenAC->vel_ * 0.001, 0, Persons2::PlayerSeenAC->World.Y * (3.2808 / 100), Persons2::PlayerSeenAC->hdg / 182, Persons2::PlayerSeenAC->fly.thrustpercent); 
			}
			else
			{
				INT3;

 			}

		}

		if (ControlledAC2->uniqueID.changed)
		{
			UWord	newsector=	world.GetSector(ControlledAC2);
			if (newsector!=oldsector)
			{
				world.RemoveFromSector(ControlledAC2,oldsector);
				world.AddToWorld(ControlledAC2);
			}
			ControlledAC2->uniqueID.changed = FALSE;
		}

 	}

}

#if defined(BOB_LINUX)
extern "C" void bob_sortie_death_note(AirStrucPtr, int);
#endif
Bool	ManualPilot::DeathSequenceOverride(ItemPtr	itm, int	newmovecode,bool commscalled)
{

	Bool	wasset = FALSE;
	if (itm->Status.size == AIRSTRUCSIZE)
	{
		AirStrucPtr		acptr = (AirStrucPtr) itm;

		if((acptr->movecode == AUTO_SPAREAC) || (acptr->movecode == AUTOSAG_DESTROYED))
		{
			INT3;
			return(TRUE);
		}

		if (!acptr->fly.numinsag)
		{
			acptr->ai.ManStep = 0;

			MinAnimData*	mad = (MinAnimData*) acptr->Anim;

			if (	(acptr->movecode != newmovecode)
				&&	(acptr->movecode != AUTO_NOPPILOT)
				&&	(acptr->movecode != AUTO_DEATHSEQUENCE)
				&&	(acptr->movecode != AUTO_HITWATER)
				&&	(acptr->movecode != AUTO_CRASHSKID)
				&&	(acptr->movecode != AUTO_CRASHROLL)
				&&	(acptr->movecode != AUTO_CRASHONEWHEEL)
				&&	(acptr->movecode != AUTO_CRASHNOSE)
				&&	(acptr->movecode != AUTO_CRASHFLIP)
				&&	(acptr->movecode != AUTO_CRASHTUMBLE)
				&&	(acptr->movecode != AUTO_SPIRAL2GROUND)	)
			{
				if (itm == Persons2::PlayerSeenAC)
				{
					Squad_Diary.UpdatePlayerLog(EFS_KIA);

					controlmode=PILOTDEAD;

					if (_Replay.Record)
					{
						UByte	effect = RDEATH_NULL;

						switch (newmovecode)
						{
							case AUTO_HITWATER:
							case AUTO_CRASHSKID:
								effect = RDEATH_SKID;
								break;
							case AUTO_CRASHROLL:
								effect = RDEATH_ROLL;
								break;
							case AUTO_SPIRAL2GROUND:
							case AUTO_DEATHSEQUENCE:
								effect = RDEATH_DIVE;
								break;
						}

		 				_DPlay.NewSpecial(DPlay::PIDC_DEATHMOVEEFFECT,effect);
					}
				}

				acptr->movecode = (AutoMoveCodeTypeSelect) newmovecode;
				wasset = TRUE;

				if (!acptr->Status.deadtime)
				{
					ItemPtr	lasthitter = acptr;
					if (acptr->lasthitter.count)
					{
						lasthitter = (ItemPtr)Persons2::ConvertPtrUID((UniqueID)acptr->lasthitter.count);
						if (!lasthitter)
							lasthitter = acptr;
					}

					Squad_Diary.AddKill(lasthitter,acptr);
#if defined(BOB_LINUX)
					bob_sortie_death_note(acptr, newmovecode);
#endif

					acptr->SetUnfriendly(NULL);
					acptr->BreakForm();
				}
			}
			else
			{
				if (newmovecode == AUTO_NOPPILOT)
					acptr->movecode = (AutoMoveCodeTypeSelect) newmovecode;
			}

			ShapeDescPtr	sdptr = SHAPESTUFF.GetShapePtr(acptr->shape);
			acptr->Status.deadtime = sdptr->DeadTime;
			acptr->Status.deadscale = sdptr->DeadScale;
	 		acptr->Status.deaded = TRUE;
			if (acptr == Persons2::PlayerSeenAC)
			{
				Persons2::PlayerGhostAC->Status.deadtime = sdptr->DeadTime;
				Persons2::PlayerGhostAC->Status.deadscale = sdptr->DeadScale;
				Persons2::PlayerGhostAC->Status.deaded = TRUE;
				Persons2::PlayerGhostAC->overview_movecode=acptr->overview_movecode;
			}
			
			mad->itemstate = DEAD;

			if (sdptr->AnimDataSize == AIRCRAFTANIM)
			{
				AircraftAnimData* adptr = (AircraftAnimData*)acptr->Anim;
				adptr->gunshooting = 0;
				adptr->cannonshooting = 0;
			}

			if(		(acptr->leader) || (acptr->follower) || (acptr->fly.leadflight) || (acptr->fly.nextflight)
				||	(acptr->fly.expandedsag) || (acptr->ai.unfriendly) || (acptr->ai.attacker)	)
				acptr->BreakForm();

		}
		if (	(acptr->movecode == AUTO_NOPPILOT)
			&&	(	!(_Replay.Record || _Replay.Playback || _DPlay.Implemented)
				||	!BoxCol::GetTestState()	))			
			acptr->vel_x = acptr->vel_y = acptr->vel_z = acptr->vel_ = 0;
	}

#ifndef NDEBUG
	if(itm->Status.size == AIRSTRUCSIZE)
		AirStrucPtr(itm)->DoAllSAGChecks();
#endif

	AirStrucPtr player = Persons2::PlayerGhostAC;
	if((itm->Status.size == AIRSTRUCSIZE) && (AirStrucPtr(itm)->nationality != player->nationality))
		if(!player->fly.expandedsag)
		{
			bool enemyleft = false;
			for(AirStrucPtr ac = AirStrucPtr(mobileitem::ACList); (ac) && (!enemyleft); ac = AirStrucPtr(ac->nextmobile))
				if((ac->nationality != player->nationality) && (!ac->Status.deadtime))
					if(player->Distance3DSquared(&ac->World) < FP(2 * VISIBLERANGE) * FP(2 * VISIBLERANGE))
						enemyleft = true;

			if(!enemyleft)
				Art_Int.SendMsgAndCall(MESSAGE_STRUC(PHRASE_THINKING, MSG_CLEAR, player, player, player), SetupQuitContinue);
		}

	return(wasset);
}

void	ManualPilot::FlightModelFixedTime(AirStrucPtr const ControlledAC2)
{
	UWord	loopcount;
	ANGLES	test;

	groundlevel = _Collide.LowestSafeAlt(ControlledAC2,
											ControlledAC2->pitch,
											ControlledAC2->roll);

	groundlevel +=2;

		ControlledAC2->fly.pModel->Base (ControlledAC2);

}

void	ManualPilot::ACMManualPilot(AirStrucPtr const ControlledAC2)
{
	if (ControlledAC2)
	{
		keyboardcontrol = FALSE;

		FlightModelFixedTime(ControlledAC2);
		ControlledAC2->SetManualFlightParams ();
 	}
}

void	ManualPilot::SubManualPilot(AirStrucPtr const ControlledAC)
{
    
}

void ManualPilot::InitManualPilot(AirStrucPtr const ControlledAC)

{

	InitManualPilotSub(ControlledAC);

	ControlledAC->ai.ManStep = PHASE0;
	ControlledAC->ai.manoeuvre = MANOEUVRE_SELECT;
	ControlledAC->manoeuvretime = 0;

}

void ManualPilot::InitManualPilotSub(AirStrucPtr const ControlledAC)

{

		InitSimpleAc(ControlledAC);
		trim =0;
		lastmsgtime = 0;

		if (ControlledAC2 == ControlledAC)
		{
			ControlledAC->fly.pModel->Initialise (ControlledAC,TRUE);
		}else
		{
			ControlledAC->fly.pModel->Initialise (ControlledAC,FALSE);
		}
}

void ManualPilot::InitSimpleAc(AirStrucPtr const ControlledAC)
{

	if (ControlledAC->vel_ > 0)
		ControlledAC->fly.cpitch = ControlledAC->pitch;
	ControlledAC->fly.redeffect = 0;
	ControlledAC->ai.moraleinc = 0;
	ControlledAC->ai.deltapitchsum = 0;
}
void ManualPilot::AutoToggleAircraft(AirStrucPtr const ControlledAC, CONTROLMODE mode)
{
	if (mode!=controlmode)
	{
		if (mode==MANUAL)	ControlledAC->fly.pModel->Controlled = TRUE;
		else				ControlledAC->fly.pModel->Controlled = FALSE;
		controlmode=mode;
		InitFlightModelPos(ControlledAC);
		ControlledAC->ai.ManStep = PHASE0;
		ControlledAC->ai.manoeuvre = MANOEUVRE_SELECT;
		ControlledAC->manoeuvretime = 0;
		ControlledAC->information=IF_ALLBAD;
	}
}

void ManualPilot::InitFlightModelPos(AirStrucPtr const ControlledAC)
{
	InitSimpleAc(ControlledAC);
		
	ControlledAC->fly.elevator = 0;
	ControlledAC->fly.aileron  = 0;
	ControlledAC->fly.rudder   = 0;
	ControlledAC->fly.pModel->Elevator = 0;
	ControlledAC->fly.pModel->Aileron  = 0;
	ControlledAC->fly.pModel->Rudder   = 0;

	PMAINPLANE pMainPlane = ControlledAC->fly.pModel->MainPlaneList;
	while(pMainPlane)
	{
		pMainPlane->aoa[0][0] = 0;
		pMainPlane->aoa[0][1] = 0;
		pMainPlane->aoa[1][0] = 0;
		pMainPlane->aoa[1][1] = 0;
		pMainPlane = pMainPlane->List.NextItem();
	}

	ControlledAC->fly.pModel->InitialiseEngines(ControlledAC);
	ControlledAC->fly.pModel->UpdateModel (ControlledAC);
}

UByte	DUMMY;
UByte&	item::AnimByte(Animfieldref)
{
	return(DUMMY=0);
}

bool	ManualPilot::DeathSequenceOverrideDiary(ItemPtr	itm, int	newmovecode,bool commscalled)
{
	bool	retval;

	Squad_Diary.SetAC(itm,itm->Anim);

	retval = DeathSequenceOverride(itm,newmovecode,commscalled);
	if (retval && (newmovecode != AUTO_NOPPILOT)	)
	{
		AirStrucPtr	ac = AirStrucPtr(itm);
		if (	ac->fly.pModel
			&&	(ac->World.Y > (ac->fly.pModel->GroundHeight + 10000)	)
			&&	(ac->Anim != NULL)	)
		{
			MinAnimData*	mad = (MinAnimData*)ac->Anim;
			mad->itemstate = DYING;
		}
	}

	Squad_Diary.UpdateACDamage();

	return retval;
}







